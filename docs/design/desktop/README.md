# Bureau de Silex : ce qui reste de l'atelier des maquettes

**La charte graphique, les jetons, les polices et les icônes ont quitté ce
dossier.** Depuis le 2026-12-09, ils sont dans le dépôt **Jaspe**
(https://github.com/silex-forge/jaspe), la boîte à outils graphique de Silex
et son système de design, qui fait foi :

| Avant, ici | Maintenant, dans Jaspe | Écart constaté le 2026-12-11 |
|---|---|---|
| `charte.md` | `design/charte.md` | 4 lignes : « la boîte à outils de Silex » devient « Jaspe » |
| `tokens.toml` | `design/tokens.toml` | aucun (identique à l'octet) |
| `outils/retouches.toml` | `design/outils/retouches.toml` | commentaire de tête : chemins de Jaspe |
| `mockups/fonts/` (5 fichiers) | `assets/fonts/` | aucun (identiques à l'octet) |
| `mockups/icons/iconpark/` (74 fichiers) | `assets/icons/iconpark/` | aucun (identiques à l'octet) |
| `mockups/icons/NOTICE` | `assets/icons/iconpark/NOTICE` | section « Dans Jaspe » ajoutée |

Jaspe a refait ses propres maquettes (`design/mockups/` : bureau,
composants, fichiers, terminal, autorisations), écrites à partir de
`tokens.toml`.

## Ce qui reste ici, et pourquoi

Ces fichiers n'ont pas été repris par Jaspe (son `design/README.md`, section
« Ce qui reste dans le dépôt de Silex », le dit) ; ils restent donc ici,
tels qu'ils étaient à la version 0.5.11 :

| Chemin | Ce que c'est |
|---|---|
| `outils/construire.py` | L'outil de dérivation d'origine : couleurs en OKLCH avec contrastes WCAG garantis, écriture de `tokens.toml`, tableaux de contraste de la charte, préparation des icônes, assemblage des maquettes et refus des effets que le rendu sur processeur ne sait pas faire. Python 3.11+, bibliothèque standard seulement. |
| `outils/sources.toml` | Les entrées de couleur : clartés de la base neutre, teintes et chromas de chaque schéma. On ajoute un schéma ici. |
| `outils/dimensions.toml` | Géométrie, polices, icônes, règles de longueur, mouvement, recopiés dans `tokens.toml`. |
| `outils/capturer.sh` | Reconstruit, puis capture chaque maquette en PNG avec Chromium sans interface. |
| `mockups/src/` | Les gabarits des maquettes d'origine, dont deux que Jaspe n'a pas refaites : `schemas.html` (la même scène dans les six schémas) et `parametres.html` (Réglages : une application, le pare-feu, langue et région), avec leurs scènes (`scene-*.part.html`). |
| `mockups/silex.css` | Les styles des composants des maquettes d'origine. |

**Ils ne se construisent plus seuls** : `construire.py` lit `charte.md`,
`retouches.toml`, les icônes et les polices, partis dans Jaspe. Pour
reconstruire, placer ce dossier à côté d'une copie de ces fichiers aux
chemins d'origine, ou lire la version 0.5.11 dans l'historique
(`git show 03a2c3e:docs/design/desktop/…`). Le report de la dérivation des
jetons en Rust est prévu dans Jaspe (`docs/architecture.md`, section 11) ;
quand il sera fait, et quand les maquettes des Réglages auront leur
équivalent, ce dossier pourra partir à son tour.

## Licences

Ces fichiers suivent la licence de Silex (MIT ou Apache-2.0). Il ne reste
ici aucune ressource tierce : les polices (SIL OFL 1.1) et les icônes
IconPark (Apache-2.0) sont dans Jaspe avec leurs licences et leur `NOTICE`.
