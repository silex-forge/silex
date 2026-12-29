# État de la version 0.53.x

Page courte, tenue à jour à chaque version : ce qui marche, où c'est
prouvé, ce qui manque. Le détail est dans le [README](../README.md), le
[manuel](manual/index.html) et le [CHANGELOG](../CHANGELOG.md).

Silex 0.29.0 ajoute au bureau de la 0.28 un **premier réseau**, sous QEMU
seulement : le pilote virtio-net de Quartz 0.21.0 et le gestionnaire de
réseau `reseau`, fait de Tourmaline 0.3.0 (bail DHCP, résolveur DNS,
client TCP). Silex 0.30.0 et 0.31.0 y ajoutent le **Wi-Fi** de Quartz
0.27.0 : la carte RTL8851BE réelle, prêtée à QEMU, balaye, se connecte en
WPA2 et atteint Internet ; Silex 0.32.0 assemble Tourmaline 0.4.0, qui
porte le correctif du message 3 de WPA2.

Silex 0.35.0 ajoute **Réglages**, au lanceur (Jaspe 0.65.0) : thème et
schéma restent d'un démarrage à l'autre dans le volume de la partition
d'essai, servis par `reglagesd` ; le panneau Réseau montre l'état et
l'adresse que sert `reseau`, et mène le Wi-Fi (connexion, phrase secrète,
oubli), réseaux enregistrés gardés sur le même volume.

Silex 0.36.0 adopte Ardoise 0.17.0 : **chaque service a son dossier
privé** ; `reseau` et `reglagesd` ne voient que le leur, et le bureau,
qui garde `home`, n'atteint ni l'un ni l'autre.

Silex 0.37.0 affiche le bureau par une **carte graphique virtio-gpu**,
sous QEMU seulement (Quartz 0.32.0, Jaspe 0.66.0) : rendu toujours sur le
processeur et opaque, recopié dans l'image prêtée par le pilote, zones
abîmées seules présentées, curseur matériel, définition suivie sans
redémarrer, retour au tampon du micrologiciel quand le pilote meurt puis
reprise de la carte. Sans carte, rien ne change.

Silex 0.38.0 apporte le **HTTPS**, sous QEMU seulement (Tourmaline 0.6.0,
Onyx 0.16.1, Basalte 0.26.0) : `reseau` mène TLS 1.3 vers un serveur de
l'hôte, avec le hasard du processeur et l'heure de la machine, ne croit
que la racine d'essai que porte l'image d'essai, lit la page et refuse un
certificat expiré ou d'une autre autorité. L'image livrée ne fait encore
aucune connexion HTTPS.

Silex 0.39.0 **supprime l'aiguillage** (Basalte 0.27.0 : 32 capacités par
service) : le bureau appelle lui-même l'inventaire, `reglagesd`, `reseau`
et `arret`, chaque processus de Silex lit ses poignées par leur capacité,
et chaque service n'a que ce qu'il utilise (72 capacités en 18
processus, contre 75 en 19). Un aller-retour vers `reglagesd` passe
d'environ 77 µs à 42 µs sans KVM.

Silex 0.40.0 adopte Tourmaline 0.7.0 (alerte TLS au refus d'un
certificat, exigée par le scénario `reseau`) et fait une **revue de
sécurité de l'assemblage**
([`audit/2026-12-19-assemblage.md`](audit/2026-12-19-assemblage.md)) :
deux défauts corrigés dans `reseau`, neuf limites connues.

Silex 0.41.0 adopte Jaspe 0.67.0, Ardoise 0.18.0 et Basalte 0.29.0 :
**Terminal** au lanceur, encore sans programme (session d'écho :
Basalte n'a ni pseudo-terminal ni interpréteur, et ne laisse pas relire
le journal) ; **un quota par client** du service de fichiers, la place
des dossiers privés de `reseau` et `reglagesd` gardée (limite L6
levée) ; `reseau` ne reçoit plus que l'entrée `reseau-wifi` de l'image
(`boot-entry:`), le pilote Wi-Fi garde `boot-image` jusqu'à Quartz
0.33.0 (limite L1, ouverte pour lui seul) ; aucune mémoire à la fois
écrivable et exécutable, que Basalte 0.29.0 refuse désormais.

Silex 0.42.0 adopte Quartz 0.34.0 et Jaspe 0.68.0 : **chaque pilote ne
tient que sa classe PCI exacte** (`registry:0x0c0330`, `0x010802`,
`0x020000`, `0x028000`, `0x038000`, rupture de manifeste de Quartz
0.33.0) et l'inventaire n'a plus aucune capacité matérielle ; **le pilote
Wi-Fi ne lit plus que l'entrée de son micrologiciel**
(`boot-entry:rtw8851b_fw`) : plus aucun service ne tient `boot-image`
(limites L1, L3 et L4 levées) ; **Fichiers copie, coupe et colle**, et un
quota épuisé ou un volume en lecture seule ont chacun leur phrase
(scénario `copie-quota`). Rien de cela n'est essayé sur une carte Wi-Fi
réelle.

Silex 0.55.0 adopte Jaspe 0.89.0, Basalte 0.44.1 et Quartz 0.44.1 : quand la carte
graphique dessine (QEMU seulement, réglage éteint au départ), **les plus grandes fenêtres
sont écrites dans la mémoire du moteur de rendu** au lieu d'y être copiées. Mesuré sous
émulation en 3840 × 2160, relecture de l'écran comprise, en images par seconde : un
Terminal agrandi passe de 10 ou 11 à 13 (de 15 ou 16 à 21 sans la relecture), un Terminal
ordinaire de 18 à 20 à 25, une longue liste de 27 ou 28 à 33 ou 34. Une fenêtre déplacée,
et tout en 1360 × 768, sans gain (dettes J-CRANS et J-ATTENTE). Sans carte, le rendu est
celui d'avant ; il y reste plus rapide en 3840 × 2160.

Silex 0.63.0 adopte nacre 0.3.0 : **Terminal a ses commandes de fichiers**, `ls`, `cat`, `cp`,
`mv`, `rm`, `mkdir`, `rmdir`, `touch`, `head`, `tail`, `wc`, `stat` et `clear`. Elles sont dans le
shell même, qui ne lance toujours aucun programme, et n'ont que ce qu'il avait déjà : son terminal
et les fichiers partagés. Pas encore : `-r` et le remplacement d'une destination ; `cp`, `mv`,
`rm`, `rmdir` et `touch` refusent un chemin qui passe par `..`. Le shell pèse 160 Kio de plus dans
l'image, à mémoire accordée inchangée. Essayé sous QEMU, pas sur une vraie machine.

Silex 0.62.0 adopte Quartz 0.51.1 et prépare **la reprise de l'écran d'une carte graphique
Intel, jouée à blanc** : la seconde image d'essai (`cargo xtask intel`), `lecture`, remplace
l'ancienne `b`. Après l'examen, le pilote y suit le chemin de la reprise pendant dix secondes de
mire ; la carte n'est que lue, et ce qui s'y écrirait va dans la mémoire du gestionnaire de
périphériques. Le journal dit la place des images et les durées. Dans Silex, cette image n'a
tourné que sous QEMU, sans carte Intel, où le pilote s'arrête aussitôt : la répétition n'a été
jouée que par Quartz, sur une carte feinte. Seule la carte `8086:7d55` y est admise ; toute autre
est refusée, `8086:7d51` comprise, et aucune vraie carte n'a encore servi à la valider. L'écriture
dans la carte reste fermée. L'image ordinaire et la clé ne changent ni de programme de plus, ni de
droit, et refusent les six marques d'essai nouvelles.

Silex 0.61.0 adopte Quartz 0.50.0. Livré : le gestionnaire de périphériques borne aussi, par
fonction PCI et par droit, dans la même fenêtre de 10 s, les demandes de prendre (256), de couper
la maîtrise du bus (16) et d'épingler (64). Le pilote virtio-gpu épingle à chaque changement de
définition : au-delà de 64 épingles dans la fenêtre, il reste sans image jusqu'à un
changement de définition pour lequel une épingle est de nouveau disponible. Reste ouvert : les demandes refusées, ou qui ne coûtent qu'une réponse, n'ont pas de
borne de nombre. L'image ordinaire et la clé refusent les deux marques d'essai nouvelles. Dans la
construction d'essai de l'écran Intel, absente de l'image livrée, un prêt abandonné est
maintenant effacé quand la reprise finit enfin : établi par Quartz sous QEMU, écran feint, jamais
sur une vraie carte, et l'écriture y reste fermée. Aucun manifeste ne change, donc aucun droit.
`outils/cle-recente.sh` et `outils/cle-arbre-propre.sh` refusent, avant de rien effacer,
tout ce qui n'est pas le lien attendu à la place d'une brique, et un `silex` qui n'est pas leur
arbre de travail.

Silex 0.60.0 adopte Quartz 0.49.1, qui contient la 0.49.0, jamais étiquetée. Un seul changement
est livré : le gestionnaire de périphériques ne laisse réclamer une fonction PCI que seize fois,
par fonction et par droit, dans une fenêtre de 10 s ouverte à la première réclamation, et un
pilote qui insisterait garde sa carte sans plus occuper les autres par là. Aucun pilote de Silex
n'en approche : chaque pilote réclame une même fonction PCI au plus une fois par démarrage, cinq
relances au plus en 30 s. Reste ouvert, et livré : prendre, faire taire et épingler une carte ne
sont pas bornés. L'image ordinaire et la clé refusent les sept marques d'essai nouvelles. Le
pilote d'affichage Intel reste une construction d'essai, absente de l'image livrée, écriture
fermée ; ce que Quartz en établit l'est sous QEMU, écran feint, jamais sur une vraie carte. Un
prêt d'écran abandonné n'y est jamais effacé : cela bloque l'ouverture de l'écriture. Aucun
droit ne change.

Silex 0.59.0 adopte Quartz 0.48.1, toujours sans rien de visible. L'image ordinaire et la clé
refusent ses six marques d'essai nouvelles, et la construction s'arrête si cargo active dans
une brique une fonctionnalité ni livrable ni demandée, dont `test-hooks` de Basalte, qui ne
laisse aucune marque dans un programme. Reprendre une clé interrompue la reconstruit et pose
ce qui vient d'être construit, si la préparation lui est identique. Les paquets du registre
public ne sont pas jugés. Dans la construction d'essai de Quartz, un fil à part prête l'écran,
pour qu'un pilote d'affichage hostile ne fasse plus attendre les autres : établi sous QEMU,
écran feint, jamais sur une vraie carte. Ces fonctionnalités, la bascule et la reprise de
l'écran ne sont ni livrées, ni branchées au bureau, ni exécutées dans Silex, dont le scénario
`igd-avec` n'exécute que `quartz-igdd` sans elles et sans carte. Le verrou d'écriture du
pilote Intel reste fermé et aucun droit ne change.

Silex 0.58.0 adopte Quartz 0.47.0, toujours sans rien de visible : Quartz y joue sous QEMU,
sur la mémoire d'une carte VGA ordinaire et avec un écran feint, la reprise par le noyau
d'une mémoire prêtée à un pilote d'affichage, puis son effacement. L'image ordinaire et la
clé refusent ses trois programmes d'essai. Rien n'en est livré, ni exécuté dans Silex, ni
essayé sur une vraie carte.

Silex 0.57.0 adopte Quartz 0.46.0, sans rien de visible non plus : dans la construction
d'essai pour les cartes graphiques Intel, les images prêtées au pilote lui sont reprises
puis effacées. Rien n'en est livré ni exécuté dans Silex. L'image ordinaire et la clé
refusent maintenant aussi le code de simulation de ce pilote, que Quartz marque.

Silex 0.56.0 adopte Quartz 0.45.0, **sans rien de visible** : l'affichage par une carte
graphique Intel, deux images montrées tour à tour, y est écrit pour l'essai seulement.
Il n'est dans aucune image livrée, l'écriture dans la carte y reste fermée, et il n'a
jamais tourné, ni sur une vraie carte ni sous QEMU. Le bureau garde l'écran du
micrologiciel.

Silex 0.55.1 donne aux deux images d'essai de la carte graphique Intel **un noyau d'essai**
qui n'écrit rien à l'écran et redémarre la machine s'il se bloque. L'image ordinaire et
la clé n'en changent pas.

Silex 0.54.0 adopte Quartz 0.43.0 et prépare **l'examen en lecture seule de la carte
graphique Intel intégrée** : deux images d'essai (`cargo xtask intel`), avec et sans
l'examen, qui gardent leur journal sur la partition d'essai et redémarrent seules.
Rien n'en est livré, et rien n'est encore essayé sur une vraie carte. Le bureau
garde l'écran du micrologiciel.

Silex 0.53.0 adopte Jaspe 0.87.0, Quartz 0.42.0 et Opale 0.14.0 : **une phrase
affichée ne le reste plus**. De la 0.45.1 à la 0.52.0, toutes versions publiées,
« Afficher » la laissait à l'écran quand son champ perdait le clavier et, depuis la
0.50.1, Silex + L devant la fenêtre de déverrouillage ne la masquait pas. Elle se masque
maintenant dans les deux cas. Une touche tenue ne presse plus aucun bouton du bureau et
ne supprime plus rien dans ses listes (dans un champ, une lettre ou Suppr se répète ; Terminal
reçoit tout) ;
la même touche tenue sur deux claviers n'en fait qu'une ; toute question qui détruit s'ouvre sur
« Annuler ».

Silex 0.52.0 adopte Basalte 0.39.0, Quartz 0.41.1 et Opale 0.13.3 : **la carte
graphique dessine plus vite**. Sous QEMU en 1360 × 768, une fenêtre déplacée passe
de 50 à 120 images par seconde, une longue liste de 19 à 62 ; en 3840 × 2160, de 33
à 38 et de 18 à 22 (relecture de l'écran par QEMU comprise ; sans elle, de 50 à 62
et de 29 à 54), où le processeur seul reste devant. Le noyau rend la main à
l'heure demandée et non plus à son battement de 10 ms ; ce mode n'a jamais tourné
hors de QEMU.

Silex 0.51.0 adopte Opale 0.13.2 et Quartz 0.41.0 : **la carte graphique
peut dessiner le bureau**, ombre des fenêtres comprise, sous QEMU avec Venus
seulement. Éteint au départ (Réglages › Apparence) ; sans une telle carte, le
processeur dessine et le réglage est grisé. Un nouveau service, `rendu`, garde le
moteur et le tue s'il n'a pas prouvé avoir oublié ce qu'on lui a confié. Il faut
496 Mio de mémoire, 624 avec un shell, 672 pour que la carte dessine.

Silex 0.50 (0.50.1) adopte Jaspe 0.83.0. **Terminal défile** (barre, molette,
clavier) **et se règle** (taille du texte, couleurs, curseur, historique) ; la
molette sert enfin dans toutes les fenêtres ; **trois niveaux de maîtrise** et
une **aide « ? »** par application ; **Silex + L verrouille**, même pendant une
opération de clés (un autre service lent le retarde : dette J-BOUCLE),
demande la mort du shell de chaque fenêtre et efface ce qu'elle montrait ; un
shell neuf est demandé à l'ouverture du volume là où il en vivait un ; **le bureau répond
pendant une demande aux clés**, dont le dialogue dit l'issue, incertaine
comprise, et garde une clé neuve jusqu'à « Terminer » ; **un changement de fichier sans réponse est dit non
confirmé** ; **la souris se règle** ; **une échelle se confirme** ; **une fenêtre
trop grande pour la mémoire est refusée** au lieu d'arrêter le bureau. Son tas
passe à 232 Mio : il faut 480 Mio de mémoire, 592 avec un shell.

Silex 0.49.1 adopte Galet 0.11.2 : sur une machine dont le micrologiciel
remettait un petit mode d'écran après le menu, le bureau démarre dans le mode
choisi au menu (mode natif de la dalle). **Vu sur une machine réelle** le
25 décembre 2026.

Silex 0.49.0 donne un **shell** à Terminal (`nacre`, port de brush), lancé
par le nouveau service `terminald` : commandes intégrées, scripts et tubes
entre elles, fichiers partagés, deux fenêtres au plus ; l'image livrée et la
clé le portent. Adopte Basalte 0.37.0 (la **mémoire du noyau** est mesurée),
Jaspe 0.75.0 et Ardoise 0.22.0 (après un changement de clé, l'**ancien
secret est effacé** du disque ; sinon, ou sans confirmation du disque, un
bandeau le dit). Rien n'en est essayé sur une vraie machine.

Silex 0.48.3 adopte Basalte 0.35.0, Galet 0.11.1, Jaspe 0.74.0, Ardoise
0.21.8, Quartz 0.39.2, Tourmaline 0.14.0 et Onyx 0.18.0 : le Moniteur écrit **« non
mesuré »** au lieu de zéro ; sur un volume chiffré activé depuis cette
version, **chaque dossier privé est lié au nom de son service** (un volume
plus ancien se lit comme avant, sans cette protection, et `ardoised` le
dit) ; **rien ne répond à ce que Silex n'a pas demandé** sur le réseau, et un
réseau retenu n'est plus rejoint moins protégé qu'il ne l'était, dès que
le volume qui le retient est ouvert (avant, un bandeau prévient, et un
jumeau rejoint est oublié au déverrouillage ; sa coupure n'est annoncée que
confirmée par la carte) ; Galet essaie d'autres modes d'écran quand celui de la dalle est
refusé. Les 0.48.1 et 0.48.2 ont été poussées mais jamais étiquetées : le
contrôle durci du journal refusait l'adresse entière qu'écrit le pilote
filaire de Quartz 0.39.1.

Silex 0.48.1 corrige ce que le premier essai du Wi-Fi sur un portable
(24 décembre 2026) a montré de l'assemblage : `reseau` n'écrit plus au
journal ni nom de réseau, ni adresse de borne entière (contrôle joué après
chaque démarrage de tous les scénarios) ; Matériel montre les disques, les
périphériques USB et le micrologiciel, par un nouveau service, `materiel` ;
la mémoire du noyau n'est plus déduite (elle n'est pas mesurée) ;
`outils/cle-recente.sh` dit quelles versions de Grès portent les briques.

Silex 0.48.0 adopte Quartz 0.39.1 et Tourmaline 0.9.1 : avec le
micrologiciel et le PNVM d'Intel dans l'image (désignés à la
construction, jamais dans la clé publiée), `quartz-iwld` initialise la
carte AX211 puis s'arrête, sans balayer ni émettre (vraie carte : banc de
Quartz seulement) ; ses deux droits `boot-entry:` ne sont donnés que si
l'image porte les entrées ; scénario `wifi-intel-essai` (fichiers d'essai
de Quartz, sans carte). La borne de 128 Kio de listes de `reseau` est
tenue par la règle de mémoire de Tourmaline 0.9.1.

Silex 0.47.0 adopte Tourmaline 0.9.0 (sujet sensible : confiance TLS) :
la sonde HTTPS de l'image d'essai juge la révocation sous la politique
**stricte** (un maillon qu'aucune liste ne couvre est refusé) ; une
liste refusée, trop grosse (plus de 128 Kio pour `reseau`) ou absente
ne laisse rien croire, chaque refus est dit, et aucun HTTPS ne se fait.
L'image livrée n'a aucun client HTTPS : aucune révocation n'y est jugée.

Silex 0.46.2 adopte Jaspe 0.72.2 (code de la 0.72.1, non publiée) : le
texte d'un champ secret et ses mises en forme sont effacés par écritures
volatiles, le champ ne se réalloue jamais (il refuse au-delà de sa
réserve), les tampons de fenêtre sont mis à zéro avant d'être lâchés.

Silex 0.46.1 adopte Quartz 0.38.2 : sans carte AX211, `quartz-iwld`
s'arrête proprement (code 0) au lieu d'attendre ; sa part DMA est de sa
vraie taille ; son quota (512 Kio) est mesuré sans carte, 384 Kio au
minimum.

Silex 0.46.0 adopte Jaspe 0.72.0, Quartz 0.38.1 et Ardoise 0.21.6 (tas d'`ardoised` effacé à chaque libération) : **« Réglages ›
Sécurité »** change la phrase, donne une nouvelle clé de secours
(l'ancienne n'ouvre plus rien) et verrouille à la demande ; les réglages
sont relus dès le déverrouillage ; une phrase ou une clé de secours
fausse retarde l'essai suivant (1 s doublé, 30 s au plus, sans figer le
bureau) ; le bandeau « état des clés illisible » s'efface quand une
relecture réussit (scénario `cles-illisibles`, état rendu illisible par
le bureau de l'image d'essai) ; Silex + Maj + Q demande confirmation.
Quartz 0.38.0 apporte `quartz-iwld`, service de la carte Wi-Fi Intel
AX211, ouvert à sa seule puce (`0x03028000 = 8086:7e40`) ; sans
micrologiciel dans l'image ni carte, il le dit et s'arrête depuis
Quartz 0.38.2 (scénario `wifi-intel-absente`).

Silex 0.45.0 adopte Jaspe 0.70.0, Ardoise 0.21.5 et Quartz 0.35.2 (essais renforcés, échéances dites une fois) : le **chiffrement
au repos s'active au bureau**, par une phrase secrète, avec une clé de
secours montrée une fois ; Silex reformate lui-même la partition d'essai,
chiffrée ; un volume fermé s'ouvre par la phrase ou la clé de secours ;
une coupure après chacune des cinq étapes de l'activation laisse un
volume sain (scénarios `chiffre-coupure-<étape>`). Le bureau est le seul
client des clés ; le service de fichiers a 104 Mio pour Argon2id.
**L'activation du chiffrement est faite pour être essayée sous QEMU et sur la partition d'essai : ne vous y fiez pas pour des données réelles (rien sur matériel réel ; réseau Wi-Fi enregistré relu dès le déverrouillage, mais les phrases Wi-Fi qu'il tient ne sont oubliées qu'au plus 2 s après un verrouillage).**

Silex 0.44.0 adopte Ardoise 0.21.1 (suites de sa relecture de sécurité du
chiffrement) et Galet 0.11.0 (quatre lots d'audit), tient ses dépendances dans le manifeste de Grès 0.5.0
(`dependances.toml`, vérifié par `gres-dependances`) et reprend ce qui casse : **`reseau`
rouvre la carte** quand son pilote meurt et revient (prouvé sur l'hôte
seulement : `quartz-netd` n'a pas de mort sur commande) ; partition
d'essai **absente, refusée ou verrouillée dite à part**, par un bandeau dès
le démarrage quand elle est là mais pas servie ; **clé d'essai** préparée à
part, posée avec une génération de secours et reprise après coupure ;
copies des frères relues contre Git, protocole des blocs comparé,
détenteurs des droits matériels listés ; `reseau` au repos mesuré à
0,07 à 0,15 % d'un cœur sous KVM.

Silex 0.43.0 adopte Basalte 0.33.0, la révision `9d6a8b3` de Quartz (dernière version publiée : 0.34.0), Ardoise 0.21.0, Onyx
0.17.0, Tourmaline 0.8.0 et Jaspe 0.69.0 : **Moniteur** au lanceur, sur
les mesures du noyau (capacité `stats`, au bureau seul) ; **Terminal
branché au journal** du noyau (capacité `log-read`, au bureau seul), en
lecture seule ; **chaque puce à son pilote** : le pilote Wi-Fi ne reçoit
plus que la puce que la table `chip_rights` de l'image nomme ;
**révocation** des certificats jugée par `reseau` sur la liste de
l'autorité d'essai (image d'essai seulement) ; pont des refus d'Ardoise
0.21.0 complet. Le volume n'y était **pas chiffré** (déverrouillage
arrivé avec Jaspe 0.70.0, dans la 0.45.0).

Silex 0.28.x est le **premier bureau dont les fichiers restent** : une
image démarrable (clé USB ou QEMU) faite des projets frères aux révisions
ci-dessous, toutes publiées. La 0.28.0 pose le volume du service de
fichiers sur la partition d'essai `silex-essai` du disque NVMe, seule
partie du disque que Silex peut écrire (Quartz 0.20.0, Ardoise 0.15.0,
Basalte 0.11.0) ; la partition Linux reste lue en lecture seule, comme en
0.27.

## Révisions assemblées et versions publiées

| Projet | Version épinglée | Révision épinglée | Dernière version publiée | Notes |
|---|---|---|---|---|
| Basalte (noyau, `init`) | 0.44.1 | `0426086` | **0.44.1** (`v0.44.1`) | échéances à leur heure, repli cœur par cœur sur le battement de 10 ms ; Quartz, Opale et Ardoise épinglent chacun le leur pour leurs services : bibliothèques seulement, le noyau de l'image est la 0.44.1 |
| Galet (chargeur) | 0.11.2 | `d6d8fb8` | **0.11.2** (`v0.11.2`) | mode du menu tenu jusqu'au noyau ; vu sur une machine réelle |
| Jaspe (bureau, applications) | 0.89.0 | `d91eee5` | **0.89.0** (`v0.89.0`) | fenêtres écrites dans la mémoire prêtée par le moteur de rendu, phrase affichée masquée au premier changement de clavier, touches tenues sans réponse, bureau confié à la carte graphique à la demande, copie qui n'écrase jamais, Terminal réglable, niveaux de maîtrise, aide « ? », un seul verrou |
| Opale (rendu par carte graphique) | 0.14.0 | `c08ea17` | **0.14.0** (`v0.14.0`) | `opaled` construit contre le Quartz qu'Opale épingle ; sous QEMU avec Venus seulement |
| Quartz (pilotes, inventaire, disque, réseau, Wi-Fi, carte graphique) | 0.51.1 | `1a756a6` | **0.51.1** (`v0.51.1`) | mémoire prêtée au moteur de rendu reprise à tout instant, réserve de la carte réemployée ; ni nom de réseau ni adresse entière au journal ; `quartz-iwld` (Intel AX211) : ALIVE, PNVM donné, NVM lue, arrêt propre, sur une vraie carte par le banc de Quartz ; sans carte, il s'arrête ; micrologiciel et PNVM Intel absents de la clé publiée, entrées posées seulement si on les désigne à la construction |
| Ardoise (fichiers, ext4) | 0.22.0 | `9be8124` | **0.22.0** (`v0.22.0`) | ancien secret effacé après un changement de clé, ou dit ; dossiers privés liés au nom de leur client (volumes chiffrés activés depuis cette version), falsifications hors ligne refusées ; ses services prennent `quartz-wire` dans le Quartz qu'elle épingle |
| Tourmaline (réseau, TLS) | 0.14.0 | `8d418e1` | **0.14.0** (`v0.14.0`) | délais et abandon partout, déclassement Wi-Fi refusé, filtre du trafic entrant ; client HTTP, politique et prises réseau non branchés |
| Onyx (cryptographie) | 0.18.0 | `d86354a` | **0.18.0** (`v0.18.0`) | remplace par `[patch]` la 0.16.1 que Tourmaline prend par `git` |
| Nacre (shell, port de brush) | 0.3.0 | `5b6b657` | **0.3.0** (`nacre-v0.3.0`) | binaire publié, pris à son empreinte par `outils/shell.sh`, jamais compilé ici |
| Grès (communs) | 0.7.0 (`gres-gpt`, `gres-crc32`, `gres-pty`, `gres-wipe`) | `bd5691a` | **0.7.0** (`v0.7.0`) | `outils/gres-dependances.sh` construit `gres-dependances` depuis Grès 0.5.2 (`bac927d`) ; une seule révision dans l'assemblage et Ardoise |

Quartz prend aussi Grès (`gres-gpt`, `gres-crc32`), la bibliothèque commune
de Silex, à la révision de `v0.5.0` ; Ardoise à celle de `v0.7.0`.
Hors de l'assemblage, versions publiées au 2026-12-29 : **Pyrite 0.20.1**
(`v0.20.1`, « Une porte qui reprend »), **Géode 0.5.1**
(`v0.5.1`, « Miri dans les temps ») et **Obsidienne 0.2.12** (`v0.2.12`,
« Le verrou »). Dernière version publiée de Silex : **0.62.0** (`v0.62.0`,
« Répéter sans toucher »). La source des révisions épinglées est
[`dependances.toml`](../dependances.toml) ; le `LISEZMOI.md` de chaque clé
redit les révisions de son image.

## Ce qui marche

- **Terminal** (0.41.0, Jaspe 0.67.0 ; journal depuis la 0.43.0) : ouvert
  du lanceur, plusieurs fenêtres, grille JetBrains Mono 80 × 24,
  sélection, copie et collage (presse-papiers des terminaux), historique
  de 2 000 lignes parcouru à la barre, à la molette ou au clavier
  (0.50.0). Depuis la 0.49.0, chaque fenêtre a son shell, deux au
  plus ; sinon elle montre le journal du noyau, en lecture seule, octets
  perdus dits, et la raison.
- **Moniteur** (0.43.0, Jaspe 0.69.0, Basalte 0.33.0) : occupation de
  chaque cœur, interruptions et appels, mémoire débitée aux pilotes et
  aux services, celle du noyau (depuis la 0.49.0), chaque processus vivant par son nom, sa mémoire, son
  quota et ses poignées, mesurés par le noyau une fois par seconde.
  Octets du réseau et du disque, tampons de fichiers et appels par
  processus ne sont mesurés par personne : écrits « non mesuré » (Jaspe
  0.74.0), dit au journal.
- **Quotas** (0.41.0, Ardoise 0.18.0) : bureau 2 Gio et 200 000
  fichiers, `reseau` et `reglagesd` 256 Kio et 32 fichiers chacun, leur
  place gardée ; comptes dits au journal (`fs: quota of …`), gardés sur
  le volume.

- **Réglages** (0.35.0) : niveau de maîtrise (0.50.0), thème, schéma, échelle
  (à confirmer, 0.50.0), souris et Terminal (0.50.0), disposition du clavier,
  horloge et touche Silex, appliqués tout de suite (thème et schéma joués
  par le scénario `reglages`) ; `reglagesd` les garde dans `prive/reglages/.reglages` du
  volume de la partition d'essai quand il répond, en mémoire sinon, et
  Réglages le dit. Le bureau l'appelle directement, comme l'inventaire,
  `reseau` et `arret` (de la 0.35.0 à la 0.38.0, par `aiguillage`).

- **Panneau Réseau** (0.35.0) : `reseau` sert le protocole de
  `jaspe_reseau::wire` sur le gestionnaire de Tourmaline : état et adresse,
  réseaux vus, balayage, connexion, phrase secrète (jamais au journal),
  déconnexion, oubli. Réseaux enregistrés dans `prive/reseau/.reseau` du volume de
  la partition d'essai s'il répond, en mémoire sinon (dit au journal).

- **Réseau, sous QEMU** (0.29.0) : `quartz-netd` sert les trames de la
  carte virtio-net à `reseau`, seul à pouvoir l'appeler ; `reseau` obtient
  son bail du DHCP de l'émulateur et l'écrit au journal. Sans carte, l'un
  et l'autre le disent et le bureau démarre comme avant.

- **Wi-Fi, carte réelle prêtée à QEMU** (0.30.0) : `quartz-wifid` (puce
  RTL8851B) démarre le micrologiciel de Realtek pris dans l'image, et
  `reseau` balaye par lui : mêmes points d'accès que Linux au même moment,
  sauf le plus faible. Depuis la 0.31.0 : association, WPA2-Personnel,
  DHCP, DNS et HTTP vers Internet (Tourmaline 0.4.0 depuis la 0.32.0) ;
  depuis la 0.33.0, `arret` fait éteindre la carte avant la machine ;
  depuis la 0.34.0, IOMMU Intel (Basalte 0.18.0) : la mémoire DMA de la
  carte n'est ouverte qu'à elle, éprouvé sous QEMU (`intel-iommu`) avec la
  carte prêtée ; pas de remappage des interruptions.

- **Démarrage** : menu graphique de Galet, noyau livré (aucun appel de
  développement), `init` qui lance et relance vingt-deux services isolés
  (pilote PS/2, gestionnaire de périphériques, pilote USB xHCI, inventaire,
  pilote NVMe, relais de lecture seule, relais d'écriture, service de
  fichiers sur la partition d'essai, service de fichiers en mémoire,
  bureau, `ext4d`, `racine`, `arret`, le pilote de la carte graphique,
  puis le réseau, les pilotes Wi-Fi Realtek et Intel, `reglagesd` et,
  depuis la 0.48.1, `materiel`, depuis la 0.49.0 `terminald`, depuis la 0.51.0 `rendud`), chacun avec les
  seules capacités qu'il utilise, vérifié service par service sur le
  manifeste (pour les processus de Silex, contre ce que leur code lit).
- **Bureau** : panneau, lanceur (touche Silex), Alt-Tab, fenêtres déplacées,
  redimensionnées, agrandies, réduites et fermées à la souris ou au clavier
  seul ; échelle entière sur les écrans denses ; arrêt de la machine par le
  bouton du panneau ou Silex + Maj + Q.
- **Applications**, intégrées au bureau : Notes (écrire, corriger une ligne,
  ouvrir, enregistrer, question avant de perdre un texte), Fichiers
  (parcourir, créer un dossier ou un fichier, ouvrir un `.txt` dans Notes ; renommer existe mais n'est pas joué par les scénarios ; supprimer l'est par `touches-tenues`),
  Matériel (processeur, écran, disques, clavier et pointeur, PCI nommé, USB,
  micrologiciel, ACPI),
  Réglages (0.35.0), À propos.
- **Entrées** : clavier et souris PS/2 ; clavier et souris USB branchés sur
  les ports du contrôleur. Le bureau dit ce qui manque (« Sans souris »,
  bandeau sans clavier ni souris). Clavier lu en AZERTY.
- **Fichiers qui restent** : le dossier personnel est servi par `ardoised`
  sur la partition d'essai — vierge, elle est formatée ; volume Ardoise,
  monté ; tout le reste, refusé sans une écriture. Chaque changement est
  validé avant d'être dit réussi, et l'arrêt valide encore avant
  d'éteindre. Sans partition d'essai utilisable, un second `ardoised` sert
  un volume **en mémoire** de 8 Mio ; l'explorateur dit lequel il montre.
  Un enregistrement refusé laisse l'ancien texte.
- **Qui peut écrire le disque** : le pilote NVMe est construit avec son
  code d'écriture ; son point d'appel ne va qu'aux deux relais de Quartz.
  Le relais d'écriture n'accorde que la partition de type « Silex — essai »
  `8E0FB31F-…` et d'identifiant `270F876C-…` et refuse tout ce qui en sort ;
  seul `ardoised` l'appelle. Le relais de lecture seule n'envoie aucune
  écriture ; seul `ext4d` l'appelle. Le bureau n'appelle que les services
  de fichiers. Un essai de l'outil d'assemblage le vérifie service par
  service sur le manifeste.
- **Disque, en lecture seule** : `ext4d` d'Ardoise prend la seule partition
  « système de fichiers Linux », la monte sans jamais rejouer son journal,
  et `racine` en écrit la racine au journal du noyau (douze noms au plus).
  Aucune application ne montre encore ce volume.
- **Écran** : mode natif de la dalle quand le micrologiciel le donne (3840 ×
  2400 au plus, jamais plus petit que le mode du micrologiciel), dit en clair
  sous le menu (« Écran : L × H — raison »), choix manuel du mode dans le menu, mode sûr par Échap,
  rapport d'écran dans l'entrée de diagnostic.

## Ce qui est prouvé, et où

| Fait | Sous QEMU (scénario automatique) | Sur matériel réel (un portable, une seule machine) |
|---|---|---|
| Démarrage jusqu'au bureau | oui (`bureau`) | **vu** (clés 0.14.3 et 0.22.0), en 800 × 600 |
| Lanceur, Notes, frappe au clavier PS/2 | oui (`clavier`) | **vu** (clé 0.14.3) |
| Fichiers : dossier et fichier créés | oui (`fichiers`) | **vu** (clé 0.22.0, volume en mémoire) |
| Matériel ouvert, liste qui défile | oui (`materiel`) | **vu** (clé 0.22.0) |
| Matériel : disque, périphériques USB et micrologiciel renseignés (0.48.1) | oui (`materiel-complet`) | **non** : la clé du 24 décembre les disait « Non disponible », la correction n'y a pas été revue |
| Journal sans nom de réseau, phrase ni adresse entière dans les lignes de l'assemblage (0.48.1) | oui (chaque scénario ; `wifi-journal` avec un réseau enregistré) ; balayage et connexion Wi-Fi : essai de l'hôte seulement | pas essayé |
| Volume chiffré d'avant Ardoise 0.21.8 : ouvert, et dit non lié au journal (0.48.3) | oui (`chiffre-non-lie`) | **non** |
| Chiffrement : activation par une phrase, clé de secours, phrase fausse refusée, ouverture | oui (`chiffre`, `chiffre-secours`, `chiffre-ancien-clair`, `chiffre-sans-alea`) | **non** |
| Coupure à chacune des cinq étapes de l'activation : quatre états sains | oui (`chiffre-coupure-alea`, `-superblocs`, `-blocs`, `-construit`, `-active`) | **non** |
| Souris USB | oui (`usb`) | **vu** (clé 0.22.0) |
| Arrêt par le bouton du panneau | oui (`arret`, par le clavier) | **vu** (clé 0.22.0) |
| Mode natif de l'écran, échelles 2 et 3 | oui (passage en 2560 × 1600 ; `grand-ecran` en 3840 × 2160) | **vu** pour le mode natif (25 décembre 2026, Galet 0.11.2 ; les clés d'avant restaient en 800 × 600) |
| Ligne « Écran : … » du menu, mode du micrologiciel jamais réduit, plafond de 3840 × 2400 (Galet 0.8) | en partie : la ligne et le plafond par les captures et `grand-ecran` ; le mode gardé parce que plus grand n'est prouvé que par les essais de Galet sur l'hôte | pas essayé |
| Rapport d'écran, choix manuel du mode | oui (`diagnostic`, `mode-choisi`) | pas de résultat rapporté |
| Mode sûr (Échap) | oui (`mode-sur`) | pas essayé |
| Bureau au clavier seul | oui (`clavier-seul`, `usb-clavier`, `touches-tenues`, `touches-tenues-usb`) | pas essayé |
| Notes enregistre, ancien texte gardé, question avant de perdre | oui (`notes`, `notes-plein`, `notes-question`) | pas essayé |
| Pilote ou service de fichiers mort, relancé | oui (`mort`, `fichiers-mort`) | pas essayé |
| Disque NVMe lu en lecture seule : contrôleur, taille, GPT, partition ext4 montée, racine listée | oui (`disque`) | **non** : pas de résultat rapporté (clés 0.27) |
| Partition d'essai vidée par `wipefs` d'une ancienne zone d'échange prise pour vierge, formatée | oui (`disque` ; essai de l'hôte par `examine` d'Ardoise) | **non** : pas encore essayé (clé 0.28.0) |
| Fichier enregistré, machine éteinte, retrouvé au redémarrage ; volume relu sain sur l'hôte | oui (`fichiers-gardes`) | **non** : pas encore essayé |
| Coupure de courant (QEMU tué en plein enregistrement) : volume sain, fichier entier | oui (`coupure`) | **non** |
| Partition d'essai étrangère (ext4) refusée sans une écriture, volume en mémoire | oui (`partition-etrangere` : image entière identique à l'octet) | — |
| Hors de la partition d'essai, rien d'écrit | oui (chaque scénario à disque : image identique à l'octet hors de la partition) | **non** |
| Machine sans disque NVMe : le bureau démarre, volume en mémoire | oui (les scénarios sans disque ; `bureau` l'exige) | — |
| Bail DHCP, nom résolu, écho TCP de 4 096 octets vers l'hôte | oui (scénario `reseau`, carte virtio-net) | **non** (pas de carte virtio) |
| HTTPS : heure de Silex celle de l'hôte, page lue après la poignée de main TLS 1.3 (jeton de la partie, demande reçue par le serveur), certificat expiré et autre autorité refusés, le serveur recevant l'alerte `certificate_expired` puis `unknown_ca` (0.40.0) | oui (`reseau`, serveurs HTTPS de l'hôte derrière `guestfwd`) ; essais de l'hôte dans le réseau simulé de Tourmaline | **non** |
| Sans carte réseau virtio, `reseau` le dit et finit, le bureau démarre | oui (`bureau` l'exige) | **non** |
| Thème clair et schéma Ardoise choisis dans Réglages, retrouvés au redémarrage ; `prive/reglages/.reglages` relu sur l'hôte | oui (`reglages`, deux démarrages) | **non** |
| Panneau Réseau : connecté par câble, adresse 10.0.2.15/24 ; réglages et réseaux enregistrés en mémoire sans disque, dit au journal | oui (`reseau`) | **non** |
| Dossiers privés : un volume de la 0.35.0 repris (`home/.reseau` et `home/.reglages` passés dans `prive/reseau` et `prive/reglages`, à l'octet, absents de `home`, réglages appliqués) ; le bureau refusé par sept chemins vers `prive/reseau` ; ne liste ni `prive` ni `.reseau` | oui (`prive` ; essai du manifeste : aucun moyen du bureau vers `prive/reseau`) | **non** |
| Wi-Fi depuis le panneau Réseau (liste, phrase secrète, connexion, oubli) | essais de l'hôte seulement (vrai gestionnaire de Tourmaline, faux pilote Wi-Fi) ; le Wi-Fi réel ne se prouve pas en CI | **vu** (24 décembre 2026, puce Realtek : association, WPA2, adresse par DHCP, « Connecté » affiché, réseau gardé ; oubli non essayé) |
| Bureau sur une carte virtio-gpu : image identique au pixel à celle du micrologiciel, curseur matériel posé | oui (`carte`) | **non** (pas de carte virtio) |
| Curseur matériel déplacé sans toucher à l'image ni redonner sa forme | oui (`carte-curseur`) | **non** |
| Définition changée sans redémarrer (2560 × 1600 demandé par VNC, échelle 2) | oui (`carte-taille`) | **non** |
| Pilote de la carte mort : bureau sur le micrologiciel, puis carte reprise après la relance | oui (`carte-mort`) | **non** |
| Bureau dessiné par la carte (Opale, 0.51.0) : la même image que le processeur, à deux niveaux de couleur près sur 256, l'ombre en plus | oui (`opale`, avec Venus) | **non** (aucune carte gérée) |
| Verrouiller pendant que la carte dessine : l'oubli est demandé avant de présenter l'écran verrouillé, dessiné par le processeur, et confirmé ensuite ; vingt fois de suite en 3840 × 2160, toujours accéléré ensuite | oui (`opale-verrou`, `opale-verrous-4k`) | **non** |
| Vingt fenêtres ouvertes puis fermées, dans la même séance, sans aucun oubli ; une fenêtre fermée en plein remplissage : tout est oublié, le bureau vit, la carte dessine de nouveau | oui (`opale-fenetres`, `opale-fenetres-4k`, `opale-ferme-4k`) | **non** |
| Fenêtre écrite dans la mémoire prêtée par le moteur : au verrouillage, tout est rendu avant l'écran verrouillé ; nouvelle clé de secours, de la demande de phrase à la clé montrée : rien n'est prêté. Les autres demandes de phrase, le champ Wi-Fi et les aperçus ne sont pas joués (dette S-SECRET) | oui (`opale-partage`, `opale-partage-4k`, `opale-verrou`, `opale-verrous-4k`, `opale-secret`) | **non** |
| Moteur tué pendant qu'une fenêtre partagée défile, ou mémoire (du bureau, à la place de celle du moteur) reprise juste avant une écriture : le bureau vit et continue sans elle | oui (`opale-mort-partage`, `opale-reprise`) | **non** |
| Moteur mort en pleine séance : le processeur reprend, rien ne reste figé ; moteur menteur, ou qui cesse de lire : condamné cinq secondes après la demande d'oubli, tué, jamais relancé | oui (`opale-mort`, `opale-menteur`, `opale-muet`) | **non** |
| Sans carte graphique virtio, le pilote le dit, le bureau reste sur le micrologiciel | oui (`bureau` l'exige) | tout démarrage réel le montre (aucune carte gérée) |
| Chaque service n'a que ce qu'il utilise ; chaque processus de Silex lit ses poignées par leur capacité, à l'indice que Basalte donne | essais du manifeste (`cargo xtask`) ; tous les scénarios (le bureau tient seize capacités depuis la 0.51.0) | — (même image) |
| Verrouiller ferme les shells ouverts (0.49.0), une commande en cours comprise ; un shell neuf demandé à l'ouverture si le sien vivait encore, dans une fenêtre identique au point près à une neuve, sans historique (0.50.0) | oui (`verrouiller`, `defilement`) | pas essayé |
| Terminal défile : le début d'une sortie plus longue que la fenêtre retrouvé au point près, puis le bas (0.50.0) | oui (`defilement`, au clavier) ; molette et barre : essais de Jaspe | pas essayé |
| Deux Terminal agrandis et pleins d'accents à 3840 × 2160, échelle 1 : le bureau reste sous son quota ; d'autres fenêtres agrandies, l'une est refusée, le bureau continue (0.50.0) | oui (`terminal-memoire`) | pas essayé |
| Copier un dossier pendant qu'un shell écrit au même endroit : rien n'est écrasé, la copie prend le nom suivant ; manquée, elle reste dans « copie incomplète 0 » et Fichiers le dit (0.50.0) | oui (`copie-concurrente`, image d'essai où le bureau fait une pause après chaque objet : sans elle, le shell n'avance pas pendant une copie) | pas essayé |
| Taille du texte du Terminal et niveau de maîtrise réglés, retrouvés au redémarrage ; aide ouverte et fermée ; `help` liste les commandes (0.50.0) | oui (`terminal-reglages`) ; les six autres réglages du Terminal : essai de l'hôte | pas essayé |
| Verrouiller pendant qu'une clé de secours est refaite : l'écran répond avant la clé, le volume se ferme, la clé neuve est montrée après la phrase (0.50.0) | oui (`verrouiller`) ; service muet, noyau qui refuse de tuer un shell : essais de l'hôte | pas essayé |
| Clé de secours neuve pas encore notée : jamais à l'écran bureau verrouillé, ramenée par la phrase, après une rotation ou une première protection ; éteindre prévient qu'elle sera perdue (0.50.0) | oui (`cle-montree`, `cle-premiere`, `cle-arret`) | pas essayé |
| Vitesse du pointeur retrouvée au redémarrage (0.50.0) | oui (`reglages`) ; les cinq autres réglages de la souris et l'échelle : essai de l'hôte | pas essayé |
| `terminald` muet : attendu 5 s à l'ouverture, 1 s ensuite, dit dans la fenêtre (0.49.0) | essais de l'hôte seulement | pas essayé |
| Changement de clé non confirmé, réponse perdue, ou ancien secret resté sur le disque : bandeau, clé de secours neuve toujours montrée (0.49.0) | essais de l'hôte ; aucun scénario ne fait refuser le disque | pas essayé |
| Terminal lance un shell : commande tapée et réponse lue à l'écran, tube entre commandes intégrées, rappel, `^C` sur une ligne et sur une boucle sans fin (le bureau reste vivant), fichier écrit relu sur le disque, `ls`, `cat`, `mkdir`, `touch`, `rm`, `rmdir` et le refus d'un chemin en `..` (0.63.0), troisième fenêtre en repli, fenêtre fermée en pleine sortie sans fin, qui rend sa place | oui (`shell`) ; protocole et sessions par les essais de l'hôte | pas essayé |
| Terminal sans shell, ouvert du lanceur sur le journal du noyau : une touche ne change rien, les lignes neuves (pilote PS/2 tué puis relancé) paraissent dans la fenêtre seule | oui (`terminal-journal`) ; relecture, octets perdus et refus par les essais de l'hôte de `silex_pilotes::journal` | pas essayé |
| Moniteur ouvert du lanceur : la fenêtre change, trois mesures du noyau dont le compte des appels croît, les services attendus dans la liste des processus | oui (`moniteur`) ; lecture des pages de `stats` par les essais de l'hôte de `silex_pilotes::mesures` | pas essayé |
| `stats` et `log-read` au bureau seul | essais du manifeste, sur les quatre manifestes | — (même image) |
| Certificat révoqué par la liste de l'autorité d'essai refusé, le serveur recevant `certificate_revoked` ; le valable accepté avec la liste | oui (`revocation`, `reseau`) ; essais de l'hôte dans le réseau simulé de Tourmaline | **non** |
| Fichiers Intel d'essai dans l'image d'essai : le pilote les reçoit par `boot-entry:iwl_ucode` et `boot-entry:iwl_pnvm`, les lit (PNVM en morceaux, micrologiciel de version 89), puis, sans carte, s'arrête ; image livrée sans eux | oui (`wifi-intel-essai`, `wifi-intel-absente`) ; essais de l'hôte (droits par manifeste) | **non** (vraie carte : banc de Quartz seulement) |
| Liste tronquée : rien n'est cru, la sonde HTTPS échoue en le disant, aucun serveur HTTPS appelé ; liste absente : `reseau` non lancé (sans liste, rien cru : hôte seulement) ; liste de près de 128 Kio prise et jugée dans le tas de `reseau` | oui (`revocation-tronquee`, `revocation-absente`, `revocation-grande`, `revocation-trop-grande`) ; essais de l'hôte (liste vide aussi) | **non** |
| Politique stricte : liste bien formée d'une autre autorité prise, la page et le révoqué refusés (`RevocationUnknown`, `unknown_ca` vue par le serveur) | oui (`revocation-etrangere`) ; essai de l'hôte | **non** |
| Table des droits par puce lue, un contrôleur « autre » d'un autre fabricant (leurre `rocker`) confié à personne | oui (`puces`) ; essais de l'image (table ASCII, un droit) | **non** (aucune carte Wi-Fi essayée) |
| `reseau` rouvre la carte après la mort de son pilote ; deuxième bail | essais de l'hôte (pilote simulé) ; **pas de scénario** | non |
| Partition d'essai refusée dite par un bandeau dès la première image ; sans disque, aucun bandeau | oui (`partition-etrangere`, `bureau`) | non |
| `reseau` au repos sous 5 % d'un cœur (0,07 à 0,15 % mesurés sous KVM) | oui (`reseau-repos`) | non |
| Un compte par client du service de fichiers, place des dossiers privés gardée, volume d'avant repris dans les comptes | oui (`prive` exige les lignes `fs: quota of …` des deux volumes) ; remplissage par un client, essais d'Ardoise 0.18.0 | **non** |
| Copier-coller refusé par un quota épuisé : la phrase du quota à l'écran, rien ne reste de la copie, l'explorateur répond | oui (`copie-quota`, 1360 × 768 et 2560 × 1600 ; le vrai quota d'Ardoise est joué par un essai de l'hôte) | **non** |
| Le pilote Wi-Fi ne lit que son entrée ; chaque pilote tient sa classe PCI exacte | essais du manifeste ; `bureau` exige la longueur exacte du micrologiciel au journal, `usb`, `disque`, `reseau` et `carte` leur ligne `given to class …` | **non** (aucune carte Wi-Fi essayée) |
| Sans contrôleur PS/2, sans clavier ni souris | oui (`sans-ps2`) | pas essayé |
| Redémarrage, branchement USB à chaud, concentrateur, pavé tactile | non | pas essayé (le pavé tactile n'est pas pris en charge) |

Depuis la 0.45.0, une version est dite prête après une porte courte :
essais de l'hôte, clippy, et les scénarios sous KVM en
1360 × 768, puis la clé fabriquée dans un arbre git neuf
(`outils/cle-arbre-propre.sh`, depuis la 0.45.1 : la clé de la 0.45.0 ne
se fabriquait pas sans scénario joué avant). En ligne, la CI rejoue la
porte du code, la clé sans trace d'essai avant les scénarios, les
scénarios sans KVM et la clé après eux ; depuis la 0.61.0, `terminal-memoire` se joue dans un
travail à part, que la clé n'attend pas ; la seconde résolution et le reste passent la
nuit, sur une seconde machine, sans bloquer.

Entre la 0.22.0 et le 24 décembre 2026, aucune clé n'a de résultat rapporté
sur matériel réel. Ce jour-là, une clé de la 0.48.0 avec les briques les
plus récentes a donné : bureau (en 800 × 600), souris et clavier, Wi-Fi
jusqu'à l'adresse, Moniteur, réseau gardé sur la partition d'essai.
Basalte 0.11.0 lit le point d'entrée SMBIOS que Galet transmet et en garde
une copie (lignes `smbios:`), remise depuis la 0.48.1 à `materiel` seul.

Ce qui n'est pas prouvé du disque : un vrai contrôleur NVMe (QEMU n'en émule
qu'un, qui ne ment pas) ; qu'un vrai disque garde ce que le relais lui fait
vider (`Flush`) — QEMU ne le laisse pas voir, et tuer QEMU n'imite pas ce
qu'un cache de disque perd à une vraie coupure ; un vrai volume ext4 de
système (fonctionnalités d'un `mke2fs` d'une autre version, grande taille,
beaucoup de fichiers) ; une partition d'essai de 1 Gio (les scénarios en
ont une de 16 Mio) ; des restes quelconques qui ressembleraient à l'une
des signatures de deux octets qu'Ardoise reconnaît (la partition serait
refusée, jamais écrite) ; des secteurs de 4 096 octets (refusés par
`ext4d`).

## Limites connues

- Revue de sécurité de l'assemblage
  ([`audit/2026-12-19-assemblage.md`](audit/2026-12-19-assemblage.md)),
  limites L1 à L9 : la fenêtre de l'image de la carte, les secrets au
  repos, l'identité unique du bureau et l'absence d'IOMMU restent (L5, L7,
  L8, L9). Levées : le quota par client (L6, 0.41.0), `boot-image` (L1),
  la classe PCI partagée (L3) et l'inventaire à racines (L4), en 0.42.0 ;
  l'appel sans échéance (L2) en 0.43.0 : un pilote Wi-Fi bloqué retarde
  l'arrêt de 2 s au plus, et le bureau n'attend `arret` que 5 s.
- Le shell de Terminal n'a que ses commandes intégrées : aucun programme externe, pas de `-r`,
  `cp` et `mv` ne remplacent rien, `touch` d'un fichier qui existe échoue. Il partage les
  fichiers du bureau sans confirmation, et `rm` supprime sans corbeille ; verrouiller le volume le ferme et perd la commande en cours ; pas de presse-papiers du système. Le journal qu'il montre porte ce que les
  services y écrivent. Depuis la 0.48.1, les services de l'assemblage n'y
  mettent ni nom de réseau ni adresse entière ; les pilotes de Quartz
  (`quartz-wifid`, `quartz-netd`) non plus depuis la 0.48.3 (Quartz 0.39.2).
- `materiel` tient `endpoint:disk`, qui permet de lire tout le disque,
  pour n'en lire que la description : dette, 0.51.0 visée (Quartz n'a pas encore le droit « décrire »).
- Moniteur : réseau, disque, tampons de fichiers et
  appels par processus ne sont pas mesurés ; l'écran l'écrit.
- Volume chiffré activé avant Ardoise 0.21.8 (Silex 0.48.2 et avant) :
  ses dossiers privés ne sont liés à aucun service ; qui écrit le disque
  éteint peut encore les échanger. `ardoised` le dit au journal, le bureau
  ne le montre pas encore. Remède : reformater, avec une phrase nouvelle.
- Aléa de TLS : `rdrand` seul, toléré pour la sonde d'essai, non
  conforme ; à remplacer avant tout client HTTPS dans l'image livrée.
- Révocation : seule la liste de l'autorité d'essai, dans l'image
  d'essai, jugée sous la politique stricte (un certificat qu'aucune liste
  ne couvre est refusé) ; aucune liste publique téléchargée ; l'image
  livrée n'a aucun client HTTPS et ne juge aucune révocation. Limites de
  Tourmaline 0.9.0 reprises : une racine sans `cRLSign`, un nom
  d'émetteur codé autrement que dans sa liste, les listes découpées ;
  rien de cela n'est essayé par l'assemblage.
- Chiffrement : L'activation du chiffrement est faite pour être essayée sous QEMU et sur la partition d'essai : ne vous y fiez pas pour des données réelles. Le réseau Wi-Fi enregistré est relu dès le déverrouillage, comme les réglages (depuis la 0.46.0) ; au verrouillage, `reseau` oublie ses phrases au plus 2 s après, et une connexion en cours reste. Le délai entre essais de phrase est compté par le bureau, en mémoire : il repart de zéro au redémarrage ; un essai coûte en plus environ 0,5 s d'Argon2id (0,4 à 0,6 s sous QEMU/KVM, scénario `chiffre`), pendant lesquels le bureau ne répond pas. Un état des clés illisible n'est jamais traité comme ouvert ni ne fait demander de phrase ; le bureau le relit de lui-même (quatre fois par seconde depuis la 0.48.3) et le bandeau s'efface quand la relecture réussit, mais la note de l'explorateur reste celle du démarrage. Le dialogue se rouvre à chaque démarrage tant que le volume est en clair ; `rdrand` est la seule source d'aléa ; une mémoire flash peut garder d'anciens blocs en clair ; rien n'est essayé sur la partition d'un vrai disque. « Verrouiller maintenant » n'est pas un verrouillage d'écran : les autres fenêtres restent affichées ; Fichiers et Notes se vident (Jaspe 0.73.0, adoptée en 0.48.3 ; essayé par Jaspe sur l'hôte, pas jugé à l'écran sous QEMU), et un texte modifié de Notes reste en mémoire sans être montré ; `reglagesd` revient aux valeurs du schéma et `reseau` oublie les phrases Wi-Fi qu'il tient, jusqu'à la phrase (réglages relus ; réseaux, non). Changer la phrase et obtenir une nouvelle clé de secours sont essayés sur l'hôte (service des clés contre le vrai serveur d'Ardoise), pas par un scénario ; le verrouillage a son scénario (`verrouiller`).
- Micrologiciels : seulement par option explicite (`--micrologiciel-intel`, refusée par `cle` ; `--micrologiciel-realtek`) ; sans option, la clé n'a ni micrologiciel Intel ni, depuis la 0.48.0, Realtek ; avec `--micrologiciel-realtek`, sa licence est exigée et copiée sur la clé avec `MICROLOGICIELS.txt` ; la clé de la CI n'en a aucun (contrôlé). Le micrologiciel Realtek est vérifié par l'analyse du pilote, mais jamais chargé sur une carte par l'assemblage. Wi-Fi Intel : le micrologiciel et le PNVM d'Intel ne sont pas dans l'image publiée (entrées `iwl_ucode` et `iwl_pnvm` absentes, droits non donnés, contrôlé par `cargo xtask cle`) ; sans carte, `quartz-iwld` le dit et s'arrête. Avec eux, la carte est initialisée puis rendue (ALIVE, PNVM, NVM, adresse), sans balayage, association ni émission : prouvé par le banc VFIO de Quartz le 24 décembre (images de `3ba6882`), pas par l'assemblage, qui n'a jamais touché la carte ; sous QEMU, l'assemblage ne prouve que la remise et la lecture des fichiers d'essai, sans carte (`wifi-intel-essai`). Quota de 512 Kio : 428 Kio au minimum sans carte et 436 Kio avec les deux fichiers (mesures de Quartz 0.39.0, mêmes sources que la 0.39.1 ; l'assemblage n'a pas remesuré), 512 Kio suffisants sur la vraie carte.
- Reprise du réseau après la mort du pilote : prouvée sur l'hôte
  seulement (pilote simulé, deuxième bail) ; aucun scénario ne tue
  `quartz-netd` en cours de connexion (pas de mort sur commande chez
  Quartz). Le Wi-Fi rouvert repart d'une association neuve.
- `reseau` se réveille 200 fois par seconde (étape de 5 ms), au repos
  0,07 à 0,15 % d'un cœur sous KVM ; l'effet sur le sommeil d'un vrai processeur
  n'est pas mesuré.
- Coupure de courant : la clé et le volume ne sont éprouvés que sur des
  images de fichiers ; aucun essai sur un disque physique.
- Les copies imbriquées des frères (le Basalte de Quartz et d'Ardoise, le
  Quartz d'Ardoise) ne sont pas relues contre Git, seulement les sept
  copies de premier rang.

- Les fichiers ne restent que sur la partition d'essai `silex-essai` (type
  et identifiant fixés par Quartz) ; ailleurs, volume en mémoire, perdu à
  l'arrêt. Une partition d'essai qui porte autre chose est refusée, jamais
  reformatée : il faut la vider soi-même.
- Le relais de lecture seule tient le point d'appel d'un pilote qui sait
  écrire : qu'il n'envoie aucune écriture est dit et essayé par Quartz, pas
  garanti par le manifeste.
- La partition Linux n'est lue que par `ext4d` et ne se voit qu'au journal
  du noyau (lignes `nvme:`, `disk:`, `ext4:`, `racine:`) : ni Fichiers ni
  Matériel, qui ne dit que le modèle et la taille du disque, ne la montrent. Une seule partition Linux est admise ; NVMe
  seulement (ni SATA, ni USB), espace de noms 1, secteurs de 512 octets.
  Sans disque NVMe, `ext4d` annonce six fois `FAILED no disk` puis
  abandonne, et `ardoised` `FAILED no partition granted` : attendu.
- Notes n'est pas un éditeur à plusieurs lignes ; l'explorateur ne tait pas
  un brouillon `nom.~sfs` laissé par un service mort en plein enregistrement.
- USB : claviers et souris ordinaires sur les ports du contrôleur ; ni
  concentrateur, ni pavé tactile, ni tablette. IOMMU Intel seulement
  (0.34.0) ; ailleurs, aucune.
- Clavier AZERTY seulement ; pas d'heure affichée ; pas de redémarrage
  demandé par le bureau.
- Les applications sont dans le processus du bureau : pas encore un
  processus par application.
- Un seul cœur ordonnancé ; 496 Mio de mémoire au moins, 624 pour un shell,
  672 pour que la carte graphique puisse dessiner.
- Dessin par la carte graphique : sous QEMU avec Venus seulement, aucune carte
  réelle. L'ombre manque tant que de grandes surfaces sont recopiées : en
  1360 × 768, moins de 0,1 s après le lanceur ; en 3840 × 2160, moins de 0,4 s,
  plus s'il s'ouvre et se ferme sans cesse. En 3840 × 2160, la carte est plus lente
  que le processeur. Une image isolée y dépasse encore parfois son délai de
  200 ms, le pilote mettant 0,3 s à la montrer : le processeur la dessine, la carte
  est réessayée après une seconde ou plus (dette D-4K-IMAGE).
- Échéances fines du noyau : jamais essayées hors de QEMU. Le journal de démarrage
  dit si les cœurs les ont prises (`timer: fine deadlines: …`).
- Ce dessin allumé, verrouiller peut tarder à se voir : une commande que le moteur
  laisse inachevée retient le pilote de la carte une dizaine de secondes, plus sa
  relance s'il doit s'arrêter, sans borne garantie, l'image d'avant restant à
  l'écran. La fermeture du volume est demandée, les shells coupés et les fenêtres
  vidées dès que le bureau lit Silex + L, avant tout appel à la carte ; elle se fait
  à part et peut échouer : un bandeau le dit et elle est redemandée, mais seulement
  une fois le bureau revenu si la carte le retient. Déjà retenu quand la touche est
  tapée, il ne la lit qu'après, et elle peut être perdue (dettes D-VERROU-ECRAN et J-BOUCLE).
- Un appel au moteur demande 5 ms ; sans réponse, il rend la main en 5 ms le plus
  souvent, 13,1 au pire hors appels de plus de 20 ms (dette D-BANDE), 5 à 23 sur un
  cœur sans échéances fines. En 3840 × 2160 sous QEMU avec relecture, 27 appels ont
  été plus lents, jusqu'à 268 ms sans réponse et 295 avec : 3 arrêts observés depuis
  l'hôte (QEMU calcule, l'invité ne tourne pas) ; les 24 autres appels lents
  ressemblent mais n'ont pas été observés ; cause non établie (dette D-APPEL-LENT).
  Sur la candidate 0.53.0 (`e487c2a`), 2 passages, 9 appels de plus de 20 ms : 295 ms au pire sans réponse,
  348 avec.
  Estimations hors de ces appels lents, jamais des garanties,
  l'appel au pilote non compté : 27 ms pour un verrouillage, 42 pour un tour
  ordinaire du bureau, 55 si un doute y est découvert.
- Un moteur de rendu compromis peut imiter la demande de phrase et l'indicateur
  « Système » : Silex + L d'abord, dont l'écran est dessiné par le processeur.
- Le tas du bureau est de 232 Mio : à 3840 × 2160, chaque fenêtre agrandie en
  prend 32 ; celle qui n'y tient plus est refusée, et le panneau dit
  « Mémoire pleine ».
- Pendant une demande aux clés, fichiers, réglages et réseau ne sont attendus
  que 50 ms par échange, souvent sans réponse : `ardoised` ne sert qu'une
  demande à la fois.
- Le shell lit la largeur de la fenêtre une fois par ligne (nacre).
- Le chargeur n'est pas signé : Secure Boot doit être désactivé.
- Ni comptes, ni bibliothèque standard livrée, ni compilateur, ni
  installation d'applications.
- Réseau : IPv4, un client TCP, des noms résolus et TLS 1.3 (0.38.0),
  mais aucune application ne s'en sert : seule la sonde de l'image d'essai
  mène HTTPS, contre la racine d'essai ; l'image livrée ne porte aucune
  racine publique. Sans `rdrand`, pas de TLS. Le panneau Réseau n'est prouvé sous
  QEMU que sur virtio-net ; le Wi-Fi n'y a été mené que par les essais de
  l'hôte.
- Les phrases Wi-Fi enregistrées (`prive/reseau/.reseau`) sont à l'abri
  des autres services (dossier privé, 0.36.0), pas du disque : en clair au
  repos, lisibles par `ardoised` et par qui lit la partition ; chiffrement
  à venir avec Obsidienne et Onyx. La table des clients d'Ardoise suit le
  manifeste à la construction ; la place gardée des dossiers privés
  (Ardoise 0.18.0) n'est pas écrite sur le volume, elle est redite à
  chaque démarrage depuis la table.

## Prochaine étape : les fichiers sur le portable

D'abord, voir sur le portable de l'utilisateur ce que cette clé fait de la
partition d'essai (la notice de la clé dit quoi faire et photographier :
créer un fichier, éteindre, redémarrer, le retrouver), et la lecture de
la partition Linux. Ensuite : montrer le volume lu dans Fichiers (en
lecture seule).

## Construire sur une machine neuve

Linux x86_64, `git`, `rustup`, QEMU (`qemu-system-x86_64`) et OVMF,
e2fsprogs (`mke2fs`, `e2fsck` : les disques des scénarios), Python
3.11 ou plus. Les huit dépôts côte à côte :

```sh
for p in silex basalte galet jaspe quartz ardoise tourmaline onyx; do
  git clone https://github.com/silex-forge/$p.git
done
cd silex
outils/freres.sh                                              # copies aux révisions épinglées, dans freres/
cargo fetch --locked --manifest-path freres/basalte/Cargo.toml  # dépendances (en ligne) : Basalte,
cargo fetch --locked --manifest-path freres/galet/Cargo.toml  # Galet,
cargo fetch --locked --manifest-path freres/quartz/services/Cargo.toml   # les services de Quartz,
cargo fetch --locked --manifest-path freres/ardoise/services/Cargo.toml  # ceux d'Ardoise,
cargo fetch --locked                                          # et l'assemblage (Grès, smoltcp, rustls, Onyx)
cargo xtask run                                               # construit tout, lance QEMU dans une fenêtre
cargo xtask test                                              # les scénarios (--tcg sans KVM ; --sauts-admis
                                              # si l'hôte ne peut pas jouer ceux de la carte)
cargo xtask cle --out <dossier>                               # la clé d'essai et son LISEZMOI.md
```

`rustup` installe seul la chaîne de `rust-toolchain.toml` (Rust 1.96.0,
cibles nue et UEFI). Tout le reste se construit hors ligne ; rien n'est
écrit dans les dépôts frères. Sans `/dev/kvm`, l'émulation pure est prise
d'elle-même (plus lente) ; `--tcg` la force.
