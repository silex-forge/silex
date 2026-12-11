# B — Coffre de mots de passe du système : conception proposée

> **Statut : principes décidés, détail en proposition.** Décidé le
> 2026-12-11 (contrôleur, sur la demande du propriétaire ; voir la
> [synthèse](exigences-2026-12-11b.md)) : service **`vaultd`** ; les
> applications **ne lisent jamais** le coffre ; le remplissage est accordé
> dans la couche système ; le secret est remis **une fois**, lié à
> l'identité de l'application ou à l'origine ; clé issue de la session et
> **effacée au verrouillage** ; **nouvelle saisie du mot de passe** pour
> révéler, copier ou exporter ; **presse-papiers coupé par défaut** ; agent
> SSH à l'étape 7 ; clés d'accès plus tard ; projet **Obsidienne**
> (`silex-forge/obsidienne`, en cours de création). Le reste (protocole,
> format, primitives, jalons O.1 à O.6) garde le statut de **proposition**.
> Écrit le 2026-12-11, versé dans le dépôt Silex le même jour.
>
> **Suite (0.10.3)** : Obsidienne 0.1.0 est publiée (conception, format v1
> et plans, pas encore de code). Sa conception fait désormais foi pour le
> coffre et **renumérote les jalons** : O.1 format et cryptographie, O.2
> moteur, **O.3 imports et TOTP**, O.4 `vaultd` en texte (l'ancien O.3
> ci-dessous), O.5 bureau (l'ancien O.4), O.6 agent SSH (l'ancien O.5), O.7
> matériel (l'ancien O.6). Ses exigences sont recopiées dans les exigences
> entre projets sous les numéros O-X1 à O-X14.
>
> **Suite (0.10.4)** : décisions du contrôleur de la fin d'après-midi —
> coffre renforcé à seconde phrase **retenu, facultatif**, avec clé de
> récupération facultative (§4.1) ; aucune pagination sur disque (principe
> P2 de la conception d'ensemble, O-X7) ; `rt::random` refuse sans entropie
> suffisante (plan 3.1, O-X8) ; `vault:fill` et `vault:ssh-sign` au plan 3.6
> (O-X5).
>
> Demande d'origine : « Dans la couche user ajouter un
> gestionnaire de mot de passe hyper secu. » S'appuie sur 01 (comptes,
> `accountd`, `sessiond`, `UMK`, SAS, chiffrement d'Ardoise) et 02 (tout en
> espace utilisateur). Nom du service : `vaultd` ; projet :
> **Obsidienne** (§14).
>
> Abréviations : « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « É3, É6, É7 » = documents d'étape de ce dossier ; « 00 » à « 04 » = [synthèse du matin](exigences-2026-12-11.md), [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md), [Galet sur Jaspe](galet-sur-jaspe.md), [effets visuels](effets-visuels.md) ; « A », « C » = [placement des pilotes](placement-des-pilotes.md), [Géode : mise à jour et magasin](geode-mise-a-jour-et-magasin.md) ; « GÉ » = conception de Géode (dépôt Géode, `docs/design/conception.md`) ; « AR » = conception d'Ardoise.

## 0. Principe en trois lignes

1. **Aucune application ne lit le coffre.** Elle demande un *remplissage* ; le
   système demande à l'utilisateur, sur une surface que seule la couche système
   peut dessiner ; l'application ne reçoit **que** le secret accordé, **une**
   fois, pour **son** identité.
2. Un seul processus détient les clés du coffre d'un utilisateur, **sans
   réseau, sans écran, sans fichiers** hors de son domaine.
3. Cryptographie **auditée et connue** uniquement (*amendé le 2026-12-11* :
   l'état d'audit réel, relevé par Obsidienne, ne tient pas cette règle ;
   écart assumé, CE §4.7) ; tout est chiffré, y compris
   les adresses et les noms (leçon de LastPass, §2).

Limite assumée, dite dès le départ : une application à qui l'on remplit un mot
de passe **connaît** ce mot de passe (elle doit l'envoyer au site). Le coffre
protège **les autres** secrets, empêche l'hameçonnage par identité et rend chaque
remise visible et consentie ; il ne protège pas un secret d'une application à
qui on l'a donné.

---

## 1. Modèle de menace

### 1.1 Biens

Les secrets (mots de passe, notes, codes TOTP, clés SSH, plus tard clés
d'accès) ; leurs **métadonnées** (sites, identifiants, étiquettes : elles
révèlent la vie de l'utilisateur) ; l'intégrité (un secret ne doit pas être
remplacé ni ressuscité) ; la disponibilité (ne pas perdre le coffre).

### 1.2 Attaquants et défenses

| # | Attaquant | Défense | Reste |
|---|---|---|---|
| V1 | **Application malveillante confinée** | aucune capacité vers `vaultd` ; seule ressource : `vault:fill` (demande de remplissage, `permd`) ; demande refusée sans geste récent de l'utilisateur (série d'événement, É6 5.6) | elle peut **demander** : l'utilisateur voit son identité et peut refuser |
| V2 | **Application compromise qui demande un secret** | le secret est **lié à une identité** (id Géode infalsifiable, 01/GÉ §0) ou à une **origine web** ; la fenêtre de consentement affiche l'identité ; une application n'obtient jamais un secret lié à une autre | elle obtient les secrets **qui lui sont liés** quand l'utilisateur accepte |
| V3 | **Capture d'écran** | les surfaces du coffre vivent dans la couche système, **exclues de la capture** (É6 5.8 à amender) ; mot de passe masqué ; « révéler » = appui maintenu + réauthentification | une photo de l'écran |
| V4 | **Presse-papiers** | **désactivé par défaut** pour les secrets ; si l'utilisateur l'active : entrée marquée **sensible** (jamais livrée à `clipboard-read`, pas d'aperçu, pas d'historique), **un seul collage**, effacée après 30 s | l'application qui colle la reçoit |
| V5 | **Enregistreur de frappe** | seules la console et le compositeur voient les frappes (É3 §17.1, É6 §9.2) ; une application n'en voit que si elle a le focus ; le remplissage ne passe pas par le clavier | compositeur ou `virtio-input` compromis : base de confiance (02 §2.2) |
| V6 | **Faux champ de saisie, faux dialogue du coffre** (hameçonnage local) | le mot de passe de session ne se tape **que** sur le chemin de confiance (SAS `Ctrl+Alt+Suppr`, repère personnel, 01 §8) ; le coffre ne demande jamais de mot de passe dans une fenêtre d'application | un utilisateur qui tape son mot de passe sans SAS |
| V7 | **Hameçonnage web** (faux site) | liaison à l'origine exacte (schéma, hôte, port) ; aucune correspondance approximative par défaut ; avertissement pour un sous-domaine | le **navigateur** déclare l'origine : un navigateur compromis peut mentir (même limite qu'ailleurs) ; les clés d'accès (§8) règlent l'hameçonnage pour de bon |
| V8 | **Vol du disque** | coffre chiffré sous une clé tirée d'`UMK` (Argon2id, 01 §6.1), dans un domaine Ardoise lui-même chiffré (01 §7) : deux couches | mot de passe de session faible ; plus tard TPM (01 §6.4) |
| V9 | **Mémoire résiduelle** (CVE-2023-32784 : le mot de passe maître de KeePass se relit dans un vidage mémoire, un caractère restant par frappe [S1]) | jamais de chaîne par frappe : saisie dans un tampon fixe du chemin de confiance, mis à zéro (`zeroize`) ; une entrée n'est déchiffrée que le temps du remplissage ; pas de vidage mémoire de `vaultd` ; clés effacées au verrouillage | attaque à froid sur la mémoire (hors champ, comme AR 2.1) |
| V10 | **Attaquant devant la session ouverte** | remplir exige un geste dans la couche système ; **révéler, copier, exporter, modifier les réglages** exigent une **réauthentification** (mot de passe de session sur le chemin de confiance, puis TPM ou clé matérielle) ; verrouillage du coffre au verrouillage d'écran | il peut remplir ce qui est lié aux applications ouvertes pendant qu'il est là |
| V11 | **Sauvegarde volée** | l'export n'existe que chiffré (§6), sous une **phrase de passe d'export** à Argon2id renforcé | phrase faible |
| V12 | **Retour arrière** (rendre un vieux coffre : ancien mot de passe, entrées effacées) | compteur de génération du coffre gardé hors du fichier (§5.3) | attaquant hors ligne qui restaure **tout** le disque : seulement le TPM (plus tard) |
| V13 | **Service `fs` compromis** | ne voit que du chiffré par `vaultd` (seconde couche) | déni de service |
| V14 | **`vaultd` compromis** | il voit tout le coffre **d'un** utilisateur : un processus par session, aucun réseau, analyseurs d'import dans un processus sans capacité | c'est la base de confiance du coffre |

### 1.3 Non-objectifs

Synchronisation en ligne entre machines (aucun serveur : YAGNI, et c'est la
surface qui a perdu LastPass) ; partage entre utilisateurs (plus tard, par clés
publiques) ; extension de navigateur tierce (pas de navigateur prévu) ;
remplissage automatique sans geste (anti-objectif : Silver et al. montrent qu'un
remplissage automatique permet à un attaquant réseau d'extraire des mots de
passe **sans interaction** [S2]).

---

## 2. État de l'art et leurs failles

| Produit | Idée à reprendre | Faiblesse connue | Source |
|---|---|---|---|
| KeePassXC / KDBX 4 | Argon2 extensible, en-tête authentifié par HMAC, blocs authentifiés, ChaCha20, en-tête interne | fichier unique, tout déchiffré en mémoire ; CVE-2023-32784 (KeePass 2.x) ; déclencheurs d'export configurables (CVE-2023-24055, **non vérifié ici**) | [S3], [S1] |
| Bitwarden | chiffrement de bout en bout « zéro connaissance » ; v2 : Argon2id 32 Mio × 6 | comptes v1 : PBKDF2 600 000 tours ; AES-CBC + HMAC (composition, pas AEAD natif) | [S4] |
| 1Password | **clé secrète** de 128 bits (34 caractères) créée sur l'appareil, mêlée au mot de passe : un vol du serveur ne suffit pas | dépend d'un service en ligne | [S5] |
| pass | simple : un fichier GPG par entrée, historique git | **le nom de fichier est le nom du site** : métadonnées en clair | [S6] |
| Trousseau Apple + Secure Enclave | clé par ligne (secret) et clé de table (métadonnées), AES-256-GCM ; la clé de secret exige un aller-retour par l'enclave ; **classes** de protection (« quand déverrouillé », « cet appareil seulement ») ; groupes d'accès par développeur | clé des métadonnées gardée dans le processeur d'application pour la recherche | [S7] |
| Secret Service (freedesktop) / GNOME Keyring | une API système commune | **assumé** : ne protège pas d'un attaquant actif dans la même session ; prétendre isoler deux applications du même contexte serait du « théâtre de sécurité » sans durcir le bureau | [S8], [S9] |
| LastPass (incident 2022) | — | sauvegardes de coffres volées avec **adresses des sites en clair** ; attaque hors ligne ensuite | [S10] |

Ce que Silex a et que GNOME n'avait pas : des applications **confinées** avec
une **identité infalsifiable**, un compositeur qui arbitre entrées,
presse-papiers et capture, et un chemin de confiance. Le reproche de [S9] tombe :
ici, isoler les applications d'une même session **n'est pas** du théâtre.

---

## 3. Architecture (espace utilisateur, capacités)

```
             couche système (compositeur, É6 §5.4)
   ┌──────────────────────────────────────────────────┐
   │  vault-ui (system-ui, lancé par sessiond)          │  ← seul à afficher un secret
   └──────▲───────────────────────────────┬────────────┘
          │ demande de consentement       │ décision + geste (série)
   app ──fill_request──▶ compositeur ───▶ vaultd ──(secret, une fois)──▶ compositeur ──▶ app (surface au focus)
                                            │
                    accountd ──clé du coffre (à la connexion / au déverrouillage)──▶ vaultd
                                            │
                                 fs : users/<uid>/vault/ (domaine chiffré, Ardoise)
                    vault-parse (aucune capacité) ◀── imports hostiles
```

| Processus | Bac (02) | Détient | Ne détient **jamais** |
|---|---|---|---|
| `vaultd` (un par session, enfant de `sessiond`) | SV | son domaine `users/<uid>/vault/` ; `Endpoint` vers le compositeur (étiquette « coffre ») ; `Endpoint` vers `vault-parse` | réseau, écran, entrées, tout autre fichier, `permd` en écriture |
| `vault-ui` | system-ui | surface de la couche système, marquée **non capturable** | les clés ; il reçoit un secret à afficher seulement après réauthentification |
| `vault-parse` | sans capacité (deux `Memory`) | rien | tout |
| compositeur | déjà de confiance | route la demande, sait quelle surface a le focus et quelle identité la possède | les clés |
| application | S | ressource `vault:fill` déclarée au manifeste, accordée par `permd` | tout accès direct à `vaultd` |

**Pourquoi le compositeur au milieu** : lui seul sait **quelle surface a le
focus et à quelle identité elle appartient** ; il porte la preuve du geste
(série d'événement). L'application ne peut pas mentir sur son identité ; elle
peut seulement nommer une **origine web** (navigateur), affichée telle quelle.

### 3.1 Protocole de remplissage (`silex-proto-fill` 1.0, proposé)

```rust
/// Côté application (bibliothèque cliente, via le compositeur).
pub struct FillRequest {
    pub surface: SurfaceId,        // doit avoir le focus
    pub serial: InputSerial,       // geste récent (< 2 s, règle d'É6 5.7)
    pub fields: FieldSet,          // Username | Password | Totp | (les trois)
    pub origin: Option<WebOrigin>, // fourni par un navigateur ; affiché, jamais deviné
}
pub enum FillOutcome { Filled(OneShot<SecretBundle>), Declined, NoMatch, Locked }

/// Côté compositeur → vaultd (étiquette « coffre »).
pub trait VaultFill {
    fn candidates(&self, who: AppIdentity, origin: Option<&WebOrigin>) -> Result<CandidateList, VaultError>; // titres seulement
    fn release(&self, ticket: ConsentTicket, entry: EntryId, fields: FieldSet) -> Result<OneShot<SecretBundle>, VaultError>;
}

/// Côté vault-ui → vaultd (étiquette « gestion »), chaque appel sensible exige un ticket de réauthentification.
pub trait VaultManage {
    fn list(&self, filter: &Query, out: Memory) -> Result<u32, VaultError>;
    fn reveal(&self, auth: ReauthTicket, entry: EntryId, out: Memory) -> Result<(), VaultError>;
    fn upsert(&self, entry: EntryDraft) -> Result<EntryId, VaultError>;
    fn delete(&self, auth: ReauthTicket, entry: EntryId) -> Result<(), VaultError>;
    fn generate(&self, policy: &GenPolicy, out: Memory) -> Result<Entropy, VaultError>;
    fn export(&self, auth: ReauthTicket, passphrase: Memory, out: FileCap) -> Result<(), VaultError>;
    fn import(&self, src: FileCap, format: ImportFormat) -> Result<ImportReport, VaultError>;
    fn lock(&self);
}
```

`OneShot<T>` : une `Memory` scellée, lisible une fois, détruite par `vaultd`
après la lecture ou au bout de 5 s. `ConsentTicket` : émis par le compositeur
quand l'utilisateur choisit une entrée dans `vault-ui`, lié à
`(surface, identité, entrée, série)`, usage unique, 30 s.

### 3.2 Liaison secret ↔ identité

Chaque entrée porte une liste de **liens** : `App(AppId)` (id Géode, ou
`local.<SHA-256>` refusé par défaut) et/ou `Web(origine exacte)`. Une demande ne
voit que les entrées liées à son identité (et, pour un navigateur déclaré
`browser` au manifeste, à l'origine qu'il annonce). Lier une entrée à une
nouvelle application = action de gestion dans `vault-ui`, jamais depuis
l'application.

---

## 4. Cryptographie

### 4.1 Hiérarchie de clés

```
UMK (01 §7, ouverte par accountd à la connexion)
 └─HKDF-SHA-512(UMK, "silex.vault.v1" ‖ uid ‖ vault_uuid) ─▶ VWK (clé d'enveloppe du coffre)
      └─ouvre─▶ VK (256 bits aléatoires, propre au coffre)
            ├─ chiffre l'index (titres, liens, étiquettes)
            └─ enveloppe EK_i (256 bits aléatoires, une par entrée)
                   └─ chiffre les champs de l'entrée i
```

- `accountd` remet `VWK` à `vaultd` à la connexion **et** à chaque
  déverrouillage d'écran (il vient de vérifier le mot de passe), puis l'oublie.
  `vaultd` **efface `VK` et toutes les `EK` au verrouillage d'écran** (plus strict
  que `fs`, qui garde ses clés, 01 §7) et à l'inactivité (5 min par défaut).
- **Coffre renforcé** (option par coffre) : `VWK` mêlée à
  `Argon2id(phrase propre, 256 Mio, t = 3)` — deux secrets, à la manière de la
  clé secrète de 1Password [S5]. **Retenu, facultatif** (décision du
  contrôleur, 2026-12-11, fin d'après-midi) : désactivé par défaut, activé par
  coffre ; **clé de récupération facultative** propre au coffre renforcé
  (proposée à l'activation, refusable) — sans elle, oublier la seconde phrase
  perd le coffre, et l'écran d'activation le dit en une phrase. La clé de
  récupération des comptes (01 §12) ne rouvre **pas** un coffre renforcé :
  c'est le but de la seconde phrase.
- **TPM / clé matérielle** (plus tard, 01 §6.4) : mêlés à `VWK` ; le TPM porte
  aussi le compteur anti-retour (§5.3).
- Clé par entrée : une entrée n'est déchiffrée que pour être remplie ou
  révélée ; changer le mot de passe de session ne réenveloppe que `VK`.

### 4.2 Primitives (crates RustCrypto, licence permissive, à lister dans `docs/dependencies.md`)

| Usage | Primitive | Crate | Audit |
|---|---|---|---|
| dérivation depuis un mot de passe | Argon2id v0x13 (RFC 9106) | `argon2` | à vérifier |
| dérivation de clés | HKDF-SHA-512 (RFC 5869) | `hkdf`, `sha2` | à vérifier |
| chiffrement authentifié | XChaCha20-Poly1305 | `chacha20poly1305` | audit NCC Group de 2020 **à vérifier** |
| comparaisons à temps constant | — | `subtle` | — |
| effacement | — | `zeroize` | — |
| TOTP | HMAC-SHA-1 / SHA-256 (RFC 6238, RFC 4226) | `hmac`, `sha1`, `sha2` | — |
| clés SSH (étape 7) | Ed25519 | celle que choisira 7.7 (une seule pour tout Silex) | — |
| clés d'accès (plus tard) | ECDSA P-256 (ES256) | `p256` | à vérifier |

**Données associées** de chaque chiffrement : `(vault_uuid, entry_id,
entry_version, nom du champ)` — un chiffré déplacé d'un champ ou d'une entrée à
l'autre est refusé.

### 4.3 Mémoire

`vaultd` alloue ses secrets dans une réserve à part, zéro à la libération ;
pas de `String` pour un secret ; pas de pagination sur disque (Silex n'en
prévoit pas, **à confirmer**) ; pas de vidage mémoire (rapport de panne sans
mémoire pour les SV marqués `secret`) ; pages de garde autour de la réserve.

---

## 5. Format et stockage

### 5.1 Fichiers (domaine `users/<uid>/vault/`, Ardoise)

```
vault/
├── head            # en-tête : version, vault_uuid, paramètres, VK enveloppée, génération, racine
├── index.<gen>     # index chiffré sous VK
└── e/<id>.<ver>    # une entrée chiffrée par fichier (EK enveloppée + champs)
```

- **Canonique et versionné** : même discipline que Géode (une valeur, un
  encodage, section inconnue refusée) ; entiers petit-boutistes, longueurs
  bornées.
- **Tout est chiffré** sauf `version` et `vault_uuid` : titres, adresses,
  identifiants, étiquettes, dates. Les noms de fichiers sont des numéros
  opaques (contre la fuite de pass [S6] et de LastPass [S10]).
- **Racine authentifiée** : `head` porte, chiffrée sous `VK`, la liste
  `(id, version, empreinte)` de toutes les entrées : supprimer, réordonner ou
  rendre une vieille version d'une entrée est détecté.
- **Écriture atomique** : nouveaux fichiers, puis `head` par écriture
  temporaire et `rename` remplaçant (lot d'Ardoise) ; une coupure laisse
  l'ancienne génération ou la nouvelle.

### 5.2 Domaine

Domaine Ardoise propre au coffre (genre `data` de l'identité système
`org.silex.vault` pour l'uid, 01 §3), chiffré par `fs` sous la clé de domaine
de l'utilisateur, quota 64 Mio par défaut. Deux couches : `fs` compromis ne lit
rien ; disque volé : deux Argon2id ne valent qu'un, mais les clés diffèrent.

### 5.3 Anti-retour arrière

`head.generation` croît à chaque écriture. `vaultd` range `(generation,
empreinte de head)` **chez `accountd`** (champ de 48 octets à réserver dans
l'enregistrement de compte, 01 §5) ; à l'ouverture, une génération inférieure
est refusée (« le coffre a été remplacé par une version plus ancienne »).
Protège contre une application, un service ou un `fs` compromis ; **pas**
contre quelqu'un qui restaure tout le disque — il faut un compteur monotone du
TPM (plus tard).

### 5.4 Sauvegarde, export, import

- **Sauvegarde** : copier le dossier suffit (tout est chiffré). Récupération si
  le mot de passe est oublié : la clé de récupération des comptes (01 §12) rouvre
  `UMK`, donc le coffre.
- **Export** : un seul fichier chiffré (format du coffre, **ou** KDBX 4 pour la
  portabilité [S3]) sous une phrase d'export (Argon2id 256 Mio) ; réauthentification
  exigée. Export en clair (CSV) : derrière une réauthentification et un
  avertissement explicite, jamais par défaut.
- **Import** (dans `vault-parse`, fuzzé) : KDBX 4 (Argon2, AES-KDF, ChaCha20,
  AES-256-CBC, HMAC de blocs [S3]), export JSON de Bitwarden (clair et chiffré),
  CSV générique (en-têtes de 1Password, Chrome, Firefox), plus tard `pass`
  (exige OpenPGP : non). Aucun déclencheur, aucun script, aucune configuration
  importée (contre la classe de CVE-2023-24055).

---

## 6. Générateur

- Aléa : `rt::random` (02, V14 : mélange `RDRAND` et `virtio-rng`) ; tirage
  **uniforme par rejet** (pas de modulo biaisé).
- **Mot de passe** : 20 caractères parmi 94 imprimables ≈ **131 bits** par
  défaut ; politiques par site (longueur, classes, exclusions).
- **Phrase** : liste EFF longue (7 776 mots, 12,9 bits par mot) : 6 mots ≈
  77,5 bits, 7 mots ≈ 90 bits (défaut pour la phrase d'export) ; liste française
  à **trouver sous licence permissive** (sinon à construire).
- L'interface affiche l'entropie en bits, calculée, pas estimée.

---

## 7. Clés d'accès (WebAuthn) et TOTP

- **TOTP : maintenant** (simple, vecteurs de la RFC 6238, testable sur l'hôte).
  Avertissement : un TOTP dans le même coffre que le mot de passe ramène deux
  facteurs à un ; option « coffre séparé pour les TOTP ».
- **Clés d'accès : plus tard.** Il faut un navigateur ou un client WebAuthn sur
  Silex (aucun n'est prévu). À réserver : un type d'entrée `Passkey`
  (identifiant de crédential, `rpId`, clé privée ES256, compteur) refusé en v1.
  C'est la vraie défense contre l'hameçonnage (V7).

## 8. Clés SSH (étape 7)

`vaultd` fait **agent SSH** : la clé privée ne quitte jamais `vaultd` ; le
client SSH (7.7) tient `vault:ssh-sign(clé)` et demande une **signature** ;
chaque usage est confirmé, ou approuvé pour la session (choix de
l'utilisateur). `sshd` (7.8) reste sur `accountd` pour les clés publiques
autorisées (01 §13).

## 9. Interface (Jaspe), localisation, accessibilité

- `vault-ui` : liste, fiche d'entrée, générateur, sélecteur de remplissage
  (« Remplir pour **org.exemple.courrier** : alice@… ? », focus initial sur
  « Refuser » comme les invites, GÉ §0), réglages du coffre. Composant Jaspe
  `MaskedText` (jamais de texte révélé dans un cache de rendu partagé).
- Textes dans les catalogues système `vault.*` (É3 §14), jamais en dur.
- Accessibilité : le lecteur d'écran annonce « mot de passe, 20 caractères »,
  **jamais** le contenu sauf demande explicite après « révéler » ; l'arbre
  d'accessibilité des surfaces système n'est pas exposé aux applications.

## 10. Ce qui se développe et se teste sur l'hôte dès maintenant

`no_std` + `alloc`, sans `unsafe`, Miri, fuzzing à graine imprimée :

| Crate | Contenu | Preuve |
|---|---|---|
| `obsidienne-format` | encodage canonique, `head`, entrées, racine authentifiée, génération | aller-retour, refus de tout octet changé, retour arrière détecté, coupures simulées |
| `obsidienne-crypto` | hiérarchie de clés, AEAD avec données associées | vecteurs RFC 9106, RFC 5869, XChaCha20-Poly1305 ; chiffré déplacé refusé |
| `obsidienne-import` | KDBX 4, Bitwarden JSON, CSV | fuzzing, bornes, corpus d'exports réels fabriqués localement |
| `obsidienne-gen` | générateur, listes de mots | tests statistiques d'uniformité, entropie calculée |
| `obsidienne-totp` | RFC 6238 / 4226 | vecteurs des RFC |
| `silex-proto-fill` | messages | `BadMessage`, `hello` |
| `obsidienne-core` | automate : verrouillé, ouvert, demande, consentement, remise unique, réauthentification, inactivité | modèle avec compositeur et horloge simulés |

## 11. Jalons (O.N, version 0.(N+1).0 si dépôt à part)

| Jalon | Où | Contenu | Attend |
|---|---|---|---|
| O.1 | hôte | format + cryptographie + automate | — |
| O.2 | hôte | imports, exports chiffrés, générateur, TOTP | O.1 |
| O.3 | Silex, texte | `vaultd`, commande `vault` du shell (ajouter, générer, `vault totp`, remplir une invite de la console), verrouillage, réauthentification par la ligne système | Silex 3.8 (comptes), 3.9 (chiffrement) |
| O.4 | Silex, bureau | `vault-ui`, `silex-proto-fill`, surfaces non capturables, presse-papiers sensible | Silex 6.5 (connexion en interface, décalé) et 6.6 (presse-papiers) |
| O.5 | Silex, réseau | agent SSH | Silex 7.7 |
| O.6 | matériel réel | TPM (compteur, scellement), clé matérielle | pilote `tpm`, démarrage mesuré |
| plus tard | — | clés d'accès | un navigateur |

Scénarios QEMU proposés : `vault-fill` (une application liée reçoit son secret,
une autre ne voit pas l'entrée), `vault-no-gesture` (demande sans geste
refusée), `vault-capture` (capture de l'écran : surface du coffre absente),
`vault-lock` (verrouillage d'écran → `Locked`), `vault-rollback` (`head`
ancien restauré → refus), `vault-import-fuzz` (import hostile : `vault-parse`
meurt, `vaultd` continue).

## 12. Ce que cela demande aux autres

- **Comptes (01)** : `derive_service_key(uid, "vault")` remis à `vaultd` à la
  connexion et au déverrouillage ; champ de 48 octets pour la génération du
  coffre (§5.3) ; ticket de réauthentification réutilisable par `vault-ui`.
- **É6 / Jaspe / `silex-comp-core`** : drapeau de surface **non capturable** ;
  entrée de presse-papiers **sensible** (un collage, 30 s, jamais à
  `clipboard-read`) ; routage de `FillRequest` ; `MaskedText`.
- **É3** : domaine `org.silex.vault` par uid ; rapports de panne sans mémoire
  pour les SV marqués `secret`.
- **É7** : client SSH par l'agent de `vaultd`.
- **Ardoise** : rien de nouveau (domaine chiffré déjà proposé en 01 §7).

## 13. Coût

Code estimé (non mesuré) : format + crypto + automate ≈ 3 000 lignes ; imports
≈ 2 000 ; `vaultd` ≈ 1 500 ; `vault-ui` ≈ 2 500. Mémoire : `vaultd` < 2 Mio au
repos (plus 64 Mio, pendant moins d'une seconde, pour un Argon2id de coffre
renforcé).

## 14. Projet : nouvelle pierre ou partie des comptes ?

**Proposé : une pierre à part, « Obsidienne ».** L'obsidienne est un verre
volcanique noir et **opaque** : on y voit son reflet, jamais à travers — ce
que fait le coffre (l'application voit la demande, jamais le contenu). Raisons :
modèle de menace distinct de celui d'`accountd` ; analyseurs d'imports hostiles
qui n'ont rien à faire près des comptes ; tout le cœur (O.1, O.2) se fait sur
l'hôte, comme Géode ; rythme de publication propre. Coût : un dépôt de plus.
Alternative : sous-ensemble de Cornaline (comptes), si l'on préfère moins de
dépôts. **À créer seulement quand O.1 commence.**

> **Décidé le 2026-12-11 (contrôleur)** : pierre à part, **Obsidienne**,
> huitième projet, dépôt `silex-forge/obsidienne` en cours de création. Le
> dépôt d'assemblage (Silex) garde l'intégration : `vaultd` lancé par
> `sessiond`, domaine `org.silex.vault`, `silex-proto-fill`.

---

## Sources

- [S1] CVE-2023-32784, preuve de concept : https://github.com/vdohney/keepass-password-dumper
- [S2] Silver et al., *Password Managers: Attacks and Defenses*, USENIX Security 2014
- [S3] KeePass, *KDBX 4* : https://keepass.info/help/kb/kdbx_4.html
- [S4] Bitwarden, *Security White Paper* : https://bitwarden.com/help/bitwarden-security-white-paper/
- [S5] 1Password, *About your Secret Key* : https://support.1password.com/secret-key-security/
- [S6] pass : https://www.passwordstore.org/
- [S7] Apple, *Keychain data protection* : https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web
- [S8] freedesktop, *Secret Service API* : https://specifications.freedesktop.org/secret-service-spec/latest/
- [S9] GNOME Keyring, *Security Philosophy* : https://wiki.gnome.org/Projects/GnomeKeyring/SecurityPhilosophy
- [S10] LastPass, *Notice of recent security incident* (22 décembre 2022) : https://blog.lastpass.com/posts/notice-of-recent-security-incident
- Non vérifiés ici : CVE-2023-24055 (déclencheurs d'export de KeePass) ; audit NCC Group de `aes-gcm` / `chacha20poly1305` (2020) ; clic détourné des extensions de gestionnaires de mots de passe (DEF CON 2025 ; page de l'auteur inaccessible au robot).
- Interne : 01 (§3, §5, §6, §7, §8, §12, §13) et 02 ; É6 §5.6 à 5.8, §9 ; É3 §14, §17 ; GÉ §0.
