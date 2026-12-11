# A — Où placer les pilotes ? Dossier de décision

> **Statut : décidé** — le propriétaire a tranché le 2026-12-11, après
> examen de ce dossier, mot pour mot : **« ok pilotes hors du noyau »**. Le
> principe P1 de la [conception d'ensemble](2026-12-07-silex-os-design.md)
> vaut donc pour **tous** les pilotes ; ce dossier reste la justification,
> avec ses chiffres et sa réserve (le coût d'une interruption est
> **estimé**, non mesuré). Les seuils K-A1 à K-A6 (§4.1) sont inscrits comme
> critères de mesure dans les jalons de l'étape 2 qui les concernent ;
> décision du contrôleur, le même jour : les **anneaux partagés et les
> lots** sont exigés **dès la conception** des pilotes de stockage et de
> réseau, au lieu d'attendre l'échec de K-A1 (§4.2 amendé). Écrit le
> 2026-12-11, versé dans le dépôt Silex le même jour.
>
> Demande d'origine : « Peut être que la couche driver
> ne doit pas être dans l'userspace. » Ce dossier ne plaide pas : il chiffre
> les deux côtés pour que le propriétaire tranche. Les chiffres de Basalte sont
> **mesurés** (KVM, Intel Core Ultra 9 285H, profil « performance », Basalte
> 0.5.23 à 0.5.25) ; tout chiffre sans source est marqué **non sourcé** ou
> **estimé**.
>
> Abréviations : « CE » = [conception d'ensemble](2026-12-07-silex-os-design.md) ; « É2, É3, É6, É7 » = documents d'étape de ce dossier ; « 00 » à « 04 » = [synthèse du matin](exigences-2026-12-11.md), [comptes et connexion](comptes-et-connexion.md), [tout en espace utilisateur](tout-en-espace-utilisateur.md), [Galet sur Jaspe](galet-sur-jaspe.md), [effets visuels](effets-visuels.md) ; « A », « B », « C » = [placement des pilotes](placement-des-pilotes.md), [coffre de mots de passe](coffre-de-mots-de-passe.md), [Géode : mise à jour et magasin](geode-mise-a-jour-et-magasin.md), réunis par la [synthèse de l'après-midi](exigences-2026-12-11b.md) ; « GÉ » = conception de Géode (dépôt Géode, `docs/design/conception.md`).

## 0. Ce qui est en jeu, en une phrase

La règle posée ce matin (« tout ce qui n'est pas dans Basalte est exécuté et
sandboxé en userspace ») et la demande A se contredisent pour les pilotes :
il faut choisir l'une ou amender l'autre. Le coût d'un pilote dehors est
**réel pour les petites E/S aléatoires et le réseau sans lots**, **négligeable**
pour le clavier, la souris, l'écran et le son, et **largement réductible** par
des techniques connues. Le coût d'un pilote dedans est **la sécurité de tout le
système**, et il est **difficile à défaire** plus tard.

---

## 1. Ce que coûte un pilote en espace utilisateur sur Basalte

### 1.1 Les briques mesurées

| Brique | Coût mesuré | Source |
|---|---|---|
| Appel système nul | ≈ 90 ns | Basalte CHANGELOG (KVM, `kpti off`) |
| Changement de fil / de processus | ≈ 350 ns / ≈ 600 ns | idem |
| Aller-retour de message `call` → `reply_receive` (même cœur, deux processus) | **1 392 ns** (« performance ») ; ≈ 2,5 µs en « power-saver » | 0.5.23 |
| … en mode isolé (KPTI) | **1 834 ns** | 0.5.23 |
| Décomposition d'un aller-retour | travail du noyau ≈ 463 ns, **IBPB ≈ 301 ns**, `CR3` ≈ 152, état étendu ≈ 145, MSR ≈ 108, PCID ≈ 47, RSB ≈ 34 | 0.5.23 |
| Même aller-retour sans IBPB | ≈ 1 090 ns | 0.5.23 (IBPB gardé par décision) |
| Interruption → pilote réveillé | **non mesuré** ; estimé 0,8 à 1 µs (entrée, marque, livraison, changement de processus, `interrupt_ack` 90 ns) | estimé ; seL4 : 1 698 cycles ≈ 0,5 µs à 3,4 GHz [S1] |

Dans la suite : **aller-retour (AR) ≈ 1,5 µs** (1,8 µs avec KPTI), **réveil
par interruption (IRQ) ≈ 1 µs** (estimé).

### 1.2 Disque (virtio-blk aujourd'hui, NVMe demain)

Chemin d'une lecture de 4 Kio à l'étape 3 (É3 §7 : pilotes < `blocksvc` <
`fs` < applications) :

```
app ──AR──▶ fs ──AR──▶ blocksvc ──AR──▶ virtio-blk ──MMIO──▶ périphérique
                                              ◀──IRQ (réveil)──┘
```

| Poste | Messages | Changements de processus | Interruptions | Coût logiciel |
|---|---|---|---|---|
| app → fs → blocksvc → pilote, et retour | 3 AR | 6 | — | 3 × 1,5 = 4,5 µs (KPTI 5,4) |
| fin de l'E/S | — | 2 (le fil du pilote dort puis se réveille) | 1 | ≈ 1 µs (estimé) |
| **Total, une requête synchrone (QD1)** | 3 AR | 8 | 1 | **≈ 5,5 µs** (≈ 6,5 avec KPTI) |
| Même requête, pilote et pile dans un noyau monolithique | 1 appel système | 0 à 2 | 1 | ≈ 0,5 à 1 µs (**estimé**, non sourcé) |

**Écart : ≈ 5 µs par E/S synchrone.** Ce que cela représente :

| Périphérique (latence de lecture 4 Kio, **non sourcé**, ordres de grandeur) | Part de l'écart |
|---|---|
| NVMe TLC grand public, ≈ 60 à 100 µs | 5 à 8 % |
| NVMe à très faible latence (SLC, 3D XPoint), ≈ 10 µs | ≈ 35 % |
| virtio-blk sous QEMU, données dans le cache de l'hôte, ≈ 10 à 30 µs (non mesuré) | 15 à 35 % |

**Débit plafond dû aux traversées** (temps processeur, pas latence) :

| Mode | Coût de traversée par E/S | E/S par seconde par cœur consacré aux traversées | 1 M d'E/S/s (NVMe haut de gamme, non sourcé) coûte |
|---|---|---|---|
| Actuel (É2 9.2) : un appel synchrone par requête, ≤ 8 segments | ≈ 5,5 µs | ≈ 180 000 | **≈ 5,5 cœurs** |
| Anneaux de soumission/complétion partagés, une notification par lot de 32 | ≈ 5,5 / 32 ≈ 0,17 µs | ≈ 5,8 M | ≈ 0,17 cœur |
| Interrogation active (le fil du pilote scrute l'anneau, à la SPDK) | ≈ 0 (pas d'IRQ, pas de changement) | borné par le périphérique | **un cœur occupé en permanence** |

**Gros transferts** : la cible d'É2 (> 200 Mo/s en segments de 128 Kio) demande
1 600 appels par seconde, soit ≈ 9 ms de traversées par seconde : **< 1 % d'un
cœur**. Le séquentiel n'est pas le problème ; **le petit aléatoire l'est**.

**Ce qui compte autant que les traversées** (et que le placement ne change pas) :
- le **chiffrement par utilisateur** (01 §7, XChaCha20-Poly1305 par bloc de
  4 Kio dans `fs`) : à 1,5 à 3 Go/s par cœur (non sourcé), 1,4 à 2,7 µs par
  bloc — **du même ordre que les traversées**, et identique pilote dedans ou
  dehors ;
- les **copies** entre fenêtres (4 Kio ≈ 0,1 à 0,2 µs par copie, non sourcé) :
  évitées si les fenêtres sont partagées de bout en bout.

### 1.3 Réseau (étape 7 : `virtio-net` < `netsvc` < applications)

| Cas | Paquets/s | Budget par paquet |
|---|---|---|
| 1 GbE, trames de 1 500 o | 1e9 / (1 538 × 8) ≈ **81 000** | 12 µs |
| 10 GbE, trames de 1 500 o | ≈ **813 000** | 1,2 µs |
| 10 GbE, trames de 64 o | 1e10 / (84 × 8) ≈ **14,9 M** | **67 ns** (< un appel système) |

Par paquet, sans lot : deux traversées (app ↔ `netsvc` ↔ pilote, par
notifications et anneaux d'après la règle d'É2 7.4) ≈ 3 à 4 µs → **250 000 à
330 000 paquets/s par cœur**. 1 GbE à pleine charge coûterait alors 0,25 à
0,33 cœur ; avec des lots de 32 (une notification par lot, à la manière de NAPI),
< 0,02 cœur. 10 GbE en petites trames est hors de portée de **tout** système
sans lots ni interrogation, noyau compris — c'est la raison d'être de DPDK, qui
sort le pilote **du** noyau pour aller plus vite. Pour un poste de travail, la
cible réaliste est 1 GbE, voire 10 GbE en grandes trames : atteignable **avec
lots**.

### 1.4 Clavier, souris

≤ 1 000 événements/s (souris à 1 kHz ; 8 kHz pour certaines souris de jeu, non
sourcé). Par événement : IRQ → pilote (≈ 1 µs) + notification au compositeur
(≈ 0,7) + notification au client (≈ 0,7) ≈ 2,5 µs. **0,25 % d'un cœur à
1 kHz, 2 % à 8 kHz** ; latence ajoutée 2,5 µs face à une image de 16,7 ms
(0,015 %). La cible d'É2 (< 50 µs) laisse vingt fois de marge. **Aucun
argument de performance pour le noyau.**

### 1.5 Affichage

Tampon d'image partagé (É2 10.4, É6) : l'application dessine dans sa `Memory`,
le compositeur compose dans la ressource d'écran du pilote ; **aucune traversée
par pixel**. Par image : `transfer_to_host_2d` + `resource_flush` ≈ 2 AR + 1 IRQ
≈ 4 µs → 0,24 ms/s à 60 Hz, 0,6 ms/s à 144 Hz (**< 0,1 % d'un cœur**). Le coût
réel (copier 4 Mo pour 1 280 × 800 × 4) est de la bande passante mémoire,
identique dans le noyau. Sur une vraie carte graphique, Linux lui-même met
l'essentiel du pilote en espace utilisateur (Mesa : compilation des nuanceurs,
tampons de commandes) et ne garde au noyau que la mémoire et l'ordonnancement
(non sourcé ici, notoire).

### 1.6 Son

48 kHz, période de 5 ms → 200 réveils/s ; 1 ms (usage professionnel) → 1 000.
Par période : IRQ + deux notifications ≈ 3 à 4 µs → **≤ 0,4 % d'un cœur**. Le
risque n'est pas le coût mais la **gigue d'ordonnancement** : il se traite par
les bandes de priorité et budgets (N13), pas par le placement.

### 1.7 Comparaison publiée

| Système | Pilotes | Chiffre | Source |
|---|---|---|---|
| seL4 (x86_64 Skylake 3,4 GHz, sans parade Meltdown) | espace utilisateur | appel 741 + réponse 598 cycles ≈ **0,39 µs l'AR** ; IRQ vers un gestionnaire utilisateur 1 698 cycles ≈ 0,5 µs | [S1] |
| Basalte | espace utilisateur | **1,39 µs** l'AR (IBPB compris), 1,09 sans IBPB | mesuré |
| seL4, cadre de pilotes sDDF | espace utilisateur | « accéder aux périphériques de façon sûre et à faible surcoût » (chiffres non relevés ici) | [S2] |
| Fuchsia (DFv2) | processus « hôtes de pilotes » ; **plusieurs pilotes peuvent partager un hôte** (même espace d'adressage) pour éviter les traversées | — | [S3] |
| Redox | démons en espace utilisateur | — | [S4] |
| MINIX 3 | chaque pilote est un processus non privilégié, relancé s'il meurt | surcoût « 5 à 10 % » souvent cité, **non vérifié ici** | [S5], [S6] |
| QNX | pilotes = processus « gestionnaires de ressources » | non sourcé ici | — |
| Linux, SPDK | NVMe **en espace utilisateur**, interrogation au lieu d'interruptions, sans verrou, sans appel système, sans copie — **plus rapide que le pilote du noyau** | [S7] |
| Linux, io_uring | deux anneaux partagés (soumission, complétion) pour amortir les appels système | [S8] |
| Google Snap | réseau de l'hôte en espace utilisateur, en production depuis plus de trois ans | [S9] |

Lecture honnête : **Basalte est ≈ 3,5 fois plus lent que seL4 par AR**
(travail du noyau 463 ns contre ≈ 390 ns pour **tout** l'AR de seL4, plus
l'IBPB que seL4 ne compte pas dans ce banc). Il y a de la marge **dans le noyau**
avant d'en chercher dans le placement des pilotes.

---

## 2. Ce que coûte un pilote dans le noyau

### 2.1 Les pilotes sont la première source de pannes et de failles

| Étude | Constat | Source |
|---|---|---|
| Nooks (Windows XP) | les pilotes causent **85 %** des pannes récemment signalées | [S10] |
| Chou et al. (Linux, OpenBSD) | taux d'erreurs des pilotes **3 à 7 fois** celui du reste du noyau | [S11] |
| Palix et al. (Linux 2.6) | les pilotes restent la plus grosse part du code et des fautes, mais **leur taux par ligne est passé sous celui d'`arch` et de `fs`** | [S12] — nuance à garder |
| Android (2017) | **85 %** des failles de sécurité du noyau étaient dans les pilotes des fabricants | [S13] |
| MINIX 3 | « la plupart des pannes de système viennent des pilotes » ; pilotes en espace utilisateur relancés sans redémarrer | [S5], [S6] |

### 2.2 Rayon d'une compromission

| Pilote compromis | Dans le noyau | Dehors, avec IOMMU (jalon 2.5) |
|---|---|---|
| `virtio-blk` / NVMe | toute la mémoire : clés de domaine d'Ardoise, `UMK` d'`accountd`, coffre (B), toutes les sessions | sa part DMA ; il voit des blocs **chiffrés et authentifiés** (01 §7) ; mentir = refus |
| `virtio-net` | tout, **à distance** (c'est le pilote qui lit le réseau hostile) | voir et forger des trames |
| `virtio-input` | tout | lire ou inventer des frappes (grave, mais borné) |
| `virtio-gpu` | tout | afficher un faux écran (défense : SAS, 01 §8) |

### 2.3 Base de confiance, DMA, relance, promesses

- **Base de confiance** : chaque pilote dedans y ajoute son code et, surtout,
  son **analyse d'entrées hostiles** (anneaux rendus par le périphérique,
  configuration). É2 vise 800 à 1 500 lignes par pilote ; un NVMe, un USB xHCI,
  un Wi-Fi réels en font des dizaines de milliers (non sourcé).
- **DMA** : dedans ou dehors, il **faut** l'IOMMU contre un périphérique
  malveillant (Thunderbolt…). Mais dedans, un pilote compromis programme
  l'IOMMU lui-même, ou n'en a pas besoin.
- **Relance** : dehors, `devmgr` relance en < 100 ms (É2 §16, jalon 2.4) ;
  dedans, une panique de pilote est une panique du noyau (Nooks et RedLeaf
  montrent qu'on peut faire mieux, au prix d'un mécanisme de reprise [S10],
  [S14]).
- **Promesses de Silex** : les autorisations par application (`permd`) et le
  confinement reposent sur un noyau qui ne fait que l'isolation. Un pilote
  réseau dans le noyau ferait de **chaque paquet reçu** une menace sur le coffre
  de mots de passe (B), les comptes et les clés d'Ardoise. La règle de ce matin
  et la liste fermée K1 à K13 (02 §4) tomberaient.

---

## 3. Les options

| | 1. Tout dehors + chemins rapides | 2. Hybride, liste fermée | 3. Dedans, isolés par langage/matériel | 4. Tout dedans |
|---|---|---|---|---|
| **Sécurité** | la meilleure : rayon = le pilote ; IOMMU ; relance | celle de 1 pour tout ce qui est hors liste | **moyenne** : voir 3.3 | la pire : rayon = tout |
| **Performance** | petit aléatoire et réseau : bonnes **avec** anneaux et lots ; le reste : sans différence visible | pour le stockage : gagne un AR + l'IRQ (≈ 2,5 µs) sur 5,5, **pas** les sauts `app → fs → blocksvc` | proche d'un monolithique (Asterinas : « au niveau de Linux » [S15]) | monolithique |
| **Complexité** | anneaux (`silex-ring` existe déjà), lots, interrogation optionnelle | deux modèles de pilote à maintenir | très élevée : chargeur vérifié, reprise, second mécanisme d'isolation | API interne du noyau à figer |
| **Travail** | faible, incrémental (versions mineures de protocole) | moyen | **des mois** (refonte de Basalte) | moyen, puis dette perpétuelle |
| **Réversible ?** | oui : on peut toujours rapprocher plus tard | partiellement | non | **non** : un pilote noyau s'attache à des API internes |

### 3.1 Option 1 — dehors, avec chemins rapides (conception actuelle, complétée)

Chemins rapides, par ordre de rendement (chacun mesuré avant et après, un à la
fois, comme le jalon 1.6) :

1. **Anneaux de soumission et de complétion** en mémoire partagée entre
   `blocksvc` et le pilote (puis `fs` ↔ `blocksvc`), une notification **par lot**
   et seulement quand l'anneau était vide (même principe que io_uring [S8] et
   que l'indice d'événement de virtio, non sourcé ici). É2 9.2 l'avait prévu :
   « un anneau de soumission resterait un changement de mineure ».
2. **Interruptions regroupées** : coalescence du périphérique (NVMe la propose,
   non sourcé ici) ; une IRQ récolte toute la file (déjà le cas, É2 8.3).
3. **Affinité** : le vecteur MSI-X de chaque file vers le cœur de son fil (déjà
   dans É2 6.5) — pas d'IPI.
4. **Fenêtres partagées de bout en bout** : zéro copie de `fs` au pilote.
5. **Interrogation adaptative** : après une complétion, le fil scrute l'anneau
   quelques µs avant de dormir ; interrogation pleine (à la SPDK [S7]) réservée à
   une machine qui la demande (un cœur consacré).
6. **Colocation** (modèle Fuchsia [S3]) : `blocksvc` dans le même processus que
   le pilote de disque — un AR de moins. Coût : un pilote compromis tient aussi
   la table de partitions. **En dernier recours**, sur mesure.
7. **Le noyau lui-même** : ramener l'AR vers 1 µs sans retirer de protection
   (seL4 montre que c'est possible pour le travail du noyau).

Écartés : retirer IBPB entre pilotes et services (décision de Basalte 0.5.23 :
la sécurité passe d'abord).

### 3.2 Option 2 — hybride, liste fermée

Ce qui est **déjà** dans Basalte : minuterie (K7), APIC et IOAPIC (K5), IOMMU
(K6), série de débogage (K13). Candidats examinés :

| Candidat | Verdict | Raison |
|---|---|---|
| écran de panique (GOP) | **oui, possible** | lecture seule d'un tampon déjà projeté, aucune entrée hostile ; utile au diagnostic |
| `virtio-blk` / NVMe | non | gagne ≈ 2,5 µs sur 5,5 ; met l'analyse des anneaux du périphérique en anneau 0 |
| `virtio-net` | **jamais** | entrée hostile à distance |
| `virtio-input`, `virtio-gpu`, son | non | aucun gain mesurable (§1.4 à 1.6) |
| TPM | non | rare, lent par nature |

L'option 2, faite honnêtement, **est** la conception actuelle plus un écran de
panique.

### 3.3 Option 3 — dedans, isolés par le langage ou le matériel

État de l'art : RedLeaf (domaines isolés par la sûreté de Rust, pilotes ixgbe
10 Gb/s et NVMe, reprise transparente [S14]), Theseus [S16], Asterinas
« framekernel » (tout en Rust sûr sur un socle OSTD, performance au niveau de
Linux, base de confiance mémoire ≈ 14 % du code [S15]) ; matériel : clés de
protection (MPK en anneau 3, ERIM [S17] ; PKS en anneau 0 [S18]), commutation
d'EPT (LVD [S19]).

Ce qui coince pour Silex :
- **« Rust sans `unsafe`, vérifié au chargement »** ne se vérifie pas sur un
  binaire : il faut compiler soi-même ou croire une attestation de construction.
  Le **compilateur entre dans la base de confiance du noyau** (Pyrite, G.8).
- **Trous de cohérence de Rust** : `cve-rs` corrompt la mémoire en Rust 100 %
  sûr [S20]. Pour un pilote hostile (pas seulement bogué), le langage n'est pas
  une frontière.
- **Spectre** : même espace d'adressage, pas d'IBPB ni de `CR3` entre domaines ;
  les canaux spéculatifs « sont au fondement de l'optimisation » [S21].
- **PKS/MPK** : LVD le dit, ni MPK ni EPT n'isolent le **code privilégié
  d'anneau 0** (instructions privilégiées) [S19] ; un code d'anneau 0 peut
  réécrire le registre de clés. Utile contre les bogues, pas contre un attaquant.
- **DMA** : inchangé, l'IOMMU reste nécessaire.
- **Travail** : un second mécanisme d'isolation dans Basalte, un chargeur
  vérifié, une reprise après panique. C'est un autre noyau.

### 3.4 Option 4 — tout dans le noyau

Le modèle de Linux. Il contredit la règle de ce matin, la liste fermée, le
modèle de menace de l'étape 3 et les promesses du coffre (B). Gain : ≈ 5 µs par
petite E/S synchrone. **Non recommandé.**

---

## 4. Recommandation

Selon l'ordre **sécurité > performance > légèreté > qualité > stabilité >
beauté** : **option 1**, en assumant le coût et en le mesurant. La sécurité
tranche (rayon, relance, base de confiance) ; la performance n'est en jeu que
pour le petit aléatoire et le réseau, où des techniques **éprouvées en espace
utilisateur** (SPDK, io_uring, Snap) la rendent ; et le choix reste réversible
dans le sens « rapprocher », pas dans l'autre.

### 4.1 Critères mesurables qui feraient changer d'avis

Base de comparaison **interne**, sans image Linux dans la CI : chaque pilote de
stockage a un mode de test « seul » (boucle de requêtes dans le pilote, sans
message) ; l'écart client − pilote seul est le coût des traversées.

| # | Jalon | Mesure (KVM, machine de développement, profil consigné) | Seuil | Si le seuil n'est pas tenu |
|---|---|---|---|---|
| K-A1 | 2.3 | lecture 4 Kio QD1, client de test → pilote | surcoût des traversées ≤ 10 µs **et** ≤ 25 % du total | ouvrir l'anneau de soumission (chemin rapide 1) au jalon 2.4 |
| K-A2 | 2.3 (`blk-parallel`) | séquentiel 128 Kio | ≥ 90 % du débit du pilote seul, et > 200 Mo/s (É2) | profiler ; aucune décision de placement |
| K-A3 | 3.x (avec `fs`) | aléatoire 4 Kio QD32 de bout en bout, chiffrement **coupé** | ≥ 70 % des E/S/s du pilote seul ; ≤ 3 µs de processeur par E/S | chemins rapides 1 à 5 ; puis colocation (6) ; **seulement ensuite** rouvrir la question pour le stockage seul |
| K-A4 | 2.7 | entrée → notification du client, p99 | < 50 µs (É2) | ordonnancement (N13), pas placement |
| K-A5 | 7.2 | TCP sur `virtio-net`, trames de 1 500 o | ≥ 1 Gb/s et ≤ 1 cœur ; facultatif : ≥ 80 % d'un invité Linux sur le même hôte | anneaux par lots dans `silex-proto-net` ; colocation `netsvc` + pilote **refusée** (entrée hostile) |
| K-A6 | Basalte | AR `call`/`reply` | suivre ; viser ≤ 1,2 µs sans protection retirée | optimisations du noyau avant tout déplacement |

### 4.2 Décider maintenant / attendre une mesure

**Maintenant** :
1. Confirmer le principe : **pilotes hors du noyau** ; liste fermée K1 à K13,
   plus un écran de panique facultatif.
2. Inscrire K-A1 à K-A6 dans É2 §16 et les plans 2.3, 2.4 ; ajouter le mode
   « pilote seul » au plan 2.3 et un banc `irq-latency` à Basalte.
3. Garder le jalon 2.5 (IOMMU) : sans lui, l'option 1 perd l'essentiel de son
   avantage.

**Peut attendre une mesure** : anneaux de soumission (après K-A1), interrogation
active, colocation, lots réseau (7.1), tout ce qui touche au son.

> **Amendé le 2026-12-11 (décision du contrôleur, au versement)** : les
> anneaux de soumission et de complétion partagés et la notification par
> lot ne sont plus « après K-A1 » ni « en 7.1 » : ils sont **exigés dès la
> conception** des pilotes de stockage (plan 2.3, `silex-proto-block`) et
> de réseau (étape 7, `silex-proto-net`). Restent à mesurer avant d'être
> adoptés : interrogation active, colocation, son. Coût : le protocole de
> bloc 1.0 porte un anneau dès le départ (≈ quelques centaines de lignes de
> plus en 2.3, estimé) ; gain : aucune version mineure de rattrapage.

### 4.3 Coût si l'on se trompe

- On garde l'option 1 et elle est trop lente : on ajoute des chemins rapides
  par **versions mineures** de protocole, sans toucher au noyau ; au pire on
  rapproche un pilote. Coût : semaines.
- On choisit 3 ou 4 et une faille de pilote apparaît : compromission de tout le
  système, et sortir un pilote du noyau après coup est une réécriture. Coût :
  la promesse de sécurité.

---

## Sources

- [S1] seL4, *Performance* (sel4bench) : https://sel4.systems/performance.html
- [S2] au-ts/sddf (dépôt) : https://github.com/au-ts/sddf
- [S3] Fuchsia, *Driver framework (DFv2)*, « Driver host » : https://fuchsia.dev/fuchsia-src/concepts/drivers/driver_framework
- [S4] Redox, *Drivers* : https://doc.redox-os.org/book/drivers.html
- [S5] Herder et al., *Construction of a Highly Dependable Operating System*, EDCC 2006, doi:10.1109/edcc.2006.7
- [S6] Herder et al., *Failure Resilience for Device Drivers*, DSN 2007, doi:10.1109/dsn.2007.46
- [S7] SPDK, *About* : https://spdk.io/doc/about.html ; *NVMe Driver* : https://spdk.io/doc/nvme.html
- [S8] LWN, *Ringing in a new asynchronous I/O API* (io_uring) : https://lwn.net/Articles/776703/
- [S9] Marty et al., *Snap: a microkernel approach to host networking*, SOSP 2019, doi:10.1145/3341301.3359657
- [S10] Swift et al., *Improving the reliability of commodity operating systems* (Nooks), SOSP 2003, doi:10.1145/945445.945466
- [S11] Chou et al., *An empirical study of operating systems errors*, SOSP 2001, doi:10.1145/502034.502042
- [S12] Palix et al., *Faults in Linux: ten years later*, ASPLOS 2011, doi:10.1145/1950365.1950401
- [S13] Android Developers Blog, *Hardening the Kernel in Android Oreo* (2017) : https://android-developers.googleblog.com/2017/08/hardening-kernel-in-android-oreo.html
- [S14] Narayanan et al., *RedLeaf: Isolation and Communication in a Safe Operating System*, OSDI 2020 : https://www.usenix.org/conference/osdi20/presentation/narayanan-vikram
- [S15] Peng et al., *Asterinas: A Linux ABI-Compatible, Rust-Based Framekernel OS with a Small and Sound TCB*, 2025, arXiv:2506.03876
- [S16] Boos et al., *Theseus*, OSDI 2020 : https://www.usenix.org/conference/osdi20/presentation/boos
- [S17] Vahldiek-Oberwagner et al., *ERIM: Secure, Efficient In-process Isolation with Protection Keys (MPK)*, USENIX Security 2019
- [S18] LWN, *PKS: Add Protection Keys Supervisor (PKS) support* (RFC, 2020) : https://lwn.net/Articles/826091/
- [S19] Narayanan et al., *Lightweight kernel isolation with virtualization and VM functions* (LVD), VEE 2020, doi:10.1145/3381052.3381328
- [S20] cve-rs : https://github.com/Speykious/cve-rs
- [S21] McIlroy et al., *Spectre is here to stay*, 2019, arXiv:1902.05178
- Interne : Basalte CHANGELOG 0.5.18 à 0.5.25 ; É2 §6.5, 7.4, 7.5, 9.2, 16, 18 ; É3 §7 ; 01 §7, 02 §2.2 et §4.
