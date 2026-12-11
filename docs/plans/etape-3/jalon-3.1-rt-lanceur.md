# Jalon 3.1 — `rt` complet, lanceur, bloc de démarrage, journal

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Depuis le 2026-12-11, la version de Silex est découplée des jalons (CE §5) : les numéros de version cités ne sont plus que des repères (ancienne règle jalon 3.N → 0.(15+N).0) ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « A… » = exigences de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`) ; « X…, D… » = Géode (`docs/design/conception.md`) ; « J » = Jaspe (`docs/architecture.md`).

> **Amendé le 2026-12-11** ([exigences du 2026-12-11](../../design/exigences-2026-12-11.md)) : `rt::random` (`RDSEED`/`RDRAND` → ChaCha20 par processus ; service `entropy` ; **refus sans entropie suffisante**, décidé le 2026-12-11, section « `rt::random` et le service `entropy` ») est ajouté à ce jalon (violation V14 de P1) ; `logd` limite le débit par étiquette (64 lignes/s, 4 Kio/s par application, le reste compté et perdu ; V9). Le bloc de démarrage porte l'identité (utilisateur, application) fixée par le lanceur.

**Objectif :** tout processus de Silex démarre par `silex-rt` avec un
bloc de démarrage v1 (arguments, capacités nommées, espace de noms,
dossier courant, environnement, graine, identité affichable, quotas) ;
`silex-spawn` construit un enfant depuis une image **scellée** ou des
octets, charge `PT_TLS`, partage le texte d'une image scellée, place tout
au hasard ; `rt` offre fils, primitives, réserve de fils dimensionnée sur
le masque et la part reçus, boucle d'événements ; `init` lit le manifeste
compilé avec les nouveaux genres de capacités ; un service de journal
`logd` reçoit les messages des services et de `rt`.

**Conception :** É3 §4 (tout), §5, §6.1–6.2 ; README §5 ; B2 Q5 (`rt`
minimal et `silex-spawn` nés en 2.3) ; Pyrite A1, A3, A4, A8, A13 ;
Géode X8 ; plan Basalte 1.5 (placement, `ThreadSpec`, codes réservés),
1.7 (manifeste, lanceur d'`init`).

**Version :** tâche k → 0.15.k ; dernière tâche → **0.16.0**.

**Taille (hors tests) :** `silex-rt` < 2 500 (fils, primitives, réserve,
boucle, tas, panique, `fs::resolve`) ; `silex-spawn` < 900 ; 
`silex-bootblock` < 500 ; `logd` < 400 ; extension de `basalte-elf`
< 200 (dépôt Basalte).

## Ce que les jalons suivants attendent de ce jalon

- Le bloc de démarrage v1, **figé** (version 1) : `std` (Pyrite, étape 4)
  s'y pose sans changer le format (É3 §4.3).
- `Spawn::from_sealed(Memory)` : `permd` (3.6) rendra au lanceur une image
  scellée qu'il a hachée (défense contre la course vérification/usage,
  03) ; `geode-store` (Géode X5) aussi.
- `rt::fs::resolve` (logique pure ici ; branchée sur `silex-proto-fs` en
  3.3).
- `log` : capacité nommée servie par `logd`, sortie de secours de la
  panique et de `stderr` (É3 §4.5, É4).

## Contraintes générales

Règles communes de [`00-decoupage.md`](00-decoupage.md). En plus :

- `unsafe` seulement dans `basalte-sys` (appels système) et dans deux
  modules de `silex-rt` (`rt::shared` : accès à la mémoire partagée ;
  `rt::tls` : écriture du bloc TLS et de `FS`), chaque bloc avec
  `// SAFETY:`.
- Crates de `rt` construites aussi en mode `rustc-dep-of-std`
  (Pyrite A8) : aucune `#[global_allocator]` ni `#[panic_handler]` hors de
  `silex-rt` ; `xtask check` le vérifie.
- **Rien n'est hérité implicitement** (É3 §4.3) ; le drapeau
  « héritable » de Pyrite A4 est **dans le format** (bit), sa politique
  est décidée en Q8.

## Décisions

### Couche d'appels système

`basalte-sys` (Basalte, `user/sys`, existant : `_start`, enveloppes,
panique) est complété plutôt que doublé par un `silex-syscall` (I12) :
poignées typées `Handle<T: ObjectKind>` (`Endpoint`, `Memory`,
`Notification`, `Process`, `Thread`, `Interrupt`), conversion vérifiée
par `handle_info` (type et droits attendus), erreurs `basalte_abi::Error`.
`silex-rt` dépend de `basalte-sys` épinglé (`basalte.rev`).

### Bloc de démarrage v1 (`silex-bootblock`)

Une `Memory` **scellée**, projetée en lecture seule chez l'enfant avant
`process_start`, adresse dans `rdi`. Le parent la remplit, la scelle
(1.5 : le sceau interdit toute écriture ultérieure, alias compris), la
projette, puis ferme sa poignée. L'enfant la lit **par copie** une fois
(il ne fait pas confiance à une mémoire qu'un autre a écrite, même
scellée : le sceau garantit seulement qu'elle ne change plus).

```
en-tête (64 octets) : magie "SLXBOOT\0", version u16 = 1, drapeaux u16
  (bit 0 NAMESPACE_INHERITABLE, bit 1 DEV_IDENTITY), longueur totale u32,
  nombre et décalage de chaque section (u32, u32) × 8
sections :
  1 args      : n u16 ≤ 256, puis (longueur u16, UTF-8) ; total ≤ 64 Kio
  2 caps      : n u16 ≤ 64 ; {nom [u8; 32] ASCII [a-z0-9_-], NUL-complété ;
                indice de poignée u32 ; type u8 ; droits u16 ;
                protocole [u8; 4] (b"SFS1", b"TERM", …) ; réservé}
  3 namespace : n u16 ≤ 32 ; {préfixe ≤ 64 octets UTF-8, commence par '/',
                composants valides (pas de '.', '..', '//', NUL) ;
                indice de capacité u16 ; drapeaux u16 (bit 0 lecture seule)}
  4 cwd       : un chemin de l'espace de noms (≤ 256 octets) ; défaut /data
  5 env       : paires (clé, valeur) UTF-8, total ≤ 64 Kio
  6 identity  : texte affichable ≤ 128 octets (« Bonjour (org.silex.hello) »)
  7 quotas    : pages, budget (ns, période), masque de cœurs, part (‰),
                domaines config/cache/data (limite en blocs) — à titre
                d'information
  8 misc      : graine 32 octets (rdrand chez le parent ; std : HashMap,
                Pyrite) ; adresse et taille de PT_GNU_EH_FRAME (A3) ;
                correspondance stdin/stdout/stderr → noms de capacités (I9)
taille maximale : 192 Kio
```

Lecteur `silex-bootblock::parse(&[u8]) -> Result<BootBlock<'_>, BootError>`
(sans `unsafe`, fuzzé) ; écrivain `BootBlockBuilder` utilisé par
`silex-spawn`. Toute erreur → `rt` sort avec le code 1 et `bootblock:
<erreur>` sur `log` (ou `debug_write` en développement).

### Espace de noms et `rt::fs::resolve` (logique pure)

- Préfixe **le plus long au sens des composants** : `/data` couvre
  `/data/x` mais pas `/database` (piège classique de comparaison
  d'octets).
- Normalisation lexicale (`a/./b`, `a/../b` → `b`) **à l'intérieur** du
  préfixe choisi ; un `..` qui sortirait du préfixe → `InvalidPath`, jamais
  un autre préfixe (comme Fuchsia, « Dot Dot Considered Harmful »).
- Le reste est rendu comme suite de composants que le client ouvrira un à
  un (3.3).
- Chemin relatif : résolu depuis `cwd` ; `cwd` hors espace de noms →
  `NotFound`.

### `silex-spawn`

```rust
pub enum Image<'a> { Sealed(Handle<Memory>), Bytes(&'a [u8]) }
pub struct Spawn<'a> { /* … */ }
impl<'a> Spawn<'a> {
    pub fn new(image: Image<'a>) -> Self;
    pub fn arg(&mut self, a: &str) -> &mut Self;
    pub fn cap(&mut self, name: &str, h: AnyHandle, rights: Rights) -> &mut Self;
    pub fn namespace(&mut self, prefix: &str, cap: &str, ro: bool) -> &mut Self;
    pub fn inheritable(&mut self, yes: bool) -> &mut Self;     // A4, politique Q8
    pub fn env(&mut self, k: &str, v: &str) -> &mut Self;
    pub fn cwd(&mut self, p: &str) -> &mut Self;
    pub fn identity(&mut self, permd: Handle<Endpoint>, shown: &str) -> &mut Self;
    pub fn quota_pages(&mut self, n: u64) -> &mut Self;
    pub fn budget(&mut self, time_ns: u64, period_ns: u64) -> &mut Self; // N13
    pub fn cpus(&mut self, mask: u64) -> &mut Self;                      // N14
    pub fn priority(&mut self, band: Band) -> &mut Self;                 // N16
    pub fn start(self) -> Result<Child, SpawnError>;
}
pub struct Child { pub process: Handle<Process>, pub exit: Handle<Notification> }
```

Étapes (ordre fixe, tout échec démonte l'enfant `Created`) : validation
ELF (`basalte-elf`, PIE statique, **`PT_TLS` accepté**, `PT_INTERP`
refusé) → `process_create(quota, bande, notif, bit)` → par segment :
- image `Sealed` et segment non inscriptible : `memory_derive` en lecture
  (ou lecture + exécution) de la plage de pages de l'image, **sans
  copie** (Pyrite A1 ; exige `p_offset ≡ p_vaddr` modulo 4 Kio,
  vérifié ; sinon copie) ;
- sinon : `memory_create(…, compte = enfant)`, copie, droits W^X ;
→ projection (N8) à une base tirée par `rdrand` (10 essais ; à défaut TSC
et ligne `spawn: weak entropy` une fois), alignée 2 Mio dans
`[4 Gio, 64 Gio)` → pile (8 Mio fil principal, Pyrite A7) sous une page de
garde → bloc TLS du fil principal (variante II d'x86-64 : bloc sous le
pointeur de fil, premier mot = auto-pointeur ; `.tdata` copié, `.tbss` mis
à zéro) → bloc de démarrage scellé → `process_grant` de chaque poignée
nommée (droits réduits) → budget, cœurs → `thread_create` (`fs_base`) →
`process_start`.

### `rt::random` et le service `entropy` (décidé le 2026-12-11)

**Décidé par le contrôleur le 2026-12-11** (ferme l'incohérence 17 des
exigences entre projets ; répond à O-X8 d'Obsidienne) : `rt::random`
**refuse** quand l'entropie ne suffit pas, **jamais de repli silencieux**.

- Service **`entropy`** (SV confiné, lancé par `init` en premier temps) :
  mélange `RDSEED`/`RDRAND`, la gigue de la minuterie (TSC lu autour des
  interruptions), `virtio-rng` quand le pilote existe (puis le TPM) et une
  **graine persistée** (`system/entropy/seed`, 32 octets, réécrite à
  chaque démarrage dès que le service est prêt, pour qu'une graine ne
  serve jamais deux fois) ; il **dit quand il est prêt** (notification
  `Ready`, et `status` : prêt, en attente, sources vues).
- *Tranché au versement* (coût ci-dessous) : `entropy` est prêt quand une
  **source matérielle** (`RDSEED`/`RDRAND` vérifié, `virtio-rng` ou TPM)
  a fourni 256 bits ; la gigue et la graine persistée s'y mêlent mais ne
  suffisent pas seules (la graine peut avoir été copiée avec le disque, la
  gigue sous un hyperviseur est mal connue).
- `rt::random::fill(&mut [u8]) -> Result<(), RandomError>` : ChaCha20 par
  processus, ensemencé par `entropy` (ou directement par `RDSEED` quand il
  est vérifié au démarrage du processus) ; `RandomError::NotReady` tant
  qu'`entropy` n'est pas prêt ; **aucune** suite déterministe, aucun repli
  sur le TSC. `accountd`, `vaultd`, `geode-fetch` attendent `Ready` avant
  de servir.
- La graine de 32 octets du bloc de démarrage et le placement aléatoire
  de `silex-spawn` ne sont pas `rt::random` : ils ne servent ni de clé ni
  de secret ; leur repli (TSC, ligne `spawn: weak entropy`) reste dit sur
  le journal, jamais silencieux.
- **Coût accepté** : sur un matériel sans aucune source, le démarrage
  **reste bloqué** à l'attente d'`entropy` ; la console affiche
  « En attente d'entropie : aucune source matérielle » (catalogue du
  système), et rien qui dépend d'une clé ne démarre.
- Preuves ajoutées : machine de test **sans** `RDRAND` (K8) → `entropy`
  jamais prêt, `rt::random` rend `NotReady`, la ligne `entropy: waiting
  (no hardware source)` apparaît, aucune clé n'est créée ; avec `RDRAND` →
  `entropy: ready (rdrand)` avant le lancement d'`accountd`.

### `rt::thread`, primitives, réserve

Comme É3 §4.6, avec : `Mutex` à trois états sur `futex_wait`/`futex_wake`
(N18), `RwLock` préférant les écrivains, `Condvar`, `Once`, `Parker` (mot
par fil), canal MPSC borné ; `rt::pool` (file par fil sous `Mutex` court,
vol de la moitié) de taille `n = max(1, min(|masque|, ⌈part × |masque|⌉))`
lue du bloc (section 7) ; piles de 2 Mio par fil, page de garde ; fin d'un
fil par sa notification de fin (1.5).

### Boucle d'événements

`rt::event::Loop` : attend l'`Endpoint` du processus (notifications liées,
N6, échéance N4), répartit vers des `trait Handler` ; aucune allocation
par événement.

### `logd` (service de journal, écart I14)

- Protocole `silex-proto-log` 1.0 : `write(niveau u8, code [u8; 24],
  texte ≤ 200 octets en ligne)` ; étiquette de la poignée = numéro du
  client (fabriquée par `init` ou par le lanceur) ; `read(curseur, Memory)`
  et `tail(Notification)` réservés à l'étiquette d'administration.
- Anneau de 256 Kio en mémoire ; chaque ligne horodatée (`clock_now`) et
  attribuée par l'étiquette (jamais par un nom donné par le client) ;
  contrôles et contrôles bidirectionnels remplacés à l'écriture.
- Builds de test : chaque ligne copiée sur la série (`log: <client>:
  <texte>`), pour les scénarios.
- 3.4 : persistance des 64 dernières Kio dans `appdata/org.silex.logd/cache`
  au second temps du démarrage.
- Débit borné par client (64 lignes/s, au-delà comptées et perdues : une
  ligne `log: <client>: <n> lines dropped`).

### Manifeste d'`init` (genres de capacités)

Ajouts à `basalte-manifest` (1.7) : `log` (poignée `logd` étiquetée),
`fs:<chemin>:<droits>` et `fs-admin` (servis en 3.3), `manage:<service>`,
`partition:<type>` (3.2), `sandbox = true|false`, `identity =
org.silex.<nom>`, `namespace = ["/x=cap", …]`. Erreurs de construction
nommées pour chacun.

## Interfaces — appels système utilisés

| Qui | Appels |
|---|---|
| `silex-spawn` | `process_create` (20), `memory_create` (10), `memory_derive` (11), `memory_map` (12), `memory_protect` (14), `process_grant` (21), `process_set_budget` (26), `process_set_cpus` (27), `thread_create` (28), `process_start` (22), `handle_close` (1), sceau (1.5) |
| `rt` | `thread_create`, `thread_set_tls` (29), `thread_exit` (30), `futex_wait`/`futex_wake` (55/56), `wait` (53), `clock_now` (70), `memory_create`/`memory_map` (tas), `process_exit` (23), `receive`/`reply_receive` (43/45) |
| `logd` | `receive`/`reply_receive`, `clock_now`, `debug_write` (72, build de test) |

## Sortie série attendue

```
init: started
logd: ready
caps-test: args 3 [a, b c, é]
caps-test: user Dir READ SFS1
caps-test: namespace /data -> data, /src -> src (ro)
caps-test: missing cap 'net' -> NotGranted
tls-test: 4 threads, 4 distinct tls values ok
spawn-sealed: 2 children share text (1 frame set), data private
pool-test: mask 4, share 50% -> 2 workers
log: caps-test: hello from rt
```

## Preuves

- **Hôte et Miri** : `silex-bootblock` (chaque borne, chaque section,
  aller-retour, fuzzing de lecture : jamais de panique, refus typé) ;
  `rt::fs::resolve` (propriété : le résultat n'est jamais hors du préfixe
  choisi ; `/database` contre `/data` ; 10⁵ chemins aléatoires avec `.`,
  `..`, `//`, NUL, UTF-8 invalide) ; plan de projection de `silex-spawn`
  (pur : bases, pages de garde, W^X, TLS ; ELF fuzzés) ; `basalte-elf`
  avec `PT_TLS` (taille, alignement 1 à 4 096, `.tbss` > `.tdata`, refus
  des incohérences).
- **Modèles d'entrelacement** (O1) : `Mutex`, `RwLock`, `Condvar`,
  `Once`, `Parker`, canal MPSC, vol de la réserve ; chacun avec une
  variante fausse rejetée.
- **Scénarios QEMU** :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `spawn` | capacités nommées, espace de noms, arguments UTF-8, refus d'une capacité non reçue (code 1) | une capacité de plus, ou héritée → ligne différente → `FAILED` |
| `spawn-tls` (`-smp 4`) | 4 fils, valeurs TLS distinctes, `fs:0` = auto-pointeur | TLS partagé ou mal aligné → valeurs égales ou faute |
| `spawn-sealed` | deux enfants d'une même image scellée : mêmes trames pour le texte (comptées par `process_status`, N11), données privées | copie du texte → compte de pages double → `FAILED` |
| `spawn-aslr` | deux lancements, bases différentes (sur 8 essais, au moins 7 différentes) | base fixe → `FAILED` |
| `spawn-hostile` | bloc de démarrage écrit par un parent de test fautif (sections qui se chevauchent, longueurs fausses) → enfant sort en 1 sans faute | faute ou panique → `FAILED` |
| `pool` (`-smp 1/4/8`) | taille de réserve = formule pour 4 couples (masque, part) | taille tirée de la machine → `FAILED` |
| `logd` | 3 services écrivent, `logd` tué puis relancé (sans perte de l'`Endpoint`, 1.7), lignes reprises ; client bavard limité | ligne attribuée au mauvais client ; client bloqué |

## Tâches

1. `basalte-elf` : `PT_TLS` dans le chargeur PIE (dépôt Basalte, écart
   K2) ; tests, fuzzing.
2. `silex-bootblock` : format, lecteur, écrivain ; tests, fuzzing.
3. `rt::fs::resolve` (pur) ; propriétés.
4. `basalte-sys` complété (poignées typées) ; `silex-rt` : `_start`,
   lecture du bloc par copie, tas (`basalte-heap` derrière `HeapMemory`),
   panique (`log` puis `debug_write`), codes de sortie.
5. `rt::thread`, primitives, modèles d'entrelacement (O1 en préalable).
6. `rt::pool`, `rt::event::Loop` ; modèles.
7. `silex-spawn` : plan pur puis exécution ; images scellées ; `init`
   l'emploie (scénarios de 1.7 et B2 inchangés).
8. `logd`, `silex-proto-log` ; genres de capacités du manifeste.
9. Clients de test (`caps-test`, `tls-test`, `pool-test`, parent fautif) ;
   scénarios ; mesure de lancement (200 Kio et 50 Mio scellé, I30).
10. `xtask check` : crates de `rt` en `rustc-dep-of-std` (A8).
11. Manuel (développeur : bloc de démarrage, `silex-spawn`, `rt`,
    modèle d'exécution ; administrateur : `logd`, lignes) ; README ; É3
    amendée (§4.2 `basalte-sys`, §4.3 format, §5 image scellée et TLS) ;
    version 0.16.0.

## Laissé aux jalons suivants

- `rt::fs` branché sur `silex-proto-fs` (3.3) ; `rt::tmp` (3.4).
- `rt::perm` (3.6) ; `rt::term` (3.5).
- Héritage de l'espace de noms : politique (Q8) appliquée par le shell en 3.7.

## À vérifier

- `rdrand` sous QEMU TCG avec `-cpu max` (Pyrite A10, plan 1.5 « À
  vérifier »).
- Disposition TLS variante II pour `x86_64` statique PIE sans éditeur
  dynamique (ABI System V x86-64, section TLS ; non relu ici).
- Alignement des segments produits par `rust-lld` en PIE statique
  (`-z separate-code` ?) pour la projection sans copie.
- Que `MANAGE` sur un processus `Created` permet de le sceller/projeter
  dans l'ordre ci-dessus (référence 1.5).
