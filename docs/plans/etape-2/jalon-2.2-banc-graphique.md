# Jalon 2.2 — banc d'essai graphique, premier pixel

**Objectif :** `xtask` pilote QEMU par QMP (capture `screendump`,
injection `input-send-event`), juge une capture par sondes et somme de
contrôle, et `init` peint le tampon GOP de la couleur de fond de la charte
dès son démarrage. On voit enfin quelque chose — et c'est vérifié par une
machine.

**Conception :** E2 §4 (étape 2), §10.7, §17, §20 R1 et R5 ; charte
`docs/design/desktop/charte.md` (couleur de fond) ; CE 4.2 (capacité 4 :
tampon d'affichage, `WC` permis) ; README §5 (mêmes sommes quel que soit
le nombre de cœurs), §8 (aucune dépendance tierce dans `xtask`).

**Version livrée :** 0.10.0 ; tâche k → 0.9.k (k = 1 à 5), tâche 6 → 0.10.0.

**Taille :** `xtask` : < 900 lignes ajoutées (QMP ~250, PPM ~120,
sondes/somme ~150, scénarios ~200) ; `init` : < 120 ; noyau : ≤ 40
(écart E4).

## Ce que les jalons suivants attendent de ce jalon

- Un scénario peut : **attendre** une ligne série, **capturer**
  l'écran, **sonder** des pixels ou des rectangles, **sommer** l'image,
  **injecter** touches (par `qcode`), boutons et axes absolus, et
  **rejouer** avec `--bless` pour régénérer une somme.
- La couleur de fond est déjà à l'écran quand `virtio-gpu` (2.6) prend la
  main : il la repeint identique, aucun clignotement.
- Le choix `virtio-vga` (E2 §10.1) est **tranché au premier jour de ce
  jalon** (risque R1) : la ligne de commande de QEMU de toute la suite de
  l'étape en dépend.

## Contraintes générales

Règles communes de [`00-decoupage.md`](00-decoupage.md). En plus :

- `xtask` reste **sans dépendance tierce** : JSON écrit et lu à la main,
  sous-ensemble strict (objets, chaînes sans échappement Unicode autre que
  `\"` `\\` `\n`, entiers, booléens, `null`, tableaux). Un message QMP
  hors de ce sous-ensemble est une erreur de scénario, pas une panique.
- **Jamais de capture après un simple délai** (E2 §17) : toujours après
  une ligne série qui dit que l'image est prête.
- Les images de référence ne sont **pas** versionnées : seules les
  sommes (dans `xtask/screens.txt`, une ligne par scénario).

## Décisions

### Premier jour : `virtio-vga` (R1)

- Sources relevées le 2026-12-09 : `QemuVideoDxe` d'edk2 (OVMF) déclare
  `0x1af4:0x1050` « QEMU VirtIO VGA » dans sa table de cartes
  (`OvmfPkg/QemuVideoDxe/Driver.c`, branche principale) ; `virtio-vga`
  de QEMU expose la mémoire VGA en BAR 0, sa mémoire virtio moderne en
  BAR 2 et la table MSI-X en BAR 4 (`hw/display/virtio-vga.c`), classe
  `PCI_CLASS_DISPLAY_VGA`. Le GOP d'OVMF est donc un tampon linéaire dans
  le BAR 0 de la **même fonction** que le pilote `virtio-gpu` de 2.6.
- Vérification du premier jour, sur le QEMU et l'OVMF épinglés :
  démarrer avec `-vga none -device virtio-vga,disable-legacy=on` (si la
  propriété est acceptée par `virtio-vga` ; sinon sans elle, et 2.6
  ignorera le BAR d'E/S hérité), relever `pci:` (2.1), l'adresse et la
  géométrie du GOP dans `BootInfo`. Si OVMF ne produit pas de GOP : repli
  E2 §10.1 (`virtio-gpu-pci`, écran noir jusqu'au scanout), `splash`
  devient une capture après 2.6 et ce jalon ne livre que le banc.
- **Décision de ce plan** : `xtask` passe à `-vga none -device
  virtio-vga,…` **dans ce jalon**, pour que le scénario `splash` et tous
  les suivants voient la même machine. La ligne `pci:` correspondante
  (`display no driver`) entre dans la liste figée du scénario `pci`.

### Géométrie du tampon pour `init` (écart E4)

- `init` reçoit le tampon GOP comme `Memory` (capacité 4) mais **rien ne
  lui en donne la géométrie** (largeur, hauteur, pas, format) : la taille
  seule (`handle_info`) ne suffit pas (le pas peut dépasser la largeur).
- **Décision** : le noyau dépose la `FramebufferInfo` de `BootInfo` (24
  octets : adresse ignorée, `width: u32`, `height: u32`, `stride: u32`
  en pixels, `format`) dans les registres de départ d'`init` : `rsi` =
  `width | height << 32`, `rdx` = `stride | format << 32` (`rdi` garde
  son usage de 1.7). Aucun appel système nouveau. Raison : le plus petit
  ajout ; l'étape 3 le déplacera dans le bloc de démarrage. **Coût si
  c'est faux** : une ABI de départ d'`init` à changer à l'étape 3 (un seul
  lecteur). Écart E4 de [`etape-2-ecarts-noyau.md`](../../design/etape-2-ecarts-noyau.md).
- `init` refuse une géométrie incohérente (`stride < width`, `stride ×
  height × 4 > taille de la Memory`, format inconnu) : `init: bad
  framebuffer`, pas de peinture, démarrage continué.

### Peinture du fond

- `memory_map` du tampon en lecture-écriture ; la `Memory` a été dérivée
  `WC` par le noyau (N1, CE 4.2). Remplissage ligne par ligne d'un `u32`
  par pixel au format du GOP (`BGRX` : `0x00RRGGBB` petit-boutiste ; `RGBX`
  : composantes permutées ; autre → pas de peinture, ligne `init:
  framebuffer format <n> unsupported`).
- **Mesure** : `clock_now` avant et après ; ligne `init: splash <w>x<h>
  in <t> us`. Le temps « depuis l'entrée du noyau » est le `clock_now`
  monotone (origine : entrée du noyau, 1.5) lu à la fin.
- Après la peinture, `sfence` (vidage des tampons de combinaison
  d'écriture) **avant** la ligne série : la capture qui suit la ligne voit
  l'image complète. `sfence` est dans `rt`/`sys` (un `asm!` commenté).

### Protocole QMP dans `xtask` (`xtask/src/qmp.rs`)

- QEMU lancé avec `-qmp unix:<target>/qmp-<scénario>-<n>.sock,server=on,wait=off`
  (forme d'E2 §17, à vérifier sur la version épinglée). `xtask` se
  connecte après le démarrage du processus (réessais toutes les 10 ms,
  2 s au plus), lit la bannière, envoie `qmp_capabilities`, puis les
  commandes. Chaque commande porte un `id` croissant ; les événements
  asynchrones (`{"event": …}`) sont lus et ignorés sauf
  `SHUTDOWN`.
- `screendump` : `{"execute":"screendump","arguments":{"filename":…}}` ;
  format PPM par défaut (`qapi/ui.json` : `format` facultatif, défaut
  `ppm`, depuis QEMU 7.1 — source relue). `xtask` lit le PPM binaire
  (`P6`, largeur, hauteur, 255) et refuse tout autre en-tête.
- `input-send-event` : touches par `qcode`, boutons (`left`, `right`,
  `middle`), axes absolus `x`/`y` (forme relue dans `qapi/ui.json`).
- **Synchronisation** : le lecteur de la série (déjà dans `runner.rs`)
  publie chaque ligne à l'exécuteur du scénario, qui attend une ligne
  donnée **avant** chaque capture ; échéance par étape (5 s par défaut,
  ×4 sans KVM).

### Jugement d'une capture (`xtask/src/screen.rs`)

- **Sonde** : `Probe::Pixel { x, y, rgb }`, `Probe::Rect { x, y, w, h,
  rgb }` (uni), tolérance 0 (images déterministes, R5).
- **Somme** : FNV-1a 64 bits des octets RGB des pixels, ligne par ligne,
  sans en-tête (E2 §17). `xtask test --bless <scénario>` réécrit la ligne
  de `xtask/screens.txt` et l'affiche ; sans `--bless`, une somme absente
  est une erreur.
- Échec : la capture est gardée (`target/screens/<scénario>-<n>.ppm`),
  son chemin affiché, ainsi que la première sonde fausse avec la valeur
  lue.

### Scénario `splash`

- Attend `init: splash …`, capture, cinq sondes (quatre coins et
  centre) de la couleur de fond, somme de l'image entière ; publie
  `splash: first pixel at <t> ms`.
- Exécuté avec KVM et TCG, `-smp 1` et `-smp 4` : **même somme** (R5).

### Scénario `qmp-selftest`

- Lance QEMU **sans** Silex (micrologiciel seul, `-S` puis `cont`),
  teste `qmp_capabilities`, `query-status`, `screendump` (en-tête PPM
  valide), un message invalide de `xtask` (réponse `error` comprise) :
  prouve le banc indépendamment de Silex.

## Interfaces

- Registres de départ d'`init` : `rsi`, `rdx` (ci-dessus) ; documentés
  dans la référence du manuel.
- `xtask` : `Step::{WaitLine(&str), Capture, Probe(Probe), Checksum,
  Inject(Vec<Event>), Sleep(ms)}` dans la description d'un scénario ;
  `Sleep` n'est permis qu'entre deux injections, jamais avant une capture
  (vérifié à la construction du scénario).
- Appels système utilisés par `init` : `memory_map` (12), `clock_now`
  (70), `debug_write` (72) ; droit sur la capacité 4 : `READ`, `WRITE`,
  `MAP`.

## Sortie série attendue

```
init: started
init: splash 1280x800 in <t> us
…                       (lignes de 2.1)
```

Dans la sortie de `xtask` : `splash: first pixel at <t> ms` et la somme.

## Preuves

- **Hôte** (`xtask`, tests unitaires) : lecteur JSON (sous-ensemble,
  entrées mutées par le générateur maison : jamais de panique, erreurs
  typées) ; lecteur PPM (en-têtes faux, tailles qui mentent, fichier
  tronqué) ; FNV-1a contre vecteurs connus ; sondes ; refus d'un `Sleep`
  avant `Capture`.
- **Hôte** (`init`, logique extraite en fonction pure) : validation de la
  géométrie, conversion de couleur par format.
- **Scénarios QEMU** :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `qmp-selftest` (nouveau) | le banc parle QMP et lit un PPM | réponse non comprise, PPM refusé → `FAILED` |
| `splash` (nouveau ; KVM/TCG, `-smp 1/4`) | fond uni de la charte partout, même somme | une ligne non peinte (pas faux), mauvais ordre de composantes, `sfence` manquant (capture partielle) → sonde ou somme fausse |
| `pci` (modifié) | `virtio-vga` listée `display no driver` | liste figée différente |
| `invalid-init` (existant) | une géométrie absente n'empêche pas l'échec propre attendu | régression |

## Tâches

1. Premier jour : vérification R1 sur QEMU/OVMF épinglés ; `xtask` passe
   à `-vga none -device virtio-vga` ; liste `pci` mise à jour.
2. Noyau : registres `rsi`/`rdx` de départ d'`init` (E4), test de l'hôte
   sur la mise en forme ; `init` : validation et peinture, `sfence`,
   ligne `splash`.
3. `xtask` : JSON maison, client QMP, `qmp-selftest`.
4. `xtask` : PPM, sondes, somme, `screens.txt`, `--bless`.
5. `xtask` : injection (`input-send-event`) et pas de scénario ; scénario
   `splash` (KVM/TCG, `-smp 1/4`).
6. Manuel (développeur : écrire un scénario graphique, `--bless` ;
   référence : registres de départ d'`init`), README (capture de
   l'écran de démarrage), version 0.10.0.

## Laissé aux jalons suivants

- Injection réellement consommée par un pilote : 2.7.
- Capture comparée au pixel près d'une mire : 2.6.
- Sonde « curseur matériel visible » : `screendump` capture-t-il le
  curseur matériel ? (À vérifier, 2.6.)

## À vérifier

- `virtio-vga` accepte `disable-legacy=on` sous `q35` (propriété de
  `virtio-pci`, `ON_OFF_AUTO` — source relue ; effet sur `virtio-vga`
  non relu).
- Le GOP d'OVMF sur `virtio-vga` est au format `BGRX` 32 bits et à
  1280 × 800 (taille par défaut de `virtio-gpu` : `xres` 1280, `yres` 800
  dans `include/hw/virtio/virtio-gpu.h` — source relue ; ce que choisit
  `QemuVideoDxe` : non relu).
- `screendump` sous TCG et KVM rend les mêmes octets (R5) ; capture du
  curseur matériel.
- Syntaxe `-qmp unix:…,server=on,wait=off` sur la version épinglée.
