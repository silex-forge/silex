# Exigences entre projets

Date : 2026-12-11 (remis à plat en 0.9.1 ; décisions de l'après-midi et état relu en 0.10.2 ; Obsidienne 0.1.0 et écart cryptographique en 0.10.3 ; décisions du contrôleur de la fin d'après-midi en 0.10.4 ; décisions de l'utilisateur en 0.11.0 ; état relu à la tête de chaque dépôt en 0.11.1 ; décisions de l'utilisateur sur les pierres, la palette et les rôles, décisions du contrôleur sur le nonce, le coffre et la signature de Géode, états relus et incohérences reprises en 0.11.2 ; états relus à la tête de chaque dépôt, Quartz créé et publié, premier essai sur matériel réel, logo validé au manuel et incohérences reprises en 0.11.3) · Ce document rassemble ce que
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

## État des dépôts, vérifié le 2026-12-13

> **Relevé daté, non refait depuis.** Basalte, Galet, Jaspe, Quartz, Ardoise
> et Silex ont avancé depuis le 2026-12-13 : pour eux, les révisions et
> versions assemblées par Silex 0.25.x sont dans [`etat.md`](etat.md). Les
> lignes ci-dessous disent l'état à cette date.

Relu en 0.11.3 à la tête committée de chaque dépôt (`git log -1`, dernier tag, manifestes à `HEAD`, tête du `CHANGELOG.md`, README) ; ce qui n'est que dans un arbre de travail est dit comme tel et ne compte pas.

| Dépôt | Tête committée | Version | Ce qui est fait |
|---|---|---|---|
| Basalte | `bdbaf10` | 0.7.3 (non tagué ; dernière étiquette : v0.6.24) | jalons 1.1 à **1.7 (`init`, 0.7.0) et 1.9 (pilotes, 0.7.1) clos** ; **jalon 1.8 (plusieurs cœurs) commencé** (0.7.2 : `basalte-smp`, réveil INIT-SIPI-SIPI, autres cœurs au repos) ; relecture indépendante de 1.6 corrigée (0.6.11–0.6.14) ; contrat de démarrage **v11** (0.6.15 : journal préservé `PreservedLog`, diagnostic), traces sur le tampon GOP au démarrage et sur panique (0.6.19, 0.6.29), attente APIC bornée (0.6.30), interface `ABI_REVISION` (0.6.26), `screen-fault` corrigé sur 52 bits (0.7.3), 73 scénarios QEMU ; contrôle « aucun C » dans la CI et `xtask check` ; le noyau n'a pas encore été vu démarrer sur matériel réel au moment de la 0.6.22 ; arbre de travail propre |
| Galet | `6024985` | 0.4.0 (non tagué ; dernière étiquette : v0.3.0) | menu graphique dessiné par `jaspe-boot` (toujours montré, logo de Silex, repli en texte y compris sur défaut d'allocation N3 de Jaspe 0.41.5) ; contrat v11 de Basalte (`d8e5432`), récupération du journal préservé dans `\silex\dmesg.log` (rotation `dmesg.old`), entrée « Silex — diagnostic », version du noyau lue dans `kernel.elf`, traces de chargement et bandeau rouge sur panique (0.3.1) ; `galet.efi` de **253 440 octets** sous le plafond de 320 Kio, 38 scénarios ; contrôle « aucun C » (`no-c`) ; sur matériel réel, affiche son menu et lance un autre système ; arbre de travail modifié (entrée 0.4.1 non committée) |
| Jaspe | `6c52653` | 0.45.0 (non tagué ; dernière étiquette : v0.42.0) | contrôle « aucun C » (0.41.1, hôte et UEFI) ; relecture 3 corrigée (0.41.2–0.41.6) ; **lanceur plein écran en grille** et charte § 6.3 réécrite (0.42.0), **sélecteur Alt-Tab** (0.43.0), **bouton-logo et automate `GlobalKeys`** de la touche Silex (0.44.0), **barre d'onglets `Tabs`** (0.45.0) ; palette des pierres (piste B), onze logos SVG et rôles ; arbre de travail modifié (entrée 0.46.0 `jaspe-desktop` non committée) |
| Quartz | `529ff49` | 0.6.0 (v0.6.0) | **créé et publié** (`silex-forge/quartz`), **pilotes en espace utilisateur**, **PS/2 dans son périmètre** ; jalons **Q.1** (`quartz-ps2` vérifié contre capture i8042 de QEMU, `quartz-pci`, file `quartz-virtio`), **Q.2** (`quartz-fb`, interface `surface-de-sortie.md`) et **Q.5** (transport virtio 1.x sur PCI) faits sur l'hôte (logique pure) ; manuel HTML ; aucune dépendance tierce, contrôle « aucun C » dans la porte ; aucun processus pilote ne tourne encore sur Basalte ; arbre de travail modifié (entrée 0.7.0 `quartz-virtio-blk` non committée) |
| Pyrite | `8c4ff43` | 0.1.1 (non tagué ; dernière étiquette : v0.1.0) | conception et plans, aucun code ; **pas de contrôle « aucun C »** (aucun code) ; arbre de travail propre |
| Géode | `83547e0` | 0.5.6 (non tagué ; dernière étiquette : v0.5.1) | G.1, G.2, **G.3 clos** (`geode-trust`, Ed25519 seul sous interface hybride, place SLH-DSA réservée) ; **relecture indépendante de G.3 entièrement corrigée** à la tête (0.5.2 à 0.5.6 : I-1, I-2, I-3, M-1 à M-10, S-5) ; contrôle « aucun C » durci en 0.5.5 (`cargo metadata --locked`) ; toujours sur `ed25519-dalek` directement (bascule sur Onyx à venir) ; arbre de travail modifié (entrée 0.5.7 non committée) |
| Ardoise | `a4843d4` | 0.4.1 (v0.4.1) | A.1 et format v2 (réservations du chiffrement des contenus et des noms) ; **jalon A.2 clos** (0.4.0–0.4.1) : écriture en ligne par copie sur écriture (`FsWriter`), `rename` remplaçant atomique, lots atomiques `apply`, domaines et quotas, lecture seule sur échec, `scrub`, disque simulé `ardoise-sim` et campagnes de coupures de courant, campagne de mutations de la validation ; contrôle « aucun C » ; service `fs` (A.4–A.5) à faire |
| rustty | `fe3fe12` | 0.1.0-alpha.199 | terminal alpha sur l'hôte ; MIT OR Apache-2.0 ; **pas de contrôle « aucun C »** |
| Obsidienne | `3bc0d96` | 0.2.12 (v0.2.12) | O.1 clos ; basculé sur **Onyx 0.13.0** (0.2.11, derrière `obsidienne_format::crypto`) ; **O.2 avancé** sur l'hôte (tâches 1 à 8 et 10 : stockage, automate `Locked`/`Open`, entrées, tickets, écriture atomique sur coupures, correspondance exacte, remise et consentement, verrouillage, inactivité et réglages) ; contrôle « aucun C » durci (0.2.6) ; arbre de travail modifié (entrée 0.2.13 non committée) |
| Onyx | `aaf71fd` | 0.13.0 (v0.13.0) | `onyx-crypto` ; Ed25519 strict et SHA-256 en flux ; **relectures adverses 1 et 2 corrigées** (0.4.0 à 0.13.0 : générateur déterministe interne `rng::Generator` réensemencé en 0.8.0, Argon2id borné par construction à 256 Mio / 4 passes / 4 voies en 0.9.0, stricteté Ed25519 prouvée en 0.10.0, sel HKDF encadré — rupture des octets dérivés — en 0.11.0, effacement de pile `secret::scrubbed` sur 48 Kio en 0.12.0, porte « aucun C » étendue en 0.13.0) ; **aucun audit publié** des primitives employées, audit exigé avant toute 1.0 ; arbre de travail modifié (entrée 0.14.0 non committée) |
| Silex | ce dépôt | 0.11.3 | documents seulement ; étapes 2 à 7 pas commencées côté Silex ; version découplée des jalons (CE §5) ; manuel HTML mis à jour avec le logo validé de Silex |

## 1. Ce que l'on attend de Basalte (le noyau)

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| N1, N2, N7, N9, N12 | Modes de cache `UC`/`WC`, arène DMA et `memory_physical`, `handle_info`, projections qui survivent à la `Memory`, étiquettes de 64 bits | étapes 2, 3 ; Jaspe (J) ; Géode (X1) | 1.4 | fait |
| N3 | Message MSI d'un `Interrupt` ; interruption dirigée vers un cœur | étape 2 | 1.4 ; dirigée : 1.8 | MSI fait ; dirigée à faire |
| N5, N8, N11, N13, N16, N17, N18 | Heure réelle, `process_grant` et mort des descendants, comptes, budget par groupe, priorités, TLS, `futex` | étapes 2, 3, 4 ; Géode (X2) | 1.5 | fait (jalon clos) |
| N4, N6, N19 | Échéances absolues, `PeerClosed`, plusieurs receveurs | étapes 2, 3 | 1.6 | **fait** (jalon 1.6 clos, Basalte 0.6.0) |
| — | Notifications et interruptions liées à une `Endpoint` | étapes 2, 3 | 1.6 | **fait** (0.5.25 ; jalon clos en 0.6.0) |
| N15 | Révocation par étiquette (`endpoint_revoke`) | étape 3 (`permd`) | 1.6 | **fait** (0.5.26 ; relecture finale, 0.6.2 : annule aussi les appels en file et les réponses en attente qui portent l'étiquette) |
| N10 | Tables ACPI en lecture seule pour `init` | étape 2 | 1.7 | **fait** (Basalte 0.6.8, jalon 1.7 clos en 0.7.0) |
| N14 | Affinité par processus (`process_set_cpus`) | étape 3 ; Géode (X2) | 1.8 | à faire (1.8 commencé en 0.7.2, ordonnancement multi-cœur à faire) |
| N20 | Objet `IoPort` (plage de ports par la carte d'E/S du TSS), donné au seul service `power` (P1, V10) | Silex (comptes, arrêt ordonné) ; Quartz (1.9) | 1.9 | **fait** (`IoPorts` bornés, Basalte 0.7.1, jalon 1.9 clos) |
| E4 | Géométrie du tampon GOP passée à `init` | étape 2 | 1.7 (sinon 2.2) | **fait** (Basalte 0.6.10, puis bloc de départ `BSLTSTRT` en 0.6.25, jalon 1.7 clos) |
| E6 | Genres `boot-image` et `registry:` dans le manifeste d'`init` | étape 2 | 1.7 | **fait** (`basalte-manifest`, jalon 1.7 clos en 0.7.0) |
| E7 | Sortie « définitive » d'un service (pas de relance) | étape 2 | 1.7 | **fait** (code 3 jamais relancé, Basalte 0.6.32) |
| E8 | Mort spontanée d'un processus = mort de ses descendants | étape 2 ; étape 3 (K3) | 1.9 | **fait** (mort d'un superviseur = mort de ses descendants, Basalte 0.7.1, jalon 1.9 clos) |
| E2 | Affinité par fil (`ThreadSpec` version 2) | étape 2 | 1.8 | à faire |
| E9 | Numéro du cœur lisible en mode utilisateur (`rdtscp`) | étape 2 | 1.8 | à vérifier |
| E1 | IOMMU (VT-d) : DMA par fonction, remappage des interruptions (P1, V1) | étape 2 | 2.5 (adopté le 2026-12-11) | à faire |
| E3 | Révocation des projections d'une `Memory` dérivée | étape 2 | 3.1 (non exigé à l'étape 3 : K5) | à faire |
| E5 | Attente courte sans battement (TSC-deadline) | étape 2 | étape 6 ou à la première mesure | plus tard (`spin_delay` livré en 0.7.1 pour les délais courts de pilotes) |
| E10 | Taille de l'arène DMA (16 Mio) | étape 2 | — | rien à faire |
| K1 | `memory_read` / `memory_write` (copie entre l'appelant et une `Memory`) ; revient sur la décision de 0.5.7 | étape 3 (`fs`) ; Ardoise (Q3) | 1.8 | à faire (à relire) |
| K2 = A3 | `PT_TLS` accepté par `basalte-elf` (chemin des exécutables indépendants de la position) | étape 3 ; Pyrite | avant 3.1 | à faire |
| K4 = A9 | Adresse de faute **et `rip`** rendus au parent par `process_status` | étape 3 ; Pyrite | 1.7 | **fait** (`process_status` page 1, `basalte_sys::process_fault`, Basalte 0.6.33) |
| K7 | Genre `quota = rest:<pourcentage>` dans `basalte-manifest` | étape 3 (interpréteur) ; Pyrite | 1.7 | à vérifier (jalon 1.7 clos ; `Manifest::rest_pages` vu en 0.6.14) |
| K8 = A10 | `RDRAND` sous TCG ; machine de test avec et sans `RDRAND`, 8 Gio, 8 vCPU | étape 3 ; Pyrite | maintenant (banc) | à vérifier |
| K9 | Borne écrite du nombre de poignées par processus, `QuotaExceeded` | étape 3 | référence | à faire |
| O1 | Explorateur d'entrelacements en crate (`basalte-interleave`), utilisable hors du noyau | étapes 2, 3 | 1.8 | **fait** (crate sans dépendance ni `unsafe`, SC et x86-TSO, 0.5.25) ; usage hors du noyau à prouver en 2.3 |
| A2 | Projections contiguës de plusieurs Gio fusionnées | Pyrite | 1.8 | à faire (bloquant pour Pyrite) |
| A12 | Nombre de fils et de processus d'une construction : mesure | Pyrite | 1.8 (mesure) ; 3.6 (quotas) | à faire |
| V2 | `init` abandonne ce qu'il a donné (tampon GOP, tables ACPI, image de démarrage) ; série réduite en construction livrée (V19) | Silex (P1) | 1.7, 1.8 | **fait pour `init`** (capacités de départ fermées et vérifiées mortes, Basalte 0.6.32) ; série réduite (V19) à vérifier |
| X1 | `Memory` remplie, **scellée**, transférée puis projetée en exécution par un autre processus | Géode (G.9 ; G.7 avant la renumérotation de Géode 0.4.2) | 1.5 | partiel : le sceau existe, aucun scénario ne prouve le cas exact (voir incohérences) |
| X2 | Quotas, budget, affinité fixés par le lanceur ; `clock_now(Utc)` ; aléa pour `geode-fetch` | Géode (G.9) | 1.4 à 1.8 | quotas, budget, horloge faits ; affinité à faire (1.8) |
| J | Étiquette posée par la session (N12), `handle_info` avant projection (N7), pas de faute si un client détruit sa `Memory` (N9) | Jaspe (compositeur) | 1.4 | fait |
| K-A6 | Aller-retour `call`/`reply` suivi à chaque jalon ; viser ≤ 1,2 µs **sans retirer de protection** | Silex (pilotes hors du noyau, décidé par le propriétaire le 2026-12-11) | chaque jalon | suivi : banc `ipc-bench` livré (1.6, tâche 7) ; 1 392 ns en profil « performance » sur la machine de développement, 1 521 ns sur l'intégration continue (0.5.27), sous la borne de 5 000 ns ; la cible de 1,2 µs est déclarée manquée par Basalte |
| K-A-irq | Banc `irq-latency` : interruption → pilote réveillé, mesuré (le dossier l'**estime** à 0,8–1 µs) | Silex (placement des pilotes §1.1) | 1.6 ou 1.8 | à faire (demandé) |
| P1.14 | **Écran de panique** : texte seul, minimal, dans le tampon GOP reçu au démarrage ; aucune entrée, glyphes fixes | Silex (contrôleur, 2026-12-11, liste fermée de P1) | 1.7 | **fait** (`basalte-screen`, police 5×7 embarquée, panique en rouge clair même avant lecture du contrat, Basalte 0.6.19 et 0.6.29) |
| O-X14 | Révoquer une capacité `Memory` après une lecture (`OneShot`, remise unique d'un secret) — voir §8.1 | Obsidienne (O.4) | — (avant O.4) | à faire : rien pour une `Memory` (non vérifié à la tête `bdbaf10`) ; à défaut, `vaultd` réécrit la zone à zéro au bout de 5 s |

## 2. Ce que l'on attend de Galet (le chargeur)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| — | Suivre le protocole de démarrage de Basalte (`basalte-boot-info`, `-paging`, `-elf`, `-arch`, `-tsc`, révision épinglée) ; Basalte épingle Galet en retour (`galet.rev`) | Basalte | à chaque changement du protocole | **à jour** (Galet 0.4.0, `6024985`) : Galet suit le contrat de démarrage **v11** de Basalte (0.6.15, `d8e5432`) ; en retour, Basalte (`bdbaf10`) épingle toujours Galet 0.1.3 (`16c979a`) |
| E4 | Tampon GOP et géométrie dans `BootInfo` | étape 2 | 1.7 | fait (déjà dans `BootInfo`) |
| G-0.2 | Menu sur Jaspe, plafond vérifié à la construction (**320 Kio**, relevé par l'utilisateur le 2026-12-11), aucune entrée de plus que le menu texte, repli en texte ; variante la plus complète qui tient dans le plafond | Silex (exigence « Il faut que galet utilise l'ui de jaspe ») | Galet 0.2 | **fait** (Galet 0.2.0 à 0.4.0 `6024985` : `jaspe-boot`, **253 440 octets** sous 327 680, `cargo xtask size` à chaque commit et en CI ; repli en texte y compris si le tampon arrière manque) |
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
| J-L1 | **Lanceur plein écran** : widget `LauncherGrid` (grille virtualisée de grandes icônes SVG, recherche dès la première frappe, flèches, `Entrée`, `Échap`, droite-à-gauche, arbre sémantique) ; **sélecteur Alt-Tab** : `AppSwitcher` (rangée d'icônes, titre, rectangles d'aperçu réservés) ; images de référence sur l'hôte et exemple `vitrine` ; **sans animation** sur processeur, transitions décrites seulement | l'utilisateur (2026-12-11), É6 §8.2 | 6.3 | **fait sur l'hôte** : grille plein écran et charte § 6.3 réécrite (Jaspe 0.42.0, `834a005`, ferme l'incohérence 20), sélecteur Alt-Tab (0.43.0, `628b632`), bouton-logo du panneau et automate `GlobalKeys` (0.44.0, `f4edf1e`) |
| J-E1 | Effets seulement avec le rendu sur carte graphique ; rendu sur processeur opaque et immédiat | l'utilisateur (2026-12-11) | — | **fait** (0.38.0 : `docs/design/effets.md` et charte corrigés ; `Item::Effect` ignoré, prouvé au pixel) |
| NC-1 (Jaspe) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **fait** (Jaspe 0.41.1, `516b480` : contrôle « aucun C » pour l'hôte et la cible UEFI dans `check.sh`) |
| GM-J1 | Fiche du magasin : **avis de confiance** (`TrustNotice` : dépôt, éditeur et depuis quand, rotation récente de clé, reproductibilité), autorisations et quotas demandés en phrases, avertissement de dépôt tiers | Géode (G.11, plan amendé en 0.4.2) | 6.6 | à faire |
| O-X11 | `MaskedText` et composants de `vault-ui` (même besoin que VT-J1) — voir §8.1 | Obsidienne (O.5) | avant 6.6 | à faire (non vérifié à la tête `6c52653`) |
| J-P1 | **Palette « piste B »** : schéma par défaut Galet, accent `#65D0DC`, schémas nommés d'après les pierres, thème clair sur le gris chaud du silex, thème sombre inchangé, icônes d'une seule teinte | l'utilisateur (2026-12-11 : « ok piste B ») | — | **fait** (Jaspe 0.40.0, rupture d'API ; accent `#65D0DC` lu dans `design/tokens.toml`) |
| J-R1 | **Rôle sous le nom de chaque pierre** (« Sous le nom de chaque pierre il faut le nom de ce que c'est : exemple Basalte Kernel / Galet Amorceur ... »), en chaînes localisables | l'utilisateur (2026-12-11) | — | **fait** dans Jaspe 0.41.0 (`design/logo/pierres.toml`, charte) et affiché dans le lanceur (0.42.0) |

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
| O-X12 | Identité d'application **stable et attestée** ; capacité `browser` déclarable au manifeste et visible à l'installation — voir §8.1 | Obsidienne (O.5) | G.2 (fiche) | à faire : `browser` absent de la conception de Géode à la tête `83547e0` |

## 6. Ce que l'on attend d'Ardoise (le système de fichiers)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| A5 | `rename` qui remplace atomiquement, création exclusive (`create_new`), dates en ns strictement croissantes | Pyrite (4.2, 5.4) | A.2 ; Silex 3.4 | **fait sur l'hôte** (jalon A.2 clos en Ardoise 0.4.0, tête `a4843d4` 0.4.1 : `FsWriter`, renommage remplaçant, création) ; intégration Silex 3.4 à faire |
| X4, X7 | Écriture de `system/` réservée à `geoded` ; **lot** atomique (`apply`, ≤ 64 opérations sur ≤ 4 dossiers) | Géode (G.9) | A.2 ; Silex 3.4 | **lots atomiques `apply` faits sur l'hôte** (Ardoise 0.3.3, A.2 clos en 0.4.0) ; intégration Silex 3.4 à faire |
| A1 | Images partagées en lecture seule (`map_readonly`) | Pyrite (5.2, 5.4) | A.4 ; Silex 3.3 | à faire |
| AR-v2 | **Format v2** : chiffrement authentifié par utilisateur réservé — bit de fonctionnalité, drapeau par objet, nonce d'objet de 16 octets, identité de domaine **utilisateur ‖ application** (I6), clés dérivées jamais écrites, **une étiquette de 16 octets par étendue** ; un lecteur v1 refuse un volume chiffré | Silex (comptes, 3.9) | réservation avant Silex 3.4 ; chiffrement à 3.9 | **fait** : format v2 committé (Ardoise 0.3.0), lecture et écriture sur l'hôte (A.2 clos en 0.4.0, tête `a4843d4` 0.4.1) |
| K6 | `barrier()` pour la révocation en trois temps | Silex (`permd`, 3.6) | A.3–A.4 ; Silex 3.3 | à faire |
| I18 | `volume_info`, `clear_domain`, `open_object` | Silex (`permd`, É6 `restore`) | Silex 3.3 | à faire |
| P3 | Lecture seule sur `NotDurable` (option `allow_volatile`) | Silex (étape 2, Q9) | A.2 ; Silex 3.4 | **périphérique non durable refusé** et lecture seule sur échec faits sur l'hôte (Ardoise 0.3.3, A.2 clos en 0.4.0) ; intégration Silex 3.4 à faire |
| — | Code du service `fs` et de `silex-proto-fs` (A.4 en lecture, A.5 en écriture) ; son intégration est dans les jalons 3.3 et 3.4 de Silex | Silex | A.4, A.5 | décidé (**confirmé** par le contrôleur le 2026-12-11) ; à faire |
| AR-3.9 | `ardoise-crypt` : étendue authentifiée de 72 octets (32 de l'étendue, **nonce aléatoire de 24 octets rangé dans le pointeur**, étiquette de 16), données associées, outil hôte `check --keys` | Silex (plan 3.9) | jalon d'Ardoise à fixer, après A.5 | à faire ; nonce **tranché** par le contrôleur le 2026-12-11 (plan 3.9 amendé en 0.11.2) ; réservé dans la conception d'Ardoise (5.13) |
| AR-Q391 | Réserver le **chiffrement des noms de fichiers** dans le format v2 | Silex (plan 3.9, Q-3.9-1) | avant Silex 3.4 | **fait** pour la réservation (Ardoise 0.3.0 committé : noms de 48 à 272 octets sous le bit `ENCRYPTION`, drapeau `ENCRYPTED` d'un dossier) ; la primitive d'Onyx reste à proposer (ONX-3) |
| NC-1 (Ardoise) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **fait** (`check.sh`, hôte et cible nue, à la tête `a4843d4`) |
| O-X6 | Domaine `org.silex.vault` par uid, chiffré ; `rename` remplaçant **atomique** ; `sync` qui garantit l'ordre « entrées avant `head` » — voir §8.1 | Obsidienne (O.4) | 3.4, 3.9 (Ardoise A.2 et suivants) | `rename` remplaçant et lots atomiques **faits sur l'hôte** (A.2 clos en 0.4.0) ; service `fs` (A.4–A.5) et chiffrement (3.9) à faire |

## 7. Ce que l'on attend de rustty

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| R1 | Licence MIT OR Apache-2.0 | Silex (console) | avant 3.5 | **fait** (0.1.0-alpha.199, `fe3fe12`) |
| R2, R3, R12 | Crate `rustty-vt-core` : `no_std` + `alloc`, sans dépendance tierce (automate DEC au lieu de `vte`), fuzzée, horloge injectée | Silex (console, `vt`) | avant 3.5 | à faire |
| R4, R5, R9, R10 | OSC 52 désactivé par défaut et borné ; titre nettoyé et borné ; collage encadré nettoyé ; rapports bornés à DA et DSR (tests de non-régression) | Silex | avant 3.5 | à faire (R10 déjà conforme) |
| R6 à R8, R11 | Liens, réseau, images, rechargement de configuration : version Silex au bureau | Silex | étape 6 | plus tard |

## 8. Ce que l'on attend d'Obsidienne (le coffre)

Obsidienne 0.2.12 (tête `3bc0d96`, étiquette v0.2.12) : conception, format v1, plans,
**O.1 clos** (0.2.0), basculé sur **Onyx 0.13.0** (0.2.11, derrière le seul module `obsidienne_format::crypto`) et **O.2 avancé** sur l'hôte (tâches 1 à 8 et 10 : stockage, automate `Locked`/`Open`, entrées, tickets de réauthentification, écriture atomique prouvée sur coupures, correspondance exacte, remise et consentement, verrouillage, inactivité et réglages) ; le format garde le nom « v1 » tant qu'aucune version ne le déclare stable ; Argon2id est **plafonné à 256 Mio, 4 passes, 4 voies**. Sa conception (`docs/design/conception.md` du dépôt Obsidienne) fait désormais foi pour le coffre ; le dossier de Silex qui l'a précédée reste la trace de la décision :
[`design/coffre-de-mots-de-passe.md`](design/coffre-de-mots-de-passe.md).
Obsidienne **renumérote les jalons** : O.1 format et cryptographie, O.2
moteur, O.3 imports et TOTP, O.4 `vaultd` en texte, O.5 bureau, O.6 agent
SSH, O.7 matériel (le dossier de Silex avait O.1 à O.6, sans le jalon
des imports) ; les renvois de Silex sont corrigés en 0.10.3.

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| O-P | Principes **décidés** : aucune application ne lit le coffre ; remplissage accordé dans la couche système ; secret remis **une fois**, lié à l'identité de l'application ou à l'origine ; clé issue de la session, **effacée au verrouillage** ; nouvelle saisie du mot de passe pour révéler, copier, exporter ; presse-papiers coupé par défaut | Silex (contrôleur, sur la demande du propriétaire, 2026-12-11) | dès O.1 | décidé |
| O-1 | Cœur sur l'hôte (`no_std` + `alloc`, sans `unsafe`, Miri, fuzzing) : `obsidienne-format`, `-crypto` (devenue `onyx-crypto`, D29), `-core` (automate) | Silex | O.1, O.2 | format et cryptographie **faits** (O.1 clos) ; moteur (O.2) **en cours, avancé** (0.2.12 : tâches 1 à 8 et 10 faites sur l'hôte) |
| O-2 | Imports hostiles dans `vault-parse` sans capacité (KDBX 4, Bitwarden, CSV ; aucun déclencheur importé), exports chiffrés, générateur (rejet uniforme), TOTP (RFC 6238) | Silex | O.2, O.3 | à faire |
| O-3 | Primitives listées dans `docs/dependencies.md` **avec leur état d'audit** (règle reformulée, voir CR-1) ; **une** bibliothèque Ed25519 pour tout Silex (agent SSH) | Silex (CE, É7 7.7) | O.1, O.6 | état d'audit **fait** dans la conception (D10, vérifié le 2026-12-11) ; liste et Ed25519 à faire |
| CR-1 | **Écart assumé, porté par Onyx pour tout le système** (reformulé en 0.11.0 : décision de l'utilisateur du 2026-12-11, « Les bibli crypto serviront pour tout le système ») — il vaut pour chaque client d'Onyx (Obsidienne, `accountd`, `fs` en 3.9, Géode, TLS, SSH), et aucun client ne dépend directement d'une crate de primitives : `argon2`, `hkdf`, `sha2`, `zeroize`, `subtle` n'ont **aucun audit publié** ; `chacha20poly1305` n'a été audité (NCC Group, 2020) que sur sa série 0.3, que la version employée ne reprend plus. Acceptées **en versions épinglées**, avec les **vecteurs officiels** et une **vérification croisée** contre les implantations de référence figée en vecteurs engendrés hors du dépôt (aucun C appelé) ; **audit d'Onyx exigé avant toute 1.0** d'un projet qui en dépend | Silex (contrôleur, 2026-12-11), sur le constat d'Obsidienne (D10, Q1) ; reformulé sur la décision de l'utilisateur (Onyx) | O.1 ; 3.8, 3.9 ; G.3 ; 7.5, 7.7 | décidé ; CE §4.7 reformulée ; répond à la question Q1 d'Obsidienne, **reportée** dans son dépôt (`docs/design/questions-ouvertes.md`, Q1 tranchée : (a), et audit avant toute 1.0) ; état d'audit en tête du README d'Onyx 0.1.0 |
| NC-1 (Obsidienne) | Porte « aucun code C » (§11) | l'utilisateur | dès maintenant | **fait** (0.1.3, D28 : `check.sh` refuse crates `-sys`, FFI, `cc`, `cmake`, `bindgen`, `pkg-config` pour l'hôte et `x86_64-unknown-none` ; relu à la tête `d9ad0ef`) |
| O-4 | Règle de versions d'Obsidienne (O.N → 0.(N+1).0, comme les dépôts frères) à confirmer à la création | Silex | création | **fait** (0.1.0, `docs/plans/00-decoupage-et-regles.md` : O.N livre 0.(N+1).0) |

### 8.1 Ce qu'Obsidienne attend des autres (O-X1 à O-X14)

Recopiées de la conception d'Obsidienne (§12, tête `4b4ab9e`, inchangées à `32a19d9` ; non relues une à une en 0.11.2 ni en 0.11.3), où elles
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

**Quartz** (`silex-forge/quartz`), le projet des pilotes en espace
utilisateur, est **créé et publié** (0.6.0, tête `529ff49`, étiquette
`v0.6.0`), avec **PS/2 dans son périmètre** (`quartz-ps2`). Ses jalons
Q.1 (`quartz-ps2`, `quartz-pci`, file `quartz-virtio`), Q.2 (`quartz-fb`
et `surface-de-sortie.md`) et Q.5 (transport virtio 1.x sur PCI) sont
faits sur l'hôte (logique pure) ; aucun processus pilote ne tourne encore
sur Basalte. Les exigences de l'étape 2 qui lui reviennent sont gardées
ici avec le jalon correspondant.

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| A6 | Débit de `virtio-blk` mesuré ; disque de données ≥ 32 Gio (`xtask disk`) | Pyrite | étape 2 (Quartz) ; 3.2 | à faire |
| J | Anneau `silex-ring` en mémoire partagée + `Notification` | Jaspe | **2.3** (avancé de 2.7 le 2026-12-11) (Quartz) | à faire |
| K-A1, K-A2, K-A4 | Seuils du placement des pilotes : mode « pilote seul », mesures publiées ; **anneaux et lots dès `silex-proto-block` 1.0** (`open_rings`) | Silex (pilotes hors du noyau : propriétaire ; anneaux : contrôleur) | 2.3, 2.4, 2.7 (Quartz) | décidé ; à faire |
| K-A3 | Aléatoire 4 Kio QD32 de bout en bout ≥ 70 % du pilote seul, ≤ 3 µs par E/S | idem | étape 3 (3.4) | décidé ; à faire |
| K-A5 | TCP sur `virtio-net` ≥ 1 Gb/s et ≤ 1 cœur ; `silex-proto-net` avec anneaux et lots dès 1.0 | idem | 7.1, 7.2 | décidé ; à faire |
| — | `silex-spawn` et `rt` minimal dès 2.3 ; 3.1 les complète | étape 2 (Quartz) | 2.3, 3.1 | décidé (Q5) ; à faire |
| D-MAT | Relais du disque : point d'appel ou étiquette « **décrire seulement** » (ligne d'inventaire, aucun bloc), pour que `materiel` rende `endpoint:disk`, qui permet de lire tout le disque | Silex (0.48.1, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Silex 0.54.0 visée (Quartz à confirmer) | demandé ; **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) : le droit complet est donné depuis la 0.48.1 ; reportée de la 0.51.0, consacrée au rendu, puis de la 0.52.0, à la vitesse |
| J-QZ | Journal des pilotes : ni nom de réseau, ni adresse matérielle entière (`quartz-wifid`, `quartz-netd`) | Silex (0.48.1) | Quartz 0.39.2, avant la publication de Silex 0.48.3 | **fait** (Quartz 0.39.2, adoptée par Silex 0.48.3) ; `quartz-wifid` à revoir sur une vraie carte |
| D-ALEA | Aléa de TLS : générateur gardé, plusieurs sources mêlées, graine sur le volume, refus sans ensemencement, à la place de `rdrand` seul | Onyx (0.18.0) | Silex, avant tout client HTTPS livré dans l'image | **dette ouverte** (2026-12-24) ; `rdrand` seul toléré pour la sonde d'essai |
| D-HOME | Un compte de fichiers par client partagé de `home` : aujourd'hui les quotas du bureau et du shell s'additionnent, un script peut empêcher Fichiers et Notes d'enregistrer | Silex (0.49.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Ardoise, puis Silex 0.54.0 visée | **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) (2026-12-25, reportée de la 0.50.0 : attend Ardoise) ; reportée de la 0.51.0, consacrée au rendu, puis de la 0.52.0, à la vitesse |
| J-CLE | Dialogue des clés : dire une issue incertaine (disque sans confirmation, ancien secret resté, réponse perdue) à la place des mots de réussite de « Nouvelle clé de secours » et de « Changer la phrase » | Silex (0.49.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Jaspe 0.76.1, Silex 0.50.0 | **fait** (2026-12-25) : `Outcome`, `KeysError::Lost` |
| J-MEM | Une fenêtre dont l'image ne tient plus en mémoire est refusée, ou garde sa taille, et le bureau continue ; aujourd'hui `DesktopError` arrête la session, donc la machine | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Jaspe 0.81.0, Silex 0.50.0 | **fait** (2026-12-26) : « Mémoire pleine », scénario `terminal-memoire` |
| J-CONF | La confirmation d'un changement de phrase s'ouvre toujours, ou reste dans le dialogue, quand toutes les places de fenêtre sont prises ; une échelle « 100 % » choisie est confirmée comme les autres | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Jaspe 0.81.1, Silex 0.50.0 | **fait** (2026-12-26) : l'issue appartient à la session jusqu'à « Terminer » |
| J-FIL | Attendre sans limite de 60 s la réponse d'une nouvelle clé de secours, et rester servi pendant ce temps : l'assemblage pourra alors sortir les appels de clés du fil du bureau | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Jaspe 0.81.2, Silex 0.50.0 | **fait** (2026-12-26) : `Keys::deadline`, `Keys::abandon`, fil des clés du bureau (`silex_pilotes::relay`) |
| J-BOUCLE | Demander aux fichiers, aux réglages, au réseau et au Terminal sans attendre la réponse sur le fil du bureau, comme pour les clés (`Keys::start`, `poll`) : aujourd'hui un service lent fige l'écran, verrouillage compris, jusqu'à l'échéance de chaque échange (5 s pour lire un fichier, 10 s pour le changer ou le valider, 10 s pour les réglages et le réseau, 5 s pour ouvrir un shell, 1 s par échange avec lui). Pendant une opération de clés, fichiers, réglages et réseau ne sont attendus que 50 ms, souvent sans réponse, et aucun shell n'est ouvert ; les échanges avec un shell déjà ouvert gardent leur seconde. L'issue « inconnue » d'un changement est faite (`FilesError::Unconfirmed`, Jaspe 0.82.0) ; un service mort avant la demande est reconnu par une question posée juste avant, mais ni une échéance passée ni une mort entre les deux ne disent si la demande a été livrée : un changement jamais livré peut encore être dit en doute. Une copie fige aussi l'écran jusqu'à sa fin, service sain compris. **Silex + L tapé pendant que l'écran est figé peut être perdu, pas seulement retardé** : la file du pilote d'entrée (`quartz-wire`, `Outbox::push`, 256 événements) est vidée quand elle est pleine, et des mouvements de souris du même pilote suffisent à la remplir ; le bureau apprend « perdu » et ne verrouille pas. À lever avec Quartz : fondre les déplacements qui se suivent | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Jaspe (traits `Files`, `Settings`, `Network`, `TermSession`) et Quartz (file des entrées), puis Silex 0.54.0 visée | **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) (2026-12-26) ; reportée de la 0.51.0, consacrée au rendu, puis de la 0.52.0, à la vitesse |
| J-BOITE | Borner l'attente de la boîte des clés (`bureau/src/cles.rs`, `Shared::with`) : tenue le temps de déplacer quelques mots, elle n'a pas de borne stricte, et un fil arrêté en la tenant ferait attendre l'autre sans fin | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Silex 0.54.0 visée | **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) (2026-12-26) ; reportée de la 0.51.0, consacrée au rendu, puis de la 0.52.0, à la vitesse |
| A-NOMS | (1) Donner à chaque brouillon un nom que nul autre ne porte, et ne jamais supprimer ce qui le porte déjà : `Client::stage` efface un dossier vide nommé `<nom>.~sfs`. Le pont le contrôle avant l'appel ; un dossier créé entre les deux est encore supprimé. (2) Accepter plus de 125 octets pour créer un fichier avec son contenu, et plus de 256 pour les deux chemins d'un renommage : une copie passe par « copie incomplète N », donc aucun fichier ne se copie dans un dossier de plus de 105 octets, ce que la 0.49.1 permettait sous un nom court. (3) Refuser le renommage d'un dossier dont un descendant dépasserait 255 octets : le pont parcourt avant d'envoyer (16 384 entrées au plus) et ne voit pas ce qui est créé ensuite. (4) Renommer ou supprimer un objet par son identité et non par son seul nom. Côté Jaspe : dire « chemin trop long » au lieu de « Nom refusé » quand la création d'une copie rend `BadName` | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Ardoise et Jaspe, puis Silex 0.54.0 visée | **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) (2026-12-26) ; reportée de la 0.51.0, consacrée au rendu, puis de la 0.52.0, à la vitesse |
| J-TAS | Mettre à zéro, quand ils tombent, les noms du plan d'une copie (4 096 au plus) et le contenu lu (4 Mio par fichier) : `ops.rs`, `plan` et `read_all` les rendent au tas tels quels, et ils peuvent rester dans la mémoire du bureau après un verrouillage | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Jaspe, puis Silex 0.54.0 visée | **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) (2026-12-26) ; reportée de la 0.51.0, consacrée au rendu, puis de la 0.52.0, à la vitesse |
| A-ANNULE | Un verrouillage en attente annule l'ouverture en cours, ou s'exécute avec elle : aujourd'hui, une phrase vérifiée au moment où l'on verrouille ouvre le volume, que le fil des clés referme aussitôt ; entre les deux, seuls `reseau` et `reglages` voient le volume, pour une demande déjà en file ; et si le disque refuse la validation qui précède la fermeture, Ardoise reste ouvert, le bureau fermé, et le verrou est redemandé à chaque relevé ; de même, un shell dont le noyau refuse la mort garde le bureau fermé et la phrase refusée, bandeau à l'écran, sans autre issue que redémarrer | Silex (0.50.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Ardoise, puis Silex 0.54.0 visée | **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) (2026-12-26) ; reportée de la 0.51.0, consacrée au rendu, puis de la 0.52.0, à la vitesse |
| N-LARGEUR | Relire la largeur du terminal à chaque touche, et non une fois par ligne : après un changement de taille, la ligne en cours se redessine mal | Silex (0.50.0, scénario `terminal-reglages`) | nacre | **ouverte** (2026-12-26) |
| D-BATTEMENT | Servir les échéances plus finement que le battement de 10 ms : un appel au moteur de rendu borné à 5 ms rend la main en 5 à 23 ms, et l'attente du moteur est estimée à 46 ms pour un verrouillage (appel au pilote non compté) ; les pauses d'Opale durent aussi un battement chacune, d'où une part de la lenteur des copies | Silex (0.51.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Basalte 0.39.0, Silex 0.52.0 | **fait pour le mécanisme** (2026-12-27) : échéances servies à leur heure par le noyau ; 2 000 appels sans réponse en 12 passages, 5,0 ms le plus souvent, 268 au pire, 13,1 hors appels de plus de 20 ms. Restent D-BANDE et D-APPEL-LENT |
| D-BANDE | Rendre la main au bureau à l'échéance même quand le moteur de rendu calcule : `opaled` est dans la bande du bureau, et Basalte ne préempte pas à bande égale avant le battement, d'où jusqu'à 13,1 ms mesurées pour 5 demandées. Le mettre dans la bande des applications tiendrait la borne, mais une commande occupée de Terminal freinerait alors l'image | Silex (0.52.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Silex, ou Basalte (une bande entre les deux) | **ouverte** (2026-12-27) ; compromis gardé |
| D-APPEL-LENT | Établir pourquoi un appel de 5 ms au moteur en dure jusqu'à 268 sans réponse, et 295 avec, en 3840 × 2160 sous QEMU avec relecture : 27 appels de plus de 20 ms en 8 passages, aucun en 2 sans relecture ni en 2 en 1360 × 768. 3 arrêts observés depuis l'hôte (QEMU calcule, l'invité ne tourne pas) ; les 24 autres appels lents ressemblent mais n'ont pas été observés ; cause non établie. Sur la candidate 0.53.0 (`e487c2a`), 2 passages, 9 appels de plus de 20 ms : 295 ms au pire sans réponse, 348 avec (relevés `v53-*-fluidite-opale-4k`). Aucune observation hors de QEMU | Silex (0.52.0, scénario `fluidite-opale-4k`, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Silex | **dette ouverte** (2026-12-27) |
| D-ESSAI-RETOUR | Une construction d'essai du noyau qui redémarre la machine d'elle-même : 240 s après la mise en route de la minuterie, au battement, sans attendre aucun service ni verrou ; de même après une panique, journal écrit ; port 0xCF9 d'abord, à chaud, pour garder le journal en mémoire ; une ligne à l'armement (« trial deadline 240 s »). Fonctionnalité de compilation, jamais dans une image livrée. Aujourd'hui `retourd` redémarre un système qui tourne ; un noyau figé, une panique, `init` mort ou un `retourd` sans tour demandent le bouton | Silex (0.54.0), Quartz (0.43.0) | Basalte | **tenue** par Basalte 0.42.0 (`trial-deadline`), prise par `xtask intel` en 0.55.1 ; jamais essayée sur une vraie carte |
| D-ESSAI-IOMMU | Dire ce que devient l'écran du micrologiciel quand la traduction de l'IOMMU s'active et qu'aucune plage réservée n'est déclarée pour la carte graphique : la carte lit son image en mémoire, et le noyau seul pourrait éteindre l'écran. L'image d'essai A, sans l'examen de la carte, se joue d'abord pour le voir | Silex (0.54.0), Quartz (0.43.0) | Basalte | **ouverte** (2026-12-27) ; à juger par l'image A |
| D-VOLEE-LECTURE | Savoir qu'aucune attache ne permet à la carte graphique d'écrire dans la mémoire volée, plage réservée déclarée ou non : le noyau ne la lui ouvre qu'en lecture. Tampons et contextes que la carte écrit viennent de l'arène ou de mémoires épinglées. Au premier essai sur vraie carte, chercher `iommu: blocked write by 00:02.0` au journal : une écriture d'elle-même (compression d'image activée par le micrologiciel, par exemple) serait désormais refusée, et l'image pourrait se figer (soupçonné, jamais observé) | Basalte (0.42.2) | Quartz | **ouverte** (2026-12-27) |
| D-ESSAI-CONSOLE | Une console qui ne peint pas, dans une construction d'essai ou par une option de démarrage : le journal reste en mémoire et va au fichier. Aujourd'hui le noyau peint chaque ligne à l'écran jusqu'à ce que le bureau prenne le tampon ; l'image d'essai fait partir l'examen après lui, dans la bande la moins prioritaire, ce qui ne garantit rien sur plusieurs cœurs | Silex (0.54.0), Quartz (0.43.0) | Basalte | **tenue** par Basalte 0.41.0 (`trial-quiet-screen`), prise par `xtask intel` en 0.55.1 |
| D-VERROU-ECRAN | Montrer l'écran de verrouillage sans attendre le moteur de rendu : (1) le pilote de la carte fait passer la présentation du bureau devant une commande accélérée non finie, qu'il attend aujourd'hui une dizaine de secondes (`HELD_NS`, pour un lot) avant de sortir et d'être relancé, le bureau attendant ce pilote neuf, sans borne garantie ; (2) l'appel du bureau au pilote (`bureau/src/carte.rs`) a une échéance ; (3) Réglages le dit à côté de l'interrupteur « Dessin par la carte graphique » | Silex (0.51.0, [revue de sécurité](audit/2026-12-19-assemblage.md)) | Quartz (1), Silex 0.54.0 visée (2), Jaspe (3) | **dette ouverte** (reportée de la 0.53.0, correction de sécurité ; notée le 2026-12-27) (2026-12-26 ; reportée de la 0.52.0, consacrée à la vitesse) : Quartz 0.42.0 n'y change rien ; dit dans les manuels ; le réglage reste éteint au départ |
| D-4K-IMAGE | Montrer en moins de 200 ms toute image du moteur en 3840 × 2160. Relevé d'une image manquée, en ms depuis l'envoi de la scène : 0 scène prise et dessin demandé, 20 dessin fini, 20 appel au pilote (`show_blob`), 341 sa réponse, 361 présentation du processeur, 389 faite, 1383 nouvel essai, 1419 dessin fini, 1439 image montrée. Les 321 ms sont dans l'appel au pilote | Silex (0.51.0, scénarios `opale-ferme-4k` et `opale-fenetres-4k`) | Quartz (`quartz-gpud`, première image d'une séance) | **dette ouverte** (2026-12-27) : trois images en retard en 14 passages de `opale-fenetres-4k`, aucune en 11 de `opale-ferme-4k` ; l'une datée, 305 ms dans `show_blob`, sans regard sur l'hôte. Un autre `show_blob`, de 163 ms, a été observé : QEMU calculait, l'invité ne tournait pas. Sur la candidate 0.53.0 (`e487c2a`), une en retard en un passage de `opale-fenetres-4k`, aucune en un de `opale-ferme-4k` ; dans `fluidite-opale-4k`, une présentation de 699 ms. Cause non établie (voir D-APPEL-LENT), à chercher avant toute demande au pilote |
| J-PLACE | Peindre vraiment en place : en 0.88.0, une fenêtre partagée passait par le tampon arrière, puis l'écran était recomposé à cet endroit, 45 à 58 ms par image en 3840 × 2160 | Silex (0.55.0, `fluidite-opale-nue-4k`) | Jaspe | **fait** (2026-12-28) : Jaspe 0.89.0, 13 ms |
| J-CRANS | Ne redessiner Terminal qu'une fois par image montrée : tant qu'une image est en route, chaque cran de molette le redessine, près de trois fois par image en 3840 × 2160, environ 7 ms chacune, sur 48 ms par image. C'est ce qui reste de plus cher | Silex (0.55.0, `fluidite-opale-nue-4k`, relevé daté sous émulation) | Jaspe | **dette ouverte** (2026-12-28) |
| J-ATTENTE | Ne plus attendre pour rien : avec une fenêtre partagée, une lecture d'issue (`OP_RESULT`) par image attend sans réponse son échéance de 5 ms, le moteur dessinant pendant ce temps (`fluidite-opale-nue-4k`, relevé daté sous émulation) ; 3 à 4 ms en 1360 × 768 | Silex (0.55.0) | Jaspe (demander l'issue plus tard), Opale (répondre « en cours ») | **dette ouverte** (2026-12-28) |
| S-SECRET | Prouver de bout en bout qu'aucune mémoire n'est prêtée devant chaque fenêtre protégée : déverrouillage, champ Wi-Fi, aperçus, coffre ; et que le retrait précède la première image de la fenêtre, qui n'est pas datée au journal. Joué aujourd'hui : nouvelle clé de secours | Silex (0.55.0, `opale-secret`) | Silex (scénarios), Jaspe (dater cette image) | **dette ouverte** (2026-12-28) ; la règle est tenue par `Desktop::may_share` |
| S-REPRISE | Reprendre la mémoire prêtée au milieu d'une écriture, et non juste avant ; et prouver que les images suivantes de la carte viennent d'une copie. Joué aujourd'hui avec une mémoire du bureau | Silex (0.55.0, `opale-reprise`) | Silex | **dette ouverte** (2026-12-28) |
| D-MORT-CARTE | Un pilote d'essai qui meurt en cours d'usage : le noir étant toujours présenté à la prise de l'écran, sa deuxième présentation, où il meurt, est la première image du bureau et non plus une image suivante. Le faire mourir à la troisième | Silex (0.51.0, scénario `carte-mort`) | Quartz (`quartz-gpud`, construction `essai-mort`) | **dette ouverte** (2026-12-26) : la mort à la première image est éprouvée, celle d'une carte déjà en service ne l'est plus |
| J-FOCUS | Garder le focus clavier de Réglages quand sa page est refaite à l'ouverture du volume : aujourd'hui les flèches n'y font plus rien avant Ctrl+F ou un clic | Silex (0.50.0, scénario `verrouiller`) | Jaspe | **ouverte** (2026-12-26) |
| D-VER | Menu du chargeur « Silex X.Y.Z » : l'assemblage écrit `\silex\version` sur l'ESP et la clé, avec les garanties de `kernel.elf`, et Galet le lit | Galet (0.11.2) | Silex et Galet (demande un nouveau dégel) | **dette ouverte** (2026-12-25) ; le menu dit « Silex (noyau X) » |
| D-RSC | `install_keys` accepte le compteur de réception de la clé de groupe (`group_rsc`) et refuse les trames antérieures | Tourmaline (0.10.0), Silex | Quartz 0.40.0, puis Silex | **dette ouverte** (2026-12-24) ; compteur non transmis |
| D-RSN | Le balayage rapporte l'élément RSN de la balise, entier | Tourmaline (0.10.0), Silex | Quartz, puis Silex (`Bss::rsne`) | **dette ouverte** (2026-12-24) ; `None` aujourd'hui, dit au journal |
| D-POL | Politique réseau par application (`tourmaline-policy`, `tourmaline-sockets`) branchée dans `reseau` | Tourmaline (0.12.0, 0.13.0) | Silex, avant qu'une application reçoive le réseau | **dette ouverte** (2026-12-24) |
| J-DECL | Refus « déclassement » distinct dans `jaspe_reseau::Error` et sur le fil, avec sa phrase ; état « sécurité annoncée non vérifiable » | Silex (0.48.3), Tourmaline (0.10.0) | Jaspe | demandé ; bandeau du bureau en attendant (`reseau` lui dit pourquoi il refuse) |
| S-LIEN | Scénarios : deux dossiers `prive` échangés disque éteint sont refusés ; une poignée dérivée d'avant la relance d'`ardoised` n'ouvre rien | Ardoise (0.21.8) | Silex | à faire ; prouvés sur l'hôte par Ardoise |
| J-LIEN | Bandeau « ce volume n'a pas ses dossiers privés liés » dans « Réglages › Sécurité » | Silex (0.48.3), Ardoise | Jaspe, avec l'état donné par le service des clés | demandé ; dit au journal seulement |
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
serviront pour tout le système » (CE §4.7, §8). État relu en 0.11.3 : **0.13.0**
(`silex-forge/onyx`, tête `aaf71fd`, étiquette v0.13.0, relectures adverses
1 et 2 corrigées, rupture HKDF en 0.11.0, **aucun audit publié** des
primitives employées) : `onyx-crypto` fournit Argon2id borné par construction
(plafond 256 Mio, 4 passes, 4 voies), XChaCha20-Poly1305 à nonce consommé par
`seal`, HKDF-SHA-512 à `Domain` vérifié à la compilation et sel encadré,
SHA-256 (dont en flux), Ed25519 strict, comparaison à temps constant,
`Key32` et `SecretBytes` effacés, effacement de pile `secret::scrubbed` sur
48 Kio, générateur interne `rng::Generator` réensemencé depuis la source ;
`no_std` + `alloc`, sans `unsafe`, sans C (porte durcie en 0.13.0) ; état
d'audit en tête du README. Sa **feuille de route, client par client**
(`docs/design/feuille-de-route.md` d'Onyx) fait foi pour l'ordre ; les
besoins ci-dessous sont ceux que Silex et les frères ont écrits.

| N° | Besoin d'un client | Client | Jalon du client | État réel dans Onyx (tête `aaf71fd`, 0.13.0) |
|---|---|---|---|---|
| ONX-0 | Dépôt publié, version, README, `docs/dependencies.md` avec l'état d'audit de chaque crate (CR-1), porte « aucun code C » (NC-1) | tous | avant le premier client hors d'Obsidienne | **fait** (0.1.0 ; porte « aucun C » étendue en 0.13.0 ; état d'audit en tête du README) |
| ONX-1 | Argon2id, HKDF-SHA-512, XChaCha20-Poly1305, effacement, aléa qui refuse | Obsidienne (O.1) | O.1 | **fait** ; Obsidienne 0.2.11+ dépend d'Onyx 0.13.0 (`aaf71fd`) |
| ONX-2 | Hachage de mot de passe stockable, dérivation de longueur choisie, enveloppe de clé ; HKDF des clés de service (`silex.service.v1`) ; `RandomSource` branchée sur `rt::random` (qui refuse sans entropie, plan 3.1) | Silex (`accountd`, 3.8), `vaultd` (O.4) | 3.8 | à faire (non livré à la tête 0.13.0) |
| ONX-3 | Chiffrement par étendue détaché, sur place, étiquette de 16 octets à part ; chiffrement déterministe des **noms** (AR-Q391) | Ardoise (`ardoise-crypt`), Silex (`fs`, 3.9) | 3.9 | étendues : **nonce aléatoire de 24 octets rangé dans le pointeur, décidé** (ferme l'incohérence 21), pas encore livré à la tête 0.13.0 ; noms : construction à choisir |
| ONX-4 | Signatures **Ed25519** strictes (vérification et signature), interface hybride prête pour SLH-DSA (GÉ-D16) ; SHA-256 en flux | Géode (`geode-trust`, G.3), Galet et `geode-sysupdate` (vérification) | G.3 (fait chez Géode sans Onyx), G.8, G.14 | **fait côté Onyx** (0.2.0, stricteté prouvée en 0.10.0) ; à la tête `83547e0`, `geode-trust` dépend toujours directement d'`ed25519-dalek` (`Cargo.lock` sans Onyx) : **la bascule sur Onyx reste à faire** |
| ONX-5 | **Une** Ed25519 pour tout le système : agent SSH de `vaultd`, client et serveur SSH (`ssh-ed25519`, format de clé OpenSSH) | Obsidienne (O.6), Silex (7.7, 7.8) | O.6, 7.7 | prévu « plus tard » ; à faire |
| ONX-6 | Fournisseur de primitives de la pile TLS 1.3 (X25519, AES-GCM, ChaCha20-Poly1305 à 12 octets, HKDF-SHA-256 et SHA-384, vérification P-256 ; RSA à trancher par le dossier) | Silex (7.5), Géode (`geode-fetch`, GM-2) | 7.5 | prévu « plus tard » ; périmètre fixé par le dossier de décision TLS (É7 §13 bis) |

## 11. Ce que l'on attend de tous les dépôts

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| NC-1 | **Aucune dépendance C** : la porte de qualité de chaque dépôt refuse toute crate `-sys`, liaison FFI ou outil de construction de C (`cc`, `cmake`, `bindgen`, `pkg-config`) dans `cargo tree` (hôte et cible, développement et construction compris) | l'utilisateur, 2026-12-11 (« Galet à 320ko et bibli rust... pas de C ! ») | dès maintenant | **fait** (relu à la tête committée de chacun, dans `check.sh`, `xtask` ou la CI) chez **Basalte** (`noc`), **Galet** (`no-c`), **Jaspe** (0.41.1, hôte et UEFI), **Quartz** (dès 0.1.0), **Géode** (durci en 0.5.5), **Ardoise**, **Obsidienne** (durci en 0.2.6) et **Onyx** (étendu en 0.13.0) ; **à faire** chez **Pyrite** (aucun code) et **rustty** ; Silex : rien à contrôler (aucun code), à ajouter à `xtask` d'assemblage (O2) |
| LG-1 | **Un SVG source par pierre**, rendus dérivés mécaniquement (atlas, icônes, manuel, sites) | l'utilisateur, 2026-12-11 | à l'arrivée des dessins | **fait pour les dessins, Galet et le manuel de Silex** : troisième version des onze logos validée par l'utilisateur, versée dans Jaspe (`design/logo/`), rendue dans Galet et copiée à l'octet dans le manuel HTML de Silex (`docs/manual/silex.svg`, 0.11.3) ; sites et README : à dériver |

## Incohérences encore ouvertes

Relues une à une le 2026-12-13 (0.11.3) à la tête committée de chaque
dépôt ; les numéros de 0.9.1 sont gardés. Les incohérences déjà fermées sont
rappelées en une ligne.

1. **Galet en retard sur Basalte** — **fermée en 0.11.1**, relue en
   0.11.3 : Galet 0.4.0 (`6024985`) suit le contrat de démarrage v11 de
   Basalte (`d8e5432`, 0.6.15). Reste, sans contrat en jeu : Basalte
   (`bdbaf10`) épingle toujours Galet à `16c979a` (0.1.3), derrière Galet
   0.4.0 (`galet.rev` n'a suivi ni le menu graphique, ni le logo, ni le
   journal préservé).
2. **N14 contre E2** — *ouverte* : affinité **par processus** (N14) et
   **par fil** (E2), toutes deux au jalon 1.8 ; à trancher dans le plan
   1.8 (tâches 1 et 2 faites en 0.7.2, ordonnancement multi-cœur à venir).
3. **X1** — *ouverte* : le cas exact de X1 (mémoire remplie par un
   processus, scellée, transférée, projetée en exécution par un autre)
   n'a pas été revérifié dans les 73 scénarios de Basalte (`bdbaf10`).
4. **Versions citées par les frères** — *ouverte, mais allégée* : seuls
   les **numéros de jalon** font foi (CE §5, table de correspondance) ;
   Pyrite (tête `8c4ff43` inchangée) cite encore l'ancien ordre de
   l'étape 3 (A4, A11, A12) et écrit « silexfs » (A5) ; Géode a
   **renuméroté ses jalons** en 0.4.2 (anciens G.7 à G.10 devenus G.9,
   G.10, G.11, G.13) : les renvois de Silex sont corrigés depuis 0.11.1 ;
   les dossiers d'étude (écarts et questions de l'étape 3, dossier C)
   gardent l'ancienne numérotation, que le dossier C traduit (§6).
5. **Création des domaines d'`appdata`** — **fermée en 0.11.1**.
6. **Ardoise et les réservations** — **fermée en 0.11.2**.
7. **Service `fs`** — **fermée** (0.10.2).
8. **Macros procédurales** (V11) — *ouverte* : l'exigence A-V11 n'est
   toujours pas dans les exigences de Pyrite (tête `8c4ff43`).
9. **Numérotation de Silex** — **fermée** (0.10.2).
10. **Jaspe et le découpage** — **fermée en 0.11.1** ; relue en 0.11.3 : le
    README de Jaspe (tête `6c52653`) nomme toujours « huit projets » et ne
    nomme ni Onyx ni Quartz (à reprendre à sa prochaine version).
11. **Noms de fichiers chiffrés** — **fermée en 0.11.2 pour la
    réservation** : Ardoise la réserve dans son v2 committé (Q-3.9-1,
    AR-Q391). Reste hors incohérence : la primitive d'Onyx n'est que « à
    proposer » dans sa feuille de route (ONX-3).
12. **Mise à jour du système chez Géode** — **fermée en 0.11.1**.
13. **Ramasse-miettes de Géode** — **fermée en 0.11.1** dans la
    conception ; le code vient à G.6.
14. **Galet qui écrit** — *ouverte* (pour GA-B2) : Galet 0.4.0 écrit
    désormais `\silex\dmesg.log` (et `dmesg.old`) sur la partition ESP
    pour le journal préservé du noyau, mais le bloc de contrôle des essais
    (`\silex\ctl`, GA-B2) n'est pas encore écrit.
15. **TLS** — **fermée en 0.11.1**.
16. **Crates cryptographiques « auditées »** — **fermée en 0.10.3** ;
    l'écart CR-1 est porté par Onyx (0.13.0 : toujours aucun audit publié
    des primitives employées, audit exigé avant toute 1.0).
17. **Entropie absente** — **fermée en 0.10.4** (plan 3.1).
18. **Jalons du coffre** — **fermée en 0.10.3**.
19. **`vault:fill` absent du plan 3.6** — **fermée en 0.10.4**.
20. **Lanceur : liste ou grille** — **fermée en 0.11.3** : Jaspe 0.42.0
    (`834a005`) a réécrit la charte § 6.3 et livré le lanceur plein écran
    en grille, suivi du sélecteur Alt-Tab (0.43.0) et du bouton-logo +
    `GlobalKeys` (0.44.0).
21. **Nonce des étendues chiffrées** — **fermée en 0.11.2**.
22. **Une seule Ed25519** — *ouverte* : Géode 0.5.6 (`83547e0`) emploie
    toujours `ed25519-dalek` directement dans `geode-trust` (`Cargo.lock`
    sans Onyx) ; Onyx fournit Ed25519 strict (prouvé en 0.10.0) ; la
    bascule sur Onyx reste à faire.
23. **Logo du manuel** — **fermée en 0.11.3** : le manuel HTML de Silex
    porte désormais le logo officiel validé (`docs/manual/silex.svg`, copié
    à l'octet de Jaspe `design/logo/silex.svg`, référencé en en-tête et en
    icône d'onglet). Restent, hors manuel : sites et README.
24. **Géode : deux constats de relecture non committés** — **fermée en
    0.11.3** : Géode 0.5.3 (`5520da4`) corrige I-2, 0.5.4 (`cc7669a`)
    corrige I-3, et 0.5.6 (`83547e0`) corrige M-3, M-4 et M-7.
25. **Le contrôle « aucun C » manque encore** — *ouverte, allégée* :
    **fait** chez Jaspe (0.41.1, `516b480`) et chez Quartz (dès 0.1.0,
    `472b62f`) ; reste absent des portes de **Pyrite** (aucun code) et de
    **rustty**.
26. **Plans de l'étape 2 contre jalons de Quartz** — *nouvelle* : Quartz
    (`silex-forge/quartz`, 0.6.0) découpe ses jalons en **Q.1 à Q.8** et
    inclut **PS/2** (`quartz-ps2`, décision du contrôleur notée en 0.4.0)
    et le tampon d'écran (`quartz-fb`, Q.2), alors que les plans proposés
    de l'étape 2 dans Silex (`docs/plans/etape-2/`) sont numérotés 2.1 à
    2.7 et ne renvoient pas encore à Quartz ni à PS/2 ; à aligner lors de
    la révision de l'étape 2.
