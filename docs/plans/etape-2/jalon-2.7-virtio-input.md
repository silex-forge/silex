# Jalon 2.7 — `virtio-input`, anneaux partagés, démonstration de fin d'étape

**Objectif :** clavier et tablette de QEMU sont lus par deux instances
du pilote `virtio-input` ; les événements montent vers le client **par un
anneau en mémoire partagée et une notification** (règle d'attente vers le
bas), groupés par trame complète, horodatés ; un débordement est signalé,
jamais silencieux. La démonstration de fin d'étape montre la mire, un
carré par touche frappée et le curseur matériel qui suit le pointeur ;
toutes les mesures d'E2 §16 sont publiées.

**Conception :** E2 §11 (tout), §7.4, §7.5 (anneaux), §6.5 (ligne
`virtio-input`), §15.2 (aucune injection possible pour une application),
§16, §17 (injection), §18 (2.6 d'E2) ; README §7 (N4, N5) ; plans 2.2,
2.3, 2.6.

**Version livrée :** 0.15.0 (fin de l'étape 2) ; tâche k → 0.14.k
(k = 1 à 7), tâche 8 → 0.15.0.

**Taille :** `virtio-input` < 600 lignes (E2 §16) ; `silex-ring` < 300 ;
`silex-proto-input` < 250 ; `stage2-test` < 500 ; noyau : 0.

## Ce que les jalons suivants attendent de ce jalon

- `silex-ring` : anneau un producteur / un consommateur à entrées fixes,
  lecture par copie, prouvé par modèle — réutilisé par les tuyaux de
  `rt` (étape 3), le journal, le compositeur (étape 6).
- `silex-proto-input` 1.0 et sa bibliothèque cliente (relâchement de
  tout sur `overflow` ou relance) : console (étape 3), compositeur
  (étape 6).
- Le bilan de l'étape : mesures, tailles, mémoire (E2 §16), consignés au
  CHANGELOG.

## Contraintes générales

Règles communes de [`00-decoupage.md`](00-decoupage.md). En plus :

- **Le pilote ne lit jamais l'indice du producteur depuis la mémoire
  partagée** : il garde le sien en privé et l'y publie ; il lit l'indice
  du consommateur **par copie** et le borne. Le client fait de même en
  sens inverse (E2 §7.5).
- Codes d'événements : **valeurs numériques seulement**, l'en-tête GPL
  `input-event-codes.h` n'est ni copié ni inclus (E2 §11.1).

## Décisions

### Fonctions et capacités

- QEMU : `-device virtio-keyboard-pci,disable-legacy=on` et `-device
  virtio-tablet-pci,disable-legacy=on` (+ `iommu_platform=on` sous 2.5).
  Identifiant `1af4:1052` (`0x1040 + 18`, spécification 1.2, relu) ; une
  entrée de manifeste couvre les deux fonctions, **un processus par
  fonction** :

```
[virtio-input]
match = pci 1af4:1052
binary = virtio-input
class = input
dma = 64K
vectors = 2          # configuration + eventq
threads = 1
quota = 512K
restart = 3/10s
```

### Un fil, une notification liée

- Un seul fil par pilote (l'ordre des événements d'un périphérique est la
  correction, E2 §6.5). Ici, et ici seulement, E2 §8.3 s'applique tel
  quel : une `Notification` liée à l'`Endpoint` (`notification_bind`),
  les deux vecteurs liés à elle (`interrupt_bind`, bits 0 configuration
  et 1 `eventq`). Le fil fait `reply_receive` : un message client ou un
  réveil d'interruption (`info.NOTIFICATION`, plan 1.6).

### Configuration et classement (validation)

- Sélecteurs `VIRTIO_INPUT_CFG_ID_NAME 0x01`, `ID_DEVIDS 0x03`,
  `EV_BITS 0x11`, `ABS_INFO 0x12` ; `struct virtio_input_absinfo { le32
  min, max, fuzz, flat, res }` (spécification 1.2, 5.8.5, relu).
- Lecture : écrire `select`, `subsel`, relire `size` (≤ 128, sinon
  échec), copier `size` octets. Lecture **stable** : relire
  `config_generation` avant et après, recommencer (3 fois au plus) s'il a
  changé (spécification 1.2, 2.5.1, à vérifier).
- Classement (E2 §11.1) : `keyboard` si `EV_BITS` pour `EV_KEY` (1)
  contient au moins un code de touche < `BTN_MISC` (`0x100`) ; `tablet`
  si `EV_BITS` pour `EV_ABS` (3) contient `ABS_X` (0) et `ABS_Y` (1), avec
  `ABS_INFO` `min < max` pour les deux ; sinon `virtio-input: <nom>
  ignored`, `ready(Failed(Unsupported))`, pas de relance.
- Bornes absolues sous QEMU : `0 .. 0x7FFF` (`INPUT_EVENT_ABS_MIN/MAX`
  dans `include/ui/input.h`, relu) ; transmises brutes au client (E2
  §11.2).

### File des événements

- 64 tampons de 8 octets (`struct virtio_input_event { le16 type; le16
  code; le32 value; }`, relu) déposés à l'avance dans la zone privée de
  la part DMA, rendus puis redéposés aussitôt.
- Validation de chaque événement rendu : `len == 8` (sinon échec du
  pilote), `type ∈ { EV_SYN 0, EV_KEY 1, EV_REL 2, EV_ABS 3, EV_MSC 4 }`
  (autres : comptés, ignorés), `EV_KEY` : `code < 0x300`, `value ∈ {0, 1,
  2}` ; `EV_ABS` : `code ∈ {ABS_X, ABS_Y}`, `value` borné par
  `ABS_INFO` (hors bornes → borné, compté).
- **Trame** : les événements s'accumulent dans un tampon privé de 64
  entrées jusqu'à `EV_SYN`/`SYN_REPORT` (0/0) ; puis la trame entière
  est publiée dans l'anneau si elle tient, sinon **aucune** de ses
  entrées n'est publiée et `overflow` est levé. Trame de plus de 64
  événements → coupée, `overflow`. Raison : le client ne voit jamais une
  trame partielle (E2 §11.2).
- Horodatage : `clock_now(Monotonic)` au réveil, commun à la trame.

### Anneau (`silex-ring`)

> Amendé le 2026-12-11 : `silex-ring` naît au jalon 2.3 (anneaux du
> protocole de bloc, exigés dès la conception) ; ce jalon le réemploie
> pour les entrées avec la disposition ci-dessous. Critère de mesure
> **K-A4** ([placement des pilotes](../../design/placement-des-pilotes.md)
> §4.1) : entrée → notification du client, p99 < 50 µs ; un échec se
> traite par l'ordonnancement (N13), pas par le placement.

- Disposition (E2 §7.5, précisée) : `u32` indice du producteur au
  décalage 0, `u32` drapeaux (bit 0 `overflow`) au décalage 4, `u32`
  indice du consommateur au décalage 64, entrées à partir de 128.
  Entrée `{ time_ns: u64, type: u16, code: u16, value: i32 }` = 16
  octets ; 256 entrées → 128 + 4 096 = 4 224 octets, deux pages.
- Indices libres sur 32 bits (modulo 2³²), position = indice mod 256.
  Producteur : écrit les entrées, puis publie l'indice (`Release`).
  Consommateur : lit l'indice (`Acquire`), copie les entrées, publie le
  sien. **Validation côté producteur** : `prod − cons ≤ 256` (sinon le
  client ment : session fermée, `virtio-input: client ring corrupt`,
  plus rien n'est écrit). **Côté consommateur** : `prod − cons ≤ 256`
  (sinon reset du client : relâche tout, se recale sur `prod`).
- `overflow` : levé par le producteur ; le consommateur l'efface par une
  méthode (`clear_overflow`), pas par écriture directe — le producteur
  reste seul écrivain du mot (pas d'écriture concurrente sur un même
  mot).
- La crate est logique pure derrière un trait `Shared` (lecture et
  écriture atomiques d'un `u32`, copie d'une entrée) ; l'accès réel est
  dans `rt::window` (seul `unsafe`, commenté).
- **Mémoire** : l'anneau est pris sur le quota du **pilote** (`memory_create`,
  « qui alloue paie ») et partagé `READ | WRITE | MAP | TRANSFER` ; ce
  n'est pas de la DMA.

### Notification du client

- `open(notif)` : poignée `Notification` du client avec `SEND` seulement
  (vérifiée par `handle_info`) ; le pilote signale le bit 0 après chaque
  trame publiée (`notify`), au plus une fois par réveil.

## Protocole `silex-proto-input` (version 1.0, `b"INPT"`)

| N° | Méthode | Requête | Réponse | Poignées |
|---|---|---|---|---|
| 0 | `hello` | id, major, minor | idem | — |
| 1 | `info` | — | `kind: u8` (`keyboard` 1, `tablet` 2), `name: [u8; 32]`, `abs_x: {min, max}`, `abs_y: {min, max}` | — |
| 2 | `open` | — | `session: u64`, `entries: u32` (256) | requête : `Notification` (`SEND`) ; réponse : `Memory` de l'anneau |
| 3 | `clear_overflow` | `session` | — | — |

Relance : la bibliothèque cliente rouvre et **relâche toutes les touches
et tous les boutons** qu'elle croyait enfoncés (même règle qu'`overflow`).

## Démonstration de fin d'étape (`stage2-test`)

- Ouvre `display` et les deux `input` par le registre ; dessine la mire
  de 2.6 ; à chaque `EV_KEY` enfoncé dont le code est dans une table de
  26 lettres, dessine un carré de 32 × 32 de la couleur d'accent de la
  charte, à la position `(32 + 40 × i, 700)` pour la i-ème frappe ;
  `present` du seul carré ; pour chaque trame de la tablette,
  `cursor_move` à `(x × largeur / 32 768, y × hauteur / 32 768)`.
- Écrit chaque événement sur la série (forme d'E2 §11.3) et, à la fin,
  les mesures.

## Sortie série attendue

```
pci: 00:04.0 1af4:1052 input virtio-input
pci: 00:05.0 1af4:1052 input virtio-input
virtio-input: keyboard "QEMU Virtio Keyboard"
virtio-input: tablet "QEMU Virtio Tablet" abs 0..32767
input-test: key 31 down
input-test: key 31 up
…                                       (i l e x)
input-test: abs 16383 16383
input-test: button 272 down
input-test: button 272 up
measure: input-latency <t> us (median of 100)
```

(Noms rendus par QEMU : relevés, non supposés.) `stage2` ajoute :
`stage2: 5 keys drawn, cursor at 640,400` puis les lignes `measure:` de
toutes les mesures d'E2 §16.

## Preuves

- **Hôte et Miri** : `silex-ring` (plein, vide, enroulement des indices à
  2³², indice du client qui ment dans les deux sens, `overflow`) ;
  groupement en trames (trame qui tient, qui ne tient pas, plus de 64,
  `SYN_REPORT` manquant puis relance) ; validation des événements et de
  la configuration (`size > 128`, génération qui change, `ABS_INFO`
  `min ≥ max`).
- **Modèles** (`basalte-interleave`, SC et **TSO**) : producteur et
  consommateur de `silex-ring` (aucune entrée lue avant d'être écrite,
  aucune écrasée avant d'être lue, `overflow` jamais perdu) ; variante
  fausse (publication de l'indice avant les entrées, en SC — sous TSO
  l'ordre des écritures est garanti : la variante fausse doit donc
  inverser lecture d'indice et lecture d'entrée côté consommateur, à
  construire pour que l'explorateur la rejette).
- **Fuzzing** : périphérique simulé qui rend des événements aléatoires
  (types, codes, valeurs, `len`) et des configurations aléatoires ; client
  simulé qui écrit des indices aléatoires. Propriétés : jamais de
  panique, jamais d'entrée publiée hors trame, jamais d'écriture hors de
  l'anneau.
- **Scénarios QEMU** :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `input` (nouveau ; KVM/TCG, `-smp 1/4`) | E2 §11.3 : frappes, position absolue au centre, clic ; curseur matériel au centre (sonde, si `screendump` le capture) | ligne manquante, code faux, ordre faux |
| `input-overflow` (nouveau ; fonctionnalité `test-no-read` du client : ne lit pas pendant 300 injections) | `overflow` levé, puis client relâche tout, aucune trame partielle | trame partielle vue ou drapeau absent → `FAILED` |
| `input-restart` (nouveau ; `test-fault-at=5` du pilote) | relance ; le client relâche tout et reçoit les frappes suivantes | touche « collée » vue par le client → `FAILED` |
| `input-bad-client` (nouveau) | le client écrit un indice consommateur absurde : session fermée, le pilote continue pour l'autre instance | panique du pilote ou écriture hors anneau |
| `stage2` (nouveau ; démonstration) | mire + 5 carrés (sondes) + curseur au centre ; mesures publiées | sonde fausse, mesure absente |
| `measure` (nouveau, exécuté seul avec KVM) | toutes les lignes `measure:` d'E2 §16 | ligne absente ; écart à une cible consigné, non bloquant |

## Tâches

1. `silex-ring` : logique, trait `Shared`, modèles SC/TSO avec variantes
   fausses, fuzzing (tests d'abord) ; `rt::window` réel.
2. `silex-proto-input` et bibliothèque cliente (relâchement).
3. Pilote : configuration (lecture stable, classement), file des
   événements, validation, trames, anneau, notification ; `input-test` ;
   scénario `input` (injection de 2.2).
4. `input-overflow`, `input-restart`, `input-bad-client`.
5. `stage2-test` et scénario `stage2` (sondes, somme de la mire seule).
6. Scénario `measure` : relève toutes les mesures d'E2 §16 (y compris
   celles de 2.1 à 2.6), mémoire de `devmgr` + pilotes hors parts DMA
   (`process_status`), tailles en lignes (`xtask`).
7. Bilan : écarts aux cibles expliqués dans le CHANGELOG ; R1 à R6 d'E2
   §20 clos ou reportés avec leur raison.
8. Manuel (utilisateur : ce que voit la fin de l'étape 2 ; administrateur :
   lignes `virtio-input:` ; développeur : `silex-ring`, protocole
   `input`, règle d'attente vers le bas illustrée ; référence : codes),
   README (capture de `stage2`), E2 amendée, version 0.15.0.

## Laissé aux jalons suivants

- Disposition du clavier, répétition des touches (étape 3 §14.4, étape
  6) ; diodes (file d'état) : non utilisées.
- Souris relative, multipoint : hors étape (E2 §2).
- Fusion des événements de plusieurs périphériques et focus : compositeur
  (étape 6).

## À vérifier

- Acheminement de `input-send-event` vers `virtio-keyboard-pci` et
  `virtio-tablet-pci` alors que `q35` a aussi un clavier PS/2 (`i8042`) :
  priorité des gestionnaires d'entrée de QEMU, argument `device` de la
  commande (E2 §21).
- Valeurs des codes (Linux, reprises par la spécification virtio) :
  `EV_SYN` 0, `EV_KEY` 1, `EV_REL` 2, `EV_ABS` 3, `EV_MSC` 4, `SYN_REPORT`
  0, `KEY_S` 31, `BTN_MISC` `0x100`, `BTN_LEFT` 272 (`0x110`), `ABS_X` 0,
  `ABS_Y` 1 : **non relues** dans cette préparation.
- Lecture stable par `config_generation` (spécification 1.2, 2.5.1).
- Noms des périphériques rendus par QEMU (`ID_NAME`).
