# Jalon 2.4 — relance des pilotes, sessions, versionnage

**Objectif :** un pilote qui meurt (faute, sortie en échec, mise à mort,
périphérique qui ment) est arrêté côté matériel **avant** toute autre
chose, puis relancé avec le même `Endpoint` : ses clients ne sont pas
recâblés, ne perdent aucune donnée engagée, et une écriture d'issue
inconnue leur est rendue, jamais rejouée. La politique de relance
abandonne proprement. `devmgr` lui-même peut mourir sans laisser de
périphérique actif. Les versions de protocole sont vérifiées.

**Conception :** E2 §6.3, §7.3, §10.5 (pour 2.6), §12, §14 (« la
dernière session gagne »), §16 (relance < 100 ms), §20 R4 ; CE 6.3
« Relance sans recâblage », « Mort d'un processus » ; README §7 (N6, N8,
N9) ; plans 1.6 (`PeerClosed` a, b, c), 1.7 (politique `restart`).

**Version livrée :** 0.12.0 ; tâche k → 0.11.k (k = 1 à 7), tâche 8 →
0.12.0.

**Taille :** `devmgr` + 350 lignes ; bibliothèque cliente de `block` +
200 ; noyau : 0 ligne si E3 et E8 sont réglés par la voie sans noyau
décrite ici ; ≤ 150 si `memory_revoke` (E3) est retenu.

## Ce que les jalons suivants attendent de ce jalon

- La séquence d'arrêt d'une fonction (`quiesce`) : bus-mastering coupé,
  remise à zéro, vérification — réutilisée à chaque relance et au
  démarrage de `devmgr` (fonctions laissées actives par une instance
  précédente).
- La bibliothèque cliente type (`silex-proto-block::client`) : rouvre la
  session sur `Restarted`/`PeerClosed`, rejoue seulement l'idempotent ;
  même forme pour `display` (2.6) et `input` (2.7).
- La surveillance par `devmgr` d'un pilote muet (`ready` absent, requête
  bloquée) que 2.6 et 2.7 reprennent.

## Contraintes générales

Règles communes de [`00-decoupage.md`](00-decoupage.md). En plus :

- **Ordre d'arrêt non négociable** : aucune relance, aucune remise à
  zéro de la part DMA, aucune réutilisation d'une fenêtre tant que la
  fonction n'est pas prouvée arrêtée (bus-mastering relu à 0, remise à
  zéro relue).
- **Aucune donnée d'un client ne survit d'un processus pilote à l'autre**
  (E2 §6.3, point 2), et aucune projection périmée n'atteint une mémoire
  que le périphérique lit ou écrit pour un autre usage (E3).

## Décisions

### Détection d'une fin

- Fin du processus : bit de la `Notification` de fin (`process_create`,
  bit = emplacement de la fonction, 63 au plus), `process_status` (cause,
  code). Lignes : `devmgr: <pilote> crashed (<cause>)` ou `exited
  (<code>)`.
- **Pilote muet** : `ready` absent à 2 s → `process_kill`. Requête
  bloquée : le pilote sort lui-même à 5 s (2.3) ; `devmgr` ne
  chronomètre pas les requêtes (il ne les voit pas). Raison : pas de
  battement de cœur supplémentaire. Coût : un pilote bouclant **sans**
  requête en vol n'est pas détecté — son budget de processeur (N13,
  `process_set_budget`) le borne ; accepté.

### Arrêt d'une fonction (`quiesce`, dans `silex-devmgr`, logique pure)

1. Registre de commande : bit 2 (maître du bus) à 0, relu.
2. **Remise à zéro de la classe**, si une crate de classe la fournit :
   pour virtio, écriture de 0 dans `device_status` de la structure
   commune (projetée chez `devmgr`, page `UC`), attente de relire 0
   (100 ms au plus ; synchrone sous QEMU). **Sinon, ou si elle échoue :
   FLR** si la capacité PCI Express (`0x10`) annonce `Function Level
   Reset` (bit 28 des capacités du périphérique) : bit 15 du contrôle du
   périphérique, attente de 100 ms (à vérifier, PCIe Base 6.6.2),
   relecture de l'identifiant fabricant ≠ `0xFFFF`. QEMU `virtio-pci`
   installe la capacité FLR (`pcie_cap_flr_init` dans
   `hw/virtio/virtio-pci.c`, relu). Ni l'une ni l'autre → `Failed`.
3. MSI-X : toutes les entrées masquées, `Enable` à 0 (une remise à zéro
   par FLR le fait déjà ; relu dans tous les cas).
4. Configuration restaurée (BAR et registre de commande sauvegardés à
   l'énumération : le FLR remet les BAR à zéro).
- **Raison** : la remise à zéro de classe est rapide (cible de relance
  < 100 ms, E2 §16) ; la FLR est générique et couvre toute classe future
  (NVMe, xHCI) sans que `devmgr` la comprenne. **Conflit nommé** : sous
  FLR, l'attente réglementaire fait manquer la cible ; accepté pour les
  classes sans remise à zéro rapide. **Coût si c'est faux** (remise à
  zéro de classe incomplète sans qu'on le voie) : un périphérique qui
  écrit encore après la relance — d'où le bus-mastering coupé **d'abord**
  et, sous IOMMU (2.5), `dma_detach` avant toute réutilisation.
- Ligne : `devmgr: 00:03.0 quiesced in <t> us`.

### Part DMA à la relance

- **Zone privée** (`0 .. 2 Mio`) remise à zéro par `devmgr` (projection
  dans `devmgr`, `memset`, `sfence`).
- **Zone des fenêtres** (`2 .. 4 Mio`) : remise à zéro aussi. Le client
  de l'ancienne session **garde sa projection** (N9 : on ne révoque une
  projection qu'en tuant son détenteur). Conséquences et décision :
  - *Intégrité du système* : sauve, car aucun anneau, en-tête ni octet
    d'état n'est jamais dans cette zone (disposition fixe de 2.3) ;
  - *Confidentialité entre clients* : le registre ne donne une classe
    qu'**à un seul client par manifeste** (E2 §14) et la fenêtre est
    **toujours la même plage** pour ce pilote : l'ancienne projection et
    la nouvelle désignent les mêmes pages **du même client**. Un client
    différent de la même classe, par erreur de manifeste, verrait les
    données de l'autre : **`xtask` refuse** deux clients d'une classe à
    pilote unique (règle de construction ajoutée).
  - **Écart E3** : un vrai `memory_revoke` (vide les projections d'une
    `Memory` dérivée) rendrait cette règle inutile et permettrait
    plusieurs fenêtres par pilote ; recommandé pour l'étape 3 (plusieurs
    sessions de `blocksvc`), pas exigé ici. Q3.

### « La dernière session gagne »

- La table des sessions a une case (pilote à un client) : `open` invalide
  la précédente ; ses requêtes répondent `Restarted`. Numéro de session :
  `(génération du processus pilote << 32) | compteur`, la génération
  étant `rdi` au départ (nombre de relances, convention 1.7) : une
  session d'une instance morte n'est jamais prise pour une session vive.

### Bibliothèque cliente (`silex-proto-block::client`)

- `PeerClosed` (le pilote est mort avec la requête) ou `Restarted` (le
  nouveau pilote ne connaît pas la session) :
  - `read`, `info` : réouverture (`hello`, `open`, nouvelle projection,
    ancienne démontée) puis **rejoué une fois** ; un second échec est
    rendu à l'appelant.
  - `write`, `flush` : **jamais rejoués** ; rendu `Restarted` à
    l'appelant, qui sait que l'issue est inconnue (E2 §6.3). Données
    engagées = écrites avant un `flush` réussi : le périphérique les a
    rendues durables ; la remise à zéro d'un périphérique ne défait pas
    une écriture terminée (à vérifier pour QEMU : `virtio_blk_reset`
    vide les requêtes en cours, ne jette pas le cache de l'hôte).
- Un appel fait pendant la relance attend le nouveau serveur (`devmgr`
  garde `RECEIVE`, 1.6 cas b).

### Politique et abandon

- `restart = n/durée` (logique de 1.7, `basalte-manifest`, réutilisée) ;
  au-delà : `devmgr: <pilote> failed, giving up`, fonction laissée
  arrêtée, classe retirée du registre, **`devmgr` ferme sa poignée de
  l'`Endpoint`** : les appelants reçoivent `PeerClosed` (1.6 cas b) au
  lieu d'attendre toujours.

### Mort de `devmgr` (R4)

- `init` relance `devmgr` (1.7). Exigence : **aucun pilote orphelin**.
  N8 donne « `process_kill` d'un processus tue aussi ses descendants » ;
  la **mort spontanée** (faute) d'un processus tue-t-elle aussi ses
  descendants ? La référence dit « démontage par pas, descendants tués un
  par unité » pour `process_kill` seulement : **à confirmer en 1.5** (écart
  E8). Décision : le scénario `devmgr-restart` tue `devmgr` par une faute
  (fonctionnalité `test-devmgr-fault`), pas par `process_kill`, pour
  éprouver le cas difficile.
- Au démarrage, **avant toute énumération utile**, `devmgr` applique
  `quiesce` à **toute fonction dont le bus-mastering est levé** (R4) :
  même si un pilote survivait, son périphérique est arrêté.

### Versionnage (E2 §7.3)

- `hello` obligatoire ; majeures différentes → `Incompatible` ; mineure
  du serveur plus petite que voulue → le client désactive la fonction.
  Fonctionnalité de test `test-proto-major-2` du client de test.

### Fonctionnalités de test

- `test-fault-at=<n>` (pilote) : faute (écriture à l'adresse 0) à la
  n-ième requête.
- `test-fault-always` (pilote) : faute à la première requête.
- `test-devmgr-fault` (`devmgr`) : faute après le premier `ready`.
- `test-keep-window` (client) : garde l'ancienne projection après
  `Restarted` et vérifie qu'elle ne contient que des zéros ou ses propres
  données, puis y écrit un motif que le nouveau pilote ne doit jamais
  lire comme en-tête.

## Interfaces

- Appels système en plus de 2.3 : `process_kill` (24), `process_status`
  (25), `memory_unmap` (13) (client), `handle_close` (1).
- `silex-devmgr` : `fn quiesce<C: ConfigSpace, V: VirtioCommon>(…) ->
  Result<Quiesced, QuiesceError>` ; machine à états `Ready → Restarting
  → Starting`, `→ Failed`.

## Sortie série attendue

Scénario `blk-restart` (faute à la 500e requête) :

```
blk-test: 499 reads ok
devmgr: virtio-blk crashed (page fault)
devmgr: 00:03.0 quiesced in <t> us
devmgr: virtio-blk restarted (1)
virtio-blk: 64 MiB, 512-byte blocks, 4 queues, flush
blk-test: session restarted, read replayed
blk-test: 1000 reads ok
measure: driver-restart <t> us
```

`blk-give-up` : quatre `crashed` en 10 s puis `devmgr: virtio-blk
failed, giving up` et `blk-test: peer closed ok`.

## Preuves

> Ajouté le 2026-12-11 (pilotes hors du noyau, [placement des
> pilotes](../../design/placement-des-pilotes.md)) : la relance couvre
> aussi les **anneaux** de `silex-proto-block` (2.3) — à la relance, les
> entrées en vol reçoivent `Restarted` et la bibliothèque cliente les
> resoumet ; K-A1 est remesuré avec la bibliothèque cliente et, s'il
> n'est pas tenu en 2.3, l'anneau est profilé ici (chemins rapides 2 à 5
> du dossier, un à la fois, mesurés avant et après).

- **Hôte et Miri** : `quiesce` contre un `ConfigSpace` simulé (avec et
  sans FLR, FLR qui ne revient pas, `device_status` qui ne relit jamais
  0 → `QuiesceError`, fonction marquée `Failed`, jamais relancée) ;
  machine à états de `devmgr` avec un double du noyau (fins, échéances,
  ordre « arrêt avant relance » vérifié comme invariant à chaque pas) ;
  bibliothèque cliente : matrice {méthode} × {`PeerClosed`, `Restarted`,
  succès au rejeu, échec au rejeu} → aucun `write` rejoué.
- **Modèle** (`basalte-interleave`) : relance concurrente d'un appel client
  et de la mort du pilote (fil client, fil `devmgr`, fil pilote) — aucune
  réponse `Ok` à une requête qu'aucun pilote vivant n'a exécutée.
- **Scénarios QEMU** :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `blk-restart` (nouveau ; `-smp 1` et `-smp 4`) | relance, rejeu d'une lecture, 1 000 lectures justes ; mesure < 100 ms | client recâblé ou erreur visible → `FAILED` ; lecture rejouée fausse → somme |
| `blk-restart-write` (nouveau) | faute pendant une écriture : le client reçoit `Restarted`, l'écriture n'est pas rejouée ; écritures confirmées par `flush` présentes dans l'image | écriture rejouée (compteur côté `xtask` sur l'image) ou donnée engagée perdue → `FAILED` |
| `blk-give-up` (nouveau) | abandon et `PeerClosed` | attente infinie → délai ; relance au-delà de la politique → `FAILED` |
| `proto-version` (nouveau) | `Incompatible` | toute autre réponse |
| `devmgr-restart` (nouveau) | `devmgr` en faute : pilotes morts, fonctions arrêtées au redémarrage, `blk-test` reprend | ligne `quiesced` absente pour une fonction active, ou pilote vivant après la mort de `devmgr` (`xtask` compte les processus par `system_stats`) → `FAILED` |
| `stale-window` (nouveau) | une projection périmée ne voit ni ne casse rien | lecture d'un en-tête ou corruption d'une requête → `FAILED` |

## Tâches

1. `quiesce` (logique, simulateur, FLR et repli virtio) ; sauvegarde et
   restauration de la configuration.
2. Machine à états complète de `devmgr` (relance, abandon, fermeture de
   l'`Endpoint`), invariant « arrêt avant relance ».
3. Remise à zéro de la part DMA (zone privée, zone des fenêtres) ; règle
   `xtask` « un client par classe à pilote unique ».
4. Sessions : génération dans le numéro, « dernière gagne », `Restarted`.
5. Bibliothèque cliente `block` (rejeu idempotent seulement) ;
   `blk-restart`, `blk-restart-write`, `blk-give-up`, `proto-version`.
6. Mort de `devmgr` : vérification de E8 (avec l'écrivain du noyau),
   arrêt des fonctions actives au démarrage ; `devmgr-restart`.
7. `stale-window` ; mesure de la relance.
8. Manuel (administrateur : politique `restart`, lignes `crashed`,
   `quiesced`, `giving up` ; développeur : contrat de relance d'un pilote
   et d'une bibliothèque cliente), README, E2 amendée (`quiesce`, FLR,
   règle d'un client par classe), version 0.12.0.

## Laissé aux jalons suivants

- `memory_revoke` (E3) : étape 3, quand `blocksvc` voudra plusieurs
  fenêtres (Q3).
- Délai de grâce avant `process_kill` d'un pilote muet configurable :
  non prévu.
- Traduction DMA : un pilote compromis garde l'accès à toute la mémoire
  jusqu'à 2.5.

## À vérifier

- Mort spontanée d'un processus = mort de ses descendants (E8) : dans le
  code de 1.5 (`exit.rs`, démontage) ; la référence ne le dit que pour
  `process_kill`.
- FLR : bit 28 de « Device Capabilities », bit 15 de « Device Control »,
  attente de 100 ms : PCIe Base Specification 6.x, 6.6.2 et 7.5.3 ;
  non sourcé ici.
- `virtio_blk_reset` de QEMU attend la fin des requêtes en cours et ne
  jette pas le cache d'écriture de l'hôte (non relu).
- Le FLR de QEMU sur `virtio-pci` remet `device_status` à 0 (relu :
  `pcie_cap_flr_write_config` appelé ; effet non relu).
