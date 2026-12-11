# Jalon 2.1 — MCFG, bus PCI, `devmgr` (énumération seule)

**Objectif :** `init` lance `devmgr` avec les racines matérielles ;
`devmgr` trouve l'ECAM par la MCFG, énumère le bus PCI Express par un
parcours récursif, dimensionne les BAR, relève les capacités (MSI-X,
propres au fabricant) et écrit une ligne par fonction. Rien n'est encore
piloté. Tout ce qui est lu de l'ECAM est validé par une logique pure,
fuzzée sur l'hôte.

**Conception :** E2 §3, §4 (étapes 1 à 3), §5.1, §5.2, §6.1 (forme du
manifeste, sans pilote), §12 (machine à états, états `Found` et
`Matched`), §16 (énumération < 5 ms), §20 R2 ; CE 4.2 « Mémoire des
périphériques », 6.3 (0.4.12, ECAM dérivable) ; README §7 (N1, N7, N10,
N12). Plan 1.7 (manifeste, genres `acpi`, `device-root`, `dma`,
`irq-root`).

**Version livrée :** 0.9.0 ; tâche k → 0.8.k (k = 1 à 6), tâche 7 → 0.9.0.

**Taille :** `silex-pci` < 1 200 lignes (E2 §16) ; `basalte-acpi` + MCFG
< 150 ; `devmgr` (binaire) < 400 à ce jalon ; noyau : 0 ligne.

## Ce que les jalons suivants attendent de ce jalon

- `silex-pci` : `Function { bdf, ids, class, header, bars, caps }`
  validée, lecture par un trait `ConfigSpace` (réel : ECAM projetée ;
  test : espace fabriqué) ; dimensionnement des BAR ; liste des capacités
  (MSI-X : taille de table, BAR et décalage de la table et de la PBA ;
  propres au fabricant : copie brute ≤ 256 octets).
- `devmgr` lancé par `init` avec ses capacités, boucle d'événements à un
  fil de contrôle (E2 §12) prête à recevoir les sessions PCI (2.3), les
  fins de pilotes (2.3, 2.4) et les échéances.
- La table binaire du manifeste des pilotes (`drivers.manifest`) compilée
  par `xtask`, encore vide de pilotes : 2.3 y ajoute `virtio-blk`.
- La machine à états par fonction `Found → Matched` (le reste en 2.3).

## Contraintes générales

Celles de l'étape 1 et les règles communes de [`00-decoupage.md`](00-decoupage.md).
En plus :

- **Aucun port d'E/S** : ni `0xCF8`/`0xCFC`, ni BAR d'E/S transmis (E2 §2
  anti-objectifs). MCFG absente → `pci: no MCFG`, sortie 3 de `devmgr`.
- **Aucune écriture dans l'espace de configuration à ce jalon** hors du
  dimensionnement des BAR (décodage coupé, écriture de 1, relecture,
  restauration) : MSI-X et bus-mastering viennent en 2.3.
- `devmgr` est **séquentiel par choix** pour l'énumération (README §5 :
  attribution des capacités). Les fils de lecture du registre arrivent en
  2.3.

## Décisions

### Lecture de la MCFG (`basalte-acpi`)

- `Mcfg::parse(bytes) -> Result<Mcfg, AcpiError>` : en-tête ACPI
  (signature `MCFG`, longueur, somme de contrôle vérifiée), 8 octets
  réservés, puis entrées de 16 octets `{ base: u64, segment: u16,
  bus_start: u8, bus_end: u8, _res: u32 }`. Longueur non multiple de 16
  après l'en-tête → `BadLength`. Base non alignée sur 1 Mio → entrée
  refusée. `bus_end < bus_start` → entrée refusée.
- Silex ne prend que le segment 0 (E2 §5.1) ; plusieurs entrées du
  segment 0 dont les plages de bus se recouvrent → `Overlap` (refus
  complet, pas de choix arbitraire).
- `devmgr` trouve la MCFG en parcourant la XSDT dans la copie des tables
  ACPI (N10, capacité `acpi`) : la logique de parcours existe déjà
  (jalon 1.3, côté noyau) ; elle est **réutilisée telle quelle** par la
  crate, sans adresse physique : la copie est indexée par décalage (le
  noyau fournit une table de correspondance physique → décalage en tête
  de la copie — à vérifier dans le code de 1.7 ; sinon, ajout d'une ligne
  à N10, voir « À vérifier »).
- **Raison** : une seule lecture des tables pour tout le système. **Coût
  si c'est faux** : un parcours dupliqué dans `devmgr` (< 80 lignes).

### Projection de l'ECAM

- `devmgr` dérive de la racine des périphériques une `Memory` `UC`
  couvrant `bus_start..=bus_end` (256 Mio sous `q35` pour 256 bus) avec
  `READ | WRITE | MAP` et la projette **paresseusement par bus** : la
  projection ne coûte que les tables de pages des bus réellement visités
  (une page de 4 Kio par fonction visitée). Raison : projeter 256 Mio
  d'un coup coûte 64 Ki entrées de table pour rien (légèreté). Coût si
  c'est faux : une dérivation par bus (au plus 256), soit autant de
  poignées ; acceptable.
- Toutes les lectures passent par `ConfigSpace::read32(off)` : lectures
  alignées sur 4 octets seulement (les registres de 8 et 16 bits sont
  extraits du mot). Raison : un accès ECAM non aligné ou de taille
  variable a un comportement propre à la plateforme ; un seul chemin
  testé.

### Énumération (`silex-pci`)

- Parcours **récursif** depuis le bus `bus_start` : 32 périphériques,
  fonction 0 d'abord, fonctions 1 à 7 seulement si le bit 7 du type
  d'en-tête de la fonction 0 est levé ; `0xFFFF` au fabricant = absent
  (E2 §5.2).
- Pont (type d'en-tête 1) : son bus secondaire est parcouru **si et
  seulement si** `secondaire > bus courant`, `secondaire ≤ subordonné`,
  `subordonné ≤ bus_end` et le bus n'a pas déjà été visité (ensemble de
  256 bits). Tout autre cas → `pci: <bdf> bad bridge`, pont ignoré.
  Raison : un pont qui annonce son propre bus ou un bus déjà vu ferait
  boucler un parcours naïf.
- Type d'en-tête 2 (CardBus) ou ≥ 3 → fonction listée `unsupported
  header`, jamais pilotée.
- **Borne de travail** : au plus 256 bus × 32 × 8 = 65 536 fonctions,
  chacune au plus 64 lectures (en-tête + capacités) ; une erreur de
  validation n'arrête que la fonction en cause.
- **BAR** : décodage coupé (bits 0 et 1 du registre de commande à 0
  pendant la mesure), écriture de `0xFFFF_FFFF`, relecture, restauration,
  puis restauration du registre de commande. BAR 64 bits (type `0b10`) :
  la moitié haute dans le BAR suivant, mesurée de même ; un BAR 64 bits
  en position 5 → `bad BAR`. Type `0b01` (réservé) → `bad BAR`. BAR
  d'E/S : relevé (taille), jamais transmis. Taille = `!(masque) + 1` sur
  les bits d'adresse ; taille non puissance de deux ou base non alignée
  sur sa taille → `bad BAR`.
- **Validation de l'adresse d'un BAR** : la plage `[base, base+taille)`
  doit être dérivable de la racine des périphériques (essai de
  dérivation d'une page en tête et en fin : `AccessDenied` →
  `pci: <bdf> BAR<n> outside device memory`, fonction non pilotable).
  Raison : le noyau est la référence des exclusions (CE 4.2), `devmgr`
  ne la recopie pas.
- **Capacités** : bit 4 du registre d'état ; pointeur à `0x34` masqué
  `& 0xFC` ; chaque pointeur dans `0x40..=0xFC` ; au plus 48 capacités
  ((0x100 − 0x40) / 4) ; une capacité déjà visitée (ensemble de 64 bits)
  → `capability loop`, liste tronquée. Capacités étendues (`0x100+`) :
  **non lues** à ce jalon (aucune n'est utilisée ; l'ARI, le FLR par la
  capacité PCIe sont lus en 2.4 par la capacité PCIe `0x10` de l'espace
  standard).
- **MSI-X** (`0x11`) relevé : taille de table (`(ctrl & 0x7FF) + 1`), BIR
  et décalage de la table et de la PBA ; validés contre le BAR désigné
  (BAR mémoire existant, `décalage + 16 × taille ≤ taille du BAR`).
  **Page partagée** : si une page de la table ou de la PBA contient aussi
  une structure annoncée par une capacité propre au fabricant, ligne
  `pci: <bdf> msi-x table shares a page with registers` (E2 §5.3).
- **Classe** : nom court tiré de la classe / sous-classe (`host-bridge`,
  `isa-bridge`, `sata`, `display`, `block`, `input`, `network`, `smbus`,
  `pci-bridge`, sinon `class xx:yy`) ; table de quinze entrées dans
  `silex-pci`.

### Lignes série

Forme d'E2 §4 : `pci: <bus:dev.fn> <vendor:device> <nom>` en hexadécimal
minuscule, puis, pour chaque fonction, un état :

```
pci: 00:00.0 8086:29c0 host-bridge
pci: 00:01.0 1234:1111 display no driver
pci: 00:02.0 8086:10d3 network no driver
pci: 00:1f.0 8086:2918 isa-bridge no driver
pci: 00:1f.2 8086:2922 sata no driver
pci: 00:1f.3 8086:2930 smbus no driver
pci: 6 functions in <t> us
devmgr: ready (0 drivers)
```

(Les fonctions réellement présentes sous `q35` avec la ligne de commande
de `xtask` sont **relevées au premier jour**, pas supposées : le scénario
les fige ensuite. La liste ci-dessus est indicative.)
`no driver` à ce jalon pour toute fonction : le manifeste est vide.

### Lancement de `devmgr` par `init`

- Entrée de manifeste d'`init` (1.7) :

```
[devmgr]
source = boot:devmgr
caps = [acpi, device-root, dma, irq-root, boot-image]
quota = 8M
priority = service
restart = 3/10s
```

- `boot-image` : **genre de capacité ajouté au manifeste** (1.7 ne liste
  que `acpi`, `device-root`, `dma`, `irq-root`, `framebuffer`) — `READ |
  MAP` sur l'image de démarrage, pour charger les pilotes en 2.3.
  Refusé pour une bande `app`, comme les quatre autres (écart E6,
  outillage).
- `framebuffer` **n'est pas** donné à `devmgr` (E2 §3.3).
- Le registre (`RECEIVE` sur l'`Endpoint` de `devmgr`) existe dès ce
  jalon mais ne sert que `hello` et `list` (vide).

### Fonctionnalités de test

- `test-no-mcfg` (fonctionnalité de `devmgr`) : `basalte-acpi` ignore la
  MCFG → `pci: no MCFG`, `devmgr` sort avec 3, `init` le voit, ne le
  relance pas (code ≠ faute : `restart` ne s'applique qu'aux fautes et
  codes 1–2 ; **3 = configuration absente, définitif** — décision
  ajoutée à 1.7, voir « À vérifier »).
- `test-hostile-config` (fonctionnalité de `devmgr`) : `devmgr` énumère
  en plus un bus fictif servi par un `ConfigSpace` simulé lu depuis
  l'image de démarrage (`pci-hostile.bin`, fabriqué par `xtask` : boucle
  de capacités, pont auto-référent, BAR 64 bits en position 5, table
  MSI-X hors BAR). Chaque défaut produit sa ligne de refus, aucune
  panique, le reste de l'énumération est inchangé.

## Interfaces

### Trait de lecture (`silex-pci`)

```rust
pub trait ConfigSpace {
    /// Lit le mot aligné `off` (multiple de 4, < 4096) de la fonction.
    fn read32(&self, bdf: Bdf, off: u16) -> u32;
    /// Écrit le mot aligné ; utilisé seulement par `size_bars` (et en 2.3
    /// par MSI-X et le registre de commande).
    fn write32(&mut self, bdf: Bdf, off: u16, value: u32);
}
pub fn enumerate<C: ConfigSpace>(cfg: &mut C, buses: RangeInclusive<u8>,
    sink: &mut impl FnMut(Result<Function, (Bdf, PciError)>));
```

`Function` et ses champs sont des types validés (constructeurs privés :
seule `enumerate` en produit).

### Appels système utilisés

`memory_derive` (11 ; racine des périphériques → ECAM `UC`), `memory_map`
(12), `handle_info` (3 ; taille de la copie ACPI et de l'image),
`clock_now` (70 ; durée de l'énumération), `receive` (43) / `reply` (44)
(registre), `debug_write` (72), `process_exit` (23).

### Droits exigés

| Capacité | Droits | Usage |
|---|---|---|
| racine des périphériques | `DUPLICATE`, `MANAGE` | dériver l'ECAM et, en 2.3, les BAR |
| ECAM dérivée | `READ`, `WRITE`, `MAP` | énumération, dimensionnement |
| copie ACPI | `READ`, `MAP` | MCFG |
| image de démarrage | `READ`, `MAP` | `pci-hostile.bin` (test) ; pilotes (2.3) |
| `Endpoint` du registre | `RECEIVE` | `hello`, `list` |

## Sortie série attendue

Après les lignes d'`init` (1.7), avant `init: all checks passed` :

```
init: started devmgr
pci: 00:00.0 8086:29c0 host-bridge
…                                     (une ligne par fonction, ordre bus/dev/fn)
pci: <n> functions in <t> us
devmgr: ready (0 drivers)
pci-test: registry lists 0 devices
```

`pci-test` est un service `role = check` qui appelle `hello` puis
`list` sur le registre.

## Preuves

- **Hôte et Miri** (`basalte-acpi`, `silex-pci`, `silex-devmgr`) :
  MCFG valide, tronquée, somme fausse, chevauchement, base non alignée ;
  espace de configuration fabriqué de `q35` (fixture relevée au premier
  jour) → liste exacte ; fonctions multiples ; ponts (secondaire ≤ bus
  courant, subordonné hors bornes, bus déjà vu) ; BAR 32/64 bits,
  préchargeable, 64 bits en position 5, taille non puissance de deux,
  base non alignée ; capacités en boucle, pointeur < `0x40`, 49
  capacités ; MSI-X hors BAR ou débordant ; page partagée.
- **Fuzzing maison** : `ConfigSpace` simulé dont chaque lecture rend un
  mot tiré du générateur (avec probabilité réglable de « valeurs
  plausibles ») : propriétés vérifiées — l'énumération termine en au
  plus la borne de travail, ne visite jamais deux fois un bus, ne produit
  aucune `Function` dont un BAR, une capacité ou une table MSI-X sort de
  ses bornes ; aucune panique. 10⁵ cas, graine affichée.
- **Mutation de la MCFG** : 10⁵ tables mutées (octets inversés,
  longueurs, sommes) ; aucune panique, aucun `Ok` qui viole un invariant.
- **Scénarios QEMU** :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `pci` (nouveau ; `@smp1`, `@smp4`) | la liste exacte des fonctions, dans l'ordre ; la durée publiée | fonction manquante, en trop ou mal ordonnée : comparaison stricte à la liste figée → `FAILED` ; `e1000e` doit être `no driver` |
| `pci-no-mcfg` (nouveau) | refus sans repli | toute ligne `pci: 00:` ou un accès `0xCF8` (QEMU `-trace pci_cfg_*` en mode test, compté par `xtask`) → `FAILED` |
| `pci-hostile` (nouveau) | les quatre refus attendus, énumération réelle intacte | panique, ligne manquante ou fonction réelle perdue → `FAILED` |
| `boot` (modifié) | `devmgr` lancé et prêt | `devmgr: ready` manquant → délai dépassé |

## Tâches

1. `basalte-acpi` : MCFG (tests d'abord, mutation) ; parcours de la XSDT
   sur la copie (réutilisation du code de 1.3).
2. `silex-pci` : `ConfigSpace`, `Bdf`, en-têtes, énumération récursive,
   ponts, ensemble des bus vus (tests sur fixture `q35`, cas malformés).
3. `silex-pci` : BAR (dimensionnement, 64 bits, validation), capacités,
   MSI-X, classes ; fuzzing.
4. `silex-devmgr` : états `Found`, `Matched`, table du manifeste (vide),
   formats des lignes ; `xtask` : compilation de `drivers.manifest`
   (refus : entrées qui se recouvrent, binaire absent, somme DMA > arène),
   genre `boot-image` du manifeste d'`init`.
5. `user/devmgr` : capacités, projection ECAM paresseuse, énumération,
   lignes série, registre (`hello`, `list` vide) ; `pci-test` ; scénario
   `pci`, liste figée après relevé.
6. Fonctionnalités `test-no-mcfg`, `test-hostile-config` ; scénarios
   `pci-no-mcfg`, `pci-hostile` ; mesure de l'énumération (R2).
7. Manuel (administrateur : lignes `pci:` et leurs états ; développeur :
   `silex-pci`, parcours, validation ; référence : codes de sortie de
   `devmgr`), README, E2 amendée (genre `boot-image`, code 3), version
   0.9.0.

## Laissé aux jalons suivants

- Bus-mastering, MSI-X, sessions PCI, lancement des pilotes (2.3).
- Remise à zéro d'une fonction (FLR) et capacité PCIe (2.4).
- Capacités étendues (ATS, ACS, PASID) : avec l'IOMMU (2.5) si utiles ;
  sinon jamais à cette étape.
- Branchement à chaud, réaffectation des BAR : hors étape (E2 §2).

## À vérifier

- Fonctions présentes sous `q35` avec la ligne de commande actuelle de
  `xtask` (`e1000e`, `vvfat` sur AHCI intégré à `00:1f.2`, `isa-debug-exit`
  hors PCI) : relevé au premier jour sur QEMU épinglé ; non sourcé ici.
- Disposition de la MCFG (en-tête ACPI 36 octets + 8 réservés, entrées de
  16 octets) : spécification PCI Firmware 3.x, table 4-2 ; repris de
  mémoire, **non sourcé**.
- Forme exacte de la copie ACPI donnée par N10 (1.7) : comment `devmgr`
  convertit une adresse physique de la XSDT en décalage dans la copie.
- Code de sortie « configuration absente, ne pas relancer » : 1.7 relance
  toute sortie non nulle (`init: <service> exited (<code>), restarting`) ;
  il faut soit une convention (3 = définitif), soit accepter trois
  relances inutiles — à trancher avec l'écrivain de 1.7.
- Ordre des bits du registre de commande (0 E/S, 1 mémoire, 2 maître du
  bus, 10 INTx coupé) et du registre d'état (bit 4 liste des capacités) :
  spécification PCI Local Bus 3.0, 6.2.2 ; E2 §21, non sourcé ici.
