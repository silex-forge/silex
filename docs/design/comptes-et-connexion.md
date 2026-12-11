# Utilisateurs et connexion — conception proposée

> **Statut : proposition** (écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; les décisions du propriétaire du 2026-12-11 sont dans la [synthèse](exigences-2026-12-11.md)). Exigence 4 du
> propriétaire, mot pour mot : « Il faut un system d'user et de connexion. »
> Elle lève deux non-objectifs écrits : É3 §2 (« Plusieurs utilisateurs,
> connexion, chiffrement du disque ») et É6 §2 (« Écran de verrouillage,
> connexion, plusieurs utilisateurs ») — voir 00, incohérences I1.
>
> Abréviations : CE = conception d'ensemble (`docs/design/2026-12-07-silex-os-design.md`) ;
> É2, É3, É6, É7 = documents d'étape ; B3.6 = plan [`jalon-3.6-permd.md`](../plans/etape-3/jalon-3.6-permd.md) ;
> AR = dépôt Ardoise, `docs/design/conception.md` ; GÉ = dépôt Géode, `docs/design/conception.md`.
> Sources externes [S1]… en fin de document ; « non sourcé » marque le reste.
>
> Abréviations communes : « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « É2, É3, É6, É7 » = documents d'étape de ce dossier ; « B3.x » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) (jalon 3.x) ; « AR » = conception d'Ardoise (dépôt Ardoise, `docs/design/conception.md`) ; « GÉ » = conception de Géode (dépôt Géode, `docs/design/conception.md`) ; « 00 » à « 04 » = [synthèse](exigences-2026-12-11.md), [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md), [Galet sur Jaspe](galet-sur-jaspe.md), [effets visuels](effets-visuels.md).
>
> **Décidé le 2026-12-11** : U1 (comptes et sessions dans Silex, `accountd` et `sessiond`, « Cornaline » réservé), U2 (`Ctrl+Alt+Suppr` exigée avant toute saisie de mot de passe, réglable par l'administrateur), U3 (15 caractères, 8 avec TPM ou clé matérielle), pas de super-utilisateur, identité = (utilisateur, application), domaines créés par `permd` à la première exécution par utilisateur, jalons 3.8, 3.9 et 6.5. Le tableau de §7 est tranché par Ardoise : réservation dans le **format v2**, une étiquette de 16 octets par étendue. Le reste est une proposition.

## 1. Le modèle : qu'est-ce qu'un utilisateur dans un système à capacités ?

Silex n'a ni UID, ni `root`, ni bits `rwx` (É3 §2, anti-objectifs). Un
utilisateur n'est donc **pas** une étiquette que le noyau compare : c'est
**une racine de délégation**. Concrètement, un utilisateur est :

1. un **enregistrement** gardé par le service de comptes (`accountd`) :
   numéro, nom affiché, rôle, vérificateur de mot de passe, clé maîtresse
   enveloppée, réglages de connexion ;
2. un **sous-arbre de fichiers** à lui dans Ardoise
   (`users/<uid>/home`, `users/<uid>/appdata/<app>/…`), dont les domaines
   portent son numéro et, plus tard, sa clé ;
3. une **session** : le processus `session` (étape 6) ou le shell
   (étape 3) que `sessiond` crée pour lui à la connexion, et qui reçoit
   **seulement** les capacités de cet utilisateur. Tout ce qu'il lance est
   son descendant (N8 : les enfants meurent avec le parent ; les quotas des
   enfants sont pris sur ceux du parent, É3 §13.8 et tableau 1022).

Le noyau n'apprend jamais qu'il existe des utilisateurs : c'est le
patron des systèmes à capacités où « l'identité » est la position dans
l'arbre des parents (Genode : le parent fixe tout l'environnement de
l'enfant et lui fournit son budget [S9]). Ce qui change : jusqu'ici, la
seule racine de délégation interactive était le shell (É3 §9.6) ou la
session (É6 §8.1), uniques ; désormais il y en a une par utilisateur
connecté.

**Identité d'un processus = (utilisateur, application).** `permd` calcule
toujours l'identité de l'application (É3 §13.2, B3.6) ; le lanceur
appartient à un utilisateur, et ce numéro est **fixé par `sessiond` dans
l'étiquette de lanceur** que reçoit la session de cet utilisateur :
la session ne peut pas lancer « au nom de » quelqu'un d'autre. Numéro 0 =
le système (services lancés par `init`).

| Genre de compte | Rôle | Ce qu'il peut | Ce qu'il ne peut jamais |
|---|---|---|---|
| **Utilisateur** | ordinaire | ses fichiers, ses applications, installer **pour lui** une application signée d'un dépôt de confiance (§10) | lire les fichiers d'un autre ; changer le système |
| **Administrateur** | utilisateur + rôle `admin` | approuver, **action par action et après une nouvelle authentification**, une action du système : créer ou supprimer un compte, installer pour tous, ajouter un dépôt, régler la politique du pare-feu, mettre à jour le système, lire le journal des connexions | lire ou modifier les **données** d'un autre utilisateur (aucune capacité ne les lui donne, et elles sont chiffrées sous la clé de l'autre, §7) ; se donner une autorisation d'application sans invite ; garder une élévation ouverte |
| **Invité** | éphémère | une session sans mot de passe, si l'administrateur l'a activée | survivre à la déconnexion : son sous-arbre est chiffré par une clé aléatoire jamais écrite, détruite à la fermeture (effacement cryptographique), puis supprimé |

**Pas de super-utilisateur omnipotent.** « Administrateur » n'est pas une
autorité ambiante : c'est le droit de faire **ouvrir** à un service du
système (`permd`, `geoded`, `fwd`, `accountd`) une invite
d'approbation qui exige le mot de passe de l'administrateur. Le service
fait l'action avec **sa** capacité ; l'administrateur n'en reçoit aucune.
Une approbation vaut pour une action nommée (« Installer Fichiers pour
tous les utilisateurs »), pas pour une durée. Raison (sécurité d'abord) :
pas de `sudo` qui laisse une fenêtre de 5 minutes, pas de jeton d'élévation
volable. Coût : une saisie de mot de passe par action d'administration
(rare sur un poste personnel).

Au moins un administrateur doit exister ; `accountd` refuse de retirer le
rôle au dernier.

## 2. Services, noms, responsabilités

Trois composants nouveaux, tous en espace utilisateur, tous petits :

| Composant | Rôle | Taille visée | Lancé par | Relancé par |
|---|---|---|---|---|
| `accountd` | comptes, vérification des mots de passe, limitation des essais, hiérarchie de clés, journal des connexions (par `logd`) | < 2 500 lignes (hors crates d'Argon2id et d'AEAD) | `init` (second temps) | `init` ; les sessions ouvertes ne sont pas touchées |
| `sessiond` | sessions : premier démarrage, ouverture, verrouillage, déverrouillage, bascule, fermeture ; seul à créer une `session` (ou un shell de connexion) | < 1 500 | `init` (second temps, après `accountd`, `permd`, le compositeur) | `init` ; voir §16 |
| écran de connexion | étape 3 : un **mode** de la console (pas de processus de plus) ; étape 6 : `greeter`, application système au rôle `system-ui` (comme `picker`, É6 §5.4), qui ne dessine que dans la couche `system` | < 1 200 (étape 6) | `sessiond` | `sessiond` |

`session` (É6 §8.1) **reste** le lanceur des applications d'un
utilisateur, mais il y en a désormais **une par utilisateur connecté**,
enfant de `sessiond`. Le nom `session` est gardé (pas de renommage dans É6).

### 2.1 Capacités reçues

| Processus | Reçoit | Ne reçoit jamais |
|---|---|---|
| `accountd` | `fs:system/accounts` (lecture-écriture, domaine système, seul détenteur) ; étiquette « clés » de `fs` (`key_install`, `key_drop`, §7) ; `log` ; `RECEIVE` sur son `Endpoint` ; aléa (`rt::random`, §6.5) ; un quota de 96 Mio de mémoire (Argon2id, §6.1) | l'écran, le clavier, `user` ou `home` de quiconque, toute capacité de lancement |
| `sessiond` | étiquette « sessions » d'`accountd` (`authenticate`, `create_account` au premier démarrage, `open_guest`) ; étiquette « lanceur racine » de `permd` (fabrique les étiquettes de lanceur **par utilisateur**) ; `fs` : `users/` en administration restreinte (`create_domain_dir`, ouvrir `users/<uid>/home`) ; étiquette « sessions » du compositeur (étape 6 : `lock`, `unlock`, `switch_to`, `session_open`) ou de la console (étape 3) ; budget de mémoire et de processeur à partager entre sessions | le contenu des fichiers (il ouvre la poignée de `home` et la **transmet**, sans y lire), les mots de passe (ils vont de l'écran de connexion à `accountd`, §6.3) |
| `greeter` | connexion au compositeur au rôle `system-ui` limitée à l'écran de verrouillage ; étiquette « saisie » d'`accountd` (une seule méthode : `verify`) ; `resources`, `locale` | `fs`, toute capacité de lancement, toute autre fenêtre |
| `session` (par utilisateur) | étiquette de lanceur `permd` portant `uid` ; `home` de l'utilisateur ; connexion au compositeur étiquetée par le numéro de session ; sa part de quota | le `home` d'un autre utilisateur ; `users/` |

### 2.2 Interfaces (signatures Rust, crate `silex-proto-account` 1.0)

Les messages suivent les règles d'É2 §7 (disposition fixe, sans
allocation, `hello` versionné). Une méthode n'est servie que sur
l'étiquette qui la porte : un client qui tient « saisie » ne peut pas
appeler `create_account`.

```rust
pub type Uid = u32;              // 0 = système ; 1..=0xFFFF_FFFE comptes ; jamais réemployé
pub struct AccountInfo {
    pub uid: Uid,
    pub display_name: Text<64>,  // UTF-8 borné, sans contrôles bidirectionnels
    pub role: Role,              // User | Admin | Guest
    pub monogram: IconId,        // ou avatar pré-rastérisé gardé par accountd
    pub locale: LocaleTag,       // langue préférée (écran après connexion)
    pub keymap: KeymapId,        // disposition du clavier à la saisie (§14)
}

/// Étiquette « sessions » (seul détenteur : `sessiond`).
pub trait AccountSessions {
    fn list_visible(&self, out: Memory) -> Result<u16, AccountError>;       // §9 : vide si la liste est masquée
    fn authenticate(&self, ticket: VerifyTicket) -> Result<Authenticated, AccountError>;
    fn open_guest(&self) -> Result<Authenticated, AccountError>;
    fn close(&self, uid: Uid) -> Result<(), AccountError>;                   // retire les clés de fs (§7)
    fn first_boot_state(&self) -> FirstBoot;                                 // NoAccount | Ready
    fn create_first_admin(&self, req: NewAccount, secret: Memory) -> Result<Recovery, AccountError>;
}

/// Étiquette « saisie » (écran de connexion, invites d'administration).
pub trait AccountEntry {
    /// `secret` : Memory du client, au plus 1 024 octets UTF-8, lue une fois,
    /// copiée puis effacée chez accountd. Le résultat n'est jamais rendu
    /// à l'écran de connexion : il ne reçoit qu'un ticket opaque à remettre
    /// à sessiond, ou un refus générique.
    fn verify(&self, who: Who, secret: Memory) -> Result<VerifyTicket, Refused>;
}

/// Étiquette « administration » (Réglages › Comptes, via une invite
/// d'approbation ; chaque appel porte un ticket d'approbation à usage unique).
pub trait AccountAdmin {
    fn create(&self, approval: Approval, req: NewAccount, secret: Memory) -> Result<Uid, AccountError>;
    fn remove(&self, approval: Approval, uid: Uid, keep_data: bool) -> Result<(), AccountError>;
    fn set_role(&self, approval: Approval, uid: Uid, role: Role) -> Result<(), AccountError>;
    fn reset_password_destroying_data(&self, approval: Approval, uid: Uid) -> Result<(), AccountError>;
}

/// Étiquette « soi » (donnée à la session d'un utilisateur, pour lui seul).
pub trait AccountSelf {
    fn change_password(&self, old: Memory, new: Memory) -> Result<(), AccountError>; // re-enveloppe la clé, rien à rechiffrer
    fn set_display(&self, name: Text<64>, monogram: IconId) -> Result<(), AccountError>;
    fn ssh_keys(&self, op: SshKeyOp) -> Result<(), AccountError>;                    // §13
}

pub enum Who { Uid(Uid), Name(Text<64>) }      // Name : connexion où la liste est masquée
pub enum Refused { Generic, Delayed { retry_after_ms: u32 } } // jamais « compte inconnu »
pub struct VerifyTicket([u8; 32]);             // aléatoire, usage unique, vaut 30 s
pub struct Authenticated { pub uid: Uid, pub role: Role, pub session_key_slot: KeySlot }
```

Côté `sessiond`, pour le compositeur (étape 6) et la console (étape 3) :

```rust
pub trait SeatControl {                        // étiquette « sessions » du compositeur
    fn session_open(&self, sid: SessionId, uid: Uid) -> Result<(), SeatError>;
    fn switch_to(&self, sid: SessionId) -> Result<(), SeatError>;    // §11
    fn lock(&self, sid: SessionId) -> Result<(), SeatError>;          // §10
    fn show_greeter(&self, mode: GreeterMode) -> Result<(), SeatError>; // Login | Unlock(uid) | FirstBoot
    fn session_close(&self, sid: SessionId) -> Result<(), SeatError>;
}
```

## 3. Arbre de fichiers et domaines (Ardoise)

Remplace la vue à un seul utilisateur d'É3 §9.3–9.6 (`user`, `appdata/<id>`) :

```
racine
├── system/              domaine système (uid 0), jamais chiffré par utilisateur
│   ├── apps/<id>/       geoded seul écrit (GÉ 5.2) — code commun à tous
│   ├── crystals/        idem
│   ├── accounts/        accountd seul : un fichier par compte (§5)
│   ├── appdata/org.silex.<service>/{config,cache,data}   services (uid 0)
│   └── log/             logd
└── users/<uid>/         un sous-arbre par compte, nommé par numéro (jamais par nom)
    ├── home/            ce qu'on appelait `user` : documents de l'utilisateur (domaine genre `user`)
    └── appdata/<app>/{config,cache,data}   bacs à sable par (utilisateur, application)
```

- **Identité d'un domaine** : le champ `identité u64` de l'enregistrement
  de domaine (AR 5.11) devient `uid (32 bits hauts) ‖ application (32 bits
  bas, numéro attribué par permd)`. `0 ‖ 0` = système ; `uid ‖ 0` = le
  `home` de l'utilisateur. **Aucun changement de format** : c'est la
  sémantique d'un champ déjà réservé à `permd`. À écrire dans AR 5.11
  avant la première image livrée (jalon 3.4).
- **Quota par utilisateur** : les domaines d'Ardoise sont plats. Plutôt
  que des domaines hiérarchiques (changement de format), `permd` et
  `sessiond` **réservent** : la somme des limites des domaines d'un
  utilisateur ne dépasse jamais son allocation (réglée par
  l'administrateur, par défaut « tout le disque moins la réserve »).
  Coût : un espace réservé mais vide ne sert pas à un autre utilisateur ;
  sans gêne sur un poste à un ou deux comptes.
- **Qui crée** : `sessiond` crée `users/<uid>/home` à la création du compte
  (par `accountd` au premier démarrage) ; `permd` crée
  `users/<uid>/appdata/<app>` à la **première exécution par cet
  utilisateur** (B3.6, inchangé sauf le préfixe). Conséquence pour Géode :
  `geoded` ne peut plus créer les domaines de données à l'installation
  (GÉ 5.2 le prévoit) : il ne connaît pas les utilisateurs futurs (00, I4).

## 4. Ce qui change pour `permd`, les autorisations et les quotas

1. **Étiquette** (B3.6 : `{genre 8 bits ; numéro d'application 32 bits ;
   réservé}`) : les bits réservés portent `uid` (32 bits). L'étiquette
   d'une application est fabriquée par `permd` à partir de l'étiquette de
   **lanceur** qui la demande, qui porte elle-même `uid` ; un lanceur ne
   peut pas choisir l'uid.
2. **Décisions** : `appdata/org.silex.permd/data/<uid>/<app>` — « Toujours »
   accordé par Alice ne vaut pas pour Bob. Le journal des autorisations
   vivantes porte `(uid, app, numéro)`.
3. **Révocation à la déconnexion** : `close` d'une session révoque (suite
   en trois temps de B3.6) toutes les autorisations vivantes de cet `uid`,
   même « Toujours » (elles seront redonnées sans invite au prochain
   lancement, la décision étant gardée).
4. **Quotas** : `prepare` calcule `manifeste ∩ réglages de (uid, app) ∩
   ce qui reste du quota de la session de uid`. La mémoire et le
   processeur sont bornés **par utilisateur** gratuitement : la session est
   le parent, ses enfants sont débités sur elle (N8, N13). Le disque, par
   la réservation de §3.
5. **Invites** : l'invite montre en plus le nom de l'utilisateur **quand
   plusieurs sessions sont ouvertes** (une invite d'une session inactive
   attend que sa session soit au premier plan ; elle n'apparaît jamais
   par-dessus la session d'un autre).
6. **Fichiers** : le sélecteur (`picker`) ne voit que le `home` de la
   session active ; il n'existe aucun sélecteur « tous les utilisateurs ».
7. **Approbations d'administration** : nouvelle méthode `permd.approve(
   action, demandeur) -> Approval` ; `permd` ouvre une invite
   d'**authentification d'administrateur** (texte du catalogue système,
   liste des administrateurs, mot de passe) ; la saisie va de l'écran
   (console ou compositeur) à `accountd.verify`, jamais à `permd` ni au
   demandeur ; `permd` reçoit un ticket, l'échange contre `Approval` à
   usage unique, lié à l'action nommée. Un utilisateur ordinaire voit la
   même invite et y tape le mot de passe d'un administrateur présent
   (comme l'invite d'identifiants de Windows).

## 5. Ce qui est stocké, où, sous quelle protection

Un fichier par compte : `system/accounts/<uid>` (binaire versionné,
CRC32C, écrit en temporaire puis `rename` remplaçant, comme les décisions
de `permd`). Domaine système, lisible et inscriptible par `accountd` seul.

| Champ | Taille | Rôle |
|---|---|---|
| version, uid, rôle, drapeaux (désactivé, liste masquée…) | 16 o | — |
| nom affiché, monogramme, langue, disposition | ≤ 160 o | écran de connexion **avant** déverrouillage (donc en clair) |
| repère personnel de l'écran de connexion | ≤ 32 o | §8 ; en clair (il protège contre une application, pas contre qui est devant l'écran) |
| paramètres Argon2id `(m, t, p, version 0x13)` | 16 o | §6.1 |
| sel | 16 o | aléatoire (`rt::random`), un par compte et par changement de mot de passe |
| clé maîtresse enveloppée `UMK` | 32 + 24 + 16 o | XChaCha20-Poly1305 (nonce 24, étiquette 16) sous `KEK` |
| enveloppe de récupération | 32 + 24 + 16 o | `UMK` sous une clé tirée de la **clé de récupération** (§12) |
| emplacements réservés : TPM, clé matérielle | 2 × 128 o | §6.4 ; nuls en v1 |
| compteur d'échecs, instant du dernier échec (monotone et UTC), dernier succès | 24 o | §6.2 |
| clés publiques SSH autorisées | ≤ 16 × 128 o | §13 |

**Pas de vérificateur à part** : le mot de passe est juste si et
seulement si l'enveloppe de `UMK` s'ouvre (l'étiquette AEAD fait office de
vérificateur). Une attaque hors ligne coûte donc un Argon2id complet par
essai, et rien d'autre ne fuit (pas de hachage rapide à côté). C'est le
schéma de FileVault : le mot de passe déverrouille une hiérarchie de clés,
et changer de mot de passe ne rechiffre rien [S6].

## 6. Authentification

### 6.1 Argon2id : paramètres chiffrés et justifiés

`KEK = HKDF-SHA-256(Argon2id(mot de passe NFC, sel, m, t, p, 32 octets), "silex.kek.v1" ‖ uid)`.

| Paramètre | Valeur par défaut | Plancher (refus en dessous) | Justification |
|---|---|---|---|
| variante | Argon2id, version 0x13 | — | résiste aux canaux auxiliaires et au calcul sur GPU ; recommandée par OWASP et par la RFC 9106 [S1, S2] |
| mémoire `m` | **64 Mio** (65 536 Kio) | 64 Mio | seconde option recommandée de la RFC 9106 (« t=3, p=4, m=2^16 ») pour une machine où 2 Gio ne sont pas disponibles [S2] ; 3,4 fois le minimum d'OWASP (19 Mio, t=2) pensé pour des **serveurs** à forte charge [S1] — un poste fait une vérification à la fois, il peut payer plus. 2 Gio (première option) dépasserait de loin la cible « bureau au repos < 64 Mio » (É6 16.1) |
| passes `t` | **3** | 3 | RFC 9106, seconde option [S2] |
| voies `p` | **4** | 1 | RFC 9106 [S2] ; calculées sur la réserve de fils d'`accountd` (`rt::pool`) ; sur un seul cœur, même résultat, plus lent |
| sel | 16 octets | 16 | RFC 9106 (128 bits) [S2] |
| sortie | 32 octets | — | RFC 9106 (256 bits) [S2] |
| durée visée | 0,3 à 1 s | — | **calibrée à la création** : `accountd` mesure une passe ; si elle prend < 0,3 s, il double `m` (jusqu'à 256 Mio) puis `t` ; les paramètres sont rangés dans l'enregistrement, relevés à la prochaine connexion réussie si le plancher monte. Non mesuré : chiffres à confirmer au jalon 3.8 |

Mot de passe : normalisé NFC (sinon « é » composé ou décomposé
donnerait deux mots de passe), 1 024 octets au plus (au-delà, refus avant
hachage : pas de déni de service par mot de passe géant [S3]).

Longueur minimale : **15 caractères** sans second facteur, **8** avec une
clé matérielle ou un TPM à anti-martèlement (NIST SP 800-63B-4 : 15 pour un
mot de passe seul facteur, 8 en multi-facteur ; aucune règle de
composition ; pas de changement périodique ; liste de mots de passe
compromis) [S4]. La liste de blocage (les 100 000 plus courants) est
embarquée compressée dans `accountd` (≈ 300 Kio, non mesuré ; source et
licence à vérifier). Question U3 de 00.

Crates : `argon2` et `blake2` de RustCrypto [S10], `chacha20poly1305`,
`hkdf`, `sha2`. État d'audit, vérifié par Obsidienne le 2026-12-11
(sa conception, D10) : `argon2` n'a **jamais été audité** ;
`chacha20poly1305` l'a été par NCC Group en février 2020, mais sur la
série 0.3, que la version employée ne reprend plus ; `hkdf`, `sha2`,
`blake2`, `zeroize` et `subtle` n'ont aucun audit connu. La règle
« primitive cryptographique auditée » n'est donc pas tenue : **écart
assumé**, commun à `accountd` et à Obsidienne (CE §4.7, décision du
contrôleur du 2026-12-11) — versions épinglées, toutes listées dans
`docs/dependencies.md` avec leur état d'audit, vecteurs de test de la
RFC 9106 §5 rejoués sur l'hôte [S2], vérification croisée contre la
référence C d'Argon2 figée en vecteurs, audit exigé avant toute 1.0.

### 6.2 Limitation des essais et verrouillage

Par compte, compteur **persistant** (écrit *avant* la vérification,
remis à zéro après un succès : couper le courant pendant l'essai ne
l'efface pas — non sourcé, patron classique) :

| Échecs consécutifs | Délai imposé avant l'essai suivant |
|---|---|
| 1 à 4 | aucun |
| 5 à 9 | 30 s |
| 10 à 19 | 2ⁿ⁻⁹ min, plafonné à 15 min |
| 20 à 99 | 15 min |
| 100 | mot de passe **désactivé** ; seule la clé de récupération (§12) ou un administrateur (qui détruit alors les données, §12) rouvre le compte |

Le plafond de 100 est celui de NIST [S4] ; au rythme ci-dessus, 100 essais
demandent plus de 20 heures. Le délai est calculé sur `clock_now(Monotonic)`
pour la session courante et sur l'instant UTC rangé pour une relance
(changer l'heure du système ne le raccourcit pas : il garde le maximum
des deux). Le délai s'applique aussi au **chemin de déverrouillage** et
aux **approbations d'administration**. Le message est toujours le même :
« Mot de passe incorrect. » puis, s'il y a délai, « Nouvel essai possible
dans 30 s » (aucune différence entre compte inconnu, désactivé ou mot de
passe faux [S3]).

### 6.3 Trajet du secret

```
touches ──▶ console (é3) / compositeur → greeter (é6) ──Memory──▶ accountd
                                                        │ Argon2id, ouvre UMK
                                         ticket opaque ◀┘   │ key_install(uid, dérivées)
greeter ──ticket──▶ sessiond ──authenticate(ticket)──▶ accountd ──▶ fs
```

Le secret ne traverse que trois processus : celui qui lit le clavier
(console ou compositeur, déjà de confiance pour toute frappe : É3 §17.1),
l'écran de connexion, `accountd`. Il ne passe jamais par `sessiond`,
`permd`, `logd`, ni dans un message (une `Memory` du client, copiée puis
mise à zéro par `zeroize`). L'écran de connexion efface son champ à
chaque envoi.

### 6.4 Places prévues : clé matérielle, TPM

- **TPM 2.0** (après l'étape « matériel réel ») : `KEK = HKDF(Argon2id(…)
  ‖ secret_tpm)` où `secret_tpm` est scellé au TPM sous une politique de
  PCR (chaîne de démarrage mesurée, `03-galet-sur-jaspe.md` §7 et
  `02-…` §5) **et** sous le compteur d'anti-martèlement du TPM. Effet : une
  attaque hors ligne sur un disque volé est impossible sans la puce ; et
  la limitation des essais est faite par le matériel (le TPM a son propre
  plafond d'échecs [S7]). Pilote `tpm` (CRB ou TIS en MMIO) : processus à
  part, sa seule fenêtre MMIO, client unique `accountd`. Exigence de
  Galet : mesurer le noyau et l'image de démarrage (02 §5).
- **Clé matérielle** (FIDO2 `hmac-secret`, USB) : `KEK` mêlé à la sortie
  HMAC de la clé ; exige un pilote USB (hors feuille de route actuelle).
  Emplacement réservé dans l'enregistrement, rien d'autre.

### 6.5 Aléa

Sels, `UMK`, tickets, clés d'invité : `rt::random` = `RDSEED`/`RDRAND`
mêlés dans un ChaCha20 par processus (CE 4.6, décision 8 : pas de
générateur dans le noyau). **Sans `RDRAND`** (CE : « placement aléatoire
faible »), `accountd` **refuse de créer une clé** et le dit
(`accounts: no hardware entropy, account creation refused`) tant qu'une
autre source n'existe pas (`virtio-rng`, TPM) : une clé maîtresse tirée du
TSC serait devinable. 02 §3 propose la source.

## 7. Chiffrement par utilisateur (Ardoise) : ce qu'il faut réserver dès maintenant

Hiérarchie (patron de fscrypt v2 : une clé maîtresse, des clés dérivées
par HKDF, jamais la maîtresse employée directement [S5]) :

```
mot de passe ─Argon2id─▶ KEK ─ouvre─▶ UMK (256 bits, aléatoire, par utilisateur)
                                       └─HKDF-SHA-512(UMK, "ardoise\0" ‖ UUID du volume ‖ n° de domaine)─▶ clé de domaine
                                                                          └─ HKDF(…, n° d'objet) ─▶ clé d'objet
```

- `accountd` installe dans `fs` les **clés de domaine** de l'utilisateur
  connecté (`key_install(uid, slot, Memory)`) et les efface de sa mémoire ;
  `fs` les garde (verrouillées en mémoire, jamais écrites) jusqu'à
  `key_drop(uid)` à la déconnexion. Une poignée sur un domaine sans clé
  rend `Locked`.
- **Ce qui est chiffré** : contenu **et noms** des domaines `home` et
  `appdata` des utilisateurs (genres `user`, `config`, `cache`, `data`
  dont l'uid ≠ 0). `system/` ne l'est pas (code public, son intégrité
  viendra des empreintes de Géode et d'un démarrage vérifié).
- **Chiffrement authentifié** : contrairement à fscrypt, qui ne garantit
  pas l'intégrité (AES-XTS) [S5], Ardoise doit refuser un bloc modifié
  hors ligne — AR 2.1 dit déjà « une somme juste n'authentifie rien ».
  Proposition : XChaCha20-Poly1305 (ou AES-256-GCM-SIV) par bloc de 4 Kio,
  nonce = dérivé de `(n° d'objet, bloc logique, génération de naissance)`
  — la copie sur écriture garantit qu'un bloc n'est jamais réécrit sous
  la même génération, donc jamais deux fois le même nonce ; l'étiquette de
  16 octets **remplace** la somme CRC32C pour ces objets.
- **Verrouiller l'écran ne retire pas les clés** (comme FileVault [S6]) :
  les applications de la session continuent. Une classe « clés retirées au
  verrouillage » (à la manière des classes de protection d'iOS, non
  sourcé) est YAGNI.

**À réserver dans le format v1 d'Ardoise avant la première image (jalon
3.4)** — rien de cela n'est livré, mais tout est nul ou refusé en v1 :

| Où (AR) | Réservation | Pourquoi maintenant |
|---|---|---|
| 5.4, « fonctions incompatibles » | bit 0 = `ENCRYPTION` | un lecteur v1 doit refuser un volume chiffré au lieu de lire du bruit |
| 5.11, domaine | `identité u64` = `uid ‖ app` (§3) ; `clé u32` = numéro d'emplacement de clé (0 = clair), **déjà réservé** | sémantique figée avant les premières données |
| 5.9, nœud d'objet, drapeaux `34..36` | bit 0 = `ENCRYPTED` (contenu et noms) | — |
| 5.9, octets `80..96` (réservés) | **nonce d'objet de 16 octets** (entrée de la dérivation de la clé d'objet, comme fscrypt [S5]) | évite de déplacer des champs plus tard |
| 5.8, étendue | pour un objet `ENCRYPTED`, étendue **v2 de 48 octets** (somme de 8 octets remplacée par une étiquette par bloc rangée dans un bloc d'étiquettes, ou étendue limitée à 1 bloc) — **à trancher par Ardoise** ; en v1 : un objet `ENCRYPTED` est refusé | la forme de l'étiquette décide du rangement |
| 5.10, arbre de dossier | clé = nom **chiffré** (déterministe par dossier, AES-256-CTS ou SIV) ; longueur stockée ≤ 255 : nom clair ≤ 239 octets dans un dossier chiffré | l'ordre du parcours devient celui du chiffré : `ls` trie côté client (déjà le cas pour l'affichage localisé) |
| 5.9, rangement 0 (en ligne) | le contenu en ligne d'un objet chiffré est chiffré avec le nœud | — |

## 8. Chemin de confiance de l'écran de connexion

Le problème : une application qui dessine un faux écran de connexion
plein écran et récolte le mot de passe (*login spoofing* [S8]). Défenses,
cumulées :

1. **Personne d'autre ne peut dessiner l'écran de connexion.** Il vit dans
   la couche `system` (É6 §5.4), que seuls le compositeur et les processus
   `system-ui` lancés par `sessiond` atteignent ; à l'étape 3, c'est la
   console, propriétaire unique de l'écran (É3 §10). Une application peut
   l'**imiter** dans sa fenêtre ; elle ne peut ni couvrir le panneau ni la
   couche système.
2. **Personne d'autre ne peut capter les touches.** Pendant le mode
   connexion, verrouillage ou approbation, le compositeur (ou la console)
   n'envoie **aucune** entrée à aucun client ; aucun protocole n'injecte
   d'entrées (É6 §9.2).
3. **Séquence d'attention sécurisée (SAS) : `Ctrl+Alt+Suppr`**, interceptée
   par le compositeur (étape 6) ou la console (étape 3), **jamais**
   transmise : elle fait toujours apparaître le vrai écran (connexion,
   verrouillage, ou menu « Verrouiller / Changer d'utilisateur / Se
   déconnecter » dans une session). C'est le principe de la SAS : une
   combinaison que seul le système peut voir, avant toute saisie de
   mot de passe [S11]. **Proposé : exigée** avant la saisie à l'écran de
   connexion et de déverrouillage (« Appuyez sur Ctrl+Alt+Suppr pour vous
   connecter »), réglable par l'administrateur. Une imitation qui affiche
   la même phrase ne sert à rien : la vraie combinaison la fait
   disparaître. Question U2 de 00. Conflit vérifié : `Ctrl+Alt+Retour
   arrière` est déjà réservé (fermeture forcée, É6 §5.6) ; `Ctrl+Alt+Suppr`
   ne l'est pas. Sous QEMU, le banc envoie la combinaison par QMP
   (`send-key`), sans dépendre du raccourci de l'interface de QEMU.
4. **Repère personnel** (charte 7.1, É6 §9.2) : après le choix du compte,
   l'écran montre le mot choisi par l'utilisateur (gardé par `accountd`,
   §5 ; jamais transmis à une application). Il protège contre une
   application, pas contre une personne qui regarde l'écran.
5. **Plein écran borné** : une application en plein écran ne couvre jamais
   une bande système de 4 px en tête d'écran qui porte la couleur
   `cadre_systeme` quand la couche système a le focus (règle à ajouter à
   É6 §5.4 ; zone grise relevée en 02).
6. **Rien n'apparaît spontanément sous les doigts** : le verrouillage
   automatique (inactivité) ferme les entrées des clients *avant* de
   dessiner l'écran ; les touches tapées dans la seconde qui suit
   l'apparition sont jetées (armement de 500 ms des invites, É3 §13.4).

## 9. Ouverture et fermeture de session

**Ouverture** (étape 6 ; l'étape 3 fait la même suite en texte) :

1. `sessiond` → compositeur `show_greeter(Login)` ; liste des comptes
   visibles (`list_visible`) ou champ « Nom » si la liste est masquée.
2. SAS, choix du compte, saisie → `accountd.verify` → ticket ;
   `sessiond.authenticate(ticket)` → `Authenticated { uid, role, slot }`
   (les clés de domaine sont déjà dans `fs`).
3. `sessiond` crée l'étiquette de lanceur `permd` pour `uid`, ouvre
   `users/<uid>/home`, crée la `session` de l'utilisateur avec son budget
   (mémoire, part, cœurs), sa langue (`locale` par utilisateur : la
   capacité `locale` est étiquetée par `(uid, app)` au lieu de `app`),
   puis `session_open(sid, uid)` et `switch_to(sid)`.
4. `session` lance le `desktop` de l'utilisateur et restaure son thème.

**Fermeture** : `session` demande la fermeture des applications
(`close_requested`, 5 s), les tue sinon ; `sessiond.close(uid)` →
`permd` révoque, `accountd.close` → `fs.key_drop(uid)` ; les poignées
encore vivantes sur ses domaines rendent `Locked` ; `logd` note la
déconnexion. **Mort de `sessiond`** : voir §16.

## 10. Verrouillage d'écran

- Déclencheurs : SAS → « Verrouiller », `Super+L`, inactivité (5 min par
  défaut, réglable), fermeture du capot (plus tard).
- `sessiond.lock(sid)` → le compositeur cesse **immédiatement** de
  composer les surfaces de la session (l'écran ne montre que le fond et
  l'écran de verrouillage du `greeter`), cesse de leur livrer entrées et
  `frame_done` (les applications tournent, à l'arrêt de rendu), cache les
  notifications (le nombre seulement, sans contenu).
- Déverrouiller = `verify` du même compte (limitation §6.2), sans retirer
  ni réinstaller les clés. « Changer d'utilisateur » est offert depuis
  l'écran verrouillé.
- La console de l'étape 3 a le même mode (`lock` dans le shell ; SAS).

## 11. Changement rapide d'utilisateur

- Plusieurs sessions ouvertes ; **une seule active**. Le compositeur
  garde une scène par session ; seules les surfaces de la session active
  sont composées, reçoivent des entrées, `frame_done` et le presse-papiers.
- **Presse-papiers par session** ; capture d'écran limitée à la session
  active ; une application d'une session inactive ne peut ni lire l'écran,
  ni recevoir de touche, ni ouvrir d'invite visible (§4.5).
- Bascule : SAS → « Changer d'utilisateur » → écran de connexion →
  `switch_to`. Jamais sans authentification de la session de destination.
- Coût mémoire : une deuxième session ≈ `desktop` + ses applications
  (≈ 5 Mio + applications, É6 16.1) ; la cible « bureau au repos < 64 Mio »
  vaut pour une session.

## 12. Premier démarrage, récupération

**Premier démarrage** (aucun compte : `first_boot_state() == NoAccount`) :
`sessiond` lance l'assistant (`greeter` en mode `FirstBoot` ; console à
l'étape 3) : langue, disposition du clavier, nom, mot de passe (deux fois,
avec la règle de longueur), repère personnel, puis **clé de
récupération** : 24 groupes de 4 caractères en base 32 de Crockford
(120 bits), montrée une fois, à recopier, redemandée en partie pour
vérification. Le premier compte est administrateur. Aucun réseau n'est
requis.

**Mot de passe oublié** : la clé de récupération ouvre l'enveloppe de
récupération et permet d'en choisir un nouveau. Sans elle, un
administrateur peut **réinitialiser en détruisant les données**
(`reset_password_destroying_data` : nouvelle `UMK`, domaines de
l'utilisateur vidés). Il n'existe **aucune** porte dérobée : c'est le prix
du chiffrement par utilisateur ; l'écran le dit au premier démarrage.

## 13. Connexion en console (étape 3), graphique (étape 6), SSH (étape 7)

| Étape | Écran de connexion | Après connexion |
|---|---|---|
| 3 | console en **mode connexion** : grille masquée, la ligne système devient l'écran (`[Silex] Appuyez sur Ctrl+Alt+Suppr`, liste numérotée des comptes, champ masqué par `•`) ; texte du catalogue système | `sessiond` crée le **shell** de l'utilisateur avec `home` (au lieu de `user`) |
| 6 | `greeter` dans la couche système (charte : cadre système, bande, repère) | `session` + `desktop` de l'utilisateur ; le terminal reçoit le `home` de la session qui l'a lancé |
| 7 | `sshd` (service, `listen tcp 22 local`, É7 7.8) | voir ci-dessous |

**SSH** : clés publiques autorisées rangées **dans l'enregistrement
d'`accountd`** (§5), pas dans `home` — `home` est chiffré et illisible tant
que l'utilisateur n'est pas connecté. `sshd` ne vérifie pas lui-même la
signature d'un utilisateur : il présente le défi signé à
`accountd.verify_ssh(uid, données de session, signature)` (Ed25519 ;
crate auditée choisie en 7.7). **Mot de passe par SSH désactivé par
défaut** (pas d'essais en ligne depuis le réseau). Une session SSH par clé
d'un utilisateur **non connecté localement** s'ouvre avec `home`
**verrouillé** (`Locked`) ; la commande `unlock` lui demande son mot de
passe (limitation §6.2), ce qui installe ses clés. Clés d'hôte de `sshd` :
`system/appdata/org.silex.sshd/data`, lisibles par `sshd` seul.

## 14. Journalisation, localisation

**Journal des connexions** (`logd`, fichier `system/log/auth`, lisible par
un administrateur dans Réglages, après approbation) : instant UTC, uid
(jamais le nom tapé : un « nom » inconnu est souvent un mot de passe tapé
au mauvais endroit — non sourcé, constat courant ; noté « compte inconnu »),
méthode (console, graphique, SSH + adresse), résultat (`ok`, `refused`,
`delayed`, `disabled`), déverrouillages, bascules, approbations
d'administration (action, approbateur). Codes stables
(`auth.refused`, `auth.delayed`) traduits à l'affichage (É3 §14). Le
dernier succès et le nombre d'échecs depuis sont montrés à l'utilisateur
après sa connexion.

**Localisation** : avant connexion, langue et disposition **du système**
(service `locale`, réglées au premier démarrage) ; après le choix d'un
compte, l'écran passe à sa langue et sa disposition (enregistrement en
clair, §5). **La disposition active est toujours affichée** à côté du
champ et changeable (`Super+Espace`) : un mot de passe tapé en AZERTY sur
une disposition QWERTY est la première cause d'échec (non sourcé). Les
pluriels et formats (« dans 2 minutes ») passent par `silex-l10n`.

## 15. Modèle de menace

### 15.1 Attaquants

| N° | Attaquant | Tient | Veut |
|---|---|---|---|
| U1 | Application hostile d'Alice | ses capacités (bac à sable) | le mot de passe d'Alice, les données de Bob, l'administration |
| U2 | Utilisateur local ordinaire (Bob) | sa session | les données d'Alice, l'administration |
| U3 | Passant devant l'écran | clavier, écran, quelques minutes | ouvrir une session, deviner un mot de passe |
| U4 | Voleur du disque ou de la machine éteinte | tout le disque | les données des utilisateurs (hors ligne) |
| U5 | Attaquant réseau | port 22 | ouvrir une session, savoir quels comptes existent |
| U6 | Service compromis (`fs`, compositeur, `sessiond`, `accountd`) | ses capacités | étendre son pouvoir |

### 15.2 Attaques et défenses

| Attaque | Défense | Reste |
|---|---|---|
| Force brute en ligne (écran) | délais §6.2, plafond 100, SAS | ≈ 100 essais par jour au plus après le 20ᵉ échec |
| Force brute en ligne (SSH) | mot de passe SSH désactivé ; si activé : même compteur que l'écran | — |
| Force brute hors ligne (disque volé) | Argon2id 64 Mio × 3 passes (≥ 0,3 s par essai sur la machine, plus cher sur GPU) ; pas de vérificateur rapide ; plus tard TPM (§6.4) | un mot de passe faible reste faible : longueur ≥ 15 et liste de blocage |
| Faux écran de connexion (U1) | couche système, SAS exigée, aucune entrée aux clients, repère personnel (§8) | un utilisateur qui tape son mot de passe sans SAS dans une fenêtre |
| Vol de session (U2, U1) | une `session` par uid, étiquettes de lanceur non falsifiables, presse-papiers et capture par session ; tickets à usage unique 30 s | — |
| Escalade vers l'administration | aucune autorité ambiante ; approbation par action, mot de passe d'un admin saisi sur le chemin de confiance, ticket lié à l'action | un administrateur qui approuve sans lire |
| Canal temporel sur l'existence d'un compte | réponse générique ; pour un nom inconnu, `accountd` calcule un Argon2id **factice** avec les paramètres par défaut et un sel dérivé du nom (HMAC d'un secret local), et renvoie après le même temps [S3] ; liste visible masquable ; SSH par clé seulement | la liste visible révèle les comptes à qui est devant l'écran : choix assumé, masquable |
| Accès physique, machine allumée et verrouillée | entrées coupées aux clients ; DMA par un port (Thunderbolt…) : IOMMU (02, jalon 2.5) | attaque à froid sur la mémoire : hors champ (comme AR 2.1) |
| Accès physique, démarrage d'un autre système | données chiffrées par utilisateur ; `system/` modifiable hors ligne → démarrage mesuré et vérifié (02 §5) | tant que Galet ne vérifie rien : un noyau piégé peut capter le mot de passe à la connexion suivante (*evil maid*) — **risque assumé et affiché jusqu'au jalon de démarrage vérifié** |
| `accountd` compromis | voit les mots de passe au passage et les `UMK` | c'est la base de confiance des comptes : petit, sans réseau, sans écran |
| `fs` compromis | lit les données des utilisateurs **connectés** | ne lit pas celles des déconnectés (clés absentes) |
| compositeur ou console compromis | voit toutes les frappes | déjà de confiance (É3 §17.1, É6 §15.1) |

## 16. Pannes et relances

| Ce qui tombe | Qui relance | Effet |
|---|---|---|
| `accountd` | `init` | sessions ouvertes intactes (clés déjà dans `fs`) ; un essai en cours échoue une fois (« réessayez ») ; compteurs relus |
| `greeter` | `sessiond` | l'écran de connexion revient ; saisie perdue |
| `sessiond` | `init` | **toutes les sessions sont fermées** (elles sont ses enfants, N8) et les clés retirées : c'est pourquoi `sessiond` est petit et ne fait rien d'autre. Alternative écartée : sessions enfants d'`init` (rendrait `init` plus gros, 02) |
| `fs` | `init` | les clés installées sont perdues → `sessiond` est notifié et **verrouille** toutes les sessions ; le déverrouillage réinstalle les clés (`accountd` les redérive : il faut le mot de passe) |

## 17. Découpage en jalons

| Jalon | Étape | Contenu | Preuve (scénario QEMU) |
|---|---|---|---|
| réservations (pas de jalon) | 3.3–3.4 (Ardoise), 3.6 (`permd`) | `identité = uid ‖ app` ; bits et octets réservés de §7 ; arbre `users/<uid>/` ; étiquette `permd` avec uid ; décisions par uid | les scénarios existants, chemin `users/1/…` |
| **3.8** (nouveau, après le shell) | 3 | `accountd`, `sessiond`, mode connexion de la console, SAS, Argon2id, délais, premier démarrage en texte, clé de récupération, déconnexion, `lock`, deux comptes, journal | `login` (bon et mauvais mot de passe, même message, durées comparées), `login-delay` (horloge : 5ᵉ échec → 30 s), `login-two-users` (Alice ne voit pas `users/2`), `login-sas` (un programme qui imite l'écran ne reçoit pas `Ctrl+Alt+Suppr`), `first-boot`, `accounts-restart` |
| **3.9** (nouveau) | 3 (Ardoise) | chiffrement authentifié par domaine, noms chiffrés, `key_install/key_drop`, `Locked`, invité à effacement cryptographique | `fs-encrypt` (image lue par l'outil hôte : aucun nom ni contenu clair ; bloc modifié → refus), `fs-locked` (déconnexion → `Locked`), `guest` |
| 6.4 (amendé) | 6 | `session` par utilisateur, enfant de `sessiond` | `desktop` inchangé |
| **6.5** (nouveau, les suivants décalés d'un rang) | 6 | `greeter`, verrouillage, bascule, presse-papiers par session, approbations d'administration en interface, Réglages › Comptes | `gui-login`, `gui-lock` (aucune frappe livrée pendant le verrouillage), `gui-switch` (capture : rien de la session inactive), `admin-approve` |
| 7.8 (amendé) | 7 | `sshd` par clé via `accountd`, `unlock` | `ssh-server` + `ssh-locked-home` |
| plus tard | matériel réel | pilote `tpm`, scellement, démarrage mesuré (Galet) | — |

Numérotation : insérer 3.8 et 3.9 décale les versions des étapes 4 à 7
(É3 §19 calcule 0.(15+N).0) ; insérer 6.5 décale 6.5–6.8. Coût : des
renvois à mettre à jour (README, `exigences-entre-projets.md`) ; aucune
version n'est publiée d'ici là.

**Développable et testable sur l'hôte dès maintenant** (`no_std` +
`alloc`, sans `unsafe`, Miri, fuzzing à graine imprimée) :
`silex-account-core` (format de l'enregistrement, lecture hostile,
automate de limitation avec horloge simulée, Argon2id factice à temps
égal, calibration), `silex-proto-account` (codage, `BadMessage`),
hiérarchie de clés (vecteurs RFC 9106 et RFC 5869), automate des sessions
(connexion, verrouillage, bascule, fermeture, pannes) dans
`silex-comp-core` ou `silex-seat-core`, simulation du chiffrement dans
`ardoise-sim` (coupures pendant un changement de clé).

## 18. Projet : nouvelle pierre ou Silex ?

**Recommandation : Silex.** Comptes et sessions sont la **politique** du
système et sa base de confiance, au même titre que `permd`, la console et
`locale`, que la découpe de l'étape 3 garde dans Silex pour cette raison
([découpage de l'étape 3](../plans/etape-3/00-decoupage.md), « Découpage en projets ») ; ils changent avec
`permd` et `rt` ; un dépôt à part synchroniserait trois versions. La
partie pure (`silex-account-core`) reste isolable. **Nom réservé** si la
partie grandit (TPM, clés matérielles, annuaire) : **Cornaline** — la
pierre des sceaux gravés de l'Antiquité, qui authentifiaient leur
porteur (non sourcé ici) ; elle tient dans la famille des pierres et dit
ce qu'elle fait. Question U1 de 00.

## Sources

- [S1] OWASP, *Password Storage Cheat Sheet*, section Argon2id — https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html
- [S2] RFC 9106, *Argon2 Memory-Hard Function*, §4 et §7.4 (options recommandées) — https://www.rfc-editor.org/rfc/rfc9106.txt
- [S3] OWASP, *Authentication Cheat Sheet*, « Authentication Responses » (message générique, temps de traitement) et longueur maximale — https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html
- [S4] NIST SP 800-63B-4, « Password Verifiers » (15 / 8 caractères, pas de composition, pas de changement périodique) et « Rate Limiting » (≤ 100 échecs) — https://pages.nist.gov/800-63-4/sp800-63b.html
- [S5] Documentation du noyau Linux, *fscrypt* (« Key hierarchy », HKDF-SHA512, nonce par fichier, absence d'authentification) — https://www.kernel.org/doc/html/latest/filesystems/fscrypt.html
- [S6] Apple, *Volume encryption with FileVault in macOS* (hiérarchie de clés, changement de mot de passe sans rechiffrer) — https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web
- [S7] ArchWiki, *Trusted Platform Module* (PCR, scellement, PIN et `MAX_AUTH_FAIL`) — https://wiki.archlinux.org/title/Trusted_Platform_Module
- [S8] Wikipédia, *Login spoofing* — https://en.wikipedia.org/wiki/Login_spoofing
- [S9] Genode Foundations 23.05, *Recursive system structure* (le parent fixe l'environnement et le budget de l'enfant) — https://genode.org/documentation/genode-foundations/23.05/architecture/Recursive_system_structure.html
- [S10] RustCrypto, *password-hashes* (crate `argon2`) — https://github.com/RustCrypto/password-hashes
- [S11] Wikipédia, *Secure attention key* — https://en.wikipedia.org/wiki/Secure_attention_key
- [S12] Qubes OS, *GUI virtualization*, « Security markers on dom0 windows » (cadre coloré et nom de la VM dessinés par le système) — https://doc.qubes-os.org/en/latest/developer/system/gui.html
