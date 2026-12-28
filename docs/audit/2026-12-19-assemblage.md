# Revue de sécurité de l'assemblage — 2026-12-19

Version relue : Silex 0.39.0 (`0a134fc`) ; corrections dans la 0.40.0, qui
adopte aussi Tourmaline 0.7.0 (`8216d9a`). Frères épinglés : Basalte 0.27.0,
Galet 0.8.1, Jaspe 0.66.0, Quartz 0.32.0, Ardoise 0.17.0, Tourmaline 0.7.0,
Onyx 0.16.1.

Question posée pour chaque service du manifeste
([`systeme/manifestes/bureau.silex`](../../systeme/manifestes/bureau.silex)) :
quelles capacités et quel quota il tient, et ce qu'il fait d'une entrée
hostile venue d'un autre service — tailles, chemins, noms de fichiers dans
`prive/`, messages de réglages, réseau Wi-Fi enregistré. Le code relu est
celui de ce dépôt (`systeme/`) ; celui des frères n'est relu qu'au point
où l'assemblage s'appuie sur lui, et ses limites sont renvoyées au frère.

Modèle d'attaque : un service compromis (par exemple un pilote qui lit des
trames radio hostiles, ou `ext4d` devant une partition forgée) cherche à
lire ou à écrire ce qui ne lui est pas confié, à faire planter ou geler un
autre service, ou à fausser ce qu'il garde. Le noyau et `init` sont hors du
champ (revue de Basalte).

## Défauts corrigés (chacun avec un essai rouge sur la 0.39.0)

| # | Service | Défaut | Correction | Essai |
|---|---|---|---|---|
| A1 | `reseau` | Le fichier des réseaux gardés (`prive/reseau/.reseau`) était lu en partie quand il dépassait la borne des fichiers de réglages (64 Kio) : `FileBackend` en rend `MAX_FILE + 1` octets, et `Keeper::open` les décodait. Le dernier bloc coupé pouvait faire adopter un réseau à la **phrase tronquée** (encore valable dès huit caractères), puis la réécrire telle quelle. | `Keeper::open` refuse en entier un fichier plus grand que `MAX_FILE` (`SavedError::TooLarge`, dit au journal), ne lit aucun réseau, et ne réécrit jamais ce fichier (`Keeping::DiskFailed`). | `kept::tests::a_file_beyond_the_bound_is_refused_whole_and_kept` : 2 897 réseaux lus et la victime adoptée sur la 0.39.0. |
| A2 | `reseau` | Rien ne bornait ce qui était écrit : assez de profils (un par réseau retenu depuis le panneau ; `Profiles` de Tourmaline n'a pas de borne) produisaient un fichier plus grand que ce qui se relit, d'où A1 au démarrage suivant. | `Keeper::update` n'écrit rien au-delà de `MAX_FILE` (`Saved::TooLarge`, dit au journal) : le fichier d'avant reste. | `kept::tests::networks_beyond_the_bound_are_not_written` : 2 000 profils écrits sur la 0.39.0. |
| A3 | essai | Le scénario `reseau` n'exigeait pas que le client refuse un mauvais certificat par une alerte : le client de Tourmaline 0.6.0 fermait sans rien dire (défaut T1 de Tourmaline, corrigé en 0.7.0). | Les serveurs d'essai gardent l'alerte reçue ; le scénario exige `certificate_expired` du serveur au certificat expiré et `unknown_ca` de celui d'une autre autorité. | `https::tests::a_refusal_without_an_alert_fails_the_check` : un client qui ferme sans alerte passait le contrôle de la 0.39.0. |

## Service par service

Capacités et quotas tels que le manifeste les donne ; un essai de
`cargo xtask` (`each_service_holds_only_what_it_uses`) vérifie que chacun
n'a que ce qu'il utilise, et pour les processus de Silex exactement ce que
leur code lit. Total : 72 capacités en 18 processus.

### Processus de Silex

**`bureau`** — `framebuffer`, `log`, points d'appel de `ps2`, `xhci`, `fs`,
`memoire`, `gpu`, `inventory`, `reglages`, `reseau`, `arret` ; 152 Mio
(tas de 128 Mio au plus) ; jamais relancé. Il ne reçoit aucun appel et
n'accepte aucune poignée, sauf de la carte (l'image de balayage et celle
du curseur).

- Octets reçus : `silex_messages::Buffer::take` borne toute réponse à
  256 octets, quelle que soit la longueur annoncée (9 bits, jusqu'à 511).
- Fichiers (`ArdoiseFiles`) : noms bornés à `NAME_MAX`, texte non UTF-8
  sauté ; une lecture ne rend jamais plus que demandé (le client
  d'Ardoise refuse une réponse trop longue) ; métadonnées d'un autre
  genre non montrées.
- Inventaire : le client de Quartz borne le nombre de lignes (96), leur
  longueur (96 octets) et exige de l'ASCII imprimable.
- Carte graphique : la mémoire reçue est vérifiée par `handle_info`
  (genre « mémoire », taille réelle au moins pas × hauteur) avant d'être
  projetée ; chaque écriture est bornée à cette taille. Voir la limite L5.
- Réglages et réseau : les réponses sont décodées par `jaspe_reglages` et
  `jaspe_reseau`, qui bornent chaque champ au message de 256 octets.
- Journal : il n'écrit au journal aucun texte reçu d'un autre service
  sans l'avoir composé lui-même (lignes de la sonde des dossiers privés,
  de la carte, des fichiers).

**`reseau`** — points d'appel de `net`, `wifi` et `fs`, `log`, `boot-image`,
`receive` ; 8 Mio (tas de 4 Mio) ; relancé 5/30 s. Seul le bureau
l'appelle.

- Demandes du panneau : seule l'étiquette `RESEAU_LABEL` est servie ; le
  texte de la demande (qui peut porter une phrase) est effacé après
  chaque réponse, et le tampon de messages avant elle. Une connexion
  n'est permise que vers un réseau vu au dernier balayage ; une phrase
  doit être de 8 à 63 caractères imprimables (ou 64 chiffres
  hexadécimaux) : elle ne peut contenir ni saut de ligne ni retour
  chariot, et ne peut donc pas forger une ligne de `.reseau`.
- Réseaux gardés (`prive/reseau/.reseau`) : un nom de réseau qui porte
  `\n` ou `\r` n'est pas écrit ; un bloc abîmé est sauté et dit sans la
  phrase ; au-delà de 64 Kio, voir A1 et A2.
- Réseau de l'image (`reseau-wifi`) : deux lignes au plus, chacune une
  fois, nom de 1 à 32 octets, phrase comme ci-dessus.
- Pilotes : la fenêtre partagée est lue et écrite par `Window::load` et
  `store`, bornées à la page ; une trame reçue plus longue que le tampon
  est perdue, jamais copiée ; 64 réseaux balayés au plus.
- Journal : les noms de réseau passent par l'affichage de Tourmaline, qui
  écrit tout caractère de contrôle en `\xNN` : un point d'accès ne peut
  pas forger une ligne du journal ; la phrase n'est jamais écrite
  (`Passphrase` s'affiche `Passphrase(…)`).
- TLS (image d'essai) : réponse bornée à 64 Kio, et depuis Tourmaline
  0.7.0 le texte clair en attente à 64 Kio (inondation par le serveur).

**`reglagesd`** — `receive`, point d'appel de `fs`, `log` ; 3 Mio ;
relancé 5/30 s. Seul le bureau l'appelle, et toute demande est servie
sous l'identité du bureau (`DESKTOP`).

- Demandes : décodées et validées par `jaspe_reglages` (schémas, droits
  par application, tailles) ; une autre étiquette reçoit une réponse vide.
- Fichier `prive/reglages/.reglages` : `FileBackend` en lit au plus
  `MAX_FILE + 1` octets, et `jaspe_reglages` refuse le fichier au-delà de
  `MAX_FILE` (la faute A1 n'existe pas ici).

**`arret`** — `receive`, `power`, point d'appel de `wifi`, `log` ; 3 Mio.
Seul le bureau l'appelle. Une demande n'est acceptée que mot pour mot
(`arret::accepts` : étiquette, quatre mots, aucun octet, aucune poignée).
Voir la limite L2.

**`racine`** — point d'appel de `ext4`, `log` ; 1 Mio ; jamais relancé.
Devant un volume ext4 forgé : 4 096 noms parcourus au plus, 12 écrits au
journal, chaque octet de contrôle remplacé par `?`, ligne bornée à
300 octets.

### Services des frères (relus au point d'appui)

| Service | Capacités | Quota | Ce dont l'assemblage dépend |
|---|---|---|---|
| `ps2` | `receive`, ports 0x60 et 0x64, lignes 1 et 12, `log` | 1 Mio | Protocole des entrées vérifié par le client de Quartz ; le bureau prend au plus 1 024 événements par tour. |
| `devmgr` | `receive`, `acpi`, `device-root`, `dma`, `irq-root`, `log` | 1 Mio | Seul à tenir les racines du matériel ; ne confie un contrôleur qu'à sa classe (L3). |
| `xhci` | `receive`, `registry:0x1000`, `log` | 2 Mio | Comme `ps2`. |
| `inventory` | `receive`, `acpi`, `device-root`, `log` | 1 Mio | Lit lui-même la racine des périphériques (L4). |
| `nvme` | `receive`, `registry:0x2`, `log` | 1 Mio | Son point d'appel (le droit d'écrire le disque) ne va qu'aux deux relais. |
| `disk` | `receive`, point d'appel de `nvme`, `log` | 1 Mio | Lecture seule ; seul `ext4d` l'appelle. |
| `partition` | `receive`, point d'appel de `nvme`, `log` | 1 Mio | N'accorde que la partition d'essai ; seul `fs` l'appelle. |
| `fs` | `receive+tag`, point d'appel de `partition`, `log` | 24 Mio | Reconnaît chaque client à l'étiquette posée par `init` ; `prive/<nom>` à `reseau` et `reglagesd`, `home` au bureau ; chemins confinés (sept chemins de fuite essayés par l'image d'essai, tous refusés). Voir L6. |
| `memoire` | `receive+tag`, `log` | 24 Mio | Comme `fs`, en mémoire. |
| `ext4` | `receive`, point d'appel de `disk`, `log` | 4 Mio | Lit une partition qui peut être forgée ; ne peut rien écrire. |
| `gpu` | `receive`, `registry:0x8`, `log` | 24 Mio | Seul à tenir la classe des cartes d'affichage ; seul le bureau l'appelle. |
| `net` | `receive`, `registry:0x4`, `log` | 1 Mio | Seul `reseau` l'appelle. |
| `wifi` | `receive`, `registry:0x4`, `log`, `boot-image` | 2 Mio | Seuls `reseau` et `arret` l'appellent. Voir L1, L3. |

## Limites connues (non corrigées ici)

- **L1 — `boot-image` donne toute l'image.** Le pilote Wi-Fi ne lit que son
  micrologiciel, mais la capacité lui ouvre toute l'image de démarrage,
  donc l'entrée `reseau-wifi` et sa phrase en clair quand la clé en porte
  une. Un pilote qui décode des trames radio est la surface la plus
  exposée de la machine. Correction possible : une capacité par entrée de
  l'image (demande à Basalte), ou ne plus mettre la phrase dans l'image.
- **L2 — un appel sans échéance.** `call` de Basalte attend sans fin. Un
  pilote Wi-Fi bloqué (matériel qui ne répond plus) bloque `arret`, et le
  bureau qui attend `arret` se fige : la machine ne s'éteint pas. Il en va
  de même de chaque appel du bureau à un service vivant qui ne répond pas.
  Correction : une échéance sur `call` (demande à Basalte), puis dans
  `arret` et le bureau.
- **L3 — classe PCI entière.** `net` et `wifi` tiennent tous deux
  `registry:0x4` : le pilote Wi-Fi ne réclame que les contrôleurs
  « réseau, autres » par son propre code, rien ne l'empêche de réclamer la
  carte filaire. Correction : une sous-classe dans le registre (Quartz).
- **L4 — inventaire.** `inventory` lit lui-même les tables ACPI et la racine
  des périphériques au lieu de les recevoir du gestionnaire (Quartz).
- **L5 — fenêtres du bureau.** L'image de la carte est projetée à 352 Gio,
  celle du curseur à 353 Gio : une image de plus de 1 Gio déborderait sur
  la suivante. Le quota du pilote (24 Mio) l'interdit aujourd'hui ; une
  borne dans le bureau la rendrait indépendante du quota.
- **L6 — un volume partagé sans quota par client.** `home` du bureau,
  `prive/reseau` et `prive/reglages` vivent sur le même volume : le bureau
  peut le remplir, et `reseau` ou `reglagesd` ne peuvent plus écrire
  (ils le disent au journal et gardent en mémoire). Correction : un quota
  par espace dans la table des clients (Ardoise).
- **L7 — secrets au repos.** Les phrases Wi-Fi sont en clair dans
  `prive/reseau/.reseau` et, sur une clé qui en porte une, dans l'image ;
  l'ancien contenu d'un fichier remplacé n'est pas effacé du disque. Le
  chiffrement viendra avec Obsidienne et Onyx.
- **L8 — une seule identité dans le bureau.** `reglagesd` sert toute
  demande sous l'identité du bureau, et le service de fichiers donne
  `home` entier au bureau : toute application qui vivra dans ce processus
  (Terminal, à venir) aura les mêmes droits. Les droits par application
  demandent des applications en processus à part.
- **L9 — pas d'IOMMU** sur une machine sans IOMMU Intel utilisable : chaque
  pilote qui fait du DMA peut écrire partout en mémoire.

## Suivi (Silex 0.41.0, 2026-12-22)

- **L1 — en partie levée.** Basalte 0.29.0 apporte `boot-entry:<entrée>` :
  `init` ne donne que les pages de l'entrée nommée, en lecture, sans la
  table de l'image. `reseau` tient désormais
  `boot-entry:reseau-wifi` au lieu de `boot-image` (et, dans l'image
  d'essai seulement, `boot-entry:reseau-racine-essai` pour sa sonde
  HTTPS) ; l'entrée est toujours dans l'image, une ligne vide sans réseau
  désigné, car Basalte refuse une entrée absente ou vide. L'essai
  `the_network_manager_reads_only_its_entry_of_the_boot_image` exige que
  seul le pilote Wi-Fi tienne `boot-image` et seul `reseau` une
  `boot-entry:`. **Reste ouvert** : le pilote Wi-Fi (`quartz-wifid`)
  tient toujours `boot-image`, donc l'image entière, phrase d'une clé qui
  en porte une comprise, jusqu'à ce que Quartz 0.33.0 lui fasse lire son
  micrologiciel par `boot-entry:rtw8851b_fw`.
- **L6 — levée.** Ardoise 0.18.0 : la table des clients porte un quota
  par client (`17:bureau:partage:2G/200000;15:reseau:prive:256K/32:.reseau;16:reglages:prive:256K/32:.reglages`
  pour ce manifeste) ; la place des dossiers privés de `reseau` et
  `reglagesd` (deux fois leur quota) est gardée, le bureau ne la prend
  pas. Le scénario `prive` exige les comptes au journal des deux
  volumes ; le remplissage par un client et le refus au-delà du quota
  sont prouvés par les essais et le scénario d'Ardoise.
- **L8 — inchangée, précisée.** Terminal (Jaspe 0.67.0) vit dans le
  processus du bureau, sans capacité de plus ; il ne lance rien (session
  d'écho) tant que Basalte n'a ni pseudo-terminal ni interpréteur. Le
  jour où il lancera un programme, ce programme ne devra pas hériter des
  capacités du bureau.
- **W^X.** Basalte 0.28.0 et 0.29.0 refusent une projection à la fois en
  écriture et en exécution (`memory_map`, `memory_protect`) et
  `memory_attach` en écriture sans `WRITE`. Rien dans l'assemblage n'en
  dépendait : aucun appel de `systeme/`, de Jaspe, de Quartz, d'Ardoise,
  de Tourmaline ni d'Onyx ne demande `ACCESS_EXECUTE` ; aucun des 40
  programmes construits pour la cible nue n'a de segment chargé à la fois
  écrivable et exécutable (`readelf -lW`) ; le seul `memory_attach`
  (Quartz, mémoire DMA d'un pilote) passe dans chaque scénario.

## Suivi (Silex 0.42.0, 2026-12-22)

Quartz 0.33.0 et 0.34.0, adoptés par la 0.42.0, ferment trois limites.

- **L1 — levée.** Le pilote Wi-Fi tient `boot-entry:rtw8851b_fw` à la
  place de `boot-image` (Quartz 0.34.0) : il ne lit que les pages de son
  micrologiciel, ni la table de l'image ni l'entrée `reseau-wifi`. Sans
  micrologiciel dans l'image, l'assemblage retire la capacité (Basalte
  refuse une entrée absente) et le pilote le dit. L'essai
  `nobody_holds_the_whole_boot_image_and_each_entry_has_one_reader` joue
  les quatre manifestes (clé ou essai, avec ou sans micrologiciel) et exige
  que plus aucun service ne tienne `boot-image`, que `reseau` tienne
  l'entrée du réseau enregistré (et celle de la racine d'essai dans
  l'image d'essai seulement), et que le pilote Wi-Fi tienne la sienne si
  et seulement si l'image porte le micrologiciel. Reste vrai : une phrase
  mise dans l'image d'une clé y est en clair (L7).
- **L3 — levée.** `registry:<valeur>` est une classe PCI exacte :
  `net` 0x020000, `wifi` 0x028000 (et `xhci` 0x0c0330, `nvme` 0x010802,
  `gpu` 0x038000). Le pilote Wi-Fi ne peut plus réclamer la carte
  filaire ; l'essai `each_pci_class_has_one_driver_and_listing_is_the_inventory`
  exige qu'aucune classe ne soit tenue par deux services.
- **L4 — levée.** `inventory` tient `registry:0x1000000` (lister) et
  `after = [devmgr]`, plus aucune capacité matérielle ; `devmgr` reste le
  seul à tenir `acpi`, `device-root`, `dma` et `irq-root`. L'autorité
  totale de l'image d'essai passe de 73 à 72 capacités.
- **Non prouvé sur matériel réel** : ni une carte Wi-Fi réelle ni la
  lecture du vrai micrologiciel par la fenêtre de `boot-entry:` n'ont été
  essayées ; le scénario `bureau` ne voit que la longueur exacte du fichier
  au journal (sans carte).

## Suivi (Silex 0.43.0, 2026-12-23)

Basalte 0.30.0 à 0.33.0, Quartz 0.35.0, Ardoise 0.21.0, Onyx 0.17.0,
Tourmaline 0.8.0 et Jaspe 0.69.0, adoptés par la 0.43.0.

- **L2 — levée.** `arret` appelle le pilote Wi-Fi par `call_until`
  (échéance absolue, 2 s, `silex_pilotes::arret::WIFI_DEADLINE_NS`) : un
  pilote bloqué donne `wifi driver did not answer within 2 s, card left as
  it is` et la machine s'éteint quand même. Le bureau attend `arret` 5 s
  au plus (`DESKTOP_DEADLINE_NS`, au moins une seconde de plus que
  l'attente du pilote, vérifié à la compilation) ; passé ce délai, il dit
  `power off without effect` et un bandeau, au lieu de se figer. Les
  autres appels du bureau (fichiers, réglages, réseau, inventaire)
  restent sans échéance : un service vivant qui ne répond pas fige encore
  le bureau. **Non prouvé** : aucun scénario ne bloque le pilote Wi-Fi.
- **Deux capacités qui voient toute la machine.** `stats` (statistiques
  par processus, noms compris) et `log-read` (relecture du journal du
  noyau) ne vont qu'au bureau ; Basalte les refuse à la bande `app` et
  refuse `+give`. L'essai `statistics_and_the_journal_are_read_by_the_desktop_alone`
  joue les quatre manifestes. Entrée hostile : une page de `stats` d'une
  version inconnue ne donne aucune mesure ; un nom de processus est
  filtré (`[a-z0-9-]`, autre octet remplacé) ; les processus sont lus
  86 fois au plus et 256 gardés au plus ; un morceau du journal plus long
  que 256 octets est borné ; les octets de contrôle du journal sont
  montrés, jamais exécutés (Jaspe). Ce que montre Terminal est ce que
  chaque service écrit au journal, noms des réseaux Wi-Fi balayés compris
  (jamais une phrase : `reseau` ne l'écrit pas).
- **Droits par puce.** Le pilote Wi-Fi ne reçoit plus que la puce
  `10ec:b851` (table `chip_rights`, lue par le seul gestionnaire) : une
  autre carte de la classe 02.80.00 n'est confiée à personne (scénario
  `puces`). La table de l'image est celle du dépôt, ASCII, un droit ;
  le témoin `0x02020000` de Quartz n'y est pas repris.
- **Révocation.** `reseau` juge la révocation de toute la chaîne par les
  listes qu'il a ; une liste illisible est écartée et dite, sans ôter les
  autres. Limite : seule la liste de l'autorité d'essai, dans l'image
  d'essai ; aucune liste publique n'est tenue à jour, et un certificat
  qu'aucune liste ne couvre est accepté.
- **L7 — inchangée.** Ardoise 0.21.0 sait chiffrer le volume, mais
  l'assemblage ne l'active pas : le dialogue de déverrouillage arrive
  avec Jaspe 0.70.0. La table des clients ne donne `+cles` à personne.

## Suivi (Silex 0.44.0, 2026-12-23)

Les constats de la relecture de la 0.29.0 (18/12) relus sur le code de la
0.43.0, et ce qui en a été fait.

- **Réseau sans reprise** (exact) : `Port::recover` rouvre le port et
  redonne la fenêtre après la mort du pilote, à délais bornés (2 s au
  plus entre deux essais), et s'arrête pour de bon si le pilote n'a pas
  de carte. Entrée hostile : un pilote relancé qui répondrait autre chose
  qu'une description de carte n'est pas cru, et l'essai suivant attend son
  délai ; la fenêtre redonnée est la même mémoire, rien de neuf n'est
  projeté. Prouvé sur l'hôte seulement.
- **Volume refusé pris pour une partition absente** (exact) : les cas sont
  dits à part ; la raison est lue au journal du noyau par la capacité
  `log-read` que le bureau tenait déjà (aucun droit de plus), une ligne
  `fs: FAILED …` seulement, 64 Kio du journal au plus. Le noyau préfixe
  chaque écriture du nom de son service ; une ligne forgée (un saut de
  ligne glissé dans l'écriture d'un autre service, non essayé) ne
  changerait que le texte dit, jamais le volume choisi, qui ne dépend que
  de la réponse du service de la partition.
- **Clé à moitié mise à jour** (exact) : préparation relue à part,
  génération de secours, marque de remplacement et reprise explicite ; la
  marque est relue avant d'être suivie (somme de 64 chiffres, chemin
  relatif sans `.` ni `..`).
- **Copies des frères crues sur leur marque** (exact) : relues contre les
  objets Git ; **protocole des blocs** comparé entre les deux Quartz.
- **Racines du matériel chez deux services** (inexact aujourd'hui : levé en
  0.42.0) : un essai liste désormais les détenteurs exacts de chaque droit
  matériel, sur les trois manifestes.
- **Boucle de 5 ms** (exact) : mesurée, 0,07 à 0,15 % d'un cœur sous KVM ; pas
  de cadence adaptative. **Échéances doubles** dans l'attente d'un écran
  (exact) : une seule. **Tableau des versions périmé** (exact) : tiré de
  l'épinglage.
- **Non fait** : essais de coupure sur disque physique (impossibles ici) ;
  mort de `quartz-netd` sous QEMU (demande à Quartz).

## Suivi (Silex 0.45.0, 2026-12-23)

Le chiffrement au repos activé, relu service par service.

- **Droits** : seul le bureau est client des clés (`partage+cles`) ; un
  second client des clés dans la table est refusé par `parse_table`
  d'Ardoise (essai) ; `reseau` et `reglagesd` restent dans leur dossier
  privé. Le bureau ne reçoit aucun droit de plus que dans la 0.44.0.
- **Quota** : le service de fichiers passe de 24 à 104 Mio (réserve 341
  Mio), le plancher qu'Ardoise demande pour Argon2id (64 Mio) sous un tas
  borné à 96 Mio ; aucun autre quota ne change.
- **Secrets** : la phrase et la clé de secours passent par les deux
  tampons du client d'Ardoise que le bureau garde toute la session,
  effacés par le client lui-même après chaque demande à secret, sur tous
  les chemins (Ardoise 0.21.5 ; jusqu'à la relecture, ils y restaient :
  constat M1, essai `systeme/pilotes/tests/secrets.rs`, rouge sur 0.21.4),
  puis par le tampon des messages de fichiers, effacé après chaque
  réponse et sur erreur, la réponse copiée droit dans le tampon du client
  (plus de copie de travail qui grandit en laissant des morceaux au tas :
  m1) ; la clé de secours brute est effacée dès sa mise en texte. Un seul
  effacement, `ardoise_proto::wipe` (écritures volatiles et barrière du
  compilateur, m2) ;
  aucune issue au journal ne porte un secret ni une longueur (essai, et
  chaque scénario cherche la phrase, la phrase fausse et la clé de
  secours au journal). Les secrets d'essai sont tirés dans `target/`,
  jamais commités, créés en 0600, et cherchés sur la clé par `cargo
  xtask cle` (texte, clé brute de 32 octets, UTF-16) et par la porte.
  Trois cas depuis la 0.45.1 : aucun secret tiré ni trace d'essai dans
  `target/silex` (arbre neuf), rien à chercher, et c'est dit ; secrets
  présents, cherchés ; trace d'essai (dossier `cles-essai/` non vide,
  image `disque/*.img`, `test-disque/*.img` ou
  `scenarios/*/*.img`) sans ses secrets, échec, au lieu de passer à vide
  (m5). La 0.45.0 échouait aussi dans un arbre neuf, où rien ne pouvait
  fuir : sa clé ne se fabriquait pas, elle n'a pas été étiquetée. Une autre forme
  (compressée, chiffrée) ne serait pas reconnue : c'est un filet, rien dans
  la construction de l'ESP ne lit ce dossier.
- **Entrée hostile** : une clé de secours mal formée est refusée avant
  d'être envoyée (`parse_recovery`) ; un service qui ne répond pas, ou
  répond hors protocole, est « indisponible », jamais « ouvert ». Un
  volume fermé ouvre encore sa racine : le bureau juge donc l'état par
  les clés, non par la réponse des fichiers (constaté sous QEMU, essai
  rouge d'abord).
- **Coupure et machine sans aléa** (relecture d'Ardoise 0.21.3, constat
  1, reproduit par l'assemblage) : un volume chiffré resté sans `home`
  après une coupure, ouvert sur une machine sans `rdrand`, recevait un
  `home` en clair où Notes écrivait en clair (lu sans clé sur l'hôte, motif
  trouvé dans les octets bruts). Ardoise 0.21.4 refuse ce déverrouillage
  (« clients not all admitted again, status 23 ») ; le scénario
  `chiffre-coupe-sans-alea` le garde. Le constat 2 (coupure entre la
  synchronisation de `home` et la réadmission) n'est pas observable par
  les parcours de Silex 0.45.0 (rien n'écrit dans `prive/` après un
  déverrouillage) : il est prouvé par les essais d'Ardoise.
- **Volume fermé jugé par les clés** : la réponse des fichiers ne dit pas
  « fermé » (racine ouverte, ou `Denied` sans `home`) ; le bureau suit
  l'état des clés. Un état illisible ne vaut jamais « ouvert » : c'était
  écrit ici avant d'être vrai (constat M2 de la relecture : `refine`
  laissait la racine qui répond pour ouverte). Désormais l'état est relu
  trois fois au démarrage : une erreur passagère ne laisse rien, l'état
  réel est suivi. Toujours illisible, c'est un état à part, ni ouvert ni
  fermé (`Probe::KeysUnread`, bandeau dès le démarrage) : rien n'est
  traité comme ouvert, aucune phrase n'est demandée (une erreur passagère
  sur un volume en clair aurait sinon fait demander une phrase qu'aucune
  phrase n'ouvre : relecture du correctif) ; le dialogue, ouvert au
  lanceur, relit l'état et suit l'état réel (essais rouges d'abord). Le
  bandeau posé au démarrage reste toute la session. `cargo xtask cle
  reprendre` contrôle aussi le lot préparé (programme d'essai, secrets
  d'essai) avant de rien déplacer.
- **Essais de phrase** (m3) : ni Ardoise ni le dialogue ne comptent ni ne
  retardent les essais ; le seul frein est Argon2id sur 64 Mio par essai,
  environ 0,5 s sous QEMU/KVM (0,4 à 0,6 s de la touche Entrée à la réponse au journal, six mesures au dixième de seconde près, scénario `chiffre`). Acceptable face à qui lit la partition hors ligne (il n'a
  pas de frein du tout) ; un délai croissant côté bureau est prévu pour la
  0.46.0.
- **Arrêt** (m6) : une validation refusée à l'arrêt dit sa raison
  (`files::power_off_said`) au lieu de « service gone ». Sur un volume
  fermé après un démarrage ordinaire, la validation réussit (la racine est
  servie : scénario `chiffre`, troisième démarrage) ; le refus vu au
  journal venait de `chiffre-coupe-sans-alea`, réadmission refusée.
- **Ce que la relecture n'a pas pu vérifier, relu par l'assemblage** :
  - *Champ de la phrase et clé affichée (Jaspe 0.70.0)* : le champ tient
    la saisie dans un tampon fixe de `MAX_PHRASE` octets, jamais réalloué,
    mis à zéro quand on le vide et quand il tombe ; `take` réserve sa place
    d'avance ; la clé de secours montrée est effacée de ses groupes dès
    qu'ils sont posés dans les étiquettes, puis des étiquettes (`scrub`,
    réécriture en place de même longueur) quand l'écran change, et le
    tampon `key` à la fermeture. Restent : l'effacement de Jaspe est
    `black_box(0)` (le défaut m2, demandé à Jaspe) ; ce que la mise en page
    et le rendu des glyphes gardent du texte montré (phrase « Afficher »,
    clé) n'est pas relu ; `SecretField::displayed` rend une copie non
    effacée (essais).
  - *Copies du noyau* : Basalte copie un message mot à mot d'une page de
    messages à l'autre (`copy_message`), sans tampon du noyau ; `ardoised`
    efface ses tampons et sa page de messages après chaque demande de
    clés (`wipe_secrets`), le bureau sa page après chaque réponse.
  - *Mémoire refusée pendant Argon2id* : Onyx réserve sa mémoire par
    `try_reserve_exact` (erreur, pas d'arrêt) et Ardoise 0.21.5 rend alors
    `Limit` sans rien changer à l'état (essai d'Ardoise).
  - *Non prouvé* (Ardoise 0.21.5, repris tel quel) : copies sur la pile
    lors des déplacements de valeurs, tampons du transport, page de
    messages du noyau, retours par valeur de la clé de secours.
- **Ce qui reste lisible sans la clé** : racine, `system/`, noms des
  clients sous `prive/`, table des domaines (usage, limites), et pour
  chaque objet taille, dates et place dans l'arbre ; ni noms scellés ni
  contenu. Écrit tel quel aux manuels.
- **Binaire d'essai** : l'`ardoised` coupé de l'activation est construit
  à part ; l'ESP de version et la clé sont refusées si leur image en
  porte la marque ou le message d'arrêt.
- **Limites** : L'activation du chiffrement est faite pour être essayée sous QEMU et sur la partition d'essai : ne vous y fiez pas pour des données réelles avant Silex 0.46.0 (pas de nouvelle clé de secours après une coupure, réseau Wi-Fi enregistré non repris, réglages gardés en mémoire seulement). Verrouiller, c'est redémarrer ; `rdrand` est la seule
  source d'aléa ; une mémoire flash peut garder d'anciens blocs en clair.


## Suivi (Silex 0.46.0, 2026-12-23)

Les clés gérées au bureau (Jaspe 0.72.0), la carte Wi-Fi Intel (Quartz
0.38.0).

- **Nouvelles demandes à secret** : changer la phrase, nouvelle clé de
  secours (Ardoise `rotate` sous la même phrase, atomique : un refus
  n'écrit rien), verrouiller. Le service des clés les transmet sans les
  écrire au journal ; la clé brute rendue par `rotate` est effacée après
  sa mise en texte. Essais de l'hôte contre le vrai serveur d'Ardoise :
  phrase changée qui ouvre et ancienne qui n'ouvre plus, ancienne clé de
  secours refusée, volume fermé après `lock` jusqu'à la phrase.
- **Essais en ligne freinés** : délai croissant compté par le bureau
  (`keys::Paced` : 1 s doublé à chaque échec, 30 s au plus), en mémoire,
  remis à zéro au redémarrage ; un essai trop tôt attend sans figer le
  bureau, sa copie des secrets est effacée après usage ou à l'abandon
  (essai). Hors ligne, seul Argon2id freine (inchangé).
- **Une seule demande à la fois** : `Busy` pendant qu'une demande attend
  sa réponse ou son échéance.
- **État illisible** : le bandeau s'efface quand une relecture réussit ;
  jamais traité comme ouvert (inchangé). Prouvé par le bureau de l'image
  d'essai (`FailingReads`, marque `home/.essai-cles-illisibles` sur
  l'image `cles-illisibles.img`) : Ardoise ne sait pas rendre l'état
  illisible sur commande. Le bureau livré n'a ni l'enveloppe ni la marque
  (trait `essai-plein`, refusé par `cargo xtask cle`).
- **Réglages après le déverrouillage** : `reglagesd` gardait la mémoire
  pour toute la session devant un volume fermé (0.45.0) ; il garde
  maintenant son fichier et le relit sur `Reload`. Le réseau enregistré,
  lui, n'est pas relu (limite).
- **Droits** : `quartz-iwld` tient `receive`, `registry:0x03028000` et
  `log` ; la table des puces ne lui ouvre que l'AX211 ; personne ne
  tient sa poignée. Essai des droits mis à jour (79 capacités, 19
  services).
- **Relecture indépendante de la 0.46.0** (un moyen, des mineurs,
  suivis dans le même commit) :
  - *M1, verrouiller laisse à l'écran ce qui est ouvert* : les manuels
    promettaient « ferme vos fichiers ». Décidé : `reglagesd` oublie ce
    qu'il a lu du volume au verrouillage (valeurs du schéma, fichier
    intact, relu au déverrouillage ; essai `a_volume_locked_on_demand_…`),
    `reseau` oublie les phrases Wi-Fi qu'il tient quand le volume passe
    d'ouvert à fermé et ne réécrit plus son fichier (essai
    `a_volume_locked_makes_the_passphrases_forgotten_…`), scénario
    `verrouiller`. Non fait : fermer les fenêtres ouvertes — Jaspe
    n'offre à la plateforme aucun moyen de fermer une fenêtre (seule une
    frappe simulée le pourrait, qui fermerait Réglages d'abord et
    s'arrêterait à la question de Notes) ; demandé à Jaspe. Manuels
    alignés : « ce n'est pas un verrouillage d'écran ».
  - *m1, horloge en panne* : délai maximal au refus, compteur de secours
    (100 ms par consultation), jamais nul ni infini (essai
    `a_broken_clock_applies_the_longest_pause_counted_by_turns`).
    Ce délai vaut 300 consultations du bureau, pas 30 s : sans horloge,
    la durée de ses tours n'est pas connue, et l'attente réelle peut être
    de quelques secondes ; seul Argon2id (environ 0,5 s par essai) freine
    alors sûrement. Écrit en limite dans le manuel et le CHANGELOG
    (relecture du correctif, D).
  - *m2, m3* : « lecture seule » remplacé par le texte de `NoEntropy` ;
    rythme des essais réécrit (environ 2 800 par jour au plus devant la
    machine ; hors ligne, seul Argon2id freine).
  - *m4* : `cles-illisibles` tape une phrase et Entrée et vérifie
    qu'aucune demande de clé n'est partie.
  - *m5* : `puces.txt` aligné sur Quartz 0.38.1 ; quota de
    `quartz-iwld` non mesuré, avec ou sans carte (limite).
    Silex 0.46.1 : `puces.txt` aligné sur Quartz 0.38.2 ; quota mesuré
    sans carte, 384 Kio au minimum pour 512 Kio donnés (bissection sur
    `wifi-intel-absente`) ; avec carte, non mesuré par l'assemblage (la
    mémoire DMA et ses tables sont à `devmgr`). À 376 Kio, le service
    finit en code 0 sans rien écrire : un manque de mémoire ressemble à
    un arrêt normal (signalé à Quartz).
  - *Silex 0.46.2* : Jaspe 0.72.2 efface le texte des champs secrets,
    leurs mises en forme et les tampons de fenêtre par écritures
    volatiles ; ce qu'elle dit ne pas effacer (listes transitoires d'une
    saisie montrée, caches de glyphes et de crénage, aperçus, tampon
    d'écran de la plateforme) reste une limite, et rien n'est prouvé
    sous QEMU.
  - *Non vérifié par la relecture, demandé à Ardoise* : la clé maîtresse
    est-elle effacée de la mémoire d'`ardoised` au verrouillage ?
    Réponse d'Ardoise : `Filesystem::lock` (`ardoise-core/src/cles.rs`)
    fait `self.keys = None` : le trousseau (clé maîtresse et clés de
    domaine) est détruit, pas gardé ; chaque clé est un `Key32` d'Onyx
    dont le `Drop` efface les 32 octets (`onyx-crypto/src/secret.rs`) ;
    les clés par fichier sont dérivées à chaque appel et détruites à sa
    fin ; aucun cache de blocs ou de noms déchiffrés ; le service valide
    avant de verrouiller, et une écriture en cours garde exactement ce qui
    a été accepté (essai d'Ardoise). Ce qui restait : le clair passé par
    le tas (étendues, noms, modifications en attente, phrase reçue) était
    rendu à l'allocateur sans effacement. Corrigé par Ardoise 0.21.6,
    adoptée ici : l'allocateur d'`ardoised` efface chaque bloc avant de le
    rendre (`WipeOnFree`, écritures volatiles par pointeur brut), coût
    mesuré par Ardoise à +7 % sur le scénario `fichiers` sous KVM.
    *Non prouvé*, repris tel quel : l'effacement des clés repose sur la
    lecture du code (pas d'essai possible sur une clé tirée de l'aléa) ;
    la pile, l'état du générateur d'aléa et la page de messages du noyau
    ne sont pas effacés.
  - *Relecture du correctif (05eb426), cinq mineurs, tous repris* :
    A, `reseau` prenait toute erreur de lecture pour un verrouillage et
    se scellait jusqu'au redémarrage sur une panne passagère ; il suit
    désormais la réponse du service de fichiers (`Volume::Locked` seul
    ferme, `Unknown` ne change rien), essai
    `a_volume_locked_makes_the_passphrases_forgotten_and_the_file_kept`.
    B, `reseau` restait scellé après le déverrouillage ; rouvert, il
    relit son fichier avant toute écriture, reprend ce qui manque à sa
    mémoire et redevient inscriptible, jamais avec un état plus pauvre
    que le fichier, et un fichier relu à bloc refusé n'est plus écrit
    (essais `a_volume_unlocked_makes_the_file_read_again_then_kept`,
    `a_file_read_again_with_a_refused_block_is_left_as_it_is`). C, l'avis
    de verrouillage à `reglagesd` était consommé avant l'emprunt ; il ne
    l'est plus qu'après l'oubli, retenté dix tours sinon (par le fil des
    clés depuis la 0.51.0)
    (`settings::LockNotice`, essai
    `the_lock_notice_is_kept_until_the_settings_are_forgotten`). D, voir
    m1 ci-dessous. E, le scénario `verrouiller` a une carte réseau
    virtuelle et attend les lignes de `reseau` (relu au déverrouillage,
    oubli au verrouillage, relu à la réouverture) ; faute de carte Wi-Fi
    sous QEMU, il n'y a aucune phrase à oublier : l'effacement lui-même
    n'est prouvé que sur l'hôte. Ce scénario a trouvé trois défauts que
    l'essai d'hôte ne voyait pas (emprunt du service de fichiers pendant
    la relecture, racine servie volume fermé, ligne du journal coupée à
    128 octets), corrigés avant publication.
- **Limites** : rien sur matériel réel ; micrologiciel Intel absent de
  l'image ; `quartz-iwld` sans carte attend au lieu de s'arrêter ; un
  essai de phrase bloque le bureau le temps d'Argon2id (environ 0,5 s) ;
  verrouiller ne ferme pas ce qui est à l'écran.

## Suivi (Silex 0.47.0, 2026-12-23)

Sujet sensible : confiance TLS et révocation. Adoption de Tourmaline
0.9.0 (`a9df450`, étiquette `v0.9.0`), suites de sa relecture
indépendante (`docs/audit/2026-12-23-revocation.md` dans Tourmaline).

- *M1 de la relecture de Tourmaline, côté assemblage* :
  `silex_reseau::trusting` rangeait chaque liste refusée dans `refused`
  et la configuration se faisait quand même ; l'émetteur de la liste
  refusée devenait « sans liste », donc accepté. Désormais une seule
  liste refusée suffit : `trusting` rend `Distrust::Refused` avec chaque
  refus (rang et raison), aucune configuration n'est faite et aucun HTTPS
  n'est servi ; le journal dit chaque refus
  (`https probe FAILED: revocation list 0 refused (Malformed)`). La
  branche d'erreur qui disait à tort « test root refused » pour tout
  refus ne le dit plus que d'une racine illisible. `Trusted.refused` est
  retiré. Essais `an_unreadable_list_makes_nothing_trusted_…`,
  `a_truncated_list_is_refused`, scénario `revocation-tronquee`.
- *Politique* : stricte (`RevocationPolicy::Strict`) pour l'image
  d'essai, seule à mener HTTPS : un maillon qu'aucune liste ne couvre
  est refusé, et sans liste rien n'est cru (`Distrust::NoList`, essai
  `without_a_list_nothing_is_trusted` ; la sonde disait « nothing judged
  revoked » et continuait). Sous QEMU, une image d'essai sans liste ne
  lance pas `reseau` : son manifeste demande l'entrée, et `init` refuse
  (scénario `revocation-absente`, `init: reseau not started (boot entry
  absent)`) ; le refus sans liste de la sonde n'y est donc pas joué. L'image livrée n'a aucun client HTTPS : elle ne juge
  aucune révocation, et la politique laxiste n'est employée nulle part.
  Décidé ainsi plutôt que « laxiste dite en limite » : il n'y a rien à
  juger, et une politique laxiste ne protégerait que des émetteurs dont
  aucune liste n'est installée.
- *Mémoire* : le tas de `reseau` fait 4 Mio. Mesuré sur l'hôte (essai
  `tests/memoire.rs`, allocateur qui compte) : la configuration demande
  un pic d'environ 10,6 fois la taille des listes et en garde 4,7 fois.
  Avec 256 Kio (la borne proposée), `reseau` meurt sous QEMU (scénario
  `revocation-grande`, rouge) ; `reseau` ne prend donc pas plus de
  128 Kio de listes ensemble (`MAX_LISTS_BYTES`, pic de 1,4 Mio), jugé
  avant tout `add` (`Distrust::TooLarge`, essai
  `lists_past_what_reseau_holds_are_refused_before_being_read`). Une
  liste de près de 128 Kio (environ 4 800 numéros) est prise et juge
  sous QEMU (`revocation-grande`, vert). Le surcoût de l'allocateur de
  Basalte (classes de taille) n'est pas mesuré.
- *Phrases* : `user_text` donne celles de `RevocationListNotYetValid`
  (horloge peut-être en retard) et `RevocationListRefused` (erreur du
  poste, pas du site), écrites au manuel ; aucune application ne montre
  encore un refus HTTPS.
- *Suites de la relecture de 6b5b61e* (m1 à m3) : la seule ligne
  d'échec de la sonde tolérée au journal est désormais celle que le
  scénario attend (`Rig::https_failure`, exacte, ou son début pour la
  taille qui varie), et non toute ligne `https probe FAILED:` ; refus
  joués : liste vide (essai de l'hôte), borne dépassée sous QEMU
  (`revocation-trop-grande`), et le cas réel de la politique stricte,
  liste bien formée d'une autre autorité (`revocation-etrangere` : la
  page et le révoqué refusés, `RevocationUnknown`, alerte `unknown_ca`
  vue par le serveur) ; README remis d'aplomb (ligne d'état, paragraphe
  de la 0.43.0 qui disait accepté un certificat absent des listes).
- *Non vérifié par l'assemblage* : le tas de la session TLS en plus du
  pic de configuration ; les limites que Tourmaline écrit
  (racine sans `cRLSign`, nom d'émetteur codé autrement que dans sa
  liste, listes découpées par point de distribution, chemin croisé sous
  la politique laxiste) ; la mémoire réelle du tas avec la grande liste
  (seulement : le service ne meurt pas).

## Suivi (Silex 0.48.0, 2026-12-24)

Sujet sensible : droits d'un pilote qui fait du DMA. Adoption de Quartz
0.39.1 (`25bdd17`, `v0.39.1` ; la 0.39.0, `3ba6882`, mêmes sources
du pilote, n'a jamais été étiquetée) et de
Tourmaline 0.9.1 (`a4095e1`, `v0.9.1`).

- *Droits de `quartz-iwld`* : `receive`, `registry:0x03028000` (la seule
  AX211, `8086:7e40`, par la table `chip_rights`), `log`, et
  `boot-entry:iwl_ucode` / `boot-entry:iwl_pnvm` **seulement si l'image
  porte ces entrées**. Le manifeste du dépôt les nomme ; l'assemblage ôte
  chaque entrée absente (`image::manifest`, `Firmware`), parce qu'`init`
  ne lance pas un service dont une entrée manque. Aucun autre droit :
  ni `boot-image`, ni point d'appel, ni mémoire DMA (payée par
  `devmgr`). Essais : relevé des entrées sur les douze manifestes
  possibles, droits exacts de chaque service, 81 capacités en 19
  processus pour l'image d'essai avec tous les micrologiciels.
- *Clé publiée* : jamais de micrologiciel ni de PNVM d'Intel. Ils
  n'entrent que par l'option explicite `--micrologiciel-intel` (qui
  exige `SILEX_IWL_UCODE` et `SILEX_IWL_PNVM` et écrit l'avis de licence),
  que `cargo xtask cle` refuse ; sans l'option, les variables sont
  ignorées et c'est dit ; `cle` vérifie ensuite dans la table de l'image
  qu'aucune entrée `iwl_*` n'y est, et la CI cherche la ligne qu'il en
  écrit. Fichiers lus bornés (8 Mio, 1 Mio) et vérifiés par l'analyse de
  `quartz-iwlwifi`. L'image d'essai ignore toutes ces variables. Le
  micrologiciel Realtek suit la même règle (`--micrologiciel-realtek`) :
  jusqu'à la 0.47.0, le fichier de `/usr/lib/firmware` de la machine de
  construction entrait dans la clé sans décision (constat m8 de la
  relecture de bb1da3a). Suites de la relecture de 6290db6 (n1 à n5) :
  l'option Realtek exige le texte de licence (`SILEX_WIFI_LICENCE` ou
  celui de `linux-firmware`), copié sur la clé avec `MICROLOGICIELS.txt`,
  sinon refus ; une clé refaite sans micrologiciel ne garde ni l'un ni
  l'autre à sa racine ; la CI vérifie que sa clé n'a aucune entrée
  `iwl_*` ni `rtw8851b_fw` ; l'avis de succès ne dit que le nom du
  fichier, pas son chemin ; `essai`, `test` et `revisions` refusent les
  options ; le fichier Realtek est vérifié par `quartz_rtw89` ; `zstd`
  est récolté sur tous les chemins (le chemin d'une lecture en échec
  n'est pas provoqué par un essai). Aucun `.ucode` ni
  `.pnvm` dans le dépôt ni joint à une release. Sans eux, le pilote dit
  `iwl: no firmware in the boot image` et s'arrête (code 0, scénario
  `wifi-intel-absente` sur l'image livrée).
- *PNVM, donnée hostile bornée* (constat de Quartz, repris, non rejoué
  par l'assemblage) : vérifié tout entier avant toute réclamation de
  carte ; 64 données et 128 Kio par partie au plus (`pnvm::BYTES_MAX`),
  bornes vérifiées avant toute copie ; une partie plus grande que sa
  réserve, ou qui ferait passer la part DMA au-delà de 512 pages, est
  écartée et dite, le micrologiciel restant chargé ; l'`offset` d'une
  donnée n'est jamais donné à la carte. L'assemblage joue seulement la
  remise et la lecture d'un PNVM d'essai bien formé (`wifi-intel-essai`,
  fichiers du script de Quartz, sans carte) ; les PNVM hostiles sont
  essayés par Quartz (essais `pnvm`, `pnvm_j3`, Miri, mutants).
- *Adresse de la carte masquée* : l'adresse MAC, le SKU et les champs de
  diagnostic passent au filtre de l'adresse avant d'être écrits au
  journal (`aa:bb:cc:xx:xx:xx`, `init::said_sku`) ; mesure de Quartz.
  L'assemblage n'a aucune vraie carte et ne le vérifie pas.
- *Journal* : les lignes nouvelles d'iwl ne contiennent pas `FAILED`
  hors des vrais échecs ; aucune n'est tolérée en plus par l'assemblage.
- *Tourmaline 0.9.1* : sa règle de mémoire (6 fois le total plus 7 fois
  la plus grande liste) donne 1,6 Mio au pire pour la borne de 128 Kio de
  `reseau`, plus 21 Kio de pointe par session TLS : dans la moitié de son
  tas de 4 Mio (essai `the_bound_keeps_the_rule_of_tourmaline_within_half_the_heap`) ;
  le pic mesuré par l'assemblage (10,6 fois) reste sous la règle (13
  fois pour une liste). Borne inchangée. *Corrigé en 0.48.3 : cette
  règle était fausse, voir plus bas.*
- *Non vérifié par l'assemblage* : tout ce qui demande la vraie carte
  (ALIVE, PNVM donné, NVM, adresse masquée, carte rendue : banc VFIO de
  Quartz du 24/12, images de `3ba6882`) ; le quota avec carte (512 Kio
  ont suffi au banc de Quartz) ; le tas de la session TLS côté
  assemblage (chiffre de Tourmaline).

## Suivi (Silex 0.48.1, 2026-12-24)

Sujet sensible : un service de plus qui tient le relais de lecture du
disque et les tables SMBIOS ; données privées au journal.

- *Journal* : `reseau` y écrivait le nom des réseaux enregistrés et
  balayés, l'adresse entière des bornes et de sa carte, et une demande de
  phrase en sortie `Debug` (nom compris, jamais la phrase). « Terminal »
  montre ce journal et le chargeur le garde d'un démarrage à l'autre. Les
  lignes passent par `silex_reseau::journal` : longueur du nom, moitié de
  l'adresse ; `say` ne prend qu'une `Line`, que ce module seul construit.
  Essais : une vie complète en Wi-Fi sur l'hôte (simulateur), garde sur le
  source du service, contrôle du journal de tout démarrage du banc
  (`xtask::discret`) : toutes les lignes, quel qu'en soit l'auteur, sont
  refusées pour un nom de réseau, une adresse entière (deux-points,
  tirets, collée, liste d'octets), une sortie `Debug` ou un numéro de
  série ; un journal absent ou vide est un échec. Limite : un nom inconnu
  n'est vu que derrière `ssid` ou un mot de réseau et un guillemet.
- *Encore ouvert : les pilotes de Quartz.* À la révision épinglée
  (0.39.1), `quartz-wifid` écrit au journal le nom de chaque réseau
  balayé, l'adresse entière de chaque borne et celle de la carte ;
  l'adresse de la carte est lue avant le micrologiciel, donc aussi sur une
  clé qui n'en porte pas. `quartz-netd` écrit l'adresse entière de la
  carte filaire. **La fuite constatée sur le portable n'est donc fermée
  qu'à moitié** ; Quartz 0.39.2, en préparation, doit la fermer, et
  l'assemblage doit l'adopter. Aucun scénario ne voit `quartz-wifid` (pas
  de carte Wi-Fi sous QEMU). Dans Tourmaline, aucune écriture au journal
  trouvée à la lecture. Le journal déjà gardé par une machine n'est pas
  nettoyé. La longueur d'un nom et le fabricant d'une
  borne restent lisibles.
- *`materiel`* : `receive`, `endpoint:disk`, `smbios`, `log` ; appelé par
  le bureau seul. `endpoint:disk` permet de lire tout le disque (jamais
  d'écrire) : le code n'envoie que la demande d'inventaire, ce qu'aucun
  droit ne garantit encore (demandé à Quartz). SMBIOS : une seule
  structure lue (type 0), deux chaînes de 64 caractères au plus, ASCII ;
  numéros de série, modèle et identifiant de la machine jamais copiés ni
  écrits. Une structure de type 0 plus courte que la norme (18 octets) est
  refusée : elle trahit une lecture décalée, dont les chaînes pourraient
  être un numéro de série. Table hostile (coupée à chaque longueur, longueurs fausses, sans
  fin, sans chaîne) : aucune panique, rien de rendu. Échéance d'une seconde
  pour toute la lecture du disque. Le bureau revérifie section, UTF-8 et
  ASCII de chaque réponse, seize au plus, et attend chacun des trois
  services de Matériel deux secondes au plus : six en tout, au pire. Quota
  de 3 Mio : environ 2 450 Kio débités selon Moniteur (image d'essai) ; ni le pic
  ni le minimum ne sont mesurés.
- **Dette : `endpoint:disk` est trop large pour `materiel`.** Le service
  n'a besoin que de la description du disque et tient le droit de le lire
  en entier, partitions de l'utilisateur comprises ; un défaut dans ce
  service suffirait à s'en servir. Remède : un point d'appel « décrire
  seulement » du relais de Quartz (demandé, D-MAT des
  [exigences](../exigences-entre-projets.md)). Version visée : la première
  version mineure de l'assemblage après la 0.49.x (0.50.0 ; la 0.49.0 était visée, Quartz ne l'a pas encore), à confirmer
  par Quartz ; tant que la dette court, `materiel` ne reçoit aucun autre
  droit et n'est appelé que par le bureau.
- *Droits* : 86 capacités en 20 processus pour l'image d'essai, 84 pour
  le manifeste du dépôt ; `Smbios` à `materiel` seul ; le bureau gagne
  `endpoint:materiel` et rien d'autre.
- *Non vérifié* : ces corrections sur une vraie machine ; un vrai SMBIOS
  de constructeur (QEMU et OVMF seulement).

## Suivi (Silex 0.48.3, 2026-12-24)

Sujets sensibles : chiffrement au repos, données hostiles sur le disque,
réseau, aléa. Les 0.48.1 et 0.48.2 n'ont pas été étiquetées : le contrôle du
journal, durci, refuse l'adresse entière qu'écrit `quartz-netd` 0.39.1.
Constats des frères repris de leurs CHANGELOG, non rejoués ici sauf
mention.

- *Ardoise 0.21.7 et 0.21.8* : un fichier chiffré repassé « en clair »
  disque éteint est refusé (A1) ; une poignée dérivée d'avant une relance
  d'`ardoised` n'ouvre plus le dossier d'un autre (A2, jamais joué sous
  QEMU) ; un dossier qui se contient n'est plus parcouru sans fin (A3) ;
  une application n'occupe plus toutes les sessions (A4) ; deux dossiers
  privés échangés disque éteint sont refusés (M1), **sur un volume activé
  depuis cette version seulement**.
- **Reste ouvert : les volumes chiffrés d'avant.** Leurs comptes ne sont
  liés à personne ; l'échange y reste possible jusqu'au reformatage, avec
  une phrase nouvelle (avec la même, une ancienne copie du disque
  s'ouvrirait). `ardoised` le dit au journal : exigé par
  `chiffre-non-lie` sur un volume réellement écrit par la 0.21.6, interdit
  dans tous les autres scénarios. Le bureau ne le montre pas encore
  (demandé à Jaspe). Un volume entièrement remplacé par un volume en clair
  reste servi en clair : non fermé.
- *Règle de mémoire fausse, corrigée* : Tourmaline 0.9.1 donnait 6 fois le
  total des listes plus 7 fois la plus grande ; une liste peut coûter
  jusqu'à 13,9 fois sa taille, et la règle de la 0.9.2, gardée depuis, en compte 16. Pour
  la borne de 128 Kio : 2,1 Mio au pire, plus 512 Kio pour une session TLS,
  soit moins des trois quarts des 4 Mio de `reseau`, jugé à la
  construction. Aucune panne ne l'avait montré. Le reste du tas (pile
  réseau) et le surcoût de l'allocateur ne sont pas mesurés.
- **Dette datée : l'aléa de TLS** (constat d'Onyx, 2026-12-24).
  `silex_reseau` donne à `rustls` les octets de `rdrand` seul, à chaque
  tirage, sans mélange : **toléré pour l'essai, non conforme**. Une
  faiblesse ou une panne silencieuse de cette source serait celle de toutes
  les connexions. Portée aujourd'hui : la sonde de l'image d'essai ;
  l'image livrée n'a aucun client HTTPS. Échéance : **avant tout client
  HTTPS livré dans l'image**. Demandé : un générateur gardé pour la vie du
  processus, ensemencé par plusieurs sources mêlées (RDSEED, `rdrand`,
  graine gardée sur le volume et réécrite à chaque démarrage, gigue),
  `rdrand` frais mêlé à chaque tirage, refus tant qu'il n'est pas
  ensemencé (D-ALEA des [exigences](../exigences-entre-projets.md)).
- *Basalte 0.35.0* : tables de pages d'une projection paresseuse payées à
  la projection, et non à la première faute ; `NOTIFY_ORPHANED` : le bureau
  garde sa propre poignée d'envoi de la notification qu'il attend, il
  n'est donc pas concerné (lu, pas essayé).
- *Jaspe 0.73.0* : au verrouillage, Fichiers et Notes effacent ce qu'elles
  montrent (essais de Jaspe sur l'hôte) ; un texte modifié de Notes reste
  en mémoire, caché ; un texte copié par un Terminal peut rester au
  presse-papiers. Le bureau relit l'état des clés quatre fois par
  seconde ; un service des clés muet vaut « verrouillé ».
- *Tourmaline 0.10.0 à 0.14.0* : une connexion refusée ou muette rend sa
  place (quatre suffisaient à bloquer tout TCP) ; un message non
  authentifié n'efface plus la phrase Wi-Fi ; ports, identifiants DNS et
  numéros de séquence ne sortent plus d'un générateur devinable ; ce qui
  n'est pas attendu est jeté sans réponse. Essais de Tourmaline sur
  l'hôte. Ici, `reseau` coupe ce qu'il abandonne et tire à chaque fois du
  processeur, à défaut de l'horloge (dit au journal).
- *Déclassement Wi-Fi* : un réseau retenu n'est plus rejoint sous une
  sécurité plus faible. Le protocole de Jaspe n'a qu'un refus ; `reseau`
  dit pourquoi au bureau par un second protocole (deux octets, sans nom ni
  adresse : `silex_pilotes::reseau::State`), et un bandeau le montre. Il
  attend si « aucune entrée » ou « état des clés illisible » est à
  l'écran ; le journal le dit aussitôt. La reconnexion automatique ignore
  le jumeau en silence. Phrase dans Réglages demandée à Jaspe (J-DECL).
- *Volume fermé au démarrage* (relecture de la 0.48.3) : les réseaux
  retenus n'étant pas lisibles, un jumeau ouvert choisi par l'utilisateur
  était rejoint, puis écrit à la place du réseau protégé au
  déverrouillage : phrase perdue, jumeau rejoint seul ensuite. Corrigé,
  essai vu rouge : le réseau protégé l'emporte, le jumeau est oublié et sa
  coupure demandée avant toute écriture, un réseau ouvert rejoint volume
  fermé n'est pas retenu.
- *Fermeture que rien ne montre* (seconde relecture) : l'état du volume est
  relu toutes les deux secondes ; fermé puis rouvert entre deux contrôles,
  il laissait retenir un réseau ouvert choisi dans l'intervalle. Corrigé,
  essais vus rouges : la décision se prend à l'écriture, après relecture du
  fichier (`Keeper::update`) ; illisible, rien n'est écrit et le réseau
  ouvert reste de session ; un bloc protégé du fichier n'est ni abaissé ni
  effacé, sauf oubli demandé et écrit ; un fichier au bloc refusé n'est
  jamais réécrit. Si le volume se rouvre entre la connexion et l'écriture du
  même tour de boucle, un réseau ouvert que le fichier ne connaît pas est
  retenu : le fichier a été lu après la connexion, aucun jumeau ne passe.
- *Coupure non confirmée* (seconde relecture) : une carte qui refuse la
  désassociation y restait associée, et le port rouvert rendait le lien.
  Corrigé, essai vu rouge : port neutre (`Port::uncut`), coupure redemandée
  à chaque reprise, jumeau annoncé coupé seulement après confirmation,
  bandeau sinon. Limite : `reseau` ne peut pas faire taire la carte, qui
  peut rester associée ; aucune donnée de Silex n'y passe.
- *Boucle du bureau* : l'état de `reseau` est attendu 5 ms au plus chaque
  seconde ; 250 ms seulement après un refus que l'utilisateur vient de
  provoquer.
- **Reste du volume fermé au démarrage** : avant le déverrouillage, le jumeau peut être
  rejoint à la demande et voir le trafic de cette connexion ; un bandeau
  prévient. Le savoir demanderait d'écrire en clair le nom des réseaux
  retenus : refusé.
- **Dette datée (2026-12-24) : politique réseau non branchée.**
  `tourmaline-policy` (qui a droit à quel réseau) et `tourmaline-sockets`
  (prises par capacité) existent et ne sont branchées à aucun service.
  Portée aujourd'hui : aucune application n'a le réseau, `reseau` seul
  tient la pile. Échéance : **avant qu'une application reçoive le réseau**
  (D-POL).
- **Dette datée (2026-12-24) : compteur de la clé de groupe Wi-Fi**
  (D-RSC). Tourmaline le lit dans le message 3, authentifié, et le donne à
  `install_keys` ; le protocole de Quartz 0.39 n'a pas de champ pour lui,
  `reseau` le laisse tomber. Une trame de diffusion ancienne pourrait être
  rejouée jusqu'à la première reçue. Échéance : Quartz 0.40.0.
- **Dette datée (2026-12-24) : élément RSN de la balise** (D-RSN). Le
  pilote ne le rapporte pas : le message 3 n'est jugé que sur CCMP et la
  clé partagée (T6 de Tourmaline non fermé sur matériel). Dit au journal à
  chaque connexion protégée, pas à l'écran.
- *Onyx 0.18.0* : rupture d'interface sans effet sur l'assemblage.
- *Fermé* : les noms et adresses écrits au journal par les pilotes (Quartz
  0.39.2) ; `quartz-netd` jugé sous QEMU, `quartz-wifid` par les essais de
  Quartz seulement, à revoir sur une vraie carte. *Encore ouvert* :
  `endpoint:disk` trop large pour `materiel` (D-MAT).
- *Non joué* : le déclassement et son bandeau sous QEMU ou sur une carte
  réelle (pas de Wi-Fi simulé dans le banc) ; l'échange de deux dossiers privés sous QEMU, une poignée
  dérivée après la relance d'`ardoised`, tout essai sur une vraie machine.

## 0.49.0 : un shell

- **Qui tient quoi.** `terminald` seul tient `boot-entry:nacre`, sans
  `+give` (jamais `boot-image`, essai du manifeste) et donne au shell deux
  poignées : son terminal, dérivée et étiquetée, et les fichiers partagés.
  Ni réseau, ni disque, ni journal, ni `prive/`, ni image : le shell ne peut
  lancer aucun programme. Le bureau n'a que `endpoint:terminal`.
- **Ce que le shell peut faire.** Lire et remplacer tout ce que Fichiers
  montre, sans confirmation : même confiance que Fichiers et Notes. Un script
  hostile ouvert par l'utilisateur a ce pouvoir. `terminald` et le shell ont
  la même étiquette auprès d'Ardoise, et les deux shells aussi : ils
  partagent leurs fichiers ouverts et leur limite, l'un peut gêner l'autre.
  Même utilisateur, donc pas une frontière franchie ; se règle avec D-HOME.
- **Dette D-HOME (2026-12-25, 0.51.0 visée) : pas de quota de fichiers à
  part.** Ardoise tient un seul compte pour `home` (2,25 Gio, 220 000
  fichiers, somme du bureau et du shell). Un script peut le remplir ;
  Fichiers et Notes n'enregistrent alors plus, les dossiers privés gardent
  leur place. Demandé à Ardoise : un compte par client partagé.
- **Bornes.** Deux shells, 56 Mio chacun, enfants compris ; sortie gardée
  bornée à 256 Kio par fenêtre ; fenêtre fermée, le shell était
  raccroché puis tué après une seconde (tué aussitôt depuis la 0.50.0).
- **Échéances.** Le bureau attend `terminald` 5 s pour ouvrir une fenêtre
  (dont 2 s au plus pour le service de fichiers), 1 s pour toute autre
  demande ; passé ce délai la fenêtre le dit, n'est plus interrogée, et la
  fermeture de son shell est demandée. Une
  ouverture que le bureau n'a pas entendue est défaite par `terminald` ; une
  fermeture sans réponse est redemandée chaque seconde, 5 ms au plus.
  `terminald` sonde le service de fichiers sans rien y ouvrir ; un refus
  n'est pas pris pour une absence : pas de shell, plutôt qu'un shell sur les
  fichiers en mémoire.
- **Verrouiller ferme les shells.** « Verrouiller maintenant » arrête chaque
  shell ouvert et vide sa fenêtre, historique compris : il a pu garder ce
  qu'il a lu. De même quand l'issue du verrouillage est inconnue ou qu'il
  échoue, et quand l'état des clés, relu quatre fois par seconde, passe à
  fermé sans qu'on l'ait demandé. Un script en cours est perdu. Ce qui a été copié reste au
  presse-papiers des terminaux. La mémoire du shell est rendue au noyau, la
  grille de Jaspe est vidée, pas effacée octet par octet.
- **Effacement.** Ce qui est tapé et affiché est effacé dans `terminald` dès
  qu'il en sort et à la fermeture, et côté bureau dans les messages et les
  touches en attente ; pas dans la grille de Jaspe, ni dans le shell.
- **Priorité** : celle des applications, sous le
  bureau. Trouvé par le scénario `shell` avant publication : lancé par erreur
  dans la bande des services, `while true;do true;done` figeait tout le
  bureau, `^C` compris.
- **Provenance.** Binaire publié par `silex-forge/nacre`, pris par HTTPS et
  jugé sur son SHA-256, écrit dans `dependances.toml` : par le script, puis
  par l'outil avant d'entrer dans l'image. L'empreinte prouve que c'est le
  fichier publié, pas qu'il vient des sources étiquetées : il n'est pas
  reconstruit ici. Sa licence et celle de brush (MIT) sont jointes, comme
  celles des 152 crates qu'il lie et de la bibliothèque standard
  (`LICENCES-TIERCES.txt`, publié par nacre, épinglé de même) : pas de clé
  avec le shell sans ces deux textes. `cargo xtask cle reprendre` refait les
  mêmes contrôles (`build::fit_for_key`), empreintes comprises.
- **Clés (Ardoise 0.22.0).** Une rotation que le disque n'a pas confirmée
  n'est pas dite réussie : bandeau, ligne au journal sans secret, clé neuve
  montrée quand même. Une réponse perdue (service mort en route) est dite
  d'issue inconnue, avec quoi faire. **Dette J-CLE (2026-12-25, close
  en 0.50.0)** : le dialogue de Jaspe garde ses mots de réussite au-dessus du
  bandeau, son trait ne sachant pas dire l'incertain. Demandé à Jaspe ;
  d'ici là le bandeau, visible en même temps et qui reste, dit de garder
  l'ancienne clé, et la phrase ouvre dans les deux cas.
- **Carte graphique.** `endpoint:gpu` reste au bureau seul, sans `+give`, et
  `[gpu]` ne nomme aucun moteur de rendu (demande OA d'Opale, déjà tenue par
  les essais du manifeste).
- *Non joué* : un disque qui refuse ou un service qui meurt pendant un
  changement de clé, un `terminald` muet (essais de l'hôte seulement),
  épuiser le quota sous QEMU, une vraie machine.

## 0.50.0 : Terminal qui défile, verrouillage, clés

- **Verrouiller.** Jaspe 0.83.0 ferme la session de chaque fenêtre, donc son
  shell, et ne lit plus rien de lui ; écran, historique, titre, liens et
  texte copié depuis un shell sont mis à zéro en mémoire, plus seulement
  oubliés. Une commande en cours est tuée. Le shell neuf part à
  l'ouverture, dans une fenêtre sans historique (scénario `defilement`, au
  point près), si le sien vivait encore.
- **Refus par défaut.** Un shell n'est lancé que sur un volume lu ouvert (ou
  en mémoire), et l'état est relu une fois le shell lancé. État illisible,
  service des clés occupé ou muet : volume tenu pour fermé, aucun shell. Le
  bureau dit à `terminald` quels fichiers donner ; celui-ci revoit la
  partition ouverte juste avant de lancer, et ne la remplace jamais par la
  mémoire ni l'inverse.
- **Une seule vérité : l'automate du verrou de Jaspe.** Lui seul dit si le
  bureau est ouvert, et seule une preuve demandée depuis le dernier
  verrouillage et acceptée le rouvre. L'assemblage ne tient plus d'état à lui :
  il rend l'état lu, tel quel, et ne garde qu'un fait que Jaspe ne peut pas
  connaître, « les shells d'avant sont-ils morts ». D'ici là il refuse toute
  phrase (`Busy`), avant qu'elle parte au service ; un bandeau le dit si cela
  dure. L'état peut donc dire « verrouillé » avant leur mort.
- **Verrouiller pendant une opération de clés.** Un second fil du bureau (« fil des clés »)
  parle seul au service des clés ; le fil de l'écran lui laisse ses demandes
  dans une boîte et n'attend jamais. Verrouiller dépose la demande, coupe les
  sessions des shells et demande leur mort dans le même tour. Une phrase pas
  encore partie est annulée ; une rotation en route finit d'abord (Ardoise ne
  sert qu'une demande à la fois), puis le volume se ferme : jusque-là ses clés
  restent en mémoire d'`ardoised`, les vues étant déjà vides. Le compte des
  demandes empêche la réponse d'une demande abandonnée de passer pour celle de
  la suivante. `ardoised` est dans la bande de priorité du bureau : au-dessus,
  ses calculs de clé auraient retardé le verrouillage jusqu'à leur fin (vu,
  puis gardé par le scénario `verrouiller`).
- **Une phrase en vol au moment de verrouiller.** Pas encore prise, elle est
  retirée. Déjà chez Ardoise, elle peut ouvrir le volume : le fil des clés le
  referme avant tout autre appel et avant de rendre l'état. Entre les deux
  appels, `ardoised` peut servir une demande déjà dans sa file. Seuls `reseau`
  et `reglages` voient alors le volume : les shells sont coupés, aucun ne se
  lance, et aucune vue du bureau ne s'ouvre. L'intervalle est court quand
  Ardoise répond ; muet, il est attendu 3 s pour verrouiller puis 2 s pour lire
  l'état, et le verrouillage est redemandé au relevé. Il n'est pas refermé à
  coup sûr : Ardoise valide ce qui attend avant de fermer, et refuse si le
  disque refuse. Il reste alors ouvert, le bureau fermé, et le verrou est
  redemandé à chaque relevé (dette A-ANNULE, 2026-12-26).
- **La clé de secours neuve passe avant le verrouillage.** Tant qu'elle n'était
  pas rendue, le bureau lisait « ouvert » et redemandait le verrou à chaque
  relevé : des fermetures lentes pouvaient se succéder sans fin et la clé ne
  jamais venir (relecture du 2026-12-26). Elle est rendue au bureau dès qu'elle
  existe, et une fermeture constatée couvre les demandes arrivées pendant elle.
  Elle n'y est qu'en mémoire : un bureau qui s'arrête avant qu'elle soit notée
  la perd, rien ne la récupère. Tant qu'elle attend « Terminer », ni rotation,
  ni phrase, ni activation ne part : une seconde demande ramène sa fenêtre, et
  verrouiller puis déverrouiller la fait revenir, la même.
- **Une clé de secours neuve n'est jamais à l'écran d'un bureau verrouillé**
  (Jaspe 0.83.0). Verrouiller ne faisait que recouvrir sa fenêtre : Échap la
  découvrait, et elle ouvre le volume. Elle quitte l'écran au verrouillage, et
  ni Échap, ni Alt + Tab, ni le lanceur ne la montrent ; la phrase la ramène
  (scénarios `cle-montree` pour une rotation, `cle-premiere` pour une première
  protection, qui cherchent ses seize groupes dans chaque écran verrouillé).
  L'arrêt demandé avant « Terminer » prévient qu'elle sera perdue, sans la
  montrer si le bureau est verrouillé (`cle-arret`). Le bureau n'éteint que sur
  la réponse à cette question : `Request::PowerOff` est la seule voie vers
  `arret`. Le bouton de la machine tenu enfoncé, une coupure ou un arrêt du
  bureau ne préviennent pas.
- **Volume sans protection.** Silex + L n'appelle pas le service, ne tue aucun
  shell et le dit (scénario `terminal-reglages`).
- **Mort d'un shell.** Elle vaut pour tout ce qu'il a créé : `terminald` attend
  que le noyau ne garde plus rien en réserve à son compte. Il attend 100 ms au
  plus par shell, puis 800 ms après la fin de cet essai avant le suivant, qui
  que ce soit qui le redemande et même si le shell est sorti de lui-même. Ce
  que cela laisse au bureau n'est pas mesuré. Leur mort est constatée
  entre-temps sans attendre. Au bout de deux secondes à l'heure du bureau, un
  bandeau le dit, devant tout autre. Le mettre dans la bande du bureau a été
  essayé et écarté : la mort des shells attendait la fin d'un calcul de clé
  (scénario `verrouiller`).
- **Reste** : si le noyau refuse de tuer un shell et que le service ne
  verrouille pas, ce shell garde ses fichiers partagés jusqu'à l'arrêt.
- **Fermeture.** Fermer un shell révoque son terminal et demande aussitôt sa
  mort au noyau ; avant, il gardait une seconde ses fichiers partagés. La
  fermeture n'est acquise qu'à sa mort vérifiée ; un refus du noyau, une
  réponse illisible ou absente la laissent due, et elle est redemandée. La
  poignée des fichiers d'un shell ne se révoque pas à part : seule sa mort la
  ferme.
- **Échéances des clés.** Sur le fil des clés : 2 s pour lire l'état, 3 s
  pour verrouiller, 60 s pour une phrase, une heure pour une première protection
  ou une rotation. Dette J-FIL close. Pendant une demande, `ardoised` ne répond
  à personne : les autres appels du bureau qui en dépendent attendent 50 ms au
  plus, le plus souvent sans réponse, aucun shell n'est lancé.
- **Fil des shells.** Fermer une fenêtre ou verrouiller n'attend plus
  `terminald` : le bureau note ce qui doit mourir, un troisième fil le demande
  et publie l'acquittement, qui ne vaut que pour la coupure lue avant l'appel.
  Aucune des six méthodes des clés n'attend un service.
- **Reste : la boîte des clés n'a pas de borne stricte** (dette J-BOITE,
  2026-12-26). Les deux fils la prennent par un verrou et cèdent leur cœur tant
  qu'elle est prise. Elle n'est tenue que le temps de déplacer quelques mots,
  sans appel au noyau ; mais un fil arrêté en la tenant ferait attendre l'autre
  sans fin, écran compris.
- **Reste : le fil de l'écran attend les autres services** (dette J-BOUCLE,
  2026-12-26, 0.51.0 visée). Un service vivant mais lent fige le bureau, le
  verrouillage compris, jusqu'à l'échéance de chaque échange, et une opération
  en fait plusieurs : 5 s pour lire un fichier, 10 s pour le changer ou le
  valider (30 s au démarrage, avant que le bureau soit servi), 10 s pour les
  réglages et le réseau, 2 s pour le matériel, 5 s pour ouvrir un Terminal et 1
  s par échange avec lui. Au-delà, une écriture lente est d'issue inconnue. Il
  faut que Jaspe sache attendre ailleurs.
- **Changement de fichier sans réponse.** Parti sans réponse, ou fait sans que
  sa validation soit acquise, il est rendu `FilesError::Unconfirmed` : l'écran
  et le journal disent qu'il a pu se faire. Restent des échecs certains
  (`Unavailable`) : une lecture ; une demande que le noyau refuse avant de la
  remettre, ou que l'horloge a empêché de partir ; un remplacement arrêté avant
  le renommage de son brouillon, l'ancien contenu étant intact ; un service déjà
  mort. Le noyau rend la même erreur quand plus personne ne reçoit et quand le
  service meurt avec la demande : une question sans effet part donc avant
  chaque changement, et sans réponse rien n'est envoyé. Restent un doute une
  échéance passée et un service mort entre la question et le changement, que la
  demande ait été livrée ou non.
- **Copies et renommages.** `create_with` place un brouillon par un renommage qui
  refuse l'existant : le service juge le nom final et le donne d'un seul geste.
  Le nom du brouillon (`<nom>.~sfs`), lui, n'est pas protégé par Ardoise :
  `Client::stage` supprime ce qui le porte, dossier vide d'un autre compris, sans
  aucune concurrence. Défaut trouvé à la relecture de la 0.50.0 et déjà présent en
  0.49.1 (`Client::replace`, pour Notes comme pour les copies). Le pont demande
  maintenant si ce nom est libre et refuse sinon ; il refuse aussi tout nom en
  `.~sfs`. Ardoise ne regarde pas les descendants d'un dossier renommé ; le pont
  les parcourt quand le nom s'allonge, et refuse avant d'envoyer si l'un
  dépasserait 255 octets, au-delà de 16 384 entrées, ou si l'objet ne se laisse
  pas examiner. Restent (dette A-NOMS) : un dossier vide créé sous le nom du
  brouillon entre la question et l'ouverture est supprimé ; deux programmes qui
  placent le même nom au même moment peuvent se prendre le brouillon ; un
  descendant créé entre le parcours et le renommage n'est pas vu ; un chemin de
  plus de 125 octets ne reçoit pas de fichier, chemin de travail d'une copie
  compris : des copies possibles en 0.49.1 sont refusées dans un dossier de plus
  de 105 octets.
- **Silex + L peut être perdu** (dette J-BOUCLE). Le bureau est figé par une copie,
  service sain compris, ou par un service lent ; la file du pilote d'entrée garde
  256 événements, et pleine elle est vidée. Un appui suivi de mouvements de souris
  du même pilote disparaît alors, et l'écran reste ouvert. Déduit du code, ni
  reproduit ni mesuré.
- **Mémoire d'une copie** (dette J-TAS). Les noms du plan et le contenu lu sont
  rendus au tas sans être mis à zéro ; ils peuvent rester dans la mémoire du bureau
  après un verrouillage. Rien ne les affiche. Comme en 0.49.1.

- **Secrets entre les deux fils.** La phrase est copiée une fois dans la boîte,
  effacée après usage ou à l'abandon ; la clé neuve n'y reste que jusqu'à sa
  lecture par le dialogue.
- **Captures d'essai.** L'écran passe de QEMU au banc par un tube nommé, jamais
  par un fichier. Dès qu'une clé de secours a pu être faite, l'unique fonction
  qui écrit une image refuse, jusqu'à ce que celle de la clé soit connue ou
  qu'il soit sûr qu'aucune n'a été faite. Ensuite, elle cherche les seize
  groupes dans chaque image et n'écrit rien si un seul s'y trouve : aucun seuil
  de points changés ne vaut preuve. Limite : un groupe redessiné autrement
  (autre taille, autre couleur) ne serait pas reconnu ; la place qu'avait la
  fenêtre est noircie en plus dans les images du verrouillage. La clé de secours
  tapée (`chiffre-secours`) n'a pas de modèle : aucune image n'est gardée
  ensuite.
  Avant, chaque capture passait par un fichier effacé après lecture : un banc
  interrompu pouvait l'y laisser. Le journal est aussi relu : quatre groupes de
  quatre chiffres hexadécimaux qui se suivent, quarante chiffres sur une ligne,
  quoi qui les entoure, ou seize chiffres répartis sur des lignes qui, après le
  nom du service, ne portent que des groupes. Y échapperaient moins d'une ligne de
  la clé, ou des groupes isolés au milieu d'autres mots. La clé tapée est connue :
  deux groupes qui se suivent ou trois isolés suffisent, sans égard à la casse, à
  la ponctuation ni aux fins de ligne.

- **Le journal reste affiché** au verrouillage : il ne vient pas du volume.
- **Clés.** Le dialogue dit l'issue (dette J-CLE close) ; une réponse perdue
  n'est jamais une réussite. Une clé de secours dont le disque n'a rien confirmé
  est montrée quand Ardoise la rend ; sinon l'issue est « réponse perdue ».
  L'issue est gardée en mémoire jusqu'à « Terminer », verrouillage compris
  (dette J-CONF close) ; une clé neuve n'est pas à l'écran pendant ce temps ; quatre places hors des 64 fenêtres sont gardées aux surfaces
  du système. Le journal n'écrit un succès que sur une réponse complète.
- **Mémoire.** Un Terminal tient au plus 42 Mio, démontré terme à terme par
  Jaspe, et son image. À 3840 × 2160 : l'écran (32), deux Terminal et leurs
  images (148), une image doublée le temps d'un changement de taille (32), le
  reste du bureau et la réserve de Jaspe (20), soit un tas de 232 Mio et un
  quota de 248. Mesuré le 2026-12-26, deux fenêtres vraiment
  pleines : 146 Mio tenus (149 340 Kio au compte du noyau ; une mesure de la
  veille, avant Jaspe 0.81, donnait 147 040).
  Au-delà, une fenêtre est refusée et le bureau continue (dette J-MEM close) ;
  l'image de l'écran et les petites demandes des applications restent des
  erreurs qui l'arrêtent, d'où un tas compté au pire.
- **Moniteur** écrit au journal, que Terminal peut montrer : ses trois
  premières mesures (temps, appels, mémoire), le nom des processus vivants,
  et ce que le noyau ne mesure pas. S'y ajoute dans cette version le compte de
  mémoire par processus, limité au bureau dans l'image livrée.
- *Non joué* : un disque qui refuse pendant un changement de clé (hôte
  seulement), un service des clés muet, un noyau qui refuse de tuer (hôte
  seulement), la molette et la barre sous QEMU (essais de Jaspe), une vraie
  machine.

## 0.51.0 : le bureau dessiné par la carte

- **Ce qui sort.** Des copies des couches du bureau vont à `opaled`, jamais une
  fenêtre protégée, un champ masqué, une surface du système ni l'écran verrouillé
  (Jaspe, `exit.rs`, porte unique et fermée par défaut). Le réglage est éteint au
  départ.
  Une fenêtre ordinaire sort telle quelle, avec le secret qu'on y aurait écrit
  (Notes) ou affiché (Terminal).
- **Qui tient quoi.** L'accélération de la carte a deux tenants, `opaled` et
  `rendud` : celui-ci s'en sert une fois, avant tout moteur, pour savoir si la
  carte sait dessiner, puis la garde pour la donner au moteur suivant. Le point
  d'appel du moteur en a deux aussi, le bureau et `rendud`, qui ne s'en sert pas :
  il le garde pour en redonner un double au bureau qui n'aurait pas reçu le
  premier. `opaled` reçoit en plus son point de réception et son journal. Le
  bureau a `endpoint:rendu` et l'écran, pas l'accélération. Les essais du
  manifeste refusent tout autre tenant.
- **Mort constatée.** Le bureau ne dit le moteur mort à Jaspe que si `rendud` l'a
  vu mort et démonté, ou si le noyau dit que `rendud` n'est plus. Un appel au
  moteur qui échoue autrement que par l'échéance n'en est pas une preuve : la
  mémoire prêtée est reprise, plus rien ne part, le moteur est tué, et la réponse
  n'est donnée qu'après.
- **Retrait.** La mémoire de transfert est dérivée et reprise par le noyau à la
  mort, à la fermeture et à la condamnation. Oubli non confirmé, ou 5 s de
  silence : le moteur est tué, la mort redemandée toutes les 100 ms, et rien ne lui
  est plus confié avant le prochain démarrage.
- **Écran d'un bureau précédent** : à chaque prise de la carte, avant de savoir si
  la session est verrouillée, du noir est montré et le pointeur caché, même si la
  mémoire reçue est déjà noire. Refusé par le pilote, ou présenté en partie
  seulement d'après lui, rien n'est dit effacé : l'image est rendue et la
  prise recommence au battement suivant ; sans carte tenue, aucun moteur.
- **Limites acceptées et dites.** Un moteur compromis voit les fenêtres
  ordinaires et peut imiter la demande de phrase. L'hôte d'une machine virtuelle
  peut garder des copies après un oubli confirmé. La mort du moteur n'efface ni la
  carte ni l'anneau.
- **Verrouiller, réglage allumé.** Au tour où le bureau lit Silex + L, dans
  l'ordre : (1) la fermeture du volume est demandée au fil des clés ; (2) les
  shells sont coupés ; (3) les fenêtres sont vidées et la demande de phrase prend
  la saisie ; (4) le battement de la carte, premier appel au pilote ; (5) l'oubli
  est demandé au moteur ; (6) le processeur présente l'écran verrouillé. La
  fermeture est donc demandée avant tout appel à la carte, mais elle est
  asynchrone : elle se constate ensuite, peut attendre une opération de clés en
  cours, et peut échouer. Le bandeau qui le dit et la nouvelle demande viennent du
  bureau : retenu par la carte, il ne fait ni l'un ni l'autre avant son retour, et
  le volume reste ouvert d'ici là.
  Ce qui est garanti de l'oubli est sa **demande** avant l'écran ; sa confirmation
  vient avant ou après.
  Les appels (4) et (6) n'ont pas d'échéance. Le pilote attend une dizaine de
  secondes (`HELD_NS`, Quartz, pour un lot) une commande que le moteur n'a pas
  finie ; toujours inachevée, il sort, `init` le relance et le bureau attend ce
  pilote neuf. Tout ce temps, **sans borne garantie tant que D-VERROU-ECRAN est
  ouverte**, l'image d'avant reste affichée et le bureau ne lit plus rien ; retenu
  en (4), il n'a pas encore demandé l'oubli. Si la touche est tapée alors, le
  verrouillage lui-même attend, et la file des entrées peut la perdre (J-BOUCLE).
  Lu dans le code, non joué. Moteur sain, mesuré : en 1360 × 768, oubli
  demandé 5 ms après la touche lue, écran présenté à 19 ms, oubli confirmé à 78 ;
  en 3840 × 2160, vingt fois, 7 à 19 ms, 45 à 62 ms et 224 à 516 ms. Le réglage reste éteint
  au départ. L'éteindre après usage ferme la séance sans arrêter `opaled`, qui
  reste lancé jusqu'au redémarrage.
- **Réglages lus sur le volume.** Le fil des clés prie `reglagesd` de les oublier
  dès qu'il constate la fermeture, sans passer par le bureau, que le pilote de la
  carte peut retenir ; une phrase ou un verrouillage en attente passe d'abord, et
  un `reglagesd` muet ne le retient que 50 ms par essai. La fermeture étant asynchrone, cela peut suivre l'écran
  verrouillé. Ce ne sont pas des secrets.
- **Durées mesurées et estimées, aucune garantie.** Un appel au moteur demande
  5 ms et rend la main en 5 à 23 ms : le noyau sert les échéances à son battement
  de 10 ms (130 appels mesurés, 57 au-delà de 5,5 ms ; dette D-BATTEMENT). On en
  déduit 46 ms d'attente du moteur pour un verrouillage (deux appels), 69 si le
  bureau finit au même tour, 62 pour un tour ordinaire, 85 si un doute y est
  découvert. Ni l'appel au pilote, ni la composition n'y sont comptés.
- **Images en retard en 3840 × 2160** (dette D-4K-IMAGE). Une image isolée passe
  parfois ses 200 ms. Relevé : dessin fini à 20 ms, puis 321 ms dans l'appel au
  pilote pour la montrer ; le processeur a l'écran à 389 ms, la carte est réessayée
  une seconde après et montre la suivante en 56 ms. Rien n'est oublié ni condamné.
  `opale-ferme-4k` et `opale-fenetres-4k` les comptent sans les juger : ils exigent
  un bureau vivant, aucun oubli ni condamnation imprévus, la même séance (une
  neuve après l'oubli pour le premier) et l'ombre à la fin. Sur les cinq dernières
  passes de vingt fenêtres : 0, 0, 0, 0 et 2 images en retard ; avant elles, 1, 0
  et 3. `opale-ferme-4k` joue une image d'essai où le bureau retient 1,5 s la
  deuxième tranche de Réglages : la copie de cette fenêtre dure 0,1 s, moins que la
  touche n'en met à la fermer.
- **Mémoire.** Quotas réservés : 627 Mio. Mesuré le 2026-12-26 : bureau à partir
  de 496 Mio, shell de 624, `rendu` de 672. En dessous, il n'est pas lancé et le
  processeur dessine.
- *Non joué* : une carte réelle ; ces scénarios en intégration continue, où Venus
  manque.

## 0.52.0 : le noyau tient l'heure

Sujet sensible : un noyau neuf (ordonnanceur, minuterie) sous tout le système.

- **Droits et manifeste inchangés.** Aucune capacité, aucun service, aucun quota de
  plus. Jaspe est le même.
- **Attentes revues.** Une échéance courte est maintenant servie à son heure. Le tour
  de `reseau` demandait 5 ms et en durait 10 : il demande 10, pour ne pas réveiller
  un cœur deux fois plus souvent. La relecture des clés au démarrage (5 ms) est
  bornée à 4 s. L'avis à `reglagesd` (50 ms), la lecture de l'état des clés
  (250 ms) et la question à `reseau` (5 ms, reposée une seconde après) gardent leurs
  valeurs, tenues de plus près.
- **Appels au moteur**, 12 passages avec la carte, gestes et préparation : 2 000 sans
  réponse, 5,0 ms le plus souvent, 268 au pire. Hors appels de plus de 20 ms, 13,1
  au pire (5 à 23 avant, gestes seulement). On en déduit 27 ms d'attente du moteur
  pour un verrouillage, 40 si le bureau finit au même tour, 42 pour un tour
  ordinaire, 55 si un doute y est découvert ; ni l'appel au pilote ni la composition
  n'y sont comptés. D-BATTEMENT est fermée pour le mécanisme ; le partage du cœur est
  D-BANDE.
- **Appels lents** (dette D-APPEL-LENT), les mêmes 12 passages : 27 appels de plus de
  20 ms, tous dans les 8 passages en 3840 × 2160 avec relecture, aucun dans les 2
  sans relecture ni dans les 2 en 1360 × 768 ; 268 ms au pire sans réponse, 295 pour
  un appel qui l'a eue. 3 arrêts observés depuis l'hôte (QEMU calcule, l'invité ne
  tourne pas) ; les 24 autres appels lents ressemblent mais n'ont pas été observés ;
  cause non établie. Rejoués ensuite une fois : 4 appels lents en 3840 × 2160 avec
  relecture (282 ms au pire, répondu), aucun en 1360 × 768 ; aucun appel refusé dans
  les deux. Un verrouillage tapé pendant un tel appel l'attend : les
  estimations ci-dessus ne valent pas alors.
- **Images en retard en 3840 × 2160** : trois en 14 passages de `opale-fenetres-4k`,
  aucune en 11 de `opale-ferme-4k`. L'une a été datée : 305 ms dans l'appel au
  pilote (`show_blob`), l'hôte n'étant pas observé. Un autre `show_blob`, de 163 ms,
  l'a été : QEMU calculait, l'invité ne tournait pas. Cause non établie, D-4K-IMAGE
  reste ouverte.
- **Verrouillage** : moteur sain, en 1360 × 768, oubli demandé 7 ms après la touche lue,
  écran présenté à 20 ms, oubli confirmé à 57 ; en 3840 × 2160, quinze fois, 7 à
  23 ms, 37 à 70 ms et 113 à 161 ms (224 à 516 avant).
- **Clé** : une image qui porte la marque `OPALE-TEST-BUILD` ou celle de la mesure de
  fluidité est refusée.
- *Non joué* : une machine réelle. Le repli cœur par cœur est essayé par Basalte, pas
  ici ; les notes de la clé disent comment lire le mode pris.

## 0.53.0 : phrase montrée, touches tenues

- **Défaut corrigé, présent dans toutes les versions publiées de la 0.45.1 à la
  0.52.0** : la phrase du volume, montrée par « Afficher », restait à l'écran, lisible
  de qui passait. Bornes lues dans le code que chaque étiquette épingle (Jaspe 0.70.0 à
  0.85.0), sans rejouer ces versions : à la perte du clavier, le champ se redessinait
  sans se masquer ; Silex + L (0.50.1, 0.51.0, 0.52.0) devant la fenêtre de
  déverrouillage ne le masquait pas. « Verrouiller maintenant » n'est pas en cause :
  dès la 0.46.0, « Changer la phrase » et « Nouvelle clé » se ferment avec le volume. La
  0.44.1 n'a pas « Afficher ». Ni écriture, ni envoi : l'exposition est celle de l'écran.
  Corrigé par Jaspe 0.87.0 : montrée, une phrase ne l'est que tant que son champ a le
  clavier, et le verrouillage masque toute la fenêtre.
- **Joué** avec une phrase fausse et publique (aucune image d'essai ne porte de vraie
  phrase) : dans la fenêtre de déverrouillage, sous la question d'arrêt puis par
  Silex + L, l'écran redevient au point près celui des points ; dans « Changer la
  phrase… », volume ouvert, Silex + L rend au point près la demande du démarrage. Ces
  fenêtres sont des surfaces du système, qu'Alt + Tab ne quitte pas. « Nouvelle clé »,
  même champ et même fenêtre, n'est pas jouée phrase montrée.
- **Relâchements déclarés** (`Platform::sends_releases`) : les deux pilotes de clavier
  branchés, PS/2 et USB, les envoient, et `KeyboardLost` couvre un état perdu. Sans
  cette ligne, l'essai USB échoue (une seule lettre écrite).
- **Deux claviers** : le bureau n'en voit qu'un (`silex_pilotes::input::Keyboards`), du
  premier appui physique d'une touche à son dernier relâchement ; ni les répétitions du
  PS/2, ni la même touche tenue des deux côtés n'arrêtent plus sa répétition. Essai de
  l'hôte, avec le vrai `Devices` de Jaspe et des appuis chevauchants ; pas joué avec deux
  claviers dans QEMU. Un relâchement perdu et signalé relâche tout. Perdu sans que le
  pilote le sache, il laisse la lettre se répéter jusqu'à la touche suivante : elle ne
  presse aucun bouton, mais écrit dans un champ, et dans Terminal, Entrée comprise. La même
  touche sur l'autre clavier peut alors rester muette une fois ; la seconde l'emporte.
- **Actions destructrices** (applications du bureau, pas les programmes de Terminal, qui
  reçoivent toute répétition) : ni Suppr tenue, ni un second Suppr, ni Entrée tenue ne
  répondent à une question ; Tab puis Entrée y répond. Chaque écran vu pendant que la
  touche est tenue est jugé, puis le disque est relu. La règle « touche tenue » retirée
  de Jaspe, les scénarios échouent : pour Entrée devant « Remplacer », pour Suppr dans la
  liste de Notes. Dans Fichiers, Suppr ne confirme plus de toute façon.
- **Limite** : un clavier qui répète en relâchant et en pressant la touche n'est arrêté
  que par « Annuler » choisi d'avance. Dit dans le manuel.
- **Protocole d'affichage, version 2** : aucun programme de l'assemblage ne dessine
  encore par `jaspe-wire` ; un programme resté en version 1 serait refusé.
- **Présentation par lot** : l'image part vers la carte par messages de trois zones,
  montrée au dernier seulement ; l'écran de verrouillage ne paraît pas par morceaux.
  Sur le tampon du micrologiciel, les zones sont copiées à la suite, comme avant.
- **Mémoire partagée d'Opale 0.14.0** : disponible, pas demandée ; le bureau n'a reçu
  aucun droit de plus.
- **Verrouillage avec la carte**, moteur sain, vingt fois en 3840 × 2160 : oubli
  demandé en 8 à 19 ms, écran en 33 à 51, oubli confirmé en 107 à 153 (relevé
  `v53-opale-verrous-4k.log`). D-VERROU-ECRAN reste
  ouverte : rien n'y change quand le moteur laisse une commande inachevée.
- **Appels lents** : sur 2 passages en
  3840 × 2160 avec relecture, 9 appels de plus de 20 ms : 295 ms au pire sans réponse, 348 avec ;
  une présentation de 699 ms (relevés `v53-1-fluidite-opale-4k` et
  `v53-2-fluidite-opale-4k`, `.log` et `.serial`). D-APPEL-LENT et D-4K-IMAGE restent ouvertes, cause
  toujours non établie.
- **Relevés** : les chiffres de la 0.53.0 viennent de ces fichiers et des autres
  `v53-*`, gardés hors du dépôt avec ceux de la 0.52.0. Tous pris sur la révision
  `e487c2a`, la première candidate, et pas refaits sur la version publiée : les
  corrections d'après changent la réunion des claviers et l'arrêt d'une présentation
  vide, ni le dessin ni les appels au moteur. Hôte KVM, 3 tours par passage, médianes :

  | Geste | Machine | 0.52.0, 1 passage | `e487c2a`, 2 passages |
  |---|---|---|---|
  | Terminal défile, images/s | 3840 × 2160, processeur | 45 | 62, 62 |
  | | carte, avec relecture | 16 | 18, 17 |
  | | carte, sans | 23 | 32, 32 |
  | Lanceur ouvert, ms | carte, avec relecture | 55 | 60, 60 |
  | | carte, sans | 39 | 41, 41 |

## 0.54.0 : images d'essai de la carte graphique Intel

Ce qui change pour la sécurité, dans ces images seulement :

- **Un second détenteur de `power` et de `log-read`** : `retour`, qui n'a en plus que
  son dossier privé chez Ardoise et son journal. Il n'a pas de point de réception :
  personne ne lui demande rien. Dans l'image livrée, `arret` et le bureau restent
  seuls à les tenir.
- **Le droit `registry:0x02030000`**, tenu par `igd` seul : le gestionnaire ne lui prête
  que les registres de la carte allumée, sans droit d'écriture. Quartz le prouve sous
  QEMU, sur une carte simulée.
- **Le journal du noyau va sur le disque**, en clair, dans la partition d'essai : il
  décrit la machine. Un volume fermé par une phrase ne le reçoit pas.
- **Ni micrologiciel, ni réseau enregistré, ni droit sur une carte Wi-Fi** ; la
  variable qui désigne un réseau enregistré y est ignorée.
- **La clé ne peut pas les porter** : la marque d'essai de `retourd`, les noms des deux
  programmes et le droit de puce la font refuser, chacun à lui seul. L'image livrée est
  jugée de même à chaque construction.

Limites : l'ordre « écran pris, puis examen » n'est pas garanti sur plusieurs cœurs
(D-ESSAI-CONSOLE) ; un noyau figé demande le bouton (D-ESSAI-RETOUR) ; rien n'a été
lancé sur une vraie carte.

Relecture de sécurité du 27 décembre : aucun constat grave, un important, huit mineurs,
tous traités.

- **Partition vierge** : Ardoise la lit en entier avant de la formater, et le
  redémarrage au bout de deux minutes l'aurait coupée à chaque fois. `retour` le lit au
  journal et attend, trois heures au plus. Il se fie aux lignes d'Ardoise et d'`init` :
  un service de fichiers figé retient donc le redémarrage jusqu'à cette limite.
  Essayé à la main sous QEMU sur une partition vierge de 4 Go : attente, formatage,
  journal gardé, redémarrage, 411 s en tout. Lecture à 13 Mo/s, donc environ 80 minutes
  calculées pour 64 Go ; jamais mesuré sur une vraie machine.
- **Journaux** : les huit derniers restent, au lieu des huit premiers.
- **Images** : les listes de services embarquées de A et B sont comparées, chaque dossier
  dit qu'il ne se publie pas, et un dossier d'un autre n'est jamais effacé.
- **Relevés privés** : leur dossier de travail est ignoré par le `.gitignore` versionné.

## 0.55.0 : des fenêtres dans la mémoire du moteur

Sujet sensible : mémoire partagée entre le bureau et le moteur de rendu, verrouillage.

- **Ce que le bureau reçoit** : une poignée de mémoire par fenêtre partagée (lire, écrire,
  projeter ; pas transmettre), acceptée seulement avec la première issue qui suit sa
  demande, et fermée si Jaspe ne la prend pas. Toute autre poignée du moteur est fermée
  à l'arrivée.
- **Ce que le moteur gagne** : aucun droit. Il lit les pixels d'une fenêtre pendant
  qu'elle est peinte, et non plus après ; ce sont les fenêtres dont il recevait déjà la
  copie. Il peut écrire dans cette mémoire : le bureau n'y relit rien.
- **Qui n'est jamais partagé** : `Desktop::may_share`, dans Jaspe, est le seul juge.
  Scénario `opale-secret`, une nouvelle clé de secours : du geste qui demande la phrase à
  la clé montrée, aucune mémoire prêtée, pas même un instant ; ce qui l'était est rendu,
  puis l'oubli de tout demandé et confirmé. Non éprouvés : que le retrait précède la
  première image de la fenêtre, le déverrouillage, le champ Wi-Fi, les aperçus, le coffre
  (dette S-SECRET).
- **Verrouillage** : le bureau retire les projections avant de présenter l'écran
  verrouillé. Dans `opale-partage`, `opale-verrou` et leurs pareils en 3840 × 2160, le
  noyau l'a confirmé à chaque fois, après la touche et avant l'écran ; un verrouillage sans
  rien de partagé les fait échouer. Vingt fois de suite en 3840 × 2160, après la touche lue : rendues
  en 12 à 23 ms, oubli demandé en 14 à 25, écran en 40 à 61, oubli confirmé en 134 à 169.
  Terminal agrandi, deux passages : 35 et 51 ms, écran à 62 et 81, oubli confirmé à 182 et
  136.
- **Mémoire reprise juste avant une écriture** : la faute de page est rendue en erreur par
  `jaspe-lent`, la projection part, Jaspe repasse à la copie, la séance continue
  (`opale-reprise`). Le moteur tué pendant un défilement (`opale-mort-partage`) n'a pas
  passé par cette faute : le bureau s'aperçoit de la mort avant d'écrire. D'où une image
  d'essai où le bureau prête et reprend une mémoire à lui, par les appels qu'emploie le
  pilote. L'ordre reprise, faute, retrait est jugé, et la carte dessine de nouveau dans la
  même séance. Non éprouvés : une reprise au milieu d'une écriture, et que chaque image
  suivante vienne d'une copie (dette S-REPRISE).
- **Retrait non confirmé** : journal `FAILED: lent memory still in the desktop`, moteur
  condamné jusqu'au prochain démarrage du bureau ; l'écran se verrouille quand même.
  Essayé sur l'hôte seulement.
- **Images en retard en 3840 × 2160** : une à chacun de trois passages de `opale-partage-4k` ;
  comptées et dites, pas jugées, comme dans `opale-fenetres-4k` et `opale-ferme-4k`
  (D-4K-IMAGE). `opale-verrous-4k` n'en admet aucune.

**Fluidité, sous émulation.** 0.54.0 puis 0.55.0, passages alternés, deux chacune, trois
tours par passage ; images par seconde, médiane des tours de chaque passage. Hôte KVM,
cœurs 6 à 13, rien d'autre de lourd. « Nue » : sans la relecture de l'écran par QEMU. Le
noyau et les pilotes changent aussi entre les deux. Dernière colonne : l'assemblage 0.55.0
sur une révision de travail de Jaspe 0.89.0 (`2f16ef5`), avant les nouveaux Basalte et
Quartz, avec `shares` rendu faux. C'est une construction intermédiaire : elle indique ce
qui vient du partage, sans l'isoler aux épingles finales. Les mesures ont été prises avant
les corrections de relecture, qui n'ajoutent au chemin d'une image qu'une ligne de journal
par mémoire prêtée.

| Geste | 1360 × 768 | 1360 × 768 nue | 3840 × 2160 | 3840 × 2160 nue | sans partage, 3840 × 2160 / nue |
|---|---|---|---|---|---|
| fenêtre déplacée | 122, 123 → 123, 123 | 123, 123 → 123, 123 | 37, 37 → 36, 37 | 61, 61 → 62, 61 | 37, 37 / 61, 61 |
| liste de Fichiers | 62, 62 → 61, 62 | 62, 62 → 62, 62 | 27, 28 → 33, 34 | 60, 59 → 61, 62 | 28, 28 / 55, 58 |
| Terminal | 82, 84 → 62, 62 | 116, 118 → 62, 62 | 20, 18 → 25, 25 | 33, 35 → 32, 33 | 19, 19 / 33, 34 |
| Terminal agrandi | 61, 60 → 62, 62 | 62, 62 → 62, 62 | 10, 11 → 13, 13 | 15, 16 → 21, 21 | 10, 10 / 15, 15 |

- Pire écart entre deux images, Terminal en 3840 × 2160 nue : 102 et 64 ms avant, 35 et 35
  après ; liste de Fichiers, 37 et 43, puis 24 et 26.
- La molette donne 62 crans par seconde. Terminal en 1360 × 768 montrait beaucoup de crans
  deux fois, par le processeur puis par la carte ; il les montre une fois. La première
  image d'un cran vient aussi vite (6,7 ms contre 7,6) ; dans un Terminal agrandi, plus
  tard (8,9 contre 5,9).
- Première image d'une frappe, au pire, en 1360 × 768 avec relecture : 14 ms, contre 10 et
  11 ; ailleurs, pas plus tard qu'avant.
- **Ce qui coûte encore** : dettes J-CRANS et J-ATTENTE. Avec Jaspe 0.88.0, qui peignait
  par le tampon arrière, le partage perdait : 12 images par seconde au lieu de 16, Terminal
  agrandi nue. C'est pourquoi cette version a attendu la 0.89.0.
- **Sans carte**, avant et après l'arrivée du partage (Jaspe 0.88.0), un passage chacun : mêmes cadences (Terminal agrandi, 62 et 62
  en 1360 × 768, 31 et 31 en 3840 × 2160 ; tout le reste, 123 ou 62) ; captures du bureau
  identiques au pixel, hors des numéros de version de « À propos ».
- Relevés gardés hors du dépôt : `f55ref1`, `f55ref2`, `f55avec1`, `f55avec2`,
  `j90sans1`, `j90sans2`, traces `t90avec` et `t90sans`, `pav`, `pap` ; ceux de la 0.88.0, `ap1` et `ap2`.

**Briques.** Basalte 0.39.0 → 0.44.1 et Quartz 0.43.0 → 0.44.1 : épingles seules, aucune
capacité ni aucun service de plus. Quartz porte des constructions d'essai
(`essai-reprise`) qui prennent la main sur une carte Intel allumée, et Basalte des noyaux
d'essai (`trial-*`) ; aucun n'est construit ici. Leur marque fait refuser l'image ordinaire
à sa construction et la clé avant toute écriture, dans le noyau et le chargeur comme dans
l'image de démarrage : jusqu'ici, la clé ne jugeait que cette dernière.
