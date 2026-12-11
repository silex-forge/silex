# Jalon 3.8 — comptes et connexion en console

> **Statut : proposition**, écrite le 2026-12-11 et versée dans le dépôt Silex le même jour. Décisions dont elle part (décidé le 2026-12-11) : comptes et sessions **dans Silex** (`accountd`, `sessiond`, nom « Cornaline » réservé) ; `Ctrl+Alt+Suppr` **exigée** avant toute saisie de mot de passe ; 15 caractères au moins, 8 avec TPM ou clé matérielle ; **pas de super-utilisateur** ; identité = (utilisateur, application) ([synthèse du matin](../../design/exigences-2026-12-11.md)) ; coffre `vaultd` à clé issue de la session ([synthèse de l'après-midi](../../design/exigences-2026-12-11b.md)). Depuis le 2026-12-11, la version de Silex est **découplée des jalons** (CE §5) : ce plan ne cite aucune version ; chaque tâche est un commit SemVer de Silex et le CHANGELOG dit quand le jalon est atteint.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « 00 » = [découpage](00-decoupage.md) ; « UC » = [comptes et connexion](../../design/comptes-et-connexion.md) ; « EU » = [tout en espace utilisateur](../../design/tout-en-espace-utilisateur.md) ; « CO » = [coffre de mots de passe](../../design/coffre-de-mots-de-passe.md) ; « GM » = [Géode : mise à jour et magasin](../../design/geode-mise-a-jour-et-magasin.md) ; « B3.x » = plans de cette étape ; « AR » = conception d'Ardoise.

**Objectif :** un démarrage de Silex demande `Ctrl+Alt+Suppr`, puis un
compte et son mot de passe, sur l'écran que seule la console dessine ;
`accountd` vérifie le mot de passe par Argon2id sans jamais garder de
vérificateur à part, ouvre la clé maîtresse `UMK` de l'utilisateur et
limite les essais ; `sessiond` crée le shell de l'utilisateur avec **son**
`home` (`users/<uid>/home`) et **son** étiquette de lanceur `permd` ;
deux comptes ne voient pas les fichiers l'un de l'autre ; le premier
démarrage crée l'administrateur et sa clé de récupération ; `lock`
verrouille la console ; les actions d'administration passent par une
approbation à usage unique.

**Conception :** UC §1 à §17 (fait foi) ; EU V4 (la connexion vit dans
`console`, pas dans `vt` : B3.5), V8 (textes du système hors de
`locale`), V14 (aléa) ; É3 §13 (`permd`), §17 (chemin de confiance), §19
(amendements du 2026-12-11) ; CO §4.1, §5.3, §12 (clé de service du
coffre, génération) ; GM §3.4 (tickets d'approbation de
`geode-sysupdate`).

**Taille (hors tests) :** `accountd` < 2 500 (hors crates d'Argon2id et
d'AEAD) ; `sessiond` < 1 500 ; `silex-account-core` < 1 800 ;
`silex-proto-account` < 600 ; `silex-seat-core` < 800 ; mode connexion de
la console < 500 (dans le plafond de 2 000 lignes de `console`, B3.5).

## Préalables

| Préalable | Où | État au 2026-12-11 |
|---|---|---|
| `rt::random` (`RDSEED`/`RDRAND` → ChaCha20 par processus) ; refus sans source matérielle | B3.1 | proposé |
| `console` scindée de `vt`, mode connexion réservé, SAS interceptée | B3.5 | proposé (réécrit le 2026-12-11) |
| `permd` : étiquette avec `uid`, décisions par `uid`, `approve` | B3.6 | proposé (amendé) |
| Arbre `users/<uid>/`, domaines `user` par uid, identité de domaine `uid ‖ app` | B3.3, B3.4 ; AR | réservations demandées à Ardoise (I6) |
| Primitives (`argon2`, `chacha20poly1305`, `hkdf`, `sha2`, `blake2`, `subtle`, `zeroize`) prises **par Onyx** seulement (décision de l'utilisateur du 2026-12-11 : une seule couche cryptographique), listées dans son `docs/dependencies.md` ; `accountd` ne dépend que d'Onyx | Onyx | à faire (`blake2` absent de l'interface d'Onyx à la date) ; **écart assumé** : aucune n'a d'audit publié couvrant la version employée (CE §4.7 ; décision du contrôleur du 2026-12-11) — versions épinglées, vecteurs officiels, vérification croisée, audit exigé avant toute 1.0 |

## Ce que les jalons suivants attendent de ce jalon

- **3.9** : `accountd` installe les clés de domaine dans `fs`
  (`key_install`, `key_drop`) à la connexion et à la déconnexion ; ce
  jalon livre l'appel, inopérant (`fs` les ignore) tant que 3.9 n'est pas
  là.
- **Obsidienne O.4** (exigences O-X1 à O-X4 d'Obsidienne) :
  `derive_service_key(uid, ServiceKey::Vault)` remise
  à `vaultd` à la connexion **et** à chaque déverrouillage ; un champ de
  48 octets dans l'enregistrement du compte pour la génération du coffre
  (anti-retour, CO §5.3) ; tickets de réauthentification réutilisables par
  `vault-ui` et par la commande `vault`.
- **Géode G.9, G.12 (plans écrits par Géode 0.4.2)** : tickets d'**approbation**
  d'administrateur liés à une action nommée (`install-for-all`,
  `system-update(ensemble, version)`).
- **6.5** : `silex-seat-core` (automate des sessions) réemployé tel quel
  par le compositeur ; `greeter` remplace le mode connexion de la console.
- **7.8** : `verify_ssh` sur l'étiquette « SSH » d'`accountd`.

## Décisions

### Processus et capacités (UC §2.1)

| Processus | Lancé par | Reçoit | Ne reçoit jamais |
|---|---|---|---|
| `accountd` (SV, marqué `secret`) | `init`, second temps | `fs:system/accounts` (seul détenteur) ; étiquette « clés » de `fs` ; `log` ; `rt::random` ; 96 Mio de mémoire | écran, clavier, tout `home`, toute capacité de lancement |
| `sessiond` (SV) | `init`, après `accountd`, `permd`, `console` | étiquette « sessions » d'`accountd` ; étiquette « lanceur racine » de `permd` ; `fs:users/` en administration restreinte ; étiquette « sessions » de la console ; budget à partager | contenu des fichiers, mots de passe |
| `console` (mode connexion) | `init` | étiquette « saisie » d'`accountd` (`verify` seul) ; étiquette « sessions » qu'elle **sert** à `sessiond` | `fs`, toute capacité de lancement |

`secret` au manifeste : **aucun vidage mémoire** dans le rapport de panne
(É3 §19, amendement du 2026-12-11), pages de garde autour de la réserve
des secrets.

### Interfaces (`silex-proto-account` 1.0)

Les traits `AccountSessions`, `AccountEntry`, `AccountAdmin`,
`AccountSelf` et `SeatControl` sont ceux d'UC §2.2, sans changement de
signature. Ajouts de ce plan :

```rust
/// Clés de service dérivées d'UMK, jamais UMK elle-même (UC §7, CO §4.1).
pub enum ServiceKey { Vault }                              // fermé : une variante par service
pub struct ServiceKeyRef(KeySlot);                         // Memory scellée remise au service, effacée après lecture

/// Étiquette « réauthentification » (vault-ui, commande vault, permd.approve).
pub trait AccountReauth {
    /// Revérifie le mot de passe de la session `uid` (saisi sur le chemin de confiance)
    /// et rend un ticket lié à `purpose`, à usage unique, valable 30 s.
    fn reauth(&self, uid: Uid, purpose: ReauthPurpose, entry: VerifyTicket) -> Result<ReauthTicket, Refused>;
}
pub enum ReauthPurpose { VaultReveal, VaultCopy, VaultExport, VaultSettings, AdminApproval(ActionId) }
pub struct ReauthTicket([u8; 32]);

/// Étiquette « service » donnée à vaultd par sessiond (une par session).
pub trait AccountService {
    fn service_key(&self, uid: Uid, which: ServiceKey) -> Result<ServiceKeyRef, AccountError>; // Locked si la session est verrouillée
    fn read_generation(&self, uid: Uid, which: ServiceKey) -> Result<[u8; 48], AccountError>;
    fn write_generation(&self, uid: Uid, which: ServiceKey, value: [u8; 48]) -> Result<(), AccountError>; // refuse une génération inférieure
}

/// Côté console : ce que sessiond lui demande (étape 3), même forme que SeatControl.
pub trait ConsoleSeat: SeatControl {
    fn shell_attach(&self, sid: SessionId, term: Handle<Endpoint>) -> Result<(), SeatError>;
}
```

Erreurs : `AccountError = { Locked, NoSuchSession, Refused(Refused),
Corrupt, NoEntropy, Quota, BadMessage, Incompatible }` ; jamais de
distinction entre compte inconnu, désactivé et mot de passe faux.

### Cœur pur (`silex-account-core`, `no_std` + `alloc`, sans `unsafe`)

```rust
pub struct AccountRecord { /* UC §5, disposition fixe, version 1 */ }
pub fn decode_record(bytes: &[u8]) -> Result<AccountRecord, RecordError>;   // hostile : bornes, CRC32C, réservés nuls
pub fn encode_record(r: &AccountRecord, out: &mut [u8; RECORD_LEN]);

pub struct Argon2Params { pub m_kib: u32, pub t: u32, pub p: u32 }           // planchers : 65 536, 3, 1
pub fn calibrate(measure: impl FnMut(&Argon2Params) -> Duration) -> Argon2Params; // 0,3 à 1 s ; double m puis t
pub fn derive_kek(password_nfc: &[u8], salt: &[u8; 16], uid: Uid, p: &Argon2Params) -> Kek;
pub fn open_umk(kek: &Kek, wrapped: &WrappedKey) -> Result<Umk, Wrong>;     // l'étiquette AEAD fait office de vérificateur
pub fn derive_service_key(umk: &Umk, uid: Uid, which: ServiceKey) -> ServiceKeyBytes; // HKDF-SHA-512, "silex.service.v1"

pub struct Throttle { /* compteur persistant, instants monotone et UTC */ }
pub fn before_attempt(t: &Throttle, now: Instants) -> Result<Throttle, Delay>; // écrit AVANT la vérification
pub fn after_success(t: &Throttle) -> Throttle;
pub fn dummy_work(name: &[u8], local_secret: &[u8; 32]) -> Argon2Input;       // Argon2id factice à temps égal (UC §15.2)

pub fn password_policy(p: &[u8], has_hw_factor: bool, blocklist: &Blocklist) -> Result<(), PolicyError>; // 15 / 8, NFC, ≤ 1 024 octets
pub fn recovery_key(entropy: &[u8; 15]) -> RecoveryText;                     // 24 groupes de 4, base 32 de Crockford
```

Automate des sessions (`silex-seat-core`, pur, horloge et services
simulés) : `Idle → AwaitSas → ChooseAccount → EnterSecret → Verifying →
Open(sid) → Locked(sid) → …`, plus `FirstBoot`. Règle d'or : dans tout
état autre que `Open`, **aucune** touche n'atteint une session.

### Mode connexion de la console (UC §13, B3.5)

- La grille est masquée ; la ligne système devient l'écran :
  `[Silex] Appuyez sur Ctrl+Alt+Suppr pour vous connecter`, puis la liste
  numérotée des comptes visibles (ou un champ « Nom » si la liste est
  masquée), puis le **repère personnel** du compte et le champ masqué
  (`•`, un par caractère saisi, jamais l'écho du caractère).
- `Ctrl+Alt+Suppr` est reconnue par la **console** sur les codes
  physiques (avant toute disposition), jamais transmise à `vt` ni à une
  session ; dans une session ouverte, elle ouvre le menu « Verrouiller /
  Se déconnecter ».
- La saisie va dans un **tampon fixe** de 1 024 octets de la console
  (jamais une chaîne par frappe : CO §1.2 V9), copiée dans une `Memory`
  donnée à `accountd.verify`, puis mise à zéro (`zeroize`) ; la console
  ne reçoit qu'un `VerifyTicket` qu'elle remet à `sessiond`.
- La disposition active est affichée à côté du champ, changeable par
  `Super+Espace` (UC §14).
- Textes : catalogue **système** `login.*` lu par la console depuis
  `resources` (V8), jamais servi par `locale`.

### Premier démarrage, récupération (UC §12)

Assistant en texte, dans la console : langue, disposition, nom, mot de
passe (deux fois, règle de longueur), repère personnel, puis clé de
récupération montrée une fois et **redemandée en partie** (3 groupes
tirés au hasard). Le premier compte est administrateur. Aucun réseau.
Sans source d'aléa matérielle : `accounts: no hardware entropy, account
creation refused` et arrêt propre de l'assistant.

### Approbations (pas de super-utilisateur)

`permd.approve(action, demandeur)` (B3.6) ouvre l'invite
d'authentification d'administrateur **dans la console** ; la saisie suit
le trajet ci-dessus ; `accountd.reauth(…, AdminApproval(action))` rend un
`ReauthTicket` que `permd` échange contre une `Approval` à usage unique,
liée à l'action nommée. Commandes du shell qui l'exigent à ce jalon :
`account add`, `account remove`, `account role` ; plus tard `geode
install --for-all` et `geode system-update` (GM §3.4).

### Verrouillage et déconnexion

`lock` (shell) ou SAS → « Verrouiller » : la console masque la grille,
coupe les entrées des sessions, et demande le mot de passe du même compte
après SAS. Le verrouillage est notifié à `sessiond`, qui le notifie aux
services de la session tenant l'étiquette « verrouillage » (`vaultd` y
efface ses clés, CO §4.1 ; `fs` garde les siennes, UC §7). Déconnexion :
`sessiond.close(uid)` → `permd` révoque (suite en trois temps de B3.6) →
`accountd.close` → `fs.key_drop(uid)`.

### Modèle d'exécution

| Composant | Fils | État partagé | Séquentiel | Tests |
|---|---|---|---|---|
| `accountd` | 1 fil de requêtes + réserve de 4 fils pour Argon2id (`rt::pool`) | aucun hors du fil de requêtes ; un essai à la fois par compte | écriture de l'enregistrement (temporaire puis `rename` remplaçant) | modèle « coupure entre écriture du compteur et vérification » |
| `sessiond` | 1 | — | tout | automate `silex-seat-core` |
| console (mode connexion) | fil d'entrée et fil de rendu de B3.5 | tampon de saisie : fil d'entrée seul | rendu de l'écran de connexion | `login-sas` |

## Preuves

Tests **d'abord**, sur l'hôte et sous Miri, avant toute ligne de service :

- `silex-account-core` : vecteurs de la RFC 9106 §5 (Argon2id) et de la
  RFC 5869 (HKDF) ; enregistrement hostile (fuzzing à graine imprimée :
  tout octet changé → `Corrupt`, jamais de panique) ; aller-retour ;
  `before_attempt` écrit avant (modèle de coupure : couper entre
  l'écriture du compteur et la vérification ne remet jamais le compteur
  à zéro) ; table des délais de UC §6.2 rejouée à l'horloge simulée, y
  compris une horloge UTC qui recule ; `dummy_work` : même nombre
  d'opérations qu'un vrai essai ; `password_policy` (15 / 8, NFC « é »
  composé et décomposé égaux, 1 025 octets refusés avant hachage) ;
  `recovery_key` (aller-retour, faute de frappe sur `O`/`0` et `I`/`1`
  tolérée comme le veut Crockford).
- `silex-seat-core` : propriété « aucune touche vers une session hors
  de `Open` » sur 10⁵ suites d'événements tirées au hasard ; verrouillage
  pendant une saisie ; mort de `sessiond`, d'`accountd`, de `fs` (UC §16).
- `silex-proto-account` : `BadMessage`, `hello`, chaque méthode refusée
  sur une étiquette qui ne la porte pas.
- **Scénarios QEMU** (injection par QMP, `send-key` pour la SAS) :

| Scénario | Prouve | Échec |
|---|---|---|
| `login` | bon mot de passe → shell d'Alice dans `users/1/home` ; mauvais → « Mot de passe incorrect. », même message pour un compte inconnu, durées comparées (écart < 20 %) | message différent ou écart de durée |
| `login-delay` | 5ᵉ échec → « Nouvel essai possible dans 30 s » ; la saisie est refusée avant 30 s (horloge du banc) | essai accepté pendant le délai |
| `login-two-users` | Alice ne peut ni lister ni ouvrir `users/2` ; `run --grant` vers un fichier de Bob → refus | un accès réussi |
| `login-sas` | un programme qui imite l'écran de connexion ne reçoit pas `Ctrl+Alt+Suppr` ; la SAS fait apparaître le vrai écran par-dessus | combinaison livrée au programme |
| `login-no-echo` | aucune ligne `console:` ni de `logd` ne contient un caractère du mot de passe injecté | caractère trouvé |
| `first-boot` | disque sans compte → assistant ; clé de récupération redemandée en partie ; connexion ensuite | compte créé sans clé vérifiée |
| `recovery` | mot de passe oublié → clé de récupération → nouveau mot de passe → les fichiers d'Alice sont intacts | données perdues |
| `lock` | `lock` → grille masquée, touches non livrées, déverrouillage après SAS | touche livrée verrouillé |
| `admin-approve-text` | `account add` par un utilisateur ordinaire → invite d'administrateur ; mauvais mot de passe → refus ; bon → compte créé ; ticket rejoué → refus | approbation sans mot de passe ou rejouée |
| `accounts-restart` | `accountd` tué pendant un essai → « réessayez » une fois ; compteurs relus ; sessions ouvertes intactes | compteur perdu |
| `no-entropy` | fonctionnalité de test qui masque `RDRAND` → création de compte refusée avec la ligne attendue | clé créée |

## Ce qui se teste sur l'hôte

Tout `silex-account-core`, `silex-seat-core`, `silex-proto-account`, la
calibration (sur l'hôte, temps réels consignés à titre indicatif), et le
mode connexion de la console contre une console simulée (`console-sim`
de B3.5). Sur QEMU seulement : la SAS par QMP, les durées comparées,
`no-entropy`.

## Tâches

1. `silex-account-core` : enregistrement, Argon2id et HKDF (vecteurs
   d'abord), `Throttle`, `dummy_work`, politique, clé de récupération.
2. `silex-proto-account` 1.0 (y compris `AccountReauth`,
   `AccountService`).
3. `silex-seat-core` (automate, propriétés d'abord).
4. `accountd` : fichiers de comptes, `verify`, `authenticate`, délais,
   `reauth`, `service_key`, génération du coffre ; journal `auth.*`.
5. Console : mode connexion, SAS, tampon de saisie, assistant de premier
   démarrage, `lock` (dépend de B3.5).
6. `sessiond` : ouverture, fermeture, verrouillage, deux sessions
   (une active à l'étape 3), relances.
7. `permd.approve` relié à `reauth` ; commandes `account` du shell.
8. Scénarios et mesures (durée d'une connexion, mémoire de pointe
   d'`accountd`).
9. Manuels (utilisateur : se connecter, SAS, verrouiller, clé de
   récupération ; administrateur : comptes, approbations, journal
   `auth`, délais ; développeur : `silex-proto-account`) ; README ; É3
   §9.3–9.6 réécrites pour `users/<uid>/`.

## Critères de fin

- Tous les scénarios ci-dessus passent, avec et sans KVM, en `@kpti` et
  `@flat`, sous `-smp 1` et `-smp 4`.
- Durée d'une connexion réussie sur la machine de développement : 0,3 à
  1 s (calibrée), consignée ; mémoire de pointe d'`accountd` ≤ 96 Mio.
- Aucune dépendance tierce hors des crates cryptographiques listées et
  justifiées dans `docs/dependencies.md`.
- Le secret ne traverse que la console, la `Memory` donnée à `accountd`
  et `accountd` (vérifié par `login-no-echo` et par lecture du code
  relue).

## Laissé aux jalons suivants

- Chiffrement effectif des domaines : 3.9.
- `vaultd` et la commande `vault` : Obsidienne O.4 (après 3.9).
- Écran de connexion graphique, bascule rapide : 6.5.
- `sshd` par clé : 7.8. TPM et clé matérielle : matériel réel.
- « Coffre renforcé » à seconde phrase (CO §4.1) : **retenu, facultatif**,
  avec clé de récupération facultative (décision du contrôleur,
  2026-12-11) ; il appartient à Obsidienne et ne demande rien de plus à
  `accountd` (la VSK reste la même ; la seconde phrase est mêlée par
  `vaultd`).

## À vérifier

- `argon2` n'a **jamais été audité** (dit par un mainteneur le
  2026-10-18, relevé par Obsidienne) : écart assumé, compensé par les
  vecteurs de la RFC 9106 et une vérification croisée contre la
  référence C figée en vecteurs (CE §4.7). Licence et source de la liste
  de blocage des mots de passe (≈ 300 Kio, non mesuré).
- QMP `send-key` avec `ctrl-alt-delete` sans que QEMU ne l'intercepte
  (UC §8).
- Calibration : temps d'une passe Argon2id à 64 Mio sous KVM (non mesuré).
