# Jalon 3.7 — l'interpréteur de commandes, et la fin de l'étape

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Depuis le 2026-12-11, la version de Silex est découplée des jalons (CE §5) : les numéros de version cités ne sont plus que des repères (ancienne règle jalon 3.N → 0.(15+N).0) ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « A… » = exigences de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`) ; « X…, D… » = Géode (`docs/design/conception.md`) ; « J » = Jaspe (`docs/architecture.md`).

> **Amendé le 2026-12-11** ([exigences du 2026-12-11](../../design/exigences-2026-12-11.md)) : L'interpréteur est lancé par `sessiond` dans la session de l'utilisateur connecté à partir du jalon 3.8 ; jusque-là, par `init` comme ci-dessous.

**Objectif :** un shell qui liste, lit, écrit, copie, déplace des
fichiers, lance des programmes **avec des capacités explicites et des
quotas** par le lanceur de `permd`, tue le programme au premier plan sur
`Ctrl+C`, montre et révoque les autorisations, et fonctionne en mode de
secours sans fichiers ; scénario de fin d'étape `stage3`.

**Conception :** É3 §12, §13.6 (`perms`), §6.3 (secours), §14 ; Pyrite
A4 (héritage, `run --inherit`), A11 (outils de construction, Q9) ; 03
(noms hostiles, collage).

**Version :** tâche k → 0.21.k ; dernière → **0.22.0**.

**Taille (hors tests) :** shell < 2 500 dont `silex-shell-core` (éditeur
de ligne, analyseur, complétion, échappement) < 1 000.

## Le shell reste à concevoir : ce que ce plan fixe

L'interpréteur est **neuf** (rustty est l'émulateur, pas l'interpréteur).
Ce plan fixe une grammaire minimale, volontairement sans tubes ni
scripts (non-objectifs É3 §2) :

```
ligne     = espace* (commande espace*)?
commande  = mot (espace+ mot)*
mot       = (nu | "…" | '…')+      # concaténation
nu        = caractère hors espace, ", ', \ ; \x échappe x
"…"       = \" et \\ seulement ; pas d'expansion
'…'       = littéral
```

Aucune expansion de variable, de commande ni de motif (`*`) : un nom de
fichier n'est jamais réinterprété. `~` en tête de mot = `user` ; `@nom/…`
= racine d'une capacité nommée du shell ; pas de `/` initial (É3 §12.1).

## Décisions

### Capacités du shell (manifeste)

`term` (session principale), ses trois dossiers, `user` (RW), `apps`
(RO), `permd` (étiquettes **lanceur** et **administration**), `locale`
(administration), `log`. Quota de mémoire : le shell porte celui de ses
enfants (`process_create` prend sur le compte du créateur) : **quota du
shell = 75 % de la mémoire libre au second temps** (genre `quota = rest:75%`
dans le manifeste, écart K7, Q15).

### Dossier courant

Pile de poignées ; `cd ..` dépile ; jamais au-dessus de la racine d'où
l'on est parti (É3 §12.1). `pwd` affiche `~/Documents` ou `@apps/…`.

### Commandes intégrées

É3 §12.2, plus : `ls` trie les noms (l'ordre d'Ardoise est celui des
clés, 3.3) et **échappe à l'affichage** tout C0, C1, DEL et contrôle
bidirectionnel d'un nom (`\x1b`, `\u{202e}`) — un nom de fichier ne peut
pas piloter le terminal (03) ; `--raw` (colonnes séparées par des
tabulations, noms échappés de même) ; `cat` écrit les octets tels quels
(comme ailleurs : le terminal doit résister, 3.5) ; `write` remplace par
« temporaire puis `rename` » ; `cp` par blocs de 1 Mio ; `mv` par
`rename` (`CrossDomain` → message et code) ; `df` (domaines, réserve,
état RO) ; `jobs` (N11) ; `caps` ; `perms` (É3 §13.6, étiquette
d'administration) ; `locale` ; `sync` ; `clear` ; `exit`. Toute erreur :
message localisé + code stable (`[fs.quota-exceeded]`).

### `run`

```
run [--grant nom=chemin[:ro]]… [--mem 64M] [--cpu 25%] [--cpus 1]
    [--dev <nom>] [--ns /préfixe=chemin[:ro]]… [--inherit]
    <programme> [arguments…]
<programme> [arguments…]            # cherché dans @apps
```

1. `permd.prepare(source, {dev, inheritable})` (3.6) → identité, image
   scellée, dossiers, quotas (bornés par `--mem/--cpu/--cpus`, jamais
   élargis).
2. Chaque `--grant` : la poignée ouverte par le shell est **marquée par
   `permd`** (`grant_direct(identité, poignée, durée = exécution)`,
   étiquette de lanceur) : révocable et visible dans `perms` (I16, Q7).
3. `Spawn::from_sealed(image)` : capacités `term` (nouvelle session au
   premier plan), `permd` (identité), `config`, `cache`, `data`,
   `resources`, `locale`, `log`, les `--grant` ; espace de noms `/config`,
   `/cache`, `/data` + `--ns` ; drapeau héritable si `--inherit` (A4, Q8).
4. Attente : notification de fin ; `Ctrl+C` → `process_kill` (tue le
   sous-arbre, N8) ; fin → `permd.ended`, code traduit (É3 §4.4).

### Éditeur de ligne (`silex-shell-core`)

Flèches, effacement, `Ctrl+A/E/K/U/W`, historique 100 lignes (dans
`data`, écrit par « temporaire puis `rename` »), complétion `Tab` (noms
insérés **entre guillemets** s'ils contiennent un caractère spécial).
Collage : sans objet à l'étape 3 (pas de presse-papiers) ; le shell
active le collage encadré (2004) et traite tout ce qui est entre
`ESC[200~` et `ESC[201~` comme du **texte inerte** (jamais exécuté sans
`Entrée` tapée ensuite) — utile dès que rustty le servira (étape 6).

### Secours

Pas de `fs` : `shell: files unavailable (<raison>)`, commandes de
fichiers → `[fs.unavailable]`, `run` sur `@boot/<binaire>` seulement.

### Modèle d'exécution

1 fil (É3 §4.7) ; rien de partagé.

## Interfaces

- Consommées : `silex-proto-term` (3.5), `silex-proto-fs` et `rt::fs`
  (3.3–3.4), `silex-proto-perm` (3.6), `silex-spawn` (3.1),
  `silex-proto-locale`, `silex-l10n`.
- Produites : `silex-shell-core` ; catalogues `shell` `fr` et `en`.

## Preuves

- **Hôte** : analyseur (propriétés : `quote(mot)` reparse en `mot` pour
  tout mot ; aucune entrée ne panique), échappement des noms (aucun octet
  < 0x20, 0x7F, U+0080–U+009F, contrôle bidirectionnel en sortie),
  éditeur de ligne, complétion.
- **Scénarios QEMU** :

| Scénario | Prouve | Échec |
|---|---|---|
| `shell` | `ls`, `cd Documents`, `cat note.txt`, `run --grant doc=note.txt:ro @apps/print-cap` → `print-cap: doc File READ`, lignes `console:` | capacité de plus |
| `shell-names` | un fichier nommé `ESC]0;x BEL` et un nom à U+202E : `ls` les montre échappés, ligne système intacte | séquence interprétée |
| `ctrl-c-tree` | `run spin-tree` (un enfant et un petit-enfant qui bouclent), `Ctrl+C` → tous morts (`jobs`), `interrompu` | descendant vivant |
| `perm-revoke` | « 3 » à une invite, puis `perms org.silex.permtest revoke files` → `perm-test: revoked`, le programme continue | accès gardé |
| `grant-revoke` | `--grant` visible dans `perms`, révoqué → `Revoked` | non révocable |
| `run-inherit` | `run --ns /src=~/proj --inherit outil` ; `outil` lance un enfant par `Spawn` sans espace de noms explicite → l'enfant voit `/src` ; sans `--inherit` → ne voit rien | fuite ou absence |
| `rescue` | disque absent → `shell: files unavailable (no disk)` ; `help` marche | panique |
| `locale` | `help` en `en`, `locale set fr`, `help` en français, `rm absent` → `… introuvable [fs.not-found]` | redémarrage |
| **`stage3`** | sur un même démarrage : `shell`, `perm-files`, `quota-mem` ; mesures `measure:` (invite, mémoire) | — |

## Tâches

1. `silex-shell-core` : analyseur, échappement, éditeur, complétion
   (tests d'abord).
2. Shell : boucle, dossier courant, commandes de fichiers.
3. `run` par `permd.prepare`, `--grant` marqués, `--ns`, `--inherit`,
   `Ctrl+C`, codes de sortie.
4. `perms`, `jobs`, `caps`, `df`, `locale` ; catalogues.
5. Secours ; manifeste (`quota = rest:75%`, K7).
6. Scénarios ; `stage3` ; mesures de fin d'étape ; tailles.
7. Manuels (utilisateur : le shell complet ; administrateur : secours ;
   développeur : `run`, capacités) ; README (capture de `stage3`) ; É3
   amendée (§12) ; bilan de l'étape au CHANGELOG ; version 0.22.0.

## Laissé à plus tard

- Tubes, redirections, scripts, variables (non-objectifs É3 §2) ; un
  projet à part pour le shell si ces fonctions arrivent (00).
- Autorisation « outil de construction » couvrant les descendants (Pyrite
  A11) : Q9, au plus tard avant Pyrite 5.4.
