# Transparence, flou et micro-effets 3D — le point de vue du système

> **Statut : proposition** (écrite le 2026-12-11, relue et versée dans le dépôt Silex le même jour ; les décisions du propriétaire du 2026-12-11 sont dans la [synthèse](exigences-2026-12-11.md)). Exigence 2,
> mot pour mot : « Prévoir transparence flou et micro effets 3d pour
> version future de jaspe. »
> Le côté **interne** de Jaspe (liste d'affichage, jetons) est traité par un
> autre écrivain ; ce document ne dit que ce que le **système** —
> compositeur, protocole, sécurité, budget, accessibilité — doit prévoir.
>
> **Contradiction à lever d'abord** : la charte interdit aujourd'hui
> « transparence, flou, ombres floues, dégradés, coins arrondis
> (définitivement, pas seulement pour ce thème) » (charte §14 ; aussi §2
> principe 2, §13.2 ; É6 §2 et 5.2 ; architecture de Jaspe §3.3). « Prévoir
> pour une version future » demande d'**ôter « définitivement »** et de
> ranger ces effets dans une révision de la charte (00, I2 et question V1).
>
> Abréviations communes : « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « É2, É3, É6, É7 » = documents d'étape de ce dossier ; « B3.x » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) (jalon 3.x) ; « AR » = conception d'Ardoise (dépôt Ardoise, `docs/design/conception.md`) ; « GÉ » = conception de Géode (dépôt Géode, `docs/design/conception.md`) ; « 00 » à « 04 » = [synthèse](exigences-2026-12-11.md), [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md), [Galet sur Jaspe](galet-sur-jaspe.md), [effets visuels](effets-visuels.md).
>
> **Décidé le 2026-12-11 (V1)** : le mot « définitivement » est retiré de la charte ; transparence, flou et micro-effets 3D sont **prévus pour une version future**, calculés par le **compositeur seul**. Les réservations et budgets ci-dessous restent des propositions.

## 1. Ce que cela veut dire, concrètement, pour Silex

Trois familles, chacune **rare et fonctionnelle** (sobriété : légèreté est
la priorité 3, beauté la 6) :

| Effet | Où | Pourquoi | Où **jamais** |
|---|---|---|---|
| **Verre givré** (flou d'arrière-plan + teinte) | panneau du bureau, lanceur, menus et bulles de la coquille, notifications, fond de l'écran de verrouillage (flou du fond du bureau, **pas** des fenêtres) | situer une surface éphémère au-dessus du contenu sans le cacher entièrement | **couche `system`** : invites, sélecteur, cadre de demande, écran de connexion restent **opaques** (un chemin de confiance doit être sans ambiguïté et ne rien laisser voir de ce qui est derrière) ; corps des fenêtres d'application, texte dense |
| **Transparence partielle** (opacité < 1) | ombres douces (strate adoucie), fondu d'apparition d'un menu (80 ms), surfaces que le compositeur dessine lui-même | profondeur, continuité | contenu fourni par une application au-dessus d'une **autre** application (§3.2) |
| **Micro-effets 3D** (2,5D) | enfoncement d'un bouton (1 px et ombre réduite), légère inclinaison d'une tuile du lanceur au survol (≤ 3°), mise à l'échelle 0,98 → 1 à l'ouverture d'une fenêtre (120 ms), parallaxe de 2 à 4 px du motif du bureau au changement d'espace | retour tactile visuel, sens des transitions | toute transformation **permanente** d'une fenêtre (le texte doit rester aligné sur la grille des pixels) ; toute vraie 3D (pas de tampon de profondeur) |

## 2. Ce que le compositeur de l'étape 6 doit prévoir dès maintenant

Le compositeur actuel compose **directement dans le tampon de balayage**,
toutes surfaces opaques, sans tampon intermédiaire (É6 5.1–5.3). Pour ne
pas tout refaire plus tard, ce qu'il faut réserver **en 1.0** (sans rien
livrer) :

| Réservation | Où | Coût en 1.0 |
|---|---|---|
| Champ `alpha_mode` de `attach` : `Opaque` (seul permis en 1.0), `Premultiplied` (réservé) — le format ARGB 8888 prémultiplié est **déjà** celui du protocole (É6 7.10) | `silex-proto-window` 1.0 | un octet |
| Message `set_material(région, matériau)` **réservé** (numéro de méthode fixé, rend `Unsupported` en 1.0) ; `matériau` ∈ jetons du système (`verre`, `givre`), jamais une valeur libre | `silex-proto-window` | un numéro |
| `Renderer::compose(&Scene, &Region, &mut Target)` (architecture Jaspe §3.4) : `Target` peut être **un tampon en mémoire vive** et pas seulement le tampon de balayage | trait du compositeur | rien |
| Scène : chaque surface porte déjà une forme (pans) ; y ajouter `opacity: u8` (255 en 1.0) et `transform: Option<Affine2>` (None en 1.0) | `silex-comp-core` | deux champs |
| Dégâts : la fonction « surface abîmée → région à recomposer » prend un **rayon d'extension** (0 en 1.0 ; = rayon du flou ensuite) | `silex-comp-core` | un paramètre |
| Calques par fenêtre : chaque fenêtre garde ses deux tampons (É6 5.2) ; un **calque hors écran** n'est créé que pour une surface qui a un effet en cours (animation, opacité < 1) | futur | rien |

**Le tampon de composition** : le flou d'arrière-plan doit **relire** ce
qui est déjà composé sous la surface. Relire le tampon de balayage
(mémoire *write-combining*) est très lent (non mesuré ici ; constat connu
des pilotes d'affichage). Il faut donc, dès qu'un effet est actif,
composer dans un tampon en mémoire vive puis copier les zones abîmées vers
le balayage : **+ W × H × 4** (4 Mio en 1 280 × 800, 7,9 Mio en
1 920 × 1 080). La cible « bureau au repos < 64 Mio » (É6 16.1, total
60 Mio) ne le permet pas toujours : ce tampon est **pris seulement quand
un effet est visible** et rendu après 2 s sans effet (le panneau en verre
étant visible en permanence, le réglage « Réduire la transparence »
l'évite tout à fait).

## 3. Sécurité

### 3.1 Le flou est calculé par le compositeur, jamais par l'application

- Une application **ne reçoit jamais** de pixels qui ne sont pas les siens
  (É6, anti-objectifs : « une application qui lit les pixels d'une autre
  fenêtre »). Un flou d'arrière-plan calculé par l'application exigerait
  de lui donner l'image de ce qui est derrière elle : refusé.
- L'application **déclare** une région et un **matériau du système**
  (`set_material`) ; le compositeur calcule le flou à la composition,
  dans son propre tampon, et le résultat ne quitte jamais le compositeur.
- La capture d'écran (`screen-capture`, É6 5.8) reste la seule façon
  d'obtenir des pixels composés, par autorisation.
- **Temps constant quant au contenu** : le coût du flou ne dépend que de
  la surface et du rayon, jamais des valeurs des pixels (pas de saut sur
  des zones uniformes), pour qu'une application ne puisse pas déduire
  quelque chose du contenu d'une autre en mesurant `frame_done`. Canal
  faible mais gratuit à fermer (non sourcé).

### 3.2 Transparence et détournement de clic

Une surface **transparente** posée au-dessus d'une autre application
montre l'autre application et reçoit les clics : c'est le détournement de
clic (*clickjacking*, non sourcé ici). Règles :

1. Une surface d'application est composée **opaque** sauf dans ses régions
   déclarées `set_material` (matériaux du système, opacité minimale fixée
   par le jeton, par exemple 0,8) et ses ombres.
2. Toute région d'une surface dont l'opacité effective est < 0,8 est
   **transparente aux entrées** : le pointeur y atteint ce qui est dessous
   (non sourcé : Android applique une règle voisine aux superpositions
   d'autres applications).
3. Une application ne peut rendre translucide que **sa propre** fenêtre au
   rang `normal` ; elle ne peut jamais rendre translucide une surface qui
   recouvre une fenêtre **d'une autre identité** pendant une invite.
4. La **couche système** n'a jamais d'opacité < 1 (§1) : une invite
   translucide laisserait une application dessiner « à travers » elle.
5. Décorations (titre, identité vérifiée, puces) : toujours opaques.

### 3.3 Contraste

Du texte posé sur du verre doit garder le contraste AA (4,5:1) quel que
soit ce qui est derrière. Plutôt que de mesurer le fond à chaque image, le
matériau porte une **teinte d'opacité minimale** calculée pour le pire cas
(fond noir et fond blanc) : l'outil de la charte (`outils/construire.py`)
vérifie, pour chaque schéma et thème, que `texte` sur `mélange(teinte,
fond extrême)` atteint 4,5:1 ; sinon la teinte est relevée. Conséquence
probable : un verre assez peu transparent (≈ 0,75 à 0,85 d'opacité de
teinte ; non mesuré).

## 4. Accessibilité

| Réglage (Réglages › Accessibilité) | Effet | Par défaut |
|---|---|---|
| **Réduire la transparence** | tout matériau devient son jeton opaque ; pas de tampon de composition | désactivé, **sauf** activé automatiquement si le budget de §5 n'est pas tenu |
| **Réduire les animations** (existe déjà : charte, mouvement) | aucun fondu, aucune inclinaison, aucune mise à l'échelle : changements instantanés | désactivé ; à l'étape 6, tout se comporte comme s'il était activé (charte) |
| **Contraste élevé** (thème AAA prévu, charte §14) | implique « Réduire la transparence » | désactivé |

Ces réglages vivent dans la session (`config`), sont transmis au
compositeur avec le thème (`set_theme`, É6 7.8) et aux applications par
`theme_changed` ; une application n'a pas à les lire elle-même : la boîte
à outils ne produit plus d'éléments animés quand ils sont actifs.

## 5. Budget par image sur processeur

Référence : 60 images/s = 16,7 ms ; composition plein écran < 4 ms
(1 280 × 800) et zone 100 × 100 < 0,2 ms (É6 16.2). Estimations **non
mesurées** (débit de référence de l'architecture de Jaspe §3.3 : ≈ 8 Go/s
d'écriture par cœur sous KVM) :

| Opération | Méthode | Coût estimé (1 cœur) |
|---|---|---|
| Flou d'arrière-plan du panneau (56 × 800 px) | réduction ×4, trois passes de flou-boîte séparables (approximation d'une gaussienne), agrandissement bilinéaire, teinte | < 0,2 ms |
| Flou d'un menu (300 × 400 px) | idem | < 0,3 ms |
| Flou plein écran (fond de l'écran de verrouillage, 1 920 × 1 080) | idem, **une fois** puis mis en cache (le fond ne change pas) | ≈ 2 ms la première fois |
| Opacité d'une surface (fondu de 80 ms, 5 images) | mélange prémultiplié par ligne | ≈ celui d'une copie, ×2 |
| Mise à l'échelle 0,98 → 1 d'une fenêtre (120 ms) | échantillonnage bilinéaire de la surface entière | ≈ 1 ms pour une fenêtre de 1 040 × 720 |
| Copie tampon de composition → balayage | zones abîmées seulement | ≈ 0,5 ms plein écran |

**Règles** :

- **Budget des effets : 3 ms par image** au total, mesuré par le
  compositeur ; dépassé trois images de suite → les effets de cette
  surface passent au matériau opaque jusqu'à la fin de l'animation, et
  l'événement est compté (`measure: effects degraded`).
- **Cache** : le flou sous une surface n'est recalculé que si la région
  dessous est abîmée (rayon d'extension, §2) ; au repos, **zéro calcul**
  (invariant 1 de Jaspe : rien n'est redessiné tant que rien ne change).
- **Parallélisme** : les tuiles de 64 × 64 du compositeur (architecture §1)
  s'appliquent aux passes de flou, avec une marge de recouvrement égale au
  rayon ; un pixel reste écrit par un seul fil (invariant 2).
- Les animations ne se déclenchent que sur un geste de l'utilisateur
  (jamais d'animation de fond : zéro réveil au repos).

## 6. Passage futur sur carte graphique

- Le trait `Renderer` (É6 7.10) reçoit une seconde réalisation sur
  `virtio-gpu` 3D puis sur de vrais pilotes ; le flou, l'opacité et les
  transformations sont les opérations qui y gagnent le plus.
- **Seul le compositeur** soumet du travail à la carte graphique pour la
  composition ; les **shaders** sont ceux du compositeur, compilés à sa
  construction ; une application ne fournit jamais de shader au
  compositeur (YAGNI, et surface d'attaque d'un compilateur de shaders
  dans le processus le plus privilégié de l'interface).
- Le pilote graphique accéléré est un processus à part, sous IOMMU (02,
  V1) ; s'il tombe, le compositeur revient au rendu processeur **sans
  effets** (« Réduire la transparence » forcé) et le dit.
- Les surfaces restent en `shm` tant qu'une application n'a pas besoin
  d'un tampon `gpu` (É6 7.10) ; les effets n'en dépendent pas.

## 7. Questions ouvertes

| N° | Question | Proposition |
|---|---|---|
| V1 | Lever le « définitivement » de la charte (§14) ? | oui : une **révision 2 de la charte** (« Jaspe 2 ») qui permet verre, opacité et micro-effets dans les seuls lieux de §1 ; la pierre reste opaque pour le contenu et le chemin de confiance |
| V2 | Les effets sont-ils actifs par défaut quand ils viendront ? | oui si le budget de §5 est tenu sur la machine (mesure au premier démarrage), sinon « Réduire la transparence » activé d'office |
| V3 | Coins arrondis avec la transparence ? | non : les pans à 45° restent la signature (charte §15.1) ; l'anticrénelage des pans devient possible avec l'opacité, à décider par la charte |
| V4 | Les applications peuvent-elles demander du verre pour leurs propres barres latérales ? | oui, par `set_material` seulement, matériaux du système seulement, dans leur fenêtre seulement (§3.2) |
| V5 | À quel jalon ? | réservations de §2 au jalon 6.2 (protocole 1.0, `silex-comp-core`) ; réalisation après l'étape 6 (« version future »), au plus tôt avec la mesure du jalon 6.8 qui dira s'il reste de la marge sous 64 Mio |
| V6 | L'écrivain de l'interne de Jaspe doit-il prévoir des éléments `Material` dans la liste d'affichage ? | côté système : la liste d'affichage d'une application **ne contient pas** le flou ; elle peut contenir une **déclaration** de région de matériau, que `jaspe-ui-window` traduit en `set_material`. À accorder avec lui |

## Sources

- Documents internes : charte de Jaspe (§2, §13.2, §14, §15) ; architecture de Jaspe (§1 invariants, §3.3 coûts, §3.4 composition, §8 fils, §9 budget) ; É6 §2, §5.1–5.8, §7.8, §7.10, §16.
- Le reste (coût de relecture de la mémoire *write-combining*, règle d'opacité d'Android contre le détournement de clic, canal temporel du flou) : **non sourcé**, à vérifier avant d'en faire une décision.
