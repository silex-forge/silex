# Galet sur Jaspe — faisabilité et plan

> **Statut : proposition** (écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; les décisions du propriétaire du 2026-12-11 sont dans la [synthèse](exigences-2026-12-11.md)). Exigence 1,
> mot pour mot : « Il faut que galet utilise l'ui de jaspe. »
> Lecture retenue : le menu de Galet a **l'apparence et les primitives de
> Jaspe** (charte, jetons, pans, strate, texte rastérisé par Jaspe), tracé
> par **le même code de rastérisation** que la boîte à outils ; pas
> l'arbre de widgets complet, qui ne tient pas dans le budget d'un
> chargeur (§3). Question G1 de 00.
>
> Abréviations communes : « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « É2, É3, É6, É7 » = documents d'étape de ce dossier ; « B3.x » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) (jalon 3.x) ; « AR » = conception d'Ardoise (dépôt Ardoise, `docs/design/conception.md`) ; « GÉ » = conception de Géode (dépôt Géode, `docs/design/conception.md`) ; « 00 » à « 04 » = [synthèse](exigences-2026-12-11.md), [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md), [Galet sur Jaspe](galet-sur-jaspe.md), [effets visuels](effets-visuels.md).
>
> **Décidé le 2026-12-11 (G1)** : Galet prend l'apparence de Jaspe sous un **plafond de 256 Kio** ; la variante retenue — tracé seul (ce document) ou vraie boîte à outils réduite — sera **la plus complète qui tient dans ce plafond**, d'après la mesure en cours dans Jaspe. Les chiffres de §3 restent des estimations.
>
> **Suite (0.11.0)** : plafond relevé à **320 Kio** (327 680 octets) — décision de l'utilisateur du 2026-12-11, mot pour mot : « Galet à 320ko et bibli rust... pas de C ! ». Variante retenue (décision du contrôleur, Jaspe 0.35.0, `docs/design/galet.md` du dépôt Jaspe) : la **vraie boîte à outils** réduite — mise en page, cœur d'interface, liste et étiquettes de `jaspe-boot` — alimentée par un atlas de glyphes pré-rendus, sans moteur de polices. **Galet 0.2.0** (tête `1b54c4d`) la livre : menu graphique par défaut, repli en texte, `galet.efi` de **212 992 octets** (marge 114 688), premier rendu 19 ms après l'entrée du chargeur sous QEMU, plafond vérifié par `cargo xtask size` à chaque commit et par la CI. Demande suivante de l'utilisateur : le **logo de Silex en regard de l'entrée** (rendu pré-calculé depuis le SVG source, CE §8). Ce document reste la trace de l'étude ; l'état est dans les [exigences entre projets](../exigences-entre-projets.md) §2 et §3.

## 1. Ce que Galet affiche aujourd'hui, et comment

- **Texte seulement**, par le protocole `SimpleTextOutput` d'UEFI
  (`system::with_stdout`, crate `uefi` 0.42), couleurs du micrologiciel
  (gris clair sur noir, rétablies après un retour d'image :
  `boot/src/menu.rs`).
- Le texte est produit par `galet-bootmenu` (`lib/bootmenu/src/render.rs`),
  `no_std`, **sans allocation**, testé sur l'hôte et sous Miri :
  ```
  Silex boot menu
  > 1. Silex 0.6.0
    2. Windows Boot Manager
  Booting 1 in 5 s - press a number
  ```
  plus les lignes d'entrées écartées, d'entrées en trop (`MoreEntries`),
  et l'issue d'un lancement (`LaunchOutcome`). ASCII seulement.
- Le menu n'apparaît **que s'il y a d'autres systèmes**
  (`entries.kept.shown == 0` → démarrage direct) ; sinon, rien n'est
  affiché avant le noyau, puis `init` peint la couleur de fond de la
  charte (É6 4.2).
- Le **GOP** n'est ouvert que pour **lire** le mode courant et le passer
  au noyau (`boot/src/main.rs`, `framebuffer()` : formats `Rgb` et `Bgr`
  seulement, sinon « absent »).
- Clavier : `SimpleTextInput` (`read_key`, `wait_for_key_event`), touches
  en attente jetées avant chaque premier affichage.
- Aucun allocateur global ; tampons pris dans le pool UEFI
  (`with_pool_buffer`) et rendus.
- Taille : `galet.efi` de version = **86 016 octets** (mesuré le
  2026-12-11) ; ≈ 1 940 lignes dans `boot/src`, ≈ 3 650 dans
  `lib/bootmenu/src` (tests compris). Même chaîne que Jaspe (Rust 1.96.0,
  `rust-toolchain.toml` des deux dépôts).
- Banc : 22 scénarios QEMU qui lisent le menu **sur la série** (OVMF
  recopie la console texte sur la série).

## 2. Ce qu'il faut de Jaspe dans une application UEFI `no_std`

| Besoin | Ce que Jaspe a | Ce qu'on prend | Ce qu'on refuse |
|---|---|---|---|
| Géométrie | `jaspe-geom` (830 lignes, `no_std`, sans dépendance) | tel quel | — |
| Rastérisation | `jaspe-raster` (1 664 lignes, `no_std` + `alloc`, sans `unsafe`) : aplats, pans, contours à pans, strate, filets, masques teintés | tel quel, chemin à **un seul fil** (les bandes parallèles se replient sur un fil, architecture §8) | — |
| Jetons, palette | `jaspe-theme` (lecture du binaire `.tokens`) | une **palette constante générée** (schéma Étincelle, thème sombre, É6 / charte §15.6) — rien à lire au démarrage | lire un thème ou un schéma sur le disque |
| Liste d'affichage | `Item` vit dans `jaspe-ui` (4 400 lignes) | **`Item` et la fonction « liste → pixels » déplacés dans une petite crate** (exigence J-G2) | tirer `jaspe-ui` et `jaspe-widgets` (arbre retenu, focus, routage : sans objet pour un menu de 10 lignes) |
| Texte | `jaspe-text` (6 942 lignes : lecteur TrueType, mise en forme, bidirectionnel, UAX 14) | **rien à l'exécution** : un **atlas de glyphes pré-rastérisés** à la construction (exigence J-G3), lu par un lecteur minuscule ; mise en ligne à l'avance seule (gauche à droite, sans ligature) | analyser une police dans un chargeur en anneau 0 ; **toute** police lue sur le disque |
| Icônes | atlas IconPark | au plus 3 icônes pré-rastérisées (Silex, « autre système », flèche) | images lues sur le disque, SVG |
| Allocateur | `alloc` exigé par `jaspe-raster` | **arène fixe** de 4 Mio prise par `AllocatePages`, allocateur à pointeur (sans libération individuelle), rendue avant le chaînage et avant `ExitBootServices` ; épuisée → repli texte | allocateur global sur le pool UEFI sans borne |
| Sortie | — | dessin dans un **tampon en mémoire vive** de la taille du seul panneau du menu, puis `GraphicsOutput::blt(BufferToVideo)` des zones abîmées ; fond par `blt(VideoFill)` | écrire directement dans le tampon GOP (mémoire *write-combining*, lente à relire) ; changer de mode d'écran |
| Formats de pixels | `Canvas` en `0xFFRRGGBB` | `Blt` d'UEFI prend des pixels `BGRA` quel que soit le format : un seul chemin, valable aussi pour `PixelBitMask` et `BltOnly` | — |
| Clavier | — | `SimpleTextInput` actuel, inchangé | — |
| Fils | — | aucun (UEFI : un seul processeur, pas de fils) | — |
| Échelle | — | ×1, ou ×2 si la largeur du mode ≥ 2 560 px (deux jeux de glyphes) | échelles fractionnaires (charte §14) |

**Flottants** : `jaspe-geom` calcule en virgule fixe 24.8 (`Fixed`) ;
vérifier qu'aucun `f32`/`f64` ne reste sur le chemin pris par Galet
(état SSE de la cible `x86_64-unknown-uefi` à vérifier ; non sourcé).

## 3. Taille et surface d'attaque

**Budget chiffré** (estimations, **non mesurées** : la tâche 1 les mesure) :

| Poste | Aujourd'hui | Avec Jaspe (proposé) |
|---|---|---|
| Code de Galet | 84 Kio | 90 Kio (+ disposition et scène du menu) |
| `jaspe-geom` + `jaspe-raster` (partie prise) | — | ≈ 35 Kio |
| Liste d'affichage + lecteur d'atlas (J-G2, J-G3) | — | ≈ 12 Kio |
| Palette constante, 3 icônes | — | ≈ 4 Kio |
| Atlas : ≈ 200 glyphes (ASCII, Latin-1, `œ Œ € ’ « » …`), graisses 400 et 600, 16 px (×1) et 32 px (×2), masques A8 compressés par plages | — | ≈ 75 Kio |
| **Total** | **84 Kio** | **≈ 216 Kio — plafond proposé 256 Kio**, vérifié par `xtask dist` |

Option écartée : `jaspe-text` + police à l'exécution ≈ +150 Kio de code
et +114 Kio de police (Atkinson Hyperlegible Next, `assets/fonts`) →
≈ 370 Kio, et 7 000 lignes d'analyse de police en anneau 0.

**Surface d'attaque** : elle **n'augmente pas en entrées** — c'est la
règle. Le menu graphique ne lit **rien** de plus que le menu texte :
toutes ses données (glyphes, palette, icônes) sont compilées dans le
binaire. Les seules données hostiles restent celles d'aujourd'hui
(variables `Boot####`, ESP, touches ; 02 §5) ; les **libellés** des autres
systèmes (UTF-16 venu des variables) sont tracés glyphe par glyphe,
caractère absent → glyphe de remplacement, longueur bornée et tronquée
(`…`) à la largeur de la ligne. Le code ajouté est sans `unsafe` (hors
l'appel `blt` de la crate `uefi`), sans allocation au-delà de l'arène, et
déterministe (mêmes pixels pour les mêmes entrées : sommes de contrôle).

## 4. Repli en texte

Galet garde le menu texte actuel, et l'emploie quand :

- aucun GOP n'est trouvé, ou `blt` échoue (une fois → texte jusqu'à la
  fin) ;
- le mode est trop petit (< 640 × 400) ;
- l'arène ne peut pas être prise ;
- fonctionnalité de construction `text-menu` (banc de test) ;
- après un retour d'image qui a laissé la console en mode texte : on
  repeint le fond puis le menu ; si `blt` échoue, texte.

Les **messages d'erreur fatals** (`unsupported CPU: no NX`, noyau
invalide…) restent en texte : ils doivent s'afficher même quand tout le
reste a échoué ; en mode graphique, l'écran est d'abord effacé par
`SimpleTextOutput::reset`.

**Banc de test** : en construction de test, chaque ligne du menu est
aussi écrite sur la **série** par `EFI_SERIAL_IO_PROTOCOL` (pas par
`ConOut`, qui écrirait du texte par-dessus l'image) avec les **mêmes**
chaînes qu'aujourd'hui : les 22 scénarios restent valables sans
modification.

## 5. Dépendance entre dépôts

- Galet épingle Jaspe **par révision git**, comme il épingle Basalte :
  ```toml
  [workspace.dependencies]
  jaspe-geom    = { git = "https://github.com/silex-forge/jaspe.git", rev = "<sha>" }
  jaspe-raster  = { git = "https://github.com/silex-forge/jaspe.git", rev = "<sha>" }
  jaspe-display = { git = "https://github.com/silex-forge/jaspe.git", rev = "<sha>" }   # J-G2
  jaspe-atlas   = { git = "https://github.com/silex-forge/jaspe.git", rev = "<sha>" }   # J-G3, lecteur no_std
  [build-dependencies]   # dans boot/ : construit l'atlas sur l'hôte, rien n'est embarqué
  jaspe-atlas-build = { git = "https://github.com/silex-forge/jaspe.git", rev = "<sha>" }
  ```
- Un test de `xtask` vérifie que **toutes** les dépendances `jaspe-*`
  nomment la même révision (comme pour les cinq `basalte-*`).
- Développer les deux à la fois : `--config 'patch."https://github.com/silex-forge/jaspe.git".jaspe-raster.path="../jaspe/crates/jaspe-raster"'`, comme pour Basalte (README de Galet).
- La police d'où l'atlas est tiré est celle du dépôt Jaspe **à la même
  révision** (`assets/fonts`, licence OFL, NOTICE recopiée dans celle de
  Galet) ; l'atlas produit a une somme vérifiée par un test (constructions
  reproductibles).
- Sens de la dépendance : Jaspe ne connaît pas Galet ; il s'engage
  seulement à garder la partie « démarrage » (J-G1 à J-G8) construite pour
  la cible UEFI dans son intégration continue.

## 6. Maquette (texte)

Écran 1280 × 800, fond `bureau` uni (la même couleur que peindront
`init` puis le compositeur : la transition vers Silex est sans saut).
Panneau `eleve`, pans de 4 px, strate de 2 px, centré :

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                                                                              │
│                                                                              │
│              ◢■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■◣                │
│              ■  ◆ Silex                                       ■                │
│              ■  Choisissez un système                          ■               │
│              ■ ───────────────────────────────────────────── ■                │
│              ■ ▌1  ◆ Silex 0.6.0                    ◀ défaut ■   ← ligne choisie :│
│              ■  2  ○ Windows Boot Manager                     ■     fond `selection`,│
│              ■  3  ○ ubuntu                                   ■     filet d'accent │
│              ■  4  ○ UEFI Shell                               ■     `encre` à gauche│
│              ■ ───────────────────────────────────────────── ■                │
│              ■  Démarrage de 1 dans 5 s                       ■   ← compte à rebours│
│              ■  ↑ ↓ choisir · Entrée démarrer · 1 – 9         ■     (seule zone  │
│              ◥■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■■◤      redessinée)  │
│                ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀   ← strate     │
│                                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
```

- Titre en 600, le reste en 400 ; focus = la ligne choisie (anneau à pans
  `focus`, charte) — jamais la couleur seule (charte, principe 4 : filet
  et marque `◀ défaut` en plus de la teinte).
- Langue : anglais par défaut (chaînes actuelles), français si la variable
  UEFI `PlatformLang` commence par `fr` (deux catalogues compilés, choix
  par énumération validée ; rien d'autre n'est lu). Les chaînes de la série
  restent en anglais, stables pour le banc.
- Aucune animation, aucun curseur clignotant ; une touche ou une seconde
  du compte à rebours ne redessinent que leur ligne.

## 7. Tâches TDD et critères de fin

Version visée : Galet **0.2.0** (fonctionnalité). Chaque tâche : tests
d'abord, `cargo xtask check` vert.

| # | Tâche | Tests écrits d'abord |
|---|---|---|
| 1 | **Mesure** : prototype qui lie `jaspe-raster` + un atlas factice dans `galet.efi` ; taille réelle consignée ; budget de §3 confirmé ou revu | `xtask` : seuil de taille (échoue au-delà de 256 Kio) |
| 2 | `galet-bootmenu::layout` (pur) : taille d'écran, nombre d'entrées, `MoreEntries` → rectangles du panneau, des lignes, du compte à rebours ; échelle ×1/×2 ; troncature des libellés | propriétés : tout rectangle dans l'écran, lignes disjointes, 1 à 9 entrées + « plus », de 640 × 400 à 3 840 × 2 160 |
| 3 | `galet-bootmenu::scene` (pur) : état du `Menu` → liste d'`Item` (J-G2) et zones abîmées | changer la sélection n'abîme que deux lignes ; une seconde du compte à rebours n'abîme que sa ligne |
| 4 | Rendu sur l'hôte : scène → pixels (`jaspe-raster`) ; images de référence (PPM) et leurs sommes | 3 résolutions × 3 états ; libellé hostile (UTF-16 non imprimable, 500 caractères) → glyphe de remplacement, troncature |
| 5 | Atlas construit par `build.rs` (J-G3) ; somme de l'atlas figée | reproductibilité : deux constructions, même somme |
| 6 | Arène (`AllocatePages`, 4 Mio) et sa restitution | scénario `selftest` existant : `boot: freed` après menu graphique et chaînage |
| 7 | `boot` : cible `Blt` (tampon du panneau → écran), choix sortie graphique ou texte (`choose_output`, pur, testé) | scénario `menu-text-fallback` (QEMU sans GOP : `-vga none` + OVMF, à vérifier) → menu texte identique à aujourd'hui |
| 8 | Recopie série en construction de test | les 22 scénarios existants passent **sans changer une ligne attendue** |
| 9 | Scénarios nouveaux : `menu-gfx` (capture QMP `screendump`, somme ; lignes série), `menu-gfx-hidpi` (mode 2 560 × 1 600 → échelle 2), `menu-gfx-keys` (flèches, chiffres, `Entrée`), `handoff-color` (dernière image avant le saut = couleur `bureau`) | — |
| 10 | Documentation : README de Galet (dépendance Jaspe, épinglage, repli), CHANGELOG, NOTICE (OFL) ; version 0.2.0 | vérificateur de liens de Silex |

**Critères de fin** : `galet.efi` ≤ 256 Kio ; aucune entrée lue de plus
qu'en 0.1.2 (revue : liste des appels UEFI comparée) ; 22 + 4 scénarios
verts sous KVM et TCG ; Miri sur `galet-bootmenu` ; repli texte prouvé ;
même révision de Jaspe partout ; images de référence identiques sur deux
machines.

## 8. Ce que cela exige de Jaspe (à transmettre)

| N° | Exigence | Pourquoi |
|---|---|---|
| J-G1 | `jaspe-geom`, `jaspe-raster` et les deux crates ci-dessous se construisent pour `x86_64-unknown-uefi`, `no_std` + `alloc`, sans fonctionnalité `std` par défaut ; un travail de l'intégration continue de Jaspe le vérifie | Galet les épingle |
| J-G2 | **`jaspe-display`** : les types de la liste d'affichage (`Item`, `TextId` ou équivalent pour du texte pré-mis en ligne) et la fonction « liste → `Canvas` » sortis de `jaspe-ui`, sans dépendre de `jaspe-ui` ni de `jaspe-text` ; chemin à un fil ; aucune allocation en régime établi | « même code de rastérisation » que les widgets ; `jaspe-ui` la réexporte (pas de double définition) |
| J-G3 | **`jaspe-atlas`** (lecteur `no_std`, masques A8 compressés par plages, avance par glyphe, glyphe de remplacement, lecture bornée et fuzzée même si embarquée) et **`jaspe-atlas-build`** (outil de l'hôte, sur `jaspe-text` : rastérise un ensemble de caractères donné, à des tailles et graisses données, sortie reproductible) | pas de police analysée dans le chargeur |
| J-G4 | Palette d'un schéma et d'un thème exportable en **constantes Rust générées** (et jetons de métrique : pans, strate, espacements) | rien à lire au démarrage |
| J-G5 | `Canvas` sur un tampon fourni par l'appelant (`&mut [u32]`, pas en pixels), rognage au tampon | tampon du seul panneau |
| J-G6 | Discipline de version pour ces crates : un changement d'API est noté « touche Galet » dans le CHANGELOG de Jaspe | épinglage par révision |
| J-G7 | Taille rapportée par l'intégration continue de Jaspe pour le sous-ensemble « démarrage » (cible : ≤ 48 Kio de code pour J-G2 + lecteur J-G3) | budget de §3 |
| J-G8 | Aucun `unsafe`, aucun flottant sur ce chemin (à vérifier pour la cible UEFI) | anneau 0, avant le noyau |

## Sources

- Code de Galet lu le 2026-12-11 : `boot/src/main.rs` (`framebuffer()`), `boot/src/menu.rs`, `lib/bootmenu/src/render.rs`, `boot/Cargo.toml`, `rust-toolchain.toml` ; taille de `target/x86_64-unknown-uefi/release/galet.efi`.
- Jaspe : `docs/architecture.md` (§2 crates, §3 rendu, §8 fils), `design/charte.md` (§13.2, §14, §15), comptes de lignes des crates (`crates/*/src`).
- Spécification UEFI, protocole `EFI_GRAPHICS_OUTPUT_PROTOCOL.Blt` (format `BGRA` indépendant du mode) — connu, **non relu pour ce document** (à vérifier).
