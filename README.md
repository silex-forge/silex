# Silex

Silex est un système d'exploitation écrit de zéro en Rust, pour x86_64,
démarré par UEFI : un micro-noyau à capacités où chaque pilote, service
et application est un processus isolé qui ne peut agir que sur ce qu'on
lui a explicitement confié. Quand deux exigences s'opposent, l'ordre
tranche : sécurité, performance, légèreté, qualité, stabilité, beauté.

**État : 0.7.0 — étape 2 découpée en jalons, exigences entre projets rassemblées.** Ce dépôt ne contient plus
de code. Le système est découpé, depuis le 2026-12-09, en projets frères
à noms de pierres, chacun avec son dépôt ; Silex est le projet qui les
**assemble** : conception d'ensemble, feuille de route, étapes qui n'ont
pas encore de projet à elles (pilotes, fichiers et terminal, côté système
du bureau, réseau), manuel du système, et plus tard la construction d'une
image complète à partir des autres.

## Les six projets

| Projet | Rôle | Dépôt | État au 2026-12-11 |
|---|---|---|---|
| **Silex** | L'assemblage : conception d'ensemble, feuille de route, étapes 2, 3, 6 (côté système) et 7, manuel du système, image complète (à venir) | `yrbane/silex` (ce dépôt) | 0.7.0 : documents seulement ; plans proposés des jalons de l'étape 2, exigences entre projets. |
| **Basalte** | Le noyau (étape 1) : mémoire, ordonnancement, messages, capacités ; protocole de démarrage ; banc de test QEMU | [`yrbane/basalte`](https://github.com/yrbane/basalte) | 0.5.18 : jalons 1.1 à 1.5 clos ; jalon 1.6 (messages) en cours ; 1.7 (`init`) et 1.8 (plusieurs cœurs) à faire. |
| **Galet** | Le chargeur de démarrage UEFI : menu, chaînage vers les autres systèmes, chargement de Basalte | [`yrbane/galet`](https://github.com/yrbane/galet) | 0.1.1 : menu, chaînage et chargement de Basalte fonctionnent sous QEMU (22 scénarios) ; suit Basalte 0.5.16 (dépendance git épinglée). |
| **Jaspe** | La boîte à outils graphique, rendue sur le processeur, et le système de design (charte, jetons, polices, icônes) | [`yrbane/jaspe`](https://github.com/yrbane/jaspe) | 0.21.1 : crates pures (`no_std` + `alloc`, sans `unsafe`) testées sur l'hôte : géométrie, rastériseur, SVG, icônes, thème, texte, mise en page, arbre de widgets, premiers widgets. Rien ne s'affiche encore sur Silex. |
| **Pyrite** | La bibliothèque standard de Rust (étape 4) et le compilateur Rust sur Silex (étape 5) | [`yrbane/pyrite`](https://github.com/yrbane/pyrite) | 0.1.0 : conception, étude de faisabilité et plans ; aucun code. |
| **Géode** | Le répertoire d'applications : format et signature des paquets, index du dépôt, client, outils de l'éditeur | [`yrbane/geode`](https://github.com/yrbane/geode) | 0.2.0 : jalon G.1 (format, encodage canonique, arbre de Merkle) terminé, sur l'hôte ; G.2 pas commencé. |

Les dépôts frères sont privés pour l'instant. Le dépôt public
`yrbane/silex` est resté à la version 0.1.0 (le noyau des débuts) : Silex
ne sera publié de nouveau que lorsque le bureau fonctionnera.

## L'ordre des étapes

| Étape | Sujet | Ce qui le prouve | Projet |
|---|---|---|---|
| 1 | Noyau et chargeur | un `init` de test éprouve le noyau sous QEMU | Basalte, Galet — **en cours** (jalon 1.6) |
| 2 | Pilotes : bus PCI, virtio (disque, écran, clavier, tablette), gestionnaire de périphériques | une image à l'écran, clavier et tablette lus, disque lu et écrit | Silex — conçue, jalons 2.1 à 2.7 proposés, pas commencée |
| 3 | Fichiers, console, terminal et shell, autorisations et quotas en forme texte | un shell lit et écrit des fichiers | Silex — conçue, pas commencée |
| 4 | Bibliothèque standard de Rust | un programme Rust ordinaire tourne sur Silex | Pyrite — conçue, planifiée |
| 5 | Compilateur Rust sur Silex | **Silex construit Silex** | Pyrite — conçue, planifiée |
| 6 | Bureau : compositeur, session, applications, autorisations graphiques | on démarre sur le bureau | Silex (système), Jaspe (boîte à outils, commencée sur l'hôte), Géode (installation des applications) |
| 7 | Réseau, pare-feu, DNS, SSH | on se connecte en SSH depuis l'hôte | Silex — architecture seulement |

La bibliothèque standard et le compilateur passent avant le bureau : le
bureau est développé sur Silex même. Le détail, et quelle étape a sa
conception où : [`docs/README.md`](docs/README.md).

## Ce qui marche aujourd'hui, et ce qui ne marche pas

**Marche**, sous QEMU et OVMF seulement : Galet propose un menu de
démarrage, charge Basalte et lui passe la main ; Basalte prend la machine
(mémoire, exceptions et interruptions, minuterie, objets et capacités,
processus, ordonnanceur, appels système, messages en cours) et lance un
`init` de test qui l'éprouve puis arrête la machine. Tout se lit sur le
port série. Sur la machine de travail, les crates de Jaspe et de Géode
passent leurs tests, Miri compris.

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
Silex, image complète (à venir) ──▶ tous
```

Les attentes de chaque projet envers les autres sont écrites dans leurs
dépôts : Pyrite, `docs/exigences-amont.md` ; Géode,
`docs/design/conception.md` section 7 (X1 à X14) ; Jaspe,
`docs/architecture.md` sections 7 et 11 ; et, pour le noyau,
[`docs/design/README.md`](docs/design/README.md) section 7 (N1 à N19) et
[`docs/design/etape-2-ecarts-noyau.md`](docs/design/etape-2-ecarts-noyau.md)
(E1 à E10). Elles sont rassemblées, avec le jalon où chacune doit
exister, dans
[`docs/exigences-entre-projets.md`](docs/exigences-entre-projets.md).

## Ce que contient ce dépôt

| Chemin | Ce que c'est |
|---|---|
| [`docs/README.md`](docs/README.md) | Index de la documentation et table « quelle étape vit où ». |
| [`docs/design/`](docs/design/) | Conception d'ensemble (fait foi pour ce qui traverse les projets), décisions transversales, conceptions des étapes 2, 3, 6 et 7, renvois pour les étapes 4 et 5, reste de l'atelier des maquettes du bureau. |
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
