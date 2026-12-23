# Documentation de Silex

Silex est découpé en dix projets, plus le terminal rustty (voir le
[README du dépôt](../README.md)).
Ce dossier garde ce qui traverse les projets et ce qui n'a pas encore de
projet à soi. L'état de la version courante (ce qui marche, où c'est
prouvé, limites, révisions assemblées) est dans [`etat.md`](etat.md).

## Quelle étape vit où

| Étape | Sujet | Conception (fait foi) | Plans des jalons | Code |
|---|---|---|---|---|
| — | Conception d'ensemble : intention, principes, capacités, feuille de route | ici : [`design/2026-12-07-silex-os-design.md`](design/2026-12-07-silex-os-design.md) (le détail de l'étape 1 : copie de Basalte, qui fait foi pour lui) | — | — |
| — | Décisions transversales (ordre des étapes, multi-fil, localisation, ajouts au noyau N1 à N19) | ici : [`design/README.md`](design/README.md) | — | — |
| 1 | Noyau | Basalte, `docs/design/` (copie de la conception d'ensemble) | Basalte, `docs/plans/` (jalons 1.1 à 1.8) | Basalte |
| 1 | Chargeur de démarrage | Basalte (section du chargeur de la conception) | historique des plans 1.1 et 1.2, dans Basalte | Galet |
| 2 | Pilotes : bus PCI, PS/2, tampon d'écran, virtio, gestionnaire de périphériques — **tous hors du noyau** (décidé par le propriétaire le 2026-12-11) | ici : [`design/2026-12-07-silex-etape-2-pilotes.md`](design/2026-12-07-silex-etape-2-pilotes.md) ; placement des pilotes (justification, seuils K-A1 à K-A6) : [`design/placement-des-pilotes.md`](design/placement-des-pilotes.md) ; écarts du noyau : [`design/etape-2-ecarts-noyau.md`](design/etape-2-ecarts-noyau.md) ; questions : [`design/etape-2-questions.md`](design/etape-2-questions.md) ; conception propre des pilotes dans **Quartz**, `docs/design/` | ici, proposés : [`plans/etape-2/`](plans/etape-2/00-decoupage.md) (jalons 2.1 à 2.7, jalon IOMMU 2.5 adopté) ; plans de Quartz (Q.1 à Q.8) dans Quartz | **Quartz**, `silex-forge/quartz` (0.38.1 publiée et épinglée dans l'assemblage : PS/2, xHCI, gestionnaire de périphériques, inventaire, NVMe et ses deux relais, virtio-net, Wi-Fi Realtek et Intel, virtio-gpu, droits par classe PCI exacte et par puce) |
| 3 | Fichiers, console, terminal, shell, autorisations et quotas : intégration | ici : [`design/2026-12-07-silex-etape-3-fichiers-terminal.md`](design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; écarts : [`design/etape-3-ecarts.md`](design/etape-3-ecarts.md) ; questions : [`design/etape-3-questions.md`](design/etape-3-questions.md) ; menace : [`design/etape-3-modele-de-menace.md`](design/etape-3-modele-de-menace.md) ; Ardoise : [`design/etape-3-ardoise.md`](design/etape-3-ardoise.md) ; rustty : [`design/etape-3-rustty.md`](design/etape-3-rustty.md) | ici, proposés : [`plans/etape-3/`](plans/etape-3/00-decoupage.md) (jalons 3.1 à 3.9) | en cours par les fichiers (Ardoise) ; ni console, ni shell, ni comptes |
| 4 | Bibliothèque standard de Rust | Pyrite, `docs/design/etape-4-bibliotheque-standard.md` | Pyrite, `docs/plans/etape-4-*.md` | **Pyrite**, `silex-forge/pyrite` (0.19.1 publiée : `std` sur Silex ; non encore assemblée) |
| 5 | Compilateur Rust sur Silex | Pyrite, `docs/design/etape-5-compilateur.md` | Pyrite, `docs/plans/etape-5-*.md` | **Pyrite**, `silex-forge/pyrite` (0.19.1 publiée : `rustc` avec Cranelift, `sbuild`, `wild`, `silex-as`, construit le noyau de Basalte reproductible et démarré sur 4 cœurs sous QEMU ; non encore assemblée) |
| 6 | Bureau, côté système : compositeur, session, protocoles, autorisations graphiques, applications | ici : [`design/2026-12-07-silex-etape-6-bureau.md`](design/2026-12-07-silex-etape-6-bureau.md) | pas encore | premier bureau : ici, `systeme/` (processus `bureau`, jonctions, manifeste) ; compositeur à processus séparés pas encore |
| 6 | Boîte à outils graphique, charte, jetons, polices, icônes | Jaspe, `docs/architecture.md` et `design/charte.md` | Jaspe, `docs/plans.md` | **Jaspe** (crates pures ; 0.72.0 publiée et épinglée dans l'assemblage) |
| 7 | Réseau, pare-feu, DNS, SSH | ici : [`design/2026-12-07-silex-etape-7-reseau-parefeu.md`](design/2026-12-07-silex-etape-7-reseau-parefeu.md) | pas encore | **Tourmaline**, `silex-forge/tourmaline` (0.8.0 publiée et épinglée) et `systeme/reseau/` : DHCP, DNS, TCP, WPA2-Personnel, TLS 1.3 avec révocation sous QEMU ; ni pare-feu ni SSH |
| — | Répertoire d'applications : paquets, signatures, dépôt, client, magasin | Géode, `docs/design/conception.md` ; ce qui manque (proposé au dépôt Géode) : [`design/geode-mise-a-jour-et-magasin.md`](design/geode-mise-a-jour-et-magasin.md) | Géode, `docs/plans/` (G.1 à G.10 ; G.7, G.8, G.12, G.14 proposés) | **Géode** (0.5.1 publiée : G.1 à G.3, Miri et contrôle « aucun C » ; rien ne s'installe encore) |
| 3, 7 | Mise à jour du système (A/B sur l'ESP, essais, retour automatique, anti-retour) — par Géode, dès l'étape 3 par clé USB (décidé le 2026-12-11) | ici : [`design/geode-mise-a-jour-et-magasin.md`](design/geode-mise-a-jour-et-magasin.md) §3 ; intégration : É3 §19 | Géode (G.8, G.12 proposés) ; Galet (`galet-bootctl`) | pas encore |
| 3, 6, 7 | Coffre de mots de passe (`vaultd`, remplissage, agent SSH) | ici : [`design/coffre-de-mots-de-passe.md`](design/coffre-de-mots-de-passe.md) ; décisions : [`design/exigences-2026-12-11b.md`](design/exigences-2026-12-11b.md) | Obsidienne (O.1 à O.7, sa conception fait foi) ; intégration : 3.8, 3.9, 6.6, 7.7 | **Obsidienne**, `silex-forge/obsidienne` (0.2.12 publiée : O.1 clos, O.2 avancé sur l'hôte, basculé sur Onyx) |
| 3, 6, 7 | Cryptographie commune : primitives épinglées derrière une interface sûre, pour Obsidienne, les comptes, Géode, Ardoise, TLS et SSH (décision de l'utilisateur du 2026-12-11 : « Les bibli crypto serviront pour tout le système ») | Onyx, `docs/design/conception.md` et `docs/design/feuille-de-route.md` ; écart CR-1 : CE §4.7 | Onyx (feuille de route) ; clients : 3.8, 3.9, G.3, O.1, 7.5, 7.7 | **Onyx**, `silex-forge/onyx` (0.17.0 publiée et épinglée dans l'assemblage : `onyx-crypto`, `onyx-rustls`, aucun audit publié) |
| — | Logos : un SVG source par pierre, rendus dérivés mécaniquement (décisions de l'utilisateur du 2026-12-11) ; palette « piste B » ; rôle sous le nom de chaque pierre | ici : CE §8 ; Jaspe, charte § 5.7 (`design/logo/`) | — | **fait pour les dessins, Galet et le manuel de Silex** (troisième version validée, onze SVG dans Jaspe, logo de Silex dans Galet et dans `docs/manual/silex.svg`) ; sites et README à dériver |
| 3 | Système de fichiers : format sur disque, cœur, outil hôte, service `fs` | Ardoise, `docs/design/conception.md` | Ardoise, `docs/plans/` (A.1 à A.6) | **Ardoise** (0.21.6 épinglée dans l'assemblage, étiquette à venir : `ardoised` sert un volume sur la partition d'essai `silex-essai` du disque avec dossiers privés, quotas par client et chiffrement au repos activé au bureau, en mémoire sans elle ; `ext4d` lit sans l'écrire la partition ext4 du système) |
| 3, 6 | Comptes, connexion, sessions par utilisateur, chiffrement par utilisateur (prévus, jalons 3.8, 3.9, 6.5) | ici : [`design/comptes-et-connexion.md`](design/comptes-et-connexion.md) ; décisions : [`design/exigences-2026-12-11.md`](design/exigences-2026-12-11.md) | ici, proposés : [`plans/etape-3/jalon-3.8-connexion-console.md`](plans/etape-3/jalon-3.8-connexion-console.md), [`plans/etape-3/jalon-3.9-chiffrement-utilisateur.md`](plans/etape-3/jalon-3.9-chiffrement-utilisateur.md) ; 6.5 sans plan | pas encore |
| — | Principe P1 : tout hors Basalte confiné en espace utilisateur | ici : conception d'ensemble §2 ; audit : [`design/tout-en-espace-utilisateur.md`](design/tout-en-espace-utilisateur.md) | travail inscrit dans les jalons cités | — |
| 1 (Galet) | Galet sur Jaspe (menu graphique sous 320 Kio) | ici : [`design/galet-sur-jaspe.md`](design/galet-sur-jaspe.md) | Galet 0.2 (fait, 0.2.0) ; logo de Silex en 0.3.0 ; contrat v11 et diagnostic en 0.4.0 | **Galet** (0.11.0 publiée et épinglée dans l'assemblage) |
| 2 | Pilotes en espace utilisateur (code), PS/2 dans son périmètre | conception ici et dans Quartz (`docs/design/`) | plans ici (2.1 à 2.7) et dans Quartz (Q.1 à Q.8) | **Quartz**, `silex-forge/quartz` (0.34.0 publiée ; révision `9d6a8b3` épinglée dans l'assemblage : PS/2, xHCI, gestionnaire de périphériques, inventaire, NVMe et ses deux relais, virtio-net, Wi-Fi, virtio-gpu, droits par classe PCI exacte et par puce, en processus) |
| — | Bibliothèque commune et outil des dépendances git (`gres-crc32`, `gres-gpt`, `gres-dependances`) | Grès, `README.md` et `docs/` | Grès | **Grès**, `silex-forge/gres` (0.5.2 publiée ; 0.4.1 épinglée dans `dependances.toml` pour `gres-crc32` et `gres-gpt`) |
| 3, 6 | Émulateur de terminal (cœur portable réutilisé par la console et le terminal) | rustty, `README.md` et `docs/` | rustty | rustty (alpha, sur Linux, macOS et Windows) |

Les dépôts frères, tous publics, dans l'organisation `silex-forge`
(https://github.com/silex-forge) : Basalte
(https://github.com/silex-forge/basalte), Galet
(https://github.com/silex-forge/galet), Jaspe
(https://github.com/silex-forge/jaspe), Quartz
(https://github.com/silex-forge/quartz), Pyrite
(https://github.com/silex-forge/pyrite), Géode
(https://github.com/silex-forge/geode), Ardoise
(https://github.com/silex-forge/ardoise), Obsidienne
(https://github.com/silex-forge/obsidienne), Onyx
(https://github.com/silex-forge/onyx), Tourmaline
(https://github.com/silex-forge/tourmaline) et Grès
(https://github.com/silex-forge/gres) ; le terminal rustty est à
https://github.com/yrbane/rustty. Site : https://silex-forge.github.io/.

## Contenu de ce dossier

| Chemin | Ce que c'est |
|---|---|
| [`design/`](design/) | Conception d'ensemble, décisions transversales, étapes 2, 3, 6 et 7 ; renvois pour les étapes 4 et 5. |
| [`design/exigences-2026-12-11.md`](design/exigences-2026-12-11.md) | Les quatre exigences du 2026-12-11 (Galet sur Jaspe, effets visuels, tout hors Basalte confiné, comptes et connexion) : décisions, et leurs documents de détail. |
| [`design/exigences-2026-12-11b.md`](design/exigences-2026-12-11b.md) | Les trois demandes du 2026-12-11 après-midi (placement des pilotes, coffre de mots de passe, mise à jour et magasin dans Géode) : décisions, et leurs dossiers. |
| [`etat.md`](etat.md) | État de la version : ce qui marche, où c'est prouvé (QEMU, matériel réel), limites connues, prochaine étape, révisions assemblées, construction sur une machine neuve. |
| [`exigences-entre-projets.md`](exigences-entre-projets.md) | Ce que chaque projet attend des autres : qui demande, à qui, pour quel jalon, état réel vérifié dans chaque dépôt, incohérences ouvertes. |
| [`plans/etape-2/`](plans/etape-2/00-decoupage.md) | Plans proposés des jalons de l'étape 2 (2.1 à 2.7, dont le jalon IOMMU 2.5, adopté le 2026-12-11). |
| [`plans/etape-3/`](plans/etape-3/00-decoupage.md) | Plans proposés des jalons de l'étape 3 (3.1 à 3.9 : `rt` et lanceur, GPT et `blocksvc`, Ardoise en lecture puis en écriture, `console` et `vt`, `permd`, interpréteur, connexion en console, chiffrement par utilisateur). |
| [`design/desktop/`](design/desktop/README.md) | Ce qui reste de l'atelier des maquettes du bureau (outils de dérivation, maquettes des Réglages), le reste étant parti dans Jaspe. |
| [`manual/`](manual/index.html) | Le manuel du système, en HTML : utilisateur, administrateur, développeur d'applications. Le manuel du noyau est dans Basalte. |

## Où retrouver ce qui est parti

Tout ce qui a quitté ce dépôt reste lisible dans son historique : la
dernière révision qui contenait tout est `03a2c3e` (branche `jalon-1.6`,
version 0.5.11). Par exemple :

```sh
git show 03a2c3e:docs/plans/2026-12-08-silex-jalon-1.6-messages.md
git log --follow -- kernel/src/main.rs     # depuis une copie de jalon-1.6
```

Chaque dépôt frère a aussi reçu l'historique de ce qu'il a emporté : le
dépôt Basalte contient la révision `03a2c3e` elle-même ; Galet contient
l'historique réécrit de `boot/`, `lib/bootmenu/`, `test/testos/` et
`xtask/` ; Jaspe, celui de la branche de la boîte à outils.
