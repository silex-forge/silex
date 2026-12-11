# Étape 2 — découpage en jalons

Statut : **proposition**, écrite le 2026-12-09, relue et versée dans le
dépôt Silex le 2026-12-11 (noms des projets et des crates mis à jour).
**Décidé le 2026-12-11** : le jalon IOMMU 2.5 est **adopté** (Q1) et la
numérotation ci-dessous (2.1 à 2.7) fait foi ; `rt` minimal et
`silex-spawn` naissent en 2.3 (Q5) ; les pilotes auront leur projet,
**Quartz**, créé à l'ouverture de l'étape. Les autres questions de
[`etape-2-questions.md`](../../design/etape-2-questions.md) restent
ouvertes ; les plans appliquent leur recommandation.

> **Où se fait l'étape 2.** Ces plans datent d'avant le découpage. Le
> code de l'étape 2 n'a pas encore de dépôt : il ira dans **Quartz**, le
> projet des pilotes, créé à l'ouverture de l'étape (décidé le
> 2026-12-11) ; d'ici là, les crates nouvelles (`silex-pci`,
> `silex-virtio`, `silex-proto-*`, `devmgr`, pilotes…) gardent le préfixe
> du système, et leurs noms seront fixés à la création de Quartz.
> `silex-rt`, `silex-spawn` et `silex-ipc` sont des bibliothèques du
> système, pas des pilotes : elles restent dans Silex, et Quartz les
> consomme (tranché ici, voir l'étape 3). Ce que l'étape change **dans le noyau**
> (écarts E1 à E9, `user/init`, `lib/abi`, ABI de départ d'`init`) se fait
> dans le dépôt Basalte, et le mot `xtask` désigne ici le banc QEMU de
> Basalte (`xtask/src/qmp.rs`, scénarios, `drivers.manifest`) tant
> qu'aucun banc d'assemblage n'existe. Les numéros de version cités
> (0.x) datent du dépôt unique : les jalons (2.1 à 2.7) sont le repère.
> Ce qu'attendent les autres projets : [`../../exigences-entre-projets.md`](../../exigences-entre-projets.md).

Source d'autorité :
[`docs/design/2026-12-07-silex-etape-2-pilotes.md`](../../design/2026-12-07-silex-etape-2-pilotes.md)
(ci-dessous « E2 §n »), [conception d'ensemble](../../design/2026-12-07-silex-os-design.md)
(« CE »), [README des spécifications](../../design/README.md) (« README »).
Écarts du noyau : [`etape-2-ecarts-noyau.md`](../../design/etape-2-ecarts-noyau.md) ; questions
tranchées : [`etape-2-questions.md`](../../design/etape-2-questions.md).

## Principe

Le découpage **suit E2 §18** (six jalons, mêmes contenus, même ordre)
avec **un seul changement proposé** : un jalon IOMMU (VT-d sous QEMU),
inséré après la relance des pilotes et avant `virtio-gpu`. Raison, dans
l'ordre des priorités (sécurité d'abord) :

- la lacune « vecteurs 16 à 31 programmés par le détenteur de la racine
  des périphériques » est **consignée comme fermée à l'étape 2 par le
  remappage des interruptions de l'IOMMU** (CE 6.3, clôture du jalon
  1.5 ; plan 1.5, l. 986), alors qu'E2 §2 range l'IOMMU dans les
  non-objectifs (et renvoie à une section « 9.6 » qui n'existe pas). L'une
  des deux phrases est fausse ; garder la promesse est le choix sûr
  (question Q1) ;
- QEMU `q35` émule VT-d (`-device intel-iommu,intremap=on`, sous KVM avec
  `kernel-irqchip=split` ; les périphériques virtio ne passent par la
  traduction qu'avec `iommu_platform=on` — source : wiki QEMU
  « Features/VT-d », relu le 2026-12-09) : la valeur est **vérifiable sous
  QEMU**, sans matériel réel ;
- placé après 2.4, il a un vrai pilote DMA et une vraie relance à murer ;
  placé avant `virtio-gpu`, les deux derniers pilotes naissent sous IOMMU.

**Adopté le 2026-12-11** (Q1) : la section 18 d'E2 est amendée en
conséquence (2.5 IOMMU, 2.6 `virtio-gpu`, 2.7 `virtio-input`).

Versions : le jalon 2.N donne 0.(8+N).0 (E2 §18). Avec le jalon adopté,
l'étape finit à 0.15.0 et l'étape 3 commence à 0.16.0 (CE §5 et étape 3
§19 amendés le 2026-12-11, « 0.(14+N) » → « 0.(15+N) »).
**Amendé le même jour (décision du contrôleur) : la version de Silex est
découplée des jalons** ; les numéros de cette section et la règle 6
ci-dessous ne sont plus que des repères (table de correspondance : CE §5,
[conception d'ensemble](../../design/2026-12-07-silex-os-design.md)).

| Jalon | E2 §18 avant le 2026-12-11 | Version | Nom du plan |
|---|---|---|---|
| 2.1 | 2.1 | 0.9.0 | [`jalon-2.1-bus-pci.md`](jalon-2.1-bus-pci.md) |
| 2.2 | 2.2 | 0.10.0 | [`jalon-2.2-banc-graphique.md`](jalon-2.2-banc-graphique.md) |
| 2.3 | 2.3 | 0.11.0 | [`jalon-2.3-virtio-blk.md`](jalon-2.3-virtio-blk.md) |
| 2.4 | 2.4 | 0.12.0 | [`jalon-2.4-relance.md`](jalon-2.4-relance.md) |
| 2.5 | — (adopté le 2026-12-11) | 0.13.0 | [`jalon-2.5-iommu.md`](jalon-2.5-iommu.md) |
| 2.6 | 2.5 | 0.14.0 | [`jalon-2.6-virtio-gpu.md`](jalon-2.6-virtio-gpu.md) |
| 2.7 | 2.6 | 0.15.0 | [`jalon-2.7-virtio-input.md`](jalon-2.7-virtio-input.md) |

## Graphe des dépendances

```
 étape 1 close (1.6 messages, 1.7 init, 1.8 cœurs)
        │
        ▼
      2.1 bus PCI ──────────────┐
        │                       │
        ▼                       ▼
      2.3 virtio-blk ◀──── 2.2 banc graphique (indépendant de 2.1 en code ;
        │                       │               ordonné après pour la série)
        ▼                       │
      2.4 relance               │
        │                       │
        ▼                       │
      2.5 IOMMU (noyau + devmgr)│
        │                       │
        ▼                       ▼
      2.6 virtio-gpu ◀──────────┘
        │
        ▼
      2.7 virtio-input + démonstration de fin d'étape + mesures
```

2.2 ne dépend que de l'étape 1 et de l'écart E4 (géométrie du tampon GOP
donnée à `init`) : il peut être mené **en parallèle de 2.1** par un
second écrivain (fichiers disjoints : `xtask/src/qmp.rs`,
`xtask/src/screen.rs`, `user/init`). 2.6 exige 2.2 (captures) et 2.5 (si
retenu). Rien ne dépend de 2.7.

## Ce que chaque jalon prouve, et ce qu'il exige du noyau

| Jalon | Prouve (scénarios QEMU exigés) | Exige du noyau (déjà prévu) | Exige du noyau (écart, voir 01) |
|---|---|---|---|
| 2.1 | `pci` : la série liste exactement les fonctions de `q35` (dont `e1000e` → `no driver`) dans l'ordre ; `pci-no-mcfg` : `pci: no MCFG`, sortie propre ; `pci-hostile` (fonctionnalité de test : espace de configuration simulé malformé servi par une fenêtre de test) — rejeté sans panique ; `@smp4` identique | N1 (`UC`), N7, N10 (1.7), N12 ; `memory_derive` sur la racine des périphériques ; ECAM dérivable (0.4.12) | E6 : genre de capacité `boot-image` dans le manifeste d'`init` (1.7 ne le liste pas) — outil, pas noyau |
| 2.2 | `splash` : capture uniforme de la couleur de fond (5 sondes + somme FNV-1a), temps du premier pixel publié ; `qmp-selftest` : `xtask` parle QMP à un QEMU sans Silex | N1 (`WC` sur le tampon GOP) | **E4** : géométrie du tampon GOP (largeur, hauteur, pas, format) donnée à `init` |
| 2.3 | `blk` (1 000 lectures au hasard, 100 écritures relues, `flush`, image vérifiée sur l'hôte) ; `blk-parallel` (8 lecteurs, `-smp 8`, débit publié) ; `blk-hostile` (fonctionnalité du pilote : périphérique simulé qui ment) ; `msix-routing` | N2, N3 (dirigée 1.8), N4, N6, N8, N9, N14, N18, N19 ; `call`/`receive`/`reply_receive`, `interrupt_bind`/`interrupt_ack` (1.6) | **E2** : affinité par fil (fil de file épinglé au cœur de son vecteur ; repli décrit dans le plan si refusé) ; E5 : attente courte sans battement (non bloquant) |
| 2.4 | `blk-restart` (faute à la 500e requête ; 1 000 lectures finies) ; `blk-give-up` (4 fautes en 10 s) ; `proto-version` (majeure 2 → `Incompatible`) ; `devmgr-restart` (`devmgr` tué : pilotes tués, fonctions remises à zéro, relance) ; `stale-window` (un client garde la projection d'une session perdue : il ne voit ni n'écrit rien du nouveau pilote) | N6, N8 (`process_kill` des descendants), N9 | **E3** : révocation des projections d'une fenêtre (sinon repli : partition fixe de la part DMA, décrite dans le plan) ; **E8** : mort spontanée d'un superviseur = mort de ses descendants (à confirmer, 1.5) |
| 2.5 | `iommu-blk` (scénario `blk` complet sous `intel-iommu`, `iommu_platform=on`) ; `iommu-dma-escape` (fonctionnalité du pilote : DMA hors de sa part → faute DMAR, pilote tué et relancé, mémoire intacte) ; `iommu-irq-spoof` (écriture MSI vers le vecteur 18 → bloquée par le remappage, ligne `iommu: blocked interrupt`) ; `no-iommu` (machine sans DMAR : limite affichée, tout marche comme en 2.4) | ACPI (1.3), `interrupt_create` (1.4/1.8) | **E1** : traduction DMA par fonction + remappage des interruptions (noyau), `interrupt_create` lié à un demandeur (BDF), notification des fautes DMAR |
| 2.6 | `gpu` (mire : sondes + somme, identique `-smp 1/4/8`, KVM et TCG) ; `gpu-restart` (même somme après relance) ; `gpu-hostile` (réponses `virtio-gpu` fausses → pilote en échec, relancé) | N1, N2, N3, N9 | aucun nouveau |
| 2.7 | `input` (frappe `s i l e x`, abs centre, clic) ; `stage2` (démonstration : mire, carrés par touche, curseur suit) ; `measure` (lignes `measure:` de E2 §16) ; `input-overflow` (300 événements sans lecture : drapeau `overflow`, touches relâchées) | N4, N5 (`clock_now`) | aucun nouveau |

## Règles communes à tous les plans de l'étape

Reprises une fois ici, citées par chaque plan :

1. **Un périphérique est hostile par défaut** : tout ce qui vient d'un
   BAR, d'un anneau utilisé, d'un espace de configuration ou d'une
   réponse est lu **par copie**, validé par du code de logique sans
   `unsafe` testé sur l'hôte, puis seulement utilisé. Une incohérence →
   sortie du pilote en échec (`exit(2)`), relance par `devmgr` (E2 §15.3).
   Chaque crate de logique a un **périphérique simulé** (dépendance de
   développement) avec un mode « menteur » et un **fuzzing maison**
   (générateur xorshift déterministe, graine imprimée en cas d'échec,
   10⁵ cas par défaut, 10⁷ avec `SILEX_FUZZ_LONG=1`) — aucune dépendance
   tierce (README §8).
2. **Un client est hostile par défaut** : corps de message décodé par le
   code généré (`BadMessage` avant le serveur), poignées vérifiées par
   `handle_info`, indices bornés (`IndexClamp` côté noyau ; côté espace
   utilisateur, bornes vérifiées puis indice masqué).
3. **Confinement** : un pilote ne reçoit que ses BAR (pages utiles),
   sa part DMA, ses `Interrupt` sans `MANAGE`, `RECEIVE` sur son
   `Endpoint`, `SEND` étiqueté vers `devmgr`, un quota de pages, un
   budget de processeur et un masque de cœurs. Le plan de chaque pilote
   tient le tableau exact des droits.
4. **Multi-fil** (README §5) : chaque plan a son tableau « Modèle
   d'exécution » (fils, état partagé, séquentiel par choix, un cœur,
   tests de concurrence), avec `basalte-interleave` (jamais `loom`) pour
   toute structure partagée sans verrou.
5. **Redémarrable sans perte de données engagées** : une écriture
   n'est « engagée » qu'après la réponse `OK` de `flush` (ou d'une
   écriture si le cache du périphérique est à écriture immédiate) ; la
   relance ne rejoue jamais une écriture d'issue inconnue (E2 §6.3) ; le
   périphérique est arrêté (bus-mastering coupé, remise à zéro) avant
   toute relance.
6. **TDD** : chaque tâche commence par ses tests (hôte, Miri, modèles),
   puis le code, puis le scénario QEMU ; la tâche k du jalon 2.N donne
   la version 0.(8+N−1).k, la dernière tâche donne 0.(8+N).0.
7. **Scénarios** : tous passent avec et sans KVM, en `@kpti` et `@flat`
   (règle depuis 1.5), et sous `-smp 1`, `-smp 4`, `-smp 8` quand ils
   touchent à la concurrence ; les captures donnent la même somme quel
   que soit le nombre de cœurs (README §5).
8. **Documentation dans le même commit** : manuel HTML (`docs/manual/`,
   guides utilisateur, administrateur, développeur), README, CHANGELOG
   (format de la règle globale), et E2 amendée quand un plan tranche
   autrement.

## Mesures (E2 §16) — jalon qui les produit

| Mesure | Cible | Produite au jalon |
|---|---|---|
| Énumération PCI | < 5 ms | 2.1 |
| Premier pixel (GOP) | publié, sans cible | 2.2 |
| Démarrage d'un pilote | < 10 ms | 2.3 |
| Lecture 4 Kio client → pilote → client | < 100 µs | 2.3 |
| Débit séquentiel (segments de 128 Kio) | > 200 Mo/s | 2.3 (`blk-parallel`) |
| Relance d'un pilote | < 100 ms | 2.4 |
| Coût de l'IOMMU sur lecture 4 Kio et débit | publié, écart < 10 % visé | 2.5 |
| Premier scanout depuis l'entrée du noyau | < 200 ms | 2.6 |
| `present` plein écran 1280 × 800 | < 4 ms | 2.6 |
| Événement d'entrée → notification client | < 50 µs | 2.7 |
| Tailles (lignes hors tests), mémoire `devmgr` + pilotes | E2 §16 | chaque jalon ; bilan 2.7 |
| K-A1 : surcoût des traversées, lecture 4 Kio QD1 (client − pilote seul) | ≤ 10 µs et ≤ 25 % | 2.3 (`blk-solo`) ; suivi 2.4, 2.5 |
| K-A2 : séquentiel 128 Kio, part du débit du pilote seul | ≥ 90 % et > 200 Mo/s | 2.3 |
| K-A4 : entrée → notification du client, p99 | < 50 µs | 2.7 |
| K-A6 : aller-retour `call`/`reply` (Basalte) | suivi, ≤ 1,2 µs visé | chaque jalon (banc de Basalte) |

Les seuils K-A1 à K-A6 viennent de la décision du propriétaire du
2026-12-11, « ok pilotes hors du noyau » (dossier : [placement des
pilotes](../../design/placement-des-pilotes.md)) ; K-A3 (stockage de bout
en bout, étape 3) et K-A5 (réseau, 7.2) sont mesurés plus tard. Décision
du contrôleur, le même jour : **anneaux partagés et lots dès 2.3**
(`silex-proto-block` 1.0, méthode `open_rings`) ; `silex-ring` avance de
2.7 à 2.3.

## Crates et binaires (indicatif E2 §19, tranché ici)

| Chemin | Crate | Jalon | `unsafe` |
|---|---|---|---|
| `lib/acpi` | `basalte-acpi` (+ MCFG ; + DMAR en 2.5) | 2.1 | non |
| `lib/pci` | `silex-pci` | 2.1 | non |
| `lib/devmgr` | `silex-devmgr` (machine à états, registre, politique) | 2.1, 2.3, 2.4 | non |
| `user/rt` | `rt` minimal (fils, verrous sur N18, accès atomique aux fenêtres) — voir Q5 | 2.3 | oui, un module par sujet, `// SAFETY:` |
| `lib/spawn` | `silex-spawn` (extrait du lanceur d'`init`, 1.7) | 2.3 | non |
| `lib/ring` | `silex-ring` | 2.7 (E2 §18 le place en 2.3 ; déplacé vers son premier client, Q15) | non |
| `lib/virtio` | `silex-virtio` (+ `sim` en dépendance de développement) | 2.3 | non |
| `lib/ipc` | `silex-ipc` (`interface!`) | 2.3 | non |
| `lib/proto/{pci,registry,block,display,input}` | `silex-proto-*` | 2.3 (`pci`, `registry`, `block`), 2.6, 2.7 | non |
| `lib/iommu` | `silex-iommu` (tables VT-d, IRTE, logique pure) | 2.5 | non |
| `user/devmgr` | binaire | 2.1 | couche MMIO seulement |
| `user/drivers/virtio-{blk,gpu,input}` | binaires | 2.3, 2.6, 2.7 | couche MMIO seulement |
| `user/tests/{blk,gpu,input,stage2}-test` | clients de test | 2.3 → 2.7 | non |
