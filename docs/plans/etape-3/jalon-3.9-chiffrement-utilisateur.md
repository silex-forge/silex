# Jalon 3.9 — chiffrement authentifié par utilisateur

> **Statut : proposition**, écrite le 2026-12-11 et versée dans le dépôt Silex le même jour. Décisions dont elle part (décidé le 2026-12-11) : chiffrement **authentifié** par utilisateur dans le format v2 d'Ardoise — bit de fonctionnalité incompatible, drapeau par objet, nonce de 16 octets, identité de domaine utilisateur ‖ application, clés dérivées jamais écrites, **une étiquette de 16 octets par étendue** ([synthèse du matin](../../design/exigences-2026-12-11.md)) ; **code de `fs` dans Ardoise, intégration dans Silex** (confirmé par le contrôleur) ; coffre `vaultd` dans un domaine chiffré par `fs`, seconde couche chiffrée par `vaultd` ([synthèse de l'après-midi](../../design/exigences-2026-12-11b.md)). Depuis le 2026-12-11, la version de Silex est **découplée des jalons** (CE §5) : ce plan ne cite aucune version.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « 00 » = [découpage](00-decoupage.md) ; « UC » = [comptes et connexion](../../design/comptes-et-connexion.md) ; « CO » = [coffre de mots de passe](../../design/coffre-de-mots-de-passe.md) ; « PP » = [placement des pilotes](../../design/placement-des-pilotes.md) ; « B3.x » = plans de cette étape ; « AR » = conception d'Ardoise (dépôt Ardoise, `docs/design/conception.md`).

**Objectif :** les domaines `home` et `appdata` de chaque utilisateur
(uid ≠ 0) sont chiffrés et **authentifiés** sur le disque : un disque lu
hors ligne ne montre aucun contenu clair de ces domaines, un bloc modifié
hors ligne est **refusé** (jamais lu comme valide) ; `fs` ne tient les
clés d'un utilisateur que pendant qu'il est connecté ; une poignée sur
un domaine sans clé rend `Locked` ; la session d'invité est effacée par
destruction de sa clé ; `system/` reste en clair.

**Conception :** UC §7 (hiérarchie de clés), §9, §15 et §16 ; AR §5.13
« réservé au chiffrement authentifié » (dans le format v2 d'Ardoise,
**en préparation dans l'arbre de travail d'Ardoise au 2026-12-11, non
committé** : à relire à la tête committée avant la tâche 1) ; É3 §19 ;
CO §5.2 (domaine `org.silex.vault`).

**Où vit le code :** le **format et le cœur** (dérivation des clés
d'objet, scellement et ouverture d'une étendue, refus) dans **Ardoise**
(jalon d'Ardoise à fixer par Ardoise, après A.5) ; dans **Silex** :
l'étiquette « clés » du service `fs`, `key_install`/`key_drop`, `Locked`,
l'intégration avec `accountd` (B3.8), l'invité, les scénarios. Coût : deux
dépôts touchent `fs` ; Silex épingle Ardoise (`ardoise.rev`).

**Taille (hors tests) :** côté Ardoise, `ardoise-crypt` < 1 200 ; côté
Silex, étiquette « clés » et `Locked` dans `fs` < 400, invité < 300.

## Préalables

| Préalable | Où | État au 2026-12-11 |
|---|---|---|
| Format v2 d'Ardoise avec les réservations de §5.13 (bit `ENCRYPTION`, drapeau `ENCRYPTED`, nonce d'objet, identité `(utilisateur, application)`, algorithme et version de clé par domaine, étendue de 72 octets avec son nonce) | Ardoise | **committé** (Ardoise 0.3.0, `e5dcfd8` ; tête `e408666`, 0.3.1) ; Ardoise lit le v2 et n'écrit pas encore en ligne |
| Écriture, lots atomiques, quotas (A.2), service `fs` en écriture (A.5, B3.4) | Ardoise, Silex | à faire |
| `accountd` : `UMK`, `key_install`/`key_drop` appelés (inopérants avant ce jalon) | B3.8 | proposé |
| AEAD (`chacha20poly1305`, auditée par NCC Group en 2020 sur la série 0.3 seulement), `hkdf`, `sha2`, `zeroize` (aucun audit connu), pris **par Onyx** seulement ; `ardoise-crypt` et `fs` ne dépendent que d'Onyx (décision de l'utilisateur du 2026-12-11) | Onyx ; Ardoise et Silex l'épinglent | à faire ; **écart assumé** (CE §4.7 ; contrôleur, 2026-12-11) : versions épinglées, vecteurs officiels, vérification croisée, audit avant toute 1.0 |

## Ce que les jalons suivants attendent de ce jalon

- **Obsidienne O.4** (O-X6) : le domaine `org.silex.vault` de l'uid est chiffré
  par `fs` sous la clé de domaine de l'utilisateur (première couche) ;
  `vaultd` chiffre en plus chaque entrée sous sa propre hiérarchie
  (`VWK` tirée d'`UMK`, CO §4.1) : `fs` compromis ne lit rien du coffre.
- **6.5** : verrouillage graphique sans retrait des clés de `fs` ;
  bascule d'utilisateur avec deux jeux de clés installés.
- **K-A3** (PP §4.1) : la mesure de bout en bout est faite **sans**
  chiffrement (critère de placement) et **avec** (coût du chiffrement,
  publié à part : il est le même pilote dedans ou dehors).

## Décisions

### Hiérarchie et dérivation (UC §7)

```
mot de passe ─Argon2id─▶ KEK ─ouvre─▶ UMK (256 bits, par utilisateur, accountd seul)
   UMK ─HKDF-SHA-512("ardoise\0" ‖ UUID du volume ‖ n° de domaine)─▶ clé de domaine   (remise à fs)
        clé de domaine ─HKDF(nonce d'objet)─▶ clé d'objet                             (calculée par fs, jamais écrite)
```

Aucune clé n'est écrite sur le disque : le domaine ne porte que
l'algorithme et la version de clé (AR §5.13). Changer le mot de passe ne
rechiffre rien (`UMK` réenveloppée seulement, B3.8).

### Étendue authentifiée (format v2 d'Ardoise)

- Une étendue d'un objet `ENCRYPTED` est l'**unité authentifiée** :
  XChaCha20-Poly1305, étiquette de 16 octets rangée dans l'étendue de
  72 octets (32 + nonce de 24 + 16) ; longueur ≤ 16 blocs (64 Kio).
- **Nonce aléatoire de 24 octets, rangé dans le pointeur** avec
  l'étiquette (étendue de 72 octets), tiré de l'aléa à chaque écriture
  de l'étendue (*décision du contrôleur du 2026-12-11, amende la
  proposition initiale, qui dérivait le nonce de `(nonce d'objet, bloc
  logique de début, génération de naissance)`*). Raison : un nonce dérivé
  se répète si la génération revient en arrière (panne avant validation
  du superbloc, instantané, image copiée) ; avec 192 bits d'aléa la
  collision est négligeable. Coût : 24 octets de pointeur de plus et un
  tirage d'aléa par étendue (`rt::random`, qui refuse sans entropie).
  Le nonce d'objet de 16 octets reste l'entrée de la dérivation de la
  clé d'objet.
- Données associées : `(UUID du volume, n° de domaine, n° d'objet, bloc
  logique, génération)` : une étendue déplacée d'un objet ou d'une
  position à l'autre est refusée.
- L'étiquette **remplace** la somme CRC32C pour ces étendues ; une
  étiquette fausse rend `Corrupt` (jamais les octets).
- Réécriture partielle : relire, ouvrir, rechiffrer et réécrire toute
  l'étendue (jusqu'à × 16) ; `fs` taille plus court les étendues des
  fichiers réécrits au hasard (choix de l'écrivain, permis par le
  format).

### Noms — Q-3.9-1, répondue le 2026-12-11

UC §7 demande des **noms chiffrés**. **Décidé par le contrôleur le
2026-12-11 (fin d'après-midi)** : Ardoise **réserve dans son format v2**
le chiffrement des noms de fichiers ; Silex ne livre pas de format qui
devrait changer pour les cacher.

*État réel, relu dans le dépôt Ardoise le 2026-12-12* : le format v2 est
**committé** (Ardoise 0.3.0, `e5dcfd8` ; tête `e408666`, 0.3.1) : la
conception réserve les noms chiffrés sous le bit `ENCRYPTION` : drapeau
`ENCRYPTED` d'un dossier = noms chiffrés, longueur des noms stockés sur
16 bits, nom stocké = étiquette de 16 octets ‖ nom chiffré rempli au
multiple de 32 (48 à 272 octets), construction à vecteur synthétique (SIV)
dont l'étiquette, hachage à clé du nom, permet la recherche par nom sans
le révéler ; clés des noms dérivées de la clé de domaine, jamais écrites ;
refusé en v2, non implémenté. La primitive côté Onyx n'est que « à
proposer » (feuille de route d'Onyx §3.2).

Ce qui reste en clair, même alors, et que le manuel administrateur dira :
la **longueur** des noms à 32 octets près, les **tailles** des fichiers
et la forme de l'arbre. Le chiffrement effectif des noms suit celui des
contenus (`ardoise-crypt`, après A.5) ; 3.9 les chiffre si Ardoise les a
écrits d'ici là, sinon 3.9 livre les noms en clair **sur un format qui
les prévoit déjà**, limite affichée. Inscrite dans
`exigences-entre-projets.md` (AR-Q391).

### Interfaces

Côté Ardoise (`ardoise-crypt`, `no_std` + `alloc`, sans `unsafe`) :

```rust
pub struct DomainKey(Zeroizing<[u8; 32]>);
pub struct ObjectKey(Zeroizing<[u8; 32]>);
pub fn object_key(domain: &DomainKey, object_nonce: &[u8; 16]) -> ObjectKey;
pub struct ExtentAad { pub volume: Uuid, pub domain: u32, pub object: u64, pub logical: u64, pub generation: u64 }
pub fn seal_extent(key: &ObjectKey, aad: &ExtentAad, plain: &[u8], out: &mut [u8], tag: &mut [u8; 16]) -> Result<(), CryptError>;
pub fn open_extent(key: &ObjectKey, aad: &ExtentAad, sealed: &[u8], tag: &[u8; 16], out: &mut [u8]) -> Result<(), CryptError>; // BadTag : rien n'est écrit dans `out`
pub trait KeyRing { fn domain_key(&self, domain: u32) -> Option<&DomainKey>; }       // fourni par le service fs
```

Côté Silex (`silex-proto-fs`, mineure ajoutée ; étiquette « clés », seul
détenteur `accountd`) :

```rust
pub trait FsKeys {
    /// Installe les clés de domaine de `uid` (dérivées par accountd), copiées puis effacées de la Memory.
    fn key_install(&self, uid: Uid, slot: KeySlot, keys: Memory, count: u16) -> Result<(), FsError>;
    /// Retire toutes les clés de `uid` ; les poignées ouvertes sur ses domaines rendent Locked ensuite.
    fn key_drop(&self, uid: Uid) -> Result<(), FsError>;
    /// Domaine neuf chiffré (premier démarrage, invité) : fixe algorithme et version de clé.
    fn encrypt_domain(&self, domain: DomainRef, cipher: Cipher, key_version: u32) -> Result<(), FsError>;
}
// FsError gagne : Locked (domaine chiffré sans clé installée).
```

Dans `fs` : les clés vivent dans une réserve à part, verrouillée en
mémoire, mise à zéro au `key_drop` et à la mort du processus ; `fs` est
marqué `secret` (pas de vidage mémoire). Relance de `fs` : les clés sont
perdues, `sessiond` verrouille toutes les sessions, le déverrouillage
les fait réinstaller (UC §16).

### Invité

Compte `Guest` : `UMK` tirée à l'ouverture, jamais enveloppée sous un
mot de passe, jamais écrite ; à la fermeture, `key_drop` puis
`clear_domain` des domaines de l'invité : effacement **cryptographique**
(même sans le vidage, le contenu est illisible).

### Modèle d'exécution

| Composant | Fils | État partagé | Séquentiel | Tests |
|---|---|---|---|---|
| `fs` (clés) | fils de service existants (B3.4) | anneau de clés : un écrivain (`key_install`/`key_drop`), lecteurs sans verrou par instantané | `key_drop` : barrière comme la révocation (B3.6) | modèle « lecture pendant `key_drop` » : jamais d'octets clairs après la barrière |

## Preuves

Tests **d'abord**, sur l'hôte et sous Miri :

- `ardoise-crypt` : vecteurs de XChaCha20-Poly1305 et d'HKDF ; tirage
  d'aléa lu par étendue et rangé dans le pointeur (relu à l'ouverture, même
  après coupure) sur toutes les suites d'écritures d'`ardoise-sim` (10⁵
  suites, coupures comprises) ; étiquette, données
  associées, longueur, bloc logique ou génération modifiés → `BadTag` et
  `out` intact ; étendue déplacée d'un objet à l'autre → refus.
- `ardoise-sim` : coupure à chaque octet écrit pendant un lot sur un
  domaine chiffré → l'image se monte sur une génération validée, aucune
  étendue n'est lue sans étiquette juste.
- Outil hôte (`ardoise check --keys <fichier>`) : vérifie un volume
  chiffré avec les clés données ; sans clés, vérifie la structure et
  signale les domaines chiffrés comme non lus.
- **Scénarios QEMU** :

| Scénario | Prouve | Échec |
|---|---|---|
| `fs-encrypt` | Alice écrit un fichier au motif connu ; après l'arrêt, l'outil hôte lit l'image **sans clé** : le motif n'apparaît nulle part dans les blocs ; avec les clés de test : contenu exact | motif trouvé en clair |
| `fs-tamper` | `xtask` change un octet d'une étendue chiffrée hors ligne ; au démarrage suivant, la lecture rend `Corrupt` et `logd` le note ; aucune donnée fausse rendue | octets rendus |
| `fs-locked` | déconnexion d'Alice → une poignée gardée par un service de test rend `Locked` ; reconnexion → le fichier se relit | octets lus sans clé |
| `fs-keys-restart` | `fs` tué → sessions verrouillées ; déverrouillage → clés réinstallées, fichiers relus | session restée ouverte sans clés |
| `guest` | invité écrit un fichier, se déconnecte ; l'outil hôte avec toutes les clés de test connues ne le relit pas | fichier lisible |
| `vault-domain` (préparé pour O.4) | le domaine `org.silex.vault` d'Alice est chiffré par `fs` (vérifié par l'outil hôte) | domaine en clair |
| `fs-encrypt-bench` | K-A3 avec chiffrement : E/S/s et processeur par E/S publiés à côté de K-A3 sans chiffrement | — (mesure) |

## Ce qui se teste sur l'hôte

Tout `ardoise-crypt`, la simulation des coupures sur domaine chiffré,
l'outil hôte, `FsKeys` contre un `fs` simulé, le modèle de `key_drop`.
Sur QEMU seulement : `Locked` de bout en bout, relance de `fs`, invité,
mesures.

## Tâches

1. (Ardoise) Relire §5.13 à la tête committée ; `ardoise-crypt` et ses
   propriétés ; écriture et lecture des étendues de 72 octets ; outil
   hôte avec `--keys`.
2. (Silex) `silex-proto-fs` : mineure `FsKeys`, `Locked` ; tests de
   codage.
3. (Silex) `fs` : réserve des clés, `key_install`, `key_drop` avec
   barrière, `encrypt_domain`, marquage `secret`.
4. (Silex) `accountd` (B3.8) : dérivation des clés de domaine, appel à la
   connexion et à la déconnexion, domaines des nouveaux comptes chiffrés.
5. (Silex) Invité ; `fs` relancé → verrouillage par `sessiond`.
6. Scénarios ; mesure `fs-encrypt-bench`.
7. Manuels (administrateur : ce qui est chiffré et ce qui ne l'est pas,
   noms en clair si Q-3.9-1 est retenue, clé de récupération ; utilisateur :
   « vos fichiers sont illisibles sans votre mot de passe » ; développeur :
   `Locked`) ; README ; É3 amendée.

## Critères de fin

- Tous les scénarios passent, avec et sans KVM, en `@kpti` et `@flat`,
  sous `-smp 1` et `-smp 4`.
- Aucune clé ni aucun octet clair d'un domaine utilisateur sur l'image
  (vérifié par `fs-encrypt` et `guest`).
- Coût du chiffrement publié (K-A3 avec et sans), aucune cible
  bloquante à ce jalon.
- Q-3.9-1 tranchée le 2026-12-11 (réservation dans le v2 d'Ardoise) ;
  reste à écrire dans É3 et dans le manuel ce qui est chiffré à la fin du
  jalon (noms chiffrés ou en clair sur un format qui les prévoit).

## Laissé aux jalons suivants

- Clés retirées au verrouillage (classe de protection) : YAGNI (UC §7) ;
  seul `vaultd` efface ses clés au verrouillage (CO §4.1).
- TPM, démarrage mesuré : matériel réel.
- Rotation des clés de domaine (version de clé > 0) : plus tard.

## À vérifier

- Usage `no_std` de `chacha20poly1305`. Son audit (NCC Group, février
  2020) portait sur la série 0.3 et ne couvre pas la version employée
  (relevé par Obsidienne, D10) : écart assumé, CE §4.7 ; vecteurs de la
  RFC 8439 et du brouillon XChaCha20 de l'IRTF, vérification croisée
  contre OpenSSL figée en vecteurs.
- Débit de XChaCha20-Poly1305 par cœur sous KVM (non mesuré ; PP §1.2
  l'estime de 1,5 à 3 Go/s).
- Que la tête committée d'Ardoise porte les réservations de §5.13 avant la
  tâche 1.
