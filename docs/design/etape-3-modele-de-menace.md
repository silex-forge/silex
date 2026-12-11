# Étape 3 — modèle de menace

Statut : **proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le 2026-12-11 (noms des projets, des dépôts et des crates mis à jour, chemins de la machine de travail retirés) ; pas encore adoptée en bloc. **Décidé le 2026-12-11** (par le propriétaire) : le système de fichiers est le projet Ardoise, dont les plans A.1 à A.6 font foi pour le format et le cœur ; l'étape 3 garde l'intégration (service `fs` dans le système, `blocksvc`) ; le terminal est rustty (pas de nouvel émulateur), la console réutilise son cœur portable ; `permd` (3.6) passe avant l'interpréteur (3.7) ; lots atomiques, `rename` qui remplace et création exclusive sont ajoutés ; la question de licence de rustty est levée (MIT OR Apache-2.0 depuis 0.1.0-alpha.199) ; le jalon IOMMU 2.5 est adopté ; les pilotes auront leur projet, Quartz ; `silex-spawn` existe dès le jalon 2.3.

« É3 » = [conception de l'étape 3](2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « B2 » = plans de l'étape 2 ([`../plans/etape-2/`](../plans/etape-2/00-decoupage.md)) ; « 00 », « 3.N » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) ; « 01 » à « 05 » = [écarts](etape-3-ecarts.md), [questions](etape-3-questions.md), [menace](etape-3-modele-de-menace.md), [Ardoise](etape-3-ardoise.md), [rustty](etape-3-rustty.md).

Composants : service de fichiers (Ardoise, `fs`),
`blocksvc`, `permd`, lanceur (`silex-spawn`, `rt`), console (cœur
rustty), shell. Le noyau et les pilotes sont supposés corrects (étapes 1
et 2) ; un pilote **compromis** est traité là où il touche l'étape 3.

## 1. Attaquants

| N° | Attaquant | Ce qu'il tient | Ce qu'il veut |
|---|---|---|---|
| A1 | Application installée hostile (ou compromise) | ses capacités : `config`, `cache`, `data`, `term`, `permd` (identité), `locale`, `log`, et ce que l'utilisateur lui a donné | lire ou écrire hors de son bac à sable, obtenir une autorisation sans choix éclairé, garder une autorisation retirée, nuire aux autres (quotas) |
| A2 | Programme non installé (fichier copié) | même chose, identité `local:<empreinte>` | usurper l'identité d'une application installée, profiter de ses décisions |
| A3 | Auteur de contenu (fichier, nom de fichier, sortie d'un programme, texte collé) | aucune capacité ; seulement des **octets** que l'utilisateur affiche ou colle | piloter le terminal, tromper l'utilisateur, faire exécuter une commande |
| A4 | Image disque fabriquée (disque échangé, image téléchargée, outil hôte compromis) | tout le contenu du disque, sommes comprises | panique ou boucle de `fs`, lecture hors bornes, contournement des droits par un format trompeur |
| A5 | Pilote de bloc compromis | les réponses de `virtio-blk` | idem A4, plus mentir sur la durabilité |
| A6 | Utilisateur pressé | ses touches | (involontairement) accepter une invite |

Hors champ à l'étape 3 : réseau (étape 7), attaquant physique avec accès
à la mémoire, attaques par canaux auxiliaires de micro-architecture
au-delà de ce que le noyau traite (KPTI, IBPB, `verw`).

## 2. Surfaces

| Surface | Entrée hostile | Composant |
|---|---|---|
| `silex-proto-fs` | corps de message, poignées transférées, `Memory` d'opérations | `fs` |
| Image Ardoise | tout bloc du volume | `fs`, outil hôte |
| Table GPT | en-têtes, entrées | `blocksvc` |
| `silex-proto-partition` | LBA, longueurs | `blocksvc` |
| `silex-proto-perm` | demandes, raisons, jetons `restore` | `permd` |
| Manifeste d'application | texte (sections `[quota]`, `[network]`, `[why]`) | `permd` |
| Fichiers de décisions | disque | `permd` |
| Binaire à lancer | ELF, `PT_TLS` | `silex-spawn` |
| Bloc de démarrage | écrit par le parent | `rt` de l'enfant |
| `silex-proto-term` | octets de sortie (VT), anneaux partagés | console |
| Clavier | touches, rafales | console, invite |
| Ligne de commande | mots, noms de fichiers, texte collé | shell |
| Catalogues de traduction | Fluent réduit | `silex-l10n` |
| Police, disposition de clavier | PSF, `.kbd` | console |

## 3. Attaques et défenses

### Fichiers

| Attaque | Défense retenue | Jalon, preuve |
|---|---|---|
| **Traversée par `..`** (sortir de `data` vers `appdata/autre`) | le serveur n'a **pas de chemin** : `open(nom)` refuse `.`, `..`, `/`, NUL (`InvalidName`) ; le client résout les `..` **lexicalement** à l'intérieur du préfixe de son espace de noms et ne peut pas remonter au-dessus de la poignée de départ (une poignée n'a pas de parent : Fuchsia, « Dot Dot Considered Harmful ») ; cf. `openat2(RESOLVE_BENEATH)` de Linux qui ajoute après coup ce qu'ici on a par construction | 3.1 `rt::fs::resolve` (propriété), 3.3 `fs-names` |
| **Préfixe d'octets** (`/data` ouvre `/database`) | comparaison **par composant** | 3.1, 3.3 |
| **Liens symboliques et physiques** (suivre un lien vers un fichier d'autrui ; course `stat` puis `open`) | Ardoise **n'a pas de liens** (ni symboliques, ni physiques) en v1 ; un objet a un seul parent | 04 §3 |
| **Course vérification/usage sur un fichier** (vérifier un chemin puis ouvrir) | on ouvre une poignée et on vérifie **la poignée** (`stat`, `handle_info`) ; les droits sont dans l'étiquette, pas dans un chemin rejoué | 3.3 |
| **Course vérification/usage sur un binaire** (remplacer le fichier entre le hachage par `permd` et le chargement) | `permd` lit une fois dans **sa** `Memory`, la **scelle**, la hache, la rend au lanceur, qui charge celle-là (`Spawn::from_sealed`) | 3.1, 3.6 `perm-toctou` |
| **Élévation de droits** par `open(nom, plus de droits)` | droits de l'enfant ⊆ droits de la poignée ; même autorisation | 3.3 `fs-rights` |
| **Étiquette forgée** (fabriquer une poignée `fs` avec un autre objet) | seul le détenteur de `RECEIVE`/`MANAGE` étiquette (N12) ; une poignée transférée est vérifiée par `handle_info` avec preuve | 1.4, 3.3 |
| **Objet réemployé** (poignée sur un objet supprimé dont le numéro est réattribué) | objet 40 bits jamais réemployé dans la vie d'un volume (compteur dans le superbloc) | 04 §3 |
| **Déplacer un dossier donné hors de la zone** (la capacité suit l'objet) | `rename` d'un dossier entre domaines refusé (`CrossDomain`) ; le sélecteur ne donne jamais un dossier contenant un domaine | 3.4 |
| **Épuisement du disque** (une application remplit tout) | domaines de quota par application (config, cache, data séparés) ; `user` a sa limite ; **réserve** de 2 % réservée au système et aux validations ; une suppression ne peut pas échouer faute de place | 3.4 `fs-quota`, `fs-full` |
| **Épuisement par les poignées ou les requêtes** | quota de poignées du noyau (K9) ; `fs` sans état par poignée ; travail par requête borné (≤ 1 Mio, ≤ 64 blocs, `list` paginée, `clear_domain` par pas) | 3.3, 3.4 |
| **Épuisement du cache** par lectures dispersées | LRU par éclat, aucune allocation proportionnelle à une valeur client | 3.3 |
| **Rémanence** (lire l'ancien contenu d'un bloc réalloué) | un bloc n'est publié qu'**entièrement écrit** ; trous lus en zéros sans bloc ; `rt::tmp` en `Memory` mise à zéro par le noyau | 3.4 |
| **Noms confusables** (`раураl` cyrillique contre `paypal`), contrôles bidirectionnels dans un nom | comparaison octet à octet (pas de normalisation qui fusionne deux noms) ; l'affichage (`ls`, sélecteur) **échappe** C0, C1, DEL, U+200E/F, U+202A–U+202E, U+2066–U+2069 ; identité affichée avec son identifiant entre parenthèses | 3.7 `shell-names` |
| **Image disque fabriquée** (A4) : cycles dans l'arbre, étendues hors volume ou qui se chevauchent, profondeur absurde, tailles énormes | une somme juste **n'authentifie rien** : chaque lecteur vérifie bornes, genre, objet, générations ; profondeurs fixes (radix 6, arbre B+ ≤ 8) ; pas de récursion ; compteur de travail par requête ; fuzzing avec sommes recalculées | 3.3 `fs-corrupt`, fuzzing |
| **Pilote compromis qui ment sur la durabilité** (A5) | hors de portée d'Ardoise ; `NotDurable` → lecture seule (Q10) ; échec d'écriture → lecture seule | 3.4 |
| **Coupure de courant** | COW + validation ordonnée + sommes ; preuve par simulateur à chaque écriture | 3.4 `fs-crash` |
| **GPT fabriquée** (partitions qui se chevauchent, hors disque) | validation complète, refus ; client limité à **sa** partition par étiquette | 3.2 |
| **Données d'un autre client dans la fenêtre DMA** | sous-fenêtre fixe par type de partition | 3.2 |

### `permd`

| Attaque | Défense retenue | Jalon |
|---|---|---|
| **Usurpation d'identité** (binaire nommé comme une application installée ; manifeste copié) | identité **calculée** : objet du dossier sous `system/apps/` (vérifié par l'étiquette `fs`, pas par un nom) ou empreinte SHA-256 du binaire ; jamais déclarée | 3.6 `perm-spoof` |
| **Raison trompeuse dans l'invite** (« [Silex] mise à jour requise ») | le texte de la raison est **entre guillemets et attribué** (« Bonjour dit : "…" ») ; longueur bornée ; contrôles et bidirectionnels échappés ; l'invite n'existe que sur la ligne système | 3.5, 3.6 |
| **Fausse invite** dessinée par un programme dans la grille | la ligne système est hors de la grille ; aucun octet de programme ne l'atteint (`console-hostile`) ; au bureau : le compositeur seul (É6) | 3.5 |
| **Validation par une touche tenue ou une rafale** (A6, « clickjacking ») | réponse acceptée seulement 500 ms après l'apparition **et** pour une touche enfoncée après l'apparition ; `Entrée` ne répond pas ; aucune touche vers les sessions pendant l'invite | 3.5 `silex-prompt` |
| **Fatigue** (demander en boucle jusqu'au « oui ») | au plus une invite par application ; 3 refus en 1 min → refus sans invite ; deux refus → mémorisé ; « Toujours » interdit aux identités de développement | 3.6 `perm-fatigue` |
| **Autorisation gardée après révocation** (poignée fabriquée pendant la révocation) | `revoke → fs.barrier() → revoke`, numéro en quarantaine | 3.6 `perm-revoke-race` |
| **Autorisation qui survit à l'application** (« tant que l'application est ouverte » via un tiers) | `ended` révoque explicitement | 3.6 |
| **Don direct non révocable** (`--grant`) | marqué par `permd` | 3.7 `grant-revoke` |
| **Fichier de décisions altéré** (écrire « Toujours » à la main) | `appdata/org.silex.permd/data` n'est donné à personne d'autre ; somme ; illisible → **aucune** décision (jamais un accord par défaut). Un attaquant hors ligne (A4) peut l'altérer : hors champ (pas de chiffrement de disque à l'étape 3) | 3.6 |
| **Jeton `restore` forgé ou volé** | jeton aléatoire de 128 bits lié à l'identité ; inutile pour une autre identité | 3.6 |
| **Course entre deux demandes** | chemin de décision sur un seul fil | 3.6 `perm-race` |
| **Déni de service de `permd`** (demandes en masse) | une invite par application ; file bornée par identité ; refus `Busy` | 3.6 |
| **`NetPolicy` élargie** | inclusion exacte dans une entrée déclarée | 3.6 |
| **Manifeste hostile** | analyseur à erreurs nommées, bornes, fuzzé | 3.1 (`basalte-manifest`), 3.6 |

### Lanceur et `rt`

| Attaque | Défense | Jalon |
|---|---|---|
| **ELF hostile** (segments qui se chevauchent, `PT_TLS` absurde, W+X) | `basalte-elf` fuzzé ; W^X ; refus typé | 3.1 |
| **Bloc de démarrage hostile** (parent fautif) | sceau + lecture par copie + validation ; refus = sortie 1 | 3.1 `spawn-hostile` |
| **Capacité héritée par mégarde** | rien n'est hérité implicitement ; le drapeau héritable ne transmet jamais plus que reçu | 3.1, 3.7 `run-inherit` |
| **Placement prévisible** | bases tirées par `rdrand` (repli TSC signalé) | 3.1 `spawn-aslr` |
| **Épuisement mémoire ou processeur** | quotas du noyau (pages, budget, cœurs) fixés par `permd` | 3.6 `quota-*` |
| **Enfant qui survit au `Ctrl+C`** | `process_kill` tue le sous-arbre (N8) | 3.7 `ctrl-c-tree` |

### Terminal (console de l'étape 3, puis rustty au bureau)

La sortie de **tout** programme, et tout nom de fichier affiché, est
hostile (A3). Confrontation au code réel de rustty (révision `1b34ee3`,
détails dans [`05`](etape-3-rustty.md) §3).

| Attaque connue | Source | rustty aujourd'hui | Défense retenue (console 3.5 ; rustty-vt-core) |
|---|---|---|---|
| **Rapport de titre** : `OSC 0/2` pose un titre puis `CSI 21 t` le renvoie dans l'entrée (injection de commande) | H. D. Moore, « Terminal Emulator Security Issues » (2003) | `CSI 21 t` non pris en charge (rapports limités à DA1, DA2, DSR 5/6) : **conforme** | aucun rapport hors DA/DSR (Q16) ; titre **ignoré** par la console |
| **Titre trompeur** (contrôles, bidirectionnels, longueur) | Moore 2003 | titre en `from_utf8_lossy`, **non nettoyé** (R5) | console : pas de titre ; rustty-vt-core : nettoyage et borne à 256 caractères |
| **Lecture du presse-papiers** par `OSC 52 ?` | documentation xterm (`allowWindowOps`), avis d'emulateurs | `?` refusé : **conforme** | console : pas de presse-papiers |
| **Écriture du presse-papiers** par `OSC 52` (piège pour un collage ultérieur) | idem | permise, **activée par défaut** (`osc52_clipboard = true`, R4) | console : ignorée ; rustty au bureau : désactivée par défaut, ou soumise à `permd` (ressource `clipboard-write`) |
| **Requête de police** `OSC 50 ?` renvoyée dans l'entrée | CVE-2022-45063 (xterm) — **non vérifié** (page NVD vide à la consultation) | non pris en charge : **conforme** | ignorée |
| **DECRQSS / requêtes d'état** renvoyant des octets choisis | avis sur DECRQSS (non sourcé ici) | non pris en charge : **conforme** | ignorées |
| **Contrôles C1 sur 8 bits** (0x9B = CSI) dans un texte UTF-8 | ECMA-48 ; non sourcé pour les attaques | `vte` les reconnaît selon le mode | non reconnus en dehors de leur forme à 7 bits (05 §4.1) |
| **Séquences pathologiques** (10⁴ paramètres, OSC de 1 Mio, `REP` géant, défilement massif) : déni de service | fuzzing générique ; non sourcé | **aucun fuzzing** (R3) ; bornes partielles | travail par octet et mémoire bornés, fuzzing obligatoire, `console-hostile` |
| **Images** (graphiques kitty) : décodeurs de formats hostiles, mémoire | non sourcé | décodage par `image`, budgets 96/256/320 Mio (R8) | console : aucune image ; au bureau : décodage par Jaspe dans un processus confiné, budgets ≤ quota |
| **Liens `OSC 8`** vers des URI trompeuses, ouverture automatique | non sourcé | validés à 2 083 octets ; ouverture par `xdg-open` (R6) | console : pas de liens ; au bureau : URI affichée en entier avant ouverture, ouverture par `Opener` qui passe par `permd` |
| **Injection par collage** : texte copié depuis une page contenant `ESC[201~` puis une commande | « Don't copy-paste from website to terminal » (cirw.in, 2013, et suites) | en mode encadré ne retire que `ESC[201~` (R9) ; hors mode encadré colle tel quel | pas de presse-papiers à l'étape 3 ; shell en mode encadré traite le collage comme texte inerte ; rustty : retirer tous les contrôles C0/C1 sauf `\t` et `\n` du texte collé, encadré ou non ; confirmation pour un collage multiligne hors mode encadré |
| **Trojan Source** (contrôles bidirectionnels qui réordonnent l'affichage) | Boucher et Anderson, CVE-2021-42574 | rendu sans algorithme bidirectionnel (affichage logique) : l'inversion n'a pas lieu, mais les caractères sont invisibles | `ls` et l'invite les échappent ; la console les affiche comme glyphe de contrôle |
| **Envoi réseau implicite** (vérification d'orthographe, `img` par URL) | non sourcé | LanguageTool par `ureq`, `img` par HTTP (R7) | absents de la console ; retirés de la variante Silex de rustty (Q-T2) |
| **Usurpation de la ligne système** | — | (sans objet) | grille hors de la ligne ; somme de la bande dans `console-hostile` |

### Shell

| Attaque | Défense | Jalon |
|---|---|---|
| **Nom de fichier qui devient commande ou option** (`-rf`, `$(…)`, `*`) | aucune expansion (variables, commandes, motifs) ; `--` reconnu ; complétion insère entre guillemets | 3.7 |
| **Nom qui pilote le terminal** | échappement à l'affichage | 3.7 `shell-names` |
| **Collage qui s'exécute** | collage encadré traité comme texte inerte | 3.7 |
| **Programme qui lit l'historique** | historique dans le `data` du shell ; aucune application ne le reçoit | 3.7 |
| **Commande `perms` par un programme** | étiquette d'administration de `permd` détenue par le shell seul ; jamais transmise | 3.6, 3.7 |

## 4. Risques résiduels acceptés à l'étape 3

- Pas de chiffrement ni d'authentification du disque : un attaquant hors
  ligne réécrit tout (sommes comprises). Étape ultérieure (chiffrement
  authentifié par volume, clé du TPM).
- Pas d'auditeur indépendant de `permd` : un défaut de `permd` est un
  défaut de tout le modèle. Défense : taille < 2 000 lignes, propriétés,
  relecture indépendante, fuzzing.
- Un service de confiance (`fs`, `permd`) relancé perd ses états en vol ;
  les clients reçoivent `Restarted` et reprennent.
