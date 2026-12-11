# Jalon 3.6 — `permd` : identité, bac à sable, invites, révocation, quotas

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Depuis le 2026-12-11, la version de Silex est découplée des jalons (CE §5) : les numéros de version cités ne sont plus que des repères (ancienne règle jalon 3.N → 0.(15+N).0) ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « A… » = exigences de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`) ; « X…, D… » = Géode (`docs/design/conception.md`) ; « J » = Jaspe (`docs/architecture.md`).

> **Amendé le 2026-12-11** ([exigences du 2026-12-11](../../design/exigences-2026-12-11.md)) : Identité d'un processus = **(utilisateur, application)** (décidé le 2026-12-11) : l'étiquette de lanceur porte le numéro d'utilisateur, fixé par `sessiond` ; les décisions sont mémorisées par utilisateur ; **`permd` crée les domaines de quota à la première exécution, par utilisateur** (et non Géode à l'installation), sous `users/<uid>/appdata/<app>/` ; méthode `approve` pour les actions d'administration (pas de super-utilisateur : l'administrateur approuve chaque action après une nouvelle authentification).

**Objectif :** le courtier `permd` calcule l'identité de tout programme
lancé (jamais déclarée), lui crée ses dossiers `config`, `cache`, `data`
avec leurs domaines de quota, rend au lanceur **l'image exacte qu'il a
identifiée** (scellée), fixe les quotas, ouvre les invites sur la ligne
système, mémorise les décisions, révoque **complètement** (y compris les
poignées fabriquées pendant la révocation) et survit à sa relance.

**Conception :** É3 §9.6 (politique), §13 (tout), §17 ; Géode X3, X4,
D35–D38 ; Pyrite A11, A12 ; É6 §8.1 (dossiers « obtenus de `permd` »),
§9 (`restore`) ; plan Basalte 1.6 (N15).

**Version :** tâche k → 0.20.k ; dernière → **0.21.0**.

**Taille (hors tests) :** `permd` < 2 000 ; `silex-proto-perm` < 500 ;
`perm-core` (moteur de décision pur) < 800 ; `NetPolicy` < 300.

## Ce que les jalons suivants attendent de ce jalon

- L'**étiquette de lanceur** complète : le shell (3.7) lance tout par
  elle ; `session` (étape 6) aussi.
- L'étiquette d'administration (lister, révoquer, réinitialiser, régler
  les quotas, **jamais accorder**) : commande `perms` (3.7), Réglages
  (étape 6).
- Méthodes réservées pour l'étiquette **installateur** (Géode X3) :
  numéros fixés, servies quand Géode G.9 arrive (G.7 avant sa renumérotation de 0.4.2 ; Q-G).

## Décisions

### Étiquettes de `permd`

`{genre (8 bits : application, lanceur, administration, installateur) ;
numéro d'application (32 bits) ; réservé}`. La poignée d'**identité** d'une
application est `SEND` vers `permd` avec genre = application ; seul
`permd` (détenteur de `RECEIVE`) la lit.

### Lancement (étiquette de lanceur) — remplace `register` d'É3 §13.2

```
prepare(source, options) -> Prepared {
    identity: Handle<Endpoint>,       // poignée permd étiquetée
    image: Handle<Memory>,            // scellée : ce que permd a identifié
    config, cache, data: Handle<Endpoint>,  // dossiers fs, autorisation 0
    resources: Handle<Endpoint>,      // RO
    locale: Handle<Endpoint>,         // étiquetée par l'identité (É3 §14.3)
    quotas: Quotas,                   // manifeste ∩ réglages de l'utilisateur
    shown: Text,                      // « Bonjour (org.silex.hello) »
}
source  = Installed(dossier system/apps/<id>) | File(poignée de fichier)
options = { dev: Option<nom>, inheritable: bool }
ended(identity)                       // le lanceur signale la fin (K3)
```

- **Installée** : `permd` compare l'objet du dossier reçu (étiquette lue
  par `handle_info` avec sa preuve `MANAGE` sur `fs`) aux objets de
  `system/apps/*` ; lit `app.manifest` ; l'image vient de `geode-store`
  (Géode X5) quand Géode existe, sinon du fichier `binary` du dossier, par
  `map_readonly`.
- **Non installée** : `permd` lit le fichier **une fois** dans une
  `Memory` à lui, la **scelle**, calcule SHA-256 (`sha2`) sur cette
  `Memory`, et rend cette même `Memory` : le lanceur ne relit jamais le
  fichier (course vérification/usage fermée, 03). Identité
  `local:<empreinte>` ; dossiers `appdata/local.<empreinte 16 hex>/`.
- **Développement** (`dev = nom`) : `appdata/dev.<nom>/`, marquée
  « développement » partout, sans « Toujours ».
- Dossiers absents → `create_domain_dir` ×3 (genres `config`, `cache`,
  `data`, limites du manifeste, É3 §9.6) ; `permd` est **le seul**
  créateur d'`appdata` (I3 : `geoded` le lui demande).
- `ended(identity)` : révoque les autorisations « cette fois » et « tant
  que l'application est ouverte » (une poignée transférée à un tiers ne
  meurt pas avec le processus : É3 §13.5 est corrigé, I17). Si le lanceur
  meurt, ses enfants meurent avec lui (N8 ; mort spontanée : B2 E8) et
  `permd` fait le ménage au prochain `prepare` du même lanceur (liste des
  identités vivantes par lanceur).

### Demandes (`silex-proto-perm` 1.0, sur la poignée d'identité)

Comme É3 §13.3 (`request`, `collect`, `restore`, `release`), plus :
`request` sur une ressource non déclarée → `NotDeclared` ; ressources
sans service à l'étape 3 → `Unavailable` ; `network` : la `NetPolicy`
demandée doit être **incluse** dans une entrée déclarée (vérifié,
`Unavailable` ensuite jusqu'à l'étape 7).

**Ressources du coffre** (ajoutées le 2026-12-11, décision du contrôleur ;
exigence O-X5 d'Obsidienne, ferme l'incohérence 19) — déclarées au
manifeste, numéros fixés dans `silex-proto-perm` 1.0 dès ce jalon :

| Ressource | Ce qu'elle permet | Accordée par | Servie à partir de |
|---|---|---|---|
| `vault:fill` | **demander** un remplissage d'identifiants pour un champ de connexion de l'application (jamais lire le coffre) ; la demande ouvre l'invite du coffre dans la couche système, refusée sans geste récent de l'utilisateur (É6 §5.9) | `permd`, sur déclaration ; aucune invite à l'installation, chaque remplissage est approuvé par `vaultd` | O.5 (bureau) ; à l'étape 3 : `Unavailable` |
| `vault:ssh-sign(<clé>)` | demander à l'agent de `vaultd` une **signature** par une clé SSH nommée (la clé ne sort jamais) | `permd`, invite « Laisser *application* signer avec la clé *nom* ? » (cette fois, tant qu'ouverte, toujours) | O.6 (agent SSH) ; client SSH en 7.7 |

Les deux sont dans la liste des ressources mémorisées par utilisateur,
révocables par `perms` (3.7) et par les Réglages (étape 6) ; ni l'une ni
l'autre ne transmet de poignée vers `vaultd` à l'application (O-P :
aucune application ne lit le coffre).

### Chemin de décision (un seul fil, É3 §4.7)

`request` → décision mémorisée ? → sinon invite (console, 3.5) → choix
(notification) → pour `files` : **sélecteur texte** sur la ligne système
(chemin relatif à `user`, complétion) → fabrication : `fs.mark(poignée,
numéro)` → journal (fichier temporaire, `rename` remplaçant, `sync`) →
`Granted`. Au plus une invite ouverte par application ; trois refus en
une minute → `Denied` sans invite jusqu'au prochain lancement ; deux
refus sur deux exécutions → mémorisé.

### Révocation complète (écart K6, 03)

Une poignée peut être fabriquée **après** `endpoint_revoke` par un fil de
`fs` qui a reçu, avant la révocation, une requête portant le numéro :

1. `endpoint_revoke(fs, masque_autorisation, n)` ;
2. `fs.barrier()` (3.3 : toutes les requêtes reçues avant sont finies) ;
3. `endpoint_revoke(fs, masque_autorisation, n)` de nouveau ;
4. `n` en **quarantaine** (non réattribué avant 2¹⁵ autres attributions,
   et jamais tant qu'un jeton `restore` le cite).

Même suite pour tout service que `permd` distribue (à l'étape 3 : `fs`
seulement).

### Mémoire des décisions

`appdata/org.silex.permd/data/` : un fichier par identité (binaire
versionné, somme CRC32C, écrit en temporaire puis `rename` remplaçant) +
journal des autorisations vivantes. Fichier illisible ou somme fausse →
**aucune décision** pour cette identité (on redemande ; jamais un accord
par défaut) et ligne `permd: decisions of <id> unreadable, reset`.

### Quotas

Calculés par `prepare` : mémoire (pages, N), part et cœurs (N13, N14),
domaines (limites de `fs`) ; défauts d'un programme non installé (É3
§13.8). Changement par `perms … quota` : **au prochain lancement** (pas
d'appel pour changer un processus lancé, plan 1.5 ; cohérent avec Jaspe
Q 1).

### Cache

`volume_info` sous 10 % libre → `clear_domain` des `cache` les moins
récemment **préparés** (date du dernier `prepare` gardée par `permd` : Ardoise
n'a pas de date d'accès, I18).

### Modèle d'exécution

| Fils | État partagé | Séquentiel | Tests |
|---|---|---|---|
| 1 fil de décision + `n` lecteurs | registre : un écrivain, instantané immuable publié par échange de pointeur (compteur de références) | **chemin de décision** | modèle de la publication ; `perm-race` |

## Interfaces

- Consommées : `silex-proto-fs` (administration : `mark`, `barrier`,
  `create_domain_dir`, `clear_domain`, `volume_info`, `open_object`) ;
  API d'invite de la console ; `locale` ; `endpoint_revoke` (N15) ;
  `handle_info` avec preuve ; `sha2`.
- Produites : `silex-proto-perm` 1.0 (I11 : la crate est dans Silex,
  Jaspe la consomme) ; `perm-core` ; `NetPolicy`.

## Preuves

- **Hôte** : `perm-core` (propriétés : jamais `Granted` sans choix 2–4 ni
  décision « Toujours » ; `Denied` mémorisé au second refus ; limite de
  fatigue ; « développement » jamais « Toujours ») ; `NetPolicy`
  (inclusion) ; fichiers de décisions hostiles ; modèle de l'instantané.
- **Scénarios QEMU** (lanceur de test `perm-launcher`, étiquette de
  lanceur) :

| Scénario | Prouve | Échec |
|---|---|---|
| `perm-files` | `perm-test` demande `files` → invite ; « 1 » → `denied` ; relance, « 2 » + `note.txt` → `read 42 bytes` | accès sans choix |
| `perm-spoof` | binaire non installé nommé `org.silex.files` → `local:<empreinte>` ; manifeste copié dans `user/` → ignoré | identité usurpée |
| `perm-toctou` | le fichier est réécrit entre `prepare` et `start` → l'enfant exécute l'image hachée (empreinte affichée = empreinte exécutée) | autre image exécutée |
| `perm-race` | deux demandes simultanées pour la même ressource → une invite | deux invites |
| `perm-revoke-race` | 8 fils ouvrent en boucle sous une autorisation pendant sa révocation → **zéro** poignée vivante portant le numéro (fonctionnalité de test de `fs` qui compte les requêtes reçues avec ce numéro après la séquence) | une poignée survit |
| `perm-restart` | `permd` tué : décisions relues ; ticket en attente → `Restarted` ; poignées données valides | décision perdue |
| `perm-fatigue` | 3 refus en 1 min → `Denied` sans invite | invite de plus |
| `quota-mem` | `hog` → `OUT_OF_MEMORY` à 64 Mio ; `ping-test` continue | — |
| `quota-cpu` | `spin` à 20 % sur 1 cœur ; `ping-test` p99 < 2 ms | p99 dépassé |
| `quota-disk` | `data` refusé au-delà de 16 Mio ; `cache`, `config` à part | — |
| `sandbox` | capacités = exactement `config cache data resources term permd locale log` ; deux identités ne se voient pas ; reset garde `data` ; vidage de `cache` en cours → `NotFound`, pas de faute ; `--dev` deux binaires → mêmes dossiers | une capacité de plus |

## Tâches

1. `perm-core`, `NetPolicy` (tests d'abord).
2. `silex-proto-perm` 1.0.
3. `permd` : identité (installée, locale avec image scellée, `dev`),
   bacs à sable, `prepare`, `ended`.
4. Demandes, invites, sélecteur texte, mémoire des décisions.
5. Révocation complète (barrière) ; fonctionnalité de test de `fs`.
6. Quotas ; vidage des caches.
7. `perm-launcher`, clients de test, scénarios ; mesure p99.
8. Manuels (utilisateur : invites, choix, durées ; administrateur :
   `permd`, fichiers de décisions ; développeur : manifeste, `rt::perm`) ;
   README ; É3 amendée (§13.2 `prepare`, §13.5 « tant que… », §13.6
   révocation en trois temps) ; version 0.21.0.

## À vérifier

- État d'audit de `sha2` (RustCrypto) et fonctionnement `no_std` (É3 §22).
- `endpoint_revoke` atteint-il une poignée en cours de transfert dans une
  réponse rapide (plan 1.6, chemin rapide) ? Sinon la barrière couvre ce
  cas aussi.
