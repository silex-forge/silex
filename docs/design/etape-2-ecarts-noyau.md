# Étape 2 — ce qu'elle exige du noyau et qui n'existe pas

Statut : **proposition** du 2026-12-09, versée dans le dépôt Silex le
2026-12-11. Comparaison faite contre le noyau tel qu'il était le
2026-12-09 (0.5.x, avant le découpage), aujourd'hui dans le dépôt **Basalte** : la
référence des appels système (`docs/manual/reference.html`, table
extraite : appels 1 à 72), `user/sys/src/lib.rs`, `lib/abi` (`ThreadSpec`,
capacités de départ d'`init` 1 à 7), les plans 1.6, 1.7, 1.8 et la liste
N1–N19 du [README des spécifications](README.md) §7. Tous ces chemins sont
ceux du dépôt Basalte ; chaque écart se règle là-bas. Le tableau de suivi,
avec les attentes des autres projets, est
[`../exigences-entre-projets.md`](../exigences-entre-projets.md).

**Déjà couvert (vérifié, rien à ajouter)** : N1 (`memory_derive` avec
`UC`/`WC`, `AccessDenied` pour `WC` hors périphérique), N2 (arène, droit
`DMA`, `memory_physical` n° 15), N3 (`interrupt_create` n° 60 — cœur 0
seulement aujourd'hui, tout cœur en 1.8 —, `interrupt_msi_message` n° 63),
N4 et N6 (1.6), N7 (`handle_info` n° 3), N8 (`process_grant` n° 21,
`process_kill` qui tue les descendants), N9, N10 (1.7), N12, N14 (1.8),
N18, N19 (1.6). Dérivation d'une `Memory` sans `MANAGE` : `DUPLICATE`
suffit (référence, table des droits) — un pilote peut donc découper sa
part. Ports d'E/S : **non nécessaires** (anti-objectif d'E2 §2 ; virtio
moderne est entièrement en MMIO ; l'ECAM remplace `0xCF8`). MSI (sans
X) : non nécessaire (tous les virtio modernes de QEMU ont MSI-X — à
vérifier, E2 §21). Cohérence DMA : l'arène est en `WB`, la DMA x86 est
cohérente avec les caches : rien à faire.

## Écarts

Gravité : **S** sécurité, **C** correction, **P** performance, **O**
outillage (hors noyau, cité pour ne pas l'oublier).

| N° | Écart | Gravité | Existe ? | Forme la plus petite | Jalon où l'ajouter | Coût si absent |
|---|---|---|---|---|---|---|
| **E1** | **Traduction DMA par fonction et remappage des interruptions (IOMMU)** | S | Non. CE 4.6 « prévue avec le matériel réel » ; plan 1.8 « laissé à plus tard » ; **mais** l'écart « vecteurs 16 à 31 programmés par le détenteur de la racine des périphériques » est consigné « → étape 2, remappage des interruptions de l'IOMMU » (CE 6.3, clôture 1.5 ; plan 1.5 l. 986) et aucun jalon ne le livre | VT-d seul, mode hérité, domaines identité par fonction ; `dma_attach(racine, bdf, mem, notif, bits)` (n° 16), `dma_detach(racine, bdf)` (n° 17) ; `interrupt_create(racine, cœur, bdf)` (3ᵉ argument) ; IRTE avec vérification du demandeur, format de compatibilité bloqué ; file d'invalidation ; porte de faute (vecteur 250, réservé en 1.8) | **2.5 proposé** ([plan](../plans/etape-2/jalon-2.5-iommu.md)) ; c'est du code noyau livré pendant l'étape 2, après 1.8, parce qu'il faut un pilote DMA réel pour le prouver | un pilote compromis lit et écrit toute la mémoire et peut lever les vecteurs 16 à 31 (cadre de pile mal décodé par le noyau) ; la promesse consignée n'est pas tenue |
| **E2** | **Affinité par fil** | P (et C pour la mesure de `msix-routing`) | Non : `process_set_cpus` (N14, 1.8) est par processus ; `ThreadSpec` (`lib/abi`, 64 octets) n'a pas de champ de cœur | `ThreadSpec` version 2 : `cpu_mask: u64` ⊆ masque du processus (0 = celui du processus) ; aucun appel nouveau | **1.8** (le masque par processus et l'ordonnanceur par cœur y sont faits : quelques dizaines de lignes) | E2 §5.3 et §6.5 (« vecteur dirigé vers le processeur du fil ») ne tiennent pas : le fil de file réveillé peut tourner ailleurs → IPI de replanification par requête ; repli décrit en 2.3, coût mesuré |
| **E3** | **Révocation des projections d'une `Memory` dérivée** | S (confidentialité entre clients), C | Non : N9 « révoquer une projection = tuer le processus qui la détient » | `memory_revoke(mem)` (`MANAGE` sur la dérivée, ou sur une ancêtre) : retire toutes les projections de cette `Memory` et de ses dérivées, par pas bornés comme `object_destroy` (`FLAG_REVOKING`, liste de travail), invalidation des TLB (1.8) ; les accès suivants fautent | **Étape 3, jalon 3.1** (premier serveur à plusieurs sessions : `blocksvc`) ; **pas exigé** à l'étape 2 grâce à la partition fixe des parts DMA et à la règle « un client par classe à pilote unique » (2.3, 2.4) | à l'étape 2 : aucun, si les règles de 2.3/2.4 tiennent ; sans elles, un ancien client lirait les données d'un nouveau, voire un anneau |
| **E4** | **Géométrie du tampon GOP pour `init`** | C | Non : `init` reçoit la `Memory` (capacité 4) mais pas largeur, hauteur, pas, format (`FramebufferInfo` reste dans `BootInfo`, invisible en espace utilisateur) | registres de départ d'`init` : `rsi = width | height << 32`, `rdx = stride | format << 32` | **1.7** (ABI de départ d'`init`), sinon 2.2 (≤ 40 lignes) | `init` ne peut pas peindre le premier pixel (2.2) |
| **E5** | **Attente courte sans battement** | P | Partiel : N4 a la résolution du battement (100 Hz en service, 1 kHz au démarrage depuis 0.5.2) | rien à cette étape : les attentes courtes (remise à zéro virtio, FLR) sondent par `thread_yield` + `clock_now` ; recommandation : échéances à la nanoseconde par la minuterie TSC-deadline quand elle existe | étape 6 (répétition des touches, animations) ou au besoin mesuré | sondage actif de quelques ms à la relance d'un pilote ; mesuré en 2.4 |
| **E6** | Genres de capacités du manifeste d'`init` : `boot-image` (pour `devmgr`), `registry:<classes>` (étiquette = masque de classes) | O | Non : 1.7 connaît `acpi`, `device-root`, `dma`, `irq-root`, `framebuffer`, `endpoint:<service>` ; `registry:` est annoncé pour l'étape 3 | deux genres dans `basalte-manifest` ; `registry:` duplique l'`Endpoint` de `devmgr` avec l'étiquette = masque | 1.7 si encore ouvert, sinon 2.1 (`boot-image`) et 2.3 (`registry:`) | `devmgr` ne peut charger aucun pilote ; aucun client ne peut ouvrir le registre |
| **E7** | Sortie « définitive » d'un service (configuration absente : `pci: no MCFG`) | O | Non : 1.7 relance toute sortie non nulle | code 3 = « ne pas relancer » dans la politique de `basalte-manifest` | 1.7 | trois relances inutiles et une ligne `giving up` trompeuse |
| **E8** | Mort **spontanée** d'un processus = mort de ses descendants | S, C | À confirmer : la référence le dit pour `process_kill` (« descendants tués un par unité »), N8 aussi ; rien pour la faute ou `process_exit` | même chemin de démontage pour toute fin de processus | 1.5 (vérification, éventuellement correctif) avant 2.4 | `devmgr` en faute laisse des pilotes vivants qui pilotent encore la DMA (R4) ; parade partielle : `devmgr` relancé arrête toute fonction maître du bus |
| **E9** | Numéro du cœur courant lisible en mode utilisateur | O (preuve) | À confirmer : 1.8 pose `IA32_TSC_AUX` (à vérifier dans son plan) | `rdtscp` → `ecx` = numéro du cœur | 1.8 | le scénario `msix-routing` ne peut pas prouver la direction des vecteurs |
| **E10** | Arène DMA : taille | P | Oui, 16 Mio fixes, « réglable à la construction » (R3) | rien ; budget de l'étape : `virtio-blk` 4 Mio + `virtio-gpu` 10 Mio + 2 × `virtio-input` 64 Kio + page canari (2.5) = 14,13 Mio | — | un écran > 1920 × 1200 ou un pilote de plus (NVMe, xHCI) exigera d'agrandir l'arène, ou des domaines IOMMU non identiques (après E1) |

## Les cinq plus importants

1. **E1** — IOMMU (VT-d : DMA par fonction + remappage des interruptions).
   La seule frontière qui manque entre un pilote et le noyau ; promise à
   l'étape 2 par l'écart consigné, absente de tous les plans.
2. **E8** — mort spontanée = mort des descendants. Une vérification
   d'une heure, dont dépend R4 (aucun périphérique orphelin).
3. **E2** — affinité par fil. Petite, à glisser dans 1.8 pendant qu'il
   est ouvert ; sans elle le modèle « une file, un fil, un cœur, un
   vecteur » d'E2 §6.5 n'est qu'à moitié vrai.
4. **E3** — révocation des projections. Contournée à l'étape 2 par des
   règles de disposition ; indispensable dès qu'un serveur a plusieurs
   clients.
5. **E4** — géométrie du GOP pour `init` : minuscule, mais bloque le
   premier pixel (2.2).

## Recommandation d'ordre pour l'écrivain du noyau

- Pendant 1.7 : E4, E6, E7 (ABI de départ d'`init`, manifeste).
- Pendant 1.8 : E2, E9 ; vérifier E8 et le corriger s'il le faut.
- Après 1.8, au jalon 2.5 : E1.
- Étape 3, jalon 3.1 : E3.
