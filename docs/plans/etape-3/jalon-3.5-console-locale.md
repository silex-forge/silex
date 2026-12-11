# Jalon 3.5 — console (chemin de confiance) et `vt` (cœur de rustty), clavier, localisation

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; **corps réécrit le 2026-12-11** pour la scission décidée le même jour (violation V4 de P1, [exigences du 2026-12-11](../../design/exigences-2026-12-11.md)) : la console devient deux processus, `console` (chemin de confiance) et `vt` (analyseur de données hostiles, sur `rustty-vt-core`). Autres décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Depuis le 2026-12-11, la version de Silex est **découplée des jalons** (CE §5) : les numéros de version ne sont plus que des repères ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « EU » = [tout en espace utilisateur](../../design/tout-en-espace-utilisateur.md) ; « UC » = [comptes et connexion](../../design/comptes-et-connexion.md) ; « J » = Jaspe (`docs/architecture.md`).

**Objectif :** deux processus se partagent ce que faisait la console.
**`console`** possède l'écran et le clavier, dessine avec une police
bitmap, réserve la **ligne système**, sert les invites de `permd` et (en
3.8) l'écran de connexion, intercepte `Ctrl+Alt+Suppr`, traduit les
touches physiques par `silex-keymap` ; elle ne lit **aucune** donnée
hostile hors des touches et d'une grille de cellules qu'elle **copie puis
valide**. **`vt`**, un par session, confiné, tient l'automate de
terminal **`rustty-vt-core`** (cœur extrait de rustty, 05 §4.1) : il
reçoit les octets du programme, rend une grille de cellules, encode les
touches selon les modes du terminal. `locale` tient langue, région et
clavier ; les textes **du système** (invites, ligne système, connexion)
sont lus par la console depuis `resources`, jamais servis par `locale`
(V8) ; `silex-l10n` affiche des textes localisés, changés sans
redémarrage.

**Conception :** É3 §10, §11.2–11.3, §14, §17 ; 05 (remplace É3 §11.1) ;
EU V4 et V8 (fait foi pour la scission) ; UC §8 et §13 (mode connexion,
réservé ici, livré en 3.8) ; B2 2.6 (`display`), 2.7 (`input`,
`silex-ring`) ; J §10 (texte non fiable, `silex-l10n`).

**Version :** repère seulement (versions découplées). rustty : la
révision qui contient `rustty-vt-core` est épinglée (`rustty.rev`).

**Taille (hors tests) :** `console` < 2 000 (décidé : chemin de
confiance petit) ; `vt` < 600 (sans `rustty-vt-core`) ;
`silex-vt-grid` < 400 ; `silex-psf` < 300 ; `silex-keymap` < 600 ;
`silex-l10n` < 1 500 ; `silex-l10n-compile` < 1 200 ; `locale` < 500 ;
`silex-prompt` < 300.

## Préalable dans le dépôt rustty (avant la tâche 1)

`rustty-vt-core` : `no_std` + `alloc`, sans dépendance tierce (automate
DEC à la place de `vte`, table de largeur générée, `base64` maison),
licence MIT OR Apache-2.0 (R1, Q-T1 : **fait** le 2026-12-11, tout
rustty, 0.1.0-alpha.199), fuzzing (R3), titre nettoyé (R5), collage
encadré nettoyé (R9), rapports bornés à DA/DSR (R10), bornes de travail
(05 §4.1). `vt` n'active ni `graphics`, ni `links`, ni les événements
presse-papiers.

## Ce que les jalons suivants attendent de ce jalon

- `silex-proto-term` 1.0 (É3 §11.3), servi **par `vt`** au programme : le
  shell (3.7) et, à l'étape 6, rustty (dos `PtyBackend` Silex) le
  consomment sans changement.
- **API d'invite** de la console pour `permd` (3.6) : `prompt_open`,
  `prompt_result`, armement (500 ms + touche enfoncée après
  l'apparition).
- **Mode connexion réservé** (3.8) : états de la console où **aucune**
  touche n'atteint un `vt` ; étiquette « sessions » servie à `sessiond`
  (méthodes réservées, numéros fixés ici) ; SAS reconnue dès ce jalon
  (elle fait apparaître le menu de la ligne système).
- `silex-l10n` et le service `locale` pour `permd` et le shell.

## Décisions

### Deux processus, deux rayons

| | `console` (chemin de confiance) | `vt` (un par session) |
|---|---|---|
| Rôle | écran, clavier, ligne système, invites, connexion (3.8), SAS, rendu des cellules | automate VT (`rustty-vt-core`), encodage des touches, `silex-proto-term` côté programme |
| Données hostiles lues | touches (codes physiques) ; grille de cellules **copiée puis validée** | **tous** les octets du programme |
| Capacités | session `display`, session `input`, `resources` (polices, dispositions, catalogues système), `locale` (étiquette du système : la langue seulement), `log`, `RECEIVE` de ses étiquettes (`permd`, `sessiond`, `vt`) | sa `Memory` de grille (écriture), une `Notification` vers la console, son `Endpoint` de contrôle (`RECEIVE`), les anneaux de sa session avec le programme, `log` ; **rien d'autre** (ni `fs`, ni écran, ni clavier, ni `permd`) |
| Quotas | 8 Mio, part du système | 4 Mio, 5 % d'un cœur par défaut (une session bavarde ne prive pas les autres) |
| Compromis, il peut | tout voir et tout taper (de confiance, É3 §17.1) | mentir sur **sa** grille, répondre faux à **son** programme |
| Il ne peut pas | — | toucher la ligne système, les invites, la connexion, une autre session ; lire une frappe hors de sa session au premier plan |
| Relancé par | `init` | la console (nouvelle grille, la session est notifiée `Restarted` et le shell redessine) |

Coût de la scission : un processus et 4 Mio par session, une copie de la
grille (≈ 50 Kio pour 106 × 32 cellules de 16 octets) par image rendue,
une traversée de plus par touche (≈ 1,5 µs mesuré par Basalte, PP §1.1) —
négligeable devant la frappe. Gain : un défaut de l'analyseur VT ne peut
plus forger une invite ni capter un mot de passe.

### Grille partagée (`silex-proto-vt` 1.0, interne, et `silex-vt-grid`, pur)

```rust
/// Disposition dans la Memory de grille (écrite par vt, lue par la console).
#[repr(C)] pub struct GridHeader { pub generation: u64, pub cols: u16, pub rows: u16, pub cursor_col: u16, pub cursor_row: u16, pub flags: u32 }
#[repr(C)] pub struct Cell { pub ch: u32, pub fg: u32, pub bg: u32, pub width: u8, pub attrs: u8, pub _reserved: [u8; 2] } // 16 octets

/// Côté console : copie d'abord, valide ensuite (CE « Copier puis valider »).
pub fn copy_and_validate(src: &[u8], expect_cols: u16, expect_rows: u16, out: &mut Grid) -> Result<Damage, GridError>;
pub enum GridError { Torn, BadSize, BadScalar { col: u16, row: u16 }, BadWidth { col: u16, row: u16 }, BadAttrs, Reserved }

/// Étiquette de contrôle de vt (seule la console la tient).
pub trait VtControl {
    fn hello(&self, version: Version) -> Result<Version, VtError>;
    fn attach(&self, grid: Memory, changed: Notification, cols: u16, rows: u16) -> Result<(), VtError>;
    fn key(&self, ev: KeyEvent) -> Result<(), VtError>;          // caractère composé ou touche nommée + modificateurs
    fn resize(&self, cols: u16, rows: u16) -> Result<(), VtError>;
    fn interrupt(&self) -> Result<(), VtError>;                  // Ctrl+C décidé par la console → événement à la session principale
}
pub enum KeyEvent { Char(char, Mods), Named(NamedKey, Mods) }
```

- `vt` écrit la grille, incrémente `generation` en dernier (`Release`),
  signale ; la console lit `generation`, copie, relit `generation` : si
  elle a changé, `Torn` et on recommence (au plus 3 fois, puis image
  précédente gardée).
- Validation de chaque cellule : `ch` scalaire Unicode (pas de
  demi-codet, pas de contrôle C0/C1 autre que l'espace), `width` ∈
  {0, 1, 2} et cohérente avec la table de largeur de la console, `attrs`
  dans les bits connus, réservés nuls, dimensions égales à celles
  demandées. Cellule invalide → cellule de remplacement (`�`) et compteur
  `console: vt <sid> invalid cells <n>` ; jamais de panique.
- La console ne dessine **jamais** la grille sur la dernière ligne
  (ligne système) ni pendant une invite sur l'avant-dernière.

### Rendu (console)

Spleen 12 × 24 en PSF2 (`silex-psf`, licence BSD-2-Clause à vérifier, É3
§22) ; 1280 × 800 → 106 × 33 cellules, dont **la dernière ligne
réservée** (grille de `vt` : 32 lignes) ; **pendant une invite, la grille
cède une seconde ligne** (31 lignes ; `resize` à `vt` ; question Q12) ;
glyphe absent : cadre avec le point de code en hexadécimal. Seules les
cellules modifiées (dommages rendus par `copy_and_validate`) sont
redessinées, `present` sur au plus 16 rectangles fusionnés (B2 Q12). Pas
de clignotement (aucun réveil au repos). Build de test : chaque ligne
rendue aussi sur la série (`console: <ligne>|<texte>`, contrôles
échappés).

### Ligne système

Seul le fil de rendu de la console l'écrit ; contenu : programme au
premier plan (identité fournie par le shell **et vérifiée** : c'est la
poignée `permd` qui la donne en 3.6 ; avant, « shell »), état, invites,
menu de la SAS. Jamais le titre d'un programme (OSC 0/2 jeté par `vt` à
l'étape 3), jamais un texte de programme sans guillemets ni attribution.
Style : inverse + préfixe `[Silex]`, mais la **position** est l'argument
(É3 §17.2).

### Sessions (`silex-proto-term` 1.0, servi par `vt`)

Comme É3 §11.3, mais le serveur est `vt` : `open_session(Notification)` →
`Memory` de deux anneaux d'**octets** (sortie 64 Kio, entrée 4 Kio ;
variante octets de `silex-ring`, écart P1), taille ;
`set_foreground(session)` (session principale seulement, transmis à la
console qui décide quel `vt` est au premier plan) ; `size`.
Notification : entrée, place, événement (taille ; **interruption** =
`Ctrl+C` décidé par la console, livré par `vt` à la session principale
comme événement et non comme octet). Les octets lus de l'anneau sont
**copiés** puis donnés à `rustty-vt-core` ; le quota de processeur de
`vt` borne une session qui dépasse 4 Mio/s.

### Clavier (console)

- `silex-keymap` : `l10n/keyboards/{fr,us}.kbd` compilés par `xtask` ;
  code physique (Linux, `virtio-input`) → position → niveau (`Maj`,
  `AltGr`) → caractère ou touche morte ; composition (`^` + `e` → `ê`,
  `¨` + `e` → `ë`, morte + espace → la marque seule, morte + touche sans
  composition → les deux).
- **SAS** : `Ctrl+Alt+Suppr` reconnue sur les **codes physiques**, avant
  la disposition ; jamais transmise à un `vt` ; à ce jalon, elle ouvre le
  menu de la ligne système (« Verrouiller » grisé jusqu'à 3.8).
- **Répétition** (écart P5) : délai 500 ms, 30 répétitions/s, au
  battement (10 ms) ; jamais de répétition vers une invite.
- La console envoie à `vt` des `KeyEvent` **déjà composés** ; `vt`
  encode (flèches, fonctions, modes du curseur : `keyboard/encode` de
  `rustty-vt-core`).
- Pendant une invite ou en mode connexion, **aucune** touche n'atteint un
  `vt`.

### Automate de l'invite (`silex-prompt`, pur)

Entrées : `shown(t)`, `key_down(code, t)`, `key_up(code, t)`. Une réponse
n'est acceptée que si `t ≥ shown + 500 ms` **et** la touche a été enfoncée
après `shown` (une touche tenue avant l'apparition est ignorée jusqu'à son
relâchement) ; seuls les chiffres des choix répondent ; `Entrée` ne
choisit rien. Horloge simulée sur l'hôte.

### Localisation

Comme É3 §14 : sous-ensemble Fluent, `silex-l10n` (repli `fr-CA` → `fr`
→ `en` → `fr`), `silex-l10n-compile`, fonctions typées générées par
`build.rs`, `qps-ploc`, CLDR réduit (< 4 Kio par langue-région). Service
`locale` (`silex-proto-locale` : `get`, `subscribe`, `set` et
`set_override` en administration) ; changement → notification → la
console recharge **ses** catalogues depuis `resources` et redessine la
ligne système. **Catalogues du système** (`console.*`, `perm.*`,
`login.*`) : compilés dans `resources/l10n/system/`, lus par la console
elle-même (V8 : un `locale` compromis ne peut pas changer « Refuser » en
« Accorder ») ; catalogues du shell et des applications : servis par
`locale`. Un catalogue d'application ne définit que `app.<id>.…`
(vérifié au chargement).

### Modèle d'exécution

| Composant | Fils | État partagé | Séquentiel | Tests |
|---|---|---|---|---|
| console | 1 fil d'entrée, 1 fil de rendu | grille **copiée** par session (fil de rendu seul) ; état des invites et du mode (fil d'entrée écrit, fil de rendu lit un instantané) | rendu des invites, de la ligne système, de la connexion | modèle « invite ouverte pendant qu'une touche part vers `vt` » : jamais livrée |
| `vt` | 1 | grille partagée avec la console (écrivain unique, génération) | tout | `vt-hostile`, `vt-grid-lie` |
| `locale` | 1 | — | tout | — |

## Interfaces

- Consommées : `display` et `input` (B2 2.6, 2.7), `silex-ring` (variante
  octets, P1), `rustty-vt-core` (par `vt` seul), `logd`, `resources`.
- Produites : `silex-proto-term` 1.0 (par `vt`), `silex-proto-vt` 1.0
  (interne), `silex-proto-locale` 1.0, API d'invite (méthodes de la
  console réservées à l'étiquette `permd`), étiquette « sessions »
  réservée pour `sessiond` (3.8), `silex-vt-grid`, `silex-psf`,
  `silex-keymap`, `silex-l10n`, `silex-prompt`.

## Preuves

Tests **d'abord**, sur l'hôte et sous Miri :

- `rustty-vt-core` (ses tests + fuzzing : grille valide, travail par
  octet borné, mémoire bornée, aucune réponse hors DA/DSR).
- `silex-vt-grid` : grilles hostiles fuzzées (tailles fausses,
  scalaires invalides, largeurs 3, réservés non nuls, génération qui
  change pendant la copie) → erreur ou remplacement, jamais de panique ni
  de lecture hors de la `Memory` ; propriété : pour toute grille
  d'entrée, la sortie ne contient que des cellules valides.
- `silex-psf` (polices hostiles) ; `silex-keymap` (chaque touche des deux
  dispositions, composition, SAS reconnue sous toute disposition) ;
  `silex-l10n` (catalogues hostiles, pluriels, repli, arguments) ;
  `silex-prompt` (horloge simulée : touche tenue, rafale avant 500 ms,
  `Entrée`).
- `console-sim` : la console contre un `vt` simulé et une horloge
  simulée (réemployée par 3.8).
- **Scénarios QEMU** :

| Scénario | Prouve | Échec |
|---|---|---|
| `console` | texte de démonstration (accents, `œ`, SGR 16/256/24 bits, écran alternatif) : lignes `console:` + somme de la capture | ligne ou somme différente |
| `console-keymap` | touches injectées (QMP) : `fr` puis `us` ; `^` + `e` → `ê` | caractère faux |
| `console-repeat` | touche tenue 1,2 s → 1 + 21 répétitions (± 1) | aucune ou trop |
| `vt-hostile` | un programme écrit 1 Mio d'octets aléatoires et des séquences pathologiques (CSI à 10⁴ paramètres, OSC de 1 Mio, `ESC [ 21 t`, DECRQSS, OSC 52 `?`, OSC 50, C1 sur 8 bits, `REP` géant) : console vivante, **ligne système intacte** (somme de sa bande), **aucun octet** renvoyé hors DA/DSR | octets renvoyés, ligne système touchée, console morte |
| `vt-grid-lie` (fonctionnalité de test de `vt` : il écrit des cellules invalides et change `cols`) | la console affiche des remplacements, compte les cellules invalides, garde la ligne système | panique, ligne système touchée |
| `vt-crash` (fonctionnalité de test : `vt` se termine en faute au 1 000ᵉ octet) | la console relance `vt`, la session reçoit `Restarted`, le shell redessine ; les autres sessions ne voient rien | console morte ou autre session touchée |
| `vt-no-keys-in-prompt` | invite ouverte pendant qu'un programme attend une touche : aucune touche n'atteint `vt` (compteur de `vt` en build de test) | touche livrée |
| `console-sas` | `Ctrl+Alt+Suppr` injectée : menu de la ligne système ; le programme au premier plan ne reçoit rien | combinaison livrée |
| `console-sessions` | deux sessions (deux `vt`) écrivent ; premier plan basculé ; `Ctrl+C` livré à la principale seulement | interruption livrée comme octet |
| `locale-switch` | démarrage en `en` ; `locale set fr` par un client d'administration → ligne système en français, sans redémarrage | redémarrage nécessaire |
| `locale-lie` (fonctionnalité de test de `locale` : il rend des textes faux) | les textes de l'invite et de la ligne système restent ceux du catalogue système | texte faux à l'écran |
| `pseudo-locale` | en `qps-ploc`, aucune ligne de la ligne système tronquée sans signe de troncature | troncature muette |

## Ce qui se teste sur l'hôte

Tout `silex-vt-grid`, `silex-psf`, `silex-keymap`, `silex-l10n`,
`silex-l10n-compile`, `silex-prompt`, `rustty-vt-core`, et `console-sim`
(console + `vt` simulé + horloge simulée). Sur QEMU seulement : rendu,
injection de touches, relance de `vt`, mesures.

## Tâches

1. (rustty) `rustty-vt-core` et ses exigences (préalable ci-dessus).
2. `silex-vt-grid` et `silex-proto-vt` (tests d'abord : fuzzing des
   grilles, modèle de la génération).
3. `silex-psf`, Spleen (licence, couverture `œ`, É3 R5).
4. `silex-keymap`, compilateur `.kbd`, répétition, SAS.
5. `silex-l10n`, `silex-l10n-compile`, CLDR, `qps-ploc` (coordination
   avec Jaspe : I11) ; catalogues système dans `resources`.
6. Variante octets de `silex-ring` (P1) ; `silex-proto-term` servi par
   `vt`.
7. `vt` : `rustty-vt-core`, grille, encodage des touches, relance.
8. `console` : rendu, ligne système, sessions, entrée, `silex-prompt`,
   SAS, mode connexion réservé ; `console-sim`.
9. `locale`, `silex-proto-locale` ; catalogues `fr`, `en`.
10. Scénarios ; mesures (frappe → caractère, `cat` 1 Mio).
11. Manuels (utilisateur : clavier, langue, ligne système, « une invite
    n'apparaît que sur la dernière ligne », SAS ; administrateur : `vt`
    relancé ; développeur : `term`, `l10n`) ; README ; É3 amendée (§11.1
    → rustty, §10 répétition et scission `console`/`vt`, hauteur de
    l'invite).

## Critères de fin

- Tous les scénarios passent, avec et sans KVM, en `@kpti` et `@flat`,
  sous `-smp 1` et `-smp 4`.
- Frappe → caractère < 10 ms et `cat` de 1 Mio < 300 ms **avec** la
  scission (É3 §18), consignés.
- `console` < 2 000 lignes hors tests, mesuré ; aucune ligne de `console`
  n'analyse d'octet venu d'un programme (relu : la seule entrée hostile
  est `copy_and_validate`).
- `vt` ne détient que les capacités de la table ci-dessus (scénario
  `sandbox`-like : liste des capacités imprimée en build de test).

## À vérifier

- Licence exacte de Spleen et couverture Latin-9 (É3 §22).
- Injection QMP `input-send-event` pour une touche tenue (répétition) et
  `send-key` pour `ctrl-alt-delete`.
- Comportement d'xterm en UTF-8 vis-à-vis des C1 sur 8 bits (05 §4.1).
- Coût mesuré de la copie de grille par image (estimé ≈ 50 Kio).
