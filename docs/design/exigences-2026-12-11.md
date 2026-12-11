# Exigences du 2026-12-11 — synthèse

> **Statut** : synthèse écrite le 2026-12-11, relue et versée dans le
> dépôt Silex le même jour ; les recommandations ci-dessous ont été
> **adoptées par le propriétaire le 2026-12-11** (section « Décisions »),
> le reste des documents de détail garde le statut de proposition.
> Détail : [01](comptes-et-connexion.md) comptes et connexion ·
> [02](tout-en-espace-utilisateur.md) audit « tout en espace utilisateur » ·
> [03](galet-sur-jaspe.md) Galet sur Jaspe · [04](effets-visuels.md) effets visuels.
> Ce que chaque projet doit aux autres en conséquence :
> [`../exigences-entre-projets.md`](../exigences-entre-projets.md).

## Les quatre exigences, mot pour mot

1. « Il faut que galet utilise l'ui de jaspe » → [03](galet-sur-jaspe.md).
2. « Prévoir transparence flou et micro effets 3d pour version future de
   jaspe » → [04](effets-visuels.md).
3. « Tout ce qui n'est pas dans basalte est exécuté et sandboxé en
   userspace » → [02](tout-en-espace-utilisateur.md), et le principe P1 de
   la [conception d'ensemble](2026-12-07-silex-os-design.md).
4. « Il faut un system d'user et de connexion » → [01](comptes-et-connexion.md).

## Décisions (décidé le 2026-12-11)

| N° | Décision | Où c'est porté |
|---|---|---|
| U1 | Comptes et sessions **dans Silex**, services `accountd` et `sessiond` ; nom de pierre « **Cornaline** » réservé si le sujet grossit | CE §8 ; plans de l'étape 3 (3.8) |
| U2 | Séquence d'attention **`Ctrl+Alt+Suppr` exigée avant toute saisie de mot de passe**, réglable par l'administrateur | 3.8, 6.5 |
| U3 | Mot de passe de **15 caractères au moins**, **8 avec TPM ou clé matérielle** | 3.8 |
| — | **Pas de super-utilisateur** : l'administrateur approuve chaque action après une nouvelle authentification | CE §2 et §8 ; 3.6 (`approve`) |
| — | **Identité d'un processus = (utilisateur, application)** ; **`permd` crée les domaines de quota à la première exécution, par utilisateur** (et non Géode à l'installation) | 3.6 ; exigence vers Géode |
| — | Jalons nouveaux **3.8** (connexion en console), **3.9** (chiffrement par utilisateur), **6.5** (connexion graphique) ; versions renumérotées (étape 3 : 0.16.0 – 0.24.0, étape 4 : 0.25.0 – 0.29.0, étape 5 : 0.30.0 – 0.36.0, étape 6 : 0.37.0 – 0.45.0, étape 7 : 0.46.0 – 0.53.0) | CE §5, É3 §19, É6 §17, index |
| G1 | Galet prend **l'apparence de Jaspe sous un plafond de 256 Kio** ; la variante retenue — tracé seul (03 §3) ou vraie boîte à outils réduite — sera **la plus complète qui tient dans ce plafond**, d'après la mesure en cours dans Jaspe | exigences J-G1 à J-G8 vers Jaspe ; Galet 0.2 |
| V1 | Le mot « **définitivement** » est retiré de la charte ; transparence, flou et micro-effets 3D sont **prévus pour une version future**, calculés par le **compositeur seul** | É6 (§2, 5.1, 14) ; exigence vers Jaspe (charte) |
| P1 | « Tout hors Basalte est confiné en espace utilisateur » devient le **principe numéroté P1** de la conception d'ensemble, avec la liste fermée de ce que Basalte garde, l'exception bornée de Galet, et chaque violation de l'audit inscrite comme travail à faire avec son jalon | CE §2 |
| Q1 (É2) | Jalon **IOMMU 2.5** retenu | É2 §18 (versé en 0.8.0) |
| — | **Géode** livre pour l'instant des signatures **Ed25519 seules** derrière une interface hybride : aucune implantation Rust post-quantique auditée au 2026-12-11 ; cible SLH-DSA-SHA2-128s ; écart provisoire assumé | exigences entre projets (Géode, `sysupdate`, Galet) |
| — | **Ardoise, format v2** : chiffrement authentifié par utilisateur réservé — bit de fonctionnalité, drapeau par objet, nonce de 16 octets, identité de domaine utilisateur ‖ application, clés dérivées jamais écrites, **une étiquette de 16 octets par étendue** | 3.4, 3.9 ; exigence vers Ardoise |

**Tranché au versement** (par l'écrivain du dépôt, pour lever une
incohérence) : la numérotation « P1 » (premier principe numéroté de la
conception d'ensemble ; la liste fermée y est numérotée P1.1 à P1.13,
K1 à K13 dans l'audit) ; dans le tableau de 01 §7, la forme de
l'étiquette « à trancher par Ardoise » est désormais tranchée (une
étiquette de 16 octets par étendue, format v2) et la réservation passe
du format v1 au format v2 — coût : un lecteur v1 doit refuser tout
volume chiffré, ce que le bit de fonctionnalité incompatible assure.

## Décisions proposées (texte d'origine de la synthèse)

| N° | Recommandation | Raison (ordre des priorités) | Coût si l'on se trompe |
|---|---|---|---|
| D1 | Un utilisateur = une racine de délégation (`session` par uid, enfant de `sessiond`) ; identité d'un processus = (uid, application) ; aucun super-utilisateur : l'administrateur **approuve action par action** après authentification | sécurité : aucune autorité ambiante, rien à voler | une saisie de mot de passe par action d'administration |
| D2 | `accountd` + `sessiond` + écran de connexion (mode de la console à l'étape 3, `greeter` système à l'étape 6) | sécurité (petits, séparés), légèreté | trois composants de plus (≈ 5 000 lignes) |
| D3 | Argon2id m = 64 Mio, t = 3, p = 4 (RFC 9106, seconde option), calibré ; pas de vérificateur à part ; délais progressifs, plafond 100 (NIST) ; 15 caractères sans second facteur | sécurité ; 64 Mio tient dans la machine cible | connexion de 0,3 à 1 s ; 96 Mio de pointe pour `accountd` |
| D4 | Chiffrement **authentifié** par utilisateur dans Ardoise (UMK enveloppée, clés de domaine dérivées), réservations de format **avant la première image** (3.4) | sécurité : disque volé, `fs` compromis limité aux connectés | sans réservation : changement de format incompatible plus tard |
| D5 | SAS `Ctrl+Alt+Suppr` **exigée** avant toute saisie de mot de passe ; couche système opaque ; aucune entrée aux clients en mode connexion | sécurité (faux écran) | une touche de plus par connexion |
| D6 | Retenir le jalon **2.5 IOMMU** ; couper la console en `console` + `vt` ; objet noyau `IoPort` + service `power` ; macros procédurales hors du compilateur | règle 3 (sécurité) | 2.5 : ≈ 2 000 lignes ; `IoPort` : un objet de plus au noyau |
| D7 | Galet : apparence et rastérisation de Jaspe, **glyphes pré-rastérisés**, rien lu sur le disque, plafond 256 Kio, repli texte | sécurité (aucune entrée de plus), légèreté | menu sans mise en forme complexe (pas d'arabe, pas de ligatures) |
| D8 | Effets visuels : calculés par le **compositeur seul**, jamais dans la couche système, réglages d'accessibilité ; réservations de protocole dès 6.2. *Corrigé en 0.11.0 (utilisateur, 2026-12-11)* : **avec carte graphique seulement** ; le rendu sur processeur n'en fait aucun (le « budget 3 ms par image » et le tampon de composition en mémoire vive sont retirés) | sécurité, puis légèreté, puis beauté | aucun sur processeur ; mémoire de la carte avec le rendu accéléré |
| D9 | Comptes et sessions restent **dans Silex** ; nom « Cornaline » réservé | qualité (une version à suivre au lieu de trois) | un dépôt à extraire plus tard |

## Changements à porter, par dépôt

- **Silex** : É3 (non-objectif retiré ; arbre `users/<uid>/` au lieu de `user` et `appdata/<id>` ; jalons 3.8 comptes et connexion, 3.9 chiffrement) ; plans 3.5 (`console` + `vt`, catalogues système hors de `locale`), 3.6 (étiquette `permd` avec uid, décisions par uid, `approve`), 3.1 (`rt::random`, débit de `logd`) ; É6 (non-objectif retiré ; `session` par uid ; jalon 6.5 connexion, verrouillage, bascule ; bande système non couvrable ; réservations d'effets en 6.2) ; É7 7.8 (`sshd` par `sessiond` et `accountd`) ; CE 4.5–4.6 (`init` qui abandonne, liste fermée du noyau, `power`, `sysupdate`, `timed`) ; `exigences-entre-projets.md` (N20, J-G1 à J-G8, A sur les macros).
- **Basalte** : `IoPort` (N20) ; jalon 1.7 : `init` qui rend les capacités données ; série réduite en construction livrée ; 2.5 IOMMU (noyau).
- **Ardoise** : AR 5.4 bit `ENCRYPTION`, 5.9 drapeau `ENCRYPTED` et nonce d'objet (octets 80..96), 5.11 identité = `uid ‖ app`, forme de l'étiquette AEAD à trancher — avant le jalon 3.4 ; chiffrement réalisé en 3.9.
- **Galet** : 0.2.0 menu sur Jaspe (03 §7) ; plus tard mesure PCR 4 et signature de `kernel.elf` + `boot.img`.
- **Jaspe** : J-G1 à J-G8 (crates de démarrage, atlas pré-rastérisé) ; révision 2 de la charte (effets) ; `silex-comp-core` : session, verrouillage, bascule, réservations d'effets.
- **Géode** : GÉ 5.2 : les domaines d'`appdata` sont créés par `permd` à la première exécution **par utilisateur**, pas à l'installation ; installer pour soi ou pour tous (approbation).
- **Pyrite** : serveur de macros procédurales dans un processus à part (02, V11).
- **rustty** : rien de nouveau (le `vt` de la console reprend `rustty-vt-core`).

## Questions pour le propriétaire

Toutes tranchées le 2026-12-11 par la recommandation (section « Décisions » ci-dessus) ; G1 avec la précision du plafond mesuré.

1. **U1 — Projet** : comptes et connexion dans Silex, ou une nouvelle pierre ? *Recommandé : Silex, avec le nom « Cornaline » réservé.*
2. **U2 — SAS obligatoire** : faut-il toujours taper `Ctrl+Alt+Suppr` avant son mot de passe ? *Recommandé : oui, réglable par l'administrateur.*
3. **U3 — Longueur du mot de passe** : 15 caractères au moins (norme NIST) tant qu'il n'y a ni TPM ni clé matérielle ? *Recommandé : oui ; 8 avec TPM ou clé.*
4. **G1 — Galet** : le menu prend l'apparence et le tracé de Jaspe sans embarquer toute la boîte à outils ? *Recommandé : oui (256 Kio au plus, au lieu d'environ 370).*
5. **V1 — Charte** : retirer le mot « définitivement » qui interdit transparence et flou, pour une révision 2 de la charte ? *Recommandé : oui, effets limités aux lieux de 04 §1.*
6. **Q1 de l'étape 2 — IOMMU** : retenir le jalon 2.5 ? *Recommandé : oui, la règle 3 l'exige.*

## Incohérences trouvées

- **I1** — É3 §2 et É6 §2 rangent « plusieurs utilisateurs, connexion, chiffrement » et « écran de verrouillage » en non-objectifs ; l'exigence 4 les demande. *Suite : Levée : non-objectifs retirés d'É3 §2 et d'É6 §2 (0.9.0).*
- **I2** — Charte §2, §13.2, §14 (« définitivement »), architecture de Jaspe §3.3 et É6 5.2 (« toute surface est opaque ») contredisent l'exigence 2. *Suite : Dans Silex : É6 §2, 5.1 et 14 amendés (opaque en 1.0 seulement). Dans Jaspe (charte, architecture §3.3) : exigence inscrite dans `exigences-entre-projets.md` ; le mot est déjà retiré dans l'arbre de travail de Jaspe, pas encore committé.*
- **I3** — É6 5.1 (composition directe dans le balayage, sans tampon intermédiaire) empêche le flou d'arrière-plan : il faudra un tampon de composition. *Suite : Levée dans É6 (en-tête : tampon de composition en mémoire vive quand un effet est visible) ; détail dans 04 §2. Sans objet depuis 0.11.0 : le rendu sur processeur ne fait aucun effet (correction de l'utilisateur du 2026-12-11), les cibles intermédiaires du rendu accéléré vivent dans la mémoire de la carte.*
- **I4** — GÉ 5.2 fait créer les domaines d'`appdata` par `geoded` à l'installation ; B3.6 fait de `permd` le seul créateur ; avec plusieurs utilisateurs, seule la création à la première exécution tient. *Suite : Dépôt frère (Géode) : inscrite dans `exigences-entre-projets.md` ; décidé : `permd` crée les domaines à la première exécution, par utilisateur.*
- **I5** — É3 9.3–9.6 suppose un seul `user` et un seul `appdata/<id>` ; « il n'y a pas de `/home` visible » reste vrai pour les applications, mais l'arbre a désormais `users/<uid>/home`. *Suite : Levée : É3 §19 amendée (arbre `users/<uid>/`) ; les sections 9.3 à 9.6 seront réécrites avec le plan 3.8.*
- **I6** — AR 5.11 réserve `identité u64` « attribuée par `permd` » sans en fixer la forme ; la forme `uid ‖ app` doit être écrite avant 3.4. *Suite : Dépôt frère (Ardoise) : inscrite dans `exigences-entre-projets.md` ; décidé : identité de domaine utilisateur ‖ application, format v2.*
- **I7** — É2 range les ports d'E/S en anti-objectif ; arrêter un PC (ACPI `PM1a_CNT`) en a besoin ; rien ne décrit l'alimentation ; le noyau s'arrête aujourd'hui par `isa-debug-exit`, un port lui aussi. *Suite : Levée : anti-objectif d'É2 précisé (pilotes seulement) ; `IoPort` (N20) et `power` inscrits dans P1 (V10) et vers Basalte.*
- **I8** — CE 4.5 : `init` « détient toutes les capacités » sans limite de durée ; contraire à l'esprit de la règle 3 (02, V2). *Suite : Levée : CE 4.5 amendée (`init` abandonne ce qu'il a donné) ; à faire dans Basalte au jalon 1.7.*
- **I9** — La console de l'étape 3 (B3.5) réunit l'analyseur VT hostile et le chemin de confiance (02, V4). *Suite : Levée : plan 3.5 amendé (scinder `console` et `vt`).*
- **I10** — É6 4.3 fait relancer `desktop` par `init` ; avec une session par utilisateur, c'est la `session` qui le relance. *Suite : Levée : É6 4.3 amendée.*
- **I11** — CE 6.3 et GÉ X14 renvoient le démarrage vérifié à « plus tard » ; sceller une clé au TPM l'exige, et sans lui le risque *evil maid* sur le mot de passe doit être affiché. *Suite : Levée dans CE (6.3, Secure Boot) ; côté Géode (X14) : inscrite dans `exigences-entre-projets.md`.*
- **I12** — Versions : insérer 3.8, 3.9 et 6.5 décale les numéros calculés d'É3 §19 et d'É6 §17 (et ceux que cite `exigences-entre-projets.md`). *Suite : Levée : CE §5, É3 §19, É6 §17 et index renumérotés ; `exigences-entre-projets.md` remis à plat en 0.9.1.*
