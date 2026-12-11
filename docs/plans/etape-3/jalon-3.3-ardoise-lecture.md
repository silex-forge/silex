# Jalon 3.3 — Ardoise en lecture, service `fs`, démarrage en deux temps

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Depuis le 2026-12-11, la version de Silex est découplée des jalons (CE §5) : les numéros de version cités ne sont plus que des repères (ancienne règle jalon 3.N → 0.(15+N).0) ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « A… » = exigences de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`) ; « X…, D… » = Géode (`docs/design/conception.md`) ; « J » = Jaspe (`docs/architecture.md`).

**Objectif :** une image Ardoise construite sur l'hôte depuis `rootfs/` est
montée par le service `fs` (projet Ardoise) ; un client parcourt l'arbre
par des poignées de dossier aux **étiquettes sans état** et lit chaque
fichier ; toute métadonnée et toute donnée sont vérifiées à la lecture ;
`init` obtient la racine et démarre le second temps ; sans disque valide,
le système continue sans fichiers.

**Conception :** É3 §8 (amendé par [`04`](../../design/etape-3-ardoise.md) §3),
§9.1–9.3, §9.5, §6.3 ; Pyrite A1 (`map_readonly`) ; Fuchsia « Dot Dot
Considered Harmful » (client qui marche les chemins).

**Version :** Silex : tâche k → 0.17.k, dernière → **0.18.0** ; Ardoise :
jalons A.1 à A.4 de ses plans (A.4, service `fs` en lecture, donne
Ardoise 0.5.0), épinglés par `ardoise.rev`. *Versement du 2026-12-11 :
le brouillon disait 0.1.0 → 0.2.0 ; la feuille de route d'Ardoise fait
foi.*

**Taille (hors tests) :** `ardoise-format` < 2 000 ; `ardoise-core`
(lecture) < 1 500 ; `fs` < 1 200 ; `silex-proto-fs` < 600 ; outil hôte
< 800.

## Ce que les jalons suivants attendent de ce jalon

- `silex-proto-fs` **1.0 complet** (les méthodes d'écriture existent et
  rendent `ReadOnly` jusqu'en 3.4) : le protocole ne change plus de
  majeure à l'étape 3.
- Le format v1 figé (04 §3) : 3.4 écrit ce que 3.3 lit.
- `rt::fs` branché : `File`, `Dir`, `open(chemin)`, `read_at`, `list`.
- Méthodes d'administration : `root`, `mark`, `barrier` (3.6), `domain_*`
  (3.4).

## Contraintes générales

Règles communes. En plus : **un disque est hostile** (une somme juste
n'authentifie rien) ; aucune récursion non bornée dans `fs` (profondeur de
l'arbre B+ ≤ 8, radix 6 niveaux) ; aucune allocation proportionnelle à
une valeur lue sur le disque sans borne préalable.

## Décisions

### Étiquette d'une poignée (É3 §9.1, inchangée)

`objet (40 bits) | droits (8 bits : READ, WRITE, CREATE, DELETE, ADMIN,
3 réservés) | autorisation (16 bits)`. `fs` ne garde **aucune** table de
fichiers ouverts. Une poignée transférée en argument (`rename`, `apply`)
est reconnue par `handle_info(h, preuve = RECEIVE de fs)` (N7
complément, livré en 1.4 : `handle_info` prend une preuve).

### Chemin des données (écart K1)

Le corps d'un message fait 256 octets (plan 1.6) : les lectures passent
par une `Memory` du client. **Recommandé** : appel noyau de copie
`memory_write(mem, décalage, tampon, longueur ≤ 1 Mio)` (K1) — `fs` copie
de son cache vers la `Memory` du client sans la projeter. **Repli** si K1
est refusé : `fs` projette la `Memory` reçue, copie, retire la projection
— deux appels et une invalidation de TLB sur les cœurs où `fs` tourne
(plan 1.8, « Cohérence des TLB ») par lecture ; mesuré contre la cible
« < 30 µs en cache ». Lectures ≤ 192 octets : en ligne dans la réponse
(É3 §9.2).

### Protocole `silex-proto-fs` 1.0 (`b"SFS1"`)

Sur une poignée de **dossier** :

| Méthode | Effet | Droit |
|---|---|---|
| `stat()` | genre, taille, dates, droits de la poignée, domaine, usage et limite du domaine | — |
| `open(nom, droits)` | poignée de l'enfant ; droits ⊆ ceux de la poignée ; même autorisation | `READ` |
| `list(curseur: Option<(u64, nom)>, Memory, max)` | entrées `{objet, genre, nom}` écrites dans la `Memory` ; curseur suivant = dernière clé (hachage, nom) ; ordre = ordre des clés (pas alphabétique) | `READ` |
| `create_file(nom)` / `create_dir(nom)` | **`Exists` si le nom existe** (création exclusive, Pyrite A5) ; hérite du domaine du dossier | `CREATE` |
| `remove(nom)` | fichier, ou dossier vide | `DELETE` |
| `rename(nom, cible: poignée, nouveau, remplacer: bool)` | `remplacer` → remplace atomiquement un **fichier** cible existant (Pyrite A5) ; dossier → domaine identique exigé (`CrossDomain`) ; fichier entre domaines → recompté (O(1)) | `DELETE` ici, `CREATE` (et `DELETE` si remplacement) sur la cible |
| `apply(poignées ≤ 4, Memory d'opérations)` | lot atomique (3.4) | selon les opérations |
| `reduce(droits)` | nouvelle poignée, droits réduits, même autorisation | — |

Sur une poignée de **fichier** : `stat`, `read(décalage, longueur ≤ 1 Mio,
Memory, décalage_mémoire)` (ou en ligne ≤ 192 octets), `write` (≤ 1 Mio,
`WRITE`), `truncate` (`WRITE`), `sync`, `reduce`, **`map_readonly()`** →
`Memory` scellée du contenu, **seulement** si le domaine est de genre
`system` et la poignée n'est pas marquée d'une autorisation (une `Memory`
donnée ne se révoque pas, 03) ; une seule copie par objet et par
génération (cache `objet → Memory`).

Réservé à l'étiquette **d'administration** (`init`, `permd`) : `root`,
`mark(poignée, autorisation)`, `barrier()` (rend la main quand toutes les
requêtes reçues avant l'appel sont finies ; sert à la révocation, 3.6 et
03), `create_domain_dir(nom, genre, identité, limite)`,
`domain_usage(domaine)`, `set_domain_limit`, `clear_domain(domaine)` (vide
un dossier de domaine, `cache`), `open_object(objet, droits)` (pour
`restore`, É6 §9 ; seulement si l'objet existe), `volume_info` (espace
libre, réserve, génération, état RO/RW), `scrub(pas)` (3.4).

Erreurs : `NotFound`, `Exists`, `InvalidName`, `AccessDenied`, `NotEmpty`,
`QuotaExceeded`, `NoSpace`, `CrossDomain`, `Corrupted`, `ReadOnly`,
`Restarted`, `Io`, `BadMessage`, `TooBig`.

Noms : 1 à 255 octets UTF-8 valides, sans `/` ni NUL, ni `.` ni `..` →
sinon `InvalidName` ; comparés **octet par octet** (pas de normalisation
Unicode ; l'affichage échappe les contrôles, 3.7).

### `rt::fs`

`rt::fs::open(chemin, droits)` = `resolve` (3.1) puis ouvertures
successives ; `Dir`, `File` (décalage gardé par le client) ; erreurs
stables traduisibles en `std::io::ErrorKind` (É3 §4.5).

### Lecture d'Ardoise (`ardoise-core`)

- Montage : lire les quatre superblocs (0, 1, N−2, N−1) ; garder la
  génération la plus haute dont la somme est bonne ; miroir et primaire
  en désaccord → ligne et réparation au premier lot (3.4) ; aucun valide
  → `fs: no valid superblock`.
- Chaque bloc de métadonnées : somme du pointeur parent, genre, objet,
  génération ≤ génération montée, naissance ≤ génération montée ; sinon
  `Corrupted` pour **cet objet** et `fs: corrupted block <n> (object
  <id>)` (une fois par objet).
- Données : étendue lue en entier et vérifiée (somme de l'étendue) avant
  toute copie au client.
- Bornes : étendue hors volume, chevauchement d'étendues d'un même fichier,
  taille > étendues, arbre B+ désordonné, radix qui revient vers un niveau
  supérieur → `Corrupted`.

### Cache

8 Mio, 16 éclats (hachage du numéro de bloc), un `Mutex` par éclat, LRU
par éclat ; blocs vérifiés une fois à l'entrée dans le cache.

### Démarrage en deux temps (É3 §6.3)

`init` : quand `fs` répond à `hello`, `root` → dérive les dossiers du
manifeste (`fs:<chemin>:<droits>`), crée les bacs à sable des services
(`sandbox = true`) par `create_domain_dir` s'ils manquent, lance les
services `source = fs:system/bin/<binaire>` (lecture puis
`Spawn::from_sealed` sur `map_readonly`). `fs` absent ou sans superbloc :
`init: files unavailable (<raison>)`, mode de secours.

### Modèle d'exécution

| Composant | Fils | État partagé | Séquentiel | Un cœur | Tests |
|---|---|---|---|---|---|
| `fs` (lecture) | `n` fils de service | cache à 16 éclats ; arbre monté (racines) sous `RwLock` ; cache `map_readonly` sous `Mutex` ; ordre : arbre → éclat → cache d'images | — | correct | modèle du cache à éclats ; `fs-parallel` |

## Interfaces

- Consommées : `silex-proto-partition` 1.0 (3.2), `silex-rt` (3.1),
  `handle_info` avec preuve (1.4), N12, N19, **K1** (ou repli).
- Produites : `silex-proto-fs` 1.0, `rt::fs`, outil `ardoise` (`mkfs`,
  `ls`, `get`, `put` en 3.4, `check`), `cargo xtask disk build|ls|get`.

## Sortie série attendue

```
fs: mounted generation 1, 1023 MiB, 2% reserved, read-only (milestone 3.3)
init: second stage: 1 service from fs
fs-read: 37 files, 9 dirs, sums ok
fs-names: '..' InvalidName, '.' InvalidName, 'a/b' InvalidName, NUL InvalidName
```

## Preuves

- **Hôte et Miri** : chaque structure (encodage, décodage, sommes) ;
  propriétés : image construite par l'outil depuis un arbre aléatoire,
  relue identique ; **fuzzing d'images hostiles** (mutations de blocs
  avec sommes recalculées) : jamais de panique, travail borné (compteur
  de blocs lus ≤ borne), `Corrupted` localisé ; protocole : aller-retour
  et refus de chaque champ.
- **Modèles** : cache à éclats (lecture concurrente, éviction).
- **Scénarios QEMU** :

| Scénario | Prouve | Échec |
|---|---|---|
| `fs-read` | chaque chemin et sa somme FNV-1a comparés par `xtask` aux valeurs de l'hôte | une somme ou un chemin de plus ou de moins |
| `fs-names` | `..`, `.`, `a/b`, NUL, 256 octets, UTF-8 invalide → `InvalidName` ; `/database` n'ouvre pas `/data` (`rt::fs`) | une ouverture réussie |
| `fs-rights` | `open` avec plus de droits → `AccessDenied` ; `reduce` puis `open` → droits réduits hérités | élévation |
| `fs-corrupt` | `xtask` corrompt un bloc de métadonnées et une étendue de données → `Corrupted` pour ces objets, les autres lisibles | données fausses rendues ; volume refusé |
| `fs-nosb` | quatre superblocs abîmés → `init: files unavailable (no valid superblock)` | panique |
| `fs-parallel` (`-smp 8`) | 8 lecteurs, 1 000 lectures chacun, sommes justes ; mesures `open+read` en cache et hors cache | somme fausse |
| `fs-map` | `map_readonly` d'un binaire de `system/bin` → `Spawn::from_sealed` ; refus sur un fichier de `data` | `Memory` donnée hors `system` |
| `fs-list` | dossier de 1 000 entrées, `list` par pages de 64 : chaque nom une fois ; mesure `ls` | doublon ou perte |

## Tâches

1. Dépôt Ardoise : `ardoise-format` (superblocs, pointeurs, radix, nœuds,
   arbre B+ en lecture, carte d'espace) ; tests, fuzzing.
2. Outil hôte `ardoise mkfs/ls/get/check` (écriture d'image à partir d'un
   dossier : le chemin d'écriture complet vient en 3.4 ; ici un
   constructeur hors ligne simple) ; `xtask disk build/ls/get` l'appelle.
3. `silex-proto-fs` 1.0 ; tests, fuzzing.
4. `ardoise-core` (lecture, cache) ; service `fs` sur `silex-rt` ;
   étiquettes ; administration (sauf écriture).
5. K1 dans Basalte (ou repli mesuré) ; chemin des données.
6. `rt::fs` ; `map_readonly` ; démarrage en deux temps dans `init`.
7. Clients de test ; scénarios ; mesures.
8. Manuels (Ardoise : format ; Silex : administrateur `fs:` et second
   temps, développeur : `rt::fs`, protocole) ; README ; É3 amendée (§8
   → Ardoise, §9.2) ; versions.

## À vérifier

- Que `MANAGE` sur l'`Endpoint` de `fs` vaut preuve pour `handle_info`
  (`permd` lit des étiquettes de `fs`, 3.6).
- FNV-1a 64 pour les clés de dossier : collisions voulues par un attaquant
  (noms choisis) → l'arbre garde le nom complet dans la clé, une collision
  ne coûte qu'une comparaison de plus ; mais un dossier rempli de noms en
  collision dégrade-t-il l'arbre ? (clé totale = (hachage, nom) : ordre
  total, pas de chaîne : non).
