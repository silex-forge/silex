# Jalon 3.4 — Ardoise en écriture : lots, `apply`, quotas, coupures

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Depuis le 2026-12-11, la version de Silex est découplée des jalons (CE §5) : les numéros de version cités ne sont plus que des repères (ancienne règle jalon 3.N → 0.(15+N).0) ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « A… » = exigences de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`) ; « X…, D… » = Géode (`docs/design/conception.md`) ; « J » = Jaspe (`docs/architecture.md`).

> **Amendé le 2026-12-11** ([exigences du 2026-12-11](../../design/exigences-2026-12-11.md)) : Le chiffrement authentifié par utilisateur est **réservé par Ardoise dans son format v2** (décidé le 2026-12-11) : bit de fonctionnalité, drapeau par objet, nonce d'objet de 16 octets, identité de domaine = utilisateur ‖ application, clés dérivées jamais écrites, une étiquette de 16 octets par étendue ; un lecteur v1 refuse un volume ou un objet chiffré. Le chiffrement lui-même est le jalon 3.9.

**Objectif :** `fs` écrit par copie sur écriture, valide par lots dans
un seul fil, survit à une coupure à **toute** écriture (prouvé sur l'hôte
puis sous QEMU), applique les domaines de quota, offre des lots atomiques
sur plusieurs fichiers (`apply`), passe en lecture seule au premier échec
d'écriture, et vérifie le volume en ligne (`scrub`).

**Conception :** É3 §8.5–8.8, §9.4, §9.6 (mécanisme) ; 04 §2–3 ; Géode
X4, X7, D8, D13 ; Pyrite A5, A6, A14 ; Rebello et al. (ATC 2020), LWN 2018
(échecs de `fsync`) ; Pillai et al. (OSDI 2014, protocoles de mise à jour
des applications).

**Version :** Silex : tâche k → 0.18.k, dernière → **0.19.0** ; Ardoise :
jalon A.5 de ses plans (service `fs` en écriture, Ardoise 0.6.0 ;
l'écriture COW, les lots et les quotas sur l'hôte sont A.2, 0.3.0).
*Versement du 2026-12-11 : le brouillon disait 0.3.0.*

**Taille (hors tests) :** `ardoise-core` (écriture) < 2 000 de plus ;
`ardoise-sim` (développement) sans borne ; outil hôte < 400 de plus.

## Ce que les jalons suivants attendent de ce jalon

- `apply`, `rename(remplacer)`, création exclusive : `permd` écrit ses
  décisions par « temporaire puis `rename` » (3.6) ; Géode (G.9, G.7 avant sa renumérotation de 0.4.2) installe
  par `apply`.
- Domaines : `create_domain_dir`, limites, `clear_domain`, genres
  (`config`, `cache`, `data`, `user`, `system`) : `permd` (3.6).
- `rt::tmp` (fichiers en `Memory`, É3 §9.6).
- Persistance de `logd` (3.1) dans son `cache`.

## Décisions

### Chemin d'écriture

- Une écriture modifie l'arbre **en mémoire** (blocs « sales » sans
  adresse) ; **allocation retardée** : les blocs sont choisis au lot (04),
  premier ajustement depuis un curseur, étendues ≤ 16 blocs.
- Écritures partielles d'un bloc : le bloc est relu, complété, réécrit
  entier ; un trou (`truncate` vers le haut) se lit en zéros sans bloc
  alloué ; **jamais** un bloc alloué dont une partie n'a pas été écrite
  (pas de rémanence d'un ancien contenu, 03).
- Dates : modification = `max(clock_now(Utc), précédente + 1 ns)`
  (strictement croissante, Pyrite A5, A14).

### Validation d'un lot (un seul fil, É3 §4.7)

1. Geler la génération N+1 (les écrivains continuent sur N+2).
2. Allouer, calculer les sommes (données puis métadonnées, du bas vers
   la racine), écrire.
3. `flush`.
4. Écrire le superbloc (case `(N+1) mod 2`) **et** son miroir.
5. `flush`.
6. Libérer pour réemploi les blocs morts en N+1 (pas avant).

Déclencheurs : 1 s après la première modification, `sync`, 8 Mio sales,
arrêt. Un `sync` rend la main quand la génération qui couvre toutes les
opérations **déjà répondues** du client est durable. **Échec** d'une
écriture ou d'un vidage, ou `NotDurable` (P3) : le volume passe en
**lecture seule** (`fs: write error, read-only`), la génération N reste
la dernière, les `sync` en attente rendent `Io`, les écritures suivantes
`ReadOnly` ; rien n'est « marqué propre » (leçon de PostgreSQL et de
Rebello et al.). Question Q10 pour `NotDurable` au montage.

### `apply` (lot atomique, Géode X7)

`apply(poignées: [dossier; ≤ 4], ops: Memory)` ; ops (≤ 64, copiées puis
validées) :

```
Rename  { src: u8, name, dst: u8, new_name, replace: bool }
Remove  { dir: u8, name }
CreateDir { dir: u8, name }
Truncate { dir: u8, name, size: u64 }
```

Toutes les vérifications (droits, existence, quotas, noms) sont faites
**avant** toute modification ; puis les opérations sont appliquées sous
le verrou d'écriture de l'arbre, d'un seul tenant : elles tombent dans
**la même génération** (le fil de validation ne peut pas geler au milieu).
Échec d'une vérification → rien n'est fait, erreur avec l'indice de
l'opération. Le contenu des nouveaux fichiers est écrit **avant** (fichiers
de travail), `apply` ne fait que publier : c'est le patron « écrire puis
renommer », sûr par construction (04, allocation retardée).

### Domaines de quota

Comme É3 §9.4 : compte au bloc dans la génération courante (données,
nœuds, blocs d'arbre B+) ; `QuotaExceeded` sans effet ; la **réserve**
(04 : 2 %) n'est consommée que par le domaine système et par les lots ;
une suppression ne peut pas échouer faute de place. `rename` : dossier
entre domaines → `CrossDomain` ; fichier → recompte O(1). `clear_domain`
(vidage du `cache`) : supprime le contenu par pas bornés (256 objets par
appel, reprend), les poignées ouvertes rendent `NotFound`.

### `scrub`

Méthode d'administration et commande de l'outil hôte : parcourt la
génération courante par pas (≤ 1 024 blocs par appel), vérifie chaque
somme ; répare un superbloc ou un miroir abîmé (en réécrivant la copie au
lot suivant) ; rapporte le reste (`fs: scrub found <n> corrupted objects`).

### `rt::tmp`

Fichier temporaire en `Memory` débitée au quota de l'application,
interface de `File` ; transférable à un enfant ; rien sur le disque.

### Modèle d'exécution

| Composant | Fils | État partagé | Séquentiel par choix | Tests |
|---|---|---|---|---|
| écrivains | les fils de service préparent leurs blocs | arbre sous `RwLock` (écriture courte) ; file de validation MPSC | — | modèle de la file de validation |
| validation | **un** fil | génération gelée, immuable pendant l'écriture | **l'ordre écrire → vider → superbloc → vider** est l'argument de cohérence | `fs-crash` sous `-smp 4` |

## Preuves

- **Simulateur de coupure (`ardoise-sim`)** : disque en mémoire qui
  enregistre écritures et vidages ; pour 10⁴ suites d'opérations
  aléatoires (création, écriture, `rename` remplaçant, `apply`, `remove`,
  `truncate`, `sync`) : coupure après **chaque** écriture possible, avec
  (a) écritures non vidées perdues, (b) réordonnées, (c) un bloc de 4 Kio
  déchiré à 512 octets ; remontage → l'état vaut **exactement** celui
  d'une génération validée du modèle, et toute opération dont le `sync` a
  répondu `Ok` est présente.
- **Modèle de référence** : table `chemin → contenu` + domaines ;
  propriétés : quotas jamais dépassés, usage = somme des blocs, la
  réserve suffit toujours à une suppression, `apply` tout ou rien.
- **Échecs injectés** : écriture ou vidage en échec au hasard → volume RO,
  aucune génération partielle.
- **Fuzzing** des opérations de `apply` (Memory hostile).
- **Scénarios QEMU** :

| Scénario | Prouve | Échec |
|---|---|---|
| `fs-write` | écrire, relire, `sync`, arrêt, `xtask disk check` vert et contenu égal | contenu différent |
| `fs-crash` | `blocksvc` `test-drop-after=n`, n tiré sur 20 valeurs : deux démarrages, `check` vert, contenu = une génération validée, ce qui a été `sync` présent | volume refusé ou état mélangé |
| `fs-batch-crash` | coupure pendant une suite de `apply` (remplacer `current` et `app.manifest`, déplacer `previous`) : toujours l'ancien triplet ou le nouveau | mélange |
| `fs-restart` | `fs` tué au milieu de lectures et d'écritures ; le client finit avec les mêmes poignées ; écritures non `sync` peut-être perdues, jamais à moitié | poignée invalide, volume incohérent |
| `fs-quota` | écriture au-delà du domaine `data` → `QuotaExceeded`, rien n'a changé ; `cache` et `config` comptés à part | dépassement |
| `fs-full` | volume rempli par `user` jusqu'à `NoSpace` ; une suppression réussit ; le système valide encore | suppression impossible |
| `fs-ro-on-error` | fonctionnalité de test du pilote : vidage en échec → `fs: write error, read-only`, lectures continuent | succès menteur |
| `fs-scrub` | un miroir abîmé par `xtask` réparé ; une donnée abîmée rapportée | réparation silencieuse fausse |

## Tâches

1. `ardoise-sim` et le modèle de référence (tests d'abord, rouges).
2. Écriture COW dans `ardoise-core` : allocation retardée, sommes,
   validation, libérations différées, réserve.
3. Domaines (création, limites, genres, `clear_domain`).
4. `rename` remplaçant, création exclusive, `apply`.
5. Passage en lecture seule ; `scrub`.
6. Outil hôte : `put`, `check` complet, `scrub` ; `xtask disk put/check`.
7. Service `fs` : écriture, fil de validation, méthodes d'administration
   d'écriture ; `rt::tmp`.
8. Scénarios ; mesures (`sync` 1 Mio, blocs écrits par opération,
   consignés : É3 R2).
9. Manuels (utilisateur : « ce qui est perdu à une coupure » ;
   développeur : `apply`, remplacer un fichier, quotas ; administrateur :
   lecture seule après erreur, `scrub`) ; README ; É3 amendée (§8.5, §8.9,
   §9.2, §16) ; versions.

## Laissé aux jalons suivants

- Instantanés (format prêt, 04) ; TRIM (P-noté) ; journal court pour
  `fsync` (04).
- Politique des bacs à sable (qui crée quoi) : `permd`, 3.6.

## À vérifier

- Débit de CRC32C par l'instruction `crc32` (SSE 4.2) sous KVM et TCG
  (TCG l'émule : coût à mesurer).
- QEMU : un `virtio-blk` avec `cache=writeback` respecte-t-il l'ordre
  écriture → `flush` → écriture (B2 « À vérifier »).
