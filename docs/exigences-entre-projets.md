# Exigences entre projets

Date : 2026-12-11 (remis à plat en 0.9.1) · Ce document rassemble ce que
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
| **A** | Exigences amont de Pyrite, `docs/exigences-amont.md` | Pyrite |
| **X** | Interfaces attendues des autres projets, `docs/design/conception.md` §7 | Géode |
| **J** | Ce qu'attend Jaspe, `docs/architecture.md` §7 et §11 | Jaspe |
| **J-G** | Ce que Galet attend de Jaspe, [`design/galet-sur-jaspe.md`](design/galet-sur-jaspe.md) §8 | Silex |
| **AR** | Frontière et décisions d'Ardoise, `docs/design/conception.md` §1, §4, §8 | Ardoise |

## État des dépôts, vérifié le 2026-12-11

| Dépôt | Tête committée | Version | Ce qui est fait |
|---|---|---|---|
| Basalte | `132f475` | 0.5.24 | jalons 1.1 à 1.5 clos ; 1.6 en cours (tâches 1 à 4 faites et relues ; notifications et interruptions liées en cours dans l'arbre de travail, non committées) |
| Galet | `e627090` | 0.1.2 | menu texte, chaînage, chargement de Basalte ; épingle Basalte à la révision de 0.5.16 |
| Jaspe | `ca835e2` | 0.31.0 | crates pures sur l'hôte ; menus (0.30.0) ; effets réservés et charte sans « définitivement » (0.31.0) |
| Pyrite | `8c4ff43` | 0.1.1 | conception et plans, aucun code |
| Géode | `0480a11` | 0.4.0 | G.1 (format, Merkle) et G.2 (fiche et paquet) |
| Ardoise | `1cea8de` | 0.2.1 | A.1 (format v1, lecture vérifiée, outil, fuzzing) |
| rustty | `fe3fe12` | 0.1.0-alpha.199 | terminal alpha sur l'hôte ; MIT OR Apache-2.0 |
| Silex | ce dépôt | 0.9.1 | documents seulement ; étapes 2 à 7 pas commencées |
| Quartz | — | — | n'existe pas : créé à l'ouverture de l'étape 2 (décidé le 2026-12-11) |

## 1. Ce que l'on attend de Basalte (le noyau)

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| N1, N2, N7, N9, N12 | Modes de cache `UC`/`WC`, arène DMA et `memory_physical`, `handle_info`, projections qui survivent à la `Memory`, étiquettes de 64 bits | étapes 2, 3 ; Jaspe (J) ; Géode (X1) | 1.4 | fait |
| N3 | Message MSI d'un `Interrupt` ; interruption dirigée vers un cœur | étape 2 | 1.4 ; dirigée : 1.8 | MSI fait ; dirigée à faire |
| N5, N8, N11, N13, N16, N17, N18 | Heure réelle, `process_grant` et mort des descendants, comptes, budget par groupe, priorités, TLS, `futex` | étapes 2, 3, 4 ; Géode (X2) | 1.5 | fait (jalon clos) |
| N4, N6, N19 | Échéances absolues, `PeerClosed`, plusieurs receveurs | étapes 2, 3 | 1.6 | fait (tâches 1 à 4, relues) |
| — | Notifications et interruptions liées à une `Endpoint` | étapes 2, 3 | 1.6 | en cours (non committé) |
| N15 | Révocation par étiquette (`endpoint_revoke`) | étape 3 (`permd`) | 1.6 | à faire (`NotSupported` à la tête) |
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
| O1 | Explorateur d'entrelacements en crate (`basalte-interleave`), utilisable hors du noyau | étapes 2, 3 | 1.8 | à faire (seul un test interne existe) |
| A2 | Projections contiguës de plusieurs Gio fusionnées | Pyrite | 1.8 | à faire (bloquant pour Pyrite) |
| A12 | Nombre de fils et de processus d'une construction : mesure | Pyrite | 1.8 (mesure) ; 3.6 (quotas) | à faire |
| V2 | `init` abandonne ce qu'il a donné (tampon GOP, tables ACPI, image de démarrage) ; série réduite en construction livrée (V19) | Silex (P1) | 1.7, 1.8 | à faire (décidé) |
| X1 | `Memory` remplie, **scellée**, transférée puis projetée en exécution par un autre processus | Géode (G.7) | 1.5 | partiel : le sceau existe, aucun scénario ne prouve le cas exact (voir incohérences) |
| X2 | Quotas, budget, affinité fixés par le lanceur ; `clock_now(Utc)` ; aléa pour `geode-fetch` | Géode (G.7) | 1.4 à 1.8 | quotas, budget, horloge faits ; affinité à faire (1.8) |
| J | Étiquette posée par la session (N12), `handle_info` avant projection (N7), pas de faute si un client détruit sa `Memory` (N9) | Jaspe (compositeur) | 1.4 | fait |

## 2. Ce que l'on attend de Galet (le chargeur)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| — | Suivre le protocole de démarrage de Basalte (`basalte-boot-info`, `-paging`, `-elf`, `-arch`, `-tsc`, révision épinglée) ; Basalte épingle Galet en retour (`galet.rev`) | Basalte | à chaque changement du protocole | suivi, mais en retard : Galet épingle la révision de Basalte 0.5.16, Basalte est à 0.5.24 |
| E4 | Tampon GOP et géométrie dans `BootInfo` | étape 2 | 1.7 | fait (déjà dans `BootInfo`) |
| G-0.2 | Menu sur Jaspe (apparence et tracé), **plafond de 256 Kio** vérifié à la construction, aucune entrée de plus que le menu texte, repli en texte ; variante la plus complète qui tient dans le plafond | Silex (exigence « Il faut que galet utilise l'ui de jaspe ») | Galet 0.2 | décidé (G1) ; à faire ; attend J-G1 à J-G8 et la mesure de Jaspe |
| — | Vérifier la signature de `kernel.elf` et `boot.img` avant toute analyse ; étendre PCR 4 ; préalable à tout scellement TPM (I11) | Silex (comptes, P1) ; Géode (X14) | « démarrage vérifié » (après l'étape 7, plus tôt sous `swtpm`) | à faire |
| X14 | Un démarrage vérifié futur mesure `geoded` et `geode-store` | Géode | — | plus tard |

## 3. Ce que l'on attend de Jaspe

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| X9 | Widgets `List` virtualisée, `TextInput`, images en pixels bruts, défilement ; atlas IconPark | Géode (G.9) | 6.1 à 6.3 | liste virtualisée, champ, atlas faits ; défilement présent dans `jaspe-ui` ; widget d'image à confirmer |
| J-G1 | `jaspe-geom`, `jaspe-raster` et les crates ci-dessous construites pour `x86_64-unknown-uefi`, vérifiées par l'intégration continue | Galet | Galet 0.2 | à faire |
| J-G2 | `jaspe-display` : liste d'affichage et « liste → `Canvas` » hors de `jaspe-ui` et de `jaspe-text` | Galet | Galet 0.2 | à faire (la liste d'affichage est dans `jaspe-ui`) |
| J-G3 | `jaspe-atlas` (lecteur `no_std` fuzzé) et `jaspe-atlas-build` (outil de l'hôte, sortie reproductible) | Galet | Galet 0.2 | à faire |
| J-G4 | Palette et jetons de métrique exportés en constantes Rust générées | Galet | Galet 0.2 | à faire |
| J-G5 | `Canvas` sur un tampon fourni par l'appelant, rognage au tampon | Galet | Galet 0.2 | à faire |
| J-G6 | Changement d'API de ces crates noté « touche Galet » dans le CHANGELOG | Galet | dès J-G1 | à faire |
| J-G7 | Taille du sous-ensemble « démarrage » rapportée par l'intégration continue (cible ≤ 48 Kio de code) ; c'est **la mesure** qui choisit la variante de G1 | Galet ; décision G1 | Galet 0.2 | à faire (mesure en cours, pas encore committée) |
| J-G8 | Aucun `unsafe`, aucun flottant sur ce chemin | Galet | Galet 0.2 | à vérifier pour la cible UEFI |
| J-V1 | Charte : « définitivement » retiré, effets rangés pour une version future, repli opaque ; architecture §3.3 alignée | Silex (exigence 2, V1) | révision de la charte | **fait** dans Jaspe 0.31.0 (`ca835e2`, `docs/design/effets.md`) |
| — | `silex-comp-core` : session par utilisateur, verrouillage, bascule, réservations d'effets (`opacity`, `transform`, rayon d'extension des dégâts) | Silex (6.2, 6.5) | 6.2, 6.5 | à faire |
| — | Jetons de thème et charte, qui font foi pour tout ce qui est dessiné | étape 6 | — | fait (`design/`) |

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
| X14 | Démarrage vérifié préalable au scellement TPM (I11) | Silex | — | à faire (Géode le renvoie à « plus tard ») |
| — | Le shell (3.7) et la session (6.4) obtiennent les binaires installés par `geode-store` (X5) | — | 3.7, 6.4 | dépend de G.7 (à faire) |
| GÉ-D14 | **Défaut du ramasse-miettes** : D14 ne marque que `current` et `previous` ; les cristaux d'une instance **en cours d'exécution** doivent faire partie des racines (sinon une mise à jour suivie d'un ramassage retire le texte d'une application ouverte) | Silex (contrôleur, 2026-12-11 ; [dossier C](design/geode-mise-a-jour-et-magasin.md) M5) | G.6 | à faire |

## 6. Ce que l'on attend d'Ardoise (le système de fichiers)

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| A5 | `rename` qui remplace atomiquement, création exclusive (`create_new`), dates en ns strictement croissantes | Pyrite (4.2, 5.4) | A.2 ; Silex 3.4 | décidé (conception d'Ardoise §8, Q4) ; à faire |
| X4, X7 | Écriture de `system/` réservée à `geoded` ; **lot** atomique (`apply`, ≤ 64 opérations sur ≤ 4 dossiers) | Géode (G.7) | A.2 ; Silex 3.4 | décidé (`apply`) ; à faire |
| A1 | Images partagées en lecture seule (`map_readonly`) | Pyrite (5.2, 5.4) | A.4 ; Silex 3.3 | à faire |
| AR-v2 | **Format v2** : chiffrement authentifié par utilisateur réservé — bit de fonctionnalité, drapeau par objet, nonce d'objet de 16 octets, identité de domaine **utilisateur ‖ application** (I6), clés dérivées jamais écrites, **une étiquette de 16 octets par étendue** ; un lecteur v1 refuse un volume chiffré | Silex (comptes, 3.9) | réservation avant Silex 3.4 ; chiffrement à 3.9 | décidé le 2026-12-11 ; pas encore écrit dans la conception d'Ardoise (qui réserve seulement la clé `u32` par domaine) |
| K6 | `barrier()` pour la révocation en trois temps | Silex (`permd`, 3.6) | A.3–A.4 ; Silex 3.3 | à faire |
| I18 | `volume_info`, `clear_domain`, `open_object` | Silex (`permd`, É6 `restore`) | Silex 3.3 | à faire |
| P3 | Lecture seule sur `NotDurable` (option `allow_volatile`) | Silex (étape 2, Q9) | A.2 ; Silex 3.4 | décidé (Ardoise §8, Q10) ; à faire |
| — | Code du service `fs` et de `silex-proto-fs` (A.4 en lecture, A.5 en écriture) ; son intégration est dans les jalons 3.3 et 3.4 de Silex | Silex | A.4, A.5 | à faire ; lecture tranchée au versement de l'étape 3 (voir incohérences) |

## 7. Ce que l'on attend de rustty

| N° | Exigence | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| R1 | Licence MIT OR Apache-2.0 | Silex (console) | avant 3.5 | **fait** (0.1.0-alpha.199, `fe3fe12`) |
| R2, R3, R12 | Crate `rustty-vt-core` : `no_std` + `alloc`, sans dépendance tierce (automate DEC au lieu de `vte`), fuzzée, horloge injectée | Silex (console, `vt`) | avant 3.5 | à faire |
| R4, R5, R9, R10 | OSC 52 désactivé par défaut et borné ; titre nettoyé et borné ; collage encadré nettoyé ; rapports bornés à DA et DSR (tests de non-régression) | Silex | avant 3.5 | à faire (R10 déjà conforme) |
| R6 à R8, R11 | Liens, réseau, images, rechargement de configuration : version Silex au bureau | Silex | étape 6 | plus tard |

## 8. Ce que l'on attend de Silex (étapes 2, 3, 6, 7) — et de Quartz

Quartz, le projet des pilotes, n'existe pas encore : les exigences
qui lui reviendront sont écrites ici avec le jalon de l'étape 2.

| N° | Exigence (résumé) | Demandée par | Jalon | État réel |
|---|---|---|---|---|
| A6 | Débit de `virtio-blk` mesuré ; disque de données ≥ 32 Gio (`xtask disk`) | Pyrite | étape 2 (Quartz) ; 3.2 | à faire |
| J | Anneau `silex-ring` en mémoire partagée + `Notification` | Jaspe | 2.7 (Quartz) | à faire |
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
| U | `accountd`, `sessiond`, connexion en console, séquence d'attention, Argon2id ; chiffrement par utilisateur (avec Ardoise) | exigence 4 du propriétaire | 3.8, 3.9 | décidé ; prévu, pas de plan |
| X5 | `session` obtient le binaire d'une application par `geode-store` | Géode | 6.4 | à faire |
| U | Connexion graphique, verrouillage, bascule, approbations d'administration | exigence 4 | 6.5 | décidé ; prévu |
| X10, X11 | Invite d'installation et de mise à jour ; page Applications des Réglages | Géode | **6.6** (6.5 avant le 2026-12-11) | à faire |
| J | Compositeur, `session`, `desktop`, `picker`, protocoles `silex-proto-window`, `-notify`, `-netpolicy`, `-perm` ; réservations d'effets (`alpha_mode`, `set_material`) dès 6.2 | Jaspe | étape 6 | à faire |
| X12 | `connect tcp 443 hosts(<dépôt>)`, débit, client HTTP/1.1 minimal | Géode | 7.3 à 7.5 | à faire |
| V18 | `sshd` ne crée pas lui-même la session (`accountd`, puis `sessiond`) | P1 | 7.8 | à faire |

## Incohérences encore ouvertes

1. **Galet en retard sur Basalte** : Galet 0.1.2 épingle la révision de
   Basalte 0.5.16, Basalte est à 0.5.24 ; vérifié le 2026-12-11 : aucun
   des huit commits de Basalte depuis la révision épinglée (`f99f31e`) ne
   touche les crates du protocole (`lib/boot-info`, `lib/paging`,
   `lib/elf`, `lib/arch`, `lib/tsc`) — l'écart est de version, pas de
   contrat, mais aucun test croisé ne le garantit.
2. **N14 contre E2** : affinité **par processus** (N14) et **par fil**
   (E2), toutes deux au jalon 1.8 ; à trancher dans le plan 1.8.
3. **X1** : Basalte projette, scellé, le texte d'`init` dans des enfants ;
   le cas exact de X1 (mémoire remplie par un processus, scellée,
   transférée, projetée en exécution par un autre) n'a aucun scénario.
4. **Versions citées par les frères** : Géode (X3 à X13) et Pyrite (A4,
   A11, A12) citent encore des versions du dépôt unique
   (« 3.4 (0.18.0) »…) et l'ancien ordre de l'étape 3 (shell 3.6,
   `permd` 3.7) ; depuis le 2026-12-11, `permd` est 3.6 et l'interpréteur
   3.7, et les jalons font foi. Pyrite écrit encore « silexfs » (A5).
5. **Création des domaines d'`appdata`** : Géode (§5.1, §5.2, X4) les fait
   créer par `geoded` à l'installation ; décidé le 2026-12-11 : par
   `permd`, à la première exécution, par utilisateur.
6. **Ardoise** : sa conception ne réserve que la clé `u32` par domaine ;
   la forme de l'identité (utilisateur ‖ application) et la réservation
   du format v2 (AR-v2) restent à écrire avant le jalon 3.4 de Silex.
7. **Service `fs`** : le README d'Ardoise livre « le service `fs` »
   (A.4, A.5) ; l'étape 3 garde « l'intégration : service `fs` ». Lecture
   tranchée au versement de l'étape 3 (code dans Ardoise, intégration
   dans Silex), à confirmer par le propriétaire.
8. **Macros procédurales** (V11) : la conception d'ensemble (4.5) et
   Pyrite gardent `rt::dl` dans le processus du compilateur ; l'exigence
   A-V11 n'est pas encore dans les exigences de Pyrite.
9. **Numérotation de Silex** : la règle « jalon 3.N → 0.(15+N).0 »
   suppose que la version de Silex atteigne 0.16.0 à 3.1 ; les commits de
   documents avancent aussi les mineures (0.9.1 aujourd'hui) : il reste
   six mineures avant que les deux numérotations ne se heurtent (question
   Q11 de l'étape 3, ouverte).
10. **Jaspe et le découpage** : le README de Jaspe nomme encore quatre
    projets (Silex, Basalte, Pyrite, Jaspe), sans Galet, Géode ni
    Ardoise.
