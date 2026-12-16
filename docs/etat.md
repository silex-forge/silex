# État de la version 0.27.x

Page courte, tenue à jour à chaque version : ce qui marche, où c'est
prouvé, ce qui manque. Le détail est dans le [README](../README.md), le
[manuel](manual/index.html) et le [CHANGELOG](../CHANGELOG.md).

Silex 0.27.x est le **premier bureau, qui lit le disque** : une image
démarrable (clé USB ou QEMU) faite des projets frères aux révisions
ci-dessous, toutes publiées. La 0.27.0 ajoute la lecture du disque NVMe,
**en lecture seule** (Quartz 0.19.1, Ardoise 0.13.0, Basalte 0.8.1).

## Révisions assemblées

| Projet | Version | Révision épinglée | Publication |
|---|---|---|---|
| Basalte (noyau, `init`) | 0.8.1 | `7fc4266` | étiquette `v0.8.1` (celle qu'épinglent Quartz et Ardoise) ; v0.10.1 existe, non adoptée |
| Galet (chargeur) | 0.8.1 | `fe285e5` | étiquette `v0.8.1` |
| Jaspe (bureau, applications) | 0.60.1 | `4b8990a` | étiquette `v0.60.1` ; v0.62.2 existe, non adoptée |
| Quartz (pilotes, inventaire, disque) | 0.19.1 | `6b163d1` | étiquette `v0.19.1` |
| Ardoise (fichiers, ext4) | 0.13.0 | `3b2e652` | étiquette `v0.13.0` ; ses services prennent `quartz-wire` dans le Quartz qu'elle épingle (`aa07c5c`, 0.19.0, protocole identique à la 0.19.1) |

La source est [`systeme/epinglage.toml`](../systeme/epinglage.toml) ; le
`LISEZMOI.md` de chaque clé redit les révisions de son image.

## Ce qui marche

- **Démarrage** : menu graphique de Galet, noyau livré (aucun appel de
  développement), `init` qui lance et relance dix services isolés (pilote
  PS/2, gestionnaire de périphériques, pilote USB xHCI, inventaire, service
  de fichiers, bureau, pilote NVMe, relais de lecture seule, `ext4d`,
  `racine`), chacun avec les seules capacités de son manifeste.
- **Bureau** : panneau, lanceur (touche Silex), Alt-Tab, fenêtres déplacées,
  redimensionnées, agrandies, réduites et fermées à la souris ou au clavier
  seul ; échelle entière sur les écrans denses ; arrêt de la machine par le
  bouton du panneau ou Silex + Maj + Q.
- **Applications**, intégrées au bureau : Notes (écrire, corriger une ligne,
  ouvrir, enregistrer, question avant de perdre un texte), Fichiers
  (parcourir, créer un dossier ou un fichier, ouvrir un `.txt` dans Notes ; renommer et supprimer existent mais ne sont pas joués par les scénarios),
  Matériel (processeur, écran, clavier et pointeur, PCI nommé, ACPI),
  À propos.
- **Entrées** : clavier et souris PS/2 ; clavier et souris USB branchés sur
  les ports du contrôleur. Le bureau dit ce qui manque (« Sans souris »,
  bandeau sans clavier ni souris). Clavier lu en AZERTY.
- **Fichiers** : un dossier personnel servi par `ardoised` sur un volume
  **en mémoire** de 8 Mio. Un enregistrement refusé laisse l'ancien texte.
- **Disque, en lecture seule** : le pilote NVMe de Quartz (livré sans le
  code qui écrit) décrit le contrôleur, l'espace de noms 1 et sa taille, et
  voit la table GPT ; seul le relais de lecture seule peut l'appeler ;
  `ext4d` d'Ardoise n'appelle que ce relais, prend la seule partition
  « système de fichiers Linux », la monte sans jamais rejouer son journal,
  et `racine` en écrit la racine au journal du noyau (douze noms au plus).
  Aucune application ne montre encore ce disque.
- **Écran** : mode natif de la dalle quand le micrologiciel le donne (3840 ×
  2400 au plus, jamais plus petit que le mode du micrologiciel), dit en clair
  sous le menu (« Écran : L × H — raison »), choix manuel du mode dans le menu, mode sûr par Échap,
  rapport d'écran dans l'entrée de diagnostic.

## Ce qui est prouvé, et où

| Fait | Sous QEMU (scénario automatique) | Sur matériel réel (un portable, une seule machine) |
|---|---|---|
| Démarrage jusqu'au bureau | oui (`bureau`) | **vu** (clés 0.14.3 et 0.22.0), en 800 × 600 |
| Lanceur, Notes, frappe au clavier PS/2 | oui (`clavier`) | **vu** (clé 0.14.3) |
| Fichiers : dossier et fichier créés | oui (`fichiers`) | **vu** (clé 0.22.0) |
| Matériel ouvert, liste qui défile | oui (`materiel`) | **vu** (clé 0.22.0) |
| Souris USB | oui (`usb`) | **vu** (clé 0.22.0) |
| Arrêt par le bouton du panneau | oui (`arret`, par le clavier) | **vu** (clé 0.22.0) |
| Mode natif de l'écran, échelles 2 et 3 | oui (passage en 2560 × 1600 ; `grand-ecran` en 3840 × 2160) | **non** : resté en 800 × 600 avec Galet 0.6.0 et avant, cause inconnue ; Galet 0.8.1 pas essayé |
| Ligne « Écran : … » du menu, mode du micrologiciel jamais réduit, plafond de 3840 × 2400 (Galet 0.8) | en partie : la ligne et le plafond par les captures et `grand-ecran` ; le mode gardé parce que plus grand n'est prouvé que par les essais de Galet sur l'hôte | pas essayé |
| Rapport d'écran, choix manuel du mode | oui (`diagnostic`, `mode-choisi`) | pas de résultat rapporté |
| Mode sûr (Échap) | oui (`mode-sur`) | pas essayé |
| Bureau au clavier seul | oui (`clavier-seul`, `usb-clavier`) | pas essayé |
| Notes enregistre, ancien texte gardé, question avant de perdre | oui (`notes`, `notes-plein`, `notes-question`) | pas essayé |
| Pilote ou service de fichiers mort, relancé | oui (`mort`, `fichiers-mort`) | pas essayé |
| Disque NVMe lu en lecture seule : contrôleur, taille, GPT, partition ext4 montée, racine listée ; image du disque identique à l'octet après coup | oui (`disque` : GPT avec une partition ext4 et une partition `silex-essai` vierge, comme le portable) | **non** : pas encore essayé (clé 0.27.0) |
| Machine sans disque NVMe : le bureau démarre | oui (les dix-neuf autres scénarios, `bureau` exige `nvme: no controller`) | — |
| Sans contrôleur PS/2, sans clavier ni souris | oui (`sans-ps2`) | pas essayé |
| Redémarrage, branchement USB à chaud, concentrateur, pavé tactile | non | pas essayé (le pavé tactile n'est pas pris en charge) |

Chaque version est jouée trois fois avant d'être dite prête : vingt
scénarios en 1360 × 768 et en 2560 × 1600 sous KVM, puis sans KVM. En
ligne, la CI rejoue la porte du code, les scénarios sans KVM et la
fabrication de la clé.

Aucune clé postérieure à la 0.22.0 n'a de résultat rapporté sur matériel
réel. Galet transmet depuis sa 0.7.0 le point d'entrée SMBIOS au noyau ;
Basalte 0.8.1, épinglé ici, n'en lit pas le drapeau (il faut Basalte 0.9.0
ou plus) : la machine démarre comme avant et Matériel n'en montre rien.

Ce qui n'est pas prouvé du disque : un vrai contrôleur NVMe (QEMU n'en émule
qu'un, qui ne ment pas), un vrai volume ext4 de système (fonctionnalités
d'un `mke2fs` d'une autre version, grande taille, beaucoup de fichiers), des
secteurs de 4 096 octets (refusés par `ext4d`), un volume mal démonté sur
matériel réel (refusé sous QEMU par les essais d'Ardoise).

## Limites connues

- **Rien ne survit à l'arrêt** : le volume de fichiers est en mémoire ;
  aucun disque n'est écrit. Un service de fichiers tué perd tout.
- Le disque n'est lu que par `ext4d` et ne se voit qu'au journal du noyau
  (lignes `nvme:`, `disk:`, `ext4:`, `racine:`), qui passe à l'écran avant
  le bureau : ni Fichiers ni Matériel ne le montrent. Une seule partition
  Linux est admise (plusieurs : refus) ; NVMe seulement (ni SATA, ni USB),
  espace de noms 1, secteurs de 512 octets. Sans disque NVMe, `ext4d`
  annonce six fois `FAILED no disk` puis abandonne : attendu.
- Notes n'est pas un éditeur à plusieurs lignes ; l'explorateur ne tait pas
  un brouillon `nom.~sfs` laissé par un service mort en plein enregistrement.
- USB : claviers et souris ordinaires sur les ports du contrôleur ; ni
  concentrateur, ni pavé tactile, ni tablette. Pas d'IOMMU.
- Clavier AZERTY seulement ; pas d'heure affichée ; pas de redémarrage
  demandé par le bureau.
- Les applications sont dans le processus du bureau : pas encore un
  processus par application.
- Un seul cœur ordonnancé ; 256 Mio de mémoire au moins.
- Le chargeur n'est pas signé : Secure Boot doit être désactivé.
- Ni comptes, ni shell, ni bibliothèque standard, ni compilateur, ni
  réseau, ni installation d'applications.
- Sur le seul portable essayé, l'écran reste en 800 × 600.

## Prochaine étape : le disque sur le portable, puis l'écriture

D'abord, voir cette lecture sur le portable de l'utilisateur (la notice de
la clé dit quoi filmer). Ensuite : montrer le volume lu dans Fichiers (en
lecture seule) et la ligne du disque dans Matériel sans donner au bureau le
droit de lire le disque ; puis des fichiers qui survivent à l'arrêt,
`ardoised` sur la partition `silex-essai` (type « volume Ardoise »), avec un
pilote qui écrit — jamais sur la partition du système.

## Construire sur une machine neuve

Linux x86_64, `git`, `rustup`, QEMU (`qemu-system-x86_64`) et OVMF,
e2fsprogs (`mke2fs`, `e2fsck` : le disque du scénario `disque`), Python
3.11 ou plus. Les six dépôts côte à côte :

```sh
for p in silex basalte galet jaspe quartz ardoise; do
  git clone https://github.com/silex-forge/$p.git
done
cd silex
outils/freres.sh                                              # copies aux révisions épinglées, dans freres/
cargo fetch --locked --manifest-path freres/galet/Cargo.toml  # dépendances git de Galet (en ligne)
cargo xtask run                                               # construit tout, lance QEMU dans une fenêtre
cargo xtask test                                              # les vingt scénarios (ajouter --tcg sans KVM)
cargo xtask cle --out <dossier>                               # la clé d'essai et son LISEZMOI.md
```

`rustup` installe seul la chaîne de `rust-toolchain.toml` (Rust 1.96.0,
cibles nue et UEFI). Tout le reste se construit hors ligne ; rien n'est
écrit dans les dépôts frères. Sans `/dev/kvm`, l'émulation pure est prise
d'elle-même (plus lente) ; `--tcg` la force.
