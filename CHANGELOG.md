# Changelog

## 0.63.0 — 2026-12-29 · « Lister, lire, ranger »

- **Terminal a ses commandes de fichiers** (nacre 0.3.0) : `ls`, `cat`, `cp`, `mv`, `rm`, `mkdir`,
  `rmdir`, `touch`, `head`, `tail`, `wc`, `stat` et `clear`. `help` les liste, `help ls` en décrit
  une. Elles travaillent sur les fichiers que montre l'application Fichiers.
- `cat > note` écrit une note au clavier : Ctrl + D finit, Ctrl + C abandonne.
- **Pas encore** : `-r` (copier ou supprimer un dossier entier) et le remplacement d'un fichier par
  `cp` ou `mv`, qui refusent une destination existante. `cp`, `mv`, `rm`, `rmdir` et `touch`
  refusent aussi un chemin qui passe par `..`. `touch` d'un fichier qui existe échoue.
- **À savoir** : `rm` supprime tout de suite, sans corbeille ni question.
- Aucun droit de plus : ces commandes sont dans le shell même, qui ne lance toujours aucun
  programme. L'image grossit de 160 Kio ; la mémoire demandée ne change pas.

## 0.62.0 — 2026-12-29 · « Répéter sans toucher »

- **L'image d'essai `lecture` joue à blanc la reprise de l'écran d'une carte graphique Intel**
  (Quartz 0.51.1, sujet sensible) : elle remplace l'image `b` de `cargo xtask intel`. Le pilote
  examine la carte, puis suit le chemin de la reprise, dix secondes de mire comprises ; la carte
  n'est que lue, ce qui s'y écrirait va dans de la mémoire ordinaire, et l'écran ne doit pas
  changer. Le journal, gardé sur la partition d'essai, dit la place des images et les durées.
- `cargo xtask intel` refuse deux images qui différeraient par autre chose que cette répétition, et
  toute marque d'essai de Quartz qui n'y est pas prévue ; `lecture` est refusée aussi si elle porte
  la ligne de journal propre au code qui écrit dans la carte. Le texte joint à chaque image dit celles
  qu'elle porte.
- **À savoir** : seule la carte `8086:7d55` est admise à la répétition ; toute autre est refusée,
  `8086:7d51` comprise. Aucune vraie carte n'a encore servi à la valider, et l'écriture dans la
  carte reste fermée.
- **L'image ordinaire et la clé refusent six marques d'essai de plus**, celles de cette répétition
  et de la carte feinte qui sert à l'éprouver. Aucun de leurs droits ne change.

## 0.61.0 — 2026-12-29 · « Des bornes et des liens »

- **Trois opérations coûteuses du gestionnaire de périphériques sont plafonnées** (Quartz 0.50.0,
  sujet sensible) : après les réclamations, prendre est borné à 256 fois, couper la
  maîtrise du bus à 16 et épingler à 64, par fonction PCI et par droit, dans une fenêtre de 10
  secondes ouverte à la première demande comptée. Les demandes refusées, ou qui ne coûtent qu'une
  réponse, n'ont pas encore de borne.
- **À savoir** : sur une carte virtio-gpu, plus de 64 épingles en 10 secondes (une au moins par
  changement de définition) laissent la carte sans image, jusqu'à un changement de définition pour
  lequel une épingle est de nouveau disponible.
- **`outils/cle-recente.sh` ne construit plus depuis un vieux dossier oublié** : à la place du lien
  d'une brique, tout ce qui n'est pas ce lien (dossier, fichier, lien vers ailleurs) est refusé et
  nommé avant que rien ne soit posé ni effacé ; un `silex` qui n'est pas l'arbre de travail de
  l'outil aussi. `outils/cle-arbre-propre.sh` fait de même.
- `cargo xtask test --sauf <scénario>` joue la suite entière moins ce scénario ; les autres
  commandes refusent `--sauf`. La CI joue ainsi `terminal-memoire`, le plus long, dans un travail à
  part.
- **L'image ordinaire et la clé refusent deux marques d'essai de plus**, du pilote d'affichage
  Intel et de l'inventaire. L'affichage Intel reste une construction d'essai, absente de l'image
  livrée, écriture fermée. Aucun droit ne change.

## 0.60.0 — 2026-12-29 · « Seize fois, pas plus »

- **Un pilote ne peut plus occuper le gestionnaire de périphériques en réclamant sa carte sans
  cesse** (Quartz 0.49.1, qui contient la 0.49.0, jamais étiquetée ; sujet sensible) : seize
  réclamations au plus, par fonction PCI et par droit, dans une fenêtre de 10 secondes ouverte à
  la première. Au-delà, il est refusé et garde sa carte. Aucun pilote de Silex n'en approche :
  chaque pilote réclame une même fonction PCI au plus une fois par démarrage, et n'est relancé
  que cinq fois au plus en 30 secondes. Prendre une carte, la faire taire et épingler sa mémoire
  ne sont pas encore bornés.
- **L'image ordinaire et la clé refusent sept marques d'essai de plus**, celles des nouvelles
  constructions d'essai de l'affichage Intel (gestionnaire de périphériques et pilote).
- Le pilote d'affichage Intel reste une construction d'essai, absente de l'image livrée,
  écriture fermée. Rien de nouveau n'en est exécuté dans Silex, ni sur une vraie carte. Aucun
  droit ne change.

## 0.59.0 — 2026-12-29 · « Ce que cargo a vraiment activé »

- **Une image ne peut plus embarquer sans le dire une fonctionnalité d'essai.** Chaque
  construction lit ce que cargo a activé dans nos briques, dépendances comprises, et
  s'arrête si une fonctionnalité n'est ni connue comme livrable, ni demandée pour le
  programme construit. Une fonctionnalité d'essai demandée n'en autorise aucune autre. Cela
  couvre `test-hooks` de Basalte, qui ne laisse aucune marque dans un programme : l'image
  ordinaire et la clé l'auraient accepté. Aucune image livrée ne l'a demandé.
- **Reprendre une clé interrompue la reconstruit d'abord** : `cargo xtask cle --out <dossier>
  reprendre` n'accepte la mise à jour préparée que si elle est identique à ce que cet arbre
  vient de construire, et pose ce qu'il a construit, jamais les fichiers préparés. Préparée par une autre version, ou changée depuis, elle est refusée
  sans rien déplacer. La reprise demande donc le même arbre et les mêmes options.
- **Quartz 0.48.1**, seule brique qui change. **Rien n'est différent pour vous** : ce qu'elle
  ajoute est une construction d'essai, absente de l'image, et personne ne reçoit de droit
  de plus.
- **L'image ordinaire et la clé refusent ses six marques d'essai nouvelles**, dont celle de
  `quartz-pci/essai-leurre`, qui passait inaperçue avec Quartz 0.47.0.
- Le pilote d'affichage Intel reste absent de l'image, verrou d'écriture fermé. Silex ne
  l'exécute que dans ses images d'essai, sous émulation sans cette carte, sans aucune de ces
  fonctionnalités. Ni elles, ni la bascule, ni la reprise de l'écran n'ont jamais été
  exécutées dans Silex, ni sur une vraie carte.

## 0.58.0 — 2026-12-28 · « L'essai reste à l'essai »

- **Quartz 0.47.0**, seule brique qui change. **Rien n'est différent pour vous** : ce qu'elle
  ajoute est une construction d'essai, absente de l'image, et personne ne reçoit de droit
  de plus.
- **L'image ordinaire et la clé refusent les trois programmes de cette construction**
  (gestionnaire de périphériques, pilote d'affichage Intel, inventaire). Elle vérifie, chez
  Quartz et sous émulation, que la mémoire prêtée à un pilote d'affichage lui est bien
  reprise puis effacée, avec un écran feint. Rien n'en est essayé sur une vraie carte, ni
  dans Silex.

## 0.57.0 — 2026-12-28 · « Une marque de plus à refuser »

- **Quartz 0.46.0**, seule brique qui change. **Rien n'est différent pour vous** : l'affichage
  par une carte graphique Intel reste une construction d'essai, écriture fermée, absente de
  l'image et jamais exécutée dans Silex. Personne ne reçoit de droit de plus.
- **L'image ordinaire et la clé refusent aussi le code de simulation** de ce pilote. Jusqu'à
  Quartz 0.45.0 il ne portait pas de marque : la clé l'aurait accepté. L'image de
  la 0.56.0 ne le contient pas (vérifié à la construction).

## 0.56.0 — 2026-12-28 · « Rien à voir, pour l'instant »

- **Quartz 0.45.0**, seule brique qui change. **Rien n'est différent pour vous** : le
  bureau s'affiche comme avant, avec les mêmes droits pour chaque programme.
- **L'affichage par une carte graphique Intel avance, hors de cette image.** Quartz sait
  montrer deux images tour à tour et rendre l'écran si son pilote se tait, dans une
  construction d'essai où toute écriture dans la carte reste fermée. Ce n'est essayé que
  sur une carte simulée : jamais sur une vraie, et la bascule n'a jamais tourné dans
  Silex.
- **L'image ordinaire et la clé refusent ces constructions d'essai.**
- L'examen en lecture seule (`cargo xtask intel`) note désormais qu'il s'abstiendrait sous
  vingt rafraîchissements par seconde, au lieu de dix ; jusqu'à 24, l'écran peut être refusé.

## 0.55.1 — 2026-12-28 · « Un noyau pour l'essai »

- **Images d'essai de la carte graphique Intel** (`cargo xtask intel`) : elles ont
  maintenant le noyau d'essai de Basalte. Il n'écrit rien à l'écran, et redémarre la
  machine aussitôt après une panique, ou quatre minutes après son départ si Silex est
  bloqué. La commande refuse un noyau ordinaire.
- **Une partition vierge n'y est plus préparée** : quatre minutes n'y suffisent pas. La
  préparer d'abord avec l'image ordinaire.
- **Rien ne change dans l'image ordinaire ni sur la clé**, qui refusent ce noyau.

## 0.55.0 — 2026-12-28 · « Écrites sur place »

Sujet sensible (mémoire du moteur de rendu, verrouillage, phrase secrète). **Ne
concerne que qui allume « Dessin par la carte graphique »**, éteint au départ, avec une
carte graphique virtuelle.

- **Les plus grandes fenêtres, quatre au plus, sont écrites dans la mémoire du moteur de
  rendu**, au lieu d'être préparées par le bureau puis copiées.
- **Grandes fenêtres plus fluides en 3840 × 2160.** Mesuré sous émulation (QEMU), en images
  par seconde, 0.54.0 puis 0.55.0, deux passages chacune : un Terminal agrandi qui défile,
  **10 et 11, puis 13** (15 et 16, puis 21, sans la relecture de l'écran par QEMU) ; un
  Terminal ordinaire, **20 et 18, puis 25** ; une longue liste de Fichiers, **27 et 28,
  puis 33 et 34**. Le pire arrêt d'un Terminal ordinaire passe de 93 à 106 ms à environ 52.
- **Pas partout.** Une fenêtre déplacée va comme avant. En 1360 × 768, tout reste à une
  image par cran de molette ; Terminal y montrait certains crans deux fois, il ne le fait
  plus. En 3840 × 2160, le bureau reste plus vif sans la carte.
- **Jamais partagées** : la demande de phrase, la clé de secours, l'écran verrouillé.
  Dès qu'une fenêtre protégée s'ouvre ou que vous verrouillez, le bureau retire tout ce
  qui était prêté ; au verrouillage, avant de montrer l'écran verrouillé. Si le noyau ne
  confirme pas un retrait, l'écran se verrouille quand même et la carte ne dessine plus
  jusqu'au prochain démarrage du bureau (essayé hors de Silex seulement).
- **Si le moteur meurt ou reprend sa mémoire**, le bureau continue sans elle. La reprise
  est essayée juste avant une écriture, avec une mémoire du bureau mise à la place de
  celle du moteur.
- **Aucun droit de plus pour le moteur**, et le manifeste ne change pas : c'est le bureau
  qui reçoit une mémoire, sans pouvoir la transmettre.
- **Aucun programme d'essai dans l'image ordinaire ni sur la clé** : noyau, chargeur,
  image de démarrage et textes joints sont tous contrôlés, et non plus la seule image de
  démarrage de la clé. Aucun n'y a été trouvé.
- Briques : Jaspe 0.89.0, Basalte 0.44.1, Quartz 0.44.1.

## 0.54.0 — 2026-12-27 · « Deux images pour un essai »

Sujet sensible (arrêt, journal du noyau, carte graphique). **Rien ne change pour qui
utilise la clé** : ce qui suit prépare un essai, sur des images qui ne sont jamais
livrées.

- **Préparé : l'examen de la carte graphique Intel intégrée, en lecture seule.** `cargo
  xtask intel --out <dossier>` construit deux images d'essai. L'image A est l'image
  livrée, qui garde son journal et redémarre seule ; l'image B y ajoute `quartz-igdd`,
  qui lit l'état de la carte, l'écrit au journal et s'arrête. Il n'a pas encore été
  lancé sur une vraie carte.
- **Une image d'essai qui rentre seule** : `retourd` garde le journal du noyau dans son
  dossier de la partition d'essai, un fichier par démarrage, les huit derniers, puis
  redémarre la machine au bout de deux minutes, sans écran ni clavier. Une partition
  vierge est lue en entier avant d'être formatée : le redémarrage attend la fin de cette
  préparation, trois heures au plus. Il ne peut rien si le noyau se fige : il reste le
  bouton.
- `cargo xtask journal <volume>` relit ces journaux, sans rien écrire. Avant l'essai, il
  dit si le volume est prêt.
- **`cargo xtask intel` n'efface que ses propres dossiers** : chaque image porte un
  `IMAGE-D-ESSAI.txt`, qui dit aussi de ne pas la publier.
- **Jamais sur la clé** : la construction de l'image livrée et celle de la clé refusent
  une image qui porte un de ces programmes ou le droit d'ouvrir cette carte. A et B sont
  comparées jusqu'à leur liste de services.
- Les images d'essai ne portent ni micrologiciel, ni réseau enregistré, ni droit sur une
  carte Wi-Fi.
- Brique : Quartz 0.43.0.

## 0.53.0 — 2026-12-27 · « Rien ne reste affiché »

Sujet sensible (phrase secrète, clavier, verrouillage). **À prendre sans attendre si
vous avez une version de la 0.45.1 à la 0.52.0.**

- **Corrigé : la phrase secrète de vos fichiers, montrée par « Afficher », restait à
  l'écran**, lisible de qui passait. **Toutes les versions publiées de la 0.45.1 à la
  0.52.0 sont touchées** : la phrase restait montrée quand son champ perdait le
  clavier et, depuis la 0.50.1, Silex + L devant la fenêtre de déverrouillage ne la
  masquait pas. Seule une phrase que vous
  aviez vous-même affichée est concernée ; elle n'était ni écrite ni envoyée. Elle se
  masque maintenant dès que son champ perd le clavier, au verrouillage et à la
  fermeture ; « Afficher » ne montre plus qu'un champ à la fois. La clé de secours se
  tape masquée, comme la phrase.
- **Une touche tenue ne presse aucun bouton et ne répond à aucune question du bureau.**
  Suppr tenue pouvait effacer plusieurs fichiers à la suite, Entrée tenue confirmer un
  remplacement. Il faut relâcher puis presser de nouveau. Une lettre tenue n'entre plus
  dans la recherche du lanceur. Dans un champ de texte, une lettre ou Suppr
  tenue se répète ; Terminal reçoit toute répétition, Entrée comprise.
- **La répétition est la même en PS/2 et en USB** : après une demi-seconde, 25 fois par
  seconde ; la vitesse propre d'un clavier PS/2 n'est plus suivie. Avec deux claviers, la
  dernière touche pressée se répète, d'où qu'elle vienne ; la même touche tenue sur les
  deux n'en fait qu'une, jusqu'au dernier relâchement, et n'arrête plus la répétition
  (essai de l'hôte, sans deux vrais claviers).
- **Toute question qui efface ou qui éteint s'ouvre sur « Annuler »** : supprimer,
  remplacer un fichier, oublier un réseau, fermer sans enregistrer, éteindre. Tab puis
  Entrée, ou un clic, pour confirmer. **Dans Fichiers, un second Suppr ne confirme
  plus.**
- **« Enregistrer sous » demande avant de remplacer** un fichier qui existe.
- **Alt + Tab** : Tab se presse à chaque pas, Alt restant tenu ; le tenir ne fait plus
  défiler les fenêtres. Une fenêtre qui demande un secret n'y montre que son icône.
- **Écrans revus** (Jaspe 0.87.0) : Réglages, Réseau, Fichiers, Matériel et lanceur plus
  lisibles ; l'indicateur de confiance du panneau tient en une ligne, le nom de qui a
  le clavier.
- **Terminal défile mieux** (mesures de la candidate, révision `e487c2a`, sous QEMU ; pas
  refaites depuis) : 62 images par seconde au lieu de 45 en 3840 × 2160 au
  processeur (17 à 18 au lieu de 16 avec la carte, 32 au lieu de 23 sans la relecture
  de l'écran par QEMU).
- **Recul : avec la carte, le lanceur s'ouvre moins vite en 3840 × 2160**, 60 ms au lieu
  de 55 (41 au lieu de 39 sans la relecture), mêmes mesures. Cause non cherchée ; en 1360 × 768, il ne
  recule pas.
- **Dessin par la carte graphique** : Quartz 0.42.0 et Opale 0.14.0 adoptés. Les
  surfaces que le bureau pourra peindre lui-même ne servent pas encore. *Limite* : en
  3840 × 2160 sous QEMU avec relecture, 9 appels au moteur de plus de 20 ms en 2
  passages (295 ms au pire sans réponse, 348 avec) et une image montrée en 699 ms ;
  mêmes mesures, cause toujours non établie (dettes D-APPEL-LENT et D-4K-IMAGE).
- **Pour qui écrit une application** : le protocole d'affichage passe à la version 2,
  sans négociation. À reconstruire avec Jaspe 0.87.0, sinon le bureau la refuse.
- Briques : Jaspe 0.87.0, Quartz 0.42.0, Opale 0.14.0.

## 0.52.0 — 2026-12-27 · « À l'heure »

Sujet sensible : un noyau neuf (ordonnanceur, minuterie) sous tout le système.
Avec la carte graphique, le bureau suit mieux la main. **Sous QEMU seulement**,
comme en 0.51.0 ; sans elle, rien ne change à l'œil.

- **Avec la carte, le bureau est plus fluide.** Images par seconde, 0.51.0 →
  0.52.0, médiane de trois tours sous QEMU : des ordres de grandeur, pas des
  promesses.

  | | Processeur 1360 × 768 | Processeur 3840 × 2160 | Carte 1360 × 768 | Carte 3840 × 2160 |
  |---|---|---|---|---|
  | Déplacer une fenêtre | 123 → 122 | 120 → 119 | 50 → 120 (50 → 120) | 33 → 38 (50 → 62) |
  | Longue liste de Fichiers | 62 → 62 | 62 → 62 | 19 → 62 (19 → 62) | 18 → 22 (29 → 54) |
  | Historique de Terminal | 62 → 62 | 48 → 45 | 44 → 69 (46 → 111) | 13 → 16 (18 → 23) |
  | De la touche à l'image, dans Notes | 0,4 → 0,5 ms | 1,2 → 1,2 ms | 36 → 8 ms (35 → 5,5) | 82 → 20 ms (70 → 7) |

  Carte : avec la relecture de l'écran que QEMU fait à chaque image pour le banc ;
  entre parenthèses, sans elle, ce que coûte le système. La souris d'essai fait
  125 pas par seconde et la molette 62 crans, d'où ces plafonds. En 1360 × 768, la
  carte donne 97 à 100 images pour 100 pas de souris, 39 ou 40 pour 40 crans ; en
  3840 × 2160, 30 à 35 et 15 à 19 (50 à 53, et 33 à 37, sans la relecture).
- **En 3840 × 2160, la carte reste plus lente que le processeur** : si la vitesse
  compte plus que l'ombre, laissez le réglage éteint. Ouvrir le lanceur et passer
  d'une fenêtre à l'autre ne gagnent rien : le processeur les peint.
- **L'ombre revient plus vite** après le lanceur : moins de 0,1 s en 1360 × 768,
  moins de 0,4 s en 3840 × 2160 (4 à 6 s avant).
- **Le noyau rend la main à l'heure demandée**, et non plus à son battement de 10 ms
  (Basalte 0.39.0). Un cœur qui n'a pas ce qu'il faut garde le battement. **Ce mode
  n'a jamais tourné hors de QEMU** : le mode d'emploi de la clé dit quelle ligne lire
  au démarrage.
- **Un appel au moteur de rendu qui reste sans réponse** rend la main en 5 ms le plus
  souvent. **Pire de toute la campagne : 268 ms, et 295 pour un appel qui a eu sa
  réponse** (12 passages avec la carte, 2 000 appels sans réponse) ; 13,1 si l'on
  écarte les 27 appels de plus de 20 ms, tous en 3840 × 2160 avec la relecture.
  3 arrêts observés depuis l'hôte (QEMU calcule, l'invité ne tourne pas) ; les 24
  autres appels lents ressemblent mais n'ont pas été observés ; cause non établie
  (dette D-APPEL-LENT). On estime l'attente du moteur à 27 ms pour un verrouillage,
  **hors de ces appels lents** et sans garantie, l'appel au pilote de la carte non
  compté. D-BATTEMENT est fermée pour le mécanisme seulement ; le partage du cœur
  reste la dette D-BANDE.
- *Limite* : en 3840 × 2160, une image isolée dépasse encore parfois son délai, le
  pilote de la carte mettant jusqu'à 0,3 s à la montrer ; le processeur la dessine
  (dette D-4K-IMAGE).
- Le service réseau demande un tour toutes les 10 ms, ce qu'il obtenait en fait. Sur
  un cœur resté au battement, un tour peut en prendre près de 20.
- `cargo xtask` donne à QEMU l'horloge invariante quand l'hôte l'a, dit après chaque
  scénario comment le noyau a servi les échéances à chaque démarrage, refuse un
  scénario de la carte demandé par son nom quand l'hôte ne peut le jouer, et mesure la fluidité à la demande
  (`fluidite`, `fluidite-opale`, `fluidite-opale-nue` et leurs variantes `-4k`).
- `cargo xtask cle` refuse aussi une image de mesure d'Opale ou du bureau.
- Reportées : D-HOME, D-MAT, J-BOUCLE, J-BOITE, J-TAS, A-NOMS, A-ANNULE et
  D-VERROU-ECRAN.
- Adopte Basalte 0.39.0, Quartz 0.41.1 et Opale 0.13.3.

## 0.51.0 — 2026-12-26 · « L'ombre des fenêtres »

Sujet sensible : des copies de ce que montre le bureau sortent de son processus.
La carte graphique peut dessiner le bureau, par Opale. **Éteint au départ, et
sous QEMU seulement** (carte virtio-gpu avec Venus) : aucune carte réelle n'est
gérée. Partout ailleurs, le processeur dessine, comme avant.

- **Réglages › Apparence › « Dessin par la carte graphique »** : allumé, les
  fenêtres ont une ombre. Le reste de l'image est celui du processeur. Sans carte
  qui sache dessiner, le réglage est grisé et dit pourquoi ; au niveau novice, il
  est caché.
- **Le bureau reste maître de l'écran.** Il ne confie au moteur que des copies,
  dans une mémoire qu'il peut reprendre à tout instant, et n'attend jamais une
  image : si elle tarde, le processeur dessine.
- **Ce qui n'est jamais confié** : l'écran verrouillé, les demandes du système
  (phrase, clé de secours, arrêt) et Réglages tant qu'un champ masqué s'y trouve.
  Dès que l'un d'eux paraît, le moteur doit tout oublier et le processeur reprend
  l'écran. **Tout le reste l'est** : un secret écrit dans Notes ou affiché par
  Terminal sort avec sa fenêtre.
- **Un moteur qui n'a pas prouvé avoir oublié est tué**, et ne ressert plus avant
  le prochain démarrage. Nouveau service `rendu` (`rendud`) : seul à pouvoir lancer
  et tuer `opaled`, il ne voit ni pixel ni phrase. Le bureau n'a aucun accès à la
  carte accélérée, le moteur n'en a aucun à l'écran, aux fichiers ni au réseau.
- **L'écran d'un bureau précédent est effacé** à chaque prise de la carte : du noir
  est toujours montré et le pointeur caché. Tant que le pilote n'a pas dit avoir
  présenté l'écran entier, la carte ne sert pas, ni le moteur.
- La carte virtio-gpu tient maintenant une définition de 3840 × 2160.
- **Il faut plus de mémoire** : 496 Mio pour le bureau (480 avant), 624 avec un
  shell (592 avant), 672 pour que la carte puisse aussi dessiner. En dessous,
  c'est ce dernier service qui manque, et le processeur dessine.
- **Limites.** L'ombre manque chaque fois que de grandes surfaces sont à recopier :
  moins d'une seconde après le lanceur en 1360 × 768, 4 à 6 s en 3840 × 2160, et
  plus si on l'ouvre et le ferme sans cesse. À cette taille, survoler une ligne
  l'enlève aussi un instant, et une image dépasse parfois son délai de 200 ms (dette
  D-4K-IMAGE) : le processeur la dessine, et la carte est réessayée une seconde
  après ou plus. Un moteur malhonnête pourrait imiter la demande de phrase : le
  manuel dit quoi faire (Silex + L d'abord).
- **Verrouiller peut tarder à se voir, réglage allumé.** Dès que le bureau lit
  Silex + L, il demande la fermeture du volume, coupe les shells et vide les
  fenêtres, avant tout appel à la carte. Le volume se ferme ensuite, à part ; s'il
  ne le peut pas, un bandeau le dit et la fermeture est redemandée, mais seulement
  une fois le bureau revenu si la carte le retient. L'écran, lui, peut attendre : une commande que
  le moteur laisse inachevée retient le pilote de la carte **une dizaine de
  secondes, plus sa relance s'il doit s'arrêter, sans borne garantie**. L'image
  d'avant reste affichée, et le bureau ne lit plus le clavier ; un Silex + L tapé à
  ce moment-là n'agit qu'après, et peut être perdu. Aucun moteur ne tourne tant que le
  réglage n'a pas été allumé ; l'éteindre ensuite ferme la séance, mais le moteur
  reste lancé jusqu'au redémarrage. Dette D-VERROU-ECRAN.
- **Aucune borne n'est garantie** sur ce que le moteur fait attendre au bureau. Un
  appel demande 5 ms et rend la main en 5 à 23 ms (mesuré), car le noyau sert les
  échéances à son battement de 10 ms (dette D-BATTEMENT) ; on estime l'attente à
  46 ms pour un verrouillage, 62 pour un tour ordinaire, 85 si un doute y est
  découvert, l'appel au pilote de la carte non compté.
- **Les réglages lus sur le volume sont oubliés dès sa fermeture constatée**, sans
  passer par le bureau, que la carte peut retenir.
- **Pour l'essayer** : `cargo xtask run --carte` ouvre Silex dans une fenêtre QEMU
  avec une carte qui sait dessiner, ou dit ce qui manque à l'hôte.
- Essais : la machine virtuelle a 768 Mio de mémoire par défaut (640 avant).
- Adopte Opale 0.13.2, nouvelle brique, Quartz 0.41.0 et Jaspe 0.85.0.

## 0.50.1 — 2026-12-26 · « Attendre l'invite »

Le système est celui de la 0.50.0, au numéro de version et à une ligne des notes
de la clé près : seul le banc d'essai change.

**La 0.50.0 n'a pas été étiquetée.** Poussée, elle a échoué en intégration
continue, sans accélération matérielle, sur le scénario `terminal-memoire`. Son
contenu est dans cette version ; son entrée reste plus bas.

- Cause : le banc prenait un écran immobile pour une commande finie. Sur une
  machine lente, l'écran s'arrête au milieu d'une longue sortie, et la commande
  suivante était tapée trop tôt. Les captures le montrent : la frappe est au
  milieu du texte, chaque cellule de la dernière salve est là, et le shell répond
  ensuite. Terminal n'a rien perdu.
- `terminal-memoire` attend maintenant que l'invite soit revenue, qu'une fenêtre
  soit agrandie ou refusée, qu'un message soit parti : une condition vue à
  l'écran, cinq minutes au plus, jamais une durée fixe.
- Seconde attente fautive, que la première cachait : Moniteur se redessine chaque
  seconde, et sans accélération l'écran n'est alors jamais au repos à
  3840 × 2160. Ses mesures sont lues au journal, puis il est fermé avant la suite.
- Troisième, dans tous les scénarios : un nom à moitié tapé dans le lanceur
  passait pour une application ouverte. Le banc attend que le lanceur soit parti.

## 0.50.0 — 2026-12-26 · « Remonter le fil »

Sujet sensible : contenu gardé en mémoire et effacé au verrouillage, issue des
changements de phrase et de clé de secours. L'assemblage adopte Jaspe 0.83.0
(`e463e27`) à la place de la 0.75.0 ; aucune autre brique ne change.

- **Terminal défile** : barre de défilement, molette (trois lignes par cran),
  clavier. La vue remontée ne bouge pas quand le programme écrit. **La
  molette sert enfin dans toutes les fenêtres** : un cran ne déplaçait la vue
  que d'un point.
- **Terminal se règle** (Réglages › Terminal) : taille du texte, couleurs,
  curseur, clignotement, longueur de l'historique, retour en bas ; aperçu en
  direct, fenêtres ouvertes changées aussitôt, tout est gardé après l'arrêt.
- **Trois niveaux de maîtrise** (Réglages › Général) : novice au départ,
  intermédiaire, expert. Chaque réglage est expliqué selon le niveau ; une
  page dit combien elle en cache, et un réglage modifié paraît toujours.
- **Aide « ? »** dans la barre de titre des applications, ou Silex + H, écrite
  pour le niveau choisi. Dans Terminal, `help` liste les commandes.
- **Verrouiller les fichiers** demande aussitôt la mort du shell de chaque
  Terminal, une commande en cours comprise, et efface de la mémoire écran,
  historique et texte copié, même quand le service des clés ne répond pas. **Un
  shell neuf** est demandé à l'ouverture du volume pour les fenêtres dont le
  shell vivait encore et pour celles ouvertes pendant le verrouillage ; si
  `terminald` le refuse pour de bon ou se tait, la fenêtre dit pourquoi et
  montre le journal jusqu'à ce qu'on la ferme ; si un shell d'avant n'est pas
  encore mort ou si le volume s'est refermé, elle attend et redemande, sans
  journal.
- **Un shell n'est lancé que sur un volume lu ouvert** : état des clés
  illisible, service occupé ou muet valent fermé. Fermer une fenêtre demande
  tout de suite la mort de son shell (une seconde de grâce avant) ; le noyau
  peut la refuser ou tarder : la fermeture n'est acquise qu'une fois la mort
  vérifiée, sinon elle est redemandée.
- **Silex + L est pris dès que l'écran a la main** (un autre service lent peut
  le retarder, voir plus bas), même pendant que le service des clés calcule ou
  refait une clé de secours : les vues se ferment dans le même tour, la mort
  des shells est demandée, et le volume se ferme quand le service a fini. **Une
  clé de secours neuve est rendue au bureau avant la fermeture qui suit**, si
  souvent qu'on la redemande, et sa fenêtre la montre, même toutes les places
  de fenêtre prises (quatre sont gardées au système). Tant qu'elle attend
  « Terminer », aucune seconde clé, aucun changement de phrase, aucune
  protection ne part (déverrouiller reste permis) : redemander ramène sa
  fenêtre. **Bureau verrouillé, la clé n'est montrée nulle part**, après une
  rotation comme après une première protection : elle quitte l'écran, et la
  phrase la ramène, la même. **Éteindre avant de l'avoir notée prévient**
  (« Éteindre sans la clé de secours ? »), bureau ouvert ou verrouillé. Limite :
  elle n'est qu'en mémoire, et un arrêt brutal du bureau ou de la machine la
  perd (la phrase ouvre toujours). Seule la phrase, ou la clé de secours, rouvre, et pas avant que la
  mort de chaque shell soit vérifiée ; si cela dure, un bandeau le dit, comme
  pour le shell d'une fenêtre fermée. Une phrase encore en route au moment de
  verrouiller est retirée ; déjà prise, elle peut ouvrir le volume un court
  instant, bureau fermé, avant qu'il soit refermé. Seuls `reseau` et `reglages`
  peuvent alors y voir servir une demande déjà en file ; et si le disque refuse
  la fermeture, le volume reste ouvert chez Ardoise, bureau fermé, le
  verrouillage redemandé à chaque relevé (dette A-ANNULE).
- **Volume sans protection** : Silex + L ne ferme rien, laisse vivre les shells
  et ouvre « Rien n'a été verrouillé », avec de quoi protéger ses fichiers.
- **Un shell reçoit les fichiers que le bureau montre**, jamais d'autres : la
  partition est revue ouverte juste avant de le lancer.
- **Le bureau ne se fige plus pendant une demande aux clés, ni en fermant un
  shell** : deux fils du processus, l'un seul à parler au service des clés,
  l'autre à demander la mort des shells ; l'écran ne fait qu'en lire
  l'avancement, même si ces services se taisent. Et le service de fichiers
  passe dans la bande de priorité du bureau, qu'il privait de processeur
  pendant ses calculs (dette J-FIL close). Tant qu'une demande est en cours,
  les fichiers, les réglages et le réseau ne sont attendus que 50 ms par
  échange, souvent sans réponse, et aucun shell n'est lancé. Un service muet
  est dit tel, et n'est plus confondu avec un volume verrouillé.
- Limite : les autres demandes passent encore par le fil de l'écran. Un service
  qui vit mais tarde le fige, Silex + L compris, jusqu'à l'échéance de chaque
  échange, et une opération en fait plusieurs : 5 secondes pour lire un fichier,
  10 pour le changer ou valider (30 avant), 10 pour les réglages et le réseau, 5
  pour ouvrir un Terminal, une ensuite. À lever avec Jaspe (dette J-BOUCLE,
  2026-12-26, 0.51.0 visée).
- **Un changement parti et resté sans réponse n'est plus dit manqué**, ni un
  changement fait dont la validation n'est pas acquise ; un enregistrement
  arrêté avant de toucher au fichier reste un échec, l'ancien texte est là. Un
  service déjà mort est reconnu avant l'envoi : l'échec est alors certain. S'il
  meurt ou se tait après, le changement est dit non confirmé, même si la
  demande ne lui est pas parvenue.
  Notes écrit « Enregistrement non confirmé », garde le texte et marque le
  document « (non confirmé) » ; Fichiers dit que le changement a peut-être eu
  lieu et relit le dossier ; Réglages dit que le réglage a peut-être changé.
  Vérifiez avant de recommencer.
- **Une copie n'est plus défaite quand elle échoue** : elle se prépare dans
  « copie incomplète N », puis prend son nom d'un seul geste, ou le suivant si ce
  nom vient d'être pris. Manquée, elle reste là, et Fichiers dit où ; à vous de
  la supprimer.
- **Correctif, défaut présent en 0.49.1** : enregistrer « a » ou copier vers ce
  nom supprimait un dossier vide nommé « a.~sfs ». Le bureau refuse maintenant
  (« Ce nom est déjà pris ») ; une copie prend un autre nom de travail. Il refuse
  aussi de créer ou de renommer quoi que ce soit sous un nom en « .~sfs »,
  réservé aux écritures en cours. Reste un court instant, entre le contrôle et
  l'écriture, où un tel dossier créé par un autre programme serait encore
  supprimé (dette A-NOMS).
- Renommer un dossier est refusé, sans rien déplacer, si un élément qu'il
  contient devenait hors d'atteinte (chemin de plus de 255 octets), ou si le
  service ne permet pas de le vérifier. Un élément créé pendant le contrôle
  n'est pas vu.
- **Recul : des copies possibles en 0.49.1 ne le sont plus dans les dossiers
  profonds.** Un fichier s'écrit si son chemin fait 125 octets au plus (130 avec
  « .~sfs »), et ce chemin est maintenant celui de « copie incomplète N » : dossier
  + 20 octets (21 à partir de N = 10), et non dossier + nom choisi. Un fichier ne
  se copie donc plus dans un dossier dont le chemin dépasse 105 octets, même sous
  un nom court. Pour un dossier copié, chaque fichier compte en plus son chemin
  dans ce dossier ; et chemin de travail et chemin final font 256 octets au plus
  à eux deux. Fichiers répond alors « Nom refusé », sans parler de longueur ; la
  cause est au journal pour un fichier. Un fichier seul ne laisse rien ; un
  dossier peut laisser une copie incomplète (dette A-NOMS).
- Limites : un dossier de plus de 16 384 entrées ne prend pas un nom plus long ;
  un shell n'avance pas pendant une copie, le bureau passant avant lui.
- **Une copie fige le bureau jusqu'à sa fin.** Silex + L tapé pendant ce temps
  attend, et peut être **perdu** si la souris bouge ensuite : vérifiez que l'écran
  s'est verrouillé (dette J-BOUCLE, 0.51.0 visée).
- **Réglages de la souris** : vitesse, accélération, sens et lignes du
  défilement, main gauche, délai du double-clic ; gardés après l'arrêt comme
  les autres réglages.
- **Échelle** : « Garder cette échelle ? », retour à l'ancienne après dix
  secondes sans réponse, 100 % compris ; une échelle trop grande est refusée, et aucune
  fenêtre ne sort plus de l'écran.
- **Changement de phrase ou de clé de secours** : le dialogue dit lui-même
  l'issue (acquis, ancien secret resté sur le disque, non confirmé, réponse
  perdue), sans mot de réussite quand elle est incertaine (dette J-CLE close).
  L'issue est gardée jusqu'à « Terminer », volume verrouillé compris (dette
  J-CONF close) ; un bandeau dit encore le refus du disque. Le journal
  n'annonce un succès que sur une réponse complète.
- **Une invite du système reste devant** : aucune fenêtre ne la recouvre, et
  le panneau dit qui reçoit le clavier.
- **Corrigé : le bureau s'arrêtait** à 3840 × 2160 quand trop de fenêtres
  étaient agrandies. Une fenêtre qui ne tient plus en mémoire ne s'ouvre pas ou
  garde sa taille, et le panneau dit « Mémoire pleine » (dette J-MEM close).
- **Mémoire** : un Terminal tient au plus 42 Mio, et son image (32 Mio à
  3840 × 2160). Le tas du bureau passe de 128 à 232 Mio, son quota de 152 à 248,
  pour deux Terminal au pire ; mesuré, deux Terminal pleins : 146 Mio tenus.
  **Il faut 480 Mio de mémoire** (384 avant),
  **592 avec un shell** (512 avant).
- **Résolution native** : la correction de la 0.49.1 est confirmée sur une
  machine réelle (25 décembre 2026).
- Moniteur ouvert, le journal dit la mémoire que tient le bureau.
- Limite : le shell lit la largeur de la fenêtre une fois par ligne. Après un
  changement de taille, la ligne en cours peut mal se redessiner ; Entrée
  suffit. Demandé à nacre.
- `terminald` ne tient un shell pour mort qu'avec tout ce qu'il a lancé, et un
  shell qui tarde à mourir ne prend plus tout le processeur au bureau.
- **Banc d'essai** : l'écran d'une machine d'essai passe par un tube, plus par
  un fichier. Dès qu'une clé de secours peut être à l'écran, aucune image n'est
  gardée sans que les seize groupes de la clé y aient été cherchés et soient
  absents. Le journal est relu : quatre groupes qui se suivent, quarante
  chiffres sur une ligne, ou seize chiffres répartis sur des lignes qui ne
  portent que des groupes ; la clé tapée, connue, y est cherchée quelles que
  soient la casse et la ponctuation.
- Scénarios `defilement`, `terminal-reglages`, `terminal-memoire`,
  `cle-montree`, `cle-premiere`, `cle-arret` et `copie-concurrente`, 67 en tout ; `verrouiller` et `reglages` étendus.
- Dette J-BOITE : l'attente de la boîte entre le bureau et le fil des clés n'a
  pas de borne stricte ; un fil arrêté en la tenant ferait attendre l'autre
  sans fin (0.51.0 visée).
- Reportées à la 0.51.0 : D-HOME (compte de fichiers commun au shell, à
  Fichiers et à Notes) et D-MAT (relais du disque trop large pour
  `materiel`), qui attendent Ardoise et Quartz.

## 0.49.1 — 2026-12-25 · « Le mode du menu va jusqu'au bureau »

Sujet sensible : ce que le noyau reçoit de l'écran (Galet). Seul le chargeur
change : l'assemblage adopte Galet 0.11.2 (`d6d8fb8`) à la place de la 0.11.1.

- **Résolution** : sur une machine dont le micrologiciel remettait un petit
  mode d'écran après le menu, le bureau démarre désormais dans le mode choisi
  au menu (le mode natif de la dalle). **À confirmer par un essai sur la
  machine.**
- Après le menu graphique, le chargeur n'appelle plus la console du
  micrologiciel ; il relit le mode avant chaque écriture et le repose s'il a
  changé.
- Une adresse d'écran aberrante est refusée : le noyau reçoit « pas d'écran ».
- Le menu dit « Silex (noyau X) » : le nombre est la version du noyau, pas
  celle de Silex (dette D-VER).

## 0.49.0 — 2026-12-25 · « Un shell »

Sujet sensible : nouveau service et nouveaux droits ; un programme lancé par
l'utilisateur lit et remplace les fichiers partagés, sans confirmation.

- **Terminal lance un shell** : `nacre` 0.2.0, port de brush, compatible
  bash, dans l'image livrée et sur la clé. Commandes intégrées, scripts et
  tubes entre elles ; pas encore de `ls`, `cat` ni `rm`, et aucun programme
  externe.
- **Nouveau service `terminald`** (21 services) : seul à tenir
  `boot-entry:nacre`, il lance un shell par fenêtre, deux au plus, 56 Mio
  chacun, à la priorité des applications. Le shell ne reçoit que son terminal
  et les fichiers partagés, et partage le compte de fichiers de `home` avec
  Fichiers et Notes : il peut le remplir (dette D-HOME, 0.50.0 visée).
- **Binaire pris de sa publication** (`outils/shell.sh`, lancé par
  `outils/freres.sh`) à l'adresse et au SHA-256 de `dependances.toml`, relu
  avant d'entrer dans l'image. À la racine de la clé, la licence MIT de nacre
  et de brush (`LICENCE.nacre.txt`) et celles des bibliothèques qu'il lie
  (`LICENCES-TIERCES.txt`, épinglé de même) : pas de clé sans elles, reprise
  d'une mise à jour interrompue comprise.
- **Échéances** : le bureau attend `terminald` 5 s pour ouvrir une fenêtre,
  1 s ensuite ; muet, il arrête ses fenêtres, qui le disent, pas le bureau.
  Une ouverture non entendue est défaite, une fermeture perdue redemandée,
  un shell muet fermé.
- **« Verrouiller maintenant » ferme les shells ouverts** et vide leurs
  fenêtres, même quand l'issue est inconnue ; un volume trouvé fermé aussi.
  Ce qui est tapé et affiché est effacé de `terminald` dès qu'il en
  sort.
- **Repli dit à l'écran** : sans shell, la fenêtre montre le journal du
  système, puis pourquoi.
- **Changement de clé (Ardoise 0.22.0)** : quand le disque n'a pas confirmé,
  n'a pas effacé l'ancien secret ou a refusé, ou que la réponse s'est
  perdue, un bandeau le dit et le journal aussi ; la clé de secours neuve est montrée chaque fois qu'elle est
  rendue. Essais de l'hôte seulement. Le dialogue garde ses mots de réussite
  au-dessus du bandeau (dette J-CLE, 0.50.0 visée).
- **Moniteur** : la mémoire du noyau est mesurée (Basalte 0.37.0).
- **Adoptés** : Basalte 0.37.0 (`6b48acb`), Jaspe 0.75.0 (`9d46ba3`),
  Ardoise 0.22.0 (`9be8124`), Grès 0.7.0 (`bd5691a`, une seule révision avec
  Ardoise). nacre, bâti contre Basalte 0.35.0, tourne tel quel sur la 0.37.0.
- **Mémoire** : 512 Mio pour un shell, 384 pour le bureau.
- **Scénario `shell`**, 60 en tout, sur l'image livrée : réponse calculée et
  tube lus à l'écran, `^C` sur une ligne et sur une boucle sans fin, fichier
  relu sur le disque, troisième fenêtre en repli, fenêtre fermée en
  pleine sortie sans fin, place rendue ; `verrouiller` ferme un shell. Image de
  démarrage de 10,5 Mo.

## 0.48.3 — 2026-12-24 · « Non mesuré, et dit »

Sujets sensibles : chiffrement au repos (dossiers privés liés à leur
service), données hostiles sur le disque, réseau (ce que la machine révèle,
déclassement Wi-Fi), dettes écrites (aléa de TLS, politique réseau).

**Les 0.48.1 et 0.48.2 n'ont pas été étiquetées.** Elles ont été poussées
par erreur avant l'adoption de Quartz 0.39.2 : le contrôle du journal,
durci en 0.48.1, refuse l'adresse matérielle entière qu'écrit le pilote
filaire de Quartz 0.39.1, et neuf scénarios à carte réseau échouaient, à
raison. Leur contenu est dans cette version ; leurs entrées restent plus
bas.

- **Briques adoptées** : Basalte 0.35.0 (`16a32c2`), Galet 0.11.1
  (`398eb3e`), Jaspe 0.74.0 (`dcc1d4a`), Ardoise 0.21.8 (`0736294`),
  Quartz 0.39.2 (`b3e1d32`), Tourmaline 0.14.0 (`8d418e1`), Onyx 0.18.0 (`d86354a`).
- **Les pilotes se taisent aussi** (Quartz 0.39.2) : `quartz-wifid` et
  `quartz-netd` n'écrivent plus ni nom de réseau ni adresse entière au
  journal. Les neuf scénarios à carte réseau repassent, contrôle du
  journal inchangé. `quartz-wifid` n'a pas été rejoué sur une vraie carte.
- **Moniteur : « non mesuré »** au lieu de zéro pour ce que personne ne
  mesure (mémoire du noyau, réseau, disque, tampons de fichiers, appels par
  processus) : « Noyau 0 o » est corrigé à l'écran. La mémoire libre est
  celle que le noyau compte.
- **Matériel** : un service qui répond sans rien trouver dit « Aucun » ; un
  service muet, « Non disponible ».
- **État des clés relu par le bureau** (Jaspe 0.73.0, quatre fois par
  seconde) : le bandeau « État des clés illisible » part de lui-même, sans
  ouvrir « Réglages › Sécurité », et un verrouillage vide les vues de
  Fichiers et Notes. Le scénario `cles-illisibles` l'exige.
- **Terminal** : la fenêtre s'appelle « Journal du système » (Jaspe).
- **Dossiers privés liés** (Ardoise 0.21.8) : sur un volume chiffré activé
  depuis cette version, deux dossiers privés échangés disque éteint sont
  refusés. **Un volume chiffré avant n'a pas cette protection** : il se lit
  et s'écrit comme avant ; pour l'avoir, le reformater avec une phrase
  **nouvelle**. Le nom d'un client de fichiers dans le manifeste devient
  une identité durable. Ne pas revenir à une image plus ancienne sur un
  volume activé depuis cette version.
- **Scénario `chiffre-non-lie`** : un volume réellement écrit par Ardoise
  0.21.6 s'ouvre, et `ardoised` dit au journal qu'il n'est pas lié ; cette
  ligne et quatre autres alarmes d'`ardoised` font échouer tout autre
  scénario. 59 en tout.
- **Règle de mémoire des listes de révocation** : celle de Tourmaline
  0.9.1, recopiée ici, était fausse. `reseau` prend celle de Tourmaline
  (0.9.2 et suivantes) par ses constantes, jugée à la construction ; la borne de 128 Kio tient.
- **Silence au non-sollicité** (Tourmaline 0.14.0) : ping, port fermé,
  protocole inconnu, réponse jamais demandée sont jetés sans réponse.
  Aucun scénario n'attendait de réponse à un ping ni de RST de Silex :
  aucun n'a changé pour cela.
- **Déclassement Wi-Fi refusé et dit** (Tourmaline 0.10.0) : un réseau
  retenu ne se rejoint plus sous une sécurité plus faible (un jumeau
  ouvert d'un réseau protégé). Demandé par l'utilisateur, le refus est dit
  par un bandeau, même après « Verrouiller maintenant » : `reseau` dit
  lui-même au bureau pourquoi il refuse. La reconnexion automatique, elle,
  ignore le jumeau sans rien dire.
- **Volume encore fermé au démarrage** : les réseaux retenus ne sont pas
  connus, et un jumeau ouvert ne peut pas être reconnu. Le bureau le dit
  par un bandeau dès que le panneau Réseau sert. Un réseau ouvert rejoint
  dans cet état n'est plus retenu. Au déverrouillage, le réseau protégé
  l'emporte : son jumeau est oublié, un bandeau le dit, et la phrase
  retenue n'est plus effacée (elle l'était). Aucune des sources de réseaux
  retenus n'abaisse plus un réseau connu.
- **Volume fermé puis rouvert en moins de deux secondes** : `reseau` ne le
  voyait pas, et retenait un réseau ouvert choisi dans l'intervalle. Il
  relit maintenant le fichier juste avant chaque écriture. Illisible : rien
  n'est écrit, et le réseau ouvert ne vaut que pour la session. Un réseau
  protégé du fichier l'emporte sur un réseau ouvert du même nom ou sur une
  phrase que la mémoire n'a plus. Un fichier dont un bloc est refusé n'est
  plus réécrit, dès le démarrage (il perdait ce bloc).
- **Coupure confirmée, ou dite non confirmée** : une carte qui refusait de
  quitter un réseau y restait, et son port était rouvert. Le port reste
  maintenant fermé (aucune trame, aucune connexion), la coupure est
  redemandée jusqu'à confirmation, et un bandeau dit celle d'un jumeau
  tant qu'elle n'est pas confirmée. Ce que la carte elle-même émet
  pendant ce temps n'est pas de son ressort.
- **Bureau** : l'état de `reseau`, relu chaque seconde, est attendu 5 ms au
  plus, au lieu de 250.
- **Mémoire** : README, état et manuels disaient 256 Mio ; il en faut 384.
- Réglages garde la phrase générale de Jaspe en attendant la sienne. Ce
  qui touche au Wi-Fi ici est essayé sur l'hôte ; ni sous QEMU, ni sur
  une carte réelle.
- **Connexions bornées** : les sondes de `reseau` coupent ce qu'elles
  abandonnent (connexion, question DNS) au lieu de le fermer poliment.
  Ports, identifiants DNS et numéros de séquence sont tirés à neuf du
  processeur, plus d'une graine unique.
- **Annonce non vérifiable** : à la connexion à un réseau protégé, le
  journal dit que la sécurité annoncée n'a pas pu être vérifiée (le pilote
  ne rapporte pas l'élément RSN).
- **Dettes écrites** : `tourmaline-policy` et `tourmaline-sockets` non
  branchées ; compteur de la clé de groupe non transmis au pilote
  (Quartz 0.40.0).
- **Résolution** (Galet 0.11.1) : le mode d'écran posé est jugé, le suivant
  essayé. L'effet sur le portable resté en 800 × 600 n'est pas prouvé.
- **Dette écrite** : l'aléa de TLS vient de `rdrand` seul, toléré pour la
  sonde d'essai, non conforme ; à remplacer avant tout client HTTPS dans
  l'image livrée (D-ALEA).
- README, manuels et page d'état relus : les briques sont dites une fois,
  publiées et épinglées ; seul Grès 0.7.0 est plus récent que l'épinglage.

## 0.48.2 — 2026-12-24 · « Versions publiées à jour »

Version documentaire (aucun changement de code ni d'épinglage).

- **`README.md`, `docs/etat.md`, `docs/README.md` et `docs/manual/*.html`**
  remis à l'heure des versions publiées au 24 décembre 2026, en distinguant
  chaque fois la version publiée d'un projet frère de la révision épinglée
  par l'assemblage dans `dependances.toml` : Silex **0.48.0**, Galet
  **0.11.0**, Basalte **0.34.0** (épinglée 0.33.0), Jaspe **0.73.1**
  (épinglée 0.72.2), Quartz **0.39.1**, Ardoise **0.21.6**, Géode **0.5.1**,
  Obsidienne **0.2.12**, Onyx **0.17.0**, Pyrite **0.20.1**, Grès **0.7.0**
  (épinglée à la révision de 0.5.0) et Tourmaline **0.9.2** (épinglée 0.9.1).
- Version portée à `0.48.2` dans `VERSION`, `Cargo.toml`, `Cargo.lock` et
  les en-têtes du manuel ; `dependances.toml` inchangé.

## 0.48.1 — 2026-12-24 · « Le journal se tait, Matériel parle »

Sujets sensibles : des données privées sortaient au journal ; un nouveau
service tient le relais de lecture du disque et les tables SMBIOS.

Correctifs du premier essai du Wi-Fi sur un portable (24 décembre 2026,
clé 0.48.0 aux briques les plus récentes) : bureau, puis Wi-Fi jusqu'à
l'adresse. Rien de ce qui suit n'a encore été revu sur cette machine.

- **Journal sans réseau nommé** : `reseau` écrivait le nom des réseaux
  balayés et enregistrés, l'adresse entière des bornes et de sa carte, et
  la demande de phrase en sortie `Debug`. Il n'écrit plus que la longueur
  du nom, la première moitié de l'adresse et des phrases courtes
  (`silex_reseau::journal`). Le service n'écrit qu'une
  `Line`, que ce module seul construit. Nouveau scénario `wifi-journal`.
  Sans carte Wi-Fi sous QEMU, balayage et connexion sont jugés sur l'hôte,
  avec le simulateur de Tourmaline.
- **Pas encore fermé : les pilotes de Quartz**. À la révision épinglée
  (0.39.1), `quartz-wifid` écrit encore le nom des réseaux balayés,
  l'adresse entière des bornes et de la carte ; `quartz-netd`, celle de la
  carte filaire. Quartz 0.39.2, à adopter, doit les masquer.
- **Contrôle du journal du banc, durci** (`xtask::discret`) : après chaque
  démarrage de chaque scénario, toute ligne, quel que soit le service, est
  refusée si elle porte un nom de réseau, une phrase, une adresse entière
  (deux-points, tirets, douze chiffres collés, liste d'octets), une valeur
  en `Debug` ou un numéro de série ; un journal absent ou vide est un
  échec. La machine et le disque d'essai ont des numéros de série
  distinctifs. Avec Quartz 0.39.1, les scénarios à carte réseau échouent
  sur l'adresse de `quartz-netd` : c'est voulu.
- « saved networks written », « saved networks kept on the disk » : plus de
  « test partition » pour les réseaux enregistrés.
- **Matériel : disques, périphériques USB et micrologiciel** ne disent plus
  « Non disponible ». Le pilote USB servait déjà ses lignes, personne ne
  les demandait ; le disque et SMBIOS n'étaient donnés à personne pour
  cela. Nouveau service `materiel` (dernier du manifeste, 3 Mio,
  `receive, endpoint:disk, smbios, log`) : il tient ces deux droits à la
  place du bureau et ne rend que modèle et taille du disque, fabricant et
  version du micrologiciel ; aucun numéro de série (une structure SMBIOS
  de type 0 plus courte que la norme est refusée). Le bureau attend chacun
  des trois services de Matériel deux secondes au plus. Son droit sur le relais
  permet de lire tout le disque : il n'en demande que la description, ce
  que seul son code garantit : dette écrite dans la revue de sécurité,
  0.49.0 visée. Scénario `materiel-complet` ; 58 en tout.
- **Moniteur, « Noyau 0 o » : NON corrigé à l'écran**, qui affiche toujours
  ce faux zéro ; il faut une valeur « non mesurée » dans le protocole de
  Jaspe (demandé). Seul le journal change : la mémoire du noyau n'y est
  plus déduite (totales − libres − débitées donnait toujours zéro, une
  mémoire étant débitée avant d'être prise) mais dite non mesurée. Le
  journal dit la mémoire débitée, non plus « prise ».
- **`outils/cle-recente.sh` dit quel Grès entre dans la clé** : Ardoise et
  Quartz épinglent chacun le leur (0.5.0 et 0.4.1 aujourd'hui, 0.7.0
  publiée) ; le script ne peut pas le changer sans modifier des briques
  verrouillées et comparées à git. « Briques retenues » liste désormais
  chaque version, la brique qui la prend et la dernière publiée
  (`outils/gres-utilise.sh`). Il ignore `SILEX_WIFI_RESEAU` : aucun réseau
  enregistré ne passe sur cette clé.
- À propos : « Grès » avec son accent ; un essai fixe Silex en tête et
  chaque nom une fois dans les données de l'assemblage. La ligne « Jaspe »
  en double, affichée avant Silex, est ajoutée par Jaspe (demandé).
- Joué sur la machine de développement (QEMU 11.1.4, KVM, 1360 × 768) :
  fmt, clippy de l'hôte et de la cible nue, essais de l'hôte, contrôle des
  dépendances, clé d'un arbre sans essai, les 58 scénarios. Avec Quartz
  0.39.1, 49 sont verts ; les neuf à carte réseau (dont `wifi-journal`)
  échouent sur la seule adresse de `quartz-netd`, et passent quand cette
  ligne est tolérée. Pas joués : la seconde résolution, l'émulation pure
  (la CI la joue), Miri, une vraie machine.

## 0.48.0 — 2026-12-24 · « La carte Intel initialisée, hors de la clé »

Sujet sensible : les droits d'un pilote qui fait du DMA. L'assemblage
adopte Quartz 0.39.1 et Tourmaline 0.9.1.

- **Quartz 0.39.1** (`25bdd17`, `v0.39.1`) : `quartz-iwld`, après ALIVE, donne à la carte AX211 la partie
  de son PNVM, lit la NVM et l'adresse, puis la rend et s'arrête
  proprement. Prouvé sur une vraie carte par le banc VFIO de Quartz
  (24/12, images de `3ba6882`, mêmes sources du pilote que `25bdd17`) ;
  ni balayage, ni association, ni émission ; rien sur Silex nu.
- La 0.39.0 de Quartz (`3ba6882`) n'a jamais été étiquetée (sa CI a été
  annulée, passe de mutants trop longue) ; la 0.39.1 a les mêmes sources
  de pilote et les mutants de la CI en tranches.
- **Micrologiciel et PNVM d'Intel hors de la clé publiée** : jamais dans
  le dépôt ni joints à une release. Ils n'entrent dans une image que par
  l'option explicite `--micrologiciel-intel` (`cargo xtask build`, `run`,
  `capture`), qui exige `SILEX_IWL_UCODE` et `SILEX_IWL_PNVM` et écrit sur
  la sortie « image avec micrologiciel Intel : ne pas publier sans la
  licence… » ; sans l'option, les variables posées sont ignorées et c'est
  dit. `cargo xtask cle` refuse l'option, vérifie qu'aucune entrée
  `iwl_ucode` ni `iwl_pnvm` n'est dans l'image et l'écrit ; la CI cherche
  cette ligne pour ses deux clés (avec `pipefail`). Chaque fichier est lu
  borné (8 Mio, 1 Mio pour le PNVM, décompressé compris) et vérifié par
  l'analyse du pilote (`quartz-iwlwifi`) : inversés ou quelconques,
  refusés, l'erreur nommant la variable et le fichier. Alors seulement
  l'image porte les entrées `iwl_ucode` et `iwl_pnvm` et le pilote reçoit
  `boot-entry:iwl_ucode` et `boot-entry:iwl_pnvm`.
- **Micrologiciel Realtek : même règle, changement de comportement** :
  il n'entre plus que par `--micrologiciel-realtek` (`SILEX_WIFI_FW`,
  sinon le fichier de `linux-firmware` installé), accepté par `cle` ;
  jusqu'à la 0.47.0, le fichier installé sur la machine de construction
  entrait sans rien demander, donc dans les clés fabriquées sur une
  machine qui l'avait. Sans l'option, la clé n'a plus de micrologiciel
  Realtek (`wifi: no firmware in the boot image`), et les scénarios non
  plus (comme en CI). Avec l'option, **sa licence est exigée** :
  `SILEX_WIFI_LICENCE`, sinon `LICENCE.rtlwifi_firmware.txt` que
  `linux-firmware` installe (`/usr/share/licenses/…`) ; absente ou qui ne
  nomme pas Realtek, la construction est refusée et le dit. Elle est
  copiée à la racine de l'ESP et de la clé, sous les sommes, avec
  `MICROLOGICIELS.txt`, qui dit que l'image porte ce micrologiciel ; une
  clé refaite sans micrologiciel passe ces deux fichiers à
  `silex-precedente/`. Le fichier est vérifié par l'analyse même du
  pilote (`quartz_rtw89::firmware::select` puis `Image::parse`, une
  version de puce au moins), lu borné (8 Mio, décompressé compris) ;
  l'avis ne dit que son nom et sa taille, jamais son chemin. La clé de la
  CI n'a **aucun** micrologiciel : `cle` écrit « clé : aucune entrée
  iwl_ucode, iwl_pnvm ni rtw8851b_fw dans l'image », que la CI cherche
  pour ses deux clés (avec `pipefail`), et la CI vérifie l'absence de
  `MICROLOGICIELS.txt` et de la licence. `outils/cle-recente.sh` accepte
  et transmet `--micrologiciel-realtek` et refuse `--micrologiciel-intel`
  ; sans l'option, ses clés n'ont plus de micrologiciel. `cargo xtask
  essai`, `test` et `revisions` refusent les deux options (sans effet
  là) au lieu de les taire ; `zstd` est arrêté et attendu sur tous les
  chemins, lecture en échec comprise. Le manifeste du dépôt nomme les deux droits ;
  l'assemblage ôte chaque entrée absente (`image::Firmware`), parce
  qu'`init` ne lance pas un service dont une entrée manque. Licence à
  respecter si l'on distribue une telle image : `LICENCE.iwlwifi_firmware`
  de `linux-firmware` (manuel d'administration).
- **Scénarios** (56 en tout) : `wifi-intel-absente` reste vert sur
  l'image livrée (« no firmware in the boot image », arrêt propre) ;
  `wifi-intel-essai`, nouveau : l'image d'essai porte le micrologiciel et
  le PNVM d'essai que fabrique le script de Quartz
  (`scripts/ucode-essai.py`, rien d'Intel) ; le pilote les reçoit, les lit
  (`PNVM file, … in pieces`, `firmware file, …, version 89, …`), puis,
  sans carte, s'arrête de lui-même, une seule fois. Le chemin avec carte
  (leurre ou vraie carte) n'est couvert que par le banc de Quartz.
- **Essais** : droits exacts sur les douze manifestes possibles ; 81
  capacités en 19 processus pour l'image d'essai complète ; variables
  sans option ignorées et dites, entrées et droits absents ; image
  d'essai sourde à l'environnement ; option Intel qui exige et vérifie
  les deux fichiers ; lecture bornée et erreurs nommées ; entrées Intel
  vues dans une image ; `cle` qui refuse l'option.
- **Relecture de bb1da3a** (aucun grave, un moyen, neuf mineurs, tous
  traités) : M1 (la clé publiée sans Intel ne tenait qu'à
  l'environnement), m1 à m3 (borne, erreur nommée, format), m4
  (`wifi-intel-essai` compte les démarrages), m5 (scénarios sourds à
  l'environnement), m6 (essai de la borne mémoire dit comme calcul ;
  facteurs non exposés par Tourmaline, demande écrite), m7 (douze
  manifestes), m8 (Realtek, ci-dessus), m9 (étiquette de Quartz).
- **Tourmaline 0.9.1** (`a4095e1`, `v0.9.1`) : mesures seulement. Sa
  règle de mémoire, 6 fois le total des listes plus 7 fois la plus
  grande, donne 1,6 Mio au pire pour la borne de 128 Kio de `reseau`, plus
  21 Kio de pointe par session TLS : dans la moitié du tas de 4 Mio
  (nouvel essai). Borne inchangée ; le pic mesuré côté assemblage (10,6
  fois) reste sous la règle.
- **README** : la liste des scénarios de `cargo xtask test` était en
  retard de seize noms, elle est refaite depuis la table des scénarios.
- **Limites** : la carte Intel n'est initialisée que par le banc de
  Quartz ; l'assemblage ne prouve que la remise et la lecture des
  fichiers d'essai, sans carte ; quota de `quartz-iwld` pris des mesures
  de Quartz (428 Kio sans carte, 436 Kio avec les deux fichiers, 512 Kio
  suffisants sur la vraie carte), non remesuré ici ; tas de la session TLS
  non mesuré côté assemblage ; rien sur matériel réel.

## 0.47.0 — 2026-12-23 · « Une liste refusée ne laisse rien passer »

Sujet sensible : confiance TLS et révocation. L'assemblage adopte
Tourmaline 0.9.0 et ferme, de son côté, le constat M1 de sa relecture :
une liste de révocation refusée ne rend plus son émetteur « sans liste ».

- **Tourmaline 0.9.0** (`a9df450`, étiquette `v0.9.0`, CI verte) :
  `RevocationPolicy` (`Strict`, `Lenient`) remplace `MissingStatus` ;
  `add` rend `CrlRefusal { index, reason }`, et une seule liste refusée
  fait échouer la configuration (`TlsError::RevocationListRefused`) ;
  `RevocationListNotYetValid` pour une liste émise dans le futur ;
  `Overlapping` pour une liste complète et une liste découpée du même
  émetteur. Onyx inchangée (0.16.1 prise par `git`, remplacée par la
  0.17.0 épinglée).
- **Rien n'est cru avec une liste refusée** (`silex_reseau::trusting`) :
  `Result<Trusted, Distrust>` ; `Distrust::Refused` porte chaque refus,
  rang et raison, et le journal les dit un par un
  (`https probe FAILED: revocation list 0 refused (Malformed)`) ; aucune
  configuration, aucune sonde HTTPS. La branche d'erreur ne dit plus
  « test root refused » que d'une racine illisible (`Distrust::BadRoot`).
  `Trusted.refused` disparaît. Essais rouges d'abord (la bibliothèque ne
  se construisait plus contre la 0.9.0, puis les nouveaux essais).
- **Politique stricte pour l'image d'essai** : un maillon qu'aucune liste
  ne couvre est refusé ; sans liste, rien n'est cru
  (`Distrust::NoList`), au lieu de « nothing judged revoked » (sous QEMU,
  une image d'essai sans liste ne lance même pas `reseau`).
  **L'image livrée n'a aucun client HTTPS** : elle ne juge aucune
  révocation, et la politique laxiste n'est employée nulle part. C'est
  dit tel quel dans les manuels, sans promettre plus.
- **Borne mémoire de `reseau`** : pas plus de 128 Kio de listes ensemble
  (`MAX_LISTS_BYTES`), jugé avant tout `add` (`Distrust::TooLarge`,
  `revocation lists of N bytes, reseau takes 131072 at most`). Mesuré sur
  l'hôte (essai `tests/memoire.rs`, allocateur qui compte) : faire la
  configuration demande un pic d'environ 10,6 fois la taille des listes
  et en garde 4,7 fois. Les 256 Kio proposés ne tiennent pas : avec une
  liste de cette taille (pic de 2,8 Mio), `reseau` meurt sous QEMU dans
  son tas de 4 Mio ; 128 Kio (pic de 1,4 Mio) tiennent. La borne de
  Tourmaline (4 Mio) ne convient pas à `reseau`.
- **Phrases pour l'utilisateur** (`user_text`, manuel) :
  `RevocationListNotYetValid` (« La liste de révocation de l'autorité de
  ce site est datée dans le futur : l'horloge de ce poste est peut-être
  en retard. La connexion est refusée. ») et `RevocationListRefused`
  (« Une liste de révocation installée sur ce poste est illisible : c'est
  une erreur de ce poste, pas du site. Aucune connexion sécurisée n'est
  possible avant qu'elle soit corrigée. »). Aucune application ne montre
  encore un refus HTTPS.
- **Scénarios** (55 en tout) : `revocation-etrangere` (politique stricte,
  le cas réel : liste bien formée d'une autre autorité, prise ; la page et
  le certificat révoqué refusés, `RevocationUnknown`, alerte `unknown_ca`
  vue par le serveur, au lieu d'être acceptés), `revocation-trop-grande`
  (liste d'un peu plus de 128 Kio : refusée avant d'être lue, taille et
  borne dites, aucun serveur appelé), `revocation-tronquee` (liste coupée en son
  milieu : la sonde échoue en le disant, aucun serveur HTTPS appelé,
  l'écho se fait), `revocation-absente` (image d'essai sans liste :
  `init` ne lance pas `reseau`, dont le manifeste demande l'entrée, et
  rien ne mène HTTPS ; le refus sans liste de `trusting` n'est donc joué
  que sur l'hôte),
  `revocation-grande` (liste de près de 128 Kio, environ 4 800 numéros,
  prise et jugée par `reseau` sous QEMU ; rouge à 256 Kio) ; `revocation` reste vert.
  `build::TestCrl` choisit la liste de l'image d'essai, une ESP par
  sorte, la seule ligne d'échec de la sonde tolérée au journal (exacte,
  ou son début pour la taille qui varie) et ce que les serveurs HTTPS de
  l'hôte doivent voir : la page servie, aucune connexion, ou les quatre
  refusés. Essais de l'hôte : liste vide refusée et dite
  (`revocation list 0 refused (Malformed)`), liste d'une autre autorité
  qui laisse le certificat refusé (`RevocationUnknown`).
- **Limites** : aucune liste publique ; les limites que Tourmaline écrit
  (racine sans `cRLSign`, nom d'émetteur codé autrement que dans sa
  liste, listes découpées) ne sont pas essayées par l'assemblage ; la
  grande liste prouve que `reseau` tient, pas combien de son tas elle
  prend ; le tas de la session TLS, en plus du pic de configuration,
  n'est pas mesuré ; rien sur matériel réel.

## 0.46.2 — 2026-12-23 · « Effacer pour de bon, au bureau »

Version d'adoption : Jaspe 0.72.2, rien d'autre ne change d'épinglage.

- **Jaspe 0.72.2** (`3c33039`, étiquette `v0.72.2` ; même
  code que la 0.72.1, non publiée, plus son registre de Miri) : un seul
  effacement non éliminable (`jaspe-wipe`, écritures volatiles), le
  texte d'un champ secret et ses mises en forme effacés au retrait, à la
  frappe et à la destruction, réserve fixe du champ (il refuse au-delà
  plutôt que de se réallouer), tampons de fenêtre mis à zéro avant
  d'être lâchés, texte juste pour `NoEntropy` (« ne peut pas tirer de
  hasard »).
- **La phrase la plus longue reste saisissable** : la réserve du champ
  vaut sa borne (`MAX_PHRASE`, 128 octets) en clair et trois octets par
  puce masquée ; Jaspe l'essaie en tapant deux fois la borne, et l'essai
  de l'assemblage `the_longest_phrase_the_field_takes_is_one_ardoise_takes`
  vérifie, contre la 0.72.2, que cette borne égale celle d'Ardoise et
  qu'une phrase de cette longueur active, se change et rouvre par le
  vrai serveur d'Ardoise.
- **Limites** : ce que Jaspe dit ne pas effacer reste vrai (listes
  transitoires de la mise en forme d'une saisie montrée, cache de
  glyphes et de crénage, aperçus du sélecteur de fenêtres, tampon
  d'écran de la plateforme) ; rien de cet effacement n'est prouvé sous
  QEMU ni sur matériel réel.

## 0.46.1 — 2026-12-23 · « Le pilote qui sait s'arrêter »

Version d'adoption : Quartz 0.38.2, rien d'autre ne change d'épinglage.

- **Quartz 0.38.2** (`fadd0e9`, étiquette `v0.38.2`, CI verte) : sans
  carte AX211, `quartz-iwld` écrit `iwl: no AX211 card, stopping` et sort
  de code 0 (`init: iwl ended`) au lieu d'attendre ; part DMA projetée à
  sa vraie taille (le défaut des « 4 DMA pages » vu par le banc de
  Quartz) ; ligne finale fidèle au départ du micrologiciel. Le
  contournement de l'assemblage disparaît : `wifi-intel-absente` exige
  l'arrêt et la sortie propre, et refuse toute sortie en erreur, toute
  relance, toute ligne de carte ou de micrologiciel (Quartz 0.38.1
  écrivait `serving none` et attendait). Manifeste et `puces.txt`
  alignés.
- **Quota de `quartz-iwld` mesuré sans carte** (limite m5) : bissection
  sur `wifi-intel-absente` au pas de 8 Kio. 384 Kio suffisent ; à 376 et
  368 Kio, le service finit sans rien écrire ; à 352 Kio et moins,
  l'image est refusée (sous le minimum du noyau, binaire compris). Le
  quota reste à 512 Kio, soit un tiers de marge. Avec la carte, la
  mémoire DMA et ses tables sont payées par `devmgr` ; le quota avec
  carte n'est pas mesuré par l'assemblage.
- **Micrologiciel Intel** : le banc VFIO de Quartz l'a chargé jusqu'à
  ALIVE sur une vraie AX211 le 23 décembre. C'est une mesure de Quartz :
  l'assemblage n'a jamais touché la carte, et le micrologiciel n'est
  toujours pas dans l'image publiée.
- **La phrase la plus longue** : essai d'hôte
  `the_longest_phrase_the_field_takes_is_one_ardoise_takes`, la borne du
  champ de Jaspe (`MAX_PHRASE`, 128 octets) égale celle d'Ardoise ; une
  phrase de cette longueur active, se change en une autre aussi longue
  et ouvre après redémarrage, par le vrai serveur d'Ardoise.
- **Limites** : Jaspe reste en 0.72.0 (0.72.1 non publiée, sa CI est
  rouge) ; le reste de la 0.46.0 est inchangé.

## 0.46.0 — 2026-12-23 · « Les clés en main »

Les clés se gèrent au bureau : changer la phrase, nouvelle clé de
secours, verrouiller à la demande ; une phrase fausse retarde la
suivante ; les réglages sont relus dès le déverrouillage. Quartz apporte
le service de la carte Wi-Fi Intel.

**« Verrouiller maintenant » n'est pas un verrouillage d'écran** : le
volume se ferme et la phrase est redemandée, mais ce qui est déjà ouvert
(un texte dans Notes, une liste dans Fichiers) reste affiché ; la
fermeture des fenêtres au verrouillage attend Jaspe.

- L'assemblage adopte **Jaspe 0.72.0** (`4bd4335`, étiquette `v0.72.0` :
  `Keys::start`/`poll`, refus `Busy`, changement de phrase, nouvelle clé
  de secours, verrouillage depuis « Réglages › Sécurité », requête
  `Reload` de `reglagesd`, confirmation de l'arrêt, `FilesError::NoEntropy`)
  et **Quartz 0.38.1** (`cd7220e`, étiquette `v0.38.1` ; 0.38.0 :
  `quartz-iwld` jusqu'à ALIVE, `Line` à 120 octets ; 0.38.1 : redécoupage
  de Miri, sans code) et **Ardoise 0.21.6** (`bfa5ae3`, branche `main`,
  étiquette à venir : l'allocateur d'`ardoised` efface chaque bloc du
  tas avant de le rendre, +7 % mesuré par Ardoise sur `fichiers` sous
  KVM ; au verrouillage le trousseau est détruit, clés effacées par
  Onyx) ; autres frères inchangés.
  Jaspe 0.72.1 n'est pas publiée.
- **Service des clés** (`silex_pilotes::keys`) : `ArdoiseKeys` change la
  phrase (`change_passphrase`, la clé de secours reste), donne une
  nouvelle clé de secours (Ardoise `rotate` sous la même phrase : clé
  maîtresse et clé de secours neuves, fichiers rescellés d'un coup, un
  refus n'écrit rien ; clé brute effacée) et verrouille (`lock`).
  `Told` dit chaque issue au journal, jamais un secret, et ne redit pas
  un état relu identique.
- **Délai croissant entre essais** (`keys::Paced`) : après une phrase ou
  une clé de secours fausse, 1 s, doublé à chaque échec, 30 s au plus ;
  remis à zéro par un essai juste ou un redémarrage. Un essai trop tôt
  est copié (copie effacée après usage), `start` rend `Waiting`, `poll`
  l'envoie à l'échéance : le bureau ne fige pas. Activer et verrouiller
  ne sont jamais retardés ; `Busy` tant qu'une demande attend.
- **Verrouiller à la demande, ce qui suit** (suite de la relecture
  indépendante, M1) : `keys::Locks` note un verrouillage réussi ; le
  bureau demande alors à `reglagesd` de relire, et `reglagesd`, le
  volume fermé, oublie ce qu'il en a lu (`settings::forget_when_closed` :
  valeurs du schéma, abonnements gardés, fichier intact, relu au
  déverrouillage ; journal `reglages: settings forgotten, the volume
  locked: schema values until it opens again`). L'avis à `reglagesd`
  n'est consommé qu'une fois l'oubli fait : occupé ou muet, il est
  retenté dix tours, puis dit (`settings::LockNotice`, relecture du
  correctif, C). `reseau` demande toutes les 2 s l'état du volume au
  service de fichiers, et seule la réponse « verrouillé » ferme : une
  panne passagère ne change rien (`kept::Keeper::follow`, `Volume`, A).
  Fermé, il oublie de sa mémoire les phrases Wi-Fi qu'il tient et
  n'écrit plus le fichier (`forget_secrets`). Rouvert, après la phrase
  du démarrage ou un verrouillage, il relit le fichier avant toute
  écriture, reprend ce qui manque à sa mémoire (`kept::missing` : ce
  qu'il a appris pendant la fermeture reste) et l'écrit de nouveau ;
  un fichier relu dont un bloc est refusé n'est plus jamais écrit (B) ;
  une connexion en cours garde ses clés de session. Scénario
  `verrouiller` : phrase, « Réglages › Sécurité », « Verrouiller
  maintenant », oubli de `reglagesd` dit, phrase redemandée, volume
  rouvert, réglages relus ; il a désormais une carte réseau virtuelle,
  et `reseau` y dit son fichier relu au déverrouillage, l'oubli au
  verrouillage et la relecture à la réouverture (E). Il a trouvé trois
  défauts que l'essai d'hôte ne voyait pas : la sonde empruntait le
  service de fichiers pendant la relecture (`reseau` mourait au
  déverrouillage), l'ouverture de la racine répond aussi volume fermé
  (l'état est donc demandé sur le fichier des réseaux, dont le nom ne
  se cherche pas sans la clé), et la ligne d'oubli dépassait les 128
  octets d'une ligne du journal (raccourcie).
- **Horloge illisible** (relecture, m1) : un refus impose le délai
  maximal, compté par un compteur de secours (100 ms par consultation) :
  jamais nul, jamais infini (essai). Ce délai vaut 300 consultations du
  bureau, dont la cadence n'est pas connue sans horloge : il peut être
  bien plus court que 30 s, et c'est dit en limite (D).
- **Réglages relus** : `reglagesd` gardait la mémoire pour toute la
  session devant un volume fermé (défaut de la 0.45.0, qui aurait rendu
  `Reload` sans effet) ; il garde son fichier (`settings::keeps_file`) et
  dit la relecture (`reglages: settings read again once the volume
  opened, kept on the test partition`).
- **Bandeau « état des clés illisible »** : il s'efface quand une
  relecture réussit (`keys::Heard`, `bureau: keys: state read again, band
  lifted`). Le bandeau et la note de l'explorateur renvoient à
  « Réglages › Sécurité » : la 0.45.0 renvoyait à une entrée
  « Déverrouillage » du lanceur, qui n'a jamais existé (corrigé partout,
  manuels compris).
- **Pont des refus** : `Status::NoEntropy` → `FilesError::NoEntropy`
  (Jaspe 0.72.0), et non plus « lecture seule ».
- **Carte Wi-Fi Intel** : section `[iwl]` du manifeste (dernière, pour ne
  décaler aucun numéro de client d'`ardoised`), `receive`,
  `registry:0x03028000`, `log`, quota 512 Kio non mesuré ; ligne
  `0x03028000 = 8086:7e40` de la table des puces ; binaire `quartz-iwld`
  construit par xtask. Essais des droits : 79 capacités pour 19 services,
  personne ne tient la poignée d'`iwl`.
- **Arrêt confirmé** : Silex + Maj + Q ouvre la confirmation de Jaspe
  0.71.0 ; les scénarios choisissent « Éteindre » (`ask_power_off` :
  confirmation attendue à l'écran, Tab, Entrée). Le dialogue
  « Protéger » de Jaspe 0.72.0 n'a plus qu'un Tab entre la confirmation
  et la case : scénarios adaptés (pas un défaut de Jaspe).
- **Scénarios** : `wifi-intel-absente` (le service dit l'absence du
  micrologiciel et de la carte, ne prend rien), `cles-illisibles` (le
  bureau de l'image d'essai rend les premières lectures de l'état
  illisibles sur une image marquée : bandeau, aucune phrase demandée,
  « Réglages › Sécurité », bandeau effacé) ; `puces` attend deux droits
  par puce ; `chiffre` exige les réglages relus après le déverrouillage ;
  `cles-illisibles` vérifie qu'une phrase tapée ne part vers aucun
  service des clés (relecture, m4) ; `verrouiller`. 50 en tout.
- **Contrôle des secrets** : une forme de secret d'essai de longueur
  nulle est refusée avant la recherche (`windows(0)` paniquerait et la
  trouverait partout).
- **Limites** : « Verrouiller maintenant » n'est pas un verrouillage
  d'écran : ce qui est déjà ouvert (texte de Notes, liste de Fichiers)
  reste affiché, le bureau ne sait pas fermer une fenêtre de Jaspe
  (demandé à Jaspe) ; les réglages oubliés par `reglagesd` sont rendus
  à l'allocateur, non mis à zéro (pas des secrets), et le bureau garde
  sa propre copie de ceux qu'il applique ; l'effacement de la clé
  maîtresse d'`ardoised` au verrouillage est lu dans son code (trousseau
  détruit, clés effacées par Onyx), pas prouvé par un essai, et la pile,
  l'état du générateur d'aléa et la page de messages du noyau ne sont
  pas effacés ; le quota de
  `quartz-iwld` (512 Kio) n'est pas mesuré avec une carte ; le
  micrologiciel Intel n'est pas dans l'image publiée
  (entrée `iwl_ucode` absente) ; sans lui ni carte, `quartz-iwld` le dit
  et attend au lieu de s'arrêter ; l'oubli des phrases Wi-Fi par
  `reseau` n'est prouvé que sur l'hôte (QEMU n'a pas de carte Wi-Fi : le
  scénario `verrouiller` le voit avec zéro phrase), et il vient au plus
  2 s après le verrouillage ; sans horloge, le délai entre essais de
  phrase vaut 300 tours du bureau, d'une durée inconnue, pas 30 s ; la note de l'explorateur reste celle du
  démarrage quand le bandeau s'efface ; un essai de phrase bloque le
  bureau le temps d'Argon2id (environ 0,5 s) ; changer la phrase et
  nouvelle clé de secours sont essayés sur l'hôte seulement (le
  verrouillage a son scénario) ; l'état illisible est simulé par le bureau d'essai,
  Ardoise ne sait pas le produire ; rien sur matériel réel.

## 0.45.1 — 2026-12-23 · « La clé, depuis un arbre neuf »

La 0.45.0 n'a pas été étiquetée : dans un arbre neuf (procédure de
publication, et celle du README pour un utilisateur : `outils/freres.sh`
puis `cargo xtask cle`), la clé ne se fabriquait pas. Le contrôle des
secrets d'essai, durci par la relecture (m5 : ne pas passer à vide),
échouait dès que la phrase d'essai manquait, même là où aucun scénario
n'avait tourné et où rien ne pouvait donc fuir.

- **Trois cas** (`xtask::secrets::search`), décidés sur ce qui existe
  dans `target/silex` (`secrets::traces`), pas sur une supposition :
  (a) aucun secret tiré et aucune trace d'essai — la clé se fabrique et
  la commande dit « aucun secret d'essai dans cet arbre : rien à
  chercher » ; (b) secrets présents — cherchés sous leurs cinq formes
  (phrase et clé de secours en texte et en UTF-16, clé brute), échec si
  un fichier de la clé en porte un ; (c) une trace existe (dossier
  `cles-essai/` non vide, image de disque `disque/*.img`,
  `test-disque/*.img` ou `scenarios/*/*.img`, seuls endroits où les
  secrets entrent, `chiffre.img` étant chiffrée sous la phrase) mais
  la phrase ou la clé de secours manque ou est abîmée — échec, traces
  nommées. L'ESP et la clé ne sont pas des traces : l'image de
  démarrage se construit sans lire le dossier des secrets.
- **Wi-Fi** : `cargo xtask cle` cherche toujours `ssid=` (réseau
  enregistré) et cherche le mot de passe Wi-Fi d'essai seulement s'il
  est donné par `SILEX_SECRET_WIFI` ; une clé publique n'en a pas
  besoin, et la commande dit quand il n'est pas donné.
- **Essais rouges d'abord** : les trois cas et le contrôle Wi-Fi
  (fonctions absentes, compilation rouge), puis la vraie procédure
  rejouée dans un arbre git neuf, rouge sur la 0.45.0 (le message
  ci-dessus), verte sur la 0.45.1.
- **`outils/cle-arbre-propre.sh`** : la clé comme un utilisateur la
  fabrique (arbre git neuf détaché sur `HEAD`, `outils/freres.sh`,
  `cargo xtask cle` sans `SILEX_WIFI_RESEAU`, sommes, `ssid=`, et le
  mot de passe Wi-Fi d'essai s'il est donné). La porte locale le joue.
- **CI** : nouvelle étape « clé d'un arbre sans essai », avant les
  scénarios, après avoir retiré de `target/silex` les secrets et images
  d'essai que le cache a pu rendre ; elle exige la phrase du cas (a).
  La CI ne jouait la clé qu'après les scénarios, où les secrets
  existent : c'est pourquoi elle était verte sur la 0.45.0. Elle ne
  rejoue pas un arbre git vraiment neuf (le cache de compilation est
  gardé) : la porte locale le fait.
- Limites inchangées de la 0.45.0 (voir ci-dessous) ; rien sur matériel
  réel.

## 0.45.0 — 2026-12-23 · « Vos fichiers sous une phrase »

Le chiffrement au repos s'active : au bureau, par une phrase secrète,
avec une clé de secours ; le volume de la partition d'essai est reformaté
par Silex lui-même, jamais par un script de l'hôte.

- L'assemblage adopte **Jaspe 0.70.0** (`e8d2da7`, étiquette `v0.70.0` :
  dialogue de déverrouillage, trait `Keys`, `FilesError::Locked`),
  **Ardoise 0.21.5** (`ed46253`, étiquette `v0.21.5` : les demandes à secret du client —
  déverrouiller, activer, changer la phrase, nouvelle clé — effacent
  d'elles-mêmes ses deux tampons sur tous les chemins, `Client::wipe_buffers`
  publique, un seul effacement non éliminable `ardoise_proto::wipe`, clés
  du serveur dans des tableaux effacés, refus de mémoire pendant Argon2id
  rendu `Limit` sans rien changer ; et depuis la 0.21.4 : une ligne de
  journal par étape de l'activation, sans secret ; `ardoised` d'essai
  `essai-coupure` ; client des clés `+cles` ; admission refaite après chaque
  déverrouillage et qui crée `home` s'il manque ; un volume chiffré dont
  `home` est en clair refusé ; une réadmission en échec fatal reverrouille,
  dit au journal ; un client sans compte vérifié reçoit `Denied`) et **Quartz 0.35.2** (`9e6094f`,
  étiquette `v0.35.2` : réponse à une relecture indépendante, essais
  renforcés, échéances des appels mesurées et dites une fois ; protocole et
  manifestes inchangés pour l'assemblage ; la 0.36.0 de Quartz n'est pas publiée ; Quartz 0.37.1, publiée le même jour, vient avec la 0.46.0).
  **Jaspe reste à 0.70.0** : la 0.71.0 change le dialogue de
  déverrouillage et met une confirmation (« Annuler » par défaut) sur Silex
  + Maj + Q et le bouton d'arrêt, ce qui refait le parcours au clavier de
  presque tous les scénarios ; Jaspe 0.72.0 et Quartz 0.37.0 viennent avec
  la 0.46.0. Grès est pris à la
  révision de `v0.5.0` (`b50220c`) par l'assemblage comme par Ardoise :
  `Cargo.lock` ne résout plus qu'un Grès, la double copie de `gres-gpt` de la
  0.44.0 a disparu ; `gres-dependances` est celui de Grès **0.5.2**
  (`bac927d`), qui signale aussi un amont pris par étiquette et par révision
  (il le signale sur l'arbre de la 0.44.0) et trouve l'arbre cohérent
  (8 dépendances). Autres frères inchangés.
- **Service des clés** (`silex_pilotes::keys`) : `ArdoiseKeys` parle aux
  demandes 16 à 21 d'Ardoise pour le bureau, seul client `+cles` de la
  table (`17:bureau:partage+cles:2G/200000` ; essai : un deuxième client
  des clés est refusé par `parse_table`) ; chaque refus d'Ardoise a son
  sens (phrase ou clé fausse, pas d'aléa, refusé, service muet), sans cas
  par défaut ; la clé de secours brute est effacée dès qu'elle est mise en
  texte ; `Told` dit chaque issue au journal, jamais un secret (six essais
  contre le vrai serveur d'Ardoise). Le tampon des messages de fichiers
  est effacé après chaque réponse et sur erreur, et la réponse copiée droit
  dans le tampon du client, sans copie de travail. **Volume fermé jugé par les
  clés** : un volume chiffré et fermé ouvre encore sa racine, ou répond
  `Denied` s'il a perdu `home` dans une coupure ; le bureau le dit fermé
  d'après l'état des clés, jamais d'après la réponse des fichiers, et
  propose de déverrouiller (essais rouges d'abord : vu sous QEMU, le bureau
  prenait le volume fermé pour un volume ouvert). **Sans aléa** :
  `NoEntropy` est dit « Le volume est en lecture seule : rien ne peut y être
  écrit » au lieu de « Le service de fichiers ne répond pas », qui était
  faux (essai rouge d'abord).
- **Au bureau** : sur la partition d'essai, le dialogue de Jaspe s'ouvre
  au démarrage. Volume en clair : « Protéger vos fichiers » (phrase deux
  fois, case « Je comprends », effacer et protéger), puis la clé de
  secours, à noter, qui ne se remontre jamais ; « Plus tard » (Échap) le
  ferme. Volume fermé : la phrase, ou « Utiliser la clé de secours ».
  Sans partition, ni dialogue ni service des clés (volume en mémoire).
- **Quota du service de fichiers : 24 Mio → 104 Mio** (réserve 261 Mio →
  341 Mio). Argon2id prend 64 Mio et quelques octets à l'activation comme
  au déverrouillage par la phrase, le tas d'`ardoised` est borné à 96 Mio,
  et Ardoise demande au moins 104 Mio : rien de plus, le tas ne peut pas
  grandir au-delà. Constaté rouge à 24 Mio : « keys: key service
  unavailable » au lieu de l'activation.
- **Scénarios**, 47 en tout : `chiffre` (partition vierge, activation,
  les cinq étapes dites dans l'ordre, clé de secours montrée puis cochée,
  « essai.txt » écrit avec un **motif reconnaissable** de 50 lettres ; au
  second démarrage, phrase fausse refusée, phrase juste qui ouvre,
  réadmission dite, « essai.txt » rouvert ; au troisième, fermé de nouveau ;
  sur l'hôte, ni le texte, ni le motif, ni la phrase dans les octets bruts
  de la partition, et la preuve inverse : ouvert par la phrase, « essai.txt »
  porte bien le texte et le motif) ; `chiffre-ancien-clair` (volume d'avant
  laissé en clair par « Plus tard ») ; `chiffre-sans-alea` (sans `rdrand`,
  rien n'est chiffré et le refus est dit) ; `chiffre-secours` (image
  chiffrée d'essai, clé mal formée refusée, clé de secours tapée en AZERTY
  qui ouvre) ; `chiffre-ferme-sans-alea` (image chiffrée sur une machine
  sans `rdrand` : la phrase ouvre, l'enregistrement est refusé en lecture
  seule, rien en clair) ; `chiffre-coupe-sans-alea` (volume chiffré resté
  sans `home` après une coupure, machine sans `rdrand` : le déverrouillage
  est refusé, rien en clair ; **rouge sur Ardoise 0.21.3**, qui y faisait
  `home` en clair où Notes écrivait le texte et le motif, lisibles sans
  clé) ; et **`chiffre-coupure-<étape>`** pour chacune des cinq étapes :
  QEMU tué dès qu'`ardoised` d'essai dit s'être arrêté, puis redémarrage
  sur le même disque, qui trouve l'un des quatre états — `alea` : le volume
  d'avant, intact, « essai.txt » rouvert ; `superblocs` et `blocs` :
  partition vierge, reformatée en clair ; `construit` : le volume neuf, en
  clair, `system/version` présent ; `active` : chiffré et fermé, la phrase
  l'ouvre (rouges sur Ardoise 0.21.2, dont le volume neuf sans `home`
  n'était plus jamais servi). Chaque état est relu aussi sur l'hôte
  (`disque::spare_state`), et `system/version` est exigé sur tout volume.
- **Secrets d'essai** : la phrase d'essai (16 lettres tapées pareil en
  QWERTY et en AZERTY) et la clé de secours de l'image chiffrée sont
  tirées à la construction dans `target/silex/cles-essai/` (lisibles du
  seul propriétaire), jamais commitées ; `cargo xtask cle` refuse un lot
  qui en porte un octet, et la porte les cherche sur la clé avec
  le mot de passe Wi-Fi d'essai et `ssid=`. Les images chiffrées d'essai sont faites sur
  l'hôte, dans des fichiers d'image seulement, par le vrai serveur
  d'Ardoise comme `ardoised` le fait (clients admis, activation demandée
  par le protocole des clés, réadmission) — plus fidèle qu'`ardoise mkfs
  --chiffre`, qui ne fait `home` et les quotas qu'au premier
  déverrouillage — et, pour l'état d'après coupure, par
  `FsWriter::reformat_encrypted_onto` seul.
- **L'`ardoised` coupé n'est jamais livré** : il est construit à part
  (`essai-coupure`, `ARDOISE_COUPE_ACTIVATION`, un dossier et une ESP par
  étape) ; l'ESP de version et la clé sont refusées si leur image porte sa
  marque `ARDOISE-TEST-BUILD: ardoised essai-coupure` ou son message
  d'arrêt (`build::carries_cut`, comme `scripts/sans-coupure.sh`
  d'Ardoise).
- **Corrigé** : sur un arbre neuf (la CI), des essais lancés ensemble
  pouvaient créer chacun une autorité d'essai TLS différente (essai
  `only_the_test_image_carries_the_test_root` rouge une fois) ; elle est
  désormais faite à part puis posée d'un coup, la première gagne (essai
  rouge d'abord, huit fils).
- **QEMU** : une machine sans `rdrand` (`Rig::rdrand`, scénario
  `chiffre-sans-alea`).
- **Relecture indépendante de la 0.45.0, tout corrigé avant publication** :
  - **M1** : la phrase et la clé de secours restaient toute la session dans
    les tampons du client d'Ardoise que le bureau garde ; effacés par le
    client lui-même depuis Ardoise 0.21.5 ; essai `tests/secrets.rs` de
    `silex-pilotes`, qui relit en place les deux tampons après une
    activation, une phrase refusée, la clé de secours et la phrase (rouge
    sur Ardoise 0.21.4).
  - **M2** : un état des clés illisible laissait la racine qui répond pour
    « ouverte ». Désormais `refine` le relit trois fois au démarrage
    (200 ms entre deux) : une erreur passagère ne laisse rien et l'état réel
    est suivi (en clair : ni bandeau ni phrase ; fermé : le dialogue).
    Toujours illisible, c'est un état à part, ni ouvert ni fermé
    (`Probe::KeysUnread`, `VolumeCase::KeysUnread`) : fichiers de la
    partition, bandeau « État des clés illisible au démarrage… », aucune
    phrase demandée ; « Déverrouillage » au lanceur relit l'état et suit
    l'état réel dès qu'il se lit (essais rouges d'abord : passagère puis en
    clair, passagère puis fermé, illisible durable ; pas de scénario : il
    faudrait un `ardoised` qui réponde mal à l'état des clés). Un bandeau
    posé au démarrage reste toute la session (le bureau ne sait pas le
    retirer).
  - **m1** : `FilesWire::call` copie la réponse droit dans le tampon du
    client ; `Buffer::take` réserve sa place d'avance (plus de copies
    partielles laissées au tas à chaque agrandissement).
  - **m2** : un seul effacement, `ardoise_proto::wipe` (écritures volatiles
    et barrière du compilateur), repris par `silex_pilotes::keys::wipe` et
    `silex_reseau::kept::wipe` ; plus de `black_box` dans l'assemblage.
  - **m3** : aucune limite au nombre d'essais de phrase ; le seul frein est
    le coût d'Argon2id (64 Mio) par essai, mesuré environ 0,5 s sous QEMU/KVM (0,4 à 0,6 s de la touche Entrée à la réponse au journal, six mesures au dixième de seconde près, scénario `chiffre`) ; écrit aux
    manuels et à la revue, délai croissant prévu pour la 0.46.0.
  - **m4** : le manuel utilisateur disait réglages et réseau relus après
    la phrase ; ils ne le sont pas, aligné sur le code.
  - **m5** : `cargo xtask cle` cherche aussi la clé de secours brute (32
    octets) et la phrase et la clé en UTF-16, et **échoue** quand les
    secrets d'essai manquent (après un `cargo clean`) au lieu de passer à
    vide (essai rouge d'abord) ; `cle reprendre` fait le même contrôle sur
    le lot préparé avant de rien déplacer (essai rouge d'abord), et les
    essais de `cle` tirent leurs propres secrets (la CI les lance avant
    les scénarios) ; les fichiers des secrets sont créés
    d'emblée en 0600, ou ramenés à 0600 avant d'être réécrits (essai, qui
    ne peut pas voir l'instant d'avant : il n'était pas rouge).
  - **m6** : à l'arrêt, une validation refusée dit sa raison
    (`files::power_off_said` : volume fermé, refus, service parti) au lieu
    de toujours « service gone ».
- **Limites** : L'activation du chiffrement est faite pour être essayée sous QEMU et sur la partition d'essai : ne vous y fiez pas pour des données réelles avant Silex 0.46.0 (pas de nouvelle clé de secours après une coupure, réseau Wi-Fi enregistré non repris, réglages gardés en mémoire seulement). Verrouiller, c'est redémarrer : ni « Verrouiller »,
  ni changement de phrase, ni nouvelle clé de secours au bureau (Jaspe
  0.72.0, Silex 0.46.0) ; sur un volume fermé, `reglagesd` et `reseau` ne
  lisent rien au démarrage et ne relisent pas après l'ouverture ; le
  dialogue se rouvre à chaque démarrage tant que le volume est en clair ;
  sans la clé restent lisibles la racine, tout `system/`, les noms des
  clients sous `prive/`, la table des domaines (usage et limites) et, pour
  chaque objet, sa taille, ses dates de création et de modification et sa
  place dans l'arbre (ni noms scellés ni contenu) ;
  aucune limite au nombre d'essais de phrase, seul le coût d'Argon2id
  (environ 0,5 s sous QEMU/KVM (0,4 à 0,6 s de la touche Entrée à la réponse au journal, six mesures au dixième de seconde près, scénario `chiffre`)) freine ; `rdrand` est la seule source d'aléa ; une mémoire flash peut garder
  d'anciennes copies des blocs en clair ; pas de téléchargement des
  listes de révocation publiques ; rien de tout cela n'est essayé sur
  matériel réel.

## 0.44.1 — 2026-12-23 · « La vitrine à l'heure des publications »

Version documentaire (aucun code ni épinglage changé) : remise à l'heure de la documentation sur les versions publiées des projets frères au 2026-12-23, en distinguant partout la version publiée et la révision épinglée par l'assemblage (`dependances.toml`).

- **`README.md`** : ligne « État », tableau des projets (Pyrite 0.19.1, Géode 0.5.1, Obsidienne 0.2.12, Jaspe 0.71.0 publiée / 0.69.0 épinglée, Ardoise 0.21.2 publiée / 0.21.1 épinglée, Quartz 0.34.0 publiée / révision `9d6a8b3` épinglée sur `main` sans étiquette, Grès 0.5.2 publiée / 0.4.1 épinglée pour `gres-crc32` et `gres-gpt`, Basalte 0.33.0, Galet 0.11.0, Onyx 0.17.0, Tourmaline 0.8.0), table des étapes et note sous la table des révisions mis à jour ; retrait des mentions de versions non publiées.
- **`docs/etat.md`** : table des révisions assemblées remise en accord avec `dependances.toml` (Galet 0.11.0, Ardoise 0.21.1) avec une colonne « Dernière version publiée », liste des projets hors assemblage publiés (Pyrite 0.19.1, Géode 0.5.1, Obsidienne 0.2.12), et nombre de scénarios (trente-six).
- **`docs/README.md`** : table « Quelle étape vit où » actualisée pour Quartz, Pyrite, Jaspe, Tourmaline, Géode, Onyx, Ardoise, Galet et Grès ; ajout de Tourmaline et Grès à la liste des dépôts frères.
- **Manuel HTML (`docs/manual/*.html`)** : en-têtes portés à 0.44.1, tables des projets et des étapes (`index.html`), état réel des services et section « Versions des projets » (`admin.html`, référence à `dependances.toml` à la place de `systeme/epinglage.toml`), limites et état du bureau (`user.html`, `dev.html`) mis à jour.
- **Versions et verrou** : `VERSION`, `Cargo.toml` et `Cargo.lock` portés à `0.44.1` ; épinglage (`dependances.toml`) inchangé.

## 0.44.0 — 2026-12-23 · « Ce qui casse, repris ou dit »

Les constats encore vrais de la relecture de la 0.29.0 (18/12), relus un à
un sur le code de la 0.43.0, et le manifeste des dépendances de Grès.

- L'assemblage adopte **Ardoise 0.21.1** (`117b936`, étiquette `v0.21.1`,
  suites de la relecture de sécurité du chiffrement : activation sûre sous
  coupure, aléa tiré avant l'effacement, secrets effacés ; même Basalte et
  même Quartz épinglés par Ardoise) et **Galet 0.11.0** (`72749ae`,
  étiquette `v0.11.0` : les quatre lots de l'audit de sa 0.8.1 — arène du
  menu, fenêtre de l'écran non cachable, `CR4.PGE` au saut vers le noyau,
  entrées `Boot####` comparées comme EDK2, EDID entrelacé, mode du
  micrologiciel retenu une fois, `kernel.elf` lu une fois ; `BOOTX64.EFI`
  de 301 056 octets). Autres frères inchangés (Basalte 0.33.0, Quartz
  0.35.0, Onyx 0.17.0, Tourmaline 0.8.0, Jaspe 0.69.0). Le manuel de l'administrateur dit ce que l'activation
  tiendra quand elle viendra : pas de réactivation sur place (sauvegarder,
  rendre la partition vierge hors de Silex, activer), relire `KeyState` au
  démarrage après une activation coupée (quatre états possibles), et, si
  la coupure tombe après la validation, changer la phrase ou tourner la
  clé de secours, jamais montrée.
- **Un manifeste des dépendances, celui de Grès 0.5.0** : `dependances.toml`
  remplace `systeme/epinglage.toml` (supprimé) : les sept frères copiés
  dans `freres/` et Grès, chacun à son SHA complet, sa version, sa
  publication et sa licence. `outils/gres-dependances.sh` construit
  l'outil `gres-dependances` de Grès 0.5.0 (`b50220c`, depuis `../gres`
  par `git archive`) et lance `verifier`, dans la porte et la CI. L'outil a
  trouvé ce que personne n'avait noté : `gres-crc32` et `gres-gpt` étaient
  pris par l'étiquette `v0.4.1` seule ; ils le sont désormais par sa
  révision (`a014180`, même code). Tant qu'Ardoise prend encore Grès par
  l'étiquette (`ardoise-disk`), l'outil d'assemblage lie deux copies de
  `gres-gpt` de ce même commit, l'une par l'étiquette, l'autre par la
  révision (outil de l'hôte seulement ; demande à Ardoise et à Quartz de
  suivre leur guide de migration de Grès). `outils/freres.sh`, `cargo xtask`,
  `outils/cle-recente.sh`, « À propos » de Réglages et la table des
  révisions lisent le manifeste. L'outil ne couvre pas tout, et les
  contrôles de l'assemblage restent : le contenu des copies de `freres/`
  (relu contre Git), les copies imbriquées (non relues), le protocole des
  blocs des deux Quartz, et l'état de publication de chaque frère.

- **Réseau repris après la mort du pilote** : `Port::recover` rouvre le
  port quand le pilote de la carte (virtio-net ou Wi-Fi) cesse de répondre
  et qu'`init` l'a relancé sur le même point d'appel : la carte est décrite
  de nouveau et la fenêtre partagée redonnée (même mémoire). Premier essai
  aussitôt, puis à des délais qui doublent depuis 100 ms, jamais plus de
  2 s entre deux ; un pilote qui répond n'avoir pas de carte
  (`STATUS_DEVICE`) arrête les essais pour de bon. `reseau` le dit au
  journal (« card driver lost… », « card driver back after N tries… »,
  « …retries stopped »). Avant, `alive` passait à faux et rien ne rouvrait
  le port. Essais rouges d'abord, sur le vrai serveur du protocole des
  trames et le réseau simulé de Tourmaline : pilote mort puis relancé
  (trames de nouveau dans les deux sens), pilote sans carte (plus aucun
  essai), et gestionnaire qui prend un **deuxième bail** sans être refait.
  **Pas de scénario QEMU** : `quartz-netd` n'a pas de mort sur commande
  (demande à Quartz) ; ni la mort en cours de connexion ni le deuxième écho
  ne sont prouvés sous QEMU.
- **Volume refusé, absent ou verrouillé, dit à part** : le bureau demande
  au service de la partition s'il répond, s'il est verrouillé (statut
  `Locked` d'Ardoise 0.21.0) ou s'il est muet, et lit alors au journal du
  noyau (capacité `log-read`, déjà tenue) la ligne `fs: FAILED …` qui dit
  pourquoi (`silex_pilotes::files::{Probe, VolumeCase}`). L'explorateur et
  Réglages disent « Pas de partition d'essai », « Partition d'essai
  refusée (elle porte un autre système, volume abîmé, disque en lecture
  seule, trop petite, disque sans écriture durable, illisible) »,
  « Partition d'essai verrouillée » ou « Service de la partition d'essai
  muet », chacun suivi de « fichiers en mémoire, rien n'est gardé au
  redémarrage » ; une partition **là mais refusée ou verrouillée** est
  dite aussi par un **bandeau dès la première image**, avant tout
  enregistrement dans Notes (scénario `partition-etrangere` : bandeau
  exigé ; `bureau` : sans disque, aucun bandeau). Notes elle-même ne
  dit rien de plus (application de Jaspe).
- **Clé d'essai jamais à moitié écrite** : `cle::write` prépare le lot
  (ESP, sommes, mode d'emploi) dans `silex-nouvelle/`, le relit, puis
  seulement, sous la marque `silex-maj-interrompue`, passe chaque fichier
  d'avant dans `silex-precedente/` (une génération de secours) et pose le
  nouveau ; une clé marquée refuse une nouvelle écriture tant que
  `cargo xtask cle --out <dossier> reprendre` n'a pas fini le
  remplacement. Essai qui coupe après **chaque** fichier préparé, gardé et
  posé : la clé est toujours soit l'ancienne entière, soit reprise
  entière ; un fichier préparé qui se relit faux arrête tout avant de
  toucher à la clé.
- **Copies des frères relues contre Git** : `pins::differs` et
  `outils/freres.sh` comparent chaque fichier suivi de la copie aux objets
  Git de la révision épinglée, par `git` dans un index à part (rien
  d'écrit dans le dépôt frère) ; la marque `.revision` ne suffit plus, une
  copie modifiée est refusée (xtask) ou refaite (`freres.sh`). Les copies
  imbriquées (le Basalte de Quartz et d'Ardoise, le Quartz d'Ardoise) ne
  sont pas encore relues.
- **Protocole des blocs comparé** : `pins::block_protocol` exige que
  `quartz-wire/src/block.rs` et l'appel commun (`Words`, `Call`) soient les
  mêmes dans le Quartz de l'assemblage (0.35.0) et dans celui qu'Ardoise
  épingle (`89c5507`) ; vérifié à chaque construction et par un essai.
- **Détenteurs des droits matériels** : un essai de l'hôte (donc de la CI)
  dresse, pour la clé, l'image d'essai et l'image sans micrologiciel, la
  liste exacte des services qui tiennent chaque droit : racines des
  périphériques, DMA, interruptions et ACPI au seul gestionnaire,
  ports et lignes PS/2 au pilote PS/2, chaque classe PCI à son pilote,
  écran, `stats` et `log-read` au bureau, alimentation à `arret`.
- **Coût de `reseau` au repos, mesuré** : nouveau scénario `reseau-repos`
  (36e) : bail pris, sondes finies, Moniteur (image d'essai) dit le temps
  processeur de chaque processus à chaque mesure ; `reseau` prend, sur
  quatre passes, de 1,4 à 3,0 ms de processeur en 2 s sous KVM (**0,07 à
  0,15 %** d'un cœur, 3 à 7 µs par réveil) et de 5 à 19 ms en 2 s sans KVM
  (0,25 à 0,96 %), pour 200 réveils par
  seconde (une étape toutes les 5 ms, par construction : non compté).
  Exigé sous 5 %. La mesure ne justifie pas une cadence adaptative : elle
  n'est pas faite ; sur une machine réelle, 200 réveils par seconde
  peuvent empêcher le processeur de dormir profondément (non mesuré).
- **Une seule échéance dans l'attente d'un écran** : `settle_until` compte
  le temps des captures dans l'échéance et n'en commence aucune après
  elle ; `after_keys_until` n'a plus qu'une échéance, captures comprises
  (avant : quarante pauses sans compter les captures, et l'échéance des
  touches vérifiée seulement entre deux écrans posés). Essai avec une
  capture lente.
- **Table des révisions tirée de l'épinglage** : chaque ligne de
  `systeme/epinglage.toml` porte sa version et sa publication, et la date
  de vérification ; `cargo xtask revisions` écrit la table, qu'un essai
  compare à celle du README. Le tableau « Les dix projets » ne porte plus
  de versions périmées (Jaspe 0.65.0, Quartz 0.19.1… depuis la 0.27.x) :
  il renvoie à cette table.
- **Limites** : rien de tout cela n'a tourné sur matériel réel ; essais de
  coupure de courant sur un disque physique impossibles ici (la clé et le
  volume ne sont éprouvés que sur des images de fichiers) ; reprise du
  réseau prouvée sur l'hôte seulement ; le volume n'est toujours pas
  chiffré (déverrouillage avec Jaspe 0.70.0, non publiée) ; listes de
  révocation publiques toujours non téléchargées.
- Porte : lints, essais de l'hôte, trente-six scénarios en 1360 × 768 et
  2560 × 1600 sous KVM et sans KVM, bureau et copie-quota sans
  micrologiciel, clé fabriquée et relue ; README, page d'état, revue de
  sécurité et manuel à jour.

## 0.43.0 — 2026-12-23 · « Ce que le noyau sait, montré »

- L'assemblage adopte **Basalte 0.33.0** (`409cf00`), **Quartz 0.35.0**
  (`9d6a8b3`, sur `main` sans étiquette, vérifié par `git ls-remote`),
  **Ardoise 0.21.0** (`8d62c79`), **Onyx 0.17.0** (`a7dd424`),
  **Tourmaline 0.8.0** (`ae1fe18`) et **Jaspe 0.69.0** (`8619b36`). Galet
  inchangé (0.8.1).
- **Moniteur au lanceur, sur les mesures du noyau** : nouvelle source
  `silex_pilotes::mesures::KernelMetrics`, bâtie sur la capacité `stats`
  (Basalte 0.32.0) : occupation de chaque cœur (pages `STATS_CPU`),
  interruptions et appels comptés, mémoire du noyau, des pilotes et des
  services (`STATS_MEMORY`, pages des processus), chaque processus vivant
  par son nom de section, sa mémoire, son quota et ses poignées
  (`STATS_PROCESSES`, morts tus, noms filtrés, lecture bornée). La première
  lecture ne sert que de base ; une mesure par seconde ensuite ; version
  de page inconnue ou capacité refusée : aucune mesure. Octets du réseau et
  du disque, tampons de fichiers et appels par processus ne sont mesurés
  par personne : à zéro, et le bureau le dit au journal
  (`bureau: monitor: … are not measured, shown as 0`). Le bureau dit ses
  trois premières mesures au journal, chaque mesure sur sa ligne.
- **Terminal branché au journal** : `silex_pilotes::journal::KernelJournal`
  relit le journal du noyau par la capacité `log-read` (Basalte 0.31.0)
  depuis son début, morceaux de 256 octets, octets perdus dits
  (`… N octets perdus …`), refus dit une fois. Chaque fenêtre de Terminal
  est la session du journal de Jaspe 0.69.0, en lecture seule ; l'ancienne
  session d'écho n'est plus atteinte.
- **`stats` et `log-read` au bureau seul** (treize capacités) : l'essai
  `statistics_and_the_journal_are_read_by_the_desktop_alone` les cherche
  dans les quatre manifestes possibles ; l'essai de lecture des sources
  exige que le bureau les lise.
- **Droits par puce (Quartz 0.35.0)** : table
  `systeme/manifestes/puces.txt` (`0x01028000 = 10ec:b851`, ASCII seul),
  posée dans chaque image comme entrée `chip_rights` (`CHIP_RIGHTS_ENTRY`),
  lue par le seul `devmgr` (`boot-entry:chip_rights`) ; le pilote Wi-Fi
  tient `registry:0x01028000`, le droit n° 1 de la classe 02.80.00 : la
  seule puce RTL8851B. Quota du gestionnaire gardé à 1 Mio : Basalte
  0.33.0 lui débite les tables de l'IOMMU (3 à 5 pages par fonction, une
  de plus par tranche de 2 Mio attachée) ; Quartz en mesure 412 Kio au
  moins ; restent 612 Kio, 153 pages, de quoi cinq fonctions et plus de
  250 Mio attachés. Essais de l'image : la table est dans chaque image,
  ASCII, un seul droit.
- **Révocation (Tourmaline 0.8.0)** : `silex_reseau::trusting` prend des
  listes de révocation (DER), écarte et dit une liste illisible
  (`Trusted { config, kept, refused }`), accepte un certificat qu'aucune
  liste ne couvre (`MissingStatus::Accept`). L'autorité d'essai
  (`silex-pki-essai`) signe sa liste (CRL v2, Ed25519,
  `Authority::revocation_list`) et émet à un numéro donné
  (`issue_numbered`, `REVOKED_SERIAL`) ; l'image d'essai seule porte la
  liste (entrée `reseau-revocation-essai`, `TEST_CRL_ENTRY`), que la sonde
  HTTPS passe à Tourmaline (`https: 1 revocation list kept, 0 refused`).
  Quatrième serveur HTTPS de l'hôte (10.0.2.100:446) au certificat
  révoqué : refusé (`refused (Revoked)`), le serveur reçoit
  `certificate_revoked` ; un client aveugle à la révocation fait échouer
  le jugement (essai rouge).
- **Connexions qui finissent** : la redirection d'un port vers une prise
  de l'hôte (`guestfwd=…-tcp:`) ne fermait jamais ses connexions, et la
  pile de Tourmaline n'en tient que quatre : la cinquième n'ouvrait pas.
  Chaque connexion HTTPS passe désormais par le relais
  `cargo xtask relais <port>` que QEMU lance pour elle
  (`guestfwd=…-cmd:`), chaque morceau vidé aussitôt (essai rouge : une
  réponse restée en tampon) ; la sonde HTTPS mène chaque sonde finie
  jusqu'à la fermeture de sa connexion, et attend une place libre jusqu'à
  son échéance au lieu d'échouer aussitôt (essai rouge dans le réseau
  simulé). L'émulateur n'est arrêté qu'une fois que les serveurs de
  l'hôte ont vu ce qu'ils doivent voir (30 s au plus) : sans KVM, en
  2560 × 1600, l'alerte du dernier refus se perdait avec lui.
- **Ardoise 0.21.0** : les services d'Ardoise reçoivent les moteurs
  logiciels de la cryptographie d'Onyx que la configuration d'Ardoise pose
  pour la cible nue (`ARDOISE_RUSTFLAGS`, essai qui relit
  `.cargo/config.toml` d'Ardoise) ; sans eux, `rustc` 1.96.0 plantait sur
  Poly1305. Pont des refus complet, sans cas par défaut : chaque `Status`
  a son `FilesError` (verrouillé, intégrité rompue, entropie absente :
  « indisponible » tant que Jaspe n'a pas de cas « verrouillé »). La table
  des clients ne donne `+cles` (gestion des clés) à personne. L'explorateur de Jaspe 0.69.0 trie lui-même ses listes,
  dont l'ordre n'est plus celui des noms.
- **Échéances (limite L2 levée)** : `arret` appelle le pilote Wi-Fi par
  `call_until` (Basalte 0.30.0), 2 s au plus : un pilote bloqué n'empêche
  plus l'arrêt (`wifi driver did not answer within 2 s, card left as it
  is`) ; le bureau attend `arret` 5 s au plus, puis dit « power off
  without effect » au lieu de se figer (marge vérifiée à la compilation).
- **Scénarios** (35) : `moniteur` (fenêtre ouverte par « mon », qui change ;
  trois mesures dont le compte des appels croît ; dix services attendus
  dans la liste), `terminal-journal` (remplace `terminal` : fenêtre de
  80 × 24 cellules, une touche ne change aucun point, les lignes de la
  relance du pilote PS/2 paraissent dans la fenêtre et nulle part
  ailleurs), `revocation` (liste gardée, valable accepté, révoqué refusé,
  alerte côté serveur), `puces` (table lue, un contrôleur « autre » d'un
  autre fabricant, leurre `rocker` 1b36:0006, confié à personne) ; le
  scénario `reseau` exige aussi le refus du révoqué.
- **Limites** : pas de téléchargement des listes de révocation publiques
  (seule la liste d'essai, dans l'image d'essai) ; **volume non chiffré**
  (Ardoise 0.21.0 sait chiffrer au repos, mais le dialogue de
  déverrouillage arrive avec Jaspe 0.70.0, non publiée ;
  `SILEX_WIFI_RESEAU` inchangé, la phrase d'une clé qui en porte une reste
  en clair) ; réseau, disque et tampons non mesurés dans Moniteur, faute de
  mesure « indisponible » par domaine dans Jaspe 0.69.0 ; le journal que
  montre Terminal porte ce que les services y écrivent (noms des réseaux
  Wi-Fi balayés compris). Rien n'est essayé sur matériel réel.
- Porte verte : essais de l'hôte, 35 scénarios en 1360 × 768 et
  2560 × 1600 sous KVM et sans KVM, scénarios `bureau` et `copie-quota`
  sans micrologiciel ; clé fabriquée et vérifiée. README, page d'état,
  manuel et revue de sécurité à jour.

## 0.42.0 — 2026-12-22 · « Chacun sa classe, rien que son entrée »

- L'assemblage adopte **Quartz 0.34.0** (`a7ff40d`) et **Jaspe 0.68.0**
  (`95dcca9`), tous deux publiés. Basalte reste à **0.29.0** (`a204be8`,
  le Basalte de Quartz 0.34.0 aussi ; la 0.30.0 n'est pas publiée).
  Galet, Ardoise, Tourmaline et Onyx inchangés.
- **Rupture de manifeste de Quartz 0.33.0** : `registry:<valeur>` n'est
  plus un masque par classe de base mais un droit, une classe PCI exacte.
  Valeurs relues dans les manifestes et le code de Quartz 0.34.0, puis
  mises au manifeste : `xhci` 0x0c0330, `nvme` 0x010802, `gpu` 0x038000,
  `net` 0x020000, `wifi` 0x028000. L'inventaire ne tient plus aucune
  capacité matérielle : `caps = [receive, registry:0x1000000, log]`,
  `after = [devmgr]` (il demande au gestionnaire fonctions PCI, tables
  ACPI et processeurs). Le gestionnaire reste seul à tenir `acpi`,
  `device-root`, `dma` et `irq-root`. Essais d'abord rouges (anciens
  masques, inventaire encore armé), puis verts ; l'essai des droits exige
  en plus qu'aucune classe ne soit tenue par deux services (deux
  services à la même valeur seraient le même demandeur). L'autorité
  totale passe de 73 à 72 capacités (71 au manifeste de la clé).
- **Le pilote Wi-Fi ne tient plus `boot-image`** : `caps = [receive,
  registry:0x028000, log, boot-entry:rtw8851b_fw]` (Quartz 0.34.0). Il ne
  voit plus ni la table de l'image ni l'entrée `reseau-wifi` ni la
  phrase d'une clé. Sans micrologiciel dans l'image, l'assemblage retire
  la capacité du manifeste (`image::manifest(essai, micrologiciel)`) :
  Basalte refuse une entrée absente, et le pilote dit « no firmware in
  the boot image ». L'essai
  `nobody_holds_the_whole_boot_image_and_each_entry_has_one_reader`, joué
  sur les quatre manifestes possibles (clé ou essai, avec ou sans
  micrologiciel), exige que **plus aucun service** ne tienne `boot-image`,
  que `reseau` tienne l'entrée du réseau enregistré (et celle de la
  racine d'essai dans l'image d'essai seulement) et que le pilote Wi-Fi
  tienne la sienne si et seulement si l'image porte le micrologiciel.
  Limite L1 de la revue de sécurité levée.
- **Jaspe 0.68.0, copier-coller** : `FilesError` gagne `QuotaExceeded` et
  `ReadOnly`. Le pont `ardoise-proto::Status` → `FilesError`
  (`systeme/pilotes/src/files.rs`) les fait correspondre : le quota
  épuisé ne se confond plus avec le volume plein (`Full`), ni la lecture
  seule avec l'accès refusé (`Denied`). Essais rouges d'abord (les deux
  refus arrivaient sous une autre variante), un essai avec le vrai
  serveur d'Ardoise et un quota réel (douze objets) qui rend
  `QuotaExceeded` puis lit encore.
- **Scénario `copie-quota`** (trente-deuxième) : l'image d'essai épuise
  la part de place du client quand on y crée le dossier `essai-quota`
  (`FillOnDemand`, `QUOTA_TRIGGER` : créer et écrire refusés par
  `QuotaExceeded`, lire, renommer et supprimer passent). Fichiers
  ouvert, dossier créé, Documents copié puis collé : l'écran change, la
  phrase « Votre part de place est épuisée : supprimez des fichiers, puis
  recommencez. » est lue sur la capture (non automatiquement : il n'y a pas de
  lecture de texte à l'écran, la preuve automatique est le changement de
  l'écran), la liste relue est identique au point près (rien ne reste de
  la copie), l'explorateur répond encore, aucun échec ni panique au
  journal.
- `SILEX_WIFI_FW=` (vide) construit exprès une image sans micrologiciel
  (essai `the_firmware_is_the_one_asked_for_or_installed_and_empty_means_none`) :
  c'est ainsi que la porte joue aussi le manifeste sans l'entrée, comme la CI,
  qui n'a pas `linux-firmware`.
- **Journal** : `devmgr: … given to class 02.00.00` remplace `given to
  mask 00000004`. Les scénarios `usb` (0c.03.30), `disque` (01.08.02),
  `reseau` (02.00.00) et `carte` (03.80.00) exigent la ligne de leur
  classe ; `bureau` exige que le pilote Wi-Fi dise « firmware file, N
  bytes » avec la longueur exacte du fichier de l'hôte (ou « no firmware
  in the boot image » sans lui) et que l'inventaire n'écrive pas
  « no registry capability ».
- Documentation : README, état, manuel (utilisateur, administrateur,
  développeur), notice de la clé et rapport de revue (L1, L3 et L4
  levées) à jour.
- **Non prouvé** : rien sur matériel réel. Aucune carte Wi-Fi n'a été
  utilisée ni prêtée (ni `silex-wifi-pret` ni VFIO) : la lecture du vrai
  micrologiciel par la fenêtre de `boot-entry:` n'est vue que jusqu'à sa
  longueur au journal, sans carte.

## 0.41.0 — 2026-12-22 · « Un terminal, chacun sa part »

- L'assemblage adopte **Jaspe 0.67.0** (`174fa75`, application Terminal),
  **Ardoise 0.18.0** (`05caa75`, un quota par client) et **Basalte
  0.29.0** (`a204be8`, `boot-entry:`, et refus de toute mémoire à la fois
  écrivable et exécutable, défaut critique de la 0.28.0 corrigé), tous
  publiés. Galet, Quartz, Tourmaline et Onyx inchangés.
- **Terminal, provisoire** : six applications au lanceur. Le bureau
  donne `Services { terminal: None, journal: None }` : Basalte n'a ni
  pseudo-terminal ni interpréteur, et aucun appel pour relire le
  journal ; chaque fenêtre est donc la session d'écho de Jaspe, qui
  répète la ligne tapée et ne lance rien. Le manuel, le README et l'état
  le disent.
- **Scénario `terminal`** (trente et unième) : Terminal ouvert du
  lanceur (« nal », Entrée : « ter » ouvrait « Matériel », la recherche
  ignorant les accents), `s`, `i`, `s`, `i` tapés, une lettre effacée,
  Entrée. Vérifié au point près, en 1360 × 768 (cellule de 8 × 20) et en
  2560 × 1600 (16 × 40) : chaque frappe ne change qu'une lettre et le
  curseur ; la même lettre retapée deux cellules plus loin redonne
  exactement les mêmes points décalés (`Picture::moved_differs`,
  nouvelle, avec son essai) ; l'effacement rend exactement la fenêtre
  d'avant ; l'invite de la ligne suivante est, au point près, celle du
  dessus une ligne plus bas. Vu rouge sur une mauvaise paire d'images
  (160 points différents).
- **Quotas** (Ardoise 0.18.0) : `image::FILES_CLIENTS` porte un quota par
  client, et la table devient
  `17:bureau:partage:2G/200000;15:reseau:prive:256K/32:.reseau;16:reglages:prive:256K/32:.reglages`
  (essai rouge d'abord sur l'ancienne table). La place des dossiers
  privés de `reseau` et `reglagesd` (deux fois 256 Kio chacun) est
  gardée : le bureau qui remplit la partition ne les empêche plus
  d'enregistrer (limite L6 de la revue levée). Le scénario `prive` exige
  les comptes au journal (`fs: quota of home: … of 2097152 KiB, … of
  200000 files`, puis `reseau` et `reglages` avec `room kept`) ; son
  volume de la 0.35.0 est repris dans les comptes au premier démarrage.
  Une partition d'essai écrite par la 0.41.0 n'est plus qu'en lecture
  pour une Silex plus ancienne.
- **`reseau` ne lit plus que son entrée de l'image** (Basalte 0.29.0) :
  `boot-entry:reseau-wifi` remplace `boot-image` ; `reseau` projette
  l'entrée par `StartBlock::entry` (longueur exacte) et ne voit ni la
  table de l'image, ni le micrologiciel, ni les autres entrées. L'entrée
  est toujours posée par `cargo xtask` (le réseau de
  `SILEX_WIFI_RESEAU`, sinon `silex_reseau::NO_SAVED_NETWORK`, une ligne
  vide que `saved_entry` lit comme « aucun réseau ») : Basalte refuse
  une entrée absente ou vide. L'image d'essai, seule à porter la racine
  d'essai, donne aussi `boot-entry:reseau-racine-essai` à la sonde HTTPS
  (`image::manifest(true)`). `basalte-bootimg` n'est plus une
  dépendance de `reseau`. Essais : `the_network_manager_reads_only_its_entry_of_the_boot_image`
  (seul le pilote Wi-Fi tient `boot-image`), `the_saved_network_entry_is_always_there`,
  `an_entry_without_a_network_says_none` ; le relevé des capacités lues
  par le code compte `block.entry(CONSTANTE)`. **Reste ouvert** : le
  pilote Wi-Fi garde `boot-image` jusqu'à Quartz 0.33.0 (noté dans le
  rapport de la revue, L1).
- **W^X** : aucun appel de l'assemblage ni des frères ne demande une
  mémoire exécutable, et aucun des 40 programmes de la cible nue n'a de
  segment chargé à la fois écrivable et exécutable ; rien ne dépendait
  de l'ancien comportement.
- Rapport de la revue (`docs/audit/2026-12-19-assemblage.md`, section
  Suivi), README, `docs/etat.md` et manuel HTML (utilisateur : Terminal,
  ses raccourcis et sa limite, quotas ; administration : capacités de
  `reseau`, table des clients et comptes ; développement : `TermSession`
  à venir, `boot-entry:`, scénario `terminal`) à jour.

## 0.40.0 — 2026-12-19 · « Une revue de sécurité de l'assemblage »

- L'assemblage adopte Tourmaline 0.7.0 (`8216d9a`, publié) : alerte TLS
  fatale envoyée au refus d'un certificat, texte clair en attente borné à
  64 Kio (un serveur qui inonde ne remplit plus la mémoire), compteur de
  rejeu WPA2 retenu seulement après un MIC vérifié, copies de clés WPA2
  effacées. Basalte, Galet, Jaspe, Quartz, Ardoise et Onyx inchangés.
- **Le scénario `reseau` exige les alertes** : les serveurs HTTPS d'essai
  gardent l'alerte reçue, et le contrôle demande `certificate_expired` au
  serveur au certificat expiré, `unknown_ca` à celui d'une autre autorité
  (`xtask/src/https.rs`, `REFUSALS`). Essai
  `a_refusal_without_an_alert_fails_the_check` : un client qui ferme sans
  alerte passait le contrôle de la 0.39.0, il échoue désormais.
- **Revue de sécurité de l'assemblage** :
  [`docs/audit/2026-12-19-assemblage.md`](docs/audit/2026-12-19-assemblage.md).
  Pour chaque service : capacités, quota, et ce qu'il fait d'une entrée
  hostile venue d'un autre service (tailles, chemins et noms dans
  `prive/`, messages de réglages, réseau Wi-Fi enregistré).
- **Corrigé (A1)** : `reseau` lisait en partie un fichier
  `prive/reseau/.reseau` plus grand que 64 Kio (`FileBackend` en rend
  `MAX_FILE + 1` octets) ; le dernier bloc coupé pouvait faire adopter un
  réseau à la phrase tronquée, encore valable dès huit caractères. Le
  fichier est désormais refusé en entier (`SavedError::TooLarge`, dit au
  journal), aucun réseau n'en est lu et il n'est jamais réécrit. Essai
  `a_file_beyond_the_bound_is_refused_whole_and_kept` (2 897 réseaux lus
  et la victime adoptée sur la 0.39.0).
- **Corrigé (A2)** : rien ne bornait ce que `reseau` écrivait ; au-delà de
  64 Kio il n'écrit plus rien et le fichier d'avant reste
  (`Saved::TooLarge`, `reseau: FAILED: saved networks not written, beyond
  the file bound`). Essai `networks_beyond_the_bound_are_not_written`
  (2 000 profils écrits sur la 0.39.0).
- **Limites connues** (L1 à L9 du rapport, renvoyées aux frères) : la
  capacité `boot-image` ouvre toute l'image au pilote Wi-Fi, phrase d'une
  clé comprise (une capacité par entrée, Basalte) ; `call` n'a pas
  d'échéance, un pilote Wi-Fi bloqué empêche l'arrêt et fige le bureau
  (Basalte) ; `net` et `wifi` tiennent la même classe PCI (Quartz) ;
  `inventory` lit lui-même la racine des périphériques (Quartz) ; volume
  sans quota par client (Ardoise) ; fenêtres de 1 Gio du bureau pour la
  carte, tenues aujourd'hui par le quota du pilote ; secrets au repos en
  clair ; une seule identité dans le bureau ; pas d'IOMMU sur certaines
  machines.
- README, `docs/etat.md`, CHANGELOG et manuel (administrateur,
  développeur) à jour.

## 0.39.0 — 2026-12-19 · « Sans aiguillage »

- L'assemblage adopte Basalte 0.27.0 (`6a7ecff`, publié) : un service
  reçoit jusqu'à 32 capacités (bloc de départ en version 3 au-delà de
  huit, inchangé à l'octet en deçà : Quartz et Ardoise, épinglés sur un
  Basalte plus ancien, n'ont rien à changer). Galet, Jaspe, Quartz,
  Ardoise, Tourmaline et Onyx inchangés.
- **L'aiguillage est supprimé** : le processus `aiguillage`
  (`systeme/aiguillage/`), sa section du manifeste, son quota et
  `silex_pilotes::aiguillage::route` disparaissent avec l'étiquette
  `UNREACHABLE`. Le bureau tient lui-même ses onze capacités (écran,
  journal, pilotes PS/2 et USB, les deux services de fichiers, pilote de
  la carte, inventaire, `reglagesd`, `reseau`, `arret`) et appelle chacun
  directement ; il est lancé après eux (`after`), donc le dernier.
  `silex_pilotes::octets` garde les étiquettes, `Wire` et `Bytes` ;
  `silex_messages::SwitchWire` devient `BytesWire`, qui efface le tampon
  de messages après chaque échange, même sans réponse.
- **Chaque poignée lue par sa capacité, jamais par son rang** : le bureau,
  `reseau`, `reglagesd`, `arret` et `racine` lisent `Cap::Endpoint(service("…"))`,
  `Cap::Log`, etc. dans leur bloc de départ. Nouveau module
  `silex_pilotes::manifeste` : `service(nom)` calcule à la compilation,
  depuis `systeme/manifestes/bureau.silex`, l'indice que Basalte donne au
  service — l'ordre de lancement (tri topologique de `after`, le plus
  petit indice écrit d'abord), pas l'ordre écrit ; un nom absent arrête la
  compilation. Le bureau rassemble les siennes dans `Handles`.
- **Autorité réduite et vérifiée** : 72 capacités en 18 processus, contre
  75 en 19 ; réserve du système de 264M à 261M (le quota de l'aiguillage).
  Nouveaux essais du manifeste : `each_service_holds_only_what_it_uses`
  (pour un processus de Silex, les capacités du manifeste sont exactement
  celles que ses sources lisent, `Cap::…` et `service("…")`, commentaires
  exclus ; pour un service de Quartz ou d'Ardoise, une liste exacte ; un
  service sans relevé fait échouer ; total compté) et
  `processes_find_each_service_where_basalte_puts_it` (l'indice calculé
  contre `text::parse`, service par service). L'inventaire, `reglagesd`,
  `reseau` et `arret` ne sont appelés que par le bureau ; le bureau ne
  reçoit aucun appel. La table des clients d'Ardoise suit le nouveau rang
  du bureau : `17:bureau:partage;15:reseau:prive:.reseau;16:reglages:prive:.reglages`.
- **Latence mesurée** : l'image d'essai écrit
  `bureau: settings round trip: 256 calls, mean … ns, shortest … ns`
  (256 demandes d'état à `reglagesd`, au démarrage). Scénario `prive` en
  1360 × 768, sans KVM, trois passes chacune, même mesure ajoutée à la
  0.38.0 pour l'avant :

  | Chemin | Moyenne (ns) | Plus court (ns) |
  |---|---|---|
  | 0.38.0, bureau → `aiguillage` → `reglagesd` | 77 115 / 76 120 / 77 891 | 68 532 / 70 305 / 73 280 |
  | 0.39.0, bureau → `reglagesd` | 42 012 / 41 640 / 41 355 | 38 289 / 38 709 / 38 186 |

  Environ 46 % de moins par aller-retour : un appel et une commutation de
  processus en moins. Sans KVM, ces durées sont celles de l'émulation, pas
  d'une machine réelle ; seul le rapport compte.
- CI, `Cargo.toml` (membre retiré), README, `docs/etat.md` et manuel
  (administrateur, développeur) à jour.

## 0.38.0 — 2026-12-19 · « Le HTTPS dans l'assemblage »

- L'assemblage adopte Tourmaline 0.6.0 (`706ddb1`, client TLS 1.3
  `tourmaline-tls`), Onyx 0.16.1 (`d9b3149`, publié) et Basalte 0.26.0
  (`465fcb0`, publié ; heure murale depuis la 0.20.0). Onyx devient un
  projet frère épinglé (`systeme/epinglage.toml`, `outils/freres.sh`,
  `outils/cle-recente.sh`, CI) : le `[patch]` de `Cargo.toml` remplace
  l'Onyx que Tourmaline prend par `git` (0.16.0) par sa copie épinglée,
  une seule révision d'Onyx dans l'assemblage. Jaspe, Quartz, Ardoise et
  Galet inchangés.
- **TLS 1.3 dans `reseau`** : module `silex_reseau::https` — `trusting`
  (une configuration qui ne croit que la racine donnée, à l'heure donnée,
  cryptographie d'Onyx) et la sonde `Https` (session de `tourmaline-tls`
  sur le TCP de la pile, demande `GET /` une fois le certificat accepté,
  réponse lue jusqu'au `close_notify`, refus dit avec sa raison). Les
  moteurs logiciels d'Onyx de la cible nue de Tourmaline (Poly1305,
  ChaCha20, POLYVAL, SHA-2, Curve25519) s'ajoutent à ceux de WPA2 dans
  `RESEAU_RUSTFLAGS` et la CI.
- **Hasard** : pas de service d'entropie. Le seul générateur de la machine
  est celui du processeur (`rdrand`), que tout processus lit sans
  capacité ; un service n'y ajouterait aucune source, seulement un appel.
  La sonde le lit directement (`SharedEntropy` sur `hardware_random`), sans
  repli : sans `rdrand`, elle ne se fait pas et le dit.
- **Heure** : pas de service de l'heure non plus, aucune capacité `clock`
  donnée. L'heure UTC que le chargeur lit dans l'horloge de la machine est
  publiée par Basalte (`clock_utc`) ; les certificats se jugent contre elle
  (`SecondsClock`), et sans elle tout certificat est refusé. Les machines
  des scénarios ont `-rtc base=utc`.
- **Racine d'essai dans l'image d'essai seulement** : l'autorité d'essai
  (crate d'hôte `silex-pki-essai` : clés Ed25519, certificats X.509 v3
  valables, expirés ou d'une autre autorité, serveur HTTPS sans
  entrée-sortie) est tirée à la première construction d'une image d'essai
  dans `target/silex/tls/`, jamais commitée ; seule sa racine entre dans
  l'image d'essai (entrée `reseau-racine-essai`, essai de `build.rs` : pas
  dans l'image livrée).
- **Scénario `reseau`** : trois serveurs HTTPS de l'hôte derrière
  `guestfwd` (10.0.2.100:443, 444, 445), comme l'écho TCP. La sonde dit
  l'heure de Silex (à moins de 600 s de celle de l'hôte), lit la page au
  certificat valable (poignée de main finie, réponse 200 portant le jeton
  tiré pour la partie, demande `GET /` reçue par le serveur) et refuse le
  certificat expiré (`CertificateExpired`) et celui d'une autre autorité
  (`UnknownIssuer`), sans poignée de main finie ni demande côté serveur.
- Écart relevé pour Tourmaline : un certificat refusé ferme la connexion
  sans alerte TLS (`bad_certificate`, `unknown_ca`) ; le scénario n'exige
  donc pas l'alerte côté serveur.
- Porte verte : trente scénarios en 1360 × 768 et 2560 × 1600, sous KVM et
  sans KVM.

## 0.37.0 — 2026-12-19 · « Le bureau sur la carte »

- L'assemblage adopte Quartz 0.32.0 (`507b3ca`, branche `travail/gpu`,
  pas encore publiée : pilote virtio-gpu `quartz-gpud`, protocole
  `quartz_wire::gpu`), Jaspe 0.66.0 (`3854a67`, pas encore poussée :
  crate `jaspe-gpu`, conduite de l'écran `Output`) et Basalte 0.24.0
  (`f55d820`, `main` de Basalte, pas encore publiée) ; Galet, Ardoise et
  Tourmaline inchangés.
- **Le bureau sur une carte graphique virtio-gpu** : le bureau compose
  toujours sur le processeur, opaque et sans effet (règle : pas d'effet
  sans rendu accéléré), puis recopie zone par zone dans l'image que le
  pilote lui prête et ne présente que les zones abîmées ; le curseur est
  celui de la carte (forme 64 × 64 envoyée une fois, puis seulement sa
  place). Une génération nouvelle (définition changée, pilote relancé)
  fait reprendre l'image et tout recomposer ; un pilote mort fait revenir
  au tampon du micrologiciel, curseur dessiné, puis reprendre la carte au
  battement suivant (250 ms) ; sans carte, le bureau reste sur le tampon
  du micrologiciel, comme avant.
- `systeme/bureau/src/carte.rs` : `GpuCard`, le `Card` de Jaspe sur
  `quartz_wire::gpu` (`hello`, `acquire`, image prêtée projetée dans le
  bureau et vérifiée objet mémoire, `present`, `cursor_image`,
  `cursor_set`, `cursor_move`, `cursor_hide` ; `STALE` et `NOT_HELD` :
  image à reprendre, toute autre erreur : carte perdue). Journal :
  `bureau: card WxH taken|taken again, generation G`, `bureau: first frame
  on the card WxH, presented R rects P pixels`, `bureau: hardware cursor
  64x64 shown at X,Y`, `bureau: card lost, back to the firmware screen`.
- **Manifeste** : section `[gpu]` (`boot:quartz-gpud`, après `devmgr`,
  `receive`, `registry:0x8`, `log`, quota 24M, relance 5/30s), réserve
  264M ; le bureau, seul appelant, reçoit `endpoint:gpu` et démarre après
  le pilote. Le bureau avait déjà ses huit capacités (le maximum de
  Basalte) : l'arrêt passe désormais par l'aiguillage
  (`endpoint:arret`, route `Route::Arret` de `silex_pilotes::aiguillage`),
  et le bureau ne tient plus `endpoint:arret`.
- **Essais du manifeste** : seul `gpu` a `registry:0x8` (la classe des
  cartes d'affichage), seul le bureau appelle `gpu` ; seul l'aiguillage
  appelle `arret`. La table des clients des services de fichiers suit les
  rangs décalés par `[gpu]` (`18:bureau:partage;15:reseau:prive:.reseau;
  16:reglages:prive:.reglages`).
- **Image d'essai** : `quartz-gpud` y est construit avec `essai-mort`
  (il meurt à sa deuxième présentation, au premier lancement) ; la marque
  `QUARTZ-TEST-BUILD: gpu essai-mort` qu'il porte fait refuser la clé
  (essai de `cle.rs`), comme toute marque `-TEST-BUILD: `.
- **Scénarios** (machine à carte `virtio-gpu-pci` de la définition du
  mode, montrée à un client VNC par une prise Unix ; capture de la carte
  par `screendump … gpu0`) :
  - `carte` : la première image présentée entière, la carte, curseur
    matériel posé à sa place (forme lue par VNC), identique au pixel au
    tampon du micrologiciel d'une machine sans carte démarrée sur la même
    ESP ; le micrologiciel ne reçoit que le fond et le bandeau du
    démarrage ;
  - `carte-curseur` : la souris déplace le curseur sans changer un point
    de l'image ni redonner sa forme ;
  - `carte-taille` : un client VNC demande 2560 × 1600 (`SetDesktopSize`),
    le pilote dit `gpu: display changed`, le bureau reprend l'image,
    recomposé à l'échelle 2, curseur deux fois plus grand ; rien ne
    redémarre ;
  - `carte-mort` : le pilote meurt, le bureau revient au micrologiciel et
    y compose tout ; `init` relance le pilote, le bureau reprend la carte,
    qui, curseur posé, montre au pixel ce que montre le micrologiciel ;
  - `bureau` (sans carte) exige `gpu: no virtio-gpu card, serving none`
    et aucune image sur une carte.
- `xtask` : client VNC minimal (`vnc.rs` : RFB 3.8 sans sécurité, forme
  du curseur, `SetDesktopSize`) ; prise VNC relative au dossier courant
  (un chemin de prise Unix tient en 108 octets).
- Porte verte : trente scénarios en 1360 × 768 et 2560 × 1600, sous KVM
  et sans KVM. Rien sur matériel réel : la carte virtio-gpu n'existe que
  sous QEMU.

## 0.36.0 — 2026-12-19 · « À chacun son dossier »

- L'assemblage adopte Ardoise 0.17.0 (`6680842`, poussée sur
  `silex-forge/ardoise`, publiée quand sa CI passera ; ses services
  gardent Basalte 0.15.0 `5b49db7` et Quartz 0.20.0) : un dossier privé
  par service. Défaut corrigé : en 0.35.0, le bureau, `reglagesd` et
  `reseau` partageaient `home`, et le bureau pouvait lire les phrases
  Wi-Fi de `home/.reseau`.
- Manifeste : `[fs]` et `[memoire]` passent à `receive+tag` ; ils
  reconnaissent chaque client à l'étiquette qu'`init` pose sur sa poignée
  (son rang), qu'il ne peut ni changer ni forger.
- **Table des clients tirée du manifeste** : `image::FILES_CLIENTS`
  (bureau `partage` ; `reseau` `prive`, reprend `.reseau` ; `reglages`
  `prive`, reprend `.reglages`) et `image::ardoise_clients`, qui prend
  les rangs dans le manifeste compris (ordre de lancement) ; `Job` porte
  des variables d'environnement, et les deux constructions d'`ardoised`
  (partition, mémoire, y compris celle de l'image de relance) reçoivent
  `ARDOISE_CLIENTS` (`17:bureau:partage;14:reseau:prive:.reseau;
  15:reglages:prive:.reglages`).
- **Essais du manifeste** : la table suit les rangs ; `fs` et `memoire`
  ont `+tag` ; tout appelant d'un service de fichiers est dans la table, et
  seulement eux ; le bureau n'a aucun moyen d'atteindre `prive/reseau`
  (rang à lui, `partage` ; personne ne donne `endpoint:fs+give` ni
  `endpoint:memoire+give` ; `reseau` ne donne rien ; l'aiguillage
  n'appelle aucun service de fichiers ; le bureau n'appelle `reseau` que
  par l'aiguillage).
- **Sonde de l'image d'essai** (`silex_pilotes::files::private_probe`,
  bureau construit avec `essai-plein`) : sept chemins d'un client de
  `home` vers les fichiers de `reseau` (`..`, chemin absolu, `./..`, nom
  depuis `home`, le dossier lui-même) et la liste de `home`, une ligne au
  journal par essai, `FAILED` si quelque chose est atteint. Essai de
  l'hôte contre le vrai serveur d'Ardoise : avec la table, tout refusé et
  `reseau` lit son fichier ; sans table, la sonde voit le fichier.
- **Scénario `prive`**, nouveau : disque `ancien.img`, dont la partition
  d'essai porte un volume de la 0.35.0 fait sur l'hôte (`home/.reseau`,
  `home/.reglages` au thème clair) ; `ardoised` reprend les deux fichiers
  dans `prive/reseau` et `prive/reglages`, le bureau naît clair, refuse
  ses sept chemins (`BadName` ou `NotFound`) et ne liste ni `prive` ni
  `.reseau` ; relus sur l'hôte, les fichiers sont à l'octet dans leur
  dossier privé et absents de `home`.
- Scénarios adaptés : `fs: serving home` devient `fs: serving 3 clients
  of the table, private folders under prive/` (de même `memoire:`), et
  `reglages` relit `prive/reglages/.reglages`.
- **Limite** : les phrases Wi-Fi sont à l'abri des autres services, pas
  du disque : en clair au repos dans `prive/reseau/.reseau`, lisibles par
  `ardoised` et par qui lit la partition ; chiffrement à venir avec
  Obsidienne et Onyx.
- Porte verte ; vingt-six scénarios en 1360 × 768 et 2560 × 1600 sous
  KVM et sans KVM.
- README, page d'état, manuel (utilisateur, administrateur, développeur)
  et CHANGELOG à jour.

## 0.35.0 — 2026-12-19 · « Des réglages qui restent »

- L'assemblage adopte Jaspe 0.65.0 (`937da5c`, poussée, publiée quand sa
  CI passera) : Réglages au lanceur, avec son panneau Réseau ; le bureau
  reçoit `Services { settings, about, network }`.
- **`reglagesd`** (`systeme/reglages/`, nouveau service) : le magasin de
  `jaspe-reglages`, avec `caps = [receive, endpoint:fs, log]` seulement ;
  il garde `home/.reglages` sur le volume d'Ardoise de la partition
  d'essai quand le service de fichiers répond, en mémoire sinon, et le dit
  au journal (`reglages: settings kept on the test partition` / `… in
  memory, lost at shutdown` / `… the volume refused them`). Un volume qui
  ne se lit pas n'est jamais réécrit.
- **`aiguillage`** (`systeme/aiguillage/`, nouveau service) : le bureau a
  déjà les huit capacités que Basalte permet ; il tient
  `endpoint:aiguillage` à la place de `endpoint:inventory`, et
  l'aiguillage fait suivre chaque appel tel quel à l'inventaire, à
  `reglagesd` ou à `reseau` d'après l'étiquette du protocole
  (`silex_pilotes::aiguillage::route`), sans en lire le contenu ni rien en
  écrire au journal ; un service parti ou un protocole inconnu reçoit
  `UNREACHABLE`, que le client rend en erreur de lien (« Le service
  réseau ne répond pas »).
- **`reseau` sert le panneau Réseau** : point de réception et
  `endpoint:fs` ajoutés ; le protocole de `jaspe_reseau::wire` est servi
  sur le gestionnaire de Tourmaline par `silex_reseau::Panel` (état,
  adresse, réseaux vus sans doublon, balayage, connexion, phrase secrète,
  déconnexion, oubli ; invite et échec retenus des événements par
  `Tracker`), entre deux pas de 5 ms du gestionnaire. La phrase secrète va
  du message au gestionnaire sans être copiée ni écrite au journal ; les
  tampons de messages du bureau, de l'aiguillage et de `reseau` sont
  effacés après chaque échange, la demande reçue aussi.
- **Réseaux enregistrés** (`silex_reseau::kept`) : `home/.reseau` (blocs
  `ssid=` / `psk=`) relu au démarrage et réécrit quand les réseaux à
  garder changent, sur la partition d'essai si son service répond, en
  mémoire sinon ; le journal dit lequel (`reseau: saved networks kept on
  the test partition` / `… in memory, lost at shutdown`) et chaque
  écriture, jamais le contenu. **Ce fichier porte les phrases en clair**,
  et Ardoise donne le même dossier personnel au bureau, à `reglagesd` et à
  `reseau` : documenté dans le README, la page d'état et le manuel.
- `silex-messages` (`systeme/messages/`, nouvelle crate) : les octets du
  tampon de messages pour ces processus (`Buffer`, `FilesWire`,
  `SwitchWire`, `receive_bytes`, `reply_bytes`) ; le bureau y prend son
  lien vers Ardoise. `silex_pilotes::settings` : le magasin des réglages,
  `FileBackend`, les lignes d'« À propos » (Silex et chaque brique
  épinglée).
- Manifeste : `[reglages]` et `[aiguillage]` (quotas de 3 Mio) ; `reseau`
  reçoit `receive` et `endpoint:fs`, après `fs`. Essais du manifeste :
  seuls le bureau, `reglagesd` et `reseau` appellent le service de
  fichiers de la partition d'essai ; seul l'aiguillage appelle
  l'inventaire, `reglagesd` et `reseau` ; seul le bureau appelle
  l'aiguillage.
- Essais de l'hôte : les deux protocoles à travers un aiguillage imité ;
  le panneau devant le vrai gestionnaire de Tourmaline et son faux pilote
  Wi-Fi (balayage, liste, phrase refusée puis acceptée, connecté avec
  adresse, réseau gardé, déconnexion, oubli, échec d'association dit puis
  effacé, carte filaire) ; le fichier des réseaux (aller-retour, bloc
  abîmé, écrit au changement seulement, volume illisible jamais écrit) ;
  le fichier des réglages.
- Scénarios : `reglages`, nouveau (deux démarrages sur la partition
  d'essai : thème clair et schéma Ardoise choisis au clavier, machine
  éteinte, le bureau renaît clair, `home/.reglages` relu sur l'hôte) ;
  `reseau` ouvre en plus Réglages, panneau Réseau : « Connecté par câble —
  adresse 10.0.2.15/24 », et `reseau: settings panel shown Connected,
  address 10.0.2.15/24` au journal. Le Wi-Fi réel ne se prouve pas en CI.
- CI : fmt et clippy (cible nue) des trois nouvelles crates.
- Porte verte ; vingt-cinq scénarios en 1360 × 768 et 2560 × 1600 sous
  KVM et sans KVM.
- README, page d'état, manuel (utilisateur, administrateur, développeur)
  et CHANGELOG à jour.

## 0.34.0 — 2026-12-18 · « Chaque carte dans sa mémoire »

- L'assemblage adopte Basalte 0.18.0 (`1dd5c03`, pas encore publiée :
  IOMMU Intel, `memory_attach`) à la place de la 0.11.0, et Quartz 0.29.0
  (`c446ad5`, branche `travail/wifi`) : `quartz-devmgr` n'ouvre la part de
  l'arène DMA d'un pilote qu'à la fonction PCI de ce pilote. Ardoise garde
  la Basalte 0.11.0 qu'elle épingle pour ses services (appels du noyau
  inchangés, ajoutés seulement).
- **Éprouvé sous QEMU avec `-device intel-iommu` et la carte Wi-Fi réelle
  prêtée**, image livrée de la clé : `iommu: 1 unit, translation on (3
  levels)`, `devmgr: 00:02.0 DMA of 129 pages attached`, micrologiciel,
  balayage, association, WPA2, adresse, aucune faute de l'IOMMU ; puis
  arrêt, carte éteinte, machine éteinte d'elle-même, carte rendue à Linux.
  La vIOMMU de QEMU exige `aw-bits=39` sur cet hôte (adresses de 41 bits) :
  Basalte traduit alors à trois niveaux. Le contrôleur xHCI de QEMU,
  attaché de même, sert le clavier USB.
- Limites : VT-d seulement, segment 0, pas de remappage des interruptions ;
  sans IOMMU Intel, la carte peut encore écrire partout en mémoire ; rien
  d'essayé sur la machine réelle.
- Porte verte ; vingt-quatre scénarios en 1360 × 768 et 2560 × 1600 sous
  KVM et sans KVM, sur Basalte 0.18.0.
- README, page d'état, manuel et CHANGELOG à jour.

## 0.33.0 — 2026-12-18 · « Éteinte avant la machine »

- L'assemblage adopte Quartz 0.28.0 (`6e216af`, branche `travail/wifi`,
  pas encore publiée) : demande Wi-Fi `OP_POWER_DOWN`, à laquelle
  `quartz-wifid` arrête le DMA et éteint la MAC avant de répondre.
- Nouveau processus `arret` (`systeme/arret/`) : seul à tenir la capacité
  d'arrêt (`caps = [receive, power, endpoint:wifi, log]`). À la demande du
  bureau, il fait d'abord éteindre la carte Wi-Fi, puis la machine ; sans
  carte ou sans pilote, la machine s'éteint quand même. Un refus revient au
  bureau avec son code, qui le dit comme avant.
- Le bureau tenait déjà huit capacités, le plus que le manifeste permet :
  `power` y est remplacée par `endpoint:arret`.
- `silex_pilotes::arret` : le protocole et l'ordre des appels, essayés sur
  l'hôte (carte éteinte avant la machine, sans carte, pilote absent, refus
  rendu, demande exacte seule acceptée) ; essais du manifeste : `arret`
  seul à tenir l'arrêt, seul le bureau l'appelle, le pilote Wi-Fi appelé
  par `reseau` et `arret` seulement ; le scénario `arret` exige
  `arret: no wifi card to switch off`.
- **Éprouvé avec la carte Wi-Fi réelle prêtée à QEMU**, image livrée de la
  clé (réseau enregistré) : association, WPA2 avec Tourmaline 0.4.0 sans
  correctif local, adresse obtenue ; puis Silex + Maj + Q : `arret` fait
  éteindre la carte (`wifi: MAC was on, switched off`), la machine s'éteint
  d'elle-même en 13 s, la carte revient à Linux, qui la sonde sans erreur.
- CI et porte : `silex-arret` formaté et passé à Clippy pour la cible nue.
- Porte verte ; vingt-quatre scénarios en 1360 × 768 et 2560 × 1600 sous
  KVM et sans KVM. Une fois, sous KVM, `disque` en 2560 × 1600 s'est figé
  avant le bureau (journal série coupé au milieu d'une ligne de `fs`) ;
  rejoué trois fois seul puis dans la série entière, vert : intermittent,
  à surveiller.
- README, page d'état et manuel d'administration à jour.

## 0.32.0 — 2026-12-18 · « Le message 3 tel qu'il arrive »

- L'assemblage adopte Tourmaline 0.4.0 (`c1cb99b`, publiée sur
  `silex-forge/tourmaline`) à la place de la 0.3.0 : `tourmaline-wpa`
  vérifie le MIC du message 3 de WPA2 sur les octets reçus, et non plus sur
  la trame récrite (version EAPOL 1, compteur et IV remis à zéro), que tout
  vrai point d'accès faisait rejeter. Le correctif appliqué à la main dans
  la copie de Tourmaline n'est plus nécessaire.
- README, page d'état et manuel ne parlent plus d'un correctif à verser.
 2026-12-18 · « Connecté »

- L'assemblage adopte Quartz 0.27.0 (`50cdf37`, branche `travail/wifi`, pas encore publiée : calibrations RF du canal, trames de groupe acceptées, trames EAPOL et compteurs au journal). Tourmaline 0.3.0 inchangé.
- **Correctif** : `reseau` projetait l'image de démarrage en un seul appel, au-delà du plafond de pages du noyau (`MAX_MAP_PAGES`) ; la projection échouait et le réseau enregistré n'était jamais lu (`reseau: no saved wifi network`). Projection par tranches ; un échec se dit `reseau: boot image not mapped`.
- **Éprouvé avec la carte Wi-Fi réelle prêtée à QEMU (VFIO)**, Silex entier, réseau enregistré dans l'image : association, WPA2-Personnel (clés CCMP posées dans la carte), bail DHCP du routeur, nom résolu, connexion TCP et réponse HTTP 200 d'un serveur d'Internet, sans trame perdue — **avec un correctif de Tourmaline pas encore versé** : `tourmaline-wpa` 0.3.0 vérifie le MIC du message 3 sur la trame récrite (version EAPOL 1, RSC à zéro) et rejette celui d'un vrai point d'accès (version 2, RSC non nul). Avec Tourmaline 0.3.0 tel qu'épinglé, l'association réussit mais la poignée de main expire (motif 15).
- README, `docs/etat.md` et manuel à jour.
- **Éprouvé** : porte verte ; vingt-quatre scénarios en 1360 × 768 et en 2560 × 1600, sous KVM puis sans KVM, tous verts.

## 0.30.0 — 2026-12-18 · « Le Wi-Fi entend »

- **Wi-Fi** : l'assemblage adopte Quartz 0.26.0 (`b92246d`, branche `travail/wifi`, pas encore publiée : pilote Wi-Fi `quartz-wifid` de la puce RTL8851B, porté de `rtw89` sous BSD-3-Clause, qui sert la carte par le protocole des trames avec balayage, association et clés). Tourmaline 0.3.0 inchangé.
- Manifeste du bureau : section `[wifi]` (`quartz-wifid`, `caps = [receive, registry:0x4, log, boot-image]`, quota de 2 Mio) ; `reseau` appelle les deux pilotes (`endpoint:net`, `endpoint:wifi`) et lit l'image de démarrage (`boot-image`) pour le seul réseau enregistré. Seul `reseau` peut faire envoyer des trames, vérifié service par service.
- `silex-reseau` : `Port` sert aussi une carte Wi-Fi (trait `Wifi` de Tourmaline : balayage, association, état, départ, pose des clés par la fenêtre, effacées aussitôt) ; `saved_network`, le réseau enregistré (`ssid=…`, `psk=…`, refus nommés) ; `Web`, une requête HTTP `HEAD` par nom (image d'essai). `reseau` prend le pilote virtio-net s'il est là, sinon le Wi-Fi, mène WPA2-Personnel avec le supplicant de Tourmaline (aléa du processeur pour les nonces) et écrit au journal les réseaux de chaque balayage, les phases et le bail ; il ne dit jamais la phrase de passe.
- `xtask` : construit `quartz-wifid` (avec `essai-arret` dans l'image d'essai : carte éteinte au bout de 40 s) et `reseau` (soft AES et SHA-1 sur la cible nue) ; entrées de données dans l'image de démarrage : le micrologiciel de Realtek (`rtw8851b_fw`, pris dans `/usr/lib/firmware/rtw89/` ou `SILEX_WIFI_FW`, décompressé par `zstd`) et le réseau enregistré (`reseau-wifi`, fichier désigné par `SILEX_WIFI_RESEAU`) ; ni l'un ni l'autre n'entre dans un dépôt. Nouvelle commande `cargo xtask essai` (ESP d'essai sans la lancer).
- **Éprouvé sur la carte réelle prêtée à QEMU (VFIO)**, Silex entier : `reseau` → gestionnaire de Tourmaline → `quartz-wifid` ; deux balayages actifs, trois des quatre points d'accès que Linux voyait au même moment, mêmes BSSID (le plus faible manque) ; carte éteinte puis rendue saine à Linux. L'association WPA2 n'est éprouvée que sur l'hôte (simulateur de Tourmaline, à travers `Port` et le vrai protocole), pas encore sur la carte.
- CI : clippy de `reseau` sur la cible nue avec AES et SHA-1 logiciels, comme `xtask` le construit.
- README, `docs/etat.md` et manuel à jour.
- **Éprouvé** : porte verte (contrôle du dépôt, fmt, clippy de l'hôte et de la cible nue, livrée et d'essai, essais de l'hôte) ; vingt-quatre scénarios en 1360 × 768 et en 2560 × 1600, sous KVM puis sans KVM, tous verts.

## 0.29.0 — 2026-12-18 · « Un premier réseau »

- **Réseau sous QEMU** : l'assemblage adopte Quartz 0.21.0 (`9966786` : pilote virtio-net `quartz-netd`, protocole des trames de `quartz-wire`, emplacement des structures virtio donné par le gestionnaire) et Tourmaline 0.3.0 (`8918daa`, nouveau dépôt `silex-forge/tourmaline` : gestionnaire de réseau, DHCP, DNS, client TCP) ; `systeme/epinglage.toml` épingle Tourmaline, `outils/freres.sh` le copie comme les autres, `outils/cle-recente.sh` le compte parmi les briques.
- Nouvelle crate `systeme/reseau` (`silex-reseau`) : `Port`, la carte du pilote vue par Tourmaline comme un lien Ethernet (fenêtre d'une page, trame hors bornes refusée, carte pleine → `Busy`, pilote muet → lien coupé) ; `Probe`, la sonde de l'image d'essai (nom résolu, connexion, écho de 4 096 octets vérifié, échéance de 30 s, échec dit) ; huit essais contre le vrai serveur des trames et le réseau simulé de Tourmaline. Service `reseau` (fonctionnalité `service`) : `caps = [endpoint:net, log]`, tas de 4 Mio, gestionnaire mené toutes les 5 ms, graine des numéros tirée de `rdrand` (à défaut l'horloge, dit au journal), carte et bail écrits au journal ; sans carte, `reseau: no network card` et fin sans relance.
- Manifeste du bureau : sections `[net]` (`registry:0x4`, classe réseau) et `[reseau]` (quota 8 Mio) ; réserve du système portée de 224 à 240 Mio. Essai de l'image : seul `reseau` appelle le pilote, seul le pilote reçoit la classe réseau.
- `xtask` : construit `quartz-netd` et `reseau` (avec `essai-sonde` dans l'image d'essai) ; machine à carte `virtio-net-pci` sur `-netdev user` (sinon `-nic none`, comme avant), dont 10.0.2.100:7 est suivi (`guestfwd`) vers un serveur d'écho TCP de l'hôte (`echo.rs`, qui garde et vérifie les octets reçus) ; scénario `reseau` : bail 10.0.2.15/24, passerelle 10.0.2.2, DNS 10.0.2.3, `localhost` résolu en 127.0.0.1, connexion TCP, 4 096 octets revenus identiques, vérifiés des deux côtés ; le scénario `bureau` exige que, sans carte, pilote et gestionnaire le disent et que `reseau` finisse.
- **Scénarios intermittents sans KVM en 2560 × 1600** (`clavier-seul`, puis `fichiers` ; déjà présent en 0.28.1 : `clavier-seul` rejoué sur fd0b27a, deux réussites, un échec, même compte de 444 849 points) : quand des touches ouvrent le lanceur puis y choisissent une entrée, `settled` pouvait rendre le lanceur, encore immobile, avant que la suite soit traitée. `after_keys` coupe désormais les touches après la touche Silex seule et attend, pour chaque morceau, que l'écran ait changé (trente secondes au plus) ; `clavier-seul` attend en plus l'écran que chaque pas doit produire (`after_keys_until`). Essai de la découpe sur l'hôte.
- CI : clone de `silex-forge/tourmaline`, fmt, clippy (hôte, cible nue livrée et d'essai) et essais de `silex-reseau`.
- README, `docs/etat.md` et manuel (accueil, utilisateur, administrateur, développeur) à jour. Rien de cela sur matériel réel ; pas de Wi-Fi.
- **Éprouvé** : porte verte (fmt, clippy de l'hôte et de la cible nue, livrée et d'essai, essais de l'hôte, contrôle du dépôt) ; vingt-quatre scénarios en 1360 × 768 et en 2560 × 1600, sous KVM puis sans KVM, tous verts, et `fichiers` rejoué trois fois de plus sans KVM en 2560 × 1600 ; la CI clone `silex-forge/tourmaline` et Quartz aux révisions épinglées (essayé avec un clone filtré, arbre identique à la copie locale).

## 0.28.1 — 2026-12-16 · « Basalte cherché avant de construire »

- **CI rouge sur la 0.28.0** : le travail `assemblage` échouait à `cargo xtask test --tcg`, « construction : basalte-kernel … no matching package named `rustc-std-workspace-core` found ». Basalte 0.11.0 porte dans son `Cargo.lock` cette crate de crates.io (optionnelle, fonctionnalité `rustc-dep-of-std`, jamais construite ici), mais cargo l'exige dans son cache dès qu'il lit le verrou hors ligne ; la CI ne cherchait que Galet, les services de Quartz et d'Ardoise et l'assemblage. En local, le cache de cargo la masquait.
- **Reproduit** avec un `CARGO_HOME` vide : les recherches lues dans `ci.yml` puis `cargo xtask build` échouent sur la même erreur.
- **Corrigé** : `cargo fetch --locked --manifest-path freres/basalte/Cargo.toml` dans `.github/workflows/ci.yml` et dans `outils/cle-recente.sh` ; avec un `CARGO_HOME` vide de nouveau, `cargo xtask build` va jusqu'à l'ESP. YAML de la CI relu par un analyseur.
- README (commandes, construction hors ligne), `docs/etat.md` et manuel du développeur à jour. Ni code ni révision épinglée changés.

## 0.28.0 — 2026-12-16 · « Des fichiers qui restent »

- **Révisions**, toutes publiées : Basalte **0.11.0** (`f033be2`, v0.11.0 ; 0.8.1 avant : la fin d'un prêteur de mémoire est notifiée, `PeerClosed`, PT_TLS), Quartz **0.20.0** (`89c5507`, v0.20.0 ; 0.19.1 avant : relais d'écriture `quartz-partd`), Ardoise **0.15.0** (`3495d31`, v0.15.0 ; 0.13.0 avant : `ardoised --features partition`), Jaspe **0.62.2** (`08ffe05`, v0.62.2 ; 0.60.1 avant : protocole d'affichage `jaspe-wire`, rien de retiré, le bureau se construit sans retouche), Galet 0.8.1 inchangé. Quartz et Ardoise épinglent ce Basalte, et Ardoise ce Quartz. Quartz, Ardoise et l'outil d'assemblage prennent Grès (`gres-gpt`, `gres-crc32`, étiquette `v0.4.1`) par git : la CI et `outils/cle-recente.sh` les cherchent avant de construire hors ligne. `ardoise-gpt`, retirée par Ardoise 0.14.0, est remplacée dans `xtask` par `gres-gpt`.
- **Le volume du bureau sur la partition d'essai `silex-essai`.** Le pilote NVMe est construit avec sa fonctionnalité `ecriture` ; `quartz-partd` (`[receive, endpoint:nvme, log]`) n'accorde que la partition de type « Silex — essai » `8E0FB31F-03CD-42C8-B7E6-420B8F9DD880` **et** d'identifiant `270F876C-8DDC-4754-B653-9728C30EC9F6` (celui de la partition d'essai du portable de l'utilisateur), sert un disque qui est cette partition et refuse tout ce qui en sort ; `ardoised`, construit avec `partition`, n'appelle que lui (`[receive, endpoint:partition, log]`) : vierge → formatée, volume Ardoise → monté, autre chose → refusée sans une écriture, sortie définitive. Un second `ardoised`, en mémoire (`[memoire]`, `[receive, log]`), sert le bureau quand le premier ne répond pas. La partition Linux reste servie par `ext4d` par le relais de lecture seule, comme en 0.27.
- **Droits, service par service** : l'essai `only_the_partition_relay_may_have_the_disk_written` vérifie sur le manifeste que seuls les deux relais appellent le pilote, que seul `fs` appelle le relais d'écriture, que seul `ext4d` appelle le relais de lecture, que seul le bureau appelle les services de fichiers, que seul le pilote NVMe reçoit la classe stockage, et qu'aucun autre service ne tient les racines du matériel. Le bureau (`[framebuffer, endpoint:ps2, endpoint:xhci, endpoint:fs, endpoint:inventory, log, power, endpoint:memoire]`) n'a aucun droit sur le disque. Le relais de lecture seule tient lui aussi le point d'appel du pilote : il n'envoie aucune écriture (dit et essayé par Quartz), le manifeste seul ne le garantit pas. Réserve du manifeste : 224 Mio (200 avant).
- **Bureau** : après la lecture des entrées, il sonde le service de la partition (`ArdoiseFiles::answers`), prend celui en mémoire s'il ne répond pas, le dit au journal (`bureau: files on the test partition, kept across restarts` ou `bureau: files in memory, nothing survives a restart`) et dans la ligne d'état de l'explorateur (« Partition d'essai « silex-essai » : les fichiers restent après l'arrêt. » ou « Pas de partition d'essai utilisable : volume en mémoire, rien ne survit à l'arrêt. »). **Chaque changement est validé avant d'être rendu** : `silex_pilotes::files::ArdoiseFiles` demande `sync` après écrire, créer, renommer et supprimer (avant, seulement après écrire), et l'arrêt valide encore, attend la réponse, puis éteint (`bureau: files committed before power off, generation <n>`). Deux essais de l'hôte (vus rouges d'abord).
- **Scénarios** (vingt-trois) : disque NVMe de 64 Mio, table GPT écrite par `xtask`, partition ext4 de 24 Mio faite par `mke2fs -d`, partition d'essai de 16 Mio vidée par `wipefs` d'une ancienne zone d'échange (octets quelconques, en-tête de `mkswap` sans signature ; `examine` d'Ardoise la dit vierge, essai de l'hôte, et la même avec sa signature est refusée). `disque` : formatée, lignes du pilote, des relais, d'`ext4d` et de `racine`. **`fichiers-gardes`** : Notes enregistre `essai.txt`, Silex + Maj + Q éteint ; au second démarrage le volume est monté (pas reformaté), l'explorateur montre le fichier, Notes le rouvre ; le volume, extrait de l'image et relu sur l'hôte par `ardoise-core`, est sain et porte `bonjour\n`. **`coupure`** : un second enregistrement demandé et QEMU tué aussitôt ; au redémarrage le volume se monte, sain, et le fichier porte l'un des deux contenus entiers. **`partition-etrangere`** : la partition d'essai porte un volume ext4 : refusée (`fs: FAILED foreign partition refused, nothing written`, pas de relance), volume en mémoire, l'image entière **identique à l'octet**. Après chaque scénario à disque, tout ce qui n'est pas la partition d'essai est identique à l'octet. `bureau`, sans disque, exige le volume en mémoire. Un scénario peut démarrer plusieurs fois sur le même disque (journal de chaque démarrage dans `serial-<n>.log`). Vu rouge : sans validation côté bureau, `fichiers-gardes` échoue (`home/essai.txt` absent du volume relu).
- **Clé** : la notice dit l'essai à faire et à photographier — créer un fichier, éteindre, redémarrer, le retrouver ; la ligne de Fichiers ; les lignes `partition:` et `fs:` au démarrage, et les refus possibles.
- **Non prouvé** : rien de tout cela sur matériel réel ; qu'un vrai disque garde ce que le relais lui fait vider (tuer QEMU n'imite pas ce qu'un cache de disque perd) ; une partition d'essai de 1 Gio (16 Mio sous QEMU) ; des restes qui ressembleraient à une signature de deux octets (la partition serait refusée, jamais écrite).

## 0.27.1 — 2026-12-16 · « Une copie complète ou refaite »

- **Correctif de `outils/freres.sh`** : une copie d'un dépôt frère déjà à sa révision était gardée telle quelle, même posée par un `freres.sh` plus ancien qui ne mettait pas sous `freres/ardoise/target/quartz` le Quartz qu'Ardoise épingle. `outils/cle-recente.sh` réutilise son arbre `target/cle-recente` d'une fois sur l'autre : la construction d'`ext4d` y échouait (« failed to read …/target/quartz/crates/quartz-wire/Cargo.toml »). Une copie n'est maintenant gardée que complète — Basalte de Quartz et d'Ardoise, Quartz d'Ardoise présents — sinon elle est refaite.
- Reproduit en retirant le Quartz d'une copie d'Ardoise à jour : la copie est refaite, puis gardée au passage suivant ; `outils/cle-recente.sh --local` rejoué jusqu'au bureau sous QEMU.
- Aucun changement de l'image : mêmes révisions, même code.

## 0.27.0 — 2026-12-16 · « Le disque, en lecture seule »

- **Révisions** : Quartz **0.19.1** (`6b163d1`, v0.19.1 ; 0.16.0 avant), Ardoise **0.13.0** (`3b2e652`, v0.13.0 ; 0.11.1 avant) et Basalte **0.8.1** (`7fc4266`, v0.8.1 ; 0.7.17 avant), le Basalte qu'épinglent Quartz et Ardoise : les services des deux et le noyau assemblé sont construits contre la même révision. Basalte 0.8.0 et 0.8.1 n'ajoutent qu'un appel (`system_info`) et corrigent deux sondes ; rien de retiré. Galet 0.8.1 et Jaspe 0.60.1 inchangés.
- **`outils/freres.sh`** pose aussi, sous `freres/ardoise/target/quartz`, le Quartz qu'Ardoise épingle (`quartz.rev`, `aa07c5c`, 0.19.0 : `quartz-wire` identique à la 0.19.1), lié à son Basalte : `ext4d` y prend le protocole des blocs.
- **Quatre services de plus** (`systeme/manifestes/bureau.silex`, après le bureau, réserve portée à 200 Mio) : `nvme` (`quartz-nvmed`, `[receive, registry:0x2, log]`, construit **sans** sa fonctionnalité `ecriture` : le code qui écrit n'est pas dans le binaire), `disk` (`quartz-diskd`, relais de lecture seule, `[receive, endpoint:nvme, log]`), `ext4` (`ext4d`, `[receive, endpoint:disk, log]`, 4 Mio, après `disk`) et `racine`. **Aucune capacité d'écriture disque dans l'image** : le point d'appel du pilote (le droit d'écrire) ne va qu'au relais, celui du relais (le droit de lire tout le disque) qu'à `ext4d`, la classe stockage du gestionnaire qu'au pilote — un essai de l'hôte le vérifie service par service ; le bureau n'en reçoit aucun.
- **`racine`** (`systeme/racine/`, `[endpoint:ext4, log]`) : liste la racine du volume que sert `ext4d` et l'écrit au journal du noyau — `racine: entry <nom> <genre>` pour les douze premiers noms, puis `racine: root: <n> entries, <m> shown` — et finit. `ext4d` ne liste rien lui-même, et le témoin d'Ardoise est un programme d'essai qu'une clé refuse. Logique dans `silex_pilotes::disk::list_root` : cinq essais sur l'hôte contre le vrai serveur d'Ardoise donnant le volume en lecture (ordre, borne des noms montrés, octets de contrôle remplacés, service tombé en route, création refusée). Sans volume servi : `racine: no root listed: …`, sans échec du bureau.
- **Matériel non branché sur le disque** : Jaspe 0.60.1 sait montrer une section « Disques », mais la ligne du disque ne se lit qu'au point d'appel du relais, qui est le droit de lire tout le disque ; le bureau ne le reçoit pas. Jaspe n'est pas touché ; demande notée pour Quartz.
- **Scénario `disque`** (vingtième) : une machine à disque NVMe de 32 Mio dont la table GPT est écrite par `xtask` (`disque.rs`, relue par le lecteur d'Ardoise dans un essai), une partition « système de fichiers Linux » de 24 Mio formatée par `mke2fs -d -E offset=…` dans le fichier même, sans droits d'administrateur (blocs de 4 096, fonctionnalités par défaut du `mke2fs` de l'hôte), et une partition `silex-essai` de type « volume Ardoise », vierge — la forme du disque du portable. Le bureau démarre ; lus au journal : le contrôleur, `65536 blocks of 512 bytes, 32 MiB, read-only`, signature d'amorce et en-tête GPT, le relais en lecture seule, `ext4: ext4 volume of 24576 KiB, blocks of 4096, checksums verified`, `ext4: serving, read-only` et les cinq noms de la racine ; aucune ligne d'écriture ni d'échec. **L'image du disque est comparée à l'octet après l'arrêt de QEMU** (disque inscriptible pour QEMU) : identique.
- **Sans disque NVMe**, le bureau démarre : le scénario `bureau` exige `nvme: no controller, serving no disk` ; `ext4d` y écrit six fois `FAILED no disk` avant d'abandonner, lignes que les scénarios sans disque admettent (et seulement elles, seulement sans disque). Les dix-neuf scénarios existants n'ont pas d'autre retouche.
- **Notice de la clé** : section « le disque, lu sans jamais être écrit » — arrêter proprement le système habituel avant, **filmer l'écran** du menu jusqu'au bureau et photographier les lignes `nvme:`, `disk:`, `ext4:`, `racine:` (elles passent à l'écran juste avant le bureau), lignes de refus possibles et leur sens.
- **CI** : e2fsprogs installé (le disque du scénario), `silex-racine` passé à fmt et clippy.
- **README, manuel (accueil, utilisateur, administrateur, développeur), `docs/etat.md` et `docs/README.md`** à jour.
- **Éprouvé** : porte verte (fmt, clippy de l'hôte et de la cible nue, essais de l'hôte, contrôle du dépôt) ; vingt scénarios verts en 1360 × 768 sous KVM, en 2560 × 1600 sous KVM, et sans KVM (le passage sans KVM sur l'arbre de ce commit, les deux autres avant une dernière retouche de `xtask` seul, sans effet sur l'image). Clé fabriquée, sommes vérifiées (aucune marque d'essai dans l'image ; chargeur identique à celui de la clé 0.26.0, noyau 0.8.1 nouveau), démarrée une fois sous QEMU avec un disque NVMe : lignes `nvme:`, `disk:`, `ext4:` et `racine:` vues à l'écran avant le bureau (capture regardée), puis le bureau ; image du disque identique après coup.
- **Non prouvé** : rien de cette version n'a tourné sur matériel réel — ni le contrôleur NVMe du portable, ni un volume ext4 de système (fonctionnalités d'un autre `mke2fs`, taille, nombre de fichiers), ni des secteurs de 4 096 octets (refusés par `ext4d`). La cause du 800 × 600 du portable reste inconnue.

## 0.26.1 — 2026-12-15 · « Une clé avec les dernières briques »

- **`outils/cle-recente.sh`** : fabrique une clé avec la dernière version publiée de chaque brique (dernier tag de `origin/main`, après `git fetch`), ou avec `--local` la tête de la branche `main` locale de chacune (l'arbre de travail n'est jamais lu). Le travail se fait dans un arbre git détaché sous `target/cle-recente/silex`, dont seuls `systeme/epinglage.toml` et `Cargo.lock` sont récrits (jamais commités) : l'épinglage officiel de l'assemblage ne change pas.
- **Essai avant livraison** : la clé est démarrée sous QEMU par le scénario `bureau` ; si elle n'atteint pas le bureau, rien n'est écrit sur la clé USB (`--sans-essai` saute l'essai).
- **`--usb`** : écrit la clé sur la clé USB d'étiquette `SILEX` si elle est branchée (montage par `udisksctl`), vérifie les sommes SHA-256 sur la clé, puis la démonte.
- **Essayé** : versions publiées (Ardoise 0.11.1, Basalte 0.10.1, Galet 0.8.1, Jaspe 0.60.1, Quartz 0.16.1) et têtes locales (Ardoise 0.12.1, Basalte 0.10.1, Galet 0.8.1, Jaspe 0.62.1, Quartz 0.18.1) : les deux clés atteignent le bureau sous QEMU en 1360 × 768 (scénario `bureau` seul). `--usb` n'a pas encore été joué par le script.
- **Limite** : une combinaison récente n'a passé ni la porte ni les dix-neuf scénarios de l'assemblage ; l'épinglage officiel reste la référence éprouvée.
- README et manuel du développeur à jour.

## 0.26.0 — 2026-12-15 · « Un chargeur qui dit son écran »

- **Galet 0.8.1 (`fe285e5`, étiquette v0.8.1) adopté**, seul changement de révision (Galet 0.6.0 avant) ; Basalte reste à 0.7.17, Jaspe à 0.60.1, Quartz à 0.16.0, Ardoise à 0.11.1.
- **Ce que le chargeur apporte** (Galet 0.8.0) : mode d'écran pris jusqu'à 3840 × 2400 (2880 × 1800 avant) ; le mode où le micrologiciel a mis l'écran n'est jamais réduit ; un `SetMode` refusé fait essayer le meilleur des modes restants ; autour du menu, « Galet · Amorceur » et la version en haut, en bas la ligne « Écran : L × H — raison » et l'aide des touches (le bandeau du choix manuel, en haut, disparaît au profit de cette ligne) ; rapport de diagnostic écrit sur un écran vidé, avec toutes les tailles de chaque sortie (`boot: gop #k: sizes: …`) et le mode de départ du micrologiciel ; erreurs du chargement suivies de deux phrases en français.
- **SMBIOS** (Galet 0.7.0) : le chargeur transmet au noyau le point d'entrée SMBIOS (`boot: smbios: version 2.8 (_SM_ entry point), handed to the kernel` sous QEMU) et pose un drapeau que Basalte ne lit qu'à partir de sa 0.9.0. **Basalte 0.7.17, épinglé, l'ignore** : vérifié à la lecture (aucun contrôle des bits inconnus des drapeaux de démarrage dans le noyau) et par les scénarios, qui démarrent tous avec le drapeau posé ; le noyau n'écrit aucune ligne `smbios:` et Matériel n'en montre rien.
- **Scénario `grand-ecran` : 3840 × 2160 au lieu de 2880 × 1800.** Avec 32 Mio de mémoire vidéo OVMF offre 3840 × 2160, que l'ancien plafond écartait ; le chargeur le prend maintenant, et le scénario attend le bureau sur tout cet écran, le plus grand qu'il couvre en entier, à l'échelle 3 (capture regardée). Les dix-huit autres scénarios passent sans retouche : leurs attentes (`boot: gop`, `boot: mode: asked`, `boot: menu: graphical`, `boot: screen:`) tiennent avec les lignes de Galet 0.8.
- **Notice de la clé** : au premier démarrage, photographier d'abord le menu avec sa ligne « Écran : … », puis **l'écran entier de « Silex — diagnostic »** ; le choix manuel du mode se lit sur la ligne du bas (« choisi à la main (n sur N) ») et non plus sur un bandeau en haut ; plafond de 3840 × 2400, ligne `nothing above … is offered` expliquée ; l'en-tête dit que rien de postérieur à la clé 0.22.0 n'a de résultat rapporté sur matériel réel.
- **README, manuel et `docs/etat.md`** à jour : révisions, plafond, ligne « Écran : … », scénario `grand-ecran`, ce qui est prouvé où.
- **Éprouvé** : porte verte ; dix-neuf scénarios en 1360 × 768 sous KVM, en 2560 × 1600 sous KVM, et sans KVM, tous verts (joués avant une dernière retouche du seul texte de la notice, la porte rejouée après) ; clé fabriquée, sommes vérifiées, démarrée une fois sous QEMU : menu habillé avec sa ligne « Écran : 2560 × 1600 — plus grand mode offert par le micrologiciel », la même ligne après la flèche droite (« 1920 × 1080 — choisi à la main (1 sur 30) »), rapport d'écran de l'entrée de diagnostic avec les tailles des deux sorties, bureau ; captures regardées. Le noyau de la clé est identique, à l'octet, à celui de la clé 0.25.2.
- **Non prouvé** : rien de cette version n'a tourné sur matériel réel ; la cause du 800 × 600 du portable reste inconnue. Le mode du micrologiciel gardé parce que plus grand et le second essai après un `SetMode` refusé ne sont prouvés que par les essais de Galet (hôte et son propre banc), pas par les scénarios de l'assemblage.

## 0.25.2 — 2026-12-15 · « L'état de la version »

- **Version documentaire** : aucun code changé, mêmes révisions des projets frères que la 0.25.1. Chargeur et noyau de la clé sont identiques, à l'octet, à ceux de la clé 0.25.0 ; l'image de démarrage a été reconstruite (elle porte Jaspe 0.60.1 depuis la 0.25.1).
- **Page nouvelle, [`docs/etat.md`](docs/etat.md)** : ce qui marche, ce qui est prouvé sous QEMU et ce qui a été vu sur matériel réel (un portable, clés 0.14.3 et 0.22.0), limites connues, prochaine étape (le disque), révisions assemblées avec leur publication, commandes pour construire sur une machine neuve.
- **README relu** : la phrase d'état, devenue un historique, est remplacée par un état court ; lignes de Silex, Basalte, Galet, Jaspe, Quartz et Ardoise du tableau des projets et étapes 1, 2, 3 et 6 remises à ce que la 0.25.x assemble ; le dépôt publie l'assemblage (il n'est plus « resté à la 0.1.0 ») ; dix-neuf scénarios (et non quatorze) ; réserve de 190 Mio ; « Ne marche pas encore » corrigé (Notes enregistre, question avant de perdre un texte, souris USB vue sur matériel réel) ; la CI joue le travail `assemblage` ; Ardoise parmi les dépôts à cloner ; tableau des révisions épinglées.
- **Manuel relu** : accueil (état d'aujourd'hui, étapes, Quartz), guide de l'utilisateur (Silex se lance depuis ce dépôt, limites), guide de l'administrateur (services au-dessus du noyau, Ardoise, révisions assemblées), guide du développeur (ce qui existe, Ardoise dans l'assemblage, `cargo fetch`).
- **`docs/README.md`** et **`docs/exigences-entre-projets.md`** : états de Galet, Quartz, Ardoise et du bureau redressés ; le relevé du 2026-12-13 est dit daté et renvoie à la page d'état.
- **Notice de la clé relue**, inchangée : chaque affirmation y est vraie de la 0.25.x.
- **Révisions** : Basalte reste à 0.7.17 et Quartz à 0.16.0 (`67b31a1`, ancêtre de v0.16.1) ; Basalte v0.8.1 et Quartz v0.16.1, publiés, ne sont pas adoptés dans cette version.
- **Éprouvé**, sur l'arbre de ce commit : porte verte ; dix-neuf scénarios en 1360 × 768 sous KVM, en 2560 × 1600 sous KVM, et sans KVM, tous verts ; clé fabriquée, sommes vérifiées, démarrée une fois sous QEMU (menu dans un autre mode, rapport d'écran de l'entrée de diagnostic, bureau en 2560 × 1600, captures regardées). Rien de neuf sur matériel réel : aucune clé postérieure à la 0.22.0 n'y a de résultat rapporté.

## 0.25.1 — 2026-12-15 · « Une CI qui construit Galet »

- **Le travail `assemblage` de la CI échouait en une minute** à son premier passage en ligne (sur `2607002`) : `cargo xtask` construit chaque projet frère hors ligne (`--offline`), et Galet prend des crates de Basalte et de Jaspe par `git` à des révisions figées ; le cache de cargo d'un exécuteur neuf ne les a pas (« can't checkout from … you are in the offline mode »). Sur la machine de développement, ce cache les avait déjà : l'échec n'y paraissait pas. Les révisions demandées sont en ligne (celle de Basalte, `d8e5432`, est un ancêtre de `main` et porte des étiquettes) : rien à réépingler chez Galet.
- **Correctif** : une étape `cargo fetch --locked --manifest-path freres/galet/Cargo.toml` avant les constructions ; la même commande est dite au README pour une machine neuve. Les constructions restent hors ligne.
- **Rejoué hors de la machine habituelle** : les étapes du travail, à la main, dans un dossier neuf avec un `CARGO_HOME` vide (voir le journal de l'assemblage pour ce qui a tourné). Le travail n'est toujours pas vert en ligne au moment de ce commit.
- **Jaspe 0.60.1 (`4b8990a`) adopté**, publié : même code livré que `98fad27` ; la réserve de la 0.25.0 sur Jaspe tombe.
- **0.25.0 redressée** : le passage en 2560 × 1600 et le passage sans KVM ont été joués sur `2607002` et sont verts.

## 0.25.0 — 2026-12-15 · « L'ancien texte reste »

- **Ardoise 0.11.1 (`4cb2ffb`) et Jaspe 0.60.0 (`98fad27`) adoptés** ; Basalte, Galet et Quartz inchangés. **Réserve** : Jaspe `98fad27` n'a que sa porte rapide au moment de ce commit (pas de « PRÊT À PUBLIER » à son journal, révision locale, non publiée).
- **Un enregistrement refusé laisse l'ancien contenu** (demande A-14 servie par Ardoise) : `silex_pilotes::files` écrit par `ardoise_proto::Client::replace` — un brouillon `nom.~sfs` à côté, renommé par-dessus — puis `sync`. La troncature à zéro de la 0.24.0, qui laissait un fichier vide, disparaît. Un dossier est refusé par son nom avant toute écriture ; un chemin de plus de 125 octets est refusé (le brouillon ne tiendrait pas dans un message). Essais de l'hôte contre le vrai serveur d'Ardoise : volume rempli puis écriture refusée, ancien texte relu, aucun brouillon laissé, service mort puis retrouvé.
- **Notes demande avant de perdre un texte** (Jaspe 0.60.0) : fermer la fenêtre ou demander l'arrêt devant un texte modifié pose une question ; l'arrêt est retenu et se redemande. Un enregistrement refusé laisse le document « modifié » et le dit. Le titre de la fenêtre porte le nom du fichier ; une ligne se corrige ; F2 renomme dans Fichiers. Rien à changer côté plateforme.
- **Scénario `notes-question`** : Silex + Maj + Q devant un texte modifié — la question paraît, la machine reste allumée, le bureau ne demande pas l'arrêt ; « Ne pas enregistrer » ferme Notes ; l'arrêt redemandé éteint, demandé une seule fois au noyau.
- **Scénario `notes-plein`** (image d'essai) : un texte enregistré, le volume rempli, une ligne de plus refusée à l'enregistrement (« Pas enregistré. Plus de place. », document toujours « modifié »), la question à la fermeture, puis le fichier rouvert depuis l'explorateur : l'ancien texte, au point près. Dix-neuf scénarios.
- **Image d'essai** : le bureau y est construit avec `essai-plein` (`silex_pilotes::files::FillOnDemand` : créer un dossier `essai-plein` remplit le volume de fichiers de zéros, dossier `0-plein`). Il l'écrit au journal (`bureau: TEST BUILD: bureau essai-plein`) et porte la marque `SILEX-TEST-BUILD` ; `cargo xtask cle` refuse désormais toute image qui porte une marque `TEST-BUILD`.
- **CI** : travail `assemblage` ajouté — projets frères clonés aux révisions épinglées, fmt, clippy (hôte et cible nue), essais de l'hôte, image construite, tous les scénarios sous QEMU sans KVM, clé d'essai et ses sommes ; `target` en cache, 75 minutes au plus ; journaux et captures gardés en cas d'échec. Il échoue tant qu'une révision épinglée n'est pas en ligne. **Jamais joué en ligne au moment de ce commit** : seule l'étape des clones et de `outils/freres.sh` a été essayée, à la main, sur les révisions de la 0.24.0.
- **`LISEZMOI.md` de la clé** : la question de Notes et l'enregistrement refusé.
- **Joué** : porte rapide verte ; les dix-neuf scénarios en 1360 × 768 sous KVM. Le passage en 2560 × 1600 et le passage sans KVM, joués après le commit sur `2607002` : verts.
- **Non prouvé** : rien de cette version n'a tourné sur matériel réel. Le volume reste en mémoire : `sync` n'y rend rien durable, et un service tué perd tout le volume, ancien texte compris ; la promesse ne vaudra pour l'utilisateur que sur un disque. Un brouillon laissé par un service mort en route n'est pas joué sous QEMU ; l'explorateur ne tait pas les noms en `.~sfs`.

## 0.24.0 — 2026-12-15 · « Notes enregistre »

- **Jaspe 0.59.0 (`554eabb`) et Basalte 0.7.17 (`c32e1fd`) adoptés** ; Galet, Quartz et Ardoise inchangés. Jaspe 0.57.0 à 0.59.0 : le bureau suit un écran qui change de taille, l'explorateur dit ce qu'est son volume et relit après la mort du service, Notes ouvre et enregistre un fichier, Matériel nomme les fonctions PCI. Basalte 0.7.17 ne change pas le noyau (une sonde d'essai et un essai sous Miri).
- **Écrire dans un fichier** : `silex_pilotes::files` sert la nouvelle écriture du trait `Files` de Jaspe sur le protocole d'Ardoise — ouverture avec création et troncature, écriture par messages de 256 octets, fermeture. Le trait promet qu'après un refus le fichier est absent, vide ou inchangé : une écriture refusée en route (volume plein) est suivie d'une troncature à zéro, sans quoi le morceau écrit garderait le volume plein. Aucun `sync` n'est demandé : le volume est en mémoire. Essais de l'hôte contre le vrai serveur d'Ardoise : création, remplacement par plus court, plus d'un message, dossier refusé, parent absent, volume plein puis de nouveau utilisable, volume en lecture seule, service mort, aucune poignée gardée.
- **Notes** : Ctrl + S (nom demandé la première fois), Ctrl + Maj + S, Ctrl + O ; Entrée sur un `.txt` dans l'explorateur l'ouvre dans Notes. Ce n'est pas un éditeur : des lignes ajoutées à la fin ou retirées, jamais modifiées.
- **L'explorateur dit son volume** : « Volume en mémoire : rien ne survit à l'arrêt. » en bas de sa fenêtre (`Services::files_note`, demande J-10 servie).
- **Matériel** : fonctions PCI nommées (« Contrôleur SATA, Intel (8086:2922, classe 01.06.01) »), sections sans source « Non disponible ».
- **Scénario `notes`** : une ligne écrite dans Notes agrandie, enregistrée sous `essai.txt`, fenêtre fermée, fichier rouvert depuis l'explorateur : le nom et la ligne sont ceux de l'enregistrement, au point près, et diffèrent d'un document vide. Dix-sept scénarios. `fichiers` passe inchangé (le fichier d'accueil s'ouvre désormais dans Notes).
- **`LISEZMOI.md` de la clé** : comment enregistrer depuis Notes ; la section de l'écran de la 0.23.0 reste en tête.
- **0.23.0 redressée** : le passage en 2560 × 1600 et le passage sans KVM ont été joués sur `e3d6eac` et sont verts.
- **Joué** : porte rapide verte ; les dix-sept scénarios en 1360 × 768 et en 2560 × 1600 sous KVM, et sans KVM, verts. Porte complète de Jaspe verte sur `554eabb` (son journal de porte) ; « PRÊT À PUBLIER » de Basalte sur `c32e1fd`.
- **Non prouvé** : rien de cette version n'a tourné sur matériel réel. Rien n'est écrit sur un disque : le volume reste en mémoire, ce qu'on enregistre est perdu à l'arrêt et à la relance du service. Renommer et supprimer ne sont toujours pas joués sous QEMU ; un volume plein n'est éprouvé que sur l'hôte.

## 0.23.0 — 2026-12-14 · « Une clé pour l'écran »

- **Galet 0.6.0 (`d4b7bcc`) adopté, seul** ; Basalte, Jaspe, Quartz et Ardoise restent aux révisions de la 0.22.0. Le chargeur lit toutes les sorties graphiques que le micrologiciel publie (la 0.5.0 n'ouvrait que la première), écrit à chaque démarrage ce qu'il y voit et ce qu'il en fait (`boot: gop: …`, `boot: mode: asked …, SetMode ok|refused (status …), now …`, `boot: menu: graphical|text (…)`), et un menu graphique manqué faute de mémoire n'emporte plus le mode choisi.
- **Pourquoi cette version** : sur le seul portable essayé, l'écran est resté en 800 × 600 avec la clé 0.22.0, Échap n'ayant pas été pressé. La cause n'est pas connue. Cette clé ne la corrige pas à coup sûr : elle la rend lisible sur une photographie, et donne un moyen de poser le mode à la main.
- **Rapport d'écran** : l'entrée « Silex — diagnostic » décrit toutes les sorties graphiques puis attend une touche, trente secondes au plus (`boot: screen report above; press a key to go on`).
- **Choix manuel du mode** : flèches gauche et droite dans le menu graphique ; un bandeau dit le mode posé (`Écran 2/14 : 640 × 480 — gauche, droite : autre mode ; Entrée : démarrer`) ; Entrée démarre Silex dedans. Échap reste le mode sûr.
- **Scénarios** : `diagnostic` (dernière entrée du menu ; le chargeur attend la touche sans lire le noyau, décrit les deux sorties d'OVMF ; la touche donnée, le bureau démarre et la machine ne redémarre pas dans les treize secondes qui suivent) et `mode-choisi` (flèche droite puis Entrée : menu et bureau en 640 × 480, mode annoncé par `mode chosen by hand in the menu`) ; `bureau` exige les lignes `boot: gop`, `boot: mode` et `boot: menu: graphical`. Seize scénarios. La phrase « at once after a panic » de l'annonce du diagnostic n'est plus prise pour une panique.
- **`LISEZMOI.md` de la clé** : en tête, les deux démarrages à faire et ce qu'il faut photographier (le rapport d'écran ; le menu avec son bandeau au plus grand mode ; le bureau obtenu), et la sortie d'un écran noir (flèche gauche, sinon Échap puis Entrée).
- **Joué** : porte rapide verte ; les seize scénarios en 1360 × 768 sous KVM. Le passage en 2560 × 1600 et le passage sans KVM, pas encore joués au moment du commit, l'ont été ensuite sur `e3d6eac` : verts.
- **Non prouvé** : rien de cette version n'a tourné sur matériel réel. OVMF ne donne pas d'EDID et ses deux sorties offrent les mêmes modes : le choix entre plusieurs sorties, la lecture de la dalle et un refus de `SetMode` ne sont pas éprouvés par l'assemblage (Galet les éprouve sur son banc). Le bandeau du choix manuel n'est écrit que dans le tampon d'image.

## 0.22.1 — 2026-12-14 · « La clé 0.22.0 sur une vraie machine »

Version documentaire : aucun code de l'image ne change (seul le texte du `LISEZMOI.md` de la clé).

- **Essai sur matériel réel de la clé 0.22.0** (une seule machine, un portable du commerce, la même que le 13 décembre ; rapporté par l'utilisateur avec quatre photographies). **Vu** : le bureau s'affiche ; Matériel s'ouvre et défile ; Fichiers crée un dossier et un fichier ; une souris USB donne un pointeur ; le bouton d'arrêt éteint la machine.
- **Ce que Matériel y montre** : seize processeurs logiques ; clavier par les pilotes PS/2 et USB, pointeur par le pilote USB ; deux contrôleurs xHCI confiés au pilote USB ; un contrôleur NVMe et une carte réseau sans pilote ; mémoire, disques, périphériques USB et micrologiciel vides.
- **Écran : 800 × 600, échelle 1.** Le mode natif n'a pas été pris sur cette machine. La cause n'est pas connue ; l'enquête est chez Galet.
- **Pas essayé sur matériel réel** : redémarrage, bureau au clavier seul, mode sûr, branchement à chaud, concentrateur, relance d'un service mort, seconde machine.
- **README, manuel (utilisateur, administrateur, développeur), `LISEZMOI.md` de la clé** : disent ce qui est vu et ce qui ne l'est pas ; les phrases « vu dans une machine virtuelle seulement » sont retirées pour la souris USB, le bouton d'arrêt, Fichiers et Matériel, gardées pour le reste.
- **CHANGELOG 0.22.0 redressé** : le passage en 2560 × 1600 et le passage sans KVM ont été joués sur `2037309` et sont verts.
- **Joué pour cette version** : porte rapide (aucun scénario rejoué : l'image ne change pas hors du texte de la notice).

## 0.22.0 — 2026-12-14 · « Les têtes des frères, et un pilote USB sans racine »

- **Réépinglage sur les têtes commitées** : Basalte 0.7.16 (`aecc9a2` : la minuterie ne panique plus quand des battements sont perdus), Jaspe 0.56.1 (`0917e6c`), Ardoise 0.10.2 (`6152f24`), Quartz 0.16.0 (`67b31a1`) ; Galet 0.5.0 inchangé.
- **Quartz 0.16.0** : `quartz-devmgr`, gestionnaire de périphériques, tient seul les racines du matériel (`caps = [receive, acpi, device-root, dma, irq-root, log]`) ; le pilote xHCI n'en tient plus aucune (`after = [devmgr]`, `caps = [receive, registry:0x1000, log]`) — demande Q-9 servie, avec les limites que Quartz dit (pas d'IOMMU, masque par classe de base, BAR 0 entier, `quartz-inventory` lit encore ACPI et la racine). Réserve du manifeste : 190 Mio.
- **Attente au démarrage** (Q-7, Q-8 servies) : le pilote USB ne dit ce qu'il a trouvé qu'après sa première passe ; le bureau attend qu'un pilote ait quelque chose ou que tous aient parlé. Les huit secondes ne s'écoulent plus que si un pilote reste muet.
- **Joué** : porte verte, les quatorze scénarios en 1360 × 768 sous KVM avant la clé ; puis, sur le même commit, 14 machines en 2560 × 1600 sous KVM et les quatorze scénarios sans KVM, verts (ligne redressée en 0.22.1 : au moment du commit ces deux passages n'avaient pas tourné).
- **Non vérifié** : rien sur matériel réel ; mort du gestionnaire de périphériques non jouée.

## 0.21.0 — 2026-12-14 · « Des fichiers et un inventaire »

- **Jaspe 0.56.0 adopté** (`61ded77`) : deux applications de plus au lanceur, Fichiers et Matériel, pilotables au clavier. Chez Jaspe seule sa porte rapide est verte sur cette révision (pas de porte complète : son journal le dit).
- **Ardoise entre dans l'assemblage** (0.10.1, `ab3e25f`, cinquième copie épinglée ; `outils/freres.sh` pose aussi le Basalte qu'elle épingle) : `ardoised`, service de fichiers en processus isolé, `caps = [receive, log]`, 24 Mio, aucune capacité matérielle. Volume **en mémoire** de 8 Mio formaté à chaque démarrage du service : rien ne survit à l'arrêt ni à une relance. `ext4d` n'est **pas** embarqué (son disque d'essai est dans son binaire).
- **Fichiers** : `silex_pilotes::files::ArdoiseFiles` réalise le trait `Files` de Jaspe sur le client d'`ardoise-proto` (essais écrits d'abord, rouges, puis verts, contre le vrai serveur d'Ardoise sur un volume en mémoire : lister, métadonnées, lire au-delà d'un message, créer, renommer sans remplacer, supprimer, volume en lecture seule, service coupé puis revenu). Aucune poignée gardée d'un appel à l'autre. `Kind::Link` : montré comme un fichier, jamais lu ; `Kind::Other` : sauté ; `read_link` n'est pas appelé. Un nom qui ne serait pas de l'UTF-8 est sauté, sans essai (le volume d'Ardoise refuse d'en porter un).
- **Matériel** : l'inventaire vient de **Quartz** (`quartz-inventory`, « PROTOCOLE INVENTAIRE », `caps = [receive, acpi, device-root, log]`, un processus de plus) pour le processeur, les périphériques PCI et les tables ACPI ; `silex_pilotes::inventory::MachineInventory` y ajoute ce que le bureau sait lui-même : mode de l'écran, échelle, et quel pilote (PS/2, USB) a trouvé le clavier et le pointeur. Mémoire, disques, USB et micrologiciel restent « — » : personne ne les sert.
- **Manifeste** : sections `[inventory]` et `[fs]`, le bureau reçoit `endpoint:fs` et `endpoint:inventory` ; réserve portée de 164 à 189 Mio. `bureau` et `fichiers` joués avec 256 Mio.
- **Scénarios** (quatorze) : `fichiers` (explorateur ouvert au clavier, dossier créé, fichier créé dedans, dossier personnel relu auprès du service identique au point près, fichier d'accueil lu), `materiel` (fenêtre, liste qui défile, ligne `inventory: N lines`), `fichiers-mort` (image d'essai, `ardoised` avec `essai-mort` : il meurt quand l'explorateur lit le fichier `essai-mort`, `init` le relance, le dossier personnel relu est celui du début au point près, un seul échec au journal). Les lignes de Matériel sont lues par moi sur la capture, pas par le scénario.
- **Clé d'essai, README, manuel** : Fichiers et ses touches, le volume en mémoire, Matériel à photographier.
- **Joué** : porte verte ; 23 machines sous KVM en 1360 × 768 et 2560 × 1600 ; les quatorze scénarios une fois **sans KVM** (émulation pure, 1360 × 768, plus 2880 × 1800 et le mode sûr), verts.
- **Non vérifié** : rien sur matériel réel. Écrire dans un fichier n'existe pas côté bureau. Renommer et supprimer ne sont joués que par les essais de l'hôte. L'explorateur ne dit pas lui-même que le volume est en mémoire (seul le fichier d'accueil le dit). `ardoised` abandonné par `init` après cinq morts n'est pas joué.

## 0.20.0 — 2026-12-14 · « Des pilotes qu'on lit sous le noyau livré »

- **Quartz 0.15.0 adopté** (`fe84819`) : demande Q-6 servie. Les pilotes écrivent par leur journal de service (capacité `log`, en dernier dans leurs `caps`) ; le noyau signe chaque ligne du nom de la section du manifeste. La section du pilote xHCI s'appelle donc `[xhci]` (point d'appel `endpoint:xhci`).
- **Basalte 0.7.15 adopté** (`8577566`) : révision qu'épingle Quartz 0.15.0 ; la poignée du tampon d'écran y gagne le droit de transfert, sans effet sur le bureau.
- **Ce qu'on lit de nouveau** sous le noyau livré : `ps2: keyboard ready (set 2)`, `ps2: mouse ready (wheel, 5 buttons)`, `ps2: no controller (…), serving no device`, `xhci: controller at 00:02.0, 8 ports, msi-x`, `xhci: port 5: keyboard`, `xhci: no controller, serving no device`. Depuis la 0.16.0 ces lignes manquaient : sur matériel réel, rien ne disait pourquoi un clavier ne répondait pas.
- **Scénarios** : `bureau`, `sans-ps2`, `usb` exigent les lignes des pilotes ; `mort` attend la seconde `ps2: mouse ready` au lieu d'une pause de quatre secondes, et n'admet qu'un échec au journal, celui du pilote tué.
- **Clé d'essai, README, manuel** : les lignes `xhci:` à photographier.
- **Joué** : porte verte ; 18 machines sous KVM en 1360 × 768 et 2560 × 1600.
- **Non vérifié** : rien sur matériel réel. Le scénario `bureau` ne prouve plus par lui-même que le noyau est le noyau livré (il le prouvait par l'absence des lignes du pilote) : c'est `build.rs` qui ne donne aucune fonctionnalité au noyau. Quartz n'a pas fini sa porte complète sur `fe84819` (relancée chez lui après le redémarrage).

## 0.19.0 — 2026-12-14 · « Clavier et souris USB »

- **Quartz 0.14.0 adopté** (`63d1e4d`, avec la 0.13.0) : `quartz-xhcid`, pilote xHCI en processus isolé, sert claviers et souris USB par le même protocole des entrées que le pilote PS/2. Limites de Quartz : ports du contrôleur seulement (pas de concentrateur), protocole de démarrage (ni tablette ni pavé tactile). Quartz n'a pas encore passé sa porte complète sur cette révision (Miri, mutants, fuzzing long : son journal le dit).
- **Manifeste** : service `usb` (`quartz-xhcid`, `caps = [receive, acpi, device-root, dma, irq-root]`, 2 Mio, relancé 5/30 s) ; le bureau reçoit `endpoint:usb` après `endpoint:ps2`. Ces capacités sont larges : la racine des périphériques n'est pas bornée aux contrôleurs USB (demande Q-9).
- **Bureau à deux pilotes** : un client du protocole et un traducteur par pilote, un bit de notification chacun. Ce qu'ils disent avoir trouvé est combiné par `silex_pilotes::input::Found` (essais écrits d'abord) : un clavier est là dès qu'un pilote en a un ; un pilote muet ne compte plus. Au journal : `bureau: ps2 driver: …`, `bureau: usb driver: …`, puis l'ensemble.
- **Attente au démarrage** : l'énumération USB prend une à deux secondes par périphérique sous QEMU (mesuré : 2,2 s et 4,0 s pour un clavier et une souris) et le protocole ne dit pas quand elle est finie (demande Q-7). Le bureau attend donc qu'un pilote ait quelque chose, huit secondes au plus, bandeau « Silex démarre… » à l'écran ; une machine à clavier PS/2 n'attend pas. Sans rien après ce délai : bandeau « Ni clavier ni souris reconnus (PS/2, USB) ». Un périphérique branché ensuite est servi, mais le bandeau reste (« Clavier ou souris de nouveau en service ») : le bureau de Jaspe ne sait pas reprendre ces lignes (demande J-9).
- **Défaut trouvé en chemin** : la première écriture posait le bandeau dès le « rien » du pilote PS/2, avant que le pilote USB n'ait fini — bureau réduit pour toujours sur une machine à souris USB ; vu par le scénario `usb` (curseur 14 lignes trop haut), corrigé par l'attente ci-dessus.
- **Bandeaux** : « Le pilote PS/2 ne répond pas » et « répond de nouveau » disparaissent ; un pilote muet est écrit au journal (`bureau: ps2 driver silent`) et ne donne un bandeau que s'il ne reste ni clavier ni souris.
- **Scénarios** : `usb` (souris) et `usb-clavier` (clavier seul) sur une machine sans i8042, `qemu-xhci`, clavier et souris USB ; `bureau` et `sans-ps2` jugés sur ce que dit chaque pilote. Onze scénarios.
- **Clé d'essai, README, manuel** : USB et ses limites, les bandeaux, l'attente.
- **Joué** : porte verte ; 18 machines sous KVM en 1360 × 768 et 2560 × 1600 (les onze scénarios, `usb` et `usb-clavier` dans les deux modes).
- **Non vérifié** : rien sur matériel réel (ni contrôleur xHCI réel, ni clavier ou souris USB réels, ni la durée de l'énumération) ; branchement à chaud, débranchement et mort du pilote xHCI ne sont pas joués par l'assemblage (ils le sont dans le banc de Quartz) ; « clavier PS/2 et souris USB ensemble » n'est pas joué.

## 0.18.0 — 2026-12-14 · « Sans souris, et le bureau le dit »

- **Quartz 0.12.0 adopté** (`196109d`) : protocole des entrées en version 2 (demande Q-5). Le pilote dit ce qu'il a trouvé (`Event::Present`), après le « perdu » de tout abonnement et à chaque changement ; il reste en vie sans contrôleur et annonce « rien ». Client et pilote viennent de la même révision (un client de la version 1 est refusé).
- **Le bureau transmet la présence à Jaspe** (`silex_pilotes::input::Translator` : `DeviceEvent::Presence`, clavier puis pointeur ; essai écrit d'abord, rouge à la compilation) : sans souris — le cas du portable essayé —, le panneau écrit « Sans souris » et le pointeur n'est plus dessiné ; ce n'est plus le bureau qui suppose clavier et souris présents quand le pilote répond.
- **Au journal** : `bureau: keyboard and pointer present`, `keyboard present, no pointer`, `pointer present, no keyboard` ou `no keyboard, no pointer`, à chaque changement — la seule trace de ce que le pilote a trouvé sous un noyau livré, où ses propres lignes ne paraissent pas (Q-6).
- **Sans clavier ni souris** : bandeau « Ni clavier ni souris PS/2 (USB pas encore pris en charge). Pour éteindre : bouton d'alimentation maintenu. », le bureau au-dessus. Le bandeau « Le pilote PS/2 ne répond pas » ne sert plus qu'au pilote arrêté.
- **Scénarios** : `bureau` exige `keyboard and pointer present` ; `sans-ps2` exige `no keyboard, no pointer` et le bandeau (le pilote n'est plus abandonné par `init`).
- **Clé d'essai, README, manuel** : ce que dit le panneau sans souris, les deux bandeaux.
- **Non vérifié** : rien sur matériel réel. « Clavier présent, pas de souris » n'est joué nulle part : QEMU ne retire pas la souris de son contrôleur (les deux cas joués sont « tout » et « rien ») ; la traduction est couverte par l'essai de l'hôte.

## 0.17.0 — 2026-12-14 · « La résolution de la dalle, et un bureau à sa taille »

- **Galet 0.5.0 adopté** (`2d45f48`) : avant son menu, le chargeur prend la résolution native de la dalle (EDID), sinon le plus grand mode direct de 32 bits offert, 2880 × 1800 au plus ; Échap dans le menu graphique est le **mode sûr** (mode du micrologiciel remis, menu texte, Silex démarre dans ce mode). Sur le portable essayé, les clés précédentes restaient en 800 × 600, le mode du micrologiciel.
- **Jaspe 0.54.0 adopté** (`c4b549b`) : échelle entière déduite de la hauteur de l'écran (×1 jusqu'à 1439 lignes, ×2 jusqu'à 2159, ×3 au-delà) ; police, icônes, panneau, fenêtres, lanceur et curseur rendus à la taille multipliée. Rien à changer dans `systeme/bureau` (`Look::default()`).
- **Banc : la liste des modes est bornée par la mémoire vidéo.** OVMF ne donne pas d'EDID ; Galet prend donc le plus grand mode de la liste, quel que soit `xres`/`yres` (mesuré : 16 Mio de mémoire vidéo → 2560 × 1600 dans tous les cas). La carte du banc reçoit la plus petite mémoire vidéo qui porte le mode demandé ; les modes obtenus sont 832 × 624 (2 Mio), 1360 × 768 (4, nouveau mode ordinaire à la place de 1280 × 800), 1920 × 1080 (8), 2560 × 1600 (16) et 2880 × 1800 (32). `--mode tous` joue les quatre premiers. 800 × 600, 1024 × 768 et 1280 × 800 ne s'obtiennent plus que par le mode sûr.
- **Scénario `mode-sur`** (le neuvième) : machine à 16 Mio de mémoire vidéo dont le micrologiciel prend 800 × 600 ; Échap puis Entrée dans le menu du chargeur ; le bureau s'affiche en 800 × 600 et le chargeur écrit `firmware mode kept (text menu, safe mode)`. C'est le chemin du portable essayé.
- **Scénarios à l'échelle** : `clavier-seul` et `souris` multiplient distances, zones et bornes par l'échelle ; la souris compte en unités de l'interface. Verts à l'échelle 2 (2560 × 1600).
- **Joué** : porte verte ; `--mode tous` sous KVM, 24 machines (832 × 624, 1360 × 768, 1920 × 1080, 2560 × 1600, plus 2880 × 1800, l'arrêt, le mode sûr et la mort du pilote) ; en émulation pure, six scénarios en 832 × 624 et le mode sûr.
- **Clé d'essai** : `LISEZMOI.md` annonce le changement de résolution, l'agrandissement, la ligne `boot: screen: …` à noter et le mode sûr (Échap, puis Entrée, faisable à l'aveugle).
- **Limite connue** : le bandeau ambre de l'assemblage reste haut de 28 lignes à toute échelle (petit sur un écran dense).
- **Non vérifié** : rien sur matériel réel — ni la lecture de l'EDID d'un vrai micrologiciel, ni le changement de mode sur une vraie dalle, ni le retour par Échap, ni le bureau à l'échelle 2 ou 3 sur un écran dense ; l'échelle 3 n'est jouée nulle part ici (2160 lignes dépassent la limite du chargeur).

## 0.16.0 — 2026-12-13 · « Un noyau livré, et un bouton d'arrêt qui éteint »

- **Basalte 0.7.14 adopté** (`93f9ecf`, avec la 0.7.13 `c017969`) : journal de service dans tout noyau (capacité `log`, demande B-3) et arrêt de la machine par un service (capacité `power`, demande B-5).
- **Noyau livré** : l'image, celle de la clé comme celle des scénarios, porte désormais le noyau sans `debug-syscalls` — plus aucun appel de développement ouvert. Le bureau écrit ses lignes `bureau: …` par `log_write` (une ligne par appel ; repli sur l'appel de développement si le manifeste ne donne pas `log`). Le pilote PS/2 de Quartz 0.11.0 écrit encore par l'appel de développement : ses lignes (`ps2: keyboard ready`, `ps2: no mouse`…) **ne paraissent plus**, ni à l'écran ni sur le port série ; demande Q-6 inscrite.
- **Arrêt** : le bouton d'arrêt du panneau et Silex + Maj + Q éteignent la machine (`system_power`, arrêt ACPI S5), sans confirmation. Si l'appel revient (pas d'arrêt ACPI lisible, ou écriture sans effet), le bureau l'écrit au journal et pose le bandeau « Cette machine ne s'éteint pas à la demande : maintenir le bouton d'alimentation. » — chemin lu, jamais joué : QEMU s'éteint toujours.
- **Manifeste** : `caps = [framebuffer, endpoint:ps2, log, power]` pour le bureau.
- **Scénario `arret`** (le huitième) : Silex + Maj + Q, QEMU finit de lui-même en moins de 15 s, le journal porte `power: off by ACPI S5` au démarrage puis `bureau: power off asked`, sans refus.
- **Scénarios sous noyau livré** : `bureau` n'exige plus les lignes du pilote et refuse d'en voir une (ce serait un noyau de débogage) ; `mort` attend quatre secondes après `init: ps2 exited` au lieu de guetter `ps2: keyboard ready`, et juge sur la frappe et le curseur revenus ; la ligne `screen: handed to init` est devenue `screen: handed to a service`.
- **Clé d'essai, README, manuel** : noyau livré, arrêt par le bureau, quoi faire si la machine ne s'éteint pas.
- **Non fait** : le redémarrage demandé par le bureau (Jaspe n'a que `Request::PowerOff` ; demande J-7) ; une confirmation avant l'arrêt.
- **Non vérifié** : rien de cette version sur matériel réel — ni le noyau livré, ni l'arrêt ACPI. Galet 0.4.4, Jaspe 0.53.1 et Quartz 0.11.0 inchangés ; le pilote PS/2, construit contre le Basalte que Quartz épingle (0.7.6), tourne sous le noyau 0.7.14 dans les scénarios.

## 0.15.0 — 2026-12-13 · « Le premier bureau sur une vraie machine, et le bureau sans souris »

- **Fait nouveau, sur matériel réel** (le même portable, clé d'essai 0.14.3 : Galet 0.4.4, Basalte 0.7.12, Jaspe 0.52.0, Quartz 0.11.0, noyau de débogage) : **le bureau s'affiche**. Écran en 800 × 600 (le mode que le micrologiciel donne), clavier PS/2 qui répond, pas de souris PS/2 ; le lanceur s'ouvre par la touche Silex, Notes se lance, la frappe arrive. Le tampon d'écran rangé par le micrologiciel en mémoire réservée est donc bien confié au bureau sur cette machine (correctif de la 0.14.3, jusque-là vu sous QEMU seulement).
- **Jaspe 0.53.1 adopté** (`5aee03f`, avec la 0.53.0 `1081be6`) : le bureau se conduit au clavier seul. La touche Silex tenue, les flèches déplacent la fenêtre qui a le clavier de 32 points, Maj + flèches la redimensionnent, Entrée l'agrandit, R la réduit, Q la ferme, Maj + Q demande l'arrêt (encore sans effet) ; les touches tenues se répètent (500 ms, puis toutes les 40 ms) par l'échéance de `Platform::wait`, que le processus `bureau` respectait déjà (au plus 200 ms d'attente) ; touches mortes « ^ » et « ¨ » ; une image d'écran qui ne tient pas dans le tas rend une erreur au lieu d'arrêter le processus. Aucun changement de code dans `systeme/bureau`.
- **Scénario `clavier-seul`** (le septième) : aucun événement de souris ; Notes ouvert par le lanceur, trois fois Silex + droite et deux fois Silex + bas, la fenêtre retrouvée au point près 96 points à droite et 64 plus bas, puis Silex + Q, et l'écran redevient au point près celui d'avant la fenêtre (la touche Silex relâchée après un accord n'ouvre donc pas le lanceur). Le bureau lit le clavier en AZERTY : la touche Q est celle que le moniteur de QEMU appelle `a`. Le scénario a été écrit sur la révision adoptée : pas de passage rouge sur l'ancienne ; ses deux premiers essais ont échoué sur ses propres attentes (ancienne place comparée à un bureau où « À propos » avait encore le clavier ; touche `q` américaine), corrigées.
- **Clé d'essai** : `LISEZMOI.md` dit ce qui a été vu sur le portable et donne les raccourcis du bureau sans souris.
- **README et manuel** : ce qui est vu sur matériel réel (menu, noyau, écran en mémoire réservée, bureau en 800 × 600, lanceur, Notes, frappe) et ce qui ne l'est pas (souris et pavé tactile, raccourcis sans souris, mode natif de l'écran, arrêt, noyau livré, relance d'un pilote, tenue dans la durée, seconde machine).
- **Non vérifié** : rien de cette version sur matériel réel — les raccourcis sans souris, la répétition des touches et les touches mortes n'ont été joués que sous QEMU (la répétition et les touches mortes par les essais de Jaspe seulement, aucun scénario d'ici). QEMU ne retire pas la souris de son contrôleur : le scénario démarre avec une souris présente et muette.
- **Banc instable, cause située** : le défaut intermittent des scénarios (« bureau: first frame » absent après 90 s, 3 à 6 machines sur 12 depuis la 0.14.0) est reproduit hors de `xtask` (7 démarrages sur 24). La machine virtuelle n'est pas plantée : elle reste dans le menu de Galet, compte à rebours figé sur « Démarrage dans 3 s », processeur virtuel arrêté par `hlt` dans le micrologiciel, minuterie de l'APIC local armée (périodique, 10 ms), aucune interruption en attente ; elle repart à l'instant où une commande du moniteur (`info registers`, `screendump`) réveille le processeur. C'est donc l'hôte qui ne réveille plus un processeur virtuel arrêté à l'échéance de sa minuterie (APIC émulé par le noyau de l'hôte, KVM). Ni les variables NVRAM (copie fraîche par machine), ni l'image FAT, ni l'ordre de démarrage, ni un parallélisme (une machine à la fois) ne sont en cause. **Correctif** : sous KVM, les machines du banc prennent `kernel-irqchip=split` (APIC local émulé par QEMU) : 0 échec sur 24 démarrages, intercalés avec les 24 du témoin. Non expliqué : pourquoi le noyau de l'hôte perd ce réveil (processeur hybride, cœurs partagés avec d'autres travaux) ; le premier échec de la journée s'arrêtait plus tôt, avant le chargeur, et n'a pas été sondé — même mécanisme supposé, non prouvé.

## 0.14.3 — 2026-12-13 · « Un écran que le micrologiciel réserve »

- **Fait nouveau, sur matériel réel** (même portable, clé 0.14.2, Galet 0.4.4) : le chargeur passe la main et le noyau 0.7.11 démarre en entier pour la première fois (`apic: x2apic, timer 100 Hz`, `smp: 16 cpus online`, `memory: 32193 MiB usable`, `ps2: keyboard ready (set 2)`, `ps2: no mouse`). Le risque noté en 0.14.2 (x2APIC laissé actif) ne s'est pas produit. Le bureau, lui, échoue : `framebuffer: none (not derivable, AccessDenied)`, `bureau: FAILED no screen`, `kernel: init exited (code 0x1)`.
- **Cause** : le micrologiciel range le tampon d'image du GOP (à `0x70800000`) dans de la mémoire qu'il déclare réservée (mémoire prise par le processeur graphique intégré), que la racine des périphériques du noyau exclut ; sous QEMU ce tampon est dans un trou de la carte. Reproduite sous QEMU dans le banc de Basalte, même ligne ; le genre de la plage n'a pas été lu sur la machine.
- **Basalte 0.7.12 adopté** (`1e051e9`) : la plage du tampon annoncé par le chargeur, elle seule, devient dérivable quand aucune de ses pages n'est dans de la mémoire utilisable, du noyau, du chargeur, de l'ACPI ou des services d'exécution ; les autres plages réservées restent refusées. Un refus nomme désormais le genre de la région (`framebuffer: none (not derivable, inside a … region)`), et l'autotest écrit `devices: MCFG ECAM … derivable|refused` pour chaque fenêtre de la MCFG (la ligne `devices: no ECAM derivable` vue sur la machine ne dit pas que l'ECAM est refusée : seulement qu'elle n'est pas dans de la mémoire réservée). Galet (0.4.4), Jaspe et Quartz inchangés ; Galet 0.4.5 et 0.4.6 n'ajoutent qu'une fonctionnalité d'essai pour le banc du noyau et ne sont pas adoptés : le chargeur de la clé reste celui qui a passé la main sur la machine.
- **Clé d'essai** : `LISEZMOI.md` dit ce qui a été vu, quelles lignes photographier si le bureau n'apparaît toujours pas, et que la machine reste alors arrêtée sans redémarrer.
- **Sans souris PS/2** (cas de la machine) : le pilote continue avec le clavier seul (`ps2: no mouse`) et le bureau se pilote au clavier, ce que joue le scénario `clavier` (aucun événement de souris) ; QEMU ne sait pas retirer la souris de son contrôleur i8042, aucun scénario ne démarre donc sans elle.
- **Non vérifié** : rien de cette version sur matériel réel. Le bureau n'y a jamais été vu.

## 0.14.2 — 2026-12-13 · « Sortir du micrologiciel sans type de mémoire à soi »

- **Fait nouveau, sur matériel réel** (portable récent, micrologiciel du
  commerce, clé 0.14.1, entrée de diagnostic) : deux pavés seulement, blanc
  puis jaune ; jamais l'orange, pas de bandeau de refus, écran figé. Le
  micrologiciel ne revient donc pas de `GetMemoryMap` ou
  d'`ExitBootServices`. Le tampon d'image est sous 4 Gio (`0x70800000`), la
  carte mémoire compte 103 puis 116 entrées selon le démarrage. Lancer un
  autre système depuis le menu de Galet échoue aussi sur cette machine
  (symptôme non détaillé). Le noyau n'a jamais été atteint.
- **Révision adoptée** : Galet 0.4.4 (`451c463`, qui contient la 0.4.3
  `c5d467c`). Basalte, Jaspe et Quartz inchangés ; le contrat de démarrage
  ne change pas.
- **Ce que Galet change** : plus aucune allocation d'un type de mémoire
  propre au chargeur (`0x8000_0000` pour le noyau, `0x8000_0001` pour le
  journal préservé, celui-ci posé avant le menu) — tout est
  `EfiLoaderData`, et le chargeur reconnaît ses régions par leur adresse.
  Des micrologiciels du commerce se figent dans `ExitBootServices` devant
  de tels types (tianocore/edk2 nº 13451, rust-osdev/uefi-rs nº 1375) :
  **cause la plus probable des deux symptômes, non prouvée** tant que
  l'essai n'est pas refait sur la machine. Une rangée de petits pavés
  marque chaque appel au micrologiciel pendant la sortie ; le bandeau d'un
  refus est écrit sans la console du micrologiciel ; un autre système qui
  ne démarre pas laisse à l'écran le code UEFI exact et le chemin essayé.
- **Clé d'essai** : `LISEZMOI.md` donne la légende des petits pavés et dit
  quoi relever quand un autre système ne démarre pas.
- **Prochain risque, non couvert** : la ligne `boot: cpu:` de l'essai
  montre `apic 0xfee00d00`, donc un micrologiciel qui laisse **x2APIC
  actif** à l'entrée du noyau. Aucun scénario de l'assemblage ne démarre le
  noyau dans cet état (OVMF ne l'active qu'au-delà de 255 processeurs) : si
  la sortie passe au prochain essai, c'est le premier écart que le noyau
  rencontrera.
- **Vérifié, avec la même réserve que la 0.14.1** : `cargo xtask test`,
  huit passages complets — trois verts (deux sur trois avec Galet 0.4.3,
  un sur cinq avec Galet 0.4.4), chacun des six scénarios vert au moins une
  fois avec la révision adoptée. Les cinq autres s'arrêtent à un scénario
  (« bureau: first frame » absent après 90 s) ; pour quatre d'entre eux le
  journal série a été relu : il s'arrête dans le micrologiciel de la
  machine virtuelle, avant « BdsDxe: loading », le chargeur n'est jamais
  lancé (défaut intermittent antérieur, non expliqué) ; le journal du
  cinquième a été écrasé avant d'être relu. Aucun nouvel essai automatique
  ajouté. Rien n'est prouvé hors de QEMU.

## 0.14.1 — 2026-12-13 · « Des jalons pour situer un gel »

- **Contexte.** Sur un portable réel, la clé 0.14.0 s'arrête comme les
  précédentes : écran figé indéfiniment sur « boot: leaving the firmware,
  starting the kernel », sans une ligne du noyau. Deuxième enquête, **sans
  cause trouvée ni reproduction** : la piste d'un tampon d'image au-dessus
  de 4 Gio est réfutée sous QEMU. Rien n'est corrigé ; l'assemblage prend
  de quoi situer le gel au prochain essai.
- **Révisions adoptées** : Basalte 0.7.11 (`923c9e7`) et Galet 0.4.2
  (`3f729e0`). Le chargeur projette le tampon d'image dans les tables du
  noyau et laisse cinq pavés de couleur en bas à droite de l'écran (blanc,
  jaune, orange, rouge, magenta) ; le noyau peint les siens dès sa première
  instruction (cyan, vert, puis bleu en diagnostic). Le chargeur écrit
  l'adresse du tampon d'image et, en diagnostic, l'état du processeur
  laissé par le micrologiciel (`boot: cpu: …`).
- **Basalte 0.7.10 traversé** : `init` et le bureau lisent le bloc de
  départ de leur Basalte épinglé ; `quartz-ps2d` reste construit contre le
  Basalte de Quartz et démarre (scénarios verts).
- **Clé d'essai** : `LISEZMOI.md` donne la légende des pavés, demande
  l'entrée « diagnostic » et une photo de l'écran entier.
- **Vérifié, avec une réserve** : les six scénarios (`cargo xtask test`)
  sont verts sur deux passages complets ; cinq autres passages s'arrêtent
  à un scénario dont la machine virtuelle n'a jamais lancé le chargeur
  (journal série arrêté dans le micrologiciel, avant « BdsDxe: loading »,
  90 s). Mesuré à part sur le même hôte, 20 s par essai : avec la clé
  0.14.0 inchangée, 4 démarrages sur 12 ne lancent pas le chargeur ; 6 sur
  12 avec la nouvelle. **Défaut intermittent du banc ou de l'hôte,
  antérieur à cette version, non expliqué** ; aucun nouvel essai
  automatique n'est ajouté pour le masquer.
- **Non prouvé** : rien sur matériel réel, pavés compris.

## 0.14.0 — 2026-12-13 · « Un pilote, un processus »

- **Pilote PS/2 sorti du bureau** (écart daté du 2026-12-13 fermé) :
  `init` lance `quartz-ps2d` (Quartz 0.11.0, `5e6d3f1`), seul à tenir les
  ports 0x60 et 0x64 et les lignes 1 et 12 ; le processus `bureau` n'a
  plus que `caps = [framebuffer, endpoint:ps2]`. Il lit les événements
  par le protocole des entrées (`quartz_wire::input::Client`, lien
  recopié de `quartz_rt::InputLink`), réveillé par notification et au
  moins toutes les 200 ms. `silex-pilotes::input` traduit les événements
  du protocole (« perdu » relâche touches et boutons).
- **Mort du pilote** : scénario `mort` — le pilote d'une image d'essai
  (`essai-mort`, `target/silex/esp-mort`, jamais dans la clé) meurt à
  F12, `init` le relance, le bureau reste affiché, se réabonne seul,
  la frappe et la souris répondent de nouveau.
- **Sans contrôleur PS/2** : le pilote échoue cinq fois, `init`
  l'abandonne, l'appel du bureau échoue : bandeau « Le pilote PS/2 ne
  répond pas » et clavier et souris annoncés absents à Jaspe (scénario
  `sans-ps2`). Régression assumée : le protocole ne dit pas ce que le
  pilote a trouvé, donc « pas de souris » n'est plus dit à l'écran
  (demande Q-5 faite à Quartz).
- **Écran** (décision du coordinateur, 2026-12-13) : le compositeur tient
  lui-même la capacité `framebuffer` du tampon hérité du micrologiciel ;
  ce n'est plus un écart. Écrit dans le manifeste et le README.
- **Basalte 0.7.9** (`559e0bc`) : image de démarrage composée par
  `basalte-image` (le code recopié dans `xtask` est retiré) ; tas du
  processus par `basalte_sys::heap::ProcessHeap` (128 Mio au plus,
  `heap.rs` et son `unsafe` retirés). Le bureau couvre maintenant un écran
  de 2880 × 1800 (scénario `grand-ecran`) ; il n'est réduit qu'au-delà de
  3840 × 2160. Contrepartie : le manifeste réserve 164 Mio, il faut
  256 Mio de mémoire (éprouvé ; 160 Mio : `init` refuse de lancer le
  bureau).
- **Jaspe 0.52.0** (`d329ff0`) : « À propos » ouverte au démarrage
  (`Setup::autostart`), attente à échéance, `Presence`, bouton d'arrêt du
  panneau — sans effet, Basalte n'offrant pas l'arrêt à un service.
- Copies épinglées : `outils/freres.sh` pose aussi, pour les services de
  Quartz, le Basalte que Quartz épingle (`basalte.rev`).
- Joué sur cette version : les six scénarios en 1280 × 800 ; `bureau`,
  `clavier`, `souris` et `sans-ps2` en 800 × 600, avec KVM puis en
  émulation pure ; `bureau` avec 256 Mio. Les modes 1024 × 768,
  1920 × 1080 et 2560 × 1600 n'ont pas été rejoués depuis la 0.13.0.
- Non prouvé : matériel réel ; pilote muet puis revenu (bandeau « répond
  de nouveau ») ; `mort` en émulation pure.

## 0.13.0 — 2026-12-13 · « Un bureau qui tient hors de sa machine d'essai »

- **Copies épinglées des dépôts frères** : `outils/freres.sh` tire de
  chaque dépôt frère, par `git archive`, la révision de
  `systeme/epinglage.toml` dans `freres/` (hors git) ; l'assemblage ne
  compile plus que ces copies et `cargo xtask` refuse une copie qui n'est
  pas à sa révision. Cause : un dépôt frère en cours de modification
  faisait échouer la construction (`Cargo.lock` à récrire).
- **Tout mode d'écran** : `--mode <L>x<H>` (répétable, `tous`) ; les
  scénarios `bureau`, `clavier` et `souris` sont verts en 800 × 600,
  1024 × 768, 1280 × 800, 1920 × 1080 et 2560 × 1600. Les positions du
  scénario de la souris se calculent du mode ; un grand déplacement est
  envoyé par pas (la souris PS/2 de QEMU n'en livre qu'une partie d'un
  coup). RGB, BGR et pas plus large que l'écran restent prouvés sur
  l'hôte (`silex-pilotes`), QEMU n'offrant que BGR sans marge.
- **Écran plus grand que le bureau** : une image du bureau est une seule
  allocation et le tas actuel en porte 16 Mio ; au-delà de 2560 × 1600 le
  bureau mourait sans rien dire. Il occupe maintenant le milieu de
  l'écran, sur un fond, et un bandeau le dit (scénario `grand-ecran`,
  2880 × 1800).
- **Sans KVM et avec peu de mémoire** : `--tcg` et `--memoire <Mio>` ;
  scénarios verts en émulation pure (800 × 600 et 1280 × 800) et bureau
  affiché avec 256, 128 et 96 Mio.
- **Le bureau ne reste jamais muet** : fond et bandeau « Silex démarre… »
  dès l'écran projeté ; contrôleur PS/2 absent ou muet (délai borné),
  clavier absent, souris absente, entrées perdues en route : le bureau
  s'affiche et un bandeau ambre de 28 lignes dit ce qui manque
  (`silex_pilotes::notice`, texte dessiné avec la police de Jaspe). À la
  perte des entrées, touches et boutons tenus sont relâchés. Scénario
  `sans-ps2` (QEMU `i8042=off`) ; clavier seul et souris seule prouvés
  sur l'hôte seulement.
- **Clé d'essai** : `cargo xtask cle --out <dossier>` pose les trois
  fichiers de l'ESP, `SHA256SUMS` (relu par `sha256sum -c`) et
  `LISEZMOI.md` (préparer la clé, ce qu'on doit voir, les bandeaux, quoi
  rapporter, comment sortir) sans rien effacer du dossier.
- **Noyau de débogage, dit** : l'ESP et la clé portent un noyau
  `debug-syscalls` ; README, manuel et `LISEZMOI.md` le disent. L'image à
  noyau livré attend un journal pour les services (manque B-3).
- Lecture faite : rien dans `bureau` ni `silex-pilotes` ne manipule
  l'adresse physique du tampon d'écran (objet reçu, projeté à une adresse
  virtuelle fixe) ; un tampon au-dessus de 4 Gio n'y change rien.
- Non prouvé : matériel réel ; clavier seul, souris seule et perte des
  entrées sous QEMU ; mode de cache de la projection du tampon.

## 0.12.0 — 2026-12-13 · « Le premier bureau, sous QEMU »

- **Espace de travail d'assemblage** à la racine (`Cargo.toml`, membres sous
  `systeme/`) : Basalte, Galet, Jaspe et Quartz pris par chemin à côté du
  dépôt, révisions notées dans `systeme/epinglage.toml` (Basalte `27b149e`
  0.7.7, Galet `bad8b3d` 0.4.1, Jaspe `8644510` 0.49.0, Quartz `528009d`
  0.10.0) ; `cargo xtask` prévient quand une tête a bougé. Aucune dépendance
  tierce, aucun code C.
- **Processus `bureau`** (`systeme/bureau`, `no_std`) : reçoit d'`init` le
  tampon d'écran, les ports 0x60 et 0x64 et les lignes 1 et 12
  (`systeme/manifestes/bureau.silex`), projette l'écran, met l'i8042 en
  service par `quartz_ps2::driver::Driver`, attend les deux lignes sur une
  notification et fait tourner `jaspe_bureau::run`. Tas : deux tas de
  `basalte-heap` (32 Mio) sur une région projetée au démarrage. `unsafe`
  limité à l'allocateur global, à l'écriture dans le tampon d'écran et à la
  lecture du bloc de départ.
- **Écart daté (2026-12-13)** à « un pilote = un processus isolé » : le
  pilote PS/2 et l'écran vivent dans le processus du bureau, en attendant
  le protocole d'événements du service PS/2 de Quartz.
- **`silex-pilotes`** (`systeme/pilotes`, `no_std`, sans `unsafe`) : événements
  du pilote PS/2 traduits en événements du bureau (sens vertical retourné,
  un événement par bouton qui change, répétition = appui), image du bureau
  recopiée zone par zone vers un tampon dont la géométrie est vérifiée par
  `quartz-fb` ; 12 tests sur l'hôte.
- **`cargo xtask`** : `build` (Galet, noyau de développement, `init`, bureau,
  image de démarrage composée avec `basalte-bootimg` et `basalte-manifest`,
  ESP), `run` (QEMU q35 + OVMF dans une fenêtre), `capture` (PNG de l'écran),
  `test` ; touches, souris et captures par le moniteur de QEMU ; 17 tests
  sur l'hôte.
- **Trois scénarios**, jugés sur le journal du noyau et sur des captures :
  `bureau` (le bureau est dessiné), `clavier` (la touche Silex ouvre le
  lanceur, Échap le ferme sans laisser un point, Entrée lance Notes, la
  frappe arrive dans son champ, la flèche lance « À propos »), `souris` (le
  curseur suit la souris au point près, un glisser déplace la fenêtre de
  200 × 160 points, un clic la ferme).
- **Non prouvé** : rien sur matériel réel ; noyau de développement
  seulement ; un seul mode d'écran (1280 × 800, BGR) ; pas de Miri ni de
  mutants sur l'assemblage.
- README, manuel (utilisateur et développeur) à jour.

## 0.11.3 — 2026-12-13 · « Quartz publié, le logo au manuel et les états relus »

- **Quartz créé et publié** (`silex-forge/quartz`, **0.6.0**, étiquette `v0.6.0`,
  tête `529ff49`) : le dixième projet porte les **pilotes en espace utilisateur**,
  avec **PS/2 dans son périmètre** (`quartz-ps2`, vérifié contre capture i8042 de
  QEMU). Jalons **Q.1** (`quartz-ps2`, `quartz-pci`, file `quartz-virtio`), **Q.2**
  (`quartz-fb`, `surface-de-sortie.md`) et **Q.5** (transport virtio 1.x sur PCI)
  faits sur l'hôte en logique pure, sans dépendance tierce ni C ; aucun processus
  pilote sur Basalte encore ; 0.7.0 (`quartz-virtio-blk`) en cours dans l'arbre
  de travail. README, table des étapes, index des décisions, exigences et manuel
  mis à jour (« dix projets, et le terminal »).
- **Premier essai sur matériel réel consigné sobrement** (README, exigences,
  manuel utilisateur et administrateur) : le chargeur Galet affiche son menu et
  lance un autre système ; le noyau Basalte, lui, n'a pas encore été vu démarrer
  sur matériel réel au moment de la 0.6.22.
- **Logo validé de Silex repris dans le manuel HTML** : le SVG officiel de la
  charte de Jaspe (`design/logo/silex.svg`) est copié à l'octet près dans
  `docs/manual/silex.svg`, sans retouche, et référencé en en-tête et en icône
  d'onglet des quatre pages du manuel ; ferme l'**incohérence 23**.
- **États relus à la tête committée de chaque dépôt frère** (le 2026-12-13) :
  - **Basalte** `bdbaf10` **0.7.3**, non tagué (dernière étiquette `v0.6.24`) :
    jalons **1.7 (`init`) et 1.9 (pilotes) clos**, **1.8 (plusieurs cœurs)
    commencé** (réveil des cœurs au repos), contrat v11, traces sur le tampon GOP
    au démarrage et sur panique (ferme P1.14), 73 scénarios QEMU ;
  - **Galet** `6024985` **0.4.0**, non tagué (dernière étiquette `v0.3.0` ; 0.4.1
    dans l'arbre de travail) : contrat v11, `\silex\dmesg.log`, entrée « Silex —
    diagnostic », 253 440 octets sous 320 Kio ;
  - **Jaspe** `6c52653` **0.45.0**, non tagué (dernière étiquette `v0.42.0` ;
    0.46.0 dans l'arbre de travail) : contrôle « aucun C » (0.41.1), lanceur
    plein écran en grille et charte § 6.3 réécrite (0.42.0), sélecteur Alt-Tab
    (0.43.0), bouton-logo et `GlobalKeys` (0.44.0), onglets `Tabs` (0.45.0) ;
  - **Géode** `83547e0` **0.5.6**, non tagué (dernière étiquette `v0.5.1` ; 0.5.7
    dans l'arbre de travail) : tous les constats de la relecture de G.3 corrigés,
    contrôle « aucun C » durci (0.5.5), toujours sur `ed25519-dalek` ;
  - **Ardoise** `a4843d4` **0.4.1** (`v0.4.1`) : **jalon A.2 clos** (écriture en
    ligne par copie sur écriture, `rename` remplaçant, lots `apply`, quotas,
    `scrub`, `ardoise-sim` et campagnes de coupures) ;
  - **Obsidienne** `3bc0d96` **0.2.12** (`v0.2.12` ; 0.2.13 dans l'arbre de
    travail) : basculé sur Onyx 0.13.0, jalon O.2 avancé sur l'hôte (tâches 1 à
    8 et 10) ;
  - **Onyx** `aaf71fd` **0.13.0** (`v0.13.0` ; 0.14.0 dans l'arbre de travail) :
    relecture adverse 2 corrigée (0.8.0 à 0.13.0, rupture HKDF en 0.11.0, porte
    « aucun C » étendue), toujours aucun audit publié ;
  - **Pyrite** `8c4ff43` **0.1.1**, non tagué (dernière étiquette `v0.1.0`) et
    **rustty** `fe3fe12` **0.1.0-alpha.199**, inchangés.
- **Incohérences** : **20** (lanceur en grille chez Jaspe), **23** (logo du
  manuel) et **24** (constats I-2 et I-3 de Géode) **fermées** ; **25** (porte
  « aucun C ») **allégée** (faite chez Jaspe et Quartz, absente de Pyrite et
  rustty) ; **1**, **10**, **14** (Galet écrit `\silex\dmesg.log`, GA-B2 reste à
  faire) et **22** relues ; **26 ouverte** (correspondance entre les jalons Q.1 à
  Q.8 / PS/2 de Quartz et les plans 2.1 à 2.7 de Silex).
- Non vérifié : arbres de travail non committés des frères (notés sans être
  comptés), CI distantes, scénario exact de X1 et O-X14 dans Basalte, détail de
  O-X1 à O-X14 chez Obsidienne.

## 0.11.2 — 2026-12-12 · « Les pierres, la palette et les rôles »

- **Décisions de l'utilisateur du 2026-12-11 inscrites** (index des
  décisions, README, table des étapes, manuel) : logos des pierres en
  troisième version validée (« Cette version est bonne (pour le moment !) »),
  palette « piste B » (« ok piste B » : schéma par défaut Galet, accent
  `#65D0DC`, schémas nommés d'après les pierres, clair sur le gris chaud du
  silex, sombre inchangé, icônes d'une seule teinte), rôle sous le nom de
  chaque pierre (« Sous le nom de chaque pierre il faut le nom de ce que
  c'est : exemple Basalte Kernel / Galet Amorceur ... » : Silex Système,
  Basalte Kernel, Galet Amorceur, Jaspe Interface, Pyrite Compilateur, Géode
  Applications, Ardoise Fichiers, Obsidienne Coffre, Onyx Cryptographie,
  Quartz Pilotes, Cornaline Comptes). Le manuel montre le rôle de chaque
  projet.
- **Décisions du contrôleur du 2026-12-11** : nonce des étendues chiffrées
  d'Ardoise **aléatoire, de 24 octets, rangé dans le pointeur** (plan 3.9
  amendé : étendue de 72 octets ; ferme l'incohérence 21) ; coffre
  d'Obsidienne : format « v1 » conservé malgré le changement d'octets de la
  0.2.2, Argon2id plafonné à 256 Mio, 4 passes, 4 voies ; Géode signe en
  classique seul, place post-quantique réservée, bascule sur Onyx à venir.
- **États relus à la tête committée de chaque dépôt frère** : Basalte 0.6.9
  (jalon 1.6 clos en v0.6.6, 1.7 en cours), Galet 0.3.0 (logo de Silex en
  regard de l'entrée, 222 208 octets lus dans son README), Jaspe 0.41.0
  (palette en 0.40.0, rôles en 0.41.0, onze SVG), Géode 0.5.2 (relecture
  indépendante : 3 importants, un seul corrigé à la tête, deux dans l'arbre
  de travail), Ardoise 0.3.1 (format v2 committé), Obsidienne 0.2.3, Onyx
  0.7.1 (aucun audit publié), Pyrite 0.1.1 inchangé.
- **Incohérences** : 6, 11 et 21 fermées ; 1, 10, 16 relues ; 20 et 22
  restent ouvertes ; **23** (logo du manuel), **24** (deux constats de
  relecture de Géode non committés) et **25** (contrôle « aucun C »
  absent de Jaspe, Pyrite, rustty) ouvertes.
- **Porte « aucun C »** relue dépôt par dépôt : présente chez Basalte,
  Galet, Géode, Ardoise, Obsidienne et Onyx ; absente chez Jaspe, Pyrite
  et rustty (NC-1).
- Non vérifié : arbres de travail des frères (non committés), CI distantes,
  exigences d'Obsidienne O-X1 à O-X14 recopiées sans relecture, état de X1
  chez Basalte.

## 0.11.1 — 2026-12-11 · « Exigences relues, Onyx publié »

- **`docs/exigences-entre-projets.md`** relu à la tête committée de chaque
  dépôt : Basalte `1c615e7` 0.6.4 (jalon 1.6 clos en 0.6.0 et relu ; banc
  `ipc-bench` : 1 392 ns, 1 521 ns sur la CI), Galet `1b54c4d` 0.2.0
  (menu graphique par `jaspe-boot`, 212 992 octets, Basalte 0.6.0
  épinglé), Jaspe `22adb7e` 0.38.0 (`jaspe-display`, `jaspe-atlas`,
  `jaspe-boot`, icônes de tête et emplacement du logo de Silex, charte
  § 5.7 « Logos », effets seulement avec carte graphique), Géode `16b39ba`
  0.5.0 (G.3 clos ; conception 0.4.2 : D14 corrigé, D42 à D47, mise à jour
  du système, TLS, `appdata` par `permd`, jalons renumérotés, X15),
  Ardoise `406d598` 0.2.2 (inchangée), Obsidienne `32a19d9` 0.2.0 (O.1
  clos ; Q1 reportée), **Onyx `fe6d7ab` 0.1.0 publié**, Pyrite et rustty
  inchangés. Faits constatés : J-G2, J-G3, J-G7, G-0.2, GÉ-D16, GM-4,
  ONX-0, ONX-1, NC-1 chez Obsidienne et Onyx.
- **Incohérences relues une à une** : fermées — 1 (Galet et Basalte : plus
  aucun écart de protocole), 5 (`appdata` par `permd`), 10 (README de
  Jaspe), 12 (mise à jour du système chez Géode), 13 (ramasse-miettes,
  dans la conception), 15 (TLS) ; toujours ouvertes — 2, 3, 4 (allégée :
  renvois de Silex corrigés à la renumérotation de Géode), 6, 8, 11, 14 ;
  nouvelles — **20** (charte de Jaspe : lanceur en liste, sans grille),
  **21** (nonce dérivé des étendues du plan 3.9 contre la proposition
  d'Onyx d'un nonce aléatoire rangé), **22** (`geode-trust` sur
  `ed25519-dalek` au lieu d'Onyx).
- **Nouvelles exigences** : demande de Galet à Jaspe et de l'utilisateur
  (**GA-L1** : logo de Silex en regard de l'entrée, `BootMenu::with_icons`,
  Jaspe ≥ 0.38.0) ; Jaspe **J-L0** (logos, mécanisme fait), **J-L1**
  (`LauncherGrid`, `AppSwitcher`), J-E1 (effets, fait) ; Géode **GL-1**
  (liste des applications et icônes rastérisées à l'installation), X15
  recopiée ; Silex **SH-1** (touche Silex, `Alt+Tab`, `preview_slot`) ;
  **NC-1** relevée dépôt par dépôt (à faire chez Basalte, Galet, Jaspe,
  Géode, Ardoise, Pyrite, rustty) ; **besoins d'Onyx par client**
  (ONX-0 à ONX-6) alignés sur sa feuille de route (Ed25519 en 0.2.0,
  Ardoise en 0.3.0, comptes en 0.4.0, TLS et SSH plus tard ; chiffrement
  des noms absent).
- Renvois à la renumérotation de Géode corrigés (exigences, plans 3.4, 3.6
  et 3.8) ; CE §4.7 et §8 : Onyx publié, copie des logos chez Jaspe.
- README (états des dépôts, Onyx lié), table « quelle étape vit où » ;
  manuel : accueil (état, Onyx), utilisateur (menu graphique de Galet),
  administrateur (versions des projets), développeur (Onyx, aucun C) ;
  lanceur, Alt-Tab, touche Silex et effets (« avec carte graphique ») déjà
  au manuel depuis 0.11.0.

## 0.11.0 — 2026-12-11 · « Les décisions de l'utilisateur »

Décisions de l'utilisateur du 2026-12-11, citées mot pour mot dans les
documents.

- **« Galet à 320ko et bibli rust... pas de C ! »** : plafond du chargeur
  relevé à **320 Kio** (exception bornée de Galet, CE §2 ; Galet 0.2.0, menu
  dessiné par `jaspe-boot`, pèse **212 992 octets**, vérifié dans son
  dépôt) ; **Rust seulement, aucune dépendance C** nulle part dans le
  système, contrôle automatique de `cargo tree` dans chaque dépôt (CE §4.7,
  anti-objectif renforcé ; exigence NC-1, faite chez Obsidienne). *Tranché
  au versement* : la chaîne de l'hôte (LLVM, QEMU, OVMF) reste hors du
  contrôle.
- **« Les bibli crypto serviront pour tout le système »** : projet
  **Onyx** (`silex-forge/onyx`, neuvième projet, en cours d'extraction
  depuis Obsidienne, pas encore publié), seule couche cryptographique pour
  Obsidienne, les comptes, Géode, Ardoise, TLS et SSH ; README (table des
  projets, dépendances), table « quelle étape vit où », manuel (accueil) ;
  écart CR-1 **reformulé** : porté par Onyx, audit d'Onyx avant toute 1.0,
  vecteurs de référence engendrés hors du dépôt ; plans 3.8 et 3.9 :
  primitives prises par Onyx seulement ; nouvelle section 10 des exigences
  (besoins d'Onyx par client, ONX-0 à ONX-6 : Ed25519 et SIV absents,
  `geode-trust` encore sur `ed25519-dalek`).
- **Logos** (« Dans Galet, il serait bien de mettre le logo de Silex en
  regard de l'entrée » ; « Le logo est un svg, on se sert du même de
  partout ! » ; « fais un svg par minéral ! » ; « Vire les éclats orange.
  Design plus moderne please. Obsidienne en noir ») : un SVG source par
  pierre, rendus dérivés mécaniquement ; règle inscrite (CE §8, LG-1),
  état **en cours** (deuxième version des dessins), aucun fichier intégré.
- **Lanceur, Alt-Tab, touche Silex** (« Dans jaspe, j'aimerai avoir un
  menu des applications comme dans macosx ou gnome… ») : É6 — lanceur
  plein écran à grandes icônes SVG, recherche dès la première frappe,
  sélecteur Alt-Tab (relâcher `Alt` valide, `Échap` annule, usage récent),
  touche Super nommée **touche Silex**, bouton-logo de Jaspe dans le
  panneau ; raccourcis globaux jamais livrés aux applications ; liste et
  icônes par Géode ; aperçus par le compositeur seul ; jalons 6.2, 6.3,
  6.4 et 6.9 complétés (scénario `shell-keys`). *Tranché au versement* :
  icônes d'applications rastérisées à l'installation par un processus sans
  capacité ; aperçus statiques sur processeur, sinon icônes seules.
- **« Attention tous les efx/transparence/flou ne sont là que lorsque l'on
  gère la cg, ce n'est pas la version cpu qui les gère »** : corrigé
  partout — `effets-visuels.md` **réécrit** (rendu sur processeur opaque et
  immédiat, effets seulement avec carte graphique et décrits d'ici là dans
  les interfaces ; budget de 3 ms et tampon de composition en mémoire vive
  retirés ; flou toujours calculé par le compositeur, pour le rendu
  accéléré) ; É6 (en-tête, non-objectifs, §7.10), synthèse du matin (D8,
  I3), audit P1, index des décisions, manuel.
- Pile TLS : Onyx et « pas de C » deviennent des critères éliminatoires du
  dossier de décision (É7 §13 bis).
- Manuel (prévu) : utilisateur — le bureau (touche Silex, lanceur, Alt-Tab)
  et les effets visuels (« avec carte graphique ») ; développeur — étape 6 ;
  accueil — neuf projets, Onyx.

## 0.10.4 — 2026-12-11 · « Les décisions laissées en attente »

Décisions du contrôleur de la fin d'après-midi du 2026-12-11.

- **Principe P2 — aucune pagination sur disque** (CE §2, exigence O-X7
  d'Obsidienne) : ni échange, ni hibernation, ni vidage mémoire d'un
  service `secret` ; la mémoire manquante est refusée par les quotas ; une
  hibernation future devra rouvrir le principe par écrit. Numéro P2
  tranché au versement.
- **`rt::random` refuse sans entropie suffisante**, jamais de repli
  silencieux : service `entropy` (RDRAND/RDSEED, gigue de la minuterie,
  `virtio-rng`, puis TPM, graine persistée réécrite à chaque démarrage)
  qui dit quand il est prêt ; `RandomError::NotReady` sinon. Coût accepté :
  démarrage bloqué sur un matériel sans source, dit à l'écran. *Tranché au
  versement* : une source matérielle est exigée, la gigue et la graine ne
  suffisent pas seules. Plan 3.1 (nouvelle section, preuves sur la machine
  sans `RDRAND`), CE §2 (V14) ; ferme l'incohérence 17 (O-X8).
- **Ressources `vault:fill` et `vault:ssh-sign(<clé>)`** au plan 3.6,
  numéros fixés dès 3.6, `Unavailable` jusqu'à O.5 et O.6 ; ferme
  l'incohérence 19 (O-X5).
- **Écran de panique dans la liste fermée de Basalte** (P1.14) : texte
  seul, minimal, dans le tampon GOP, aucune entrée ; exigence inscrite vers
  Basalte.
- **Coffre renforcé à seconde phrase retenu, facultatif**, avec clé de
  récupération facultative ; la clé de récupération du compte ne le rouvre
  pas (dossier du coffre §4.1, plan 3.8).
- **Pile TLS** : choisie par un dossier de décision écrit à l'ouverture de
  l'étape 7 (É7 §13 bis, GM-S2).
- **Noms de fichiers chiffrés réservés dans le format v2 d'Ardoise**
  (réponse à Q-3.9-1, AR-Q391) ; état réel écrit : rien à la tête committée
  d'Ardoise (`406d598`, 0.2.2), réservation présente dans son arbre de
  travail (0.3.0 non committée : drapeau `ENCRYPTED` d'un dossier, noms de
  48 à 272 octets, SIV, recherche par étiquette). Incohérence 11 tranchée,
  ouverte jusqu'au commit d'Ardoise.
- Index des décisions (`docs/design/README.md` §4) : six lignes ; manuel
  administrateur (prévu) : aléa, mémoire jamais écrite sur disque, écran de
  panique, noms chiffrés, coffre renforcé, pile TLS.

## 0.10.3 — 2026-12-11 · « Obsidienne 0.1.0 et l'écart cryptographique »

- **Obsidienne inscrite avec son état réel** : 0.1.0 publiée (tête
  `4b4ab9e`) — conception (modèle de menace V1 à V22, décisions D1 à D27),
  format v1 spécifié à l'octet, plans O.1 et O.2 détaillés, O.3 à O.7 en
  une page ; aucun code. README, `docs/README.md`, manuel (accueil) et
  table d'état des exigences mis à jour ; « en cours de création » retiré.
- **Exigences d'Obsidienne recopiées** dans `docs/exigences-entre-projets.md`
  (§8.1), avec destinataire, jalon du destinataire, jalon d'Obsidienne et
  état vérifié à la tête de chaque dépôt ; **X1 à X14 renommées O-X1 à
  O-X14**, le préfixe X désignant déjà les interfaces de Géode. Renvois
  ajoutés dans les sections de Basalte (O-X14), Jaspe (O-X11), Géode
  (O-X12) et Ardoise (O-X6) ; O-4 (règle de versions) faite.
- **Jalons du coffre renumérotés** comme chez Obsidienne (O.3 imports et
  TOTP inséré) : renvois de É3, É6, É7, plans 3.8 et 3.9, synthèse de
  l'après-midi et exigences décalés d'un cran ; note en tête du dossier du
  coffre.
- **Écart assumé sur l'audit des crates cryptographiques** (décision du
  contrôleur) : `argon2`, `hkdf`, `sha2`, `zeroize`, `subtle` sans audit
  publié, `chacha20poly1305` audité seulement en 0.3 (NCC Group, 2020) ;
  acceptées en versions épinglées, vecteurs officiels, vérification
  croisée contre les implantations de référence, audit exigé avant toute
  1.0. La règle « crates auditées » de la conception d'ensemble (§4.7,
  anti-objectifs, résumé) est **reformulée honnêtement** — elle n'était
  pas tenue ; même correction dans `design/README.md` §8,
  `comptes-et-connexion.md` §6.1, É3 (`sha2`), É7, découpage de l'étape 3,
  analyse de rustty, plans 3.8 et 3.9 ; exigence CR-1, index des
  décisions, manuel du développeur.
- **Incohérences** : 16 (crates « auditées ») et 18 (jalons du coffre)
  fermées ; 17 (refus de `rt::random` sans entropie matérielle) et 19
  (`vault:fill` absent du plan 3.6) nouvelles.

## 0.10.2 — 2026-12-11 · « Exigences et manuel à jour »

- **`docs/exigences-entre-projets.md`** : état relu à la tête committée de
  chaque dépôt (Basalte `f203177` 0.5.26, Galet `e627090` 0.1.2, Jaspe
  `8363ac9` 0.32.0, Pyrite `8c4ff43` 0.1.1, Géode `e788f0d` 0.4.1, Ardoise
  `406d598` 0.2.2, rustty `fe3fe12`, Obsidienne sans commit) ; faits
  constatés : notifications et interruptions liées, `endpoint_revoke`
  (N15) et `basalte-interleave` (O1) dans Basalte ; J-G1, J-G4 à J-G8
  dans Jaspe (sous-ensemble de démarrage mesuré). **Nouvelles
  exigences** : vers Basalte (K-A6 suivi, banc `irq-latency`), Galet
  (GA-B1 à GA-B3 : `galet-bootctl`, compteur d'essais décrémenté avant de
  lancer, signature et `min_version`), Jaspe (`MaskedText`, surfaces non
  capturables, presse-papiers sensible, avis de confiance), Géode (GM-1 à
  GM-4 : mise à jour du système, TLS obligatoire, magasin complété,
  renumérotation ; GÉ-D14), Ardoise (`ardoise-crypt`, chiffrement des
  noms), **Obsidienne** (nouvelle section : principes décidés, O.1, O.2,
  primitives, versions), Silex et Quartz (K-A1 à K-A5, anneaux dès 2.3,
  clé de service du coffre, `silex-proto-update`, pile TLS,
  `silex-proto-fill`, agent SSH).
- **Incohérences relues une à une** : fermées — code de `fs` (confirmé),
  numérotation de Silex (découplée) ; allégée — versions citées par les
  frères (table de correspondance) ; toujours ouvertes — Galet épinglé à
  Basalte 0.5.16 (aucun commit du protocole depuis), N14 contre E2, X1,
  domaines d'`appdata` chez Géode, réservations d'Ardoise (v2 non
  committé), macros procédurales chez Pyrite, README de Jaspe ;
  nouvelles — noms de fichiers chiffrés, mise à jour du système chez
  Géode, ramasse-miettes D14, Galet qui écrit, TLS.
- **Index des décisions** (`docs/design/README.md` §4) : pilotes hors du
  noyau (propriétaire), anneaux dès la conception, coffre et Obsidienne,
  mise à jour du système par Géode, TLS obligatoire, versions
  découplées, `fs` dans Ardoise ; règle de versions du §1 remplacée.
- **Manuel** (tout marqué **Prévu**) : utilisateur — coffre de mots de
  passe, applications et magasin, mises à jour du système ;
  administrateur — mise à jour du système (A/B, essais, retour, anti-retour,
  approbation, TLS), coffre (`vaultd`, deux couches de chiffrement), pilotes
  tous hors du noyau ; développeur — mots de passe et secrets
  (`vault:fill`, remplissage) ; manuel à 0.10.2.
- README : états des dépôts frères à leur tête committée.

## 0.10.1 — 2026-12-11 · « Les plans manquants de l'étape 3 »

- **Plan 3.8 — connexion en console** (`docs/plans/etape-3/jalon-3.8-connexion-console.md`,
  proposition) : `accountd`, `sessiond` et mode connexion de la console ;
  capacités de chacun, `silex-proto-account` 1.0 en signatures Rust
  (avec `AccountReauth` pour les tickets de réauthentification et
  `AccountService` pour la clé de service et la génération du coffre),
  cœur pur `silex-account-core` (enregistrement, Argon2id calibré, HKDF,
  limitation des essais écrite avant la vérification, Argon2id factice à
  temps égal, politique 15 / 8 caractères, clé de récupération) et
  automate `silex-seat-core` ; SAS sur les codes physiques, tampon fixe
  mis à zéro, approbations d'administrateur ; onze scénarios
  (`login`, `login-delay`, `login-two-users`, `login-sas`,
  `login-no-echo`, `first-boot`, `recovery`, `lock`,
  `admin-approve-text`, `accounts-restart`, `no-entropy`), tests d'abord,
  critères de fin.
- **Plan 3.9 — chiffrement par utilisateur** (`jalon-3.9-chiffrement-utilisateur.md`,
  proposition) : format et cœur dans Ardoise (`ardoise-crypt` :
  étendue authentifiée de 48 octets, nonce dérivé, données associées),
  intégration dans Silex (`FsKeys` : `key_install`, `key_drop` avec
  barrière, `encrypt_domain`, `Locked`), invité à effacement
  cryptographique, domaine du coffre chiffré par `fs` (première couche) ;
  sept scénarios dont `fs-encrypt`, `fs-tamper`, `fs-locked`, `guest`,
  mesure du coût du chiffrement à côté de K-A3. **Question ouverte
  Q-3.9-1** : les noms de fichiers, chiffrés selon la conception des
  comptes, restent en clair dans le format v2 en préparation chez
  Ardoise (arbre de travail, non committé).
- **Plan 3.5 réécrit** : `console` (chemin de confiance, < 2 000 lignes,
  aucune donnée hostile hors des touches et d'une grille copiée puis
  validée) et `vt` (un par session, confiné, `rustty-vt-core`, sert
  `silex-proto-term`) ; grille partagée à génération (`silex-vt-grid`,
  `silex-proto-vt` 1.0 en signatures), SAS reconnue dès 3.5, catalogues
  du système lus par la console depuis `resources` (V8) ; scénarios
  nouveaux `vt-grid-lie`, `vt-crash`, `vt-no-keys-in-prompt`,
  `console-sas`, `locale-lie`.
- En-têtes des plans 3.1 à 3.7 : versions découplées des jalons ; table
  du découpage de l'étape 3 et `docs/README.md` renvoient aux nouveaux
  plans ; CE V4 : plan 3.5 réécrit. Manuel à 0.10.1.

## 0.10.0 — 2026-12-11 · « Pilotes hors du noyau, coffre, mise à jour du système »

- **Trois dossiers versés dans `docs/design/`** avec leur synthèse
  (`exigences-2026-12-11b.md`) : placement des pilotes
  (`placement-des-pilotes.md`), coffre de mots de passe
  (`coffre-de-mots-de-passe.md`), Géode : mise à jour et magasin
  (`geode-mise-a-jour-et-magasin.md`) ; demandes du propriétaire citées
  mot pour mot, statut de chaque partie (décidé ou proposé) en tête.
- **Pilotes hors du noyau — décidé par le propriétaire** après examen du
  dossier (« ok pilotes hors du noyau ») : P1 vaut pour tous les pilotes
  (CE §2), liste fermée inchangée, écran de panique seulement proposé ;
  le dossier reste la justification, chiffres et réserve compris (coût
  d'interruption estimé). Seuils **K-A1 à K-A6** inscrits comme critères
  de mesure : É2 §16, plans 2.3 (mode « pilote seul », scénarios
  `blk-rings` et `blk-solo`), 2.4, 2.7 (K-A4), découpage de l'étape 2,
  É3 (K-A3), É7 (K-A5). **Anneaux partagés et lots dès la conception**
  (décision du contrôleur) : `silex-proto-block` 1.0 gagne `open_rings`,
  `silex-ring` avance de 2.7 à 2.3 ; `silex-proto-net` 1.0 de même.
- **Coffre de mots de passe** (décisions du contrôleur) : `vaultd`, aucune
  application ne lit le coffre, remplissage accordé dans la couche
  système, secret remis une fois et lié à l'identité ou à l'origine, clé
  issue de la session effacée au verrouillage, nouveau mot de passe pour
  révéler, copier ou exporter, presse-papiers coupé par défaut, agent SSH
  en 7.7, clés d'accès plus tard. É6 : presse-papiers sensible (5.7),
  surfaces non capturables (5.8), remplissage `silex-proto-fill` (5.9),
  coffre dans 6.6 ; É3 : domaine `org.silex.vault`, pas de vidage mémoire
  des services `secret`. **Obsidienne**, huitième projet
  (`silex-forge/obsidienne`, en cours de création) : README, table
  « quelle étape vit où », manuel.
- **Géode et la mise à jour du système** (décisions du contrôleur) : A/B
  sur l'ESP en fichiers préalloués, bloc de contrôle à essais lu par
  Galet, confirmation par `init`, retour automatique, anti-retour, dès
  l'étape 3 par clé USB (CE V15, É3 §19) ; magasin complété ; **TLS
  obligatoire** pour Géode : non-objectif d'É7 corrigé, choix de la pile
  TLS auditée en question ouverte (É7 §13 bis) ; défaut du ramasse-miettes
  (D14) à inscrire dans les exigences entre projets.
- **Version de Silex découplée des jalons** (décision du contrôleur) :
  règle remplacée et **table de correspondance** des anciens numéros dans
  CE §5 ; É2 §18, É3 §19, É6 §17, É7 §11, découpages des étapes 2 et 3
  et Q11 des étapes 2 et 3 amendés ; manuel administrateur. **Code de
  `fs` dans Ardoise, intégration dans Silex** : confirmé.
- Tranché au versement (marqué dans les documents) : Galet décrémente le
  compteur d'essais avant de lancer, seule écriture qu'il fait (coût :
  4 Kio par démarrage à l'essai) ; incohérences I13 à I20 relevées.
- Manuel à 0.10.0.

## 0.9.1 — 2026-12-11 · « Les exigences remises à plat »

- **`docs/exigences-entre-projets.md` réécrit** : toutes les exigences
  entre projets (N1 à N20, E1 à E10, K, O, P de l'étape 3, R de rustty,
  A de Pyrite, X de Géode, J et J-G1 à J-G8 de Jaspe, celles d'Ardoise,
  celles des comptes et du principe P1), classées par projet à qui elles
  s'adressent, avec qui demande, le jalon et l'**état réel vérifié à la
  tête committée** de chaque dépôt (Basalte `132f475`, Galet `e627090`,
  Jaspe `ca835e2`, Pyrite `8c4ff43`, Géode `0480a11`, Ardoise `1cea8de`,
  rustty `fe3fe12`) ; dix incohérences encore ouvertes (Galet épinglé à
  Basalte 0.5.16 sans changement du protocole depuis, N14 contre E2, X1,
  versions et ordre de l'étape 3 cités par Géode et Pyrite, domaines
  d'`appdata`, réservations d'Ardoise, code de `fs`, macros
  procédurales, numérotation de Silex, README de Jaspe).
- Constatés en vérifiant : J-V1 (charte sans « définitivement ») et R1
  (licence de rustty) sont **faits** ; Jaspe est à 0.31.0, Ardoise à
  0.2.1 (README mis à jour).
- **Index des décisions** (`docs/design/README.md` §4) : principe P1,
  jalon IOMMU 2.5, Quartz et `silex-spawn` en 2.3, Ardoise et rustty,
  comptes et sessions, chiffrement dans le format v2 d'Ardoise, effets
  visuels, signatures Ed25519 seules chez Géode ; N20 (`IoPort`) ajouté
  aux ajouts au noyau.
- **Table « quelle étape vit où »** : comptes et connexion, principe P1,
  Galet sur Jaspe, Quartz pour le code des pilotes.
- **Manuel** : utilisateur — comptes et connexion, autorisations par
  personne ; administrateur — principe P1, comptes et approbations,
  quotas, chiffrement, services prévus, signatures ; développeur —
  identité (utilisateur, application) et confinement ; tout marqué
  **Prévu** et non construit. Manuel à 0.9.1.

## 0.9.0 — 2026-12-11 · « Les quatre exigences du 2026-12-11 »

- **Documents versés** dans `docs/design/` (relus, chemins de machine
  retirés, abréviations reliées) : synthèse et décisions
  (`exigences-2026-12-11.md`), comptes et connexion
  (`comptes-et-connexion.md`), audit « tout en espace utilisateur »
  (`tout-en-espace-utilisateur.md`), Galet sur Jaspe
  (`galet-sur-jaspe.md`), effets visuels (`effets-visuels.md`). Les
  exigences du propriétaire y sont citées mot pour mot.
- **Décidé le 2026-12-11** : comptes et sessions dans Silex (`accountd`,
  `sessiond`, nom « Cornaline » réservé) ; `Ctrl+Alt+Suppr` exigée avant
  toute saisie de mot de passe, réglable par l'administrateur ; 15
  caractères au moins, 8 avec TPM ou clé matérielle ; pas de
  super-utilisateur (l'administrateur approuve chaque action après une
  nouvelle authentification) ; identité d'un processus = (utilisateur,
  application), domaines de quota créés par `permd` à la première
  exécution par utilisateur ; Galet sur Jaspe sous un plafond de 256 Kio,
  variante la plus complète qui y tient ; « définitivement » retiré de la
  charte, effets prévus pour une version future, calculés par le
  compositeur seul ; signatures Ed25519 seules chez Géode derrière une
  interface hybride (écart provisoire, cible SLH-DSA-SHA2-128s) ; format
  v2 d'Ardoise réservant le chiffrement authentifié par utilisateur.
- **Principe P1** dans la conception d'ensemble (§2) : « tout hors
  Basalte est confiné en espace utilisateur », avec la liste fermée de ce
  que Basalte garde (P1.1 à P1.13), l'exception bornée de Galet et les
  violations à corriger avec leur jalon (DMA sans IOMMU, console à
  scinder en `console` et `vt`, macros procédurales, `sshd`, `power` et
  `IoPort`, `sysupdate`, entropie sans `RDRAND`, `init` qui garde tout).
- **Jalons nouveaux** 3.8 (connexion en console), 3.9 (chiffrement par
  utilisateur), 6.5 (connexion graphique ; anciens 6.5 à 6.8 → 6.6 à
  6.9) ; versions renumérotées dans la conception d'ensemble §5, l'index,
  É3 §19 et É6 §17 (étape 3 : 0.16.0 – 0.24.0 … étape 7 : 0.46.0 –
  0.53.0).
- **Conséquences portées** : non-objectifs d'É3 et d'É6 qui
  contredisaient l'exigence 4 retirés ; É6 : opaque en 1.0 seulement,
  `desktop` relancé par la session, tampon de composition ; É7 7.8 :
  `sshd` ne crée pas la session ; É2 : anti-objectif des ports précisé ;
  CE 4.5 (`init` abandonne ce qu'il a donné), 4.6 (IOMMU), Secure Boot
  (démarrage vérifié préalable au scellement TPM), §8 (comptes) ; plans
  3.1, 3.4, 3.5, 3.6 et 3.7 amendés ; question Q5 de l'étape 3 tranchée.
- **Incohérences I1 à I12** de la synthèse : chacune a sa suite écrite ;
  celles d'un dépôt frère (charte de Jaspe, Géode 5.2 et X14, Ardoise
  5.11) sont inscrites dans `docs/exigences-entre-projets.md`, nouvelle
  section 7.
- README, `docs/README.md`, index des spécifications et manuel à 0.9.0.

## 0.8.0 — 2026-12-11 · « L'étape 3 en jalons »

- **Plans proposés de l'étape 3** versés dans `docs/plans/etape-3/` :
  découpage en jalons et en projets (`00-decoupage.md`) et un plan par
  jalon, 3.1 (`rt` complet, lanceur, bloc de démarrage, `logd`) à 3.7
  (interpréteur, scénario `stage3`), en passant par 3.2 (GPT,
  `blocksvc`), 3.3 et 3.4 (Ardoise en lecture puis en écriture, service
  `fs`), 3.5 (console sur le cœur de rustty, `locale`) et 3.6 (`permd`).
  Statut « proposition », relus : chemins de la machine de travail
  retirés, dépôts `silex-forge/ardoise` et `yrbane/rustty`, liens refaits,
  encadré « où se fait l'étape 3 », bandeau de statut et abréviations dans
  chaque plan.
- **Documents de conception de l'étape 3** versés dans `docs/design/` :
  écarts et incohérences (`etape-3-ecarts.md`, K, O, P, I1 à I30),
  questions (`etape-3-questions.md`), modèle de menace
  (`etape-3-modele-de-menace.md`), état de l'art d'Ardoise
  (`etape-3-ardoise.md`, dont la conception et les plans d'Ardoise font
  désormais foi pour le format et le cœur), inventaire de rustty
  (`etape-3-rustty.md`).
- **Décisions du 2026-12-11 portées** : le système de fichiers est
  Ardoise (l'étape 3 garde l'intégration : service `fs` dans le système,
  `blocksvc`) ; le terminal est rustty (cœur `rustty-vt-core`, pas de
  nouvel émulateur) ; `permd` (3.6) avant l'interpréteur (3.7) ; lots
  atomiques, `rename` qui remplace et création exclusive ajoutés ;
  licence de rustty levée (MIT OR Apache-2.0, R1, Q-T1, I25).
- **Étape 2** : jalon IOMMU **2.5 adopté** (Q1, Q11) — statut mis à jour
  dans le découpage, le plan 2.5, les questions, la conception de
  l'étape 2 (non-objectif retiré, section 18 amendée : 2.5 IOMMU,
  2.6 `virtio-gpu`, 2.7 `virtio-input`) ; versions décalées d'une mineure
  dans la conception d'ensemble §5 et l'index (étape 2 : 0.9.0 – 0.15.0,
  étape 3 : 0.16.0 – 0.22.0…) ; les pilotes auront leur projet,
  **Quartz**, créé à l'ouverture de l'étape ; `silex-spawn` existe dès le
  jalon 2.3 (Q5 tranchée, É3 §19 et exigence A3 amendées).
- **Tranché au versement** : le code du service `fs` est écrit dans
  Ardoise (A.4, A.5), son intégration est celle des jalons 3.3 et 3.4 ;
  les versions d'Ardoise citées par les plans 3.3 et 3.4 sont remplacées
  par les jalons A.4 et A.5 de sa feuille de route ; `silex-rt`,
  `silex-spawn` et `silex-ipc` restent dans Silex, Quartz les consomme.
- Conception de l'étape 3 amendée (en-tête, sections 8, 11 et 19), index
  des spécifications, README, `docs/README.md`, exigences entre projets
  (E1, jalons de `permd` et de l'interpréteur renumérotés) et manuel à
  0.8.0.

## 0.7.1 — 2026-12-11 · « Le README dit vrai »

- **Organisation `silex-forge`** : toutes les adresses `yrbane/<projet>`
  des documents (README, `docs/README.md`, conception d'ensemble, étapes 2,
  4, 5 et 6, index des spécifications, atelier des maquettes, `NOTICE`,
  manuel) deviennent `silex-forge/<projet>` ; les dépôts frères sont
  **publics** (ils étaient dits privés) ; site https://silex-forge.github.io/
  cité.
- **Ardoise**, septième projet (le système de fichiers : format, cœur,
  outil hôte, service `fs` à terme), ajoutée au tableau des projets, à
  l'ordre des étapes (étape 3), aux dépendances, à la table « quelle étape
  vit où » et au manuel.
- **rustty** nommé comme terminal (dépôt `yrbane/rustty`, passé sous
  MIT OR Apache-2.0) : son cœur portable servira la console et le terminal
  de l'étape 3.
- **États réels** relus dans le README et le CHANGELOG de chaque projet à
  sa tête committée : Basalte 0.5.24 (jalon 1.6 en cours, tâches 1 à 4
  faites et relues), Galet 0.1.2 (Basalte lu par HTTPS, épinglé à 0.5.16),
  Jaspe 0.29.2, Pyrite 0.1.1, Géode 0.4.0 (G.1 et G.2 finis), Ardoise
  0.2.0 (A.1 fini), rustty 0.1.0-alpha.199.
- Manuel : page d'accueil (sept projets et le terminal, dépôts publics,
  site), guide du développeur (Ardoise et rustty dans « où contribuer » et
  le chemin vers la première application) ; manuel à 0.7.1.

## 0.7.0 — 2026-12-11 · « L'étape 2 en jalons, les projets en regard »

- **Plans proposés de l'étape 2** versés dans `docs/plans/etape-2/` :
  découpage en jalons (`00-decoupage.md`) et un plan par jalon, 2.1 (MCFG,
  bus PCI, `devmgr`) à 2.7 (`virtio-input`, démonstration de fin
  d'étape), dont un jalon IOMMU (2.5) proposé, à décider (Q1). Écrits le
  2026-12-09 avant le découpage, relus : statut « proposition », crates du
  noyau renommées `basalte-*`, crates propres à l'étape gardées en
  `silex-*`, liens refaits, et un encadré qui dit où se fait quoi (ce qui
  touche le noyau, `init` ou le banc `xtask` se fait dans Basalte).
- **Écarts que les pilotes exigent du noyau** (E1 à E10) :
  `docs/design/etape-2-ecarts-noyau.md`, avec l'ordre recommandé (1.7 :
  E4, E6, E7 ; 1.8 : E2, E9, vérifier E8 ; 2.5 : E1 ; 3.1 : E3).
- **Questions ouvertes de l'étape 2** (Q1 à Q19, recommandation pour
  chacune) : `docs/design/etape-2-questions.md` ; Q11 (numérotation)
  signalée en partie dépassée par le découpage.
- **`docs/exigences-entre-projets.md`** nouveau : ce que chaque projet
  attend des autres (N1 à N19, E1 à E10, exigences A de Pyrite,
  interfaces X de Géode, attentes de Jaspe), avec le jalon où chaque
  exigence doit exister, son état au 2026-12-11, et quatre incohérences
  relevées entre les sources.
- Renvois ajoutés depuis le README, `docs/README.md`, l'index des
  spécifications et la conception de l'étape 6 ; manuel à 0.7.0.

## 0.6.0 — 2026-12-11 · « Silex devient l'assemblage »

Rupture : ce dépôt ne contient plus de code. Depuis le 2026-12-09, Silex est
découpé en projets frères (Basalte, Galet, Jaspe, Pyrite, Géode) ; Silex
devient le projet qui les assemble. Numérotation : 0.6.0, version mineure
en 0.x pour une rupture (SemVer, avant 1.0) ; les versions 0.5.12 et
suivantes de la lignée du noyau sont celles de Basalte, qui a repris le
code à 0.5.11, et ne sont pas reprises ici.

- **Parti dans Basalte** (le noyau), mêmes chemins, crates `silex-*`
  renommées `basalte-*` : `kernel/`, `lib/*` sauf `lib/bootmenu/`, `user/`,
  `xtask/`, `Cargo.toml`, `Cargo.lock`, `.cargo/`, `rust-toolchain.toml`,
  `docs/plans/` (jalons 1.1 à 1.8), `docs/dependencies.md`, le manuel du
  noyau (référence comprise). Preuve : le dépôt Basalte contient la
  révision `03a2c3e` de ce dépôt elle-même (même arbre), et tous ces
  chemins existent encore à sa tête.
- **Parti dans Galet** (le chargeur) : `boot/`, `lib/bootmenu/`,
  `test/testos/` (crates `galet`, `galet-bootmenu`, `galet-testos`).
  Preuve : à la révision de Galet qui porte le message de `03a2c3e`, ces
  arbres et `xtask/` sont identiques ; tous leurs chemins existent à sa tête.
- **Parti dans Jaspe** (boîte à outils graphique et système de design) :
  charte du bureau, jetons, retouches des icônes, polices et icônes
  IconPark (identiques à l'octet, ou au renommage près). Restent ici, faute
  de destination, les outils de dérivation (`construire.py`, `sources.toml`,
  `dimensions.toml`, `capturer.sh`) et les gabarits des maquettes d'origine,
  dont `schemas.html` et `parametres.html` que Jaspe n'a pas refaites ;
  `docs/design/desktop/README.md` le dit.
- **Parti dans Pyrite** : conceptions des étapes 4 et 5 (mises à jour
  là-bas, qui font foi) ; les fichiers d'ici deviennent des renvois.
- **Reste ici et fait foi** : la conception d'ensemble (copie reprise de
  Basalte 0.5.18, crates renommées, `galet-bootmenu` corrigé, en-tête qui
  dit ce qui fait foi où), l'index des décisions transversales, les
  conceptions des étapes 2, 3, 6 (côté système) et 7, avec un en-tête de
  découpage et les noms de crates actuels (`basalte-*`, `galet-*`,
  `jaspe-*`).
- `README.md` refait : ce qu'est Silex, les six projets et leur état au
  2026-12-11, l'ordre des étapes, ce qui marche et ce qui ne marche pas,
  les dépendances entre projets, où est parti le code et son historique.
- `docs/README.md` nouveau : table « quelle étape vit où ».
- Manuel `docs/manual/` refait en manuel **du système** : accueil,
  utilisateur, administrateur, développeur d'applications ; la référence
  du noyau est retirée (dans Basalte), chaque page renvoie au manuel de
  Basalte pour le noyau.
- Intégration continue remplacée : l'ancien workflow construisait un code
  qui n'est plus ici ; le nouveau lance seulement `outils/verifier.py`
  (liens relatifs, ancres HTML, chemins de machine, cohérence de
  `VERSION`, du `CHANGELOG.md`, du `README.md` et du manuel).
- `VERSION` nouveau ; `NOTICE` mis à jour (plus aucune ressource tierce ici).
- Historique : tout ce qui est parti reste lisible par
  `git show 03a2c3e:<chemin>` ; les branches `main`, `jalon-1.4`,
  `jalon-1.5`, `jalon-1.6`, `jaspe-split` et `bureau-hote` sont gardées.

## 0.5.11 — 2026-12-09 · « Plus personne pour répondre »

- Jalon 1.6, tâche 4 : `PeerClosed` cas (b). Quand la dernière poignée `RECEIVE` d'une `Endpoint` est fermée (fermeture, déplacement qui retire le droit, livraison à un mourant, démontage, révocation), ses appelants en file reçoivent `PeerClosed`, un par unité de la liste de travail du démontage : nouvelle liste de congé du cœur (`closing`, lien `E_CLOSE_NEXT`, `E_SIZE` passe à 88), quatrième genre servi tour à tour par `reap`, qui tient l'`Endpoint` jusqu'au dernier appelant. L'appel qui ferme ne congédie personne (travail borné).
- Un `call` sur une `Endpoint` sans détenteur de `RECEIVE` et sans receveur en file échoue aussitôt avec `PeerClosed` (le compte ne remonte jamais) ; un receveur déjà en file dont la poignée a été fermée depuis attend toujours et reçoit l'appel.
- Lignes `timeout: ok` (réception d'échéance 30 ms : `TimedOut` entre 30 et 60 ms, sinon `timeout: FAILED (early|late|result)`) et `peer: closed ok` (serveur enfant de la bande 1, seul détenteur de `RECEIVE`, tué par `process_kill` entre `receive` et `reply` : l'appelant servi et l'appelant en file reçoivent `PeerClosed`, un appel suivant échoue aussitôt, la réponse d'`init` au serveur mort rend `BadState`) dans `boot` et les trois modes `kpti-*`.
- Tests de l'hôte et de Miri : congé par pas (`DESTROY_STEP` + 10 appelants, aucun dans la fermeture, `DESTROY_STEP` par `reap(0, DESTROY_STEP)`), appel refusé ensuite ; receveur en file qui survit à sa poignée ; destruction pendant le congé. Entrelacement aléatoire des messages : la racine cède parfois `RECEIVE`, invariant « appelants sans détenteur de `RECEIVE` ⇒ dans la liste de congé », références de la liste comptées, listes de congé dans l'empreinte du test différentiel ; issues comptées (sur 48 graines : 134 files congédiées, 1 814 appels refusés). Graine de Miri refaite (1566, les trois issues les plus rares au moins une fois).
- Mutations (chacune restaurée), toutes tuées : liste de congé jamais remplie, pas du congé sans réveil, appel non refusé, `reap` qui ignore la liste, mauvais code, liste sans référence (hôte) ; échéance avancée de 20 ms (`timeout: FAILED (early)`), fin d'un fil tué sans libérer son appelant (`peer: FAILED`), congé désactivé (`peer: FAILED`), appel non refusé (`boot` bloqué, délai dépassé) (QEMU).
- Plan du jalon 1.6 amendé (précisions de la tâche 4) ; manuel : guide du développeur (messages, liste de travail), référence (lignes `timeout:`, `peer:`).

## 0.5.10 — 2026-12-09 · « Chemin rapide »

- Jalon 1.6, tâche 3 : chemin rapide des messages (4.3, 6.3). Quand `call` livre à un receveur en attente, ou quand `reply_receive` répond puis va attendre (aucun appel en file, échéance non nulle), le fil réveillé est désigné (`Kernel::wake_direct`) au lieu d'entrer dans la file d'exécution, si l'élection qui suivrait l'élirait de toute façon : processus `Running` (ni pas démarré, ni mourant), groupe de budget non épuisé, bande strictement plus prioritaire que tout fil prêt. Le répartiteur met l'appelant en attente puis bascule vers lui (`Kernel::thread_direct`, `dispatch::switch_thread`), sans file ni élection.
- `switch_thread` est désormais le seul chemin vers un autre fil (élu ou désigné) : résultat d'attente dans le cadre, `CR3` de son espace (PCID, `NOFLUSH`), état étendu (XSAVE), base de `FS`, sélecteurs de données remis à zéro, temps compté à partir de la bascule ; la sortie (`exit_to_user`) fait IBPB et le remplissage du RSB si l'espace change, `verw` et la vue utilisateur de `CR3` selon le mode. Tous les contrôles de l'appel sont faits avant, par le même code que le chemin lent (droits, `info`, tampon déclaré, transfert tout ou rien, bornes Spectre par `IndexClamp`, sceau refusé sur un tampon).
- `reply` seul ne bascule pas (le serveur continue) ; `reply_receive` réveille l'appelant servi juste avant la réception (même ordre de la file qu'avant : `answer` livre, le réveil suit). Le passage direct ne sert ni la roue ni le démontage : le battement suivant les sert.
- Temps de processeur : l'appelant est compté jusqu'à son entrée dans le noyau, le fil désigné à partir de la bascule, à son processus et à son groupe (jamais à l'appelant) ; le noyau entre les deux n'est compté à personne, comme avant une élection.
- Tests de l'hôte (`lib/cap/src/tests/fastpath.rs`, 6 tests) : bascule de `call` puis de `reply_receive` (étiquette, mots), jamais devant un fil prêt de même bande, devant un fil d'une bande moins prioritaire, jamais vers un groupe épuisé ni un processus mourant, `reply_receive` qui trouve un appel en file et `reply` passent par la file, rien sans chemin rapide. Test différentiel `the_fast_path_leaves_every_state_as_the_slow_path_does` : l'entrelacement aléatoire des messages, le fil qui attend remplacé aussitôt comme par le répartiteur, joué sans puis avec passage direct (16 graines de 1 500 pas, 385 passages directs) : empreinte identique après chaque pas (mémoire simulée entière, files, roues, horloges, listes du démontage, fil courant) et mêmes issues ; sous Miri, graine 15, 100 pas, nouvelle étape `miri-cap-fastpath`. `SimMachine::digest` (`silex-slab`, simulation).
- Ligne `multi: 3 receivers served 30 calls` (`boot`, `kpti-*`) : trois fils receveurs d'un enfant, tous en attente avant le premier appel (sentinelle de la bande 1) ; six appels d'`init` seul tournent entre les trois receveurs (période trois, ordre d'arrivée, N19) ; puis trois fils d'`init`, huit appels chacun, chaque réponse renvoie le mot de son appelant ; trois appels d'arrêt rendent le compte de chaque receveur (somme 30, chacun au moins un). `message_child` crée plusieurs fils (pile et tampon par fil).
- Mesure provisoire (KVM, `bench_min` : minimum de 10 séries de 1 000 appels de 8 octets, `init` et un enfant en `reply_receive`, scénarios `bench-*` modifiés localement, non gardés ; la tâche 7 fait la mesure officielle) : chemin rapide 1 204 à 1 225 ns sans tables isolées, 1 519 à 1 578 ns avec ; chemin lent 1 519 et 1 851 ns.
- Mutations (chacune restaurée) : bande égale admise, groupe épuisé ou processus mourant ignorés, réception de `reply_receive` mal prédite, résultat ou étiquette du fil désigné non écrits → tests de l'hôte en échec ; désigné ignoré par le répartiteur → `boot` échoue (`ping: FAILED (never ended)`) ; receveurs servis du plus récent → `multi: FAILED (receivers not served in arrival order)`. Équivalente : retrait de la roue dans `wake_direct` (déjà fait par `leave_endpoint` ; un appelant en attente de réponse n'a pas d'échéance).
- Plan du jalon 1.6 amendé : condition de bande stricte, `reply` seul sans bascule, roue et démontage au battement, comptabilité du temps, forme de `multi:`. Manuel : guide du développeur (chemin rapide), référence (`multi:`).

## 0.5.9 — 2026-12-09 · « Preuves des sorties d'attente »

- Relecture de la tâche 2 du jalon 1.6, trois points.
- Contrôle de la réception refaite (`retry_check` d'`init`) rendu déterministe : `init` ne fait plus que des réceptions sans attente (`receive(ep, 0)`) répétées jusqu'à l'appel, bornées par une échéance de 2 s ; tout message reçu l'est donc d'un appel en file (livré au fil courant), quel que soit le moment où un battement interrompt l'appelant. Le second appel porte une poignée fermée d'avance ; chaque réception d'`init` doit rendre `WouldBlock` jusqu'à ce que l'appelant note `InvalidHandle`. Plus aucune hypothèse « aucun battement entre le signal et `syscall` » (le drapeau `RETRY_CALLING` est retiré).
- Entrelacement aléatoire des messages : la mutation « un receveur à échéance tué reste dans la roue » survivait parce que l'événement n'était jamais produit, l'invariant était juste. Le démontage par battements (64 unités par battement, morts nombreuses en file) atteignait les fils d'un processus tué bien après leurs échéances courtes (1 à 4 battements) : ils sortaient toujours de la roue par l'échéance, ou par une livraison ou une destruction (chemins qui passent par `wake_with`, qui retire aussi de la roue). Désormais un `process_kill` sur deux est démonté aussitôt, sans battement, et l'issue « receveur à échéance sorti de la roue par sa mort » est comptée et exigée (48 fois sur l'hôte, une fois sous Miri, graine 54 toujours la seule des graines 1 à 80) ; la mutation fait échouer le test.
- Deux lignes de plus dans `boot` et les trois modes `kpti-*` : `death: server died holding 1 call (peer closed), 2 queued calls kept` (un serveur enfant de la bande 1 reçoit l'appel le plus ancien de trois fils d'`init` puis sort sans répondre : `PeerClosed` pour lui, les deux autres restent en file et `init` les sert) et `destroy: 2 queued callers closed, 2 queued receivers refused` (deux `Endpoint` détruites avec deux appelants en file, `PeerClosed`, et deux receveurs en file, `InvalidHandle`). Ordre garanti sans hypothèse sur les battements : un enfant de la bande 1 n'est élu que quand aucun fil d'`init` (bande 0) n'est prêt.
- `init` de test : `message_child` prend la bande de l'enfant (`ChildRun`) ; fils de travail d'`init` (`worker`, `worker_end`, tampon et pile par place).
- `xtask` : un texte interdit cite la ligne qui le porte (`texte interdit présent : « FAILED » (ligne « death: FAILED »)`), pour savoir quelle vérification a échoué ; manuel (référence, administrateur) à jour.
- Mutations (chacune restaurée) : registres du message reçu par le fil courant non écrits → `boot` échoue (`ping: retried receive (queued call) FAILED` sans `death:`, `death: FAILED` avec) ; reprise sur `syscall` retirée → `ping: retried receive (receive) FAILED` ; fin d'un fil serveur sans `PeerClosed` → `death: FAILED` ; congé d'un appelant par la destruction avec `InvalidHandle` → `destroy: FAILED` ; `leave_endpoint` qui laisse le fil dans la roue → entrelacement aléatoire en échec (hôte et graine de Miri).
- Hypothèse mono-cœur nouvelle (jalon 1.8) : `death:` et `destroy:` ordonnent par les bandes (un enfant de la bande 1 ne tourne pas tant qu'un fil d'`init` est prêt).
- Plan du jalon 1.6 : lignes `death:` et `destroy:` ajoutées à la sortie attendue.

## 0.5.8 — 2026-12-09 · « Appel, réception, réponse »

- Jalon 1.6, tâche 2 : `call` (42), `receive` (43), `reply` (44), `reply_receive` (45) servis par le noyau (`silex_cap::message`, logique de `silex-msg`) ; `endpoint_revoke` reste `NotSupported` (tâche 6).
- Files d'une `Endpoint` (`E_CALLERS`, `E_RECEIVING`) : appelants et receveurs dans l'ordre d'arrivée, jamais les deux non vides ; chaque fil en file tient l'`Endpoint`. Un appelant en file garde son message dans les registres de son cadre et dans son tampon ; la livraison copie les octets de tampon à tampon par la projection physique (le dernier mot partiel garde les octets du receveur), écrit le mot `info` livré et les quatre mots, rend l'étiquette de la poignée `SEND` en `rdi`.
- Emplacement de réponse par fil (`T_REPLY`, `T_SERVER`, N19) : `reply` vise le dernier appel reçu (`BadState` sinon) ; une nouvelle réception libère l'appel tenu avec `PeerClosed` ; `reply_receive` saute la réponse s'il ne tient aucun appel et lit son échéance à l'octet 280 du tampon si `info` porte `DEADLINE` ; `call` et `reply` refusent `DEADLINE`.
- Transfert de poignées tout ou rien : poignées de l'émetteur (introuvable, deux fois, sans `TRANSFER`, masque invalide ou qui ajoute un droit, processus jamais démarré → `BadState` comme `process_grant`, objet au plus grand nombre de poignées → `TableFull`), puis place et quota du receveur (page de cases prise à son compte avant tout changement) ; les poignées quittent l'émetteur, arrivent réduites avec leur étiquette, inscrites aux octets 256 à 271 du tampon. Nombre de poignées et longueur masqués (`IndexClamp`). Un appel en file qui ne peut plus être livré est réveillé seul avec l'erreur et la réception refaite (le fil reprend sur son `syscall` : une tentative par entrée).
- Sorties d'attente, par un seul chemin (`unwait`) : échéance de `receive` (roue de `wait`), mort ou fin d'un fil en file, mort d'un appelant qui attend sa réponse (emplacement du serveur vidé), fin du fil serveur (`PeerClosed` à l'appelant), `object_destroy` d'une `Endpoint` (fils en file congédiés par la révocation bornée, une unité de `DESTROY_STEP` chacun : appelants `PeerClosed`, receveurs `InvalidHandle`). Un receveur mourant ne reçoit rien (poignées consommées, aucun octet). Un appelant réveillé dans un groupe épuisé est mis de côté avec sa réponse.
- Une `Memory` qui sert de tampon de messages à un fil ne peut plus être scellée (`Busy`, compteur `M_BUFFERS`) : le noyau écrit ce tampon par la projection physique, que le sceau rend en lecture seule.
- `silex-sys` : `call`, `receive`, `reply`, `reply_receive`, `Message`. `init` de test : `ping` et `pong`, deux points d'entrée de son image lancés dans deux enfants où ses segments sont projetés aux mêmes adresses (lecture seule et texte partagés, scellés ; données copiées pour chacun) : lignes `ping: sending 1`, `pong: received 1, replying 2`, `ping: received 2`, `transfer: 4 handles moved, rights reduced`, exigées par `boot` et `kpti-*` ; puis un fil d'`init` appelle en file (son message rendu par `receive` au fil courant, réponse reçue), rappelle avec une poignée qu'`init` ferme : `receive(ep, 0)` le réveille avec `InvalidHandle`, est refait et rend `WouldBlock`.
- Tests de l'hôte et de Miri (`lib/cap/src/tests/messages.rs`, 21 tests) dont un entrelacement aléatoire (48 graines de 2 000 pas ; sous Miri une séquence de 1 200 pas, étape `miri-cap-exchange`) : appels avec ou sans poignée, réceptions sans attente, sans ou avec échéance, réponses, `reply_receive`, battements, fins de fil ou de processus, `process_kill`, poignées fermées pendant qu'un appel attend, destructions d'`Endpoint`, nouveaux fils et enfants ; invariants des files, des emplacements de réponse, de la roue et des références après chaque pas ; chaque issue au moins six fois.
- Mutations (chacune restaurée) : 27 de `silex-cap` tuées par les tests de l'hôte — `call` qui accepte `DEADLINE`, longueur ou nombre de poignées sans masque, poignée d'un processus jamais démarré acceptée, fin du serveur sans `PeerClosed`, `unwait` qui ignore la file ou l'attente de réponse, destruction sans congé des fils en file (le démontage ne finit jamais), congé non borné, sceau malgré un tampon, tampon jamais décompté, dernier mot partiel écrasé, échec de livraison rendu au receveur au lieu de la réception refaite, `Endpoint` non relâchée, page de cases gratuite, octets copiés à un mourant, poignées gardées chez l'émetteur, droits non réduits, étiquette perdue, réponse qui ne vide pas `T_SERVER`, appelant précédent jamais libéré, échéance du tampon ignorée, réception sans tampon, `reply` sans appel tenu acceptée, receveur servi du dernier arrivé, étiquette de l'appel perdue, receveur livré laissé dans la roue (survivante d'abord : tuée par le test ajouté `a_receiver_killed_before_its_deadline_leaves_the_wheel`). Une survivante équivalente retirée du code : la libération de l'appel tenu avant une livraison, que `hold_call` fait déjà. 6 mutations du noyau et de `silex-cap` tuées par `boot` : réception refaite sans reprise sur `syscall`, registres d'un message reçu par le fil courant non écrits (survivante d'abord : `init` exerce désormais un appel en file rendu par `receive`), mots de `reply` décalés, poignées gardées chez l'émetteur, octets non copiés, droits non réduits.
- Hypothèses mono-cœur nouvelles (jalon 1.8) : fils congédiés par la révocation et appelant libéré par la fin d'un fil mis en file du cœur 0. Fait écrit de mémoire : l'instruction `syscall` fait deux octets (`0F 05`).
- Plan du jalon 1.6 : précisions de la tâche 2 ; échéances et `PeerClosed` (a) et (c) faits ici, la tâche 4 garde (b) et ses lignes. Guide du développeur (messages, appels servis), référence (lignes).

## 0.5.7 — 2026-12-09 · « Copie vers l'utilisateur retirée, ping et pong décidés »

- Jalon 1.6, deux décisions consignées dans le plan avant la tâche 2.
- `usercopy::copy_to_user` retirée (YAGNI) : aucun appel n'écrit dans la mémoire d'un processus par ses adresses virtuelles (les résultats partent en registres ; `receive` et `reply` écriront le tampon de messages par la projection physique de sa page, prise à la déclaration). Son seul appelant était l'autotest de l'anneau 3 : ses deux contrôles (écriture de la pile, écriture refusée de la page de code) disparaissent, le second appel vérifie désormais le mot poussé puis dépilé ; `copy` se réduit à `copy_from_user`. Mention « à prouver au jalon 1.6 » retirée du plan 1.5, du plan 1.6 et de la conception ; manuel à jour.
- `ping` et `pong` ne sont pas des programmes ELF séparés à ce jalon : deux points d'entrée de l'image d'`init`, lancés dans des processus enfants distincts où le texte d'`init` est projeté, scellé (même mécanisme que les sondes du jalon 1.5) ; les programmes séparés viennent au jalon 1.7 avec le chargeur en espace utilisateur.
- Mutation : second appel de l'autotest qui attend un autre mot → `boot` échoue (`entry: ring-3 self-test failed: second syscall frame`).

## 0.5.6 — 2026-12-09 · « Logique des messages »

- Jalon 1.6, tâche 1 : nouvelle crate `silex-msg` (`lib/msg`, `no_std`, sans `unsafe`), logique des messages sans matériel, pas encore employée par le noyau.
- `Info::parse` : mot `info` validé (longueur ≤ 256, poignées ≤ 4, `DEADLINE`, étiquette en bits 16 à 47) ; tout autre bit, `NOTIFICATION` compris (sortie seulement) → `InvalidArgument` ; `Info::delivered`, `NOTIFICATION_INFO`.
- Tampon de messages : `Outgoing::read` (poignées et masques, copiés une fois), `buffer_deadline`, `write_installed` (poignées installées, cases restantes à 0).
- `Queue`, `Queues` : appelants et receveurs d'une `Endpoint`, dans l'ordre d'arrivée (N19), doublement chaînés par `QueueLinks` (un fil sort en O(1) à sa mort ou à son échéance) ; jamais les deux files non vides.
- `ReplySlot` : un emplacement de réponse par fil ; une seconde réception rend l'appelant précédent (à réveiller avec `PeerClosed`) ; `reply` sur un emplacement vide → `BadState`.
- `plan_transfer` : transfert tout ou rien, vérifié avant tout changement ; poignée introuvable (ou processus jamais démarré, rendu par la recherche du noyau), poignée deux fois (`InvalidArgument`), sans `TRANSFER` ou masque qui ajoute un droit (`AccessDenied`), puis place et quota du receveur (`TableFull`, `QuotaExceeded`) ; `reduced`.
- `revoked` (filtre de `endpoint_revoke` : `SEND` sans `RECEIVE` ni `MANAGE`, étiquette filtrée) ; `pending` (notification liée avant les appels).
- Tests de l'hôte et de Miri (11, dont un test aléatoire des files contre deux files de référence ; chaque cause d'échec d'un transfert laisse les deux tables identiques). 20 mutations, toutes tuées.
- Plan du jalon 1.6 : précisions de la tâche 1 (poignée deux fois, masque invalide, ordre des contrôles, contrôle « jamais démarré » fourni par le noyau). README, guide du développeur (crate).

## 0.5.5 — 2026-12-09 · « Deux tests renforcés »

- Nouveau scénario `dist-checks` : noyau de `dist`, `init` de `dist` compilé avec la fonctionnalité `exit-after-checks` (fin en code 0 juste après ses vérifications ; il porte alors la marque de test et n'entre jamais dans l'archive). Il interdit `kernel: idle, every thread waiting without deadline` : la ligne écrite pendant l'attente de 20 ms des vérifications (une échéance inscrite) le fait échouer, ce que `dist-boot` ne voyait pas (la ligne ne vient qu'une fois). `xtask` : `KernelImage::DistChecks`, `build_dist_checks_image`, `build_image` avec des fonctionnalités.
- Test aléatoire d'entrelacement des notifications, mode « foule » (`random_interleavings_with_a_crowd_keep_held_bits_moving_to_live_waiters`) : le premier enfant reçoit des lots de 16 fils qui attendent aussitôt la même notification (un sur deux à échéance), jusqu'à `SIGNAL_SKIP` + 16 ; tué seulement au-delà de `SIGNAL_SKIP` fils, un fil vivant de la racine attendant derrière lui, puis un signal avant son démontage et, une fois sur deux, le démontage servi au même battement jusqu'à sa fin. Les invariants admettent des bits gardés devant un vivant tant que le fil en tête est d'un mourant ; le test exige au moins six signaux bornés et six pas avec des bits gardés (une séquence sous Miri, étape `miri-cap-crowd`). Le test sans foule vérifie qu'il n'atteint jamais la borne.
- Mutations : ligne de repos écrite malgré une échéance → `dist-checks` échoue (« texte interdit présent ») ; échu réveillé deux fois (contrôle `TS_WAITING` ôté de `thread_tick`) → accès hors trame ; bits gardés non repassés par `unwait` → « bits … en attente alors qu'un fil vivant attend ». Toutes tuées par les nouveaux tests ; aucune ne l'était par les anciens.
- Plan du jalon 1.6 : numérotation des versions amendée (un patch par commit, 0.6.0 à la tâche 8). Documentation : guide du développeur (scénario, test), guide de l'administrateur (nombre de scénarios), README, conception.

## 0.5.4 — 2026-12-09 · « Entrelacements des notifications »

- Test aléatoire d'entrelacement des notifications (`random_interleavings_keep_notifications_waits_and_the_wheel_consistent`) : racine et trois enfants (un enfant mort remplacé), jusqu'à trois fils chacun, deux notifications ; élections, `wait` sans attendre, sans ou avec échéance, `notify`, battements (échéances et démontage), cession, fins de fils et de processus, `process_kill`, fermetures de poignées, nouveaux fils. Invariants après chaque pas : aucun fil dans deux listes, liens et queues cohérents, roue égale aux attentes à échéance, aucun bit en attente tant qu'un fil vivant attend, aucun fil d'un mourant réveillé avec des bits, aucun fil fini deux fois.
- Couverture vérifiée par le test : 64 graines de 2 000 pas sur l'hôte (4 386 attentes, 2 836 réveils, 872 échéances servies, 1 058 fins avec des fils en attente, un pas sur trois avec une attente) ; sous Miri, deux séquences de 300 pas (étape dédiée `miri-cap-interleave`) choisies pour exercer chaque issue au moins six fois. Aucun défaut trouvé.
- Mutations : bits donnés à un fil d'un mourant, roue non quittée, bits présents ignorés par `wait`, queue de l'attente non réparée : tuées par le test. Échu réveillé deux fois et bits gardés non repassés : hors de sa portée (plus de `SIGNAL_SKIP` fils de mourants devant un vivant), tuées par les tests ciblés de 0.4.72.
- `silex_sched::Wheel::head` : premier fil d'une case, pour parcourir la roue.
- Documentation : guide du développeur (propriétés aléatoires), conception (écart corrigé).

## 0.5.3 — 2026-12-09 · « object_destroy borné »

- `object_destroy` ne vide plus toutes les poignées de l'objet en un appel : au plus `DESTROY_STEP` (64). L'objet est marqué `FLAG_REVOKING` : aucune de ses poignées n'est plus trouvée (`InvalidHandle` dans toutes les tables) dès le retour de l'appel, et il n'entre pas dans la liste d'attente. Le reste passe par une nouvelle liste de la liste de travail du démontage (`revoking`, chaînée par `PENDING`), une poignée par unité, servie tour à tour avec les mémoires mortes et les processus mourants (`reap_turn` remplace `reap_memory_turn`). La dernière poignée vidée, la fin de l'objet entre dans la liste d'attente (elle tient lieu des fins sautées pendant la révocation). Un processus détruit est tué aussitôt, comme avant.
- Mesure des coûts (`quota-exhaust`) : la destruction compte l'appel et la liste de travail qui vide le reste (sans elle, les 937 cases encore prises manquaient au tour suivant : `panic: caps: cost: lookup failed`) ; toujours 3 ns par poignée sous KVM.
- Le démontage d'un fil garde `close_all` : une poignée de fil ne porte que `READ` et n'est jamais copiée, une seule au plus.
- Tests de l'hôte et Miri (étapes dédiées `miri-cap-destroy` et `miri-cap-revoke`) : objet tenu par 2 × 64 + 11 poignées dans deux tables, détenteur tué à mi-révocation ; processus détruit parmi 1024 poignées dont le démontage finit avant la révocation, tenu par une référence du noyau. Mutations : appel non borné, poignées en révocation encore trouvées, fin non remise en attente après la révocation (`maybe_dead` au lieu de `schedule`) : tuées ; liste d'attente ouverte aux objets en révocation : tuée par deux tests existants.
- Documentation : référence (`object_destroy`), guide du développeur (figure 7), conception (coûts, écart corrigé), plans des jalons 1.5 et 1.6 (le point n'est plus renvoyé).

## 0.5.2 — 2026-12-09 · « Démarrage sous 100 ms »

- Contrôle de démarrage de la minuterie à 1 kHz (`silex_apic::CHECK_HZ`) : dix battements au compte tiré du même étalonnage que celui du battement (dix fois plus petit), 10 ms attendues, jugés en µs entre 8 000 et 15 000 (mêmes tolérances relatives que les 80 à 150 ms d'avant), jusqu'à 20 fenêtres (5 avant) ; puis `timer::arm` réarme la minuterie à 100 Hz. Ligne `timer: 10 ticks at 1000 Hz in <n> us`. Étalonnage inchangé.
- Mesures (5 lancements sous KVM, 3 sans) : `user: init entered at` 144–145 ms → 55–56 ms sous KVM, 173–174 ms → 83–84 ms sans KVM. Précision de l'étalonnage inchangée : 62,514–62,523 MHz avant, 62,515–62,522 MHz après, pour 62,5 MHz attendus (KVM) ; fenêtre de contrôle 10 003–10 272 µs.
- Bancs (`bench`, `bench-kpti`, `bench-flat`, exécutés seuls) : sous KVM, `user: init entered at <n> ms` doit être sous 100 ms (`BOOT_BOUND_KVM_MS`). Mutation : contrôle remis à 100 Hz, `bench` échoue (`démarrage : 145 ms jusqu'au premier processus, au-delà de la cible de 100 ms sous KVM`).
- Tests de l'hôte : bornes en µs, compte du contrôle dixième de celui du battement, fenêtres courtes gâchées par un hôte chargé.
- Documentation : README, guides de l'utilisateur et du développeur, référence (ligne, panique, constantes), conception et plan du jalon 1.5 (le démarrage n'est plus renvoyé au jalon 1.7).

## 0.5.1 — 2026-12-09 · « L'archive dist démarre sans échec »

- `init` de distribution (`user/dist-init`, paquet `silex-dist-init`) : sans appel de développement, il vérifie sans rien écrire l'horloge monotone et les notifications (bits rendus puis effacés, `WouldBlock`, échéance de 20 ms jamais en avance), sort avec un code `0xD157_000n` à la première vérification qui échoue, puis attend sans fin une notification que personne ne signale. `cargo xtask dist` l'embarque sous le nom `init` (`build::build_dist_boot_image`) à la place de l'`init` de test, qui s'arrêtait à sa première ligne (`kernel: init exited (code 0xffffff01)`).
- Noyau : ligne `kernel: idle, every thread waiting without deadline`, une fois par démarrage, au premier repos du cœur sans fil prêt ni échéance inscrite (`Kernel::deadlines_armed`, `Wheel::is_empty`) : état final sain et explicite de l'archive.
- L'`init` de test porte la marque `SILEX-TEST-BUILD` ; `dist` refuse désormais aussi une image de démarrage qui la porte.
- Scénario `dist-boot` : l'ESP de `dist` (noyau sans fonctionnalité, `KernelImage::Dist`, variante `Package::DistKernel`, image de `dist`) démarre ; attend la ligne de repos, interdit `boot: test kernel`, `kernel: init exited`, `panic:`, `FAILED` et toute ligne `init:`. Mutation : avec l'`init` de test dans l'image, il échoue (`texte interdit présent : « kernel: init exited »`) ; sans la ligne de repos, délai dépassé.
- Tests de l'hôte : `deadlines_armed` (attente sans échéance, avec échéance, servie ; recharge d'un groupe épuisé), `Wheel::is_empty` ; verdicts de `dist-boot`. 64 scénarios (65 avec le lent), 50 variantes.
- Documentation : README, guides de l'utilisateur (« Depuis l'archive »), de l'administrateur et du développeur, référence (ligne du noyau, `dist`), conception (l'archive n'est plus renvoyée au jalon 1.7).

## 0.5.0 — 2026-12-09 · « Jalon 1.5 : processus et ordonnanceur »

Fin du jalon 1.5 (versions 0.4.15 à 0.4.73) : le noyau exécute des processus en mode utilisateur.

- Entrée et sortie de l'anneau 3 (`syscall`/`sysretq`, `iretq` assaini, zone d'entrée à part), SMEP, SMAP, UMIP, état x87/SSE/AVX par fil, copies utilisateur validées par un seul module ; 31 appels système servis, plus `debug_write` en développement, chacun à travail borné ; ceux des jalons 1.6 et 1.8 rendent `NotSupported`.
- Image de démarrage (`boot.img`) et chargement d'`init` (ELF indépendant de la position) à une adresse tirée au hasard ; fils, stockage local, ordonnanceur préemptif à quatre bandes, budgets de processeur par groupe, notifications à échéance, attente par adresse ; pages prises à la demande, mémoires exécutables scellées (alias de la projection physique en lecture seule) ; mort d'un processus et de ses descendants démontée par pas bornés.
- Isolation des tables du noyau (deux vues, PCID) sauf processeur immunisé, protections contre l'exécution spéculative (IBRS, IBPB, RSB, BHI, `verw`), lignes `cpu: kpti` et `spec:`, expositions acceptées et nommées.
- Documentation de clôture : référence des appels système (numéros, registres, erreurs, borne de travail de chacun), cycle de vie des processus, budgets, attente par adresse, pages à la demande, sceau, codes de sortie des processus ; lignes `cpu: kpti` et `spec:` expliquées dans le guide de l'administrateur ; guide du développeur (jalons 1.4 et 1.5, figure de l'entrée dans le noyau) ; guide de l'utilisateur et README alignés sur la sortie réelle ; conception (4.4, 4.6, 6.1, 6.2, 6.3) et plan alignés sur le code, écarts consignés avec le jalon qui les reprend (vecteurs 16 à 31 → étape 2 ; `copy_to_user` avec faute, contrôle de `process_grant` pour les messages et `object_destroy` par pas → 1.6 ; démarrage en 144 ms au lieu de 100 et `init` de l'archive arrêté à sa première ligne → 1.7) ; hypothèses mono-cœur regroupées dans le plan du jalon 1.8.
- Mesures (KVM, Intel Core Ultra 9 285H, `kpti off (rdcl_no)`) : appel nul 90 ns, changement de fil 348 ns, de processus 600 ns (isolé forcé avec PCID : 210, 477, 743 ns) ; IBPB 107 ns, recharge de `CR3` 65 ns, IBRS lever-rendre 99 ns ; `user: init entered at 144 ms`. Noyau : 8 848 lignes (5 945 hors commentaires et vides ; 3 247 à la 0.4.0), sous la cible de 10 000. Archive de 0.4.73 : `kernel.elf` 343 824 octets, `BOOTX64.EFI` 85 504, `boot.img` 57 344.

## 0.4.73 — 2026-12-09 · « Plus de repos avec du travail échu, registres nuls après SPEC_CTRL »

Re-relecture du jalon 1.5, mineurs et durcissements :

- `lib/` N2 : `thread_tick` et `refill_groups` rendent l'arrêt de leur roue à sa borne, `serve_tick` le joint à l'état du démontage : le répartiteur ne se repose plus avec des échus en attente. Les budgets lisent le dernier battement servi (`Kernel::ticks`), plus l'horloge de la roue, en retard quand elle s'arrête. Tests de l'hôte (`serve_tick` vrai avec un échu restant ; période finie vue malgré l'arrêt de la roue), échec sans la correction.
- Processus M7 : une double fin de fil est refusée dans tous les profils (rien décompté, rien rendu, refus compté par `finish_refusals`, contrôlé nul par chaque test) au lieu d'un `debug_assert`. Test de l'hôte, échec sous mutation.
- Noyau N1 : `eax`, `ecx`, `edx` remis à zéro après le label commun qui suit IBRS et IBPB : un noyau de développement ne panique plus en IBRS classique sans IBPB d'entrée ni boucle de purge. Scénario `spec-ibrs-hw` (`arch-capabilities=off,bhi-ctrl=on`), qui paniquait sans la correction sous KVM (`entry: register not cleared before the handler`).
- Noyau N2 : boucle de purge de l'historique des branches factorisée (`silex_clear_bhb`) et appelée aussi sur le chemin des piles de secours venu de l'anneau 3, après IBPB. Test de `xtask` sur le noyau construit (deux boucles), échec sans la correction.
- Durcissements : alias de la page des paramètres d'entrée en lecture seule dans la projection physique une fois écrite (`panic: entry: parameters alias still writable` sinon, vu sous mutation) ; chargeur marqué `SILEX-TEST-BUILD` par chacune de ses fonctionnalités de test, marque refusée par `dist` dans le chargeur comme dans le noyau ; le chargeur annonce un noyau de test (`boot: test kernel`, attendu par `boot`).
- Scénarios `nmi-user*` sans KVM : ils échouaient toujours (NMI tombée dans l'anneau 0, la ligne atteignant l'hôte pendant l'appel qui l'écrit). Le noyau `selftest-nmi` ignore une NMI de l'anneau 0, l'hôte en envoie six (300 ms après la ligne, puis toutes les 500 ms) ; un envoi qui trouve QEMU arrêté est abandonné (test du lanceur, échec sous mutation).
- Manuel (développeur, référence, administrateur), README et conception à jour.

## 0.4.72 — 2026-12-09 · « Aucune sortie d'attente ne perd les bits »

Re-relecture du jalon 1.5, `lib/`, constat N1 (important) :

- Les bits gardés dans une notification au-delà de `SIGNAL_SKIP` n'étaient repassés au fil suivant que si le fil mourant en tête sortait par le démontage ; sorti par son échéance (`thread_tick`), il laissait le fil vivant derrière lui bloqué jusqu'au signal suivant.
- Correction à la racine : `unwait`, seul chemin de sortie d'une attente de notification (signal, échéance, démontage, fin), repasse les bits gardés au premier fil restant. `signal` tient les bits hors de la notification pendant ses sauts (pas de récursion, un signal borné par sortie) ; `unwait_dying` disparaît.
- `thread_tick` efface l'échéance d'un échu dès sa sortie de la roue et ne réveille plus un échu déjà réveillé par les bits qu'un échu précédent a repassés.
- Tests de l'hôte : fil mourant en tête qui expire avant le démontage (le fil vivant reçoit les bits ; échec sans la correction) ; deux mourants qui expirent au même battement (échec sous mutation du contrôle d'état).
- Conception et manuel du développeur à jour.

## 0.4.71 — 2026-12-09 · « Coupes payées par qui les autorise »

Relecture du jalon 1.5, partie 2 (mémoire), mineurs M1, M2, M3, M6 et M7 :

- M1 : `memory_unmap` et `memory_protect` sur un autre processus exigent `MANAGE` dès qu'une projection doit être coupée (enregistrement débité à la cible), comme `memory_map` ; `MAP` suffit sans coupe.
- M2 : `memory_unmap` ne coupe plus à `end` : seule la coupe à `va` prend un enregistrement, la dernière projection touchée garde ses pages d'après l'arrêt par `trim_front`. Sur table pleine, un appel dont le parcours s'arrête avant `end` n'échoue plus en `Exhausted`.
- M3 : coût réel d'un appel (lectures de tables, passages sur les projections) documenté dans `walk` et le plan.
- M6 : la règle « aucune invalidation après une faute » cite le SDM (vol. 3A, 4.10.2.3 et 4.10.3.1).
- M7 : tests de l'hôte (coupe sans `MANAGE` refusée sans rien débiter ; table pleine ; mémoire de 700 pages scellée sur 512 qui meurt en ne descellant que ses trames scellées, mutation vue en échec).
- Plan, conception et manuel de référence à jour.

## 0.4.70 — 2026-12-09 · « Démontage dans l'ordre des morts, recharges tournantes »

Relecture du jalon 1.5, partie 2 (processus), mineurs M1, M2, M5 et M8 :

- M2 : les listes de travail du démontage (processus mourants, mémoires mortes) sont servies dans l'ordre d'arrivée (ajout en queue), une unité à la fois, en alternant mémoires et processus ; une construction d'enfant ratée est démontée hors de la liste (`mark_dying` puis `reap_now`). Test de l'hôte (ordre 0, 2, 1 avant ; processus retenu par la mémoire sous mutation).
- M5 : les groupes rechargés au même battement qui n'ont rien reçu passent en tête au battement suivant. Test de l'hôte (58 fils au lieu de 64 avant).
- M1 : `PICK_STEP` borne un appel de `thread_pick`, pas une décision ; commentaire corrigé, et `run_next` rend le verrou avec une fenêtre d'interruption entre deux tours.
- M8 : `RunQueues::append`, sans appelant, retiré ; son test garde la relecture d'une file rangée en mots.
- Plan, conception et manuel du développeur à jour.

## 0.4.69 — 2026-12-09 · « Échecs qui ne tuent pas, groupes étanches, pas de cycle de Created »

Relecture du jalon 1.5, partie 2 (processus), mineurs M3, M4, M6, M7 et M9 :

- M3 : un `thread_create` refusé faute de place dans la table de l'appelant tuait la cible démarrée sans fil (`thread_finished` et sa règle de fin) ; `thread_unmade` défait le fil sans cette règle.
- M4 : `process_set_budget` refuse (`AccessDenied`) un membre d'un groupe limité qu'il ne porte pas, même par une poignée passée au groupe racine.
- M6 : `process_grant` refuse (`BadState`) une poignée vers un autre processus encore `Created` : deux processus non démarrés ne peuvent plus se tenir l'un l'autre et perdre la réserve de leur créateur.
- M7 : `thread_finished` vérifie (assertion de mise au point) qu'un fil ne finit qu'une fois.
- M9 : doc-commentaire d'`end_process` reformaté ; les tests manquants (I1, I2, I3, M3) existent.
- Tests de l'hôte, chacun vu en échec sans sa correction.
- Conception et manuel de référence à jour.

## 0.4.68 — 2026-12-09 · « Sélecteurs remis à zéro, barrière des copies, marque de test partout »

Relecture du jalon 1.5, partie 2 (noyau), mineurs M1, M2, M4, M7 et M8 :

- M4 : `DS`, `ES`, `FS` et `GS` chargés par un fil passaient au fil suivant, d'un autre processus. `switch_to` les remet au sélecteur nul (base de `GS` préservée) ; `init` le vérifie (mutation : `selectors: FAILED (data selectors of another thread kept)`).
- M2 : `lfence` après `stac` dans `silex_copy_user`, barrière spéculative après le contrôle de plage ; test de `xtask` sur le noyau construit (mutation : `stac … sans lfence`).
- M7 : nouvelle fonctionnalité `test-build`, impliquée par toutes les autres (`bench` et `selftest-*` compris), qui pose la marque `SILEX-TEST-BUILD` refusée par `dist` ; test de `xtask` sur `kernel/Cargo.toml` (mutation : `bench sans test-build`). Décision consignée sur l'`init` de test embarqué par `dist`.
- M1 et M8 vérifiés : déjà traités par 0.4.55, 0.4.56 et 0.4.60 (registres effacés à l'entrée, `clac` et `SPEC_CTRL` sur le chemin IST, relocations refusées) ; BHB des interruptions et page d'entrée consignés dans la conception.
- Conception et manuel de référence à jour.

## 0.4.67 — 2026-12-09 · « Découpe de la projection en deux temps, une éviction par pas de sceau »

Relecture du jalon 1.5, partie 2 : noyau M3, mémoire M4 et M5.

- M3 : la découpe d'une page de 2 Mio de la projection physique et le changement de droit se faisaient dans la même écriture, avant `invlpg`. `split_large_page` (mêmes droits) est invalidée avant que `set_page_writable` (qui refuse désormais une grande page : `ProtectError::Large`) ne change le droit.
- M4 : les tables de découpe sont payées par la réserve du noyau (`kernel_reserve`) ; leur nombre est affiché à la fin d'`init` (`physmap: <n> large pages split by seals, <n> kernel frames`), attendu par le scénario `boot`.
- M5 : `Machine::seal_frames_done` évince les PCID une fois par mémoire et par pas de sceau, au lieu d'une fois par trame.
- Tests de l'hôte : découpe sans changement de droit et refus `Large` (mutation : découpe qui retire l'écriture) ; une à deux fins de pas par appel de `memory_protect` sur deux mémoires (mutation : appel retiré, « 512 trames, 0 fins de pas »).
- Conception et manuel de référence à jour.

## 0.4.66 — 2026-12-09 · « Interruptions de périphérique servies, temps du premier fil »

Relecture du jalon 1.5, partie 2 (noyau), mineurs M5 et M6 :

- M6 : un vecteur de 33 à 254 en service à l'APIC (MSI ou broche d'IOAPIC programmés par le détenteur d'un périphérique) faisait paniquer le noyau ; il est désormais `VectorKind::Device`, compté et acquitté, depuis l'anneau 0 comme depuis l'anneau 3. Contrôle du démarrage (interruption envoyée à soi sur le vecteur 33), panique `traps: device interrupt not counted and acknowledged` sinon. Vecteurs 16 à 31 programmés par ce détenteur : écart consigné dans la conception (remappage de l'IOMMU, étape 2).
- M5 : le temps de processeur du fil lancé par `run_user` partait de la mise sous tension (sonde) ou de la fin du fil précédent ; `dispatch::start_clock` le fait partir du lancement. `init` vérifie que son temps ne dépasse pas le temps écoulé depuis l'entrée du noyau.
- Tests : `classify` sur l'hôte ; scénario `boot` (mutations : arme `Device` retirée, panique `unexpected interrupt (vector 33)` ; horloge non posée, `init: cpu time FAILED`).
- Conception et manuel de référence à jour.

## 0.4.65 — 2026-12-09 · « Budget de sceau commun à l'appel »

Relecture du jalon 1.5, partie 2 (mémoire), constat important I1 :

- `memory_protect` vers X scellait chaque mémoire de la plage avec sa propre borne de 512 pages : jusqu'à 4 096 × 512 scellements en un seul appel.
- `seal(mem, &mut budget)` : un budget commun à tout l'appel (`SEAL_STEP` = 512 pages) ; épuisé, `WouldBlock` avant toute écriture d'entrée, l'appel suivant reprend ; une mémoire pas encore commencée n'est pas marquée en cours de scellement.
- Test de l'hôte : deux mémoires de 300 pages protégées X dans une plage, au plus 512 scellements par appel (mutation : budget par mémoire, test en échec).
- Conception et manuel développeur à jour.

## 0.4.64 — 2026-12-09 · « Échéances bornées par battement »

Relecture du jalon 1.5, partie 2 (processus), constat important I3 :

- `Wheel::advance` servait d'un coup tous les fils échus d'un battement : N fils sur la même échéance faisaient N réveils sous le verrou du noyau.
- `advance` prend une borne : au plus `WAKE_STEP` = 64 fils réveillés par battement servi (`thread_tick`), au plus `REFILL_STEP` = 64 groupes rechargés (`refill_groups`) ; borne atteinte, la roue s'arrête juste avant le battement en cours et l'appel suivant reprend sa case (aucun échu perdu, retard d'au plus `n / 64` battements).
- Écart consigné (plan, conception) : une case est lue en entier, un mot par fil non échu.
- Tests de l'hôte : 201 échus servis par tranches de 64 ; 100 fils sur la même échéance réveillés en 64 puis 36 (mutation : borne ignorée, tests en échec).
- Plan, conception et manuel développeur à jour.

## 0.4.63 — 2026-12-09 · « Aucun réveil donné à un fil mourant »

Relecture du jalon 1.5, partie 2 (processus), constat important I2 :

- Le fil en tête d'une notification pouvait appartenir à un processus tué que son démontage n'avait pas encore atteint : `notify` (et les notifications de fin) lui donnaient tous les bits, il était fini sans avoir tourné, et le fil vivant suivant n'était jamais réveillé.
- `signal` sort sans bits les fils de tête d'un mourant (au plus `SIGNAL_SKIP` = 64 par signal) et réveille le premier fil vivant ; borne atteinte, les bits restent dans la notification.
- `reap_thread` sort un fil en attente d'un mourant par `unwait_dying`, qui repasse les bits restants au premier fil qui attend encore : aucun bit ni réveil perdu, travail borné.
- Futex : examiné, pas concerné (réveilleur et fils d'une clé du même processus).
- Tests de l'hôte : saut d'un fil mourant ; 65 fils mourants en tête puis bits repassés par le démontage (mutations : saut retiré, repasse retirée, tests en échec).
- Conception et manuel développeur à jour.

## 0.4.62 — 2026-12-09 · « Démontage servi à chaque battement »

Relecture du jalon 1.5, partie 2 (processus), constat important I1 :

- `reap` n'était servi qu'aux décisions de l'ordonnanceur : un fil seul prêt qui calcule sans appel reprenait à chaque battement, et un processus tué restait `Dying` sans limite (réserve jamais rendue, fin jamais signalée).
- `Kernel::serve_tick` : échéances, recharges, puis un pas borné du démontage (`REAP_STEP`) ; appelé par le battement venu de l'anneau 3 (même quand le fil reprend) et par `run_next`.
- Le fil courant d'un processus mourant cède au battement (`thread_preempt_at_tick`), même seul prêt : l'élection le finit.
- Tests de l'hôte : processus tué mort par les seuls battements, fil courant d'un mourant qui cède (mutations : pas retiré, règle retirée, tests en échec) ; scénario `boot`, ligne `reap:` (mutation : battement sans pas de démontage, `reap: FAILED`).
- Plan, conception et manuel (développeur, référence) à jour.

## 0.4.61 — 2026-12-08 · « Zone XSAVE oubliée avant d'être rendue »

Relecture du jalon 1.5, partie 2, constat critique C1 :

- Un fil sorti sans finir garde son état étendu chargé ; si le démontage d'un ancêtre tué (`reap`) ou l'élection (`thread_pick`, fil d'un mourant) le finissait avant le rangement, sa zone XSAVE revenait au slab et le `XSAVEOPT` suivant (`switch_to` ou repos du cœur) écrivait dans la case rendue.
- Nouvelle obligation de la machine `Machine::forget_thread_state(zone)`, appelée par `end_thread` avant de rendre la zone, quel que soit le chemin qui finit le fil ; le noyau oublie l'état chargé s'il est le sien (`context::forget_area`).
- Garde : `free_frame` panique (`context: extended state of a finished thread at …, frame returned`) si la trame rendue porte l'état chargé.
- Autres pointeurs du noyau vers un objet que `reap` peut rendre, examinés et consignés dans la conception (racine active, `LAST_SPACE`, case PCID, fil courant, `B_FRAME_END`, base de `FS`, pile du cœur, tampon de messages).
- Tests : deux tests de l'hôte (oubli avant le retour de la trame, par le démontage et par l'élection ; mutation : appel retiré, tests en échec) ; scénario `boot`, ligne `orphan:` : le fil d'un petit-enfant charge `xmm0` à `xmm7`, tue son parent et calcule seul (mutation : oubli retiré côté noyau, panique de la garde).
- Manuel (développeur, référence) et conception à jour.

## 0.4.60 — 2026-12-08 · « Mineurs de la relecture du jalon 1.5 »

Relecture du jalon 1.5, mineurs 1, 2, 3, 5, 9 à 15 :

- 1 : sonde de l'init de test qui charge un `rsp` non canonique puis appelle le noyau en boucle 30 ms : retours par `sysretq` et `iretq` sans faute du noyau, sous KVM (Intel) et en émulation (modèles `max` et `EPYC`) ; la ligne devient `… ac and non-canonical rsp spins interrupted`.
- 2 : bloc d'entrée (base de `GS`) à la fin de la page d'entrée, pile d'entrée en dessous : un débordement faute sur la page en lecture seule de la GDT au lieu d'écraser le bloc.
- 3 : `P_KPTI` écrit après le chargement de la paire de racines (une NMI prise avant aurait déduit une mauvaise vue du noyau) ; panique `kpti: P_KPTI set before the pair is loaded` sinon.
- 5 : la raison de la ligne `cpu: kpti on (…)` suit `CR4.PCIDE` effectivement levé, plus `CPUID`.
- 9 : `slot_of` sur une table vide : lecture spéculative de `dir[0]`, dans la page du répertoire ; écrit en commentaire.
- 10 : exécutables indépendants de la position : segments `PT_LOAD` croissants sans page commune, image d'au plus 1 Gio, `PT_GNU_RELRO` dans un segment inscriptible.
- 11 : fin de la dernière page de l'image de démarrage contrôlée nulle (`padding_is_zero`), panique sinon.
- 12, 13, 14 : conception : erratum `SYSRET` d'AMD sans effet en mode 64 bits seul, `#DB` sur une pile de secours avant toute interface de débogage, données lisibles par Meltdown dans la vue utilisateur acceptées et nommées.
- 15 : ancienne racine (page du chargeur, hors de l'allocateur) non rendue, écrit en commentaire.
- Vecteur 256 : ce qu'un cadre d'appel peut voir réécrit, documenté.
- Tests : vecteurs de l'hôte (ELF, image, raison kpti), mutations tuées ; manuel de référence à jour.

## 0.4.59 — 2026-12-08 · « Vue utilisateur contrôlée à chaque création »

Relecture du jalon 1.5, remarque I8 :

- `process_create` contrôle la vue utilisateur du nouvel espace (`user_view_ok` : moitié basse égale à la vue du noyau, entrées 256 à 510 vides, 511 sur l'arbre commun) avant de le rendre ; une entrée du noyau visible serait un bogue du noyau, pas une valeur d'appelant : le noyau s'arrête (`kpti: kernel page visible in the user view`) plutôt que de l'exposer. La conception le promettait (n° 26) ; seul le démarrage et l'oracle du test aléatoire le vérifiaient.
- Test de l'hôte : une paire salie par la machine de test fait paniquer la création (mutation : contrôle retiré, test en échec).
- Manuel de référence : la panique.

## 0.4.58 — 2026-12-08 · « Indice de page masqué »

Relecture du jalon 1.5, remarque I6 :

- `back_frame` (descente de l'arbre des trames d'une mémoire anonyme ou d'une fenêtre, appelée par `memory_map` à la faute, `back_page`, le scellement et l'attente sur un mot) masque l'indice de page contre la longueur de la source par `IndexClamp` après son contrôle (Spectre v1), comme les indices de poignées.
- `frame_at` : pour les autres genres (périphérique, arène, mémoire vive en lecture seule), l'indice ne sert qu'à calculer une adresse physique écrite dans une table, aucun chargement n'en dépend ; écrit en commentaire.
- Test de l'hôte : la machine de test consigne les appels de `clamp` ; une page de mémoire et une page de fenêtre sont masquées contre la longueur de leur source (mutation : contrôle sans masque, test en échec).

## 0.4.57 — 2026-12-08 · « Verdict spéculatif aux règles de Linux »

Relecture du jalon 1.5, remarques I4, I5 et mineurs 6, 7, 8 (règles relues dans les sources de Linux, `common.c`, `bugs.c`, `amd.c`, `cpufeatures.h`, `scattered.c`, `msr-index.h`, `intel-family.h`, `entry_64.S`) :

- `silex-cpufeat` : `Mds` remplacé par `Stale`, familles touchées effacées par `verw` ou exposées : MDS, TAA (avec TSX seulement : `RTM` ou `TSX_CTRL_MSR`), données périmées des E/S projetées (modèles de la liste de Linux sans `FBSDP_NO`, `PSDP_NO`, `SBDR_SSDP_NO` ; effacées avec `FB_CLEAR` ou `MD_CLEAR` et `L1D_FLUSH`), RFDS (`RFDS_CLEAR` ou modèles Atom, sauf `RFDS_NO`), TSA d'AMD 0x19 et 0x1A (sans les trois `TSA_*_NO` ; effacée avec `VERW_CLEAR`). Ligne `spec:` : `stale immune`, ou `stale verw[…] exposed[…]`.
- SRSO : AMD 0x17, 0x19, 0x1A et Hygon 0x18 (Dhyana manquait, 0x1A aussi) ; `ret ibpb-entry` exige `IBPB_BRTYPE` (8000_0021H `EAX` 28, implicite sur AMD 0x17), sinon `ret exposed`.
- ITS (Intel) nommé : `its exposed` sans `ITS_NO` ni `BHI_CTRL`, sous un hyperviseur ou d'un modèle touché ; aucune atténuation possible sans trampolines.
- `Cpuid` lit le modèle affiché (`display_model`) et 8000_0021H `ECX`.
- Entrée : IBRS, IBPB puis la boucle de purge de l'historique (ordre de Linux), à chaque entrée depuis l'anneau 3 ; la boucle reste 5 × 5, comme `clear_bhb_loop` de Linux aujourd'hui (le 12 × 7 rapporté par la relecture n'y est pas).
- Scénarios `spec-ibrs` (`boot`) et `nmi-user-ibrs`, processeur privé d'`ARCH_CAPABILITIES` et de `BHI_CTRL` : sous KVM sur l'hôte Intel, IBRS classique, boucle de purge et `verw` exécutés à chaque passage, `SPEC_CTRL` lu et rétabli par le chemin des piles de secours ; aucun ne faute.
- Tests de l'hôte : un vecteur par règle ; neuf mutations du verdict, chacune tuée.
- Manuel (référence des lignes, guide du développeur, nombres de scénarios), README et conception à jour.

## 0.4.56 — 2026-12-08 · « clac partout, NMI de l'anneau 3 éprouvée »

Relecture du jalon 1.5, remarques I3 et I7 :

- Chemin des piles de secours (NMI, double faute, erreur machine) : `clac` en première instruction ; en IBRS classique, `SPEC_CTRL` lu et gardé dans le mot libre du cadre, valeur d'entrée écrite, valeur lue rétablie au retour (une NMI peut tomber dans la fenêtre de sortie) ; IBPB si la trappe vient de l'anneau 3 et que le verdict le demande à chaque entrée.
- Noyau de développement (`debug-syscalls`) : à l'appel de chaque gestionnaire, `AC` doit être effacé, sinon panique `entry: AC set in the handler (SMAP off)`.
- `init` de test : sonde qui lève `AC`, le relit, puis `ud2` (tuée par le vecteur 6), et sonde qui tourne 30 ms avec `AC` sous les interruptions de la minuterie ; ligne `fault: probe killed (invalid opcode with ac set), ac spin interrupted`. Mutation : sans `clac` au chemin commun, `boot` panique.
- Fonctionnalité `selftest-nmi` et scénarios `nmi-user`, `nmi-user-kpti` : `LINT1` en mode NMI, `init` (`rdi` = 3) fait tourner une sonde avec `AC` levé ; l'hôte envoie `nmi` par le moniteur de QEMU (`-serial mon:stdio`, choisi quand une entrée du scénario contient `Ctrl-A c`) ; le noyau décrit la NMI venue de l'anneau 3 pendant la sonde et arrête QEMU en succès (sans NMI en 10 s, échec). Mutation : sans `clac` au chemin des piles de secours, `nmi-user` panique.
- Manuel (guide du développeur, référence des lignes, nombres de scénarios et de variantes) et README à jour.

## 0.4.55 — 2026-12-08 · « Registres effacés à l'entrée »

Relecture du jalon 1.5, remarque I2 :

- Entrée du noyau : après la sauvegarde du cadre, tous les registres généraux sauf `rdi` (le cadre) et `rsp` sont mis à zéro (`silex_scrub`), sur les chemins de `syscall`, des interruptions et exceptions venues de l'anneau 3, de l'anneau 0 et des piles de secours ; `eax`, `ecx`, `edx` effacés de nouveau après les `wrmsr` d'IBRS et d'IBPB. Aucune valeur de l'utilisateur ne reste vivante pendant le gestionnaire (Linux, `PUSH_AND_CLEAR_REGS`).
- Noyau de développement (`debug-syscalls`, tous les scénarios) : `silex_scrub_check` vérifie ces registres nuls juste avant l'appel du gestionnaire, sinon panique `entry: register not cleared before the handler`. Mutations : sans l'effacement du chemin des interruptions de l'anneau 3, de `syscall`, de l'anneau 0 ou des piles de secours, `kpti-on`, `boot` ou `stack-overflow` échouent sur cette panique.
- Manuel (guide du développeur, entrée du noyau) à jour.

## 0.4.54 — 2026-12-08 · « Cible de performance vérifiée sous KVM »

Passe de corrections de la première relecture du jalon 1.5 :

- `bench` : chaque mesure de l'`init` de test est le minimum de dix tranches de 1 000 tours étalées sur 250 ms par une attente active (une tranche ralentie par l'hôte ne compte plus ; avant, une moyenne de 10 000 tours d'un seul tenant pouvait doubler).
- `xtask` : sous KVM seulement, `bench`, `bench-kpti` et `bench-flat` exigent la cible de la conception, appel nul < 1 000 ns, changement de fil < 2 000 ns, de processus < 3 000 ns (`BENCH_BOUNDS_KVM`, `check_bench`) ; sans KVM, bornes larges inchangées. Contrôle des bornes partagé avec les coûts de `quota-exhaust` (`check_bounds`).
- Relevé sous KVM, cinq lancements par mode : appel nul 93 à 94 ns, fil 351 à 366 ns, processus 604 à 633 ns sans isolation ; 218 à 222, 489 à 500, 757 à 784 ns isolé.
- Manuel (guide du développeur, référence des lignes) à jour.

## 0.4.53 — 2026-12-08 · « Mesures »

Jalon 1.5, tâche 10 (troisième morceau) :

- Fonctionnalité `bench` du noyau : `spec: cost ibpb <n> ns, verw <n> ns, cr3 <n> ns, ibrs <n> ns` (1 000 fois chaque primitive, `absent` si non offerte ou non employée) ; `init` reçoit `rdi` = 2 et écrit `bench: null call <n> ns, thread switch <n> ns, process switch <n> ns` (appel sans service, deux fils puis deux processus qui se cèdent la main, 10 000 fois chacun).
- Scénarios `bench`, `bench-kpti`, `bench-flat` (mode naturel, isolé forcé, immunisé forcé), seuls sur le banc, bornes larges valables sans KVM.
- Sous KVM (machine de développement) : appel nul 93 ns sans isolation, 220 ns avec ; changement de fil 350 / 490 ns ; de processus 615 / 780 ns ; IBPB 101 ns, `verw` 5 ns, `CR3` 61 / 85 ns, IBRS 94 ns.
- `cargo xtask check` : `clippy-kernel` compile le noyau avec `bench` (le module des mesures n'existe qu'avec elle).
- Manuel (guide du développeur, référence des lignes) et plan amendés.

## 0.4.52 — 2026-12-08 · « Sondes, projection géante, fin d'init »

Jalon 1.5, tâche 10 (second morceau) :

- `init` de test : `init: started` (au lieu de `init: hello`) ; trois sondes, chacune un processus enfant tué par sa faute et décrite par `process_status` : déréférence de 0 (`fault: probe killed (page fault at 0x0)`), pile qui déborde (`… (stack overflow at 0x<adresse>)`), lecture de `KERNEL_BASE` (`… (kernel read at 0xffffffff80000000, not present|protection)`) ; `vm: <n> MiB mapped, first and last page touched` (min(4 Gio, trois quarts des trames libres), 4096 Mio avec 8 Gio) ; `abi: hostile arguments refused` ; enfin `init: all checks passed` et `process_exit(0)`.
- Le noyau n'écrit plus `boot: ok` : la fin d'`init` en code 0 arrête QEMU en succès ; tous les scénarios attendent ou interdisent `init: all checks passed`.
- `process_status` rend l'octet bas du code d'erreur de l'exception (bits 24–31 de `rdi`) ; `silex_cap::End::Fault` porte ce code.
- Texte d'entrée du noyau placé à la fin du texte : la première page du noyau n'est plus dans la vue utilisateur en mode isolé (la sonde y voyait `protection`).
- `xtask` : le mot de la sonde du noyau doit correspondre à la ligne `cpu: kpti` qui la précède (`kernel_probe_mismatch`), dans tout scénario ; `big-memory` attend `vm: 4096 MiB…` ; nouveaux scénarios `budget-kpti` et `budget-flat` (budgets dans les deux modes forcés des tables du noyau).
- Conception (`process_status`), manuel (guides, référence des lignes, scénarios) et plan amendés (écarts listés dans la section « Sortie série attendue »).

## 0.4.51 — 2026-12-08 · « Appels du jalon 1.4 servis depuis l'anneau 3 »

Jalon 1.5, tâche 10 (premier morceau) :

- Le répartiteur sert depuis l'anneau 3 `handle_duplicate` (2), `handle_info` (3, trois résultats), `object_destroy` (4), `memory_derive` (11), `memory_physical` (15), `endpoint_create` (40), `interrupt_create` (60) et `interrupt_msi_message` (63, deux résultats), qui rendaient `NotSupported`.
- Les appels des jalons suivants sont nommés un à un dans le répartiteur (`process_set_cpus`, `endpoint_revoke` à `reply_receive`, `notification_bind`, `interrupt_bind`, `interrupt_ack` : `NotSupported`) : un appel ajouté à `silex-abi` ne compile plus sans être servi ou rangé ; `interrupt_trigger` (73) rend `UnknownSyscall` sans `debug-syscalls`, comme `debug_write`.
- Tampon de messages du fil initial d'`init` (prévu par le plan) : une page projetée sous la page de garde de la pile (`InitLayout::messages`, plage de la pile décalée d'une page), tenue par le fil (`Kernel::thread_set_messages`, mêmes règles que `thread_create`, `BadState` au second), adresse passée dans `rsi`.
- `silex-sys` : `handle_duplicate`, `handle_info` (`Info`), `object_destroy`, `memory_derive`, `memory_physical`, `endpoint_create`, `interrupt_create`, `interrupt_msi_message` ; `silex_main(arg, messages)`.
- `init` de test : écrit et relit son tampon de messages ; ligne `calls: …`, chaque appel servi réussi puis refusé au moins une fois (scénarios `boot`, `big-memory`, `kpti-*`).
- Tests sur l'hôte (tampon du fil initial, place du tampon sous la garde) ; manuel (guide du développeur, référence des lignes et des erreurs) et plan amendés.

## 0.4.50 — 2026-12-08 · « Attente par adresse »

Jalon 1.5, tâche 9 :

- `futex_wait(adresse, valeur, échéance)` (55) et `futex_wake(adresse, n)` (56) servis : adresse alignée sur 4 et valeur sur 32 bits (`InvalidArgument`), mot dans l'espace utilisateur et lu par la copie gardée (`BadAddress` en cas de faute, jamais de panique), `WouldBlock` si le mot diffère ou si l'échéance est 0, attente sur la clé exacte (espace, adresse) avec échéance servie par la roue (`TimedOut`) ; lecture et mise en attente dans le même appel, sous le verrou du noyau : aucun réveil perdu.
- `futex_wake` réveille au plus `min(n, 64)` fils dans l'ordre d'arrivée et rend leur nombre.
- Rangement : une page de 512 seaux par processus, prise au premier `futex_wait` qui attend, débitée à son compte, rendue à son démontage ; chaque seau est un anneau de clés triées par adresse, une clé étant son premier fil en attente (aucune mémoire prise par attente). Parcours borné à 64 clés par appel, avec reprise sans état : `futex_wait` rend `FUTEX_AGAIN` (1), `futex_wake` 0 avec `rsi` = 1 ; `silex_sys::futex_wait` et `futex_wake` recommencent.
- Un fil d'un processus qui meurt sort de sa clé ; `usercopy::read_user_u32`.
- Tests sur l'hôte et sous Miri (refus, clé exacte et ordre d'arrivée, borne des réveils, parcours repris, échéances, clés par processus et mort, test aléatoire de parcours entrelacés) ; `init` de test : ligne `futex: 2 woken by one wake, refusals and deadline checked`.
- `cargo xtask check` : le test aléatoire de l'attente par adresse a sa propre étape Miri (`miri-cap-futex`).
- Manuel (guide du développeur, référence des lignes et des erreurs) et plan amendés.

## 0.4.49 — 2026-12-08 · « Porteur de budget éprouvé, élection bornée »

Jalon 1.5, deux points laissés en suspens par la tâche 8 :

- Test aléatoire (hôte et Miri) : arbres de processus, budgets réglés à divers niveaux, fils qui tournent, cèdent ou finissent, morts, kills et fermetures dans tous les ordres ; à chaque pas, tout membre d'un groupe désigne un porteur vivant qui se désigne lui-même. Il a trouvé une fuite : un processus `Created` dont la dernière poignée était fermée restait tenu par ses fils garés, que personne ne pouvait plus démarrer. Il meurt désormais tué, ses fils avec lui (test dédié).
- Une élection (`thread_pick`) saute au plus 64 fils (`PICK_STEP` : fils de processus mourants finis, fils de groupes épuisés mis de côté), puis rend la main ; le répartiteur recommence sans se reposer tant qu'une file n'est pas vide (`thread_queued`).
- Les mises de côté à l'élection, borne haute des préemptions sans effet, sont comptées par cœur (`thread_late_set_asides`).
- Conception (mort d'un processus), manuel (guide du développeur) et plan amendés.

## 0.4.48 — 2026-12-08 · « Budgets de processeur par groupe »

Jalon 1.5, tâche 8 :

- `process_set_budget(proc, temps_ns, période_ns)` (26) : `proc`, pas encore démarré (`BadState` sinon, `MANAGE` exigé), porte un groupe de budget neuf pour lui et ses futurs descendants ; période de 100 ms à 10 s, temps de 10 ms à 64 périodes (`InvalidArgument`) ; refusé (`AccessDenied`) à un appelant qui est lui-même dans un groupe limité. Un enfant rejoint le groupe de son créateur ; le groupe racine est illimité.
- Temps de processeur compté au groupe à chaque entrée depuis l'anneau 3 et à l'élection (TSC converti en ns). Un fil d'un groupe épuisé est mis de côté quand il cède (battement, retour d'appel, réveil) ou à son élection, jusqu'à la période suivante, servie au battement par une roue des groupes (au plus 64 fils rendus par battement) ; chaque mise de côté est comptée, `process_status` la rend dans `r9`. Un dépassement est dû à la période suivante, au plus une période entière. Précision : 10 ms.
- `silex-sched` : `Budget` (bornes, périodes, dette), `WheelLinks` séparé de `Links` (la roue sert aussi aux groupes), `RunQueues::append`, `parts`, `from_parts`.
- Scénario `budget` (nouveau, seul sur le banc ; noyau `selftest-budget`, `init` reçoit `rdi` = 1) : une sonde à 20 ms par 100 ms tourne 1 s d'horloge ; `budget: <n> ms of cpu in 1000 ms, throttled <k> times` avec `n` de 150 à 260 et `k` ≥ 8 (mesuré : 225 ms, 11 fois). `silex_sys::process_set_budget`.
- Manuel (guide du développeur, référence des lignes et des erreurs) et plan amendés.

## 0.4.47 — 2026-12-08 · « Un fil qui se tue ne reprend jamais, prouvé »

Jalon 1.5, preuve laissée en suspens en 0.4.44 :

- L'issue du retour d'un appel système est décidée dans `silex-cap` (`Kernel::thread_after_call` → `AfterCall::End`, `Yield` ou `Resume`) : la fin du processus de l'appelant passe avant tout `need_resched`. Test de l'hôte ; le répartiteur la traite par un `match` exhaustif.
- Toute entrée depuis l'anneau 3 (appel, exception) d'un fil dont le processus meurt panique (`entry: a thread of a dying process ran in ring 3`). Retirer la fin du fil au retour d'un appel qui tue son propre processus ne passait inaperçu d'aucun test (le fil repris fautait aussitôt sur son espace retiré) : la ligne `tree:` de `boot` et `kpti-*` le voit désormais.
- Manuel (référence des messages, guide du développeur).

## 0.4.46 — 2026-12-08 · « Miri de silex-cap ramené sous quatre minutes »

Jalon 1.5, tâche 7 (fin) :

- `memory_map` d'une mémoire anonyme ou d'une fenêtre ne fait plus un tour vide par page (un million de tours pour 4 Gio) : la boucle qui écrit les entrées ne tourne que pour les genres présents dès l'appel. Sous Miri, les tests des projections paresseuses de 4 Gio passent de 200 s à 7 s et de 250 s à 56 s.
- Test aléatoire des poignées : sous Miri seulement, les invariants sont vérifiés tous les dix pas et au dernier (sur l'hôte, à chaque pas) ; mêmes opérations, mêmes chemins : 387 s ramenées à 73 s.
- `cargo xtask check` : les quatre tests les plus longs de `silex-cap` sous Miri (`protect_and_unmap…`, `a_deep_chain…`, `random_handle…`, `a_long_sparse_range…`) ont chacun leur étape (`miri-cap-protect`, `-chain`, `-random`, `-sparse`), en parallèle du reste du paquet (Miri exécute les tests d'un paquet sur un seul cœur) ; le contrôle d'existence accepte un module `tests` à la racine du paquet.
- Miri de `silex-cap` dans `cargo xtask check` : mesures avant et après dans le rapport du jalon.
- Manuel (référence, `InvalidArgument`) : la projection coupée par `memory_unmap` n'est plus refusée depuis 0.4.45, et la borne de 512 pages ne vaut plus que pour `memory_map` d'un genre sans arbre de trames (depuis 0.4.41).

## 0.4.45 — 2026-12-08 · « Projections voisines refusionnées »

Jalon 1.5, tâche 7 (suite) :

- Les projections voisines identiques (contiguës, même `Memory`, décalage continu, mêmes droits permis, même accès) sont refusionnées après `memory_protect` (avec la voisine d'avant, entre elles, avec celle d'après l'arrêt) et après `memory_map` (avec ses deux voisines) : une passe, un seul glissement de la table, travail borné par les projections touchées. Des `memory_protect` répétés n'épuisent plus la limite de 4 096 projections.
- `memory_unmap` coupe en deux une projection coupée par une borne de la plage au lieu de rendre `InvalidArgument` (`Exhausted` au-delà de 4 096 projections, rien retiré) : une plage projetée en deux appels peut ne plus faire qu'une projection.
- Tests de l'hôte (et Miri) ; manuel (guide du développeur) et plan amendés.

## 0.4.44 — 2026-12-08 · « Scénarios des processus sous QEMU »

Jalon 1.5, tâche 7 (suite) : l'`init` de test éprouve sous QEMU ce qui ne l'était que sur l'hôte.

- `idle: timer interrupts taken while the core rested` : `system_stats` compte les repos du cœur finis par un battement de la minuterie reçu dans l'anneau 0 (`r8`).
- `big: 600-page seal resumed on WouldBlock, its death served in bounded steps` : 600 pages scellées par une projection exécutable reprise sur `WouldBlock`, puis la mémoire relâchée meurt en au moins 600 / 64 pas, comptés par `system_stats` (`r9`, `Kernel::reap_steps`).
- `resched: a lower band woke init, which ran before the caller resumed` : `need_resched` entre deux bandes, la notification reçue par `process_grant`.
- `tree: kill took the subtree, granted handles used, a self-kill never resumed` : `process_kill` d'un enfant emporte son petit-enfant ; un enfant qui se tue pendant l'appel ne reprend pas.
- `handle_close` branché au répartiteur ; `silex_sys::system_stats` rend une structure `Stats`, `silex_sys::handle_close` ajouté ; l'`init` de test ferme la mémoire de `lazy:`.
- Banc : quatre lignes exigées par `boot` et `kpti-*` ; manuel (référence des lignes, guide du développeur) et plan amendés.

## 0.4.43 — 2026-12-08 · « process_kill et process_start bornés par appel »

Jalon 1.5, tâche 7 (suite) :

- `process_kill` ne marque plus que le processus visé (`P_KILL_TREE`) : son démontage tue ses enfants, une unité par enfant, et chacun tue les siens à son tour. Un descendant déjà mourant mais pas encore démonté tue encore les siens.
- Le démontage commence par les enfants (rattachés au parent du mourant, tués s'il a été tué) au lieu de finir par eux.
- Un mourant entre dans la liste de travail juste derrière sa tête : un démontage qui tue ou relâche un processus pendant son pas reste en tête, et l'entrée ajoutée n'est plus perdue quand ce démontage finit dans le même pas (défaut latent corrigé).
- `process_start` rend prêts au plus 64 fils garés par appel (`START_STEP`) et rend `WouldBlock` tant qu'il en reste ; le processus est `Running` dès le premier appel. `silex_sys::process_start` recommence de lui-même.
- La fin d'un fil ne déplace le curseur du démontage que dans l'étape des fils (ailleurs le curseur est un indice).
- Plan, manuel (guide du développeur, codes d'erreur : `WouldBlock`, `BadState`) amendés.

## 0.4.42 — 2026-12-08 · « Sceau borné, mort d'une mémoire par pas »

Jalon 1.5, tâche 7 (suite) : plus aucun travail proportionnel à la taille
d'une mémoire dans un appel ni dans un pas du démontage.

- **`silex-memobj`** : `free_step`, un pas de la libération d'un arbre de
  pages (une page passée par un rappel puis rendue, ou le plus grand
  sous-arbre vide sauté ; nœuds vidés rendus), au plus `hauteur + 1`
  trames par pas.
- **`silex-cap`** : le sceau scelle au plus 512 pages par appel ; dès le
  premier pas la source est en cours de scellement (`FLAG_SEALING`, plus
  jamais inscriptible) ; `memory_map` et `memory_protect` exécutables
  rendent `WouldBlock` sans rien projeter tant qu'il n'est pas fini. Un
  sceau qui manque de trame (`OutOfMemory`) garde son travail et reprend
  au prochain appel (il ne rend plus les alias déjà scellés).
- La mort d'une mémoire anonyme entre dans la liste de travail du cœur
  (`dying`), servie par `reap` avant les processus, une unité par pas de
  `free_step` ; une page scellée retrouve son alias inscriptible, est
  mise à zéro, puis rendue ; le compte est remboursé à la fin.
- Noyau : les autotests servent la liste de travail (`settle`) avant de
  compter les trames rendues ou les alias rendus.
- Tests de l'hôte : sceau de 1 300 pages en trois appels sans rien
  projeter, source non inscriptible dès le premier pas ; sceau repris
  après un manque de trame ; mort d'une mémoire de 1 300 pages en plus de
  20 services de 64 unités, remboursée à la fin ; libération par pas d'un
  arbre de hauteur 3 creux.

## 0.4.41 — 2026-12-08 · « Pages prises à la demande, travail borné par appel »

Jalon 1.5, tâche 7 (suite) : pages paresseuses, `memory_unmap` et
`memory_protect` bornés par appel.

- **`silex-cap`** (`aspace.rs`) : une projection d'une mémoire anonyme ou
  d'une fenêtre n'écrit aucune entrée, quelle que soit sa longueur ;
  `Kernel::user_fault(p, adresse, accès)` prend la page (trame de la
  `Memory`, tables débitées au processus) si la projection le permet
  (`BadAddress` hors projection, `AccessDenied` sinon). Les autres genres
  restent présents dès l'appel, au plus 512 pages. Chaque projection garde
  son accès (`MAP_ACCESS`) et son décalage (`MAP_OFFSET`).
- `memory_unmap` et `memory_protect` parcourent les tables par un
  parcours borné (`walk` : 512 entrées présentes, 512 tables ou entrées
  absentes sautées) et rendent le nombre de pages traitées ;
  `memory_protect` coupe les projections à ses bornes, `memory_unmap`
  raccourcit celle que l'arrêt coupe et rend les tables vidées à chaque
  table parcourue.
- **`silex-memobj`** : `user_range` ne borne plus la longueur.
- **Noyau** : faute de page de l'anneau 3 servie (`dispatch::page_taken`)
  avant la mort du processus ; copies d'`usercopy` reprises après la prise
  de la page manquante par le pager de l'appel (le point de reprise rend
  les octets restants) ; `memory_protect` (14) branché ; autotests adaptés
  (pages prises par `user_fault`).
- **`silex-sys`** : `memory_unmap` rend les pages traitées,
  `memory_protect` ajouté. `init` de test : ligne `lazy: 640 pages mapped
  in one call, taken on demand, protected and unmapped in pieces`.
- Tests de l'hôte : projection de 4 Gio sans entrée écrite, fautes servies
  ou refusées, au plus 512 entrées par appel et projections coupées ou
  raccourcies, au plus 512 tables lues par appel sur une plage creuse ;
  l'oracle vérifie l'accès et la trame de chaque page présente ; fautes de
  page dans le test aléatoire.

## 0.4.40 — 2026-12-08 · « Cycle de vie des processus, démontage incrémental »

Jalon 1.5, tâche 7 (suite) : états des processus, arbre, démontage par
pas, notification de fin, `process_status` complet.

- **`silex-cap`** (`process.rs`) : états `Created` → `Running`
  (`process_start`, `MANAGE`) → `Dying` → `Dead`, qui remplacent
  `FLAG_DYING` et `FLAG_DEAD` ; un fil créé dans un processus `Created`
  attend `process_start` (`TS_PARKED`) ; `process_grant` (`MANAGE` sur un
  enfant `Created`, `DUPLICATE` sur la poignée, droits inclus, étiquette
  gardée) ; liste des fils de chaque processus et arbre des processus
  (parent, premier enfant, frères) ; `process_kill` tue le sous-arbre par
  un parcours itératif ; `process_create(quota, bande, notification,
  bits)` lie une notification de fin (`SEND`), signalée à `Dead`, après
  le retour de la limite au compte qui l'avait réservée ; `process_status`
  rend état, cause (`Exited`, `Killed`, `Fault`) et vecteur, code ou
  adresse de la faute, compte et temps de processeur.
- **Démontage incrémental** : un processus mourant entre dans la liste
  de travail de son cœur (`Kernel::reap`, pas de `REAP_STEP` = 64
  unités) : fils sortis de leur file, de leur attente et de la roue puis
  finis (leurs poignées fermées partout), cases et pages de la table,
  projections, entrées des tables de pages, enfants rattachés à son
  parent. La fin du dernier fil d'un processus démarré le termine
  (`Exited(0)`).
- **`silex-sched`** : files d'exécution doublement chaînées
  (`Links::prev`, `RunQueues::remove`) pour sortir un fil en temps
  constant.
- **Noyau** : un pas de démontage à chaque décision de l'ordonnanceur,
  le démontage fini au repos avant `hlt` ; appels 21, 22, 24 et 25
  branchés ; temps de processeur compté au TSC à chaque entrée depuis
  l'anneau 3 ; un appelant dont le processus meurt pendant l'appel ne
  reprend pas.
- **`silex-sys`** : `process_create` avec notification, `process_grant`,
  `process_start`, `process_kill`, `process_status`.
- **`init` de test** : l'enfant est démarré par `process_start` ; après
  sa faute, `init` attend sa notification de fin et lit `process_status`
  : ligne `fault: faulty child killed alone, dead with vector 14 at its
  address` exigée par `boot`, `big-memory` et `kpti-*`.
- Décisions : un mort garde dans son compte l'enregistrement de ses
  enfants vivants (il n'est `Dead` qu'après eux) ; la mort d'une `Memory`
  relâchée par le démontage reste d'un tenant (proportionnelle à sa
  taille).
- Manuel, plan.

## 0.4.39 — 2026-12-08 · « Notification de fin d'un fil »

Jalon 1.5, tâche 7 (suite) : l'écart « notification de fin refusée »
de la tâche 6 est levé.

- **`silex-cap`** : la `ThreadSpec` désigne une notification de fin
  (bits 32 à 63 de `handles`, `SEND` exigé, `end_bits` non nuls ; 0 et 0
  sinon, `InvalidArgument` pour l'un sans l'autre) ; le fil la tient
  (`T_END_NOTIF`, `T_END_BITS`) et `thread_finished` la signale, puis la
  relâche.
- **`init` de test** : la fin des deux fils en attente est attendue par
  leur notification de fin (au lieu d'une boucle de `thread_yield`) ;
  ligne `wait: … , thread ends notified`.
- Mutation : signal retiré de `thread_finished` → le test de l'hôte
  échoue, `boot` dépasse son délai.
- Manuel, plan.

## 0.4.38 — 2026-12-08 · « Notifications, attente avec échéance, repos du cœur »

Jalon 1.5, tâche 7 (première partie).

- **`silex-cap`** : objet `Notification` (`notification_create`,
  `notify` avec `SEND`, `wait` avec `RECEIVE`) : bits rendus et effacés,
  `WouldBlock` pour une échéance 0, sinon attente (`Waited::Block`,
  `thread_block`) : la référence du fil passe à la liste d'attente (ordre
  d'arrivée), qui tient la notification ; échéance inscrite dans la roue
  du cœur (`Kernel.wheels`), servie par `thread_tick` (`TimedOut`) ;
  chaque `notify` réveille le premier arrivé avec tous les bits présents.
  Résultat rangé dans le fil (`thread_take_result`). `thread_should_yield`
  (`need_resched`). `sys_system_stats` (contrôle : `READ` sur la racine
  des interruptions, cœur servi).
- **`silex-sched`** : `Wheel::advance` passe les liens à son rappel (le
  rappel chaîne les fils échus par leur lien de roue).
- **Noyau** : roue servie au battement venu de l'anneau 3 et au repos
  (battement = instant monotone ÷ 10 ms : jamais en avance) ; sans fil
  prêt, le cœur se repose (`dispatch::idle` : état étendu rangé par
  `context::park`, `sti; hlt; cli`, temps de repos compté) — la panique
  `sched: no thread to run` disparaît ; résultat d'une attente posé dans
  le cadre à la reprise ; un réveil plus prioritaire fait céder le fil
  courant au retour de l'appel ; `system_stats` (trames libres et
  totales, ns de repos, un cœur).
- **`silex-sys`** : `notification_create`, `notify`, `wait`,
  `system_stats` ; `Raw` rend tous les registres de résultat.
- **`init` de test** : bits, `WouldBlock`, échéance de 30 ms servie
  pendant le repos et jamais avant, deux fils en attente réveillés dans
  l'ordre d'arrivée ; `system_stats` et ses refus. Ligne `wait: deadline
  never early, waiters woken in order` exigée par `boot`, `big-memory`,
  `kpti-*`.
- Mutations : réveil du dernier arrivé, arrondi inférieur de l'échéance,
  fil réveillé laissé dans la roue, bits non effacés, `need_resched`
  jamais levé (tests de l'hôte) ; repos remplacé par la panique, résultat
  non posé dans le cadre, réveil du dernier, repos non compté (QEMU).
- Manuel, plan (tâche 7 : état).

## 0.4.37 — 2026-12-08 · « Sceau de l'alias : aucun autre PCID ne garde l'ancien droit »

Jalon 1.5 : preuves laissées ouvertes par la tâche 6, aucun défaut trouvé.

- **Contrôle du démarrage** (`userinit::alias_change_proof`) : l'espace
  de la racine, en case, écrit l'alias d'une trame dans la projection
  physique ; inactif, il voit cet alias scellé puis rendu inscriptible.
  À chaque fois sa case de PCID doit avoir disparu, son rechargement doit
  émettre exactement une écriture de `CR3` sans `NOFLUSH` (compteur tenu
  sur la valeur écrite) et ses tables doivent montrer le nouveau droit.
  La ligne `pcid: reused slot kept, …` le dit (`alias seal and unseal
  flushed the other spaces`).
- **Contrôle permanent, indépendant du cache** (`pcid::note_kernel_pcid`) :
  à tout changement de la moitié haute, tout PCID autre que celui de
  `CR3` est noté ; le recharger avec `NOFLUSH` avant de l'avoir vidé
  panique (`pcid: a kernel mapping changed and a PCID that held it was
  reloaded without a flush`). Tenu dans `takeover::load_space` et
  `takeover::load_root`.
- Mutations : `set_alias_writable` sans éviction → `boot`, `kpti-on`,
  `kpti-off` paniquent (`an alias change kept another space's slot`) ;
  éviction du cache retirée et contrôles du démarrage neutralisés → le
  contrôle indépendant panique dans les trois.
- Manuel : guide du développeur, référence.

## 0.4.36 — 2026-12-08 · « Deux processus alternent ; PCID repris prouvé »

Jalon 1.5, tâche 6 et fin du report B : isolation des registres entre
processus, et une case de PCID reprise ne lit plus une page retirée
pendant que son espace était inactif.

- **`init` de test** : crée un enfant (`process_create`), écrit son code
  par une projection RW retirée puis le projette RX chez l'enfant (sceau,
  alias en lecture seule ; une nouvelle projection RW est refusée),
  partage une page, lance un fil chez lui. Les deux, qui ne cèdent
  jamais, alternent en vérifiant `xmm0`, `ymm0`, x87, `r12`–`r15` et
  `fs:0`. Puis, pendant que l'enfant est inactif, `init` retire une page
  qu'il lisait : rechargé, il ne la lit plus (il faute et meurt ; une
  lecture servie serait notée). Ligne `pcid: page removed while inactive
  unreadable after reload`.
- **Noyau** : `pcid::lost_translation` note à part (hors du cache) chaque
  espace qui perd une traduction inactif ; son chargement suivant doit
  être sans `NOFLUSH`, sinon panique. Ligne `pcid: <n> reloads after an
  inactive unmap, all flushed` après `init`. `process_create` et
  `memory_unmap` branchés.
- Mutations : éviction retirée (contrôles du démarrage neutralisés) →
  panique au rechargement, 3 fois sur 3 dans `boot`, `kpti-on`,
  `kpti-off` ; motif de l'enfant faussé → `fpu: FAILED (registers or
  fs:0 seen across processes)`.
- Manuel : guide du développeur, référence.

## 0.4.35 — 2026-12-08 · « Fils préemptés : l'ordonnanceur tourne »

Jalon 1.5, tâche 6 : le noyau ordonnance les fils.

- **Répartiteur** (`kernel/src/dispatch.rs`) : changer de fil = élire le
  suivant (`silex-cap`), charger son espace s'il change, son état étendu
  et sa base de `FS` (`context::switch_to`, la sauvegarde XSAVE tourne
  enfin), sortir vers son cadre. Battement venu de l'anneau 3 : tourniquet
  (`thread_preempt_at_tick`). Une faute, `process_exit` ou la fin du
  dernier fil terminent le processus : la racine rend la main ; un autre
  meurt et le cœur passe au fil suivant.
- **Appels** : `thread_create` (28 ; `ThreadSpec` copiée puis validée,
  cadre `entry`/pile/`arg`), `thread_set_tls` (29), `thread_exit` (30),
  `thread_yield` (31), `clock_now` (70 ; monotone depuis l'entrée du
  noyau, UTC) ; `memory_create` et `memory_map` branchés pour l'`init` de
  test. `silex-sys` : leurs enveloppes.
- **`init` de test** : deux fils qui ne cèdent jamais alternent et
  vérifient chacun `xmm0`, la moitié haute de `ymm0` (AVX), le mot de
  contrôle x87, `r12`–`r15` et `fs:0` ; `thread_set_tls` puis des
  `thread_yield` ; `clock_now`. Lignes `sched: alternated 3 times`,
  `tls: ok`, `fpu: ok`, `clock: utc <s>`, exigées par `boot`,
  `big-memory` et `kpti-*` (texte `FAILED` interdit).
- Mutations : sans sauvegarde XSAVE, ou sans `FS_BASE` au changement de
  fil, `fpu: FAILED` ; sans préemption, délai dépassé ; résultat rendu
  dans `rdx` (preuve du correctif de 0.4.33), `init: stack map FAILED`.
- Plan amendé (écarts de la tâche 6), manuel (guide du développeur,
  référence).

## 0.4.34 — 2026-12-08 · « Fils dans silex-cap : thread_create, files d'exécution »

Jalon 1.5, tâche 6 : la logique des fils dans `silex-cap`, sur l'hôte
(le noyau les branche au commit suivant).

- **`silex-abi::ThreadSpec`** (64 octets, `#[repr(C)]`) et
  `THREAD_SPEC_VERSION` = 1 ; `ThreadSpec::from_bytes`.
- **`sys_thread_create`** : `MAP` sur le processus appelant par son
  indice 1, `MANAGE` sinon ; version, `entry`, pile (alignée sur 16, ses
  16 octets du dessous dans l'espace utilisateur), `fs_base` (moitié
  basse canonique), tampon de messages (`Memory` anonyme ou fenêtre,
  `READ`, `WRITE`, `MAP`, tenue avec la trame de sa page, prise aussitôt),
  notification de fin `NotSupported` jusqu'à la tâche 7. Fil et zone
  XSAVE au compte du processus cible ; poignée chez l'appelant ; rien
  débité par un refus.
- **`thread_set_tls`** (base dans la moitié basse canonique),
  **`thread_ready`**, **`thread_pick`** (bande puis arrivée ; un fil d'un
  processus qui meurt est fini au passage, jamais élu),
  **`thread_preempt_at_tick`**, **`thread_process_dies`** (jamais la
  racine), **`thread_finished`** (compte des fils vivants, `P_THREADS`),
  **`thread_drain`**.
- Enregistrement d'un fil : liens de file et de roue, tampon de messages
  (classe de 512 octets) ; `RunQueues` par cœur dans `Kernel`
  (`CPUS` = 1).
- Cinq tests (champs refusés un à un, droits, tampon de messages rendu
  avec le fil, élection par bande et mourant jamais élu, base de `FS`).

## 0.4.33 — 2026-12-08 · « Résultat d'un appel système dans rdi »

Correctif d'un écart trouvé en route : le noyau rendait le résultat d'un
appel dans `rdx`, alors que la conception (4.4) et le manuel le placent
dans `rdi` (les résultats dans `rdi`, `rsi`, `rdx`, `r10`, `r8`, `r9`).

- `dispatch` : résultat dans `rdi`.
- `silex-sys` : `Raw { rax, rdi }` ; l'enveloppe déclare désormais tous
  les registres d'arguments comme rendus par le noyau (ils pourront
  porter des résultats).
- Aucun appel servi n'avait encore de résultat non nul (`debug_write`
  rend 0) : la preuve vient avec `clock_now` (tâche 6).

## 0.4.32 — 2026-12-08 · « silex-sched : files, tourniquet, roue des échéances »

Jalon 1.5, tâche 6 (logique pure, sur l'hôte et sous Miri).

- Nouvelle crate **`silex-sched`** (`lib/sched/`, `no_std`, sans
  `unsafe`) : `Band` (0 à 3), `RunQueues` (une file par bande, premier
  arrivé premier servi, la bande la plus prioritaire gagne),
  `preempt_at_tick` (tourniquet d'un battement de 10 ms à bande égale,
  jamais pour une bande moins prioritaire, toujours depuis le repos),
  `preempt_on_wake` (bande strictement plus prioritaire), `Wheel` (roue
  de 256 cases d'un battement, chaînage dans les deux sens, insertion et
  retrait en O(1), au plus 256 cases parcourues par avance),
  `tick_at_or_after` (arrondi au supérieur : jamais en avance),
  `elapsed_ns` et `utc_ns` (128 bits, saturés).
- Liens des fils dans leur enregistrement (`Links`) : aucune capacité
  fixe ; une structure par cœur, que le jalon 1.8 multiplie sans
  réécriture.
- Dix tests : bandes, ordre d'arrivée, tourniquet de deux fils qui ne
  cèdent jamais, réveil, échéances au-delà d'un tour, saut de 450
  battements, retrait en tête, au milieu et en queue, échéance passée,
  temps sur 128 bits.
- README et guide du développeur : la crate.

## 0.4.31 — 2026-12-08 · « Plus aucune page exécutable avec un alias inscriptible »

Correctif d'un défaut trouvé en route : les pages de code que le noyau
remplit lui-même pour l'anneau 3 (programme de l'autotest de l'anneau 3,
sonde `wrgsbase`) étaient exécutables par un processus tout en gardant un
alias inscriptible dans la projection physique, contre la règle W^X à
travers les alias (conception 6.3).

- `vmm::seal_kernel_frame` / `vmm::unseal_kernel_frame` : alias en
  lecture seule avant la projection exécutable, rendu inscriptible après
  le retrait, avant de rendre la trame.
- `vmm::check_exec_aliases(espace)` : avant le premier passage à l'anneau 3
  de chaque espace (autotest, sonde, `init`), toute page exécutable par
  l'utilisateur doit avoir un alias en lecture seule ; panique `exec
  alias: frame … executable at … has a writable alias` sinon. L'autotest
  de l'anneau 3 exige ses deux pages exécutables vues.
- `vmm::split_tables` : tables de découpe comptées, déduites du bilan de
  trames de l'autotest de l'anneau 3.
- Manuel : guide du développeur, référence (paniques).

## 0.4.30 — 2026-12-08 · « Vidage du PCID prouvé sans compter sur la TLB »

Jalon 1.5, report de la tâche 5 : le contrôle « un retrait dans un
espace inactif est honoré au rechargement » ne dépend plus de ce que la
TLB matérielle garde (il manquait la faute une fois sur douze sous KVM).

- **Hôte** : `PcidCache` éprouvé contre un modèle de TLB (étiquettes
  PCID et `| 0x800`, génération de chaque projection) : douze espaces
  pour huit cases, chargements, accès des deux vues, retraits dans
  l'espace actif (`invlpg`, puis `INVPCID` ou vidage de la vue
  utilisateur) et inactif, morts d'espaces, pages du noyau changées ;
  huit suites de 50 000 pas, avec et sans `INVPCID`. Toute traduction
  périmée ou d'un autre espace lue fait échouer le test ; il exige aussi
  qu'une part des accès soit servie par la TLB (cases reprises exercées).
- **Noyau** : `pcid::note_kernel_load` et `pcid::note_user_load` comptent
  les écritures de `CR3` sans `NOFLUSH` sur la valeur réellement écrite
  (`takeover::load_space`, `entry::prepare_views`). Contrôle du
  démarrage : le chargement de la case reprise ne vide rien (`panic:
  pcid: a reused slot was loaded with a flush`), celui qui suit le
  retrait dans l'espace inactif vide exactement une fois (`panic: pcid:
  the reload after an inactive unmap did not flush`) ; la relecture de
  la page retirée reste en complément.
- Nouvelle ligne `pcid: reused slot kept, reload after an inactive unmap
  flushed (<k> kernel, <u> user flushes)`, ou `pcid: off` : exigée par
  `boot`, `kpti-on`, `kpti-off` ; `pcid: off` par `kpti-nopcid`.
- Manuel : guide du développeur (PCID par espace), référence (ligne et
  paniques).

## 0.4.29 — 2026-12-08 · « Alias en lecture seule des mémoires scellées »

Jalon 1.5, report de la tâche 5 : une trame qu'un processus peut
exécuter n'est plus inscriptible par aucun alias du noyau (52 scénarios).

- **`silex-paging::set_page_writable`** : pose ou retire le droit
  d'écriture d'une seule page de 4 Kio ; une page de 2 Mio qui la couvre
  est d'abord découpée en 512 pages de mêmes droits et mêmes trames (bit
  `PAT` ramené au bit 7), sans rien changer si la table manque
  (`ProtectError::OutOfFrames`). Quatre tests d'hôte.
- **`silex-cap`** : `Machine::seal_frame` et `Machine::unseal_frame`.
  Le sceau d'une source anonyme, posé désormais **avant** la projection
  (ou la protection) exécutable, prend toutes ses pages et scelle l'alias
  de chacune ; s'il ne peut finir, il rend les alias déjà scellés et rien
  n'est projeté (`OutOfMemory`). À la mort de la mémoire : alias rendu
  inscriptible, trame mise à zéro, puis rendue. La machine simulée panique
  à toute écriture, mise à zéro ou libération d'une trame scellée ; deux
  tests (toutes les pages scellées puis rendues ; échec au milieu, par
  `memory_map` et par `memory_protect`).
- **Noyau** : `vmm::set_alias_writable` (découpe, `invlpg`,
  `pcid::kernel_mapping_changed`). Autotest à chaque démarrage
  (`objects::seal_self_test`, après `caps:`) : alias en lecture seule
  exigé, puis inscriptible à nouveau à la mort de la mémoire.
- **Scénario `seal-alias`** (`selftest-seal-alias`) : le noyau écrit par
  l'alias d'une trame scellée ; faute `(protection violation, write,
  supervisor)` exigée, `seal-alias: STILL WRITABLE` interdit.
- Plan amendé (le report de 0.4.27 est levé) ; manuel : scénario, refus
  du sceau, paniques `seal:`.

## 0.4.28 — 2026-12-08 · « SMEP, SMAP et alias éprouvés »

Jalon 1.5, tâche 5 : trois scénarios de protection (51 scénarios).

- **`smep`** (`selftest-smep`) : dans l'espace de la racine, avant
  `init`, le noyau appelle un `ret` de la page exécutable de la sonde
  `wrgsbase`. Attendu : `smep: calling 0x…`, puis une faute de page
  `(protection violation, instruction fetch, supervisor)`. Interdit :
  `smep: NOT ENFORCED`.
- **`smap`** (`selftest-smap`) : le noyau lit la même page hors
  d'`usercopy`. Faute `(protection violation, read, supervisor)` ;
  interdit : `smap: NOT ENFORCED`.
- **`exec-alias`** (`selftest-exec-alias`) : au chargement d'`init`, le
  noyau écrit par la projection physique dans la première trame de son
  texte (l'octet relu puis réécrit tel quel). Faute `(protection
  violation, write, supervisor)` ; interdit : `exec-alias: STILL
  WRITABLE`.
- **`xtask`** : `supervisor_fault_scenario`, et un test des verdicts. La
  faute exigée, une échappée refusée, une page absente refusée.
  Comptes documentés : 51 scénarios, 40 variantes.

## 0.4.27 — 2026-12-08 · « Le texte d'init reste dans l'image, sans alias inscriptible »

Jalon 1.5, tâche 5 : décision sur les segments en lecture seule
d'`init`. Ils restent projetés directement depuis l'image de démarrage,
sans copie, à trois conditions tenues et testées.

- **(a) Aucune projection inscriptible de l'image** : toute `ReadOnlyRam`
  (image, mémoire du noyau, dérivée) est scellée dès sa naissance,
  `M_WRITERS` reste nul. Test
  `read_only_ram_is_sealed_from_birth_and_never_counts_a_writer`.
- **(b) Alias en lecture seule** : le chargeur passe l'image à
  `map_physical_memory` comme plage non inscriptible
  (`KernelFile::read_only_range`), et le contrôle de la projection
  physique la voit aussi. Le noyau vérifie chaque page
  (`panic: boot image: writable alias at …`).
- **(c) Mécanisme général** : sceau d'une mémoire anonyme (0.4.26).
- **Plan** : la tâche 5 et « Chargement d'`init` » décrivent ce que fait
  le code. L'alias des trames d'une mémoire anonyme scellée est reporté
  au premier chargeur qui en scelle une (`rt::dl`).

## 0.4.26 — 2026-12-08 · « Projections triées, sceau sur compte nul »

Jalon 1.5, tâche 5 : table des projections et sceau.

- **`silex-uspace`** : `MAX_MAPPINGS` = 4096, et `lower_bound` (au plus
  13 comparaisons pour 4096 clés). Le « 12 » du plan était impossible
  (4097 réponses possibles) ; le plan est corrigé.
- **`silex-cap`, table triée** (`maps.rs`) : les projections d'un
  processus sont rangées par adresse dans au plus 8 pages de 512 mots,
  débitées au processus et rendues quand la table rétrécit. Elles
  remplacent la liste chaînée (`P_MAPS`, `MAP_NEXT`). Chevauchement,
  retrait et protection passent par la dichotomie. Au-delà de 4096
  projections : `Exhausted`. Une projection de 0 page est refusée.
- **Compte des projections inscriptibles** : `MAP_WPAGES` par
  projection, `M_WRITERS` sur la source. Il est tenu par `memory_map`,
  `memory_protect` (page par page), `memory_unmap` et la mort d'un
  espace.
- **Sceau** : une projection ou une protection exécutable d'une mémoire
  anonyme (ou d'une fenêtre) est refusée (`Busy`) tant que la source a
  une projection inscriptible, la projection elle-même comprise. Une
  fois acceptée, elle scelle la source. Arène et périphériques restent
  `NotSupported`.
- **Tests** : sceau du plan (P RW sur une fenêtre, Q RX refusé puis
  accepté), comptes rendus au retrait et à la mort, 4096 projections
  puis `Exhausted`. L'oracle `check` vérifie que la table est triée, les
  pages de la table, les pages inscriptibles et `M_WRITERS`.

## 0.4.25 — 2026-12-08 · « Un PCID par espace »

Jalon 1.5, tâche 5 : le cache de PCID est branché.

- **`silex-uspace`** : `PcidCache` garde par case « vue utilisateur à
  vider » (levée quand la case est prise neuve ou par `flush_user_view`,
  baissée par `user_view`). Nouvelle méthode `invalidate_all_but`. Trois
  tests d'hôte.
- **Noyau, `pcid`** : cache du cœur 0. `takeover::load_space` charge un
  espace sous le PCID de sa case : `NOFLUSH` si la case est reprise,
  vidage si elle est neuve. La racine du noyau garde le PCID 0
  (`load_root`). `entry::prepare_views` prend le PCID de l'espace actif
  pour les deux vues (utilisateur : `| 0x800`), et `INVPCID` vise ce PCID.
  `LAST_USER_ROOT` et `FLUSH_USER` disparaissent.
- **Évictions** : un retrait de page dans un espace inactif
  (`KernelMachine::invalidate`, auparavant sans effet) et la mort d'un
  espace (`retire_space`) évincent sa case. Un retrait dans la moitié
  haute (`vmm::unmap`) évince toutes les cases sauf l'active : sous
  tables isolées, les pages du noyau ne sont pas globales.
- **Contrôle du démarrage** : la page de la sonde `wrgsbase` est lue dans
  l'espace de la racine, puis retirée pendant qu'il est inactif. Sa case
  doit avoir disparu, et l'espace rechargé ne doit plus traduire la page.
  Sinon `panic: pcid: …`.

## 0.4.24 — 2026-12-08 · « CR4 construit de rien »

Jalon 1.5, tâche 5 : mineur 4 de la relecture des tâches 1 à 4.

- **`silex-cpufeat`** : `cr4(features, pcid_allowed)` construit `CR4` de
  rien : `PAE` (obligatoire en mode 64 bits), `SMEP`, `SMAP`, `OSFXSR`,
  `OSXMMEXCPT`, `OSXSAVE`, plus `UMIP`, `MCE`, `PGE` et `PCIDE` s'ils sont
  annoncés. Jamais `FSGSBASE`, `PCE`, `TSD`, `LA57` ni aucun autre bit.
  `Cpuid` lit aussi `01H:EDX` (`MCE` bit 7, `PGE` bit 13). Deux tests
  d'hôte, dont un processeur qui annonce tout.
- **Noyau** : `features::init` écrit cette valeur, au lieu d'ajouter des
  bits à celle du micrologiciel, puis la relit (`panic: cpu: CR4 is …`).
  Un micrologiciel qui laisserait `FSGSBASE` levé ne permet plus à un fil
  de changer sa base de `GS` depuis l'anneau 3.
- **Sonde `wrgsbase`** : avant `init`, un fil de la racine exécute
  `wrgsbase` en anneau 3. Il doit fauter (`#UD`) et ce fil seul se
  termine ; `init` tourne ensuite dans le même processus. Si
  l'instruction passe, `panic: cpu: wrgsbase allowed in ring 3`.
  `userinit::run_thread` lance un fil de la racine (sonde et `init`). Le
  contrôle du changement d'espace porte désormais sur ce premier fil
  (`entry: no barrier on the switch to the root's space`).

## 0.4.23 — 2026-12-08 · « Chaque fil a son état étendu, ses bases et sa barrière »

Jalon 1.5, tâche 5, deuxième pas : contexte d'un fil hors de sa
`TrapFrame`.

- **`silex-cap`** : `thread_new(p, xsave_bytes)` prend une zone XSAVE
  (case de slab de 1 à 2048 octets, alignée sur 64, payée par le
  processus) ; `thread_xsave`, `thread_fs_base`. La zone est rendue au
  compte noté dans le fil (`free_paid`) : `XSAVE` écrit la zone entière,
  aucun mot du noyau n'y est rangé.
- **Noyau, `context`** : zone neuve remplie du gabarit avec `XSTATE_BV`
  à zéro (état initial, rien du démarrage) ; au passage à un autre fil,
  `XSAVEOPT` (à défaut `XSAVE`) range l'état chargé, `XRSTOR` charge le
  suivant ; `FS_BASE` = base du fil, `KERNEL_GS_BASE` = 0. Contrôle du
  démarrage : la valeur que l'autotest de l'anneau 3 laisse dans `xmm0`
  ne doit pas atteindre `init`.
- **Noyau, `entry`** : toute sortie vers un espace autre que le dernier
  (racine rendue comprise, `forget_space`) passe par IBPB s'il existe et
  remplit le RSB (seize tours de deux `call`, `lfence`, comme Linux) ;
  contrôle du démarrage sur la sortie vers `init`.

## 0.4.22 — 2026-12-08 · « init tourne à l'anneau 3 dans son espace »

Jalon 1.5, tâche 5, premier pas : objet `Thread`, répartiteur des appels
système, chargement d'`init` depuis l'image de démarrage.

- **`silex-cap`** : objet `Thread` (`thread_new`, `thread_frame`,
  `thread_process`, `put_thread`), payé par le compte de son processus,
  qui le tient et porte sa `TrapFrame` ; `ThreadRef`, comme `ProcessRef`,
  tient son objet et se rend. `install_boot_image` : l'image de démarrage
  est la capacité d'indice 6 de la racine (`ReadOnlyRam`, `READ` et `MAP`).
- **`silex-boot-info`** : `boot_image_frames` convertit l'adresse de
  l'image (projection physique) en adresse physique et nombre de pages.
- **`silex-uspace`** : `init_layout` place `init` (base alignée sur 2 Mio
  dans [4 Gio, 64 Gio), pile de 256 Kio sous une page de garde dans
  [64 Gio, 128 Gio), étendue bornée à 1 Gio).
- **Noyau** : `userinit` charge `init` dans l'espace de la racine (segment
  en lecture seule projeté sans copie depuis l'image, segment inscriptible
  copié, relocations `RELATIVE`, `RELRO` en lecture seule), tire le
  placement de `rdrand` (sinon TSC et ligne `aslr: no rdrand, weak
  entropy`), écrit `user: init entered at <n> ms` et le lance ; `boot: ok`
  reste écrit après `process_exit(0)`, `kernel: init exited (…)` et échec
  sinon.
- **Répartiteur** (`dispatch`) : numéro d'appel ramené dans [0, 80) par
  `Clamp` avant l'aiguillage (Spectre v1) ; `ProcessRef` du fil courant
  prise à l'entrée et rendue avant la sortie ; `process_exit` et
  `debug_write` (fonctionnalité `debug-syscalls`, 4096 octets au plus,
  ASCII imprimable seul) ; une exception venue de l'anneau 3 termine le
  fil, jamais de panique.
- **`entry::run_user` / `return_to_kernel`** : lancement d'un fil et
  retour au noyau, partagés par l'autotest de l'anneau 3 et `init`.
- **`xtask`** : `debug-syscalls` ajoutée à tout noyau de `run` et `test`,
  absente de `dist` ; marque `SILEX-TEST-BUILD: ` refusée par `dist` ;
  `boot`, `big-memory` et les scénarios `kpti-*` attendent `user: init
  entered at ` puis `init: hello`.

## 0.4.21 — 2026-12-08 · « L'image de démarrage ne peut plus couvrir la mémoire du noyau »

Correctif de sécurité (relecture des tâches 1 à 4 du jalon 1.5, I9).

- **Défaut corrigé** : le noyau vérifiait que l'image de démarrage est
  dans de la mémoire `Loader`, pas qu'elle est disjointe de sa propre
  mémoire `Loader` (tables de pages, `BootInfo`, tableau des régions).
  Une erreur du chargeur aurait fait de ces pages une `ReadOnlyRam`
  projetée dans `init` à la tâche 5 : tables du noyau lisibles depuis
  l'anneau 3. Sous carte tronquée, seule une région `Usable` transmise
  était exclue.
- **`silex-boot-info`** : `boot_image_check`, carte tronquée : chaque
  région transmise que l'image touche doit être `Loader` (ni `Usable`, ni
  `Kernel`, ni réservée).
- **Noyau** : `physmap::kernel_frame_in` cherche une trame du texte, des
  données, de la pile, de la racine ou de toute table de pages active
  dans l'image (adresses physiques : `boot_image - PHYS_OFFSET`) ; le
  `BootInfo` et le tableau des régions sont aussi exclus. Paniques
  `boot image: overlaps the kernel <partie>`, `… the boot info`, `… the
  memory map`. La mémoire vive sous carte tronquée reste attestée par la
  projection physique (elle ne couvre que la mémoire vive ; l'image doit
  y être projetée).
- **Chargeur** : fonctionnalités `selftest-bootimg-over-bootinfo` et
  `selftest-bootimg-over-tables` (image annoncée sur la page du
  `BootInfo`, sur la table racine).
- **Scénarios** `bootimg-over-bootinfo` et `bootimg-over-tables` (48
  scénarios) : l'ancien noyau acceptait ces images et ne s'arrêtait
  qu'au format (`bad boot image magic`). Les segments et la pile du noyau
  sont des régions `Kernel`, déjà refusées par le contrôle des régions.

## 0.4.20 — 2026-12-08 · « Un `syscall` sous `USER_TOP` ne fait plus paniquer le noyau »

Correctif de sécurité (relecture des tâches 1 à 4 du jalon 1.5, I1).

- **Défaut corrigé** : un `syscall` placé dans les deux derniers octets de
  la dernière page projetable rend `rip = USER_TOP` ; `exit_to_user`
  paniquait sur `rip >= USER_TOP`. Tout processus pouvait arrêter le
  système d'une instruction.
- **Noyau** : `exit_to_user` ne refuse plus qu'un `rip` non canonique
  (≥ 2^47), que le processeur ne rend jamais (seul un défaut du noyau y
  mène ; panique `entry: return to non-canonical <adresse>`). `USER_TOP`
  sort par `iretq` (la garde de `sysretq` reste `rcx < USER_TOP`) et la
  faute d'exécution arrive à l'anneau 3. Revue des autres contrôles du
  chemin de sortie : `cs`, `ss` et `rflags` sont forcés ou assainis, sans
  panique ; aucune autre valeur venue de l'utilisateur n'atteint une
  panique (le cas d'un `rsp` non canonique rendu par `iretq` reste à la
  passe de correctifs, mineur 1 de la relecture).
- **Autotest de l'anneau 3** : deux étapes de plus — `syscall` à
  `USER_TOP - 2` (cadre de vecteur 256, `rip = rcx = USER_TOP`), puis
  faute de page de l'anneau 3 sur `USER_TOP`. L'ancien garde fait échouer
  `boot` et `kpti-on` en panique.

## 0.4.19 — 2026-12-08 · « Retrait d'une table vide : l'entrée de racine quitte aussi la vue utilisateur »

Correctif de sécurité (relecture des tâches 1 à 4 du jalon 1.5, C1).

- **Défaut corrigé** : tables du noyau isolées, le retrait de la dernière
  projection d'une entrée de racine (`memory_unmap`, `prune_at`) vidait
  l'entrée dans la vue du noyau seulement ; la vue utilisateur gardait un
  pointeur vers la table de niveau 3 rendue à l'allocateur. Une trame
  reprise ensuite (par exemple une `Memory` anonyme projetée en écriture
  par le même processus) aurait été lue comme table de pages par l'anneau
  3 : toute la mémoire physique accessible.
- **`silex-cap`** : `write_table_entry` est le seul chemin des tables de
  la moitié basse vers une entrée de table ; au niveau 4 il passe par
  `write_root_entry` (les deux vues), à la création comme au retrait.
  Aucun autre écrivain d'entrée de racine sous 256 (la moitié haute est
  écrite une fois par `init_process`).
- **Tests** : l'essai d'opérations aléatoires tourne aussi avec les tables
  isolées et vérifie `user_view_ok` de chaque processus vivant à chaque
  pas ; projection puis retrait dans l'essai des racines en paire ;
  l'autotest de l'anneau 3 projette une page seule dans l'entrée 3 de la
  racine, la retire et contrôle la vue avant d'entrer à l'anneau 3
  (`entry: ring-3 self-test setup failed: user view after unmapping a lone
  mapping`). Les trois échouent sur l'ancien code (`kpti-on` et
  `kpti-nopcid` en panique, `kpti-off` inchangé).

## 0.4.18 — 2026-12-08 · « Image de démarrage, exécutables indépendants de la position, heure UTC »

Jalon 1.5, tâche 4.

- **`silex-bootimg`** (nouvelle crate, sans `unsafe`) : format de
  `\silex\boot.img` (en-tête `SILEXIMG`, 64 entrées au plus, nom ASCII,
  fichiers alignés sur 4 Kio sans chevauchement, `init` en premier) ;
  lecture entièrement validée, écriture pour `xtask`.
- **`silex-elf`**, module `pie` : exécutables statiques indépendants de
  la position (`ET_DYN`) ; segments jamais W+X, `PT_GNU_STACK` exigé et
  non exécutable, ni `PT_TLS` ni `PT_INTERP`, table dynamique réduite à
  `DT_RELA`, relocations `R_X86_64_RELATIVE` seules et chacune dans un
  segment inscriptible, plage `PT_GNU_RELRO`.
- **`BootInfo` version 10** : adresse et longueur de l'image de démarrage,
  heure UTC (`GetTime` juste avant la sortie des services de démarrage,
  `efi_time_to_unix`, fuseau non précisé pris pour UTC) et TSC du même
  instant, bit 2 de `flags` (`BOOT_INFO_UTC`) ; `boot_image_check`
  (l'image doit être dans la mémoire `Loader`, réservée ; carte tronquée :
  hors de toute région `Usable` transmise, constaté par le scénario
  `truncate`).
- **Chargeur** : lit `\silex\boot.img` et le laisse en mémoire
  `LOADER_DATA` ; erreur `boot: error: cannot read boot image`.
- **Noyau** : vérifie l'image (adresse, régions `Loader`, pages
  projetées, format) puis `init` (`Pie::parse`) ; lignes `bootimg: 1
  file, init <n> bytes` et `time: utc <secondes>` ; panique `boot image:
  …` sinon.
- **Espace utilisateur** : `user/sys` (`silex-sys` : `_start`,
  enveloppe `syscall`, `process_exit`, `debug_write`, panique vers
  `process_exit(EXIT_PANIC)`) et `user/init` (`init` de test). `xtask`
  les compile en exécutables indépendants de la position
  (`relocation-model=pie`, `-z separate-loadable-segments`, dans
  `target/user`), vérifie chacun avec `silex_elf::pie` et range l'image
  sur chaque partition et dans `dist` ; `clippy-kernel` les vérifie aussi.
- **Scénarios** `corrupt-boot-image` et `invalid-init` : 46 scénarios
  (47 avec le lent) ; `boot` et `big-memory` exigent `bootimg:` et
  `time: utc 1`.
- **Preuves** : rouge d'abord (E0425, E0422, E0560 dans
  `silex-boot-info`) ; mutations tuées : contrôle W+X et contrôle du type
  de relocation retirés (`silex-elf`), contrôles de chevauchement, d'`init`
  en premier, de la table et des noms retirés (`silex-bootimg`), drapeau
  UTC jamais posé, image jamais lue par le chargeur, image jamais
  vérifiée par le noyau, `init` jamais vérifié.
- **Constat** : `GetTime` sous OVMF rend l'heure de l'hôte, fuseau non
  précisé.

## 0.4.17 — 2026-12-08 · « Tables du noyau isolées, protections spéculatives »

Jalon 1.5, tâche 3.

- **Verdict** (`silex-cpufeat`, sans `unsafe`) : `kpti` (tables isolées
  sauf `RDCL_NO` ou AMD et Hygon ; mode imposé par `test-kpti-on` ou
  `test-kpti-off`) et `spec` (IBRS amélioré, automatique ou classique,
  IBPB, `verw` si `MD_CLEAR` et pas `MDS_NO` et `TAA_NO`, IBPB à chaque
  entrée sur AMD 0x17 et 0x19 sans `SRSO_NO`, `BHI_DIS_S` ou boucle de
  purge, SSB) ; valeurs de `SPEC_CTRL`. Lignes `cpu: kpti …` et
  `spec: …`.
- **Isolation** (`kernel/src/entry.rs`, `isolate`) : racine du noyau et
  racine de chaque espace en paire alignée sur 8 Kio (vue du noyau, vue
  utilisateur) ; arbre commun de la vue utilisateur (texte d'entrée,
  paramètres d'entrée, IDT, GDT et TSS, page d'entrée, piles de secours :
  18 pages), contrôlé feuille par feuille (`silex-uspace`,
  `entry_view_allowed`) ; pages du noyau non globales hors du texte
  d'entrée (`silex-paging`, `visit_leaves`), vérifié ; bascules de `CR3`
  à chaque entrée et sortie, et sur les piles de secours ; PCID
  utilisateur 0x800, `NOFLUSH` sauf changement d'espace, mort d'espace
  ou retrait de page sans `INVPCID`. Ligne `kpti: user view holds 18
  kernel pages, all in the entry area`.
- **`silex-cap`** : racine en paire et deux pages au compte quand les
  tables sont isolées (`Machine::user_view_top`, `alloc_pair`,
  `min_process_quota`), entrées de racine sous 256 écrites dans les deux
  vues, `user_view_ok`.
- **GDT, TSS et IDT en lecture seule** dans les deux modes (pages de la
  zone d'entrée ; `ltr` par l'alias inscriptible) ; `CR4.PCIDE` levé dès
  que PCID existe ; `SPEC_CTRL` permanent ou IBRS automatique posés une
  fois.
- **`silex-uspace`** : `PcidCache` (8 PCID par cœur, pour le changement
  de contexte de la tâche 5) et `entry_view_allowed`.
- **Scénarios** `kpti-on`, `kpti-nopcid` (`pcid=off`), `kpti-off` : 44
  scénarios (45 avec le lent) ; `boot` et `big-memory` exigent `cpu: kpti`
  et `spec:`. L'autotest de l'anneau 3 relit la page du noyau après une
  sortie par `iretq` ; le code d'erreur attendu suit le mode (absente si
  isolées). `cargo xtask dist` refuse un noyau qui porte la marque
  `SILEX-TEST-BUILD` des fonctionnalités de test.
- **Constats** : sous KVM sur l'hôte (Intel, `RDCL_NO`) : `kpti off
  (rdcl_no)`, `v2 eibrs`, `mds verw`, `bhi hw`, `ssb exposed` ; le modèle
  `max` de QEMU sans KVM s'annonce AMD et sans PCID : `kpti off (amd)`.
  Les deux modes isolés ne sont donc vus que par les scénarios imposés.
- **Preuves** : rouge d'abord (E0425, E0422 dans `silex-cpufeat`,
  `silex-uspace`, `silex-paging` ; `QuotaExceeded` dans `silex-cap`) ;
  mutations tuées : page de la pile du noyau ajoutée à la vue
  utilisateur, bascule de `CR3` retirée à l'entrée par interruption
  (double faute), vue utilisateur égale à celle du noyau, bit « globale »
  laissé, vue utilisateur non chargée par `iretq` puis par `sysretq`,
  entrée de racine non recopiée dans la vue utilisateur.

## 0.4.16 — 2026-12-08 · « Entrée et sortie de l'anneau 3 »

Jalon 1.5, tâche 2.

- **Points d'entrée et de sortie** (`kernel/src/entry.rs`, section
  `.entry.text`, bornée par `__entry_text_start` et `__entry_text_end`) :
  les 256 points d'entrée des vecteurs y passent depuis `trap.rs` ; venue
  de l'anneau 3, le chemin fait `clac`, `swapgs`, `lfence`, recopie le
  cadre de la pile d'entrée vers la `TrapFrame` du fil courant et passe sur
  la pile du cœur ; `syscall` range un cadre synthétique (vecteur 256).
  Sortie par `sysretq` (cadre de `syscall`, `rip` sous `USER_TOP`) ou par
  `iretq` (cadre recopié sur la pile d'entrée, `cs` et `ss` forcés à ceux
  de l'anneau 3) ; `rflags` assaini dans les deux cas ; `verw` en dernière
  instruction s'il est demandé. Chemin propre aux piles de secours, sans
  `GS`. `clac` aussi à toute entrée depuis l'anneau 0.
- **Zone d'entrée** (`CPU_ENTRY_BASE` = `0xFFFF_FFFF_E400_0000`) : page
  des paramètres d'entrée en lecture seule (choix de protection, tous nuls
  avant la tâche 3), page d'entrée du cœur 0 (bloc sous `GS`, pile
  d'entrée), `TSS.RSP0` fixe ; MSR `STAR`, `LSTAR`, `FMASK`, `GS_BASE`,
  `KERNEL_GS_BASE`, `EFER.SCE`.
- **`silex-uspace`** (nouvelle crate, sans `unsafe`) : bornes de l'espace
  utilisateur, `user_range`, `is_user_address`.
- **Copies** (`kernel/src/usercopy.rs`) : `stac`, `rep movsb`, `clac`,
  table des exceptions ; une faute de page de l'anneau 0 sur une adresse
  utilisateur à une instruction de copie rend `BadAddress`, toute autre
  reste une panique.
- **Spectre v1** : `IndexClamp` dans `silex-abi` (`mask`, `Arithmetic`) ;
  le noyau la fait en `cmp`, `sbb`, `and` ; `silex-cap` masque chaque
  indice de poignée après son contrôle (`Machine: IndexClamp`), et refuse
  désormais un indice au-delà des cases déjà servies.
- **Projections exécutables** : `check_access` permet `EXECUTE`, `pte`
  omet NX pour une page exécutable ; `silex-cap` n'en permet que d'une
  `Memory` qui ne peut plus être projetée en écriture (`ReadOnlyRam`,
  nouvelle fonction `read_only_memory`), `NotSupported` sinon en
  attendant le sceau (tâche 5).
- **Autotest de l'anneau 3** (`kernel/src/usertest.rs`, ligne
  `entry: ok`, exigée par `boot` et `big-memory`) : deux `syscall`
  vérifiés, copies et SMAP (lecture sans `stac` qui faute), faute de page
  sur une page du noyau et `#GP` de `hlt` reçus depuis l'anneau 3,
  battement de la minuterie reçu depuis l'anneau 3 ; tout est rendu.
- **Faits vérifiés** : `SYSRET` et `IRET` lèvent `#GP(0)` sur un `rip`
  non canonique, avant de quitter l'anneau 0 (SDM vol. 2, transcription
  felixcloutier) : la sortie refuse tout `rip` hors de l'espace
  utilisateur.
- **Venue de l'anneau 3 reconnue au sélecteur exact** (`cs` = 0x23 sur
  16 bits) : une interruption sur un vecteur d'exception à code d'erreur
  décale le cadre, et `rsp + 24` est alors `rflags` (bit 5 toujours nul) ;
  le scénario `interrupt-17` l'a montré avec le seul test des deux bits
  bas. Le chemin des piles de secours ne bascule `CR3` qu'en mode isolé :
  le scénario `stack-overflow` a fini en triple faute quand la racine du
  noyau avait le bit 12 levé.
- **Preuves** : rouge d'abord (E0425, E0599) ; mutations tuées : `stac`
  retiré de la copie, `hlt` remplacé par `nop`, `CR4.SMAP` jamais levé,
  `rbx` non rétabli par `sysretq`, `swapgs` de sortie retiré (double
  faute), comparaison du masquage inversée, contrôle d'indice retiré
  dans `slot_of`.

## 0.4.15 — 2026-12-08 · « Processeur : SMEP, SMAP, XSAVE exigés »

Jalon 1.5, tâche 1.

- **`silex-cpufeat`** (nouvelle crate, `lib/cpufeat`, sans `unsafe`,
  testée sur l'hôte et sous Miri) : `Cpuid` (feuilles 01H, 07H.0, 07H.2,
  0DH.1, 8000_0008H, 8000_0021H, MSR `IA32_ARCH_CAPABILITIES`),
  `Features`, `accept` (SMEP, SMAP, XSAVE exigés, dans cet ordre, refus
  nommé), `xcr0` (x87 et SSE, AVX s'il est annoncé, jamais AVX-512),
  `xsave_class` (zone d'un fil en classe de slab 1 024 ou 2 048),
  `Vendor`, `display_family`. Positions des bits vérifiées dans le SDM
  vol. 2A (`CPUID`) et dans Linux (`cpufeatures.h`, `scattered.c`).
- **Noyau** (`kernel/src/features.rs`) : au tout début, avant toute
  allocation et le premier espace d'adressage, refus `panic: unsupported
  CPU: no SMEP` (`no SMAP`, `no XSAVE`) ; sinon `CR4.SMEP`, `CR4.SMAP`,
  `CR4.UMIP` (s'il existe), `CR4.OSFXSR`, `CR4.OSXMMEXCPT`,
  `CR4.OSXSAVE`, `CR0.MP` = 1, `CR0.EM` = `CR0.TS` = 0, `XCR0` ; gabarit
  XSAVE d'un nouveau fil (`fninit`, `MXCSR` = 0x1F80, `xsave64`). Ligne
  `cpu: smep smap umip, xsave 832 bytes` après `caps: ok`.
- **Scénarios** `no-smap` et `no-xsave` (`-cpu …,smap=off`,
  `…,xsave=off`) : refus décrit, code 35, ni `heap: ok` ni `caps: ok` ;
  `boot` et `big-memory` exigent la ligne `cpu:`. 41 scénarios (42 avec
  le lent).
- **Fait vérifié** (« à vérifier » du plan) : QEMU 11.1 sans KVM, modèle
  `max`, offre SMEP, SMAP, UMIP, XSAVE, XSAVEOPT et AVX (même ligne
  `cpu:` qu'avec KVM).
- **Preuves** : rouge d'abord (E0422/E0425, crate vide) ; mutations
  tuées : bit de SMAP décalé, classe XSAVE dès 0 octet, AVX toujours
  levé, famille étendue mal décalée (tests de l'hôte) ; refus retiré du
  noyau → `no-smap` et `no-xsave` échouent (« attente non satisfaite »).
- **Documentation** : manuel (référence : lignes `cpu:` et refus ;
  administrateur : refus ; utilisateur ; développeur : crate et
  scénarios), README.

## 0.4.14 — 2026-12-08 · « Coûts mesurés sur des tours étalés »

- **Défaut constaté** : une suite parallèle sous KVM a échoué sur
  `quota-exhaust` (`coût de création : 64 ns, au-delà de 60 ns sous
  KVM` ; `cost: object 64 ns, lookup 16 ns, destroy 16 ns per handle`) :
  les cinq tours consécutifs ont tous été ralentis par la charge de
  l'hôte, qui dure plus qu'eux.
- **Correction, sans relâcher la borne** : le noyau prend le minimum de
  25 paires de tours, une par battement de la minuterie (étalées sur
  250 ms), le verrou du noyau rendu entre deux paires ; deux tours par
  paire, le premier après `hlt` trouvant le processeur refroidi
  (création à 13 ou 14 ns avec un seul tour par attente).
- **Documentation** : conception 6.3 (« Coûts mesurés sans contrôle »,
  révisé), référence (ligne `cost:`).
- **Mesures** (0.4.14, mêmes méthodes qu'en 0.4.0 et 0.4.8) :
  - noyau (`kernel/src`) : 3 862 lignes de Rust, dont 2 495 hors
    commentaires et lignes vides (3 456 et 2 193 à la 0.4.8) ; hors tests
    et hors commentaires, `lib/cap` 1 394 lignes (1 372), `lib/memobj`
    305 (269), `lib/acpi` 395, `lib/apic` 300 ;
  - `kernel.elf` : 171 240 octets (167 Kio, 150 552 à la 0.4.8) ;
    chargeur `BOOTX64.EFI` : 83 968 octets (82 Kio, inchangé) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    0,8 à 2,5 s avec KVM, 1,1 à 1,2 s sans ; `quota-exhaust` 1,1 à 2,8 s
    avec KVM, 1,5 s sans ;
  - `frames: 59432 free of 59432` (`boot`), 59 431 dans `quota-exhaust`,
    avec et sans KVM (59 438 et 59 436 à la 0.4.8 ; non vérifié trame à
    trame) ;
  - `quota-exhaust` : `quota: exhausted at 59217 pages`, réserve du noyau
    160 trames gardées ;
  - coûts (minimum de 25 paires de tours, TSC) : création d'une
    `Endpoint` 6 ns avec KVM, 66 ns sans ; recherche d'une poignée 1 ns,
    11 ns sans ; destruction 3 ns par poignée (objet tenu par 1 001
    poignées), 19 à 20 ns sans.

## 0.4.13 — 2026-12-08 · « Chaque exclusion de la racine des périphériques éprouvée par l'autotest »

- **Autotest** : la racine des périphériques doit refuser la première et
  la dernière page de chaque région d'un genre exclu, de chaque morceau
  de mémoire réservée par le micrologiciel hors de l'ECAM, des IOAPIC, de
  l'APIC local, des tables ACPI lues et de l'arène, et une page du code,
  des données, de la pile, du tas, de la racine des tables de pages, de
  la dalle (processus racine) et des métadonnées de l'allocateur. Toutes
  sont essayées ; chaque page donnée est écrite
  (`caps: <classe> page 0x… derived from the device root`) avant la
  panique `caps: <n> excluded pages derived from the device root`.
- **Défaut corrigé** : quand le micrologiciel range ses tables ACPI dans
  une région `Reserved` (scénario `acpi-reserved`), les tables lues
  étaient dérivables de la racine ; leurs plages sont désormais exclues.
- **Exclusion retirée** : celle de l'arène DMA, redondante avec sa région
  `Usable` (aucune mutation ne pouvait la montrer utile) ; l'arène reste
  essayée.
- **Mutations sous QEMU** (chacune vue échouer, aucune laissée) : retirer
  `Usable` (régions, métadonnées de l'allocateur, arène, tas, dalle),
  `Kernel` (régions, code, données, pile), `Loader` (régions, racine des
  tables), `AcpiReclaimable`, `AcpiNvs`, `Firmware` (régions),
  `FirmwareReserved` (morceaux à `0xFDDA000` et `0xFEFFC000`), la page de
  l'APIC local, les pages des IOAPIC (`boot`), les tables ACPI
  (`acpi-reserved`) ; adresse d'une sonde inconnue (`caps: probe address
  unknown`).
- **Outils du noyau** : `vmm::physical` (adresse physique d'une adresse
  virtuelle), `frames::metadata`, `apic::table_ranges`,
  `ProcessRef::address`.
- **Documentation** : conception 4.2 et 6.3 (« Chaque exclusion
  éprouvée »), guide du développeur et référence ; la sortie du scénario
  `boot` du README remise à sa valeur réelle (pages vérifiées, trames,
  adresse de l'arène).
- **Mesures** (0.4.13, mêmes méthodes qu'en 0.4.0 et 0.4.8) :
  - noyau (`kernel/src`) : 3 849 lignes de Rust, dont 2 488 hors
    commentaires et lignes vides (3 456 et 2 193 à la 0.4.8) ; hors tests
    et hors commentaires, `lib/cap` 1 394 lignes (1 372), `lib/memobj`
    305 (269), `lib/acpi` 395, `lib/apic` 300 ;
  - `kernel.elf` : 171 200 octets (167 Kio, 150 552 à la 0.4.8) ;
    chargeur `BOOTX64.EFI` : 83 968 octets (82 Kio, inchangé) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    0,8 à 2,5 s avec KVM, 1,1 à 1,2 s sans ;
  - `frames: 59432 free of 59432` (`boot`), 59 431 dans `quota-exhaust`,
    avec et sans KVM (59 438 et 59 436 à la 0.4.8 ; non vérifié trame à
    trame) ;
  - `quota-exhaust` : `quota: exhausted at 59217 pages`, réserve du noyau
    160 trames gardées ;
  - coûts (minimum de cinq tours, TSC) : création d'une `Endpoint` 6 à
    7 ns avec KVM, 72 ns sans ; recherche d'une poignée 1 à 2 ns, 12 ns
    sans ; destruction 3 ns par poignée (objet tenu par 1 001 poignées),
    20 ns sans.

## 0.4.12 — 2026-12-08 · « ECAM tirée de la MCFG, mémoire réservée par le micrologiciel refusée »

- **Faits relevés sous OVMF** (q35, carte UEFI brute à 256 Mio et
  8 Gio, arbre mémoire de QEMU) : `EfiReservedMemoryType` (type 0) couvre
  à la fois l'ECAM, `0xE0000000`–`0xF0000000` (attribut UC), 512 Kio de
  mémoire vive à `0x0FDDA000` (`0x7FDDA000` sous 8 Gio) et
  `0xFEFFC000`–`0xFF000000` ; la mémoire flash, `0xFFC00000`–4 Gio, est de
  type 11 ; l'IOAPIC, le HPET, le RCRB du LPC, la zone de l'APIC local et
  les BAR PCI sont des trous de la carte. La MCFG désigne une ECAM, base
  `0xE0000000`, bus 0 à 255.
- **Défaut corrigé** : depuis 0.4.1, le type 0 était `Firmware`, exclu en
  entier : l'ECAM dont l'étape 2 a besoin n'était pas dérivable.
- **`BootInfo` version 9** : genre `FirmwareReserved` (7) pour
  `EfiReservedMemoryType` ; exclu de la racine des périphériques comme
  `Firmware`, sauf l'ECAM que désigne la MCFG.
- **`silex-acpi`** : lecture de la MCFG, facultative (structures de 16
  octets, disposition de l'en-tête EDK2 ; huit au plus ; dernier bus avant
  le premier ou base non alignée sur 1 Mio : `BadMcfgEntry` ; corps qui
  n'est pas fait de structures entières : `BadLength`) ; sa plage s'ajoute
  aux tables contrôlées. `Ecam::window` ne rend une plage que si le
  premier bus est 0 (sens de la base sans ambiguïté ; la spécification
  PCI Firmware n'a pas été lue). Quatre tests.
- **`silex-memobj::without`** : morceaux d'une plage hors d'une liste de
  trous, sans allocation ; comparé point par point à un modèle sur 4 000
  cas tirés (40 sous Miri).
- **Noyau** : chaque région `FirmwareReserved` est exclue moins les
  fenêtres ECAM. L'autotest dérive la première et la dernière page de
  l'ECAM (puis les ferme) et se voit refuser celles de chaque morceau
  réservé hors de l'ECAM ; il écrit
  `devices: ECAM 0xe0000000-0xf0000000 derivable (1 range), 2 reserved firmware ranges refused`,
  exigée par `boot` et `big-memory` (au moins 2 refusées).
- **Mutations** : sept sur la lecture de la MCFG et les fenêtres, quatre
  sur `without` (deux équivalentes, le code redondant retiré) ; sous QEMU,
  `FirmwareReserved` laissé dérivable (`caps: reserved firmware memory
  page 0xfdda000 derived from the device root`), ECAM non retirée
  (`caps: ECAM page not derivable from the device root`), morceaux
  réservés non essayés (ligne à 0) : toutes vues échouer.
- **Documentation** : conception 4.2, 6.3 (« ECAM tirée de la MCFG », avec
  les faits relevés) et les décisions de 0.3.8 et 0.4.1 qu'elle révise ;
  plan 1.4 ; adresse de l'ECAM de q35 vérifiée dans la conception de
  l'étape 2 ; guides de l'utilisateur (dix-sept lignes), du développeur
  (genres, version, séquence, racine des périphériques, scénarios),
  référence et README.

## 0.4.11 — 2026-12-08 · « Broches des IOAPIC masquées, leurs pages hors de la racine des périphériques »

- **Défaut corrigé** : le jalon 1.3 annonçait que 1.4 masquerait les
  broches des IOAPIC ; rien ne le faisait, et la page de l'IOAPIC de q35
  (`0xFEC00000`) restait dérivable de la racine des périphériques : son
  détenteur pouvait démasquer une broche vers un vecteur du noyau ou en
  livraison NMI, INIT ou SMI.
- **`silex-acpi`** : la MADT rend ses IOAPIC (`Madt::ioapics`, structure
  de type 1 d'après ACPI 6.5 table 5.24 : identifiant, adresse, première
  interruption globale) ; seize au plus, les suivants signalés
  (`ioapics_dropped`) ; une structure plus courte que 12 octets ou des
  registres qui franchiraient une page sont une `BadMadtEntry`. Quatre
  tests.
- **`silex-apic::ioapic`** : indices des registres (fiche technique de
  l'Intel 82093AA, vérifiée : `IOREGSEL` à +0, `IOWIN` à +0x10, version
  au registre 01h, entrée *n* à 10h + 2*n*, masque au bit 16) et
  `mask_all` : nombre de broches lu, chaque entrée masquée sans toucher au
  reste, toutes relues (`StillUnmasked`), plus de 120 broches refusées
  sans rien écrire (`TooManyPins`). Quatre tests sur un IOAPIC simulé.
- **Noyau** : `apic::mask_ioapics`, juste après la prise en main de
  l'APIC local, projette chaque page de registres à `IOAPIC_WINDOW`
  (`0xFFFF_FFFF_F000_2000` ; inscriptible, non exécutable, non cachable,
  non globale ; refusée si elle tombe dans la mémoire vive), masque et
  relit, retire la page. Nouvelle ligne
  `ioapic: 24 pins masked (1 IOAPIC, 0 found unmasked)`. Les pages des
  IOAPIC sont exclues de la racine des périphériques ; au-delà de seize
  IOAPIC, pas de racine (`devices: none, too many IOAPICs`).
- **Autotest** : `caps:` essaie de dériver la première et la dernière page
  de chaque plage exclue inscrite (ici les IOAPIC) et panique
  (`caps: IOAPIC page 0xfec00000 derived from the device root`) si la
  racine ne la refuse pas.
- **Scénario `ioapic-unmasked`** (fonctionnalité
  `selftest-ioapic-unmasked`) : la broche 23 est démasquée (vecteur 0x41)
  avant le masquage, comme un micrologiciel qui l'aurait laissée active ;
  la ligne doit dire `1 found unmasked`. Le scénario `boot` exige la
  ligne ordinaire. 39 scénarios (40 avec le lent), 33 variantes.
- **Mutations** : longueur minimale de la structure, fin des registres,
  signalement du débordement, écriture du masque, relecture, borne des
  broches, bits gardés (hôte) ; masquage retiré (`boot` échoue), compte
  des broches trouvées actives retiré (`ioapic-unmasked` échoue),
  exclusion des IOAPIC retirée (`boot` panique) : toutes vues échouer.
- **Documentation** : conception 4.2, 6.3 (« IOAPIC masqués ») et le
  passage du jalon 1.3 sur les broches laissées actives ; guides de
  l'utilisateur (seize lignes, vingt au plus), du développeur (séquence,
  fenêtre, scénario), référence, administrateur et README.

## 0.4.10 — 2026-12-08 · « Obligations du jalon 1.5 écrites dans son plan »

- **Plan 1.5** : `memory_map` dans un enfant exige `MAP` et `MANAGE` sur
  lui (la règle du code depuis 0.4.5 ; le plan disait que `MANAGE`
  comprenait `MAP`). Travail borné par appel une fois les pages prises à
  la demande (512 entrées écrites ou effacées, 512 pages de tables
  parcourues, `memory_unmap` et `memory_protect` reprenables), table
  triée des projections, au plus 4 096 projections par processus, avec
  leurs preuves. Compte des projections inscriptibles par source
  (`M_WRITERS`), exigé nul par le sceau, avec ses preuves. Le
  répartiteur prend et rend la référence du processus courant.
  `BootInfo` de l'image de démarrage : version 10.
- **Plans 1.5 et 1.8** : les blocs par cœur (`CpuLocal`) sont pris dans
  le tas avant son gel, un par processeur annoncé.
- **Conception** : tableau des appels (`memory_unmap`, `memory_protect`
  en 1.5), décision de ne pas tenir le compte des projections
  inscriptibles dès 1.4 (rien ne le lirait avant le sceau de 1.5, la
  protection page par page en ferait un état de plus), avec son coût.
- Commentaires de tests et intitulés de la conception reformulés.

## 0.4.9 — 2026-12-08 · « Une référence de processus tient son processus »

- **`ProcessRef` tenue** (`silex-cap`) : `Kernel::root` et
  `Kernel::process_of` prennent une référence interne sur le processus ;
  la référence n'est ni copiable ni clonable, se passe par `&ProcessRef`
  et se rend par `Kernel::put`. Gardée au-delà de la destruction de son
  processus, elle ne désigne plus jamais celui qui reprendrait son
  enregistrement : l'enregistrement ne peut pas être rendu tant qu'elle
  existe ; un appel en son nom est refusé (`BadState`).
- `Kernel::outstanding` compte les références non rendues ; l'autotest
  du noyau exige zéro (panique `caps: process reference not returned`).
- Test : processus détruit sous une référence gardée, un autre créé
  (autre case, appel périmé refusé), puis référence rendue (case
  reprise). Prise de la référence retirée, retrait oublié, compteur non
  tenu : le test échoue ; `put` oublié dans l'autotest : `boot` échoue.
- Conception (6.3), guide du développeur et référence mis à jour.

## 0.4.8 — 2026-12-08 · « Propriété sur tous les objets, nombres de scénarios tenus »

- **Propriété aléatoire étendue** (`silex-cap`) : douze opérations (tous
  les genres d'objets, `Memory` anonymes, fenêtres et plages de l'arène,
  `Interrupt`, projections chez soi et chez un autre, retraits,
  protections, copies entre tables, destructions), droits tirés parmi
  ceux de la source, processus morts appelants et destinations ; huit
  graines de 1 500 pas, chaque sorte d'opération réussie au moins une
  fois. Contrôles ajoutés à chaque pas : détenteurs de `RECEIVE` égaux à
  `E_RECEIVERS`, pages présentes sur des trames prises et en nombre égal
  aux pages projetées. L'état de 0.4.0 (aucun contrôle de vie), un
  décrément d'`E_RECEIVERS` oublié et un retrait sans effacement des
  entrées la font échouer.
- **Nombres de scénarios** : 39 scénarios avec le lent, 38 sans, 32
  variantes ; le guide de l'administrateur annonçait 38 avec le lent.
  Un test de `xtask` compare désormais les nombres du README et du guide
  à la suite elle-même.
- Conception (6.3) et guide du développeur mis à jour.
- **Mesures** (0.4.8, mêmes méthodes qu'en 0.4.0) :
  - noyau (`kernel/src`) : 3 456 lignes de Rust, dont 2 193 hors
    commentaires et lignes vides (3 247 et 2 060 à la 0.4.0) ;
    `lib/cap` 1 372 lignes hors tests et hors commentaires (1 190),
    `lib/memobj` 269 (256) ;
  - `kernel.elf` : 150 552 octets (147 Kio, 140 920 à la 0.4.0) ;
    chargeur `BOOTX64.EFI` : 83 968 octets (82 Kio, inchangé) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    0,9 à 1,5 s avec KVM, 1,2 s sans ;
  - `frames: 59438 free of 59438` (`boot`), 59 436 dans `quota-exhaust`,
    avec et sans KVM (59 439 à la 0.4.0 ; non vérifié trame à trame) ;
  - `quota-exhaust` : `quota: exhausted at 59223 pages`, réserve du noyau
    160 trames gardées ;
  - coûts (minimum de cinq tours, TSC) : création d'une `Endpoint` 6 à
    7 ns avec KVM, 71 à 108 ns sans ; recherche d'une poignée 1 à 2 ns,
    12 à 15 ns sans ; destruction 3 ns par poignée (objet tenu par 1 001
    poignées), 20 à 30 ns sans.

## 0.4.7 — 2026-12-08 · « Réserve vérifiée, coûts bornés, MADT tolérante »

- **Tas figé** au début d'`objects::init` (`heap::freeze`, vérifié par un
  bloc d'une page refusé) : il ne prend plus de trame non débitée, la
  réserve du noyau n'a plus à couvrir sa croissance.
- **Réserve du noyau vérifiée** : `quota-exhaust` calcule la réserve
  effective, panique si elle n'est pas entière à l'épuisement du quota et
  écrit `quota: kernel reserve <n> frames kept` ; `xtask` exige au moins
  98 trames, calculé sans le noyau. Une réserve mise à 0 échoue désormais
  sous QEMU.
- **Coûts bornés sous KVM** : minimum de cinq tours dans le noyau ;
  `xtask` exige au plus 60, 20 et 30 ns (création, recherche, destruction
  par poignée) sous KVM, rapporte seulement sans KVM.
- **MADT** : une structure de processeur d'une longueur non standard est
  sautée par son champ de longueur (drapeaux lus s'ils y tiennent, sinon
  processeur compté) au lieu d'arrêter le démarrage (ACPI 6.5, tables
  5.21, 5.22 et 5.34, lues dans la spécification).
- Tests : `silex-acpi` (trois structures non standard puis une normale),
  `xtask` (ligne de la réserve, bornes des coûts) ; sous QEMU, réserve à
  0, tas non figé et création vingt fois plus lente échouent. Chaque
  contrôle montré capable d'échouer.
- Conception (6.3), README, guide du développeur (tas, scénarios, ACPI)
  et référence (lignes `cost:` et `quota: kernel reserve`) mis à jour.

## 0.4.6 — 2026-12-08 · « Sceau, lecture seule et vecteurs en quarantaine »

- **Sceau sur la source** : `FLAG_SEALED` est porté par la mémoire
  anonyme source (une fenêtre partage ses trames) ; `memory_map` et
  `memory_protect` refusent `WRITE` sur une mémoire scellée, par
  quelque poignée ou fenêtre que ce soit. Le jalon 1.5 posera le sceau à
  la première projection exécutable.
- **`ReadOnlyRam` en lecture seule par son genre** : jamais projetée ni
  protégée en écriture, quels que soient les droits de la poignée.
- **Vecteurs MSI pris en tournant** : un vecteur rendu ne revient
  qu'après tous les autres vecteurs libres ; le masquage de la source à
  la fin d'un `Interrupt` est une obligation écrite du jalon 1.6.
- Obligations écrites dans la conception (6.3) : vue utilisateur de KPTI
  (1.5), démontage hors du verrou unique et PAT sur chaque cœur (1.8).
- Tests : sceau posé par une fenêtre de fenêtre puis projection et
  protection en écriture refusées par la source, la fenêtre et la
  sous-fenêtre ; `ReadOnlyRam` ; ordre des vecteurs après un vecteur
  rendu. Chaque contrôle montré capable d'échouer.
- Guide du développeur mis à jour.

## 0.4.5 — 2026-12-08 · « Comptes, tables et travail bornés »

- **`E_RECEIVERS` tenu** : le nombre de poignées portant `RECEIVE` vers
  une `Endpoint` suit chaque poignée posée ou vidée (le jalon 1.6 en tire
  la fin d'un canal).
- **Projeter chez un autre exige `MANAGE`** sur lui : ses tables et
  l'enregistrement sont payés par son compte ; sa poignée de soi suffit
  pour lui-même. `memory_unmap` (et un `memory_map` qui échoue) rend les
  tables devenues vides, chacune après invalidation de son entrée : un
  détenteur de `MAP` ne peut plus remplir le quota d'un processus de
  tables orphelines.
- **Nombre de poignées d'un objet** : `TableFull` à `u32::MAX`, jamais de
  retenue dans l'octet du type.
- **Travail borné sous le verrou** : `MAX_MAP_PAGES` = 512 pages au plus
  par `memory_map`, `memory_unmap`, `memory_protect` (`silex-abi`,
  contrôlé par `silex_memobj::user_range`).
- Tests : un par défaut, reproduit d'abord (compte de `RECEIVE`, refus
  sans `MANAGE`, tables rendues à quatre adresses et table partagée
  gardée jusqu'à sa dernière entrée, invalidation avant chaque table
  rendue, limite du compte, borne des pages) ; chaque contrôle montré
  capable d'échouer.
- Conception (table des appels système, 6.3), guide du développeur et
  référence (`AccessDenied`, `InvalidArgument`, `TableFull`) mis à jour.

## 0.4.4 — 2026-12-08 · « Indices de départ réservés »

- **Défaut corrigé** : `insert_at` rendait libres les indices sautés de
  la table racine. Le premier objet créé par la racine prenait l'indice 4
  (tampon d'image, posé après le 5), et une arène ou une racine des
  périphériques absente laissait son indice au prochain objet du même
  type.
- Les indices 1 (`INIT_SELF`) à 7 (`INIT_ACPI_TABLES`) de la racine sont
  servis vides à sa création, hors de la liste des cases libres, et n'y
  entrent jamais, même fermés ; `insert_at` pose à l'un d'eux, dans
  n'importe quel ordre (`Busy` si la case est occupée, `InvalidArgument`
  hors de la réserve). Une capacité absente se lit `InvalidHandle` pour
  toujours.
- Tests : absences de l'arène et de la racine des périphériques, ordre
  libre, poignée de départ fermée ; autotest `caps: ok` étendu (objet
  créé au-delà de 7, indice de l'arène occupé si et seulement si elle
  existe), qui échoue sous `boot` et `unmapped` avec le comportement de
  0.4.3. Chaque contrôle montré capable d'échouer.
- Conception (6.3), référence (`caps: ok`, `dma: none`, `TableFull`) mises
  à jour.

## 0.4.3 — 2026-12-08 · « Un espace qui meurt est d'abord retiré »

- **Défaut corrigé** : à la mort d'un processus, ses tables de pages et
  les pages qu'il projetait revenaient à l'allocateur sans qu'aucune
  traduction ne soit invalidée, et `invalidate` ignorait les espaces
  inactifs.
- Nouvelle obligation de la machine, `Machine::retire_space` : appelée au
  début de `kill`, avant toute trame rendue ; le noyau ramène le cœur à
  la racine du noyau si l'espace mourant est actif (l'écriture de `CR3`,
  `CR4.PCIDE` nul, vide les entrées non globales et les caches de
  structures : SDM vol. 3A, 4.10.4.1) ; la branche de l'espace inactif
  de `invalidate` est écrite et justifiée ; `objects::init` vérifie que
  `CR4.PCIDE` est nul. `Kernel::space_root` donne la racine d'un
  processus vivant.
- **Arène** : toute dérivation depuis sa racine met la plage à zéro
  (`Machine::zero_frame`) ; un pilote ne voit plus les tampons du
  précédent.
- Tests : journal de la machine simulée (retrait avant la première trame
  rendue), plage de l'arène rendue puis tirée à nouveau (zéro), mise à
  zéro d'une page de la simulation ; autotest `caps: ok` étendu (cœur
  placé dans l'espace d'un processus détruit, plage de l'arène remise à
  zéro). Chaque contrôle montré capable d'échouer, sur l'hôte et sous
  QEMU.
- Conception (6.3 : ce que les PCID et les autres cœurs exigeront),
  guide du développeur et référence (`caps: ok`) mis à jour.

## 0.4.2 — 2026-12-08 · « Un processus mort ne peut plus rien »

- **Défaut corrigé** : `kill` rendait la table et le répertoire d'un
  processus mais laissait sa liste de cases libres et son prochain
  indice. Un processus détruit par une poignée de lui-même, qui appelait
  encore, écrivait dans des trames rendues à l'allocateur ou lisait la
  page physique 0 comme répertoire ; la construction d'un processus qui
  échouait à sa première trame lisait aussi la page 0.
- `ProcessRef` : type opaque fabriqué par `silex-cap` seule
  (`Kernel::root`, `Kernel::process_of`) ; chaque fonction `sys_*`
  résout son appelant par `Kernel::live` (`BadState` s'il est mort), et
  ses processus visés par `Kernel::target` (sauf `process_status`, qui
  lit un mort). `insert`, `new_record` et `charge` refusent un mort ;
  `kill` remet la liste et l'indice à zéro et saute un répertoire nul ;
  le parcours des tables s'arrête sur un espace nul.
- Frontière de confiance en type : `machine`, `Cap::object`, `drain`,
  `lookup_as` deviennent internes ; `lookup`, `account`, `translate`,
  `copy_handle` prennent des `ProcessRef` ; `back_page` prend une poignée
  `Memory` portant `READ`.
- Commentaire `SAFETY` de `KernelMachine` rendu exact (la racine des
  tables du noyau, trame `Loader`, est lue).
- Tests : l'attaque exacte puis chaque appel système (`BadState`), les
  défenses internes, l'échec de construction à chacune des trois trames,
  la propriété des poignées étendue aux processus morts (appelants et
  destinations) avec des droits tirés parmi ceux de la source. Chaque
  contrôle montré capable d'échouer.
- Conception (6.3), guide du développeur et référence (`BadState`) mis à
  jour.

## 0.4.1 — 2026-12-08 · « La racine des périphériques ne se projette plus »

- **Défaut critique corrigé** : depuis 0.3.13, la poignée de la racine
  des périphériques portait `READ`, `WRITE` et `MAP`, et `memory_map` ne
  consultait pas les exclusions : `memory_map(racine, soi, racine des
  périphériques, va, trame du noyau, 1, RW)` projetait en lecture et
  écriture n'importe quelle page de mémoire vive (noyau, tables de pages,
  objets des autres processus), les tables ACPI et l'APIC local.
- Nouveau genre `DeviceRoot` (`silex-memobj`) : la poignée de la racine ne
  porte plus que `DUPLICATE`, `TRANSFER` et `MANAGE` (`DEVICE_ROOT_RIGHTS`)
  et la racine ne donne aucune trame ; ses dérivées (`Device`) reçoivent
  les droits demandés parmi `DEVICE_RIGHTS` (jamais `EXECUTE` ni `DMA`).
- Défense en profondeur : le contrôle des exclusions est en un seul lieu,
  `Kernel::device_range`, par où passent toute dérivation d'un `Device` ou
  de la racine et toute page de périphérique projetée (`Kernel::frame_at`,
  seul chemin d'une `Memory` vers une table de pages).
- `BootInfo` version 8 : `EfiReservedMemoryType` et tout type de mémoire
  inconnu deviennent `Firmware` (exclus) ; seule la MMIO déclarée (types
  11 et 12) reste `Reserved`, dérivable. Le noyau exclut par liste
  positive. Observé sous OVMF : l'ECAM (`0xE0000000`, type 0) est donc
  exclue ; le jalon 1.7 l'autorisera depuis la table ACPI `MCFG`.
- Tests : l'attaque exacte refusée (hôte et autotest `caps: ok`, sur une
  page de l'allocateur et sur la racine des tables du noyau) ; une
  `Memory` de périphérique posée à la main sur une plage exclue jamais
  projetée ; propriété : suites aléatoires de dérivations, projections,
  protections et retraits sur la racine et ses dérivées, aucune trame
  exclue atteinte. Chaque contrôle montré capable d'échouer.
- Conception (4.2, 6.3 : corrections de 0.4.1 et suivantes), README, guide du
  développeur (périphériques, conversion des types UEFI, `BootInfo`
  version 8) et référence (`caps: ok`, `AccessDenied`, droits) mis à jour.

## 0.4.0 — 2026-12-08 · « Objets du noyau et capacités »

- **Fin du jalon 1.4** : objets du noyau, tables de poignées, droits
  décroissants, étiquettes, comptes de pages ; `Memory` de tous les
  genres, arène DMA, racine des périphériques, PAT en `WC`, espaces
  d'adressage sans fil et projections, vecteurs d'interruption et message
  MSI — fonctions du noyau, appelées par l'autotest `caps: ok` et par le
  scénario `quota-exhaust` ; le jalon 1.5 les branchera sur `syscall`.
- Guide du développeur : jalon 1.4 marqué fait, figure 6 (liste des
  poignées d'un objet à travers les tables). Référence : nouvelle section
  « Erreurs et droits du noyau » (les seize codes d'erreur et quand le
  noyau les rend ; les dix droits, ce qu'ils permettent, sur quels types).
  Accueil et guide de l'utilisateur : jalons 1.1 à 1.4 faits.
- README (état, feuille de route) et conception (6.1 : `dma:` et
  `caps: ok` dans la sortie attendue, quinze lignes, dix-neuf au plus ;
  6.2 : jalon 1.4 fait ; 6.3 : lignes relevées, coût de la révocation
  mesuré) mis à jour.
- Test `runner::tests::each_line_is_stamped_when_it_is_read` rendu
  indépendant de la charge (un échec vu pendant `check`) : la seconde
  ligne n'est plus écrite après un `sleep` mais après que la première a
  été vue par la boucle, 300 ms plus tard ; l'écart vérifié ne mesure
  plus le retard du lecteur. Aucune borne relâchée.
- **Mesures** (0.4.0) :
  - noyau (`kernel/src`) : 3 247 lignes de Rust, dont 2 060 hors
    commentaires et lignes vides (2 711 et 1 650 à la 0.3.7) ; la logique
    du jalon est hors du noyau : `lib/cap` 1 190 lignes hors tests,
    `lib/memobj` 256 ;
  - `kernel.elf` : 140 920 octets (138 Kio, 111 576 à la 0.3.7) ;
    chargeur `BOOTX64.EFI` : 83 968 octets (82 Kio, inchangé) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    1,5 s avec KVM, 1,1 à 1,2 s sans ;
  - `frames: 59439 free of 59439`, avec et sans KVM (63 542 à la 0.3.7 :
    les 4 096 trames de l'arène DMA et 7 autres en moins, autant
    que les 29 Kio gagnés par l'image du noyau ; non vérifié trame à
    trame) ;
  - coûts (`quota-exhaust`, TSC) : création d'une `Endpoint` 20 ns avec
    KVM, 360 à 374 ns sans ; recherche d'une poignée 1 à 2 ns, 12 ns
    sans ; destruction 2 à 3 ns par poignée (objet tenu par 1 001
    poignées), 29 ns sans ;
  - `quota: exhausted at 59226 pages` sous 256 Mio.

## 0.3.14 — 2026-12-08 · « Épuisement d'un quota »

- **Jalon 1.4, tâche 7.** Nouveau scénario **`quota-exhaust`**
  (fonctionnalité `selftest-quota`, 38 scénarios, 32 variantes) : un
  processus au quota de tout ce que la racine peut donner crée des
  `Memory` et en prend chaque page par `back_page` jusqu'au refus du
  quota ; l'allocateur de trames ne manque jamais avant ; tout détruit,
  compte racine et trames revenus. Ligne `quota: exhausted at <n> pages,
  frames intact` avec n ≥ 27 320 (mesuré : 59 226 pour 59 439 trames
  libres sous 256 Mio). Nouvelle attente `Expect::AtLeastEnding`.
- Coûts mesurés dans la même variante (ligne `cost:`) : sous KVM,
  création d'une `Endpoint` 20 ns, recherche d'une poignée 2 ns,
  destruction 3 ns par poignée ; sans KVM, 374, 12 et 29 ns.
- `big-memory` exige désormais la ligne `dma:` et `caps: ok` à 8 Gio.
- Tailles des objets vérifiées par `const` asserts dans le noyau.
- Décisions consignées en 6.3 (ce que prouve `quota-exhaust` et ce qu'il
  ne prouve pas, tailles). README (38 scénarios), guide de
  l'administrateur (compte des scénarios et des variantes), guide du
  développeur (tableau des scénarios : `boot`, `truncate`, `unmapped`,
  `big-memory` remis à jour, `quota-exhaust` ajouté) et référence mis à
  jour.

## 0.3.13 — 2026-12-08 · « Périphériques, PAT et interruptions »

- **Jalon 1.4, tâche 6.** Racine des périphériques (indice 2 de la
  racine) : une `Memory` `Device` sur `[0, 2^MAXPHYADDR)`, sans `EXECUTE`
  ni `DMA`, tenue par le noyau ; toute dérivation qui touche la mémoire
  vive, le micrologiciel, la page de l'APIC local ou l'arène est refusée
  (`AccessDenied`), `Reserved` reste dérivable. Sur une carte tronquée ou
  dont de la mémoire vive a été mise de côté, ou au-delà de 128 plages
  exclues, aucune racine n'est posée et le noyau écrit **`devices: none,
  …`** ; les scénarios `truncate` et `unmapped` exigent cette ligne,
  `boot` et `big-memory` l'interdisent.
- PAT : l'entrée 4 est programmée à `WC` au démarrage (`wrmsr`,
  `wbinvd`, TLB vidée entrées globales comprises, relecture ; panique
  `pat: entry 4 not write-combining` sinon). `memory_derive(…, 1)` d'une
  mémoire de périphérique donne des pages `WC` (bit PAT), `UC` par défaut.
- Interruptions : racine (indice 5, vecteurs 33 à 249 ; 250 à 254 gardés
  pour le jalon 1.8, `silex_trap::LAST_MSI_VECTOR`), `interrupt_create`
  (`MANAGE`, cœur 0, plus petit vecteur libre, `Exhausted`, vecteur rendu
  à la destruction), `interrupt_msi_message` (`0xFEE00000 | id << 12`,
  vecteur ; `NotSupported` au-delà de l'identifiant APIC 255).
- `silex-apic` : `pat_with`, `PAT_WC`, `WRITE_COMBINING_PAT_INDEX`,
  `apic_id`, `msi_address`, `msi_data` (3 tests) ; `silex-cap` :
  `install_device_root`, `install_interrupt_root`, objets `Interrupt`
  (7 tests). Formats vérifiés dans le SDM vol. 3A (14.12.3, 14.12.4,
  tableaux 14-10 et 14-11 ; 13.11.1, 13.11.2 ; 13.4.6 ; 2.2.1).
- L'autotest `caps: ok` refuse une page de mémoire vive à la racine des
  périphériques et vérifie le message MSI d'un vecteur créé.
- Décisions consignées en 6.3 ; faits matériels de 1.4 passés de « à
  vérifier » à vérifiés. Guide de l'utilisateur (dix-neuf lignes au
  plus), référence, guide du développeur, README et
  `docs/dependencies.md` mis à jour.

## 0.3.12 — 2026-12-08 · « Espaces d'adressage et projections »

- **Jalon 1.4, tâche 5.** Chaque processus, racine compris, a son espace
  d'adressage : une table de niveau 4 prise sur son compte (le quota
  minimal de 3 pages la comptait déjà), entrées 256 à 511 copiées de la
  racine du noyau, moitié basse vide. `Kernel::new` reçoit la racine du
  noyau.
- `silex-cap` : `memory_map` (`MAP` sur le processus et la mémoire, accès
  avec lecture et inclus dans les droits de la mémoire, exécution
  `NotSupported` jusqu'au jalon 1.5, plage alignée dans l'espace
  utilisateur, chevauchement `Busy`, pages présentes dès le retour, tables
  et enregistrement payés par le processus dont c'est l'espace, rien de
  projeté sans quota), `memory_unmap` (projections entières, trous
  ignorés), `memory_protect` (plage entièrement projetée, jamais au-delà
  des droits de la projection), `process_status` (état
  `PROCESS_CREATED`, pages débitées, limite), `Kernel::translate`. **N9** :
  une projection tient sa `Memory`, dont les trames reviennent au dernier
  retrait. Un processus mort rend projections, tables et racine. Trait
  `Machine` avec `invalidate` (TLB) après chaque entrée retirée ou
  réduite. 9 tests de plus.
- `silex-memobj` : `check_access`, `rights_of_access`, `user_range`,
  encodage des entrées utilisateur (`pte` : présente, utilisateur, jamais
  exécutable ; `UC` par `PCD|PWT`, `WC` par le bit PAT de l'entrée de
  4 Kio, indice vérifié dans le SDM vol. 3A, table 14-11). 3 tests de plus.
  `silex-abi` : `PROCESS_CREATED`, `Rights::union`.
- Noyau : invalidation de la TLB quand l'espace est actif ; l'autotest
  `caps: ok` projette une mémoire dans l'espace du processus de test, la
  détruit, la relit par ses tables, la retire (trames revenues) et lit son
  compte par `process_status`.
- Décisions consignées en 6.3 (parcours des tables dans `silex-cap`, pages
  présentes dès la projection, payeur des tables, tables gardées jusqu'à la
  mort, retrait par projections entières, accès sans lecture refusé,
  invalidation, état `PROCESS_CREATED`). README, guide du développeur
  (appels, objets, figure des dépendances sur deux lignes), référence et
  `docs/dependencies.md` mis à jour.

## 0.3.11 — 2026-12-08 · « Mémoire et arène DMA »

- **Jalon 1.4, tâche 4.** Nouvelle crate `silex-memobj` (`lib/memobj`,
  sans `unsafe`, hôte et Miri) : genres de `Memory` (`Anonymous`,
  `Window`, `Arena`, `Device`, `ReadOnlyRam`), modes de cache (`WC` sur une
  mémoire de périphérique seulement), sous-plages sans dépassement,
  taille bornée à 2²⁴ pages, arbre des pages en nœuds de 512 entrées
  (hauteur 0 à 3, nœuds comptés par `nodes_for`, pris à la demande avec
  la page), exclusions triées et fusionnées de la racine des
  périphériques. 10 tests.
- `silex-cap` : `memory_create` (pages et nœuds débités à la création au
  compte désigné, `MANAGE` exigé sur un autre compte ; trames prises à la
  première utilisation par `Kernel::back_page`, chemin de la future faute
  de page), `memory_derive` (`DUPLICATE`, sous-plage, droits jamais
  agrandis, `DMA` jamais ajouté ; fenêtre qui partage les trames de sa
  source et la garde en vie, fenêtre de fenêtre rapportée à la source ;
  sous-arène), `memory_physical` (`DMA` exigé, arène seulement),
  `handle_info` rend la taille d'une `Memory`, fin d'une mémoire anonyme
  (trames et nœuds rendus et remboursés), `insert_at` pour les indices
  figés de départ, arène déclarée à l'indice 3 de la racine (tenue par le
  noyau, sans `EXECUTE`). 7 tests de plus, dont une suite aléatoire de
  dérivations. `silex-abi` : `Rights::without`.
- `silex-frame-alloc` : `Bootstrap::with_arena` (16 Mio alignés sur 2 Mio
  à la plus basse adresse de la première part qui les contient, jamais
  sous 1 Mio ni sur les métadonnées) et `Bootstrap::pieces` (la région
  privée de l'arène). 3 tests.
- Noyau : arène DMA découpée avant l'amorçage de l'allocateur, mise à
  zéro, nouvelle ligne **`dma: 16 MiB at 0x<adresse>`** après `frames:`
  (dont le total ne la compte plus). Sans place (cartes réduites de
  `truncate` et `unmapped`), le noyau démarre sans arène et écrit
  `dma: none, no 16 MiB contiguous region` (écart au plan, qui prévoyait
  une panique : ces scénarios doivent démarrer) ; les deux scénarios
  exigent cette ligne, `boot` l'interdit.
  L'autotest `caps: ok` prend les pages d'une mémoire anonyme, épuise le
  quota du processus de test par `memory_create`, vérifie `memory_physical`
  refusé sans `DMA` et rendu dans l'arène avec. Le scénario `boot` exige
  la ligne `dma:`.
- Décisions consignées en 6.3 (place de l'arène, démarrage sans arène,
  arène sans `EXECUTE`,
  fenêtres rapportées à la source, exclusions à chaque dérivation, indices
  figés). README, guide de l'utilisateur (quinze lignes, dix-huit au
  plus), référence, guide du développeur (allocateur de trames, objets,
  figure du démarrage, crates) et `docs/dependencies.md` mis à jour.

## 0.3.10 — 2026-12-08 · « Poignées, droits et étiquettes »

- **Jalon 1.4, tâche 3.** Nouvelle crate `silex-cap` (`lib/cap`, sans
  `unsafe`, hôte et Miri) : `Kernel` générique sur la machine, processus
  racine (son compte reçoit les trames libres moins la réserve du noyau),
  objets payés par le compte de leur créateur sur ses pages de slab, tables
  de poignées (répertoire d'une page, pages de 64 cases de 64 octets prises
  à la demande, 32 767 poignées au plus, génération avancée à chaque vidage
  et case retirée à la génération maximale), liste doublement chaînée des
  poignées de chaque objet, morts en boucle par une liste d'attente (aucun
  appel récursif). Fonctions d'appel système : `handle_close`,
  `handle_duplicate` (droits décroissants, `SET_TAG` réservé au détenteur
  de `RECEIVE` ou de `MANAGE` d'une `Endpoint`, poignée étiquetée limitée à
  `SEND`, `DUPLICATE`, `TRANSFER`), `handle_info` (étiquette rendue sur
  preuve seulement), `object_destroy`, `endpoint_create`, `process_create`
  (sans espace d'adressage ; quota minimal 3 pages). 13 tests, dont des
  suites aléatoires (droits jamais agrandis ; listes cohérentes, liens
  symétriques, nombre égal à la longueur, comptes rendus) et une chaîne de
  300 processus détruite sans récursion.
- Noyau : `kernel/src/objects.rs` (machine `KernelMachine` sur la
  projection physique et l'allocateur de trames, verrou `KERNEL`) ; la MADT
  donne le nombre de processeurs à la réserve ; nouvelle ligne
  **`caps: ok`** avant `boot: ok`, écrite par un autotest au nom d'un
  processus de test sans fil (duplication réduite, élargissement refusé,
  poignée fermée refusée, `Endpoint` détenue dans deux tables détruite) ;
  compte racine et trames libres revenus à leur valeur de départ. Le
  scénario `boot` l'exige.
- Écarts au plan consignés en 6.3 : `Kernel` dans `silex-cap`, objet
  `Process` payé par le créateur (quota minimal 3), poignée de soi hors de
  la liste, morts en boucle, étiquette toujours cachée sans preuve,
  `process_create` et l'autotest dès cette tâche.
- README (lignes du noyau, sortie attendue complète), guide de
  l'utilisateur (quatorze lignes, dix-sept au plus), référence (ligne
  `caps: ok`), guide du développeur (section « Objets du noyau et
  capacités », séquence de démarrage, crates, appels « fonction du
  noyau ») et `docs/dependencies.md` mis à jour.

## 0.3.9 — 2026-12-08 · « Comptes de pages et objets par compte »

- **Jalon 1.4, tâche 2.** Nouvelle crate `silex-quota` (`lib/quota`, sans
  `unsafe`, hôte et Miri) : `Account` (limite, pages débitées, pages
  réservées aux comptes enfants), invariant `used + reserved ≤ limit`,
  refus `QuotaExceeded` qui ne change rien, débit et réserve sans
  dépassement arithmétique, remboursement au-delà du débit traité comme une
  faute du noyau ; `kernel_reserve` (une page par tranche de 2 Mio de
  mémoire vive, 16 pour les vues utilisateur, 18 par processeur) et
  `root_limit`. 7 tests, dont une suite aléatoire sur un arbre de comptes
  (40 graines de 400 opérations ; une de 120 sous Miri).
- Nouvelle crate `silex-slab` (`lib/slab`, sans `unsafe`, hôte et Miri) :
  objets du noyau par compte sur des pages physiques vues par mots
  (`PhysMem`) et prises par `FrameSource` ; classes de 64 à 2 048 octets,
  en-tête de 64 octets par page, liste des pages partielles par classe,
  page vide rendue et remboursée, objet mis à zéro à l'allocation,
  `OutOfMemory` sans rien débiter si l'allocateur est vide. Machine simulée
  `sim` (trames dans un tableau de mots, `alloc` seulement) qui panique à
  tout accès hors d'une trame prise, lecture après libération comprise.
  7 tests, dont une
  suite aléatoire (aucun chevauchement, aucune écriture croisée, débit égal
  aux pages tenues).
- `silex-acpi` : la MADT rend le nombre de processeurs annoncés (types 0
  et 9, drapeau `Enabled` ou `Online Capable`) ; une structure de
  processeur de mauvaise longueur rend la MADT invalide. 2 tests.
- Écarts au plan consignés en 6.3 : pages partielles en liste (le « au plus
  une par classe » du plan est faux), partie noyau de la tâche reportée à
  la tâche 3, faute d'appelant.
- README, guide du développeur et `docs/dependencies.md` mis à jour.

## 0.3.8 — 2026-12-08 · « Interface figée et genre `Firmware` »

- **Jalon 1.4, tâche 1.** Nouvelle crate `silex-abi` (`lib/abi`, sans
  `unsafe`, testée sur l'hôte et sous Miri) : les nombres figés pour toute
  l'étape 1 — `Syscall` (42 appels, numéros groupés par dizaine, deux de
  développement), `Error` (codes 1 à 16, `SUCCESS` = 0), `ObjectType` (1 à
  6), `Rights` (dix bits, droits valides par type, droits du créateur sans
  `DMA`, `SELF_PROCESS` = `READ` + `MAP`, `TAGGED`), `Handle` (indice de
  15 bits jamais nul, génération de 17 bits ; une valeur de registre dont
  le haut n'est pas nul est refusée), mot de `handle_info`, mot `info` et
  tampon des messages, indices de départ d'`init`, codes de sortie
  réservés, bandes, accès et modes de cache, bornes de l'espace
  utilisateur. 11 tests.
- **`BootInfo` version 7** : nouveau genre `MemoryKind::Firmware` (6) pour
  les services d'exécution UEFI, la mémoire défectueuse, le code PAL, la
  mémoire persistante et la mémoire non acceptée (types UEFI 5, 6, 8, 13,
  14, 15, vérifiés sur l'énumération d'EDK2) ; hors de la projection
  physique comme `Reserved`, il sera exclu de la racine des périphériques.
  `Reserved` garde la MMIO et `EfiReservedMemoryType`. Chargeur et noyau
  reconstruits sur la version 7.
- Conception (6.3 : décisions prises en réalisant le jalon 1.4), README,
  guide du développeur (crates, conversion des types UEFI, historique des
  versions de `BootInfo`) et `docs/dependencies.md` mis à jour.

## 0.3.7 — 2026-12-08 · « Plans des jalons 1.4 à 1.8 »

- **Plans** : les plans des jalons 1.4 (objets et capacités), 1.5
  (processus et ordonnanceur), 1.6 (messages), 1.7 (`init`) et 1.8
  (plusieurs cœurs) rejoignent `docs/plans/`. Le plan 1.4 numérote ses
  versions à partir de 0.3.8.
- **Conception d'ensemble amendée** pour dire la même chose que les
  plans : types, droits (tableau par type), genres de `Memory` et
  d'`Interrupt`, capacités de départ d'`init` et espace de capacités
  (poignée `u32` à génération, liste des poignées de chaque objet, coûts
  de la révocation, objets sur des pages de slab par compte) en 4.2 ;
  disposition des messages (quatre mots, mot `info`, page de messages par
  fil) en 4.3 ; table des 42 appels système, convention de registres,
  échéances, erreurs, `ThreadSpec`, codes de sortie réservés en 4.4 ;
  isolation des tables du noyau (contre Meltdown) et protections contre
  l'exécution spéculative au jalon 1.5, liste des expositions acceptées
  en 4.6 ; `silex-interleave` à la place de `loom` en 4.7 ; ordre de
  dépendance des jalons et nouvelle répartition (`Interrupt`, `Memory`
  dérivée, processus sans fil en 1.4 ; `Notification` en 1.5) en 6.2 ;
  lignes ajoutées à 6.1, faits du matériel vérifiés et « à vérifier »,
  projection révisée de la taille du noyau en 6.3 ; trois patrons en 7.
  Les 47 silences ou contradictions tranchés par les plans y figurent,
  chacun dans la section qu'il amende, avec sa décision et son coût.
- README des spécifications : `loom` remplacé par `silex-interleave`.
- README (feuille de route, plans) et guide du développeur (appels
  système prévus, marqués comme tels ; jalons ; tests de concurrence)
  mis à jour.
- **Mesures non reprises à 0.3.6**, relevées sur ce commit (code du noyau
  inchangé depuis 0.3.6) :
  - noyau (`kernel/src`) : 2 711 lignes de Rust, dont 1 650 hors
    commentaires et lignes vides (2 536 et 1 552 à la 0.3.0) ;
  - `kernel.elf` : 111 576 octets (109 Kio) ; chargeur `BOOTX64.EFI` :
    83 968 octets (82 Kio) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    1,5 à 2,5 s avec KVM, 1,1 s sans ;
  - `frames: 63542 free of 63542`, avec et sans KVM.

## 0.3.6 — 2026-12-08 · « Ce que les jalons suivants reprendront »

- **Conception, 6.3** : liste de ce que les jalons 1.5 et 1.8 devront
  reprendre du jalon 1.3, sans faute aujourd'hui : écriture du seul champ
  `RSP0` du TSS, `swapgs` à l'entrée et au retour d'une trappe venue du
  niveau 3 et forme « paranoïaque » des chemins IST, fautes en mode
  utilisateur routées vers le processus et non vers une panique, portes
  de niveau 0 gardées, retour de trappe qui rend la pile à reprendre pour
  la préemption (`mov rsp, rax`), compte des battements par cœur, GDT,
  TSS et piles IST par cœur ; plages des tables ACPI gardées pour 1.7.

## 0.3.5 — 2026-12-08 · « Tâches de test bornées par la mémoire »

- **Nombre de cœurs inconnu : une tâche**, comme promis : `test` passait
  `available_parallelism()` réduit à 1 cœur en cas d'erreur, donc deux
  tâches. `default_jobs` prend désormais `Option<NonZeroUsize>`
  (`available_parallelism().ok()`, via `host_default_jobs`) ; `None` donne
  une tâche.
- **Tâches bornées par la mémoire** : au plus une machine virtuelle par
  384 Mio de `MemAvailable` (`/proc/meminfo`, `mem_available_mib` ; 256
  Mio de mémoire de la machine, que `oom` touche entière, et 128 Mio pour
  QEMU et OVMF, `vm_footprint_mib`), et au plus 32 (`MAX_DEFAULT_JOBS`).
  Mesuré sur 16 cœurs (37 scénarios, avec KVM / sans KVM) : 8 tâches
  18,0 s / 14,7 s, 16 tâches 12,9 s / 10,5 s, 32 tâches 10,8 s / 10,0 s,
  48 tâches 11,7 s / 10,5 s. RSS d'une machine de 256 Mio : 170 Mio au
  plus ; `big-memory` (8 Gio) : 123 Mio.
- **Test d'étalonnage utile** : `calibration_takes_four_samples_of_5_ms`,
  qui recopiait deux constantes, devient une propriété : une fenêtre ne
  vide jamais le compte pour toute horloge dont le compte de 100 Hz tient
  sur 32 bits, une horloge lente compte encore 300 décomptes, et
  l'étalonnage coûte 20 ms au plus (ces deux-là vérifiés à la compilation).
- README, guide de l'administrateur, référence et guide du développeur
  mis à jour.

## 0.3.4 — 2026-12-08 · « Interruptions reconnues à l'ISR, LVT entièrement masquée »

- **Toute la LVT masquée** : seule `LINT0` l'était, et OVMF laisse `LINT1`
  en NMI non masquée. `apic::init` masque désormais chaque entrée qui
  existe (minuterie, `LINT0`, `LINT1`, erreur, puis selon le champ « Max
  LVT Entry » du registre de version : compteurs de performance, capteur
  thermique, CMCI — `silex_apic::lvt_entries`, SDM vol. 3A, 13.4.8 et
  figure 13-8 ; écrire une entrée absente fauterait en x2APIC) et les
  relit : panique `apic: LVT entry <décalage> not masked` sinon.
- **Une interruption n'est plus prise pour une exception** : `trap` lit le
  bit du vecteur dans l'ISR de l'APIC (`apic::in_service`) avant toute
  chose, et `silex_trap::classify(vector, in_service)` en tire le rôle.
  Une interruption en service sur un vecteur de 16 à 31 (que l'APIC livre,
  SDM 13.5.2) est annoncée sans lire le cadre : `unexpected interrupt
  (vector n) on an exception vector` (elle passait pour `misaligned trap
  frame`). Le vecteur 32 n'est un battement qu'en service : avant la prise
  en main de l'APIC ou par `int 32`, c'est une interruption inattendue
  (il était compté, puis la fin d'interruption paniquait).
- **IOAPIC** : non touché (Silex n'emploie que MSI et MSI-X) ; une broche
  laissée active par le micrologiciel, vers tout vecteur de 16 à 254,
  finit en panique décrite ; le jalon 1.4 masquera toutes les broches.
- **Registres de l'APIC typés** : `apic::read` et `apic::write` prennent un
  `silex_apic::Register`, qui ne se construit que dans la bibliothèque
  (décalage aligné sur 16 dans la page, MSR de 0x800 à 0x83F, testé pour
  chaque registre, IRR et ISR compris) : l'argument de sûreté vaut par
  construction. Nouveaux registres : version, ICR, `LVT_CMCI`,
  `LVT_THERMAL`, `LVT_PERFORMANCE`, `LVT_LINT1`, `LVT_ERROR`, `isr_bit`,
  `self_interrupt`.
- **Exceptions AMD** : `#HV` (28), `#VC` (29) et `#SX` (30) nommées ; `#VC`
  et `#SX` empilent un code d'erreur (manuel AMD vol. 2, rév. 3.38,
  15.35.5 et 15.12.20), désormais dans `ERROR_CODE_VECTORS` et les points
  d'entrée ; `#HV` n'en a pas (15.36.16).
- **Adresse de faute exacte** : les scénarios `lowhalf` et `page-fault`
  exigent une ligne qui *finit* par `cr2 0x1000` ou `cr2
  0xffffffffd1000000` (`Expect::EndsWith`) ; `cr2 0x10000` n'est plus
  accepté.
- **Deux scénarios** : `interrupt-17` (interruption envoyée à soi par
  l'ICR sur le vecteur 17) et `early-vector-32` ; 37 scénarios rapides, 31
  variantes compilées, 38 avec le lent.
- Manuel (développeur, référence, administrateur), README et conception
  (révision 0.3.4 des décisions de l'APIC) mis à jour.

## 0.3.3 — 2026-12-08 · « Tables ACPI hors de la mémoire vive »

- **Une table illisible n'arrête plus la recherche de la MADT** : une
  entrée de la XSDT dont la signature est illisible (table d'un fabricant
  en mémoire réservée) est passée ; seules une RSDP, une XSDT ou une MADT
  illisibles sont des erreurs.
- **Fenêtre de lecture des tables** : les lectures sont découpées par page
  (`silex_acpi::PageByPage` sur le trait `PageWindow`) ; une page hors de
  la projection physique est projetée le temps de la copie à
  `ACPI_WINDOW` (`0xFFFF_FFFF_F000_1000`), en lecture seule, non
  exécutable, non cachable, puis retirée, sa trame jamais rendue. Une
  RSDP dans la zone du BIOS ou une table en mémoire réservée se lisent
  ainsi ; panique `acpi: table window left mapped` si la fenêtre reste
  projetée.
- **Plages des tables gardées** (`TABLE_RANGES`, pour le jalon 1.7) et
  vérifiées hors des régions `Usable` (`silex_boot_info::overlaps_usable`,
  panique `acpi: table at <adresse> lies in usable memory`).
- **Scénario `acpi-reserved`** : chargeur `selftest-acpi-reserved` qui
  transmet les régions ACPI `Reserved` ; toutes les tables passent par la
  fenêtre (`acpi: table at 0xfe6b014 not readable` avant la révision).
  `silex-acpi` dépend désormais de `silex-arch` (taille de page).
- 35 scénarios rapides (29 variantes compilées) et 1 lent. Manuel, README
  et conception mis à jour.

## 0.3.2 — 2026-12-08 · « Une base de temps vérifiée »

- **Le contrôle des battements n'était pas une preuve du temps** : il
  mesure au même TSC qui a étalonné la minuterie, si bien qu'une
  fréquence du TSC fausse d'un facteur k donnait une minuterie à 100/k Hz
  acceptée. Le manuel dit désormais ce que `timer: 10 ticks` prouve
  (l'accord de la minuterie et du TSC) et ce qu'il ne prouve pas.
- **Feuille `CPUID` 0x16 abandonnée** : le SDM (vol. 1, tableau 21-54) la
  réserve à l'affichage. La feuille 0x15 n'est retenue que complète
  (rapport et fréquence du cristal, tableau 21-53).
- **Le chargeur mesure toujours** le TSC autour de `Stall` et transmet la
  mesure et la valeur de `CPUID` (`BootInfo` version 6, champ
  `cpuid_tsc_hz`, 88 octets).
- **La mesure est la base de temps** (`silex_tsc::choose_tsc_hz`) :
  `CPUID` n'est retenu que s'il s'en écarte de 1 % au plus ; au-delà, la
  mesure l'emporte. Nouvelle ligne `tsc: <n> MHz, measured` (ou
  `cpuid (measured <m> MHz)`, ou `measured (cpuid <n> MHz ignored)`).
- **Fréquence invraisemblable refusée** : hors de 100 MHz à 20 GHz, ou
  absente, panique `timer: implausible TSC frequency <n> Hz` au lieu d'un
  étalonnage qui ne finirait pas (remplace `TSC frequency unknown`).
- **Scénario `tick-wall`** (noyau `selftest-tick-wall`) : le banc relève
  l'instant de lecture de chaque ligne et exige 1,6 à 3 s entre deux
  lignes écrites à 200 battements d'écart (2 s attendues). Relevé : 2000
  à 2006 ms avec et sans KVM, la suite entière en parallèle. Fréquence du
  TSC doublée à la main : `boot` passe, `tick-wall` échoue (4001 ms).
- 34 scénarios rapides (28 variantes compilées) et 1 lent. Manuel (quatre
  guides), README et conception mis à jour ; les lignes du démarrage
  ordinaire passent à treize, seize au plus (le guide de l'utilisateur
  oubliait la ligne des trames laissées de côté).

## 0.3.1 — 2026-12-08 · « Contrôle des battements sûr sous charge »

- **TSC lu avant l'armement** : le contrôle des battements lit le TSC
  avant l'écriture du compte initial qui démarre la minuterie, et non
  plus après ; une pause de la machine virtuelle entre les deux
  raccourcissait la mesure et donnait une fausse panique « trop rapide »
  qui n'était jamais remesurée.
- **Règle des fenêtres revue** (`silex_apic::check_ticks`) : une pause,
  des battements perdus ou un gestionnaire servi en retard ne font
  qu'allonger une fenêtre ; un battement de la fenêtre précédente la
  raccourcit d'une période au plus. Aucune fenêtre hors bornes n'est donc
  un verdict à elle seule, d'un côté ou de l'autre : la première dans les
  bornes conclut, cinq fenêtres au plus ; sinon le verdict est celui de
  la plus courte. Bornes inchangées (80 à 150 ms).
- **Minuterie simulée sur l'hôte** : le contrôle passe par le trait
  `TickTimer`, que le noyau implémente et que les tests simulent (pause
  injectée après l'armement, battements perdus, battement en retard,
  minuterie à 200 et 50 Hz).
- Panique unique : `timer: 10 ticks took <n> ms at best in 5 windows
  (expected 80 to 150)`. Manuel (guide du développeur, référence) et
  conception mis à jour.

## 0.3.0 — 2026-12-08 · « Jalon 1.3 : exceptions, interruptions, minuterie »

Fin du jalon 1.3 (versions 0.2.19 à 0.3.0, locales).

- **Bilan du jalon** : toute exception du noyau décrite au lieu d'une
  triple faute (GDT complète, TSS et trois piles de secours gardées, IDT
  de 256 portes, `silex-trap`) ; tables ACPI lues et vérifiées
  (`silex-acpi`) ; fréquence du TSC par `CPUID` ou mesurée par le
  chargeur (`silex-tsc`, `BootInfo` version 5) ; APIC local en x2APIC ou
  xAPIC, 8259 masqués (`silex-apic`) ; minuterie à 100 Hz étalonnée et
  contrôlée à chaque démarrage ; verrou éprouvé interruptions permises.
  Trois lignes de plus avant `boot: ok` : `traps: ok`,
  `apic: x2apic, timer 100 Hz`, `timer: 10 ticks`. Quatre scénarios de
  plus : `page-fault`, `divide-error`, `stack-overflow`, `no-x2apic`
  (33 rapides et un lent).
- **Manuel** : schéma du chemin d'une interruption (guide du
  développeur, figure 5), « Ce que le jalon 1.3 ajoute », tableau des
  jalons ; référence : vecteurs. README (état, jalons, plans),
  présentation du manuel, guide de l'utilisateur, conception (6.1 :
  sortie attendue ; 6.2 : jalon 1.3 fait).
- **Mesures** (QEMU 256 Mio, hôte de développement, à cette version) :
  - noyau (`kernel/src`) : 2 536 lignes de Rust, dont 1 552 hors
    commentaires et lignes vides (1 592 et 946 à la 0.2.5) ; logique pure
    ajoutée dans `lib/`, hors tests, hors commentaires et lignes vides :
    `silex-trap` 307, `silex-acpi` 229, `silex-apic` 147, `silex-tsc` 45 ;
  - `kernel.elf` : 100 960 octets (99 Kio) ; chargeur `BOOTX64.EFI` :
    83 968 octets (82 Kio) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    0,8 à 1,5 s avec KVM, 1,1 s sans ;
  - `frames: 63544 free of 63544`, avec et sans KVM ;
  - fréquence du TSC mesurée par le chargeur : environ 3,69 GHz ;
    dix battements : 98 à 104 ms observés sous charge.

## 0.2.22 — 2026-12-08 · « La minuterie bat »

- **Jalon 1.3, tâche 4.** Fréquence du TSC lue par le noyau (`CPUID`,
  sinon `BootInfo::tsc_hz`) ; **étalonnage** de la minuterie de l'APIC
  local contre le TSC (diviseur 16, quatre fenêtres de 5 ms, lectures
  encadrées, la mieux encadrée gagne) ; **battement périodique à
  100 Hz** sur le vecteur 32 ; interruptions permises seulement dans
  l'attente `sti; hlt; cli`. Ligne `apic: x2apic, timer 100 Hz`.
- **Contrôle des battements** : dix battements en 80 à 150 ms du TSC de
  l'invité, de l'armement au dixième (TSC relevé par le gestionnaire) ;
  fenêtre trop lente mesurée de nouveau, cinq fois au plus (un battement
  perdu ne peut qu'allonger) ; trop rapide : panique. Ligne
  **`timer: 10 ticks`**. Relevé : 98 à 104 ms sous QEMU sans KVM, quatre
  scénarios à la fois sur deux cœurs (`taskset`), sans nouvelle mesure.
- **Gestionnaire** `timer::tick` : atomiques et fin d'interruption
  seulement (ni allocation, ni verrou, ni attente).
- **Verrou éprouvé interruptions permises**
  (`sync::check_interrupts_with_timer`, silencieux) : masquées pendant la
  tenue et permises au rendu ; deux verrous imbriqués ; battement arrivé
  pendant la tenue (bit de l'IRR) servi seulement au rendu. Le premier
  essai a échoué faute d'une instruction après `sti` avant la relecture du
  compte (fenêtre d'une instruction, SDM vol. 3A, 7.8.1) :
  `cpu::instruction_boundary`.
- **`silex-apic`** : entrées de la minuterie, diviseur, étalonnage
  (`timer_hz`, `initial_count`), verdict sur les battements
  (`judge_ticks`, `TickVerdict`). 15 tests (7 vus en échec d'abord).
- Scénarios `boot`, `big-memory` et `no-x2apic` : nouvelles lignes,
  vues manquantes avec le noyau de la 0.2.21.
- Mutations détectées : verrou sans `cli` (`sync: interrupts enabled
  while a lock is held`), rendu sans `sti` (`… not enabled again after
  unlock`), rendu toujours avec `sti` (`… after the banner's unlock`),
  battement à 200 Hz (`10 ticks took 50 ms`), à 50 Hz (`200 ms in each of
  5 windows`) ; sans fin d'interruption, le scénario `boot` échoue sur
  son délai.
- Manuel (guide du développeur : minuterie, séquence, scénarios ;
  référence : lignes, paniques `timer:` et `sync:`, valeurs fixes ;
  guides de l'utilisateur et de l'administrateur), README, conception
  (6.3, verrous ; écart au plan : contrôle du verrou après la minuterie).

## 0.2.21 — 2026-12-08 · « APIC local »

- **Jalon 1.3, tâche 3.** Le noyau masque les deux 8259 hérités, lit et
  vérifie les tables ACPI (RSDP transmise par le chargeur, XSDT, MADT ;
  panique `acpi: …` sinon), compare l'adresse de l'APIC donnée par la MADT
  à celle d'`IA32_APIC_BASE`, puis prend l'APIC local en mode **x2APIC**
  (registres par MSR) ou, à défaut, **xAPIC** : page des registres
  projetée à `XAPIC_BASE` (`0xFFFF_FFFF_F000_0000`), non exécutable, non
  cachable, après vérification que l'entrée 3 de la PAT est UC. Priorité
  0, LINT0 masquée, APIC activé avec le vecteur parasite 255, registre
  relu. Nouvelle ligne **`apic: x2apic`** (ou `apic: xapic`).
- **`silex-apic`** (`lib/apic`, nouvelle crate de logique) : registres
  xAPIC et MSR x2APIC, choix du mode par `CPUID`, `IA32_APIC_BASE`,
  registre du vecteur parasite, bit de l'IRR d'un vecteur, entrée de la
  PAT. 7 tests.
- **`silex-paging`** : `PageFlags::uncached` (bits `PCD` et `PWT`), relu
  par la traduction ; test de l'encodage d'une feuille non cachable.
- **Scénario `no-x2apic`** : QEMU sans x2APIC (`-cpu …,x2apic=off`,
  nouveau champ `Scenario::cpu_flags`, `QemuCommand::cpu_flags`), le
  noyau prend le mode xAPIC ; `boot` et `big-memory` attendent
  `apic: x2apic` (QEMU l'offre avec et sans KVM). 33 scénarios rapides et
  un lent.
- Tests et scénarios écrits avant le code et vus en échec (7 sur 7 pour
  `silex-apic`, feuille non cachable, 3 tests de `xtask`, `boot` et
  `no-x2apic` sans la ligne `apic:`) ; mutations détectées : x2APIC jamais
  choisi (`boot` échoue), page xAPIC non projetée (faute de page décrite
  dans `no-x2apic`), propriété `x2apic=off` non transmise à QEMU
  (`no-x2apic` voit `apic: x2apic`, test de `xtask` en échec).
- Manuel (guide du développeur : APIC local, séquence de démarrage,
  crates, scénarios ; référence : ligne `apic:`, paniques `acpi:` et
  `apic:` ; guides de l'utilisateur et de l'administrateur), README,
  conception (6.3).

## 0.2.20 — 2026-12-08 · « Tables ACPI et fréquence du TSC »

- **Jalon 1.3, tâche 2.** **`silex-acpi`** (`lib/acpi`, nouvelle crate de
  logique, hôte et Miri) : RSDP (révision 2 ou plus), XSDT et MADT lues
  sur un trait `PhysicalMemory`, chacune vérifiée (signature, longueur
  bornée à 1 Mio avant toute lecture du corps et cohérente avec le
  contenu, pas de débordement de l'espace d'adressage, somme de
  contrôle) ; adresse de l'APIC local (remplacement de type 5 compris),
  drapeau `PCAT_COMPAT`, plages lues ; erreurs typées, jamais de panique,
  aucune allocation. 25 tests sur des tables fabriquées, valides et
  malformées.
- **`silex-tsc`** (`lib/tsc`, nouvelle crate de logique) : fréquence du
  TSC par `CPUID` (feuille 0x15, puis 0x16, jamais au-delà de la plus
  haute feuille annoncée), par la mesure du chargeur (plus court des
  échantillons), conversion d'une durée en cycles. 7 tests.
- **Chargeur** : si `CPUID` ne donne pas la fréquence du TSC, il la
  mesure par `lfence; rdtsc` autour de trois appels à `Stall` de 10 ms et
  la transmet dans **`BootInfo::tsc_hz`** (nouveau champ, décalage 72 ;
  `BootInfo` passe à 80 octets, **version 5**) ; 0 sinon.
- Relevé sous QEMU : la plus haute feuille `CPUID` est 0x23 avec KVM
  (feuilles 0x15 et 0x16 nulles) et 0x0d sans KVM (la feuille 0x15 y rend
  des valeurs sans sens, d'où la borne) ; la mesure du chargeur sert dans
  les deux cas : 3 687 560 600 Hz avec KVM, 3 692 069 200 Hz sans.
- Tests écrits avant le code et vus en échec (24 sur 25 pour
  `silex-acpi`, 6 sur 6 pour `silex-tsc`, disposition de `BootInfo`) ;
  mutations détectées : borne de 1 Mio retirée (le test de la longueur
  géante, qui ne la touchait pas, a été corrigé pour la viser), somme de
  contrôle ignorée, lecture des feuilles sans la borne, plus long
  échantillon retenu.
- Manuel (guide du développeur : crates, étapes du chargeur, `BootInfo` ;
  référence : valeurs fixes), README, conception (6.3),
  `docs/dependencies.md`.

## 0.2.19 — 2026-12-08 · « Exceptions décrites »

- **Jalon 1.3, tâche 1** : le noyau attrape toute exception du processeur
  et la décrit sur le port série au lieu de finir en triple faute :
  `panic: <nom> at rip <adresse>[, error <code>]`, et pour une faute de
  page le sens du code d'erreur et `cr2` ; une faute dans la page de garde
  de la pile du noyau est annoncée `kernel stack overflow`.
- **`silex-trap`** (`lib/trap`, nouvelle crate de logique, hôte et Miri) :
  format de `TrapFrame` (176 octets), exceptions 0 à 31 (nom, mnémonique,
  code d'erreur, table 7-1 du SDM), bits du code d'erreur d'une faute de
  page, description d'une faute, vecteurs (0–31 exceptions, 32 minuterie,
  33–254 libres, 255 parasite), piles de secours par vecteur, encodage de
  la GDT, du descripteur de TSS, du TSS et des portes de l'IDT.
- **GDT complète** (nul, code et données du noyau, données et code
  utilisateur, TSS) dans l'ordre de `SYSCALL`/`SYSRET`, en `.data` (`ltr`
  y écrit) ; **TSS** avec trois **piles de secours** de 16 Kio (double
  faute, NMI, erreur machine) prises dans l'allocateur de trames, chacune
  au-dessus d'une page de garde vérifiée non projetée ; **IDT de 256
  portes** chargée dès l'entrée du noyau, points d'entrée en
  `global_asm!`, chemin commun unique, liste des codes d'erreur partagée
  avec la crate, cadre mal aligné détecté.
- **Autotest du point d'arrêt** à chaque démarrage (`int3`, cadre relu,
  registres restaurés) : nouvelle ligne `traps: ok`.
- **Scénarios** : `page-fault`, `divide-error`, `stack-overflow` (double
  faute servie sur sa pile de secours) ; `lowhalf` attend désormais la
  faute de page décrite (`cr2 0x1000`, code 35) au lieu d'une triple
  faute ; `boot` et `big-memory` attendent `traps: ok`. 32 scénarios
  rapides et un lent, 27 variantes compilées.
- **Règle des gestionnaires** écrite dans la conception : ni allocation ni
  verrou dans un gestionnaire d'interruption (plus stricte que ce que le
  verrou permettait).
- Tests et scénarios écrits avant le code et vus en échec ; mutations
  (code d'erreur de `#PF` oublié, `rax` non relevé ou non restauré, double
  faute sans pile de secours) toutes détectées.
- Manuel (guide du développeur : section « Exceptions et interruptions »,
  séquence de démarrage, scénarios ; référence : `traps: ok`, paniques des
  exceptions ; guides de l'utilisateur et de l'administrateur, dont
  l'exemple de `cargo xtask test` avec la règle de 0.2.17), README,
  conception (4.6, 6.3), `docs/dependencies.md`.

## 0.2.18 — 2026-12-08 · « Archive des seuls fichiers suivis »

- **`NOTICE` dans l'archive** : `cargo xtask dist` joint le fichier
  `NOTICE` de la racine (ressources tierces et leurs licences) aux
  licences, notes et à `docs/dependencies.md`.
- **Seuls les fichiers suivis par git** de `docs/manual`, `docs/design` et
  `docs/plans` entrent dans l'archive (`git ls-files -z`) : une page de
  maquette générée et ignorée (`docs/design/desktop/mockups/*.html`) n'y
  glisse plus. Un dossier sans fichier suivi ou un dépôt où `git ls-files`
  échoue arrête `dist` avant l'archivage. Les entrées de dossiers des
  documents ne figurent plus dans l'archive, seulement leurs fichiers.
- **Preuve** : tests de l'hôte écrits avant le code, vus en échec (`NOTICE`
  absent, page ignorée archivée, liste vide), sur un dépôt git factice ;
  sur une copie du dépôt, deux `cargo xtask dist`, sans puis avec une page
  ignorée dans `docs/design/desktop/mockups/`, donnent la même archive
  (même empreinte SHA-256), sans cette page et avec `NOTICE`.
- README, guides de l'utilisateur, de l'administrateur et du développeur,
  référence mis à jour.

## 0.2.17 — 2026-12-08 · « Deux scénarios par cœur »

- **Règle des tâches revue d'après des mesures** : `cargo xtask test`
  lance par défaut deux scénarios par cœur disponible (un seul si le
  nombre de cœurs est inconnu), au lieu de la moitié des cœurs. Sur
  2 cœurs, l'ancienne règle n'en lançait qu'un, quatre fois plus lent.
- **Mesures** (29 scénarios, machine réduite par `taskset`, durée totale
  avec KVM / sans KVM) : 2 cœurs, 1 tâche 91,1 s / 75,6 s, 2 tâches
  49,4 s / 38,9 s, 4 tâches 27,8 s / 26,8 s, 6 tâches 23,6 s / 24,8 s,
  8 tâches 21,5 s / 25,2 s ; 4 cœurs, 1 tâche 90,7 s / 76,4 s, 4 tâches
  26,1 s / 21,9 s, 8 tâches 17,5 s / 16,7 s. Sans KVM, le gain s'arrête
  vers trois tâches par cœur ; deux par cœur en prennent presque tout et
  laissent de la marge aux scénarios sensibles au temps.
- **Stabilité** : à la nouvelle règle, 5 suites de suite dans chacune des
  quatre configurations (2 et 4 cœurs, avec et sans KVM), toutes vertes
 .
- Test de la règle écrit avant elle (`default_jobs`), mesures dans sa
  documentation ; README, guide de l'administrateur, guide du développeur
  et référence mis à jour.

## 0.2.16 — 2026-12-08 · « Plan du jalon 1.3 »

- **Plan du jalon 1.3** (exceptions, interruptions, minuterie) versé dans
  `docs/plans/2026-12-07-silex-jalon-1.3-interruptions.md`, accordé aux
  documents d'étape : battement de 10 ms (résolution des échéances N4 et
  des budgets N13), TSC étalonné pour `clock_now` et l'heure UTC (N5),
  `silex-acpi` réutilisable par l'étape 2 (`MCFG`) et pages des tables
  gardées pour `init` (N10), page de l'APIC local réservée au noyau,
  vecteurs 33 à 254 pour MSI.
- **Étalonnage sans PIT** : à défaut de CPUID, la fréquence du TSC est
  mesurée par le chargeur contre le service UEFI `Stall` et transmise
  dans `BootInfo` (le PIT est un anti-objectif de la conception).
- **Verrou et interruptions** : le chemin « interruptions permises,
  masquées pendant la tenue, permises de nouveau au rendu », non
  éprouvable au jalon 1.2, devient un contrôle de démarrage du jalon 1.3
  (verrous imbriqués et battement différé compris).
- Versions intermédiaires du jalon à partir de 0.2.17, locales.
- README (plans des jalons 1.1 à 1.3), guide du développeur (jalon 1.3).

## 0.2.15 — 2026-12-08 · « Sept étapes : spécifications et conception amendée »

- **Spécifications des étapes 2 à 7** versées dans `docs/design/` :
  `README.md` (ordre des étapes, système minimal viable, décisions
  transversales, règle multi-fil, localisation, ajouts au noyau N1 à N19,
  publication) et un document par étape — pilotes, fichiers et terminal,
  bibliothèque standard, compilateur, bureau, réseau et pare-feu —,
  approuvés le 2026-12-08, reliés entre eux par des liens relatifs.
- **Nouvel ordre** : 1 noyau, 2 pilotes, 3 fichiers et terminal, 4
  bibliothèque standard, 5 compilateur (« Silex construit Silex »,
  système minimal viable, 0.33.0), 6 bureau développé sur Silex, 7
  réseau, pare-feu et SSH ; versions 0.1.0 à 0.49.0.
- **Conception d'ensemble amendée** : intention et priorités (sécurité,
  performance, légèreté, qualité, stabilité, beauté) ; autorisations
  explicites par un courtier, invite infalsifiable (focus initial sur
  « Refuser », `Entrée` n'accorde rien), quotas, droits réseau jusqu'au
  port, pare-feu, bac à sable (Fichiers ne lit pas les dossiers des
  autres applications) ; droit `DMA`, étiquettes de 64 bits, révocation
  par étiquette, fils, attente par adresse ; une trentaine d'appels
  système ; pas d'`async` dans `rt` ni dans les services ; règle
  « stable » amendée citée de l'étape 4 ; multi-fil, localisation,
  licences permissives (0BSD comprise ; SIL OFL pour les polices) ;
  dépôt, `toolchain/`, `assets/` ; feuille de route en sept étapes ;
  ajouts N1 à N19 répartis sur les jalons 1.4 à 1.8 ; nouveaux patrons ;
  publication : seule 0.1.0 publiée, porte de qualité locale
  (`cargo xtask check`, suite sans KVM, `cargo xtask dist`).
- **Corrections des documents d'étape** à l'intégration : statut et
  liens ; libellé unique du troisième choix (« Tant que l'application est
  ouverte ») aussi dans l'invite texte, où `Entrée` ne choisit rien ;
  deux points laissés au plan de l'étape 3 ; 8 Gio de mémoire physique
  constatés depuis 0.2.13 (reste : espaces d'adressage de plusieurs Gio,
  jalon 1.5) ; mesures « consignées » et non « publiées » ; une seule
  mention de l'inspiration de la boîte à outils.
- **README** : objectif et principes, état (0.2.5 locale), feuille de
  route en sept étapes avec versions, jalons 1.4 à 1.8 avec leurs ajouts,
  règle de publication, liens vers les spécifications et la charte ;
  l'intégration continue ne tourne plus avant la publication du bureau.
- **Manuel** : accueil (principes, sept étapes, services prévus,
  schéma des couches), guide de l'utilisateur (feuille de route, « Ce qui
  vient », versions publiées), guide de l'administrateur (publication
  réécrite, porte locale, chaîne de l'étape 4 annoncée, sécurité « pas
  encore » complétée), guide du développeur (ajouts N1 à N19, attente
  vers le bas, copier puis valider, patrons, tests prévus, conventions,
  jalons), glossaire (bac à sable, capacité réseau, catalogue, courtier,
  étape et jalon, invite du système, quota, schéma de couleurs,
  sélecteur de fichiers).

## 0.2.14 — 2026-12-08 · « Charte graphique du bureau, icônes et polices »

- **Charte du bureau versée** dans `docs/design/desktop/` : `charte.md`
  (intention, couleurs des deux thèmes et des six schémas, typographie,
  grille, icônes, composants et états, sécurité visible — demandes
  d'autorisation, indicateurs, sélecteur, pare-feu, stockage —,
  Réglages, localisation, besoins de la boîte à outils) et son
  `README.md`. Demande d'autorisation : quatre choix dans l'ordre
  « Refuser », « Cette fois », « Tant que l'application est ouverte »,
  « Toujours », focus initial sur « Refuser », `Entrée` n'accorde rien.
  Fichiers ne lit pas les dossiers des autres applications : leur
  gestion est dans Réglages › Applications.
- **Sources versées** : `tokens.toml` (jetons que lira la boîte à
  outils), `outils/sources.toml`, `outils/dimensions.toml`,
  `outils/retouches.toml` (retouches déclarées de sept icônes), gabarits
  des maquettes (`mockups/src/`) et `mockups/silex.css`.
  `outils/construire.py` et `outils/capturer.sh` sont versés comme
  outils de documentation (Python, Chromium), pas comme étapes de
  construction : `cargo xtask check` n'en dépend pas, et la dérivation
  passe dans `xtask` au jalon 6.1. Les pages assemblées, `tokens.css`
  et les captures se régénèrent et sont ignorées par Git
  (`.gitignore`) ; `construire.py` relancé redonne `tokens.toml` et
  `charte.md` à l'octet près.
- **Ressources tierces** : 73 icônes IconPark (Apache-2.0, commit amont
  `8dc132da`, fichiers intacts, modifications des images dérivées
  déclarées dans `mockups/icons/NOTICE`) et les polices Atkinson
  Hyperlegible Next 2.001 et JetBrains Mono 2.211 (SIL OFL 1.1, sans
  modification), avec leurs licences et leurs `NOTICE`. Nouveau fichier
  `NOTICE` à la racine ; `docs/dependencies.md` gagne les sections
  « Ressources tierces » (origine, commit, licence, modifications,
  raison) et « Outils de conception », et la règle : une licence
  « à vérifier » l'est au jalon qui introduit la dépendance.
- **Publication** : seule 0.1.0 est publiée ; les versions suivantes
  restent locales jusqu'au bureau (manuel, page d'accueil).
- README (licence et ressources tierces), manuel (accueil : version et
  licence ; guide du développeur : carte du dépôt).

## 0.2.13 — 2026-12-07 · « Silex avec 8 Gio de mémoire »

- **Scénario `big-memory`** (rapide) : le noyau et le chargeur ordinaires,
  QEMU lancé avec 8 Gio (`-m 8192M`, 32 fois les 256 Mio des autres
  scénarios). Il exige `memory: <n> MiB usable` avec 7936 ≤ n ≤ 8192,
  les contrôles de pagination (moitié basse retirée, alias, non-RAM,
  régions utilisables projetées), `frames: <n> free of <m>` avec
  n ≥ 2 011 299 (`BIG_MEMORY_MIN_FRAMES` : les trames de 7936 Mio, moins
  1 % pour les métadonnées) et m ≤ 2 097 152 (les trames de 8 Gio),
  `heap: ok` et `boot: ok`. Il prouve que les métadonnées de
  l'allocateur de trames (12 octets par trame, 25 Mio ici) et la
  projection physique tiennent bien au-delà de 256 Mio.
- **Résultat** : aucun défaut révélé. Relevé avec et sans KVM :
  `memory: 8185 MiB usable`, `frames: 2087673 free of 2087673`, `heap:
  ok`, `boot: ok`, en 0,6 à 2,4 s avec KVM et 1,0 s sans (aussi sur
  4 cœurs sans KVM, délai de 180 s). QEMU n'occupe qu'environ 124 Mio
  (KVM) à 145 Mio (sans KVM) de mémoire de l'hôte : celle de l'invité
  n'est allouée qu'à la première écriture.
- **Mémoire par scénario** : `Scenario::memory_mib` (`MEMORY_MIB`,
  256 Mio, pour tous sauf `big-memory`), `QemuCommand::memory_mib`, testés.
  L'attente `Expect::Frames` borne aussi le total `m` (au plus les trames
  de la mémoire de la machine), pour tous les scénarios qui l'emploient.
- **Comptes** : 29 scénarios rapides et un lent, 30 en tout
  (`test` : `29 scénarios, 8 à la fois au plus`, 16,4 s ; aucune
  variante de plus, 24). README, guide de l'administrateur (listing
  mesuré), guide du développeur (tableau des scénarios), référence,
  guide de l'utilisateur et conception mis à jour.

## 0.2.12 — 2026-12-07 · « Le scénario lent à côté des autres »

- **`test --slow` exécute tous les scénarios**, lents compris, et non plus
  les seuls lents. Mesuré : pendant son attente de 330 s, le QEMU du
  scénario lent `watchdog` consomme 0 % d'un cœur avec KVM et 1,6 % sans
  KVM ; un lent ne prend donc pas l'une des tâches de `--jobs` : chacun
  est lancé dès le début, dans sa propre tâche, à côté d'elles
  (`Schedule::beside`, testé : avec une seule tâche, les rapides passent
  un par un pendant que le lent tourne). Un scénario `serial` reste seul,
  même lent. Première ligne : `29 scénarios, 8 à la fois au plus, et 1
  lent à côté`.
- **Gain** : toute la suite en 332,9 s avec KVM (29 réussis), le temps du
  seul `watchdog` (333,4 s à la 0.2.5), au lieu de `test` puis
  `test --slow` (16,5 s + 333,4 s ; 101,2 s + 333,4 s à la 0.2.5). Sur
  4 cœurs sans KVM, comme l'intégration continue : 332,0 s, 29 réussis
  (`2 à la fois au plus, et 1 lent à côté`) ; l'intégration continue y
  repasse les 28 scénarios rapides de `check`, sans allonger l'étape.
- **`-icount` écarté** : le scénario envoie sa touche 330 s d'horloge de
  l'hôte après l'arrêt du compte à rebours, et rien de ce que le
  micrologiciel affiche pendant l'attente ne dit combien de temps a passé
  pour lui. Avec `-icount shift=auto,sleep=off`, le temps de la machine
  virtuelle n'est plus lié à celui de l'hôte : on ne pourrait plus
  démontrer que la touche arrive après les 5 minutes du chien de garde,
  ni raccourcir l'attente sans perdre ce que le scénario prouve (et
  `-icount` est incompatible avec KVM). L'attente reste de 330 s.
- Guide de l'administrateur, référence, guide du développeur, accueil du
  manuel et README : `test --slow`.

## 0.2.11 — 2026-12-07 · « Le plus long test de Miri à part »

- **Mesuré** : sous Miri, un seul test de `silex-paging`,
  `physmap::tests::the_walk_decides_like_a_walk_over_every_block` (le
  parcours de tous les blocs de 24 Mio, comparé au parcours par plages),
  prend 19,2 s ; les 97 autres ensemble 17,5 s. `miri-paging` (36,6 s
  seul, 41,1 s parmi les autres) bornait `check`.
- **Une étape pour lui** : `MIRI_ALONE` nomme les tests exécutés seuls sous
  Miri ; chacun a son étape (`miri-paging-walk`, `-- --exact <test>`) et
  l'étape de son paquet l'écarte (`-- --exact --skip <test>`) : chaque
  test tourne une fois (vérifié : 97 tests d'un côté, 1 de l'autre). Un
  test de `xtask` vérifie que chaque test nommé existe encore dans
  `src/<module>.rs` (sinon son étape tournerait à vide ; il échoue si le
  nom change d'une lettre).
- **Gain** : `check` 41,1 s → 24,8 s (16 cœurs, KVM) ; l'étape la plus
  longue est maintenant `miri-paging-walk` (24,8 s), suivie de
  `miri-heap` (22,9 s), `miri-paging` (21,8 s) et `qemu-test` (19,5 s).
- Guide de l'administrateur, référence, guide du développeur et README.

## 0.2.10 — 2026-12-07 · « Une étape Miri par bibliothèque »

- **Miri, une bibliothèque par processus** : Miri exécute les tests d'un
  paquet l'un après l'autre ; l'étape unique `miri` (`-p` pour chaque
  bibliothèque, 95,2 s) devient une étape `miri-<dossier>` par
  bibliothèque de `lib/` (`miri_steps`, testé), chacune dans son groupe :
  toutes tournent en même temps que les autres étapes, dans le même
  dossier `target` (mesuré : cargo n'y tient le verrou que pendant la
  compilation ; les huit ensemble finissent en 39,7 s, celui de
  `silex-paging` seul en 36,6 s). Sans bibliothèque, une seule étape
  `miri`, sautée, comme avant ; `check --changed` ne lance que les étapes
  Miri des paquets de son plan.
- **Gains mesurés** (16 cœurs, KVM) : `check` 95,2 s → 41,1 s (202,1 s
  avant la 0.2.6), borné par `miri-paging` (41,1 s ; puis `miri-heap`
  21,3 s, `qemu-test` 16,6 s). Sur 4 cœurs sans KVM (`taskset -c 0-3`,
  `SILEX_NO_KVM=1`, `SILEX_TEST_TIMEOUT=180`, comme l'intégration
  continue) : 180,0 s à la 0.2.5 → 51,3 s ; sur 2 cœurs : 172,5 s →
  106,5 s ; tous les scénarios réussis.
- Guide de l'administrateur (étapes, tableau des durées mesuré,
  dépannage), référence, guide du développeur et README : étapes
  `miri-<dossier>`.

## 0.2.9 — 2026-12-07 · « Miri à côté des autres étapes »

- **Miri en même temps que le reste** : Miri compile dans son propre
  dossier (`target/miri`) et ne dispute pas le verrou de `target` aux
  autres étapes ; `check` le lance à côté d'elles (`lanes`, fonction pure
  testée), qui s'enchaînent dans leur ordre et s'affichent au fil de
  l'eau. La sortie de Miri, recueillie (sorties standard et d'erreur dans
  un même tube, dans l'ordre), s'affiche d'un bloc après elles. Mesuré :
  `check` 120,1 s → 95,2 s (Miri 95,2 s, le reste 23,8 s pendant ce
  temps) ; le total du tableau `==> durées` est le temps écoulé, plus la
  somme des étapes.
- **Mêmes échecs qu'en séquence** : la première étape en échec arrête
  toutes les suivantes (`==> <étape> : pas lancée (étape <étape> en
  échec)`), et Miri, s'il tourne encore, est interrompu
  (`==> miri : interrompue (…)`) avec tous les processus qu'il a lancés
  (`kill_tree` : arbre lu dans `/proc`, arrêté par `SIGSTOP` jusqu'à ce
  qu'il ne grandisse plus, puis tué ; testé avec un `sleep` petit-enfant
  qui garde la sortie ouverte). Un `fmt` en échec rend la main en 0,2 s
  (93,0 s si Miri était attendu). Un échec de Miri n'arrête pas les autres
  étapes, qui venaient avant lui. Miri reste dans le groupe de processus
  de `xtask` : un Ctrl-C l'arrête avec le reste (vérifié : aucun
  processus restant 3 s après).
- **Deux tests rendus indépendants de la charge**, révélés par la charge
  de Miri pendant `test-host` :
  `run_with_timeout_stops_the_child_when_the_input_cannot_be_written`
  échouait 4 fois sur 30 sous charge (un autre test lançant un processus
  au même moment garde brièvement une copie de l'extrémité de lecture du
  tube, entre son `fork` et son `exec`, et un texte court s'écrivait sans
  erreur dans le tampon) : il écrit maintenant 4 Mio, plus que tout
  tampon de tube, et l'écriture échoue dès la fermeture de la dernière
  copie. Les tests de `parallel` ne comptent plus sur des durées
  (rendez-vous au lieu de `sleep`) : l'un échouait 1 fois sur 10 sous
  charge. 30 exécutions de toute la suite de `xtask` sous charge (24
  processus de calcul sur 16 cœurs) : aucun échec.
- Guide de l'administrateur, référence, guide du développeur et README :
  Miri en parallèle, nouveaux messages, tableau des durées mesuré.

## 0.2.8 — 2026-12-07 · « Chaque variante compilée une fois, avant QEMU »

- **Compilations d'abord** : `test` compile, avant le premier scénario,
  chaque variante (noyau, chargeur ou `silex-testos` avec des
  fonctionnalités) qu'emploient les scénarios choisis, chacune une fois,
  et celles-là seules (`scenario::variants`, fonction pure testée : 24
  variantes pour toute la suite — 5 noyaux, 8 chargeurs, 11 testos —,
  deux pour `test boot`, aucun noyau pour une image `Garbage`). Plus aucun
  scénario ne lance cargo : les lignes `Blocking waiting for file lock`
  de cargo, entremêlées depuis la 0.2.7, disparaissent ; la sortie de
  cargo n'est affichée qu'en cas d'échec, entière, et une compilation en
  échec arrête `test` avant QEMU (`<n> compilation(s) en échec : aucun
  scénario lancé`), au lieu des anciens `chargeur indisponible` et
  `silex-testos indisponible` par scénario. Nouvelle ligne
  `<n> variantes compilées (<durée>)`.
- **Un dossier par paquet pour ses variantes** :
  `target/variants/<paquet>/` remplace `target/variants/<fonctionnalités>/`
  (`variant_target_dir`). Mesuré : chaque dossier de variante recompilait
  toutes les dépendances du paquet (`uefi`, macros…) ; les 24 variantes
  dans 21 dossiers coûtaient 50,9 s une à une, 19,1 s à 8 en même temps
  (21,4 s à 16, 24,1 s à 24 : la machine est alors surchargée, chaque
  cargo lançant ses propres compilateurs). Dans un dossier par paquet,
  les dépendances ne sont compilées qu'une fois : les variantes d'un
  paquet se compilent l'une après l'autre, les dossiers en même temps
  (`build_chains`, au plus six cargo à la fois) — 4,9 s pour les 24 à
  froid, 0,3 s quand rien n'a changé ; `target/variants/` passe de 925 Mo
  à 116 Mo. Cargo garde chaque variante dans son propre fichier
  (`deps/<paquet>-<empreinte>`) et ne recompile pas une variante
  inchangée (vérifié : chargeur `selftest-la57`, puis `selftest-no-nx`,
  puis de nouveau `selftest-la57` en 0,03 s, mêmes octets que la
  première fois) ; comme il ne copie à l'emplacement lu que la dernière
  variante compilée, l'artefact est lu aussitôt après cargo, sous le
  verrou `target/variants/<paquet>.lock` (un autre `xtask` lancé en même
  temps ne peut pas le remplacer entre-temps). Les chemins que lisent
  `build`, `run` et `dist` restent écrits par les seules constructions
  sans fonctionnalité. Les anciens dossiers
  `target/variants/<fonctionnalités>/` ne servent plus et peuvent être
  supprimés.
- **Gains** (28 scénarios, 8 à la fois, KVM) : `test` 17,5 s → 16,5 s
  quand rien n'a changé ; 30,2 s → 22,3 s quand `target/variants/` est
  vide ; 17,5 s après une modification du noyau (5 noyaux recompilés,
  1,0 s).
- Guide de l'administrateur, guide du développeur et référence : dossier
  des variantes, compilations d'abord, nouveaux messages.

## 0.2.7 — 2026-12-07 · « Plusieurs scénarios à la fois »

- **Scénarios QEMU en parallèle** : `cargo xtask test` (et l'étape
  `qemu-test` de `check`) répartit les scénarios entre plusieurs tâches
  (`run_in_order`, nouveau module `xtask/src/parallel.rs`). Mesuré sur
  16 cœurs, les 28 scénarios : avec KVM, 96,2 s un à la fois, 27,7 s à 4,
  17,5 s à 8, 13,6 s à 16 ; sans KVM, 77,6 s, 22,6 s, 14,7 s et 10,5 s ;
  à 4 tâches sur 4 cœurs sans KVM (conditions de l'intégration continue),
  22,0 s. Aucun échec dans ces mesures.
- **Nombre de tâches** : `--jobs <n>` en tête (`test --jobs 4`,
  `test --jobs 1 --slow`), sinon `SILEX_TEST_JOBS`, validée avant toute
  compilation avec les autres variables `SILEX_*`, sinon la moitié des
  cœurs disponibles, au moins un (`default_jobs`). Même règle avec ou sans
  KVM : chaque machine attend l'essentiel du temps (délais de grâce,
  compte à rebours, touches) ; les 28 scénarios consomment environ 55 s
  de processeur avec KVM et 61 s sans, pour 96 s et 78 s d'exécution un
  par un, et quatre machines sans KVM sur quatre cœurs n'en occupent que
  deux. `--jobs 1` retrouve l'exécution un par un.
- **Sortie lisible et stable** : première ligne `<n> scénarios, <j> à la
  fois au plus`, puis une ligne par scénario dans l'ordre de la liste,
  quel que soit l'ordre de fin ; la sortie série d'un échec est affichée
  d'un bloc, jamais entremêlée.
- **Mêmes échecs qu'un par un** : trois scénarios volontairement cassés
  (attente absente dans `panic`, `la57` et `oom`) échouent à l'identique,
  mêmes raisons, à 1 tâche et à 8 (165,7 s contre 62,4 s, les délais
  dépassés courant en même temps). Chaque scénario a ses propres
  partitions et variables UEFI, ce qu'un nouveau test vérifie
  (`no_two_scenarios_share_a_file_so_they_can_run_at_once`) ; QEMU ne
  partage rien d'autre (sortie série sur son tube, fichier temporaire de
  la partition `fat:rw:` unique, réseau utilisateur isolé).
- **Marque `serial`** : un scénario sensible au temps s'exécute seul,
  avant les autres (`schedule`), au lieu de voir son délai allongé ; aucun
  scénario ne la porte aujourd'hui, aucune mesure ne l'ayant demandé.
- Guide de l'administrateur, guide du développeur (modules `parallel.rs`
  et `timing.rs`), référence et README : `--jobs`, `SILEX_TEST_JOBS`,
  marque `serial`, ordre de lancement.

## 0.2.6 — 2026-12-07 · « Savoir où va le temps »

Premier pas pour accélérer les tests : mesurer avant de changer quoi que
ce soit.

- **Durée de chaque étape de `check`** : chaque étape se termine par une
  ligne `==> <étape> : <durée>` (secondes, un chiffre après la virgule,
  arrondi vers le haut), réussie ou non.
- **Tableau `==> durées`** à la fin de `check` (et de `check --changed`),
  succès ou échec : les étapes exécutées, de la plus coûteuse à la moins
  coûteuse (à égalité, dans l'ordre d'exécution), puis le temps écoulé de
  toute la commande. Mise en forme pure dans le nouveau module
  `xtask/src/timing.rs`, testée sur l'hôte.
- **Durée de chaque scénario** : `scénario <nom> ... ok (<durée>)` ou
  `scénario <nom> ... FAILED (<durée>) : <raison>`, compilations,
  inscription et exécution vérifiée comprises.
- **Mesures de référence** (machine de développement, 16 cœurs, à chaud,
  avec KVM) : `check` 202,1 s, dont `qemu-test` 102,1 s et `miri` 94,4 s ;
  toutes les autres étapes réunies moins de 6 s. `test` seul 101,2 s avec
  KVM, 77,4 s sans ; à froid, `check` 252,9 s. Ce sont ces deux étapes que
  les versions suivantes attaquent.
- Correction de l'entrée 0.2.4 : `silex-paging` compte 98 tests, pas 100.
- Guide de l'administrateur, référence et README : lignes de durée et
  tableau `==> durées` décrits.

## 0.2.5 — 2026-12-07 · « Le noyau gère sa mémoire, version publiée »

Cette version publie le jalon 1.2 de l'étape 1 : le noyau gère sa
mémoire — trames physiques, projections dans ses propres tables, tas —
(détail dans l'entrée 0.2.0 ci-dessous ; corrections des versions 0.2.1 à
0.2.4 : mémoire sous 1 Mio en réserve, régions non alignées arrondies,
repli sans panique quand les métadonnées ne tiennent pas, verrou qui
masque les interruptions, projections du noyau sous règles, tests
renforcés).

- **Commentaires `SAFETY` exacts** :
  - `GlobalAlloc` du noyau : une demande impossible rend nul ; une
    panique (projection, retrait, libération de trame) signale un bogue
    du tas ou des tables, et n'est acceptable dans l'allocateur que parce
    que le noyau est compilé avec `panic = "abort"` ;
  - écriture dans une trame allouée (`frames::alloc_zeroed`, scénario
    `oom`) : la trame est inscriptible dans la projection physique par
    construction (le chargeur ne transmet `Usable` que des régions
    entièrement projetées, et `silex_paging::physmap_page` pose toute
    trame de mémoire vive inscriptible hors des plages du noyau en lecture
    seule), et non parce que `check_usable_mapped`, qui ne vérifie que la
    première et la dernière page de chaque région, l'aurait contrôlé.
- **Version publiée** : README (état, sortie d'exemple, tableau des
  jalons), présentation du manuel et guide du développeur désignent
  désormais 0.2.5 comme la version qui publie le jalon 1.2.
- **Mesures** (QEMU 256 Mio, hôte de développement, à cette version) :
  - noyau (`kernel/src`) : 1 592 lignes de Rust, dont 946 hors
    commentaires et lignes vides (1 394 et 852 à la 0.2.0) ;
  - `frames: 63552 free of 63552` (mémoire sous 1 Mio en réserve) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    1,32 à 1,37 s avec KVM, 0,95 à 0,97 s sans ;
  - `oom` : 63 533 trames allouées avant le refus ; `heap-guard` : refus
    après 15 Mio, 59 694 trames encore libres.

## 0.2.4 — 2026-12-07 · « Les projections du noyau sous règles »

Jalon 1.2, règles des projections du noyau en vue des espaces
d'adressage et du mode utilisateur.

- **Entrées de niveau 4 figées** : `vmm::map` refuse toute projection qui
  créerait une entrée de niveau 4 dans la moitié haute
  (`VmmError::Refused`, `new upper-half level-4 entry`). Celles qui existent
  à la fin du démarrage (image du noyau, pile, tas, projection physique)
  sont définitives et seront partagées telles quelles par les espaces
  d'adressage à venir. Contrôle de démarrage silencieux
  `heap::check_top_level`, avant tout usage de la région du tas : l'entrée
  de niveau 4 de sa première et de sa dernière page existe (panique
  `heap: no level-4 entry for <adresse>` sinon).
- **Aucune projection exécutable** pour l'instant : `vmm::map` refuse une
  page exécutable (`executable kernel mapping`), puisque toute trame de
  l'allocateur garde un alias inscriptible dans la projection physique.
  Les projections exécutables viendront au jalon 1.5 avec leur propre
  règle (aucun alias inscriptible de la trame).
- Décision pure dans `silex-paging` (`kernel_map_refusal`,
  `top_level_entry_present`, `KernelMapRefusal`), testée sur l'hôte
  (98 tests) ; les deux refus et le contrôle du tas éprouvés sous QEMU
  par des appels volontairement fautifs (page exécutable, adresse sous
  une entrée de niveau 4 absente).
- **Tas non remis à zéro à la réutilisation** : règle écrite dans la
  conception (6.3) et le guide du développeur — rien n'est copié vers
  l'espace utilisateur depuis un bloc du tas qui n'a pas été entièrement
  initialisé — et ajoutée, avec celle des projections exécutables, aux
  règles que le jalon 1.5 doit imposer (conception 4.6).
- Documentation : conception (4.6, 6.3), guide du développeur (étape du
  démarrage, projections, tas, rôle de `silex-paging`), référence.

## 0.2.3 — 2026-12-07 · « Un verrou qui masque les interruptions »

Jalon 1.2, verrou du noyau prêt pour les interruptions du jalon 1.3.

- **`SpinLock` masque les interruptions** : prendre un verrou enregistre
  `RFLAGS.IF` puis exécute `cli` ; le rendre libère le verrou puis remet
  le drapeau tel qu'il était (`sti` seulement s'il était levé). Un chemin
  entré interruptions masquées les garde masquées. Règle écrite dans la
  conception : un gestionnaire d'interruption peut allouer sans
  interblocage, mais ne doit jamais bloquer.
- **Contrôle de démarrage** silencieux `sync::check_interrupt_masking`,
  juste après la bannière : interruptions masquées après les verrous déjà
  pris (console), pendant la tenue d'un verrou et après sa libération ;
  panique `sync: …` sinon. Il échoue si la libération lève toujours le
  drapeau (implémentation volontairement cassée, éprouvée sous QEMU).
- Documentation : conception (6.3, verrous), guide du développeur (étape
  du démarrage, modules qui contiennent de l'`unsafe` mis à jour :
  `sync.rs`, `physmap.rs`, `frames.rs`, `vmm.rs`, `heap.rs`,
  `selftest.rs`, `main.rs` ; `console.rs` n'en contient pas), référence
  (paniques `sync: …`). Formulation corrigée : l'allocateur de trames a
  son propre verrou, du même type que celui de la console, et non un
  verrou partagé avec elle.

## 0.2.2 — 2026-12-07 · « Des tests de la mémoire qui ne laissent rien passer »

Jalon 1.2, tests de l'allocateur de trames et du tas renforcés.

- **Suites aléatoires de `silex-frame-alloc`** : allocateurs de 512 à
  5 111 trames (et non plus 1 023 au plus), tous les ordres de 0 à 10 (et
  non plus 0 à 5), blocs de l'ordre maximal réellement alloués (vérifié
  hors Miri) ; à chaque pas, contrôle d'intégrité des listes libres
  (`check_lists`, réservé aux tests) : tête sans prédécesseur, liens
  `prev`/`next` symétriques, état libre de l'ordre de la liste, alignement,
  aucune boucle, somme des blocs égale au compteur de trames libres.
- **Blocs libres par ordre** : `FrameAllocator::free_blocks` devient
  public ; le noyau l'expose (`frames::free_blocks`) au scénario `oom`, qui
  exige désormais, tout rendu, exactement les blocs libres de chaque ordre
  d'avant l'épuisement (et non plus un seul bloc de 4 Mio : une fusion
  manquée en partie passait). Panique `oom: freed frames did not merge
  back: …` avec les deux suites.
- **Autotest du tas** : le tampon du `Vec` passe par `black_box` à chaque
  ajout (ses allocations et la somme ne peuvent plus être supprimées ou
  calculées d'avance par le compilateur), et les 2 pages de son tampon
  final doivent être retirées à sa destruction.
- Chaque test renforcé échoue sur une implémentation volontairement
  cassée, que l'ancien test laissait passer : compteur faux pour les
  ordres au-delà de 5 (suites aléatoires), fusion abandonnée dans la
  moitié haute de la mémoire (scénario `oom`), bloc de 8 Kio jamais rendu
  (autotest du tas).
- Documentation : conception (6.3), guide du développeur, référence.

## 0.2.1 — 2026-12-07 · « Amorçage des trames : mémoire basse en réserve, repli sans panique »

Jalon 1.2, corrections de l'amorçage de l'allocateur de trames.

- **Mémoire basse en réserve** : la mémoire libre sous 1 Mio
  (`LOW_MEMORY_END`) n'est plus donnée à l'allocateur général et ne reçoit
  plus ses métadonnées ; elle est gardée pour le code d'entrée en mode
  réel des autres cœurs (jalon 1.8). La ligne `frames:` compte ce que gère
  l'allocateur général : `frames: 63553 free of 63553` sous QEMU avec
  256 Mio (63 713 auparavant ; 160 trames basses en réserve).
- **Régions non alignées** : une région `Usable` non alignée est arrondie
  vers l'intérieur aux pages entières par `plan_bootstrap` (début vers le
  haut, fin vers le bas), ignorée si elle n'en contient aucune ; elle ne
  fait plus paniquer le noyau.
- **Métadonnées trop grandes** : si elles ne tiennent dans aucune région
  (mémoire très haute et clairsemée), les plus hautes régions sont
  laissées de côté une à une jusqu'à ce qu'elles tiennent
  (`Bootstrap::unmanaged`), et le noyau l'annonce par
  `frames: <k> usable frames (<n> MiB) left unmanaged, no room for their
  metadata` au lieu de paniquer.
- **Second amorçage** : `frames::init` refuse un second appel avant toute
  écriture dans les métadonnées de l'allocateur en service (drapeau
  atomique), et non plus après les avoir réécrites.
- Tests de l'hôte : arrondi d'une région non alignée, mémoire basse jamais
  donnée ni porteuse des métadonnées, régions hautes laissées de côté (une
  puis deux), plan complet qui fait tourner un allocateur
  (`silex-frame-alloc` : 29 tests).
- Mesures (QEMU 256 Mio) : `oom: 63534 frames allocated, then refused`,
  `heap-guard: refused after 15 MiB, 59694 frames still free`.
- Documentation : conception (6.1, 6.3), README, guides de l'utilisateur
  et du développeur, référence (nouvelle ligne, nouveau message de
  panique).

## 0.2.0 — 2026-12-07 · « Le noyau gère sa mémoire »

Fin du jalon 1.2 de l'étape 1 : la mémoire du noyau. Résumé des versions
0.1.1 à 0.1.6, plus la mise à jour de l'état du projet.

- **Ce que le noyau sait faire désormais** :
  - distribuer la mémoire physique libre que le chargeur lui laisse :
    allocateur de trames en buddy binaire (ordres 0 à 10, 4 Kio à 4 Mio),
    logique dans la crate `silex-frame-alloc` sans `unsafe`, métadonnées
    placées au début de la première région libre assez grande, trames
    mises à zéro à l'allocation, double libération refusée ;
  - projeter et retirer des pages de 4 Kio dans ses propres tables
    (`kernel/src/vmm.rs`), tables manquantes prises dans l'allocateur,
    jamais une page à la fois inscriptible et exécutable, TLB invalidée à
    chaque retrait (contrôle de démarrage qui échoue sans `invlpg`) ;
  - allouer pour ses propres structures : tas de 16 Mio à
    `0xFFFF_FFFF_D000_0000`, agrandi à la demande (crate `silex-heap` sans
    `unsafe`, classes de 16 octets à 2 Kio puis pages entières), derrière
    l'allocateur global — `Box` et `Vec` dans le noyau ;
  - refuser proprement quand la mémoire manque, et tout récupérer
    (scénarios `oom` et `heap-guard`).
- **Sortie série** : deux lignes de plus avant `boot: ok`,
  `frames: <n> free of <m>` et `heap: ok` (neuf lignes dans un démarrage
  ordinaire).
- **Preuves** : tests de l'hôte et Miri pour `silex-frame-alloc` (25 tests,
  dont des suites aléatoires), `silex-heap` (13 tests) et les ajouts de
  `silex-paging` (`unmap`, `range_is_writable`) ; 28 scénarios QEMU,
  avec et sans KVM, dont `oom` et `heap-guard`.
- **Mesures** (QEMU, 256 Mio, hôte de développement) :
  - noyau (`kernel/src`) : 1 394 lignes de Rust, dont 852 hors commentaires
    et lignes vides (715 et 427 à la 0.1.0) ; logique pure ajoutée dans
    `lib/` : 415 lignes hors commentaires et lignes vides
    (`silex-frame-alloc` 250, `silex-heap` 165), hors tests ;
  - trames libres au démarrage : `frames: 63713 free of 63713`
    (249 Mio) ;
  - scénario `boot` (`cargo xtask test boot`, artefacts déjà construits) :
    1,34 s avec KVM, 1,02 s sans ;
  - `oom` : 63 694 trames allouées avant le refus ; `heap-guard` : refus
    après 15 Mio, 59 855 trames encore libres.
- **Documentation** : README (état, ce qui fonctionne, jalons), présentation
  du manuel, guides de l'utilisateur et du développeur (jalon 1.2, tableau
  des jalons), conception 6.4. Correctif : le README annonçait le scénario
  lent comme le 27e ; c'est le 29e.

## 0.1.6 — 2026-12-07 · « À court de mémoire, sans panique »

Jalon 1.2, tâche 4 (troisième partie) : l'épuisement de la mémoire éprouvé.

- Nouveau module `kernel/src/selftest.rs` et deux fonctionnalités du noyau,
  `selftest-oom` et `selftest-heap-guard`, absentes d'un démarrage
  ordinaire.
- Scénario `oom` : toutes les trames libres allouées une à une jusqu'au
  refus (`oom: <n> frames allocated, then refused`, 63 694 sous 256 Mio),
  le tas renvoie alors nul pour un bloc de pages, sans panique ; tout
  rendu, le compte revient et un bloc de 4 Mio s'alloue de nouveau
  (`oom: all frames returned`).
- Scénario `heap-guard` : blocs de 1 Mio jusqu'au refus du tas à sa borne
  de 16 Mio (`heap-guard: refused after 15 MiB, 59855 frames still free`),
  rien de projeté après la région, bloc plus grand que la région refusé ;
  tout rendu (`heap-guard: all pages returned`).
- Constaté en écrivant ces scénarios : le compilateur supprimait les
  allocations dont le résultat ne sert qu'à une comparaison avec nul et les
  tenait pour réussies. Les pointeurs des autotests (et de l'autotest du
  tas au démarrage) passent désormais par `core::hint::black_box`.
- Banc de test : 28 scénarios ; tests de l'hôte pour les deux nouveaux
  (épuisement trop tôt, retour manquant, panique d'allocation refusés).
- Documentation : guide du développeur (étapes du noyau, tableau des
  scénarios), guide de l'administrateur (liste des scénarios), référence
  (lignes et paniques `oom:` et `heap-guard:`), README, conception 6.3.

## 0.1.5 — 2026-12-07 · « Le noyau a un tas »

Jalon 1.2, tâche 4 (deuxième partie) : le tas du noyau en service.

- Région du tas `KERNEL_HEAP_BASE` = `0xFFFF_FFFF_D000_0000`,
  `KERNEL_HEAP_MAX` = 16 Mio (`kernel/src/layout.rs`, vérifiées à la
  compilation : au-dessus de la pile, alignées sur 2 Mio).
- `kernel/src/heap.rs` : enveloppe `GlobalAlloc` (`#[global_allocator]`)
  autour de `silex_heap::Heap` ; pages projetées par `vmm` sur des trames
  mises à zéro, liens lus et écrits dans les blocs libres. Une demande
  impossible renvoie nul ; le gestionnaire d'échec d'allocation est celui
  par défaut de `alloc`, qui panique avec un message. La crate `alloc`
  (`Box`, `Vec`…) est disponible dans le noyau.
- `heap::init` crée au démarrage les tables de niveau 1 de toute la
  région : ensuite, les trames que tient le tas sont exactement ses pages
  projetées.
- Autotest à chaque démarrage (`heap::self_test`) puis nouvelle ligne
  `heap: ok`, après `frames:` et avant `boot: ok`. Éprouvé par mutation :
  un tas qui oublie de rendre la trame d'une page retirée fait paniquer le
  scénario `boot` (`heap: 17 frames used for 9 pages kept by the heap`).
- Banc de test : `boot`, `truncate` et `unmapped` attendent `heap: ok`.
- Documentation : README (sortie réelle), guides de l'utilisateur et du
  développeur (section « Tas du noyau », figure 4 : espace d'adressage du
  noyau avec le tas, constantes, séquence de démarrage, graphe des
  dépendances), référence (ligne et paniques du tas), conception 6.1 et
  6.3.

## 0.1.4 — 2026-12-07 · « Des classes pour le tas »

Jalon 1.2, tâche 4 (première partie) : la logique du tas du noyau.

- Nouvelle crate `silex-heap` (`lib/heap`), `no_std`, sans `unsafe` :
  `size_class` range une demande dans une classe — puissance de deux de
  16 octets à 2 Kio, taille et alignement compris — ou en pages entières
  au-delà (alignement jusqu'à 4 Kio ; plus grand, ou pas une puissance de
  deux, refusé).
- `Heap` gère une région virtuelle d'au plus 4 096 pages : blocs libres
  de chaque classe chaînés par un lien écrit dans le bloc, page neuve
  découpée quand une classe est vide ; pages entières contiguës au premier
  trou assez grand d'une table d'un bit par page, retirées et rendues à la
  libération ; compteur `mapped_pages`.
- Toute la mémoire passe par le trait `HeapMemory` (projeter, retirer une
  page, lire et écrire un lien) : le noyau l'implémentera avec ses tables,
  les tests avec un double qui vérifie que chaque lien tombe dans une page
  projetée.
- Refus propres : région pleine (même avec des trames libres), plus de
  trame (les pages déjà projetées par la tentative sont retirées), demande
  impossible.
- 13 tests sur l'hôte et sous Miri : classes, réutilisation, alignements de
  1 octet à 4 Kio, blocs de plusieurs pages, épuisement de la région et
  des trames, suites aléatoires sans chevauchement.
- Documentation : README, guide du développeur (carte du dépôt, graphe des
  dépendances), `docs/dependencies.md`, conception 6.3 (tas du noyau).

## 0.1.3 — 2026-12-07 · « Projeter, retirer, oublier »

Jalon 1.2, tâche 3 : le noyau projette et retire ses propres pages.

- `silex-paging` : `unmap` retire la page de 4 Kio qui couvre une adresse
  (entrée de niveau 1 à zéro, trame renvoyée, tables intermédiaires
  laissées en place) ; refus typés `UnmapError` (`NotMapped`, `LargePage`
  pour une adresse dans une page de 2 Mio), sans rien changer. Testé sur
  l'hôte et sous Miri, dont la reprojection au même endroit sans nouvelle
  table. `Mapper` documenté pour une racine déjà en service.
- Noyau : `vmm::map` et `vmm::unmap` (`kernel/src/vmm.rs`) sur les tables
  actives, tables manquantes prises dans l'allocateur de trames, W^X
  imposé par `Mapper::map`, `invlpg` après chaque retrait, verrou des
  tables. Droits `KERNEL_DATA` : lecture et écriture, NX, globale.
- Noyau : `frames::alloc_zeroed` (bloc mis à zéro avant d'être rendu,
  jamais à la libération), `frames::free` (panique sur un refus : double
  libération), `frames::counts`.
- Contrôle de démarrage silencieux `vmm::check_remap` : projeter une trame
  à `KERNEL_HEAP_BASE` (nouvelle constante, `kernel/src/layout.rs`), y
  écrire, retirer, reprojeter sur une trame neuve et relire. Sans `invlpg`,
  le scénario `boot` échoue avec `panic: vmm: stale TLB entry after unmap`,
  avec KVM comme sans.
- Documentation : guide du développeur (projections du noyau, étape du
  démarrage), référence (paniques `vmm:` et `frames: free`), conception
  6.3 (amorçage, mise à zéro, projections, ordre des verrous).

## 0.1.2 — 2026-12-07 · « La mémoire prise en main »

Jalon 1.2, tâche 2 : le noyau amorce son allocateur de trames.

- Le noyau calcule, d'après la carte, la taille des métadonnées de
  l'allocateur (12 octets par trame jusqu'à la plus haute trame libre), les
  place au début de la première région `Usable` alignée assez grande,
  vérifie qu'elles sont projetées inscriptibles, les initialise, puis donne
  à l'allocateur chaque région `Usable` moins ces métadonnées
  (`kernel/src/frames.rs`). Tout refus est une panique qui nomme la cause.
- Nouvelle ligne série `frames: <n> free of <m>`, après les lignes
  `paging:` et avant `boot: ok` ; sous QEMU avec 256 Mio :
  `frames: 63718 free of 63718`.
- Le verrou tournant du noyau quitte la console pour `kernel/src/sync.rs`,
  partagé avec l'allocateur ; l'ordre de prise des verrous y est fixé.
- `silex-paging` : `range_is_writable`, toutes les pages d'une plage
  projetées et inscriptibles (testé sur l'hôte et sous Miri).
- Banc de test : attente `Expect::Frames` (`frames: <n> free of <m>` avec
  `min <= n <= m`) ; le scénario `boot` exige au moins 32 440 trames libres
  (128 Mio moins 1 %), `truncate` et `unmapped` au moins 64.
- Documentation : nouvelle ligne dans le README, les guides de
  l'utilisateur et du développeur (séquence de démarrage, scénarios,
  nouvelle section « Mémoire du noyau ») et la référence (ligne et
  paniques) ; conception 6.1.

## 0.1.1 — 2026-12-07 · « Le compte des trames »

Jalon 1.2, tâche 1 : l'allocateur de trames physiques, en logique pure.

- Nouvelle crate `silex-frame-alloc` (`lib/frame-alloc`), `no_std`, sans
  `unsafe` : allocateur par compagnons (buddy binaire), ordres 0 à 10
  (4 Kio à 4 Mio), blocs alignés sur leur taille, découpage et fusion des
  compagnons en temps logarithmique.
- Aucune mémoire propre : les métadonnées (`FrameMeta`, 12 octets par
  trame : un octet d'état et deux liens qui chaînent les listes libres par
  indice de trame) vivent dans un tampon fourni par l'appelant ; une trame
  libre n'est jamais lue ni écrite.
- Refus typés (`FrameError`), sans rien changer : région non alignée, hors
  des métadonnées ou déjà donnée, ordre trop grand, épuisement, libération
  d'un bloc qui n'est pas alloué à cet ordre (double libération comprise).
- Plan d'amorçage `plan_bootstrap` : métadonnées pour chaque trame jusqu'à
  la plus haute trame libre, placées au début de la première région libre
  alignée assez grande ; `Bootstrap::handed_over` donne la part de chaque
  région à confier à l'allocateur.
- 25 tests sur l'hôte et sous Miri, dont des suites aléatoires
  d'allocations et de libérations tirées d'un générateur déterministe
  (xorshift) qui vérifient alignement, absence de chevauchement, compteurs
  et fusion complète une fois tout rendu.
- Documentation : crate ajoutée au README, au guide du développeur (carte
  du dépôt, graphe des dépendances redessiné), à `docs/dependencies.md`, et
  décision consignée dans la conception (6.3) ; plan du jalon 1.2 versé au
  dépôt.

## 0.1.0 — 2026-12-07 · « Premier souffle »

Première version publiée : le jalon 1.1 est terminé. Elle rassemble les
versions 0.0.4 à 0.0.108, détaillées ci-dessous.

- **Silex démarre.** Sous QEMU et OVMF, le chargeur UEFI charge le noyau,
  lui passe la carte mémoire et le noyau écrit sa bannière, la mémoire
  utilisable et ses contrôles de pagination sur le port série, puis arrête
  la machine proprement.
- **Chargeur UEFI écrit pour Silex** : lecture de l'exécutable ELF64,
  segments projetés page par page sans jamais être à la fois inscriptibles
  et exécutables, pile avec page de garde, mémoire physique projetée pour
  la seule mémoire vive et sous une borne, refus explicite de tout ce qui
  sort du contrat (pagination à 5 niveaux, processeur sans NX, noyau
  corrompu, segment mal placé), mémoire rendue au micrologiciel sur chaque
  erreur.
- **Menu de démarrage** : Silex par défaut après 3 s, et les autres
  systèmes inscrits dans le micrologiciel (Windows, Linux…) lancés depuis
  le même menu — chemins complets, chemins abrégés par partition, entrées
  réduites à un fichier, disques connectés à la demande. Limite connue :
  un système dont le chiffrement est scellé par le TPM (BitLocker) peut
  demander sa clé de récupération s'il est lancé ainsi.
- **Noyau minimal** : ses propres tables de segments et d'interruptions,
  moitié basse de l'espace d'adressage retirée, et à chaque démarrage la
  vérification, dans les tables réellement chargées, des droits de chacune
  de ses pages.
- **Six crates de logique sans `unsafe`**, testées sur l'hôte et sous
  Miri : `silex-arch`, `silex-elf`, `silex-boot-info`, `silex-paging`,
  `silex-uart16550`, `silex-bootmenu`.
- **`cargo xtask`** : `check`, `build`, `run`, `test`, `dist`, `docs`,
  `bump` ; 26 scénarios QEMU rapides et un scénario lent, avec et sans
  KVM ; archive de distribution reproductible.
- **Manuel** en HTML (utilisateur, administrateur, développeur, référence)
  dans `docs/manual/`, joint à l'archive.
- **Mesures** : noyau de 427 lignes de code (715 avec commentaires), pour
  une cible de moins de 10 000 ; `kernel.elf` de 25 Kio et chargeur de
  74 Kio ; scénario `boot` complet, du lancement de QEMU à l'arrêt de la
  machine, en 1,4 s avec KVM sur la machine de développement.

## 0.0.108 — 2026-12-07 · « derniers points du jalon 1.1 »

- `cargo xtask dist` : la vérification de l'arbre de travail est extraite
  dans `refuse_dirty_tree(root)`, seule appelée par `dist`, et éprouvée
  dans un dépôt git temporaire : arbre propre accepté, fichier non suivi
  mais ignoré accepté, fichier suivi modifié refusé et nommé.
- Entrée réduite au fichier : chaque volume n'est classé (amovible, fixe,
  sans périphérique bloc) qu'une fois par recherche, au lieu d'une
  ouverture de BlockIO par passe ; au-delà de 64 volumes, la classe est
  relue à chaque passe.
- Ordre des volumes d'une entrée réduite au fichier : le commentaire du
  chargeur, le README (limites connues) et les guides de l'administrateur
  et du développeur précisent qu'il ne vaut que parmi les volumes déjà
  connectés, la connexion de tous les contrôleurs n'ayant lieu qu'après
  un premier échec, alors qu'EDK2 connecte tout avant d'ordonner.
- `silex-testos` : la documentation de `OPTIONS_DISCONNECT` retrouve sa
  place, et chacune des couleurs laissées au retour est documentée.

## 0.0.107 — 2026-12-07 · « procédure de publication épurée »

- Guide de l'administrateur, procédure de publication : l'étape « attendre
  la CI verte » dit seulement ce qu'il faut vérifier — l'exécution dont le
  SHA est celui du commit poussé — sans note de travail sur la ligne de
  commande employée.

## 0.0.106 — 2026-12-07 · « un plan tout en français »

- Plan du jalon 1.1 : les intitulés du gabarit sont en français, de façon
  uniforme — « Objectif », « Architecture », « Technologies »,
  « Conception », « Contraintes générales », « Points de relecture »,
  « Tâche N », « Étape N », « Fichiers », « Interfaces », et dans leurs
  listes « Créer », « Modifier », « Fournit », « Utilise ». Aucun fichier
  suivi ne renvoyait aux anciennes ancres.
- Étape 4 de la tâche 11 : l'entrée 0.1.0 résume les versions 0.0.4 à
  0.0.x qui la précèdent, comme le dit l'amendement des contraintes
  générales, et non plus « 0.0.4 à 0.0.13 ».

## 0.0.105 — 2026-12-07 · « même commit, même archive »

- `cargo xtask dist` refuse, avant toute construction, un arbre de
  travail qui diffère de `HEAD` (fichier suivi modifié ou nouveau fichier
  non ignoré) : `archive refusée : arbre de travail modifié (<n>
  fichiers : …)`, cinq fichiers nommés au plus. Une archive est ainsi
  toujours celle d'un commit. Décision pure `dirty_tree_refusal`, tests
  hôte.
- README, guides de l'utilisateur et de l'administrateur, référence à
  jour.

## 0.0.104 — 2026-12-07 · « mêmes commandes partout »

- Emplacements d'OVMF connus : le guide de l'administrateur et le README
  citent aussi Fedora (chemins toujours marqués non vérifiés), comme le
  code et le tableau des emplacements.
- Miri : le README, le guide de l'administrateur et
  `docs/dependencies.md` installent le nightly figé avec les mêmes
  composants que l'intégration continue, `miri,rust-src` ; la note qui
  présentait `rust-src` comme facultatif disparaît, et la cause d'échec
  de l'étape `miri` le cite.

## 0.0.103 — 2026-12-07 · « partitions imbriquées et chemins complets »

- Forme courte : chaque nœud « Hard Drive » du chemin d'un volume est
  comparé, ceux d'une partition imbriquée compris, comme le fait EDK2
  (`BmMatchPartitionDevicePathNode`) ; seul le premier l'était. Le
  fichier est placé sur le volume jusqu'à sa partition la plus
  intérieure (`matches_partition`, `expand_short_form`, tests hôte).
- Chemin complet : si `LoadImage` échoue, tous les contrôleurs sont
  connectés une fois et le chargement refait une fois
  (`load_connecting_once`) — un contrôleur pas encore connecté en
  démarrage « rapide » n'empêche plus le lancement. Nouveau scénario QEMU
  `reconnect-full-path` (volume déconnecté par `silex-testos`), qui
  échoue avec le chargeur précédent.
- README (26 scénarios), conception, guides de l'administrateur et du
  développeur à jour.

## 0.0.102 — 2026-12-07 · « signalé avec le menu »

- `boot: entry Boot#### skipped (too large)` n'est plus écrit pendant la
  lecture des entrées, même quand aucun menu ne suit : `keep_entries`
  retient les entrées trop grandes dans `KeptEntries` (huit nommées au
  plus, `MAX_SKIPPED_NAMED`, les suivantes comptées) et le chargeur les
  signale juste avant le menu, seulement s'il y en a un
  (`KeptEntries::skipped_reports`, `more_skipped`) ; tests hôte.
- Nouvelle ligne `boot: <n> more entries skipped (too large)`
  (`MoreSkipped`) au-delà des huit nommées. `EntryStore::skipped`
  disparaît.
- README, conception, guides et référence à jour ; le scénario
  `many-entries` voit toujours la ligne juste avant le menu.

## 0.0.101 — 2026-12-07 · « le fichier seul, comme EDK2 »

- Entrées réduites au fichier : les volumes sont essayés dans l'ordre
  d'EDK2 (`BmExpandFileDevicePath`) — supports amovibles, puis disques
  fixes, puis volumes sans périphérique bloc, l'ordre du micrologiciel
  dans chaque classe — et non plus dans le seul ordre des poignées.
  Décision pure `in_expansion_order` (`MediaKind`) dans `silex-bootmenu`,
  tests hôte ; le chargeur lit `RemovableMedia` du périphérique bloc de
  chaque volume.
- Si aucun volume ne convient, tous les contrôleurs sont connectés une
  fois et la recherche refaite une fois, comme pour les partitions des
  entrées en forme courte : décision pure `load_connecting_once`, tests
  hôte. Nouveau scénario QEMU `reconnect-file-only` (volume déconnecté
  par `silex-testos`) ; il échoue avec le chargeur précédent.
- Le commentaire du chargeur qui disait suivre EDK2 sans le faire est
  corrigé ; README (25 scénarios), conception, guides de
  l'administrateur et du développeur à jour.

## 0.0.100 — 2026-12-07 · « gris clair sur noir »

- Après une image qui a rendu la main, le chargeur réinitialise la
  console puis la remet explicitement en gris clair sur noir : la
  réinitialisation d'EDK2 ne remet que le fond à noir et garde la couleur
  du texte choisie par l'image (un texte noir aurait rendu le menu
  invisible).
- `silex-testos` (`register-return`) laisse la console en jaune sur bleu
  avant de rendre la main ; le scénario `returns` attend, sur la ligne du
  retour, l'effacement de l'écran et la séquence du gris clair sur noir
  qu'écrit le terminal série d'OVMF (`ESC[0m ESC[37m ESC[40m`). Sans la
  remise explicite, seule la séquence jaune sur noir apparaît et le
  scénario échoue.
- Guide de l'utilisateur : la console revient aussi au premier mode
  texte (80 × 25 sous EDK2). Conception et guide du développeur à jour.

## 0.0.99 — 2026-12-07 · « la touche attend le menu »

- Scénario `self-entries` : `1` était envoyé dès la ligne
  `boot: error: cannot start Silex on another volume`, juste avant que le
  chargeur ne jette les touches en attente pour réafficher le menu ; la
  touche pouvait être perdue et le scénario finir en délai dépassé (vu
  une fois dans `cargo xtask check`). Elle part désormais sur le menu
  réaffiché, `> 3. Silex on another volume`.
- Tous les scénarios audités : `reconnect` attend déjà le menu
  réaffiché, `chainload-fail` et `returns` attendent la fin du compte à
  rebours, `watchdog` 330 s ; `early-keys` frappe exprès avant le menu.
  Nouveau test hôte `no_input_races_the_key_flush_after_a_launch` : aucune
  touche déclenchée par une ligne de lancement sans attente.
- Guide du développeur : le scénario et la règle d'écriture des envois.

## 0.0.98 — 2026-12-07 · « la garde, quelle que soit la page »

- `check_stack_guard` ne s'appuie plus sur `translate`, qui ignore les
  pages de 1 Gio : il refuse toute entrée présente qui couvre la page de
  garde en descendant vers elle, page de 4 Kio, de 2 Mio ou de 1 Gio, et
  même une entrée de la racine marquée `HUGE` (`Mapper::is_covered`).
  Tests hôte avec une page de 1 Gio et une entrée `HUGE` de la racine
  écrites à la main.
- Commentaire du chargeur, conception, guide du développeur et référence
  disent la règle exacte.

## 0.0.97 — 2026-12-07 · « le contrat dit ce que fait le code »

- `BOOT_INFO_TRUNCATED` : la documentation dit aussi la seconde cause du
  drapeau, une moitié de région `Usable` perdue faute de place pendant le
  rognage (`clip_usable`). Format binaire inchangé (`BOOT_INFO_VERSION`
  reste 4).
- `BootInfo::regions_ptr` : régions triées par début, aucune région
  `Usable` n'en chevauche une autre (invariant que le noyau vérifie).
- Même texte dans le contrat de la conception, dans le guide du
  développeur et pour `memory: map truncated` dans la référence.

## 0.0.96 — 2026-12-07 · « rien hors de portée du noyau »

- Toutes les pages du chargeur (tables de pages, segments, pile, zone du
  `BootInfo`) sont allouées sous `LOADER_ALLOCATION_MAX` =
  `PHYSMAP_LIMIT − 1` (allocation UEFI `MaxAddress`, au lieu de
  `AnyPages`) : un micrologiciel qui sert les allocations du haut de la
  mémoire ne peut plus les placer là où la projection physique ne va pas
  (le noyau aurait fini en triple faute muette).
- Contrôle de défense avant la sortie des services de démarrage : la
  racine du noyau, chacune de ses tables de la moitié haute, chaque
  segment et la pile doivent être couverts par la projection physique.
  Décision pure `silex_paging::check_reachable_by_kernel` (tests hôte) ;
  refus `boot: error: cannot map kernel: kernel memory outside the
  physical mapping` (`MapFailure::OutsidePhysicalMapping`), pages rendues.
- Nouveau scénario QEMU `outside-physmap` : fonctionnalité
  `selftest-outside-physmap` du chargeur, qui donne la racine pour non
  couverte au contrôle ; refus, `boot: freed`, puis main rendue au
  micrologiciel. Sans le contrôle, le noyau démarre.
- Commentaires du chargeur corrigés (`physical_memory`, `check_mapped`,
  passage de relais). Documentation : README (24 scénarios, limite des
  128 Tio), conception, guides de l'administrateur et du développeur,
  référence.

## 0.0.95 — 2026-12-07 · « toutes les formes d'entrée »

- Entrées réduites au fichier (premier nœud « File Path », sans support
  ni partition) : lancées depuis le premier volume, dans l'ordre que donne
  le micrologiciel, où `LoadImage` n'échoue pas ; elles échouaient
  jusqu'ici (`boot: error: cannot start …`). Décisions pures
  `expand_file_only` et `load_from_first` dans `silex-bootmenu` (tests
  hôte) ; une image refusée par la politique de sécurité arrête aussi la
  recherche, pour être déchargée.
- Disques clonés : « la première partition qui correspond gagne » est
  décidé par `expand_with_first` sur la suite des volumes (tests hôte),
  et non plus par une boucle du chargeur.
- Entrée sans données optionnelles : `launch` reçoit les données et ne
  demande pas d'options de chargement quand elles sont vides (test hôte) ;
  le chargeur ne décide plus rien.
- Nouveaux scénarios QEMU : `arrows` (flèche bas puis Entrée),
  `full-path` (chemin complet), `file-only` (fichier seul) et
  `no-options` (sans données optionnelles). `self-entries` lance aussi
  l'entrée « Silex on another volume », dont l'échec est signalé.
  `silex-testos` écrit au démarrage le format de sa partition :
  `chainload` vérifie qu'il s'agit d'une partition MBR (disque vvfat de
  QEMU).
- `silex-testos` : fonctionnalités `register-full-path`,
  `register-file-only`, `register-no-options` ; lignes
  `testos: started (no options)` et `testos: on an MBR partition`.
- Documentation : README (formes d'entrées, 23 scénarios), conception,
  guides de l'administrateur et du développeur, référence.

## 0.0.94 — 2026-12-07 · « le menu dit ce qu'il ne montre pas »

- Entrées de 4 Kio : une variable `Boot####` est lue jusqu'à 4 Kio
  (`MAX_ENTRY_BYTES`, au lieu de 1 Kio). Au-delà, elle n'est plus
  ignorée en silence : la ligne `boot: entry Boot#### skipped (too
  large)` la signale (`SkippedEntry`).
- Plus de huit autres systèmes : les suivants sont lus et comptés, et le
  menu affiche sous la liste `boot: <n> more entries not shown`
  (`MoreEntries`, `render_menu`).
- La limite du nombre d'entrées, le comptage et le signalement sont
  décidés par `keep_entries` dans `silex-bootmenu`, sur un trait
  `EntryStore` (tests hôte) ; le chargeur ne fait que lire les variables.
- Pile : les variables des entrées (neuf emplacements de 4 Kio) et le
  chemin développé d'un lancement (`EXPANDED_PATH_MAX`, 5 Kio, au lieu
  de 2 Kio) sont dans une zone allouée au micrologiciel, plus sur la
  pile, qu'utilise aussi l'autre système lancé. Mesuré sous QEMU : environ
  10 Kio de pile au plus profond d'un lancement.
- Nouveau scénario `many-entries` (`silex-testos` avec
  `register-many-entries` : neuf entrées de plus, dont une sans
  description, puis une de 4,5 Kio) : la ligne de l'entrée trop grande,
  `3. Boot0103`, `9. Silex test OS extra`, `boot: 2 more entries not
  shown`, puis Silex au bout du compte à rebours.
- Scénario `reconnect` : le second `2` est envoyé dès le menu
  réaffiché (`> 2. Silex test OS`) et non plus dès la ligne
  `boot: Silex test OS returned`. Depuis la 0.0.93, une touche arrivée
  avant le réaffichage est jetée avec les touches en attente : le
  scénario échouait alors par intermittence (délai dépassé).
- Documentation des touches et des limites du menu (huit entrées, 4 Kio,
  64 caractères ASCII et `?`, entrées sans fichier comme USB et PXE non
  proposées) : README, conception, guides de l'utilisateur, de
  l'administrateur et du développeur, référence (messages et valeurs).

## 0.0.93 — 2026-12-07 · « touches d'avant le menu jetées, console remise en état »

- Menu : les touches en attente sont jetées (réinitialisation de
  l'entrée, ou lecture d'au plus 64 touches si elle échoue) avant le
  premier affichage du menu, au démarrage puis à chaque retour au menu
  après un lancement. Une touche frappée pendant le démarrage du
  micrologiciel, ou dans un autre système, ne lance plus rien et
  n'arrête plus le compte à rebours. Règle dans `silex-bootmenu`
  (`discards_pending_keys`, tests hôte).
- Menu : après une image qui a rendu la main, la console est
  réinitialisée (état par défaut, écran effacé) avant la ligne
  `boot: <entrée> returned` et le menu. Décision `Launch::resets_console`
  (tests hôte) ; un lancement manqué ne touche pas à l'écran.
- Nouveau scénario `early-keys` : `2` puis `Entrée` envoyés dès la ligne
  `BdsDxe: starting`, chargeur compilé avec `selftest-early-keys` (2 s
  d'attente avant le menu, sans quoi les touches du banc arrivent après
  le premier affichage) ; le compte à rebours doit aller au bout et
  démarrer Silex, testos ne doit pas démarrer. Sans le vidage, `2` lance
  testos.
- Scénario `returns` : la ligne `boot: Silex test OS returned` doit
  suivre l'effacement d'écran `ESC[2J` écrit par la réinitialisation de
  la console. Nouvelle attente `Expect::AllOf` (plusieurs textes sur une
  ligne).
- README (18 scénarios, plus un lent), plan, conception, guides de
  l'utilisateur, de l'administrateur et du développeur mis à jour.

## 0.0.92 — 2026-12-07 · « un chemin réparti sur plusieurs nœuds »

- Reconnaissance du chargeur : UEFI permet de répartir le chemin d'un
  fichier sur plusieurs nœuds « Media / File Path » consécutifs (chacun
  avec ou sans `\` en tête ou en fin). `file_path_of` les assemble dans
  un tampon borné (`FILE_PATH_MAX`, 512 octets), un seul `\` entre deux
  morceaux ; si plusieurs suites sont séparées par d'autres nœuds, la
  dernière compte. Une entrée de Silex écrite en plusieurs nœuds est
  donc cachée ; un chemin trop long pour le tampon n'est jamais pris pour
  celui du chargeur (l'entrée est proposée).
- Le chemin du chargeur lui-même est assemblé de la même façon ; le repli
  sur `\EFI\BOOT\BOOTX64.EFI` (chemin inconnu, sans nœud « fichier » ou
  trop long) est décidé par `own_file_path` dans `silex-bootmenu`, testé
  sur l'hôte, au lieu de l'être dans le chargeur.
- Guide de l'administrateur (entrées retenues) et référence (valeurs
  fixes) mis à jour.

## 0.0.91 — 2026-12-07 · « jamais de ligne sans nom dans le menu »

- Menu : une entrée à la description vide n'est plus affichée comme une
  ligne blanche (`  2. `) ; elle porte le nom de sa variable, par exemple
  `Boot0003`. Décision dans `silex-bootmenu` (`entry_label`, tests hôte),
  le chargeur ne fait que l'appeler.
- Guide de l'utilisateur et référence (lignes du menu) mis à jour.

## 0.0.90 — 2026-12-07 · « les applications du micrologiciel ne sont pas des systèmes »

- Menu : une entrée `Boot####` n'est proposée que si elle est de
  catégorie `BOOT` (bits 8 à 12 de ses attributs nuls). Une entrée de
  catégorie `LOAD_OPTION_CATEGORY_APP` (`0x100` : shell UEFI, outil de
  diagnostic du constructeur) ou d'une catégorie réservée n'est plus
  listée comme un système d'exploitation.
- `LoadOption` porte `boot_category` ; `is_bootable_entry` l'exige
  (test hôte : chaque bit de la catégorie exclut l'entrée, les bits
  voisins non).
- Conception, guides de l'administrateur (entrées retenues, dépannage)
  et de l'utilisateur mis à jour.

## 0.0.89 — 2026-12-07 · « le module testos hors du chargeur »

- `silex-bootmenu` : le module `testos` (conventions de `silex-testos`
  et l'aide aux tests `other_partition`) passe derrière une
  fonctionnalité cargo `testos`, activée par `silex-testos` et `xtask`
  seulement. Le chargeur compile la crate sans ce module : une référence
  à `silex_bootmenu::testos` depuis `boot/` ne compile plus. Les tests de
  la crate elle-même le voient toujours (`cfg(test)`).
- `xtask` : test qui vérifie, dans les manifestes, que seuls
  `silex-testos` et `xtask` activent la fonctionnalité.
- Guide du développeur : rôle de la fonctionnalité dans la table des
  crates.

## 0.0.88 — 2026-12-07 · « des textes qui restent vrais après la publication »

- README, manuel : plus aucun texte qui se périme à la publication. La
  ligne d'état du README dit « jalon 1.1 terminé » et que la 0.1.0 le
  publie ; l'accueil du manuel aussi, au lieu de « en cours de
  finition ». Le guide de l'utilisateur ne dit plus que le dépôt n'est
  pas encore public : chaque version publiée y porte l'étiquette
  `v<version>`, et son archive est jointe à sa page de publication
  (lien vers `github.com/yrbane/silex/releases`). Le contenu de l'archive
  qu'il décrit suit celui de la 0.0.85 (dépendances, conception, plans ;
  reproductible). Le guide de l'administrateur ne dit plus que les
  versions 0.0.x « restent des commits locaux » : la 0.1.0 est la
  première version publiée, les 0.0.x sont des commits de l'historique
  sans étiquette, et chaque version suivante suit la procédure de
  publication.
- Plan du jalon 1.1, document public : un en-tête dit qu'il a été
  exécuté, que la 0.1.0 publie son résultat et que l'état final fait foi
  dans `CHANGELOG.md` et le manuel ; ses 55 cases sont cochées ; la
  correspondance tâche → version (0.0.4 à 0.0.13) est amendée comme
  caduque ; « sept étapes » de `check` est amendé (neuf aujourd'hui).
- Conception : `xtask` n'assemble pas d'image disque mais une partition
  en dossier, que QEMU présente comme disque FAT (`vvfat`).

## 0.0.87 — 2026-12-07 · « OVMF de Fedora, prérequis Debian complets »

- OVMF est aussi cherché à l'emplacement du paquet `edk2-ovmf` de Fedora
  (`/usr/share/edk2/ovmf/OVMF_CODE.fd` et `OVMF_VARS.fd`), après Arch
  Linux et Debian/Ubuntu ; chemins non vérifiés sur une machine Fedora,
  ce que le guide de l'administrateur et le README disent (test de
  l'hôte : ce couple seul présent est trouvé).
- La ligne d'installation Debian/Ubuntu est complète comme celle d'Arch :
  `apt-get install qemu-system-x86 ovmf build-essential git rustup`
  (Debian 13 et suivantes, Ubuntu 24.04 et suivantes ; ailleurs,
  `rustup` depuis rustup.rs), identique dans le README et le guide.
- Dépannage : le texte réel d'OVMF introuvable est cité en entier, avec
  sa dernière ligne (`définir SILEX_OVMF_CODE et SILEX_OVMF_VARS pour
  indiquer un autre emplacement`) ; il est le même sous `run`, `test` et
  `check`, affiché avant toute compilation (validation des variables
  `SILEX_*` de la 0.0.84), code de sortie 1 — observé pour les trois
  commandes, OVMF masqué.

## 0.0.86 — 2026-12-07 · « build et run à part, pas de démarrage par le réseau »

- `cargo xtask build` et `cargo xtask run` ont leur propre partition,
  `target/run/esp/`, et leur propre fichier de variables UEFI,
  `target/run/ovmf-vars.fd` : une fenêtre de `run` ouverte pendant
  `cargo xtask test` ne voit plus sa partition ni ses variables récrites
  par le scénario `boot`, qui garde `target/esp/boot/` et
  `target/ovmf-vars-boot.fd` (test de l'hôte : aucun chemin de `build` et
  `run` n'est celui d'un scénario, ni dans l'un d'eux).
- La machine virtuelle de l'outillage n'essaie plus de démarrer par le
  réseau (PXE) après chaque option refusée : la carte réseau est une
  `e1000e` sans ROM (`romfile=` vide), sur un réseau utilisateur isolé
  (`-netdev user,id=net0,restrict=on`) ; test de l'hôte sur les
  arguments. `-nic none`, d'abord essayé, a été écarté : avec QEMU 11.1
  et KVM, la machine gelait au démarrage du micrologiciel dans un
  lancement sur quatre environ (scénarios en échec par délai dépassé),
  débloquée par la seule connexion au moniteur ; aucun gel en vingt
  essais avec ce réseau. Suite des scénarios : 70 s avant, 59 s et 62 s
  après.
- Manuel : fichiers produits, commandes QEMU à la main (guide du
  développeur, guide de l'utilisateur), sortie de `build`, README.

## 0.0.85 — 2026-12-07 · « une archive reproductible et anonyme, complète »

- `cargo xtask dist` produit une archive reproductible et anonyme :
  `tar` (GNU) avec `--sort=name`, `--owner=0 --group=0 --numeric-owner`,
  `--mode=u=rwX,go=rX`, `--format=gnu`, toutes les entrées datées du
  commit `HEAD` (`git log -1 --format=%ct`, l'époque 0 hors de git) et
  compression par `gzip -n` (ni nom ni date). Tests sur l'hôte : liste
  des options, archive sans propriétaire et à la date donnée, mêmes octets
  après que les fichiers ont été récrits, date tirée de git ou fixe.
- En le prouvant, deux constructions du chargeur à partir des mêmes
  sources différaient (date de l'en-tête PE et identifiant de débogage),
  et le chargeur contenait des chemins de la machine qui construit (le
  dossier de cargo, dans les emplacements de panique de la crate `uefi`).
  Le chargeur est désormais construit avec `--remap-path-prefix` (dossier
  de cargo → `/cargo`, racine du dépôt → `/silex`), `/Brepro` et
  `/DEBUG:NONE` (`build::loader_rustflags`, drapeaux hérités gardés en
  tête, testée sur l'hôte) ; `dist` refuse un chargeur ou un noyau qui
  contiendrait encore l'un de ces chemins (`archive refusée : <binaire>
  contient le chemin local <chemin>`, `local_path_in` testée sur l'hôte).
  Deux `dist` successifs, le second après avoir touché toutes les
  sources, donnent la même somme SHA-256.
- L'archive contient tout ce que le README cite : `docs/dependencies.md`,
  `docs/design/` et `docs/plans/` s'ajoutent au manuel (test de l'hôte :
  chaque lien relatif du README est dans l'archive).
- `[workspace.package]` déclare `repository =
  "https://github.com/yrbane/silex"` et `rust-version = "1.96"`, hérités
  par chaque crate (test de l'hôte : la version minimale est celle de
  `rust-toolchain.toml`, chaque membre hérite des deux).
- README et manuel (commandes, fichiers produits, `RUSTFLAGS`, messages)
  mis à jour.

## 0.0.84 — 2026-12-07 · « variables SILEX_* validées d'un coup, avant de compiler »

- OVMF : `SILEX_OVMF_CODE` et `SILEX_OVMF_VARS` définies, elles seules
  comptent — un fichier absent est une erreur qui le nomme
  (`SILEX_OVMF_CODE désigne un fichier absent : <chemin>`), jamais
  remplacé en silence par un emplacement connu ; une seule des deux
  définie est une erreur (`SILEX_OVMF_CODE est définie mais pas
  SILEX_OVMF_VARS : définir les deux, ou aucune`, ou l'inverse). Fonction
  pure `locate_ovmf`, erreur typée `OvmfError`, tests de l'hôte (RED
  constaté sur l'ancienne fonction).
- Toutes les variables `SILEX_*` d'une commande qui lance QEMU sont lues
  et validées en une fois, avant toute compilation, toutes les erreurs
  affichées ensemble (`env::qemu_settings`, testée sur l'hôte : valeurs
  valides, erreurs groupées, valeur non Unicode, délai lu seulement par
  qui s'en sert) : `run` (`SILEX_NO_KVM`, OVMF), `test` (les quatre),
  `check` avant sa première étape quand son plan comprend `qemu-test`
  (`launches_qemu`). Une valeur refusée de `SILEX_NO_KVM` n'apparaît plus
  après la compilation, au lancement de QEMU.
- README et manuel (variables, commandes, messages) mis à jour.

## 0.0.83 — 2026-12-07 · « entrée par entrée, jamais de référence »

- `silex_paging::TableAccess` ne rend plus de référence à une table
  entière (`table(frame) -> &mut Table`) mais lit et écrit une entrée à la
  fois (`read`, `write`) : le processeur écrit les bits « accédé » et
  « modifié » des tables actives, et une référence Rust à une table qu'il
  modifie n'est pas correcte. `IdentityTables` (chargeur) et
  `PhysmapTables` (noyau) font des accès volatils par pointeur brut,
  indice vérifié ; leurs commentaires `SAFETY` disaient à tort que le
  processeur ne faisait que lire. `clear_lower_half` et
  `lower_half_is_clear` reçoivent l'accès et la racine ; la racine du
  chargeur est écrite entrée par entrée, celle du firmware seulement lue.
  Changement de structure sans effet observable : les 87 tests de
  `silex-paging` (arène de tables en mémoire), Miri et les scénarios QEMU
  le couvrent.
- Mémoire non initialisée : le fichier du noyau et les pages de ses
  segments, fraîchement allouées, sont mis à zéro par un pointeur brut
  (`write_bytes`) avant qu'une tranche ne les désigne. Revue des autres
  cas du chargeur et du noyau : tables de pages (écrites entrée par
  entrée), zone du `BootInfo` (écrite par pointeur brut), tableau des
  régions (initialisé emplacement par emplacement avant toute tranche),
  tampons du menu (déjà mis à zéro) : aucune autre référence sur de la
  mémoire non initialisée.
- Guide du développeur mis à jour (accès aux tables, contrats
  `unsafe`).

## 0.0.82 — 2026-12-07 · « phys_offset vérifié, aucune région libre qui en chevauche une autre »

- Le noyau vérifie le champ `phys_offset` du `BootInfo`, partie du
  contrat jamais contrôlée jusqu'ici : `invalid boot info: bad
  phys_offset` s'il ne vaut pas `PHYS_OFFSET` (prédicat pur
  `silex_boot_info::is_valid_phys_offset`, testé sur l'hôte).
- Chevauchements de régions : le chargeur, après la normalisation de la
  carte finale (donc après la sortie des services de démarrage), rogne en
  place chaque région `Usable` contre toute région qu'elle chevauche —
  la région non utilisable gagne, deux régions `Usable` qui se
  chevauchent n'en font qu'une, une région `Usable` qui en contient une
  autre est coupée en deux et, sans place libre pour la moitié droite,
  celle-ci est perdue et la carte marquée tronquée, jamais écrite au-delà
  du tableau. Fonction pure `silex_boot_info::clip_usable`, sans
  allocation, testée sur l'hôte : chevauchement à gauche, à droite,
  inclusion dans les deux sens, plages identiques, chaîne de
  chevauchements, union de deux `Usable`, coupe sans place, carte sans
  chevauchement inchangée.
- Le noyau vérifie à son entrée qu'aucune région `Usable` n'en chevauche
  une autre (`silex_boot_info::has_overlapping_usable`, testé sur
  l'hôte) et panique sinon : `memory: overlapping regions`. `usable_bytes`
  documente cet invariant, dont il dépend.
- Manuel (contrat, étapes du chargeur et du noyau, messages) et
  conception mis à jour.

## 0.0.81 — 2026-12-07 · « pas de NX, pas de saut »

- Le chargeur vérifie, dans `boot()` avant toute allocation, que le
  processeur offre le bit NX (`CPUID` `0x8000_0001`, bit 20 d'`EDX`, la
  feuille devant exister) : sans lui, l'activation de `EFER.NXE` au
  passage de relais fautait après la sortie des services de démarrage,
  arrêt silencieux. Refus : `boot: error: unsupported CPU: no NX`
  (`BootError::NoExecuteUnsupported`). Décision pure
  `silex_paging::supports_no_execute`, testée sur l'hôte (bit présent,
  absent, feuille étendue absente).
- Fonctionnalité `selftest-no-nx` du chargeur : seul l'`EDX` lu perd le
  bit NX, la décision et le refus sont ceux de toute exécution ; elle ne
  sert qu'à la variante du scénario. Nouveau scénario `no-nx` (refus
  attendu, puis le retour d'erreur au micrologiciel ; `boot: ok`
  interdit) : 17 scénarios ordinaires et un lent.
- README, manuel (étapes du chargeur, scénarios, messages, dépannage,
  limites) et conception mis à jour.

## 0.0.80 — 2026-12-07 · « chaque page de son alias »

- Le noyau contrôle l'alias, dans la projection physique, de CHAQUE page
  de 4 Kio de son texte et de ses données constantes (lecture seule, NX),
  de ses données et de sa `.bss` (inscriptibles, NX) et de sa pile (ses
  16 pages), au lieu d'une adresse témoin par partie : ce que la
  conception annonçait (« vérifiée par le noyau à chaque démarrage ») est
  désormais exact. `kernel/linker.ld` pose les bornes (`__text_start`,
  `__text_end`, `__rodata_start`, `__rodata_end`, `__data_start`,
  `__bss_end`).
- Fonctions pures de `silex-paging`, testées sur l'hôte :
  `pages_touching` (pages de 4 Kio d'une plage : bornes non alignées,
  plage vide ou renversée, fin de l'espace d'adressage sans débordement)
  et `check_physmap_aliases` (chaque page contrôlée et comptée ; une seule
  page fautive au milieu d'une partie est trouvée et nommée ; une adresse
  non canonique est `address not mapped`).
- La ligne du noyau donne le nombre de pages contrôlées :
  `paging: physmap aliases checked (<n> pages)` (21 aujourd'hui : 3 de
  texte, 1 de constantes, 1 de données, 16 de pile). Les scénarios `boot`,
  `truncate` et `unmapped` exigent au moins 19 pages (une par segment et
  toute la pile) ; la ligne sans compte, ou un compte trop petit, est
  refusée (test de l'hôte).
- README, manuel (guides, référence, schéma), conception et plan citent
  la nouvelle ligne.

## 0.0.79 — 2026-12-07 · « aucun segment sur la pile »

- `silex_paging::plan_segment` reçoit la plage réservée à la pile du
  noyau et à sa page de garde (`[KERNEL_STACK_GUARD, KERNEL_STACK_TOP)`,
  nouvelle constante `KERNEL_STACK_GUARD` de `silex-boot-info`) : un
  segment dont une page y tombe est refusé avant toute allocation pour
  lui, `cannot map kernel: segment overlaps the kernel stack` (nouvelle
  variante `MapFailure::OverlapsKernelStack`). Tests sur l'hôte : dernier
  octet dans la garde, garde seule, page de la pile, pile contenue ou
  contenante, taille non multiple de 4 Kio, segments juste à côté
  acceptés, dernière page de l'espace d'adressage sans débordement.
- Une fois segments, pile et projection physique posés, le chargeur
  vérifie que la page de garde ne se traduit en rien
  (`silex_paging::check_stack_guard`, `cannot map kernel: kernel stack
  guard page mapped` sinon, variante `MapFailure::StackGuardMapped`) ;
  test sur l'hôte avec une garde vide, une garde projetée en 4 Kio et une
  garde couverte par une page de 2 Mio.
- Manuel (référence des raisons de `cannot map kernel`, étapes du
  chargeur, constantes) et conception mis à jour.

## 0.0.78 — 2026-12-07 · « documents au propre, une bannière à jour »

- Conception et plan, désormais dans `docs/design` et `docs/plans`,
  relus et mis au propre (`git grep` sur les fichiers suivis) : une règle
  sur les messages de commit, propre au travail local et sans objet dans
  le projet, est retirée de la conception et du plan ; le plan parle
  d'« utilitaire de test » pour les fonctions qui fabriquent les données
  des tests ; les étapes de publication du plan qui sortaient du projet
  (création du dépôt, sites de présentation) se réduisent à « publication
  de la version », et la conception ne cite plus ces sites.
- `cargo xtask bump` met aussi à jour la bannière `silex X.Y.Z` de la
  sortie réelle citée par le README (restée à 0.0.71) : fonction pure
  `set_readme_banner` (une seule ligne `silex X.Y.Z`, erreur sinon), et un
  test de l'hôte vérifie que le README du dépôt porte la version de
  l'espace de travail. Guide de l'administrateur et référence (`bump`) mis
  à jour.
- README : `build` et `dist` ne demandent que la chaîne Rust (et `tar`),
  ni QEMU ni OVMF, comme la référence le disait déjà ; seuls `run`, `test`
  et `check` les exigent. Le workflow d'intégration continue et sa
  description (README, guide de l'administrateur) sont vérifiés conformes,
  scénario lent compris.

## 0.0.77 — 2026-12-07 · « sept lignes, neuf au plus »

- Lignes du noyau comptées dans le code (`kernel/src/main.rs`) : sept
  dans un démarrage ordinaire (`silex <version>`, `memory: <n> MiB
  usable`, `paging: lower half unmapped`, `paging: physmap aliases
  checked`, `paging: physmap excludes non-RAM (0xa0000 unmapped)`,
  `paging: usable regions mapped`, `boot: ok`), neuf au plus avec
  `memory: map truncated` et `memory: unmapped regions reserved`.
- Le guide de l'utilisateur, le README (sortie réelle), la conception et
  le plan le disent tous ; l'étape du plan qui annonçait encore « les
  trois lignes » est amendée.

## 0.0.76 — 2026-12-07 · « un Cargo.lock jamais en retard »

- `cargo xtask bump` récrit aussi la version des paquets de l'espace de
  travail dans `Cargo.lock`, par une fonction pure sur le texte du verrou
  (`set_lock_versions`) : seules les sections `[[package]]` dont le nom est
  celui d'un membre (lu dans son `Cargo.toml`) changent ; un paquet tiers
  ou étranger de même version reste tel quel ; un membre absent du verrou
  est une erreur, sans rien écrire.
- L'alias `cargo xtask` devient `run --locked -p xtask --` : un
  `Cargo.lock` en retard est refusé (`cannot update the lock file … because
  --locked was passed`) au lieu d'être récrit en silence par le premier
  appel ; les étapes de `check` passaient déjà `--locked`.
- Tests de l'hôte : verrou récrit paquet par paquet, membre manquant,
  noms des membres tirés de `members` et des manifestes, `bump` complet
  sur un dépôt minimal (verrou compris), alias verrouillé.
- README (commandes), guide de l'administrateur (alias, `bump`), guide du
  développeur (`version.rs`) et référence (alias, `bump`) mis à jour.

## 0.0.75 — 2026-12-07 · « BitLocker : la clé de récupération sera demandée »

- Avertissement en évidence là où l'on décide de lancer Windows ou un
  Linux chiffré par Silex : limites du README (en tête), limites de la
  conception, guide de l'utilisateur (« Choisir un système » et limites),
  guide de l'administrateur (« Cohabitation avec d'autres systèmes »). Le
  mécanisme en une phrase : la chaîne de démarrage mesurée change (Silex
  s'y ajoute, PCR 4), si bien que la clé du disque scellée au TPM n'est
  pas libérée et que la clé de récupération est demandée. Le conseil :
  avoir la clé de récupération sous la main, ou démarrer ce système depuis
  le menu de démarrage du micrologiciel lui-même.
- Guide de l'administrateur : la dernière mention d'une « règle UEFI » de
  comparaison des partitions devient la règle d'EDK2 (oubli de 0.0.73).

## 0.0.74 — 2026-12-07 · « les disques que le micrologiciel n'a pas connectés »

- Une entrée en forme courte dont la partition est introuvable n'échoue
  plus aussitôt : le chargeur connecte une fois les pilotes de tous les
  contrôleurs (`locate_handle_buffer(AllHandles)` puis
  `connect_controller(…, récursif)`, échecs par poignée ignorés) et cherche
  une seconde et dernière fois. Un micrologiciel en démarrage « rapide » ne
  connecte que le disque de démarrage : la partition de Windows sur un
  autre disque n'avait pas encore de volume.
- Décision pure dans `silex-bootmenu` : `find_partition` sur le trait
  `PartitionSearch` (`search`, `connect_all`), tests de l'hôte avec une
  simulation qui enregistre les appels (trouvée d'emblée : rien connecté ;
  introuvable : connexion puis seconde recherche ; jamais plus d'une
  connexion).
- Nouveau scénario QEMU `reconnect` : `silex-testos`, inscrit avec la
  fonctionnalité `register-disconnect` (options `silex-testos-disconnect`),
  déconnecte les pilotes de son volume, vérifie qu'il n'offre plus de
  système de fichiers et rend la main ; relancé depuis le menu, il n'est
  trouvé qu'après la connexion de tous les contrôleurs. Avec le chargeur
  précédent, le second lancement échouait (`boot: error: cannot start
  Silex test OS`).
- README (nombre de scénarios), conception, guide de l'administrateur
  (chemins courts, liste des scénarios), guide du développeur (tableau des
  scénarios) et référence (messages de `silex-testos`) mis à jour.

## 0.0.73 — 2026-12-07 · « partitions reconnues comme le micrologiciel les reconnaît »

- `same_partition` (`silex-bootmenu`) suit la règle d'EDK2 : mêmes numéro
  de partition, format de partition et type de signature, puis même
  signature (4 octets pour MBR, 16 pour un GUID). Le début et la taille ne
  comptent plus : une partition déplacée ou agrandie qui garde son GUID est
  toujours trouvée (le micrologiciel la démarre, Silex affichait
  `cannot start`). Un type de signature autre que MBR ou GUID (0,
  « aucune », notamment) ne correspond jamais, pas même à lui-même.
- Tests de l'hôte : un nœud qui ne diffère que par le début ou la taille
  correspond (GPT et MBR, et par `matches_partition`) ; numéro, format ou
  type de signature différents ne correspondent pas ; types 0, 3 et 0xFF
  ne correspondent jamais.
- README (limites), conception et guide de l'administrateur décrivent la
  règle d'EDK2 au lieu d'une « règle UEFI » qui n'en était pas une.

## 0.0.72 — 2026-12-07 · « projection physique bornée à sa fenêtre »

- La projection physique ne reçoit plus que les adresses physiques sous
  `PHYSMAP_LIMIT` (`KERNEL_BASE − PHYS_OFFSET`, nouvelle constante de
  `silex-boot-info`) : `PHYS_OFFSET + p` reste sous `KERNEL_BASE`, loin de
  la pile du noyau et de sa page de garde, même avec des adresses
  physiques de 52 bits. La mémoire vive au-delà n'est ni retenue ni
  projetée ; la comparaison de la carte finale la transmet `Reserved`
  (drapeau `BOOT_INFO_UNMAPPED_RESERVED`).
- Le parcours de la projection ne visite plus que les blocs de 2 Mio qui
  contiennent de la mémoire vive : d'une plage, il saute au bloc où
  commence la suivante. Un descripteur fantaisiste à 2^51 ne coûte plus
  des milliards de pas. Nouveau type pur `silex_paging::PhysicalMemory`
  (plages bornées, `pages`, `covers`), qui remplace `physmap_end` (retiré).
- Tests de l'hôte : pas comptés pour une plage à 2^51 (aucun, rien de
  couvert, région transmise `Reserved`), plage à cheval sur la limite,
  décisions identiques à un parcours de tous les blocs (droits des trames
  du noyau, 2 Mio ou 4 Kio, trames en partie vives jamais posées).
- Conception, plan et guide du développeur (étapes « projection
  physique » et « carte mémoire », constante `PHYSMAP_LIMIT`), référence
  (`no usable memory`) mis à jour.

## 0.0.71 — 2026-12-07 · « un README pour qui découvre Silex »

- README réécrit pour une personne qui découvre le projet : présentation
  et but à long terme, état et badge CI, ce qui fonctionne aujourd'hui,
  démarrage rapide (paquets Arch Linux et Debian/Ubuntu tels que le guide
  de l'administrateur les donne, nightly de Miri, `cargo xtask run` et
  `test`), sortie série réelle du scénario `boot`, tableau des commandes et
  de leurs messages, variables `SILEX_*`, organisation du dépôt (une ligne
  par crate), feuille de route avec le jalon 1.1 fait, limites connues,
  liens vers le manuel, la conception, le plan et le journal, licence.
  Chaque commande et chaque message cités sont ceux du manuel, à
  l'identique.
- Manuel : le noyau écrit sept lignes sur une machine neuve, pas six
  (guide de l'utilisateur, présentation et limites, en accord avec le
  tableau « Les sept lignes du noyau ») ; jalon 1.1 marqué fait dans les
  feuilles de route des guides de l'utilisateur et du développeur.

## 0.0.70 — 2026-12-07 · « documents publiables »

- Le document de conception et le plan du jalon 1.1 sont relus pour la
  publication, dans `docs/design` et `docs/plans` : chaque décision garde
  ses raisons et son contenu ; la section 8 de la conception devient
  « Décisions du projet » ; le plan reste le récit de la construction du
  jalon 1.1, notes « Amendé en … » comprises.
- Aucun contenu technique modifié.

## 0.0.69 — 2026-12-07 · « intégration continue »

- Nouveau workflow `.github/workflows/ci.yml` (`CI`) : à chaque poussée,
  sur toute branche, et à chaque demande de fusion, un travail sur
  `ubuntu-24.04` (45 minutes au plus, lecture seule du dépôt, exécution
  précédente de la même référence annulée) installe `qemu-system-x86` et
  `ovmf`, la chaîne de `rust-toolchain.toml` et le nightly de Miri (`miri`,
  `rust-src`), met en cache `~/.cargo/registry`, `~/.cargo/git` et
  `target` (clé : `Cargo.lock`, `rust-toolchain.toml`, nightly), puis lance
  `cargo xtask check`, `cargo xtask test --slow` et `cargo xtask dist`, et
  conserve l'archive comme artefact `silex-esp`. `SILEX_NO_KVM=1` et
  `SILEX_TEST_TIMEOUT=180` pour tout le travail.
- Le nightly de Miri reste défini dans `xtask` (`MIRI_TOOLCHAIN`) : le
  workflow le répète, et le test
  `the_ci_workflow_installs_the_miri_nightly_of_xtask` échoue s'ils
  diffèrent.
- `check --changed` : un changement dans `.github/` lance clippy et les
  tests de `xtask` sur l'hôte.
- Workflow non encore exécuté : il le sera à la première poussée.
- Manuel : la section « Intégration continue » décrit le workflow (fin de
  l'encadré « Prévu ») ; README : badge `CI` et scénario lent lancé par
  l'intégration continue.

## 0.0.68 — 2026-12-07 · « ne lancer que les tests qui comptent »

- `cargo xtask test <nom>…` n'exécute que les scénarios nommés, dans
  l'ordre donné, lents compris ; un nom inconnu est refusé avec la liste
  des noms valides. `cargo xtask test --list` affiche chaque scénario,
  `normal` ou `lent`, et ce qu'il prouve (nouveau champ `purpose` de
  `Scenario`). `test` et `test --slow` gardent leur sens ; une option
  combinée à autre chose est refusée.
- `cargo xtask check --changed [<git-ref>]` (par défaut `HEAD`) : boucle
  rapide qui ne lance que ce que les fichiers modifiés (`git diff
  --name-only --no-renames <ref>` et fichiers non suivis) peuvent toucher.
  Le plan est une fonction pure (`xtask/src/changed.rs`) des chemins et des
  manifestes : crates `lib/*` modifiées et leurs dépendantes, de proche en
  proche, testées sur l'hôte et sous Miri (`xtask` sur l'hôte s'il en
  dépend) ; clippy du noyau, du chargeur, de `silex-testos` et scénarios
  QEMU non lents s'ils sont touchés ; `docs` si le manuel change ; tout si
  `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/` ou `xtask/`
  change ; `fmt` toujours. Le plan est affiché avant d'être exécuté et la
  commande se termine par un rappel : `cargo xtask check` complet reste
  exigé avant chaque commit. `check` refuse désormais tout autre argument.
- Étapes de `check` construites par des fonctions communes aux deux modes.
- Usage, README et manuel (référence des commandes et des messages,
  guide de l'administrateur, stratégie de test et modules de `xtask` du
  guide du développeur) à jour.

## 0.0.67 — 2026-12-07 · « le plan liste la vraie sortie du noyau »

- Plan du jalon 1.1, tâche 7 : « Sortie série exacte du noyau, dans
  l'ordre » ne listait que trois lignes ; amendée avec toutes les lignes
  qu'écrit le noyau, dans l'ordre, les lignes conditionnelles et les
  variantes du contrôle de `0xA0000` signalées, ainsi que la panique
  `invalid boot info: unmapped`. L'ancienne liste est déclarée caduque.
- Rappel : le diagramme de séquence et sa description du guide du
  développeur (toutes les lignes du noyau, dans l'ordre, dont `paging:
  physmap excludes non-RAM …`) et l'historique de `BOOT_INFO_VERSION`
  (aujourd'hui 4, au lieu de « passée à 2 ») ont été corrigés en 0.0.62,
  avec le changement de contrat qui les touchait.

## 0.0.66 — 2026-12-07 · « drapeaux du noyau : l'ordre exact de cargo »

- `xtask` (`build::kernel_rustflags`) : les drapeaux hérités pour le
  noyau sont pris exactement comme cargo les prend. `CARGO_ENCODED_RUSTFLAGS`
  définie, même vide, l'emporte : `RUSTFLAGS` est alors ignorée (elle
  était reprise à tort quand la première était vide) ; `RUSTFLAGS` est
  coupée sur l'espace, chaque morceau débarrassé des blancs à ses
  extrémités (une tabulation au milieu d'un morceau y reste, comme pour
  cargo). Tests hôte de chaque cas.
- Limite documentée (commentaire de la fonction, guide de
  l'administrateur, référence, guide du développeur) : `xtask` définissant
  toujours `CARGO_ENCODED_RUSTFLAGS` pour le noyau, cargo ignore pour lui
  les drapeaux des fichiers de configuration (`[target.x86_64-unknown-none]
  rustflags`, `[build] rustflags`…), du dépôt comme de l'utilisateur ; on
  passe des drapeaux au noyau par les variables d'environnement.

## 0.0.65 — 2026-12-07 · « BootInfo lu seulement s'il est projeté »

- Noyau : la projection physique a des trous ; un `BootInfo` ou un
  tableau de régions dont l'adresse est dans la bonne moitié mais dans un
  trou aurait fait une triple faute muette. Avant toute lecture, le noyau
  parcourt ses tables actives (racine tirée de `CR3`) et exige que chaque
  page de la structure, puis du tableau des régions, soit projetée :
  panique `invalid boot info: unmapped` sinon.
- `silex-paging` : fonction pure `range_is_mapped`, qui parcourt les
  tables par `translate` sans lire la plage contrôlée ; testée sur l'hôte
  (pages de 4 Kio et de 2 Mio, trou au milieu, octet à cheval, débordement,
  adresse non canonique, plage vide).
- Manuel (contrat `BootInfo`, pas à pas du noyau, messages) et conception
  (§ 6.3) à jour.

## 0.0.64 — 2026-12-07 · « plages de mémoire vive : ordre, trames entières, bornes »

- `RamRanges::push` range chaque plage à sa place et la fusionne avec
  toutes les plages retenues qu'elle touche ou chevauche, des deux côtés :
  le résultat ne dépend plus de l'ordre d'ajout, et le nombre de plages
  est celui des morceaux de l'union. Le chargeur trie la carte avant de
  la parcourir (`MemoryMapMut::sort`) : `too many memory ranges` ne vient
  plus que d'une mémoire vraiment fragmentée (plus de 256 morceaux),
  refus testé sur l'hôte avec son message.
- Trames partielles : une trame qui n'est qu'en partie de la mémoire vive
  n'est jamais projetée. `RamRanges::push` arrondit le début à la trame
  supérieure et la fin à la trame inférieure ; `physmap_page` ne pose une
  page de 4 Kio que sur une trame entièrement couverte.
- Bornes : une plage qui finit pile à 2^64 fusionne (sa longueur est
  représentable) ; une union qui couvrirait les 2^64 octets est gardée en
  deux moitiés, le commentaire du test disant désormais ce que fait le
  code. Nouveaux tests de `map_range` acceptant une plage qui finit pile
  au trou canonique (dernière page `0x0000_7FFF_FFFF_F000`) et au sommet
  de l'espace d'adressage (4 Kio et 2 Mio).
- Manuel (projection physique, message `too many memory ranges`) et
  conception (§ 6.3) à jour.

## 0.0.63 — 2026-12-07 · « pas de conclusion sur une carte tronquée »

- Noyau : le contrôle « l'alias de `0xA0000` n'est pas projeté » se
  fiait à une carte qui pouvait être tronquée ; une région de mémoire vive
  perdue l'aurait fait paniquer à tort. Décision dans la fonction pure
  `silex_boot_info::non_ram_check` (énumération `NonRamCheck` : `Check`,
  `ListedAsRam`, `MapTruncated`), testée sur l'hôte : carte tronquée,
  contrôle sauté avant même de la consulter, ligne `paging: physmap
  non-RAM check skipped (map truncated)`.
- Scénario `truncate` : attend cette ligne et refuse désormais `paging:
  physmap excludes non-RAM (0xa0000 unmapped)`.
- Manuel (pas à pas du noyau, scénarios, messages, sortie attendue) et
  conception (§ 6.1, § 6.3) à jour.

## 0.0.62 — 2026-12-07 · « aucune mémoire utilisable hors de la projection »

- Chargeur : la projection physique est décidée sur une carte antérieure
  à la carte finale. Après la sortie des services de démarrage, sans
  allocation ni service UEFI, `HandoffArea::reserve_unmapped` compare la
  carte finale aux plages projetées (fonction pure
  `silex_boot_info::reserve_unmapped`, `RamRanges::covers`) : toute région
  de mémoire vive qu'elles ne couvrent pas entièrement (mémoire « non
  acceptée » acceptée à la sortie, par exemple) est transmise `Reserved`,
  en place, la carte est normalisée de nouveau, et le nouveau bit 1 de
  `BootInfo::flags` (`BOOT_INFO_UNMAPPED_RESERVED`) est posé.
- Contrat de démarrage : `BOOT_INFO_VERSION` passe à 4 (disposition
  inchangée, sens nouveau : une région `Usable` reçue est toujours
  projetée) ; `boot_flags(truncated, unmapped_reserved)`,
  `BootInfo::unmapped_regions_reserved`.
- Noyau : `memory: unmapped regions reserved` après les lignes de la
  mémoire si le bit est posé ; nouveau contrôle `physmap::check_usable_mapped`
  (fonction pure `silex_boot_info::first_unmapped_usable`) : la première et
  la dernière page de chaque région `Usable` doivent être projetées sur
  leur trame, tables parcourues par `translate` sans lire ces pages ;
  `paging: usable regions mapped`, panique `usable region <début> (<n>
  pages) not mapped` sinon.
- Chargeur : fonctionnalité `selftest-unmapped`, qui donne la plus grande
  région `Usable` pour non projetée à la seule décision du déclassement ;
  nouveau scénario `unmapped` (mémoire utilisable réduite à moins de la
  moitié, ligne du déclassement, démarrage complet). Les scénarios `boot`
  et `truncate` exigent `paging: usable regions mapped` et refusent la
  ligne du déclassement.
- Manuel (séquence du chargeur et du noyau, `BootInfo`, scénarios,
  messages, sécurité, sortie attendue) et conception (§ 6.1, § 6.3) à jour.

## 0.0.61 — 2026-12-07 · « silex-arch : les constantes de la machine à part »

- Nouvelle bibliothèque `silex-arch` (`lib/arch`, `no_std`, sans `unsafe`
  ni dépendance) : seule définition des constantes de la machine
  (`PAGE_SIZE`, `LARGE_PAGE_SIZE`, `TABLE_ENTRIES`, `ADDR_MASK`) et, dans
  son module `qemu`, du port et des valeurs d'`isa-debug-exit`
  (`EXIT_PORT`, `EXIT_SUCCESS`, `EXIT_FAILURE`, `exit_status`).
- `silex-boot-info` ne garde que le contrat de démarrage : `PAGE_SIZE` et
  les constantes QEMU en sont retirées. `silex-elf` et `silex-paging` ne
  dépendent plus de lui (seulement de `silex-arch` ; `silex-paging` pour
  ses tests, pour `KERNEL_BASE`) ; `silex-testos` ne dépend plus que de
  `silex-arch` et `silex-bootmenu`. `silex-paging` n'exporte plus
  `ADDR_MASK` ni `TABLE_ENTRIES`, pris dans `silex-arch` par le chargeur.
- Remaniement sans changement de comportement ; `silex-arch` est dans
  `default-members`, donc dans les tests hôte et Miri de `cargo xtask
  check`.
- `docs/dependencies.md` : bibliothèques de l'espace de travail et leurs
  dépendances. Manuel : carte du dépôt, graphe des dépendances et table
  des constantes de `silex-arch`.

## 0.0.60 — 2026-12-07 · « README, conception et plan d'accord avec le code »

- README : feuille de route au niveau des jalons (étape 1 en cours, jalon
  1.1 en cours, jalons 1.2 à 1.8 à faire) ; ligne d'état : le noyau
  affiche aussi le résultat de ses contrôles de pagination.
- Conception § 6.1 : sortie série attendue avec les lignes que le noyau
  écrit aujourd'hui, dans l'ordre (dont les trois lignes `paging:`), les
  deux lignes conditionnelles, et les jalons auxquels appartiennent les
  lignes `init:`, `ping:` et `pong:` ; `boot: ok` termine le jalon 1.1.
- Conception § 6.3 : l'image des binaires utilisateur arrive avec le
  jalon 1.5 (le chargeur de 0.1.0 ne charge que le noyau) ; taille réelle
  du chargeur. Adresse du tampon d'affichage du GOP mesurée sous QEMU
  11.1.3 et OVMF 202608, avec KVM comme avec TCG : `0x80000000`
  (1280 × 800), et la mesure est datée ; même précision dans le manuel.
- Conception § 4.6 : ce que 0.1.0 applique réellement, et le jalon qui
  apporte chaque autre protection (capacités : 1.4 ; SMEP, SMAP, placement
  aléatoire des espaces d'adressage, validation des pointeurs : 1.5).
- Plan : liste « Review Focus » renumérotée (1 à 6) ; amendements datés
  pour les identifiants disparus (`highest_address`, `BootInfo::is_valid`,
  `BOOT_INFO_VERSION` 1, `own_file_path`, `register_testos`, test
  `run_with_timeout_stops_when_done_returns_true`).

## 0.0.59 — 2026-12-07 · « le manuel relu contre le code »

- Manuel relu page par page contre le code : chaque commande, option,
  variable, message, code de sortie, scénario, constante et identifiant
  cité existe tel qu'écrit. Plus aucun encadré « Prévu pour 0.1.0 » ne
  décrit ce qui existe déjà : comparaison UEFI des nœuds « Hard Drive »,
  scénario lent `watchdog`, liaison stricte du noyau
  (`--orphan-handling=error`), scénario `truncate`, panique sur
  `Uart::attach`, `publish = false` partout, redessin du compte à rebours
  seul ; restent des « Prévu » sans échéance pour l'intégration continue,
  absente.
- Référence : constantes renommées corrigées (`BOOT_ORDER_MAX_BYTES` et
  `FIRMWARE_WATCHDOG_SECS` de `silex-bootmenu`, au lieu de
  `BOOT_ORDER_CAP` et `WATCHDOG_SECS`), constantes ajoutées
  (`BOOT_ORDER_INLINE`, `VARIABLE_READ_ATTEMPTS`, `MAX_RAM_RANGES`,
  `MEMORY_MIB`, `GRACE`) ; messages manquants de `xtask` (raisons
  d'échec, `docs`, `bump`, `chargeur indisponible`) et de `silex-testos`
  ajoutés ; `obtenu Matched`, impossible avec un code attendu, retiré.
- Guide de l'administrateur : `large-bootorder` éprouve la relecture à la
  taille annoncée dans un tampon alloué ; la croissance de `BootOrder`
  entre deux lectures n'est éprouvée que sur l'hôte (`read_growing`,
  `VARIABLE_READ_ATTEMPTS`). Liste des scénarios complétée (`truncate`),
  raisons d'échec complétées.
- Guide du développeur : tableau des scénarios dans l'ordre du code, avec
  `large-bootorder` et `watchdog` ; champs de `Scenario` à jour
  (`testos`, `max_count`, `slow`, `timeout`, `Expect::AtLeast`) ; figure de
  la séquence de démarrage avec la ligne du contrôle de `0xa0000` ; noms
  des types de mémoire UEFI tels que le code les écrit ; historique de
  `BOOT_INFO_VERSION` (2 puis 3).
- Guide de l'utilisateur et accueil : six lignes du noyau (et les deux
  lignes conditionnelles), redessin du menu tel qu'il est.

## 0.0.58 — 2026-12-07 · « depuis n'importe quel dossier »

- `xtask` : toute commande qu'il lance (étapes de `check`, compilations,
  QEMU, `tar`) part de la racine de l'espace de travail (`root_command`) ;
  tests du dossier courant de chaque commande (`step_command`,
  `cargo_build_command`, `tar_command`, `qemu_command`). Auparavant,
  `cargo xtask check` lancé dans `lib/elf` ne testait que `silex-elf` ;
  il teste désormais les six crates et passe Miri sur les cinq
  bibliothèques, comme depuis la racine.
- Manuel : `cargo xtask` utilisable depuis tout dossier du dépôt.

## 0.0.57 — 2026-12-07 · « le manuel vérifié, la version en une commande »

- `cargo xtask docs` et nouvelle étape `docs` de `check`, après
  `test-host` (sautée sans `docs/manual/`) : chaque page du manuel affiche
  `<span class="version">` avec la version de l'espace de travail ; chaque
  lien `<a href>` vise une page `.html` relative existante — et, avec
  `#ancre`, un `id` de cette page — ou une adresse `http(s)://` ; aucune
  balise ne charge de ressource externe (`src`, `<link href>`, `url(…)`
  d'un attribut `style`) et la feuille de style non plus (`url(…)`,
  `@import`). Lecteur de balises et vérification en fonctions pures
  (`tags`, `check_manual`), testées, plus un test sur le manuel du dépôt.
- `cargo xtask bump <X.Y.Z>` : écrit la version dans le `Cargo.toml`
  racine, le `<span class="version">` de chaque page du manuel et la ligne
  d'état du README ; refuse une version mal formée ou non supérieure à
  l'actuelle sans rien écrire ; ne touche ni `CHANGELOG.md` ni
  `Cargo.lock` (fonctions pures `Version`, `set_workspace_version`,
  `set_manual_version`, `set_readme_version`, `check_bump`, testées). Cette
  version est la première écrite par `bump`.
- `check` : une étape est sautée selon ce qui existe (`skip_reason`).
- Manuel : étapes de `check` avec leurs options réelles, commandes `docs`,
  `bump` et `test --slow`, arguments acceptés, modules de `xtask` ;
  encadrés « prévu » correspondants retirés. README et plan à jour.

## 0.0.56 — 2026-12-07 · « l'archive complète »

- `dist` : l'archive contient, à côté de l'arborescence de l'ESP, les
  licences (`LICENSE-MIT`, `LICENSE-APACHE`), `README.md`, `CHANGELOG.md`
  et le manuel (`docs/manual/`) (`create_archive`, testée sur la liste des
  fichiers archivés) ; un de ces fichiers manquant arrête `dist` avant
  l'archivage. Extraite telle quelle, l'archive se démarre toujours
  (vérifié sous QEMU : `boot: ok`, code 33).
- Manuel et plan : contenu de l'archive.

## 0.0.55 — 2026-12-07 · « refusé, puis démarré quand même : vu »

- Banc de test : `run_with_timeout` remet chaque ligne une seule fois à un
  observateur (`Watch::Continue`, `Stop`, `StopAfter(délai)`) au lieu de
  relire toute la sortie à chaque ligne ; `RunEnd::Stopped` pour un arrêt
  immédiat. Le moniteur d'un scénario (`Monitor`, testé) suit ses attentes
  ligne par ligne.
- Un texte interdit arrête QEMU aussitôt (tué et attendu), dans tout
  scénario, et le verdict le nomme — même quand les attentes ne sont pas
  satisfaites ; auparavant il n'était vu qu'au délai, rapporté comme
  « délai dépassé » (constaté : 15 s puis « délai dépassé » pour un
  `corrupt-kernel` modifié, arrêt immédiat désormais).
- Un scénario sans code de sortie attendu reste lu 2 s (`GRACE`) après ses
  attentes : un `boot: ok` qui suivrait un refus le fait échouer
  (auparavant QEMU était tué à la ligne du refus et le verdict acceptait).
  Les quatre scénarios de refus (`corrupt-kernel`, `lowhalf-segment`,
  `wx-segment`, `la57`) attendent en dernier la vraie fin du chargeur : la
  ligne d'OVMF `BdsDxe: failed to start …` (`FIRMWARE_LOAD_FAILED`), écrite
  quand il lui rend la main en erreur, et interdisent tous `boot: ok`.
- La vidange de la sortie après l'arrêt de QEMU a un délai total (500 ms) :
  un descendant qui garderait le tube ouvert en écrivant ne la prolonge
  plus sans fin (test).
- Manuel et plan : arrêt sur texte interdit, délai de grâce, ligne du
  micrologiciel attendue, raisons d'échec dans leur ordre.

## 0.0.54 — 2026-12-07 · « une variante, un dossier »

- `xtask` : chaque construction avec fonctionnalités (auto-tests du noyau
  et du chargeur, modes d'inscription de `silex-testos`) a son propre
  dossier cible, `target/variants/<fonctionnalités>` (noms triés, joints
  par `+` ; `variant_target_dir`, testée) ; les artefacts de
  `target/<cible>/release/`, que lisent `build`, `run` et `dist`, ne sont
  plus écrits que par des constructions simples. Avant, un `dist` ou un
  `run` lancé pendant un `test` pouvait reprendre un chargeur
  `selftest-truncate` laissé au même chemin (constaté : empreinte du
  chargeur changée par `cargo xtask test`, inchangée désormais).
- `xtask` : chaque appel de cargo qui compile passe `--locked` et un
  `--target-dir` explicite, celui d'où `xtask` lit les artefacts
  (`target_dir`, seule définition de `<racine>/target`) — constructions et
  étapes de `check` hormis `fmt` ; tests de la ligne de commande.
- `dist` compile lui-même le chargeur et le noyau sans fonctionnalité juste
  avant d'archiver, assemble sa propre partition `target/dist/esp/`, la
  relit et refuse d'archiver (`archive refusée : …`) si elle n'est pas
  exactement ces deux binaires (`verify_plain_esp`, testée).
- Manuel et plan : dossiers `target/variants/` et `target/dist/esp/`,
  sortie de `dist`, options passées à cargo.

## 0.0.53 — 2026-12-07 · « un délai invalide est une erreur »

- `xtask` : `SILEX_TEST_TIMEOUT` est lu strictement (`parse_timeout`,
  testée) : absente ou vide, 60 s ; sinon un entier de secondes supérieur
  à zéro écrit en chiffres seuls. `0`, `abc`, `-5`, `1.5`, `60s`, une valeur
  entourée de blancs ou trop grande arrêtent `cargo xtask test` avant toute
  compilation avec `SILEX_TEST_TIMEOUT vaut « <valeur> » : un nombre entier
  de secondes supérieur à zéro est attendu (défaut : 60)` ; auparavant elles
  donnaient en silence 60 s, ou un délai nul qui faisait échouer chaque
  scénario.
- `xtask` : l'effacement de l'ancienne ESP signale toute erreur autre que
  « introuvable » (chemin compris) au lieu de l'ignorer
  (`remove_dir_if_present`, testée).
- `xtask` : `QemuCommand::memory_mib` et son `#[allow(dead_code)]`
  retirés, faute d'appelant ; la mémoire de la machine virtuelle est la
  constante `MEMORY_MIB` (256), qui borne aussi la mémoire utilisable
  attendue par le scénario `boot`. Plan amendé.
- Manuel : variable `SILEX_TEST_TIMEOUT` décrite telle qu'elle est lue,
  encadrés « valeur invalide » et « prévu » retirés.

## 0.0.52 — 2026-12-07 · « le compte à rebours attendu vient du chargeur »

- `xtask` : les lignes `Booting 1 in N s` qu'attend le scénario
  `menu-default` sont rendues par `silex_bootmenu::render_countdown`
  (fonction `countdown_line`), plus recopiées à la main ; un test vérifie
  qu'elles sont celles d'un menu neuf, seconde par seconde, et qu'elles
  commencent par le préfixe que comptent les scénarios de retour au menu.
- `silex-bootmenu` : `other_partition`, qui ne sert qu'à forger des
  données de test, quitte la racine de la crate pour le module `testos`
  (documentée comme aide aux tests) ; `silex-testos` l'y prend.
- `silex-bootmenu` : test du lancement refusé par la politique de sécurité
  sans poignée rendue (`SECURITY_VIOLATION`, aucune image) : un seul appel,
  `LoadImage`.

## 0.0.51 — 2026-12-07 · « la carte tronquée, prouvée sous QEMU »

- Chargeur : fonctionnalité `selftest-truncate`, qui réduit le tableau des
  régions transmis au noyau à 4 entrées (`SELFTEST_REGION_CAPACITY`), bien
  moins que la carte d'OVMF ; jamais présente dans une construction normale
  (seul le scénario qui la demande la compile).
- Nouveau scénario `truncate` : `memory: map truncated` puis `boot: ok`
  (code 33), avec ses propres bornes de mémoire utilisable (1 à 32 Mio :
  seules les premières régions sont décrites). La ligne du noyau, qu'aucune
  exécution normale ne déclenche, est désormais prouvée.
- Manuel : scénario ajouté au tableau, ligne `memory: map truncated` de la
  référence complétée, encadrés « prévu » retirés.

## 0.0.50 — 2026-12-07 · « une seule définition par constante partagée »

- Constantes partagées entre crates unifiées (refactorisation sans
  changement de comportement) : `PAGE_SIZE` (`silex-boot-info`) sert à
  `silex-paging` et `silex-elf`, qui en dépendent désormais ; le masque
  d'adresse des entrées et de `CR3` (`silex_paging::ADDR_MASK`) remplace la
  copie du chargeur, qui lit `CR3` par `root_from_cr3` ; `TABLE_ENTRIES` et
  `LOWER_HALF_ENTRIES` remplacent les littéraux 512 et 256 du chargeur ;
  port et valeurs d'`isa-debug-exit` (`QEMU_EXIT_PORT`, `QEMU_EXIT_SUCCESS`,
  `QEMU_EXIT_FAILURE`, `qemu_exit_status`) définis une fois dans
  `silex-boot-info` pour le noyau, `silex-testos` et `xtask` ; chemin du
  noyau sur l'ESP (`KERNEL_PATH`) lu par le chargeur et écrit par `xtask`,
  qui dérive aussi les chemins du chargeur (`FALLBACK_LOADER_PATH`) et de
  `silex-testos` (`testos::FILE_PATH`) ; `END_NODE`, `TYPE_MEDIA`,
  `SUBTYPE_FILE_PATH` exportés par `silex-bootmenu` et réutilisés par
  `silex-testos`, qui nomme aussi ses variables `Boot####` par
  `boot_variable_name` ; `MENU_TITLE` et `COUNTDOWN_PREFIX` de
  `silex-bootmenu` attendus tels quels par `xtask`.
- `silex-bootmenu` : `LaunchOutcome` (`Display`) remplace
  `write_launch_outcome` ; la ligne qui suit un lancement n'a plus qu'une
  définition, écrite par le chargeur et attendue par `xtask`.
- `silex-boot-info` : `highest_address`, sans appelant, est retirée avec
  ses tests.
- Bibliothèques `lib/*` marquées `publish = false`.
- Manuel : rôles des crates, graphe des dépendances et constantes de
  `silex-boot-info` mis à jour.

## 0.0.49 — 2026-12-07 · « silex-elf et silex-paging : bornes vérifiées d'avance »

- `silex-elf` : les décalages des champs d'un en-tête de segment sont
  calculés par `checked_add`, et l'invariant de `parse` qui les rend sûrs
  (`e_phentsize >= 56`, table entière dans le fichier) est commenté. Tests
  sur l'hôte : `e_phentsize` de 0, 1 et 55 avec un segment (`TooShort`),
  `e_phentsize * e_phnum` au maximum et `e_phoff` qui fait déborder la fin
  de table (`TooShort`, sans panique). Les tests réutilisent les constantes
  de la crate au lieu de les redéfinir.
- `silex-paging` : `MapError::PhysAddrTooHigh` (`physical address beyond
  52 bits`) pour une page ou une plage physique qui finirait au-delà de
  2^52 (avant : adresse tronquée en silence par le masque des entrées) ;
  `map_range` refuse d'avance une plage qui franchit le trou canonique
  (avant : première page projetée, refus à la suivante) et documente
  qu'une erreur en cours de route laisse les pages déjà posées. Tests :
  limite de 2^52 (page et plage), franchissement du trou, plage virtuelle
  qui déborde après 2^64 (rien n'est alloué). L'aide de test `with_mapper`
  rend `(Arena, tables allouées)` au lieu d'un champ rempli après coup.
- Référence : messages `physical address beyond 52 bits` et
  `misaligned or out-of-range address` précisés.

## 0.0.48 — 2026-12-07 · « Sections orphelines refusées, modèle de relocalisation du noyau imposé par xtask »

- Noyau : `build.rs` passe `--orphan-handling=error` à l'éditeur de liens ;
  `linker.ld` nomme toute section (`.symtab`, `.strtab`, `.shstrtab` et les
  sections DWARF `.debug_*` d'une compilation de débogage hors de tout
  segment) et range `.data.rel.ro` dans le segment en lecture seule (lien à
  adresse fixe, rien n'y est relogé à l'exécution). Avant, une section
  inconnue (essai : une statique en `.silex_orphan`) rejoignait en silence
  le segment des données constantes ; elle fait maintenant échouer la
  liaison. Compilation de débogage du noyau vérifiée.
- `xtask` : `build_kernel` passe `-C relocation-model=static` par
  `CARGO_ENCODED_RUSTFLAGS`, après les drapeaux hérités de
  `CARGO_ENCODED_RUSTFLAGS` ou `RUSTFLAGS` (fonction pure
  `kernel_rustflags`, testée sur l'hôte) : un `RUSTFLAGS` défini ne fait
  plus ignorer le réglage de `.cargo/config.toml`. Avant, avec
  `RUSTFLAGS="-C opt-level=3"`, la compilation du noyau échouait (sections
  dynamiques d'un exécutable relogeable).
- `kernel_elf_is_well_formed` exige exactement trois segments, RX, R et RW,
  dans cet ordre.
- Guides de l'administrateur et du développeur, référence : `RUSTFLAGS`
  n'est plus à éviter ; disposition du noyau décrite telle qu'elle est.

## 0.0.47 — 2026-12-07 · « UART reprise sans reprogrammation, attente bornée »

- `silex-uart16550` : `Uart::attach(io, base)` reprend une UART déjà
  programmée sans rien y écrire (test : aucune écriture, aucune lecture) ;
  `Uart::new` s'appuie dessus. L'attente de l'émetteur vide est bornée à
  `TX_EMPTY_POLLS` (100 000) lectures du LSR, puis l'octet part quand même
  (test avec un double dont l'émetteur ne se dit jamais vide : avant, la
  boucle ne finissait pas). Les ports `base + décalage` sont calculés par
  `wrapping_add`, documenté : aucune base ne fait paniquer (test avec la
  base `0xFFFE` : avant, débordement et panique en mode test).
- Noyau : le gestionnaire de panique utilise `Uart::attach` et ne vide
  plus les FIFO de l'UART (les derniers octets de la console ne sont plus
  perdus).
- Guide du développeur : rôle de `silex-uart16550` et gestionnaire de
  panique à jour.

## 0.0.46 — 2026-12-07 · « BootInfo et régions vérifiés par le noyau, rendu en trop signalé »

- Noyau : l'adresse du `BootInfo` doit être alignée et la structure entière
  dans `[PHYS_OFFSET, KERNEL_BASE)` avant toute lecture
  (`invalid boot info: bad address` au lieu d'une faute muette) ; le
  tableau des régions doit être aligné, d'au plus `isize::MAX` octets et
  dans la même moitié avant de former la tranche
  (`invalid boot info: bad regions`, qui remplace `null regions`).
  Prédicats purs `is_boot_info_address` et `are_valid_regions` dans
  `silex-boot-info`, testés sur l'hôte (bornes, débordements, alignement).
- Chargeur (`selftest`) : plus de pages tenues après l'échec qu'avant donne
  `boot: LEAKED <n> pages`, moins donne désormais `boot: OVERFREED <n> pages`
  (au lieu de `LEAKED -<n>`) ; verdict pur `freed_verdict` / `FreedVerdict`
  dans `silex-boot-info`, testé sur l'hôte. Le scénario `lowhalf-segment`
  interdit aussi `boot: OVERFREED`.
- Noyau : commentaire de `_start` qui renvoyait à `boot_info` au lieu de
  `validated_boot_info`.
- `silex-boot-info` : test renommé `physmap_end_of_an_aligned_region_is_unchanged`
  (il ne testait plus le cas vide).
- Plan (tâche du noyau) : signature `_start(boot_info: *const BootInfo)`,
  `rsp = KERNEL_STACK_TOP − 8` et validation du `BootInfo` amendées ;
  conception (§ 6.3), guide du développeur et référence à jour.

## 0.0.45 — 2026-12-07 · « Projection physique limitée à la mémoire vive »

- Chargeur : la projection physique à `PHYS_OFFSET` ne couvre plus que la
  mémoire vive (`Usable`, `Loader`, `Kernel`, `AcpiReclaimable`,
  `AcpiNvs`). Jusqu'ici, tout bloc de 2 Mio de 0 à la fin de la plus haute
  région de mémoire vive était projeté en lecture et écriture, trous
  compris : zone VGA et ROM historiques, régions réservées, et, avec de la
  mémoire au-delà de 4 Gio, tout le trou PCI (tampon d'affichage, IOAPIC,
  APIC local). Désormais un bloc sans mémoire vive n'est pas projeté, un
  bloc entièrement vif et sans trame du noyau reste une page de 2 Mio, tout
  autre bloc est découpé en pages de 4 Kio posées pour ses seules trames
  vives.
- `silex-paging` : `physmap_page` prend aussi les plages de mémoire vive
  (`RamRange`) et rend `PhysmapPage::Unmapped(taille)` ou
  `PhysmapPage::Mapped { size, writable }` ; `RamRanges` retient au plus
  256 plages en fusionnant les plages contiguës (`MapFailure::TooManyRamRanges`,
  `too many memory ranges`). Tests sur l'hôte : bloc entièrement vif (une
  plage, plages contiguës dans le désordre, plages qui se chevauchent),
  bloc à cheval sur un trou, bloc sans mémoire vive, bloc vif avec du texte
  du noyau, trames à chaque frontière, sommet de la mémoire.
- `silex-boot-info` : `MemoryKind::is_ram_like` (public) et
  `is_ram_like_at(régions, adresse)`, testés sur l'hôte ; doc de
  `PHYS_OFFSET` et de `physmap_end` à jour.
- Chargeur : la carte est relevée une fois (`memory::physical_memory` : fin
  du parcours et plages vives) ; la zone du `BootInfo` et des régions est
  vérifiée projetée et inscriptible avant le passage de relais
  (`cannot map kernel: boot info outside the physical mapping` sinon).
- Noyau : nouveau contrôle après celui des alias, l'alias de `0xA0000`
  (zone VGA, jamais de la mémoire vive) ne doit pas être projeté —
  `paging: physmap excludes non-RAM (0xa0000 unmapped)`, panique
  `physmap maps 0xa0000, which is not RAM` sinon ; contrôle sauté (et dit)
  si la carte transmise range cette adresse dans la mémoire vive. Le
  scénario `boot` attend la nouvelle ligne (refuse la ligne « skipped »).
  Avec l'ancienne projection, le noyau paniquait sur ce contrôle.
- Conception (§ 6.3), plan, guides de l'utilisateur, de l'administrateur,
  du développeur et référence : projection décrite telle qu'elle est
  (mémoire vive seule, trous non projetés), nouvelles lignes et nouveaux
  messages.

## 0.0.44 — 2026-12-07 · « Limites connues complétées »

- README (« Limites connues »), guide de l'utilisateur, guide de
  l'administrateur et conception (§ 6.3) : refus de la pagination à
  5 niveaux (éprouvé par le scénario `la57`, sauf la lecture matérielle de
  `CR4`) ; deux cas imparfaits de la reconnaissance de Silex dans le menu
  — une entrée sans nœud « Hard Drive » qui désigne le fichier du chargeur
  (en général `\EFI\BOOT\BOOTX64.EFI`) est cachée comme si c'était Silex,
  et si le micrologiciel ne donne pas la partition du chargeur, Silex peut
  figurer dans son propre menu. Comportements couverts par les tests
  `an_entry_without_a_partition_is_compared_by_file_path_only` et
  `an_entry_on_a_partition_is_not_ours_when_our_partition_is_unknown`.
- Guide de l'administrateur : règle de reconnaissance de Silex (fichier et
  partition) et relecture d'un `BootOrder` qui grandit décrites telles
  qu'elles sont, à la place des encadrés « Prévu » correspondants ; cause
  « aucun menu » du dépannage à jour.

## 0.0.43 — 2026-12-07 · « Attente d'un tick décidée et testée dans silex-bootmenu »

- `silex-bootmenu::wait_key_or_tick` : la boucle d'attente d'un tick du
  menu, sur un trait `TickSource` (`wait` → `Wake::Keyboard` ou
  `Wake::Timer`, `read_key`, `timer_fired`). Un événement clavier sans
  touche à lire ne termine le tick que si la minuterie a sonné ; sinon
  l'attente reprend sur la même minuterie. Tests sur l'hôte : touche
  parasite avant l'échéance (l'attente continue jusqu'au tick), touche
  parasite après l'échéance (`Tick`), touche réelle après une parasite,
  minuterie avec ou sans touche en attente, échec de l'attente.
- Chargeur : `UefiTick` implémente `TickSource` avec `WaitForEvent`,
  `ReadKeyStroke` et `CheckEvent` ; il ne garde que les entrées-sorties.
- Manuel : rôle de `silex-bootmenu`.

## 0.0.42 — 2026-12-07 · « Reconnaissance de Silex prouvée de bout en bout »

- `silex-testos` : fonctionnalité `register-self-entries`, qui inscrit
  après `Boot0100` deux entrées désignant le fichier de Silex
  (`\EFI\BOOT\BOOTX64.EFI`) : `Boot0101` `Silex on this volume` sur sa
  propre partition, qui est celle de Silex, et `Boot0102`
  `Silex on another volume` sur une partition à la signature forgée.
  La construction d'une `EFI_LOAD_OPTION` est commune à toutes ses
  entrées (`build_load_option` paramétrée, `write_entry`).
- `silex-bootmenu` : `other_partition` (copie d'un nœud « Hard Drive »
  dont le premier octet de signature est inversé : une autre partition
  selon `same_partition`, MBR comme GPT ; tests sur l'hôte) et
  `FALLBACK_LOADER_PATH`, utilisé par le chargeur et par testos ;
  `testos::SELF_HERE` / `SELF_ELSEWHERE`.
- Nouveau scénario `self-entries` : `3. Silex on another volume` attendu,
  `Silex on this volume` interdit. Il échoue avec l'ancienne règle (fichier
  seul : `attente non satisfaite … « 3. Silex on another volume »`) comme
  sans reconnaissance (`texte interdit présent : « Silex on this volume »`).
- Manuel : tableau et liste des scénarios.

## 0.0.41 — 2026-12-07 · « Variables SILEX_* non Unicode refusées, définitions partagées par testos, chargeur et banc »

- `xtask` : les variables `SILEX_*` sont lues par `std::env::var_os`. Une
  valeur de `SILEX_NO_KVM` ou `SILEX_TEST_TIMEOUT` qui n'est pas de
  l'Unicode valide est une erreur qui nomme la variable (module `env`,
  tests sur l'hôte), au lieu d'être prise pour une variable absente ;
  `SILEX_OVMF_CODE` / `SILEX_OVMF_VARS` sont des chemins, acceptés même non
  Unicode (test sur l'hôte) au lieu d'être ignorés.
- Une seule définition, dans `silex-bootmenu`, de ce que testos, le
  chargeur et le banc de test partagent :
  - `FIRMWARE_WATCHDOG_SECS` (300 s), réarmé par le chargeur et attendu par
    le scénario `watchdog` ;
  - module `testos` : description `Silex test OS`, identifiants de
    rembourrage `PADDING_IDS` (300), lignes `testos: …` écrites par testos
    et attendues par le banc ;
  - les lignes `boot: error: cannot start Silex test OS` et
    `boot: Silex test OS returned` du banc sont produites par
    `write_launch_outcome`, la fonction même du chargeur ;
  - testos encode en UTF-16LE par `ascii_to_utf16le` au lieu de sa propre
    boucle.
- `Scenario.forbids` et `Scenario.input` deviennent des `Vec` (valeurs
  construites à partir de ces définitions).
- README et manuel (variables d'environnement, rôle de `silex-bootmenu`) à
  jour.

## 0.0.40 — 2026-12-07 · « Retour au menu prouvé : compte à rebours arrêté, sélection gardée »

- Menu : après un lancement manqué ou une image revenue, la sélection reste
  sur l'entrée essayée (`Menu::after_launch(entries, tried)`, qui remplace
  `without_countdown`, lequel la remettait sur Silex sans le dire) ;
  `Entrée` la relance, `1` démarre Silex ; tests sur l'hôte.
- Banc de test : `run_with_timeout` rend un `Run` qui note, pour chaque
  envoi, la longueur de la sortie déjà reçue ; nouveau champ
  `forbids_before_input` d'un `Scenario` : un texte interdit avant l'envoi
  de rang n (partout s'il n'a jamais été envoyé) ; tests sur l'hôte.
- Scénarios `chainload-fail` et `returns` : `1` envoyé 4 s après la ligne
  d'échec ou de retour (au-delà des 3 s du compte à rebours), `boot: ok`
  interdit avant cet envoi, une seule ligne `Booting ` (quelle que soit
  l'entrée sélectionnée), et `> 2. Silex test OS` attendu au retour au
  menu. Un chargeur qui relançait le compte à rebours (sabotage
  temporaire) les fait échouer : `texte interdit avant l'envoi n° 1
  présent : « boot: ok »`.
- Scénario `menu-default` : `Booting 1 in 3 s`, `2 s` puis `1 s` attendus
  dans l'ordre.
- `xtask` dépend de `silex-bootmenu` (bibliothèque de l'espace de travail)
  pour la durée du compte à rebours.
- Conception (§ 6.3, menu) et manuel (guide de l'utilisateur, référence
  des messages, tableau des scénarios, champs d'un scénario, graphe des
  dépendances) à jour.

## 0.0.39 — 2026-12-07 · « Refus de la pagination à 5 niveaux éprouvé »

- Chargeur : fonctionnalité `selftest-la57`, qui ajoute le bit `LA57` au
  `CR4` lu avant la décision du mode de pagination
  (`memory::paging_mode_cr4`) ; le prédicat, le refus et le message sont
  ceux de toute exécution.
- Nouveau scénario `la57` (chargeur compilé avec `selftest-la57` par le
  mécanisme `boot_features` déjà utilisé par `lowhalf-segment`) : attendu
  `boot: error: unsupported paging mode`, `boot: ok` interdit ; vert sous
  KVM et sous TCG (`SILEX_NO_KVM=1`). Avant la fonctionnalité, il échouait
  sur `texte interdit présent : « boot: ok »`.
- Seule la lecture matérielle de `CR4` sur un micrologiciel réellement en
  5 niveaux reste non éprouvée ; conception (§ 6.3) et manuel (scénarios,
  messages, note sur la pagination à 5 niveaux) le disent désormais.

## 0.0.38 — 2026-12-07 · « Lancement : rien de déchargé après StartImage, avertissements de LoadImage acceptés »

- `silex-bootmenu::launch` décide de l'enchaînement du lancement d'un autre
  système sur un trait `ImageServices` (`load`, `set_load_options`,
  `start`, `unload`) que le chargeur implémente avec les services UEFI ;
  tests sur l'hôte avec des services simulés qui enregistrent les appels.
- Une fois `StartImage` appelé, l'image n'est plus jamais déchargée et
  l'issue est toujours `Returned` (`boot: <entrée> returned`), même pour
  `SECURITY_VIOLATION` : EDK2 ne rend lui-même ce code que pour une image
  dont le `LoadImage` l'avait rendu, jamais démarrée ici ; c'est donc
  l'image qui l'a rendu en quittant, et le micrologiciel l'a déjà
  déchargée. Corrige un double `UnloadImage` et un faux
  `cannot start`. `start_image_outcome` disparaît.
- `load_image_outcome` : tout code sans bit d'erreur (avertissement) est
  `Loaded` ; l'image est démarrée au lieu de rester chargée sans poignée
  libérée.
- Conception (§ 6.3) et manuel (référence des messages, guide de
  l'utilisateur, Secure Boot, rôle de `silex-bootmenu`) à jour.

## 0.0.37 — 2026-12-07 · « Contrat de démarrage relu »

- Conception (§ 6.3) : la moitié haute ne projette plus « toute la mémoire
  physique d'un bloc » mais la mémoire vive seule, en pages de 4 Kio là où
  se trouve le noyau ; rien n'est projeté au-delà de la fin de la
  projection physique, en particulier pas le tampon d'affichage du GOP
  (sous QEMU à `0x8000_0000`) : `FramebufferInfo.addr` ne doit pas être lu
  à travers `PHYS_OFFSET` avant qu'un jalon ultérieur ne le projette ; une
  carte sans mémoire vive est refusée ; le noyau démarre avec
  `rsp = KERNEL_STACK_TOP − 8` (adresse de retour nulle empilée).
- Plan du jalon 1.1, tâche 8 : projection physique, marge du tableau des
  régions (+ 32) et pile d'arrivée mis en accord avec le code, avec la
  version de chaque amendement.
- Manuel : le champ `framebuffer` du `BootInfo` précise que le tampon
  n'est pas projeté.

## 0.0.36 — 2026-12-07 · « GDT du noyau sans valeurs répétées »

- Noyau, `takeover` : la limite passée à `lgdt` est tirée de la table
  elle-même (`size_of_val(&GDT)`) au lieu de répéter son type ; les
  sélecteurs `KERNEL_CODE` et `KERNEL_DATA` sont calculés à partir des
  indices des descripteurs dans `GDT` (`selector`, qui refuse à la
  compilation un indice hors de la table). Assertions à la compilation :
  sélecteurs `0x08` et `0x10`, limite sur 16 bits. Code machine inchangé.

## 0.0.35 — 2026-12-07 · « Refus du chargeur testés, carte sans mémoire refusée »

- `silex-paging` : `MapFailure` et son texte quittent le chargeur ;
  contrôles d'un segment avant allocation dans la fonction pure
  `plan_segment` (segment vide ignoré, sous la base du noyau,
  inscriptible et exécutable, fin qui déborde ou dernière page non
  canonique), liste bornée des plages du noyau `KernelRanges`
  (`too many kernel segments` au-delà de 16, vérifié avant l'allocation) ;
  tests hôte pour chaque refus et chaque texte.
- Nouvelle raison `no usable memory` : `physmap_end` rend une erreur
  (`PhysmapEndError::NoRam`) quand la carte n'a aucune région de mémoire
  vive non vide, au lieu d'une fin nulle qui faisait sauter dans le noyau
  sans projection physique ; un débordement donne
  `PhysmapEndError::Overflow` (raison `address overflow or non-canonical
  address`). Tests hôte.
- Harnais : image `KernelImage::WritableExecutableSegment` (dernier
  segment `PT_LOAD` rendu aussi exécutable) et scénario `wx-segment`, qui
  attend `boot: error: cannot map kernel: writable and executable
  segment`.
- Manuel : scénario, raisons de `cannot map kernel`, étapes du chargeur,
  liste des scénarios de `cargo xtask test`.

## 0.0.34 — 2026-12-07 · « Libération du chargeur prouvée »

- Chargeur : fonctionnalité `selftest` ; elle compte, avant `boot()` puis
  après son échec, les pages que la carte UEFI montre tenues (ni libres ni
  services de démarrage : fonction pure `silex_boot_info::held_pages`,
  testée) et affiche `boot: freed` si les deux comptes sont égaux,
  `boot: LEAKED <n> pages` sinon. La carte est lue dans un tampon
  `BOOT_SERVICES_DATA`, que le compte ignore.
- Harnais : champ `boot_features` des scénarios (chargeur compilé pour le
  seul scénario qui en a) ; `lowhalf-segment` utilise `selftest`, attend
  `boot: freed` après le refus et interdit `boot: LEAKED` : la libération
  par `LoadGuard` (segments déjà chargés, tables de pages) est désormais
  prouvée à chaque exécution.
- Manuel : scénario, messages et fonctionnalités du chargeur ; la
  référence ne prétend plus qu'un segment de la moitié basse est refusé
  « avant toute allocation » (les segments précédents sont déjà alloués,
  puis rendus).

## 0.0.33 — 2026-12-07 · « Alias de la projection physique vérifiés à chaque démarrage »

- Noyau : avant `boot: ok`, contrôle dans les tables de pages actives de
  l'alias, dans la projection physique, d'une adresse du texte (`_start`),
  des données constantes, des données et de la pile : la trame est trouvée
  en parcourant la racine active, puis `PHYS_OFFSET + trame` doit être une
  feuille de 4 Kio sur la même trame, NX, inscriptible seulement pour les
  données et la pile. Succès : `paging: physmap aliases checked` (attendu
  par le scénario `boot`) ; sinon panique nommant l'alias et ses bits.
  Nouveau module `physmap` (accès aux tables par la projection physique,
  construit par un `unsafe fn new` au contrat documenté), réutilisé par
  la reprise en main.
- `silex-paging` : `translate` devient une fonction libre sur une racine
  quelconque et rend la taille de la feuille (`Translation`) ; nouvelle
  fonction pure `check_physmap_alias` et son erreur `AliasError`, testées
  sur l'hôte (alias correct, inscriptible, exécutable, de 2 Mio, absent,
  vers une autre trame, hors de l'espace d'adressage).
- `physmap_page` : une trame couverte par plusieurs plages du noyau qui se
  chevauchent n'est inscriptible que si toutes le sont (auparavant, la
  première trouvée décidait) ; tests de plages qui se chevauchent et d'une
  plage qui finit pile sur une frontière de 2 Mio.
- Manuel (sortie attendue, messages, séquence du noyau) et conception
  (§ 6.3) mis à jour.

## 0.0.32 — 2026-12-07 · « BootInfo : drapeaux entiers, en-tête lu avant toute référence »

- `BootInfo` (version 3) : le champ `truncated: bool` devient `flags: u32`
  (bit 0 `BOOT_INFO_TRUNCATED`, accesseur `is_truncated`) ; un chargeur
  d'une autre version pouvait y laisser un octet autre que 0 ou 1, valeur
  invalide pour un `bool` : comportement indéfini précisément dans le cas
  que la vérification de version doit attraper. Disposition inchangée
  (72 octets, `flags` au décalage 12), figée par les tests hôte avec tous
  les décalages et l'alignement.
- Noyau : `_start` reçoit un pointeur brut ; signature et version sont lues
  par deux lectures brutes (`is_valid_header`, fonction pure testée) avant
  qu'une référence `&BootInfo` n'existe ; pointeur nul ou mal aligné →
  `panic: invalid boot info: bad address`. Le commentaire du point
  d'entrée donne la vraie pile d'arrivée (`KERNEL_STACK_TOP - 8`).
- Chargeur : `flags` rempli par `boot_flags`. Conception (§ 6.3) et manuel
  (contrat `BootInfo`, messages) mis à jour.

## 0.0.31 — 2026-12-07 · « Chargement de la GDT sûr par construction »

- Noyau, `takeover::load_kernel_gdt` : le registre temporaire du bloc
  assembleur était déclaré `lateout` alors qu'il était écrit (adresse de
  reprise du retour lointain) avant la dernière lecture de l'entrée qui
  portait le sélecteur de données ; un allocateur de registres qui les
  aurait confondus aurait chargé `DS`/`SS` avec les bits bas d'une adresse
  de code (#GP sans IDT : triple faute). Le sélecteur de données est
  maintenant une constante (`const`) copiée dans le temporaire, déclaré
  `out`, juste avant les `mov` vers les registres de segment ; la seule
  entrée en registre (`pointer`) n'est lue que par `lgdt`. Le commentaire
  `SAFETY` explique pourquoi le bloc est juste pour toute attribution.
- Revue de tous les blocs `asm!` du noyau et du chargeur (même classe de
  défaut, options `nomem`, `nostack`, `preserves_flags`, `noreturn`) :
  aucun autre défaut.

## 0.0.30 — 2026-12-07 · « Manuel HTML »

- Manuel HTML dans `docs/manual/` : accueil, guides de l'utilisateur, de
  l'administrateur et du développeur, référence (messages, commandes,
  variables) ; pages statiques et une feuille de style, sans ressource
  externe. Le README y renvoie.

## 0.0.29 — 2026-12-07 · « Image refusée déchargée »

- Lancement d'un autre système : `LoadImage` passe par l'appel brut des
  services de démarrage, car `boot::load_image` (crate `uefi`) jette la
  poignée quand le firmware répond par une erreur ; avec
  `EFI_SECURITY_VIOLATION`, l'image est pourtant chargée et sa poignée
  créée : elle est maintenant déchargée (`UnloadImage`). Décision pure
  `load_image_outcome` (`Loaded`, `Refused`, `Failed`) dans
  `silex-bootmenu`, testée. Les scénarios `chainload` (image chargée) et
  `chainload-fail` (fichier absent) passent par ce nouvel appel ; le cas
  `EFI_SECURITY_VIOLATION` lui-même n'est pas reproductible sous QEMU sans
  Secure Boot (hors périmètre).

## 0.0.28 — 2026-12-07 · « Menu redessiné sobrement »

- Menu : le texte n'est plus recopié en entier à chaque seconde. Règle pure
  `redraw` (`silex-bootmenu`, testée) : premier affichage, autre sélection
  ou compte à rebours arrêté → menu entier ; seule la seconde change →
  ligne du compte à rebours seule (`render_countdown`) ; sinon rien.
  Toujours des lignes simples, sans séquence d'échappement. Le scénario
  `menu-default` admet désormais un seul titre `Silex boot menu`.
- Un événement clavier parasite (rien à lire) ne compte plus pour un tick :
  l'attente reprend sur la même minuterie jusqu'à son échéance.
- Décisions déplacées du chargeur vers `silex-bootmenu`, avec tests hôte :
  plafond des autres entrées (`MAX_OTHER_ENTRIES = MAX_ENTRIES - 1`),
  vue du menu (`Menu::view`), règle de réaffichage, encodage ASCII →
  UTF-16LE du chemin de secours du chargeur (`ascii_to_utf16le`).

## 0.0.27 — 2026-12-07 · « Partitions comparées selon UEFI »

- `silex-bootmenu` : `same_partition` compare deux nœuds « Hard Drive »
  selon la règle UEFI (numéro, début, taille, format de partition, type de
  signature, et signature : 16 octets pour un GUID, 4 premiers seulement
  pour MBR) au lieu de leurs octets bruts ; `matches_partition` s'en sert.
  Tests : nœud MBR ne différant que par les 12 octets inutilisés (même
  partition), nœud GPT différant par n'importe quel octet du GUID (autre
  partition), chaque autre champ, nœud tronqué.
- Reconnaissance du chargeur dans le menu (`OwnImage` : nœud de sa
  partition et chemin de son fichier) : une entrée n'est la sienne que si
  le fichier correspond ET qu'elle n'a pas de nœud « Hard Drive » ou que
  ce nœud désigne la même partition. Le `\EFI\BOOT\BOOTX64.EFI` d'un autre
  volume (chargeur de secours d'un autre système) n'est plus masqué. Tests
  hôte des cas même partition, autre volume, chemin complet, entrée sans
  partition, partition du chargeur inconnue.
- Disques clonés : le comportement « première partition qui correspond »
  est documenté (`expand_with_partition`, limites du README et de la
  conception).

## 0.0.26 — 2026-12-07 · « Scénario lent du chien de garde »

- Harnais : chaque envoi (`Input`) peut attendre un délai après son
  déclencheur (`after_waiting`), même si QEMU n'écrit plus rien ; un
  déclencheur vide est atteint dès l'envoi précédent (tests hôte).
- Scénarios : délai propre (`timeout`, le plus long des deux avec
  `SILEX_TEST_TIMEOUT`), drapeau `slow`, et `max_count` (texte autorisé au
  plus n fois) ; `cargo xtask test --slow` ne lance que les scénarios
  lents, `test` (et donc `check`) les exclut ; tout autre argument est une
  erreur.
- Scénario lent `watchdog` : une touche ignorée arrête le compte à rebours,
  330 s d'attente (au-delà des 5 minutes du chien de garde du firmware),
  puis `1` et `boot: ok`, code 33. QEMU tournant avec `-no-reboot`, une
  réinitialisation l'arrêterait : `boot: ok` manquerait ; une seule
  bannière `BdsDxe: starting` et au plus deux menus sont admis. Sans le
  désarmement du chien de garde par le menu, le scénario échoue au bout
  de 300 s (vérifié, non conservé).

## 0.0.25 — 2026-12-07 · « BootOrder de toute taille »

- `silex-bootmenu` : `read_growing` relit une variable qui a grandi entre
  l'annonce de sa taille et sa lecture (au plus `VARIABLE_READ_ATTEMPTS`
  = 4 lectures, jamais au-delà de `BOOT_ORDER_MAX_BYTES`), testé ; le
  chargeur l'utilise pour `BootOrder` au-delà de 128 identifiants au lieu
  d'abandonner en silence à la seconde lecture.
- `silex-testos` lit `BootOrder` quelle que soit sa taille, comme le
  chargeur (tampon alloué, relecture bornée), au lieu de 512 octets.
- Nouveau mode d'inscription `register-large-bootorder` et scénario
  `large-bootorder` : 300 entrées inactives (`Boot2000`…) précèdent
  `Boot0100` dans `BootOrder` ; le menu montre `Silex test OS` (lecture par
  tampon alloué, prouvée : le scénario échoue si elle est neutralisée),
  le lance, et testos constate `BootOrder` à plus de 300 identifiants.
  Des identifiants sans variable `Boot####` ne conviennent pas : OVMF les
  retire de `BootOrder` au démarrage suivant (309 identifiants écrits,
  9 relus).

## 0.0.24 — 2026-12-07 · « Lancement manqué, image revenue »

- Harnais : l'entrée d'un scénario devient une liste ordonnée de paires
  (déclencheur, texte) ; chaque texte part une fois, dès que son
  déclencheur apparaît dans la sortie reçue après l'envoi du précédent
  (tests hôte de l'ordre et d'un déclencheur vu trop tôt).
- `silex-testos` se compile avec ses propres fonctionnalités par scénario,
  peut manquer sur l'ESP vérifiée (`Testos { features, on_esp }`), et, avec
  `register-return`, inscrit les options `silex-testos-return` : lancé avec
  elles, il écrit `testos: started (options ok), returning` et rend la main.
- Chargeur : une image qui a démarré puis rendu la main n'est plus une
  erreur ; `boot: <entrée> returned` la distingue de
  `boot: error: cannot start <entrée>` (chargement ou démarrage refusé).
  Décision et texte dans `silex-bootmenu` (`Launch`, `start_image_outcome`,
  `write_launch_outcome`, testés) ; une image refusée par `StartImage`
  (`EFI_SECURITY_VIOLATION`) est déchargée.
- Nouveaux scénarios : `chainload-fail` (testos inscrit mais absent de
  l'ESP : `2`, l'erreur, puis `1` et `boot: ok`) et `returns` (testos rend
  la main : `boot: Silex test OS returned`, puis `1` et `boot: ok`).

## 0.0.23 — 2026-12-07 · « QEMU sans pagination à 5 niveaux, chemin sans KVM »

- Commande QEMU : `-cpu max,la57=off` (TCG) et `-cpu host,la57=off` (KVM) ;
  un firmware qui activerait la pagination à 5 niveaux, offerte par
  `-cpu max`, ferait échouer tous les scénarios sur une machine sans KVM
  (`unsupported paging mode`). Test hôte de la liste d'arguments.
- `SILEX_NO_KVM=1` impose TCG même quand `/dev/kvm` est utilisable (fonction
  pure `use_kvm`, testée ; toute autre valeur que vide, `0` ou `1` est une
  erreur explicite). Documenté dans le README. Toute la suite de scénarios
  passe sous TCG.
- Refus de la pagination à 5 niveaux non éprouvable avec l'OVMF installé
  (edk2-ovmf 202608) : même avec `-cpu max,la57=on` sous TCG, le firmware
  reste en 4 niveaux (`CR4 = 0x668`, bit 12 absent) et Silex démarre ; le
  scénario `la57` n'est donc pas ajouté (limite notée dans la conception).

## 0.0.22 — 2026-12-07 · « Carte mémoire et chemins d'erreur du chargeur »

- `silex-boot-info` : `memory_kind_from_uefi` (type UEFI brut et type
  propre au noyau → `MemoryKind`) remplace la conversion du chargeur ;
  tests hôte de chaque type UEFI (0 à 15), du type du noyau et de types
  inconnus (`Reserved`).
- Carte tronquée signalée : marge portée à 32 entrées (`region_capacity`),
  copie et normalisation par la fonction pure `fill_regions`, qui signale
  les entrées sans place ; nouveau champ `BootInfo::truncated` (dans le
  bourrage après `version` : taille inchangée, décalages épinglés par les
  tests), `BOOT_INFO_VERSION` passe à 2 ; le noyau affiche
  `memory: map truncated` sur sa propre ligne quand il est posé, ligne
  interdite dans le scénario `boot`.
- La projection physique s'arrête à la fin de la plus haute région de
  mémoire vive (`Usable`, `Loader`, `Kernel`, `AcpiReclaimable`, `AcpiNvs`)
  arrondie à 2 Mio (fonction pure `physmap_end`, testée) : les régions
  `Reserved` au-delà (MMIO) ne sont plus projetées.
- `LoadGuard` : tout ce que le chargeur alloue pour le noyau (racine et,
  en la parcourant, chaque table de la moitié haute ; segments et pile ;
  zone du `BootInfo`) est rendu au firmware si le chargement échoue ; le
  garde est abandonné au noyau juste avant la sortie des services de
  démarrage. Parcours pur `visit_tables` dans `silex-paging` (tables
  filles avant leur parente, feuilles jamais suivies), testé ; le scénario
  `lowhalf-segment` passe par ce chemin d'erreur.
- `IdentityTables` ne se construit plus que par `unsafe fn new()`, dont le
  contrat (projection identité, seules des tables de pages) rend sa
  méthode `table` sûre par construction.

## 0.0.21 — 2026-12-07 · « Segments du noyau contrôlés, raisons des refus de projection »

- `silex-elf` : nouvelle erreur `EntryOutsideCode` (« entry point outside
  executable segments ») quand le point d'entrée ne tombe dans aucun
  segment `PT_LOAD` exécutable, vérifiée par `parse` sans débordement ;
  tests hôte (entrée dans le texte, juste après, avant, absente, segment
  non `PT_LOAD`, haut de l'espace d'adressage).
- Chargeur : tout segment sous `KERNEL_BASE` est refusé avant allocation
  (il ferait parcourir au `Mapper` les tables recopiées du firmware), de
  même qu'un segment inscriptible et exécutable.
- `cannot map kernel` porte désormais sa raison :
  `boot: error: cannot map kernel: <raison>` (`segment below kernel base`,
  `writable and executable segment`, `too many kernel segments`, texte du
  `MapError`…) ; `MapError` de `silex-paging` reçoit un `Display`, testé.
- La pile du noyau est projetée `global`, comme ses segments.
- Banc de test : l'ESP d'un scénario est décrite par `KernelImage`
  (`Built`, `Garbage`, `LowerHalfSegment`) ; nouveau scénario
  `lowhalf-segment` dont le dernier segment `PT_LOAD` du noyau est déplacé
  à `0x400000` (fonction pure `move_last_load_segment`, testée) et qui
  attend `boot: error: cannot map kernel: segment below kernel base`.
- Spécification §6.3 : contrat du passage de relais (ce que le chargeur
  garantit, ce que le noyau fait en premier) ; le plan ne prévoit plus le
  retrait de la moitié basse « au jalon 1.2 ».

## 0.0.20 — 2026-12-07 · « Le noyau retire la moitié basse »

- Le noyau reprend la main dès son entrée (module `takeover`, seul lieu de
  son `unsafe` processeur) : GDT propre en lecture seule (nul, code 64 bits,
  données ; bits « accédé » déjà posés), `CS` rechargé par retour lointain
  et registres de données rechargés ; IDT vide (`lidt` de limite 0) —
  jusqu'au jalon 1.3, toute exception finit en triple faute ; entrées 0 à
  255 de la table racine (atteinte par la projection physique) mises à
  zéro, puis `CR3` rechargé (et `CR4.PGE` basculé s'il est actif) pour
  vider la TLB. La projection identité du firmware (RWX sous OVMF) ne
  survit plus au passage de relais.
- Après la ligne mémoire, le noyau relit la table racine et affiche
  `paging: lower half unmapped` seulement si la moitié basse est vide
  (panique sinon) ; le scénario `boot` exige cette ligne.
- Nouvelle fonctionnalité `selftest-lowhalf` et scénario `lowhalf` : le
  noyau lit un octet à `0x1000` ; la faute de page, sans IDT, finit en
  triple faute et QEMU (`-no-reboot`) s'arrête avec le code 0, épinglé
  (`EXIT_TRIPLE_FAULT`). `lowhalf: STILL MAPPED` et `boot: ok` y sont
  interdits.
- `silex-paging` : `LOWER_HALF_ENTRIES`, `clear_lower_half`,
  `lower_half_is_clear` et `root_from_cr3`, testés sur l'hôte ; le noyau
  dépend désormais de `silex-paging` (crate interne, aucune dépendance
  tierce).

## 0.0.19 — 2026-12-07 · « Projection physique sans alias inscriptible du noyau »

- La projection de toute la mémoire physique à `PHYS_OFFSET` ne donne plus
  d'alias inscriptible du texte et des données constantes du noyau : un bloc
  de 2 Mio qui contient une trame du noyau (segment ou pile) est projeté en
  pages de 4 Kio, et une trame du noyau n'y est inscriptible que si son
  segment l'est ; les autres blocs restent des pages de 2 Mio. Toute la
  projection reste non exécutable.
- Décision pure `physmap_page` (et type `KernelRange`) dans `silex-paging`,
  testée sur l'hôte : bloc sans trame du noyau, trames en lecture seule ou
  inscriptibles, plage à cheval sur deux blocs, plusieurs plages, plages
  vides ou en haut de l'espace physique.
- Le chargeur relève la plage physique de chaque segment non vide et de la
  pile (16 plages au plus, sinon `cannot map kernel`).

## 0.0.18 — 2026-12-07 · « Menu de démarrage : chemins courts, chien de garde, sélection visible »

- Entrées en forme courte (`HD(...)/Fichier`, écrites par Windows et
  `efibootmgr`) : le chargeur cherche la partition (porteuse d'un système de
  fichiers) dont le nœud « Hard Drive » est identique et développe le chemin
  avant `LoadImage` (tampon de 2 Kio sur la pile). Sans partition
  correspondante : `boot: error: cannot start <description>` et retour au
  menu. Les chemins complets fonctionnent comme avant.
- `silex-bootmenu` : `is_short_form`, `hard_drive_node`, `matches_partition`,
  `expand_short_form` (sans allocation, arithmétique contrôlée, nouvelles
  erreurs `NotShortForm`, `NoMatchingPartition`, `BufferTooSmall`) et
  `boot_order_ids` (identifiants de `BootOrder` sans doublon, octet final
  isolé ignoré), testés sur l'hôte.
- Chien de garde UEFI : désarmé dès que le menu s'affiche (le menu sans
  compte à rebours attend indéfiniment), réarmé à 5 minutes avant
  `StartImage`, désarmé au retour de l'image ; un échec est ignoré.
- Menu : l'entrée sélectionnée est précédée de `> `, les autres de deux
  espaces.
- Correctif : un `BootOrder` plus grand que le tampon sur la pile n'efface
  plus tous les autres systèmes ; il est relu dans un tampon alloué de la
  taille annoncée (jusqu'à 128 Kio). Un identifiant répété ne donne plus
  deux lignes.
- `silex-testos` inscrit `Boot0100` en forme courte avec les données
  optionnelles `silex-testos` et vérifie ses options de chargement
  (`testos: started (options ok)` / `(options MISSING)`) ; il tronque un
  `BootOrder` de longueur impaire et n'y ajoute pas `0x0100` deux fois. Le
  scénario `chainload` attend `testos: started (options ok)` : développement
  du chemin court et transmission des options sont prouvés sous QEMU.
- Correctif (harnais) : si l'écriture sur l'entrée de QEMU échoue, le
  processus est tué et l'erreur contient la sortie recueillie, au lieu de
  laisser QEMU tourner.

## 0.0.17 — 2026-12-07 · « Menu de démarrage : Silex lance les autres systèmes connus du firmware »

- Le chargeur lit `BootOrder` puis chaque `Boot####` avant de charger le
  noyau, et garde les autres systèmes amorçables (au plus 8) ; une entrée
  illisible, trop grande ou mal formée est ignorée. Sans autre système :
  aucun menu, aucune attente, démarrage de Silex comme avant.
- Menu `Silex boot menu` en lignes simples sur la console, réaffiché à chaque
  changement de sélection ou de seconde, compte à rebours de 3 s vers Silex ;
  chiffres, Entrée et flèches haut/bas. Choisir un autre système le lance par
  `LoadImage`/`StartImage` avec ses données optionnelles comme options de
  chargement ; en cas d'échec ou de retour : `boot: error: cannot start
  <description>` et retour au menu, compte à rebours arrêté.
- `silex-bootmenu` : traduction des touches UEFI (`key_from_uefi`), menu sans
  compte à rebours (`Menu::without_countdown`), texte du menu
  (`render_menu`), nom des variables `Boot####` (`boot_variable_name`), le
  tout testé sur l'hôte.
- Nouvelle application UEFI de test `silex-testos` (`test/testos`, hors
  `default-members`) : inscrit `Boot0100` (`Silex test OS`,
  `\EFI\testos\testos.efi`) et l'ajoute à `BootOrder`, ou annonce
  `testos: started` ; arrête QEMU par `isa-debug-exit`.
- Harnais : scénarios `menu-default` (démarrage de Silex au bout du compte à
  rebours) et `chainload` (touche `2` envoyée sur la console série, lancement
  de `silex-testos`). Les scénarios `register_testos` font une exécution
  d'inscription vérifiée puis l'exécution vérifiée, avec le même fichier de
  variables et des ESP distinctes (`target/esp/<scénario>/register|run`).
- Harnais : textes interdits par scénario (`forbids`) — `boot` refuse
  `Silex boot menu`, `chainload` refuse `boot: ok` ; `run_with_timeout`
  écrit un texte sur l'entrée de QEMU après un déclencheur.
- `cargo xtask check` : nouvelle étape `clippy-testos` (huit étapes).
- Correctif : sur délai dépassé, la fin de la sortie du processus tué
  (lignes en file et ligne inachevée) est désormais recueillie avant le
  rapport d'échec.
- Correctif : la copie des variables OVMF remplace l'ancienne copie et est
  rendue inscriptible (elle héritait des droits du modèle installé : un
  modèle en lecture seule donnait une copie inutilisable par QEMU et
  impossible à remplacer).

## 0.0.16 — 2026-12-07 · « Filtre des entrées durci »

- `file_path_of` coupe le chemin au premier zéro UTF-16 aligné, comme le
  micrologiciel : une entrée propre au chargeur ne se déguise plus en autre
  système avec `00 00` + octets parasites.
- La comparaison avec le chemin du chargeur exige une longueur paire : un
  chemin de longueur impaire n'est égal à rien.
- Tests : alignement du terminateur de description (preuve par balayage
  octet par octet), repliement ASCII seul (signe Kelvin non replié), touche
  ignorée qui arrête quand même le compte à rebours.

## 0.0.15 — 2026-12-07 · « Logique du menu de démarrage »

- Nouvelle bibliothèque `silex-bootmenu` (`lib/bootmenu`, `no_std`,
  `forbid(unsafe_code)`), testée sur l'hôte et vérifiée sous Miri.
- `parse_load_option` lit une `EFI_LOAD_OPTION` (variable `Boot####`) :
  attributs actif/caché, description UTF-16LE, liste de nœuds de chemin
  validée (`TooShort`, `UnterminatedDescription`, `DevicePathOutOfBounds`,
  `MalformedDevicePath`), données optionnelles.
- `file_path_of` extrait le chemin du dernier nœud « Media / File Path » ;
  `is_bootable_entry` retient les entrées actives, visibles, désignant un
  fichier autre que celui du chargeur (comparaison insensible à la casse
  ASCII) ; `description_to_ascii` convertit la description pour l'affichage.
- `Menu` : machine à états du menu (entrée 0 = Silex, flèches, touche chiffre,
  `Enter`, compte à rebours de 3 s arrêté par toute touche, secondes
  restantes arrondies au supérieur).

## 0.0.14 — 2026-12-07 · « Pagination à 5 niveaux refusée »

- `silex-paging` : `CR4_LA57` et `uses_five_level_paging(cr4)`, prédicat pur
  testé sur l'hôte.
- Chargeur : lit `CR4` avant de construire la nouvelle racine ; un firmware
  en pagination à 5 niveaux (`CR4.LA57`) donne
  `boot: error: unsupported paging mode` au lieu d'une faute à la bascule de
  `CR3`.
- Chargeur : fin de chaque entrée de la carte UEFI calculée directement, en
  arithmétique saturée ; doc et justification `SAFETY` d'`IdentityTables`
  précisées (trames de tables de pages sous la projection identité).
- Noyau : `panic!("invalid boot info: null regions")` si `regions_ptr` est nul
  alors que `regions_len` ne l'est pas ; le commentaire `SAFETY` présente le
  tableau des régions comme un contrat du chargeur (`is_valid` ne contrôle
  que la signature et la version).

## 0.0.13 — 2026-12-07 · « Chargeur UEFI »

- Nouvelle crate `silex-boot` (`boot/`, cible `x86_64-unknown-uefi`, seule
  dépendance tierce : `uefi` 0.42.0 sans fonctionnalité) ; membre de l'espace
  de travail mais pas de `default-members`. Silex démarre pour la première
  fois : les scénarios QEMU `boot`, `panic` et `corrupt-kernel` passent.
- Lecture de `\silex\kernel.elf` sur le volume de démarrage, validation par
  `silex-elf` ; en cas d'échec, `boot: error: <raison>` sur la console UEFI
  (`kernel not found`, `cannot read kernel`, texte de l'erreur ELF,
  `out of memory`, `cannot map kernel`) et retour `LOAD_ERROR`.
- Segments copiés dans des pages d'un type UEFI propre au noyau
  (`0x80000000`, signalé `Kernel`), reste mis à zéro jusqu'à la fin de la
  dernière page (`.bss`) ; fin de segment vérifiée en arithmétique contrôlée.
- Tables de pages neuves en mémoire `LOADER_DATA` : moitié basse recopiée du
  firmware, segments du noyau en pages de 4 Kio avec leurs permissions
  (`global`), pile de 16 pages RW NX sous `KERNEL_STACK_TOP` avec page de
  garde, toute la mémoire physique à `PHYS_OFFSET` en pages de 2 Mio RW NX.
- Tampon GOP (ouvert sans exclusivité) et RSDP ACPI 2.0 relevés ; `BootInfo`
  et tableau des régions (entrées de la carte + 8) réservés avant la sortie
  des services de démarrage ; carte UEFI convertie puis normalisée.
- Passage de relais en un seul bloc `asm!` : `cli`, `EFER.NXE`, `CR0.WP`,
  `CR3`, `rsp = KERNEL_STACK_TOP`, adresse de retour nulle empilée,
  `rdi = BootInfo` (projection physique), saut au point d'entrée.
- `docs/dependencies.md` : `uefi`, sa raison et ses dépendances transitives.

## 0.0.12 — 2026-12-07 · « Noyau minimal »

- Nouvelle crate `silex-kernel` (`kernel/`, `no_std`, `no_main`, sans
  dépendance tierce) : point d'entrée `extern "sysv64" fn _start(&'static
  BootInfo) -> !` ; affiche `silex <version>`, `memory: <n> MiB usable` et
  `boot: ok` sur COM1, puis écrit `0x10` sur le port `0xf4` (arrêt de QEMU).
- `BootInfo` invalide → `panic!("invalid boot info")` ; fonctionnalité
  `selftest-panic` → `panic!("selftest")` après la bannière. Le gestionnaire
  de panique écrit `panic: <message>` puis `  at <fichier>:<ligne>`, écrit
  `0x11` sur `0xf4` et boucle sur `hlt`.
- Ports d'E/S réels (`X86Ports`, `in`/`out`), console série derrière un verrou
  tournant maison, macro `println!`.
- Édition de liens : modèle de relocalisation statique pour
  `x86_64-unknown-none` (ELF `ET_EXEC`), script `kernel/linker.ld` à
  `0xFFFFFFFF80000000`, trois segments alignés sur 4 Kio (texte RX, données
  constantes R, données + bss RW).
- `panic = "abort"` dans les profils `dev` et `release` de l'espace de
  travail (le noyau est aussi vérifié par clippy sur l'hôte).
- `kernel` est membre de l'espace de travail mais pas de `default-members`.
- Test `xtask` `kernel_elf_is_well_formed` : compile le noyau et vérifie son
  ELF (exécutable, point d'entrée et segments dans la moitié haute, aucun
  segment à la fois inscriptible et exécutable).

## 0.0.11 — 2026-12-07 · « Banc de test QEMU »

- `xtask` gagne les commandes `build`, `run`, `test` et `dist` : compilation
  du chargeur et du noyau en `--release`, assemblage de l'ESP
  (`target/esp/<scénario>`), lancement de QEMU, archive
  `target/dist/silex-<version>-esp.tar.gz`.
- Modules `ovmf` (localisation d'OVMF, `SILEX_OVMF_CODE` / `SILEX_OVMF_VARS`),
  `qemu` (constructeur de ligne de commande), `runner` (délai, lecture de la
  sortie série en continu, processus toujours tué et attendu), `scenario`
  (scénarios `boot`, `panic`, `corrupt-kernel`, vérification ordonnée de la
  sortie, panique inattendue) et `build`.
- KVM utilisé quand `/dev/kvm` est inscriptible ; délai de 60 s, modifiable par
  `SILEX_TEST_TIMEOUT`.
- `cargo xtask check` ajoute `clippy-kernel`, `clippy-boot` et `qemu-test`
  uniquement lorsque `kernel/` et `boot/` existent tous deux.
- `cargo xtask test` échoue tant que les crates noyau et chargeur n'existent
  pas (tâches suivantes).

## 0.0.10 — 2026-12-07 · « Pilote UART générique pour la sortie série »

- Nouvelle crate `silex-uart16550` (`lib/uart16550`, `no_std`, sans `unsafe`) :
  trait `PortIo`, constante `COM1` et `Uart<P: PortIo>` (115200 8N1, FIFO
  activée, interruptions coupées) ; `write_byte` attend le bit « émetteur
  vide » ; implémente `core::fmt::Write` avec `\n` émis comme `\r\n`.
- Testable sur l'hôte grâce à un double de ports d'E/S.
- Test ajouté dans `silex-paging` : `raw_entries_match_the_x86_64_layout`
  vérifie le contenu brut des tables (entrées intermédiaires, feuille 4 Kio
  avec NX, feuille 2 Mio avec bits huge et global) sans passer par `translate`.

## 0.0.9 — 2026-12-07 · « Adresses typées et construction des tables de pages »

- Nouvelle crate `silex-paging` (`lib/paging`, `no_std`, sans `unsafe`) :
  `PhysAddr`, `VirtAddr` (canonique, sinon `NonCanonical`), `PageFlags`,
  `PageSize` (4 Kio, 2 Mio).
- `Mapper` générique sur `FrameAllocator` et `TableAccess`, donc testable sur
  l'hôte : `map`, `map_range` et `translate`. Tables intermédiaires mises à zéro,
  présentes et inscriptibles (+ utilisateur si demandé) ; bit NX sur les pages
  non exécutables ; pages inscriptibles et exécutables refusées.
- Erreurs typées `MapError` : `OutOfFrames`, `AlreadyMapped` (y compris conflit
  avec une page de 2 Mio), `Misaligned` (adresses, longueur, débordement),
  `WritableExecutable`. Rien n'est alloué sur une erreur de validation.

## 0.0.8 — 2026-12-07 · « Carte mémoire déterministe »

- `normalize` : supprime les entrées vides, trie par `(début, nature)`, ne
  fusionne que les régions exactement adjacentes de même nature ; les
  chevauchements sont laissés tels quels (documenté, à la charge de l'appelant).
- Tests de mise en page partagée : tailles de `BootInfo` et `FramebufferInfo`,
  discriminants, signature « SILEX_BI ».
- `MemoryRegion::len_bytes` factorise le calcul de taille saturant.
- README : ligne d'état générique, qui n'énumère plus les crates.

## 0.0.7 — 2026-12-07 · « Contrat de démarrage entre chargeur et noyau »

- Nouvelle crate `silex-boot-info` (`lib/boot-info`, `no_std`, sans `unsafe`) :
  structure `BootInfo` (`repr(C)`, signature et version), liste de régions
  mémoire (`MemoryRegion`, `MemoryKind`), `FramebufferInfo` et constantes
  d'adresses fixes (`KERNEL_BASE`, `PHYS_OFFSET`, pile du noyau, `PAGE_SIZE`).
- Fonctions `usable_bytes`, `normalize` (tri et fusion en place) et
  `highest_address` ; arithmétique saturante, aucune panique sur débordement.
- `cargo xtask check` : chaque étape lancée reçoit `Stdio::null()` en entrée
  standard, ce qui évite le blocage de Miri sur un terminal interactif.

## 0.0.6 — 2026-12-07 · « Lecture des exécutables ELF64 »

- Nouvelle crate `silex-elf` (`lib/elf`, `no_std`, sans `unsafe`) : lecture d'un
  exécutable ELF64 x86-64 petit-boutiste de type `ET_EXEC`, point d'entrée et
  segments `PT_LOAD` (adresse, taille en mémoire, données, permissions).
- Erreurs typées `ElfError` avec `Display` en anglais, réutilisable par le
  chargeur ; aucune indexation ni arithmétique d'offset pouvant paniquer.
- Premier passage réel de l'étape Miri de `cargo xtask check`.

## 0.0.5 — 2026-12-07 · « Miri au bon endroit »

- `cargo xtask check` : les paquets testés sous Miri sont nommés
  `silex-<dossier>` (et non le nom du dossier) ; la liste des étapes est une
  fonction pure des dossiers `lib/*`, testée.
- `lib/` est résolu depuis la racine de l'espace de travail, pas depuis le
  dossier courant ; l'étape Miri est sautée quand la liste est vide.
- README : état corrigé (le code de l'espace de travail existe).

## 0.0.4 — 2026-12-07 · « Espace de travail »

- Espace de travail Cargo (résolveur 3, édition 2024, Rust 1.96.0 figé) avec
  lints `unsafe` au niveau de l'espace de travail.
- Commande `cargo xtask check` : formatage, clippy, tests, puis Miri sur les
  crates `lib/*` (étape sautée tant qu'il n'y en a aucune), nightly figé.
- `docs/dependencies.md` : aucune dépendance tierce, raison du nightly Miri.

## 0.0.3 — 2026-12-07 · « Cohabiter »

- Conception : le chargeur doit pouvoir lancer les autres systèmes présents
  sur la machine (entrées de démarrage UEFI, menu texte, passage de relais
  par `LoadImage` / `StartImage`).
- Plan du jalon 1.1 : deux tâches ajoutées (logique du menu, intégration et
  scénarios QEMU), renumérotation des versions.

## 0.0.2 — 2026-12-07 · « Plan du jalon 1.1 »

- Plan d'implémentation du jalon 1.1 : espace de travail, chargeur UEFI,
  noyau minimal sur port série, banc de test QEMU, CI et publication.
- Conception : patrons de conception retenus, décisions de nom, de licence et
  de dépôt public.

## 0.0.1 — 2026-12-07 · « Première pierre »

- Document de conception : architecture d'ensemble (micro-noyau à capacités),
  feuille de route en six étapes, détail de l'étape 1 (noyau) en huit jalons.
- README, double licence MIT + Apache-2.0.
