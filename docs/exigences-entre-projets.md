# Exigences entre projets

Date : 2026-12-11 · Ce document rassemble ce que chaque projet de Silex
attend des autres, avec le jalon où chaque exigence doit exister. Il ne
remplace pas ses sources, qui font foi pour le détail ; il sert à voir
d'un coup d'œil qui doit quoi à qui, et quand.

Sources :

| Code | Source | Dépôt |
|---|---|---|
| **N** | Ajouts au noyau demandés par les étapes 2 à 7, [`design/README.md`](design/README.md) §7 | Silex |
| **E** | Écarts que les pilotes exigent du noyau, [`design/etape-2-ecarts-noyau.md`](design/etape-2-ecarts-noyau.md) | Silex |
| **A** | Exigences amont de Pyrite envers Basalte et les étapes 2 et 3, `docs/exigences-amont.md` (2026-12-09) | Pyrite |
| **X** | Interfaces attendues des autres projets, `docs/design/conception.md` §7 | Géode |
| **J** | Ce qu'attend Jaspe, `docs/architecture.md` §7 et §11 | Jaspe |

État au 2026-12-11 : Basalte 0.5.18 (jalons 1.1 à 1.5 clos, 1.6 en cours),
Galet 0.1.1, Jaspe 0.21.1, Pyrite 0.1.0, Géode 0.2.0 ; les étapes 2 à 7
ne sont pas commencées. « Fait » ne vaut que pour ce qui est livré dans
un jalon clos ou une tâche faite ; le reste est « à faire ».

## 1. Ce que l'on attend de Basalte (le noyau)

### Pour l'étape 1 elle-même et les étapes 2 et 3 (N1 à N19)

| N° | Exigence (résumé) | Demandée par | Jalon | État |
|---|---|---|---|---|
| N1, N2, N7, N9, N12 | Modes de cache `UC`/`WC`, arène DMA et `memory_physical`, `handle_info`, projections qui survivent à la `Memory`, étiquettes de 64 bits | étapes 2, 3 ; Jaspe (J) ; Géode (X1) | 1.4 | fait (vérifié par E) |
| N3 | Message MSI d'un `Interrupt` ; interruption dirigée vers un cœur | étape 2 | 1.4 ; dirigée : 1.8 | MSI fait ; dirigée à faire |
| N5, N8, N11, N13, N16, N17, N18 | Heure réelle, `process_grant` et mort des descendants, comptes, budget par groupe, priorités, TLS, `futex` | étapes 2, 3, 4 ; Géode (X2) | 1.5 | jalon clos |
| N4, N6, N19 | Échéances absolues, `PeerClosed`, plusieurs receveurs | étapes 2, 3 | 1.6 | faits (tâches 1 à 4, pas encore relues) |
| N15 | Révocation par étiquette (`endpoint_revoke`) | étape 3 | 1.6 | à faire |
| N10 | Tables ACPI en lecture seule pour `init` | étape 2 | 1.7 | à faire |
| N14 | Affinité par processus (`process_set_cpus`) | étape 3 ; Géode (X2) | 1.8 | à faire |

### Pour les pilotes (E1 à E10)

| N° | Exigence (résumé) | Gravité | Jalon où l'ajouter | État |
|---|---|---|---|---|
| E4 | Géométrie du tampon GOP passée à `init` | correction | 1.7 (sinon 2.2) | à faire |
| E6 | Genres `boot-image` et `registry:` dans le manifeste d'`init` | outillage | 1.7 | à faire |
| E7 | Sortie « définitive » d'un service (pas de relance) | outillage | 1.7 | à faire |
| E8 | Mort spontanée d'un processus = mort de ses descendants | sécurité | vérifier avant 1.8, au plus tard avant 2.4 | à vérifier |
| E2 | Affinité par fil (`ThreadSpec` version 2) | performance | 1.8 | à faire |
| E9 | Numéro du cœur lisible en mode utilisateur (`rdtscp`) | outillage | 1.8 | à vérifier |
| E1 | IOMMU (VT-d) : DMA par fonction, remappage des interruptions | sécurité | 2.5 (jalon adopté le 2026-12-11) | à faire |
| E3 | Révocation des projections d'une `Memory` dérivée | sécurité | 3.1 | à faire |
| E5 | Attente courte sans battement (TSC-deadline) | performance | étape 6 ou à la première mesure | plus tard |
| E10 | Taille de l'arène DMA (16 Mio) | performance | — (suffit à l'étape 2) | rien à faire |

### Pour Pyrite (A)

| N° | Exigence (résumé) | Jalon | Aval dans Pyrite | Gravité |
|---|---|---|---|---|
| A9 | Adresse de faute et `rip` rendus au parent par `process_status` | 1.7 | 4.3 | à préciser |
| A2 | Projections contiguës de plusieurs Gio fusionnées (espace de plusieurs Gio) | 1.8 | 4.1, 5.2+ | bloquant |
| A12 | Nombre de fils et de processus d'une construction : mesure | 1.8 (mesure), 3.6 (quotas) | 5.4 | à préciser |
| A3 | `PT_TLS` accepté par le chargeur d'exécutables, `PT_GNU_EH_FRAME` noté | 3.1 (`silex-spawn`) | 4.1, 4.3 | bloquant |
| A10 | Machine de test qui expose `RDRAND` (et une sans) ; 8 Gio, 8 vCPU | maintenant (banc de Basalte) | 4.3 | à préciser |
| A14, A15 | Rien de plus pour l'horloge ; pas de `fork`, `mmap` de fichiers, grandes pages, aléa du noyau | — | — | non nécessaires |

### Pour Géode (X) et Jaspe (J)

| N° | Exigence (résumé) | Jalon | Aval |
|---|---|---|---|
| X1 | `Memory` remplie, **scellée**, transférée puis projetée en exécution par un autre processus | 1.5 (fait ; transfert entre processus à confirmer) | Géode G.7 |
| X2 | Quotas, budget (N13), affinité (N14) fixés par le lanceur ; `clock_now(Utc)` ; aléa pour `geode-fetch` | 1.4 à 1.8 | Géode G.7 |
| J | Étiquette posée par la session sur la poignée de chaque client (N12), `handle_info` avant projection (N7), pas de faute si un client détruit sa `Memory` (N9) | 1.4 (fait) | compositeur (étape 6) |

## 2. Ce que l'on attend de Galet (le chargeur)

| N° | Exigence | Demandée par | Jalon | État |
|---|---|---|---|---|
| — | Suivre le protocole de démarrage défini par Basalte (`basalte-boot-info`, `basalte-paging`, `basalte-elf`, `basalte-arch`, `basalte-tsc`, révision épinglée) ; Basalte épingle en retour la révision de Galet de son banc (`galet.rev`) | Basalte | à chaque changement du protocole | suivi : Galet 0.1.1 épingle Basalte 0.5.16 |
| E4 | Le tampon GOP et sa géométrie restent dans `BootInfo` pour que le noyau les passe à `init` | étape 2 | 1.7 | déjà dans `BootInfo` |
| X14 | Rien en 0.x ; un démarrage vérifié futur devra mesurer `geoded` et `geode-store` | Géode | — | plus tard |

## 3. Ce que l'on attend de Silex (étapes 2, 3, 6, 7)

| N° | Exigence (résumé) | Demandée par | Jalon | Aval |
|---|---|---|---|---|
| A6 | Débit de `virtio-blk` mesuré ; disque de données ≥ 32 Gio (`xtask disk`) | Pyrite | étape 2 ; 3.2 | 5.4 à 5.7 |
| J | Anneau `silex-ring` en mémoire partagée + `Notification` (événements vers les clients) | Jaspe | 2.7 | protocole des fenêtres |
| A3, A8, A13 | `silex-spawn` (né en 2.3) accepte `PT_TLS` ; crates de `rt` utilisables par `std` (`no_std`, sans dépendance tierce, `rustc-dep-of-std`) ; lancement d'un processus < 5 ms | Pyrite | 3.1 | 4.1, 4.4, 5.x |
| A1 | Images partagées en lecture seule (`fs` : `map_readonly` ; `silex-spawn` : un exemplaire par machine) | Pyrite | 3.1 et 3.3 | 5.2 (temps), 5.4, 5.5 |
| A4 | Héritage de l'espace de noms par un enfant, dans le format du bloc de démarrage | Pyrite | 3.1 (format) ; interpréteur 3.7 | 4.4, 5.2 |
| X8 | Manifeste des services `geoded`, `geode-store`, `geode-fetch`, `geode-parse` dans `init` | Géode | 3.1 | G.7 |
| A5 | Ardoise (ex-silexfs) : `rename` qui remplace atomiquement, `create_new` atomique, dates en ns croissantes | Pyrite | 3.4 | 4.2, 5.4 |
| X4, X7 | Écriture de `system/` réservée à `geoded` ; domaines de quota d'`appdata/<id>/` ; **lot** atomique de remplacements et d'un déplacement | Géode | 3.4 | G.7 |
| X5, X6 | Le shell obtient le binaire d'une application installée par `geode-store` ; `locale` charge ses catalogues par `geode-store` | Géode | 3.7 (interpréteur) | G.7 |
| A11 | Lancement de binaires construits (`run --dev`) et par un outil, sans invite à chaque fois | Pyrite | 3.6–3.7 (`permd`, interpréteur) | 5.2–5.5 |
| X3 | `permd` lit la fiche (`app.manifest`), étiquette « installateur », notification des changements de déclarations | Géode | 3.6 (`permd`) | G.7 |
| A12 | Quotas d'objets dimensionnés pour ≈ 200 fils et ≈ 50 processus par session | Pyrite | 3.6 (`permd`, quotas) | 5.4 |
| J | `rt::pool` (réserve de fils), `permd` (ressources `screen-capture`, `clipboard-read`), `silex-l10n` | Jaspe | étape 3 | widgets, compositeur |
| X5 | `session` obtient le binaire d'une application par `geode-store` | Géode | 6.4 | G.9 |
| X10, X11 | Invite d'installation et de mise à jour dans la zone système ; page Applications des Réglages | Géode | 6.6 (6.5 avant le 2026-12-11) | G.9 |
| J | Compositeur, `session`, `desktop`, `picker`, protocoles `silex-proto-window`, `-notify`, `-netpolicy`, `-perm` | Jaspe (`jaspe-ui-window`) | étape 6 | applications |
| X12 | Capacité `connect tcp 443 hosts(<dépôt>)`, débit, client HTTP/1.1 minimal ; TLS hors de l'étape 7 | Géode | 7.3 à 7.5 | G.10 |
| A7 | Piles de 8 Mio et 2 Mio par fil, aucune réservation de 256 Mio (conception de l'étape 5 à corriger) | Pyrite | 5.1 (dans Pyrite) | 5.1 |

## 4. Ce que l'on attend de Jaspe

| N° | Exigence (résumé) | Demandée par | Jalon | État |
|---|---|---|---|---|
| X9 | Widgets `List` virtualisée, `TextInput`, images en pixels bruts, défilement ; atlas IconPark | Géode (G.9) | 6.1 à 6.3 | liste virtualisée, champ de saisie et atlas faits en 0.21.0 ; images et défilement à confirmer |
| — | Jetons de thème (`tokens.toml`) et charte, qui font foi pour tout ce qui est dessiné | étape 6 | — | fait (Jaspe `design/`) |

## 5. Ce que l'on attend de Pyrite

| N° | Exigence (résumé) | Demandée par | Jalon | État |
|---|---|---|---|---|
| J | `std` pour `x86_64-unknown-silex` (liaison au protocole `jaspe-ui-window`, applications) | Jaspe, étape 6 | étape 4 | à faire |
| X13 | `sbuild` déterministe et une étape `package` qui appelle `geode pack` | Géode (G.8) | 5.4 puis 5.7 | à faire |

## 6. Ce que l'on attend de Géode

Rien des autres projets ne dépend encore de Géode avant l'étape 6 : l'interpréteur
(3.7) et la session (6.4) obtiendront les binaires des applications
installées par `geode-store` (X5).

## 7. Exigences nées le 2026-12-11 (comptes, P1, Galet, effets)

Source : [`design/exigences-2026-12-11.md`](design/exigences-2026-12-11.md) ;
détail dans ses documents. Toutes à faire.

| N° | Exigence | Qui demande → à qui | Jalon |
|---|---|---|---|
| N20 | Objet noyau `IoPort` (plage de ports par la carte d'E/S du TSS), donné par `init` au seul service `power` (P1, V10) | Silex → Basalte | avant l'arrêt ordonné (étape 3) |
| V2 | `init` abandonne ce qu'il a donné (tampon GOP, tables ACPI, image de démarrage) ; série réduite en construction livrée (V19) | Silex → Basalte | 1.7, 1.8 |
| AR-v2 | Format v2 : chiffrement authentifié par utilisateur réservé (bit de fonctionnalité, drapeau par objet, nonce de 16 octets, identité de domaine utilisateur ‖ application, clés dérivées jamais écrites, une étiquette de 16 octets par étendue) ; un lecteur v1 refuse | Silex → Ardoise | avant 3.4 (réservation), 3.9 (chiffrement) |
| GÉ-5.2 | Les domaines d'`appdata` sont créés par `permd` à la première exécution, par utilisateur, et non par `geoded` à l'installation ; installer pour soi ou pour tous (approbation) | Silex → Géode | G.7 |
| GÉ-D16 | Signatures Ed25519 seules derrière une interface hybride tant qu'aucune implantation Rust de SLH-DSA n'est auditée (au 2026-12-11 : aucune) ; cible SLH-DSA-SHA2-128s ; écart provisoire assumé, à refermer — vaut aussi pour `sysupdate` et la vérification par Galet | décision du propriétaire, Géode → Silex, Galet | G.3 ; démarrage vérifié |
| GÉ-X14 | Démarrage vérifié et mesuré avant tout scellement TPM (I11) | Silex → Géode, Galet | « démarrage vérifié » |
| J-G1 à J-G8 | Crates de démarrage de Jaspe pour `x86_64-unknown-uefi` (`jaspe-display`, `jaspe-atlas`, `jaspe-atlas-build`, palette en constantes, `Canvas` sur tampon fourni, discipline de version, taille rapportée, ni `unsafe` ni flottant) — [`design/galet-sur-jaspe.md`](design/galet-sur-jaspe.md) §8 | Galet → Jaspe | Galet 0.2 |
| J-V1 | Charte : « définitivement » retiré (§2, §13.2, §14), effets rangés dans une révision future ; architecture §3.3 alignée | Silex → Jaspe | révision 2 de la charte |
| G-0.2 | Menu de Galet sur Jaspe, plafond de 256 Kio vérifié à la construction, aucune entrée de plus, repli en texte | Silex → Galet | Galet 0.2 |
| A-V11 | Serveur de macros procédurales dans un processus à part (deux `Memory`, ni fichier ni réseau, quota) | Silex → Pyrite | étape 5 |

## Incohérences relevées en rassemblant ces sources

- **Versions par jalon** : Géode (X3 « 3.7 (0.21.0) », X10 « 6.5 (0.38.0) »…)
  et le README des spécifications citent des numéros de version du dépôt
  unique ; chaque projet a désormais sa version. Les jalons font foi.
- **E2 contre N14** : N14 prévoit l'affinité **par processus** (1.8) ;
  l'étape 2 la veut **par fil** (E2). Les deux sont à faire au jalon 1.8.
- **`silex-spawn` à 3.1** : Pyrite (A3, A13) et l'étape 3 placent le
  lanceur au jalon 3.1, mais les plans de l'étape 2 en ont besoin dès 2.3
  (question Q5 de [`design/etape-2-questions.md`](design/etape-2-questions.md)).
  **Tranché le 2026-12-11** : `silex-spawn` naît en 2.3 (chargement ELF
  depuis l'image de démarrage, capacités nommées) et 3.1 le complète
  (`PT_TLS`, image scellée, bloc de démarrage v1) ; A3 et A13 restent
  dues en 3.1.
- **X1** : Géode tient le sceau d'une `Memory` transférée entre processus
  pour « fait, à confirmer ». Basalte projette déjà, scellé, le texte
  d'`init` dans des processus enfants (jalon 1.6) ; le cas exact de X1 (une
  mémoire remplie par un processus, scellée, transférée, puis projetée en
  exécution par un autre) n'a pas encore de scénario qui le prouve.
