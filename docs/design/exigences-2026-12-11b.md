# Exigences du 2026-12-11 (après-midi) — synthèse

> **Statut** : synthèse écrite le 2026-12-11, relue et versée dans le
> dépôt Silex le même jour. La décision sur les pilotes est **du
> propriétaire** ; les autres décisions (section « Décisions ») sont **du
> contrôleur**, sur les demandes du propriétaire ; ce que l'écrivain du
> dépôt a tranché au versement est marqué comme tel. Le détail des trois
> dossiers garde le statut de proposition, sauf ce qu'ils citent comme
> décidé. Détail : [A](placement-des-pilotes.md) placement des pilotes ·
> [B](coffre-de-mots-de-passe.md) coffre de mots de passe ·
> [C](geode-mise-a-jour-et-magasin.md) Géode : mises à jour et magasin.
> Fait suite à la [synthèse du matin](exigences-2026-12-11.md). Ce que
> chaque projet doit aux autres en conséquence :
> [`../exigences-entre-projets.md`](../exigences-entre-projets.md).

## Les trois demandes, mot pour mot

1. « Peut être que la couche driver ne doit pas être dans l'userspace. »
   → [A](placement-des-pilotes.md). Après lecture du dossier, la
   décision du propriétaire, mot pour mot : **« ok pilotes hors du
   noyau »**.
2. « Dans la couche user ajouter un gestionnaire de mot de passe hyper
   secu. » → [B](coffre-de-mots-de-passe.md).
3. « Ajoute une brique pour la maj et magasin d'appli au sein de
   geode. » → [C](geode-mise-a-jour-et-magasin.md).

## Décisions (décidé le 2026-12-11)

| N° | Décision | Qui | Où c'est porté |
|---|---|---|---|
| A1 | Le principe **P1 vaut pour tous les pilotes** : aucun pilote dans Basalte ; la liste fermée P1.1 à P1.13 ne change pas ; le dossier A reste la justification, avec ses chiffres et sa réserve (coût d'une interruption **estimé**, non mesuré) | **propriétaire**, après examen du dossier A | CE §2 (P1) |
| A2 | Les seuils **K-A1 à K-A6** deviennent des critères de mesure des jalons concernés (2.3, 2.7, étape 3, 7.2, Basalte) ; mode « pilote seul » au plan 2.3 ; banc `irq-latency` demandé à Basalte | contrôleur | É2 §16 ; plans 2.3, 2.4, 2.7, découpage de l'étape 2 ; É3 §18–19 ; É7 §11 |
| A3 | **Anneaux partagés et lots exigés dès la conception** des pilotes de stockage (`silex-proto-block` 1.0, méthode `open_rings`, jalon 2.3) et de réseau (`silex-proto-net` 1.0, 7.1), au lieu d'attendre l'échec de K-A1 | contrôleur | É2 §9.2 ; plan 2.3 ; É7 §11 ; A §4.2 amendé |
| B1 | Coffre système **`vaultd`** : les applications **ne lisent jamais** le coffre ; le remplissage est **accordé dans la couche système** ; le secret est remis **une fois**, lié à l'**identité de l'application** ou à l'**origine** web | contrôleur | É6 §5.7–5.9 ; B §0, §3 |
| B2 | Clé du coffre **issue de la session** (remise par `accountd` à la connexion et au déverrouillage), **effacée au verrouillage** ; **nouvelle saisie du mot de passe** pour révéler, copier ou exporter | contrôleur | B §4.1 ; plan 3.8 (clé de service) |
| B3 | **Presse-papiers coupé par défaut** pour les secrets (activable : entrée sensible, un collage, 30 s) | contrôleur | É6 §5.7 |
| B4 | **Agent SSH** dans `vaultd` à l'étape 7 (7.7) ; **clés d'accès** (WebAuthn) plus tard, faute de navigateur | contrôleur | É7 §11 |
| B5 | Nouveau projet **Obsidienne** (`silex-forge/obsidienne`, en cours de création) : **huitième projet** ; Silex garde l'intégration (`vaultd` lancé par `sessiond`, domaine `org.silex.vault`, `silex-proto-fill`) | contrôleur | README ; [`../README.md`](../README.md) ; manuel |
| C1 | **Géode porte la mise à jour du système** : paire A/B sur l'ESP en fichiers préalloués, bloc de contrôle à essais lu par Galet, confirmation par `init`, retour automatique, anti-retour ; **dès l'étape 3, par clé USB** | contrôleur | CE §2 (V15) ; É3 §19 ; C §3 |
| C2 | **Magasin complété** : canaux, politiques, « pour moi / pour tous », avis de confiance, dépôts tiers, miroirs, export hors ligne | contrôleur (principe) ; détail proposé au dépôt Géode | C §2, §4 |
| C3 | **TLS obligatoire** pour les téléchargements de Géode : le non-objectif d'É7 est corrigé ; le **choix d'une pile TLS auditée** est une **question ouverte** | contrôleur | É7 §2 et §13 bis |
| C4 | Le **défaut du ramasse-miettes de Géode** (D14 ne marque pas les cristaux d'une application en cours d'exécution, C M5) est inscrit dans les exigences entre projets | contrôleur | [`../exigences-entre-projets.md`](../exigences-entre-projets.md) |
| V | La **version de Silex est découplée des jalons** ; un jalon se désigne par son numéro ; table de correspondance des anciens numéros | contrôleur | CE §5 ; É2 §18 ; É3 §19 ; É6 §17 ; É7 §11 ; découpages des étapes 2 et 3 ; Q11 des étapes 2 et 3 |
| F | Service **`fs`** : **code dans Ardoise** (format et cœur, A.4, A.5), **intégration dans Silex** (service, manifeste, scénarios, `blocksvc`, 3.2 à 3.4) — lecture de l'écrivain précédent, **confirmée** | contrôleur | É3 §19 ; découpage de l'étape 3 |

**Tranché au versement** (par l'écrivain du dépôt, pour lever une
incohérence) :

- « bloc de contrôle **lu** par Galet » s'entend avec la seule écriture
  qu'exige le comptage des essais : Galet décrémente `tries_left` dans une
  copie du bloc (fichier préalloué) avant de lancer, et n'écrit rien
  d'autre (C §3.3). Coût : Galet, qui n'écrivait rien, écrit 4 Kio par
  démarrage à l'essai ; sans cela, un noyau qui panique avant `init`
  ferait boucler la machine.
- Les jalons du coffre O.1 à O.6 restent ceux du dossier B (proposition ;
  *depuis 0.10.3* : remplacés par les jalons O.1 à O.7 d'Obsidienne 0.1.0, qui
  insère « O.3 imports et TOTP ») ;
  ils suivent la règle des dépôts frères (O.N → 0.(N+1).0), qu'Obsidienne
  confirmera à sa création.
- Les seuils K-A suivent la décision A3 : K-A1 non tenu déclenche le
  **profilage** de l'anneau (déjà là) au lieu de son **ouverture**.

## Recommandations (texte d'origine de la synthèse)

- **A — Garder les pilotes hors du noyau.** Coût mesuré sur Basalte : ≈ 5,5 µs
  de traversées par petite lecture synchrone (3 allers-retours à 1,5 µs + une
  interruption, estimée), soit 5 à 8 % sur un NVMe courant, ≈ 35 % sur un
  disque très rapide, et **5,5 cœurs pour 1 M d'E/S/s sans lots** (0,17 cœur
  avec anneaux et lots de 32). Clavier, souris, écran, son : < 0,5 % d'un
  cœur, aucune raison d'aller au noyau. Réseau : bon **avec** lots. Les
  pilotes causent 85 % des pannes de Windows XP et 85 % des failles du noyau
  d'Android ; dedans, un pilote réseau compromis tient le coffre, les comptes
  et les clés d'Ardoise. On garde la conception, on ajoute des chemins rapides
  **sur mesure** (anneaux, lots, affinité, interrogation, colocation en
  dernier) et six critères chiffrés (K-A1 à K-A6) qui rouvriraient la
  question pour le stockage seul.
- **B — Un coffre système, `vaultd`, que les applications ne lisent jamais.**
  Elles demandent un remplissage ; le compositeur, qui sait qui a le focus,
  fait choisir l'utilisateur dans la couche système ; le secret part une fois,
  lié à l'identité de l'application ou à l'origine du site. Clé tirée d'`UMK`
  à la connexion, effacée au verrouillage ; clé par entrée ; tout chiffré, y
  compris les adresses ; presse-papiers coupé par défaut ; agent SSH à
  l'étape 7 ; clés d'accès plus tard (pas de navigateur). Cœur entièrement
  faisable sur l'hôte (O.1, O.2).
- **C — Géode a déjà l'essentiel des mises à jour d'applications et du
  magasin (D8 à D38, G.9, G.10).** Manquent : la **mise à jour du système**
  (paire A/B sur l'ESP dans des fichiers préalloués, bloc de contrôle à
  essais, confirmation par `init`, repli automatique, `min_version`), le
  **multi-utilisateur** (pour moi / pour tous), les canaux, les politiques,
  un **bogue latent** (D14 peut ramasser les cristaux d'une application
  ouverte), l'avis de confiance, et la **confidentialité réseau** (sans TLS,
  l'observateur voit chaque application installée).

## Coût si l'on se trompe

| Choix | Si c'est faux | Coût |
|---|---|---|
| A : pilotes dehors | trop lent pour le petit aléatoire | chemins rapides par versions mineures : semaines ; réversible |
| A : pilotes dedans (écarté) | une faille de pilote | tout le système ; ressortir un pilote = réécriture |
| B : coffre lié à la session | quelqu'un devant la session ouverte | il peut **remplir** (pas révéler ni exporter) ; option « coffre renforcé » (proposée) |
| C : système par Géode | bogue du bloc de contrôle | machine indémarrable → d'où la preuve sur l'hôte avec coupure à chaque octet (G.8, proposé) |
| C : pas de TLS (écarté) | vie privée | liste des applications de chaque machine lisible sur le réseau |

## Changements à porter, par dépôt

- **Silex** (porté dans ce versement) : CE §2 (P1 pour tous les pilotes,
  écran de panique proposé, V15 par Géode dès l'étape 3) et §5 (versions
  découplées, table de correspondance) ; É2 §9.2 (anneaux dès 1.0), §16
  (K-A1 à K-A6), §18 ; plans 2.3 (`open_rings`, `blk-rings`, `blk-solo`,
  K-A1, K-A2), 2.4, 2.7 (K-A4), découpage de l'étape 2 ; É3 §18–19
  (K-A3, `org.silex.vault`, pas de vidage mémoire des services `secret`,
  capacité ESP pour `geode-sysupdate`, `init` qui confirme le démarrage) ;
  É6 §5.7 (presse-papiers sensible), §5.8 (non capturable), §5.9
  (`silex-proto-fill`), §17 ; É7 §2 (TLS), §11 (anneaux, K-A5, TLS,
  agent SSH), §13 bis (pile TLS, question ouverte) ;
  `exigences-entre-projets.md` (0.10.2).
- **Basalte** : rien d'obligatoire ; banc `irq-latency` ; poursuivre
  l'aller-retour vers ≤ 1,2 µs sans retirer de protection (seL4 :
  0,39 µs) ; jalon 2.5 IOMMU.
- **Galet** : crate `galet-bootctl` ; lire le bloc de contrôle et
  décrémenter le compteur d'essais avant de lancer (seule écriture),
  repli ; puis signature et `min_version`.
- **Géode** : §1.4 (le système entre dans le périmètre), D14 corrigé,
  nouvelles décisions (canaux, politiques, multi-utilisateur, système,
  avis, TLS, couverture) ; jalons G.7, G.8, G.12, G.14 proposés,
  renumérotation au choix du dépôt Géode ; Q2, Q3, Q5, Q12 à trancher.
- **Comptes (Silex, 3.8 ; nom « Cornaline » réservé)** : clé de service du
  coffre remise à la connexion et au déverrouillage ; 48 octets pour la
  génération du coffre ; tickets de réauthentification et d'approbation
  réutilisables.
- **Jaspe** : `MaskedText`, invites du coffre ; `silex-comp-core` :
  drapeau non capturable, presse-papiers sensible.
- **Ardoise** : rien de nouveau (domaine chiffré déjà prévu, format v2).
- **Obsidienne** (nouveau ; 0.1.0 publiée depuis, conception et plans) : O.1 et O.2 sur l'hôte.

## Questions pour le propriétaire

Tranchées le 2026-12-11 : A par le propriétaire, les autres par le
contrôleur, dans le sens recommandé (B1 : avec la session ; le « coffre
renforcé » à seconde phrase reste une **option proposée**, non décidée).

1. **A** — Garder tous les pilotes hors du noyau ? *Recommandé : oui.* —
   **Décidé (propriétaire) : « ok pilotes hors du noyau ».**
2. **B1** — Le coffre s'ouvre avec la session, et révéler, copier ou
   exporter redemande le mot de passe ? — **Décidé : oui.**
3. **B2** — Copier un mot de passe dans le presse-papiers : interdit par
   défaut ? — **Décidé : oui ; activable, 30 s, un seul collage.**
4. **B3** — Le coffre dans une nouvelle pierre « Obsidienne » ? —
   **Décidé : oui** (dépôt en cours de création).
5. **C1** — Géode met aussi à jour le système, dès l'étape 3 par clé
   USB ? — **Décidé : oui.**
6. **C2** — TLS obligatoire pour les téléchargements de Géode ? —
   **Décidé : oui** ; choix de la pile : question ouverte (É7 §13 bis).

## Incohérences trouvées

- **I13** — P1 (« tout hors Basalte en espace utilisateur ») et la
  demande A (« la couche driver ne doit pas être dans l'userspace ? »)
  se contredisaient pour les pilotes. *Suite : Levée : décision du
  propriétaire, P1 vaut pour tous les pilotes (CE §2).*
- **I14** — É7 §2 range « TLS dans le système » en non-objectif ; C2 le
  rend obligatoire pour Géode. *Suite : Levée : non-objectif corrigé,
  question ouverte §13 bis.*
- **I15** — GÉ §1.4 range « mises à jour du système » en non-objectif et
  Q3 de Géode les renvoie « après l'étape 7 » ; CE V15 disait « après
  l'étape 7 ». *Suite : Dans Silex : V15 amendée (dès l'étape 3). Dépôt
  frère (Géode) : inscrite dans `exigences-entre-projets.md`.*
- **I16** — D14 de Géode ne marque que `current` et `previous` : les
  cristaux d'une instance en cours d'exécution peuvent être ramassés.
  *Suite : Dépôt frère (Géode) : exigence inscrite (C4).*
- **I17** — É6 5.8 ôte la couche système de la capture mais ne connaît
  pas de surface « non capturable » même pour la couche système ; É6 5.7
  ne connaît pas d'entrée sensible. *Suite : Levée : É6 5.7, 5.8, 5.9
  amendées.*
- **I18** — Galet « n'écrit rien » (03, P1) ; le bloc de contrôle à
  essais exige une écriture. *Suite : Tranchée au versement (ci-dessus) ;
  exigence vers Galet.*
- **I19** — É2 9.2 et le plan 2.3 renvoyaient l'anneau de soumission à
  une mineure future ; A3 l'exige dès 1.0. *Suite : Levée : É2 9.2,
  plans 2.3 et 2.7 amendés (`silex-ring` avance à 2.3).*
- **I20** — Numérotation de Silex : la règle « jalon → mineure » était
  incompatible avec un dépôt d'assemblage qui versionne chaque commit
  (incohérence 9 de `exigences-entre-projets.md`, Q11 de l'étape 3).
  *Suite : Levée : versions découplées (CE §5).*
