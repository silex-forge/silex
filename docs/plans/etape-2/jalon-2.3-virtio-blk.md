# Jalon 2.3 — modèle de pilote, transport virtio, `virtio-blk`

**Objectif :** `devmgr` associe une fonction PCI à un pilote d'après le
manifeste, lui prépare des capacités minimales (BAR utiles, part DMA,
vecteurs MSI-X déjà routés, `Endpoint`, session PCI), le lance et le
publie au registre ; le pilote `virtio-blk` initialise son périphérique
dans l'ordre de la spécification, sert un disque avec **un fil par file
virtio**, chaque fil épinglé au cœur de son vecteur ; un client de test
lit, écrit et vérifie un disque de 64 Mio, puis huit lecteurs en
parallèle sous `-smp 8`.

**Conception :** E2 §3.3, §5.3, §5.4, §6.1, §6.2, §6.4, §6.5, §7.1 à
§7.5, §8, §9, §12, §15.3, §16 ; CE 4.2 (MSI-X par `devmgr`), 4.3
(messages) ; README §5 (multi-fil), §7 (N2, N3, N4, N8, N14, N18, N19) ;
plans 1.6 (messages, `interrupt_bind`), 1.7 (lanceur d'`init`), 1.8
(interruptions dirigées, `process_set_cpus`).

**Version livrée :** 0.11.0 ; tâche k → 0.10.k (k = 1 à 11), tâche 12 →
0.11.0.

**Taille (lignes hors tests) :** `silex-virtio` < 1 500, `virtio-blk`
< 800 (E2 §16) ; `silex-ipc` < 400 ; protocoles `pci` + `registry` +
`block` < 600 ; `rt` minimal < 700 ; `silex-spawn` (extrait) < 500 ;
`devmgr` < 1 200 au total ; noyau : 0 ligne si E2 (affinité par fil) est
livrée en 1.8, sinon ≤ 60 (ajout au plan 1.8 recommandé, voir
[`etape-2-ecarts-noyau.md`](../../design/etape-2-ecarts-noyau.md)).

## Ce que les jalons suivants attendent de ce jalon

- Le **modèle de pilote** complet : manifeste, lancement, convention des
  indices de capacités, session PCI, annonce `ready`, registre `open`.
  2.6 et 2.7 n'ajoutent qu'une entrée de manifeste et un binaire.
- `silex-virtio` : découverte, initialisation, files scindées, récolte
  validée, périphérique simulé (hôte) avec mode menteur — repris tel quel
  par `virtio-gpu` et `virtio-input`.
- `silex-ipc::interface!` et les protocoles `pci`, `registry`, `block`
  version 1.0, que `blocksvc` (étape 3) emploie sans changement.
- `rt` minimal (fils, verrous, accès aux fenêtres et aux registres) que
  l'étape 3 (jalon 3.1) complète sans le casser (Q5).
- La partition fixe de la part DMA (zone privée / zone des fenêtres) sur
  laquelle 2.4 s'appuie pour la relance (E3, Q3).

## Contraintes générales

Règles communes de [`00-decoupage.md`](00-decoupage.md). En plus :

- **Le pilote ne touche jamais** : l'ECAM, la table MSI-X, la PBA, une
  autre fonction, une racine. Il n'a `MANAGE` sur rien qu'il n'a pas
  créé (E2 §3.3).
- **Aucune adresse physique ne sort du pilote** (E2 §7.5, §14).
- **Copier puis valider** pour tout ce qui vient du client (message,
  fenêtre) et du périphérique (anneau utilisé, configuration, octet
  d'état).
- **Pas d'allocation dans le chemin d'une requête** : descripteurs,
  en-têtes et états sont préalloués par file.
- **Règle d'attente vers le bas** (E2 §7.4) : un fil de service ne bloque
  que sur l'interruption de sa propre file, avec échéance.

## Repris de l'étape 1

- 1.6 : `call` n'a pas d'échéance ; un pilote muet bloque son client
  jusqu'à ce que `devmgr` le tue (échéance de requête côté pilote, plus
  bas, et surveillance `devmgr` en 2.4).
- 1.7 : le lanceur d'`init` est « écrit pour être extrait tel quel dans
  `silex-spawn` » ; ce jalon fait l'extraction et `init` l'emploie
  ensuite (une seule copie, DRY).
- 1.8 : `interrupt_create(root, cpu)` pour tout cœur en service ;
  `process_set_cpus` pour le processus. **L'affinité par fil n'existe
  pas** (écart E2) : voir « Fils et cœurs ».

## Décisions

### Manifeste des pilotes (entrée livrée)

```
[virtio-blk]
match = pci 1af4:1042
binary = virtio-blk
class = block
dma = 4M
vectors = 5          # 1 configuration + 4 files au plus
quota = 2M
threads = 5          # 1 contrôle + 4 service au plus
restart = 3/10s
```

- `threads` est **ajouté** au format d'E2 §6.1 : le quota de fils
  borne `n` (E2 §6.5) et la taille des piles est débitée au quota de
  pages. `xtask` refuse `threads < 2` et `vectors < threads`.
- Correspondance exacte `1af4:1042` (virtio moderne : `0x1040 + 2` —
  spécification virtio 1.2, 4.1.2, relue le 2026-12-09) ; les
  identifiants transitionnels ne sont pas pris (E2 §6.1).
- QEMU (`xtask`) : `-drive if=none,id=blk0,format=raw,file=<target>/blk.img,cache=writeback`
  `-device virtio-blk-pci,drive=blk0,disable-legacy=on,num-queues=4`
  (`num-queues` : propriété de `hw/block/virtio-blk.c`, relue ; taille
  de file par défaut 256, même source).

### Convention des capacités d'un pilote

`devmgr` installe les poignées dans cet ordre (convention de 1.7 : indices
2, 3, …), et la méthode `info` de la session PCI rend la carte complète,
pour qu'aucun pilote ne devine :

| Indice | Capacité | Droits |
|---|---|---|
| 2 | `Endpoint` de service | `RECEIVE` |
| 3 | session PCI (`Endpoint` de `devmgr`, étiquette = numéro de fonction) | `SEND` |
| 4 | part DMA | `READ`, `WRITE`, `MAP`, `DMA`, `DUPLICATE` |
| 5 … | une `Memory` par **plage utile** de chaque BAR mémoire, `UC` | `READ`, `WRITE`, `MAP` |
| suivants | une `Interrupt` par vecteur | `RECEIVE` |

- `DUPLICATE` sur la part DMA est **ajouté** à E2 §3.3 et §6.2 : il faut
  `DUPLICATE` pour dériver la fenêtre d'une session (référence du manuel :
  `DUPLICATE` « copier la poignée ; dériver une `Memory` »). La fenêtre
  dérivée reçoit `READ | WRITE | MAP | TRANSFER`, **sans `DMA` ni
  `DUPLICATE`** ; il faut donc que la part porte aussi `TRANSFER`, sinon
  la dérivée ne peut pas l'avoir : la part reçoit `TRANSFER` (Q4). Sans
  `MANAGE` : le pilote ne détruit pas sa part.
- **Plages utiles d'un BAR** : `devmgr` ne transmet que les pages qui
  contiennent une structure annoncée par une capacité virtio (types 1,
  2, 4 ; le type 3, ISR, n'est pas utilisé, E2 §8.1) ; jamais les pages
  de la table MSI-X ni de la PBA. Sous QEMU, les structures sont sur des
  pages distinctes du BAR moderne (commune `0x0`, ISR `0x1000`,
  périphérique `0x2000`, notification `0x3000`, dans
  `hw/virtio/virtio-pci.c`, relu) et la table MSI-X est dans un autre BAR
  (BAR 1, ou 4 pour `virtio-vga`) : le pilote reçoit trois `Memory`.
  Raison : moindre privilège à la page près. Coût : trois poignées au
  lieu d'une.

### Session PCI (`silex-proto-pci`, version 1.0, identifiant `b"SPCI"`)

| N° | Méthode | Requête | Réponse |
|---|---|---|---|
| 0 | `hello` | `protocol_id`, `major`, `minor` | idem du serveur, ou `Incompatible` |
| 1 | `info` | — | `vendor`, `device`, `class`, `revision`, `subsystem` ; liste des BAR (taille, 64 bits, préchargeable) ; carte des capacités installées (`kind`, indice, BAR, décalage dans le BAR, pages) ; vecteurs (`indice`, `cpu`, rôle `config`/`queue`) |
| 2 | `vendor_caps` | curseur | jusqu'à 240 octets bruts des capacités `0x09` (copie, E2 §5.4) |
| 3 | `config_read` | `offset`, `len ∈ {1,2,4}` | valeur ; `offset + len ≤ 4096`, aligné sur `len` |
| 4 | `bus_master` | `on: bool` | — |
| 5 | `ready` | `status: Ready | Failed(code)` | — ; état `Starting → Ready | Failed` (E2 §12) |

- `info` tient en un message de 256 octets pour 6 BAR, 8 entrées de carte
  et 16 vecteurs ; au-delà, `Incompatible` à la construction de la table
  (`xtask` refuse `vectors > 16`).
- Aucune écriture libre de l'espace de configuration (E2 §5.4).

### MSI-X par `devmgr`

Pour chaque fonction lancée, dans le fil de contrôle (séquentiel par
choix) :

1. `vectors_given = min(manifeste.vectors, taille de table MSI-X)` ;
   `n = vectors_given − 1` vecteurs de file, au plus `|masque de
   cœurs de devmgr|` ; le vecteur 0 (configuration) va au cœur 0, le
   vecteur de file `i` au cœur `cpus[i mod |cpus|]`.
2. `interrupt_create(root, cpu)` (60) puis `interrupt_msi_message` (63)
   pour chacun.
3. Registre de contrôle MSI-X : `Function Mask` (bit 14) levé, `Enable`
   (bit 15) levé ; écriture des entrées (adresse basse, haute, donnée,
   contrôle de vecteur avec le masque levé), relecture et comparaison ;
   démasquage de chaque entrée ; `Function Mask` baissé ; INTx coupé (bit
   10 du registre de commande). Raison de l'ordre : aucune interruption
   ne part d'une entrée à moitié écrite (à vérifier dans PCI 3.0, 6.8.2).
4. La table reste projetée chez `devmgr` (page `UC`), pour la remise à
   zéro en 2.4.

### Fils et cœurs (multi-fil)

- **Fil de contrôle** (fil 0) du pilote : initialise le périphérique,
  puis attend (`wait`) une `Notification` privée liée au vecteur de
  configuration (`interrupt_bind`, bit 0) avec une échéance de 1 s ; à
  chaque réveil, relit `device_status` : `DEVICE_NEEDS_RESET` (64) →
  `exit(2)`. Il est seul à écrire la table des sessions.
- **Fils de service** `1..=n` : chacun **possède** une file virtio, ses
  descripteurs, sa zone d'en-têtes et une `Notification` privée liée à
  **son** vecteur. Tous font `reply_receive` sur l'`Endpoint` de
  service (N19 : plusieurs receveurs, réponse par le fil receveur).
  Requête → validation → soumission sur sa file → `wait(notif_i,
  échéance)` → `interrupt_ack` → récolte → réponse.
- **Amendement d'E2 §8.3** : « le pilote attend son `Endpoint`, auquel
  ses `Notification` d'interruption sont liées » ne vaut que pour un
  pilote à un fil. Avec `n` fils sur un même `Endpoint`, une notification
  liée réveillerait **un receveur quelconque** (ordre d'arrivée, N19),
  pas le propriétaire de la file. Décision : notifications **non liées**,
  une par fil, attendues par `wait` pendant la requête (attente vers le
  bas). Coût : aucun appel de plus ; un fil ne peut pas recevoir un
  message pendant qu'il attend son périphérique — c'est voulu (une
  requête en vol par fil, E2 §9.2). Q2.
- **Épinglage** : le fil `i` doit tourner sur le cœur visé par son
  vecteur (E2 §5.3, §6.5) ; or `process_set_cpus` (N14) est **par
  processus**. Décision : `ThreadSpec` version 2 porte un masque de
  cœurs ⊆ celui du processus (écart E2, à livrer dans 1.8). **Repli si
  E2 n'est pas livré** : fils non épinglés ; les vecteurs restent
  répartis ; le réveil traverse une IPI de replanification (coût
  mesuré et consigné, pas de changement de protocole).
- `n = min(num_queues offert, vectors_given − 1, threads − 1, |cœurs|)`,
  au moins 1 ; sans `VIRTIO_BLK_F_MQ`, `n = 1`.

### Modèle d'exécution (E2 §6.5, précisé)

| Composant | Fils | État partagé et protection | Séquentiel par choix | Un cœur | Tests de concurrence |
|---|---|---|---|---|---|
| `devmgr` | 1 contrôle + 2 lecteurs du registre | instantané du registre publié par échange atomique de pointeur (`AtomicPtr` + compte de lecteurs par époque) ; seul le contrôle écrit | énumération, MSI-X, lancement, relance | identique | modèle `basalte-interleave` de la publication (lecteur ne voit jamais un instantané libéré) + variante fausse rejetée |
| `virtio-blk` | 1 contrôle + `n` service | table des sessions : `RwLock` (`rt`, sur N18), écrite à `open` seulement ; rien d'autre | rien | `n = 1`, même code | modèle du `RwLock` (`basalte-interleave`, SC et TSO) ; scénario `blk-parallel` |
| `blk-test` | 1 ou 8 | aucun (zones disjointes de la fenêtre) | — | — | sommes de contrôle |

### Transport virtio (`silex-virtio`)

- **Trait d'accès** `Regs` (lecture/écriture 8, 16, 32, 64 bits à un
  décalage d'une plage) ; réel dans `rt::mmio` (volatile, `UC`) ; simulé
  dans `silex-virtio::sim` (dépendance de développement).
- **Découverte** : capacités `0x09` lues par `vendor_caps` ; types 1 à 5
  (spécification 1.2, 4.1.4 : `COMMON_CFG` 1, `NOTIFY_CFG` 2, `ISR_CFG`
  3, `DEVICE_CFG` 4, `PCI_CFG` 5 — relu) ; chaque structure validée
  (BAR reçu, `offset + length` dans la plage reçue, longueurs minimales :
  commune ≥ 56 octets, à vérifier) ; `notify_off_multiplier` multiple de
  2 (ou 0).
- **Initialisation** (E2 §8.2, spécification 1.2, 3.1.1) : écriture de 0
  dans `device_status`, puis **attente de relire 0** (« the driver MUST
  wait for a read of device_status to return 0 before reinitializing the
  device », relu) avec échéance 100 ms, sondage toutes les 1 ms par
  `wait` d'échéance… la résolution de N4 est le battement (10 ms) :
  sondage par `thread_yield` + `clock_now` (E5, non bloquant). Puis
  `ACKNOWLEDGE` (1), `DRIVER` (2), lecture des fonctionnalités, écriture
  du sous-ensemble, `FEATURES_OK` (8), relecture, files, `msix_config`,
  `DRIVER_OK` (4) (valeurs relues dans la spécification 1.2, 2.1).
- **Fonctionnalités** : `VIRTIO_F_VERSION_1` (32) exigé ;
  `VIRTIO_F_ACCESS_PLATFORM` (33) refusé à ce jalon — QEMU ne l'offre que
  si `iommu_platform=on` (propriété à `false` par défaut,
  `include/hw/virtio/virtio.h`, relu) ; un périphérique qui l'offre est
  refusé avec `virtio: requires ACCESS_PLATFORM` (accepté en 2.5).
  `RING_PACKED` (34), `EVENT_IDX` (29 — nom exact `VIRTIO_F_EVENT_IDX`,
  relu), `INDIRECT_DESC` (28), `NOTIFICATION_DATA` (38) : non pris. Le
  pilote **n'accepte jamais** un bit non offert (spécification 1.2, 6.1,
  relu).
- **Files scindées** : tailles et alignements (descripteurs 16 × taille
  alignés sur 16 ; anneau disponible 6 + 2 × taille, 2 ; anneau utilisé 6
  + 8 × taille, 4 — spécification 1.2, 2.7, relu) ; taille choisie = min
  (64, offerte), puissance de deux. `queue_msix_vector` écrit puis
  **relu** : `0xFFFF` (`VIRTIO_MSI_NO_VECTOR`, relu) relu → échec
  d'allocation du vecteur par le périphérique → `exit(2)`.
- **Récolte validée** : la crate tient pour chaque tête de chaîne en vol
  sa longueur inscriptible ; une entrée utilisée dont `id ≥ taille`,
  `id` non en vol, ou `len > inscriptible` → `DeviceError::BadUsed` →
  `exit(2)`. L'indice `used.idx` n'avance jamais de plus que le nombre en
  vol (sinon `BadUsed`). Publication : écriture des descripteurs, de
  l'entrée de l'anneau disponible, **barrière d'écriture** (`Release` ;
  sur x86 une barrière du compilateur suffit pour la mémoire WB, à
  vérifier contre le modèle TSO du plan 1.6), `avail.idx`, puis écriture
  de notification **après** (`mfence` non exigé en TSO : à prouver par
  modèle).

### `virtio-blk`

- **Fonctionnalités acceptées si offertes** : `SEG_MAX` (2), `RO` (5),
  `BLK_SIZE` (6), `FLUSH` (9), `MQ` (12) ; refusées : `DISCARD` (13),
  `WRITE_ZEROES` (14), `CONFIG_WCE` (11) (numéros relus dans la
  spécification 1.2, 5.2.3).
- **Requête** : en-tête `{ type: le32, reserved: le32, sector: le64 }`,
  données, octet d'état (structure relue) ; types `IN` 0, `OUT` 1,
  `FLUSH` 4, `GET_ID` 8 ; états `OK` 0, `IOERR` 1, `UNSUPP` 2 (relus).
  Un état autre → mensonge du périphérique → `exit(2)`.
- **Disposition de la part DMA (4 Mio), fixe, dans `silex-proto-block`**
  (constantes vérifiées à la compilation) :

| Plage | Contenu | Partagée ? |
|---|---|---|
| `0 .. 64 Kio` | par file (4 au plus) : descripteurs, anneaux, 64 en-têtes de 16 octets, 64 octets d'état | jamais |
| `64 Kio .. 2 Mio` | réservé (`GET_ID`, tampons internes) | jamais |
| `2 Mio .. 4 Mio` | **zone des fenêtres** : la fenêtre d'une session y est toujours dérivée | avec le client de la session |

  Raison : l'en-tête et l'octet d'état, que le périphérique lit et écrit,
  ne sont **jamais** dans une mémoire que le client peut modifier ; une
  projection périmée d'un ancien client (N9) ne peut atteindre que la
  zone des fenêtres, jamais un anneau (E3, Q3). Coût : 2 Mio réservés
  pour une seule fenêtre.
- **Validation d'une requête** (dans cet ordre, sur une copie locale) :
  session connue (sinon `Restarted`, E2 §6.3) ; `1 ≤ segments ≤ min(8,
  seg_max)` ; pour chaque segment `blocks ≥ 1`, `blocks × 512 ≤ 1 Mio`,
  `offset % 512 == 0`, `offset + blocks × 512 ≤ fenêtre` (arithmétique
  vérifiée, `checked_*`) ; `lba + blocks ≤ capacité` ; pas d'écriture si
  `RO`. Toute erreur → réponse d'erreur, rien n'est soumis.
- **Échéance de requête** : 5 s (`wait`), au-delà le fil écrit
  `virtio-blk: queue <i> timeout` et le pilote sort avec 2 (le
  périphérique sera remis à zéro par `devmgr`, 2.4).
- **Flush sans `VIRTIO_BLK_F_FLUSH`** : la spécification dit que le
  périphérique « MAY also commit writes … before reporting their
  completion », « not an absolute requirement » (1.2, 5.2.6.4, relu).
  **Décision (amende E2 §9.1)** : `flush` répond `NotDurable` au lieu
  d'un succès ; `info` annonce `durable_flush: false`. Raison : stabilité
  et honnêteté envers `blocksvc` (étape 3), qui ne peut pas promettre
  qu'un fichier est écrit. `xtask` offre toujours `FLUSH`. Q9.

### Protocole `silex-proto-block` (version 1.0, identifiant `b"BLCK"`)

| N° | Méthode | Requête (corps) | Réponse | Poignées |
|---|---|---|---|---|
| 0 | `hello` | id, major, minor | id, major, minor | — |
| 1 | `open` | `window_bytes: u32` (multiple de 4 Kio, ≤ 2 Mio) | `session: u64`, `block_size: u32` (512), `blocks: u64`, `read_only: bool`, `durable_flush: bool` | réponse : fenêtre `Memory` (`READ`, `WRITE`, `MAP` ; `TRANSFER` retiré par le masque de la case du message, plan 1.6) |
| 2 | `read` | `session: u64`, `count: u8`, `count × { lba: u64, blocks: u32, offset: u32 }` | `blocks_done: u32` | — |
| 3 | `write` | idem | idem | — |
| 4 | `flush` | `session: u64` | — | — |
| 5 | `info` | — | `id: [u8; 20]` (`GET_ID`), `blocks`, `read_only` | — |

Erreurs (mot 0 de la réponse) : `0 Ok`, `1 Incompatible`, `2 BadMessage`,
`3 Restarted`, `4 OutOfRange`, `5 ReadOnly`, `6 Device` (`IOERR`), `7
Unsupported`, `8 NotDurable`, `9 Busy`. Taille : 8 + 1 + 8 × 16 = 137
octets au plus pour `read` (< 256).

> **Amendé le 2026-12-11 — anneaux et lots dès la conception** (pilotes
> hors du noyau : décidé par le propriétaire ; anneaux exigés dès 1.0 :
> décidé par le contrôleur ; justification : [placement des
> pilotes](../../design/placement-des-pilotes.md)). Méthode de plus dans
> la version 1.0 :
>
> | N° | Méthode | Requête (corps) | Réponse | Poignées |
> |---|---|---|---|---|
> | 6 | `open_rings` | `session: u64`, `depth: u16` (puissance de 2, ≤ 256) | `sq_offset: u32`, `cq_offset: u32` dans la fenêtre | réponse : `Notification` de soumission (client → pilote) ; requête : `Notification` de complétion (pilote → client) |
>
> Entrée de soumission (32 octets) : `op: u8` (`Read`, `Write`, `Flush`),
> `lba: u64`, `blocks: u32`, `offset: u32` (dans la fenêtre), `token: u64` ;
> complétion (16 octets) : `token: u64`, `status: u16` (mêmes codes
> d'erreur), `blocks_done: u32`. Disposition des anneaux par `silex-ring`
> (indices de producteur et de consommateur, `Release`/`Acquire`) ; le
> producteur ne signale que si l'anneau était vide (notification par lot).
> Le pilote valide **chaque** entrée comme un `read` (segment dans la
> fenêtre, `lba + blocs ≤ taille`, lecture seule) ; une entrée invalide
> reçoit sa complétion d'erreur, jamais une soumission. Coût : `silex-ring`
> avance de 2.7 à 2.3 et la tâche 4 grossit ; gain : `blocksvc` (3.2) naît
> sur les anneaux, sans mineure de rattrapage.

### `silex-ipc::interface!`

- Macro déclarative (E2 §7.1) ; pour chaque méthode : numéro, corps de
  requête et de réponse (champs typés à largeur fixe), poignées attendues
  (type, droits minimaux). Génère : `Client` (méthodes typées sur une
  poignée `SEND`), `trait Server`, `dispatch(&mut impl Server, msg) ->
  Reply`. Le décodage refuse longueur trop courte, trop longue, booléen
  ≠ 0/1, énumération hors domaine, nombre de poignées différent,
  poignée dont `handle_info` ne donne pas le type ou les droits →
  `BadMessage`, poignées fermées.
- `hello` est implicite et obligatoire : avant lui, toute méthode répond
  `Incompatible` (E2 §7.3).

### Registre (`silex-proto-registry`, version 1.0, `b"SREG"`)

- `hello`, `list(cursor)` (8 entrées au plus : classe, indice, nom,
  état), `open(class, index)` (E2 §6.4) ; `NotReady` tant qu'un pilote
  n'a pas annoncé `ready`, échéance de 2 s.
- **Étiquette** = masque de classes (bit 0 `block`, 1 `display`, 2
  `input`, 3 `audio-in`, 4 `camera`, 5 `net`), fabriquée par `init` d'après
  son manifeste : genre de capacité `registry:<classes>` **avancé de
  l'étape 3 à ce jalon** (1.7 ne le connaît pas) — écart E6, outillage.
- `open` rend une poignée `SEND` (sans `TRANSFER` : un client ne
  redistribue pas un pilote) dupliquée par `devmgr` depuis l'`Endpoint`
  qu'il garde.

### Lancement (E2 §6.2, `silex-spawn`)

`devmgr` : `endpoint_create` (garde la poignée complète) ; dérivations
(BAR, part DMA) ; vecteurs (ci-dessus) ; `handle_duplicate` étiqueté de
son propre `Endpoint` (session PCI) ; `process_create(quota, BAND_SERVICES,
notif_fin, 1 << slot)` ; `process_set_cpus` ; `silex-spawn` (ELF depuis
l'image, segments débités à l'enfant, pile, tampon de messages) ;
`process_grant` dans l'ordre de la convention ; `process_start`. État
`Starting` ; échéance `ready` 2 s.

## Interfaces — appels système utilisés

| Qui | Appels (numéros) |
|---|---|
| `devmgr` | `endpoint_create` (40), `handle_duplicate` (2), `memory_derive` (11), `memory_map` (12), `process_create` (20), `process_grant` (21), `process_start` (22), `process_set_cpus` (27), `thread_create` (28), `interrupt_create` (60), `interrupt_msi_message` (63), `receive`/`reply_receive` (43/45), `wait` (53), `clock_now` (70) |
| pilote | `memory_map` (12), `memory_derive` (11), `memory_physical` (15), `thread_create` (28), `notification_create` (50), `interrupt_bind` (61), `interrupt_ack` (62), `wait` (53), `reply_receive` (45), `call` (42, vers la session PCI), `futex_wait`/`futex_wake` (55/56), `clock_now` (70), `process_exit` (23) |
| client | `call` (42), `memory_map` (12), `handle_info` (3) |

## Sortie série attendue

```
pci: 00:03.0 1af4:1042 block virtio-blk
devmgr: virtio-blk 00:03.0 started (5 vectors, 4 queues)
virtio-blk: 64 MiB, 512-byte blocks, 4 queues, flush
devmgr: virtio-blk ready in <t> us
blk-test: 1000 reads ok
blk-test: 100 writes ok
blk-test: flush ok
measure: blk-read-4k <n> ns (median of 10000)
```

Scénario `blk-parallel` : `blk-test: 8 readers, 8000 reads ok, <x> MB/s`.

## Preuves

- **Hôte et Miri** : `silex-virtio` contre `sim::Device` (un
  périphérique virtio-blk simulé qui exécute vraiment les requêtes sur un
  disque en mémoire) — initialisation conforme (ordre des écritures
  d'état vérifié par le simulateur), refus de `FEATURES_OK` relu à 0,
  `ACCESS_PLATFORM` exigé, `queue_size` 0, vecteur refusé (`0xFFFF`) ;
  récolte : `id` hors table, `id` déjà libre, `len` trop grand, `used.idx`
  qui saute → `BadUsed`, jamais de corruption de la liste libre ;
  `silex-proto-block` : validation de chaque champ ; disposition de la
  part (constantes) ; `silex-ipc` : aller-retour de chaque type, refus.
- **Mode menteur du simulateur, fuzzé** : à chaque pas, le simulateur
  peut rendre un `id`, une `len`, un `used.idx`, un état, un octet de
  configuration (`capacity`, `num_queues`, `seg_max`) tirés au hasard ;
  propriété : le pilote **ou bien** rend des données justes, **ou bien**
  sort en `DeviceError`, jamais d'accès hors de la part DMA (le
  simulateur vérifie chaque adresse de descripteur), jamais de panique.
  10⁵ cas.
- **Fuzzing des requêtes clientes** : corps de 0 à 256 octets aléatoires
  et mutations de requêtes valides → `BadMessage` ou réponse correcte ;
  jamais de soumission hors fenêtre ou hors disque.
- **Modèles** (`basalte-interleave`, SC et TSO, variante fausse rejetée) :
  publication producteur → périphérique (descripteurs avant `avail.idx`) ;
  `RwLock` de `rt` ; instantané du registre de `devmgr`.
- **Scénarios QEMU** :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `blk` (nouveau ; KVM et TCG) | E2 §9.3 : lectures au hasard (graine fixe) comparées au motif `n mod 251`, écritures relues, `flush` ; `xtask` relit l'image après l'arrêt | octet faux → `FAILED` avec le secteur ; écriture absente de l'image → `FAILED` |
| `blk-parallel` (nouveau ; `-smp 8`, puis `-smp 1`) | 8 fils clients, zones disjointes, sommes justes ; débit publié | réponse au mauvais fil (N19) ou mélange de files → somme fausse |
| `msix-routing` (nouveau ; `-smp 4`) | chaque fil de file reçoit son interruption sur son cœur (`rdtscp`, `IA32_TSC_AUX` posé en 1.8) : `virtio-blk: queue <i> irq on cpu <c>` | vecteur mal dirigé → cœur différent de celui annoncé par `info` → `FAILED` |
| `blk-hostile` (nouveau ; fonctionnalité `test-lying-used` du pilote : la récolte reçoit un `id` hors table à la 10e requête) | le pilote sort en échec proprement | panique, corruption ou réponse `Ok` → `FAILED` |
| `blk-bad-client` (nouveau) | un client envoie fenêtre trop grande, segment hors fenêtre, `lba` hors disque, 9 segments, corps tronqué, poignée de mauvais type | une seule réponse autre que l'erreur attendue → `FAILED` |
| `pci` (modifié) | `virtio-blk` listé avec son pilote | liste figée |
| `blk-rings` (nouveau, 2026-12-11 ; `-smp 4`) | lectures et écritures par les anneaux (profondeur 64, lots de 32), comparées au motif ; une entrée hors fenêtre reçoit `OutOfRange` sans être soumise | complétion perdue ou dupliquée → jeton manquant → `FAILED` ; soumission hors fenêtre → le simulateur la signale |
| `blk-solo` (nouveau, 2026-12-11 ; fonctionnalité `test-solo` du pilote) | mode « **pilote seul** » : la même charge, bouclée dans le pilote sans message ; publie la base de comparaison de K-A1 et K-A2 | — (mesure) |

**Critères de mesure (K-A1, K-A2)** — seuils du [placement des
pilotes](../../design/placement-des-pilotes.md) §4.1, repris dans E2 §16 :
K-A1, lecture 4 Kio QD1 client de test → pilote : surcoût des traversées
(client − pilote seul) ≤ 10 µs **et** ≤ 25 % du total ; K-A2,
séquentiel 128 Kio (`blk-parallel`) : ≥ 90 % du débit du pilote seul et
> 200 Mo/s. Publiés par la série (`measure: ka1-overhead-ns <n>`, …) et
consignés au CHANGELOG avec le profil d'alimentation. Un seuil non tenu
ne bloque pas le jalon : il ouvre le travail indiqué dans E2 §16.

## Tâches

1. `rt` minimal : `thread::spawn` (pile avec page de garde, tampon de
   messages, TLS), `sync::{Mutex, RwLock}` sur N18, `mmio` (accès
   volatils), `window` (lecture par copie, accès atomiques) ; modèles du
   `RwLock` (tests d'abord).
2. `silex-spawn` extrait du lanceur d'`init` ; `init` l'emploie (aucun
   changement de comportement : scénarios de 1.7 inchangés).
3. `silex-ipc::interface!` ; tests d'aller-retour, refus, fuzzing du
   décodage.
4. Protocoles `pci`, `registry`, `block` (constantes, disposition de la
   part, erreurs) ; tests.
5. `silex-virtio` : découverte, initialisation, files, récolte ;
   `sim::Device` ; mode menteur fuzzé ; modèle de publication.
6. Écart E2 (si accepté en 1.8 : rien ici ; sinon repli) ; `devmgr` :
   MSI-X (ordre de programmation, relecture), convention des capacités,
   lancement par `silex-spawn`, session PCI (`hello`, `info`,
   `vendor_caps`, `config_read`, `bus_master`, `ready`).
7. `devmgr` : registre (`open`, `NotReady`, échéance 2 s), instantané et
   fils lecteurs, modèle ; manifeste d'`init` : genre `registry:<classes>`.
8. `virtio-blk` : fil de contrôle, un fil par file, validation,
   échéance, `GET_ID`, `flush` (`NotDurable`) ; `blk-test` ; `xtask` :
   image de 64 Mio au motif, relecture après l'arrêt ; scénario `blk`.
9. `blk-parallel`, `msix-routing` ; mesures (lecture 4 Kio, débit,
   démarrage du pilote).
9 bis. (2026-12-11) `silex-ring` (tests d'abord : modèle SC/TSO,
   indices qui débordent, anneau plein et vide) ; `open_rings` ;
   scénario `blk-rings` ; mode `test-solo` et scénario `blk-solo` ;
   mesures K-A1 et K-A2.
10. Fonctionnalité `test-lying-used`, scénarios `blk-hostile`,
    `blk-bad-client`.
11. Tailles mesurées (lignes, mémoire) et consignées.
12. Manuel (développeur : écrire un pilote — manifeste, convention des
    capacités, session PCI, modèle d'exécution, schéma d'une requête ;
    administrateur : lignes `devmgr:` et `virtio-blk:` ; référence :
    protocoles `pci`, `registry`, `block`, codes d'erreur), README, E2
    amendée (droits de la part, §8.3, §9.1 flush, `threads`,
    `registry:`), version 0.11.0.

## Laissé aux jalons suivants

- Relance, « la dernière session gagne » entre deux clients, `Restarted`,
  remise à zéro d'une fonction (2.4).
- ~~`silex-ring` (2.7 : premier consommateur)~~ — **ramené dans ce jalon
  le 2026-12-11** (anneaux exigés dès la conception, voir le protocole).
- `EVENT_IDX` du transport virtio : sur mesure seulement, après K-A1.
  L'anneau de soumission entre client et pilote n'est plus reporté.

## À vérifier

- QEMU `virtio-blk-pci` avec `cache=writeback` offre `VIRTIO_BLK_F_FLUSH`
  (non relu).
- Longueur minimale de la structure commune (56 octets en 1.2 avec
  `queue_notify_data` et `queue_reset` ? à relire, 4.1.4.3).
- Ordre « Function Mask, écriture, démasquage » de MSI-X : PCI Local Bus
  3.0, 6.8.2 ; non sourcé.
- Suffisance d'une barrière du compilateur avant `avail.idx` sur x86 en
  mémoire WB (spécification 1.2, 2.7.13 « memory barrier » ; SDM vol. 3A
  8.2) : à prouver par le modèle TSO, à citer.
- `IA32_TSC_AUX` posé au numéro du cœur en 1.8 (plan 1.8, « À vérifier »).
