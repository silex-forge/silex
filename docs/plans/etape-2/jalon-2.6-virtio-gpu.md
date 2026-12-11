# Jalon 2.6 — `virtio-gpu` (2D), protocole `display`, curseur matériel

**Objectif :** le pilote `virtio-gpu` prend l'écran que le GOP d'OVMF
tenait, sans passage par le noir : il remplit son tampon de la couleur de
fond, le pose en scanout, puis sert un propriétaire unique de l'écran
(`acquire`, `create_buffer`, `present` par rectangles) et un curseur
matériel qui bouge sans recomposition. Une mire est vérifiée au pixel
près, identique avant et après une relance du pilote.

**Conception :** E2 §10 (tout), §6.3, §6.5 (ligne `virtio-gpu`), §7.4,
§15.2 (capture d'écran impossible pour une application), §16, §17, §20
R1, R5 ; charte (`docs/design/desktop/charte.md`) ; plans 2.2 (banc), 2.3
(modèle de pilote), 2.4 (relance), 2.5 (IOMMU).

**Version livrée :** 0.14.0 ; tâche k → 0.13.k (k = 1 à 7), tâche 8 →
0.14.0.

**Taille :** `virtio-gpu` < 1 200 lignes (E2 §16) ; `silex-proto-display`
< 300 ; `gpu-test` < 300 ; noyau : 0.

## Ce que les jalons suivants attendent de ce jalon

- `silex-proto-display` 1.0 et sa bibliothèque cliente (fusion des
  rectangles au-delà de 16, réouverture sur `Restarted`) : la console de
  l'étape 3 et le compositeur de l'étape 6 l'emploient sans changement.
- Le curseur matériel piloté par `cursor_move` (2.7 fait suivre la
  tablette).

## Contraintes générales

Règles communes de [`00-decoupage.md`](00-decoupage.md). En plus :

- **Une seule session** propriétaire de l'écran ; « la dernière gagne »
  (E2 §10.3) ; le registre ne donne `display` qu'à un client par
  manifeste (règle `xtask` de 2.4).
- **Toute réponse du périphérique est validée** : type de réponse
  attendu (`OK_NODATA`, `OK_DISPLAY_INFO`), longueur rendue, champs
  bornés (`GET_DISPLAY_INFO` : 16 scanouts au plus, dimensions ≤ 16 384) ;
  une réponse d'erreur (`ERR_*`) rend `Device` au client ; une réponse de
  type inconnu, ou une longueur fausse, fait sortir le pilote en échec.
- Le pilote ne reçoit **jamais** le BAR 0 de `virtio-vga` (mémoire VGA,
  qui est le tampon GOP d'`init`) : moindre privilège (Q10).

## Décisions

### Fonction et capacités

- QEMU : `-vga none -device virtio-vga,…` (choisi en 2.2). `virtio-vga`
  : mémoire VGA en BAR 0, mémoire virtio moderne en BAR 2, table MSI-X en
  BAR 4, classe `PCI_CLASS_DISPLAY_VGA` (`hw/display/virtio-vga.c`,
  relu). Identifiant `1af4:1050` (`0x1040 + 16`, spécification 1.2, 4.1.2
  et 5.7.1, relus).
- Manifeste :

```
[virtio-gpu]
match = pci 1af4:1050
binary = virtio-gpu
class = display
dma = 10M
vectors = 3          # configuration + controlq + cursorq
threads = 3          # contrôle + commande + curseur
quota = 2M
restart = 3/10s
```

- Capacités (convention 2.3) : `Endpoint`, session PCI, part DMA 10 Mio,
  trois `Memory` des structures virtio du BAR 2 (commune, périphérique,
  notification), trois `Interrupt`.

### Fils (E2 §6.5)

| Fil | Rôle | Attend |
|---|---|---|
| 0 contrôle | initialisation, `GET_DISPLAY_INFO`, `DEVICE_NEEDS_RESET` | `wait` sur la notification du vecteur de configuration |
| 1 commande | `hello`, `acquire`, `create_buffer`, `present`, `cursor_image` : file `controlq` | `reply_receive` sur l'`Endpoint`, puis `wait` sur la notification de `controlq` |
| 2 curseur | `cursor_move` : file `cursorq` | `reply_receive` sur l'`Endpoint`… |

- Problème : deux fils en réception sur le même `Endpoint` reçoivent
  **n'importe quelle** méthode (N19, ordre d'arrivée). Décision : le fil
  curseur a son **propre `Endpoint`**, rendu par `acquire` (poignée
  `SEND` vers lui dans la réponse) ; `cursor_move` est une méthode de ce
  second protocole minimal (`silex-proto-display::cursor`). Raison :
  séparer le chemin rapide du curseur sans état partagé ; l'ordre
  `transfer → flush` reste séquentiel sur le fil commande (E2 §6.5). Coût
  : une poignée de plus par session, perdue et refaite à la relance comme
  le reste.
- Session partagée entre les deux fils : identifiant et ressource du
  curseur seulement, dans un `RwLock` (`rt`).

### Commandes et formats

- En-tête `virtio_gpu_ctrl_hdr { le32 type; le32 flags; le64 fence_id;
  le32 ctx_id; u8 ring_idx; u8 padding[3]; }` (24 octets ; spécification
  1.2, 5.7.6.7, relu). `flags = 0`, `ring_idx = 0` (pas de
  `VIRTIO_GPU_FLAG_INFO_RING_IDX`).
- Format `VIRTIO_GPU_FORMAT_B8G8R8X8_UNORM = 2` (relu) — même disposition
  que le GOP `BGRX` ; le curseur en `B8G8R8A8_UNORM = 1` (relu ; ARGB
  prémultiplié côté client, converti si besoin — à vérifier : QEMU
  attend-il du prémultiplié ?).
- Curseur : ressource **64 × 64** (« must be 64x64 in size », relu),
  créée et remplie par `controlq` (`RESOURCE_CREATE_2D`,
  `ATTACH_BACKING`, `TRANSFER_TO_HOST_2D`, relu), puis `UPDATE_CURSOR`
  et `MOVE_CURSOR` sur `cursorq`.
- Fonctionnalités : aucune acceptée (`VIRGL` 0, `EDID` 1, … refusées,
  relu) ; `VERSION_1` exigé ; `ACCESS_PLATFORM` selon 2.5.
- Mode : celui que `GET_DISPLAY_INFO` marque actif sur le scanout 0,
  sinon 1280 × 800 (valeur par défaut de QEMU : `xres` 1280, `yres` 800,
  relu) ; au plus 1920 × 1200 (taille de la part, E2 §10.4) — au-delà,
  1920 × 1200 imposé et ligne `virtio-gpu: mode clamped`.

### Disposition de la part DMA (10 Mio, fixe)

| Plage | Contenu | Partagée ? |
|---|---|---|
| `0 .. 64 Kio` | files `controlq`, `cursorq`, en-têtes et réponses | jamais |
| `64 Kio .. 128 Kio` | ressource du curseur (64 × 64 × 4 = 16 Kio) | jamais (copie depuis la `Memory` du client) |
| `1 Mio .. 10 Mio` | **zone du tampon d'écran** (≤ 8,8 Mio) | avec le propriétaire de la session |

Même règle qu'en 2.3/2.4 : rien de ce que lit le périphérique pour sa
propre conduite (en-têtes, files) n'est dans une zone partagée (Q3).

### `acquire` et premier scanout

1. `acquire` (première fois depuis le démarrage du pilote) : remplissage
   de la zone du tampon à la couleur de fond **avant** tout scanout
   (E2 §10.7), `RESOURCE_CREATE_2D` (ressource 1), `ATTACH_BACKING` (une
   entrée : la zone est contiguë), `TRANSFER_TO_HOST_2D` plein écran,
   `SET_SCANOUT` (scanout 0), `RESOURCE_FLUSH`. Ligne
   `virtio-gpu: scanout 1280x800 at <t> ms` (temps depuis l'entrée du
   noyau, cible < 200 ms, E2 §16).
2. Réponse : session, mode, format, pas, `SEND` vers l'`Endpoint` du
   curseur.

> **Écart à E2 §10.7 tranché** : le pilote fait son premier scanout au
> premier `acquire`, pas à son démarrage. Raison : sans client, le GOP
> d'`init` (déjà à la couleur de fond) reste affiché — aucun pixel ne
> change. Coût : le « premier scanout » mesuré dépend du client ; le
> scénario `gpu` mesure `acquire` lancé au plus tôt.

### `create_buffer`, `present`

- `create_buffer` : dérive de la zone du tampon une `Memory` (`READ`,
  `WRITE`, `MAP`, `TRANSFER`, sans `DMA`), rend aussi le pas. Un seul
  tampon par session (E2 §10.3).
- `present(session, n ≤ 16 rectangles)` : copie locale, chaque rectangle
  validé (largeur et hauteur ≥ 1, `x + w` et `y + h` sans débordement),
  rogné au mode (vide après rognage → ignoré) ; pour chacun
  `TRANSFER_TO_HOST_2D` (décalage = `y × pas + x × 4`) puis un
  `RESOURCE_FLUSH` du rectangle englobant. Réponse quand les réponses du
  périphérique sont toutes reçues : le client peut redessiner (E2 §10.3 ;
  « l'hôte garde sa propre copie » : à vérifier, ci-dessous).
- Budget : `present` plein écran < 4 ms (E2 §16) mesuré par `gpu-test`.

### Relance (E2 §10.5)

- Séquence de 2.4 (`quiesce` : le FLR de `virtio-vga` remet aussi la
  partie VGA ; à vérifier : l'écran montre-t-il alors la mémoire VGA,
  c'est-à-dire le dernier GOP peint par `init` ? Si oui, la couleur de
  fond réapparaît pendant la relance — préférable au noir).
- Le client reçoit `Restarted` ou `PeerClosed` ; la bibliothèque cliente
  refait `acquire`, `create_buffer`, appelle le rappel « redessine tout »
  du client et `present` plein écran. Image figée < 100 ms visé.

## Protocole `silex-proto-display` (version 1.0, `b"DISP"`)

| N° | Méthode | Requête | Réponse | Poignées |
|---|---|---|---|---|
| 0 | `hello` | id, major, minor | idem | — |
| 1 | `acquire` | — | `session: u64`, `width: u32`, `height: u32`, `format: u8` | réponse : `SEND` vers l'`Endpoint` du curseur |
| 2 | `create_buffer` | `session` | `stride: u32` (octets) | réponse : `Memory` du tampon |
| 3 | `present` | `session`, `n: u8`, `n × { x: u32, y: u32, w: u32, h: u32 }` | — | — |
| 4 | `cursor_image` | `session`, `hot_x: u8`, `hot_y: u8` | — | requête : `Memory` ≥ 16 Kio (`READ`, `MAP`) |

Protocole `cursor` (même crate, `b"CURS"`) : `hello`, `move(session, x:
i32, y: i32, visible: bool)`. Erreurs : celles de 2.3 plus `10
NotOwner` (session remplacée).

`present` : 8 + 1 + 16 × 16 = 265 octets → **dépasse 256** ; décision :
rectangles en `u16` (`x, y, w, h`, écran ≤ 65 535) : 8 + 1 + 16 × 8 =
137 octets. Amende E2 §10.3 (qui ne fixe pas la largeur).

## Sortie série attendue

```
pci: 00:01.0 1af4:1050 display virtio-gpu
devmgr: virtio-gpu 00:01.0 started (3 vectors, iommu)
virtio-gpu: display 1280x800, 2d
devmgr: virtio-gpu ready in <t> us
virtio-gpu: scanout 1280x800 at <t> ms
gpu-test: presented
measure: gpu-present-full <t> us (median of 100)
```

## Preuves

- **Hôte et Miri** : encodage de chaque commande (octets exacts contre
  des vecteurs écrits depuis la spécification) ; validation des réponses
  (type, longueur, scanouts) ; rognage des rectangles (bords, débordement
  `u32`, rectangles vides) ; fusion côté client (n > 16 → ≤ 16, union
  couvrante) ; sessions et « dernière gagne ».
- **Simulateur** (`silex-virtio::sim`, mode gpu) : exécute les
  commandes sur une image en mémoire ; vérifie que l'image simulée après
  `present` égale le tampon du client sur les rectangles ; mode menteur
  fuzzé (types de réponse, longueurs, `GET_DISPLAY_INFO` absurde) → pilote
  en échec, jamais d'accès hors part. 10⁵ cas.
- **Scénarios QEMU** :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `gpu` (nouveau ; KVM/TCG, `-smp 1/4/8`) | mire de la charte (bandes, carré central) : sondes + somme **identiques** quel que soit le nombre de cœurs ; scanout < 200 ms | pas faux, composantes permutées, rectangle oublié, déchirement → somme ou sonde |
| `gpu-no-black` (nouveau) | captures successives pendant la prise de main (une par ligne série clé) : jamais de noir ni de gris, toujours fond ou mire | une capture noire → `FAILED` |
| `gpu-restart` (nouveau ; fonctionnalité `test-fault-at=3` du pilote) | relance, la mire revient, **même somme** | somme différente ou client en erreur |
| `gpu-cursor` (nouveau) | `cursor_image` puis `cursor_move` au centre : sonde du curseur (si `screendump` le capture ; sinon : ligne de réponse et absence de recomposition, compteur de `present` à 0) | curseur absent ou `present` appelé |
| `gpu-hostile` (nouveau ; `test-lying-response`) | réponse de type inconnu → pilote en échec, relancé | panique, réponse `Ok` au client |
| `gpu-steal` (nouveau) | un second `acquire` (même client, seconde session) : l'ancienne reçoit `NotOwner` | ancienne session encore servie |

## Tâches

1. `silex-proto-display` (+ `cursor`) : messages, erreurs, constantes,
   bibliothèque cliente (fusion, réouverture) ; tests.
2. Encodeurs et validateurs des commandes `virtio-gpu` dans le pilote
   (logique pure) ; simulateur gpu.
3. Pilote : initialisation, `GET_DISPLAY_INFO`, fils, `acquire` et
   premier scanout ; `gpu-test` (mire) ; scénario `gpu`.
4. `create_buffer`, `present`, mesure ; `gpu-no-black`.
5. Curseur : `Endpoint` dédié, `cursor_image`, `cursor_move` ;
   `gpu-cursor`.
6. Relance (`gpu-restart`), `gpu-steal`, `gpu-hostile`.
7. Vérification sous IOMMU (2.5) et sans (`--no-iommu`) ; tailles.
8. Manuel (développeur : protocole `display`, curseur, relance ; référence
   : erreurs), README (capture de la mire), E2 amendée (scanout au premier
   `acquire`, `Endpoint` du curseur, rectangles `u16`), version 0.14.0.

## Laissé aux jalons suivants

- Changement de mode annoncé par l'hôte (`VIRTIO_GPU_EVENT_DISPLAY`) :
  ignoré (E2 §10.2), le vecteur de configuration le voit et l'écrit.
- Double tampon, ressources « blob », 3D : hors étape.
- Capture d'écran pour les applications : autorisation du compositeur
  (étape 6).

## À vérifier

- `virtio-vga` + FLR : ce qu'affiche QEMU après la remise à zéro (mémoire
  VGA ou noir).
- L'hôte garde sa copie de la ressource après `TRANSFER_TO_HOST_2D` (E2
  §21) ; `RESOURCE_FLUSH` synchrone en 2D sous QEMU (« current qemu
  implementation does asynchronous processing only in 3d mode », relu).
- Curseur : prémultiplié ou non, format attendu par QEMU ; `screendump`
  inclut-il le curseur matériel.
- `SET_SCANOUT` accepté pendant que le GOP de `virtio-vga` est actif
  (E2 §21).
