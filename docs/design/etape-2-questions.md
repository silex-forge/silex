# Étape 2 — incohérences et trous de la conception, avec recommandation

Statut : **questions ouvertes**, écrites le 2026-12-09, versées dans le
dépôt Silex le 2026-12-11. **Tranchées le 2026-12-11** : Q1 (jalon
IOMMU 2.5 adopté), Q5 (`rt` minimal et `silex-spawn` en 2.3), Q11
(numérotation, conséquence de Q1) ; les autres restent ouvertes. « E2 » = [conception de l'étape 2](2026-12-07-silex-etape-2-pilotes.md) ;
« CE » = [conception d'ensemble](2026-12-07-silex-os-design.md). Chaque
recommandation est tranchée selon l'ordre : sécurité, performance,
légèreté, qualité, stabilité, beauté. Les plans des jalons
([`../plans/etape-2/`](../plans/etape-2/00-decoupage.md)) appliquent déjà
la recommandation ; si le propriétaire tranche autrement, le plan cité
change. Q11 (numérotation des versions) est en partie dépassée : depuis
le découpage, chaque projet a sa propre version, et l'étape 2 n'a pas
encore de dépôt.

## Les cinq plus importantes

1. **Q1** — IOMMU : non-objectif d'E2, mais promis à l'étape 2 par
   l'écart consigné. → Jalon 2.5 VT-d sous QEMU.
2. **Q3** — Projections périmées des fenêtres après relance ou vol de
   session. → Partition fixe des parts DMA + un client par classe ;
   `memory_revoke` à l'étape 3.
3. **Q2** — Fils par file contre notifications liées à l'`Endpoint`, et
   affinité par processus seulement. → Notifications privées par fil,
   affinité par fil en 1.8.
4. **Q4** — Droits de la part DMA : sans `DUPLICATE` ni `TRANSFER`, un
   pilote ne peut pas donner de fenêtre. → Les ajouter.
5. **Q9** — `flush` sans `VIRTIO_BLK_F_FLUSH` traité comme un succès. →
   Répondre `NotDurable`.

(Numérotation alignée sur les renvois des plans ; l'ordre ci-dessus est
celui de l'importance.)

## Questions

### Q1 — IOMMU : non-objectif ou promesse de l'étape ? (sécurité)

**Décidé le 2026-12-11 : jalon 2.5 adopté** (la recommandation).

- E2 §2, non-objectifs : « IOMMU (voir 9.6 et section 15). » — **la
  section 9.6 n'existe pas** (§9 s'arrête à 9.3).
- CE 6.3 (relecture 0.4.66, M6) : « la réponse est le remappage des
  interruptions de l'IOMMU, au jalon des pilotes (étape 2), qui filtre
  les vecteurs » ; clôture du jalon 1.5 : « Vecteurs 16 à 31 sans code
  d'erreur → étape 2, remappage des interruptions de l'IOMMU » ; plan 1.5,
  l. 986 (même phrase).
- CE 4.6 : « L'IOMMU est prévue avec le support du matériel réel. »
  Plan 1.8, « Laissé à plus tard » : « Remappage des interruptions (VT-d)
  … avec l'IOMMU et le matériel réel. »
- E2 §15.1, colonne « Ne peut pas » d'un pilote : « lever une
  interruption par la table MSI-X (il ne l'a pas) » — vrai pour la table,
  **faux pour l'effet** : un pilote qui programme une DMA vers
  `0xFEE0_0000` lève une interruption de son choix (vecteurs 16 à 31
  compris) sans remappage.

**Recommandation** : tenir la promesse consignée. QEMU `q35` émule VT-d
(`intel-iommu,intremap=on`, `kernel-irqchip=split` sous KVM, virtio avec
`iommu_platform=on` : wiki QEMU « Features/VT-d », relu), donc c'est
**prouvable sous QEMU**, sans matériel réel. Insérer un jalon **2.5 IOMMU**
après la relance (2.4) et avant `virtio-gpu` ([plan](../plans/etape-2/jalon-2.5-iommu.md)),
domaines identité par fonction (aucune ABI vue des pilotes ne change),
remappage avec vérification du demandeur, format de compatibilité bloqué.
Corriger E2 §2 (non-objectif retiré, renvoi « 9.6 » supprimé), §15.1
(phrase ci-dessus), CE 4.6. Coût : un jalon (≈ 700 lignes de noyau), les
versions des étapes 3 à 7 décalées d'un cran (amendement mécanique : README
§2.1, CE §5, étape 3 §18). **Si refusé** : écrire dans CE 6.3 et E2 §15.1
que la lacune reste ouverte jusqu'au matériel réel, et retirer « étape 2 »
des phrases citées — une promesse non tenue est pire qu'une limite
affichée.

### Q2 — Un fil par file contre des notifications liées à l'`Endpoint` (correction, performance)

- E2 §8.3 : « Interruption : le pilote attend son `Endpoint`, auquel ses
  `Notification` d'interruption sont liées ».
- E2 §6.5, `virtio-blk` : « un fil par file virtio … son vecteur MSI-X
  dirigé vers le processeur du fil ».
- Plan 1.6 : une `Endpoint` a au plus une notification liée ; plusieurs
  receveurs sont servis dans l'ordre d'arrivée (N19). README §7 : N14
  `process_set_cpus` est **par processus** ; `ThreadSpec` n'a pas de
  champ de cœur.

Avec `n` fils sur un `Endpoint`, l'interruption de la file 2 réveille
**le premier fil en attente**, pas le propriétaire de la file 2 ; et
aucun fil ne peut être épinglé au cœur de son vecteur.

**Recommandation** : notifications **non liées**, une par fil de file,
attendues par `wait` pendant la requête (attente vers le bas, une
requête en vol par fil — déjà le modèle d'E2 §9.2) ; vecteur de
configuration sur un fil de contrôle dédié ; E2 §8.3 réservé aux
pilotes à un fil (`virtio-input`). Ajouter au jalon **1.8** un masque de
cœurs par fil (`ThreadSpec` version 2, écart E2) ; à défaut, fils non
épinglés et coût de l'IPI mesuré. Pour `virtio-gpu`, donner au fil du
curseur son propre `Endpoint` (sinon il reçoit des `present`) — plan 2.6.

### Q3 — Une projection survit à la session et à la relance (sécurité)

- E2 §6.3 : « Il remet à zéro la part DMA (les données d'un client ne
  survivent pas d'un processus à l'autre). »
- E2 §7.5 : « Un serveur qui projette la mémoire d'un client s'appuie sur
  l'ajout N9 (une projection garde ses pages vivantes même si le créateur
  détruit l'objet) » ; N9 : « Révoquer une projection = tuer le processus
  qui la détient. »
- E2 §6.3 : « la dernière session ouverte gagne : ouvrir une session
  invalide la précédente ».

Le client d'une session perdue (relance, ou session volée) **garde sa
projection** de la fenêtre, dérivée de la part DMA. Le nouveau pilote
réutilise la même part : si une fenêtre retombe sur des pages qui
servent désormais aux anneaux, aux en-têtes ou à un autre client,
l'ancien client lit des données d'autrui ou **écrit dans ce que le
périphérique exécute** (compromission du système par un client).

**Recommandation** : à l'étape 2, sans ajout au noyau — (a) **partition
fixe** de chaque part DMA dans la crate du protocole : zone privée
(anneaux, en-têtes, états, jamais partagée) et zone des fenêtres (2.3,
2.6) ; (b) une fenêtre d'un pilote donné est **toujours la même plage** ;
(c) `xtask` **refuse deux clients d'une classe à pilote unique** (2.4).
Alors une projection périmée ne voit que la zone des fenêtres, et
seulement celle de son propre client. À l'étape 3 (plusieurs sessions de
`blocksvc`), ajouter `memory_revoke` (écart E3). Corriger E2 §6.3 (« ne
survivent pas » n'est vrai qu'avec ces règles) et §14 (ligne « la
dernière session gagne » : ajouter la règle de construction).

### Q4 — Droits de la part DMA : impossible de donner une fenêtre (correction)

- E2 §3.3 : « sa part de l'arène DMA (`READ`, `WRITE`, `MAP`, `DMA`) » ;
  §6.2 point 3 : « (`READ`, `WRITE`, `MAP`, `DMA`, sans `MANAGE`) ».
- E2 §7.5 : « c'est le pilote qui alloue la fenêtre dans sa part et la
  partage **sans** le droit `DMA` ».
- Référence du manuel : dériver une `Memory` exige `DUPLICATE` ; la
  passer dans un message exige `TRANSFER` ; une dérivée ne reçoit que des
  droits de la source.

**Recommandation** : la part reçoit `READ | WRITE | MAP | DMA |
DUPLICATE | TRANSFER` (toujours sans `MANAGE`) ; une fenêtre est dérivée
avec `READ | WRITE | MAP | TRANSFER` (sans `DMA` ni `DUPLICATE`) ;
`TRANSFER` ne sert qu'au passage pilote → client : le pilote l'envoie
avec le masque de case du message (plan 1.6) qui le retire, de sorte que
le client reçoit `READ | WRITE | MAP` seulement et ne peut ni redécouper
ni retransmettre la fenêtre. Corriger E2 §3.3 et §6.2.

### Q5 — `rt` et `silex-spawn` arrivent à l'étape 3, l'étape 2 en a besoin (cohérence du plan)

**Décidé le 2026-12-11 : `silex-spawn` existe dès le jalon 2.3** (la
recommandation) ; 3.1 le complète. Étape 3 §19 amendée.

- E2 §6.5 : « Fils, réserve et primitives : `rt` (étape 3, 4.6) » ; §7.5
  : « seul l'accès atomique à la mémoire projetée est `unsafe`, dans
  `rt` » ; §6.2 point 6 : « `silex-spawn`, étape 3 section 5 ; à l'étape
  2, la même crate ».
- Étape 3 §18 : jalon 3.1 « `rt` complet, `silex-syscall`, `silex-spawn` ».

**Recommandation** : un **`rt` minimal** au jalon 2.3 (fils avec pile
gardée et tampon de messages, `Mutex`/`RwLock` sur N18, `mmio`, `window`),
**`silex-spawn` extrait du lanceur d'`init`** au même jalon (plan 1.7 :
« écrit pour être extrait tel quel ») ; le jalon 3.1 complète sans casser
(réserve de fils, `silex-syscall`, bloc de démarrage). Amender étape 3
§18 (3.1 : « complète » au lieu de « crée »).

### Q6 — Remise à zéro par `devmgr` : savoir propre à virtio (légèreté, qualité)

- E2 §6.3 point 1 : « `devmgr` coupe le bus-mastering … et remet le
  périphérique virtio à zéro (écriture de 0 dans `device_status`) ».

`devmgr` doit alors comprendre virtio (et demain NVMe, xHCI…).
**Recommandation** : bus-mastering coupé, puis la remise à zéro de la
classe **si une crate de classe la fournit** (virtio : `device_status` =
0, une fonction de `silex-virtio`, synchrone sous QEMU), sinon ou en cas
d'échec **FLR** générique quand la capacité PCIe l'annonce (QEMU
l'installe sur `virtio-pci` : `pcie_cap_flr_init`, relu) ; ni l'une ni
l'autre → fonction `Failed`, jamais relancée. **Conflit nommé** : FLR
impose une attente (100 ms dans la spécification PCIe, à vérifier) qui
ferait manquer la cible de relance < 100 ms (E2 §16) ; d'où cet ordre.
Les classes futures (NVMe, xHCI) sans remise à zéro rapide passent par
FLR et paient l'attente. Plan 2.4.

### Q7 — Mort spontanée de `devmgr` (sécurité)

- E2 §12 : « s'il meurt, `init` tue ses pilotes (il a créé `devmgr` avec
  ses quotas, les pilotes en sont des sous-quotas — ajout N8, `process_kill`
  des descendants : voir le risque R4) ».

`init` ne tue rien quand `devmgr` meurt d'une faute : il constate la fin.
N8 et la référence ne parlent que de `process_kill`. **Recommandation** :
toute fin de processus tue ses descendants (vérifier 1.5, écart E8) ; et
`devmgr`, à son démarrage, arrête toute fonction maître du bus avant de
lancer quoi que ce soit (plan 2.4). Corriger E2 §12.

### Q8 — Premier scanout : au démarrage du pilote ou au premier `acquire` ? (beauté, mesure)

- E2 §10.7 : « Le pilote `virtio-gpu`, à son `acquire`, remplit le
  tampon de la même couleur avant de le poser en scanout. »
- E2 §16 : « Premier scanout du pilote `virtio-gpu` depuis l'entrée du
  noyau < 200 ms ».

La mesure dépend alors du moment où un client appelle `acquire`.
**Recommandation** : scanout au premier `acquire` (aucun pixel ne change
avant : le GOP d'`init` montre déjà le fond), mesure faite avec le client
de test lancé au plus tôt ; écrire dans E2 §16 « depuis l'entrée du noyau,
client lancé au démarrage ».

### Q9 — `flush` sans `VIRTIO_BLK_F_FLUSH` (stabilité, intégrité)

- E2 §9.1 : « Sans `VIRTIO_BLK_F_FLUSH`, le pilote annonce `flush:
  unsupported` et traite `flush` comme un succès immédiat, en supposant
  un périphérique à écriture immédiate (sémantique exacte à vérifier). »
- Spécification virtio 1.2, 5.2.6 (relue) : « If VIRTIO_BLK_F_FLUSH was
  not offered by the device, the device MAY also commit writes to
  persistent device backend storage before reporting their completion.
  Unlike case 1, however, this is not an absolute requirement of the
  specification. »

**Recommandation** : `flush` répond **`NotDurable`** et `open`/`info`
annoncent `durable_flush: false` ; `blocksvc` (étape 3) le dit à
l'utilisateur au montage. Un succès menteur casse « sans perte de données
engagées ». `xtask` offre toujours `FLUSH`, donc rien ne change sous QEMU.

### Q10 — Le GOP de `virtio-vga` est le BAR 0 du pilote `virtio-gpu` (sécurité, moindre privilège)

- E2 §3.3 : un pilote reçoit « `Memory` de chacun de ses BAR mémoire ».
- E2 §10.1 : `virtio-vga` expose « un tampon linéaire que le pilote vidéo
  d'OVMF sait présenter comme GOP ». Source relue : `virtio-vga` met la
  mémoire VGA en BAR 0, la mémoire virtio en BAR 2, MSI-X en BAR 4
  (`hw/display/virtio-vga.c`) ; `QemuVideoDxe` reconnaît `1af4:1050`.

Le tampon GOP qu'`init` tient (capacité 4) **est** le BAR 0 de la
fonction que pilote `virtio-gpu` : appliquer §3.3 à la lettre donne au
pilote une seconde poignée sur l'écran d'`init`.

**Recommandation** : un pilote ne reçoit que les **pages des structures
annoncées** par ses capacités (virtio : commune, périphérique,
notification), jamais un BAR entier, jamais la table MSI-X (plan 2.3).
Corriger E2 §3.3 (« les pages utiles de ses BAR ») ; R1 est levé par la
source ci-dessus, reste à l'essayer (plan 2.2, premier jour).

### Q11 — Numérotation des versions avec un jalon de plus (outillage)

**Décidé le 2026-12-11**, avec Q1 : étape 2 = 0.9.0 – 0.15.0 ; CE §5
amendée. **Dépassé le même jour** : la version de Silex est découplée des
jalons (décision du contrôleur) ; ces numéros ne sont plus que des
repères (CE §5, table de correspondance).

- E2 §18 : « le jalon 2.N donne la version 0.(8+N).0 » ; CE §5 : étape 2
  « 0.9.0 – 0.14.0 », étape 3 « 0.15.0 – 0.21.0 ».

**Recommandation** (si Q1 est accepté) : étape 2 = 0.9.0 – 0.15.0, étapes
suivantes décalées d'une mineure ; une ligne à changer dans README §2.1,
CE §5 et chaque étape (formule « 0.(k+N) »).

### Q12 — `present` : 16 rectangles ne tiennent pas en 256 octets (correction)

- E2 §10.3 : « `present` | session, jusqu'à 16 rectangles » ; §7.2 :
  « corps dans le tampon court (256 octets au plus) ».

8 (session) + 1 (nombre) + 16 × 16 (`u32` × 4) = 265 octets.
**Recommandation** : coordonnées en `u16` (137 octets) ; écrans ≤ 65 535
pixels de côté. Plan 2.6.

### Q13 — Le manifeste des pilotes ne borne pas les fils (correction)

- E2 §6.5 : « `n = min(files offertes par le périphérique, fils permis par
  le quota du pilote)` » ; §6.1 : le manifeste n'a qu'un `quota` de pages.

**Recommandation** : champ `threads` dans `drivers.manifest` (`xtask`
refuse `threads < 2` pour un pilote multi-file, `vectors < threads`).
Plan 2.3.

### Q14 — Genres de capacités manquants dans le manifeste d'`init` (outillage)

- Plan 1.7 : genres `acpi`, `device-root`, `dma`, `irq-root`,
  `framebuffer` ; « L'étape 3 ajoute … `registry:…` ».
- E2 §6.2 : `devmgr` charge les pilotes « depuis l'image de démarrage » ;
  §6.4 : « `init` fabrique pour chaque client … une poignée `SEND`
  étiquetée par un masque de classes ».

**Recommandation** : genres `boot-image` (2.1) et `registry:<classes>`
(2.3) avancés à l'étape 2 (écart E6) ; code de sortie 3 « définitif »
pour `pci: no MCFG` (écart E7).

### Q15 — `silex-ring` au jalon 2.3 sans consommateur (légèreté)

- E2 §18, jalon 2.3 : « `silex-virtio`, `silex-ring`, `lib/ipc` … ».

Son premier usage est `virtio-input` (2.6 d'E2). **Recommandation** :
le livrer avec son premier client (2.7 ici) — YAGNI, aucun effet sur le
format.

### Q16 — `overflow` écrit par deux processus (correction)

- E2 §11.2 : « un drapeau `overflow` est levé dans l'en-tête ; le client
  relâche alors … ».

Si le client efface le drapeau en écrivant le même mot que le pilote
lève, une levée peut être perdue. **Recommandation** : le pilote seul
écrit le mot ; le client demande l'effacement par la méthode
`clear_overflow`. Plan 2.7.

### Q17 — `call` sans échéance et pilote bloqué (stabilité)

- Plan 1.6 : « `call` n'a pas d'échéance … le serveur répond toujours, ou
  meurt → `PeerClosed` ».

Un pilote vivant mais bloqué bloque son client indéfiniment.
**Recommandation** : chaque pilote borne ses attentes vers le bas (5 s,
puis sortie en échec, plan 2.3) ; `devmgr` tue un pilote sans `ready` à
2 s ; budget de processeur pour un pilote qui boucle. Pas d'échéance sur
`call` (pas d'ajout au noyau).

### Q18 — Mentions de `loom` (qualité du texte)

- E2 §6.5 : « `loom` sur la publication d'instantané », « `loom` sur
  `silex-ring` ».

README §5 dit déjà de les lire « `basalte-interleave` ». **Recommandation** :
remplacer dans E2 au premier amendement (2.3), pour qu'un lecteur ne
cherche pas une dépendance interdite.

### Q19 — Pilotes du matériel réel : aucune étape (périmètre)

- E2 §2 : non-objectifs « Pilote AHCI », « IOMMU » ; aucune étape (2 à 7)
  ne prévoit NVMe, AHCI, xHCI/USB HID, horloge temps réel (N5 la
  remplace par `GetTime` d'UEFI).

Ce n'est pas une incohérence (le projet vise QEMU jusqu'à l'étape 7),
mais le modèle de pilote doit déjà le permettre : MSI-X généraliste,
FLR générique (Q6), IOMMU (Q1), arène extensible (écart E10).
**Recommandation** : aucune action à l'étape 2 au-delà de Q1 et Q8 ;
noter dans CE §5 qu'une étape « matériel réel » (NVMe, xHCI, AMD-Vi, RTC)
suivra l'étape 7.
