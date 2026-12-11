# Exigences entre projets

Date : 2026-12-11 (remis à plat en 0.9.1 ; décisions de l'après-midi et état relu en 0.10.2 ; Obsidienne 0.1.0 et écart cryptographique en 0.10.3 ; décisions du contrôleur de la fin d'après-midi en 0.10.4) · Ce document rassemble ce que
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

## État des dépôts, vérifié le 2026-12-11

| Dépôt | Tête committée | Version | Ce qui est fait |
|---|---|---|---|
| Basalte | `f203177` | 0.5.26 | jalons 1.1 à 1.5 clos ; 1.6 en cours : tâches 1 à 6 committées (tâche 5 en 0.5.25 : `notification_bind`, `interrupt_bind`, `interrupt_ack`, crate `basalte-interleave` ; tâche 6 en 0.5.26 : `endpoint_revoke`) ; l'arbre de travail a des changements non committés |
| Galet | `e627090` | 0.1.2 | menu texte, chaînage, chargement de Basalte ; épingle Basalte à la révision de 0.5.16 (`f99f31e`) |
| Jaspe | `8363ac9` | 0.32.0 | crates pures sur l'hôte ; menus (0.30.0) ; effets réservés (0.31.0) ; **sous-ensemble de démarrage pour Galet** construit pour `x86_64-unknown-uefi` et `x86_64-unknown-none`, tailles mesurées, variante retenue (0.32.0, `docs/design/galet.md`) |
| Pyrite | `8c4ff43` | 0.1.1 | conception et plans, aucun code |
| Géode | `e788f0d` | 0.4.1 | G.1 (format, Merkle) et G.2 (fiche et paquet) ; README pour le dépôt public ; l'arbre de travail a des changements non committés |
| Ardoise | `406d598` | 0.2.2 | A.1 (format v1, lecture vérifiée, outil, fuzzing) ; relecture adversariale n° 1, première passe ; **format v2** (avec les réservations du chiffrement, §5.13) en préparation dans l'arbre de travail, **non committé** |
| rustty | `fe3fe12` | 0.1.0-alpha.199 | terminal alpha sur l'hôte ; MIT OR Apache-2.0 |
| Obsidienne | `4b4ab9e` | 0.1.0 | conception (modèle de menace V1 à V22, décisions D1 à D27, interfaces X1 à X14), format v1 spécifié à l'octet, questions Q1 à Q14, plans O.1 et O.2 détaillés, O.3 à O.7 en une page ; **aucun code** |
| Silex | ce dépôt | 0.11.0 | documents seulement ; étapes 2 à 7 pas commencées ; version découplée des jalons (CE §5) |
| Quartz | — | — | n'existe pas : créé à l'ouverture de l'étape 2 (décidé le 2026-12-11) |

## 1. Ce que l'on attend de Basalte (le noyau)

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| N1, N2, N7, N9, N12 | Modes de cache `UC`/`WC`, arène DMA et `memory_physical`, `handle_info`, projections qui survivent à la `Memory`, étiquettes de 64 bits | étapes 2, 3 ; Jaspe (J) ; Géode (X1) | 1.4 | fait |
| N3 | Message MSI d'un `Interrupt` ; interruption dirigée vers un cœur | étape 2 | 1.4 ; dirigée : 1.8 | MSI fait ; dirigée à faire |
| N5, N8, N11, N13, N16, N17, N18 | Heure réelle, `process_grant` et mort des descendants, comptes, budget par groupe, priorités, TLS, `futex` | étapes 2, 3, 4 ; Géode (X2) | 1.5 | fait (jalon clos) |
| N4, N6, N19 | Échéances absolues, `PeerClosed`, plusieurs receveurs | étapes 2, 3 | 1.6 | fait (tâches 1 à 4, relues) |
| — | Notifications et interruptions liées à une `Endpoint` | étapes 2, 3 | 1.6 | **fait** (tâche 5, 0.5.25, `f203177`) |
| N15 | Révocation par étiquette (`endpoint_revoke`) | étape 3 (`permd`) | 1.6 | **fait** (tâche 6, 0.5.26 ; relecture du jalon à venir) |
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
| X1 | `Memory` remplie, **scellée**, transférée puis projetée en exécution par un autre processus | Géode (G.7) | 1.5 | partiel : le sceau existe, aucun scénario ne prouve le cas exact (voir incohérences) |
| X2 | Quotas, budget, affinité fixés par le lanceur ; `clock_now(Utc)` ; aléa pour `geode-fetch` | Géode (G.7) | 1.4 à 1.8 | quotas, budget, horloge faits ; affinité à faire (1.8) |
| J | Étiquette posée par la session (N12), `handle_info` avant projection (N7), pas de faute si un client détruit sa `Memory` (N9) | Jaspe (compositeur) | 1.4 | fait |
| K-A6 | Aller-retour `call`/`reply` suivi à chaque jalon ; viser ≤ 1,2 µs **sans retirer de protection** (aujourd'hui 1 392 ns en profil « performance ») | Silex (pilotes hors du noyau, décidé par le propriétaire le 2026-12-11) | chaque jalon | suivi (banc `ipc-bench`) ; rien d'obligatoire |
| K-A-irq | Banc `irq-latency` : interruption → pilote réveillé, mesuré (le dossier l'**estime** à 0,8–1 µs) | Silex (placement des pilotes §1.1) | 1.6 ou 1.8 | à faire (demandé) |
| P1.14 | **Écran de panique** : texte seul, minimal, dans le tampon GOP reçu au démarrage ; aucune entrée, glyphes fixes | Silex (contrôleur, 2026-12-11, liste fermée de P1) | à fixer par Basalte (après 1.7, qui passe la géométrie du GOP, E4) | décidé ; à faire |
| O-X14 | Révoquer une capacité `Memory` après une lecture (`OneShot`, remise unique d'un secret) — voir §8.1 | Obsidienne (O.4) | — (avant O.4) | à faire : Basalte 0.5.26 révoque par étiquette les poignées d'`Endpoint` (`endpoint_revoke`), rien pour une `Memory` ; à défaut, `vaultd` réécrit la zone à zéro au bout de 5 s |

## 2. Ce que l'on attend de Galet (le chargeur)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| — | Suivre le protocole de démarrage de Basalte (`basalte-boot-info`, `-paging`, `-elf`, `-arch`, `-tsc`, révision épinglée) ; Basalte épingle Galet en retour (`galet.rev`) | Basalte | à chaque changement du protocole | suivi, mais en retard : Galet épingle la révision de Basalte 0.5.16, Basalte est à 0.5.26 ; aucun des dix commits depuis `f99f31e` ne touche les crates du protocole (vérifié le 2026-12-11) |
| E4 | Tampon GOP et géométrie dans `BootInfo` | étape 2 | 1.7 | fait (déjà dans `BootInfo`) |
| G-0.2 | Menu sur Jaspe (apparence et tracé), **plafond de 256 Kio** vérifié à la construction, aucune entrée de plus que le menu texte, repli en texte ; variante la plus complète qui tient dans le plafond | Silex (exigence « Il faut que galet utilise l'ui de jaspe ») | Galet 0.2 | décidé (G1) ; à faire ; attend J-G1 à J-G8 et la mesure de Jaspe |
| — | Vérifier la signature de `kernel.elf` et `boot.img` avant toute analyse ; étendre PCR 4 ; préalable à tout scellement TPM (I11) | Silex (comptes, P1) ; Géode (X14) | « démarrage vérifié » (après l'étape 7, plus tôt sous `swtpm`) | à faire |
| X14 | Un démarrage vérifié futur mesure `geoded` et `geode-store` | Géode | — | plus tard |
| GA-B1 | Crate **`galet-bootctl`** (`no_std`, **sans** `alloc`, sans `unsafe`, fuzzée, prouvée exhaustivement) : `BootControl`, `SlotState`, `choose`, `after_attempt`, `confirm` ; Géode en dépend par révision | Géode, Silex (mise à jour du système, décidé le 2026-12-11) | Géode G.8 (proposé) | à faire |
| GA-B2 | Lire le bloc de contrôle `\silex\ctl` (deux copies, la plus haute `seq` valide), **décrémenter `tries_left` avant de lancer** (seule écriture de Galet, tranché au versement), repli sur l'autre emplacement au 3ᵉ essai raté, le dire à l'écran ; charger `\silex\a\` ou `\silex\b\` | Géode, Silex | Géode G.12 (proposé) | à faire |
| GA-B3 | Puis : vérifier la signature de l'ensemble système avant analyse, refuser une version sous `min_version`, porter **plusieurs** clés publiques de racine et accepter leur rotation signée | Géode, Silex | Géode G.14 (proposé) | à faire |

## 3. Ce que l'on attend de Jaspe

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| X9 | Widgets `List` virtualisée, `TextInput`, images en pixels bruts, défilement ; atlas IconPark | Géode (G.9) | 6.1 à 6.3 | liste virtualisée, champ, atlas faits ; défilement présent dans `jaspe-ui` ; widget d'image à confirmer |
| J-G1 | `jaspe-geom`, `jaspe-raster` et les crates ci-dessous construites pour `x86_64-unknown-uefi`, vérifiées par l'intégration continue | Galet | Galet 0.2 | **fait** (Jaspe 0.32.0, `check.sh`) |
| J-G2 | `jaspe-display` : liste d'affichage et « liste → `Canvas` » hors de `jaspe-ui` et de `jaspe-text` | Galet | Galet 0.2 | à faire (Jaspe le prévoit pour sa version suivante) |
| J-G3 | `jaspe-atlas` (lecteur `no_std` fuzzé) et `jaspe-atlas-build` (outil de l'hôte, sortie reproductible) | Galet | Galet 0.2 | prototypé (`mesures/galet/`) ; crates à faire |
| J-G4 | Palette et jetons de métrique exportés en constantes Rust générées | Galet | Galet 0.2 | **fait** (0.32.0) |
| J-G5 | `Canvas` sur un tampon fourni par l'appelant, rognage au tampon | Galet | Galet 0.2 | **fait** (0.32.0) |
| J-G6 | Changement d'API de ces crates noté « touche Galet » dans le CHANGELOG | Galet | dès J-G1 | **adopté** (0.32.0) |
| J-G7 | Taille du sous-ensemble « démarrage » rapportée par l'intégration continue (cible ≤ 48 Kio de code) ; c'est **la mesure** qui choisit la variante de G1 | Galet ; décision G1 | Galet 0.2 | **fait** : mesure committée (0.32.0), 6,8 Kio de code pour la variante retenue (a), 49 664 octets avec l'atlas ; la variante (a) — tracé, thème et glyphes pré-rastérisés — tient sous 256 Kio |
| J-G8 | Aucun `unsafe`, aucun flottant sur ce chemin | Galet | Galet 0.2 | **fait** (`unsafe_code = "forbid"`, aucun flottant dans le sous-ensemble) |
| J-V1 | Charte : « définitivement » retiré, effets rangés pour une version future, repli opaque ; architecture §3.3 alignée | Silex (exigence 2, V1) | révision de la charte | **fait** dans Jaspe 0.31.0 (`ca835e2`, `docs/design/effets.md`) |
| — | `silex-comp-core` : session par utilisateur, verrouillage, bascule, réservations d'effets (`opacity`, `transform`, rayon d'extension des dégâts) | Silex (6.2, 6.5) | 6.2, 6.5 | à faire |
| — | Jetons de thème et charte, qui font foi pour tout ce qui est dessiné | étape 6 | — | fait (`design/`) |
| VT-J1 | Composant **`MaskedText`** (jamais de texte révélé dans un cache de rendu partagé ; lecteur d'écran : « mot de passe, n caractères ») et invites du coffre (« Remplir pour … ? », focus initial sur « Refuser ») | Obsidienne (O.5, O-X11), Silex (É6 5.9) | 6.6 | à faire |
| VT-J2 | `silex-comp-core` : drapeau de surface **non capturable** ; entrée de presse-papiers **sensible** (un collage, 30 s, jamais à `clipboard-read`, ni aperçu ni historique) ; routage de `silex-proto-fill` | Obsidienne, Silex (É6 5.7–5.9) | 6.6 | à faire |
| GM-J1 | Fiche du magasin : **avis de confiance** (`TrustNotice` : dépôt, éditeur et depuis quand, rotation récente de clé, reproductibilité), autorisations et quotas demandés en phrases, avertissement de dépôt tiers | Géode (G.11 proposé) | 6.6 | à faire |
| O-X11 | `MaskedText` et composants de `vault-ui` (même besoin que VT-J1) — voir §8.1 | Obsidienne (O.5) | avant 6.6 | à faire (aucune trace à la tête `8363ac9`) |

## 4. Ce que l'on attend de Pyrite

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| J | `std` pour `x86_64-unknown-silex` | Jaspe, étape 6 | étape 4 | à faire |
| X13 | `sbuild` déterministe et étape `package` qui appelle `geode pack` | Géode (G.8) | 5.4 puis 5.7 | à faire |
| A-V11 | Serveur de macros procédurales dans un **processus à part** (deux `Memory`, ni fichier ni réseau, quota) ; `rt::dl` seulement dans ce processus | Silex (P1, V11) | étape 5 | à faire ; pas encore dans les exigences de Pyrite |
| A7 | Piles de 8 Mio et 2 Mio, aucune réservation de 256 Mio | Pyrite envers sa propre étape 5 | 5.1 | à faire |

## 5. Ce que l'on attend de Géode

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| GÉ-5.2 | Les domaines d'`appdata` sont créés par `permd` **à la première exécution, par utilisateur**, et non par `geoded` à l'installation ; installer pour soi ou pour tous (approbation de l'administrateur) | Silex (comptes ; I4) | G.7 | décidé ; Géode dit encore le contraire (§5.1, §5.2, X4) |
| GÉ-D16 | Signatures **Ed25519 seules** derrière une interface hybride tant qu'aucune implantation Rust de SLH-DSA n'est auditée (aucune au 2026-12-11) ; cible SLH-DSA-SHA2-128s ; écart provisoire assumé, à refermer. La même règle vaut pour `sysupdate` (V15) et la vérification par Galet | décision du propriétaire | G.3 ; démarrage vérifié | décidé ; conforme à Géode D16 (« si aucune SLH-DSA auditée n'existe à G.3, Ed25519 seul est accepté ») |
| X14 | Démarrage vérifié préalable au scellement TPM (I11) | Silex | — | à faire (Géode le renvoie à « plus tard ») ; jalon G.14 proposé par le dossier C |
| GM-1 | **Mise à jour du système** dans le périmètre de Géode (retirer « mises à jour du système » des non-objectifs de §1.4, trancher Q3) : ensemble système signé (paire de démarrage + fiche système), `geode-sys-core` sur un trait `Esp`, `geode-sysupdate` seul écrivain de l'ESP (fichiers préalloués), essais et repli avec `galet-bootctl`, `confirm_boot` tenu par `init` seul, `min_version` relevé à la confirmation ; **dès l'étape 3, par clé USB** | Silex (contrôleur, 2026-12-11, sur la demande du propriétaire) | G.8 (hôte), G.12 (Silex, hors ligne), G.14 (démarrage vérifié) — proposés | décidé ; Géode dit encore le contraire (§1.4, Q3 « après l'étape 7 ») |
| GM-2 | **TLS obligatoire** pour `geode-fetch` vers un dépôt en ligne (confidentialité seulement, l'intégrité reste à TUF) ; couverture (*k* = 8 fiches tirées au hasard à chaque vérification), gigue de ± 30 min, `User-Agent` commun, aucun identifiant ; trancher Q2 | Silex (contrôleur, 2026-12-11) | G.13 (proposé) ; Silex 7.5 | décidé ; pile TLS : question ouverte (É7 §13 bis) |
| GM-3 | Magasin complété : canaux (`stable`, essai), politique par application (automatique / me prévenir / manuelle), créneaux, application ouverte, **pour moi / pour tous**, quotas du magasin et du transit, miroirs signés, `geode export` hors ligne | Silex (contrôleur, 2026-12-11) | G.6 (quotas, racines), G.7 (politiques), G.11, G.13 — proposés | décidé (principe) ; détail proposé au dépôt Géode |
| GM-4 | Renumérotation des jalons de Géode (G.7, G.8, G.12, G.14 insérés) **ou** ajout en fin (G.11 à G.14) : au choix de Géode | dossier C §6 | avant G.7 | à trancher par Géode |
| — | Le shell (3.7) et la session (6.4) obtiennent les binaires installés par `geode-store` (X5) | — | 3.7, 6.4 | dépend de G.7 (à faire) |
| GÉ-D14 | **Défaut du ramasse-miettes** : D14 ne marque que `current` et `previous` ; les cristaux d'une instance **en cours d'exécution** doivent faire partie des racines (sinon une mise à jour suivie d'un ramassage retire le texte d'une application ouverte) | Silex (contrôleur, 2026-12-11 ; [dossier C](design/geode-mise-a-jour-et-magasin.md) M5) | G.6 | à faire |
| O-X12 | Identité d'application **stable et attestée** ; capacité `browser` déclarable au manifeste et visible à l'installation — voir §8.1 | Obsidienne (O.5) | G.2 (fiche) | à faire : G.2 est clos sans `browser` (tête `e788f0d`) ; à reprendre dans un jalon suivant de Géode |

## 6. Ce que l'on attend d'Ardoise (le système de fichiers)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| A5 | `rename` qui remplace atomiquement, création exclusive (`create_new`), dates en ns strictement croissantes | Pyrite (4.2, 5.4) | A.2 ; Silex 3.4 | décidé (conception d'Ardoise §8, Q4) ; à faire |
| X4, X7 | Écriture de `system/` réservée à `geoded` ; **lot** atomique (`apply`, ≤ 64 opérations sur ≤ 4 dossiers) | Géode (G.7) | A.2 ; Silex 3.4 | décidé (`apply`) ; à faire |
| A1 | Images partagées en lecture seule (`map_readonly`) | Pyrite (5.2, 5.4) | A.4 ; Silex 3.3 | à faire |
| AR-v2 | **Format v2** : chiffrement authentifié par utilisateur réservé — bit de fonctionnalité, drapeau par objet, nonce d'objet de 16 octets, identité de domaine **utilisateur ‖ application** (I6), clés dérivées jamais écrites, **une étiquette de 16 octets par étendue** ; un lecteur v1 refuse un volume chiffré | Silex (comptes, 3.9) | réservation avant Silex 3.4 ; chiffrement à 3.9 | décidé le 2026-12-11 ; **à la tête committée** (`406d598`) la conception ne réserve que la clé `u32` par domaine ; le §5.13 du v2 (bit `ENCRYPTION`, drapeau `ENCRYPTED`, nonce, identité (utilisateur, application), étendue de 48 octets) est écrit dans l'arbre de travail d'Ardoise, **non committé** |
| K6 | `barrier()` pour la révocation en trois temps | Silex (`permd`, 3.6) | A.3–A.4 ; Silex 3.3 | à faire |
| I18 | `volume_info`, `clear_domain`, `open_object` | Silex (`permd`, É6 `restore`) | Silex 3.3 | à faire |
| P3 | Lecture seule sur `NotDurable` (option `allow_volatile`) | Silex (étape 2, Q9) | A.2 ; Silex 3.4 | décidé (Ardoise §8, Q10) ; à faire |
| — | Code du service `fs` et de `silex-proto-fs` (A.4 en lecture, A.5 en écriture) ; son intégration est dans les jalons 3.3 et 3.4 de Silex | Silex | A.4, A.5 | décidé (**confirmé** par le contrôleur le 2026-12-11) ; à faire |
| AR-3.9 | `ardoise-crypt` : étendue authentifiée de 48 octets, nonce dérivé de (nonce d'objet, bloc logique, génération), données associées, outil hôte `check --keys` | Silex (plan 3.9) | jalon d'Ardoise à fixer, après A.5 | à faire (proposé) |
| AR-Q391 | Réserver le **chiffrement des noms de fichiers** dans le format v2 | Silex (plan 3.9, Q-3.9-1) | avant Silex 3.4 | **décidé** (contrôleur, 2026-12-11) ; à la tête committée `406d598` : rien ; dans l'arbre de travail d'Ardoise (0.3.0, **non committé**) : réservé sous le bit `ENCRYPTION` (drapeau `ENCRYPTED` d'un dossier, noms de 48 à 272 octets, SIV, recherche par étiquette) |
| O-X6 | Domaine `org.silex.vault` par uid, chiffré ; `rename` remplaçant **atomique** ; `sync` qui garantit l'ordre « entrées avant `head` » — voir §8.1 | Obsidienne (O.4) | 3.4, 3.9 (Ardoise A.2 et suivants) | à faire : Ardoise n'écrit rien encore (A.2) |

## 7. Ce que l'on attend de rustty

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| R1 | Licence MIT OR Apache-2.0 | Silex (console) | avant 3.5 | **fait** (0.1.0-alpha.199, `fe3fe12`) |
| R2, R3, R12 | Crate `rustty-vt-core` : `no_std` + `alloc`, sans dépendance tierce (automate DEC au lieu de `vte`), fuzzée, horloge injectée | Silex (console, `vt`) | avant 3.5 | à faire |
| R4, R5, R9, R10 | OSC 52 désactivé par défaut et borné ; titre nettoyé et borné ; collage encadré nettoyé ; rapports bornés à DA et DSR (tests de non-régression) | Silex | avant 3.5 | à faire (R10 déjà conforme) |
| R6 à R8, R11 | Liens, réseau, images, rechargement de configuration : version Silex au bureau | Silex | étape 6 | plus tard |

## 8. Ce que l'on attend d'Obsidienne (le coffre)

Obsidienne 0.1.0 (tête `4b4ab9e`) : conception, format v1 et plans, pas
encore de code. Sa conception (`docs/design/conception.md` du dépôt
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
| O-1 | Cœur sur l'hôte (`no_std` + `alloc`, sans `unsafe`, Miri, fuzzing) : `obsidienne-format`, `-crypto`, `-core` (automate) | Silex | O.1 (proposé) | à faire |
| O-2 | Imports hostiles dans `vault-parse` sans capacité (KDBX 4, Bitwarden, CSV ; aucun déclencheur importé), exports chiffrés, générateur (rejet uniforme), TOTP (RFC 6238) | Silex | O.2, O.3 | à faire |
| O-3 | Primitives listées dans `docs/dependencies.md` **avec leur état d'audit** (règle reformulée, voir CR-1) ; **une** bibliothèque Ed25519 pour tout Silex (agent SSH) | Silex (CE, É7 7.7) | O.1, O.6 | état d'audit **fait** dans la conception (D10, vérifié le 2026-12-11) ; liste et Ed25519 à faire |
| CR-1 | **Écart assumé, porté par Onyx pour tout le système** (reformulé en 0.11.0 : décision de l'utilisateur du 2026-12-11, « Les bibli crypto serviront pour tout le système ») — il vaut pour chaque client d'Onyx (Obsidienne, `accountd`, `fs` en 3.9, Géode, TLS, SSH), et aucun client ne dépend directement d'une crate de primitives : `argon2`, `hkdf`, `sha2`, `zeroize`, `subtle` n'ont **aucun audit publié** ; `chacha20poly1305` n'a été audité (NCC Group, 2020) que sur sa série 0.3, que la version employée ne reprend plus. Acceptées **en versions épinglées**, avec les **vecteurs officiels** et une **vérification croisée** contre les implantations de référence figée en vecteurs engendrés hors du dépôt (aucun C appelé) ; **audit d'Onyx exigé avant toute 1.0** d'un projet qui en dépend | Silex (contrôleur, 2026-12-11), sur le constat d'Obsidienne (D10, Q1) ; reformulé sur la décision de l'utilisateur (Onyx) | O.1 ; 3.8, 3.9 ; G.3 ; 7.5, 7.7 | décidé ; CE §4.7 reformulée ; répond à la question Q1 d'Obsidienne (à reporter dans son dépôt) |
| O-4 | Règle de versions d'Obsidienne (O.N → 0.(N+1).0, comme les dépôts frères) à confirmer à la création | Silex | création | **fait** (0.1.0, `docs/plans/00-decoupage-et-regles.md` : O.N livre 0.(N+1).0) |

### 8.1 Ce qu'Obsidienne attend des autres (O-X1 à O-X14)

Recopiées de la conception d'Obsidienne (§12, tête `4b4ab9e`), où elles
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
| O-X14 | Basalte | Révoquer une capacité `Memory` après une lecture (`OneShot`) ; à vérifier, sinon `vaultd` réécrit la zone à zéro au bout de 5 s | — | O.4 | à faire (§1 : rien pour une `Memory` à la tête `f203177`) |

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
| X10, X11 | Invite d'installation et de mise à jour ; page Applications des Réglages | Géode | **6.6** (6.5 avant le 2026-12-11) | à faire |
| J | Compositeur, `session`, `desktop`, `picker`, protocoles `silex-proto-window`, `-notify`, `-netpolicy`, `-perm` ; réservations d'effets (`alpha_mode`, `set_material`) dès 6.2 | Jaspe | étape 6 | à faire |
| X12 | `connect tcp 443 hosts(<dépôt>)`, débit, client HTTP/1.1 minimal | Géode | 7.3 à 7.5 | à faire |
| GM-S2 | **Pile TLS** cliente auditée (TLS 1.3), partagée par Géode et les applications autorisées ; choix ouvert (É7 §13 bis) | Géode (GM-2) | 7.5 | décidé (TLS obligatoire) ; pile choisie par un **dossier de décision à l'ouverture de l'étape 7** (contrôleur, 2026-12-11) |
| O-S2 | `vault-ui`, `silex-proto-fill` 1.0, surfaces non capturables, presse-papiers sensible | Obsidienne (O.5 ; O-X9, O-X10) | 6.6 | décidé (principe) ; à faire |
| O-S3 | Client SSH qui signe par l'agent de `vaultd` (`vault:ssh-sign`) | Obsidienne (O.6 ; O-X13) | 7.7 | décidé ; à faire |
| V18 | `sshd` ne crée pas lui-même la session (`accountd`, puis `sessiond`) | P1 | 7.8 | à faire |

## 10. Ce que l'on attend d'Onyx (la cryptographie commune)

Décision de l'utilisateur du 2026-12-11, mot pour mot : « Les bibli crypto
serviront pour tout le système » (CE §4.7, §8). Onyx (`silex-forge/onyx`)
est **en cours d'extraction** depuis Obsidienne : à la date, la crate
`onyx-crypto` vit à la tête d'Obsidienne (`32a19d9`, 0.2.0, conception
D29) et dans un dépôt local d'Onyx (`c522391`, sans dépôt distant, sans
README ni version, arbre de travail modifié) ; **rien n'est publié**.
Interface à la tête d'Obsidienne : Argon2id à paramètres validés
(`KdfParams`), XChaCha20-Poly1305 à nonce consommé par `seal`, HKDF-SHA-512
à `Domain` obligatoire, SHA-256, comparaison à temps constant, `Key32` et
`SecretBytes` effacés, `RandomSource` qui peut refuser ; `no_std` +
`alloc`, sans `unsafe`, sans C.

| N° | Besoin d'un client | Client | Jalon du client | État réel dans Onyx |
|---|---|---|---|---|
| ONX-0 | Dépôt publié, version, README, `docs/dependencies.md` avec l'état d'audit de chaque crate (CR-1), même porte « pas de C » qu'Obsidienne (NC-1) | tous | avant le premier client hors d'Obsidienne (3.8) | à faire (extraction en cours) |
| ONX-1 | Argon2id, HKDF-SHA-512, XChaCha20-Poly1305, effacement, aléa qui refuse | Obsidienne (O.1) | O.1 | **fait** dans `onyx-crypto` à la tête d'Obsidienne (O.1 clos, 0.2.0) |
| ONX-2 | Argon2id des mots de passe, HKDF des clés de service (`silex.service.v1`), tickets ; `RandomSource` branchée sur `rt::random` (qui refuse sans entropie, plan 3.1) | Silex (`accountd`, 3.8) | 3.8 | primitives présentes ; branchement à faire |
| ONX-3 | AEAD d'étendue avec données associées (volume, domaine, objet, bloc logique, génération), dérivation de clé d'objet, chiffrement déterministe SIV des noms (AR-Q391) | Ardoise (`ardoise-crypt`), Silex (`fs`, 3.9) | 3.9 | AEAD présent ; **SIV des noms absent** |
| ONX-4 | Signatures **Ed25519** (vérification, et signature pour les éditeurs), empreintes SHA-256 ; interface hybride prête pour SLH-DSA (GÉ-D16) | Géode (`geode-trust`, G.3) ; Galet (vérification, plus tard) | G.3 (Géode l'a fait sans Onyx) | **absent** ; Géode 0.5.0 (`16b39ba`) a écrit `geode-trust` directement sur `ed25519-dalek` : à faire passer par Onyx |
| ONX-5 | **Une** Ed25519 pour tout le système : agent SSH de `vaultd`, client et serveur SSH | Obsidienne (O.6), Silex (7.7, 7.8) | O.6, 7.7 | absent (même manque qu'ONX-4) |
| ONX-6 | Fournisseur de primitives de la pile TLS 1.3 (échange X25519, AEAD ChaCha20-Poly1305 et AES-GCM, SHA-384, vérification des certificats ECDSA P-256 et RSA) | Silex (7.5), Géode (`geode-fetch`, GM-2) | 7.5 | absent ; périmètre fixé par le dossier de décision TLS (É7 §13 bis) |

## 11. Ce que l'on attend de tous les dépôts

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| NC-1 | **Aucune dépendance C** : la porte de qualité de chaque dépôt refuse toute crate `-sys`, liaison FFI ou outil de construction de C (`cc`, `cmake`, `bindgen`, `pkg-config`) dans `cargo tree` (hôte et cible, développement et construction compris) | l'utilisateur, 2026-12-11 (« Galet à 320ko et bibli rust... pas de C ! ») | dès maintenant | **fait** chez Obsidienne (`check.sh`, 0.1.3) ; à faire ailleurs (relu à la tête de chaque dépôt en 0.11.1) |
| LG-1 | **Un SVG source par pierre**, rendus dérivés mécaniquement (atlas, icônes, manuel, sites) | l'utilisateur, 2026-12-11 | à l'arrivée des dessins | **en cours** : dessins en deuxième version, rien d'intégré |

## Incohérences encore ouvertes

Relues une à une le 2026-12-11 (0.10.2, complétées en 0.10.3) à la tête
committée de chaque dépôt ; les numéros de 0.9.1 sont gardés.

1. **Galet en retard sur Basalte** — *ouverte.* Galet 0.1.2 épingle la
   révision de Basalte 0.5.16 (`f99f31e`), Basalte est à 0.5.26 ; aucun
   des dix commits depuis ne touche les crates du protocole
   (`lib/boot-info`, `lib/paging`, `lib/elf`, `lib/arch`, `lib/tsc`) —
   l'écart est de version, pas de contrat, mais aucun test croisé ne le
   garantit.
2. **N14 contre E2** — *ouverte* : affinité **par processus** (N14) et
   **par fil** (E2), toutes deux au jalon 1.8 ; à trancher dans le plan
   1.8.
3. **X1** — *ouverte* : le cas exact de X1 (mémoire remplie par un
   processus, scellée, transférée, projetée en exécution par un autre)
   n'a toujours aucun scénario dans Basalte.
4. **Versions citées par les frères** — *ouverte, mais allégée* : Géode
   (X3 à X13 : « jalon 3.4 (0.18.0) », « 3.1 (0.15.0) »…) et Pyrite (A4,
   A11, A12) citent des versions et l'ancien ordre de l'étape 3 ; depuis
   le 2026-12-11, la version de Silex est découplée des jalons (CE §5,
   table de correspondance) : seuls les **numéros de jalon** font foi, et
   les versions citées se lisent par la table. Reste à corriger dans
   Géode et Pyrite l'ordre (`permd` 3.6, interpréteur 3.7) ; Pyrite écrit
   encore « silexfs » (A5).
5. **Création des domaines d'`appdata`** — *ouverte* : Géode (§5.1,
   §5.2, X4, tête `e788f0d`) les fait encore créer par `geoded` à
   l'installation ; décidé : par `permd`, à la première exécution, par
   utilisateur.
6. **Ardoise et les réservations** — *ouverte* : à la tête committée
   (`406d598`), la conception ne réserve que la clé `u32` par domaine ;
   le format v2 avec §5.13 (bit `ENCRYPTION`, drapeau, nonce, identité
   (utilisateur, application), étendue de 48 octets) existe dans l'arbre
   de travail d'Ardoise, non committé. Se ferme au commit d'Ardoise.
7. **Service `fs`** — **fermée** : code dans Ardoise, intégration dans
   Silex, confirmé par le contrôleur le 2026-12-11.
8. **Macros procédurales** (V11) — *ouverte* : l'exigence A-V11 n'est
   toujours pas dans les exigences de Pyrite (tête `8c4ff43` inchangée).
9. **Numérotation de Silex** — **fermée** : version découplée des jalons
   (décision du contrôleur, CE §5) ; Q11 des étapes 2 et 3 close.
10. **Jaspe et le découpage** — *ouverte* : le README de Jaspe (tête
    `8363ac9`) nomme encore quatre projets (Silex, Basalte, Pyrite,
    Jaspe), sans Galet, Géode, Ardoise ni Obsidienne — alors qu'il décrit
    désormais le sous-ensemble pour Galet.
11. **Noms de fichiers chiffrés** — *tranchée en 0.10.4, ouverte jusqu'au
    commit d'Ardoise* : décidé par le contrôleur le 2026-12-11, Ardoise
    réserve le chiffrement des noms dans son v2 (Q-3.9-1, AR-Q391) ; la
    réservation existe dans l'arbre de travail d'Ardoise, pas à sa tête
    committée (`406d598`).
12. **Mise à jour du système chez Géode** — *nouvelle* : Géode §1.4 la
    range en non-objectif et Q3 la renvoie « après l'étape 7 » ; décidé
    le 2026-12-11 : par Géode, dès l'étape 3 par clé USB (GM-1).
13. **Ramasse-miettes de Géode** — *nouvelle* : D14 ne marque pas les
    cristaux d'une instance en cours d'exécution (GÉ-D14).
14. **Galet qui écrit** — *nouvelle* : Galet n'écrit rien sur le disque
    aujourd'hui ; le comptage des essais exige qu'il décrémente le bloc de
    contrôle avant de lancer (GA-B2, tranché au versement : seule
    écriture permise).
15. **TLS** — *nouvelle* : Géode Q2 (TLS pour le transport) est ouverte
    et l'étape 7 le rangeait en non-objectif ; décidé obligatoire pour
    Géode, non-objectif corrigé dans É7, pile à choisir (É7 §13 bis).
16. **Crates cryptographiques « auditées »** — **fermée en 0.10.3** par
    décision : la règle de CE §4.7 disait « crates auditées » alors que
    `argon2`, `hkdf`, `sha2`, `zeroize` et `subtle` n'ont aucun audit
    publié et que l'audit de `chacha20poly1305` (2020, série 0.3) ne
    couvre pas la version employée (constat d'Obsidienne, D10). Règle
    reformulée, écart assumé avec ses compensations (CR-1).
17. **Entropie absente** — **fermée en 0.10.4** par décision du
    contrôleur : `rt::random` refuse (`NotReady`) tant que le service
    `entropy` (RDRAND/RDSEED, gigue, `virtio-rng`, graine persistée) n'a
    pas dit qu'il est prêt ; jamais de repli silencieux ; coût accepté :
    démarrage bloqué sur un matériel sans source (plan 3.1, CE §2 V14).
18. **Jalons du coffre** — *nouvelle, fermée en 0.10.3* : Obsidienne
    0.1.0 insère O.3 (imports et TOTP) ; les renvois de Silex (É3, É6,
    É7, plans 3.8 et 3.9, ces exigences) sont décalés d'un cran.
19. **`vault:fill` absent du plan 3.6** — **fermée en 0.10.4** : les
    ressources `vault:fill` et `vault:ssh-sign` sont ajoutées au plan 3.6
    (décision du contrôleur), numéros fixés dès 3.6.
