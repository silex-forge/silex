# Ardoise — état de l'art et dessin retenu

Statut : **proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le 2026-12-11 (noms des projets, des dépôts et des crates mis à jour, chemins de la machine de travail retirés) ; pas encore adoptée en bloc. **Décidé le 2026-12-11** (par le propriétaire) : le système de fichiers est le projet Ardoise, dont les plans A.1 à A.6 font foi pour le format et le cœur ; l'étape 3 garde l'intégration (service `fs` dans le système, `blocksvc`) ; le terminal est rustty (pas de nouvel émulateur), la console réutilise son cœur portable ; `permd` (3.6) passe avant l'interpréteur (3.7) ; lots atomiques, `rename` qui remplace et création exclusive sont ajoutés ; la question de licence de rustty est levée (MIT OR Apache-2.0 depuis 0.1.0-alpha.199) ; le jalon IOMMU 2.5 est adopté ; les pilotes auront leur projet, Quartz ; `silex-spawn` existe dès le jalon 2.3.

« É3 » = [conception de l'étape 3](2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « B2 » = plans de l'étape 2 ([`../plans/etape-2/`](../plans/etape-2/00-decoupage.md)) ; « 00 », « 3.N » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) ; « 01 » à « 05 » = [écarts](etape-3-ecarts.md), [questions](etape-3-questions.md), [menace](etape-3-modele-de-menace.md), [Ardoise](etape-3-ardoise.md), [rustty](etape-3-rustty.md).

> **Ce qui fait foi.** Ce document est l'état de l'art qui a préparé le
> projet Ardoise. Depuis, Ardoise a son dépôt
> (https://github.com/silex-forge/ardoise) et sa conception
> (`docs/design/conception.md`, format v1 à l'octet) : **pour le format et
> le cœur, ce sont la conception et les plans A.1 à A.6 d'Ardoise qui font
> foi** ; ce texte en garde le raisonnement.

Décision du propriétaire : le système de fichiers est le projet
**Ardoise**, et « on reprend toutes les bonnes idées de l'existant ». Point de départ : silexfs tel qu'É3 §8 le décrit (copie sur
écriture, table des objets en radix, deux superblocs alternés, sommes
CRC32C des métadonnées seulement, domaines de quota). Ce document passe
les idées de sept systèmes de fichiers et de deux micro-noyaux au crible
de l'ordre des priorités : **sécurité, performance, légèreté, qualité,
stabilité, beauté**. Sources en fin de document ; « non sourcé » marque
ce que l'auteur du brouillon n'a pas relu.

## 1. Frontière d'Ardoise

| Dans Ardoise | Hors d'Ardoise (où) |
|---|---|
| format sur disque (`ardoise-format`, sans IO, `no_std` + `alloc`) | table GPT, `blocksvc` : Silex (`silex-gpt`, `user/blocksvc`), jalon 3.2 |
| copie sur écriture, validation des lots, allocateur, carte d'espace | autorisations, identité, invites, mémoire des décisions : `permd` (Silex), jalon 3.6 |
| sommes de contrôle, vérification à la lecture, `scrub` | décision de **qui** reçoit quel dossier, création des bacs à sable sur demande : `permd` (Silex) ; Ardoise fournit le mécanisme (domaines) |
| domaines de quota (mécanisme : compte, limite, genre) | chargement des programmes, espace de noms par processus (`rt::fs::resolve`) : `silex-rt`, `silex-spawn` (Silex), jalon 3.1 |
| service de fichiers `fs` (binaire) et protocole `silex-proto-fs` (le serveur possède son protocole) | interpréteur de commandes, `ls`, `cp`… : shell (Silex), jalon 3.7 |
| outil hôte `ardoise` (créer, lister, lire, écrire, vérifier une image : ce que `cargo xtask disk …` appelle) | intégration dans l'image de Silex, second disque QEMU : `xtask` de Silex |
| simulateur de disque à injection de coupure, modèles de référence, fuzzing des images hostiles | — |

Crates proposées : `ardoise-format` (structures, encodage, sommes),
`ardoise-core` (arbre en mémoire, lots, allocation, quotas, sans IO,
derrière un trait `BlockDevice`), `ardoise-sim` (disque simulé, coupures,
réordonnancement ; développement seulement), `silex-proto-fs`, `fs`
(service, sur `silex-rt`), `ardoise` (outil hôte, `std`). Seules `fs` et
`silex-proto-fs` dépendent de Silex.

## 2. Idée par idée

Colonnes : **verdict** (adoptée / adaptée / écartée), **raison** (par
priorité), **coût**, **piège connu**.

| Idée | Chez | Verdict | Raison | Coût | Piège connu à éviter |
|---|---|---|---|---|---|
| Copie sur écriture de tout l'arbre, racine changée par le superbloc | ZFS, btrfs, APFS, bcachefs | **adoptée** (déjà É3) | sécurité des données : état toujours cohérent, pas de `fsck`, pas de journal à rejouer ; qualité : code plus court qu'un journal | écritures amplifiées (chemin jusqu'à la racine) ; lots de 1 s | fragmentation des fichiers réécrits au milieu (bases de données, images de machines) : voir « allocation retardée », « défragmentation » |
| Journal des métadonnées (écriture anticipée) | ext4 (JBD2), XFS (journal de métadonnées, journal retardé) | **écartée** | la copie sur écriture donne l'atomicité sans second chemin d'écriture ; un journal + COW = deux mécanismes à prouver | — | — |
| Journal court pour `fsync` (arbre de journal par sous-volume) | btrfs (« log tree ») | **écartée pour la v1, piste notée** | légèreté ; `sync` global suffit à l'étape 3 ; à reprendre si une base de données sur Silex mesure des `sync` trop lents | un `sync` valide toute la génération (É3 §8.5) | sans lui, une charge à `fsync` fréquents réécrit les chemins de l'arbre à chaque fois (Wikipédia « Btrfs », Log tree) |
| Superblocs multiples | ext4, btrfs (copies miroirs), F2FS (deux copies), ZFS (étiquettes) | **adaptée** | stabilité : deux superblocs alternés en tête (É3) **et** leurs deux miroirs en fin de partition, écrits dans le même lot ; un début de partition écrasé n'emporte pas le volume | 1 bloc écrit de plus par validation | un miroir jamais relu ne sert à rien : le montage compare les quatre et `scrub` les vérifie |
| Somme de contrôle rangée dans le **pointeur parent** (arbre auto-validant) | ZFS, btrfs | **adoptée** (déjà É3 pour les métadonnées) | sécurité : détecte écritures fantômes, mal dirigées, déchirées (OpenZFS, « Checksums ») | rien de plus | une somme dans le bloc lui-même ne détecte pas un bloc entier valide écrit au mauvais endroit |
| **Sommes de contrôle des données** | ZFS, btrfs (CRC32C par défaut, xxHash, SHA-256, BLAKE2b), bcachefs | **adoptée (change É3 §8.9 et §16)** | sécurité d'abord : É3 assumait un écart à la priorité 1 « pour le code et le débit » ; CRC32C se calcule par l'instruction `crc32` de SSE 4.2 à plusieurs Go/s par cœur (non sourcé ici : à mesurer en 3.4), et l'arbre auto-validant existe déjà ; changer le format après coup serait une migration | +8 octets par étendue ; lecture partielle d'une étendue = lecture et vérification de l'étendue entière, d'où **étendues de données plafonnées à 16 blocs (64 Kio)** | sans redondance, une somme fausse ne se répare pas : elle rend `Corrupted` au lieu de données fausses — c'est le but |
| Algorithme de somme nommé dans le superbloc | btrfs (`csum_type`), ZFS (par pointeur) | **adoptée** | qualité, stabilité : passer plus tard à une somme cryptographique sans nouveau format | 1 octet | — |
| Génération de naissance dans chaque pointeur | ZFS (birth txg) | **adoptée** | rend possibles sans changer le format : instantanés (libération selon la naissance), envoi incrémental (blocs nés après la génération N), `scrub` incrémental | +8 octets par pointeur (pointeur de 32 octets au lieu de 16) | — |
| Étendues au lieu de blocs indirects | ext4, XFS, btrfs, APFS | **adoptée** (déjà É3) | performance, légèreté | — | — |
| Allocation retardée (blocs choisis à la validation) | ext4, XFS | **adoptée** | performance : un fichier écrit en plusieurs fois dans la même seconde reçoit des blocs contigus ; réduit la fragmentation propre à la COW | données en mémoire jusqu'au lot (déjà le cas) | ext4 a perdu des contenus sur « tronquer puis réécrire » sans `fsync` (Wikipédia « Ext4 », *Delayed allocation and potential data loss*) : chez Ardoise, données et métadonnées d'un même lot sont validées ensemble, donc « écrire un temporaire puis renommer » est toujours sûr (et documenté comme **la** façon de remplacer un fichier) |
| Données en ligne dans le nœud (petits fichiers) | ext4 (`inline_data`), btrfs | **adoptée** (déjà É3) | légèreté, performance | — | — |
| Répertoires indexés (hachage ou arbre B) | ext4 (htree), XFS, F2FS (tables de hachage à niveaux), btrfs (index de répertoire) | **adoptée (change É3 §8.3)** | performance et stabilité : la « suite triée de blocs » d'É3 réécrit en COW tous les blocs décalés par une insertion au milieu (O(n) blocs pour un dossier de 65 536 entrées) ; un **arbre B+ COW** clé = (FNV-1a 64 du nom, nom) borne une insertion à O(log n) blocs | un arbre B+ générique à écrire et prouver (le même sert aux étendues) | ordre de `list` = ordre du hachage (pas alphabétique) : le tri est le travail du client (`ls`) ; curseur sans état = dernière clé (hachage, nom) |
| Arbres B+ COW génériques (une structure pour tout) | btrfs (un seul type d'arbre), bcachefs | **adaptée** | qualité : un arbre B+ COW pour les répertoires et les listes d'étendues longues ; la table des objets reste un **radix** (identifiants jamais réutilisés, croissants : un radix est dense et sans rééquilibrage) | ≈ 800 lignes (non mesuré) | **ENOSPC des arbres** : une suppression dans un arbre COW a besoin de blocs neufs ; btrfs a longtemps échoué à supprimer sur un volume plein (non sourcé ici : historique des « balance ») → **réserve** ci-dessous |
| Réserve d'espace pour les métadonnées et la validation | btrfs (réserve globale), ext4 (blocs réservés) | **adoptée** | stabilité : 2 % du volume (au moins 16 Mio, au plus 1 Gio) réservés au domaine système et aux validations ; une suppression passe **toujours** | 2 % d'espace | sans réserve, un volume plein ne peut plus rien supprimer en COW |
| Instantanés (lecture seule) | ZFS, btrfs, APFS, bcachefs | **adaptée : prête dans le format, livrée après l'étape 3** | la COW et la génération de naissance les rendent peu coûteux (ZFS : « extrêmement rapides », Wikipédia « ZFS ») ; le nom d'Ardoise les annonce ; YAGNI à l'étape 3 (aucun client), mais le format v1 réserve l'objet 3 (table des instantanés) et les listes de blocs morts | rien dans la v1 ; ensuite des listes de blocs morts par instantané | compter l'espace partagé entre instantanés pour les quotas : un bloc est compté au domaine qui l'a fait naître |
| Clones inscriptibles, `reflink` | ZFS (clones), btrfs, XFS (arbre de comptes de références par groupe), APFS (clones) | **écartée pour la v1** | légèreté : exige des comptes de références par bloc (XFS : arbre B+ dédié, Wikipédia « XFS ») ; Géode n'en a pas besoin (ses cristaux sont dédupliqués par empreinte, Géode D2) | — | les comptes de références désynchronisés après coupure (Géode D14 les refuse pour la même raison) |
| Sous-volumes, jeux de données | btrfs, ZFS | **écartée** | les **domaines de quota** donnent la frontière de compte ; un arbre par sous-volume ajouterait une indirection pour rien à l'étape 3 | — | — |
| Quotas par projet / sous-volume | XFS (quotas de projet), btrfs (qgroups « non recommandés en production », Wikipédia « Btrfs »), ext4 (quotas de projet) | **adoptée sous forme de domaines** (déjà É3) | sécurité (exigence de quotas par application) ; compte exact au bloc dans la génération courante | table des domaines (objet 1) | qgroups de btrfs : calcul coûteux avec instantanés partagés → chez Ardoise, comptage à la naissance, jamais de recompte global ; `rename` d'un **dossier** entre domaines refusé (`CrossDomain`), d'un fichier recompté par son seul compte de blocs (O(1)) |
| Compression transparente | ZFS, btrfs, bcachefs, APFS | **écartée pour la v1** (drapeau réservé dans l'étendue) | légèreté, sécurité (un décompresseur est un analyseur d'entrée hostile) ; disque virtuel creux sous QEMU | — | — |
| Chiffrement par volume ou par dossier | APFS (clé unique ou une clé par fichier), ext4/F2FS (fscrypt), ZFS, bcachefs | **écartée à l'étape 3** (non-objectif É3 §2), **format prêt** : un identifiant de clé (u32) réservé par domaine | sécurité future : un chiffrement **par domaine** (donc par application et par genre) est le prolongement naturel des bacs à sable ; il exige une primitive auditée (exception permise) | — | chiffrer les données sans authentifier les métadonnées (fscrypt laisse les métadonnées en clair, non sourcé ici) |
| Déduplication en ligne | ZFS (table DDT : « 1 à 5 Go de RAM par To », Wikipédia « ZFS ») | **écartée** | légèreté, performance | — | coût mémoire, effondrement des performances sans RAM |
| Envoi/réception incrémentaux | ZFS, btrfs | **adaptée : rendue possible par la naissance, non livrée** | une sauvegarde future s'en servira | — | — |
| Vérification en ligne (`scrub`) | ZFS, btrfs, bcachefs, XFS (vérification et réparation en ligne depuis Linux 6.10, Wikipédia « XFS ») | **adoptée** (après l'écriture, jalon 3.4 : `ardoise scrub` sur l'hôte et méthode d'administration `scrub` du service, par pas bornés) | stabilité : trouver une corruption avant qu'un lecteur la rencontre | lecture de tout le volume, en arrière-plan, débit borné | — |
| Réparation automatique | ZFS (copies), XFS (`xfs_healer`), bcachefs | **adaptée** : réparation des **superblocs** (miroirs) seulement ; le reste rend `Corrupted` et la vérification hors ligne le signale | sans redondance des données, il n'y a rien à réparer ; une option « métadonnées en double » (DUP de btrfs, blocs *ditto* de ZFS) est notée comme question (Q-A3) | — | une réparation qui « devine » détruit des données |
| RAID intégré | btrfs, ZFS (RAID-Z), bcachefs (codes d'effacement) | **écartée** | un seul disque à l'étape 3 | — | **trou d'écriture du RAID 5/6 de btrfs**, encore « non recommandé en production » (Wikipédia « Btrfs ») |
| Groupes d'allocation (allocation parallèle) | XFS, ext4 (groupes de blocs) | **écartée** | l'allocation se fait au lot, par **un seul fil de validation** (É3 §4.7) : rien à paralléliser | — | — |
| Structure journalisée par segments, nettoyage | F2FS (segments de 2 Mio, NAT, points de contrôle), LFS | **écartée** | le nettoyeur est une seconde source de complexité et d'amplification ; COW + carte de bits suffit sur un disque virtuel | — | — |
| TRIM / `discard` | ext4, btrfs, F2FS | **adaptée** : différée, par lots, après la validation qui libère ; seulement si le pilote annonce `VIRTIO_BLK_F_DISCARD` (absent d'É2 : écart P-noté) | performance sur SSD, image creuse sous QEMU | — | un `discard` avant que la génération libératrice soit durable perd des données au redémarrage |
| Barrières d'écriture (`flush`, FUA) | tous | **adoptée** (déjà É3 : écrire, `flush`, superbloc, `flush`) | sécurité des données | deux vidages par lot | un `flush` qui échoue : **ne jamais** considérer les données écrites (PostgreSQL, LWN 2018 ; Rebello et al., ATC 2020) → Ardoise passe le volume en **lecture seule** au premier échec d'écriture ou de vidage, garde la dernière génération validée, et le dit (`fs: write error, read-only`) |
| Défragmentation | ext4 (`e4defrag`), btrfs (`autodefrag`), XFS | **écartée pour la v1** | YAGNI ; l'allocation retardée et le plafond des étendues la rendent peu utile à cette échelle | — | la défragmentation casse le partage avec les instantanés (btrfs, non sourcé ici) : à reconsidérer avec eux |
| Redimensionnement | btrfs (en ligne), ext4, XFS (agrandir seulement) | **écartée pour la v1** ; agrandir sera simple (carte d'espace en radix) | — | — | — |
| Attributs étendus, ACL, liens symboliques et physiques, permissions Unix | ext4, XFS, btrfs | **écartée** (É3 §2) | l'autorité, ce sont les capacités ; les liens rouvrent la traversée de chemin (`openat2` doit les neutraliser par `RESOLVE_BENEATH`) | — | — |
| Intégrité authentifiée par fichier (arbre de Merkle) | fs-verity (ext4, F2FS, btrfs), Fuchsia blobfs | **écartée dans Ardoise** : l'authenticité des paquets est vérifiée par Géode (empreintes des cristaux, `geode-store`) | légèreté : une seule vérification d'authenticité dans le système | — | — |
| Stockage adressé par contenu | Fuchsia blobfs (noms = racine de Merkle) | **écartée dans Ardoise** (Géode le fait dans un dossier ordinaire, Géode §7) | — | — | — |
| Service de fichiers en espace utilisateur, client qui marche les chemins | Fuchsia (« Dot Dot Considered Harmful », espaces de noms par composant), Redox (schémas servis par des démons), Plan 9 (espaces de noms par processus) | **adoptée** (déjà É3 §9) | sécurité : une poignée de dossier confine par construction | — | `..` : jamais côté serveur ; côté client, normalisation lexicale dans le préfixe seulement (Fuchsia fait de même, `__fdio_cleanpath`) |
| Surveillance des changements (inotify) | Linux | **écartée à l'étape 3**, notée pour l'étape 6 (gestionnaire de fichiers, rechargement de la configuration de rustty) | légèreté ; elle demanderait un état par client dans un service sans état | — | — |

## 3. Dessin retenu pour Ardoise (format v1)

Écarts à É3 §8 en **gras**.

| Élément | Format v1 |
|---|---|
| Bloc | 4 Kio |
| Superblocs | 0 et 1 alternés (génération paire → 0) **+ miroirs aux deux derniers blocs, écrits dans le même lot** ; signature `ARDOISE\0` (**au lieu de `SILEXFS\0`**), version 1, **algorithme de somme** (1 = CRC32C), taille, génération u64, UUID, racine de la table des objets, racine de la carte d'espace, prochain identifiant, heure UTC, **réserve en blocs**, somme |
| **Pointeur (32 octets)** | bloc u64, **génération de naissance u64**, somme u64 (CRC32C sur 32 bits en v1, zéros au-dessus), genre u8, niveau u8, réservé |
| Table des objets | radix ; **128 pointeurs par bloc, 6 niveaux** (7 bits par niveau, 42 bits ≥ 40) |
| En-tête de chaque bloc de métadonnées | genre, identifiant d'objet, génération d'écriture (déjà É3) |
| Nœud d'objet | genre, domaine u32, taille u64, création et modification (ns UTC, **modification strictement croissante par objet**), drapeaux ; données en ligne ≤ 3 Kio, ou **jusqu'à 96 étendues de 32 octets** `{logique u32, longueur u16 (≤ 16 blocs), drapeaux u16, physique u64, naissance u64, somme u64}`, ou **racine d'un arbre B+ d'étendues** |
| **Dossier** | **arbre B+ COW**, clé (FNV-1a 64 du nom, nom), valeur (objet u64, genre u8) ; 65 536 entrées au plus |
| Carte d'espace | blocs de bits en radix (déjà É3) ; libérations différées jusqu'à la génération durable |
| Objets réservés | 1 domaines de quota (`{limite, usage, genre, identité, **clé u32 réservée**}`), 2 racine, **3 table des instantanés (vide en v1)** |
| Réserve | 2 % (16 Mio ≤ r ≤ 1 Gio), pour le domaine système et les validations |
| Validation | écrire les blocs neufs → `flush` → superbloc + miroir → `flush` ; échec → lecture seule |
| Limites | volume 2⁴⁰ blocs ; fichier 2³² blocs ; nom 1 à 255 octets UTF-8 valides sans `/` ni NUL, ni `.` ni `..` |

Taille visée : `ardoise-format` + `ardoise-core` < 5 500 lignes hors tests
(É3 visait < 4 000 pour silexfs ; l'arbre B+ et les sommes des données
ajoutent ≈ 1 500 lignes, non mesuré).

## 4. Ce qui en découle pour Géode

| Besoin de Géode | Réponse d'Ardoise | Jalon |
|---|---|---|
| Stockage adressé par contenu (cristaux, D2, D5) | **dossier ordinaire** `system/crystals/` ; Ardoise ne déduplique pas ; Géode déduplique par empreinte | — |
| Lots atomiques sur plusieurs fichiers (X7, D8) | méthode **`apply`** : jusqu'à 64 opérations (`rename` avec remplacement, `remove`, `create_dir`, `truncate`) sur au plus 4 poignées de dossier, appliquées dans **une même génération** ; tout ou rien, même après coupure | 3.4 |
| Création exclusive, remplacement atomique (Pyrite A5, Géode D8 étape 1) | `create_file` échoue en `Exists` ; `rename(…, replace = true)` remplace atomiquement | 3.4 |
| Quotas par application (X4, 5.2) | domaines `config`, `cache`, `data` ; **créés par `permd`** (seul détenteur d'`appdata` avec `CREATE` + `ADMIN`), à la demande de `geoded` (étiquette « installateur » de `permd`) avec les quotas de la fiche réduits par l'utilisateur — voir I3 dans `01-ecarts.md` | 3.4 (mécanisme), 3.6 (politique) |
| Vérification à la lecture | Ardoise : **sommes des données** (corruption accidentelle, toujours) ; Géode : empreinte des cristaux (authenticité). Recommandation à Géode : vérifier l'empreinte à l'installation et à l'ouverture de l'image, pas à chaque lecture de page | 3.4 |
| Image partagée en lecture seule (Pyrite A1, Géode X5) | méthode `map_readonly` : `Memory` **scellée**, seulement pour un fichier d'un domaine de genre `system` | 3.3 |
| Ramasse-miettes des cristaux sans compteurs (D14) | rien à faire dans Ardoise (marquage côté Géode) | — |
| Retour arrière (D13) | `apply` échange `current` et `previous` en un lot | 3.4 |

## Sources

- OpenZFS, « Checksums and Their Use in ZFS » —
  https://openzfs.github.io/openzfs-docs/Basic%20Concepts/Data%20Storage/Checksums.html
- Wikipédia (anglais), « ZFS », « Btrfs », « XFS », « Ext4 », « Apple
  File System » (consultés le 2026-12-11) — https://en.wikipedia.org/wiki/ZFS,
  https://en.wikipedia.org/wiki/Btrfs, https://en.wikipedia.org/wiki/XFS,
  https://en.wikipedia.org/wiki/Ext4, https://en.wikipedia.org/wiki/Apple_File_System
- Documentation du noyau Linux : « ext4 High Level Design »
  (https://docs.kernel.org/filesystems/ext4/overview.html), « F2FS »
  (https://docs.kernel.org/filesystems/f2fs.html), « fs-verity »
  (https://docs.kernel.org/filesystems/fsverity.html)
- bcachefs (https://bcachefs.org/, https://bcachefs.org/Transactions/)
- Fuchsia, « Filesystem Architecture » et « Dot Dot Considered Harmful »
  (https://fuchsia.dev/fuchsia-src/concepts/filesystems/filesystems,
  https://fuchsia.dev/fuchsia-src/concepts/filesystems/dotdot)
- Redox, « Schemes » (https://doc.redox-os.org/book/schemes.html)
- Pillai et al., « All File Systems Are Not Created Equal », OSDI 2014
  (https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai)
- Rebello et al., « Can Applications Recover from fsync Failures? »,
  USENIX ATC 2020 (https://www.usenix.org/conference/atc20/presentation/rebello)
- J. Corbet, « PostgreSQL's fsync() surprise », LWN, 2018
  (https://lwn.net/Articles/752063/)
- Non sourcé ici (à relire avant de figer le format) : O. Rodeh, « B-trees,
  Shadowing, and Clones » (ACM TOS, 2008) pour l'arbre B+ COW ; débit de
  CRC32C par `crc32` SSE 4.2 ; historique des ENOSPC de btrfs ; métadonnées
  en clair de fscrypt ; documentation de btrfs (readthedocs, refusée par
  HTTP 429 pendant la recherche).
