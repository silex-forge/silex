# Étape 3 — découpage en jalons et en projets

Statut : **proposition**, écrite le 2026-12-11, relue et versée dans le
dépôt Silex le même jour (noms des projets, des dépôts et des crates mis à
jour, chemins de la machine de travail retirés). **Décidé le 2026-12-11** (par le propriétaire) : le système de fichiers est le projet Ardoise, dont les plans A.1 à A.6 font foi pour le format et le cœur ; l'étape 3 garde l'intégration (service `fs` dans le système, `blocksvc`) ; le terminal est rustty (pas de nouvel émulateur), la console réutilise son cœur portable ; `permd` (3.6) passe avant l'interpréteur (3.7) ; lots atomiques, `rename` qui remplace et création exclusive sont ajoutés ; la question de licence de rustty est levée ; le jalon IOMMU 2.5 est adopté ; les pilotes auront leur projet, Quartz ; `silex-spawn` existe dès le jalon 2.3.

> **Où se fait l'étape 3.** Le format et le cœur du système de fichiers
> se font dans **Ardoise** (https://github.com/silex-forge/ardoise), selon
> ses plans A.1 à A.6, qui font foi ; le cœur du terminal se fait dans
> **rustty** (https://github.com/yrbane/rustty) ; ce que l'étape change
> dans le noyau (K1 à K7, `basalte-elf`, `basalte-manifest`,
> `basalte-sys`, `init`) se fait dans **Basalte**. Restent ici, dans
> Silex : `rt`, le lanceur, `blocksvc`, l'intégration du service `fs`
> (manifeste, capacités, démarrage en deux temps, scénarios), la console,
> `locale`, `permd`, l'interpréteur et les protocoles du système.

Sources d'autorité :
[`docs/design/2026-12-07-silex-etape-3-fichiers-terminal.md`](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md)
(« É3 §n »), [conception d'ensemble](../../design/2026-12-07-silex-os-design.md)
(« CE »), [README des spécifications](../../design/README.md)
(« README »), plans de l'étape 2 ([`../etape-2/`](../etape-2/00-decoupage.md), « B2 »), exigences
de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`, « A1… »), de Géode
(dépôt Géode, `docs/design/conception.md` §7, « X1… »), architecture de
Jaspe (« J »). Les nombres « 01 » à « 05 » renvoient aux documents
ci-dessous. Décisions du propriétaire du 2026-12-11 intégrées : **le terminal
est rustty** ([`05-rustty.md`](../../design/etape-3-rustty.md)), **le système de fichiers est
le projet Ardoise** ([`04-ardoise-etat-de-l-art.md`](../../design/etape-3-ardoise.md)).
Écarts : [`01-ecarts.md`](../../design/etape-3-ecarts.md) ; questions :
[`02-questions.md`](../../design/etape-3-questions.md) ; menace :
[`03-modele-de-menace.md`](../../design/etape-3-modele-de-menace.md).

## Principe

Mêmes contenus qu'É3 §19, **trois changements proposés** :

1. **Ordre de la fin** : console et `locale` (3.5), puis `permd` (3.6),
   puis le shell (3.7). É3 mettait le shell (3.6) avant `permd` (3.7) et
   laissait ouvert « ce que reçoit un programme lancé entre les deux »
   (É3 §20) : le shell naît avec un lanceur complet (identité, bac à
   sable, quotas, `perms`), et les invites de `permd` sont localisées dès
   le départ. Coût : `permd` est éprouvé en 3.6 par un lanceur de test
   (`perm-launcher`) au lieu du shell. **Décidé le 2026-12-11** (Q2).
2. **Modèle du terminal** : plus de `silex-term` écrit pour Silex ; la
   console emploie `rustty-vt-core`, cœur extrait de rustty (05, 4.1).
3. **Ardoise** remplace silexfs : format v1 de 04 §3 (pointeurs de
   32 octets, sommes des données, dossiers en arbre B+, réserve,
   miroirs de superblocs) et protocole complété (`apply`, création
   exclusive, `rename` qui remplace, `map_readonly`, `barrier`) ; lots
   atomiques, `rename` qui remplace et création exclusive **décidés le
   2026-12-11**. Pour le format et le cœur, la conception et les plans
   d'Ardoise font foi (son format v1 a été figé depuis ce brouillon :
   pointeurs, étendues et superbloc y sont décrits à l'octet).

Versions : le jalon 3.N donne la version **0.(15+N).0 de Silex** (jalon
IOMMU 2.5 de l'étape 2 adopté le 2026-12-11 ; É3 §19 et CE §5 amendées).
La tâche k du jalon 3.N donne 0.(15+N−1).k. Ardoise a sa propre ligne
de versions (0.2.0 au 2026-12-11, jalon A.1 fini), épinglée par Silex
comme Basalte épingle Galet (`galet.rev`) : fichier `ardoise.rev` dans
Silex ; de même `rustty.rev`. Question Q11 (numérotation dans un monde
à plusieurs dépôts), encore ouverte : les commits de documents de Silex
avancent aussi sa version (0.8.0 à ce versement), ce qui laisse sept
mineures avant 0.16.0.
**Tranché le 2026-12-11 (décision du contrôleur) : la version de Silex
est découplée des jalons.** Les numéros ci-dessus (0.(15+N).0, tâches
0.(15+N−1).k) ne sont plus que des repères ; un jalon se désigne par son
numéro, chaque commit de Silex est une version SemVer à lui, et l'entrée
du CHANGELOG dit quand un jalon est atteint. Table de correspondance :
CE §5 ([conception d'ensemble](../../design/2026-12-07-silex-os-design.md)).
Q11 est close. Confirmé le même jour : le **code de `fs`** (format et
cœur) vit dans **Ardoise** (A.4, A.5), son **intégration** (service,
manifeste, scénarios, `blocksvc`) dans **Silex** (3.2 à 3.4).

| Jalon | Version Silex | Contenu | Plan |
|---|---|---|---|
| 3.1 | 0.16.0 | `rt` complet, `silex-spawn` (PT_TLS, image scellée), bloc de démarrage v1, manifestes, service de journal `logd` | [`jalon-3.1-rt-lanceur.md`](jalon-3.1-rt-lanceur.md) |
| 3.2 | 0.17.0 | `silex-gpt`, `blocksvc`, second disque, `xtask disk build` | [`jalon-3.2-gpt-blocksvc.md`](jalon-3.2-gpt-blocksvc.md) |
| 3.3 | 0.18.0 | Ardoise en lecture, service `fs`, `silex-proto-fs` 1.0, démarrage en deux temps | [`jalon-3.3-ardoise-lecture.md`](jalon-3.3-ardoise-lecture.md) |
| 3.4 | 0.19.0 | Ardoise en écriture : lots, `apply`, domaines de quota, coupures, `scrub`, `xtask disk put/check` | [`jalon-3.4-ardoise-ecriture.md`](jalon-3.4-ardoise-ecriture.md) |
| 3.5 | 0.20.0 | `console` (chemin de confiance : écran, clavier, ligne système, invites, SAS) et `vt` (confiné, `rustty-vt-core`), PSF, `silex-keymap`, `silex-l10n`, service `locale` (scission réécrite le 2026-12-11) | [`jalon-3.5-console-locale.md`](jalon-3.5-console-locale.md) |
| 3.6 | 0.21.0 | `permd` : identité, bac à sable, invites, décisions, révocation, quotas | [`jalon-3.6-permd.md`](jalon-3.6-permd.md) |
| 3.7 | 0.22.0 | shell : commandes, `run`, `--grant`, `perms`, `Ctrl+C`, secours, scénario `stage3` | [`jalon-3.7-shell.md`](jalon-3.7-shell.md) |
| 3.8 | 0.23.0 | **ajouté le 2026-12-11** : comptes et connexion en console — `accountd`, `sessiond`, séquence d'attention `Ctrl+Alt+Suppr`, Argon2id, délais, premier démarrage, clé de récupération, deux comptes | [`jalon-3.8-connexion-console.md`](jalon-3.8-connexion-console.md) (proposé le 2026-12-11) |
| 3.9 | 0.24.0 | **ajouté le 2026-12-11** : chiffrement authentifié par utilisateur (Ardoise, format v2), noms chiffrés, `key_install`/`key_drop`, `Locked`, invité à effacement cryptographique | [`jalon-3.9-chiffrement-utilisateur.md`](jalon-3.9-chiffrement-utilisateur.md) (proposé le 2026-12-11) |

## Graphe des dépendances

```
 Basalte 1.6 (N15, N19) ─ 1.7 (init, manifeste, A9) ─ 1.8 (N14, SMP, A2)
        │                                 │
        ▼                                 ▼
 B2 2.3 (rt minimal, silex-spawn extrait, silex-ipc, proto block)
        │            B2 2.4 (relance)   B2 2.6 gpu   B2 2.7 input, silex-ring
        ▼                 │                  │             │
      3.1 rt, lanceur, logd                  │             │
        │                 │                  │             │
        ▼                 ▼                  │             │
      3.2 GPT, blocksvc ◀─┘                  │             │
        │                                    │             │
        ▼                                    │             │
      3.3 Ardoise lecture, fs                │             │
        │                                    │             │
        ▼                                    ▼             ▼
      3.4 Ardoise écriture ───────────▶ 3.5 console, locale (rustty-vt-core)
                                             │
                                             ▼
                                       3.6 permd ──▶ 3.7 shell, stage3
                                                         │
                                                         ▼
                                          3.8 comptes, connexion ──▶ 3.9 chiffrement
```

3.8 et 3.9 sont ajoutés le 2026-12-11 (exigence « Il faut un system
d'user et de connexion ») ; leurs réservations (identité
utilisateur ‖ application, arbre `users/<uid>/`, étiquette de `permd`
avec l'utilisateur, format v2 d'Ardoise) arrivent dès 3.3, 3.4 et 3.6.

3.5 ne dépend de 3.3–3.4 que pour lire les catalogues et la disposition
du clavier depuis le disque ; en mode « image de démarrage seule », la
console et `locale` se prouvent sans fichiers : **3.5 peut avancer en
parallèle de 3.2–3.4** par un second écrivain (fichiers disjoints).

## Ce que chaque jalon prouve, et ce qu'il exige

| Jalon | Prouve (scénarios QEMU) | Exige, déjà prévu | Exige, écart (voir 01) |
|---|---|---|---|
| 3.1 | `spawn` (capacités nommées, espace de noms, arguments) ; `spawn-tls` (variables locales aux fils dans 4 fils) ; `spawn-sealed` (deux enfants partagent le texte d'une image scellée) ; `pool` (taille de réserve = formule, `-smp 1/4/8`) ; `logd` (lignes d'un service, relance de `logd`) | N8, N16, N17, N18 (1.5), N19 (1.6), manifeste compilé (1.7), `rt` minimal et `silex-spawn` (B2 2.3) | K2 `PT_TLS` dans `basalte-elf` ; K4 adresse de faute et `rip` (A9) ; O1 explorateur d'entrelacements en crate ; I14 service de journal |
| 3.2 | `gpt`, `gpt-backup`, `gpt-none`, `part-bounds`, `blocksvc-restart` | B2 2.3 (`silex-proto-block`), 2.4 (relance) | O2 second disque et `xtask` d'assemblage multi-dépôts |
| 3.3 | `fs-read` (sommes FNV comparées à l'hôte), `fs-names`, `fs-corrupt`, `fs-parallel`, `fs-nosb`, `fs-map` | N7 complément (`handle_info` avec preuve, 1.4), N12, N19 | **K1** copie entre une `Memory` et l'espace de l'appelant |
| 3.4 | `fs-write`, `fs-crash` (n sur 20), `fs-batch-crash`, `fs-restart`, `fs-quota`, `fs-full`, `fs-ro-on-error`, `fs-scrub` | N4, N5 | P3 `flush` sans durabilité (B2 Q9) |
| 3.5 | `console`, `console-keymap`, `console-hostile`, `locale-switch`, `pseudo-locale`, `console-repeat` | B2 2.6 (`display`), 2.7 (`input`, `silex-ring`), N4 | P1 anneau d'octets ; P5 répétition des touches ; R1 licence de rustty (levé le 2026-12-11) |
| 3.6 | `perm-files`, `perm-spoof`, `perm-race`, `perm-revoke-race`, `perm-restart`, `perm-fatigue`, `quota-mem`, `quota-cpu`, `quota-disk`, `sandbox` | N11, N13 (1.5), N15 (1.6), N14 (1.8) | K3 fin d'un processus vue par `permd` ; K6 barrière de révocation |
| 3.7 | `shell`, `shell-names`, `rescue`, `perm-revoke` (par `perms`), `run-inherit`, `ctrl-c-tree`, **`stage3`** | tout ce qui précède | K7 quota du shell |

## Ce qui peut être développé et testé sur l'hôte dès maintenant

Sans noyau, sans pilote (toutes `no_std` + `alloc`, sans `unsafe` sauf
mention, testées par `cargo test`, Miri, fuzzing maison à graine imprimée) :

| Brique | Projet | Ce qu'on prouve sur l'hôte | Jalon consommateur |
|---|---|---|---|
| `ardoise-format`, `ardoise-core`, `ardoise-sim` | Ardoise | chaque structure ; propriétés contre un modèle `chemin → contenu` ; **injection de coupure** après chaque écriture, avec réordonnancement et perte des écritures non vidées ; images hostiles fuzzées (radix cyclique, étendues hors volume, arbre B+ désordonné) | 3.3, 3.4 |
| outil `ardoise` (`mkfs`, `ls`, `get`, `put`, `check`, `scrub`) | Ardoise | aller-retour avec un dossier de l'hôte | 3.2–3.4 (`xtask disk`) |
| `silex-gpt` | Silex | en-têtes primaire et secours, CRC32, chevauchements, images fuzzées | 3.2 |
| `silex-bootblock` (encodage et lecture du bloc de démarrage), `rt::fs::resolve` (logique pure) | Silex | bornes, préfixe le plus long **par composant**, `..` lexical borné | 3.1 |
| chargement ELF avec `PT_TLS` (extension de `basalte-elf`) et plan de projection de `silex-spawn` | Basalte, Silex | segments, bloc TLS variante II, refus | 3.1 |
| `basalte-manifest` (format texte, sections `[quota]`, `[network]`, `[why]` des applications) | Basalte | erreurs nommées, entrées mutées | 3.1, 3.6 |
| `rustty-vt-core` (extraction, `no_std`, sans tiers, fuzzing) | rustty | 260 tests existants repassent ; grille toujours valide ; travail borné | 3.5 |
| `silex-psf`, `silex-keymap` (+ compilateur `.kbd`), `silex-l10n`, `silex-l10n-compile`, extracteur CLDR, pseudo-langue | Silex | polices et catalogues hostiles, touches mortes, pluriels, repli | 3.5 |
| automate de l'invite (armement 500 ms + touche enfoncée après l'apparition) | Silex | horloge simulée | 3.5, 3.6 |
| moteur de décision de `permd` (décisions, durées, refus mémorisés, limite de 3 refus par minute, instantané publié) | Silex | propriétés, modèles d'entrelacement | 3.6 |
| `NetPolicy` (lecture, inclusion d'une demande dans une déclaration) | Silex | inclusion exacte, refus | 3.6 |
| éditeur de ligne et analyseur du shell (mots, guillemets, `@nom/`, `~`, complétion, échappement des noms à l'affichage) | Silex | propriétés, entrées hostiles | 3.7 |
| protocoles `silex-proto-{partition,fs,term,perm,locale,log}` (codage, décodage, fuzzing) | Silex / Ardoise | `BadMessage` avant le serveur | tous |

## Découpage en projets — recommandation

| Projet | Contient | Frontière | Statut |
|---|---|---|---|
| **Ardoise** (décidé) | format, COW, allocateur, sommes, outil hôte, code du service `fs`, `silex-proto-fs` | sous `silex-proto-fs` ; consomme `silex-proto-partition` (Silex) et `silex-rt` (Silex) ; ses plans A.1 à A.6 font foi pour le format et le cœur | dépôt `silex-forge/ardoise`, 0.2.0 (A.1 fini) |
| **rustty** (décidé) | `rustty-vt-core` (cœur du terminal), plus tard l'application de bureau | consomme rien de Silex pour le cœur ; au bureau : traits `Renderer`, `PtyBackend`, `Clipboard`, `Opener` (05 §4.3) | dépôt `yrbane/rustty` ; licence levée (MIT OR Apache-2.0 depuis 0.1.0-alpha.199) |
| **Quartz** (décidé, à créer à l'ouverture de l'étape 2) | pilotes, `devmgr`, `silex-pci`, `silex-virtio`, protocoles des pilotes (`block`, `display`, `input`) | consomme `silex-rt`, `silex-spawn`, `silex-ipc` (Silex) ; l'étape 3 n'y ajoute rien, `blocksvc` reste dans Silex | pas encore de dépôt |
| **Basalte** | `basalte-elf` (+ `PT_TLS`), `basalte-manifest`, `basalte-sys` (**qui devient la couche d'appels système de `rt`**, au lieu d'un `silex-syscall` en double, I12), `basalte-heap` | ABI du noyau et ses enveloppes | existant |
| **Silex** | `silex-rt`, `silex-spawn` (né en 2.3), `silex-bootblock`, `logd`, `silex-gpt`, `blocksvc`, intégration du service `fs`, `console`, `silex-psf`, `silex-keymap`, `silex-l10n*`, `locale`, `permd`, shell, protocoles du système, `xtask` d'assemblage | tout ce qui est politique du système et assemblage | existant (sans code aujourd'hui) |

**Lecture retenue ici** (tranchée au versement, pour lever l'écart entre
« l'étape 3 garde l'intégration : service `fs` » et le README d'Ardoise,
dont les jalons A.4 et A.5 livrent « le service `fs` ») : le **code** du
service `fs` est écrit dans Ardoise (A.4 en lecture, A.5 en écriture) ;
son **intégration** dans le système (manifeste d'`init`, capacités,
`blocksvc`, démarrage en deux temps, scénarios QEMU, relance) est celle
des jalons 3.3 et 3.4, dans Silex. Coût : deux dépôts touchent `fs` ;
3.3 attend Ardoise A.4 (0.5.0), 3.4 attend A.5 (0.6.0), et les versions
d'Ardoise citées dans les plans 3.3 et 3.4 sont remplacées par ces
jalons. Si le propriétaire voulait le code de `fs` dans Silex, les
jalons A.4 et A.5 d'Ardoise seraient à retirer.

**Pas de projet de plus pour l'interpréteur de commandes** : il est la
forme texte de la politique du système (`run`, `perms`, `caps`, `--grant`)
et change avec `permd` et `rt` ; un dépôt à part ne ferait que synchroniser
trois versions. Sa logique pure (éditeur de ligne, analyseur) est une
crate `silex-shell-core` isolable si un projet à part devient utile (par
exemple quand le shell gagnera des tubes et des scripts, hors étape 3).
`permd`, `locale`, `logd` et la console restent dans Silex : ils portent
la politique et la confiance (invites, ligne système).

## Règles communes à tous les plans de l'étape

Reprises de B2 (00, « Règles communes ») et adaptées :

1. **Tout client est hostile** : corps décodé par le code généré
   (`silex-ipc::interface!`, B2 2.3), `BadMessage` avant le serveur ;
   poignées vérifiées par `handle_info` (type, droits, protocole) ; toute
   `Memory` partagée lue **par copie, puis validée**.
2. **Tout disque est hostile** : une image Ardoise ou GPT peut avoir été
   fabriquée (outil hôte, disque échangé) ; une somme juste n'authentifie
   rien ; chaque lecteur est fuzzé (10⁵ cas, 10⁷ avec
   `SILEX_FUZZ_LONG=1`).
3. **Toute sortie d'un programme est hostile pour le terminal** (05 §3,
   03 « Terminal »).
4. **Multi-fil** : tableau « Modèle d'exécution » dans chaque plan ;
   structures partagées prouvées par l'explorateur d'entrelacements maison
   (README §5 : « `basalte-interleave` » ; il n'existe pas encore en crate,
   écart O1) — jamais `loom`.
5. **Règle d'attente vers le bas** (É3 §3.2) : pilotes < `blocksvc` <
   `fs` < `logd` < console < `locale` < `permd` < shell < programmes.
   `fs`, `logd`, la console et `locale` n'appellent jamais `permd`.
6. **TDD** : tests d'abord (hôte, Miri, modèles), puis code, puis scénario
   QEMU ; un test qui passerait avant le code est réécrit.
7. **Scénarios** : avec et sans KVM, en `@kpti` et `@flat`, `-smp 1`,
   `-smp 4`, `-smp 8` quand ils touchent à la concurrence ; les scénarios
   qui écrivent travaillent sur une copie neuve de l'image et finissent
   par `xtask disk check`.
8. **Documentation dans le même commit** : manuel HTML de Silex
   (utilisateur, administrateur, développeur), README, CHANGELOG ; É3
   amendée quand un plan tranche autrement ; Ardoise et rustty tiennent
   leur propre manuel.
9. **Aucune dépendance tierce à l'exécution** sauf `sha2` (RustCrypto,
   primitive standardisée, É3 §13.2 ; **aucun audit connu** : écart
   assumé, CE §4.7 — version épinglée, vecteurs de FIPS 180-4).

## Mesures (É3 §18) — jalon qui les produit

| Mesure | Cible | Jalon |
|---|---|---|
| Lancement d'un programme de 200 Kio | < 10 ms (Pyrite A13 : < 5 ms pour 50 Mio avec image scellée, I30) | 3.1 |
| `open` + `read` 4 Kio, en cache / hors cache | < 30 µs / < 150 µs | 3.3 |
| `ls` d'un dossier de 1 000 entrées | < 20 ms | 3.3 |
| `sync` avec 1 Mio modifié | < 20 ms | 3.4 |
| Frappe → caractère (console) | < 10 ms | 3.5 |
| `cat` de 1 Mio dans la console | < 300 ms | 3.5 |
| Latence `fs` p99 pendant une boucle à 20 % | < 2 ms | 3.6 |
| Entrée du noyau → invite du shell | < 400 ms | 3.7 |
| Mémoire à l'invite du shell | < 32 Mio | 3.7 |
| Tailles : Ardoise < 5 500 (04 §3), console < 1 500 hors `rustty-vt-core`, shell < 2 500, `permd` < 2 000 | — | chaque jalon |
