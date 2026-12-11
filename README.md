# Silex

Silex est un système d'exploitation écrit de zéro en Rust, pour x86_64,
démarré par UEFI : un micro-noyau à capacités où chaque pilote, service
et application est un processus isolé qui ne peut agir que sur ce qu'on
lui a explicitement confié. Quand deux exigences s'opposent, l'ordre
tranche : sécurité, performance, légèreté, qualité, stabilité, beauté.

**État : 0.11.1 — exigences entre projets relues à la tête de chaque dépôt (Basalte 0.6.4, Galet 0.2.0, Jaspe 0.38.0, Géode 0.5.0, Ardoise 0.2.2, Obsidienne 0.2.0, Onyx 0.1.0) : cinq incohérences fermées, trois nouvelles, besoins d'Onyx par client, logo de Silex dans Galet, porte « aucun code C » par dépôt ; décisions de l'utilisateur du 2026-12-11 (Galet à 320 Kio, pas de C, Onyx, un SVG par pierre, lanceur, Alt-Tab et touche Silex, aucun effet sur processeur) et du contrôleur (pagination, entropie, écran de panique, coffre renforcé, TLS, noms chiffrés).** Ce dépôt ne contient plus
de code. Le système est découpé, depuis le 2026-12-09, en projets frères
à noms de pierres, chacun avec son dépôt ; Silex est le projet qui les
**assemble** : conception d'ensemble, feuille de route, étapes qui n'ont
pas encore de projet à elles (pilotes, intégration des fichiers et du
terminal, côté système du bureau, réseau), manuel du système, et plus
tard la construction d'une image complète à partir des autres.

Site du projet : https://silex-forge.github.io/ (organisation
https://github.com/silex-forge).

## Les neuf projets, et le terminal

| Projet | Rôle | Dépôt | État au 2026-12-11 (tête committée) |
|---|---|---|---|
| **Silex** | L'assemblage : conception d'ensemble, feuille de route, étapes 2, 3 (intégration), 6 (côté système) et 7, manuel du système, image complète (à venir) | [`silex-forge/silex`](https://github.com/silex-forge/silex) (ce dépôt) | 0.11.1 : documents seulement ; plans proposés des jalons des étapes 2 et 3, exigences du 2026-12-11 (comptes, principe P1 ; après-midi : pilotes hors du noyau, coffre, mise à jour du système), exigences entre projets. |
| **Basalte** | Le noyau (étape 1) : mémoire, ordonnancement, messages, capacités ; protocole de démarrage ; banc de test QEMU | [`silex-forge/basalte`](https://github.com/silex-forge/basalte) | 0.6.4 : jalons 1.1 à **1.6 clos** (messages : `call`, `receive`, `reply`, chemin rapide compté, `PeerClosed`, notifications et interruptions liées, `endpoint_revoke`, banc `ipc-bench`) et relus ; 1.7 (`init`) et 1.8 (plusieurs cœurs) à faire. |
| **Galet** | Le chargeur de démarrage UEFI : menu, chaînage vers les autres systèmes, chargement de Basalte | [`silex-forge/galet`](https://github.com/silex-forge/galet) | 0.2.0 : **menu graphique dessiné par Jaspe** (`jaspe-boot`, Jaspe 0.35.0), repli en texte, chaînage et chargement de Basalte sous QEMU ; 212 992 octets sous le plafond de 320 Kio vérifié à chaque commit ; épinglé à Basalte 0.6.0. Le logo de Silex en regard de l'entrée attend les nouveaux dessins. |
| **Jaspe** | La boîte à outils graphique, rendue sur le processeur, et le système de design (charte, jetons, polices, icônes, logos) | [`silex-forge/jaspe`](https://github.com/silex-forge/jaspe) | 0.38.0 : crates pures (`no_std` + `alloc`, sans `unsafe`, sans dépendance tierce) testées sur l'hôte : géométrie, rastériseur, SVG, icônes, thème, texte, mise en page, liste d'affichage, arbre de widgets, widgets (liste virtualisée qui défile et peut boucler, champ, case, segment, boutons, barre d'outils, menus) ; profil de démarrage pour Galet (`jaspe-boot`, atlas de glyphes pré-rendus, icônes de tête, emplacement du logo de Silex) ; effets visuels seulement avec carte graphique. Rien ne s'affiche encore sur Silex. |
| **Pyrite** | La bibliothèque standard de Rust (étape 4) et le compilateur Rust sur Silex (étape 5) | [`silex-forge/pyrite`](https://github.com/silex-forge/pyrite) | 0.1.1 : conception, étude de faisabilité et plans ; aucun code. |
| **Géode** | Le répertoire d'applications : format et signature des paquets, index du dépôt, client, outils de l'éditeur, magasin ; et la **mise à jour du système** (A/B sur l'ESP, essais, retour automatique) | [`silex-forge/geode`](https://github.com/silex-forge/geode) | 0.5.0 : jalons G.1, G.2 et **G.3** (chaîne de confiance de TUF, Ed25519 seul derrière une interface hybride, un test par attaque) terminés, sur l'hôte ; conception complétée (mise à jour du système, TLS obligatoire, magasin, `appdata` par `permd`) et jalons renumérotés (G.7, G.8, G.12, G.14 insérés). Rien ne s'installe encore. |
| **Ardoise** | Le système de fichiers : format sur disque, cœur (montage, lecture vérifiée, copie sur écriture, lots atomiques, quotas), outil hôte, et à terme le service `fs` | [`silex-forge/ardoise`](https://github.com/silex-forge/ardoise) | 0.2.2 : jalon A.1 (format v1 et lecture vérifiée, outil `mkfs`/`ls`/`cat`/`check`, fuzzing d'images hostiles) fini, sur l'hôte ; rien n'écrit encore (A.2). Relecture adversariale n° 1 (première passe) ; format v2 en préparation, non committé. |
| **Obsidienne** | Le coffre de mots de passe du système (`vaultd`) : les applications ne lisent jamais le coffre, le remplissage est accordé dans la couche système, le secret est remis une fois et lié à l'identité de l'application ; clé issue de la session, effacée au verrouillage ; agent SSH à l'étape 7 | [`silex-forge/obsidienne`](https://github.com/silex-forge/obsidienne) | 0.2.0 : conception, format v1 spécifié à l'octet, et **jalon O.1 clos** sur l'hôte (format et cryptographie : six heures de fuzzing sans défaut, mutants tués, Miri) ; moteur du coffre (O.2) à faire. Le dossier de Silex qui l'a précédée : [`docs/design/coffre-de-mots-de-passe.md`](docs/design/coffre-de-mots-de-passe.md). |
| **Onyx** | La couche cryptographique commune de tout le système (décision de l'utilisateur du 2026-12-11 : « Les bibli crypto serviront pour tout le système ») : primitives Rust épinglées derrière une interface sûre (nonce à usage unique par construction, séparation de domaine obligatoire, secrets effacés), pour Obsidienne, les comptes, Géode, Ardoise, TLS et SSH ; aucune dépendance C | [`silex-forge/onyx`](https://github.com/silex-forge/onyx) | 0.1.0 : extraite d'Obsidienne avec son historique, interface inchangée ; état d'audit écrit en tête (aucune primitive auditée à sa version), feuille de route client par client (Ed25519 en 0.2.0, Ardoise en 0.3.0, comptes en 0.4.0). |
| **rustty** (le terminal, pas une pierre) | L'émulateur de terminal ; son cœur portable servira la console et le terminal de Silex | [`yrbane/rustty`](https://github.com/yrbane/rustty) | 0.1.0-alpha.199 : alpha utilisable sur Linux, macOS et Windows (fenêtre GPU, onglets, panneaux) ; passé sous MIT OR Apache-2.0. Ne tourne pas encore sur Silex. |

Tous ces dépôts sont publics. Le dépôt public `silex-forge/silex` est
resté à la version 0.1.0 (le noyau des débuts) : le travail d'assemblage
décrit ici n'y sera publié que lorsque le bureau fonctionnera.

## L'ordre des étapes

| Étape | Sujet | Ce qui le prouve | Projet |
|---|---|---|---|
| 1 | Noyau et chargeur | un `init` de test éprouve le noyau sous QEMU | Basalte, Galet — **en cours** (jalon 1.6) |
| 2 | Pilotes : bus PCI, virtio (disque, écran, clavier, tablette), gestionnaire de périphériques | une image à l'écran, clavier et tablette lus, disque lu et écrit | Silex (conception et plans) ; code dans **Quartz**, le projet des pilotes, créé à l'ouverture de l'étape — conçue, jalons 2.1 à 2.7 proposés (jalon IOMMU 2.5 adopté), pas commencée |
| 3 | Fichiers, console, terminal et shell, autorisations et quotas en forme texte ; comptes et connexion en console, chiffrement par utilisateur (jalons 3.8 et 3.9, prévus) | un shell lit et écrit des fichiers | Silex (intégration), Ardoise (système de fichiers, jalon A.1 fini sur l'hôte), rustty (cœur du terminal), Géode (mise à jour du système par clé USB, décidée le 2026-12-11) — conçue, jalons 3.1 à 3.9 proposés, pas commencée côté Silex |
| 4 | Bibliothèque standard de Rust | un programme Rust ordinaire tourne sur Silex | Pyrite — conçue, planifiée |
| 5 | Compilateur Rust sur Silex | **Silex construit Silex** | Pyrite — conçue, planifiée |
| 6 | Bureau : compositeur, session par utilisateur, connexion graphique (6.5, prévu), applications, autorisations graphiques | on démarre sur le bureau | Silex (système), Jaspe (boîte à outils, commencée sur l'hôte), Géode (installation des applications, magasin), Obsidienne (coffre de mots de passe, remplissage) |
| 7 | Réseau, pare-feu, DNS, SSH ; TLS (obligatoire pour Géode, pile à choisir) | on se connecte en SSH depuis l'hôte | Silex — architecture seulement ; Obsidienne (agent SSH) |

La bibliothèque standard et le compilateur passent avant le bureau : le
bureau est développé sur Silex même. Le détail, et quelle étape a sa
conception où : [`docs/README.md`](docs/README.md).

## Ce qui marche aujourd'hui, et ce qui ne marche pas

**Marche**, sous QEMU et OVMF seulement : Galet propose un menu de
démarrage, charge Basalte et lui passe la main ; Basalte prend la machine
(mémoire, exceptions et interruptions, minuterie, objets et capacités,
processus, ordonnanceur, appels système, messages en cours) et lance un
`init` de test qui l'éprouve puis arrête la machine. Tout se lit sur le
port série. Sur la machine de travail, les crates de Jaspe, de Géode et
d'Ardoise passent leurs tests, Miri compris ; rustty tourne comme
terminal ordinaire sur Linux, macOS et Windows.

**Ne marche pas encore** : rien n'est dessiné à l'écran après le passage
au noyau et aucune touche n'est lue ; un seul cœur est utilisé ; il n'y a
ni pilote, ni fichier, ni shell, ni bibliothèque standard, ni compilateur,
ni bureau, ni réseau. Silex n'a jamais démarré sur un ordinateur réel, et
le chargeur n'est pas signé (Secure Boot doit être désactivé).

## Comment les projets dépendent les uns des autres

```
Galet ──(protocole de démarrage : crates basalte-* épinglées)──▶ Basalte
Basalte ──(banc QEMU : révision de Galet épinglée, galet.rev)──▶ Galet
Silex, étapes 2 et 3 ──(objets, appels système, ABI)──▶ Basalte
Pyrite ──(services des étapes 2 et 3, ajouts au noyau)──▶ Silex, Basalte
Jaspe ──(aujourd'hui : rien ; demain : std de Pyrite, protocoles et
         compositeur de l'étape 6, anneaux de l'étape 2)──▶ Pyrite, Silex
Géode ──(fichiers, autorisations, lanceur, compositeur, réseau ;
         widgets ; construction déterministe)──▶ Silex, Basalte, Jaspe, Pyrite
Ardoise ──(service de blocs et table de partitions, permd, rt ;
           objets et appels système)──▶ Silex, Basalte
Silex, étape 3 ──(format et cœur du système de fichiers)──▶ Ardoise
Silex, étape 3 ──(cœur portable du terminal)──▶ rustty
Obsidienne, Silex (comptes), Géode, Ardoise, TLS, SSH
         ──(toute la cryptographie, décidé le 2026-12-11)──▶ Onyx
Galet ──(menu graphique : crates jaspe-* épinglées, jaspe.rev)──▶ Jaspe
Silex, image complète (à venir) ──▶ tous
```

Les attentes de chaque projet envers les autres sont écrites dans leurs
dépôts : Pyrite, `docs/exigences-amont.md` ; Géode,
`docs/design/conception.md` section 7 (X1 à X14) ; Jaspe,
`docs/architecture.md` sections 7 et 11 ; Ardoise,
`docs/design/conception.md` sections 1 et 4 ; et, pour le noyau,
[`docs/design/README.md`](docs/design/README.md) section 7 (N1 à N19) et
[`docs/design/etape-2-ecarts-noyau.md`](docs/design/etape-2-ecarts-noyau.md)
(E1 à E10). Elles sont rassemblées, avec le jalon où chacune doit
exister, dans
[`docs/exigences-entre-projets.md`](docs/exigences-entre-projets.md).

## Ce que contient ce dépôt

| Chemin | Ce que c'est |
|---|---|
| [`docs/README.md`](docs/README.md) | Index de la documentation et table « quelle étape vit où ». |
| [`docs/plans/`](docs/plans/) | Plans proposés des jalons des étapes 2 ([`etape-2/`](docs/plans/etape-2/00-decoupage.md)) et 3 ([`etape-3/`](docs/plans/etape-3/00-decoupage.md)). |
| [`docs/design/`](docs/design/) | Conception d'ensemble (fait foi pour ce qui traverse les projets), décisions transversales, conceptions des étapes 2, 3, 6 et 7 (avec écarts, questions et, pour l'étape 3, modèle de menace, état de l'art d'Ardoise et inventaire de rustty), renvois pour les étapes 4 et 5, reste de l'atelier des maquettes du bureau. |
| [`docs/manual/`](docs/manual/index.html) | Le manuel du système, en HTML : utilisateur, administrateur, développeur d'applications. |
| [`outils/verifier.py`](outils/verifier.py) | Le contrôle du dépôt : liens relatifs, chemins de machine, cohérence des versions. |
| [`CHANGELOG.md`](CHANGELOG.md), [`VERSION`](VERSION) | L'historique des versions et la version courante. |

Contrôle avant chaque commit, depuis la racine (Python 3.11+, bibliothèque
standard seulement) :

```sh
python3 -I outils/verifier.py
```

L'intégration continue (`.github/workflows/ci.yml`) ne lance que ce
contrôle : il n'y a plus rien à construire ici.

## Où est parti le code, et son historique

| Ce qui était ici | Où c'est maintenant | Historique |
|---|---|---|
| `kernel/`, `lib/*` (sauf `lib/bootmenu`), `user/`, `xtask/`, `Cargo.*`, `.cargo/`, `rust-toolchain.toml` | Basalte, mêmes chemins ; crates `silex-*` renommées `basalte-*` | le dépôt Basalte contient la révision `03a2c3e` (0.5.11) de ce dépôt telle quelle |
| `boot/`, `lib/bootmenu/`, `test/testos/` | Galet ; crates `galet`, `galet-bootmenu`, `galet-testos` | réécrit avec les fichiers (même contenu à la révision de Galet qui porte le message de `03a2c3e`) |
| `docs/plans/` (jalons 1.1 à 1.8), `docs/manual/` du noyau, `docs/dependencies.md` | Basalte, mêmes chemins | dans Basalte |
| Étapes 4 et 5 | Pyrite, `docs/design/` (mises à jour) | ici jusqu'à `03a2c3e` |
| Charte, jetons, polices et icônes du bureau | Jaspe, `design/` et `assets/` | ici jusqu'à `03a2c3e` ; la boîte à outils, dans Jaspe |

Tout reste lisible ici : `git show 03a2c3e:<chemin>` (branche `jalon-1.6`).
Les branches `main`, `jalon-1.4`, `jalon-1.5`, `jalon-1.6`, `jaspe-split`
et `bureau-hote` sont gardées telles quelles.

## Licence

MIT ou Apache-2.0, au choix ([`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE)) ; voir [`NOTICE`](NOTICE).
