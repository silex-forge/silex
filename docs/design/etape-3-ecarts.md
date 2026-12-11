# Étape 3 — écarts avec le noyau, les pilotes, et incohérences

Statut : **proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le 2026-12-11 (noms des projets, des dépôts et des crates mis à jour, chemins de la machine de travail retirés) ; pas encore adoptée en bloc. **Décidé le 2026-12-11** (par le propriétaire) : le système de fichiers est le projet Ardoise, dont les plans A.1 à A.6 font foi pour le format et le cœur ; l'étape 3 garde l'intégration (service `fs` dans le système, `blocksvc`) ; le terminal est rustty (pas de nouvel émulateur), la console réutilise son cœur portable ; `permd` (3.6) passe avant l'interpréteur (3.7) ; lots atomiques, `rename` qui remplace et création exclusive sont ajoutés ; la question de licence de rustty est levée (MIT OR Apache-2.0 depuis 0.1.0-alpha.199) ; le jalon IOMMU 2.5 est adopté ; les pilotes auront leur projet, Quartz ; `silex-spawn` existe dès le jalon 2.3.

« É3 » = [conception de l'étape 3](2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « B2 » = plans de l'étape 2 ([`../plans/etape-2/`](../plans/etape-2/00-decoupage.md)) ; « 00 », « 3.N » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) ; « 01 » à « 05 » = [écarts](etape-3-ecarts.md), [questions](etape-3-questions.md), [menace](etape-3-modele-de-menace.md), [Ardoise](etape-3-ardoise.md), [rustty](etape-3-rustty.md).

Comparaison faite contre : la référence des
appels système de Basalte (`docs/manual/reference.html`, appels 1 à 72,
Basalte 0.5.19, jalon 1.6 en cours : tâches 1 à 4 faites), ses plans
1.5 à 1.8, son code (`lib/elf`, `user/sys`), les plans de l'étape 2
(B2), Pyrite (`docs/exigences-amont.md`, étape 4), Géode (conception §5, §7),
Jaspe (architecture §2, §10), rustty (révision `1b34ee3`).

**Déjà couvert (vérifié)** : N8 (`process_grant` 21, `process_kill` des
descendants), N11 (`process_status`, `system_stats` 71), N13
(`process_set_budget` 26, refus d'imbrication), N16 (bande dans
`process_create`), N17 (`thread_set_tls` 29, `fs_base` du `ThreadSpec`),
N18 (`futex_wait`/`futex_wake` 55/56), complément de N7 (`handle_info(h,
preuve)` rend l'étiquette avec preuve, autotest 1.4), complément de N12
(étiquette posée par le détenteur de `RECEIVE` ou de `MANAGE`), sceau
d'une `Memory` (1.5), fin d'un fil par notification (1.5). **Prévus,
pas encore livrés** : N15 `endpoint_revoke` (41) et N19 (1.6, en cours),
N14 `process_set_cpus` (27, 1.8), manifeste et relance d'`init` (1.7).

## 1. Écarts

Gravité : **S** sécurité, **C** correction, **P** performance, **O**
outillage.

| N° | Écart | Gravité | Existe ? | Forme la plus petite | Où et quand | Coût si absent |
|---|---|---|---|---|---|---|
| **K1** | Copier entre l'espace de l'appelant et une `Memory` sans la projeter | P | Non : `copy_to_user` retiré en 0.5.7 (« aucun appel n'écrit par une adresse virtuelle ») ; le corps d'un message fait 256 octets (plan 1.6) | `memory_write(mem, décalage, tampon, n ≤ 1 Mio)` et `memory_read(…)` ; travail borné par pages ; droits `WRITE`/`READ` sur `mem` ; faute sur le tampon → `BadAddress` (exige de revenir sur la décision de 0.5.7) | Basalte, **1.8** (où l'invalidation des TLB entre cœurs arrive) ou jalon de correction avant 3.3 | `fs` projette et retire la `Memory` du client à chaque lecture : 2 appels + une invalidation de TLB sur chaque cœur où tourne un fil de `fs` ; cible « 30 µs en cache » menacée (mesure en 3.3) |
| **K2** | `PT_TLS` dans le chargeur d'exécutables | C (bloquant pour Pyrite 4.1) | Non : `basalte-elf` rend `ThreadLocal` (`lib/elf/src/lib.rs:60`) | accepter `PT_TLS` dans le chemin PIE (taille, alignement, `.tdata`/`.tbss`) ; le chargement d'`init` par le noyau peut continuer de refuser | Basalte, avant 3.1 (Pyrite A3) | aucune variable locale aux fils ; `std` impossible |
| **K3** | Fin d'un processus vue par `permd` | S | Non : une seule `Notification` de fin par processus, choisie par le créateur (`process_create`) | **aucun ajout au noyau** : le lanceur appelle `permd.ended` ; mort du lanceur = mort des enfants (N8 ; mort spontanée : B2 E8, à confirmer en 1.5) | Silex 3.6 (conception) | autorisations « tant que l'application est ouverte » survivantes chez un tiers (I17) |
| **K4** | Adresse de la faute et `rip` rendus au parent | C | Partiel : `process_status` rend « code ou adresse de faute » (`rsi`) ; `rip` absent | `rip` dans un registre de plus | Basalte 1.7 (Pyrite A9) | « dépassement de pile » indiscernable d'une autre faute |
| **K5** | Révocation des projections (`memory_revoke`, B2 E3) | S | Non | — | **non exigé** à l'étape 3 : sous-fenêtres fixes de `blocksvc` (3.2), sessions de la console à `Memory` propre | si `blocksvc` devait servir deux sessions d'une même partition |
| **K6** | Révocation sans fuite pendant une requête en vol | S | Le noyau ne peut pas savoir qu'un serveur va fabriquer une poignée portant le numéro | **aucun ajout** : révocation en trois temps `revoke → fs.barrier() → revoke` + quarantaine du numéro (3.6) | Silex 3.3 (`barrier`), 3.6 | une poignée fabriquée entre la réception et la révocation survit, et son numéro réattribué désigne une autre autorisation |
| **K7** | Quota d'un lanceur qui porte ses enfants | C | `process_create` prend le quota sur le compte du créateur (1.5) | genre `quota = rest:<pourcentage>` dans `basalte-manifest` (outil) | Basalte 1.7 (manifeste) ou Silex 3.7 | le shell, à quota fixe, ne peut pas lancer un `rustc` de plusieurs Gio (Pyrite) |
| K8 | `rdrand` en mode utilisateur sous TCG | O | à vérifier (plan 1.5, « À vérifier » ; Pyrite A10) | `-cpu max` dans `xtask` | Basalte | placement et graine faibles sous TCG |
| K9 | Nombre de poignées par processus | C | non trouvé dans la référence | borne écrite et `QuotaExceeded` | Basalte, référence | un programme qui ouvre 10⁴ fichiers échoue sans message clair |
| **O1** | Explorateur d'entrelacements en crate | O (qualité) | Non : README §5 nomme `basalte-interleave`, B2 dit `silex-interleave` ; Basalte n'a qu'un test d'entrelacement interne (`lib/cap/src/tests.rs`, `fn interleave`) | crate `basalte-interleave` (exhaustif, SC et TSO, variante fausse rejetée), utilisable hors du noyau | Basalte, avant B2 2.3 (déjà exigé par l'étape 2) | aucune preuve des primitives de `rt`, du cache de `fs`, de l'instantané de `permd` |
| O2 | Assemblage multi-dépôts | O | Non : Silex n'a plus de code (0.6.0) ; l'image de démarrage de l'étape 3 réunit Basalte (`init`), Silex (pilotes, `blocksvc`, console, shell), Ardoise (`fs`) | `xtask` de Silex qui construit depuis des révisions épinglées (`basalte.rev`, `ardoise.rev`, `rustty.rev`), comme Basalte épingle Galet | Silex, dès l'étape 2 | rien ne démarre |
| **P1** | Anneau d'**octets** | C | Non : `silex-ring` (B2 2.7) a des entrées fixes | variante `silex-ring::bytes` (même preuve par modèle) | Silex 3.5 (ou B2 2.7 si l'écrivain la fait d'un coup) | `term` et les tuyaux de `std` (É4) sans transport |
| P2 | `VIRTIO_BLK_F_DISCARD` | P | Non (B2 2.3) | `discard` dans `silex-proto-block` 1.1 | après l'étape 3 | image QEMU qui grossit ; pas de TRIM |
| P3 | `flush` sans durabilité | S | B2 Q9 : `NotDurable` | Ardoise passe en lecture seule sur `NotDurable` (Q10) | 3.4 | promesse de durabilité mensongère |
| **P5** | Répétition des touches | C (utilisabilité) | Non : B2 2.7 la renvoie à « étape 3 §14.4, étape 6 », É3 §14.4 n'en parle pas | dans la console (3.5) ; au bureau dans le compositeur (É6) | 3.5 | une flèche tenue n'avance que d'un pas |

## 2. Incohérences entre documents

Chaque ligne cite les deux textes et recommande.

| N° | Texte A | Texte B | Recommandation |
|---|---|---|---|
| I1 | É3 §19 : « Le jalon 3.N donne la version 0.(14+N).0 » ; Géode §7 : X4 « jalon 3.4 (0.18.0) », X8 « 3.1 (0.15.0) » | B2 00 : avec le jalon IOMMU, « l'étape 3 commence à 0.16.0 » ; README de Silex : Silex était en **0.6.0** (0.8.0 à ce versement) et chaque projet a sa version | Q11 : Silex garde la numérotation par étapes (3.N → 0.(15+N).0 si IOMMU) ; Ardoise et rustty ont la leur, épinglées ; Géode cite les **jalons**, pas les numéros |
| I2 | É3 §19, 3.1 : « `rt` complet, `silex-syscall`, `silex-spawn` » | B2 Q5 : `rt` minimal et `silex-spawn` naissent en 2.3 | 3.1 **complète** (B2 l'a déjà recommandé). **Décidé le 2026-12-11** : `silex-spawn` existe dès 2.3 ; É3 §19 amendée |
| I3 | É3 §9.6 : « Le dossier est créé par `permd` (seul à détenir `appdata` avec `CREATE` et `ADMIN`) à la première exécution » | Géode §5.1 : `geoded` détient « `ADMIN` des domaines de quota d'`appdata/<id>/` (créer, détruire, fixer) » ; §5.2 : créés « par `geoded` à l'installation » ; X4 | `permd` reste le seul créateur ; `geoded` le lui demande par l'étiquette installateur (quotas de la fiche réduits par l'utilisateur) ; Géode §5.1 à amender ; une seule autorité sur `appdata` |
| I4 | É3 §5 : « Le chargeur lit l'image par le service de fichiers dans une `Memory` à lui » ; §13.2 : `permd` hache le binaire, le lanceur le charge | Géode X5 : binaire obtenu de `geode-store` en `Memory` scellée, « plus par lecture de fichier » ; Pyrite A1 : texte partagé | `permd.prepare` rend **l'image scellée qu'il a identifiée** (3.6) ; `Spawn::from_sealed` (3.1) ; ferme aussi la course vérification/usage (03) |
| I5 | É3 §8.5 : lots déclenchés par le temps, `sync` global ; §16 : « `sync` global, pas de `fsync` par fichier » | Géode D8, X7 : « un seul lot … remplace … et déplace … atomiquement » | méthode `apply` (3.4) : jusqu'à 64 opérations dans une même génération |
| I6 | É3 §9.2 : `rename(nom, dossier_cible, nouveau_nom)`, rien sur une cible existante ; `create_file` sans mot sur l'existence | Pyrite A5 : `rename` qui remplace atomiquement, création exclusive | `rename(…, remplacer)` et `create_file` → `Exists` (3.3, 3.4) |
| I7 | É3 §4.3 : « Rien n'est hérité implicitement » ; §9.3 : « deux processus qui reçoivent `data` ont deux dossiers différents » | É4 (Pyrite) : par défaut l'enfant reçoit « `/config`, `/cache`, `/data` du parent » ; Pyrite A4 : drapeau « héritable » | drapeau dans le bloc v1 (3.1) ; politique : Q8 (recommandé : A4, défaut **rien** pour une application) ; corriger É4 |
| I8 | É3 §13.2 : « Un processus qu'elle lance n'a d'identité que si elle lui passe sa propre poignée » ; É5 (9) : binaires construits « pas exécutés sans autorisation de plus » | Pyrite A11 : `build.rs` lancés des centaines de fois sans invite | Q9 |
| I9 | É3 §4.5 : « sortie standard, erreur : session `term` si elle est donnée, sinon `log` » | É4 : « capacités nommées `stdin`, `stdout`, `stderr` » | bloc v1 : section 8 associe `stdin/stdout/stderr` à des noms de capacités (souvent tous trois `term`) |
| I10 | É3 §8.5 : `sync` valide tout | É4 : `sync_all` = « `sync` du domaine » | `sync_all` = `sync` (global) ; corriger É4 |
| I11 | É3 §13.3, §13.7, §14.2 : `silex-proto-perm`, `NetPolicy`, `silex-l10n` définis par l'étape 3 | Jaspe architecture §2 : `silex-proto-perm`, `-netpolicy` parmi **ses** crates ; `silex-l10n` écrit par Jaspe « si l'étape 3 ne l'a pas encore écrite » | une crate de protocole vit avec son **serveur** (`permd` → Silex) ; Jaspe la consomme ; `silex-l10n` : Silex, Jaspe contribue les formateurs par demande de fusion, jamais une copie |
| I12 | É3 §4.2 : `silex-syscall`, « seule crate `unsafe` de l'espace utilisateur » | Basalte : `basalte-sys` (`user/sys`) existe déjà (« `_start`, enveloppes des appels système, panique ») | compléter `basalte-sys` ; pas de doublon |
| I13 | É3 §6.1 : lecteur dans `basalte-manifest` | B2 : `silex-manifest` ; Géode régénère `app.manifest` (D8) | `basalte-manifest` (existe en plan 1.7) pour les deux formes ; Géode l'emploie pour écrire |
| I14 | É3 §4.2, §6.2, §12.1 et É4 : capacité `log` | aucun document ne définit son serveur ; `debug_write` est réservé au développement | service `logd` (3.1), Q6 |
| I15 | É3 §4.6, §4.7 : `loom` | README §5 : « `basalte-interleave` … remplace `loom` » ; B2 : `silex-interleave` ; aucune crate n'existe | O1 ; un seul nom |
| I16 | É3 §12.3 : `--grant` = « taper le chemin est l'acte d'autorisation » (poignée directe, autorisation 0) | CE 4.6 : « Retirer une autorisation détruit la capacité » ; É6 : le sélecteur rend des poignées **marquées** | `--grant` marqué par `permd` (3.7), Q7 |
| I17 | É3 §13.5 : « Tant que l'application est ouverte : révocation automatique : les poignées meurent avec lui » | une poignée transférée à un tiers survit au processus | révocation explicite à `ended` (K3, 3.6) |
| I18 | É3 §9.6 : `permd` vide « les caches les moins récemment utilisés » ; É6 §9 : `restore(jeton)` | É3 §9.2 : ni date d'accès, ni suppression récursive, ni espace libre, ni ouverture par identifiant dans le protocole | `volume_info`, `clear_domain`, `open_object` (3.3) ; « récemment » = dernier `prepare` (3.6) |
| I19 | É3 §20 : ce que reçoit un programme lancé entre 3.6 et 3.7 | — | réordonnancement (00, Q2) |
| I20 | É3 §13.4 : l'invite « tient sur deux lignes » | É3 §10 : la grille réserve une ligne | la grille cède une seconde ligne pendant l'invite (3.5), Q12 |
| I21 | É6 §8.1 : dossiers « obtenus de `permd` » | É3 §13.3 : aucune méthode de `permd` ne les donne | `prepare` (3.6) |
| I22 | É3 §8.9, §16 : sommes des données écartées, « écart assumé à la priorité 1 » | décision du 2026-12-11 « reprendre les bonnes idées » ; ZFS, btrfs, bcachefs les ont (04) | sommes des données adoptées (04) ; Q-A1 pour confirmer |
| I23 | É3 §8.3 : dossiers en « suite triée de blocs d'entrées » | coût COW d'une insertion au milieu (04) | arbre B+ COW (04) |
| I24 | É3 §11.1 : `silex-terminal` écrit dans le dépôt, « pas la crate `vte` » | décision du 2026-12-11 : le terminal est rustty, dont `rustty-vt` dépend de `vte` | `rustty-vt-core` sans `vte` (05 §4.1) ; É3 §11 à réécrire |
| I25 | règle « aucune dépendance tierce à l'exécution » | rustty : plus de 20 dépendances directes, **GPL-3.0** | 05 R1, R2 ; Q-T1, Q-T2. **Licence levée** : rustty est sous MIT OR Apache-2.0 depuis 0.1.0-alpha.199 (2026-12-11) ; restent les dépendances (R2) |
| I26 | É3 §4.2 : tas dans « une région réservée de 1 Gio » | É4 (Pyrite) : « portée de 1 Gio à 64 Gio » | 64 Gio d'adresses réservées, pages prises à la demande (dépend de Pyrite A2 en 1.8) |
| I27 | É3 §11.3 : « Plusieurs sessions écrivent dans la même grille » | rustty (bureau) : un onglet ou un split par session | sans conflit : la console mélange, rustty sépare ; le protocole ne change pas |
| I30 | É3 §18 : lancement de 200 Kio < 10 ms | Pyrite A13 (É4 §10) : < 5 ms avec une image de 50 Mio | les deux, avec image scellée (3.1) ; mesure des deux |

## 3. Les cinq plus lourds

1. **I25 / R1 — licence GPL-3.0 de rustty** et ses dépendances : la
   console, service MIT OR Apache-2.0, ne pouvait pas lier `rustty-vt`.
   **Levé le 2026-12-11** : rustty est passé sous MIT OR Apache-2.0
   (0.1.0-alpha.199). Restent les dépendances tierces du cœur (R2).
2. **K1 — chemin des données de `fs`** : sans copie noyau vers une
   `Memory`, chaque lecture coûte une projection et une invalidation de
   TLB inter-cœurs. Touche la décision de 0.5.7 dans Basalte.
3. **I5, I6 (+ Géode X7, Pyrite A5)** — lots atomiques, remplacement
   atomique, création exclusive : absents d'É3, bloquants pour Géode G.7
   et Pyrite 5.4 ; ajoutés en 3.3–3.4.
4. **I4 (+ course vérification/usage)** — l'image exécutée doit être
   celle que `permd` a identifiée ; `prepare` + image scellée (3.1, 3.6).
5. **K6 / I16 / I17 — révocation complète** : barrière, `--grant`
   marqués, révocation à la fin ; sans elles, « retirer une autorisation »
   (CE 4.6) n'est pas vrai.

Puis K2 (`PT_TLS`, petit mais bloquant pour Pyrite), I3 (une seule
autorité sur `appdata`), I14 (`logd`), O1 (explorateur d'entrelacements).

## 4. Recommandation d'ordre pour les écrivains

- **Basalte**, pendant 1.7 : K4, K7 (manifeste) ; pendant 1.8 : K1, O1
  (s'il n'est pas déjà fait pour B2), K2 (petit, n'importe quand avant 3.1).
- **rustty**, dès maintenant : `rustty-vt-core` (R1, la licence, est levée).
- **Ardoise**, dès maintenant : format v1 (04 §3), simulateur de coupure.
- **Silex**, étape 2 : O2 (assemblage), P1 si 2.7 le permet.
