# Jalon 2.5 — IOMMU (VT-d) : DMA confiné par fonction, interruptions remappées

> **Jalon proposé, non présent dans E2 §18.** Il exige la décision du
> propriétaire (question Q1 de [`etape-2-questions.md`](../../design/etape-2-questions.md)). Sans
> lui, les numéros reviennent à ceux d'E2 et la lacune « vecteurs 16 à
> 31 » doit être reportée explicitement dans la conception d'ensemble.

**Objectif :** quand la machine a une unité VT-d (QEMU `intel-iommu`), le
noyau la prend en main au démarrage : **toute DMA est bloquée par
défaut**, chaque fonction pilotée ne voit que la part DMA de son pilote
(adresses identiques aux adresses physiques), et chaque interruption de
périphérique passe par une entrée de remappage écrite par le noyau, qui
vérifie le demandeur. Un pilote compromis ne peut plus écrire hors de sa
part ni lever un vecteur de son choix (16 à 31 compris). Sans unité
VT-d, rien ne change et la limite est affichée.

**Conception :** CE 4.6 « Limite connue », 6.3 (écart « vecteurs 16 à
31 » consigné pour l'étape 2), 4.2 « Interruptions » (`NotSupported`
au-delà de l'APIC 255 « faute de remappage ») ; E2 §15.1 (« le droit
`DMA` est l'endroit où elle se branchera »), §8.2 point 4
(`ACCESS_PLATFORM`) ; plan 1.8 « Laissé à plus tard » (remappage VT-d) ;
plan 1.5 l. 986.

**Version livrée :** 0.13.0 ; tâche k → 0.12.k (k = 1 à 8), tâche 9 →
0.13.0.

**Taille :** noyau ≤ 700 lignes (glue : registres, invalidation, porte de
faute) ; `silex-iommu` (logique pure, sans `unsafe`) < 1 000 ; `basalte-acpi`
+ DMAR < 200 ; `devmgr` + 80.

## Ce que les jalons suivants attendent de ce jalon

- `virtio-gpu` (2.6) et `virtio-input` (2.7) naissent confinés : leur
  manifeste n'a rien de plus ; `devmgr` attache leur part à leur fonction.
- Les pilotes acceptent `VIRTIO_F_ACCESS_PLATFORM` quand il est offert
  (spécification 1.2 : « A driver SHOULD accept VIRTIO_F_ACCESS_PLATFORM
  if it is offered, and it MUST then either disable the IOMMU or
  configure the IOMMU to translate bus addresses … », relu le 2026-12-09).
- Le matériel réel (après l'étape 7) : la même interface vaut pour AMD-Vi
  (seul le code du noyau change, pas l'ABI).

## Contraintes générales

Règles communes de [`00-decoupage.md`](00-decoupage.md) et celles de
l'étape 1 pour le noyau (pas d'allocation dans un gestionnaire
d'interruption ; travail borné par appel ; `KERNEL` comme seul verrou).
En plus :

- **Bloqué par défaut** : une fonction sans attachement n'a aucune
  entrée de contexte (toute DMA → faute) ; le noyau ne fait jamais de DMA
  lui-même.
- **Pas d'ATS, pas de PASID, pas de mode « scalable »** : traduction de
  second niveau en mode hérité seulement (le plus petit sous-ensemble).
- **ABI stable vue des pilotes** : un pilote ne voit aucun appel
  nouveau ; `memory_physical` rend toujours l'adresse à donner au
  périphérique (identité).

## Décisions

### Domaines : un par fonction, adresses identiques

- Le noyau tient pour chaque fonction attachée une table de second niveau
  qui projette **à l'identique** (IOVA = adresse physique) les pages de la
  `Memory` attachée (dérivée de l'arène, droit `DMA`), en lecture et
  écriture. Raison : `memory_physical` ne change pas, `silex-virtio` ne
  change pas, et l'arène est déjà la seule mémoire que les pilotes
  désignent (N2). **Coût si c'est faux** : un pilote connaît des adresses
  physiques réelles (il les connaît déjà, droit `DMA`) ; pas de défense
  en profondeur par adresses aléatoires — accepté.
- Profondeur de table d'après `SAGAW` du registre de capacités : 3 niveaux
  (39 bits) ou 4 (48 bits) ; QEMU a une propriété `aw-bits` (relue dans
  `hw/i386/intel_iommu.c`), valeur par défaut à relever.
- Les tables sont prises **sur le quota de `devmgr`** (qui attache) : une
  part de 4 Mio coûte au plus 3 pages de tables (feuille 2 Mio, à
  vérifier : grandes pages de second niveau seulement si `SLLPS` le
  permet).

### Interface noyau (écart E1)

| N° (proposé) | Appel | Entrées → sorties | Droits | Erreurs propres |
|---|---|---|---|---|
| 16 | `dma_attach` | racine des périphériques, `bdf: u16`, `mem`, notification de faute, bits → — | `MANAGE` sur la racine ; `DMA` sur `mem` ; `SEND` sur la notification | `NotSupported` (pas d'unité couvrant `bdf`), `Busy` (déjà attachée), `InvalidArgument` (`mem` sans `DMA`) |
| 17 | `dma_detach` | racine, `bdf` → — | `MANAGE` | `BadState` (non attachée) ; travail : invalidation du contexte et de l'IOTLB, **attente de fin** (descripteur d'attente de la file d'invalidation), borné |
| 60 (modifié) | `interrupt_create` | racine des interruptions, cœur, **`bdf` (nouveau ; `0xFFFF_FFFF` = sans demandeur)** → `irq` | `MANAGE` | `NotSupported` (remappage actif et `bdf` absent) |
| 63 (inchangé) | `interrupt_msi_message` | `irq` → adresse, donnée | `MANAGE` | — ; rend le **format remappable** (indice de l'entrée) quand le remappage est actif |

- Numéros 16 et 17 libres dans la famille mémoire (10 à 15 pris,
  référence du manuel). À confirmer avec la table de CE 4.4.
- `dma_attach` exige que `mem` reste vivante tant qu'elle est attachée :
  l'attachement compte comme une projection (N9) ; `object_destroy` de la
  part ne libère rien tant que `dma_detach` n'a pas eu lieu.

### Remappage des interruptions

- Table de remappage de 256 entrées (une par vecteur possible du noyau ;
  QEMU et le matériel en acceptent bien plus) ; l'entrée d'un `Interrupt`
  porte : présent, vecteur (33 à 249, choisi par le noyau), destination
  (identifiant APIC du cœur choisi ; format x2APIC 32 bits si `EIM`, sinon
  `dest << 8` — encodage relu dans `drivers/iommu/intel/irq_remapping.c`
  de Linux), **vérification du demandeur** (`SVT`/`SQ`/`SID` = `bdf`).
- **Format de compatibilité bloqué** : seules les interruptions au
  format remappable passent ; une écriture MSI « à l'ancienne » (vecteur
  16 à 31 compris) est rejetée par l'unité et comptée comme faute.
  C'est ce qui **ferme l'écart consigné** (CE 6.3).
- `x2APIC` avec `EIM` : les cœurs d'identifiant APIC > 255 deviennent
  adressables ; la restriction `NotSupported` de 1.8 est levée quand le
  remappage est actif (bonus, sans scénario dédié : QEMU limite le nombre
  de cœurs de la ligne de commande de `xtask`).
- Invalidation : **file d'invalidation seulement** (`QI`), pour le
  contexte, l'IOTLB et le cache des entrées de remappage ; pas
  d'invalidation par registres. Raison : un seul chemin, et le remappage
  l'exige (Linux n'invalide les entrées de remappage que par
  `qi_flush_iec`, relu ; exigence formelle à vérifier dans la
  spécification VT-d).

### Fautes

- Vecteur noyau 250 (réservé en 1.8, « 250, 253 et 254 réservés »)
  pour l'événement de faute de l'unité. Gestionnaire (règle 1.3 : ni
  verrou ni allocation) : lit les registres d'enregistrement de faute,
  les copie dans un tampon circulaire fixe du cœur, efface, fin
  d'interruption ; le **réveil différé** (1.6) écrit la ligne et signale
  la notification de faute de la fonction (bits donnés à `dma_attach`).
- Ligne : `iommu: fault <bdf> <read|write> <adresse> reason <n>` ; au
  plus 16 lignes par seconde (le reste est compté : `iommu: <n> faults
  suppressed`). Raison : un périphérique hostile ne noie pas la série.
- `devmgr`, réveillé, applique la séquence de 2.4 : `process_kill`,
  `quiesce`, `dma_detach`, relance selon la politique.

### Démarrage et absence d'unité

- Le noyau lit la table ACPI `DMAR` (types : 0 unité matérielle, 1 région
  réservée, 2 ATS racine, 3 affinité, 4 espace de noms, 5 SATC, 6 SIDP —
  relus dans `include/acpi/actbl1.h` de Linux) ; ne prend que les types 0
  et 1 ; une unité `INCLUDE_PCI_ALL` couvre tout le segment 0.
- **Régions réservées (RMRR)** : une fonction qui en a une n'est **jamais
  attachée** (ligne `iommu: <bdf> has reserved memory, not driven`) ;
  aucune fonction pilotée par Silex n'en a sous QEMU (à vérifier).
- Ordre : table de remappage et file d'invalidation prêtes → remappage
  activé → racine de traduction posée (toutes entrées absentes) →
  traduction activée, **avant le lancement d'`init`**. Ligne : `iommu:
  vt-d <n> unit(s), aw <bits>, ir on, qi on`.
- Sans `DMAR` : `iommu: none, DMA unconfined (known limit)` ;
  `dma_attach` → `NotSupported` ; `devmgr` continue comme en 2.4.
  **Politique** : clé `[system] iommu = preferred | required` du manifeste
  des pilotes (défaut `preferred` à cette étape) ; `required` refuse de
  lancer un pilote DMA sans attachement. Raison : stabilité sous QEMU
  sans `intel-iommu` ; `required` sera le défaut sur matériel réel.
- `DMAR` présente mais unité inutilisable (capacités absentes, faute à
  l'activation) : ligne `iommu: unit <n> unusable (<raison>)`, unité
  laissée **désactivée**, comportement « sans unité » pour les fonctions
  qu'elle couvre. Jamais de panique pour une table du micrologiciel.

### QEMU (`xtask`)

- `-machine q35,kernel-irqchip=split` sous KVM (« interrupt remapping
  does not support full kernel irqchip, only split and off are
  supported », wiki QEMU « Features/VT-d », relu), `-device
  intel-iommu,intremap=on` **en premier** des périphériques (même source),
  et `iommu_platform=on,disable-legacy=on` sur chaque `virtio-*-pci`
  (« Virtio devices … by default … bypassing DMA Remapping », même
  source). Pas de `device-iotlb`/`ats` (pas d'ATS).
- `xtask` garde un mode sans IOMMU (`--no-iommu`, scénario `no-iommu`).

### `devmgr` et pilotes

- Lancement (2.3, étape 2 ajoutée) : après la dérivation de la part,
  `dma_attach(racine, bdf, part, notif_contrôle, bit_fonction)` ; avant
  la relance (2.4) : `dma_detach` après `quiesce`, puis `dma_attach` de
  nouveau. `interrupt_create(…, bdf)`.
- `silex-virtio` : `ACCESS_PLATFORM` accepté s'il est offert **et** que
  `info` de la session PCI annonce `iommu: attached` (champ ajouté :
  mineure 1.1 de `silex-proto-pci`) ; offert sans attachement → refus
  (le pilote ne sait pas traduire).

## Interfaces — résumé

- Appels : `dma_attach` (16), `dma_detach` (17), `interrupt_create` (60,
  troisième argument).
- `silex-proto-pci` 1.1 : `info` gagne `iommu: none | attached`.
- `silex-iommu` (crate pure) : `RootTable`, `ContextTable`,
  `SecondLevel` (construction, projection identité, retrait),
  `Irte::encode`, `FaultRecord::decode`, `QiDesc::{context, iotlb, iec,
  wait}` ; testée sur l'hôte contre des encodages de référence.

## Sortie série attendue

```
iommu: vt-d 1 unit(s), aw 48, ir on, qi on
…
devmgr: virtio-blk 00:03.0 started (5 vectors, 4 queues, iommu)
```

`iommu-dma-escape` :

```
virtio-blk: test: DMA outside the part
iommu: fault 00:03.0 write <adresse> reason <n>
devmgr: virtio-blk killed (iommu fault)
devmgr: 00:03.0 quiesced in <t> us
devmgr: virtio-blk restarted (1)
iommu-test: canary intact
```

## Preuves

- **Hôte et Miri** (`silex-iommu`, `basalte-acpi`) : DMAR valide, tronquée,
  portées de périphériques imbriquées, longueurs fausses, types inconnus
  ignorés ; tables : identité exacte sur la part, rien autour (parcours
  complet de la table construite : toute adresse hors part → absente) ;
  retrait ; IRTE : encodage bit à bit contre des valeurs de référence
  (calculées à la main depuis la spécification, citées) ; décodage des
  enregistrements de faute ; fuzzing maison de la DMAR (10⁵ tables
  mutées : aucune panique, aucune unité acceptée avec une base non
  alignée).
- **Modèle** (`basalte-interleave`, TSO) : gestionnaire de faute contre
  réveil différé (aucune faute perdue sous le plafond, aucune ligne
  dupliquée) ; `dma_detach` contre une DMA en cours modélisée (la part
  n'est rendue qu'après le descripteur d'attente).
- **Scénarios QEMU** (KVM avec `kernel-irqchip=split`, et TCG) :

| Scénario | Ce qu'il prouve | Comment une mise en œuvre fausse échoue |
|---|---|---|
| `iommu-boot` (nouveau) | ligne `iommu: vt-d …`, rien d'autre ne change | ligne absente, unité non activée (registre d'état relu par le noyau de test) |
| `iommu-blk` (nouveau) | `blk`, `blk-parallel`, `blk-restart` passent sous IOMMU ; coût publié | toute DMA légitime bloquée → délai ou faute |
| `iommu-dma-escape` (nouveau ; fonctionnalité `test-dma-escape` du pilote : une lecture dont le descripteur de données vise la page qui suit sa part) | faute, pilote tué et relancé ; la page canari (écrite par `devmgr` dans l'arène hors de toute part) est intacte | canari modifié ou pas de faute → `FAILED` |
| `iommu-irq-spoof` (nouveau ; `xtask` écrit `0x0000_0012` en tête d'un secteur, fonctionnalité `test-msi-spoof` : lecture de ce secteur vers l'adresse `0xFEE0_0000`) | interruption au format de compatibilité bloquée ; aucune ligne `unexpected interrupt (vector 18)` | le noyau voit le vecteur 18 → `FAILED` |
| `no-iommu` (nouveau ; sans `intel-iommu`) | ligne de limite, tout fonctionne comme en 2.4 | régression |
| `no-x2apic` (existant, sous IOMMU) | remappage sans `EIM` en xAPIC | destination mal encodée → interruption perdue → délai |

## Tâches

1. `basalte-acpi` : DMAR (types 0 et 1, portées) ; fuzzing.
2. `silex-iommu` : tables de second niveau, contexte, racine ; tests
   d'identité exacte.
3. `silex-iommu` : IRTE, descripteurs de file d'invalidation,
   enregistrements de faute ; tests bit à bit.
4. Noyau : découverte des unités, file d'invalidation, remappage, puis
   traduction (tout bloqué) avant `init` ; lignes `iommu:` ; `iommu-boot`.
5. Noyau : `dma_attach`, `dma_detach` (compte de projection, attente de
   fin), `interrupt_create(…, bdf)`, message au format remappable.
6. Noyau : porte de faute (vecteur 250), tampon par cœur, réveil différé,
   plafond de lignes ; modèles.
7. `devmgr` : attachement au lancement et à la relance, politique
   `iommu` ; `silex-virtio` : `ACCESS_PLATFORM` ; `xtask` : ligne de
   commande QEMU et mode `--no-iommu` ; `iommu-blk`, `no-iommu`.
8. Fonctionnalités `test-dma-escape`, `test-msi-spoof` ; scénarios
   `iommu-dma-escape`, `iommu-irq-spoof` ; mesures (coût sur lecture 4 Kio
   et débit).
9. Manuel (utilisateur : ce que protège l'IOMMU ; administrateur : lignes
   `iommu:`, politique ; développeur : domaines, remappage ; référence :
   appels 16, 17, 60), README, CE 4.6 et 6.3 (lacune fermée), E2 §2 et
   §15 amendées, version 0.13.0.

## Laissé aux jalons suivants

- AMD-Vi (QEMU `amd-iommu` existe) : avec le matériel réel, même ABI.
- ATS, PASID, mode « scalable », mémoire partagée avec le périphérique
  hors arène (domaines non identiques) : non prévus.
- Domaines pour les fonctions non pilotées que le micrologiciel laisse
  actives : elles sont **bloquées** — à surveiller si une console série
  PCI ou un contrôleur USB hérité en dépend (aucun à cette étape).

## À vérifier

- Spécification Intel VT-d (« Intel Virtualization Technology for
  Directed I/O, Architecture Specification », révision 4.x ou 5.0) —
  **non relue**, tout ce qui suit est de mémoire : disposition des
  entrées racine et de contexte (128 bits), `SAGAW`/`SLLPS` dans `CAP_REG`,
  `QI`/`IR`/`EIM` dans `ECAP_REG`, ordre d'activation (`GCMD` : `SIRTP`,
  `IRE`, `QIE`, `SRTP`, `TE`), format remappable du message MSI (bit 4,
  indice en bits 19:5 et bit 2), blocage du format de compatibilité
  (`CFI`), `SVT`/`SQ`/`SID` de l'IRTE, enregistrements de faute, fait que
  le remappage exige la file d'invalidation, traitement des écritures DMA
  vers `0xFEEx_xxxx` comme requêtes d'interruption.
- Valeur par défaut de `aw-bits` du QEMU épinglé ; présence d'`EIM` sous
  KVM `kernel-irqchip=split` (le code de QEMU teste `kvm_irqchip_is_split()
  && !kvm_enable_x2apic()`, relu, sens à lire).
- Absence de RMRR dans la DMAR de QEMU pour les fonctions virtio.
- Coût de l'IOMMU émulée sous QEMU (toute DMA virtio passe par la
  traduction de QEMU) : il peut dépasser l'écart de 10 % visé ; il est
  publié, pas corrigé.
