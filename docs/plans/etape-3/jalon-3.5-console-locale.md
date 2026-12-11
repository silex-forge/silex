# Jalon 3.5 — console texte (cœur de rustty), clavier, localisation

> **Statut : proposition**, écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; décisions du 2026-12-11 dans le [découpage](00-decoupage.md). Les numéros de version cités suivent la règle de CE §5 (jalon 3.N → 0.(15+N).0, jalon IOMMU 2.5 adopté) ; les jalons sont le repère entre projets.
>
> Abréviations : « É3 » = [conception de l'étape 3](../../design/2026-12-07-silex-etape-3-fichiers-terminal.md) ; « CE » = [conception d'ensemble](../../design/2026-12-07-silex-os-design.md) ; « README » = [index des spécifications](../../design/README.md) ; « B2 » = [plans de l'étape 2](../etape-2/00-decoupage.md) ; « 00 » = [découpage](00-decoupage.md) ; « 01 » à « 05 » = [écarts](../../design/etape-3-ecarts.md), [questions](../../design/etape-3-questions.md), [menace](../../design/etape-3-modele-de-menace.md), [Ardoise](../../design/etape-3-ardoise.md), [rustty](../../design/etape-3-rustty.md) ; « A… » = exigences de Pyrite (dépôt Pyrite, `docs/exigences-amont.md`) ; « X…, D… » = Géode (`docs/design/conception.md`) ; « J » = Jaspe (`docs/architecture.md`).

> **Amendé le 2026-12-11** ([exigences du 2026-12-11](../../design/exigences-2026-12-11.md)) : **À scinder** (violation V4 de P1, décidé le 2026-12-11) : la console mêle ici l'analyseur VT hostile (`rustty-vt-core`) et le chemin de confiance (ligne système, invites, et bientôt la connexion de 3.8). Elle devient deux processus : `console` (écran, clavier, ligne système, invites, connexion ; < 2 000 lignes, aucune donnée hostile hors touches) et `vt` (confiné, `rustty-vt-core`, reçoit les octets du programme et rend une grille de cellules dans une `Memory` que la console copie puis valide). Les catalogues du système (invites, connexion) sont lus par la console depuis `resources`, pas servis par `locale` (V8). Le reste du plan est à amender en conséquence à l'ouverture du jalon.

**Objectif :** la console du système possède l'écran et le clavier,
dessine une grille tenue par **`rustty-vt-core`** (cœur extrait de rustty,
[`05-rustty.md`](../../design/etape-3-rustty.md) §4.1) avec une police bitmap, réserve la
**ligne système** que nul programme n'atteint, sert `silex-proto-term` à
plusieurs sessions, traduit les touches physiques par `silex-keymap`
(`fr`, `us`, touches mortes, répétition) ; `locale` tient langue, région
et clavier ; `silex-l10n` affiche des textes localisés, changés sans
redémarrage.

**Conception :** É3 §10, §11.2–11.3, §14 ; 05 (remplace É3 §11.1) ; B2
2.6 (`display`), 2.7 (`input`, `silex-ring`) ; Jaspe (architecture §10 :
texte non fiable, `silex-l10n`).

**Version :** tâche k → 0.19.k ; dernière → **0.20.0**. rustty : la
révision qui contient `rustty-vt-core` est épinglée (`rustty.rev`).

**Taille (hors tests) :** `console` < 1 500 (sans `rustty-vt-core`) ;
`silex-psf` < 300 ; `silex-keymap` < 600 ; `silex-l10n` < 1 500 ;
`silex-l10n-compile` < 1 200 ; `locale` < 500 ; `silex-prompt` < 300.

## Préalable dans le dépôt rustty (avant la tâche 1)

`rustty-vt-core` : `no_std` + `alloc`, sans dépendance tierce (automate
DEC à la place de `vte`, table de largeur générée, `base64` maison),
licence MIT OR Apache-2.0 (R1, Q-T1 : **fait** le 2026-12-11, tout rustty, 0.1.0-alpha.199), fuzzing (R3), titre nettoyé (R5),
collage encadré nettoyé (R9), rapports bornés à DA/DSR (R10), bornes de
travail (05 §4.1). La console n'active ni `graphics`, ni `links`, ni les
événements presse-papiers.

## Ce que les jalons suivants attendent de ce jalon

- `silex-proto-term` 1.0 (É3 §11.3) : le shell (3.7) et, à l'étape 6,
  rustty (dos `PtyBackend` Silex) le servent ou le consomment sans
  changement.
- **API d'invite** de la console pour `permd` (3.6) : `prompt_open`,
  `prompt_result`, armement (500 ms + touche enfoncée après l'apparition).
- `silex-l10n` et le service `locale` pour `permd` et le shell.

## Décisions

### Rendu

Spleen 12 × 24 en PSF2 (`silex-psf`, licence BSD-2-Clause à vérifier, É3
§22) ; 1280 × 800 → 106 × 33 cellules, dont **la dernière ligne réservée**
(grille du terminal : 32 lignes) ; **pendant une invite, la grille cède
une seconde ligne** (31 lignes ; événement de redimensionnement aux
sessions ; question Q12) ; glyphe absent : cadre avec le point de code en
hexadécimal. Seules les cellules modifiées sont redessinées, `present` sur
au plus 16 rectangles fusionnés (B2 Q12). Pas de clignotement (aucun
réveil au repos). Build de test : chaque ligne rendue aussi sur la série
(`console: <ligne>|<texte>`, contrôles échappés).

### Ligne système

Seul le fil de rendu de la console l'écrit ; contenu : programme au
premier plan (identité fournie par le shell **et vérifiée** : c'est la
poignée `permd` qui la donne en 3.6 ; avant, « shell »), état, invites.
Jamais le titre d'un programme (OSC 0/2 ignoré à l'étape 3), jamais un
texte de programme sans guillemets ni attribution. Style : inverse +
préfixe `[Silex]`, mais la **position** est l'argument (É3 §17.2).

### Sessions (`silex-proto-term` 1.0)

Comme É3 §11.3 : `open_session(Notification)` → `Memory` de deux anneaux
d'**octets** (sortie 64 Kio, entrée 4 Kio ; variante octets de
`silex-ring`, écart P1), taille ; `set_foreground(session)` (session
principale seulement) ; `size`. Notification : entrée, place,
événement (taille ; **interruption** = `Ctrl+C` livré à la session
principale). Les octets lus de l'anneau sont **copiés** puis donnés à
`rustty-vt-core` ; une session qui dépasse 4 Mio/s est servie à tour de
rôle (pas de famine des autres).

### Clavier

- `silex-keymap` : `l10n/keyboards/{fr,us}.kbd` compilés par `xtask` ;
  code physique (Linux, `virtio-input`) → position → niveau (`Maj`,
  `AltGr`) → caractère ou touche morte ; composition (`^` + `e` → `ê`,
  `¨` + `e` → `ë`, morte + espace → la marque seule, morte + touche sans
  composition → les deux).
- **Répétition** (écart P5 : ni B2 2.7 ni É3 ne la placent) : délai
  500 ms, 30 répétitions/s, au battement (10 ms) ; jamais de répétition
  vers une invite.
- Encodage vers le programme : `rustty-vt-core` (`keyboard/encode`
  descendu dans le cœur) — flèches, fonctions, modes du curseur.
- Pendant une invite, **aucune** touche n'atteint une session.

### Automate de l'invite (`silex-prompt`, pur)

Entrées : `shown(t)`, `key_down(code, t)`, `key_up(code, t)`. Une réponse
n'est acceptée que si `t ≥ shown + 500 ms` **et** la touche a été enfoncée
après `shown` (une touche tenue avant l'apparition est ignorée jusqu'à son
relâchement) ; seuls les chiffres des choix répondent ; `Entrée` ne choisit
rien. Horloge simulée sur l'hôte.

### Localisation

Comme É3 §14 : sous-ensemble Fluent, `silex-l10n` (repli
`fr-CA` → `fr` → `en` → `fr`), `silex-l10n-compile`, fonctions typées
générées par `build.rs`, `qps-ploc`, CLDR réduit (< 4 Kio par
langue-région). Service `locale` (`silex-proto-locale` : `get`,
`subscribe`, `set` et `set_override` en administration) ; changement →
notification → la console recharge et redessine la ligne système.
Catalogues `fr` et `en` de la console (et du shell, préparés pour 3.7).
Un catalogue d'application ne définit que `app.<id>.…` (vérifié au
chargement).

### Modèle d'exécution

| Composant | Fils | État partagé | Séquentiel | Tests |
|---|---|---|---|---|
| console | 1 fil d'entrée, 1 fil de rendu | grille sous `Mutex` court (entrée → grille → rendu) ; ligne système : fil de rendu seul | rendu des invites | modèle de la grille partagée ; `console-hostile` |
| `locale` | 1 | — | tout | — |

## Interfaces

- Consommées : `display` et `input` (B2 2.6, 2.7), `silex-ring`
  (variante octets, P1), `rustty-vt-core`, `logd`.
- Produites : `silex-proto-term` 1.0, `silex-proto-locale` 1.0, API
  d'invite (méthodes de la console réservées à l'étiquette `permd`),
  `silex-psf`, `silex-keymap`, `silex-l10n`, `silex-prompt`.

## Preuves

- **Hôte et Miri** : `rustty-vt-core` (ses tests + fuzzing : grille
  valide, travail par octet borné, mémoire bornée, aucune réponse hors
  DA/DSR) ; `silex-psf` (polices hostiles) ; `silex-keymap` (chaque touche
  des deux dispositions, composition) ; `silex-l10n` (catalogues
  hostiles, pluriels, repli, arguments) ; `silex-prompt` (horloge
  simulée : touche tenue, rafale avant 500 ms, `Entrée`).
- **Scénarios QEMU** :

| Scénario | Prouve | Échec |
|---|---|---|
| `console` | texte de démonstration (accents, `œ`, SGR 16/256/24 bits, écran alternatif) : lignes `console:` + somme de la capture | ligne ou somme différente |
| `console-keymap` | touches injectées (QMP) : `fr` puis `us` ; `^` + `e` → `ê` | caractère faux |
| `console-repeat` | touche tenue 1,2 s → 1 + 21 répétitions (± 1) | aucune ou trop |
| `console-hostile` | un programme écrit 1 Mio d'octets aléatoires et des séquences pathologiques (CSI à 10⁴ paramètres, OSC de 1 Mio, `ESC [ 21 t`, DECRQSS, OSC 52 `?`, OSC 50, C1 sur 8 bits, `REP` géant) : console vivante, **ligne système intacte** (somme de sa bande), **aucun octet** renvoyé hors DA/DSR | octets renvoyés, ligne système touchée, console morte |
| `console-sessions` | deux sessions écrivent ; premier plan basculé ; `Ctrl+C` livré à la principale seulement | interruption livrée comme octet |
| `locale-switch` | démarrage en `en` ; `locale set fr` par un client d'administration → ligne système en français, sans redémarrage | redémarrage nécessaire |
| `pseudo-locale` | en `qps-ploc`, aucune ligne de la ligne système tronquée sans signe de troncature | troncature muette |

## Tâches

1. (rustty) `rustty-vt-core` et ses exigences (préalable ci-dessus).
2. `silex-psf`, Spleen (licence, couverture `œ`, É3 R5).
3. `silex-keymap`, compilateur `.kbd`, répétition.
4. `silex-l10n`, `silex-l10n-compile`, CLDR, `qps-ploc` (coordination avec
   Jaspe : I11).
5. Variante octets de `silex-ring` (P1) ; `silex-proto-term`.
6. `console` : rendu, ligne système, sessions, entrée ; `silex-prompt`.
7. `locale`, `silex-proto-locale` ; catalogues `fr`, `en`.
8. Scénarios ; mesures (frappe → caractère, `cat` 1 Mio).
9. Manuels (utilisateur : clavier, langue, ligne système, « une invite
   n'apparaît que sur la dernière ligne » ; développeur : `term`, `l10n`) ;
   README ; É3 amendée (§11.1 → rustty, §10 répétition, hauteur de
   l'invite) ; version 0.20.0.

## À vérifier

- Licence exacte de Spleen et couverture Latin-9 (É3 §22).
- Injection QMP `input-send-event` pour une touche tenue (répétition).
- Comportement d'xterm en UTF-8 vis-à-vis des C1 sur 8 bits (05 §4.1).
