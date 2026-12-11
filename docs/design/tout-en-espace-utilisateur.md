# Tout ce qui n'est pas dans Basalte : en espace utilisateur et en bac à sable — audit

> **Statut : proposition** (écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; les décisions du propriétaire du 2026-12-11 sont dans la [synthèse](exigences-2026-12-11.md)). Exigence 3,
> mot pour mot : « Tout ce qui n'est pas dans basalte est exécuté et
> sandboxé en userspace. »
> Abréviations : CE (conception d'ensemble), É2, É3, É6, É7 (étapes),
> B3.x (plans de l'étape 3), AR (Ardoise), GÉ (Géode), 01 (comptes).
>
> Abréviations communes : « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « É2, É3, É6, É7 » = documents d'étape de ce dossier ; « B3.x » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) (jalon 3.x) ; « AR » = conception d'Ardoise (dépôt Ardoise, `docs/design/conception.md`) ; « GÉ » = conception de Géode (dépôt Géode, `docs/design/conception.md`) ; « 00 » à « 04 » = [synthèse](exigences-2026-12-11.md), [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md), [Galet sur Jaspe](galet-sur-jaspe.md), [effets visuels](effets-visuels.md).
>
> **Décidé le 2026-12-11** : la règle devient le principe **P1** de la conception d'ensemble, avec la liste fermée de §4 (P1.1 à P1.13), l'exception bornée de Galet (§5) et les violations V1, V2, V4, V10, V11, V14, V15, V18 inscrites comme travail à faire avec leur jalon ; jalon IOMMU 2.5 retenu. Signature hybride de V15 et de §5 : Géode livre pour l'instant Ed25519 seul derrière une interface hybride (aucune implantation Rust de SLH-DSA auditée au 2026-12-11) ; écart provisoire assumé. Le reste est une proposition.

## 1. Lecture de la règle

La conception d'ensemble satisfait déjà la **lettre** de la règle pour le
code de Silex : le noyau ne garde que mémoire, fils, messages, capacités
(CE 4.1) ; pilotes, fichiers, réseau, fenêtrage sont des processus
(Basalte, README). L'audit porte donc sur l'**esprit** : un processus en
anneau 3 qui détient une capacité trop large, ou qui peut écrire toute la
mémoire par DMA, n'est pas « en bac à sable ». Critères appliqués à chaque
composant :

1. il s'exécute en anneau 3, sauf Basalte et l'exception de Galet (§5) ;
2. il ne reçoit que des capacités nommées dans un manifeste, chacune
   justifiée ; aucune autorité ambiante ;
3. il a un quota (mémoire, part et cœurs ; disque s'il écrit) ;
4. sa compromission a un rayon borné et écrit ;
5. quelqu'un le relance, et l'on sait ce que voit l'utilisateur.

« Bac à sable » ci-dessous : **S** = bac à sable d'application
(`config`, `cache`, `data` + ce qui est donné, É3 §9.6) ; **SV** = service
à capacités nommées par le manifeste d'`init` (`sandbox = true`, ses trois
dossiers dans `system/appdata/org.silex.<…>`) ; **SV0** = service du
premier temps, sans fichiers (É3 §9.6). Quotas : valeur des documents
quand elle existe (« doc »), sinon **proposée** (« prop. ») — à mesurer.

## 2. Inventaire

### 2.1 Démarrage et base

| Composant | Où | Bac | Capacités (et pourquoi) | Quota | S'il plante | S'il est compromis | Relancé par |
|---|---|---|---|---|---|---|---|
| Galet | **avant le noyau, anneau 0, services UEFI** | aucun : **exception** (§5) | tout le matériel (micrologiciel) | — | pas de démarrage ; retour au micrologiciel | tout, et la suite (noyau piégé) | personne (redémarrer) |
| Basalte | anneau 0 | — (liste fermée §4) | — | tas de 16 Mio (doc) | panique, arrêt | tout | personne |
| `init` | anneau 3 | SV0 particulier | **toutes** les capacités de départ (CE 4.2, indices 1 à 7), les `Endpoint` de tous les services (il les garde pour les relancer sans recâbler) | prop. 4 Mio | **le système s'arrête** (aucun parent) | tout ce qui est en espace utilisateur | personne — voir V2 |
| `logd` | anneau 3 | SV0 puis SV | `RECEIVE` de son `Endpoint` ; son dossier de journaux au second temps | prop. 4 Mio + 16 Mio de disque tournant | lignes perdues pendant la relance | falsifier ou taire le journal | `init` |
| `devmgr` | anneau 3 | SV0 | racine des périphériques, racine des interruptions, arène DMA (`MANAGE`), ACPI (lecture), image de démarrage (É2 3.3) — c'est le registre et le seul à énumérer le bus | doc : « un quota » ; prop. 4 Mio | les pilotes restent ; plus de nouvelles sessions de registre jusqu'à la relance | **tout le matériel** (« base de confiance des périphériques », É2 15.1) | `init` |

### 2.2 Pilotes (un processus chacun, É2 §6)

| Pilote | Capacités | Quota | S'il plante | S'il est compromis, **sans IOMMU** | … **avec IOMMU** (jalon 2.5) | Relancé par |
|---|---|---|---|---|---|---|
| `virtio-blk` | ses BAR, sa part de l'arène DMA, ses `Interrupt`, son `Endpoint` | prop. 2 Mio | E/S en vol échouent une fois (`Restarted`, É2 6.3) | **toute la mémoire physique** (É2 15.1) | sa part DMA ; mentir sur les blocs (chiffrés et authentifiés pour les utilisateurs, 01 §7) | `devmgr` |
| `virtio-gpu` | idem + mémoire des ressources d'écran | prop. 6 Mio | image figée < 100 ms (É6 4.3) | toute la mémoire | afficher n'importe quoi (faux écran de connexion **sans** la SAS : 01 §8) | `devmgr` |
| `virtio-input` | idem | prop. 1 Mio | frappes perdues | toute la mémoire | **inventer ou lire les frappes** (mots de passe compris) | `devmgr` |
| `virtio-net` (É7) | idem | prop. 4 Mio | trames perdues | toute la mémoire | voir et forger les trames | `devmgr` |
| `virtio-rng` (**proposé**, V14) | idem | 1 Mio | aléa indisponible un instant | toute la mémoire | fournir un aléa biaisé (atténué : mélangé à `RDRAND`) | `devmgr` |
| `tpm` (**proposé**, matériel réel ; 01 §6.4) | sa fenêtre MMIO CRB/TIS, sans DMA | 1 Mio | `accountd` attend | refuser de desceller (déni) ; il ne voit jamais le secret descellé en clair s'il est chiffré par session de paramètres TPM (non sourcé) | idem | `devmgr` |

### 2.3 Stockage, journal, politique (étape 3)

| Composant | Bac | Capacités (et pourquoi) | Quota | S'il plante | S'il est compromis | Relancé par |
|---|---|---|---|---|---|---|
| `blocksvc` (GPT) | SV0 | `SEND` vers `virtio-blk` ; partitions (étiquettes) | prop. 4 Mio | E/S en vol échouent | lire et écrire tout le disque — **en chiffré** pour les données des utilisateurs (01 §7) | `init` |
| `fs` (Ardoise) | SV0 | sa partition ; `RECEIVE` ; plus tard l'étiquette « clés » côté serveur | doc : 24 Mio (dont cache 8 Mio) | « rien » (étiquettes sans état, É3 17.3) ; avec chiffrement : clés perdues → sessions verrouillées (01 §16) | **tous les fichiers** ; ceux des utilisateurs connectés en clair | `init` |
| `locale` | SV | catalogues (lecture) | prop. 2 Mio | langue par défaut un instant | mentir sur les traductions (texte des invites !) — le texte des invites vient du catalogue système : `locale` est donc de confiance pour les invites (V8) | `init` |
| `permd` | SV | `MANAGE` sur les `Endpoint` qu'il distribue, `fs` administration, `apps` (lecture), `appdata` (création) (É6 3.3) | prop. 8 Mio | invite ouverte reposée ; tickets perdus (B3.6) | **accorder toute autorisation** à toute application | `init` |
| console (É3 §10) | SV0 | `display`, `input`, `RECEIVE` de `term` | prop. 6 Mio | invite reposée ; écran redessiné | lire toutes les frappes, falsifier une invite (É3 17.1) | `init` |
| shell | S (large, explicite) | `term`, `home` de son utilisateur (01), `apps` (lecture), étiquette de lanceur de son uid | doc : K7 à trancher (Q15) ; prop. 32 Mio | ses enfants meurent (N8) ; retour à l'écran de connexion | ce que l'utilisateur peut | `sessiond` (01) ; secours : `init` |
| `accountd` (01) | SV | `system/accounts`, étiquette « clés » de `fs`, `log` | 96 Mio en pointe (Argon2id 64 Mio) | sessions intactes | **mots de passe au passage, clés des utilisateurs** | `init` |
| `sessiond` (01) | SV | lanceur racine `permd`, `users/` (création, ouverture), étiquette « sessions » du compositeur ou de la console | prop. 2 Mio + budget des sessions | **toutes les sessions fermées** (01 §16) | ouvrir une session sans mot de passe ? **Non** : il lui faut un ticket d'`accountd` pour que `fs` ait les clés ; il peut ouvrir le `home` chiffré d'un uid mais n'y lit que `Locked` | `init` |

### 2.4 Bureau (étape 6)

| Composant | Bac | Capacités | Quota | S'il plante | S'il est compromis | Relancé par |
|---|---|---|---|---|---|---|
| compositeur | SV | `display`, `input`, `resources`, son `config` (É6 3.3) | doc : 10 Mio (É6 16.1) ; aucun effet sur processeur (04, corrigé en 0.11.0) | image figée < 300 ms, fenêtres recréées (É6 4.3) | **tous les pixels et toutes les frappes** de toutes les sessions | `init` (3 échecs en 30 s → console de secours) |
| `greeter` (01) | `system-ui` | rôle `system-ui` limité, « saisie » d'`accountd` | prop. 4 Mio | écran de connexion redessiné | voir le mot de passe tapé chez lui | `sessiond` |
| `session` (par uid) | S élargi | lanceur `permd` (uid), `home`, `apps` (lecture) | prop. 2 Mio + budget des applications | applications de cet utilisateur fermées | lancer des applications au nom de **cet** utilisateur seulement | `sessiond` |
| `desktop` | S | rôle `shell` du compositeur, étiquette « bureau » de la session | doc : 5 Mio | panneau revient < 300 ms | voir titres et icônes des fenêtres de sa session | `init` → `session` (à aligner : par session) |
| `picker` | `system-ui` | `home` de la session active (lecture) + `fs.mark` | prop. 4 Mio | invite fermée | lire tout le `home` de l'utilisateur actif | `init` |
| Réglages | S + étiquettes d'administration de `permd`, `fwd`, `accountd` (soi) | — | prop. 8 Mio | — | ce que permettent ces étiquettes (jamais accorder sans invite, B3.6) | `session` |
| Fichiers | S + `home` | — | prop. 16 Mio | — | lire et écrire le `home` | `session` |
| terminal graphique (rustty) | S + `home` → shell | — | prop. 16 Mio | shell fermé | ce que peut le shell | `session` |
| applications | S | É6 3.3 | manifeste | notification « s'est arrêté » | leur bac à sable, leurs autorisations | personne |

### 2.5 Réseau (étape 7) et Géode

| Composant | Bac | Capacités | Quota | S'il est compromis | Relancé par |
|---|---|---|---|---|---|
| `fwd` | SV | ses règles, journal | prop. 4 Mio | changer toute la politique (É7 §8) | `init` |
| `netsvc` (`smoltcp`) | SV | `virtio-net`, `fwd` | prop. 16 Mio | ignorer la politique, lire toutes les connexions (É7 §8) | `init` |
| `dnsd` | SV + sa propre politique `udp/tcp 53` | — | prop. 4 Mio | mentir sur les noms | `init` |
| client SSH | S + politique réseau accordée | — | prop. 8 Mio | ses connexions | — |
| `sshd` | SV, `listen tcp 22 local` | **ne crée pas de session lui-même** : demande à `sessiond` `open_remote(uid, term)` après `accountd.verify_ssh` (V18) | prop. 8 Mio par connexion | voir les sessions SSH en cours | `init` |
| `geoded` | SV | écriture de `system/apps`, `system/crystals`, étiquette installateur de `permd` (GÉ 5.1) | prop. 16 Mio | installer n'importe quoi (signé ou non) | `init` |
| `geode-store`, `geode-fetch`, `geode-parse` | SV, très réduits (GÉ 5.1) | — | — | lecture des cristaux / téléchargements / rien | `geoded` |

### 2.6 Fonctions transversales sans conception (manques)

| Fonction | État | Proposition |
|---|---|---|
| Horloge | `clock_now` (noyau : TSC + heure UEFI lue par le chargeur, N5) ; pas de synchronisation | `timed` (étape 7) : NTP avec politique `udp 123` ; la seule chose qu'il peut faire est **régler le décalage UTC** du noyau (nouvel appel réservé à une étiquette) ; jamais l'horloge monotone (01 §6.2 en dépend) |
| Entropie | `RDRAND` en mode utilisateur (CE décision 8) ; faible sans lui | V14 |
| Alimentation (arrêt, redémarrage) | **aucune conception** ; aujourd'hui `exit_qemu` du noyau (port `isa-debug-exit`) | V10 |
| Mise à jour du système (Galet, noyau, image de démarrage, services) | non-objectif de Géode (GÉ 1.4, Q3) ; Silex ne lit pas la partition FAT (É3 §2) | V15 |
| Compilateur (étape 5) : macros procédurales | `rt::dl` charge du code dans le processus du compilateur (CE 4.5) | V11 |

## 3. Violations et zones grises

| N° | Constat | Gravité | Correction proposée | Jalon |
|---|---|---|---|---|
| **V1** | **DMA sans IOMMU** : chaque pilote `virtio` peut écrire toute la mémoire (CE 4.6, É2 15.1). Un pilote compromis n'est pas « en bac à sable » | **violation** | retenir le jalon 2.5 (question Q1 de l'étape 2, en attente) ; sans unité IOMMU : ligne `iommu: absent, drivers unconfined` affichée **aussi** dans Réglages › Sécurité et à l'écran de connexion de l'administrateur ; au matériel réel, **refus de piloter** un contrôleur de port externe (Thunderbolt, USB4) sans IOMMU | 2.5 (Basalte + Silex) |
| **V2** | `init` détient toutes les capacités de départ **pour toujours** et toutes les `Endpoint` (CE 4.5) : plus gros pouvoir de l'espace utilisateur | zone grise (nécessaire pour relancer) | (a) `init` **abandonne** ce qu'il a donné une fois pour toutes et ne sert pas à relancer : tampon GOP (indice 4) après le second temps, tables ACPI (7) après les avoir données à `devmgr`, image de démarrage (6) après le second temps ; (b) budget : < 1 500 lignes, aucun lecteur de texte (déjà : manifeste compilé, É3 6.1), aucune donnée hostile lue après le démarrage ; (c) il ne reçoit aucun message d'une application (seulement des notifications de fin) | Basalte 1.7 (`init` réel) puis Silex 3.1 |
| V3 | `devmgr` = tout le matériel, et lit l'espace de configuration PCI, données d'un périphérique potentiellement hostile | zone grise | énumération et lecture des capacités PCI dans une crate pure fuzzée (déjà prévue en 2.1) ; taille plafonnée ; avec IOMMU, `devmgr` ne programme pas les domaines (le noyau le fait) | 2.1, 2.5 |
| **V4** | **Console de l'étape 3** : le même processus lit les frappes, dessine les invites et la connexion (chemin de confiance), **et** analyse les octets VT hostiles des programmes (`rustty-vt-core`, B3.5). Un défaut de l'analyseur donne le chemin de confiance | **violation de l'esprit** | couper en deux : `console` (écran, clavier, ligne système, invites, connexion ; < 2 000 lignes, aucune donnée hostile hors touches) et `vt` (bac à sable, `rustty-vt-core`, reçoit les octets du programme et rend une grille de cellules dans une `Memory`, que la console **copie puis valide** avant de la rastériser). Coût : une copie de grille par trame (106 × 33 cellules) | 3.5 |
| V5 | Compositeur : de confiance pour tous les pixels et frappes ; met en forme des **titres fournis par les applications** (`jaspe-text` sur texte hostile) ; les effets (04) l'agrandissent | zone grise | titres bornés (256 caractères, contrôles bidirectionnels retirés, déjà en partie É6 9.2) ; `jaspe-text` fuzzé sur texte hostile ; budget du compositeur révisé avec les effets (< 6 000 + 800 lignes) ; tout calcul des effets **dans** le compositeur, jamais chez un client (04) | 6.2, 6.3 ; effets plus tard |
| V6 | `fs` : un seul service pour les données de tous les utilisateurs | zone grise acceptée | chiffrement par utilisateur (01 §7) : `fs` compromis ne lit que les utilisateurs connectés ; `blocksvc` ne voit que du chiffré | 3.9 |
| V7 | `permd` : `MANAGE` sur les `Endpoint` de `fs`, du compositeur, de `fwd`, de `netsvc` | zone grise acceptée | taille < 2 000, moteur pur `perm-core` éprouvé par propriétés (B3.6) ; il n'a ni écran ni clavier | 3.6 |
| V8 | `locale` fournit le **texte des invites** du système : un `locale` compromis peut changer « Refuser » en « Accorder » à l'écran | zone grise | les catalogues **du système** (invites, connexion) sont lus par la console et le compositeur directement depuis `resources` (lecture seule, système), pas servis par `locale` ; `locale` ne sert que la langue choisie et les catalogues des applications | 3.5 |
| V9 | Capacités données à **toute** application sans demande : `log`, `locale`, `resources`, `fonts`, `term` ; et `rdtsc`, `rdrand` permis | zone grise | pas d'autorité sur autrui ; mais `log` peut saturer `logd` → débit par étiquette dans `logd` (64 lignes/s, 4 Kio/s par application, le reste compté et perdu) ; `rdtsc` : exposition acceptée et nommée (CE 4.6) | 3.1 |
| **V10** | **Alimentation** : arrêter un PC demande ACPI `_S5` (AML) et l'écriture de `PM1a_CNT`, en général un **port d'E/S** ; É2 range les ports d'E/S en anti-objectif, Basalte n'a pas d'objet pour eux, et appeler `ResetSystem` d'UEFI exécuterait le micrologiciel en anneau 0 | **manque** (risque : tout mettre dans le noyau « parce que c'est petit ») | service `power` en espace utilisateur (évalue le seul paquet `\_S5` du DSDT, lecteur borné fuzzé ; pas d'interpréteur AML général) ; **objet noyau `IoPort`** (plage de ports, permise par la carte d'E/S du TSS du processus, donnée par `init` à `power` seul) ; arrêt ordonné : `sessiond` ferme les sessions, `fs` vide, puis `power` ; refus documenté : runtime services UEFI après `ExitBootServices` | Basalte (N20 nouveau), Silex 3.x (arrêt ordonné, utile dès que `fs` écrit) |
| V11 | Étape 5 : `rt::dl` charge les **macros procédurales** (du code tiers arbitraire) dans le processus du compilateur, qui tient les sources et le dossier de sortie | **violation** | serveur de macros dans un **processus à part** par crate (deux `Memory`, aucun fichier, aucun réseau, quota), comme `geode-parse` ; le compilateur lui envoie les flux de jetons. `rt::dl` reste, mais seulement dans ce processus | Pyrite, étape 5 (à porter dans les exigences A) |
| V12 | Galet : anneau 0 avant le noyau, lit des données hostiles (variables UEFI, ESP) | **exception inévitable** | §5 | Galet |
| V13 | Plein écran : rien ne dit qu'une application plein écran ne peut pas imiter tout l'écran, connexion comprise | zone grise | bande système de 4 px non couvrable, SAS (01 §8) | 6.3 / 6.5 |
| V14 | Entropie : sans `RDRAND`, aucune source sûre ; les clés des comptes en dépendent | zone grise | `rt::random` : `RDSEED`/`RDRAND` → ChaCha20 par processus ; à défaut, service `entropy` alimenté par `virtio-rng` puis le TPM ; `accountd` refuse de créer une clé sans source (01 §6.5) | 3.1 (`rt::random`), 3.8 |
| V15 | Mise à jour du système : personne n'écrit la partition EFI ; rien ne vérifie ce qu'on y met | **manque** | service `sysupdate` (SV) : seule capacité, la partition EFI en écriture par `blocksvc` et un lecteur FAT minimal fuzzé ; images A/B ; signature hybride Ed25519 + SLH-DSA comme Géode (GÉ D16), vérifiée **par `sysupdate` et par Galet** | après l'étape 7 |
| V16 | `desktop` relancé par `init` (É6 4.3) alors qu'il y aura un `desktop` par session | incohérence | relancé par la `session` de son utilisateur | 6.4 |
| V17 | `blocksvc` : lit la GPT, donnée hostile, avec l'accès à tout le disque | zone grise acceptée | `silex-gpt` pur fuzzé (B3.2) | 3.2 |
| V18 | `sshd` créerait lui-même le shell de l'utilisateur → il tiendrait l'autorité de tous les comptes | **violation** si fait ainsi | `sshd` n'a que le réseau et `term` ; la session est créée par `sessiond` après `accountd.verify_ssh` (01 §13) | 7.8 |
| V19 | Noyau : `console.rs` écrit sur le port série (journal) ; `exit_qemu` ; lecteur ACPI (`basalte-acpi`, MADT) | zone grise (dans la liste fermée §4) | série : construction livrée réduite aux lignes de panique et d'état (`spec:`, `iommu:`) ; `exit_qemu` : fonctionnalité de test seulement ; lecteur ACPI : tables nécessaires au noyau seulement (MADT, DMAR), le reste est copié pour `init` sans être lu | Basalte 1.7–1.8 |

## 4. Ce que Basalte doit garder — liste fermée

Critère : n'est dans le noyau que ce qui **ne peut pas** être en anneau 3
sans perdre l'isolation elle-même, ou ce qui est sur le chemin de chaque
changement de contexte.

| # | Fonction | Pourquoi dans le noyau |
|---|---|---|
| K1 | Trames physiques, tables de pages, espaces d'adressage, scellement des mémoires exécutables | c'est l'isolation |
| K2 | Fils, ordonnanceur, budgets (N13), affinité (N14), changement de contexte (état étendu) | aucun autre code ne peut préempter |
| K3 | Messages (`Endpoint`), `Notification`, chemin rapide | sur le chemin de chaque appel ; un serveur de messages en anneau 3 aurait besoin d'un noyau pour lui parler |
| K4 | Tables de capacités, droits décroissants, étiquettes, révocation (`endpoint_revoke`) | c'est l'autorité |
| K5 | Exceptions, interruptions (APIC, MSI-X par `Interrupt`), livraison sur `Notification` | seul l'anneau 0 reçoit les vecteurs |
| K6 | **IOMMU** : domaines DMA par fonction, remappage des interruptions (jalon 2.5) | une IOMMU programmée en anneau 3 donnerait à ce processus toute la mémoire |
| K7 | Minuterie, `clock_now` (TSC calibré, décalage UTC) | échéances du noyau |
| K8 | Protections du processeur : NX, SMEP, SMAP, UMIP, KPTI, IBRS/IBPB, `verw`, RSB (CE 4.6) | elles portent sur l'entrée et la sortie du noyau |
| K9 | Démarrage des cœurs (SMP) et le **seul** lecteur ACPI qu'il exige (MADT ; DMAR pour K6) | nécessaire avant tout processus |
| K10 | `usercopy` : validation des pointeurs venus de l'espace utilisateur | frontière |
| K11 | Chargement d'`init` (ELF minimal) et placement aléatoire de son espace | il n'y a personne d'autre au démarrage |
| K12 | **`IoPort`** (V10) : accorder une plage de ports par la carte d'E/S du TSS | seul l'anneau 0 écrit le TSS — l'objet ne fait que **permettre**, il ne touche aucun périphérique |
| K13 | Journal série minimal (panique, lignes d'état) | dernier recours quand rien d'autre ne marche |

**Hors du noyau, définitivement** : tout pilote (y compris clavier, écran,
série en usage normal), PCI, AML et gestion d'énergie, systèmes de
fichiers, générateur d'aléa au-delà du placement d'`init` (CE décision 8),
réseau, cryptographie, texte et polices, politique, comptes, journal du
système, appels aux runtime services d'UEFI.

## 5. L'exception de Galet : borner le risque

Galet s'exécute avant le noyau, en anneau 0, avec les services de
démarrage d'UEFI : il ne peut être ni en espace utilisateur ni en bac à
sable. Il faut donc le **borner** :

| Levier | Aujourd'hui | Proposé |
|---|---|---|
| **Taille** | `galet.efi` 86 016 octets en version (mesuré le 2026-12-11 dans `target/x86_64-unknown-uefi/release`) ; ≈ 1 940 lignes dans `boot/src`, ≈ 3 650 dans `lib/bootmenu/src` (tests compris) ; dépendance tierce : crate `uefi` 0.42 | plafond **256 Kio** binaire, interface Jaspe comprise (03 §3) ; un test de `xtask` qui échoue au-delà |
| **Entrées traitées** | variables `BootOrder` / `Boot####` (inscriptibles par tout système installé : **hostiles**), chemins de périphérique, `kernel.elf` et `boot.img` lus sur la partition EFI (inscriptible par tout système : **hostiles**), touches, mode GOP | inchangé + **aucune** autre entrée : pas de police, d'image, de thème ni de configuration lus sur le disque (03) ; lecteurs purs dans `galet-bootmenu` / `basalte-elf`, fuzzés et sous Miri (déjà pour le menu) |
| **Ordre vérifier → analyser** | l'ELF est analysé tel que lu | une fois la signature en place : vérifier `kernel.elf` et `boot.img` **avant** toute analyse ELF |
| **Signature** | aucune (CE : « le chargeur n'est pas signé ») | (a) Galet lui-même signé pour Secure Boot (clés du propriétaire de la machine, ou shim) ; (b) Galet vérifie `kernel.elf` + `boot.img` par une signature hybride Ed25519 + SLH-DSA (même choix que GÉ D16), clé publique compilée dans Galet ; refus sinon (sauf mode développeur explicite, affiché) |
| **Mesure** | aucune par Galet ; le micrologiciel mesure Galet en PCR 4 (CE 6.3) | Galet étend **PCR 4** (registre UAPI.7 : « binaires chargés par le chargeur » [S1]) avec l'empreinte de `kernel.elf` et de `boot.img` par `EFI_TCG2_PROTOCOL` avant de leur passer la main ; `accountd` scelle au TPM sous PCR 4 + 7 (01 §6.4) ; journal d'événements transmis dans `BootInfo` |
| **Ce qui sort de Galet** | `BootInfo` (protocole défini par Basalte) | inchangé ; le noyau revérifie ce qu'il reçoit (déjà : chevauchements de l'image, tables) |
| **Durée de vie** | jusqu'à `ExitBootServices` | inchangé : rien de Galet ne reste après le saut (mémoire `Loader` rendue ou passée) |

Jalons proposés : plafond de taille et « aucune entrée de plus » dès
Galet 0.2 (03) ; mesure TPM et signature au jalon « démarrage vérifié »
(après l'étape 7, avec le matériel réel ; sous QEMU, `swtpm` le permet
avant). Tant qu'ils manquent, le risque *evil maid* est affiché (01 §15.2).

## 6. Recommandations, dans l'ordre

1. **Retenir le jalon 2.5 (IOMMU)** : sans lui, la règle 3 n'est pas tenue
   pour les pilotes.
2. **Couper la console en `console` + `vt`** (V4) avant que la connexion
   (3.8) ne passe par elle.
3. Ajouter `IoPort` (K12) et le service `power` (V10) ; arrêt ordonné à
   l'étape 3.
4. `init` qui abandonne ce qu'il a donné (V2) ; texte des invites hors de
   `locale` (V8) ; débit de `logd` par étiquette (V9).
5. Serveur de macros procédurales à part (V11) : exigence à transmettre à
   Pyrite.
6. Démarrage vérifié et mesuré (§5) avant tout scellement TPM.

## Sources

- [S1] UAPI Group, *UAPI.7 Linux TPM PCR Registry* (PCR 4 : chargeur et binaires qu'il charge ; PCR 7 : état de Secure Boot) — https://uapi-group.org/specifications/specs/linux_tpm_pcr_registry/
- [S2] ArchWiki, *Trusted Platform Module* — https://wiki.archlinux.org/title/Trusted_Platform_Module
- Documents internes cités par abréviation (CE, É2, É3, É6, É7, B3.x, AR, GÉ) ; mesure de taille de Galet : taille de `target/x86_64-unknown-uefi/release/galet.efi` dans l'arbre de Galet, 2026-12-11.
- Quotas « prop. » : non sourcés, à mesurer.
