# rustty, terminal de Silex : inventaire et stratégie d'adaptation

Statut : **proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le 2026-12-11 (noms des projets, des dépôts et des crates mis à jour, chemins de la machine de travail retirés) ; pas encore adoptée en bloc. **Décidé le 2026-12-11** (par le propriétaire) : le système de fichiers est le projet Ardoise, dont les plans A.1 à A.6 font foi pour le format et le cœur ; l'étape 3 garde l'intégration (service `fs` dans le système, `blocksvc`) ; le terminal est rustty (pas de nouvel émulateur), la console réutilise son cœur portable ; `permd` (3.6) passe avant l'interpréteur (3.7) ; lots atomiques, `rename` qui remplace et création exclusive sont ajoutés ; la question de licence de rustty est levée (MIT OR Apache-2.0 depuis 0.1.0-alpha.199) ; le jalon IOMMU 2.5 est adopté ; les pilotes auront leur projet, Quartz ; `silex-spawn` existe dès le jalon 2.3.

« É3 » = [conception de l'étape 3](2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « B2 » = plans de l'étape 2 ([`../plans/etape-2/`](../plans/etape-2/00-decoupage.md)) ; « 00 », « 3.N » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) ; « 01 » à « 05 » = [écarts](etape-3-ecarts.md), [questions](etape-3-questions.md), [menace](etape-3-modele-de-menace.md), [Ardoise](etape-3-ardoise.md), [rustty](etape-3-rustty.md).

Décision du propriétaire : **le terminal de Silex est `rustty`**
(https://github.com/yrbane/rustty, lu à la révision `1b34ee3`, version
`0.1.0-alpha.198`). Aucun nouvel émulateur n'est
écrit. Ce document remplace, dans les plans de l'étape 3, tout ce qui
prévoyait un modèle `silex-term` écrit pour Silex (É3 §11.1). Les
constats sont tirés du code (chemins cités) ; les comptes de lignes sont
ceux de `wc -l` sur `src/` (tests compris).

## 1. Ce qu'est rustty aujourd'hui

- Espace de travail de six crates, licence **GPL-3.0-only** à la
  révision lue (`Cargo.toml`, `LICENSE`, README « Licence ») — **passé
  sous MIT OR Apache-2.0 le 2026-12-11** (0.1.0-alpha.199, R1 levé), 943 fonctions `#[test]`,
  dont 260 dans `rustty-vt`. Aucun test de propriétés ni fuzzing dans
  `rustty-vt` (`proptest` est déclaré dans l'espace de travail, aucune
  occurrence dans `rustty-vt/src`).
- 397 crates dans `Cargo.lock` (dépendances transitives comprises).
- `unsafe` : 5 occurrences hors macOS (`rustty-pty/src/cwd.rs`, un
  `geteuid` dans `config_watch.rs`) ; `rustty-vt`, `rustty-layout`,
  `rustty-config` n'en ont aucune.

## 2. Inventaire crate par crate

| Crate | Lignes | Rôle | Dépendances tierces (licence) | Dépend de l'hôte | Portable sur Silex |
|---|---|---|---|---|---|
| `rustty-vt` | 7 251 | automate VT (par `vte`), grille, lignes, scrollback, reflow, SGR, modes, jeux de caractères, tabulations, liens OSC 8, presse-papiers OSC 52 (en événement), réponses DA/DSR (`term/reports.rs`), graphiques du protocole kitty (APC, `graphics/`, `apc.rs`), instantanés (`snapshot.rs`) | `vte` 0.15 (Apache-2.0 OR MIT), `unicode-width` 0.2 (MIT OR Apache-2.0), `base64` 0.23 (MIT OR Apache-2.0), `image` 0.25 (MIT OR Apache-2.0 ; PNG), `bitflags` 2 (MIT OR Apache-2.0) | peu : `std::sync::Arc`, `std::time::Instant` (2), collections de `std` ; aucun fil, aucun fichier, aucun réseau | **oui, après extraction** : le cœur (sans graphiques) est de la logique pure, portable en `no_std` + `alloc` (voir 4.1) |
| `rustty-layout` | 1 440 | arbre des splits et des onglets, géométrie, insertion | aucune | aucune (`std::mem`, `std::cmp`) | **oui, tel quel** (passage `no_std` + `alloc` trivial) |
| `rustty-config` | 2 841 | configuration TOML, raccourcis, couleurs, barre de titre, actions | `toml` 0.9, `serde` 1, `bitflags` 2, `thiserror` 2 (toutes MIT OR Apache-2.0), `directories` 6 (MIT OR Apache-2.0) | `std::fs`, `std::path`, `std::os::unix` (permissions), `directories` (dossiers XDG) | **logique oui, lecture non** : la lecture des fichiers et les dossiers passent par `std` de Silex (Pyrite, étape 4) et l'espace de noms `/config` ; `directories` à remplacer |
| `rustty-pty` | 1 238 | pseudo-terminal, lancement du shell, lecteurs sur fils, dossier courant du processus | `portable-pty` 0.9 (MIT), `thiserror` | entièrement : pty Unix, `std::thread`, `mpsc`, `libc` | **non** : remplacé par un dos Silex (`silex-proto-term`, section 4.3) |
| `rustty-render` | 8 211 | rendu GPU (`wgpu`), polices (`fontdb`, `swash`), atlas de glyphes, chrome (barre de titre, flou) | `wgpu` 30, `bytemuck` 1, `pollster`, `swash` 0.2 (Apache-2.0 OR MIT), `fontdb` 0.24 (MIT), `unicode-width` | GPU, polices système | **non avant longtemps** : remplacé au bureau par un dos de rendu sur processeur (Jaspe) |
| `rustty` (application) | 15 699 | fenêtre (`winit`), boucle, onglets, souris, clavier (`keyboard/encode.rs`), collage (`paste_bytes`), liens (`xdg-open`, `external.rs`), presse-papiers (`arboard`), rechargement de la configuration (`notify`), orthographe par **LanguageTool en HTTP** (`spell/client.rs`, `ureq`), commande `img` qui télécharge une image par HTTP (`img_fetch.rs`), macOS | `winit` 0.30 (Apache-2.0), `arboard` 3, `notify` 8 (**CC0-1.0**), `ureq` 3, `image` (PNG, JPEG, GIF, WebP, BMP), `serde_json`, `toml_edit`, `tracing`, `parking_lot`, `anyhow`, `wgpu`, `pollster`, `directories`, `base64`, `libc` | fenêtrage, presse-papiers, réseau, processus externes, système de fichiers | **partiellement** : la logique des modèles (`model/`, `tab.rs`, `workspace*.rs`, `keyboard/encode.rs`, `mouse/encode.rs`) est réutilisable ; tout le reste se branche sur Jaspe, le compositeur, `permd` et `session` |

## 3. Écarts entre rustty et les règles de Silex

| N° | Écart | Règle de Silex | Constat dans rustty | Recommandation |
|---|---|---|---|---|
| R1 | **Licence GPL-3.0-only** (**levé le 2026-12-11** : MIT OR Apache-2.0 depuis 0.1.0-alpha.199) | Silex et ses projets sont sous MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE` de chaque dépôt) | `license = "GPL-3.0-only"` | le propriétaire, seul auteur, **relicencie les crates réutilisées par le système** (`rustty-vt`, `rustty-layout`, au moins) en MIT OR Apache-2.0, ou tout rustty. Sinon la console (service du système) ne peut pas lier `rustty-vt` sans devenir GPL-3 ; rustty lui-même pourrait rester une application GPL livrée à côté (agrégat), mais la console devrait alors avoir son propre automate — ce que la décision du propriétaire exclut. Question Q-T1 |
| R2 | Dépendances tierces à l'exécution | « aucune dépendance tierce à l'exécution sauf primitive cryptographique auditée » (README des spécifications, 8 ; le mot « auditée » reformulé le 2026-12-11, CE §4.7 : écart assumé pour les crates sans audit publié) | `rustty-vt` : 5 crates tierces ; l'application : plus de 20 directes, 397 transitives | dans le cœur extrait : `vte` → automate DEC écrit dans `rustty-vt` (≈ 400 lignes, diagramme de vt100.net, É3 §11.1) ; `unicode-width` → table générée à la construction ; `base64` → décodeur de 60 lignes ; `bitflags` → constantes ; `image` → hors du cœur (fonction `graphics`). L'application de bureau, elle, se construit sur `std` de Silex et Jaspe : ses dépendances restantes sont tranchées une à une à l'étape 6 (Q-T2) |
| R3 | Pas de fuzzing de l'automate | entrées hostiles fuzzées (règle) | aucun test de propriétés dans `rustty-vt` | fuzzing maison du cœur (générateur déterministe, 10⁵ cas, 10⁷ en long) avant l'usage par la console : grille toujours valide, travail borné par octet, mémoire bornée |
| R4 | **OSC 52 en écriture accepté par défaut** | le presse-papiers est une ressource (`clipboard-read` côté lecture ; l'écriture passe par le compositeur, étape 6) ; un programme ne remplit pas le presse-papiers de l'utilisateur sans geste | `osc52_clipboard: true` par défaut (`rustty-config/src/sections.rs:54`) ; la lecture (`?`) est refusée (`term/osc.rs`, bien) | sur Silex : écriture OSC 52 **désactivée par défaut**, et quand elle est permise, notification visible « <programme> a copié <n> caractères » ; taille bornée (aujourd'hui seule la charge APC est bornée, pas le texte décodé de l'OSC ; borne à poser, 64 Kio) |
| R5 | Titre (OSC 0/2) non nettoyé | textes non fiables : contrôles et contrôles bidirectionnels retirés, longueur bornée (É3 §14.7 ; Jaspe, architecture §10) | `set_title_from_params` recolle les paramètres en `from_utf8_lossy`, sans retrait des contrôles bidirectionnels ni borne de longueur propre (la borne vient de `vte`, à vérifier) ; seul l'affichage tronque (`fit_title`) | retirer C0, C1, DEL, U+202A–U+202E, U+2066–U+2069, U+200E/F ; borne 256 octets ; jamais de rapport de titre (CSI 21 t absent aujourd'hui : à garder absent, test de non-régression) |
| R6 | Liens OSC 8 ouverts par l'ouvreur du bureau | lancer une autre application = ressource `launch:<id>` de `permd` ; le geste de l'utilisateur est l'accord | filtre de schémas (`[links] schemes`, `effects.rs:258`) puis `xdg-open` | sur Silex : clic → `session.open(uri)` qui montre l'URI réelle (pas le texte du lien) et demande par `permd` ; schémas permis par défaut : `https` seulement (`file:` refusé : il désignerait un chemin hors de toute capacité) |
| R7 | Réseau depuis le terminal | aucune donnée de l'utilisateur ne sort sans capacité réseau accordée | orthographe par **LanguageTool en HTTP** (le texte survolé part sur le réseau) ; `img` télécharge par HTTP | fonctions retirées de la version Silex jusqu'à l'étape 7 ; ensuite derrière une demande `network` déclarée (`[network] connect = ["tcp 443 hosts(…)"]`) et désactivées par défaut |
| R8 | Graphiques du protocole kitty : décodage d'images dans le terminal | un analyseur d'entrée hostile tourne de préférence dans un processus sans capacité (Géode D7, Pyrite) | `image` décode PNG (et JPEG, GIF, WebP, BMP dans l'application) dans le processus du terminal ; bornes présentes (`MAX_SIDE` 8192, `MAX_ALLOC` 256 Mio, `MAX_APC` 96 Mio, `QUOTA` 256 Mio, support `file`/`temp`/`shm` refusé : `chunks.rs:143`, bien) | hors console ; au bureau : décodage par un processus sans capacité (comme `geode-parse`) ou fonction `graphics` désactivée ; bornes ramenées sous le quota mémoire de l'application (256 Mio + 320 Mio de placements dépasse le quota par défaut de 128 Mio d'un programme) |
| R9 | Collage | collage encadré : retirer la marque de fin du texte collé | `paste_bytes` retire `ESC[201~` en mode encadré et filtre les contrôles hors mode ; **en mode encadré, les autres contrôles (dont `ESC`) passent** | en mode encadré, retirer aussi tout `ESC` et les C1 (un `ESC[201~` fabriqué autrement, par exemple scindé, ou une séquence qui change de mode) ; garder `\t` et `\r` ; test sur un texte collé contenant `ESC[20` + `1~` et `ESC` isolés |
| R10 | Rapports (réponses du terminal) | aucune réponse ne recopie une donnée fournie par le programme (HD Moore 2003) | DA1, DA2, DSR 5 et 6 seulement (`term/reports.rs`) ; pas de rapport de titre, pas de DECRQSS, OSC 52 `?` refusé | conforme ; tests de non-régression qui envoient CSI 21 t, DECRQSS, OSC 52 `?`, OSC 50 et vérifient qu'aucun octet ne revient |
| R11 | Chaîne de configuration rechargée à chaud par `notify` | pas de surveillance de fichiers dans Ardoise à l'étape 3 (É3 §9) | `notify` 8 (CC0-1.0) | rechargement sur demande (menu, raccourci) sur Silex ; une notification de changement d'Ardoise est une évolution possible (04, « surveillance ») |
| R12 | Fils et horloge dans le cœur | le cœur doit être sans IO, horloge injectée | `std::time::Instant` dans `rustty-vt` (2 usages) | trait `Clock` injecté, ou l'appelant fournit l'instant |

## 4. Stratégie d'adaptation

### 4.1 Frontière à dégager dans rustty (avant le jalon 3.5)

Une nouvelle crate **`rustty-vt-core`** (nom proposé), extraite de
`rustty-vt` dans le dépôt rustty :

- `#![no_std]` + `alloc`, **sans dépendance tierce**, sans `unsafe`,
  licence MIT OR Apache-2.0 (R1) ;
- contenu : automate DEC (remplace `vte`), grille, lignes, scrollback
  compacté, reflow, SGR, modes (DECSET/DECRST : 1, 6, 7, 25, 47, 1047,
  1049, 2004, souris 9/1000/1002/1003/1006, 1004), jeux de caractères,
  tabulations, rapports DA/DSR, titre (nettoyé, R5), OSC 52 en
  **événement** seulement (la politique est chez l'appelant, R4), liens
  OSC 8 (fonction `links`, désactivée par la console), table de largeur
  générée, encodage des touches et de la souris
  (`rustty/src/keyboard/encode.rs`, `mouse/encode.rs` y descendent),
  encodage du collage (R9) ;
- sorties : `Outbox` (octets de réponse vers le programme, événements :
  titre, cloche, presse-papiers, lien) — existe déjà (`outbox.rs`) ;
- graphiques : fonction `graphics` (hors du cœur `no_std` minimal ;
  dépend d'un décodeur fourni par l'appelant, trait `ImageDecoder`) ;
- `rustty-vt` devient une façade `std` au-dessus de `rustty-vt-core`
  (graphiques, `image`), et rustty sur l'hôte ne change pas de
  comportement : ses 260 tests de `rustty-vt` passent sur la façade,
  puis migrent vers le cœur.
- **Bornes de travail** (comme Jaspe, architecture §10.2) : paramètres
  CSI ≤ 16, valeurs saturées à 65 535 ; chaîne OSC ≤ 4 Kio ; DCS, PM, SOS
  ignorés ; APC ignoré sans `graphics` ; un octet = O(1) amorti, une
  séquence = O(taille de la grille) au plus (ED, IL, DL) ; mémoire bornée
  par `lignes × colonnes + scrollback` ; C1 sur 8 bits **non reconnus**
  (en UTF-8, U+0080–U+009F sont affichés `U+FFFD`), comme xterm en mode
  UTF-8 (non sourcé : comportement par défaut de xterm à vérifier).

### 4.2 Étape 3 : console texte minimale du système

- **Qui** : `console`, service de **Silex** (pas de rustty). Il possède
  l'écran et le clavier, tient la **ligne système** et les invites de
  `permd`, sert `silex-proto-term` au shell (É3 §10, §11.3).
- **Quoi** : `rustty-vt-core` (modèle), rendu sur processeur par une
  police bitmap PSF (Spleen 12 × 24, `silex-psf`), `silex-keymap`,
  `silex-l10n`. Ni onglets, ni splits, ni souris, ni graphiques, ni liens,
  ni OSC 52, ni titres affichés (un titre n'apparaît **jamais** sur la
  ligne système, qui est réservée au système). Historique 1 000 lignes.
- **Pourquoi pas rustty dès l'étape 3** : rustty exige `std` (étape 4),
  un fenêtrage (étape 6) et un GPU (hors feuille de route) ; la console
  doit exister en mode de secours, sans fichiers, dans l'image de
  démarrage (< 1 Mio). Elle reste le terminal de secours du système
  après l'étape 6.
- Coût : deux rendus (PSF dans la console, Jaspe au bureau) sur un seul
  modèle ; c'est le partage voulu (même automate, mêmes tests).

### 4.3 Étape 6 : rustty au bureau, rendu sur processeur par Jaspe

Ce que cela exige **de rustty** :

1. un trait `Renderer` entre l'application et `rustty-render`
   (aujourd'hui `wgpu` est appelé depuis `rustty/src/gpu_surface.rs`,
   `render_frame.rs`, `renderers.rs`) ; un dos `jaspe` (rastérisation par
   `jaspe-raster`, texte par `jaspe-text`, polices de la charte) ; le dos
   `wgpu` reste pour Linux et macOS ;
2. un trait `PtyBackend` dans `rustty-pty` (aujourd'hui `portable-pty`) :
   dos Unix (actuel) et dos Silex — rustty devient **serveur
   `silex-proto-term`** pour le shell qu'il lance (session dans une
   `Memory` à deux anneaux `silex-ring`, notification « entrée », « place »,
   « événement »), lance le shell par `silex-spawn` avec `user`, `apps` et
   la session (É6 §11) ; `Ctrl+C` devient l'événement « interruption » ;
3. un trait `Clipboard` (compositeur, étape 6 : `Ctrl+Maj+C/V`), un trait
   `Opener` (`session.open` + `permd`), lecture de la configuration par
   `std::fs` sur `/config` (le dossier `config` de l'identité
   `org.silex.terminal`), plus de `directories` ni de `notify` (R11) ;
4. fonctions retirées de la construction Silex : orthographe en ligne,
   `img` par HTTP (R7), macOS ;
5. tests : les tests du modèle (`model_tests.rs`, `workspace_tests.rs`…)
   tournent déjà sur l'hôte ; ajouter un banc `jaspe-ui-headless` (captures
   PPM) pour le dos Jaspe.

Ce que cela exige **de Pyrite (`std` de Silex)** : `std::thread`,
`std::sync::{Arc, Mutex, mpsc}`, `std::time::Instant`, `std::fs` (lecture
de la configuration), `std::process` n'est **pas** requis (le dos Silex
lance le shell par `silex-spawn`, pas par `Command`, parce qu'il doit
nommer `term`, `user`, `apps`) ; `parking_lot` se compile sur la variante
*futex* de `std` (à vérifier). Rien de `libc` (le code `libc` est dans les
chemins Unix seulement).

Ce que cela exige **de Jaspe** : une surface de texte à chasse fixe (le
widget `TerminalView` d'É6 §7.5 peut être *le* dos de rustty plutôt qu'un
second terminal), les 16 couleurs ANSI en jetons (É6 §11).

### 4.4 Plus tard : rendu GPU

Quand des pilotes graphiques existeront (hors feuille de route actuelle :
É2 n'a que `virtio-gpu` en 2D), le dos `wgpu` de rustty sera porté sur
l'API que ces pilotes exposeront. Rien n'est à prévoir aujourd'hui au-delà
du trait `Renderer` (4.3, point 1).

## 5. Le terminal face au modèle de menace

Voir [`03-modele-de-menace.md`](etape-3-modele-de-menace.md), section
« Terminal » : chaque attaque connue y est confrontée au code de rustty,
avec R4 à R10 comme écarts constatés.

## 6. Calendrier

| Quand | Où | Quoi |
|---|---|---|
| maintenant (hôte) | dépôt rustty | R1 levé (licence MIT OR Apache-2.0 depuis 0.1.0-alpha.199), `rustty-vt-core` extrait, `no_std`, sans tiers, fuzzing (R3), R5, R9, R10 en tests |
| jalon 3.5 | Silex | la console emploie `rustty-vt-core` épinglé à une révision (comme `galet.rev` dans Basalte) |
| étape 4 | Pyrite | `std` suffisante pour l'application (4.3) |
| étape 6 | rustty + Jaspe + Silex | traits `Renderer`, `PtyBackend`, `Clipboard`, `Opener` ; dos Jaspe ; R4, R6, R7, R8 appliqués ; `org.silex.terminal` = rustty |
| hors feuille de route | rustty | dos GPU sur les pilotes de Silex |
