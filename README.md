# Silex

Silex est un système d'exploitation écrit de zéro en Rust, pour x86_64,
démarré par UEFI : un micro-noyau à capacités où chaque pilote, service
et application est un processus isolé qui ne peut agir que sur ce qu'on
lui a explicitement confié. Quand deux exigences s'opposent, l'ordre
tranche : sécurité, performance, légèreté, qualité, stabilité, beauté.

**État : 0.63.0 — le premier bureau, dont les fichiers et les réglages restent et peuvent être chiffrés sous une phrase secrète (activation au bureau, clé de secours, à essayer sous QEMU seulement), un premier réseau, le Wi-Fi, l'affichage par une carte graphique virtio-gpu, qui peut aussi dessiner le bureau (Opale, sous QEMU avec Venus, éteint au départ), le HTTPS avec révocation stricte (image d'essai seulement : l'image livrée n'a aucun client HTTPS et ne juge aucune révocation), le Moniteur et un Terminal qui lance un shell ; `reseau` rouvre la carte quand son pilote meurt (prouvé sur l'hôte seulement) ; une partition d'essai refusée est dite par un bandeau dès le démarrage : une image démarrable (clé USB ou QEMU) qui assemble Galet 0.11.2, Basalte 0.44.1, Jaspe 0.89.0, Quartz 0.51.1, Opale 0.14.0, Tourmaline 0.14.0, Onyx 0.18.0 et Ardoise 0.22.0, et porte le shell nacre 0.3.0 ; Moniteur, au lanceur, montre les mesures du noyau (processeur, mémoire, dont celle du noyau, processus par nom ; disque et réseau, que personne ne mesure encore, écrits « non mesuré ») ; Terminal lance un shell compatible bash (nacre, port de brush), ses commandes intégrées, dont `ls`, `cat`, `cp` et `rm`, et des scripts, qui ne reçoit que son terminal et les fichiers partagés ; sans shell, il montre le journal du noyau en lecture seule et dit pourquoi ; seul le bureau tient `stats` et `log-read` ; le pilote Wi-Fi ne reçoit plus que la puce que la table `chip_rights` nomme ; `reseau` juge la révocation par la liste de l'autorité d'essai (image d'essai seulement), sous la politique stricte depuis la 0.47.0 : un certificat qu'aucune liste ne couvre est refusé, et une liste refusée, trop grosse ou absente ne laisse rien croire ; le volume de la partition d'essai se chiffre à la demande, au bureau (phrase changée, nouvelle clé de secours, verrouillage à la demande et délai croissant après une phrase fausse depuis la 0.46.0), et une coupure à chacune des cinq étapes de l'activation laisse un volume sain ; chaque client du service de fichiers a son quota, et la place des dossiers privés de `reseau` et `reglagesd` est gardée ; `reseau` ne reçoit plus que l'entrée `reseau-wifi` de l'image de démarrage et le pilote Wi-Fi que l'entrée de son micrologiciel (plus aucun service ne tient `boot-image`) ; chaque pilote ne tient que sa classe PCI exacte ; le bureau appelle lui-même chaque service, sans aiguillage, chaque poignée lue par sa capacité ; sous QEMU, `reseau` mène TLS 1.3 (Tourmaline, cryptographie d'Onyx) vers un serveur de l'hôte, lit sa page et refuse, par l'alerte TLS qui convient, un certificat expiré ou d'une autre autorité ; sur une carte virtio-gpu (QEMU), le bureau compose sur le processeur et présente dans l'image de la carte, curseur matériel, définition suivie sans redémarrer, retour au tampon du micrologiciel si le pilote meurt ; Réglages, au lanceur, garde thème et schéma dans le volume de la partition d'essai (service `reglagesd`) et son panneau Réseau montre l'état et l'adresse servis par `reseau` ; chaque service a son dossier privé, que le bureau n'atteint pas ; avec la carte Wi-Fi réelle (RTL8851BE) prêtée à QEMU, `reseau` balaye, s'associe, mène WPA2 et atteint Internet (DHCP, DNS, HTTP) par le pilote Wi-Fi de Quartz ; sous QEMU, le gestionnaire de réseau `reseau` (Tourmaline) obtient une adresse par DHCP sur la carte virtio-net de Quartz, résout un nom et échange en TCP avec l'hôte ; l'explorateur et Notes écrivent dans un volume d'Ardoise posé sur la partition d'essai `silex-essai` du disque NVMe, seule partie du disque que Silex peut écrire (relais d'écriture de Quartz borné à cette partition), et retrouvent leurs fichiers après l'arrêt ; la partition Linux reste lue en lecture seule ; sans partition d'essai, volume en mémoire — tout cela sous QEMU seulement ; bureau, Fichiers, Matériel, souris USB et arrêt vus sur une machine réelle (un portable, clé 0.22.0), puis le Wi-Fi jusqu'à l'adresse sur ce même portable (24 décembre 2026, clé 0.48.0 aux briques les plus récentes) et la résolution native de l'écran (25 décembre 2026, Galet 0.11.2) ; le reste prouvé sous QEMU par quatre-vingt-six scénarios.** Ce qui marche, où c'est prouvé, les limites et la
prochaine étape tiennent en une page : [`docs/etat.md`](docs/etat.md). Ce dépôt ne porte, comme code,
que l'assemblage (`systeme/`). Le système est découpé, depuis le 2026-12-09, en projets frères
à noms de pierres, chacun avec son dépôt ; Silex est le projet qui les
**assemble** : conception d'ensemble, feuille de route, étapes qui n'ont
pas encore de projet à elles (intégration des fichiers et du terminal,
côté système du bureau, réseau), manuel du système, et plus tard la
construction d'une image complète à partir des autres.

Site du projet : https://silex-forge.github.io/ (organisation
https://github.com/silex-forge).

## Les projets, et le terminal

| Projet | Rôle | Dépôt | État (versions publiées au 2026-12-27 ; révisions assemblées dans [`dependances.toml`](dependances.toml) et la [table des révisions](#révisions-assemblées)) |
|---|---|---|---|
| **Silex** (Système) | L'assemblage : conception d'ensemble, feuille de route, intégration (`systeme/` : processus du bureau, jonctions, manifeste, banc, clé d'essai), manuel du système | [`silex-forge/silex`](https://github.com/silex-forge/silex) (ce dépôt) | Dernière version publiée : **0.62.0** (`v0.62.0`, « Répéter sans toucher ») ; version documentaire en tête de ce README ; 0.48.1 et 0.48.2 poussées sans étiquette ; bureau démarrable, 86 scénarios sous QEMU en 0.55.0, plus 7 mesures de fluidité à la demande (ceux de la carte qui dessine, sautés là où `virgl_render_server` manque), clé d'essai jointe à chaque version publiée. Voir [`docs/etat.md`](docs/etat.md). |
| **Basalte** (Kernel) | Le noyau (étape 1) : mémoire, ordonnancement, messages, capacités ; `init` ; protocole de démarrage ; banc de test QEMU | [`silex-forge/basalte`](https://github.com/silex-forge/basalte) | Publiée et épinglée en **0.44.1** (`v0.44.1`, `0426086` : échéances servies à leur heure, et non plus au battement de 10 ms, là où le processeur le permet) : noyau livré sans appel de développement, `init` qui lance et relance les services d'un manifeste, capacités par service, journal de service, statistiques et lecture du journal (pour le seul bureau), IOMMU Intel ; un seul cœur ordonnancé. Jalons : voir son README. |
| **Galet** (Amorceur) | Le chargeur de démarrage UEFI : menu, chaînage vers les autres systèmes, chargement de Basalte | [`silex-forge/galet`](https://github.com/silex-forge/galet) | Publiée et épinglée en **0.11.2** (`v0.11.2`, `d6d8fb8`, « Le mode du menu va jusqu'au noyau » : plus d'appel à la console du micrologiciel après le menu graphique, mode relu et reposé ; résolution native vue sur une machine réelle le 25 décembre 2026) : menu graphique dessiné par Jaspe, repli en texte, mode natif de la dalle, rapport d'écran, mode sûr par Échap, journal préservé dans `\silex\dmesg.log`, quatre lots de l'audit clos. |
| **Jaspe** (Interface) | La boîte à outils graphique, rendue sur le processeur, le bureau et ses applications intégrées, et le système de design (charte, jetons, polices, icônes, logos) | [`silex-forge/jaspe`](https://github.com/silex-forge/jaspe) | Publiée et épinglée en **0.89.0** (`v0.89.0`, `d91eee5` : les fenêtres se peignent dans la mémoire que prête le moteur de rendu) : bureau (panneau, lanceur, Alt-Tab, fenêtres au clavier seul, échelle entière), applications Notes, À propos, Fichiers, Matériel, Réglages, Terminal et Moniteur derrière des traits étroits ; crates pures (`no_std` + `alloc`, sans `unsafe` hors `jaspe-wipe` et `jaspe-lent`). Affiché sur Silex par le processus `bureau`. |
| **Quartz** (Pilotes) | Les **pilotes en espace utilisateur** (étape 2) : logique pure derrière un trait étroit, un processus confiné par pilote | [`silex-forge/quartz`](https://github.com/silex-forge/quartz) | Publiée et épinglée en **0.51.1** (`v0.51.1`, `1a756a6`) dans l'assemblage : PS/2, xHCI, NVMe (écriture bornée à la partition d'essai), virtio-net, carte graphique virtio, Wi-Fi RTL8851B, service de la carte Wi-Fi Intel AX211 `quartz-iwld` (avec le micrologiciel et le PNVM d'Intel, qu'on ne joint qu'à une image construite soi-même, il initialise la carte puis s'arrête, ni balayage ni connexion, prouvé sur une vraie carte par le banc de Quartz ; la clé publiée n'en porte pas ; sans carte, il le dit et s'arrête), gestionnaire de périphériques seul à tenir les racines du matériel, droits par classe PCI exacte et par puce, inventaire ; `quartz-igdd` lit l'état d'une carte graphique Intel intégrée et joue la reprise de l'écran à blanc, sans y écrire, dans une image d'essai seulement. |
| **Opale** (Rendu) | Le rendu par carte graphique : moteur de scène, nuanceurs SPIR-V, dialecte Venus de Vulkan ; le processus `opaled` | [`silex-forge/opale`](https://github.com/silex-forge/opale) | Publiée et épinglée en **0.14.0** (`v0.14.0`, `c08ea17`) : compose le bureau sous QEMU avec Venus ; aucune carte réelle. Rien d'étranger au projet n'entre dans `opaled`, hors les définitions copiées de venus-protocol (Apache-2.0 ou MIT). |
| **Pyrite** (Compilateur) | La bibliothèque standard de Rust (étape 4) et le compilateur Rust sur Silex (étape 5) | [`silex-forge/pyrite`](https://github.com/silex-forge/pyrite) | Publiée en **0.20.1** (`v0.20.1`, « Une porte qui reprend » ; cadres de pile partagés dans Cranelift en 0.20.0, reprise de la porte de la chaîne en 0.20.1) : bibliothèque standard (`std`), chaîne de compilation (`rustc` avec Cranelift, `sbuild`, `wild`, `silex-as`) ; Silex construit son propre noyau (reproductible, contrôlé par `check-codegen`, démarré sur 4 cœurs sous QEMU). Non encore assemblée. |
| **Géode** (Applications) | Le répertoire d'applications : format et signature des paquets, index du dépôt, client, outils de l'éditeur, magasin ; et la **mise à jour du système** (A/B sur l'ESP, essais, retour automatique) | [`silex-forge/geode`](https://github.com/silex-forge/geode) | Publiée en **0.5.1** (`v0.5.1`, « Miri dans les temps ») : G.1, G.2 et **G.3** (chaîne de confiance TUF, Ed25519 seul, place post-quantique réservée) terminés ; porte Miri et contrôle « aucun C » ; bascule sur Onyx à venir. Rien ne s'installe encore. |
| **Ardoise** (Fichiers) | Le système de fichiers : format sur disque, cœur (montage, lecture vérifiée, copie sur écriture, lots atomiques, quotas), outil hôte, protocole et service de fichiers | [`silex-forge/ardoise`](https://github.com/silex-forge/ardoise) | Publiée et épinglée en **0.22.0** (`v0.22.0`, `9be8124`, « Ce que l'audit a trouvé de moyen » : l'ancien secret est effacé du disque après un changement de clé, ou dit non effacé) : `ardoised` sert la partition d'essai `silex-essai` (lots atomiques, quotas par client, chiffrement au repos activé au bureau) et un volume en mémoire ; `ext4d` sert l'ext4 du disque en lecture seule. |
| **Obsidienne** (Coffre) | Le coffre de mots de passe du système (`vaultd`) : les applications ne lisent jamais le coffre, le remplissage est accordé dans la couche système, le secret est remis une fois et lié à l'identité de l'application ; clé issue de la session, effacée au verrouillage ; agent SSH à l'étape 7 | [`silex-forge/obsidienne`](https://github.com/silex-forge/obsidienne) | Publiée en **0.2.12** (`v0.2.12`, « Le verrou ») : conception, format v1 (Argon2id plafonné à 256 Mio, 4 passes, 4 voies), **O.1 clos**, basculé sur Onyx, **O.2 avancé** sur l'hôte (stockage, automate, entrées, tickets, écriture atomique sur coupures, correspondance exacte, remise, verrouillage, inactivité et réglages) ; contrôle « aucun C ». Dossier initial : [`docs/design/coffre-de-mots-de-passe.md`](docs/design/coffre-de-mots-de-passe.md). |
| **Onyx** (Cryptographie) | La couche cryptographique commune de tout le système (décision de l'utilisateur du 2026-12-11 : « Les bibli crypto serviront pour tout le système ») : primitives Rust épinglées derrière une interface sûre (nonce à usage unique par construction, séparation de domaine obligatoire, secrets effacés), pour Obsidienne, les comptes, Géode, Ardoise, TLS et SSH ; aucune dépendance C | [`silex-forge/onyx`](https://github.com/silex-forge/onyx) | Publiée et épinglée en **0.18.0** (`v0.18.0`, `d86354a`, « Relu, tranché ») : primitives Rust derrière une interface sûre (Ed25519, SHA-2, ChaCha20-Poly1305 détaché sur place, Argon2id, HKDF, moteurs de TLS) ; **aucune primitive n'a d'audit publié à la version employée**, audit exigé avant toute 1.0. |
| **Tourmaline** (Réseau) | Le gestionnaire de réseau : interfaces Ethernet et Wi-Fi, profils de connexion, machine à états de connexion, WPA2-Personnel côté client, pile TCP/IP (`smoltcp`) ; toute la cryptographie par Onyx ; le service du système, `reseau`, vit dans l'assemblage | [`silex-forge/tourmaline`](https://github.com/silex-forge/tourmaline) | Publiée et épinglée en **0.14.0** (`v0.14.0`, `8d418e1`, « Le silence aux portes fermées » : ce qui n'est pas attendu est jeté sans réponse ; délais et abandon des connexions, réseau connu jamais rejoint moins protégé ; client HTTP, politique et prises réseau livrés mais non branchés ici) : gestionnaire, WPA2-Personnel, pile TCP/IP, client TLS 1.3 avec listes de révocation (politique stricte ou laxiste ; une liste refusée fait échouer la configuration) ; sous QEMU, bail DHCP, écho TCP et HTTPS par la carte virtio-net. |
| **Grès** (Communs) | La bibliothèque commune et l'outil des dépendances git (`gres-crc32`, `gres-gpt`, `gres-dependances`) | [`silex-forge/gres`](https://github.com/silex-forge/gres) | Publiée en **0.7.0** (`v0.7.0`, « Effacer pour de bon, une seule fois » : nouvelle brique `gres-wipe` d'effacement non éliminable) ; l'assemblage, comme Ardoise, épingle cette version (`bd5691a`) pour `gres-crc32`, `gres-gpt`, `gres-pty` et `gres-wipe` dans `dependances.toml`, et construit `gres-dependances` depuis Grès 0.5.2 (`bac927d`). |
| **rustty** (le terminal, pas une pierre) | L'émulateur de terminal ; son cœur portable servira la console et le terminal de Silex | [`yrbane/rustty`](https://github.com/yrbane/rustty) | 0.1.0-alpha.199 : alpha utilisable sur Linux, macOS et Windows (fenêtre GPU, onglets, panneaux) ; passé sous MIT OR Apache-2.0. Ne tourne pas encore sur Silex. |

Tous ces dépôts sont publics. Le dépôt `silex-forge/silex` publie
l'assemblage depuis la 0.15.0 : chaque version étiquetée y joint l'archive
de sa clé d'essai.

## L'ordre des étapes

| Étape | Sujet | Ce qui le prouve | Projet |
|---|---|---|---|
| 1 | Noyau et chargeur | un `init` lance et supervise des services sous QEMU | Basalte, Galet — **en service dans l'assemblage** (noyau livré, `init`, journal de service, arrêt ACPI ; un seul cœur ordonnancé ; l'état des jalons est tenu dans Basalte) |
| 2 | Pilotes : bus PCI, PS/2, tampon d'écran, virtio (disque, écran, clavier, tablette), gestionnaire de périphériques | une image à l'écran, clavier et souris/tablette lus, disque lu et écrit | Silex (conception et plans), **Quartz** — **en cours** : PS/2, xHCI (clavier, souris), gestionnaire de périphériques, inventaire, NVMe et ses deux relais, virtio-net, Wi-Fi, virtio-gpu et IOMMU Intel tournent en processus dans l'assemblage |
| 3 | Fichiers, console, terminal et shell, autorisations et quotas en forme texte ; comptes et connexion en console, chiffrement par utilisateur (jalons 3.8 et 3.9, prévus) | un shell lit et écrit des fichiers | Silex (intégration), Ardoise, rustty (cœur du terminal), Géode (mise à jour du système par clé USB, décidée le 2026-12-11) — **en cours par les fichiers** : `ardoised` sert la partition d'essai `silex-essai` (en mémoire sans elle), `ext4d` lit ext4 en lecture seule, Terminal lance un shell (nacre), sans commande externe ; ni console, ni comptes |
| 4 | Bibliothèque standard de Rust | un programme Rust ordinaire tourne sur Silex | **Pyrite** — publiée en **0.20.1** (`v0.20.1`) : `std` sur Silex ; pas encore assemblée |
| 5 | Compilateur Rust sur Silex | **Silex construit Silex** | **Pyrite** — publiée en **0.20.1** (`v0.20.1`) : `rustc` (Cranelift), `sbuild`, `wild`, `silex-as` construisent le noyau de Basalte, reproductible et démarré sur 4 cœurs sous QEMU ; pas encore assemblée |
| 6 | Bureau : compositeur, session par utilisateur, connexion graphique (6.5, prévu), applications, autorisations graphiques | on démarre sur le bureau | Silex (système), Jaspe, Géode (installation des applications, magasin), Obsidienne (coffre de mots de passe, remplissage) — **un premier bureau démarre** (0.48.x), sept applications intégrées à son processus (Notes, À propos, Fichiers, Matériel, Réglages, Terminal, Moniteur) ; ni compositeur à processus séparés, ni session, ni installation |
| 7 | Réseau, pare-feu, DNS, SSH ; TLS (obligatoire pour Géode, pile à choisir) | on se connecte en SSH depuis l'hôte | Silex (`reseau`), **Tourmaline 0.14.0**, **Onyx 0.18.0** — DHCP, DNS, TCP, WPA2-Personnel et TLS 1.3 avec révocation stricte sous QEMU (image d'essai ; l'image livrée n'a aucun client HTTPS) ; ni pare-feu ni SSH ; Obsidienne (agent SSH) |

La bibliothèque standard et le compilateur passent avant le bureau : le
bureau est développé sur Silex même. Le détail, et quelle étape a sa
conception où : [`docs/README.md`](docs/README.md).

## Ce qui marche aujourd'hui, et ce qui ne marche pas

**Marche**, sous QEMU et OVMF : Galet propose un menu graphique de
démarrage (logo de Silex, entrée « Silex — diagnostic », récupération du
journal préservé dans `\silex\dmesg.log`), charge Basalte et lui passe la
main ; Basalte prend la machine (mémoire, exceptions et interruptions,
minuterie, objets et capacités, processus, ordonnanceur, appels système,
messages, lignes ISA, ports d'E/S bornés, réveil des autres cœurs au
repos), écrit ses lignes de démarrage sur le port série et sur le tampon
d'écran GOP, et lance `init`, qui lit son manifeste, démarre et supervise
des services (dont `probes`, qui éprouve le noyau). Sur la machine de
travail, les crates pures de Jaspe, Quartz, Géode, Ardoise, Obsidienne et
Onyx passent leurs tests, Miri compris ; rustty tourne comme terminal
ordinaire sur Linux, macOS et Windows.

**Premier bureau** (`cargo xtask run` sous QEMU) : Galet
charge Basalte, `init` lance les pilotes PS/2 et USB de Quartz (`quartz-ps2d`,
`quartz-xhcid`) puis le processus `bureau`, qui dessine le bureau de Jaspe dans le tampon
d'écran (panneau, fond, lanceur, fenêtres, « À propos » ouverte au
démarrage) et lit le clavier et la souris auprès des deux pilotes (protocole des
entrées de `quartz-wire`) : la touche Silex ouvre le lanceur, la frappe
arrive dans « Notes », la souris déplace le curseur, glisse et ferme une
fenêtre. Sans souris, tout se fait au clavier (Jaspe 0.53) : la touche
Silex tenue, les flèches déplacent la fenêtre qui a le clavier, Maj +
flèches la redimensionnent, Entrée l'agrandit, R la réduit, Q la ferme ;
une touche tenue se répète. **Le bouton d'arrêt du panneau et Silex + Maj + Q
éteignent la machine**, après une confirmation « Éteindre » où « Annuler »
a le focus (Jaspe 0.71.0) (capacité `power` de Basalte 0.7.14, arrêt ACPI) ; si
elle ne s'éteint pas, un bandeau le dit. Des scénarios (`cargo xtask test`) le vérifient sur des captures
d'écran. **Résolution native** (Galet 0.5.0) : le chargeur prend avant son
menu le mode natif de la dalle (EDID), sinon le plus grand mode offert,
3840 × 2400 au plus depuis Galet 0.8.0 (2880 × 1800 avant), et jamais un mode
plus petit que celui où le micrologiciel a mis l'écran ; Échap dans son menu est le **mode sûr**, qui garde le
mode du micrologiciel. **L'écran s'explique** (Galet 0.6.0) : le chargeur lit
toutes les sorties graphiques du micrologiciel (la 0.5.0 n'ouvrait que la
première), écrit à chaque démarrage ce qu'il y voit et ce qu'il en fait
(`boot: gop`, `boot: mode`, `boot: menu`) ; l'entrée « Silex — diagnostic »
garde ce rapport à l'écran jusqu'à une touche, trente secondes au plus ; les
flèches gauche et droite du menu posent un autre mode et Entrée démarre Silex
dedans. **Un menu qui parle** (Galet 0.8.0) : autour du menu, « Galet ·
Amorceur » et la version en haut, en bas une ligne « Écran : L × H — raison »
(mode natif de la dalle, plus grand mode offert, choisi à la main, mode du
micrologiciel gardé…) et l'aide des touches ; le rapport de diagnostic, écrit
sur un écran vidé, donne toutes les tailles de chaque sortie
(`boot: gop #k: sizes:`) et le mode où le micrologiciel avait mis l'écran ;
les erreurs du chargement sont suivies de deux phrases en français. Depuis
Galet 0.7.0 le chargeur transmet aussi au noyau le point d'entrée SMBIOS
(`boot: smbios: …`) ; depuis la 0.28.0 (Basalte 0.11.0) le noyau le lit et
en garde une copie pour `init` (lignes `smbios:` du journal), remise
depuis la 0.48.1 au seul service `materiel`, qui n'en tire que le fabricant
et la version du micrologiciel. Vu sous QEMU seulement. **Échelle** (Jaspe 0.54.0) : à partir de 1440 lignes le
bureau est dessiné deux fois plus grand, trois fois à partir de 2160, net au
point. Joués en 0.17.0, sous KVM (depuis, chaque version est jouée au moins en 1360 × 768 ; les 0.48.1 et 0.48.3 ne l'ont pas été en 2560 × 1600) : 832 × 624, 1360 × 768, 1920 × 1080,
2560 × 1600 et 2880 × 1800 (ces deux derniers à l'échelle 2 ; depuis la 0.26.0 le scénario `grand-ecran` joue 3840 × 2160, à l'échelle 3), et 800 × 600
par le mode sûr ; en émulation pure : 832 × 624 et le mode sûr. Il faut
496 Mio de mémoire, 624 pour un shell dans Terminal et 672 pour que la carte
graphique puisse dessiner : les quotas des services sont réservés dès leur
création, et le dernier créé manque le premier. **Un pilote = un processus** : le
pilote PS/2 tient seul les ports et les lignes de l'i8042 ; s'il meurt,
`init` le relance et le bureau le retrouve seul (scénario `mort`). Le
bureau s'affiche toujours, et **dit ce que les pilotes ont trouvé** (protocole
des entrées en version 2) : un clavier est là dès qu'un pilote en a un, de
même pour la souris ; sans souris, le panneau écrit « Sans souris » et le
pointeur n'est pas dessiné ; sans clavier ni souris, le panneau le dit et un
bandeau ambre en bas de l'écran rappelle comment éteindre.

**Fichiers** (Jaspe 0.56.0, Ardoise 0.10.1) : l'explorateur du bureau parle à
`ardoised`, le service de fichiers d'Ardoise, un processus à part. Depuis
la 0.28.0 son volume est **sur la partition d'essai `silex-essai`** du
disque NVMe (voir « Des fichiers qui restent » plus bas) et ce qu'on y
écrit **survit à l'arrêt** ; sans partition d'essai utilisable, le bureau
prend un second `ardoised`, **en mémoire** (8 Mio, formaté à chaque
démarrage du service), dont rien ne survit à l'arrêt ni à une relance.
L'explorateur dit en bas de sa fenêtre lequel des deux il montre. Au clavier :
flèches et Entrée pour ouvrir un dossier ou lire un fichier texte, Retour
arrière pour remonter, Ctrl + N et Ctrl + Maj + N pour créer un fichier ou un
dossier, Ctrl + R pour renommer, Suppr puis « Supprimer » (Tab, Entrée) pour supprimer ; Entrée sur
un `.txt` l'ouvre dans Notes. **Notes enregistre** (Jaspe 0.58.0) : Ctrl + S
(le nom est demandé la première fois), Ctrl + Maj + S sous un autre nom,
Ctrl + O pour ouvrir. Le contenu est **remplacé d'un coup** (Ardoise 0.11.0,
`Client::replace` : un brouillon écrit à côté, `nom.~sfs`, puis renommé
par-dessus) : un enregistrement refusé en route (volume plein) laisse
l'**ancien texte**, et Notes le dit (« Pas enregistré. Plus de place. ») en
gardant le document « modifié » (scénario `notes-plein`). Il faut la place
de l'ancien et du nouveau contenu ; si le service meurt en route, le
brouillon reste visible jusqu'au prochain enregistrement du même fichier.
**Notes demande avant de perdre un texte** (Jaspe 0.60.0) : fermer la
fenêtre, ou demander l'arrêt, devant un texte modifié pose la question
« Enregistrer », « Ne pas enregistrer », « Annuler » ; l'arrêt est retenu et
se redemande après la réponse (scénario `notes-question`). Une ligne se
corrige (Entrée sur la ligne) ; ce n'est pas un éditeur à plusieurs lignes.
Si le service en mémoire meurt, `init` le relance avec un volume neuf et
l'explorateur le retrouve (scénario `fichiers-mort`).

**Matériel** : l'inventaire de la machine. Processeur, périphériques PCI et
tables ACPI viennent de `quartz-inventory` (Quartz, un processus de plus, aux
tables ACPI et à la racine des périphériques, en lecture) ; le mode de l'écran, l'échelle,
et quel pilote a trouvé le clavier et la souris viennent du bureau lui-même.
Depuis Jaspe 0.59.0 les fonctions PCI sont nommées (« Contrôleur SATA,
Intel », l'identifiant brut gardé entre parenthèses) d'après une table
embarquée de classes et de fabricants courants. Depuis la 0.48.1, les
périphériques USB viennent du pilote `quartz-xhcid`, que le bureau appelait
déjà pour les entrées ; les disques (modèle et taille) et le micrologiciel
(fabricant et version) viennent de `materiel`, petit service de
l'assemblage (`systeme/materiel/`) : le bureau ne reçoit ni le droit de lire
le disque, ni les tables SMBIOS, qui portent les numéros de série de la
machine ; aucun numéro de série n'est montré ni écrit au journal
(`bureau: hardware shown: disk lines 1, usb lines 2, firmware lines 2` :
des comptes, jamais les valeurs). Une section dont le service ne répond pas
dit encore « Non disponible ». Scénario `materiel-complet`, sous QEMU
seulement.

**Clavier et souris USB** (depuis Quartz 0.14.0, `quartz-xhcid`, un processus de
plus, qui reçoit ses contrôleurs xHCI du gestionnaire de périphériques) : ports du contrôleur seulement (pas de concentrateur), claviers et souris ordinaires, pas de tablette ni de pavé tactile. Le bureau attend
au démarrage qu'un pilote ait trouvé quelque chose ou que tous aient dit
n'avoir rien (depuis Quartz 0.16.0 le pilote USB ne parle qu'après sa
première passe, moins d'une seconde sous QEMU) ; huit secondes seulement si
un pilote reste muet ; une machine à clavier PS/2 n'attend pas. Un périphérique branché après un
démarrage sans rien est servi, mais le bandeau reste (il dit alors « de
nouveau en service »). Sur matériel réel (un portable, clé 0.22.0) : une souris USB donne un
pointeur, et le pilote a reçu deux contrôleurs xHCI ; le reste (clavier
USB seul, branchement à chaud, mort du pilote) n'est vu que sous QEMU. Depuis Quartz 0.16.0 le pilote xHCI ne tient plus aucune racine du
matériel : `quartz-devmgr`, gestionnaire de périphériques, les tient seul
(tables ACPI, racine des périphériques, mémoire de transfert, racine des
interruptions) et ne lui confie que les contrôleurs USB. Depuis Quartz
0.33.0 (Silex 0.42.0), `registry:<valeur>` n'est plus un masque par classe
de base mais une classe PCI exacte (`xhci` 0x0c0330), et `quartz-inventory`
ne tient plus aucune racine : il demande au gestionnaire, par le droit de
lister (`registry:0x1000000`), fonctions PCI, tables ACPI et processeurs.
Limites dites par Quartz : IOMMU Intel seulement (depuis la 0.34.0).

**Écran** (décision du 2026-12-13) : le tampon d'écran hérité du
micrologiciel est tenu par le compositeur lui-même, par la capacité
`framebuffer` de son manifeste ; il n'y a pas de processus pilote d'écran,
un relais n'ajouterait aucune isolation. Depuis la 0.37.0, une carte
virtio-gpu a son pilote en processus (`quartz-gpud`) : le bureau s'en sert
quand elle répond et garde le tampon du micrologiciel sinon.

**Le bureau dessiné par la carte** (0.51.0 ; Opale 0.14.0
depuis la 0.53.0, Quartz 0.51.1 depuis la 0.62.0). Avec
une carte virtio-gpu qui parle Venus (QEMU seulement) et le réglage « Dessin par
la carte graphique » allumé (Apparence, éteint au départ), Opale compose le
bureau et les fenêtres ont une ombre. Le service `rendu` garde le moteur
(`opaled`) : il le lance, prévient le bureau de sa mort, le tue sur sa demande.
Le bureau n'a que `endpoint:rendu` ; il prête des copies de ses couches dans une
mémoire qu'il peut reprendre, et n'attend jamais une image. Depuis la 0.55.0
(Jaspe 0.89.0), les quatre fenêtres les plus grandes au plus sont écrites dans une
mémoire que le moteur prête au bureau, sans passer par cette copie ; jamais une
demande de phrase, une clé ou l'écran verrouillé. Le bureau retire tout avant de
montrer ce dernier ; un retrait que le noyau ne confirme pas condamne le moteur
jusqu'au prochain démarrage du bureau, et l'écran se verrouille quand même.
*Mesuré sous émulation* (QEMU, 0.54.0 puis 0.55.0), en 3840 × 2160 : un Terminal
agrandi qui défile passe de 10 ou 11 images par seconde à 13 (de 15 ou 16 à 21 sans la
relecture de l'écran par QEMU), une longue liste de Fichiers de 27 ou 28 à 33 ou 34 ; une
fenêtre déplacée, et tout en 1360 × 768, sans gain. Au verrouillage, l'oubli
est demandé au moteur avant que l'écran verrouillé soit présenté, et confirmé
avant ou après ; à défaut de preuve il est tué et ne ressert plus.
*Mesuré sous QEMU* (0.52.0) : réglage allumé, première image de la carte en 0,2 s
au plus en 1360 × 768, 0,7 s en 3840 × 2160 ; une fenêtre déplacée suit alors la
souris à 120 et 38 images par seconde (62 en 3840 × 2160 sans la relecture de
l'écran par QEMU). *Limites* : aucune carte réelle ;
en 3840 × 2160, le processeur seul reste plus rapide ;
pendant que de grandes surfaces sont recopiées, le processeur dessine et l'ombre
manque (moins de 0,1 s après le lanceur en 1360 × 768, moins de 0,4 s en
3840 × 2160, plus s'il s'ouvre et se ferme sans cesse) ; une
commande que le moteur laisse inachevée peut retarder l'écran de verrouillage
d'une dizaine de secondes, plus la relance du pilote, sans borne garantie (dette
D-VERROU-ECRAN) ; l'image d'avant reste alors affichée, la fermeture du volume
étant demandée avant tout appel à la carte ; un moteur compromis
peut imiter la demande de phrase (faire Silex + L d'abord). Scénarios `opale`, `opale-verrou`, `opale-verrous-4k`,
`opale-fenetres`, `opale-fenetres-4k`, `opale-ferme-4k`, `opale-partage`, `opale-partage-4k`,
`opale-secret`, `opale-mort`, `opale-mort-partage`, `opale-reprise`, `opale-menteur` et `opale-muet`, sautés et annoncés comme tels là où
`virgl_render_server` manque, intégration continue comprise.

**Clé d'essai** (`cargo xtask cle --out <dossier>`) : l'arborescence à
copier sur une partition FAT32 (`EFI/BOOT/BOOTX64.EFI`, `silex/kernel.elf`,
`silex/boot.img`), ses sommes SHA-256 et un `LISEZMOI.md` qui dit ce qu'on
doit voir et comment sortir. Depuis la 0.14.1, entre la dernière ligne du
chargeur et le noyau, chaque étape franchie laisse un pavé de couleur en bas
à droite de l'écran (blanc, jaune, orange, rouge, magenta par Galet ; cyan,
vert, puis bleu en diagnostic par Basalte) : le `LISEZMOI.md` en donne la
légende, pour situer un gel sur une machine sans port série. Depuis la
0.14.2 (Galet 0.4.4), une rangée de petits pavés au-dessus marque chaque
appel au micrologiciel pendant la sortie (carte demandée, carte reçue,
sortie demandée, refus), et un autre système qui ne démarre pas depuis le
menu laisse à l'écran le code UEFI et le chemin essayé. Depuis la 0.14.3
(Basalte 0.7.12), un écran que le micrologiciel range dans de la mémoire
réservée est confié au bureau (vu sur un portable), et un refus nomme le
genre de mémoire en cause. **Depuis la 0.16.0 cette image porte le noyau livré** (sans
`debug-syscalls` : aucun appel de développement) : le bureau écrit ses
lignes d'état par le journal de service de Basalte (capacité `log`). Depuis
la 0.20.0 (Quartz 0.15.0) les pilotes font de même : leurs lignes
(`ps2: keyboard ready (set 2)`, `ps2: no mouse`, `xhci: controller at …`,
`xhci: port 5: keyboard`) paraissent de nouveau, là où paraissent celles du noyau (port série, écran
du diagnostic) — ce sont elles qu'il faut lire sur une machine où
clavier ou souris ne répondent pas.

**Les images d'essai de la carte graphique Intel** (0.54.0) : `cargo xtask intel --out
<dossier>` en construit deux, l'image livrée avec un service de plus, `retour`, qui
garde le journal du noyau dans `prive/retour` sur la partition d'essai et redémarre la
machine au bout de deux minutes, et depuis la 0.55.1 un noyau d'essai : il n'écrit
rien à l'écran, redémarre la machine après une panique, et a une échéance de
redémarrage de 240 s après la mise en route de la minuterie (sans effet si la machine se
fige avant, ou si tous ses cœurs se figent). Une partition vierge n'a pas le temps d'y
être préparée : la préparer d'abord avec l'image ordinaire. La première, `a`, ne touche pas à la carte. La seconde,
`lecture` (0.62.0), lance aussi `quartz-igdd`, qui examine la carte puis joue la reprise de
l'écran à blanc : la carte n'est que lue, et l'écran ne doit pas changer. Seule la carte
`8086:7d55` y est admise, toute autre est refusée ; aucune vraie carte n'a encore servi à
la valider. `cargo xtask journal <partition>` relit les journaux. Ni l'une ni l'autre ne peut devenir une clé : `cle` les refuse.

**Sur matériel réel** : une seule machine, un portable du commerce, avec
quatre clés d'essai (0.14.3, 0.22.0, puis les 24 et 25 décembre 2026). Aucune
autre machine n'a été essayée ; ni la 0.52.0, ni les suivantes ne l'ont été.

*Clé 0.14.3 (noyau de débogage), le 2026-12-13.* Vu : le menu de Galet, la
main passée au noyau, le noyau démarré en entier (x2APIC, seize processeurs,
clavier PS/2), l'écran que le micrologiciel range en mémoire réservée confié
au bureau, le bureau en 800 × 600, le lanceur, Notes, la frappe.

*Clé 0.22.0 (noyau livré), le 2026-12-14, rapporté par l'utilisateur avec
quatre photographies.* **Vu** : le bureau s'affiche ; Matériel s'ouvre et sa
liste défile ; Fichiers crée un dossier et un fichier ; une souris USB donne
un pointeur ; le bouton d'arrêt éteint la machine. Ce que Matériel y montre :
seize processeurs logiques ; clavier trouvé par les pilotes PS/2 et USB,
pointeur par le pilote USB ; deux contrôleurs xHCI confiés au pilote USB ;
un contrôleur NVMe et une carte réseau, sans pilote ; mémoire, disques,
périphériques USB et micrologiciel vides, comme sous QEMU. **Écran : 800 × 600,
échelle 1 — le mode natif n'a pas été pris sur cette machine ; la cause n'est
pas connue**. Depuis la clé 0.23.0 (Galet 0.6.0) l'image porte de quoi la
trouver : rapport d'écran à photographier et choix manuel du mode ; la clé
0.26.0 (Galet 0.8.1) y ajoute les parades aux causes possibles (plafond
relevé, mode du micrologiciel jamais réduit, second essai après un refus) et
la ligne « Écran : … » du menu.

*Clé 0.48.0 aux briques les plus récentes, le 2026-12-24.* **Vu** : bureau (encore
en 800 × 600), clavier et souris, Wi-Fi jusqu'à l'adresse, réseau gardé sur la
partition d'essai, Moniteur.

*Galet 0.11.2, le 2026-12-25.* **Vu** : l'écran dans sa résolution native.

**Pas essayé sur matériel réel** : le redémarrage ; le bureau au clavier seul,
sans souris ; le mode sûr (Échap dans le menu) ; un périphérique USB branché
après le démarrage ; un concentrateur USB ; le pavé tactile ; la relance d'un
pilote ou du service de fichiers mort ; un écran à l'échelle 2 ; la tenue dans
la durée ; une seconde machine. Ce qui n'est pas dans la liste « Vu »
ci-dessus n'est prouvé que sous QEMU.

Cette machine (seize cœurs, 32 Gio) a fait trouver deux défauts que QEMU ne
montrait pas : le chargeur allouait de la mémoire de types propres à lui, et
le micrologiciel ne revenait pas de la sortie de ses services (Galet 0.4.4
n'en alloue plus, et la machine passe — cause tenue pour la plus probable,
non isolée) ; le noyau refusait de confier au bureau un écran rangé dans une
plage que le micrologiciel déclare réservée (Basalte 0.7.12).

**Le disque, en lecture seule** (Quartz 0.19.1, Ardoise 0.13.0, depuis la
0.27.0) : le pilote NVMe `quartz-nvmed` reçoit son contrôleur du
gestionnaire de périphériques et écrit au journal le contrôleur, l'espace
de noms 1 et sa taille, la signature d'amorce et l'en-tête GPT. Son point
d'appel est le droit d'écrire le disque. Le relais `quartz-diskd` ne sert
à ses clients que décrire et lire, et n'envoie au pilote que décrire,
confier et lire. `ext4d` d'Ardoise n'appelle que ce relais
(`endpoint:disk`, jamais `endpoint:nvme`) : il prend la seule partition
« système de fichiers Linux » de la table GPT, la monte sans jamais rejouer
son journal (un volume mal démonté est refusé) et la sert en lecture
seule. `racine`, processus de l'assemblage (`systeme/racine/`), ne reçoit
que le droit d'appeler `ext4d` : il écrit au journal les douze premiers
noms de la racine et leur nombre. Aucune application ne montre encore le
contenu de ce disque. Matériel en montre le modèle et la taille (0.48.1) :
cette ligne ne se lit qu'au point d'appel du relais, qui est le droit de
lire tout le disque ; c'est `materiel` qui le tient, pas le bureau. Sans disque NVMe, le pilote le dit (`nvme: no controller,
serving no disk`), `ext4d` abandonne après six essais et le bureau démarre
comme avant.

**Des fichiers qui restent** (Quartz 0.20.0, Ardoise 0.15.0, Basalte
0.11.0, depuis la 0.28.0) : le pilote NVMe est construit avec sa
fonctionnalité `ecriture`, et un second relais de Quartz, `quartz-partd`,
reçoit lui aussi son point d'appel. Ce relais lit lui-même la table GPT et
n'accorde que la partition de type « Silex — essai »
(`8E0FB31F-03CD-42C8-B7E6-420B8F9DD880`) **et** d'identifiant
`270F876C-8DDC-4754-B653-9728C30EC9F6` (celui de la partition d'essai de
la machine de l'utilisateur), présente une fois exactement ; il sert un
disque qui **est** cette partition et refuse tout ce qui en sort. `ardoised`,
construit avec `partition`, n'appelle que ce relais (`endpoint:partition`) :
partition vierge (sans signature reconnue, restes quelconques compris) →
formatée ; volume Ardoise → monté ; toute autre chose → refusée sans une
écriture, et le service s'arrête sans être relancé. Le bureau n'a que les
points d'appel des deux services de fichiers : au démarrage il interroge
celui de la partition, et prend celui en mémoire s'il ne répond pas.
**Chaque changement** (enregistrer, créer, renommer, supprimer) **est
validé** (`sync`) avant d'être dit réussi, et l'arrêt valide encore une
fois (`bureau: files committed before power off, generation <n>`) avant
d'éteindre : la machine s'éteint après la réponse du service. Un essai de
l'outil d'assemblage vérifie, service par service, que seuls les deux
relais appellent le pilote, que seul `ardoised` appelle le relais
d'écriture, que seul `ext4d` appelle celui de lecture et que seul le bureau
appelle les services de fichiers. Le relais de lecture seule tient lui
aussi le point d'appel du pilote : il ne lui envoie aucune écriture (dit et
essayé par Quartz), ce que le manifeste seul ne garantit pas.

Scénarios, sur une machine à disque NVMe de 64 Mio dont `xtask` écrit la
table GPT (partition ext4 de 24 Mio faite par `mke2fs -d` sans droits
d'administrateur, partition d'essai de 16 Mio) : `disque` (la partition
d'essai, vidée par `wipefs` d'une ancienne zone d'échange — des octets
quelconques, l'en-tête de `mkswap` sans sa signature —, est prise pour
vierge et formatée ; les lignes du pilote, des relais, d'`ext4d` et de
`racine` sont lues) ; `fichiers-gardes` (Notes enregistre `essai.txt`, Silex
+ Maj + Q éteint ; au second démarrage le volume est monté, pas reformaté,
l'explorateur montre le fichier et Notes le rouvre ; le volume, extrait de
l'image et relu sur l'hôte par `ardoise-core`, est sain et porte
`bonjour\n`) ; `coupure` (un second enregistrement demandé, QEMU tué
aussitôt : au redémarrage le volume se monte, sain, et le fichier porte
l'un des deux contenus entiers) ; `partition-etrangere` (la partition
d'essai porte un volume ext4 : refusée, `ardoised` n'est pas relancé, le
bureau prend le volume en mémoire et l'explorateur le dit ; l'image entière
est **identique à l'octet**) ; `bureau` (sans disque : volume en mémoire).
Après chaque scénario à disque, tout ce qui n'est pas la partition d'essai
est **identique à l'octet**. Rien de cela n'a tourné sur matériel réel.

**Ne marche pas encore** : dans le premier bureau, les quatre applications
(Notes, À propos, Fichiers, Matériel) sont intégrées au processus du bureau
(pas encore un processus par application) ; les fichiers ne survivent à
l'arrêt que sur la partition d'essai, sous QEMU seulement (une coupure n'y
est imitée qu'en tuant QEMU, qui ne montre pas ce que le cache d'un vrai
disque perd) ; la partition Linux ne se voit qu'au journal du noyau ; le bureau ne sait
pas demander un redémarrage ; l'heure n'est pas affichée ; le clavier est lu
en AZERTY seulement ; l'USB se limite aux claviers et souris branchés sur
les ports du contrôleur (pas de concentrateur, de pavé tactile ni de
tablette), une souris USB étant le seul périphérique USB vu sur matériel
réel ; l'ordonnancement reste sur un seul cœur ; il n'y a ni comptes, ni
shell, ni bibliothèque standard, ni compilateur ; le réseau n'est essayé
que sous QEMU, sans Wi-Fi ni interface. Le chargeur
n'est pas signé (Secure Boot doit être désactivé). La liste tenue à jour :
[`docs/etat.md`](docs/etat.md).

## Comment les projets dépendent les uns des autres

```
Galet ──(protocole de démarrage : crates basalte-* épinglées)──▶ Basalte
Basalte ──(banc QEMU : révision de Galet épinglée, galet.rev)──▶ Galet
Quartz ──(appels système, ABI : basalte-abi, basalte-sys)──▶ Basalte
Silex, étapes 2 et 3 ──(objets, appels système, ABI)──▶ Basalte
Pyrite ──(services des étapes 2 et 3, ajouts au noyau)──▶ Silex, Basalte
Jaspe ──(aujourd'hui : rien ; demain : std de Pyrite, protocoles et
         compositeur de l'étape 6, anneaux de l'étape 2)──▶ Pyrite, Silex, Quartz
Géode ──(fichiers, autorisations, lanceur, compositeur, réseau ;
         widgets ; construction déterministe)──▶ Silex, Basalte, Jaspe, Pyrite
Ardoise ──(service de blocs et table de partitions, permd, rt ;
           objets et appels système)──▶ Silex, Basalte
Silex, étape 3 ──(format et cœur du système de fichiers)──▶ Ardoise
Silex, étape 3 ──(cœur portable du terminal)──▶ rustty
Obsidienne, Silex (comptes), Géode, Ardoise, TLS, SSH
         ──(toute la cryptographie, décidé le 2026-12-11)──▶ Onyx
Galet ──(menu graphique : crates jaspe-* épinglées, jaspe.rev)──▶ Jaspe
Silex, image complète (à venir) ──▶ tous
```

Les attentes de chaque projet envers les autres sont écrites dans leurs
dépôts : Pyrite, `docs/exigences-amont.md` ; Géode,
`docs/design/conception.md` section 7 (X1 à X14) ; Jaspe,
`docs/architecture.md` sections 7 et 11 ; Ardoise,
`docs/design/conception.md` sections 1 et 4 ; et, pour le noyau,
[`docs/design/README.md`](docs/design/README.md) section 7 (N1 à N19) et
[`docs/design/etape-2-ecarts-noyau.md`](docs/design/etape-2-ecarts-noyau.md)
(E1 à E10). Elles sont rassemblées, avec le jalon où chacune doit
exister, dans
[`docs/exigences-entre-projets.md`](docs/exigences-entre-projets.md).

## Ce que contient ce dépôt

| Chemin | Ce que c'est |
|---|---|
| [`docs/etat.md`](docs/etat.md) | État de la version : ce qui marche, où c'est prouvé, limites, prochaine étape, construction sur une machine neuve. |
| [`docs/README.md`](docs/README.md) | Index de la documentation et table « quelle étape vit où ». |
| [`docs/plans/`](docs/plans/) | Plans proposés des jalons des étapes 2 ([`etape-2/`](docs/plans/etape-2/00-decoupage.md)) et 3 ([`etape-3/`](docs/plans/etape-3/00-decoupage.md)). |
| [`docs/audit/`](docs/audit/) | Revues de sécurité de l'assemblage (la première : 2026-12-19, Silex 0.39.0). |
| [`docs/design/`](docs/design/) | Conception d'ensemble (fait foi pour ce qui traverse les projets), décisions transversales, conceptions des étapes 2, 3, 6 et 7 (avec écarts, questions et, pour l'étape 3, modèle de menace, état de l'art d'Ardoise et inventaire de rustty), renvois pour les étapes 4 et 5, reste de l'atelier des maquettes du bureau. |
| [`docs/manual/`](docs/manual/index.html) | Le manuel du système, en HTML : utilisateur, administrateur, développeur d'applications. |
| [`systeme/`](systeme/) | L'assemblage : `bureau/` (le processus du premier bureau), `racine/` (le processus qui écrit au journal la racine du volume ext4 du disque), `arret/` (le processus qui éteint la carte Wi-Fi puis la machine, à la demande du bureau), `reseau/` (le gestionnaire de réseau, fait de Tourmaline, qui sert aussi le panneau Réseau), `reglages/` (`reglagesd`, le magasin des réglages), `terminal/` (`terminald`, le shell de chaque fenêtre de Terminal et son pseudo-terminal), `messages/` (les octets des messages de Basalte, pour ces processus), `licences/` (la licence du shell, jointe à la clé), `pilotes/` (jonction sans matériel entre Quartz, Ardoise et Jaspe, testée sur l'hôte), `xtask/` (construction, ESP, QEMU, captures, scénarios), `manifestes/` (ce qu'`init` lance). |
| [`outils/cle-arbre-propre.sh`](outils/cle-arbre-propre.sh) | Fabrique la clé comme un utilisateur : arbre git neuf détaché sur `HEAD` sous `target/cle-propre/`, `outils/freres.sh`, `cargo xtask cle` sans `SILEX_WIFI_RESEAU`, sommes et absence de `ssid=` vérifiées (et du mot de passe Wi-Fi d'essai s'il est donné par `SILEX_SECRET_WIFI`). Joué par la porte locale depuis la 0.45.1. |
| [`outils/cle-recente.sh`](outils/cle-recente.sh) | Fabrique une clé avec la dernière version **publiée** de chaque brique (ou, avec `--local`, la tête de leur `main` locale), dans un arbre à part sous `target/cle-recente/` sans toucher à l'épinglage ; la démarre jusqu'au bureau sous QEMU ; avec `--usb`, l'écrit sur la clé d'étiquette `SILEX`, vérifie les sommes et la démonte ; avec `--micrologiciel-realtek`, y met le micrologiciel Realtek et sa licence (sans : aucun micrologiciel ; `--micrologiciel-intel` refusée). Dit aussi quelles versions de Grès entrent dans la clé, prises par quelle brique, et la dernière publiée ([`outils/gres-utilise.sh`](outils/gres-utilise.sh)) : Ardoise et Quartz épinglent chacun la leur, le script ne la change pas. Une telle combinaison n'a pas passé la porte de l'assemblage. |
| [`dependances.toml`](dependances.toml) | Le manifeste des dépendances (format de Grès 0.5.0) : chaque dépôt frère et Grès, à leur révision complète, version, publication et licence. |
| [`outils/gres-dependances.sh`](outils/gres-dependances.sh) | Construit l'outil `gres-dependances` de Grès 0.5.0 (depuis `../gres`, par `git archive`) et lance `verifier` sur ce dépôt ; dans la porte et la CI. |
| [`outils/freres.sh`](outils/freres.sh) | Pose dans `freres/` (hors git) la copie de chaque dépôt frère à sa révision épinglée : l'assemblage ne compile que ces copies. Lance ensuite `outils/shell.sh`. |
| [`outils/shell.sh`](outils/shell.sh) | Télécharge le shell `nacre` publié et les licences de ce qu'il lie dans `freres/nacre/`, aux adresses et aux empreintes SHA-256 de `dependances.toml` ; toute autre empreinte est refusée, un fichier déjà bon est gardé sans réseau. |
| [`Cargo.toml`](Cargo.toml), `Cargo.lock`, `rust-toolchain.toml` | L'espace de travail Cargo de l'assemblage ; aucune dépendance tierce, aucun code C. |
| [`outils/verifier.py`](outils/verifier.py) | Le contrôle du dépôt : liens relatifs, chemins de machine, cohérence des versions. |
| [`CHANGELOG.md`](CHANGELOG.md), [`VERSION`](VERSION) | L'historique des versions et la version courante. |

Contrôle avant chaque commit, depuis la racine (Python 3.11+, bibliothèque
standard seulement) :

```sh
python3 -I outils/verifier.py
```

L'intégration continue (`.github/workflows/ci.yml`) lance ce contrôle et,
depuis la 0.25.0, le travail `assemblage` décrit plus bas. Basalte, Galet,
Jaspe, Quartz et Ardoise sont clonés **à côté de ce dépôt** (`../basalte`,
`../galet`, `../jaspe`, `../quartz`, `../ardoise`) ; `outils/freres.sh` en tire, par
`git archive`, une copie à la révision notée dans `dependances.toml`
(dossier `freres/`, hors git ; les services de Quartz et d'Ardoise y
reçoivent en plus le Basalte que chacun épingle lui-même, et ceux
d'Ardoise le Quartz qu'elle épingle, pour le protocole des blocs). L'assemblage ne compile que ces copies : il
ne lit pas l'arbre de travail des dépôts frères et n'y écrit rien (tout va
dans `target/`). `cargo xtask` refuse une copie qui n'est pas à sa
révision. Il faut Rust 1.96.0 (cibles `x86_64-unknown-none` et
`x86_64-unknown-uefi`), QEMU, OVMF et e2fsprogs (les disques des
scénarios). Les commandes pour une machine neuve,
des clones à la clé, sont dans [`docs/etat.md`](docs/etat.md).

**Le réseau** (Quartz 0.21.0, Tourmaline 0.3.0, depuis la 0.29.0) : le
pilote virtio-net de Quartz, `quartz-netd`, reçoit sa carte du gestionnaire
de périphériques (classe PCI exacte `registry:0x020000`, Ethernet ; un masque `registry:0x4` avant la 0.42.0) et sert ses trames à
un seul client par une fenêtre d'une page (protocole des trames de
`quartz-wire`). Ce client est `reseau`, processus de l'assemblage
(`systeme/reseau/`), qui ne reçoit que le point d'appel du pilote et son
journal : il y mène le gestionnaire de réseau de Tourmaline — lien
Ethernet, bail DHCP, résolveur DNS, client TCP (pile `smoltcp`) — et écrit
au journal la carte et le bail (`reseau: address 10.0.2.15/24, gateway
10.0.2.2, dns 10.0.2.3`). Un essai de l'outil d'assemblage vérifie que seul
`reseau` appelle le pilote, et que seul le pilote reçoit la classe réseau.
Sans carte virtio-net, le pilote le dit, `reseau` aussi (`reseau: no
network card`) et finit sans relance ; le bureau n'en dépend pas. Scénario
`reseau` (image d'essai, `reseau` construit avec `essai-sonde`) : carte
`virtio-net-pci` sur le réseau de l'émulateur (`-netdev user`) ; bail du
DHCP de QEMU, `localhost` résolu par son DNS, connexion TCP vers
10.0.2.100:7, que QEMU fait suivre (`guestfwd`) vers un serveur d'écho que
`xtask` ouvre sur l'hôte, et 4 096 octets revenus identiques, vérifiés des
deux côtés. Depuis la 0.35.0, le panneau Réseau de Réglages montre l'état
et l'adresse (ci-dessous) ; rien de cela sur matériel réel.

**Les réglages** (Jaspe 0.65.0, depuis la 0.35.0) : Réglages est au
lanceur. Ses valeurs vivent dans `reglagesd` (`systeme/reglages/`), le
magasin de `jaspe-reglages`, qui ne reçoit que son point de réception, le
service de fichiers de la partition d'essai et son journal : il garde le
fichier `.reglages` de son dossier privé (`prive/reglages/`) sur le
volume d'Ardoise quand ce service répond
(`reglages: settings kept on the test partition`), en mémoire sinon
(`reglages: settings kept in memory, lost at shutdown`), et Réglages le
dit. Le bureau appelle `reglagesd`, `reseau`, l'inventaire de Quartz et
`arret` directement, chacun par son point d'appel (de la 0.35.0 à la
0.38.0, un processus `aiguillage` les tenait à sa place, faute de plus de
huit capacités par service). `reseau` sert le
protocole de `jaspe_reseau::wire` au panneau Réseau, sur le gestionnaire
de Tourmaline : réseaux vus, balayage, connexion, phrase secrète,
déconnexion, oubli. La phrase passe du message au gestionnaire sans être
copiée ni écrite au journal ; les tampons de messages sont effacés après
chaque demande. Les réseaux enregistrés vivent dans `prive/reseau/.reseau`
du même volume quand il répond (`reseau: saved networks kept on the
disk`), en mémoire sinon, et le journal dit lequel. Depuis la 0.48.1, ce
que `reseau` écrit au journal ne porte ni nom de réseau (sa longueur
seulement), ni adresse matérielle entière (`02:aa:00:xx:xx:xx`), ni phrase
(`silex_reseau::journal`) ; chaque scénario du banc relit tout le journal,
lignes des pilotes comprises, et le refuse sinon. Depuis la 0.48.3
(Quartz 0.39.2), les pilotes `quartz-wifid` et `quartz-netd` suivent la même
règle ; `quartz-wifid` n'a pas encore été revu sur une vraie carte.

**À chacun son dossier** (Ardoise 0.17.0, depuis la 0.36.0) : `fs` et
`memoire` reçoivent `receive+tag` et reconnaissent chaque client à
l'étiquette qu'`init` pose sur sa poignée (son rang dans le manifeste ; le
client ne peut ni la changer ni la forger). `cargo xtask` tire de ces
rangs la table des clients (`ARDOISE_CLIENTS`, par exemple
`17:bureau:partage;15:reseau:prive:.reseau;16:reglages:prive:.reglages`
depuis la 0.39.0)
et la donne aux deux constructions d'`ardoised` : le bureau garde `home` ;
`reseau` et `reglagesd` n'ont que leur dossier `prive/<nom>` ; tout autre
appelant est refusé. Au premier démarrage d'un volume d'avant,
`home/.reseau` et `home/.reglages` passent dans ces dossiers (jamais
par-dessus un fichier déjà là). Un essai du manifeste vérifie que le
bureau n'a aucun moyen d'atteindre `prive/reseau` (son propre rang,
personne ne donne `endpoint:fs+give`, `reseau` ne donne rien) ; le scénario `prive` part
d'un volume de la 0.35.0, voit les fichiers repris et le bureau (image
d'essai) refusé par sept chemins (`..`, chemin absolu, `./..`, nom depuis
`home`…). **Limite** : les phrases restent en clair au repos, lisibles
par `ardoised` et par qui lit la partition ; le chiffrement viendra avec
Obsidienne et Onyx. Scénarios : `reglages` (deux démarrages sur
la partition d'essai : thème clair et schéma Ardoise choisis au clavier,
le bureau renaît clair, le fichier relu sur l'hôte) et `reseau` (le
panneau Réseau montre « Connecté par câble — adresse 10.0.2.15/24 », que
`reseau` écrit aussi au journal). Le Wi-Fi réel ne se prouve pas en CI.

**Le bureau sur la carte** (Quartz 0.32.0, Jaspe 0.66.0, depuis la
0.37.0) : `quartz-gpud`, seul à tenir la classe des cartes d'affichage
(`registry:0x038000`), prête au bureau, seul à l'appeler (`endpoint:gpu`), une
image de balayage. Le bureau compose toujours sur le processeur, opaque et
sans effet, recopie zone par zone dans l'image prêtée et ne présente que
les zones abîmées ; le curseur est celui de la carte. Définition changée
ou pilote relancé : l'image est reprise et tout recomposé ; pilote mort :
retour au tampon du micrologiciel, puis la carte reprise au battement
suivant. Journal : `bureau: card 1360x768 taken, generation …`,
`bureau: first frame on the card …`, `bureau: hardware cursor 64x64 shown
at X,Y`, `bureau: card lost, back to the firmware screen`. Sans carte
(toute machine réelle à ce jour) : `gpu: no virtio-gpu card, serving none`,
et le bureau reste sur le tampon du micrologiciel. Scénarios
`carte` (image de la carte identique au pixel à celle du micrologiciel),
`carte-curseur`, `carte-taille` (2560 × 1600 demandé par VNC) et
`carte-mort`.

**Le HTTPS** (Tourmaline 0.6.0, Onyx 0.16.1, Basalte 0.26.0, depuis la
0.38.0) : `reseau` porte le client TLS 1.3 de Tourmaline (`rustls` sans
entrée-sortie sur le fournisseur d'Onyx), par le module
`silex_reseau::https` : une configuration qui ne croit que la racine
donnée (`trusting`), et une sonde qui mène la poignée de main sur le TCP
de la pile, demande `GET /` et lit la réponse. Le hasard est celui du
processeur (`rdrand`, lu sans capacité ; pas de service d'entropie, qui
n'aurait pas d'autre source) ; l'heure est celle que le chargeur lit dans
l'horloge de la machine, publiée par Basalte (pas de service de l'heure,
aucune capacité `clock` donnée) ; sans l'un ou l'autre, rien n'est
accepté. Scénario `reseau` : trois serveurs HTTPS que `xtask` ouvre sur
l'hôte, derrière `guestfwd` (10.0.2.100:443, 444, 445), avec une autorité
d'essai tirée dans `target/silex/tls/` (jamais commitée) dont seule
l'image d'essai porte la racine (entrée `reseau-racine-essai`) ; la page
au certificat valable est lue (jeton de la partie), le certificat expiré
et celui d'une autre autorité sont refusés, vérifié des deux côtés
(depuis la 0.40.0, Tourmaline 0.7.0 : le serveur reçoit l'alerte
`certificate_expired`, puis `unknown_ca`). Rien de cela sur matériel
réel, et l'image livrée ne fait encore aucune connexion HTTPS.

**Un Terminal, des quotas, une entrée de l'image** (0.41.0 ; Jaspe
0.67.0, Ardoise 0.18.0, Basalte 0.29.0). *Terminal* s'ouvre du lanceur
(« nal », Entrée) et montre la grille de Jaspe (JetBrains Mono, 80 × 24,
sélection, copie et collage, historique) ; **provisoire** : Basalte n'a
ni pseudo-terminal ni interpréteur, et ne laisse pas relire le journal,
donc chaque fenêtre est la session d'écho de Jaspe, qui répète ce qu'on
tape et ne lance rien. Le scénario `terminal` l'ouvrait, tapait,
effaçait et validait, et vérifiait l'écran au point près en 1360 × 768
et en 2560 × 1600 (remplacé en 0.43.0 par `terminal-journal`). *Quotas* : la table des clients d'`ardoised` porte un quota
par client (`2G/200000` au bureau, `256K/32` à `reseau` et à
`reglages`) ; la place des deux dossiers privés est gardée, si bien que
remplir la partition depuis Fichiers n'empêche plus d'enregistrer
réseaux et réglages (limite L6 levée). *Entrée de l'image* : `reseau`
tient `boot-entry:reseau-wifi` au lieu de `boot-image` et ne voit plus
ni le micrologiciel ni la table de l'image ; le pilote Wi-Fi a gardé
`boot-image` jusqu'à la 0.42.0 (Quartz 0.34.0, limite L1 levée).
Basalte 0.29.0 refuse toute mémoire à la fois écrivable et exécutable :
rien dans l'assemblage n'en demandait.

**Chacun sa classe, rien que son entrée** (0.42.0 ; Quartz 0.34.0, Jaspe
0.68.0). *Classes PCI* : le manifeste donne à chaque pilote la classe
exacte de son contrôleur (`xhci` 0x0c0330, `nvme` 0x010802, `net`
0x020000, `wifi` 0x028000, `gpu` 0x038000) ; deux services ne tiennent
jamais la même, et le pilote Wi-Fi ne peut plus réclamer la carte
filaire. L'inventaire n'a plus de capacité matérielle. Le journal du
gestionnaire dit `given to class 02.00.00` (et non plus `given to mask`).
*Micrologiciel* : le pilote Wi-Fi lit le sien par `boot-entry:rtw8851b_fw`
(le fichier de l'hôte, jamais versé au dépôt ; depuis la 0.48.0,
seulement avec `--micrologiciel-realtek`) ; sans micrologiciel dans
l'image, `cargo xtask` retire la capacité et le pilote dit « no firmware
in the boot image ». Plus aucun service ne tient `boot-image`.
*Copier-coller* (Jaspe 0.68.0) : Fichiers copie, coupe et colle ; un quota
épuisé ou un volume en lecture seule ont chacun leur phrase, portée par
`FilesError::QuotaExceeded` et `ReadOnly` (scénario `copie-quota`).
Rien de tout cela n'est essayé sur une carte Wi-Fi réelle.

**Le Moniteur, le journal, la révocation, chaque puce à son pilote**
(0.43.0 ; Basalte 0.33.0, révision `9d6a8b3` de Quartz, Ardoise 0.21.0, Onyx 0.17.0,
Tourmaline 0.8.0, Jaspe 0.69.0). *Moniteur* : au lanceur (« mon »), il
lit les mesures du noyau par la capacité `stats` du bureau
(`silex_pilotes::mesures`) : occupation de chaque cœur, interruptions et
appels comptés, mémoire (noyau, pilotes, services), et chaque processus
vivant par son nom de section du manifeste, sa mémoire, son quota et ses
poignées. Ce que personne ne mesure encore — octets du réseau et du
disque, tampons de fichiers, appels par processus — est écrit
« non mesuré » (à zéro jusqu'à la 0.48.2 ; la mémoire du noyau est mesurée
depuis la 0.49.0), et le bureau le dit au journal
(`monitor: … are not measured, and said so`).
Scénario `moniteur` : la fenêtre change, trois mesures dont le compte des
appels croît, les services attendus dans la liste. *Terminal* : il montre
le journal du noyau (capacité `log-read` du bureau,
`silex_pilotes::journal`), en lecture seule, octets perdus dits ;
scénario `terminal-journal` : une touche ne change rien, la mort du
pilote PS/2 fait paraître des lignes neuves. Seul le bureau tient
`stats` et `log-read` (essai sur les quatre manifestes). *Droits par
puce* (révision `9d6a8b3` de Quartz, dernière version publiée : 0.34.0) : la table `systeme/manifestes/puces.txt`, posée
dans chaque image comme entrée `chip_rights` et lue par le seul
gestionnaire, donne au pilote Wi-Fi (`registry:0x01028000`) la seule puce
RTL8851B ; scénario `puces` : un contrôleur « autre » d'un autre
fabricant (leurre `rocker` de QEMU) n'est confié à personne. Le
gestionnaire garde 1 Mio de quota, dont il paie désormais les tables de
l'IOMMU (412 Kio mesurés par Quartz au moins). *Révocation* (Tourmaline
0.8.0) : `reseau` passe à Tourmaline les listes de révocation qu'il a ;
dans cette version, seule celle de l'autorité d'essai, dans l'image
d'essai (entrée `reseau-revocation-essai`) ; un certificat absent des
listes était alors accepté (politique laxiste de la 0.43.0 à la 0.46.2 ;
politique stricte depuis la 0.47.0, voir plus bas). Scénario `revocation` : le certificat révoqué est
refusé, le serveur voit l'alerte `certificate_revoked`. *Fichiers* : le
pont des refus d'Ardoise 0.21.0 vers Jaspe nomme chaque cas (volume
verrouillé ou à l'intégrité rompue : « indisponible » tant que Jaspe n'a
pas de cas « verrouillé ») ; l'explorateur trie lui-même ses listes, dont
l'ordre n'est plus celui des noms. **Limites** : pas de téléchargement des
listes de révocation publiques ; volume non chiffré à cette version (il se
chiffre à la demande depuis la 0.45.1) ; rien de tout cela n'est essayé sur matériel réel.

**Ce qui casse, repris ou dit** (0.44.0 ; Ardoise 0.21.1 et Galet 0.11.0, autres frères inchangés ; manifeste `dependances.toml` de Grès 0.5.0). *Réseau* : quand
le pilote de la carte meurt et qu'`init` le relance, `reseau` rouvre le
port et redonne la fenêtre (`Port::recover` : essai aussitôt, puis délais
doublés de 100 ms à 2 s au plus ; arrêt pour de bon si le pilote n'a pas
de carte) ; prouvé sur l'hôte (deuxième bail sans refaire le
gestionnaire), pas sous QEMU, faute de mort sur commande dans
`quartz-netd`. *Volume* : partition absente, refusée (avec sa raison, lue
au journal du noyau) ou verrouillée sont dites à part dans l'explorateur et
Réglages ; une partition là mais refusée ou verrouillée l'est aussi par un
bandeau dès la première image, avant tout enregistrement. *Clé* : préparée
et relue dans `silex-nouvelle/`, posée en gardant la version d'avant dans
`silex-precedente/`, reprise par `cargo xtask cle --out <dossier>
reprendre` après une coupure. *Intégration* : copies des frères relues
contre les objets Git, protocole des blocs comparé entre les deux Quartz,
détenteurs de chaque droit matériel listés par un essai, une seule
échéance dans l'attente d'un écran, table des révisions tirée de
l'épinglage. *Mesure* : `reseau` au repos prend de 0,07 à 0,15 % d'un cœur sous KVM
(scénario `reseau-repos`) ; pas de cadence adaptative.

**Vos fichiers sous une phrase** (0.45.0 ; Jaspe 0.70.0, Ardoise 0.21.5 et Quartz 0.35.2,
autres frères inchangés). Sur la partition d'essai, le bureau ouvre au
démarrage le dialogue de déverrouillage de Jaspe : un volume en clair
propose « Protéger vos fichiers » (phrase deux fois, case « Je
comprends », puis la clé de secours, à noter, jamais remontrée) ; un
volume fermé demande la phrase ou la clé de secours ; « Plus tard »
(Échap) ferme le dialogue. Silex reformate lui-même la partition, chiffrée
(Ardoise, cryptographie d'Onyx, Argon2id sur 64 Mio : quota du service de
fichiers porté à 104 Mio). Le bureau est le seul client des clés. Une
coupure après chacune des cinq étapes de l'activation (`ardoised` d'essai,
jamais livré) laisse l'un des quatre états attendus : le volume d'avant,
une partition reformatée en clair, un volume neuf vide, ou le volume
chiffré que la phrase ouvre (scénarios `chiffre-coupure-<étape>`).
**Attention** : L'activation du chiffrement est faite pour être essayée sous QEMU et sur la partition d'essai : ne vous y fiez pas pour des données réelles (rien essayé sur matériel réel ; réseau Wi-Fi enregistré relu dès le déverrouillage, mais les phrases Wi-Fi qu'il tient ne sont oubliées qu'au plus 2 s après un verrouillage).
Depuis la 0.46.0 (Jaspe 0.72.0), « Réglages › Sécurité » change la
phrase, donne une nouvelle clé de secours (l'ancienne n'ouvre plus rien,
fichiers rescellés d'un coup par Ardoise) et verrouille à la demande
(`reglagesd` revient alors aux valeurs de départ et `reseau` oublie les
phrases Wi-Fi qu'il tient, jusqu'à la phrase ; ce n'est pas un
verrouillage d'écran ; depuis la 0.48.3, Fichiers et Notes se vident au
verrouillage, un texte modifié de Notes est gardé en mémoire sans être montré) ;
réglages relus dès le déverrouillage. Chaque phrase ou clé de secours
fausse retarde l'essai suivant (1 s, doublé à chaque échec, 30 s au
plus, compté en mémoire, remis à zéro au redémarrage), en plus du coût
d'Argon2id (environ 0,5 s sous QEMU/KVM (0,4 à 0,6 s de la touche Entrée à la réponse au journal, six mesures au dixième de seconde près, scénario `chiffre`) par essai). Un état des clés illisible vaut fermé,
jamais ouvert : relu au démarrage, puis bandeau ; le bureau
relit l'état quatre fois par seconde depuis la 0.48.3, et le bandeau
s'efface dès qu'une relecture réussit (scénario `cles-illisibles`). La 0.45.0 renvoyait à tort à une
entrée « Déverrouillage » du lanceur, qui n'a jamais existé. Une relecture indépendante de la
0.45.0 a été suivie avant publication : phrase et clé de secours effacées
des tampons du client (Ardoise 0.21.5), effacement unique non éliminable,
secrets d'essai cherchés aussi sous forme brute sur la clé. La 0.45.0
n'a pas été étiquetée : sa clé ne se fabriquait pas dans un arbre neuf
(0.45.1, voir le CHANGELOG).

**Une liste refusée ne laisse rien passer** (0.47.0 ; Tourmaline 0.9.0).
Ce qui suit ne vaut que pour l'**image d'essai**, seule à mener HTTPS
(sa sonde, contre l'autorité d'essai) : **l'image livrée n'a aucun client
HTTPS**, ne fait aucune connexion sécurisée et ne juge donc aucune
révocation. La sonde juge sous la politique **stricte** : un certificat
dont l'émetteur n'est couvert par aucune liste est refusé (scénario
`revocation-etrangere` : avec la liste bien formée d'une autre autorité,
la page et le certificat révoqué sont refusés, `RevocationUnknown`,
alerte `unknown_ca` vue par le serveur). Une liste refusée à l'entrée
(scénario `revocation-tronquee`), des listes de plus de 128 Kio ensemble
(`revocation-trop-grande`) ou aucune liste : rien n'est cru, la sonde
ne se fait pas, chaque refus est dit au journal. Sans liste dans l'image
d'essai, `init` ne lance même pas `reseau` (`revocation-absente`) ; le
refus sans liste est joué sur l'hôte. Borne de 128 Kio : faire la
configuration demande un pic d'environ 10,6 fois la taille des listes
(mesuré sur l'hôte), le tas de `reseau` fait 4 Mio, et une liste de
256 Kio l'a fait mourir sous QEMU ; une liste de près de 128 Kio est
prise et juge (`revocation-grande`). **Limites** : aucune liste publique
téléchargée ; le tas de la session TLS, en plus du pic de configuration,
n'est pas mesuré, ni le surcoût de l'allocateur de Basalte ; rien sur
matériel réel.

**Ce que le premier essai avec Wi-Fi sur un portable a montré** (0.48.1).
Le 24 décembre 2026, une clé faite des briques les plus récentes a démarré
jusqu'au bureau, s'est connectée en Wi-Fi (puce Realtek, WPA2, adresse par
DHCP) et a gardé le réseau sur la partition d'essai ; l'écran est resté en
800 × 600. Les défauts relevés qui sont ceux de l'assemblage sont corrigés
ici : journal qui nommait le réseau, sections vides de Matériel, mémoire du
noyau déduite et fausse, Grès absent de la liste des briques d'une clé. Les
corrections n'ont pas encore été revues sur ce portable.

**Remonter le fil** (0.50.0 ; Jaspe 0.83.0). *Terminal* a une barre de
défilement ; un cran de molette y vaut trois lignes, et la molette défile
enfin dans toutes les fenêtres. Il se règle (Réglages › Terminal) : taille du
texte, couleurs, curseur, historique, avec un aperçu ; les fenêtres ouvertes
suivent aussitôt. *Niveaux* : novice, intermédiaire ou expert (Réglages ›
Général) ; chaque réglage est expliqué pour le niveau choisi, et ce qu'une page
cache est dit. *Aide* : « ? » dans la barre de titre, ou Silex + H.
*Verrouiller*, par Silex + L (sans protection, rien ne se ferme
et une fenêtre le dit), demande la mort du shell de chaque fenêtre et
efface écran, historique et texte copié ; une commande en cours est perdue. À
l'ouverture du volume, un shell neuf est demandé pour les fenêtres dont le
shell vivait encore et pour celles ouvertes en attendant ; refusé pour de bon,
la fenêtre dit pourquoi et montre le journal ; tant qu'un shell d'avant n'est
pas mort, elle attend. Le raccourci est pris quand l'écran a la
main : une opération de clés ne l'en prive pas, un service de fichiers, de
réglages ou de réseau lent si, 5 à 10 secondes par échange (dette J-BOUCLE).
Une phrase déjà partie au moment de verrouiller peut ouvrir le volume un court
instant, bureau fermé (dette A-ANNULE). *Clés* : le bureau reste servi pendant
que le service calcule ou refait une clé, mais fichiers et réglages ne
répondent guère ; une clé de secours neuve est rendue au bureau avant
la fermeture qui suit ; le dialogue dit l'issue (acquis, ancien secret resté,
non confirmé, réponse perdue) et la garde jusqu'à « Terminer » ; d'ici là ni
seconde clé, ni changement de phrase, ni protection ne part, déverrouiller
reste permis. Bureau verrouillé, la clé neuve n'est montrée nulle part, et la
phrase la ramène. Elle n'est qu'en mémoire : éteindre avant de l'avoir notée
prévient, un arrêt brutal la perd. *Fichiers* : un changement parti
et resté sans réponse est dit non confirmé, ni fait ni manqué. *Souris* : vitesse, accélération, sens et lignes du défilement,
main gauche, délai du double-clic. *Échelle* : « Garder cette échelle ? »,
retour à l'ancienne après dix secondes sans réponse ; aucune fenêtre ne sort
plus de l'écran. *Mémoire* : une fenêtre qui n'y tient pas est refusée et le
panneau le dit, au lieu d'arrêter le bureau, dont le tas passe de 128 à
232 Mio. Il faut 480 Mio de mémoire, 592 avec un shell. Scénarios
`defilement`, `terminal-reglages`, `terminal-memoire`, `cle-montree`,
`cle-premiere` et `cle-arret`. *Copies* : préparées dans « copie
incomplète N », puis nommées d'un seul geste sans remplacer ce qui porte déjà
le nom ; une copie manquée reste sous son nom de travail (scénario
`copie-concurrente`). Limites : pas de fichier copié dans un dossier dont le
chemin dépasse 105 octets, et deux programmes qui écrivent le même nom au même
instant ne sont pas départagés (dette A-NOMS). Une copie fige le bureau jusqu'à
sa fin, et Silex + L tapé pendant ce temps peut être perdu (dette J-BOUCLE).

**Un shell dans Terminal** (0.49.0 ; Basalte 0.37.0, Jaspe 0.75.0, Ardoise
0.22.0, Grès 0.7.0 ; nacre 0.3.0 depuis la 0.63.0). L'image livrée et la clé portent `nacre`,
port de brush (MIT, `LICENCE.nacre.txt` ; bibliothèques qu'il lie :
`LICENCES-TIERCES.txt`, tous deux joints), pris tout fait de sa publication
et refusé sous toute autre empreinte. Le service `terminald`
([`systeme/terminal`](systeme/terminal)) en lance un par fenêtre, deux au
plus, derrière un pseudo-terminal (`gres-pty`), à la priorité des
applications : une boucle sans fin ne fige pas le bureau ; un `terminald`
muet le retarde de 5 secondes au plus à l'ouverture d'une fenêtre, d'une
seconde ensuite, jamais à sa fermeture. « Verrouiller maintenant » ferme les shells. Le bureau n'a que
son point d'appel ; le shell n'a que son terminal, les fichiers partagés et
56 Mio, enfants compris. Commandes intégrées, scripts et tubes entre elles ;
le shell ne peut lancer aucun programme. Depuis la 0.63.0, il a ses commandes
de fichiers : `ls`, `cat`, `cp`, `mv`, `rm`, `mkdir`, `rmdir`, `touch`, `head`,
`tail`, `wc`, `stat` et `clear`, sans droit de plus. Pas encore : `-r`,
remplacer un fichier par `cp` ou `mv`. `cp`, `mv`, `rm`, `rmdir` et `touch`
refusent un chemin qui passe par `..`. Sans shell, la fenêtre montre le journal et dit pourquoi. Le
scénario `shell` joue l'image livrée : `echo 42 $((6*7))` et un tube lus à
l'écran, `^C` sur une ligne puis sur une boucle sans fin, un fichier écrit et
relu sur le disque, les commandes de fichiers et le refus de `..`, trois fenêtres, une fermée en pleine sortie sans fin,
qui rend sa place. *Clés* : un
changement de phrase ou de clé de secours que le disque n'a pas confirmé, ou
dont l'ancien secret n'a pas pu être effacé, ou dont la réponse s'est
perdue, est dit par un bandeau ; la clé
neuve est montrée chaque fois qu'elle est rendue (essais de l'hôte ; aucun scénario ne
fait refuser le disque). *Moniteur* : la mémoire du noyau est mesurée.

**Le mode du menu jusqu'au bureau** (0.49.1 ; Galet 0.11.2). Sur une
machine dont le micrologiciel remettait un petit mode d'écran après le menu,
le bureau démarre dans le mode choisi au menu (mode natif de la dalle) ; vu
sur une machine réelle le 25 décembre 2026. Le menu dit « Silex (noyau X) ».

**Les briques du 24 décembre** (0.48.3 ; Basalte 0.35.0, Galet 0.11.1,
Jaspe 0.74.0, Quartz 0.39.2, Ardoise 0.21.8, Tourmaline 0.14.0, Onyx
0.18.0). *Moniteur*
écrit « non mesuré » là où personne ne mesure (mémoire du noyau, réseau,
disque, tampons de fichiers, appels par processus), et la mémoire libre
que le noyau compte. *Matériel* écrit « Aucun » quand un service répond
sans rien trouver. *Dossiers privés* : sur un volume chiffré **activé
depuis cette version**, le dossier privé d'un service est lié à son nom ;
deux dossiers échangés disque éteint sont refusés (prouvé par les essais
d'Ardoise, pas encore par un scénario). Un volume chiffré plus ancien se
lit et s'écrit comme avant, sans cette protection : `ardoised` le dit au
journal à chaque ouverture (scénario `chiffre-non-lie`) ; pour l'avoir,
reformater la partition **avec une phrase nouvelle**. *Résolution* :
Galet 0.11.1 essaie d'autres modes quand celui de la dalle est refusé ;
l'effet sur le portable n'est pas prouvé. *Réseau* (Tourmaline 0.10.0 à
0.14.0) : Silex ne répond plus à ce qu'il n'a pas demandé (ni ping, ni
port fermé) ; une connexion sans réponse est abandonnée et rend sa place ;
un réseau retenu ne se rejoint plus sous une sécurité plus faible ; un
bandeau le dit quand l'utilisateur le demande (la reconnexion automatique
l'ignore en silence). Volume encore fermé au démarrage, les réseaux
retenus ne sont pas connus : un jumeau ouvert peut alors être rejoint à la
demande, et un bandeau prévient. Au déverrouillage, il est oublié, la
phrase retenue reste, et la coupure n'est annoncée que confirmée par la
carte ; sinon plus aucune trame ne passe par `reseau` et un bandeau le dit.
Le fichier des réseaux retenus est relu juste avant chaque écriture : un
réseau protégé qu'il porte n'y est pas remplacé par un réseau ouvert du
même nom, et un fichier abîmé n'est pas réécrit. **Dettes de sécurité** : la politique réseau par
application n'est pas branchée ; le compteur de la clé de groupe Wi-Fi
n'est pas transmis au pilote, qui ne rapporte pas l'élément de sécurité de
la balise (Quartz) ; l'aléa
de TLS vient de `rdrand` seul, toléré pour l'essai et non conforme ; à
remplacer avant tout client HTTPS dans l'image livrée
([revue](docs/audit/2026-12-19-assemblage.md)).

**La carte Intel initialisée, hors de la clé** (0.48.0 ; Quartz 0.39.1,
Tourmaline 0.9.1). Avec le micrologiciel et le PNVM d'Intel dans
l'image, `quartz-iwld` initialise l'AX211 (ALIVE, PNVM donné, NVM et
adresse lues) puis la rend et s'arrête : ni balayage, ni association, ni
émission. Prouvé sur une vraie carte par le banc VFIO de Quartz (24/12,
images de `3ba6882`), jamais par l'assemblage. Ces fichiers ne sont
**jamais dans la clé publiée** ni dans le dépôt : on les désigne soi-même
à la construction, par une option explicite (`cargo xtask build
--micrologiciel-intel`, avec `SILEX_IWL_UCODE` et `SILEX_IWL_PNVM` ;
licence `LICENCE.iwlwifi_firmware` à joindre si l'on distribue l'image),
et alors seulement le pilote reçoit `boot-entry:iwl_ucode` et
`boot-entry:iwl_pnvm`. Sans l'option, les variables sont ignorées et
c'est dit ; `cargo xtask cle` refuse l'option et vérifie qu'aucune entrée
`iwl_*` n'est dans la clé. Les fichiers sont lus bornés et vérifiés par
l'analyse du pilote. **Le micrologiciel Realtek suit la même règle** :
il n'entre plus que par `--micrologiciel-realtek`, qui exige aussi sa
licence (`SILEX_WIFI_LICENCE`, sinon `LICENCE.rtlwifi_firmware.txt`
installé), copiée sur la clé avec `MICROLOGICIELS.txt` ; jusqu'à la
0.47.0, celui de la machine de construction entrait sans rien demander.
La clé de la CI n'a aucun micrologiciel (« clé : aucune entrée iwl_ucode,
iwl_pnvm ni rtw8851b_fw dans l'image », cherché par la CI). Scénarios : `wifi-intel-absente` (image livrée :
« no firmware in the boot image », arrêt propre) et `wifi-intel-essai`
(image d'essai avec les fichiers d'essai de Quartz, rien d'Intel : le
pilote les reçoit et les lit, puis, sans carte, s'arrête). La borne de
128 Kio de listes de révocation de `reseau` est jugée à la
construction, depuis la 0.48.3, par la règle de Tourmaline (0.9.2 et suivantes) : au
pire 2,1 Mio pour les listes et 512 Kio pour une session TLS, dans les
trois quarts de son tas de 4 Mio (la règle de la 0.9.1, écrite ici
jusqu'à la 0.48.2, donnait 1,6 Mio : elle était fausse). **Limites** : la carte n'est initialisée que par
le banc de Quartz (VFIO sous QEMU, rien sur Silex nu) ; le tas de la
session TLS n'est pas mesuré par l'assemblage (chiffre de Tourmaline).

**Revue de sécurité** (0.40.0) :
[`docs/audit/2026-12-19-assemblage.md`](docs/audit/2026-12-19-assemblage.md)
passe chaque service en revue (capacités, quota, entrée hostile venue
d'un autre service). Défauts corrigés : le fichier des réseaux gardés
n'est plus lu en partie au-delà de 64 Kio (un réseau à la phrase
tronquée pouvait être adopté) ni écrit au-delà ; le scénario `reseau`
exige les alertes TLS. Limites renvoyées aux frères, toutes levées
depuis : volume sans quota par client (0.41.0), `boot-image`, classe PCI
entière, inventaire à racines (0.42.0), `call` sans échéance (L2, 0.43.0 :
`arret` attend le pilote Wi-Fi 2 s au plus, le bureau attend `arret` 5 s
au plus).

**Sans aiguillage** (Basalte 0.27.0, depuis la 0.39.0) : un service de
Basalte reçoit jusqu'à 32 capacités. À cette version, le bureau en tenait
onze (quinze depuis la 0.49.0) — l'écran,
son journal et les points d'appel des deux pilotes d'entrées, des deux
services de fichiers, du pilote de la carte, de l'inventaire, de
`reglagesd`, de `reseau` et d'`arret` — et appelait déjà chacun directement ;
le processus `aiguillage`, qui les tenait à sa place, est supprimé avec
sa section du manifeste et son code. Chaque processus de Silex lit ses
poignées par leur capacité (`Cap::Endpoint(service("gpu"))`, indice du
service calculé à la compilation par `silex_pilotes::manifeste`, comme
Basalte le range), jamais par leur rang. Autorité, à la
0.39.0 : 72 capacités en 18 processus, contre 75 en 19 avant (0.49.0 : 90
en 21) ; `cargo xtask` vérifie que chaque service
n'a que ce qu'il utilise (pour les processus de Silex, exactement ce que
leur code lit). Un aller-retour du bureau à `reglagesd` (demande d'état,
image d'essai, sans KVM) passe d'environ 77 µs à 42 µs.

**Le Wi-Fi** (Quartz 0.29.0, depuis la 0.30.0) : le pilote `quartz-wifid`
(puce RTL8851B, porté de `rtw89` de Linux sous BSD-3-Clause) reçoit sa
carte du gestionnaire de périphériques (classe 02.80), lit le
micrologiciel de Realtek dans l'image de démarrage (entrée
`rtw8851b_fw`, que `cargo xtask` prend, avec `--micrologiciel-realtek`
seulement depuis la 0.48.0, dans `SILEX_WIFI_FW` ou dans
`/usr/lib/firmware/rtw89/` ; jamais dans un dépôt) et sert la carte à `reseau`
par le même protocole des trames, avec balayage, association et clés.
`reseau` prend la carte virtio-net si elle est là, sinon le Wi-Fi : il
balaye, choisit le réseau enregistré (entrée `reseau-wifi` de l'image,
fichier de deux lignes `ssid=…` et `psk=…` désigné par
`SILEX_WIFI_RESEAU` au moment de construire ; **la phrase de passe est
alors en clair sur la clé**), s'associe, mène WPA2-Personnel (supplicant
de Tourmaline, clés CCMP posées dans la carte), puis DHCP et DNS. Éprouvé
avec la carte réelle prêtée à QEMU : balayage actif, trois des quatre
points d'accès que Linux voyait au même moment, mêmes BSSID ; puis
(0.31.0) association, WPA2, bail DHCP, nom résolu et réponse HTTP d'un
serveur d'Internet ; Tourmaline 0.4.0 (0.32.0) vérifie le MIC du message 3
sur les octets reçus, que la 0.3.0 rejetait chez un vrai point d'accès ;
depuis la 0.33.0, l'arrêt passe par `arret`, seul à tenir la capacité
d'arrêt, qui fait d'abord éteindre la carte (Quartz 0.28.0) ; depuis la
0.34.0 (Basalte 0.18.0, Quartz 0.29.0), la mémoire DMA de la carte n'est
ouverte qu'à elle dans l'IOMMU, éprouvé sous QEMU avec `intel-iommu` et la
carte prêtée ; sur une machine sans IOMMU Intel (ou dont la DMAR est
inutilisable), la carte peut encore écrire partout en mémoire, et les
interruptions ne sont pas remappées : à n'essayer sur une machine réelle
qu'en connaissance de cause.

### Révisions assemblées

Révisions assemblées par cette version (source :
[`dependances.toml`](dependances.toml), vérifié par `gres-dependances` de Grès 0.5.0) :

<!-- révisions : tirées de dependances.toml par xtask (pins::table) -->
Publication vérifiée le 2026-12-28.

| Projet | Version | Révision | Publication |
|---|---|---|---|
| Ardoise | 0.22.0 | `9be8124` | étiquette `v0.22.0` |
| Basalte | 0.44.1 | `0426086` | étiquette `v0.44.1` |
| Galet | 0.11.2 | `d6d8fb8` | étiquette `v0.11.2` |
| Jaspe | 0.89.0 | `d91eee5` | étiquette `v0.89.0` |
| Onyx | 0.18.0 | `d86354a` | étiquette `v0.18.0` |
| Opale | 0.14.0 | `c08ea17` | étiquette `v0.14.0` |
| Quartz | 0.51.1 | `1a756a6` | étiquette `v0.51.1` |
| Tourmaline | 0.14.0 | `8d418e1` | étiquette `v0.14.0` |
<!-- fin des révisions -->

Onyx : Tourmaline 0.14.0 prend la 0.18.0 par `git` (étiquette `v0.18.0`) ;
le `[patch]` de `Cargo.toml` la remplace par la copie épinglée, la même. Version publiée plus
récente que l'épinglage (au 2026-12-26) : aucune ; Grès est à la 0.7.0
(`v0.7.0`).

```sh
outils/freres.sh                  # copies épinglées des dépôts frères (une fois, puis à chaque épinglage)
cargo fetch --locked --manifest-path freres/basalte/Cargo.toml # crates.io, pour le verrou de Basalte
cargo fetch --locked --manifest-path freres/galet/Cargo.toml   # dépendances git de Galet (en ligne, une fois par épinglage)
cargo fetch --locked --manifest-path freres/quartz/services/Cargo.toml   # Grès, pour le relais d'écriture
cargo fetch --locked --manifest-path freres/ardoise/services/Cargo.toml  # Grès, pour ardoise-disk
cargo fetch --locked              # Grès, pour l'outil d'assemblage ; smoltcp, rustls et ce que prend Onyx, pour reseau
cargo xtask build                 # construit tout, pose l'ESP dans target/silex/esp
cargo xtask run                   # la même chose, puis QEMU dans une fenêtre
cargo xtask run --carte           # la même, avec une carte graphique qui sait dessiner (Venus) :
                                  # Réglages › Apparence › « Dessin par la carte graphique » › Oui,
                                  # et les fenêtres prennent une ombre ; ce qui manque à l'hôte est dit.
                                  # Deux fenêtres QEMU (SDL) : le bureau, et l'écran du démarrage
cargo xtask capture [fichier.png] # démarre sans fenêtre, capture le bureau
cargo xtask test [scénario…]      # scénarios bureau, clavier, clavier-seul, souris, arret, sans-ps2, usb, usb-clavier, touches-tenues, touches-tenues-usb, phrase-montree, fichiers, disque, notes, notes-question, notes-plein, copie-quota, materiel, materiel-complet, fichiers-mort, grand-ecran, mode-sur, diagnostic, mode-choisi, mort, fichiers-gardes, coupure, partition-etrangere, reseau, reseau-repos, reglages, prive, carte, carte-curseur, carte-taille, carte-mort, shell, copie-concurrente, defilement, terminal-memoire, terminal-reglages, terminal-journal, moniteur, revocation, revocation-tronquee, revocation-absente, revocation-grande, revocation-trop-grande, revocation-etrangere, puces, igd-sans, igd-avec, wifi-intel-absente, wifi-intel-essai, cles-illisibles, chiffre, chiffre-ancien-clair, chiffre-sans-alea, chiffre-coupure-alea, chiffre-coupure-superblocs, chiffre-coupure-blocs, chiffre-coupure-construit, chiffre-coupure-active, chiffre-ferme-sans-alea, chiffre-coupe-sans-alea, chiffre-secours, chiffre-non-lie, verrouiller, cle-montree, cle-premiere, cle-arret, wifi-journal, opale, opale-verrou, opale-verrous-4k, opale-fenetres, opale-fenetres-4k, opale-ferme-4k, opale-partage, opale-partage-4k, opale-secret, opale-mort, opale-mort-partage, opale-reprise, opale-menteur, opale-muet
                                  # et, seulement par leur nom, les mesures de fluidité : fluidite, fluidite-4k, fluidite-opale, fluidite-opale-4k, fluidite-opale-nue, fluidite-opale-nue-4k, fluidite-fenetres-4k
cargo xtask cle --out <dossier>   # clé d'essai : ESP, SHA256SUMS, LISEZMOI.md
outils/cle-arbre-propre.sh               # clé depuis un arbre git neuf, comme un utilisateur
outils/cle-recente.sh [--local] [--usb] [--micrologiciel-realtek]  # clé avec la dernière version de chaque brique, essayée jusqu'au bureau
cargo test                        # tests de l'hôte (xtask, silex-pilotes)
```

**En ligne**, le travail `assemblage` de la CI clone les projets frères aux
révisions épinglées, passe la porte du code de l'assemblage (fmt, clippy,
essais de l'hôte), construit l'image, joue les scénarios sous QEMU
sans KVM (ceux de la carte qui dessine sont sautés, et nommés) et fabrique
la clé d'essai ; `terminal-memoire`, le plus long, a son travail à part
(`--sauf` le retire de la suite). `assemblage` échoue tant qu'une révision
épinglée n'est pas publiée chez son projet. Les constructions de `cargo
xtask` sont hors ligne : les crates que Galet prend par `git` (Basalte,
Jaspe, à des révisions figées), Grès et la crate de crates.io que porte le
verrou de Basalte (`rustc-std-workspace-core`, jamais construite) doivent
être dans le cache de cargo, d'où les `cargo fetch` ci-dessus. `cargo xtask cle` refuse une
image qui porte un programme d'essai (marque `TEST-BUILD`).

Options de `run`, `capture` et `test` : `--mode <L>x<H>` choisit le mode
d'écran (répétable pour `test` ; `--mode tous` joue 832 × 624, 1360 × 768,
1920 × 1080 et 2560 × 1600 ; le chargeur prenant le plus grand mode offert,
un mode n'est obtenu que s'il est le plus grand de sa mémoire vidéo), `--tcg` se passe de KVM, `--memoire <Mio>` change la mémoire
(768 par défaut), `--sans-ps2` retire le contrôleur i8042 de la machine.
Pour `test`, `--sauf <scénario>` (répétable) joue la suite entière moins
celui-là ; il ne se combine pas avec des scénarios nommés.
Le scénario `clavier-seul` n'envoie aucun événement de souris : il déplace
une fenêtre par la touche Silex et les flèches, puis la ferme par Silex + Q.
Le scénario `arret` demande l'arrêt par Silex + Maj + Q, choisit
« Éteindre » dans la confirmation (Tab, Entrée) et attend que la machine
s'éteigne.
Le scénario `mode-sur` fait Échap puis Entrée dans le menu du chargeur, sur
une machine qui offre jusqu'à 2560 × 1600, et attend le bureau en 800 × 600.
Le scénario `diagnostic` prend la dernière entrée du menu, attend l'invite du
rapport d'écran, vérifie que le chargeur n'a pas continué seul et qu'il a
décrit les deux sorties graphiques d'OVMF, donne une touche, attend le
bureau, puis treize secondes de plus : la machine ne redémarre pas.
Le scénario `mode-choisi` appuie sur flèche droite dans le menu, puis
Entrée : le menu et le bureau sont dans le mode annoncé par la ligne
`boot: screen: … mode chosen by hand in the menu` (640 × 480 sous OVMF), qui
n'est pas celui que le chargeur avait retenu.
Le scénario `sans-ps2` démarre sans contrôleur et attend le bureau, « ni
clavier ni souris » au journal et le bandeau ; `fichiers` ouvre l'explorateur au
clavier, crée un dossier puis un fichier dedans, relit le dossier personnel
auprès du service et ouvre le fichier d'accueil (dans Notes) ; `notes` écrit
une ligne dans Notes, l'enregistre sous `essai.txt`, ferme la fenêtre,
rouvre le fichier depuis l'explorateur et retrouve la ligne au point près ;
`notes-question` demande l'arrêt devant un texte modifié : la question
paraît, la machine reste allumée, puis s'éteint à l'arrêt redemandé après
« Ne pas enregistrer » ; `notes-plein` (image d'essai : créer le dossier
`essai-plein` remplit le volume) enregistre un texte, remplit le volume,
tente d'enregistrer une ligne de plus, puis rouvre le fichier : l'ancien
texte, au point près ;
`materiel` ouvre
l'inventaire et fait défiler sa liste ; `fichiers-mort` (image d'essai) tue
le service de fichiers et attend le dossier personnel d'origine, bureau
intact ; `usb` et `usb-clavier`
rejouent la souris et le clavier seul sur une machine sans contrôleur PS/2,
à clavier et souris USB ; `touches-tenues` et `touches-tenues-usb` vérifient
qu'une touche tenue écrit mais ne répond à aucune question, et
`phrase-montree` qu'une phrase affichée se masque dès que son champ perd le
clavier et par Silex + L, volume fermé comme ouvert ; `grand-ecran` démarre en 3840 × 2160, le plus
grand écran que le bureau couvre en entier,
et attend le bureau sur tout l'écran ; `mort` tue le pilote PS/2 (image
d'essai à part, `target/silex/esp-mort`, jamais celle de la clé) et
attend que clavier et souris répondent de nouveau.

`SILEX_OVMF_CODE` et `SILEX_OVMF_VARS` désignent un autre micrologiciel ;
`SILEX_NO_KVM` force l'émulation. Sous KVM, les machines du banc
prennent `kernel-irqchip=split` : avec l'APIC émulé par le noyau de l'hôte,
un processeur virtuel arrêté dans le micrologiciel n'était parfois plus
réveillé par sa minuterie, et le menu du chargeur restait figé. **Le noyau construit est le noyau
livré**, dans l'ESP comme dans la clé d'essai : les lignes d'état du bureau
passent par sa capacité `log`, et les scénarios les lisent sur le port
série.

## Où est parti le code, et son historique

| Ce qui était ici | Où c'est maintenant | Historique |
|---|---|---|
| `kernel/`, `lib/*` (sauf `lib/bootmenu`), `user/`, `xtask/`, `Cargo.*`, `.cargo/`, `rust-toolchain.toml` | Basalte, mêmes chemins ; crates `silex-*` renommées `basalte-*` | le dépôt Basalte contient la révision `03a2c3e` (0.5.11) de ce dépôt telle quelle |
| `boot/`, `lib/bootmenu/`, `test/testos/` | Galet ; crates `galet`, `galet-bootmenu`, `galet-testos` | réécrit avec les fichiers (même contenu à la révision de Galet qui porte le message de `03a2c3e`) |
| `docs/plans/` (jalons 1.1 à 1.8), `docs/manual/` du noyau, `docs/dependencies.md` | Basalte, mêmes chemins | dans Basalte |
| Étapes 4 et 5 | Pyrite, `docs/design/` (mises à jour) | ici jusqu'à `03a2c3e` |
| Charte, jetons, polices et icônes du bureau | Jaspe, `design/` et `assets/` | ici jusqu'à `03a2c3e` ; la boîte à outils, dans Jaspe |

Tout reste lisible ici : `git show 03a2c3e:<chemin>` (branche `jalon-1.6`).
Les branches `main`, `jalon-1.4`, `jalon-1.5`, `jalon-1.6`, `jaspe-split`
et `bureau-hote` sont gardées telles quelles.

## Licence

MIT ou Apache-2.0, au choix ([`LICENSE-MIT`](LICENSE-MIT),
[`LICENSE-APACHE`](LICENSE-APACHE)) ; voir [`NOTICE`](NOTICE).
