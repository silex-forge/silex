# Exigences entre projets

Date : 2026-12-11 (remis à plat en 0.9.1 ; décisions de l'après-midi et état relu en 0.10.2 ; Obsidienne 0.1.0 et écart cryptographique en 0.10.3 ; décisions du contrôleur de la fin d'après-midi en 0.10.4 ; décisions de l'utilisateur en 0.11.0 ; état relu à la tête de chaque dépôt en 0.11.1 ; décisions de l'utilisateur sur les pierres, la palette et les rôles, décisions du contrôleur sur le nonce, le coffre et la signature de Géode, états relus et incohérences reprises en 0.11.2) · Ce document rassemble ce que
chaque projet de Silex attend des autres : pour chaque exigence, **qui
demande, à qui, pour quel jalon, et son état réel aujourd'hui**, vérifié
à la tête committée du dépôt concerné (pas supposé). Il ne remplace pas
ses sources, qui font foi pour le détail.

« Fait » ne vaut que pour ce qui est committé dans un jalon clos ou une
tâche faite ; « en cours » pour un travail commencé ; « à faire » pour le
reste ; « décidé » pour une décision écrite dont rien n'est encore
construit. Rien de ce qui est marqué « à faire » ou « décidé » n'existe
encore dans le code.

## Sources

| Code | Source | Dépôt |
|---|---|---|
| **N** | Ajouts au noyau demandés par les étapes 2 à 7, [`design/README.md`](design/README.md) §7 (N1 à N19) ; N20 : [`design/tout-en-espace-utilisateur.md`](design/tout-en-espace-utilisateur.md) | Silex |
| **E** | Écarts que les pilotes exigent du noyau, [`design/etape-2-ecarts-noyau.md`](design/etape-2-ecarts-noyau.md) | Silex |
| **K, O, P** | Écarts de l'étape 3 (noyau, outillage, pilotes), [`design/etape-3-ecarts.md`](design/etape-3-ecarts.md) §1 | Silex |
| **R** | Écarts entre rustty et les règles de Silex, [`design/etape-3-rustty.md`](design/etape-3-rustty.md) §3 | Silex |
| **V** | Violations du principe P1, [`design/tout-en-espace-utilisateur.md`](design/tout-en-espace-utilisateur.md) §3 | Silex |
| **U, AR-v2, GÉ** | Comptes, connexion, chiffrement, [`design/exigences-2026-12-11.md`](design/exigences-2026-12-11.md) et [`design/comptes-et-connexion.md`](design/comptes-et-connexion.md) | Silex |
| **K-A, VT, GM, O** | Placement des pilotes ([`design/placement-des-pilotes.md`](design/placement-des-pilotes.md) §4.1), coffre de mots de passe ([`design/coffre-de-mots-de-passe.md`](design/coffre-de-mots-de-passe.md) §12), Géode : mise à jour et magasin ([`design/geode-mise-a-jour-et-magasin.md`](design/geode-mise-a-jour-et-magasin.md) §8) ; décisions : [`design/exigences-2026-12-11b.md`](design/exigences-2026-12-11b.md) | Silex |
| **A** | Exigences amont de Pyrite, `docs/exigences-amont.md` | Pyrite |
| **X** | Interfaces attendues des autres projets, `docs/design/conception.md` §7 | Géode |
| **J** | Ce qu'attend Jaspe, `docs/architecture.md` §7 et §11 | Jaspe |
| **J-G** | Ce que Galet attend de Jaspe, [`design/galet-sur-jaspe.md`](design/galet-sur-jaspe.md) §8 | Silex |
| **AR** | Frontière et décisions d'Ardoise, `docs/design/conception.md` §1, §4, §8 | Ardoise |
| **O-X** | Interfaces attendues des autres projets, `docs/design/conception.md` §12 (numérotées X1 à X14 chez Obsidienne ; **renommées ici O-X1 à O-X14**, le préfixe X étant déjà celui de Géode) | Obsidienne |
| **CR** | Écart assumé sur l'audit des crates cryptographiques, CE §4.7 (décision du contrôleur du 2026-12-11), porté par Onyx depuis 0.11.0 | Silex |
| **ONX, NC, LG** | Besoins des clients d'Onyx ; exigences communes à tous les dépôts (pas de C, logos) : décisions de l'utilisateur du 2026-12-11, CE §4.7 et §8 | Silex |

## État des dépôts, vérifié le 2026-12-12

Relu en 0.11.2 à la tête committée de chaque dépôt (`git log -1`, dernier tag, tête du `CHANGELOG.md`, README) ; ce qui n'est que dans un arbre de travail est dit comme tel et ne compte pas.

| Dépôt | Tête committée | Version | Ce qui est fait |
|---|---|---|---|
| Basalte | `51e86e7` | 0.6.9 (dernière étiquette : v0.6.6) | jalons 1.1 à **1.6 clos** (v0.6.6 : relecture finale corrigée en 0.6.2 à 0.6.6, release avec `basalte-0.6.6-esp.tar.gz`) ; **jalon 1.7 (`init`) en cours** : 0.6.7 (deux dettes soldées avant `init`), 0.6.8 (tables ACPI d'`init`), 0.6.9 (`basalte-manifest`, manifeste d'`init`), sans étiquette ; contrôle « aucun C » dans la CI et `xtask check` ; arbre de travail modifié (entrée 0.6.10 « L'écran d'`init` » non committée) |
| Galet | `b202a55` | 0.3.0 (v0.3.0) | menu graphique dessiné par `jaspe-boot` ; **logo de Silex en regard de l'entrée**, icône « autre système » devant les autres, Jaspe 0.40.0 épinglé (palette B, schéma par défaut Galet) ; `galet.efi` de **222 208 octets** sous le plafond de 320 Kio, soit 105 472 octets de marge (chiffres du README de Galet) ; contrôle « aucun C » dans `xtask` (hôte et cible du chargeur) |
| Jaspe | `a72eb08` | 0.41.0 (dernière étiquette : v0.40.0) | 0.40.0 : **palette des pierres** (piste B ; rupture d'API) ; 0.41.0 : **nom et rôle de chaque pierre** (`design/logo/pierres.toml`), garde de la porte de qualité sur les résultats Miri manquants ; onze logos SVG dans `design/logo/` ; **pas de contrôle « aucun C »** ; arbre de travail non relu |
| Pyrite | `8c4ff43` | 0.1.1 | conception et plans, aucun code ; **pas de contrôle « aucun C »** (aucun code) |
| Géode | `e1e228e` | 0.5.2 (dernière étiquette : v0.5.1) | G.1, G.2, **G.3 clos** (`geode-trust`, Ed25519 seul sous interface hybride, place SLH-DSA réservée) ; **relecture indépendante de G.3 : 0 critique, 3 importants** ; 0.5.2 corrige I-1 (clés à torsion), M-1, M-2, S-5 ; I-2 (horloge de référence) et I-3 (numéro maximal d'un éditeur) ne sont corrigés que dans l'arbre de travail (entrée 0.5.3 « L'heure tenue »), non committé ; conception 0.4.2 (D42 à D47, jalons G.7, G.8, G.12, G.14) ; contrôle « aucun C » dans `check.sh` |
| Ardoise | `e408666` | 0.3.1 (v0.3.1) | A.1 ; relecture adversariale n° 1 ; **format v2 committé** (0.3.0 : en-tête lié à sa position sur chaque bloc de métadonnées ; 0.3.1 : `mkfs` en flux) avec les réservations du chiffrement (contenus et noms) ; Ardoise lit le v2, n'écrit pas encore en ligne (A.2) ; contrôle « aucun C » dans `check.sh` ; arbre de travail modifié (entrée 0.3.2 non committée) |
| rustty | `fe3fe12` | 0.1.0-alpha.199 | terminal alpha sur l'hôte ; MIT OR Apache-2.0 ; **pas de contrôle « aucun C »** |
| Obsidienne | `d9ad0ef` | 0.2.3 (v0.2.3) | O.1 clos (0.2.0) ; dépend d'Onyx (0.2.1) ; 0.2.2 : format « v1 » **gardé** malgré le changement d'octets ; **O.2, tâche 1** (0.2.3 : `obsidienne-core`, stockage du coffre aux noms typés) ; contrôle « aucun C » dans `check.sh` |
| Onyx | `075d531` | 0.7.1 (v0.7.1) | `onyx-crypto` ; 0.2.0 Ed25519 et SHA-256 en flux ; 0.3.0 fonctionnalités Cargo et Wycheproof ; 0.4.0 à 0.7.1 : **relecture adverse `onyx-review-1` corrigée jusqu'au bout** (« Fin des corrections », 0.7.1), octets dérivés changés en 0.4.0 ; **aucun audit publié** des primitives employées, audit exigé avant toute 1.0 ; contrôle « aucun C » dans `check.sh` et la CI |
| Silex | ce dépôt | 0.11.2 | documents seulement ; étapes 2 à 7 pas commencées ; version découplée des jalons (CE §5) |
| Quartz | — | — | n'existe pas : créé à l'ouverture de l'étape 2 (décidé le 2026-12-11) |

## 1. Ce que l'on attend de Basalte (le noyau)

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| N1, N2, N7, N9, N12 | Modes de cache `UC`/`WC`, arène DMA et `memory_physical`, `handle_info`, projections qui survivent à la `Memory`, étiquettes de 64 bits | étapes 2, 3 ; Jaspe (J) ; Géode (X1) | 1.4 | fait |
| N3 | Message MSI d'un `Interrupt` ; interruption dirigée vers un cœur | étape 2 | 1.4 ; dirigée : 1.8 | MSI fait ; dirigée à faire |
| N5, N8, N11, N13, N16, N17, N18 | Heure réelle, `process_grant` et mort des descendants, comptes, budget par groupe, priorités, TLS, `futex` | étapes 2, 3, 4 ; Géode (X2) | 1.5 | fait (jalon clos) |
| N4, N6, N19 | Échéances absolues, `PeerClosed`, plusieurs receveurs | étapes 2, 3 | 1.6 | **fait** (jalon 1.6 clos, Basalte 0.6.0) |
| — | Notifications et interruptions liées à une `Endpoint` | étapes 2, 3 | 1.6 | **fait** (0.5.25 ; jalon clos en 0.6.0) |
| N15 | Révocation par étiquette (`endpoint_revoke`) | étape 3 (`permd`) | 1.6 | **fait** (0.5.26 ; relecture finale, 0.6.2 : annule aussi les appels en file et les réponses en attente qui portent l'étiquette) |
| N10 | Tables ACPI en lecture seule pour `init` | étape 2 | 1.7 | à faire |
| N14 | Affinité par processus (`process_set_cpus`) | étape 3 ; Géode (X2) | 1.8 | à faire |
| N20 | Objet `IoPort` (plage de ports par la carte d'E/S du TSS), donné au seul service `power` (P1, V10) | Silex (comptes, arrêt ordonné) | avant l'arrêt ordonné (étape 3) ; jalon du noyau à fixer | à faire (proposé) |
| E4 | Géométrie du tampon GOP passée à `init` | étape 2 | 1.7 (sinon 2.2) | à faire |
| E6 | Genres `boot-image` et `registry:` dans le manifeste d'`init` | étape 2 | 1.7 | à faire |
| E7 | Sortie « définitive » d'un service (pas de relance) | étape 2 | 1.7 | à faire |
| E8 | Mort spontanée d'un processus = mort de ses descendants | étape 2 ; étape 3 (K3) | à vérifier avant 1.8, au plus tard 2.4 | à vérifier |
| E2 | Affinité par fil (`ThreadSpec` version 2) | étape 2 | 1.8 | à faire |
| E9 | Numéro du cœur lisible en mode utilisateur (`rdtscp`) | étape 2 | 1.8 | à vérifier |
| E1 | IOMMU (VT-d) : DMA par fonction, remappage des interruptions (P1, V1) | étape 2 | 2.5 (adopté le 2026-12-11) | à faire |
| E3 | Révocation des projections d'une `Memory` dérivée | étape 2 | 3.1 (non exigé à l'étape 3 : K5) | à faire |
| E5 | Attente courte sans battement (TSC-deadline) | étape 2 | étape 6 ou à la première mesure | plus tard |
| E10 | Taille de l'arène DMA (16 Mio) | étape 2 | — | rien à faire |
| K1 | `memory_read` / `memory_write` (copie entre l'appelant et une `Memory`) ; revient sur la décision de 0.5.7 | étape 3 (`fs`) ; Ardoise (Q3) | 1.8 | à faire (à relire) |
| K2 = A3 | `PT_TLS` accepté par `basalte-elf` (chemin des exécutables indépendants de la position) | étape 3 ; Pyrite | avant 3.1 | à faire |
| K4 = A9 | Adresse de faute **et `rip`** rendus au parent par `process_status` | étape 3 ; Pyrite | 1.7 | partiel (adresse rendue, `rip` absent) |
| K7 | Genre `quota = rest:<pourcentage>` dans `basalte-manifest` | étape 3 (interpréteur) ; Pyrite | 1.7 | à faire |
| K8 = A10 | `RDRAND` sous TCG ; machine de test avec et sans `RDRAND`, 8 Gio, 8 vCPU | étape 3 ; Pyrite | maintenant (banc) | à vérifier |
| K9 | Borne écrite du nombre de poignées par processus, `QuotaExceeded` | étape 3 | référence | à faire |
| O1 | Explorateur d'entrelacements en crate (`basalte-interleave`), utilisable hors du noyau | étapes 2, 3 | 1.8 | **fait** (crate sans dépendance ni `unsafe`, SC et x86-TSO, 0.5.25) ; usage hors du noyau à prouver en 2.3 |
| A2 | Projections contiguës de plusieurs Gio fusionnées | Pyrite | 1.8 | à faire (bloquant pour Pyrite) |
| A12 | Nombre de fils et de processus d'une construction : mesure | Pyrite | 1.8 (mesure) ; 3.6 (quotas) | à faire |
| V2 | `init` abandonne ce qu'il a donné (tampon GOP, tables ACPI, image de démarrage) ; série réduite en construction livrée (V19) | Silex (P1) | 1.7, 1.8 | à faire (décidé) |
| X1 | `Memory` remplie, **scellée**, transférée puis projetée en exécution par un autre processus | Géode (G.9 ; G.7 avant la renumérotation de Géode 0.4.2) | 1.5 | partiel : le sceau existe, aucun scénario ne prouve le cas exact (voir incohérences) |
| X2 | Quotas, budget, affinité fixés par le lanceur ; `clock_now(Utc)` ; aléa pour `geode-fetch` | Géode (G.9) | 1.4 à 1.8 | quotas, budget, horloge faits ; affinité à faire (1.8) |
| J | Étiquette posée par la session (N12), `handle_info` avant projection (N7), pas de faute si un client détruit sa `Memory` (N9) | Jaspe (compositeur) | 1.4 | fait |
| K-A6 | Aller-retour `call`/`reply` suivi à chaque jalon ; viser ≤ 1,2 µs **sans retirer de protection** | Silex (pilotes hors du noyau, décidé par le propriétaire le 2026-12-11) | chaque jalon | suivi : banc `ipc-bench` livré (1.6, tâche 7) ; 1 392 ns en profil « performance » sur la machine de développement, 1 521 ns sur l'intégration continue (0.5.27), sous la borne de 5 000 ns ; la cible de 1,2 µs est déclarée manquée par Basalte |
| K-A-irq | Banc `irq-latency` : interruption → pilote réveillé, mesuré (le dossier l'**estime** à 0,8–1 µs) | Silex (placement des pilotes §1.1) | 1.6 ou 1.8 | à faire (demandé) |
| P1.14 | **Écran de panique** : texte seul, minimal, dans le tampon GOP reçu au démarrage ; aucune entrée, glyphes fixes | Silex (contrôleur, 2026-12-11, liste fermée de P1) | à fixer par Basalte (après 1.7, qui passe la géométrie du GOP, E4) | décidé ; à faire |
| O-X14 | Révoquer une capacité `Memory` après une lecture (`OneShot`, remise unique d'un secret) — voir §8.1 | Obsidienne (O.4) | — (avant O.4) | à faire : rien pour une `Memory` à la tête `51e86e7` (seules les poignées d'`Endpoint` se révoquent par étiquette) ; à défaut, `vaultd` réécrit la zone à zéro au bout de 5 s |

## 2. Ce que l'on attend de Galet (le chargeur)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| — | Suivre le protocole de démarrage de Basalte (`basalte-boot-info`, `-paging`, `-elf`, `-arch`, `-tsc`, révision épinglée) ; Basalte épingle Galet en retour (`galet.rev`) | Basalte | à chaque changement du protocole | **à jour** (relu le 2026-12-11 à Galet 0.2.0 ; Galet 0.3.0 n'y touche pas) : Galet épingle Basalte 0.6.0 (`d09f6c3`) ; aucun des quatre commits de Basalte depuis ne touche les crates du protocole (vérifié le 2026-12-11) ; en retour, Basalte épingle Galet 0.1.3 (`16c979a`), une version derrière 0.2.0 |
| E4 | Tampon GOP et géométrie dans `BootInfo` | étape 2 | 1.7 | fait (déjà dans `BootInfo`) |
| G-0.2 | Menu sur Jaspe, plafond vérifié à la construction (**320 Kio**, relevé par l'utilisateur le 2026-12-11), aucune entrée de plus que le menu texte, repli en texte ; variante la plus complète qui tient dans le plafond | Silex (exigence « Il faut que galet utilise l'ui de jaspe ») | Galet 0.2 | **fait** (Galet 0.2.0, puis 0.3.0 `b202a55` : `jaspe-boot`, **222 208 octets** sous 327 680, `cargo xtask size` à chaque commit et en CI ; menu texte gardé en repli) |
| — | Vérifier la signature de `kernel.elf` et `boot.img` avant toute analyse ; étendre PCR 4 ; préalable à tout scellement TPM (I11) | Silex (comptes, P1) ; Géode (X14) | « démarrage vérifié » (après l'étape 7, plus tôt sous `swtpm`) | à faire |
| X14 | Un démarrage vérifié futur mesure `geoded` et `geode-store` | Géode | — | plus tard |
| GA-L1 | **Logo de Silex en regard de l'entrée** Silex du menu (demande de l'utilisateur du 2026-12-11) : `BootMenu::with_icons` avec `BootIcon::Silex`, Jaspe ≥ 0.40.0 épinglé | l'utilisateur ; Jaspe (mécanisme) | Galet 0.2.x | **fait** (Galet 0.3.0, `b202a55` : logo de Silex pré-rendu depuis le fichier SVG canonique de Jaspe, icône « autre système » devant les autres entrées, Jaspe 0.40.0 épinglé, `cd04900`) |
| NC-1 (Galet) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **fait** (Galet 0.3.0 : contrôle `no-c` de `xtask`, une ligne par cible, hôte et cible du chargeur, et CI) |
| GA-B1 | Crate **`galet-bootctl`** (`no_std`, **sans** `alloc`, sans `unsafe`, fuzzée, prouvée exhaustivement) : `BootControl`, `SlotState`, `choose`, `after_attempt`, `confirm` ; Géode en dépend par révision | Géode, Silex (mise à jour du système, décidé le 2026-12-11) | Géode G.8 (plan écrit, 0.4.2) | à faire |
| GA-B2 | Lire le bloc de contrôle `\silex\ctl` (deux copies, la plus haute `seq` valide), **décrémenter `tries_left` avant de lancer** (seule écriture de Galet, tranché au versement), repli sur l'autre emplacement au 3ᵉ essai raté, le dire à l'écran ; charger `\silex\a\` ou `\silex\b\` | Géode, Silex | Géode G.12 (plan écrit, 0.4.2) | à faire |
| GA-B3 | Puis : vérifier la signature de l'ensemble système avant analyse, refuser une version sous `min_version`, porter **plusieurs** clés publiques de racine et accepter leur rotation signée | Géode, Silex | Géode G.14 (plan écrit, 0.4.2) | à faire |

## 3. Ce que l'on attend de Jaspe

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| X9 | Widgets `List` virtualisée, `TextInput`, images en pixels bruts, défilement ; atlas IconPark | Géode (G.11) | 6.1 à 6.3 | liste virtualisée, champ, atlas faits ; défilement présent dans `jaspe-ui` ; widget d'image à confirmer |
| J-G1 | `jaspe-geom`, `jaspe-raster` et les crates ci-dessous construites pour `x86_64-unknown-uefi`, vérifiées par l'intégration continue | Galet | Galet 0.2 | **fait** (Jaspe 0.32.0, `check.sh`) |
| J-G2 | `jaspe-display` : liste d'affichage et « liste → `Canvas` » hors de `jaspe-ui` et de `jaspe-text` | Galet | Galet 0.2 | **fait** (Jaspe 0.33.0) |
| J-G3 | `jaspe-atlas` (lecteur `no_std` fuzzé) et `jaspe-atlas-build` (outil de l'hôte, sortie reproductible) | Galet | Galet 0.2 | **fait** (Jaspe 0.34.0) |
| J-G4 | Palette et jetons de métrique exportés en constantes Rust générées | Galet | Galet 0.2 | **fait** (0.32.0) |
| J-G5 | `Canvas` sur un tampon fourni par l'appelant, rognage au tampon | Galet | Galet 0.2 | **fait** (0.32.0) |
| J-G6 | Changement d'API de ces crates noté « touche Galet » dans le CHANGELOG | Galet | dès J-G1 | **adopté** (0.32.0) |
| J-G7 | Taille du sous-ensemble « démarrage » rapportée par l'intégration continue ; c'est **la mesure** qui choisit la variante de G1 | Galet ; décision G1 | Galet 0.2 | **fait** : variante retenue = vraie boîte à outils sur atlas (`jaspe-boot`, 0.35.0) ; profil de démarrage de 171 520 octets en UEFI en 0.38.0, plafond de Jaspe 176 640 octets (`mesurer.sh`), Galet entier sous 320 Kio |
| J-G8 | Aucun `unsafe`, aucun flottant sur ce chemin | Galet | Galet 0.2 | **fait** (`unsafe_code = "forbid"`, aucun flottant dans le sous-ensemble) |
| J-V1 | Charte : « définitivement » retiré, effets rangés pour une version future, repli opaque ; architecture §3.3 alignée | Silex (exigence 2, V1) | révision de la charte | **fait** dans Jaspe 0.31.0 (`ca835e2`, `docs/design/effets.md`) |
| — | `silex-comp-core` : session par utilisateur, verrouillage, bascule, réservations d'effets (`opacity`, `transform`, rayon d'extension des dégâts) | Silex (6.2, 6.5) | 6.2, 6.5 | à faire |
| — | Jetons de thème et charte, qui font foi pour tout ce qui est dessiné | étape 6 | — | fait (`design/`) |
| VT-J1 | Composant **`MaskedText`** (jamais de texte révélé dans un cache de rendu partagé ; lecteur d'écran : « mot de passe, n caractères ») et invites du coffre (« Remplir pour … ? », focus initial sur « Refuser ») | Obsidienne (O.5, O-X11), Silex (É6 5.9) | 6.6 | à faire |
| VT-J2 | `silex-comp-core` : drapeau de surface **non capturable** ; entrée de presse-papiers **sensible** (un collage, 30 s, jamais à `clipboard-read`, ni aperçu ni historique) ; routage de `silex-proto-fill` | Obsidienne, Silex (É6 5.7–5.9) | 6.6 | à faire |
| J-L0 | Logos : un SVG par pierre dans `design/logo/<pierre>.svg`, copié à l'octet de sa source, somme SHA-256 notée, rendus dérivés par `parse_literal` ; `BootIcon::Silex` pour Galet | l'utilisateur (2026-12-11) | à l'arrivée des dessins | **fait** : onze SVG dans `design/logo/` à la tête `a72eb08` (troisième version, validée par l'utilisateur le 2026-12-11 : « Cette version est bonne (pour le moment !) ») ; logo de Silex rendu dans Galet 0.3.0 |
| J-L1 | **Lanceur plein écran** : widget `LauncherGrid` (grille virtualisée de grandes icônes SVG, recherche dès la première frappe, flèches, `Entrée`, `Échap`, droite-à-gauche, arbre sémantique) ; **sélecteur Alt-Tab** : `AppSwitcher` (rangée d'icônes, titre, rectangles d'aperçu réservés) ; images de référence sur l'hôte et exemple `vitrine` ; **sans animation** sur processeur, transitions décrites seulement | l'utilisateur (2026-12-11), É6 §8.2 | 6.3 | à faire ; la charte § 6.3 dit encore « Pas de grille d'icônes » (incohérence 20) |
| J-E1 | Effets seulement avec le rendu sur carte graphique ; rendu sur processeur opaque et immédiat | l'utilisateur (2026-12-11) | — | **fait** (0.38.0 : `docs/design/effets.md` et charte corrigés ; `Item::Effect` ignoré, prouvé au pixel) |
| NC-1 (Jaspe) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **à faire** : aucune étape de ce genre dans `check.sh` ni dans la CI à la tête `a72eb08` (Jaspe n'a aucune dépendance tierce dans ses crates de bibliothèque) |
| GM-J1 | Fiche du magasin : **avis de confiance** (`TrustNotice` : dépôt, éditeur et depuis quand, rotation récente de clé, reproductibilité), autorisations et quotas demandés en phrases, avertissement de dépôt tiers | Géode (G.11, plan amendé en 0.4.2) | 6.6 | à faire |
| O-X11 | `MaskedText` et composants de `vault-ui` (même besoin que VT-J1) — voir §8.1 | Obsidienne (O.5) | avant 6.6 | à faire (aucune trace à la tête `a72eb08`) |
| J-P1 | **Palette « piste B »** : schéma par défaut Galet, accent `#65D0DC`, schémas nommés d'après les pierres, thème clair sur le gris chaud du silex, thème sombre inchangé, icônes d'une seule teinte | l'utilisateur (2026-12-11 : « ok piste B ») | — | **fait** (Jaspe 0.40.0, rupture d'API ; accent `#65D0DC` lu dans `design/tokens.toml`) |
| J-R1 | **Rôle sous le nom de chaque pierre** (« Sous le nom de chaque pierre il faut le nom de ce que c'est : exemple Basalte Kernel / Galet Amorceur ... »), en chaînes localisables | l'utilisateur (2026-12-11) | — | **fait** dans Jaspe 0.41.0 (`design/logo/pierres.toml`, charte) ; lanceur et Alt-Tab pas encore écrits |

## 4. Ce que l'on attend de Pyrite

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| J | `std` pour `x86_64-unknown-silex` | Jaspe, étape 6 | étape 4 | à faire |
| X13 | `sbuild` déterministe et étape `package` qui appelle `geode pack` | Géode (G.10) | 5.4 puis 5.7 | à faire |
| A-V11 | Serveur de macros procédurales dans un **processus à part** (deux `Memory`, ni fichier ni réseau, quota) ; `rt::dl` seulement dans ce processus | Silex (P1, V11) | étape 5 | à faire ; pas encore dans les exigences de Pyrite |
| A7 | Piles de 8 Mio et 2 Mio, aucune réservation de 256 Mio | Pyrite envers sa propre étape 5 | 5.1 | à faire |

## 5. Ce que l'on attend de Géode

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| GÉ-5.2 | Les domaines d'`appdata` sont créés par `permd` **à la première exécution, par utilisateur**, et non par `geoded` à l'installation ; installer pour soi ou pour tous (approbation de l'administrateur) | Silex (comptes ; I4) | G.7 (pour moi ou pour tous), G.9 (sur Silex) | **décidé chez Géode** (0.4.2 : conception, X4 corrigée, « pour moi ou pour tous ») ; à faire |
| GÉ-D16 | Signatures **Ed25519 seules** derrière une interface hybride tant qu'aucune implantation Rust de SLH-DSA n'est auditée ; cible SLH-DSA-SHA2-128s ; la même règle vaut pour `sysupdate` (V15) et la vérification par Galet | décision du propriétaire | G.3 ; démarrage vérifié | **fait** dans Géode 0.5.0, durci en 0.5.2 (décision du contrôleur du 2026-12-11 : Géode signe en **classique seul** pour l'instant, la place post-quantique reste **réservée**, la bascule sur Onyx est à venir, voir ONX-4) (G.3 : `alg = 2` Ed25519 seul, `alg = 1` hybride jamais vérifié tant que la moitié post-quantique manque, place réservée dans le format) ; à faire passer par Onyx (ONX-4) |
| X14 | Démarrage vérifié préalable au scellement TPM (I11) | Silex | — | jalon **G.14** inséré par Géode (0.4.2) ; à faire |
| GM-1 | **Mise à jour du système** dans le périmètre de Géode : ensemble système signé, `geode-sysupdate` seul écrivain de l'ESP, essais et repli avec `galet-bootctl`, `confirm_boot` par `init`, `min_version` relevé à la confirmation ; **dès l'étape 3, par clé USB** | Silex (contrôleur, 2026-12-11, sur la demande du propriétaire) | G.8 (hôte), G.12 (Silex), G.14 (démarrage vérifié) | **décidé chez Géode** (0.4.2 : D45, non-objectif retiré, Q3 tranchée, plans G.8, G.12, G.14 écrits) ; à faire |
| GM-2 | **TLS obligatoire** pour `geode-fetch` vers un dépôt en ligne (confidentialité ; l'intégrité reste à TUF), couverture, gigue, `User-Agent` commun | Silex (contrôleur, 2026-12-11) | G.13 ; Silex 7.5 | **décidé chez Géode** (0.4.2 : Q2 tranchée) ; pile : dossier de décision à l'ouverture de l'étape 7 |
| GM-3 | Magasin complété : canaux, politique par application, créneaux, application ouverte, **pour moi / pour tous**, quotas, miroirs signés, export hors ligne | Silex (contrôleur, 2026-12-11) | G.6, G.7, G.11, G.13 | **décidé chez Géode** (0.4.2 : D42 à D44, plans amendés) ; à faire |
| GM-4 | Renumérotation des jalons de Géode | dossier C §6 | avant G.7 | **fait** (0.4.2 : G.7, G.8, G.12, G.14 insérés ; anciens G.7 à G.10 devenus G.9, G.10, G.11, G.13) |
| — | Le shell (3.7) et la session (6.4) obtiennent les binaires installés par `geode-store` (X5) | — | 3.7, 6.4 | dépend de G.9 (à faire) |
| GL-1 | **Liste des applications installées et leurs icônes** pour le lanceur plein écran (demande de l'utilisateur du 2026-12-11) : servies à la session par `geode-store` ; icône SVG de la fiche (déjà validée au profil IconPark, ≤ 64 Kio) **rastérisée à l'installation** aux tailles fixes de la charte par un processus sans capacité (tranché au versement, É6 §8.2) | Silex (É6 §8.2) | G.9 (installation) ; Silex 6.4 | à faire ; la validation stricte de l'icône existe (`geode-manifest`, 0.4.0) |
| X15 | Capacité de partition ESP de `blocksvc` réservée à `geode-sysupdate` ; `init` qui confirme le démarrage ; service `power` ; tickets d'approbation | Géode (0.4.2, vers Silex) | 3.2, 3.8, étape 3 | recopiée ici ; côté Silex : GM-S1 (§9), à faire |
| NC-1 (Géode) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **fait** (Géode 0.5.1 : `check.sh` et CI, hôte et `x86_64-unknown-none`) |
| GÉ-D14 | **Défaut du ramasse-miettes** : les cristaux d'une instance en cours d'exécution doivent faire partie des racines | Silex (contrôleur, 2026-12-11 ; [dossier C](design/geode-mise-a-jour-et-magasin.md) M5) | G.6 | **corrigé dans la conception de Géode** (0.4.2 : fiches épinglées par une instance, une session de `geode-store` ou une transaction) ; code à G.6 |
| O-X12 | Identité d'application **stable et attestée** ; capacité `browser` déclarable au manifeste et visible à l'installation — voir §8.1 | Obsidienne (O.5) | G.2 (fiche) | à faire : `browser` absent de la conception de Géode à la tête `e1e228e` |

## 6. Ce que l'on attend d'Ardoise (le système de fichiers)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| A5 | `rename` qui remplace atomiquement, création exclusive (`create_new`), dates en ns strictement croissantes | Pyrite (4.2, 5.4) | A.2 ; Silex 3.4 | décidé (conception d'Ardoise §8, Q4) ; à faire |
| X4, X7 | Écriture de `system/` réservée à `geoded` ; **lot** atomique (`apply`, ≤ 64 opérations sur ≤ 4 dossiers) | Géode (G.9) | A.2 ; Silex 3.4 | décidé (`apply`) ; à faire |
| A1 | Images partagées en lecture seule (`map_readonly`) | Pyrite (5.2, 5.4) | A.4 ; Silex 3.3 | à faire |
| AR-v2 | **Format v2** : chiffrement authentifié par utilisateur réservé — bit de fonctionnalité, drapeau par objet, nonce d'objet de 16 octets, identité de domaine **utilisateur ‖ application** (I6), clés dérivées jamais écrites, **une étiquette de 16 octets par étendue** ; un lecteur v1 refuse un volume chiffré | Silex (comptes, 3.9) | réservation avant Silex 3.4 ; chiffrement à 3.9 | **fait** : format v2 committé (Ardoise 0.3.0, `e5dcfd8`, tête `e408666`, 0.3.1) ; Ardoise le lit, n'écrit pas encore en ligne |
| K6 | `barrier()` pour la révocation en trois temps | Silex (`permd`, 3.6) | A.3–A.4 ; Silex 3.3 | à faire |
| I18 | `volume_info`, `clear_domain`, `open_object` | Silex (`permd`, É6 `restore`) | Silex 3.3 | à faire |
| P3 | Lecture seule sur `NotDurable` (option `allow_volatile`) | Silex (étape 2, Q9) | A.2 ; Silex 3.4 | décidé (Ardoise §8, Q10) ; à faire |
| — | Code du service `fs` et de `silex-proto-fs` (A.4 en lecture, A.5 en écriture) ; son intégration est dans les jalons 3.3 et 3.4 de Silex | Silex | A.4, A.5 | décidé (**confirmé** par le contrôleur le 2026-12-11) ; à faire |
| AR-3.9 | `ardoise-crypt` : étendue authentifiée de 72 octets (32 de l'étendue, **nonce aléatoire de 24 octets rangé dans le pointeur**, étiquette de 16), données associées, outil hôte `check --keys` | Silex (plan 3.9) | jalon d'Ardoise à fixer, après A.5 | à faire ; nonce **tranché** par le contrôleur le 2026-12-11 (plan 3.9 amendé en 0.11.2) ; réservé dans la conception d'Ardoise (5.13) |
| AR-Q391 | Réserver le **chiffrement des noms de fichiers** dans le format v2 | Silex (plan 3.9, Q-3.9-1) | avant Silex 3.4 | **fait** pour la réservation (Ardoise 0.3.0 committé : noms de 48 à 272 octets sous le bit `ENCRYPTION`, drapeau `ENCRYPTED` d'un dossier) ; la primitive d'Onyx reste à proposer (ONX-3) |
| NC-1 (Ardoise) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **fait** (`check.sh`, hôte et cible nue, à la tête `e408666`) |
| O-X6 | Domaine `org.silex.vault` par uid, chiffré ; `rename` remplaçant **atomique** ; `sync` qui garantit l'ordre « entrées avant `head` » — voir §8.1 | Obsidienne (O.4) | 3.4, 3.9 (Ardoise A.2 et suivants) | à faire : Ardoise n'écrit rien encore (A.2) |

## 7. Ce que l'on attend de rustty

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| R1 | Licence MIT OR Apache-2.0 | Silex (console) | avant 3.5 | **fait** (0.1.0-alpha.199, `fe3fe12`) |
| R2, R3, R12 | Crate `rustty-vt-core` : `no_std` + `alloc`, sans dépendance tierce (automate DEC au lieu de `vte`), fuzzée, horloge injectée | Silex (console, `vt`) | avant 3.5 | à faire |
| R4, R5, R9, R10 | OSC 52 désactivé par défaut et borné ; titre nettoyé et borné ; collage encadré nettoyé ; rapports bornés à DA et DSR (tests de non-régression) | Silex | avant 3.5 | à faire (R10 déjà conforme) |
| R6 à R8, R11 | Liens, réseau, images, rechargement de configuration : version Silex au bureau | Silex | étape 6 | plus tard |

## 8. Ce que l'on attend d'Obsidienne (le coffre)

Obsidienne 0.2.3 (tête `d9ad0ef`) : conception, format v1, plans,
**O.1 clos** (0.2.0) et **O.2 commencé** (0.2.3 : `obsidienne-core`, stockage du
coffre), sur l'hôte ; le format garde le nom « v1 » malgré le changement
d'octets de la 0.2.2 (décision du contrôleur du 2026-12-11 : aucun coffre réel
n'existe, le format n'est figé qu'à la première version qui le déclare
stable ; coût si c'est faux : un coffre d'essai créé avant 0.2.2 ne s'ouvre
plus) ; Argon2id est **plafonné à 256 Mio, 4 passes, 4 voies** (même décision ;
borne l'attaque par fichier hostile ; relever le plafond demandera une nouvelle
version du format). O.1 : `onyx-crypto` (depuis extraite dans Onyx) et
`obsidienne-format`. Sa conception (`docs/design/conception.md` du dépôt
Obsidienne) fait désormais foi pour le coffre ; le dossier de Silex qui
l'a précédée reste la trace de la décision :
[`design/coffre-de-mots-de-passe.md`](design/coffre-de-mots-de-passe.md).
Obsidienne **renumérote les jalons** : O.1 format et cryptographie, O.2
moteur, O.3 imports et TOTP, O.4 `vaultd` en texte, O.5 bureau, O.6 agent
SSH, O.7 matériel (le dossier de Silex avait O.1 à O.6, sans le jalon
des imports) ; les renvois de Silex sont corrigés en 0.10.3.

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| O-P | Principes **décidés** : aucune application ne lit le coffre ; remplissage accordé dans la couche système ; secret remis **une fois**, lié à l'identité de l'application ou à l'origine ; clé issue de la session, **effacée au verrouillage** ; nouvelle saisie du mot de passe pour révéler, copier, exporter ; presse-papiers coupé par défaut | Silex (contrôleur, sur la demande du propriétaire, 2026-12-11) | dès O.1 | décidé |
| O-1 | Cœur sur l'hôte (`no_std` + `alloc`, sans `unsafe`, Miri, fuzzing) : `obsidienne-format`, `-crypto` (devenue `onyx-crypto`, D29), `-core` (automate) | Silex | O.1, O.2 | format et cryptographie **faits** (O.1 clos, 0.2.0) ; moteur (O.2) **commencé** (0.2.3, tâche 1 : stockage et compteur simulés), le reste à faire |
| O-2 | Imports hostiles dans `vault-parse` sans capacité (KDBX 4, Bitwarden, CSV ; aucun déclencheur importé), exports chiffrés, générateur (rejet uniforme), TOTP (RFC 6238) | Silex | O.2, O.3 | à faire |
| O-3 | Primitives listées dans `docs/dependencies.md` **avec leur état d'audit** (règle reformulée, voir CR-1) ; **une** bibliothèque Ed25519 pour tout Silex (agent SSH) | Silex (CE, É7 7.7) | O.1, O.6 | état d'audit **fait** dans la conception (D10, vérifié le 2026-12-11) ; liste et Ed25519 à faire |
| CR-1 | **Écart assumé, porté par Onyx pour tout le système** (reformulé en 0.11.0 : décision de l'utilisateur du 2026-12-11, « Les bibli crypto serviront pour tout le système ») — il vaut pour chaque client d'Onyx (Obsidienne, `accountd`, `fs` en 3.9, Géode, TLS, SSH), et aucun client ne dépend directement d'une crate de primitives : `argon2`, `hkdf`, `sha2`, `zeroize`, `subtle` n'ont **aucun audit publié** ; `chacha20poly1305` n'a été audité (NCC Group, 2020) que sur sa série 0.3, que la version employée ne reprend plus. Acceptées **en versions épinglées**, avec les **vecteurs officiels** et une **vérification croisée** contre les implantations de référence figée en vecteurs engendrés hors du dépôt (aucun C appelé) ; **audit d'Onyx exigé avant toute 1.0** d'un projet qui en dépend | Silex (contrôleur, 2026-12-11), sur le constat d'Obsidienne (D10, Q1) ; reformulé sur la décision de l'utilisateur (Onyx) | O.1 ; 3.8, 3.9 ; G.3 ; 7.5, 7.7 | décidé ; CE §4.7 reformulée ; répond à la question Q1 d'Obsidienne, **reportée** dans son dépôt (`docs/design/questions-ouvertes.md`, Q1 tranchée : (a), et audit avant toute 1.0) ; état d'audit en tête du README d'Onyx 0.1.0 |
| NC-1 (Obsidienne) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **fait** (0.1.3, D28 : `check.sh` refuse crates `-sys`, FFI, `cc`, `cmake`, `bindgen`, `pkg-config` pour l'hôte et `x86_64-unknown-none` ; relu à la tête `d9ad0ef`) |
| O-4 | Règle de versions d'Obsidienne (O.N → 0.(N+1).0, comme les dépôts frères) à confirmer à la création | Silex | création | **fait** (0.1.0, `docs/plans/00-decoupage-et-regles.md` : O.N livre 0.(N+1).0) |

### 8.1 Ce qu'Obsidienne attend des autres (O-X1 à O-X14)

Recopiées de la conception d'Obsidienne (§12, tête `4b4ab9e`, inchangées à `32a19d9` ; non relues une à une en 0.11.2), où elles
s'appellent **X1 à X14** ; **renommées ici O-X1 à O-X14**, parce que le
préfixe X désigne déjà les interfaces que Géode attend (X1 à X13). Le
demandeur est Obsidienne, au jalon indiqué ; l'état est vérifié à la
tête de chaque destinataire.

| N° | Destinataire | Exigence | Jalon du destinataire | Jalon d'Obsidienne | État réel |
|---|---|---|---|---|---|
| O-X1 | Silex (`accountd`) | `vault_key(uid)` : VSK = HKDF-SHA-512 d'UMK, remise à `vaultd` à la connexion **et** à chaque déverrouillage | 3.8 | O.4 | proposé dans le plan 3.8 (`derive_service_key(…, ServiceKey::Vault)`, HKDF-SHA-512, « silex.service.v1 ») ; étiquette d'information à aligner sur le format d'Obsidienne (§3.1) |
| O-X2 | Silex (`accountd`) | 48 octets réservés dans l'enregistrement du compte pour (génération, empreinte) du coffre ; lecture et écriture par l'étiquette « coffre » | 3.8 | O.4 | proposé dans le plan 3.8 (O-S1) |
| O-X3 | Silex (`accountd`) | `ReauthTicket` : vérification du mot de passe sur le chemin de confiance, liée à une action nommée, usage unique, 30 s ; même barème de délais | 3.8 (console), 6.5 (graphique) | O.4, O.5 | proposé dans le plan 3.8 (`AccountReauth::reauth`) ; graphique : prévu en 6.5 |
| O-X4 | Silex (`sessiond`) | Lance un `vaultd` par session, le relance, lui transmet ses capacités | 3.8 | O.4 | proposé dans le plan 3.8 (étiquette « service » de `vaultd`) |
| O-X5 | Silex (`permd`) | Ressources `vault:fill` et `vault:ssh-sign(clé)` ; déclaration au manifeste | 3.6 | O.5, O.6 | **proposé dans le plan 3.6** (ajouté en 0.10.4, décision du contrôleur : numéros fixés dès 3.6, `Unavailable` jusqu'à O.5 et O.6) |
| O-X6 | Silex (É3) et Ardoise | Domaine `org.silex.vault` par uid, chiffré ; `rename` remplaçant atomique ; `sync` qui garantit l'ordre « entrées avant `head` » | 3.4, 3.9 | O.4 | domaine : proposé dans le plan 3.9 (`vault-domain`) ; `rename` et `sync` : à faire chez Ardoise (§6) |
| O-X7 | Silex (É3) | Services marqués `secret` : aucun vidage mémoire dans les rapports de panne ; confirmation qu'il n'y a pas de pagination sur disque | 3.x | O.4 | `secret` : décidé (É3 §19) ; pagination sur disque : **décidé** (principe P2 de CE §2, contrôleur, 2026-12-11) : aucune |
| O-X8 | Silex (`rt`) | `rt::random` ; refus explicite sans entropie matérielle | 3.1 | O.4 | **décidé** (contrôleur, 2026-12-11) : `rt::random` rend `NotReady` tant que le service `entropy` n'est pas prêt, jamais de repli silencieux ; écrit dans le plan 3.1 (proposé) |
| O-X9 | Silex (compositeur, `silex-comp-core`) | Drapeau de surface **non capturable** ; routage de `FillRequest` ; série d'événement ; identité de la surface au focus ; `ConsentTicket` | 6.x | O.5 | décidé (É6 §5.8, §5.9) ; à faire (VT-J2) |
| O-X10 | Silex (compositeur) | Entrée de presse-papiers **sensible** (un collage, 30 s, jamais à `clipboard-read`) | 6.x | O.5 | décidé (É6 §5.7) ; à faire (VT-J2) |
| O-X11 | Jaspe | `MaskedText` ; composants de `vault-ui` | — | O.5 | à faire (VT-J1 ; §3) |
| O-X12 | Géode | Identité d'application stable et attestée ; capacité `browser` déclarable au manifeste et visible à l'installation | G.2 (fiche) | O.5 | à faire (§5 : G.2 clos sans `browser`) |
| O-X13 | Silex (É7) | Client SSH qui signe par l'agent de `vaultd` | 7.7 | O.6 | décidé ; à faire (O-S3) |
| O-X14 | Basalte | Révoquer une capacité `Memory` après une lecture (`OneShot`) ; à vérifier, sinon `vaultd` réécrit la zone à zéro au bout de 5 s | — | O.4 | à faire (§1 : rien pour une `Memory` à la tête `51e86e7`) |

## 9. Ce que l'on attend de Silex (étapes 2, 3, 6, 7) — et de Quartz

Quartz, le projet des pilotes, n'existe pas encore : les exigences
qui lui reviendront sont écrites ici avec le jalon de l'étape 2.

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| A6 | Débit de `virtio-blk` mesuré ; disque de données ≥ 32 Gio (`xtask disk`) | Pyrite | étape 2 (Quartz) ; 3.2 | à faire |
| J | Anneau `silex-ring` en mémoire partagée + `Notification` | Jaspe | **2.3** (avancé de 2.7 le 2026-12-11) (Quartz) | à faire |
| K-A1, K-A2, K-A4 | Seuils du placement des pilotes : mode « pilote seul », mesures publiées ; **anneaux et lots dès `silex-proto-block` 1.0** (`open_rings`) | Silex (pilotes hors du noyau : propriétaire ; anneaux : contrôleur) | 2.3, 2.4, 2.7 (Quartz) | décidé ; à faire |
| K-A3 | Aléatoire 4 Kio QD32 de bout en bout ≥ 70 % du pilote seul, ≤ 3 µs par E/S | idem | étape 3 (3.4) | décidé ; à faire |
| K-A5 | TCP sur `virtio-net` ≥ 1 Gb/s et ≤ 1 cœur ; `silex-proto-net` avec anneaux et lots dès 1.0 | idem | 7.1, 7.2 | décidé ; à faire |
| — | `silex-spawn` et `rt` minimal dès 2.3 ; 3.1 les complète | étape 2 (Quartz) | 2.3, 3.1 | décidé (Q5) ; à faire |
| A3, A8, A13 | `silex-spawn` accepte `PT_TLS` ; crates de `rt` utilisables par `std` ; lancement < 5 ms | Pyrite | 3.1 | à faire |
| A4 | Héritage de l'espace de noms dans le bloc de démarrage | Pyrite | 3.1 (format) ; 3.7 (interpréteur) | à faire |
| X8 | Manifeste des services de Géode dans `init` | Géode | 3.1 | à faire |
| O2 | `xtask` d'assemblage multi-dépôts (`basalte.rev`, `ardoise.rev`, `rustty.rev`) | étape 3 | avant 3.2 | à faire |
| — | `blocksvc`, `silex-gpt`, `silex-proto-partition` | Ardoise | 3.2 | à faire |
| P1, P5 | Anneau d'octets ; répétition des touches | étape 3 (console) | 3.5 | à faire |
| A11 | Lancement de binaires construits sans invite à chaque fois | Pyrite | 3.6–3.7 | à faire |
| X3 | `permd` lit la fiche, étiquette « installateur », notification des changements de déclarations | Géode | 3.6 | à faire |
| A12 | Quotas d'objets pour ≈ 200 fils et ≈ 50 processus par session | Pyrite | 3.6 | à faire |
| J | `rt::pool`, `permd` (`screen-capture`, `clipboard-read`), `silex-l10n` | Jaspe | étape 3 | à faire |
| X5, X6 | L'interpréteur obtient le binaire d'une application par `geode-store` ; `locale` charge ses catalogues par `geode-store` | Géode | 3.7 | à faire |
| U | `accountd`, `sessiond`, connexion en console, séquence d'attention, Argon2id ; chiffrement par utilisateur (avec Ardoise) | exigence 4 du propriétaire | 3.8, 3.9 | décidé ; **plans proposés** (`plans/etape-3/jalon-3.8-…`, `jalon-3.9-…`, 0.10.1) |
| O-S1 | Clé de service du coffre (`AccountService::service_key`) remise à la connexion et au déverrouillage ; 48 octets de génération du coffre ; tickets de réauthentification (`AccountReauth`) ; domaine `org.silex.vault` par uid ; services `secret` sans vidage mémoire | Obsidienne (O.4 ; O-X1 à O-X4, O-X6 à O-X8) | 3.8, 3.9 | proposé dans les plans 3.8 et 3.9 |
| GM-S1 | `silex-proto-update` 1.0 (`SysUpdate` : `check`, `stage`, `apply` sur ticket d'approbation, `confirm_boot`, `status`) ; capacité de partition ESP de `blocksvc` réservée à `geode-sysupdate` ; `init` confirme le démarrage ; service `power` (redémarrage) | Géode (G.12 proposé) | 3.2, 3.8, étape 3 | décidé (principe) ; à faire |
| X5 | `session` obtient le binaire d'une application par `geode-store` | Géode | 6.4 | à faire |
| U | Connexion graphique, verrouillage, bascule, approbations d'administration | exigence 4 | 6.5 | décidé ; prévu |
| SH-1 | Compositeur : **touche Silex** (Super seule → lanceur) et `Alt+Tab` réservés, jamais livrés ni simulables ; `preview_slot` du rôle `shell` (aperçus dessinés par le compositeur seul) ; réservations d'effets qui rendent `Opaque` ou `Unsupported` | l'utilisateur (2026-12-11) ; É6 §5.6, §8.2 | 6.2, 6.4 | décidé ; à faire |
| X10, X11 | Invite d'installation et de mise à jour ; page Applications des Réglages | Géode | **6.6** (6.5 avant le 2026-12-11) | à faire |
| J | Compositeur, `session`, `desktop`, `picker`, protocoles `silex-proto-window`, `-notify`, `-netpolicy`, `-perm` ; réservations d'effets (`alpha_mode`, `set_material`) dès 6.2 | Jaspe | étape 6 | à faire |
| X12 | `connect tcp 443 hosts(<dépôt>)`, débit, client HTTP/1.1 minimal | Géode | 7.3 à 7.5 | à faire |
| GM-S2 | **Pile TLS** cliente auditée (TLS 1.3), partagée par Géode et les applications autorisées ; choix ouvert (É7 §13 bis) | Géode (GM-2) | 7.5 | décidé (TLS obligatoire) ; pile choisie par un **dossier de décision à l'ouverture de l'étape 7** (contrôleur, 2026-12-11) |
| O-S2 | `vault-ui`, `silex-proto-fill` 1.0, surfaces non capturables, presse-papiers sensible | Obsidienne (O.5 ; O-X9, O-X10) | 6.6 | décidé (principe) ; à faire |
| O-S3 | Client SSH qui signe par l'agent de `vaultd` (`vault:ssh-sign`) | Obsidienne (O.6 ; O-X13) | 7.7 | décidé ; à faire |
| V18 | `sshd` ne crée pas lui-même la session (`accountd`, puis `sessiond`) | P1 | 7.8 | à faire |

## 10. Ce que l'on attend d'Onyx (la cryptographie commune)

Décision de l'utilisateur du 2026-12-11, mot pour mot : « Les bibli crypto
serviront pour tout le système » (CE §4.7, §8). **Onyx 0.1.0 a été publié** ; état relu en 0.11.2 : **0.7.1**
(`silex-forge/onyx`, tête `075d531`, étiquette v0.7.1, relecture adverse
`onyx-review-1` corrigée, **aucun audit publié** des primitives employées ; la
version 0.1.0 est celle de l'extraction) : la crate `onyx-crypto`, extraite
d'Obsidienne avec son historique, interface inchangée — Argon2id à
paramètres bornés, XChaCha20-Poly1305 à nonce consommé par `seal`,
HKDF-SHA-512 à `Domain` obligatoire, SHA-256, comparaison à temps
constant, `Key32` et `SecretBytes` effacés, `RandomSource` qui peut
refuser ; `no_std` + `alloc`, sans `unsafe`, sans C (porte dans
`check.sh`) ; état d'audit en tête du README ; garde contre le plantage
de `rustc` 1.96.0 sur `poly1305` AVX2 pour `x86_64-unknown-none`. Sa
**feuille de route, client par client** (`docs/design/feuille-de-route.md`
d'Onyx) fait foi pour l'ordre ; les besoins ci-dessous sont ceux que
Silex et les frères ont écrits.

| N° | Besoin d'un client | Client | Jalon du client | État réel dans Onyx (tête `075d531`, 0.7.1) |
|---|---|---|---|---|
| ONX-0 | Dépôt publié, version, README, `docs/dependencies.md` avec l'état d'audit de chaque crate (CR-1), porte « aucun code C » (NC-1) | tous | avant le premier client hors d'Obsidienne | **fait** (0.1.0 ; état d'audit en tête du README à 0.7.1) |
| ONX-1 | Argon2id, HKDF-SHA-512, XChaCha20-Poly1305, effacement, aléa qui refuse | Obsidienne (O.1) | O.1 | **fait** ; Obsidienne dépend d'Onyx par révision depuis 0.2.1 |
| ONX-2 | Hachage de mot de passe stockable, dérivation de longueur choisie, enveloppe de clé ; HKDF des clés de service (`silex.service.v1`) ; `RandomSource` branchée sur `rt::random` (qui refuse sans entropie, plan 3.1) | Silex (`accountd`, 3.8), `vaultd` (O.4) | 3.8 | prévu en **0.4.0** d'Onyx ; à faire |
| ONX-3 | Chiffrement par étendue détaché, sur place, étiquette de 16 octets à part ; chiffrement déterministe des **noms** (AR-Q391) | Ardoise (`ardoise-crypt`), Silex (`fs`, 3.9) | 3.9 | étendues : **nonce aléatoire de 24 octets rangé dans le pointeur, décidé** (feuille de route d'Onyx §3 ; ferme l'incohérence 21), construction **après les corrections** de la relecture (finies en 0.7.1) : à faire ; noms : « à proposer » dans la feuille de route d'Onyx, construction à choisir |
| ONX-4 | Signatures **Ed25519** strictes (vérification et signature), interface hybride prête pour SLH-DSA (GÉ-D16) ; SHA-256 en flux | Géode (`geode-trust`, G.3), Galet et `geode-sysupdate` (vérification) | G.3 (fait chez Géode sans Onyx), G.8, G.14 | **fait côté Onyx** (0.2.0, durci en 0.4.0 à 0.7.1 : clés à torsion et encodages non canoniques refusés) ; à la tête `e1e228e`, `geode-trust` dépend toujours directement d'`ed25519-dalek` (une entrée dans `Cargo.lock`, aucune d'Onyx) : **la bascule sur Onyx est à venir** (Géode 0.5.x, épingle `075d531`, artefacts à re-signer ; la signature change d'octets) |
| ONX-5 | **Une** Ed25519 pour tout le système : agent SSH de `vaultd`, client et serveur SSH (`ssh-ed25519`, format de clé OpenSSH) | Obsidienne (O.6), Silex (7.7, 7.8) | O.6, 7.7 | prévu « plus tard » ; à faire |
| ONX-6 | Fournisseur de primitives de la pile TLS 1.3 (X25519, AES-GCM, ChaCha20-Poly1305 à 12 octets, HKDF-SHA-256 et SHA-384, vérification P-256 ; RSA à trancher par le dossier) | Silex (7.5), Géode (`geode-fetch`, GM-2) | 7.5 | prévu « plus tard » ; périmètre fixé par le dossier de décision TLS (É7 §13 bis) |

## 11. Ce que l'on attend de tous les dépôts

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| NC-1 | **Aucune dépendance C** : la porte de qualité de chaque dépôt refuse toute crate `-sys`, liaison FFI ou outil de construction de C (`cc`, `cmake`, `bindgen`, `pkg-config`) dans `cargo tree` (hôte et cible, développement et construction compris) | l'utilisateur, 2026-12-11 (« Galet à 320ko et bibli rust... pas de C ! ») | dès maintenant | **fait** (relu à la tête committée de chacun, dans `check.sh`, `xtask` ou la CI) chez **Basalte** (CI et `xtask check`, contrôle `noc`), **Galet** (`xtask`, `no-c`), **Géode**, **Ardoise**, **Obsidienne** et **Onyx** ; **à faire** chez **Jaspe**, **Pyrite** (aucun code) et **rustty** (aucune étape de ce genre trouvée) ; Silex : rien à contrôler (aucun code), à ajouter à `xtask` d'assemblage (O2) |
| LG-1 | **Un SVG source par pierre**, rendus dérivés mécaniquement (atlas, icônes, manuel, sites) | l'utilisateur, 2026-12-11 | à l'arrivée des dessins | **fait pour les dessins et le mécanisme** : troisième version des onze logos validée par l'utilisateur (« Cette version est bonne (pour le moment !) »), versée dans Jaspe (`design/logo/`), rendue dans Galet 0.3.0 ; manuel de Silex, sites et README : à dériver (le manuel porte encore l'ancien logo) |

## Incohérences encore ouvertes

Relues une à une le 2026-12-12 (0.11.2) à la tête committée de chaque
dépôt ; les numéros de 0.9.1 sont gardés. Les incohérences déjà fermées sont
rappelées en une ligne.

1. **Galet en retard sur Basalte** — **fermée en 0.11.1**, relue en
   0.11.2 : Galet 0.3.0 épingle toujours Basalte 0.6.0 (`d09f6c3`) ; les
   crates du protocole n'ont pas bougé depuis. Reste, sans contrat en jeu :
   Basalte (`51e86e7`) épingle Galet à `16c979a`, deux versions derrière
   Galet 0.3.0 (`galet.rev` n'a pas suivi le menu graphique ni le logo).
2. **N14 contre E2** — *ouverte* : affinité **par processus** (N14) et
   **par fil** (E2), toutes deux au jalon 1.8 ; à trancher dans le plan
   1.8.
3. **X1** — *ouverte* : le cas exact de X1 (mémoire remplie par un
   processus, scellée, transférée, projetée en exécution par un autre)
   n'a toujours aucun scénario dans Basalte (tête `51e86e7` ; non
   recherché en 0.11.2, voir ce qui n'a pas été vérifié).
4. **Versions citées par les frères** — *ouverte, mais allégée* : seuls
   les **numéros de jalon** font foi (CE §5, table de correspondance) ;
   Pyrite (tête `8c4ff43` inchangée) cite encore l'ancien ordre de
   l'étape 3 (A4, A11, A12) et écrit « silexfs » (A5) ; Géode a
   **renuméroté ses jalons** en 0.4.2 (anciens G.7 à G.10 devenus G.9,
   G.10, G.11, G.13) : les renvois de Silex sont corrigés depuis 0.11.1 ;
   les dossiers d'étude (écarts et questions de l'étape 3, dossier C)
   gardent l'ancienne numérotation, que le dossier C traduit (§6).
5. **Création des domaines d'`appdata`** — **fermée en 0.11.1**.
6. **Ardoise et les réservations** — **fermée en 0.11.2** : le format v2
   est committé (Ardoise 0.3.0, `e5dcfd8`, tête `e408666`, 0.3.1), avec les
   réservations du chiffrement des contenus et des noms.
7. **Service `fs`** — **fermée** (0.10.2).
8. **Macros procédurales** (V11) — *ouverte* : l'exigence A-V11 n'est
   toujours pas dans les exigences de Pyrite (tête `8c4ff43`).
9. **Numérotation de Silex** — **fermée** (0.10.2).
10. **Jaspe et le découpage** — **fermée en 0.11.1** ; relue en 0.11.2 : le
    README de Jaspe (tête `a72eb08`) nomme toujours « huit projets » et ne
    nomme pas Onyx, né le même jour (à reprendre à sa prochaine version).
11. **Noms de fichiers chiffrés** — **fermée en 0.11.2 pour la
    réservation** : Ardoise la réserve dans son v2 committé (Q-3.9-1,
    AR-Q391). Reste hors incohérence : la primitive d'Onyx n'est que « à
    proposer » dans sa feuille de route (ONX-3).
12. **Mise à jour du système chez Géode** — **fermée en 0.11.1**.
13. **Ramasse-miettes de Géode** — **fermée en 0.11.1** dans la
    conception ; le code vient à G.6.
14. **Galet qui écrit** — *ouverte* : Galet 0.3.0 n'écrit toujours rien
    sur le disque ; le comptage des essais exige qu'il décrémente le bloc
    de contrôle avant de lancer (GA-B2).
15. **TLS** — **fermée en 0.11.1**.
16. **Crates cryptographiques « auditées »** — **fermée en 0.10.3** ;
    l'écart CR-1 est porté par Onyx ; relu en 0.11.2 : le README d'Onyx
    (0.7.1) dit qu'aucune primitive n'a d'audit publié à sa version
    employée, et qu'un audit est exigé avant toute 1.0.
17. **Entropie absente** — **fermée en 0.10.4** (plan 3.1).
18. **Jalons du coffre** — **fermée en 0.10.3**.
19. **`vault:fill` absent du plan 3.6** — **fermée en 0.10.4**.
20. **Lanceur : liste ou grille** — *ouverte* : la charte de Jaspe
    (§ 6.3, tête `a72eb08`) décrit encore une liste ancrée au panneau,
    alors que l'utilisateur demande un lanceur plein écran à grandes
    icônes SVG (É6 §8.2, J-L1). Le lanceur, `LauncherGrid` et `AppSwitcher`
    n'existent pas dans Jaspe à cette tête. À réviser par Jaspe.
21. **Nonce des étendues chiffrées** — **fermée en 0.11.2** : décision du
    contrôleur du 2026-12-11, **nonce aléatoire de 24 octets rangé dans le
    pointeur** ; la conception d'Ardoise l'écrit (étendue de 72 octets),
    la feuille de route d'Onyx l'écrit (§3), et le plan 3.9 est amendé en
    0.11.2. Coût : 24 octets de pointeur et un tirage d'aléa par étendue.
22. **Une seule Ed25519** — *ouverte* : Géode 0.5.2 (`e1e228e`) emploie
    toujours `ed25519-dalek` directement dans `geode-trust` ; Onyx fournit
    Ed25519 depuis 0.2.0 (ONX-4). Décision du contrôleur du 2026-12-11 :
    Géode signe en **classique seul** pour l'instant, place post-quantique
    réservée ; la bascule sur Onyx est annoncée (épingle `075d531`,
    artefacts à re-signer) et se fait après les corrections de G.3.
23. **Logo du manuel** — *nouvelle* : le manuel HTML de Silex et ses
    en-têtes portent encore l'ancien dessin de la pierre ; les onze logos
    validés sont dans Jaspe (`design/logo/`) et la règle (LG-1) veut un
    rendu dérivé mécaniquement du fichier canonique. À faire à la
    première version qui touche l'en-tête du manuel.
24. **Géode : deux constats de relecture non committés** — *nouvelle* :
    la relecture indépendante de G.3 a trouvé I-2 (horloge de référence
    empoisonnée par les clés en ligne, gel de l'ordre de 80 jours contre 1
    jour annoncé) et I-3 (numéro `u64::MAX` posé par une clé d'éditeur volée) ;
    la tête committée (0.5.2) ne corrige que I-1, M-1, M-2 et S-5, le reste
    n'est que dans l'arbre de travail (0.5.3). Se ferme au commit de Géode.
25. **Le contrôle « aucun C » manque encore** — *nouvelle* : exigé de tous
    les dépôts (NC-1), il est absent des portes de Jaspe, Pyrite et rustty
    (aucune étape `cargo tree` dans `check.sh`, `xtask`, ni la CI de leur tête
    committée). Pyrite n'a pas de code ; Jaspe et rustty en ont.
