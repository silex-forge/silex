# Silex — spécifications des étapes 2 à 7

Date : 2026-12-07 · Statut : approuvé le 2026-12-08 · Conception
d'ensemble (qui fait foi) :
[`2026-12-07-silex-os-design.md`](2026-12-07-silex-os-design.md) ·
Charte visuelle : dépôt Jaspe, `design/charte.md`

> **Depuis le découpage (2026-12-09).** Les étapes 2, 3, 6 et 7 sont
> décrites ici ; les étapes 4 et 5 sont parties dans le dépôt Pyrite
> (https://github.com/silex-forge/pyrite, `docs/design/`), dont la version fait
> foi (les fichiers de ce dossier qui portent leur nom ne sont plus que
> des renvois) ; la charte du bureau et les jetons sont dans le dépôt
> Jaspe (https://github.com/silex-forge/jaspe, `design/`). Les colonnes
> « Versions » ci-dessous datent du dépôt unique : les jalons (N.M) sont
> le repère commun, chaque projet a sa propre version. Les ajouts au
> noyau (§ 7, N1 à N19) sont suivis avec les autres attentes dans
> [`../exigences-entre-projets.md`](../exigences-entre-projets.md) ; les
> plans de l'étape 2 sont dans
> [`../plans/etape-2/`](../plans/etape-2/00-decoupage.md), avec
> [`etape-2-ecarts-noyau.md`](etape-2-ecarts-noyau.md) et
> [`etape-2-questions.md`](etape-2-questions.md).
>
> **Amendé le 2026-12-11.** Jalon IOMMU 2.5 adopté : les plages de
> versions ci-dessous sont décalées d'une mineure à partir de l'étape 2.
> L'étape 3 a ses plans proposés dans
> [`../plans/etape-3/`](../plans/etape-3/00-decoupage.md) (avec
> [`etape-3-ecarts.md`](etape-3-ecarts.md),
> [`etape-3-questions.md`](etape-3-questions.md),
> [`etape-3-modele-de-menace.md`](etape-3-modele-de-menace.md),
> [`etape-3-ardoise.md`](etape-3-ardoise.md),
> [`etape-3-rustty.md`](etape-3-rustty.md)) ; son système de fichiers
> est le projet Ardoise, son terminal rustty, et les pilotes de l'étape 2
> iront dans le projet Quartz.
>
> **Exigences du 2026-12-11** (décidées) : synthèse
> [`exigences-2026-12-11.md`](exigences-2026-12-11.md) ; détail :
> [`comptes-et-connexion.md`](comptes-et-connexion.md),
> [`tout-en-espace-utilisateur.md`](tout-en-espace-utilisateur.md)
> (principe P1 de la conception d'ensemble),
> [`galet-sur-jaspe.md`](galet-sur-jaspe.md),
> [`effets-visuels.md`](effets-visuels.md). Jalons nouveaux 3.8, 3.9 et
> 6.5 ; plages de versions ci-dessous renumérotées en conséquence.

Ces documents précisent les étapes qui suivent le noyau, assez pour
qu'on en tire les plans des jalons sans revenir demander une décision.
Ils sont écrits selon les **priorités du propriétaire, dans l'ordre :
sécurité, performance, légèreté, qualité, stabilité, beauté** ; quand
deux s'opposent, la première l'emporte et la décision le dit.

## 1. Documents

| Étape | Document | Ce qu'on voit à la fin | Versions |
|---|---|---|---|
| 2 | [`2026-12-07-silex-etape-2-pilotes.md`](2026-12-07-silex-etape-2-pilotes.md) — bus PCI, modèle de pilote, virtio (`blk`, `gpu`, `input`), gestionnaire de périphériques, protocoles | une image à l'écran, clavier et tablette lus, disque lu et écrit | 0.9.0 – 0.15.0 |
| 3 | [`2026-12-07-silex-etape-3-fichiers-terminal.md`](2026-12-07-silex-etape-3-fichiers-terminal.md) — `rt`, chargeur, GPT, système de fichiers (Ardoise, ex-silexfs), service de fichiers, bac à sable, console, terminal, shell, autorisations et quotas (forme texte), localisation | un shell qui lit et écrit des fichiers, en français ou en anglais | 0.16.0 – 0.24.0 |
| 4 | [`2026-12-07-silex-etape-4-bibliotheque-standard.md`](2026-12-07-silex-etape-4-bibliotheque-standard.md) — `std` pour `x86_64-unknown-silex` | un programme Rust ordinaire tourne sur Silex | 0.25.0 – 0.29.0 |
| 5 | [`2026-12-07-silex-etape-5-compilateur.md`](2026-12-07-silex-etape-5-compilateur.md) — `rustc` + Cranelift + `wild`, `cargo`, outils, « Silex construit Silex » | Silex se construit lui-même | 0.30.0 – 0.36.0 |
| 6 | [`2026-12-07-silex-etape-6-bureau.md`](2026-12-07-silex-etape-6-bureau.md) — compositeur, protocole des fenêtres, boîte à outils, session, bureau, autorisations graphiques, pare-feu (interface), fichiers, terminal | on démarre sur le bureau | 0.37.0 – 0.45.0 |
| 7 | [`2026-12-07-silex-etape-7-reseau-parefeu.md`](2026-12-07-silex-etape-7-reseau-parefeu.md) — `virtio-net`, pile `smoltcp`, prises par capacités, pare-feu, DNS, SSH | on se connecte en SSH depuis l'hôte | 0.46.0 – 0.53.0 |

~~Le jalon N.M donne une version mineure qui suit la précédente sans trou
(l'étape 1 finit à 0.8.0).~~ Remplacé le 2026-12-11 (décision du
contrôleur) : la version de Silex est **découplée des jalons** ; la
colonne « Versions » n'est plus qu'un repère (table de correspondance :
[conception d'ensemble](2026-12-07-silex-os-design.md) §5). Dossiers de
l'après-midi du 2026-12-11 : [placement des pilotes](placement-des-pilotes.md),
[coffre de mots de passe](coffre-de-mots-de-passe.md), [Géode : mise à
jour et magasin](geode-mise-a-jour-et-magasin.md), réunis par la
[synthèse](exigences-2026-12-11b.md).

## 2. Ordre des étapes : bibliothèque standard, compilateur, bureau

### 2.1 Nouvelle numérotation

L'ancienne étape 6 (« bibliothèque standard, puis `rustc` ») est coupée
en deux et passe avant le bureau et le réseau, par décision du
propriétaire.

| Ancienne étape (conception d'ensemble, section 5) | Nouvelle étape |
|---|---|
| 1 Noyau | 1 |
| 2 PCI + pilotes virtio | 2 (sans `virtio-net`, déplacé en 7) |
| 3 Fichiers, terminal | 3 |
| 6, première partie : bibliothèque standard (« 6a ») | **4** |
| 6, seconde partie : `rustc` sur Silex (« 6b ») | **5** |
| 4 Compositeur, bureau | **6** |
| 5 Réseau, SSH | **7** |

La section 5 de la conception d'ensemble suit cette numérotation depuis
son amendement du 2026-12-08.

### 2.2 Ce que chaque partie demande

- **4 (ex-6a), bibliothèque standard** : une cible nouvelle ; `std` posée
  sur `rt` (fichiers par l'espace de noms du processus, processus par
  `silex-spawn`, fils, TLS, attente par adresse, temps, environnement ;
  réseau en `Unsupported` jusqu'à 7) ; route de construction : **chaîne
  d'outils reconstruite depuis la stable épinglée** par `x.py`, *nightly*
  et `-Zbuild-std` permis seulement dans la boucle rapide de `std` (règle
  « stable » amendée, section 4).
- **5 (ex-6b), compilateur** : `rustc` hébergé avec Cranelift, `wild`,
  macros procédurales (chargeur dynamique `rt::dl`), `cargo` hors ligne
  (repli `sbuild`), 8 Gio de mémoire, assembleur `silex-as`, conversion
  `silex-pe` ; étude de faisabilité en premier jalon, replis décidés
  d'avance.
- Toutes deux demandent l'étape 3 (fichiers, terminal texte) et **pas le
  bureau**.

### 2.3 Les deux ordres candidats et la décision

| Ordre | Conséquences |
|---|---|
| **A. 1, 2, 3, 4, 5, 6, 7** (std, compilateur, puis bureau) | Silex se construit lui-même avant d'avoir un bureau ; le bureau est développé **sur Silex**, dans le terminal texte, avec `std` ; le bureau attend la partie la moins prévisible (le compilateur) |
| B. 1, 2, 3, 4, 6, 7, 5 (std, bureau, réseau, compilateur) | le bureau arrive plus tôt, écrit avec `std` mais par compilation croisée ; le compilateur, plus risqué, vient en dernier |

Recommandation commune aux deux : la bibliothèque standard juste après
l'étape 3, pour que la boîte à outils et les applications s'écrivent sur
`std` plutôt que sur un environnement restreint. **Décision du
propriétaire : A.** Coût si c'est faux : le bureau attend le compilateur ;
parade : l'étude de faisabilité 5.1 a un repli préparé — si `rustc` ne
peut pas tourner sur Silex sans couche POSIX, B est **proposé au
propriétaire**, qui seul change l'ordre des étapes ; B ne demande aucun
changement de code (les mêmes sources se compilent depuis l'hôte).

### 2.4 Conséquences pour l'étape 2

Le chemin du compilateur demande le disque, une console texte sur le
tampon d'écran et le clavier. **L'étape 2 garde tout son contenu** (chemin
2D complet de `virtio-gpu`, curseur, tablette) : la console en utilise
l'essentiel, et un pilote ne se scinde pas entre deux étapes séparées par
le compilateur (étape 2, section 1).

## 3. Système minimal viable

**Le système minimal viable est le moment où Silex a un compilateur
Rust : la fin de l'étape 5 (version 0.33.0)**, prouvée par « Silex
construit Silex » (le noyau, le chargeur et tout l'espace utilisateur,
construits sur Silex, démarrent) et par la reproductibilité entre l'hôte
et Silex.

- Étapes 2 à 4 : développées sur l'hôte par **compilation croisée**,
  testées sous QEMU.
- Étape 5 : le basculement ; étapes 6 et 7 : **développées sur Silex**
  (éditeur `edit`, `cargo`, `xtask` sur Silex), construites et prouvées
  aussi sur l'hôte par la porte de qualité locale (`cargo xtask check`,
  section 8).
- **Mêmes sources** pour `rt`, `std`, la boîte à outils, les services et
  les applications, qu'on les construise sur l'hôte aujourd'hui ou sur
  Silex : aucune étape de construction propre à l'hôte en dehors de
  celles de `xtask`, qui est en Rust pur.

Étapes de `xtask` et où elles tournent :

| Étape de `xtask` | Sur l'hôte | Sur Silex (à partir de l'étape 5) |
|---|---|---|
| construction (`cargo build` des cibles `none`, `uefi`, `silex`) | oui | oui (`cargo` ou `sbuild`, Cranelift) |
| rastérisation des icônes IconPark (atlas) | oui | oui (Rust pur, sans dépendance) |
| compilation des catalogues (FTL → binaire), pseudo-langue, extraction du sous-ensemble CLDR, dispositions de clavier, jetons du thème | oui | oui |
| conversion ELF → PE du chargeur (`silex-pe`) | oui | oui |
| image du disque de données (Ardoise : `disk build/ls/get/put/check`) | oui | oui |
| arborescence de démarrage | oui | oui (écrite dans `/exchange/boot`) |
| lancement de QEMU, scénarios, captures `screendump`, injection d'entrées, mesures | **oui** | non : QEMU ne tourne pas dans Silex ; ce qu'il faudrait : un hyperviseur sur Silex — hors feuille de route |
| dossier vvfat de la partition de démarrage, OVMF | **oui** | non (propres à QEMU) |
| porte de qualité complète (`cargo xtask check`), versions livrées (LLVM) | **oui** | non (décision 7.4 de l'étape 5, révisable sur mesure) |

## 4. Décisions transversales à vérifier en premier

| Décision | Où | Raison | Coût si c'est faux |
|---|---|---|---|
| Ordre 1, 2, 3, 4 (std), 5 (compilateur), 6 (bureau), 7 (réseau) | 2 | le système se prouve en se servant de lui-même ; le bureau s'écrit sur `std` | le bureau attend le compilateur ; repli B décidé |
| Chaîne d'outils reconstruite depuis la stable épinglée + correctifs ; *nightly* seulement pour Miri et la boucle rapide de `std` | étape 4, 9 | rien de *nightly* n'est livré ; l'étape 5 exige de toute façon cette construction | **amende la règle « stable seulement »** : le code du projet reste sur la stable ; la chaîne de la cible Silex est une stable reconstruite et corrigée |
| Versions livrées construites sur l'hôte avec LLVM ; images Cranelift construites sur Silex = preuves | étape 5, 7.4 | performance (priorité 2) ; sans recul de sécurité : les deux chaînes compilent les mêmes sources | deux chaînes à tenir ; bascule mécanique si Cranelift reste à < 10 % |
| Pas d'`async` dans `rt` ni dans les services : fils + boucles d'événements | étape 3, 4.1 et 4.6 | le parallélisme vient des fils ; légèreté, qualité | **amende 4.5 de la conception d'ensemble** ; les enchaînements longs s'écrivent en états |
| Règle d'attente vers le bas, pas de réponse différée ; réponse par le fil qui a reçu (N19) | étape 2, 7.4 ; étape 3, 4.6 | pas d'interblocage entre services ; aucun chemin de réponse égaré | les services ne « gardent » pas un appel en attente d'un événement venu d'en haut |
| Un pilote par processus ; `devmgr` programme MSI-X ; arène DMA de 16 Mio | étape 2 | moindre privilège ; un pilote ne choisit pas ses interruptions | sans IOMMU, un pilote compromis lit toute la mémoire par DMA (limite connue de la conception d'ensemble, 4.6) |
| `virtio-net` déplacé de l'étape 2 à l'étape 7 | étape 2, 2 | aucun client avant la pile (légèreté) | aucun |
| Ardoise (ex-silexfs, projet à part depuis le 2026-12-11), format à nous, copie sur écriture ; échange avec l'hôte par `xtask disk`, machine arrêtée | étape 3, 8 | cohérence après coupure par construction, code court, aucun héritage | pas de montage du disque sur l'hôte ; outils à entretenir |
| Étiquettes sans état du service de fichiers ; révocation par le noyau (N15) | étape 3, 9 et 13 | relance de `fs` transparente ; révocation sans septième objet | 16 bits de numéro d'autorisation |
| Aucune autorité ambiante : chaque application reçoit exactement `config`, `cache`, `data` ; le reste par le sélecteur | étape 3, 9.6 ; étape 6, 9 | bac à sable par construction | les programmes qui supposent `/home` échouent |
| Espace de noms par processus (préfixe → capacité), environnement sans autorité | étape 3, 4.3 ; étape 4 | les chemins de `std` marchent sans racine globale | un outil doit nommer ce qu'il passe à ses enfants |
| Autorisations : courtier `permd`, invites infalsifiables du compositeur, rien d'accordé à l'installation, révocation = destruction | étape 3, 13 ; étape 6, 9 | sécurité visible et vérifiable | fatigue des invites (bornée par 9.8 de l'étape 6) |
| Pare-feu = politique portée par chaque capacité réseau + politique système dans `fwd` | étape 3, 13.7 ; étape 6, 9.9 ; étape 7 | une règle est une autorité non donnée | ne dit que ce que `NetPolicy` sait exprimer |
| Boîte à outils à nous, mode immédiat, rendu par le processeur (GPU plus tard), logique `no_std` + liaison `std` ; aucun code ni aucune dépendance d'une autre boîte à outils | étape 6, 7 | rien d'inutile ; tout se teste sur l'hôte | tout le travail est à nous (widgets de la charte, 13.3) |
| Icônes IconPark multicolores (encre + trois couleurs du schéma) rastérisées à la construction en un masque par emplacement de couleur, teintées à l'affichage | étape 6, 7.7 | changement de schéma de couleurs sans atlas, teinte exacte | 5 tailles seulement (16, 24, 32, 48, 64), facteur d'échelle 1 à l'étape 6 |
| Quotas par application : mémoire, nombre de processeurs, part de processeur, espace disque (`config`, `cache`, `data`), débit réseau | étape 3, 13 ; étape 6, 9 ; étape 7 | une application bornée ne gêne pas les autres | réglages de plus à montrer |
| Localisation de bout en bout (catalogues Fluent réduits, français de référence, anglais complet) | étape 3, 14 ; étape 6, 7.9 | tout le système est localisable dès le départ | un traducteur limité au sous-ensemble |
| Multi-fil partout où c'est possible (5) | toutes | performance sur plusieurs cœurs sans état partagé inutile | plus d'état partagé à prouver ; parades en 5 |
| Pile réseau `smoltcp` à un seul fil propriétaire ; fils de bord par file | étape 7, 6 | **la sécurité l'emporte sur la performance** : pile éprouvée, pas d'état TCP partagé | débit borné par un cœur ; éclats de connexions sur mesure seulement |
| Attente par adresse (*futex*) dans le noyau (N18) | étape 3, 15 ; étape 4, 6 | performance (aucun appel système sans contention) ; variante de `std` la plus éprouvée | un ajout du noyau de plus |
| **Principe P1** : tout hors Basalte est confiné en espace utilisateur ; liste fermée de ce que Basalte garde (P1.1 à P1.13, P1.14 écran de panique ajouté le même jour) ; exception bornée de Galet (320 Kio depuis le 2026-12-11, aucune entrée de plus) ; violations inscrites avec leur jalon (décidé le 2026-12-11) | CE §2 ; [`tout-en-espace-utilisateur.md`](tout-en-espace-utilisateur.md) | exigence du propriétaire ; sécurité | `IoPort` au noyau, `power`, `sysupdate`, console scindée, serveur de macros à part |
| Jalon IOMMU 2.5 (VT-d sous QEMU) : DMA confinée par fonction, interruptions remappées (décidé le 2026-12-11) | étape 2, 18 ; [`../plans/etape-2/jalon-2.5-iommu.md`](../plans/etape-2/jalon-2.5-iommu.md) | P1 (V1) : un pilote compromis n'écrit plus toute la mémoire | ≈ 2 000 lignes ; versions décalées d'une mineure |
| Pilotes dans un projet à eux, **Quartz**, créé à l'ouverture de l'étape 2 ; `silex-spawn` et `rt` minimal dès 2.3, restés dans Silex (décidé le 2026-12-11) | étape 2 ; [`../plans/etape-2/00-decoupage.md`](../plans/etape-2/00-decoupage.md) | un dépôt par sujet ; le lanceur sert les pilotes avant l'étape 3 | noms de crates fixés à la création de Quartz |
| Système de fichiers = projet **Ardoise** (ses plans font foi pour le format et le cœur) ; terminal = **rustty** (cœur `rustty-vt-core`) ; `permd` (3.6) avant l'interpréteur (3.7) ; lots atomiques, `rename` qui remplace, création exclusive (décidé le 2026-12-11) | étape 3 ; [`../plans/etape-3/00-decoupage.md`](../plans/etape-3/00-decoupage.md) | ne pas réécrire ce qui existe ; aucun programme lancé hors du bac à sable | trois dépôts à épingler (`ardoise.rev`, `rustty.rev`) |
| Comptes et sessions dans Silex (`accountd`, `sessiond`, « Cornaline » réservé) ; pas de super-utilisateur, approbation action par action ; identité = (utilisateur, application) ; `Ctrl+Alt+Suppr` avant tout mot de passe ; 15 caractères (8 avec TPM ou clé) ; jalons 3.8, 3.9, 6.5 (décidé le 2026-12-11) | CE §8 ; [`comptes-et-connexion.md`](comptes-et-connexion.md) | exigence du propriétaire ; aucune autorité ambiante | une saisie de mot de passe par action d'administration ; versions renumérotées |
| Chiffrement authentifié par utilisateur réservé dans le format v2 d'Ardoise (une étiquette de 16 octets par étendue) (décidé le 2026-12-11) | étape 3 (3.4, 3.9) | disque volé illisible ; `fs` compromis limité aux connectés | un lecteur v1 refuse tout volume chiffré |
| Transparence, flou, micro-effets 3D prévus pour une version future, calculés par le compositeur seul, jamais dans la couche système (décidé le 2026-12-11) ; **avec carte graphique seulement** : le rendu sur processeur n'en fait aucun, le premier bureau est sans effets (correction de l'utilisateur du 2026-12-11, 0.11.0) | étape 6 ; [`effets-visuels.md`](effets-visuels.md) | exigence du propriétaire ; sécurité du chemin de confiance | aucun sur processeur ; il faudra un pilote graphique accéléré sous IOMMU |
| Signatures Ed25519 seules chez Géode derrière une interface hybride, tant qu'aucune SLH-DSA Rust n'est auditée (écart provisoire assumé, décidé le 2026-12-11) | Géode D16 | pas de cryptographie non auditée | risque quantique de long terme non couvert d'ici là |
| **Pilotes hors du noyau** : P1 vaut pour tous les pilotes, liste fermée inchangée pour les pilotes, écran de panique d'abord proposé (entré en P1.14 le même jour, contrôleur) — **décidé par le propriétaire** le 2026-12-11 (« ok pilotes hors du noyau ») ; seuils K-A1 à K-A6 comme critères de mesure des jalons | CE §2 ; É2 §16 ; [`placement-des-pilotes.md`](placement-des-pilotes.md) | sécurité : rayon d'un pilote compromis borné, relance, base de confiance petite | ≈ 5,5 µs de traversées par petite lecture synchrone (interruption estimée) ; rattrapé par chemins rapides, réversible dans le sens « rapprocher » |
| Anneaux partagés et lots **dès la conception** des pilotes de stockage (`silex-proto-block` 1.0, 2.3) et de réseau (`silex-proto-net` 1.0, 7.1) (décidé par le contrôleur le 2026-12-11) | É2 §9.2 ; plan 2.3 ; É7 §11 | 1 M d'E/S/s : ≈ 0,17 cœur de traversées au lieu de ≈ 5,5 (estimé) | une méthode et un format d'entrée de plus dès 1.0 ; `silex-ring` avance à 2.3 |
| Coffre de mots de passe `vaultd` : aucune application ne lit le coffre, remplissage accordé dans la couche système, secret remis une fois et lié à l'identité ou à l'origine, clé issue de la session effacée au verrouillage, mot de passe redemandé pour révéler, copier, exporter, presse-papiers coupé par défaut, agent SSH en 7.7 ; projet **Obsidienne** (décidé par le contrôleur le 2026-12-11) | É6 §5.7–5.9 ; [`coffre-de-mots-de-passe.md`](coffre-de-mots-de-passe.md) | sécurité : une application compromise n'obtient que les secrets liés à elle, avec l'accord de l'utilisateur | une application à qui l'on remplit un secret le connaît (limite écrite) ; un dépôt de plus |
| **Géode met à jour le système** : A/B sur l'ESP en fichiers préalloués, bloc de contrôle à essais lu par Galet, confirmation par `init`, retour automatique, anti-retour ; dès l'étape 3 par clé USB ; magasin complété (décidé par le contrôleur le 2026-12-11) | CE §2 (V15) ; É3 §19 ; [`geode-mise-a-jour-et-magasin.md`](geode-mise-a-jour-et-magasin.md) | sans elle, aucun correctif de sécurité n'atteint le noyau | un bogue du bloc de contrôle rend la machine indémarrable : preuve sur l'hôte avec coupure à chaque octet |
| **TLS obligatoire** pour les téléchargements de Géode ; pile auditée à choisir (question ouverte) (décidé par le contrôleur le 2026-12-11) | É7 §2, §13 bis | vie privée : sans TLS, chaque application installée se lit sur le réseau | une pile TLS dans la base de confiance de Géode |
| **Version de Silex découplée des jalons** ; un jalon se désigne par son numéro ; table de correspondance des anciens numéros (décidé par le contrôleur le 2026-12-11) | CE §5 | un dépôt d'assemblage versionne chaque commit ; l'ancienne règle aurait heurté les mineures avant 3.1 | renvois des dépôts frères à lire par la table |
| Service `fs` : **code dans Ardoise** (format et cœur, A.4, A.5), **intégration dans Silex** (service, manifeste, scénarios, `blocksvc`) (confirmé par le contrôleur le 2026-12-11) | étape 3 (3.2 à 3.4, 3.9) | un dépôt par sujet ; Ardoise fait foi pour le format | deux dépôts touchent `fs` |
| **Crates cryptographiques sans audit publié acceptées** (`argon2`, `hkdf`, `sha2`, `zeroize`, `subtle` ; `chacha20poly1305` audité seulement en 0.3) : versions épinglées, vecteurs officiels, vérification croisée contre les implantations de référence, audit exigé avant toute 1.0 ; la règle « crates auditées » de CE §4.7 reformulée (décidé par le contrôleur le 2026-12-11, sur le constat d'Obsidienne) | CE §4.7 ; [`comptes-et-connexion.md`](comptes-et-connexion.md) §6.1 ; plans 3.8, 3.9 ; exigences CR-1 | sécurité : rien de mieux en Rust `no_std` ; les implantations auditées d'Argon2id sont en C | un défaut d'une crate n'est couvert que par les tests ; remplacer ne touche qu'un module |
| **Obsidienne 0.1.0** fait foi pour le coffre : jalons O.1 à O.7 (O.3 imports et TOTP inséré), interfaces X1 à X14 recopiées ici sous les numéros **O-X1 à O-X14** (X est le préfixe de Géode) (constaté en 0.10.3) | [`../exigences-entre-projets.md`](../exigences-entre-projets.md) §8.1 | un dépôt par sujet | renvois de Silex décalés d'un cran |
| **Principe P2 — aucune pagination sur disque** : ni échange, ni hibernation, ni vidage mémoire d'un service `secret` ; la mémoire manquante est refusée par les quotas (décidé par le contrôleur le 2026-12-11 ; O-X7) | CE §2 | une clé effacée au verrouillage ne survit sur aucun support | refus plus tôt sous pression mémoire ; une hibernation future rouvre le principe par écrit |
| **`rt::random` refuse sans entropie suffisante**, jamais de repli silencieux ; service `entropy` (RDRAND/RDSEED, gigue, `virtio-rng`, graine persistée) qui dit quand il est prêt (décidé par le contrôleur le 2026-12-11 ; ferme l'incohérence 17) | CE §2 (V14) ; [`../plans/etape-3/jalon-3.1-rt-lanceur.md`](../plans/etape-3/jalon-3.1-rt-lanceur.md) | une clé tirée d'un aléa faible est perdue sans que personne le voie | démarrage bloqué sur un matériel sans source (tranché au versement : une source matérielle est exigée) |
| **Écran de panique** dans la liste fermée de Basalte (P1.14) : texte seul, minimal, aucune entrée (décidé par le contrôleur le 2026-12-11) | CE §2 | une panique sans port série serait muette | quelques centaines de lignes de plus dans le noyau |
| Ressources `vault:fill` et `vault:ssh-sign` de `permd` dès 3.6 ; coffre renforcé à seconde phrase **retenu, facultatif**, clé de récupération facultative (décidé par le contrôleur le 2026-12-11) | plan 3.6 ; [`coffre-de-mots-de-passe.md`](coffre-de-mots-de-passe.md) §4.1 | O-X5 ; deux secrets pour qui le veut | seconde phrase oubliée sans clé de récupération : coffre perdu (dit à l'activation) |
| Pile TLS choisie par un **dossier de décision à l'ouverture de l'étape 7** (décidé par le contrôleur le 2026-12-11) | É7 §13 bis | candidats et audits auront changé d'ici là | aucun avant l'étape 7 : Géode reste hors ligne (clé USB) |
| **Galet plafonné à 320 Kio** ; **Rust seulement, aucune dépendance C** nulle part dans le système, contrôle automatique dans chaque dépôt (décidé par l'utilisateur le 2026-12-11 : « Galet à 320ko et bibli rust... pas de C ! ») | CE §2 (exception de Galet), §4.7 ; exigences NC-1 | sécurité : pas de code non sûr hors de la vue de Rust ; Galet 0.2.0 pèse 212 992 octets | une primitive sans implantation Rust mûre ne peut pas être prise ; la chaîne de l'hôte (LLVM, QEMU, OVMF) reste hors du contrôle (tranché au versement) |
| **Onyx, une seule couche cryptographique** pour Obsidienne, les comptes, Géode, Ardoise, TLS et SSH ; l'écart CR-1 porté par Onyx (décidé par l'utilisateur le 2026-12-11 : « Les bibli crypto serviront pour tout le système ») | CE §4.7, §8 ; exigences CR-1, ONX | une seule surface à relire et à auditer, une seule interface sûre | un défaut d'Onyx touche tout le système ; un dépôt de plus à épingler partout |
| **Un SVG par pierre**, source unique, rendus dérivés mécaniquement ; logo de Silex en regard de l'entrée dans Galet ; Obsidienne noire, plus d'éclats orange (décidé par l'utilisateur le 2026-12-11) — **en cours** | CE §8 | « on se sert du même de partout » | un outil de dérivation par cible (atlas de Galet, icônes de Jaspe, manuel, sites) |
| **Lanceur d'applications plein écran**, **sélecteur Alt-Tab**, **touche Silex** (la touche Super), **bouton-logo** de Jaspe dans le panneau ; raccourcis globaux jamais livrés aux applications ; liste et icônes par Géode (demandé par l'utilisateur le 2026-12-11) | É6 §5.6, §8.2, §17 | « comme dans macOS ou GNOME » ; chemin de confiance | icônes rastérisées à l'installation (tailles fixes) ; aperçus par le compositeur seul |
| **Aucun effet sur processeur** : transparence, flou, micro-effets 3D et animations seulement avec le rendu sur carte graphique, décrits d'ici là dans les interfaces ; premier bureau sans effets (correction de l'utilisateur du 2026-12-11) | [`effets-visuels.md`](effets-visuels.md) ; É6 | légèreté ; un seul rendu sur processeur, opaque et immédiat | l'effet 3D du lanceur attend un pilote graphique accéléré |
| **Noms de fichiers chiffrés réservés dans le format v2 d'Ardoise** (Q-3.9-1 répondue, décidé par le contrôleur le 2026-12-11) | plan 3.9 ; exigences AR-Q391 | un disque volé ne révèle pas les noms | longueur des noms à 32 octets près, tailles et forme de l'arbre restent visibles ; réservation non committée chez Ardoise au 2026-12-11 |

## 5. Règle transversale : multi-fil partout où c'est possible

Exigence du propriétaire. **Chaque brique modulaire du système est
multi-fil partout où elle peut l'être.** Chaque document a, pour chacun
de ses composants, un « Modèle d'exécution » (étape 2, 6.5 ; étape 3, 4.6
et 4.7 ; étape 4, 7 ; étape 5, 6 ; étape 6, 3.4 ; étape 7, 6) qui dit :
ses fils, l'état partagé et sa protection, ce qui reste séquentiel et
pourquoi, sa mise à l'échelle et son comportement sur un cœur, ses tests
de concurrence.

- **Préférence dans l'ordre** : pas de partage (état par fil ou par cœur,
  passage de messages) ; puis structures sans verrou **avec une
  obligation de preuve écrite** (ordre des opérations atomiques, vérifiée
  par l'explorateur d'entrelacements maison `basalte-interleave`, qui
  remplace `loom` — toute mention de `loom` dans les documents d'étape se
  lit ainsi : conception d'ensemble, 4.7, décision 9) ; les verrous
  en dernier, **avec leur ordre** écrit.
- **Séquentiel par choix** quand l'ordre est l'argument de correction ou
  de sécurité : décision d'autorisation (`permd`, `fwd`), attribution
  des capacités (`devmgr`, `session`), validation d'un lot d'Ardoise,
  routage des entrées et focus du compositeur, démarrage par `init`, pile
  TCP (`smoltcp`). La sécurité et le déterminisme l'emportent sur la
  performance.
- **Noyau** : fils par processus et files d'exécution par cœur (déjà
  prévus) ; en plus : stockage local aux fils (N17), attente par adresse
  privée au processus (N18), plusieurs fils en réception sur un
  `Endpoint` avec réponse par le fil receveur (N19), affinité (N14,
  exigée aussi par les quotas), interruptions dirigées vers un processeur
  (N3). Piles par fil avec page de garde : en espace utilisateur (`rt`),
  sans ajout.
- **`rt`** : `rt::thread`, primitives sur N18, réserve de fils par cœur
  avec vol de travail (files sous verrou court ; Chase-Lev écartée :
  faible gain à notre granularité, preuve coûteuse).
- **Quotas** : une réserve se dimensionne sur **le masque d'affinité et la
  part de processeur reçus**, jamais sur la machine :
  `n = max(1, min(|masque|, ⌈part × |masque|⌉))`. Une application
  multi-fil reste bornée par ses quotas de processeurs (N14) et de part
  (N13) ; `cargo -j` et `std::thread::available_parallelism` suivent la
  même formule.
- **Sécurité** : **aucun fil ne partage de mémoire au travers d'une
  frontière de confiance autrement que par une `Memory` explicite avec un
  protocole défini** ; tout ce qui est lu dans une mémoire partagée avec
  un autre processus est **copié avant d'être validé** (pas de
  vérification puis usage sur un tampon que le pair peut modifier) ; les
  fils d'un même processus sont un seul domaine de confiance.
- **Tests** : `basalte-interleave` (exhaustif, cohérence séquentielle et
  x86-TSO, chaque modèle accompagné d'une variante fausse qu'il doit
  rejeter) sur les crates pures qui contiennent de la
  concurrence (anneaux, réserve, primitives, caches à éclats, instantanés,
  journaux), Miri sur toutes les crates pures, scénarios de charge sous
  QEMU avec `-smp 1`, `-smp 4` et `-smp 8` ; les scénarios graphiques
  donnent **les mêmes sommes de contrôle** quel que soit le nombre de
  cœurs.

## 6. Localisation (transversale)

Tout le système est localisable dès l'étape 3 (étape 3, section 14 ;
étape 6, 7.9). En bref : toute chaîne vue par l'utilisateur vient d'un
catalogue (sous-ensemble de Fluent, clés stables, fonctions typées
générées : un identifiant manquant est une erreur de compilation) ; le
**français est la langue de référence**, l'**anglais est livré complet**
dès le premier jalon localisé (3.6) ; repli langue-région → langue →
anglais → français ; chaque erreur montrée est un couple (code stable,
message localisé) ; les lignes série de diagnostic, les noms de
commandes, les codes des protocoles et les sorties machine ne sont pas
traduits ; service `locale` (langue, formats régionaux, fuseau,
disposition du clavier séparée ; langue propre à une application ;
changement sans redémarrage) ; dispositions de clavier en données
(AZERTY et QWERTY dès 3.5, touches mortes, composition) ; formats
régionaux par un sous-ensemble de CLDR (< 64 Kio) ; boîte à outils
bidirectionnelle et miroir dès le départ, aucune mise en page qui suppose
la longueur d'un texte, pas de phrase par concaténation, crochets de
méthodes de saisie réservés ; textes des invites tirés du catalogue du
système, textes de l'application entre guillemets et attribués. Ajouter
une langue : traduire les catalogues, ajouter sa part de CLDR, une
disposition et une police si besoin — aucun code.

## 7. Ajouts demandés au noyau (pour les jalons 1.4 à 1.8)

| N° | Ajout | Demandé par | Jalon de l'étape 1 |
|---|---|---|---|
| N1 | Modes de cache de la mémoire des périphériques (`UC`, `WC`) par `memory_derive` | étape 2 | 1.4 |
| N2 | Arène DMA de 16 Mio à adresses physiques connues, droit `DMA`, `memory_physical` | étape 2 | 1.4 |
| N3 | Message MSI d'un `Interrupt` (`interrupt_msi_message`), interruption dirigée vers un processeur choisi | étape 2 (et fils par file, 5) | 1.4 (dirigée : 1.8) |
| N4 | Échéances absolues sur `receive`, `reply_receive`, `wait` | étape 2 | 1.6 |
| N5 | Heure réelle : UTC et TSC du même instant dans `BootInfo`, `clock_now(Monotonic \| Utc)` | étapes 2, 3 | 1.5 |
| N6 | Appel reçu puis orphelin → `PeerClosed` pour l'appelant | étape 2 | 1.6 |
| N7 | `handle_info` (type, droits, taille ; étiquette pour le détenteur de `RECEIVE`) | étapes 2, 3 | 1.4 |
| N8 | `process_grant` : préparer les poignées d'un enfant pas encore démarré (et `memory_map` dans ce processus) ; `process_kill` tue aussi les descendants vivants | étape 2 | 1.5 |
| N9 | Projections qui gardent leurs pages après destruction de la `Memory` | étape 2 | 1.4 |
| N10 | Tables ACPI en lecture seule pour `init` | étape 2 | 1.7 |
| N11 | Comptes de ressources (`process_status`, `system_stats`) | étape 3 | 1.4 / 1.5 |
| N12 | Étiquettes de 64 bits ; duplication étiquetée par le détenteur de `RECEIVE` ou de `MANAGE` | étapes 2, 3 | 1.4 |
| N13 | Budget de processeur par groupe | étape 3 | 1.5 |
| N14 | Affinité (`process_set_cpus`) | étape 3 (quotas, réserves de fils) | 1.8 |
| N15 | Révocation par étiquette (`endpoint_revoke`) | étape 3 | 1.6 |
| N16 | Priorité fixée par le créateur (bandes) | étape 3 | 1.5 |
| N17 | Stockage local aux fils : base `FS` à la création, `thread_set_tls`, sauvegarde de `FS_BASE` | étapes 3, 4 | 1.5 |
| N18 | Attente par adresse privée au processus (`futex_wait`, `futex_wake`) | étapes 3, 4 | 1.5 |
| N19 | Plusieurs fils en réception sur un `Endpoint`, réponse par le fil receveur | étape 3 (services multi-fils) | 1.6 |
| N20 | Objet `IoPort` : plage de ports permise par la carte d'E/S du TSS, donnée au seul service `power` (proposé le 2026-12-11, principe P1) | comptes, arrêt ordonné (étape 3) | à fixer (après 1.8) |

Les étapes 5, 6 et 7 n'ajoutent rien (N20 vient du principe P1, pas d'une étape). L'état de chacun, vérifié dans Basalte, est dans [`../exigences-entre-projets.md`](../exigences-entre-projets.md). Limites assumées : battement de
10 ms pour les échéances (une minuterie ponctuelle amenderait 1.3 si une
mesure l'exige). L'étape 5 demande 8 Gio de mémoire physique — tenus
depuis 0.2.13 (scénario `big-memory`) — et des espaces d'adressage de
plusieurs Gio par processus, à vérifier au jalon 1.5.

## 8. Publication et règles permanentes

- **Rien n'est poussé sur GitHub avant que le bureau fonctionne** (fin du
  jalon 6.9, numéroté 6.8 avant le 2026-12-11). Jusque-là, chaque jalon et chaque commit donnent une
  **version locale** : version SemVer dans tous les manifestes (sans lien avec le numéro de jalon depuis le 2026-12-11, CE §5), entrée du
  CHANGELOG, manuel à jour, et la **porte de qualité est locale** :
  `cargo xtask check` vert depuis la racine (formatage, clippy, tests
  hôte, Miri, scénarios QEMU). Pas de poussée, d'étiquette publiée, de
  version GitHub ni de mise à jour des sites vitrines comme obligation
  d'un jalon avant ce point. Une fois le bureau fonctionnel (fin de 6.9,
  puis étape 7), les règles de publication de la conception d'ensemble
  (section 8) s'appliquent.
- Noyau sans aucune dépendance tierce ; en espace utilisateur, crates
  tierces sous licence permissive seulement (MIT, Apache-2.0, BSD, ISC,
  Zlib, 0BSD, Unicode-3.0 ; rien de GPL, LGPL, MPL ni d'inconnu), chacune
  listée dans `docs/dependencies.md` avec son état d'audit (les crates
  cryptographiques sans audit publié sont un écart assumé, CE §4.7). Ressources tierces
  (icônes IconPark, polices) : même règle, licence jointe.
- Documents en français avec les accents ; aucune mention des outils qui
  ont servi à rédiger, ni dans les documents, ni dans le code, ni dans
  l'historique.
