# C — Géode : mise à jour et magasin, ce qui manque

> **Statut : principes décidés, détail en proposition.** Décidé le
> 2026-12-11 (contrôleur, sur la demande du propriétaire ; voir la
> [synthèse](exigences-2026-12-11b.md)) : **Géode porte la mise à jour du
> système** (paire A/B sur l'ESP en fichiers préalloués, bloc de contrôle à
> essais lu par Galet, confirmation par `init`, retour automatique,
> anti-retour ; dès l'étape 3, par clé USB) ; le magasin est complété
> (§2, §4) ; **TLS est obligatoire** pour les téléchargements de Géode
> (le non-objectif d'É7 est corrigé ; le choix d'une pile TLS auditée est
> une question ouverte, É7) ; le défaut du ramasse-miettes (D14, M5) est
> inscrit dans les [exigences entre projets](../exigences-entre-projets.md).
> Le reste (crates, interfaces, renumérotation des jalons de Géode) est une
> **proposition** adressée au dépôt Géode, qui en décide. Écrit le
> 2026-12-11, versé dans le dépôt Silex le même jour.
>
> Demande d'origine : « Ajoute une brique pour la maj et
> magasin d'appli au sein de geode. » Lu d'abord : `geode/README.md` (0.4.1),
> `docs/design/conception.md` (D1 à D41), `docs/design/questions-ouvertes.md`
> (Q1 à Q18), `docs/plans/g1` à `g10`. Ce document **ne refait pas** ce qui y
> est ; il ajoute ce qui manque et dit où (chemins relatifs au dépôt Géode).
>
> Abréviations : « É3, É7 » = documents d'étape de ce dossier ; « 01 », « 02 » = [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md) ; « A », « B » = [placement des pilotes](placement-des-pilotes.md), [coffre de mots de passe](coffre-de-mots-de-passe.md) ; « GÉ », D*n*, Q*n*, G.*n* = conception, décisions, questions et jalons du dépôt Géode.

## 0. Ce que Géode a déjà (ne pas refaire)

| Sujet | Déjà décidé | Où |
|---|---|---|
| Mise à jour atomique par pointeur, aucun script | D8 | G.6 |
| Retour à la version précédente (une seule, à la demande) | D13 | G.6 |
| Ramasse-miettes par marquage | D14 | G.6 |
| Différentiel au niveau du cristal ; découpage plus fin reporté | D15, Q5 | G.6 |
| Signatures hybrides, rôles TUF, rotation, éditeurs délégués | D16 à D19 | G.3 |
| Anti-mélange, anti-retour, anti-gel, mode hors ligne explicite, données sans fin | D20 à D23 | G.3 |
| Journal de transparence, reproductibilité | D24, D25 | G.4, G.8 |
| Dépôts multiples épinglés, applications non signées jamais « installées » | D26 à D28 | G.3, G.5 |
| Dépôt statique, index de recherche **local** signé, captures à l'ouverture | D29 à D32 | G.5, G.9 |
| Consentement à l'installation (plafond) et à la mise à jour **plus large** (différence seule) ; plus étroite : révocation | D35, D36 | G.7, G.9 |
| Magasin graphique, invite du compositeur, Réglages › Applications | G.9 | G.9 |
| Téléchargements, vérification périodique, mises à jour automatiques | G.10, Q12 | G.10 |
| Mise à jour du système | **non-objectif** en 0.x ; Q3 : « décider après l'étape 7 » | §1.4 |

## 1. Ce qui manque, en bref

| # | Manque | Gravité |
|---|---|---|
| M1 | **Mise à jour du système** (Basalte, Galet, services, pilotes) : rien ne l'écrit ni ne la vérifie (02, V15) | **haute** : sans elle, aucun correctif de sécurité n'arrive au noyau |
| M2 | Plusieurs **utilisateurs** (01) : D35/D36 supposent un seul consentant ; installer « pour moi » ou « pour tous » | haute |
| M3 | **Canaux** (stable, essai) : « canal principal » est nommé (D25, D31) sans modèle | moyenne |
| M4 | **Politique** de mise à jour par application (automatique / me prévenir / manuelle), créneaux, application **en cours d'exécution** | moyenne |
| M5 | Cristaux d'une instance **en cours d'exécution** absents des racines du ramasse-miettes (D14 ne marque que `current` et `previous`) | moyenne (bogue latent) |
| M6 | **Avis de confiance** dans la fiche (qui a signé, depuis quand, reproductible ?) : les données existent (D19, D24, D25), pas leur présentation | moyenne |
| M7 | **Vie privée réseau** : sans TLS (non-objectif d'É7, Q2), un observateur voit chaque cristal téléchargé, donc chaque application installée ; la fréquence de vérification identifie la machine | **haute** pour la promesse « le serveur apprend le moins possible » |
| M8 | **Miroirs** déclarés et **export hors ligne** d'un sous-ensemble (clé USB pour une machine sans réseau) | basse |
| M9 | **Quota** du magasin de cristaux et du dossier de transit | basse |

---

## 2. (a) Mise à jour des applications

### 2.1 Canaux (M3)

- Un canal = une **délégation** de `targets` par éditeur : `publisher/<nom>/<canal>`
  (`stable`, `essai`). La fiche porte `channel`. Le client suit **un** canal par
  application (défaut `stable`).
- Passer d'`essai` à `stable` ne **redescend jamais** (D21 : numéro de
  publication monotone) : l'application reste sur sa version jusqu'à ce que
  `stable` la dépasse ; l'écran le dit.
- Le système (§3) a ses canaux : `system/stable`, `system/essai`.

### 2.2 Politique, créneaux, application ouverte (M4, M5)

```rust
pub enum UpdatePolicy { Automatic, Notify, Manual }          // par application, défaut selon Q12
pub struct Window { pub on_idle: bool, pub not_metered: bool, pub min_battery_pct: u8 }
pub enum Widening { Same, Narrower(DeclDiff), Wider(DeclDiff) } // D36, calculé par geode-store-core

pub fn plan_updates(
    installed: &[Installed], snapshot: &VerifiedSnapshot,
    policy: &PolicyTable, window: &Window, now: TrustedTime,
) -> Vec<PlannedUpdate>; // Wider(_) jamais en Automatic
```

- **Application ouverte** : la bascule du pointeur (D8) se fait tout de suite ;
  l'instance en cours garde ses `Memory` scellées (N9) ; la nouvelle version
  sert au **prochain lancement** ; notification « redémarrer l'application pour
  finir la mise à jour ».
- **M5, correction de D14** : les fiches des **instances en cours** (connues de
  `geode-store`, qui a servi leurs cristaux) sont des **racines** du marquage.
  Sans cela, deux mises à jour pendant qu'une application tourne peuvent ramasser
  des cristaux qu'elle lira à la prochaine faute de page (D5 vérifie à la
  lecture).
- **Démarrage raté** d'une nouvelle version (fin anormale trois fois dans la
  première minute) : notification « revenir à la version précédente ? » —
  jamais automatique (D13).

### 2.3 Différentiels

D15 suffit en 0.x. **Critère pour Q5** : si, au jalon réseau, la médiane des
octets téléchargés par mise à jour dépasse 50 % de la taille de l'application
sur les dix applications du dépôt officiel, découpage par contenu (FastCDC) des
cristaux de plus de 1 Mio — l'adressage par contenu reste, aucun analyseur de
deltas n'arrive.

### 2.4 Plusieurs utilisateurs (M2)

- Le **code** reste unique (`system/apps/<id>/`, cristaux partagés,
  dédupliqués) ; une liste `system/apps/<id>/users` dit qui le voit.
- **Pour moi** : l'utilisateur consent au plafond (D35) ; l'application n'est
  visible que de lui. **Pour tous** : approbation d'un administrateur sur le
  chemin de confiance (01, approbations par action).
- **Mise à jour plus large** d'une application « pour tous » : l'administrateur
  accepte le **plafond** ; chaque utilisateur garde **ses** décisions de `permd`
  (par uid, 01 §4) et reçoit les invites au moment des demandes.
- Désinstaller « pour moi » retire l'uid de la liste ; le code part quand la
  liste est vide (D38 inchangé pour le reste). Les domaines d'`appdata` sont par
  utilisateur, créés à la première exécution (synthèse de ce matin, GÉ 5.2).

### 2.5 Quotas (M9)

Domaine de quota pour `system/crystals/` (défaut : 25 % du volume, réglable) et
pour `.staging/` (2 × la plus grosse mise à jour en cours) ; une mise à jour
qui n'y tient pas échoue **avant** de télécharger (taille dans la fiche).

---

## 3. (b) Mise à jour du système (M1)

### 3.1 Ce qu'on met à jour

| Partie | Où elle vit | Lue par | Mécanisme proposé |
|---|---|---|---|
| `galet.efi` | ESP | micrologiciel | rare ; deux entrées `Boot####` + `BootNext` (essai unique par le micrologiciel, **à vérifier**) ; signée Secure Boot quand le propriétaire l'active |
| `kernel.elf` + `boot.img` (init, `devmgr`, pilotes de démarrage, `blocksvc`, `fs`) | ESP | Galet | **paire A/B** + bloc de contrôle + compteur d'essais |
| services et pilotes chargés après `fs` | `system/` (Ardoise) | `init`, `devmgr` | une **fiche système** Géode qui liste leurs cristaux ; bascule de pointeur (D8), comme une application |

La paire du démarrage et la fiche système sont **une seule cible signée** (un
« ensemble système » de version `N`) : jamais un noyau `N` avec des services
`N−1` (anti-mélange, D20).

### 3.2 Sans écrivain FAT dans Silex

Silex ne lit pas la FAT (É3 §2) et ne doit pas devoir l'écrire. Proposé : à
l'installation, l'installateur crée sur l'ESP des **fichiers préalloués** de
taille fixe :

```
\silex\ctl              # bloc de contrôle, 2 × 4 Kio (A/B du bloc lui-même)
\silex\a\kernel.elf     # 16 Mio réservés (taille réelle dans la signature)
\silex\a\boot.img       # 32 Mio réservés
\silex\b\…              # idem
```

`geode-sysupdate` connaît leurs **numéros de blocs** (relevés une fois, vérifiés
à chaque démarrage par Galet qui les lit par le système de fichiers UEFI) et
écrit **dans** ces fichiers par `blocksvc`, sans toucher aux métadonnées FAT.
Taille : 2 × 48 Mio + 8 Kio ; ESP usuelle 100 à 512 Mio (non sourcé). **À
vérifier** : cohérence avec les caches du micrologiciel (lecture après
écriture en blocs bruts).

### 3.3 Bloc de contrôle et démarrage à l'essai (Galet)

Inspiré du comptage des démarrages d'UAPI.1 / systemd (essais restants, essais
faits, entrée confirmée [S1]) et des emplacements A/B d'Android (`bootable`,
`successful`, [S2]) :

```rust
// crate galet-bootctl : no_std, sans alloc, sans unsafe, fuzzée ; lue par Galet, écrite par geode-sysupdate
#[repr(C)] pub struct BootControl {
    pub magic: [u8; 8], pub seq: u64,               // la copie valide de plus haut seq gagne
    pub slots: [SlotState; 2], pub active: u8,
    pub min_version: u64,                           // compteur anti-retour (§3.5)
    pub crc: u32,
}
#[repr(C)] pub struct SlotState { pub version: u64, pub tries_left: u8, pub successful: bool, pub bootable: bool, pub digest: [u8; 32] }

pub enum BootChoice { Slot(u8), Fallback(u8), NoBootable }
pub fn choose(ctl: &BootControl) -> BootChoice;                   // pur, testé exhaustivement
pub fn after_attempt(ctl: &BootControl, slot: u8) -> BootControl; // décrémente avant de lancer
pub fn confirm(ctl: &BootControl, slot: u8) -> BootControl;       // successful, min_version relevé
```

Déroulé :
1. `geode-sysupdate` écrit l'emplacement inactif, relit et vérifie la
   signature, puis écrit le bloc de contrôle (copie de `seq` + 1) :
   `tries_left = 3`, `active` = nouveau.
2. Galet : choisit, **décrémente et écrit avant** de lancer, vérifie la
   signature de la paire (02 §5 : vérifier avant d'analyser), lance.
3. Après le démarrage, `init` attend que `fs`, `sessiond` et les services
   marqués `essential` soient prêts pendant 60 s, puis demande
   `confirm` à `geode-sysupdate`. Sans confirmation, au troisième essai raté,
   Galet repart sur l'ancien emplacement (`Fallback`) et le dit.

> **Tranché au versement (par l'écrivain du dépôt)** : « lu par Galet »
> dans la décision s'entend avec l'écriture minimale qu'exige le comptage
> des essais — Galet **décrémente** `tries_left` dans une copie du bloc de
> contrôle (fichier préalloué, écrit par le protocole de fichiers UEFI)
> **avant** de lancer ; il n'écrit rien d'autre. Sans cette écriture, un
> noyau qui panique avant `init` ferait boucler la machine sur
> l'emplacement neuf. Coût : Galet, qui n'écrivait rien jusqu'ici, écrit
> 4 Kio sur l'ESP à chaque démarrage à l'essai (pas au démarrage ordinaire,
> où `successful` est vrai).

**Atomicité prouvée** : chaque écriture est soit dans l'emplacement inactif
(sans effet tant que le bloc ne le désigne pas), soit une copie du bloc de
contrôle (l'autre copie reste valide). Preuve sur l'hôte : modèle du disque
avec coupure à **chaque** octet écrit (comme `transaction_sequence` de G.6) ;
invariant : `choose` rend toujours un emplacement dont la signature est
valide, ou `NoBootable` seulement si aucun ne l'a jamais été.

### 3.4 Qui déclenche

Pas de super-utilisateur : `geode-sysupdate` n'agit que sur un **ticket
d'approbation** d'un administrateur (01, saisi sur le chemin de confiance), lié
à `(ensemble système, version)`. Politique facultative, réglée par un
administrateur : « appliquer sans demander les mises à jour **de sécurité** du
canal `system/stable` » (ticket permanent révocable). Redémarrage : proposé à
l'utilisateur ; jamais imposé pendant une session ouverte.

### 3.5 Anti-retour arrière

- **Logiciel** : `min_version` du bloc de contrôle ; Galet refuse un
  emplacement de version inférieure ; relevé **seulement** à la confirmation
  (comme l'index de retour d'Android vérifié, relevé après un démarrage réussi
  [S3]). Le repli vers l'emplacement précédent reste possible tant qu'il n'est
  pas sous `min_version`.
- **Limite** : l'ESP est inscriptible par quiconque démarre un autre système ;
  un attaquant physique remet un vieux bloc. Défense complète : compteur
  monotone dans le TPM et démarrage mesuré (plus tard, 01 §6.4, 02 §5).
  Affiché comme pour *evil maid*.

### 3.6 Hors ligne, taille

Même dépôt statique sur une clé (D22, D29) ; ensemble système ≈ 10 à 30 Mio
(**estimé**, à mesurer) ; les services en cristaux profitent du différentiel
D15. Une mise à jour du système **avant** l'étape réseau est donc possible
(clé USB), dès que `blocksvc` et les comptes existent.

### 3.7 Attaques et défenses

| Attaque (TUF [S4], Cappos et al. [S5], [S6]) | Défense |
|---|---|
| installation arbitraire, données sans fin | client TUF de Géode (D17, D23), délégation `system.` (Q3) |
| gel | expiration de `timestamp` (D21) ; l'écran dit « le système n'a plus reçu de mises à jour fraîches depuis… » |
| retour arrière | D21 côté client + `min_version` côté Galet |
| avance rapide | règles de TUF sur `root` et `snapshot` [S4] |
| **mélange** noyau / services | un seul ensemble signé (§3.1) |
| miroir malveillant | aucun miroir n'est de confiance (A2) |
| clé de signature du système volée | seuil de clés hors ligne, rotation (D18), journal (D24) ; Galet porte **plusieurs** clés publiques de racine et en accepte la rotation signée |
| machine rendue indémarrable | comptage des essais + repli (§3.3) |
| mise à jour piégée par un administrateur trompé | la fiche de l'ensemble système dit ce qui change (versions de chaque partie, journal des modifications) |

Uptane (séparation « directeur » / « dépôt d'images » pour les flottes) : utile
pour un parc géré, **YAGNI** pour un poste.

---

## 4. (c) Magasin d'applications

G.9 donne l'application `org.silex.geode` (accueil, recherche locale, fiche,
file). Ajouts :

### 4.1 Fiche : autorisations, quotas, avis de confiance (M6)

Avant le bouton « Installer » (qui ouvre l'invite **du système**, D35) :
- **Ce que l'application pourra demander**, en phrases (textes `why` de la
  fiche), réseau par portée, quotas demandés ;
- **Avis de confiance**, tiré des métadonnées vérifiées, jamais du texte de
  l'éditeur :

```rust
pub struct TrustNotice {
    pub repo: RepoName,                   // et s'il est officiel ou ajouté (D26)
    pub publisher: PublisherName,         // D19
    pub publisher_since: UtcDate,         // première délégation vue dans le journal (D24)
    pub key_since: UtcDate,               // date de la clé qui signe cette version
    pub key_rotated_recently: bool,       // < 30 jours : affiché
    pub reproducible: Attestations,       // D25 : n reconstructeurs indépendants d'accord
    pub first_published: UtcDate,         // de cet identifiant
}
pub fn trust_notice(store: &TrustState, id: &AppId) -> Result<TrustNotice, GeodeError>;
```

« Avis » au sens d'**attestation**, pas de notes d'utilisateurs (non-objectif
de GÉ 1.4, conservé).

### 4.2 Dépôts tiers

D26 (racine épinglée) existe ; l'interface : Réglages › Dépôts, ajout par
fichier de racine **et** empreinte affichée à comparer, avertissement
permanent sur la fiche des applications d'un dépôt tiers, aucun dépôt ajouté
par une application.

### 4.3 Confidentialité : ce que le serveur apprend (M7)

| Fuite | Aujourd'hui | Proposé |
|---|---|---|
| recherches | rien (index local, D30) | inchangé |
| applications installées | chaque fiche et chaque cristal demandés, **en clair sur le réseau** sans TLS | **TLS obligatoire** pour `geode-fetch` vers un dépôt en ligne (trancher Q2 : `rustls`) — l'intégrité reste à TUF, TLS ne sert qu'à la confidentialité ; **couverture** : à chaque vérification, demander aussi les fiches de *k* applications tirées au hasard (fiches petites ; défaut *k* = 8) |
| empreinte de la machine | fréquence régulière des vérifications | gigue aléatoire de ± 30 min autour des 4 h (G.10), aucun identifiant, aucun témoin, `User-Agent` fixe commun à tous |
| fiches consultées | captures téléchargées à l'ouverture (D32) | réglage « ne pas télécharger les captures » |
| adresse IP | vue du serveur et des miroirs | miroirs (§4.4) ; relais anonymisant : plus tard, non prévu |

### 4.4 Hors ligne et miroirs (M8)

- Liste de **miroirs** signée par `root` (nommés, avec priorité) ; le client
  essaie dans l'ordre ; aucun miroir n'est de confiance (A2).
- `geode export --apps <ids> --to <dossier>` : un dépôt statique **partiel**
  (métadonnées complètes, cristaux choisis) pour une machine sans réseau ; il
  s'installe par D22.

---

## 5. Crates et interfaces proposées

| Crate / binaire | Dépôt | Contenu |
|---|---|---|
| `geode-update-core` (`no_std` + `alloc`) | Géode | `plan_updates`, canaux, politiques, créneaux, liste des utilisateurs |
| `geode-sys-core` (`no_std` + `alloc`) | Géode | ensemble système, vérification, déroulé de `sysupdate` sur un trait `Esp` (blocs préalloués) |
| `galet-bootctl` (`no_std`, **sans** `alloc`) | **Galet** | `BootControl`, `choose`, `after_attempt`, `confirm` (§3.3) ; Géode en dépend par révision git, comme les crates `basalte-*` |
| `geode-sysupdate` (binaire, SV) | Géode | seul à écrire l'ESP (capacité de partition de `blocksvc`, préallouée) |
| `silex-proto-update` 1.0 | Silex | messages ci-dessous |
| `geode-trust` (dans `geode-store-core`) | Géode | `trust_notice` |

```rust
pub trait SysUpdate {                                   // étiquette « administration »
    fn check(&self) -> Result<Option<SystemSetInfo>, UpdateError>;            // version, tailles, changements
    fn stage(&self, set: SystemSetId) -> Result<StageReport, UpdateError>;     // télécharge et écrit l'emplacement inactif
    fn apply(&self, set: SystemSetId, approval: ApprovalTicket) -> Result<RebootNeeded, UpdateError>;
    fn confirm_boot(&self) -> Result<(), UpdateError>;                         // seul init le tient
    fn status(&self) -> SlotsStatus;
}
```

## 6. Jalons : insertion et renumérotation

Règle de Géode : G.N livre 0.(N+2).0. Rien n'est publié au-delà de 0.4.1 et
G.3 n'est pas commencé : **renuméroter coûte peu maintenant**.

| Nouveau | Ancien | Version | Contenu | Où | Attend |
|---|---|---|---|---|---|
| G.1–G.6 | G.1–G.6 | 0.2–0.8 | inchangés ; **G.6 amendé** : racines « instances en cours » (M5), quota du magasin (M9) | hôte | — |
| **G.7** | — | 0.9.0 | **Politique de mise à jour** : `geode-update-core`, canaux, créneaux, plusieurs utilisateurs (pour moi / pour tous), `trust_notice` | hôte | — |
| **G.8** | — | 0.10.0 | **Système, sur l'hôte** : `geode-sys-core`, `galet-bootctl` (livré par Galet), modèle d'ESP avec coupure à chaque octet, toutes les attaques de §3.7 en tests | hôte | Galet : `galet-bootctl` |
| G.9 | G.7 | 0.11.0 | sur Silex, en texte, support local ; + pour moi / pour tous | Silex | Silex 3.8 (comptes) en plus de l'existant |
| G.10 | G.8 | 0.12.0 | reproductibilité | — | Pyrite |
| G.11 | G.9 | 0.13.0 | magasin graphique ; + avis de confiance, dépôts tiers, autorisations et quotas sur la fiche | Silex | Silex 6.5 (décalé), Jaspe |
| **G.12** | — | 0.14.0 | **Système, sur Silex, hors ligne** : `geode-sysupdate`, essai, confirmation, repli ; scénarios `sysupdate-ok`, `sysupdate-fallback` (noyau qui panique : retour à A au 3ᵉ essai), `sysupdate-power-cut` (coupure QEMU pendant l'écriture), `sysupdate-rollback` (ensemble ancien refusé) | Silex | Galet (lecture du bloc), `blocksvc`, approbations (3.8) |
| G.13 | G.10 | 0.15.0 | réseau ; + TLS, couverture, gigue, miroirs, `export` | Silex | Silex 7.5 et une crate TLS |
| **G.14** | — | 0.16.0 | **Démarrage vérifié** : clés de racine dans Galet, vérification avant analyse, `min_version` ; plus tard TPM | Silex + Galet | Galet (signature, 02 §5) |

Renvois à mettre à jour : `README.md` et `00-regles-communes.md` de Géode
(tables), noms de fichiers des plans (`g7-silex-texte.md` → `g9-…`, etc.),
`conception.md` §1.4 (retirer « mises à jour du système » des non-objectifs),
§7 (X1 à X14 : jalons cités), Q3 (tranchée), Q2 (TLS), Q5 (critère §2.3), Q12
(politique) ; côté Silex, `docs/exigences-entre-projets.md` (X de Géode).
**Alternative moins chère** : garder G.1–G.10 et ajouter G.11 à G.14 ; les
jalons hôte G.11 et G.12 se feraient alors avant G.7 malgré leur numéro (moins
lisible).

## 7. Ce qui se fait sur l'hôte dès maintenant

G.7 et G.8 entièrement (après G.6 pour réutiliser `geode-store-core`) ;
`galet-bootctl` dans Galet (pur, testable, fuzzé, prouvé exhaustivement : le
bloc a peu d'états) ; le modèle de coupures de l'ESP.

## 8. Dépendances

| Envers | Quoi | Quand |
|---|---|---|
| **Galet** | `galet-bootctl` ; lecture du bloc et des fichiers préalloués ; décrémenter avant de lancer ; puis signature et `min_version` | G.8 (crate), G.12 (lecture), G.14 (signature) |
| **Ardoise** | lots atomiques, domaines de quota de `system/crystals`, liste `users` ; instantanés (A.6) **non nécessaires** : la fiche système suffit (option : instantané de `system/` avant bascule, si A.6 est prêt) | G.9 |
| **Basalte** | rien de nouveau ; `clock_now(Utc)` (Q9), relance d'`init` | — |
| **Comptes (01)** | tickets d'approbation d'administrateur liés à l'action ; décisions par uid | G.9, G.12 |
| **Silex** | capacité de partition ESP de `blocksvc` réservée à `geode-sysupdate` ; `init` qui confirme ; service `power` (redémarrage, 02 V10) ; É7 amendé (TLS pour Géode) | G.12, G.13 |

---

## Sources

- [S1] systemd, *Automatic Boot Assessment* (UAPI.1, comptage des démarrages) : https://systemd.io/AUTOMATIC_BOOT_ASSESSMENT/
- [S2] Android, *Mises à jour système A/B* (attributs `bootable`, `successful`) : https://source.android.com/docs/core/ota/ab
- [S3] Android, *Verified Boot*, « Rollback protection » : https://source.android.com/docs/security/features/verifiedboot/verified-boot
- [S4] *The Update Framework Specification* 1.0.37 : https://theupdateframework.github.io/specification/latest/
- [S5] Cappos et al., *A look in the mirror: attacks on package managers*, CCS 2008, doi:10.1145/1455770.1455841
- [S6] Samuel et al., *Survivable key compromise in software update systems*, CCS 2010, doi:10.1145/1866307.1866315
- Non vérifiés ici : `BootNext` à usage unique (spécification UEFI) ; cohérence des caches du micrologiciel après écriture en blocs bruts ; taille usuelle de l'ESP.
- Interne : Géode `conception.md` D5, D8, D13 à D41, §1.4, §5, §7 ; `questions-ouvertes.md` Q2, Q3, Q5, Q9, Q12, Q13 ; plans G.6, G.9, G.10 ; documents 01 et 02 (V15, §5).
