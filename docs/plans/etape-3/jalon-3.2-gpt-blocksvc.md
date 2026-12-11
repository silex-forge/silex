# Jalon 3.2 — table GPT, `blocksvc`, second disque

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Depuis le 2026-12-11, la version de Silex est découplée des jalons (CE §5) : les numéros de version cités ne sont plus que des repères (ancienne règle jalon 3.N → 0.(15+N).0) ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « A… » = exigences de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`) ; « X…, D… » = Géode (`docs/design/conception.md`) ; « J » = Jaspe (`docs/architecture.md`).

**Objectif :** un second disque `virtio-blk` porte une table GPT écrite
par `xtask` ; `blocksvc`, seul client du pilote, valide la table (primaire,
puis secours), publie une session par partition avec une sous-fenêtre DMA
fixe, et ne laisse un client atteindre que **sa** partition, dans ses
bornes, dans le mode de son étiquette.

**Conception :** É3 §7, §4.7 (ligne `blocksvc`) ; B2 2.3 (protocole
`block`, fenêtre), 2.4 (relance, « la dernière session gagne », règle
d'une seule session par classe), Q3 (fenêtres fixes), Q9 (`NotDurable`).

**Version :** tâche k → 0.16.k ; dernière → **0.17.0**.

**Taille (hors tests) :** `silex-gpt` < 500 ; `silex-proto-partition`
< 300 ; `blocksvc` < 700.

## Ce que les jalons suivants attendent de ce jalon

- `silex-proto-partition` 1.0, que `fs` (Ardoise, 3.3) emploie sans
  changement.
- La fonctionnalité de test **`test-drop-after=<n>`** de `blocksvc` :
  à partir de la n-ième écriture, écritures **et** vidages répondent `Ok`
  sans rien soumettre (coupure simulée), pour `fs-crash` (3.4).
- `cargo xtask disk build --size <taille>` (1 Gio par défaut ; Pyrite A6 :
  jusqu'à 64 Gio, image creuse).

## Contraintes générales

Règles communes ; en plus : `blocksvc` **n'écrit jamais** la table ; il
n'a pas de cache (le cache est dans `fs`, É3 §7) ; il ne fait aucune
hypothèse sur le contenu des partitions.

## Décisions

### `silex-gpt` (pur, sans `unsafe`)

- Secteur de 512 octets (taille rendue par `info` du pilote ; 4 096
  accepté) ; LBA 0 : MBR protecteur attendu (type `0xEE`) et ignoré ; MBR
  sans partition `0xEE` → `NotGpt`.
- En-tête primaire LBA 1 : signature `EFI PART`, révision `0x00010000`,
  taille d'en-tête 92 ≤ t ≤ secteur, CRC32 IEEE de l'en-tête champ CRC à
  zéro, `MyLBA = 1`, `AlternateLBA = dernier`, `FirstUsableLBA ≤
  LastUsableLBA` dans le disque, tableau : `SizeOfPartitionEntry` multiple
  de 128 et ≤ 4 096, `NumberOfPartitionEntries × taille` ≤ 1 Mio, CRC32 du
  tableau.
- Primaire invalide → secours (au dernier LBA, champs symétriques) :
  ligne `gpt: primary header invalid, using backup`. Les deux invalides →
  `gpt: no valid table`, disque refusé.
- Entrées : non vides, `First ≤ Last` dans la zone utilisable, **aucun
  chevauchement**, alignées sur 4 Kio (8 secteurs de 512) sinon refusées
  pour `blocksvc` (blocs de 4 Kio).
- GUID de type Ardoise, tiré une fois pour ce plan :
  **`a491273b-c0d4-4579-8c57-bd3e86d9189d`** (à confirmer à la relecture,
  É3 §20) ; GUID de la partition système EFI reconnu pour être **exclu**.
- Écrivain (pour `xtask` et l'outil hôte) dans la même crate.

### Protocole `silex-proto-partition` (1.0, `b"PART"`)

| Méthode | Effet |
|---|---|
| `hello(version)` | version, `Incompatible` si majeure différente |
| `info` | taille de bloc (4 096), nombre de blocs, `durable_flush`, mode de la poignée |
| `open` | session : `Memory` (sous-fenêtre fixe de la fenêtre DMA, sans `DMA`, lecture-écriture) ; « la dernière session gagne » (B2 2.4) |
| `read(lba, blocs ≤ 64, décalage_fenêtre)` / `write(…)` | LBA relatifs à la partition ; bornes vérifiées (`checked_*`) ; `write` refusé si la poignée est en lecture seule |
| `flush` | relaie `flush` du pilote ; `NotDurable` relayé tel quel (B2 Q9) |

L'**étiquette** désigne `{type de partition : indice dans une table fixe
(0 = Ardoise) ; mode (RO/RW)}` ; elle est fabriquée par `init` (genre
`partition:<type>:<mode>` du manifeste, N12 complément). `blocksvc` résout
le type vers **la** partition de ce type (plusieurs → refus :
`blocksvc: ambiguous partition type`). Un client ne peut donc nommer ni
la partition EFI ni une autre.

### Fenêtres

La fenêtre du pilote (2 Mio, B2 2.3) est découpée en **quatre
sous-fenêtres fixes de 512 Kio**, une par type de partition ouvert ; une
session perdue garde au plus la projection de **sa** sous-fenêtre (règle
des plages fixes de B2 Q3 : pas de `memory_revoke`, écart K5 non exigé).

### Modèle d'exécution

| Fils | État partagé | Séquentiel par choix | Un cœur | Tests de concurrence |
|---|---|---|---|---|
| `n` fils de service (réserve de `rt`, formule) | table des partitions en lecture seule après le montage ; table des sessions (4 cases) sous `Mutex` court | rien | correct, sans gain | `blk-parallel` repris à travers `blocksvc` (`-smp 8`) ; modèle de la table des sessions |

### Relance

`blocksvc` tué : `init` relance, l'`Endpoint` est gardé ; `fs` reçoit
`Restarted` à la prochaine requête et rouvre sa session (même
sous-fenêtre). Le pilote relancé (B2 2.4) : `blocksvc` rouvre sa session
au pilote et répond `Restarted` aux requêtes en vol (pas de rejeu d'une
écriture d'issue inconnue : la décision appartient à `fs`, qui revalide
son lot).

## Interfaces

- Consommées : `silex-proto-block` 1.0 (B2 2.3), registre `block` (B2 2.3).
- Produites : `silex-proto-partition` 1.0 ; lignes `blocksvc:` et `gpt:`.
- Appels : `call` (vers le pilote), `receive`/`reply_receive`,
  `memory_derive` (11), `handle_info` (3), `clock_now`.

## Sortie série attendue

```
blocksvc: disk 2097152 sectors of 512 bytes
blocksvc: partition 1 ardoise 1023 MiB rw
blocksvc: durable flush yes
part-test: out of range -> OutOfRange
```

## Preuves

- **Hôte** : `silex-gpt` contre des tables écrites par son écrivain et
  par des cas faits main (spécification) ; fuzzing : en-têtes, tableaux,
  CRC justes mais champs absurdes (CRC recalculé après mutation : une somme
  juste n'est pas une preuve) → refus typé, jamais de panique, jamais de
  partition hors disque.
- **Scénarios QEMU** :

| Scénario | Prouve | Échec d'une mise en œuvre fausse |
|---|---|---|
| `gpt` | table lue, une partition Ardoise, lignes ci-dessus | partition absente ou mauvaise taille |
| `gpt-backup` | `xtask` abîme l'en-tête primaire → secours pris | disque refusé ou primaire lu |
| `gpt-none` | les deux en-têtes abîmés → `gpt: no valid table`, `init` poursuit sans fichiers | panique, ou partition inventée |
| `part-bounds` | client de test : LBA hors partition, débordement `lba + blocs`, écriture en RO, fenêtre dépassée → chaque fois l'erreur attendue | une seule réponse `Ok` |
| `part-other` | client étiqueté pour un type absent → `NotFound` ; aucune requête ne touche la partition EFI (le pilote compte les LBA vus) | accès à la zone EFI |
| `blocksvc-restart` | `blocksvc` tué pendant 1 000 lectures ; le client rouvre et finit | client bloqué ou données fausses |

## Tâches

1. `silex-gpt` (lecture, écriture, fuzzing) ; GUID de type.
2. `xtask` : second disque (`-drive if=none,id=data,file=…` +
   `virtio-blk-pci`), image creuse, copie neuve par scénario, `disk build
   --size` (table + partition vide ; le volume Ardoise vient en 3.3) (O2).
3. `silex-proto-partition` ; tests, fuzzing.
4. `blocksvc` : montage de la table, sessions, sous-fenêtres, fils ;
   genre `partition:` du manifeste.
5. Fonctionnalité `test-drop-after` ; client `part-test` ; scénarios.
6. Manuel (administrateur : disque de données, lignes `gpt:` et
   `blocksvc:`, `xtask disk build`), README, É3 amendée (§7 : sous-fenêtres
   fixes, type par étiquette), version 0.17.0.

## À vérifier

- UEFI 2.10, §5.3 : taille minimale du tableau (16 Kio, 128 entrées de
  128 octets), CRC32 de l'en-tête sur `HeaderSize` octets champ CRC à
  zéro, position de l'en-tête de secours (É3 §22).
- Taille de secteur rendue par `virtio-blk` de QEMU avec `logical_block_size=4096`.
