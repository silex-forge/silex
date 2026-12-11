# Étape 3 — questions ouvertes

Statut : **proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le 2026-12-11 (noms des projets, des dépôts et des crates mis à jour, chemins de la machine de travail retirés) ; pas encore adoptée en bloc. **Décidé le 2026-12-11** (par le propriétaire) : le système de fichiers est le projet Ardoise, dont les plans A.1 à A.6 font foi pour le format et le cœur ; l'étape 3 garde l'intégration (service `fs` dans le système, `blocksvc`) ; le terminal est rustty (pas de nouvel émulateur), la console réutilise son cœur portable ; `permd` (3.6) passe avant l'interpréteur (3.7) ; lots atomiques, `rename` qui remplace et création exclusive sont ajoutés ; la question de licence de rustty est levée (MIT OR Apache-2.0 depuis 0.1.0-alpha.199) ; le jalon IOMMU 2.5 est adopté ; les pilotes auront leur projet, Quartz ; `silex-spawn` existe dès le jalon 2.3.

« É3 » = [conception de l'étape 3](2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « B2 » = plans de l'étape 2 ([`../plans/etape-2/`](../plans/etape-2/00-decoupage.md)) ; « 00 », « 3.N » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) ; « 01 » à « 05 » = [écarts](etape-3-ecarts.md), [questions](etape-3-questions.md), [menace](etape-3-modele-de-menace.md), [Ardoise](etape-3-ardoise.md), [rustty](etape-3-rustty.md).

Chaque question : ce qu'il faut trancher, la
recommandation (selon l'ordre sécurité > performance > légèreté >
qualité > stabilité > beauté), et le coût d'une erreur. Les numéros Q-A
(Ardoise) et Q-T (terminal) renvoient à [`04`](etape-3-ardoise.md)
et [`05`](etape-3-rustty.md). Tranchées par le propriétaire le 2026-12-11 :
rustty est le terminal ; Ardoise est un projet à part.

## Découpage et calendrier

### Q1 — Un projet de plus pour le shell ?
**Recommandé : non** à l'étape 3 ; crate `silex-shell-core` dans Silex,
isolable plus tard (00). Le shell est la forme texte de la politique
(`run`, `perms`) et change avec `permd`. **Coût d'erreur** : faible ;
déplacer une crate pure vers un dépôt neuf coûte une demi-journée.

### Q2 — `permd` avant le shell ?
**Décidé le 2026-12-11 : oui** (la recommandation). **Recommandé : oui** (3.6 `permd`, 3.7 shell), au lieu de l'ordre d'É3.
Sécurité : aucun programme n'est jamais lancé par le shell hors du
modèle d'identité et de bac à sable (É3 §20 laissait ce trou ouvert).
**Coût** : un lanceur de test pour 3.6 ; si l'on garde l'ordre d'É3, il
faut définir un mode de lancement transitoire et le retirer en 3.7.

### Q11 — Versions dans un monde à plusieurs dépôts
**Tranchée le 2026-12-11 (contrôleur) : version de Silex découplée des
jalons** — un jalon se désigne par son numéro ; règle et table de
correspondance dans CE §5. Le reste de la recommandation (épinglage par
révision, jalons cités plutôt que numéros) est retenu.
**Recommandé (texte d'origine) :** Silex garde 0.(15+N).0 pour le jalon 3.N (14+N si pas
de jalon IOMMU) ; Ardoise et rustty versionnent seuls et sont épinglés
par révision (`ardoise.rev`, `rustty.rev`) ; Géode et Pyrite citent les
**jalons**, jamais les numéros (I1). **Coût** : renvois faux entre
dépôts, à corriger à la main à chaque glissement.

## Fichiers

### Q3 — Chemin des données de `fs` (K1)
**Recommandé :** ajouter `memory_read`/`memory_write` au noyau (1.8),
modèle de `zx_vmo_read`/`zx_vmo_write` de Fuchsia (« The VMO is the
unit of file I/O », documentation Fuchsia, VMO). Performance (une copie,
aucune invalidation de TLB) sans perdre en sécurité (droits de la
`Memory`, travail borné). Revient sur la décision de 0.5.7 (aucune
écriture par adresse virtuelle) : à faire relire. **Repli** :
projection par requête, mesurée. **Coût** : si l'on choisit le repli et
qu'il manque la cible, il faut l'appel quand même, plus tard, avec un
protocole déjà figé (sans changement : le protocole passe une `Memory`
dans les deux cas).

### Q4 — Forme du lot atomique (Géode X7)
**Décidé le 2026-12-11** : lots atomiques, `rename` qui remplace et
création exclusive sont ajoutés ; la forme ci-dessous reste la
recommandation. **Recommandé :** `apply` de ≤ 64 opérations de **noms** sur ≤ 4
dossiers, contenus écrits avant (3.4). Plus simple et plus sûr qu'une
transaction ouverte (pas d'état de transaction côté serveur, pas de
blocage). **Coût** : Géode devra écrire puis publier (déjà son patron,
D8).

### Q5 — Qui crée `appdata/<id>` (I3)
**Décidé le 2026-12-11** (exigences du 2026-12-11) : `permd`, à la
première exécution, **par utilisateur** (`users/<uid>/appdata/<app>/`),
et non Géode à l'installation.
**Recommandé : `permd` seul**, `geoded` le lui demande. Une seule
autorité sur les domaines d'`appdata`. **Coût** : deux autorités
divergeraient sur les limites ; erreur de sécurité (quota contourné).

### Q-A1 — Sommes des données
**Recommandé : oui** (04), au lieu de l'écart assumé d'É3 §16. Coût :
une somme par étendue de 16 blocs (≈ 0,05 % d'espace), une vérification
par lecture d'étendue. **Coût d'erreur** : sans elles, une corruption
silencieuse des données passe ; les ajouter après coup change le
format.

### Q-A2 — Réserve d'espace
**Recommandé :** 2 % (16 Mio à 1 Gio), consommée par le système et la
validation seulement (04 ; piège ENOSPC de btrfs). **Coût** : trop
petite → volume bloqué plein ; trop grande → espace perdu (réglable par
l'outil).

### Q-A3 — Métadonnées en double
**Recommandé : non en v1** ; superblocs en quatre copies seulement ;
`scrub` rapporte. Sur un seul disque, le double protège des secteurs
défaillants, pas de l'image fabriquée. Format prévu (champ de copies).
**Coût** : une métadonnée corrompue rend un sous-arbre illisible
(`Corrupted` localisé) au lieu d'être réparée.

### Q-A4 — Instantanés
**Recommandé :** après l'étape 3 ; format prêt (objet 3, génération de
naissance dans chaque pointeur). **Coût** : nul en format, l'outil
viendra plus tard.

### Q10 — Montage sans vidage durable
**Recommandé :** volume **monté en lecture seule** si `flush` répond
`NotDurable` (B2 Q9), sauf option explicite de l'administrateur dans le
manifeste (`fs.allow_volatile = true`, ligne d'avertissement à chaque
démarrage). Sécurité (pas de promesse de durabilité mensongère).
**Coût** : un disque sans `FLUSH` est inutilisable en écriture par
défaut ; QEMU l'annonce, donc sans effet en pratique.

### Q-G — Fonctions d'Ardoise pour l'installateur (Géode X3)
**Recommandé :** numéros réservés dans `silex-proto-perm` et
`silex-proto-fs` (création de `system/apps/<id>`, `map_readonly` pour
`geode-store`), servis quand Géode G.7 arrive. **Coût** : figer trop tôt
une méthode mal conçue ; réserver un numéro est gratuit.

### Q-G2 — Vérification des empreintes au fil des lectures
**Recommandé :** non dans Ardoise ; `geode-store` vérifie l'empreinte de
l'image entière avant de la sceller (Géode X5). Ardoise vérifie
l'intégrité (sommes), pas l'authenticité. **Coût** : un binaire
modifié hors ligne passe la vérification d'Ardoise (somme recalculée) —
c'est le rôle de Géode de le refuser.

## Lancement et autorisations

### Q6 — Service de journal `logd`
**Recommandé :** `logd` minimal en 3.1, anneau en mémoire, persistance
en 3.4 (I14). **Coût** : sans lui, `log` n'a pas de serveur ; les
services écriraient par `debug_write`, interdit hors développement.

### Q7 — `--grant` révocables
**Recommandé : oui**, marqués par `permd` (I16). Sécurité : « retirer une
autorisation détruit la capacité » (CE 4.6) n'est vrai que si toute
poignée donnée est marquée. **Coût** : un appel de plus par `--grant` ;
inverse : une poignée tapée à la main jamais révocable.

### Q8 — Héritage de l'espace de noms (Pyrite A4)
**Recommandé :** drapeau dans le bloc de démarrage (3.1) ; défaut **rien
hérité** ; `run --inherit` le pose ; un processus héritable ne transmet à
ses enfants que ce qu'il a reçu, jamais plus (le shell ne le pose jamais
pour une application installée sans `--inherit`). **Coût** : trop
permissif → un enfant non vérifié voit `/src` ; trop strict → Cargo ne
marche pas (Pyrite).

### Q9 — Identité des outils de construction (Pyrite A11)
**Recommandé :** les descendants d'un processus marqué `build-tool` par
l'utilisateur (`perms <id> build-tool on`) reçoivent **sa** poignée
d'identité, donc ses autorisations, sans invite, seulement dans le
sous-arbre et pour la durée du processus ; jamais pour `network`. À
décider avant Pyrite 5.4, pas à l'étape 3. **Coût** : invites par
centaines (inutilisable) ou confiance excessive (un `build.rs` hostile
hérite des fichiers du projet — c'est déjà le cas sur tous les systèmes).

### Q12 — Hauteur de l'invite (I20)
**Recommandé :** la grille cède une seconde ligne pendant l'invite (3.5).
Sécurité : l'invite reste hors de portée des programmes. **Coût** :
redimensionnement visible ; inverse : texte de l'invite tronqué.

### Q15 — Quota du shell (K7)
**Recommandé :** `quota = rest:75%` (le shell porte ses enfants).
**Coût** : quota fixe trop bas → `rustc` impossible ; 100 % → plus de
mémoire pour relancer un service.

### Q16 — Réponses du terminal
**Recommandé :** console : DA1, DA2, DSR 5 et 6 seulement ; aucun rapport
de titre, de couleur, de presse-papiers ni de police (03). **Coût** :
quelques programmes plein écran détectent moins bien le terminal.

### Q17 — `silex-syscall` ou `basalte-sys` (I12)
**Recommandé :** `basalte-sys`, complété. **Coût** : deux couches
`unsafe` à auditer.

## Terminal (rustty)

### Q-T1 — Licence de rustty
**Levée le 2026-12-11** : rustty est passé sous MIT OR Apache-2.0
(version 0.1.0-alpha.199, tout le dépôt). Texte d'origine :
**Recommandé :** relicencier `rustty-vt-core` (et idéalement tout
rustty) en MIT OR Apache-2.0, comme les autres projets ; le propriétaire
est seul auteur (à vérifier dans l'historique). Sinon : la console garde
un automate écrit pour Silex (retour à É3 §11.1). **Coût** : GPL dans un
service du système → tout le système sous ses conditions de
distribution ; bloque 3.5.

### Q-T2 — Dépendances de rustty au bureau
**Recommandé :** au bureau, rustty se débarrasse de `winit`, `wgpu`,
`arboard`, `ureq`, `notify`, `xdg-open`, `image`, `toml`/`serde` par des
traits (`Renderer`, `PtyBackend`, `Clipboard`, `Opener`) implémentés pour
Silex par Jaspe ; l'orthographe par LanguageTool et `img` par HTTP
retirés de la version Silex (règle : aucune dépendance tierce à
l'exécution ; aucun envoi réseau implicite). **Coût** : deux variantes de
rustty à maintenir.

### Q-T3 — Garder `vte` ou le remplacer
**Recommandé : remplacer** par un automate maison dans
`rustty-vt-core` (05 §4.1) : `no_std`, travail borné, fuzzé, sans tiers.
**Coût** : réécrire ~600 lignes et revalider les 260 tests du cœur ; à
l'inverse, une dépendance tierce dans le chemin d'entrée le plus hostile.
