# Transparence, flou et micro-effets 3D — le point de vue du système

> **Statut : décidé pour le principe, proposition pour le détail.**
> Exigence 2 du propriétaire (2026-12-11), mot pour mot : « Prévoir
> transparence flou et micro effets 3d pour version future de jaspe. »
> Décidé le même jour (V1) : le mot « définitivement » est retiré de la
> charte ; ces effets sont **prévus pour une version future**, calculés par
> le **compositeur seul** ([synthèse](exigences-2026-12-11.md)).
>
> **Réécrit en 0.11.0 — correction de l'utilisateur du 2026-12-11, mot pour
> mot** : « Attention tous les efx/transparence/flou ne sont là que lorsque
> l'on gère la cg, ce n'est pas la version cpu qui les gère ». La version
> versée en 0.9.0 prévoyait les effets **sur le processeur** (budget de
> 3 ms par image, flou calculé dans un tampon de composition en mémoire
> vive) : c'était faux. Désormais :
>
> - le **rendu sur processeur ne fait aucun effet** : tout est opaque et
>   immédiat, sans fondu, sans animation, sans flou, sans transparence
>   partielle, sans transformation ;
> - transparence, flou, micro-effets 3D et animations **n'existent qu'avec
>   le rendu sur carte graphique**, version future ;
> - d'ici là, ils sont **seulement décrits dans les interfaces** (champs et
>   numéros réservés, qui rendent `Opaque` ou `Unsupported`) ;
> - le **premier bureau est sans effets**.
>
> Le principe de sécurité demeure : le flou d'arrière-plan sera calculé par
> le compositeur, jamais par l'application — mais il ne s'applique qu'au
> rendu accéléré.
>
> Le côté **interne** de Jaspe (liste d'affichage, jetons) est tenu par le
> dépôt Jaspe ; ce document ne dit que ce que le **système** —
> compositeur, protocole, sécurité, accessibilité — doit prévoir.
>
> Abréviations communes : « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « É2, É3, É6, É7 » = documents d'étape de ce dossier ; « B3.x » = [plans de l'étape 3](../plans/etape-3/00-decoupage.md) (jalon 3.x) ; « 00 » à « 04 » = [synthèse](exigences-2026-12-11.md), [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md), [Galet sur Jaspe](galet-sur-jaspe.md), [effets visuels](effets-visuels.md).

## 1. Deux rendus, une seule interface

| | Rendu sur processeur (étape 6, premier bureau) | Rendu sur carte graphique (version future) |
|---|---|---|
| Qui compose | le compositeur, dans le tampon de balayage (É6 5.1–5.3) | le compositeur seul, qui soumet son travail au pilote graphique accéléré |
| Surfaces | **opaques**, toujours | opaques, sauf les régions de matériau déclarées (§3) |
| Transitions | **immédiates** (aucun fondu, aucune animation) | fondus, mises à l'échelle, inclinaisons, courtes et sobres |
| Flou d'arrière-plan | **aucun** : un matériau devient son jeton opaque | calculé par le compositeur, dans ses propres cibles sur la carte |
| Tampon de composition en mémoire vive | **aucun** (rien à relire) | aucun non plus : les cibles intermédiaires vivent dans la mémoire de la carte |
| Budget par image | celui d'É6 16.2 (composition plein écran < 4 ms, zone 100 × 100 < 0,2 ms) ; **pas de budget d'effets**, il n'y en a pas | à mesurer à l'arrivée du rendu accéléré ; pas de chiffre avant (une estimation sur processeur n'aurait pas de sens) |

Une application écrit le même code dans les deux cas : elle déclare ce
qu'elle voudrait (§3) ; le rendu sur processeur l'ignore en restant
opaque. Il n'y a donc pas de « mode dégradé » à maintenir : l'opaque
immédiat **est** le rendu d'aujourd'hui, et il reste le repli du rendu
accéléré (pilote absent ou tombé, « Réduire la transparence », « Réduire
les animations »).

## 2. Les effets, quand la carte graphique sera là

Trois familles, chacune **rare et fonctionnelle** (sobriété : légèreté est
la priorité 3, beauté la 6) :

| Effet | Où | Pourquoi | Où **jamais** |
|---|---|---|---|
| **Verre givré** (flou d'arrière-plan + teinte) | panneau du bureau, lanceur, menus et bulles de la coquille, notifications, fond de l'écran de verrouillage (flou du fond du bureau, **pas** des fenêtres) | situer une surface éphémère au-dessus du contenu sans le cacher entièrement | **couche `system`** : invites, sélecteur, cadre de demande, écran de connexion restent **opaques** (un chemin de confiance doit être sans ambiguïté et ne rien laisser voir de ce qui est derrière) ; corps des fenêtres d'application, texte dense |
| **Transparence partielle** (opacité < 1) | ombres douces, fondu d'apparition d'un menu, surfaces que le compositeur dessine lui-même | profondeur, continuité | contenu fourni par une application au-dessus d'une **autre** application (§4.2) |
| **Micro-effets 3D** (2,5D) et animations | enfoncement d'un bouton, légère inclinaison d'une tuile du lanceur au survol (≤ 3°), mise à l'échelle à l'ouverture d'une fenêtre, **apparition du lanceur en profondeur** et **animation de l'Alt-Tab** (§6) | retour visuel, sens des transitions | toute transformation **permanente** d'une fenêtre (le texte reste aligné sur la grille des pixels) ; toute vraie 3D (pas de tampon de profondeur) |

Durées indicatives (à fixer par la charte révisée) : 80 à 250 ms, jamais
d'animation de fond, déclenchées seulement par un geste de l'utilisateur
(zéro réveil au repos).

## 3. Ce qui est décrit dès maintenant dans les interfaces (sans rien livrer)

| Réservation | Où | Ce que fait le rendu sur processeur |
|---|---|---|
| Champ `alpha_mode` de `attach` : `Opaque`, `Premultiplied` (réservé) — le format ARGB 8888 prémultiplié est **déjà** celui du protocole (É6 7.10) | `silex-proto-window` 1.0 | n'accepte que `Opaque` |
| Message `set_material(région, matériau)` **réservé** (numéro de méthode fixé) ; `matériau` ∈ jetons du système (`verre`, `givre`), jamais une valeur libre | `silex-proto-window` 1.0 | rend `Unsupported` ; la région reste opaque |
| `Renderer::compose(&Scene, &Region, &mut Target)` : trait que la réalisation accélérée implantera à son tour | compositeur | une seule réalisation, sur processeur |
| Scène : `opacity: u8` et `transform: Option<Affine2>` par surface | `silex-comp-core` | toujours 255 et `None` |
| Dégâts : « surface abîmée → région à recomposer » avec un **rayon d'extension** | `silex-comp-core` | toujours 0 |
| Préférences `EffectPrefs` (« Réduire la transparence », « Réduire les animations ») transmises avec le thème | `set_theme`, `theme_changed` | sans objet (rien à réduire) ; stockées et montrées dans les Réglages comme « avec carte graphique » |
| Transitions des widgets (apparition du lanceur, sélecteur Alt-Tab) décrites comme données (durée, courbe, profondeur), jamais exécutées | `jaspe-ui`, `desktop` | transition immédiate |

## 4. Sécurité (rendu accéléré)

### 4.1 Le flou est calculé par le compositeur, jamais par l'application

- Une application **ne reçoit jamais** de pixels qui ne sont pas les siens
  (É6, anti-objectifs : « une application qui lit les pixels d'une autre
  fenêtre »). Un flou d'arrière-plan calculé par l'application exigerait
  de lui donner l'image de ce qui est derrière elle : refusé.
- L'application **déclare** une région et un **matériau du système**
  (`set_material`) ; le compositeur calcule le flou, dans ses propres
  cibles, et le résultat ne quitte jamais le compositeur.
- **Seul le compositeur** soumet du travail de composition à la carte ;
  ses **shaders** sont les siens, compilés à sa construction ; une
  application ne fournit jamais de shader (surface d'attaque d'un
  compilateur de shaders dans le processus le plus privilégié de
  l'interface).
- La capture d'écran (`screen-capture`, É6 5.8) reste la seule façon
  d'obtenir des pixels composés, par autorisation ; les surfaces non
  capturables (É6 5.8) ne sont pas non plus floutées sous une autre.
- **Temps constant quant au contenu** : le coût du flou ne dépend que de
  la surface et du rayon, jamais des valeurs des pixels, pour qu'une
  application ne puisse rien déduire du contenu d'une autre en mesurant
  `frame_done` (canal faible, non sourcé, gratuit à fermer).

### 4.2 Transparence et détournement de clic

Une surface **transparente** posée au-dessus d'une autre application
montre l'autre application et reçoit les clics : c'est le détournement de
clic (*clickjacking*, non sourcé ici). Règles :

1. Une surface d'application est composée **opaque** sauf dans ses régions
   déclarées `set_material` (matériaux du système, opacité minimale fixée
   par le jeton, par exemple 0,8) et ses ombres.
2. Toute région dont l'opacité effective est < 0,8 est **transparente aux
   entrées** : le pointeur y atteint ce qui est dessous (non sourcé :
   Android applique une règle voisine aux superpositions).
3. Une application ne peut rendre translucide que **sa propre** fenêtre au
   rang `normal` ; jamais une surface qui recouvre une fenêtre **d'une
   autre identité** pendant une invite.
4. La **couche système** n'a jamais d'opacité < 1 (§2).
5. Décorations (titre, identité vérifiée, puces) : toujours opaques.

### 4.3 Contraste

Du texte posé sur du verre doit garder le contraste AA (4,5:1) quel que
soit ce qui est derrière : le matériau porte une **teinte d'opacité
minimale** calculée pour le pire cas (fond noir et fond blanc), vérifiée
pour chaque schéma et thème par l'outil de la charte
(`outils/construire.py`) ; sinon la teinte est relevée.

## 5. Accessibilité

| Réglage (Réglages › Accessibilité) | Effet avec carte graphique | Par défaut |
|---|---|---|
| **Réduire la transparence** | tout matériau devient son jeton opaque | désactivé |
| **Réduire les animations** | aucun fondu, aucune inclinaison, aucune mise à l'échelle : changements immédiats, comme sur processeur | désactivé |
| **Contraste élevé** (thème AAA prévu) | implique « Réduire la transparence » | désactivé |

Sur processeur, ces réglages n'ont rien à réduire ; ils sont gardés dans
la session (`config`) pour le jour où le rendu accéléré existe. Une
application n'a pas à les lire : la boîte à outils ne produit plus de
transition quand ils sont actifs.

## 6. Lanceur et Alt-Tab (demandes de l'utilisateur du 2026-12-11)

Le **lanceur plein écran** et le **sélecteur Alt-Tab** (É6 §8.2) sont
livrés **sur processeur, sans animation** : ils apparaissent et
disparaissent d'un coup, opaques. Leur version avec carte graphique est
seulement **décrite** :

- *lanceur* : apparition en profondeur (échelle de 0,92 à 1, légère
  inclinaison qui se redresse, fondu, flou du fond par le compositeur),
  disparition inverse ; ≤ 200 à 250 ms ;
- *Alt-Tab* : sélection qui glisse d'une icône à l'autre, aperçus de
  fenêtres réduits par le compositeur (jamais par `desktop`, qui ne lit
  aucune surface d'autrui) ;
- les deux suivent « Réduire les animations » et « Réduire la
  transparence ».

## 7. Questions ouvertes

| N° | Question | Proposition |
|---|---|---|
| V1 | Lever le « définitivement » de la charte (§14) ? | **décidé** (2026-12-11) : une révision 2 de la charte qui permet verre, opacité et micro-effets dans les seuls lieux de §2, **avec carte graphique** |
| V2 | Les effets sont-ils actifs par défaut quand ils viendront ? | oui sur le rendu accéléré, après mesure ; jamais sur processeur |
| V3 | Coins arrondis avec la transparence ? | non : les pans à 45° restent la signature (charte §15.1) |
| V4 | Les applications peuvent-elles demander du verre pour leurs propres barres latérales ? | oui, par `set_material` seulement, matériaux du système, dans leur fenêtre (§4.2) ; sans effet sur processeur |
| V5 | À quel jalon ? | réservations de §3 au jalon 6.2 (protocole 1.0, `silex-comp-core`) ; réalisation avec le rendu sur carte graphique, après l'étape 6 (pilote accéléré sous IOMMU, `virtio-gpu` 3D d'abord) |
| V6 | La liste d'affichage d'une application contient-elle le flou ? | non : seulement une **déclaration** de région de matériau, que `jaspe-ui-window` traduit en `set_material` |

## Sources

- Documents internes : charte de Jaspe (§2, §13.2, §14, §15) ; architecture de Jaspe (§1 invariants, §3.4 composition) ; `docs/design/effets.md` du dépôt Jaspe ; É6 §2, §5.1–5.8, §7.8, §7.10, §8.2, §16.
- Le reste (règle d'opacité d'Android contre le détournement de clic, canal temporel du flou) : **non sourcé**, à vérifier avant d'en faire une décision.
