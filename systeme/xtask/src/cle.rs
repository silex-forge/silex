//! Clé d'essai : l'arborescence à copier sur une partition FAT pour
//! démarrer le bureau sur une machine réelle, ses sommes SHA-256 et un
//! court mode d'emploi.

use std::fs;
use std::io;
use std::path::Path;

use crate::build::{self, Parts};
use crate::pins;

/// Fichier des sommes, au format de `sha256sum` (`sha256sum -c` le relit).
pub const SUMS: &str = "SHA256SUMS";
/// Mode d'emploi.
pub const README: &str = "LISEZMOI.md";

/// Constantes de ronde de SHA-256 (FIPS 180-4, 4.2.2).
const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// Somme SHA-256 de `data`, en hexadécimal.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for block in message.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (word, bytes) in w.iter_mut().zip(block.chunks_exact(4)) {
            *word = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            (hh, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
        }
        for (state, add) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *state = state.wrapping_add(add);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

/// Le fichier des sommes de `files` (chemin relatif, contenu).
pub fn sums(files: &[(String, &[u8])]) -> String {
    files
        .iter()
        .map(|(path, content)| format!("{}  {path}\n", sha256_hex(content)))
        .collect()
}

/// Le mode d'emploi : ce que porte la clé, ce qu'on doit voir, comment
/// sortir. `version` est celle de Silex, `pins` les révisions des projets.
fn readme(version: &str, pins: &[(&str, &str)], files: &[(String, &[u8])]) -> String {
    let mut text = format!(
        "# Silex {version} — clé d'essai du bureau\n\n\
         Image d'essai. Elle porte le **noyau livré** : aucun appel de développement\n\
         n'y est ouvert (les clés jusqu'à la 0.15.0 portaient un noyau de débogage).\n\
         Elle n'est pas faite pour autre chose qu'un essai. Sur matériel réel, une seule machine a été essayée,\n\
         un portable du commerce. Avec la clé 0.22.0 : le bureau s'affiche, Matériel\n\
         s'ouvre et défile, Fichiers crée un dossier et un fichier, une souris USB\n\
         donne un pointeur, le bouton d'arrêt éteint la machine. Depuis la 0.49.1,\n\
         l'écran y prend sa résolution native (essai du 25 décembre 2026).\n\
         Pas essayés sur matériel réel : le redémarrage, le bureau au clavier seul,\n\
         le mode sûr, un périphérique USB branché après le démarrage. Aucune autre\n\
         machine n'a été essayée. Le 24 décembre 2026, une clé 0.48.0 aux briques\n\
         les plus récentes y a donné le bureau, le clavier et la souris, le Wi-Fi\n\
         jusqu'à l'adresse, le Moniteur et un réseau gardé sur la partition\n\
         d'essai. Sans résultat rapporté : le rapport d'écran, le choix du mode\n\
         dans le menu, le chiffrement des fichiers, et tout ce qu'apportent les\n\
         clés 0.50 et suivantes, celle-ci comprise.\n\n\
         ## Ce que la 0.63.0 change : Terminal a ses commandes de fichiers\n\n\
         Dans « Terminal » : `ls`, `cat`, `cp`, `mv`, `rm`, `mkdir`, `rmdir`, `touch`,\n\
         `head`, `tail`, `wc`, `stat`, `clear` ; `help` les liste. `rm` supprime tout\n\
         de suite, sans corbeille ni question. Pas encore : `-r`, ni remplacer un\n\
         fichier par `cp` ou `mv` ; un chemin qui passe par `..` est refusé par `cp`,\n\
         `mv`, `rm`, `rmdir` et `touch`. Pas encore essayé sur matériel réel.\n\n\
         ## Ce que la 0.52.0 change : le noyau tient l'heure, à vérifier d'abord\n\n\
         Le noyau rend la main aux programmes à l'heure qu'ils demandent, et non\n\
         plus à son battement de 10 ms. **Ce mode n'a jamais tourné hors de QEMU.**\n\
         Il le choisit au démarrage, cœur par cœur, et garde l'ancien battement\n\
         sur un cœur qui n'offre pas ce qu'il faut. Dans le film du démarrage,\n\
         juste après `smp: <N> cpus online`, une seule ligne le dit :\n\n\
         - `timer: fine deadlines: yes` : tous les cœurs ont le nouveau mode ;\n\
         - `timer: fine deadlines: no on <n> of <N> cpus (no ARAT: <a>, TSC not\n\
         \x20 invariant: <b>, one-shot timer not proved: <c>, still checking: <d>)` :\n\
         \x20 `<n>` cœurs gardent le battement, les autres ont le nouveau mode. Les\n\
         \x20 quatre nombres disent combien pour chaque raison, pas quels cœurs. Rien\n\
         \x20 n'est à faire : ces cœurs-là marchent comme avant ;\n\
         - `timer: cpu <i> silent after <k> wake-ups`, à tout moment : la minuterie\n\
         \x20 du cœur `<i>` ne répond plus. **À rapporter.**\n\n\
         Photographier cette ligne, même si tout va bien. Si l'écran se fige, si\n\
         l'horloge saute ou si le bureau avance par à-coups : éteindre par le\n\
         bouton d'alimentation, et le rapporter. **Ne revenez pas à une clé\n\
         de la 0.45.1 à la 0.52.0 si vos fichiers ont une phrase secrète** : montrée\n\
         par « Afficher », elle y reste à l'écran quand on passe ailleurs, et\n\
         devant la fenêtre de déverrouillage Silex + L ne la masque pas (depuis\n\
         la 0.50.1).\n\n\
         ## Ce que la 0.51.0 change : la carte graphique peut dessiner\n\n\
         « Réglages › Apparence › Dessin par la carte graphique » donne une ombre\n\
         aux fenêtres, sous QEMU avec une carte virtio-gpu qui parle Venus. Sur\n\
         une machine réelle, aucune carte n'est encore gérée : le réglage est\n\
         grisé (caché au niveau novice) et le bureau est celui d'avant. Une\n\
         fenêtre demande votre phrase sans raison ? Silex + L d'abord, puis\n\
         tapez-la seulement dans l'écran qui la demande.\n\
         Il faut 496 Mio de mémoire, 624 pour un shell, 672 pour que la carte\n\
         puisse dessiner.\n\n\
         ## Ce que la 0.50 change : Terminal défile et se règle\n\n\
         « Terminal » a une barre de défilement et suit la molette, trois lignes\n\
         par cran ; la molette sert aussi dans les autres fenêtres. « Réglages ›\n\
         Clavier et souris » règle vitesse, accélération, sens et lignes du\n\
         défilement, main gauche et double-clic. Une nouvelle échelle demande à\n\
         être gardée, sinon l'ancienne revient après dix secondes. « Réglages ›\n\
         Terminal » règle la taille du texte, les couleurs et le curseur ;\n\
         « Réglages › Général » choisit entre novice, intermédiaire et expert. Le\n\
         « ? » de la barre de titre, ou Silex + H, ouvre l'aide. « Verrouiller\n\
         maintenant », ou Silex + L à tout moment, arrête la commande en cours dans Terminal et efface la\n\
         fenêtre ; un shell neuf vient avec la phrase si le sien vivait encore.\n\n\
         ## Ce que la 0.49.0 change : Terminal lance un shell\n\n\
         « Terminal », au lanceur, ouvre `nacre`, un shell compatible bash :\n\
         commandes intégrées, scripts et tubes entre elles, aucun programme\n\
         externe. Il lit et remplace les fichiers partagés sans\n\
         rien demander. Il faut de la mémoire (voir plus haut) ; sans shell, la fenêtre montre\n\
         le journal et dit pourquoi. Ses licences, à la racine de\n\
         cette clé : `LICENCE.nacre.txt` (nacre et brush) et `LICENCES-TIERCES.txt`\n\
         (les bibliothèques qu'il lie). Rien n'a été essayé sur matériel réel.\n\n\
         ## Ce que la 0.42.0 change : chaque pilote sa classe, le Wi-Fi son entrée\n\n\
         Quartz 0.34.0 : le gestionnaire de périphériques ne confie plus un\n\
         contrôleur par un masque de classe de base mais par sa **classe PCI\n\
         exacte** (USB 0c.03.30, NVMe 01.08.02, Ethernet 02.00.00, réseau « autre »\n\
         02.80.00, affichage 03.80.00). Dans le film, ses lignes disent\n\
         `devmgr: <adresse> given to class <classe>` (et non plus `given to mask`) ;\n\
         le pilote Wi-Fi ne reçoit que la classe 02.80.00, jamais une carte\n\
         filaire. L'inventaire (Matériel) ne tient plus aucune racine du matériel :\n\
         s'il écrit `inventory: no registry capability`, la liste du matériel est\n\
         vide, à noter. Le pilote Wi-Fi ne lit plus l'image entière mais la seule\n\
         entrée de son micrologiciel : `wifi: firmware file, <N> bytes` (ou\n\
         `wifi: no firmware in the boot image` si la clé n'en porte pas). Jaspe\n\
         0.68.0 : Fichiers copie, coupe et colle (Ctrl + C, X, V). **Rien de\n\
         cela n'a été essayé sur une vraie carte Wi-Fi** ni sur matériel réel ;\n\
         tout est prouvé sous QEMU, sans carte Wi-Fi.\n\n\
         ## Cette clé : des fichiers qui restent\n\n\
         Pour la première fois, Silex écrit sur le disque NVMe de la machine —\n\
         **seulement dans la partition d'essai `silex-essai`** : celle de type\n\
         « Silex — essai » `8E0FB31F-03CD-42C8-B7E6-420B8F9DD880` et\n\
         d'identifiant unique `270F876C-8DDC-4754-B653-9728C30EC9F6`, présente\n\
         une fois exactement. Le pilote NVMe sait écrire, mais un seul\n\
         processus lui fait écrire : le relais d'écriture de Quartz, qui ne\n\
         sert que cette partition et refuse tout ce qui en sort. Le service de\n\
         fichiers d'Ardoise n'appelle que ce relais. Partition vierge (sans\n\
         signature reconnue, même pleine des restes d'une ancienne zone\n\
         d'échange vidée par `wipefs`) : formatée ; volume Ardoise : monté ;\n\
         toute autre chose : refusée sans une écriture, et le bureau prend un\n\
         volume en mémoire. Chaque changement (enregistrer, créer, renommer,\n\
         supprimer) est validé sur le disque avant d'être dit réussi ; l'arrêt\n\
         valide encore une fois avant d'éteindre. La partition Linux (le\n\
         système habituel) reste lue **en lecture seule**, comme avec la clé\n\
         0.27 : son service ne peut appeler que le relais qui ne sait que lire.\n\
         Tout cela est prouvé sous QEMU seulement.\n\n\
         **Avant** : arrêter proprement le système habituel (pas de mise en veille\n\
         prolongée) : un volume dont le journal ext4 est à rejouer est refusé.\n\n\
         **L'essai : créer un fichier, éteindre, redémarrer, le retrouver.**\n\n\
         1. Démarrer sur la clé et **filmer l'écran avec un téléphone**, du menu\n\
         \x20  jusqu'au bureau : le noyau écrit ses lignes à l'écran juste avant le\n\
         \x20  bureau, elles passent vite (liste plus bas).\n\
         2. Ouvrir Fichiers (touche Silex, deux fois flèche droite, Entrée). La\n\
         \x20  ligne du bas doit finir par « Partition d'essai « silex-essai » :\n\
         \x20  les fichiers restent après l'arrêt. » **La photographier.** Si elle\n\
         \x20  dit « Pas de partition d'essai utilisable : volume en mémoire… »,\n\
         \x20  la photographier aussi : le film dit pourquoi.\n\
         3. Ouvrir Notes (touche Silex, Entrée), écrire une ligne, Entrée, puis\n\
         \x20  Ctrl + S, le nom `essai.txt`, Entrée. Photographier.\n\
         4. Éteindre par le bouton d'arrêt du panneau (ou Silex + Maj + Q).\n\
         5. Redémarrer sur la clé, en filmant de nouveau.\n\
         6. Ouvrir Fichiers : `essai.txt` doit y être ; Entrée sur lui le rouvre\n\
         \x20  dans Notes avec la ligne écrite. **Photographier Fichiers et Notes.**\n\n\
         **Ce qu'on doit voir dans le film.** Arrêter la vidéo sur les lignes\n\
         qui commencent par `nvme:`, `partition:`, `fs:`, `disk:`, `ext4:` et\n\
         `racine:` et les **photographier**. Certaines peuvent s'écrire quand le\n\
         bureau a déjà pris l'écran : la ligne de Fichiers dit alors le\n\
         résultat. On doit y lire :\n\n\
         - `nvme: controller at …, <modèle>` : le contrôleur trouvé ;\n\
         - `nvme: <N> blocks of 512 bytes, <taille> MiB, writable` : l'espace\n\
         \x20 de noms et sa taille ;\n\
         - `nvme: block 0 read, boot signature present`, puis\n\
         \x20 `nvme: GPT header present` : la table GPT ;\n\
         - `partition: <N> blocks of 512 bytes from block <M>, granted for writing` :\n\
         \x20 le relais d'écriture a trouvé la partition d'essai (1 Gio : 2097152\n\
         \x20 blocs) ;\n\
         - `fs: partition of <taille> KiB granted for writing`, puis\n\
         \x20 `fs: blank partition formatted, generation 1` au premier démarrage,\n\
         \x20 `fs: Ardoise volume mounted, generation <n>` aux suivants ;\n\
         - `disk: <N> blocks of 512 bytes, read-only, 4 clients at most` :\n\
         \x20 le relais de lecture seule ;\n\
         - `ext4: ext4 volume of … KiB, blocks of …, checksums verified`,\n\
         \x20 puis `ext4: serving, read-only` : la partition Linux, montée en\n\
         \x20 lecture seule ;\n\
         - `racine: entry <nom> <genre>` pour les douze premiers noms de la\n\
         \x20 racine (`bin`, `boot`, `etc`, `home`…), puis\n\
         \x20 `racine: root: <n> entries, <m> shown`.\n\n\
         À la place, une de ces lignes peut s'écrire ; la noter telle quelle :\n\
         `nvme: no controller, serving no disk`,\n\
         `nvme: controller at … refused (…)`,\n\
         `partition: nothing granted, …` (la raison suit),\n\
         `fs: partition holds <nom>` puis\n\
         `fs: FAILED foreign partition refused, nothing written` (une signature\n\
         reconnue dans la partition d'essai : rien n'y est écrit),\n\
         `fs: FAILED damaged Ardoise volume refused, never reformatted`,\n\
         `fs: FAILED disk not durable, not formatted`,\n\
         `ext4: FAILED journal needs recovery, volume refused` (système mal\n\
         arrêté), `ext4: FAILED several Linux partitions, none chosen`,\n\
         `ext4: FAILED unsupported feature, volume refused`,\n\
         `ext4: FAILED sector size not supported` (secteurs de 4 096 octets),\n\
         `racine: no root listed: …`. Le bureau démarre dans tous ces cas.\n\n\
         ## Si l'écran reste en 800 × 600\n\n\
         Galet 0.11.2 (0.49.1) garde jusqu'au bureau le mode choisi au menu, vu\n\
         sur une machine réelle. Sur une autre où l'écran resterait petit : deux\n\
         démarrages, quelques photos.\n\n\
         **Premier démarrage : le rapport d'écran.**\n\n\
         1. Au menu « Silex — démarrage », **ne pas appuyer sur Échap**. Flèche\n\
         \x20  bas : le compte à rebours s'arrête et la dernière entrée, « Silex —\n\
         \x20  diagnostic », est choisie. En bas de l'écran,\n\
         \x20  une ligne commence par « Écran : » et dit le mode pris et pourquoi\n\
         \x20  (par exemple `Écran : 800 × 600 — mode du micrologiciel, gardé : rien\n\
         \x20  de plus grand n'est offert`). **Photographier le menu avec cette\n\
         \x20  ligne « Écran : … »**, lisible.\n\
         2. Entrée sur « Silex — diagnostic ». L'écran est vidé, des lignes `boot: screen: …`, `boot: gop …`,\n\
         \x20  `boot: mode: …`, `boot: menu: …` s'écrivent, et le chargeur s'arrête\n\
         \x20  sur `boot: screen report above; press a key to go on (goes on alone\n\
         \x20  after 30 s)`. **Photographier l'écran entier de « Silex —\n\
         \x20  diagnostic »**, net, toutes les lignes lisibles jusqu'au bord droit,\n\
         \x20  de la première à cette dernière (deux photos plutôt qu'une floue).\n\
         \x20  Il repart seul après trente secondes : si la photo est manquée,\n\
         \x20  redémarrer et recommencer.\n\
         3. Une touche (Espace) : Silex démarre jusqu'au bureau. Ouvrir Matériel\n\
         \x20  (touche Silex, trois fois flèche droite, Entrée) et noter la ligne de\n\
         \x20  l'écran. Éteindre par le bouton d'arrêt.\n\n\
         Ces lignes disent combien de sorties graphiques le micrologiciel publie\n\
         (`gop: N handles, using #k`), pour chacune ses modes, le plus grand, celui\n\
         que le chargeur retient, **toutes les tailles offertes** (`gop #k: sizes:\n\
         …`, avec la raison de celles qu'il n'emploie pas, comme `over\n\
         3840x2400`), ce que dit l'écran de sa taille (`edid active …, discovered\n\
         …`), le mode demandé, la réponse du micrologiciel et le mode où il avait\n\
         mis l'écran (`mode: asked …, SetMode ok|refused (status …), now …,\n\
         firmware started in …`). Une ligne `boot: gop: nothing above … is\n\
         offered: look at the firmware setup` dit que le micrologiciel n'offre que\n\
         de petits modes : le chargeur n'y peut rien, c'est un réglage de la\n\
         machine (démarrage hérité, « CSM ») qu'il faut alors regarder.\n\n\
         **Second démarrage : choisir le mode à la main.**\n\n\
         1. Au menu, appuyer sur **flèche droite**. L'écran change de mode, le\n\
         \x20  menu est redessiné et la ligne du bas dit lequel : `Écran : 640 × 480\n\
         \x20  — choisi à la main (2 sur 14)`. Chaque appui passe au mode suivant,\n\
         \x20  flèche gauche revient au précédent.\n\
         2. Faire défiler tous les modes en notant les tailles annoncées (le\n\
         \x20  second nombre dit combien il y en a). S'arrêter sur la plus grande,\n\
         \x20  ou sur celle de la dalle si elle y est. **Photographier le menu avec\n\
         \x20  sa ligne « Écran : … ».**\n\
         3. Entrée sur la première entrée : Silex démarre dans ce mode.\n\
         \x20  Photographier le bureau, puis éteindre par le bouton d'arrêt.\n\n\
         À noter aussi : si la flèche droite ne change rien, si la ligne\n\
         « Écran : … » n'apparaît pas, si elle dit `aucun autre mode à proposer`\n\
         ou qu'un mode est refusé (`le micrologiciel a refusé …`). Les tailles\n\
         proposées vont de 640 × 400 à 3840 × 2400 : une dalle plus grande n'y\n\
         est pas, et le rapport d'écran le dit (`over 3840x2400`).\n\n\
         **Si l'écran devient noir ou illisible** après une flèche : flèche gauche\n\
         revient au mode d'avant ; sinon **Échap puis Entrée**, à l'aveugle : c'est\n\
         le mode sûr, Silex démarre dans le mode du micrologiciel (800 × 600 sur\n\
         le portable essayé).\n\n\
         ## Préparer la clé\n\n\
         Copier le contenu de ce dossier à la racine d'une partition FAT32 (table GPT\n\
         ou MBR) : les dossiers `EFI` et `silex` doivent être à la racine. Démarrer la\n\
         machine sur la clé par son menu de démarrage UEFI, Secure Boot désactivé.\n\
         Sur les disques de la machine, seule la partition d'essai `silex-essai`\n\
         peut être écrite (voir plus haut) ; sur la clé, seul le fichier\n\
         `silex/dmesg.log`.\n\n\
         ## Ce qu'on doit voir\n\n\
         1. Le menu « Silex — démarrage » (Galet) : Entrée, ou attendre la fin du\n\
         \x20  compte à rebours. Le chargeur cherche avant son menu\n\
         \x20  la résolution native de l'écran (lue dans son EDID ; sinon le plus\n\
         \x20  grand mode offert, 3840 × 2400 au plus ; jamais un mode plus petit\n\
         \x20  que celui où le micrologiciel a mis l'écran), sur toutes les sorties\n\
         \x20  graphiques que le micrologiciel publie : l'écran peut clignoter, et\n\
         \x20  le menu comme le bureau sont alors dessinés agrandis deux ou trois\n\
         \x20  fois sur un écran dense. Autour du menu : « Galet · Amorceur » et sa\n\
         \x20  version en haut ; en bas la ligne « Écran : … », qui dit le mode pris\n\
         \x20  et pourquoi (la noter), puis l'aide des touches. Flèches gauche et\n\
         \x20  droite : un autre mode (voir plus haut).\n\
         \x20  **Mode sûr : si l'écran devient noir ou illisible à ce moment,\n\
         \x20  appuyer sur Échap, puis Entrée** (faisable à l'aveugle) : le\n\
         \x20  chargeur remet le mode du micrologiciel, affiche son menu texte, et\n\
         \x20  Silex démarre dans ce mode.\n\
         2. Un fond sombre avec un bandeau ambre en bas : « Silex démarre : recherche\n\
         \x20  du clavier et de la souris… » (quelques secondes au plus).\n\
         3. Le bureau : panneau à gauche (logo rouge en haut, bouton d'arrêt en bas),\n\
         \x20  fond sombre à cercles, une fenêtre « À propos »\n\
         \x20  ouverte, pointeur au milieu de l'écran. Le bandeau a disparu si le\n\
         \x20  pilote du clavier et de la souris répond.\n\n\
         À essayer : la touche Silex (Super, ou « Windows ») ouvre le lanceur, les\n\
         flèches choisissent, Entrée lance (Notes, À propos, Fichiers, Matériel), Échap\n\
         referme ; on peut\n\
         écrire dans Notes et y enregistrer (Ctrl + S, un nom comme `essai.txt`,\n\
         Entrée ; le fichier paraît dans Fichiers, où Entrée le rouvre). Notes\n\
         demande avant de perdre un texte modifié, à la fermeture comme à\n\
         l'arrêt (Tab et Entrée pour répondre ; l'arrêt se redemande ensuite) ;\n\
         « Pas enregistré. Plus de place. » : le fichier garde son ancien\n\
         contenu ; Alt-Tab change de fenêtre ; la souris déplace une\n\
         fenêtre par sa barre de titre et la ferme par sa croix.\n\n\
         **Fichiers** : flèches et Entrée pour ouvrir un dossier ou lire un fichier,\n\
         Retour arrière pour remonter, Ctrl + Maj + N puis un nom et Entrée pour créer\n\
         un dossier, Ctrl + N pour un fichier, Suppr, puis Tab et Entrée, pour\n\
         supprimer (la question s'ouvre sur « Annuler »). Le\n\
         dossier personnel vit sur la partition d'essai quand elle est prise, et\n\
         ce qu'on y crée survit à l'arrêt ; sinon en mémoire, et rien n'en\n\
         survit : la ligne du bas le dit. Fichiers ne montre pas la partition\n\
         Linux (seules les lignes `racine:` le font).\n\n\
         **Matériel** : ce que Silex a reconnu de la machine (processeur, écran,\n\
         clavier et pointeur avec leur pilote, périphériques PCI, tables ACPI).\n\
         Sur une machine réelle, **photographier cette fenêtre** (Fin fait défiler\n\
         la liste) : c'est le relevé le plus utile. Les périphériques PCI y sont\n\
         nommés quand ils sont connus ; mémoire, disques, USB et micrologiciel\n\
         disent « Non disponible ».\n\n\
         ## Sans souris : tout au clavier\n\n\
         La touche Silex **tenue**, sur la fenêtre qui a le clavier :\n\n\
         - flèches : la déplacer, de 32 points par appui ;\n\
         - Maj + flèches : la redimensionner par son coin bas droit ;\n\
         - Entrée : l'agrandir, ou lui rendre sa taille ;\n\
         - R : la réduire dans le panneau (Alt-Tab la ramène) ;\n\
         - Q : la fermer ;\n\
         - Maj + Q : éteindre la machine, après confirmation, comme le bouton du panneau.\n\n\
         Les lettres sont celles d'un clavier AZERTY, que le bureau suppose. Une\n\
         touche tenue se répète (après une demi-seconde) mais n'active aucun\n\
         bouton et ne supprime rien dans une liste ; Suppr tenue efface\n\
         plusieurs caractères dans un champ, et Terminal reçoit toute répétition.\n\
         Relâcher la touche Silex\n\
         après un de ces accords n'ouvre pas le lanceur. Les touches mortes « ^ »\n\
         et « ¨ » composent leur lettre dans Notes.\n\n\
         ## Si un bandeau ambre reste en bas de l'écran\n\n\
         - « Ni clavier ni souris reconnus (PS/2, USB) » : aucun des deux pilotes\n\
         \x20 n'a rien trouvé. Le bureau est affiché\n\
         \x20 mais ne peut pas être piloté ; le panneau dit « Sans clavier » et « Sans\n\
         \x20 souris ». Brancher un clavier ou une souris USB directement sur la\n\
         \x20 machine (pas derrière un concentrateur) peut suffire.\n\
         - « Clavier ou souris de nouveau en service » : il n'y en avait plus, l'un\n\
         \x20 est revenu (branché après coup, ou pilote relancé).\n\
         - « Écran de … : le bureau n'en occupe que … » : écran plus grand que\n\
         \x20 3840 × 2160.\n\n\
         Dans tous les cas, noter le texte exact du bandeau.\n\n\
         Sans souris (le pavé tactile de beaucoup de portables n'est pas encore pris\n\
         en charge ; une souris USB branchée directement sur la machine l'est, vu\n\
         sur un portable), le panneau dit « Sans souris » au-dessus du bouton d'arrêt\n\
         et le pointeur n'est pas dessiné. Le bureau se pilote au clavier : voir\n\
         « Sans souris » plus haut. Noter ce que dit le panneau.\n\n\
         Si un clavier ou une souris USB ne répond pas, les lignes `xhci:` disent ce\n\
         que le pilote a trouvé : `xhci: controller at …`, `xhci: port N: keyboard`,\n\
         `xhci: no controller, serving no device`, `xhci: interrupt silent, polling\n\
         instead`, `xhci: … refused`. Les photographier (entrée « diagnostic »).\n\n\
         ## Si les lignes du noyau restent à l'écran sans bureau\n\n\
         Vu sur un portable avec la clé 0.14.2 : le noyau écrit ses lignes\n\
         jusqu'à `bureau: FAILED no screen` puis `kernel: init exited`, parce que\n\
         le micrologiciel range l'image de l'écran dans de la mémoire qu'il\n\
         réserve et que le noyau refusait de la confier au bureau\n\
         (`framebuffer: none (not derivable, AccessDenied)`). Depuis la 0.14.3 le\n\
         noyau l'accepte, elle seule, et le bureau est apparu sur ce portable. Si\n\
         le bureau n'apparaît pas sur une autre machine,\n\
         **photographier l'écran entier** ; les lignes utiles commencent par\n\
         `framebuffer:`, `devices:` (dont `devices: screen …` et `devices: MCFG\n\
         ECAM …`), `ps2:`, `xhci:` et `bureau:`. Une ligne `framebuffer: none (not\n\
         derivable, inside a … region)` dit dans quel genre de mémoire le\n\
         micrologiciel a rangé l'écran. La machine reste alors arrêtée sur ces\n\
         lignes, sans redémarrer d'elle-même.\n\n\
         ## Si l'écran reste noir ou figé\n\n\
         Choisir de préférence la dernière entrée du menu, « Silex — diagnostic » :\n\
         le chargeur y écrit son rapport d'écran, attend une touche (trente\n\
         secondes au plus), puis écrit une ligne `boot: cpu: …`. **Photographier\n\
         l'écran entier**, lignes et coin bas droit compris.\n\n\
         Après la ligne `boot: leaving the firmware, starting the kernel`, chaque\n\
         étape franchie laisse un **pavé de couleur en bas à droite de l'écran**,\n\
         de gauche à droite. Le dernier pavé dit où le démarrage s'est arrêté :\n\n\
         1. blanc : le chargeur a écrit sa dernière ligne (aucun pavé : il n'arrive\n\
         \x20  pas à écrire dans le tampon d'image de cette machine) ;\n\
         2. jaune : il a lu l'heure ;\n\
         3. orange : le micrologiciel a passé la main ;\n\
         4. rouge : la carte mémoire et le contrat de démarrage sont écrits ;\n\
         5. magenta : les tables de pages du noyau sont chargées — s'il est le\n\
         \x20  dernier, le noyau n'a pas été atteint, ou s'est arrêté d'entrée ;\n\
         6. cyan : le noyau est entré ;\n\
         7. vert : ses tables sont en place — s'il est le dernier, le noyau tourne\n\
         \x20  mais n'ouvre pas l'écran ;\n\
         8. bleu (diagnostic seulement), sans texte du noyau au-dessus : le noyau a\n\
         \x20  ouvert l'écran et y écrit sans que rien n'arrive.\n\n\
         **Si le dernier pavé est le jaune** (ce qui a été vu sur un portable avec\n\
         une clé plus ancienne, la 0.14.1) : regarder la **rangée de petits pavés juste\n\
         au-dessus**. Le chargeur y marque chaque appel au micrologiciel pendant\n\
         qu'il le quitte, quatre cases par tentative, de gauche à droite :\n\n\
         - blanc : il demande la carte mémoire ;\n\
         - bleu : il l'a reçue (magenta à la place : le micrologiciel a rendu une\n\
         \x20 erreur) ;\n\
         - jaune : il demande au micrologiciel de passer la main ;\n\
         - rouge : le micrologiciel a refusé ; une nouvelle tentative commence à\n\
         \x20 droite (quatre au plus, puis un bandeau rouge en haut de l'écran).\n\n\
         Dernière case blanche : le micrologiciel n'est pas revenu de la lecture de\n\
         la carte. Dernière case jaune : il n'est pas revenu de la demande de\n\
         sortie. Noter combien de cases sont visibles et la couleur de la dernière.\n\n\
         Depuis la 0.14.2 le chargeur n'alloue plus de mémoire d'un type propre à\n\
         lui, et le même portable passe cette étape.\n\
         Avec le bureau, l'entrée de diagnostic ne redémarre pas la machine\n\
         d'elle-même.\n\n\
         ## Si un autre système lancé depuis le menu ne démarre pas\n\n\
         Le chargeur écrit `boot: error: cannot start …`, puis `boot: <appel> status\n\
         <code>` et `boot: path <chemin>`, et attend une touche. Photographier ces\n\
         trois lignes. Si l'écran se fige sans ces lignes, le noter : l'autre\n\
         système a été lancé et s'est arrêté de lui-même.\n\n\
         Noter la dernière chose vue (menu, fond sombre avec bandeau, bureau partiel).\n\
         Redémarrer ensuite sur la clé **sans couper l'alimentation** quand c'est\n\
         possible (Ctrl-Alt-Suppr ne répond pas : bouton de redémarrage, sinon arrêt\n\
         puis démarrage) : Galet retrouve le journal du noyau précédent et l'écrit\n\
         dans `silex/dmesg.log` sur la clé. Rapporter ce fichier.\n\n\
         ## Sortir\n\n\
         Le bouton d'arrêt, en bas du panneau, ou Silex + Maj + Q (la touche Q d'un\n\
         clavier AZERTY) demande confirmation : « Annuler » est choisi\n\
         d'avance, Tab puis Entrée, ou un clic sur « Éteindre », éteint la machine.\n\
         Si Notes porte un texte modifié, elle pose ensuite sa question, et l'arrêt\n\
         se redemande après la réponse. Le bouton\n\
         a éteint le seul portable essayé, avec la clé 0.22.0 ; la confirmation et\n\
         l'accord au clavier n'ont été vus que dans une machine virtuelle. Si un bandeau ambre répond « Cette\n\
         machine ne s'éteint pas à la demande », ou si rien ne se passe :\n\
         maintenir le bouton\n\
         d'alimentation jusqu'à l'extinction, et noter ce qui s'est passé. Retirer la clé pour retrouver le système\n\
         habituel.\n\n\
         ## Contenu\n\n"
    );
    for (path, content) in files {
        text.push_str(&format!("- `{path}` : {} octets\n", content.len()));
    }
    text.push_str(&format!(
        "\nSommes dans `{SUMS}` (`sha256sum -c {SUMS}` depuis ce dossier).\n\nRévisions assemblées :\n\n"
    ));
    for (name, rev) in pins {
        text.push_str(&format!("- {name} `{rev}`\n"));
    }
    text
}

/// Écrit la clé dans `dir` : les fichiers de l'ESP, leurs sommes et le mode
/// d'emploi. Rien d'autre n'est touché dans `dir` (ce peut être la racine
/// d'une clé déjà montée) ; les fichiers de même nom sont remplacés.
///
/// `secrets` est le dossier de travail où les secrets d'essai sont tirés
/// (`build::work_dir()`, voir [`crate::secrets`]).
pub fn write(dir: &Path, parts: &Parts, version: &str, secrets: &Path) -> io::Result<()> {
    let lot = lot(parts, version);
    build::refuse_test_builds(&lot)?;
    refuse_carriers(&lot, secrets)?;
    update(dir, &lot, &mut |_| Ok(()))?;
    // Une clé qui portait un micrologiciel et n'en porte plus : sa licence
    // et le texte qui le disait passent au secours, sans quoi ils
    // mentiraient.
    for name in [build::LICENCE_FILE, build::FIRMWARE_NOTE_FILE] {
        let current = dir.join(name);
        if current.exists() && !lot.iter().any(|(path, _)| path == name) {
            shift(&current, &dir.join(BACKUP).join(name))?;
        }
    }
    Ok(())
}

/// Aucun secret d'essai sur la clé publiée, refusé avant toute écriture :
/// phrase et clé de secours du chiffrement des scénarios (en texte, brute
/// ou en UTF-16), réseau enregistré (`ssid=`), et le mot de passe Wi-Fi
/// d'essai quand l'environnement le donne ([`crate::secrets::WIFI_SECRET_VAR`]).
/// Trois cas pour le chiffrement ([`crate::secrets::search`]) : aucun
/// secret ni trace dans l'arbre, rien à chercher (dit) ; secrets présents,
/// cherchés ; trace sans ses secrets, refusé.
fn refuse_carriers(lot: &[(String, Vec<u8>)], secrets: &Path) -> io::Result<()> {
    use crate::secrets::{Search, WIFI_SECRET_VAR, search, wifi_carrier};
    match search(secrets, lot).map_err(io::Error::other)? {
        Search::Carrier(path) => {
            return Err(io::Error::other(format!(
                "{path} porte un secret d'essai du chiffrement : pas de clé"
            )));
        }
        Search::NothingDrawn => {
            eprintln!("aucun secret d'essai dans cet arbre : rien à chercher");
        }
        Search::Clean => {}
    }
    let wifi = std::env::var_os(WIFI_SECRET_VAR);
    let wifi = wifi.as_ref().map(|s| s.as_encoded_bytes());
    if wifi.is_none_or(<[u8]>::is_empty) {
        eprintln!(
            "mot de passe Wi-Fi d'essai non donné ({WIFI_SECRET_VAR}) : seul « ssid= » est cherché"
        );
    }
    match wifi_carrier(lot, wifi) {
        Some(path) => Err(io::Error::other(format!(
            "{path} porte un réseau Wi-Fi enregistré ou le mot de passe Wi-Fi d'essai : pas de clé"
        ))),
        None => Ok(()),
    }
}

/// Dossier où la nouvelle version est préparée et relue.
pub const STAGING: &str = "silex-nouvelle";
/// Dossier de la version d'avant, gardée en secours.
pub const BACKUP: &str = "silex-precedente";
/// Marque d'un remplacement commencé : ses sommes, au format de [`SUMS`].
pub const MARK: &str = "silex-maj-interrompue";

/// Fichier de [`STAGING`] où la reprise écrit ce qu'elle vient de juger,
/// avant de le poser d'un coup.
const JUDGED: &str = ".juge";

/// L'image de démarrage dans le lot.
const BOOT_IMAGE: &str = "silex/boot.img";

/// Le lot de la clé : les fichiers de l'ESP, leurs sommes et le mode
/// d'emploi, chacun avec son chemin.
pub fn lot(parts: &Parts, version: &str) -> Vec<(String, Vec<u8>)> {
    let files = build::esp_files(parts);
    let pins = pins::parse(pins::PINS);
    let mut lot: Vec<(String, Vec<u8>)> = files
        .iter()
        .map(|(path, content)| (path.clone(), content.to_vec()))
        .collect();
    lot.push((SUMS.into(), sums(&files).into_bytes()));
    lot.push((README.into(), readme(version, &pins, &files).into_bytes()));
    lot
}

/// Somme attendue de chaque fichier du lot : (chemin, somme).
pub fn marks(lot: &[(String, Vec<u8>)]) -> Vec<(String, String)> {
    lot.iter()
        .map(|(path, content)| (path.clone(), sha256_hex(content)))
        .collect()
}

/// Relit chaque fichier de `marks` sous `dir` et compare sa somme.
///
/// # Errors
/// Le premier fichier absent ou différent, nommé.
pub fn verify(dir: &Path, marks: &[(String, String)]) -> io::Result<()> {
    for (path, sum) in marks {
        let read = fs::read(dir.join(path))
            .map_err(|e| io::Error::other(format!("{path} : illisible ({e})")))?;
        if sha256_hex(&read) != *sum {
            return Err(io::Error::other(format!("{path} : relu différent")));
        }
    }
    Ok(())
}

/// Les sommes notées dans la marque d'un remplacement commencé.
fn marked(dir: &Path) -> io::Result<Vec<(String, String)>> {
    let text = fs::read_to_string(dir.join(MARK))?;
    text.lines()
        .map(|line| {
            let (sum, path) = line
                .split_once("  ")
                .ok_or_else(|| io::Error::other(format!("{MARK} illisible : {line}")))?;
            let safe = !path.is_empty()
                && !path.starts_with('/')
                && path
                    .split('/')
                    .all(|part| !part.is_empty() && part != "." && part != "..");
            if sum.len() != 64 || !safe {
                return Err(io::Error::other(format!("{MARK} illisible : {line}")));
            }
            Ok((path.to_string(), sum.to_string()))
        })
        .collect()
}

/// Déplace `from` en `to`, dossiers créés.
fn shift(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(from, to)
}

/// Pose `lot` dans `dir` sans jamais laisser une clé à moitié écrite :
/// le lot est préparé dans [`STAGING`] et relu ; la version d'avant
/// n'est touchée qu'ensuite, sous la marque [`MARK`] : chaque fichier
/// d'avant passe dans [`BACKUP`], puis chaque fichier neuf prend sa place.
/// `step` est appelé après chaque fichier préparé (« prêt »), gardé
/// (« gardé ») et posé (« posé ») ; une erreur de sa part arrête tout là,
/// comme une coupure.
///
/// # Errors
/// Une marque déjà là (reprendre d'abord, [`resume`]), un fichier qui ne
/// s'écrit pas ou se relit différent, ou l'arrêt demandé par `step`.
pub fn update(
    dir: &Path,
    lot: &[(String, Vec<u8>)],
    step: &mut dyn FnMut(&str) -> io::Result<()>,
) -> io::Result<()> {
    if dir.join(MARK).exists() {
        return Err(io::Error::other(format!(
            "{} : mise à jour interrompue ; la reprendre d'abord (cargo xtask cle --out {} reprendre)",
            dir.display(),
            dir.display()
        )));
    }
    let staging = dir.join(STAGING);
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    for (path, content) in lot {
        let to = staging.join(path);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(to, content)?;
        step(&format!("prêt {path}"))?;
    }
    let marks = marks(lot);
    verify(&staging, &marks)?;
    // La clé d'avant est entière : son ancien secours peut partir.
    let backup = dir.join(BACKUP);
    if backup.exists() {
        fs::remove_dir_all(&backup)?;
    }
    let mark: String = marks
        .iter()
        .map(|(path, sum)| format!("{sum}  {path}\n"))
        .collect();
    fs::write(dir.join(MARK), mark)?;
    for (path, _) in &marks {
        let current = dir.join(path);
        if current.exists() {
            shift(&current, &backup.join(path))?;
        }
        step(&format!("gardé {path}"))?;
    }
    for (path, _) in &marks {
        shift(&staging.join(path), &dir.join(path))?;
        step(&format!("posé {path}"))?;
    }
    finish(dir, &marks)
}

/// Relit la clé posée, puis retire le dossier de préparation et la marque.
fn finish(dir: &Path, marks: &[(String, String)]) -> io::Result<()> {
    verify(dir, marks)?;
    fs::remove_dir_all(dir.join(STAGING))?;
    fs::remove_file(dir.join(MARK))
}

/// Reprend un remplacement interrompu sous la marque [`MARK`] : ce qui
/// reste d'avant passe dans [`BACKUP`], ce qui reste de préparé prend sa
/// place, puis tout est relu.
///
/// # Errors
/// Aucune marque, une marque illisible, un fichier qui manque à la fois
/// dans la préparation et dans la clé, ou une relecture différente.
///
/// Le lot qui sortira (préparé, ou déjà posé) est contrôlé d'abord comme
/// par [`write`] : programme d'essai, secrets d'essai (`secrets`) ; rien
/// n'est déplacé s'il en porte ; puis comme par la construction
/// ([`build::fit_for_key`], `realtek` : son option). La préparation a pu être faite par une
/// autre construction, ou changée depuis : `rebuilt` refait le lot, chaque
/// programme jugé par la garde de [`build`], et seul un lot identique au sien
/// est accepté. Ce sont les octets reconstruits qui sont posés, jamais ceux de
/// la préparation, qui ne sert qu'à décider. Rien de ce que la clé dit
/// d'elle-même ne sert de preuve.
pub fn resume(
    dir: &Path,
    secrets: &Path,
    realtek: bool,
    rebuilt: impl FnOnce() -> io::Result<Vec<(String, Vec<u8>)>>,
) -> io::Result<()> {
    if !dir.join(MARK).exists() {
        return Err(io::Error::other(format!(
            "{} : aucune mise à jour interrompue",
            dir.display()
        )));
    }
    let marks = marked(dir)?;
    let staging = dir.join(STAGING);
    let backup = dir.join(BACKUP);
    let staged: Vec<bool> = marks
        .iter()
        .map(|(path, _)| staging.join(path).exists())
        .collect();
    let outgoing = marks
        .iter()
        .map(|(path, _)| {
            let ready = staging.join(path);
            let at = if ready.exists() {
                ready
            } else {
                dir.join(path)
            };
            Ok((path.clone(), fs::read(at)?))
        })
        .collect::<io::Result<Vec<(String, Vec<u8>)>>>()?;
    build::refuse_test_builds(&outgoing)?;
    refuse_carriers(&outgoing, secrets)?;
    let image = outgoing
        .iter()
        .find(|(path, _)| path == BOOT_IMAGE)
        .map_or(&[][..], |(_, bytes)| bytes);
    build::fit_for_key(image, &outgoing, realtek).map_err(|e| {
        io::Error::other(format!(
            "reprise refusée, rien n'est déplacé : {e} ; pour refaire la clé entière, effacer {MARK} puis relancer cargo xtask cle"
        ))
    })?;
    let judged = rebuilt()?;
    if outgoing != judged || marks != self::marks(&judged) {
        return Err(io::Error::other(format!(
            "reprise refusée, rien n'est déplacé : la mise à jour préparée n'est pas ce que cet arbre a reconstruit ; pour refaire la clé entière, effacer {MARK} puis relancer cargo xtask cle"
        )));
    }
    // Ce qui est posé est ce qui vient d'être jugé, écrit de la mémoire : les
    // fichiers de la clé ont pu changer pendant la reconstruction.
    let judged_file = staging.join(JUDGED);
    for ((path, content), staged) in judged.iter().zip(staged) {
        let ready = staging.join(path);
        let current = dir.join(path);
        fs::create_dir_all(&staging)?;
        fs::write(&judged_file, content)?;
        if staged {
            // D'un coup, à la place du préparé : une coupure ici se reprend.
            shift(&judged_file, &ready)?;
            if current.exists() {
                shift(&current, &backup.join(path))?;
            }
            shift(&ready, &current)?;
        } else {
            shift(&judged_file, &current)?;
        }
    }
    finish(dir, &marks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn sha256_matches_the_published_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // Deux blocs (FIPS 180-4, exemple B.2).
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // Un million de « a » : beaucoup de blocs.
        assert_eq!(
            sha256_hex(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn the_key_holds_the_three_files_their_sums_and_the_guide() {
        let dir = build::work_dir().join("test-cle");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("autre")).unwrap();
        fs::write(dir.join("autre/gardé.txt"), b"x").unwrap();
        let parts = Parts {
            loader: b"abc".to_vec(),
            kernel: vec![2; 10],
            boot_image: vec![3; 20],
            files: Vec::new(),
        };
        write(&dir, &parts, "9.8.7", &drawn()).unwrap();
        // Ce qui était là reste.
        assert!(dir.join("autre/gardé.txt").is_file());
        assert_eq!(fs::read(dir.join("EFI/BOOT/BOOTX64.EFI")).unwrap(), b"abc");
        assert_eq!(fs::read(dir.join("silex/kernel.elf")).unwrap(), [2; 10]);
        assert_eq!(fs::read(dir.join("silex/boot.img")).unwrap(), [3; 20]);
        let sums = fs::read_to_string(dir.join(SUMS)).unwrap();
        let lines: Vec<&str> = sums.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(
            lines[0],
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  EFI/BOOT/BOOTX64.EFI"
        );
        assert!(lines[1].ends_with("  silex/kernel.elf") && lines[2].ends_with("  silex/boot.img"));
        let guide = fs::read_to_string(dir.join(README)).unwrap();
        for part in [
            "Silex 9.8.7",
            "noyau livré",
            "rangée de petits pavés",
            "Dernière case jaune",
            "boot: path",
            "Ce qu'on doit voir",
            "Mode sûr",
            "Silex — diagnostic",
            "boot: screen report above",
            "flèche droite",
            "Échap puis Entrée",
            "bouton\nd'alimentation",
            "silex/dmesg.log",
            "**en lecture seule**",
            "filmer l'écran",
            "`nvme: GPT header present`",
            "`racine: entry <nom> <genre>`",
            "journal needs recovery",
            "**seulement dans la partition d'essai `silex-essai`**",
            "8E0FB31F-03CD-42C8-B7E6-420B8F9DD880",
            "270F876C-8DDC-4754-B653-9728C30EC9F6",
            "créer un fichier, éteindre, redémarrer, le retrouver",
            "`fs: blank partition formatted, generation 1`",
            "`fs: Ardoise volume mounted, generation <n>`",
            "`fs: FAILED foreign partition refused, nothing written`",
            "les fichiers restent après l'arrêt",
            "`silex/boot.img` : 20 octets",
            "- basalte `",
            "`timer: fine deadlines: yes`",
            "`timer: fine deadlines: no on <n> of <N> cpus (no ARAT: <a>",
        ] {
            assert!(guide.contains(part), "{part} absent du mode d'emploi");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Une clé avec micrologiciel porte sa licence et le texte qui le dit,
    /// sous leurs sommes ; refaite sans micrologiciel, ces deux fichiers
    /// quittent la racine (passés au secours) : ils mentiraient.
    #[test]
    fn a_key_without_firmware_keeps_no_licence_of_a_former_one() {
        let dir = build::work_dir().join("test-cle-micrologiciel");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let files = vec![
            (build::LICENCE_FILE.to_string(), b"licence".to_vec()),
            (build::FIRMWARE_NOTE_FILE.to_string(), b"porte".to_vec()),
        ];
        let with = Parts {
            loader: b"abc".to_vec(),
            kernel: vec![2; 10],
            boot_image: vec![3; 20],
            files,
        };
        write(&dir, &with, "9.8.7", &drawn()).unwrap();
        assert_eq!(fs::read(dir.join(build::LICENCE_FILE)).unwrap(), b"licence");
        let sums = fs::read_to_string(dir.join(SUMS)).unwrap();
        assert!(sums.contains(build::LICENCE_FILE) && sums.contains(build::FIRMWARE_NOTE_FILE));
        let without = Parts {
            files: Vec::new(),
            ..with
        };
        write(&dir, &without, "9.8.7", &drawn()).unwrap();
        for name in [build::LICENCE_FILE, build::FIRMWARE_NOTE_FILE] {
            assert!(!dir.join(name).exists(), "{name} resté");
            assert!(
                dir.join(BACKUP).join(name).is_file(),
                "{name} pas au secours"
            );
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Le refus vient de la marque d'essai, dans ce fichier, et de rien d'autre.
    fn refused_for_its_mark(why: &io::Error, path: &str) {
        let why = why.to_string();
        assert!(why.starts_with(path) && why.contains("TEST-BUILD"), "{why}");
    }

    #[test]
    fn an_image_with_a_test_program_makes_no_key() {
        let dir = build::work_dir().join("test-cle-essai");
        let _ = fs::remove_dir_all(&dir);
        let mut boot_image = vec![3; 20];
        boot_image.extend_from_slice(b"SILEX-TEST-BUILD: bureau essai-plein");
        let parts = Parts {
            loader: b"abc".to_vec(),
            kernel: vec![2; 10],
            boot_image,
            files: Vec::new(),
        };
        let why = write(&dir, &parts, "9.8.7", &drawn()).unwrap_err();
        refused_for_its_mark(&why, BOOT_IMAGE);
        assert!(!dir.join(BOOT_IMAGE).exists());
    }

    /// Le noyau et le chargeur sont jugés comme l'image de démarrage : les
    /// constructions d'essai de Basalte marquent le noyau.
    #[test]
    fn a_test_kernel_or_loader_makes_no_key() {
        let dir = build::work_dir().join("test-cle-noyau-essai");
        let clean = || Parts {
            loader: b"abc".to_vec(),
            kernel: vec![2; 10],
            boot_image: vec![3; 20],
            files: Vec::new(),
        };
        let kernel = Parts {
            kernel: b"\x7fELF..BASALTE-TEST-BUILD: test build..".to_vec(),
            ..clean()
        };
        let loader = Parts {
            loader: b"MZ..GALET-TEST-BUILD: test loader..".to_vec(),
            ..clean()
        };
        for (path, parts) in [
            ("silex/kernel.elf", kernel),
            ("EFI/BOOT/BOOTX64.EFI", loader),
        ] {
            let _ = fs::remove_dir_all(&dir);
            let why = write(&dir, &parts, "9.8.7", &drawn()).unwrap_err();
            refused_for_its_mark(&why, path);
            assert!(!dir.join("silex").exists(), "{path} : clé écrite");
        }
    }

    /// Les constructions d'essai de Quartz n'entrent jamais dans une clé : le
    /// pilote de la carte graphique qui meurt à sa deuxième présentation, et
    /// celles qui prennent ou écrivent dans une carte Intel allumée.
    #[test]
    fn a_test_build_of_quartz_makes_no_key() {
        let mut accepted = Vec::new();
        for mark in [
            "gpu essai-mort",
            "devmgr essai-reprise",
            "igd essai-reprise",
            "igd essai-bascule",
            "quartz-igd simulation",
            "devmgr essai-revocation",
            "igd essai-revocation",
            "inventory essai-revocation",
            "quartz-pci essai-leurre",
            "devmgr essai-relance",
            "devmgr essai-engagement",
            "igd essai-relance",
            "igd essai-reclamation",
            "igd essai-emprunt",
            "igd essai-insistance",
            "igd essai-projections",
            "igd essai-refus",
            "igd essai-tache",
            "devmgr essai-enlisement",
            "devmgr essai-tache",
            "devmgr essai-refus",
            "igd essai-enlisement",
            "inventory essai-demandes",
            "devmgr essai-repetition",
            "devmgr essai-carte-feinte",
            "igd essai-repetition",
            "igd essai-carte-feinte",
            "quartz-igd essai-repetition",
            "quartz-igd essai-carte-feinte",
            "igd essai-ecriture",
        ] {
            let dir = build::work_dir().join("test-cle-quartz-essai");
            let _ = fs::remove_dir_all(&dir);
            let mut boot_image = vec![7; 64];
            boot_image.extend_from_slice(format!("QUARTZ-TEST-BUILD: {mark}\n").as_bytes());
            boot_image.extend_from_slice(&[0; 16]);
            let parts = Parts {
                loader: b"abc".to_vec(),
                kernel: vec![2; 10],
                boot_image,
                files: Vec::new(),
            };
            match write(&dir, &parts, "9.8.7", &drawn()) {
                Ok(()) => accepted.push(mark),
                Err(why) => refused_for_its_mark(&why, BOOT_IMAGE),
            }
            assert!(!dir.join(BOOT_IMAGE).exists(), "{mark} : clé écrite");
        }
        assert!(accepted.is_empty(), "acceptées : {accepted:?}");
    }

    /// Des secrets d'essai tirés dans un dossier propre aux essais : les
    /// essais ne dépendent pas de ce que les scénarios ont tiré (la CI
    /// lance les essais de l'hôte avant eux).
    /// Tirés une fois par processus : les essais tournent ensemble.
    fn drawn() -> PathBuf {
        static DRAWN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        DRAWN
            .get_or_init(|| {
                let work = build::work_dir().join("essais").join("cle-secrets");
                crate::secrets::phrase(&work).unwrap();
                let text = ardoise_proto::recovery_text(&[0x3C; 32]);
                crate::secrets::keep_recovery(&work, &text).unwrap();
                work
            })
            .clone()
    }

    /// `cle reprendre` contrôle le lot qui sortira comme `cle` : une
    /// préparation interrompue qui porte un secret d'essai n'est pas
    /// posée, la clé reste telle quelle, marquée.
    #[test]
    fn resuming_an_update_carrying_a_test_secret_is_refused() {
        let dir = build::work_dir().join("test-cle-reprise-secret");
        let secrets = drawn();
        let phrase = crate::secrets::phrase(&secrets).unwrap();
        let old = lot(&parts(1), "1.0.0");
        let mut new = lot(&parts(2), "2.0.0");
        new[0].1.extend_from_slice(phrase.as_bytes());
        let mut cut = 1;
        loop {
            let _ = fs::remove_dir_all(&dir);
            update(&dir, &old, &mut |_| Ok(())).unwrap();
            let mut steps = 0;
            let result = update(&dir, &new, &mut |_| {
                steps += 1;
                if steps == cut {
                    Err(io::Error::other("coupure"))
                } else {
                    Ok(())
                }
            });
            assert!(result.is_err(), "aucune coupure marquée");
            if dir.join(MARK).exists() {
                break;
            }
            cut += 1;
        }
        let before = fs::read(dir.join(&new[0].0)).ok();
        let refused = resume(&dir, &secrets, false, || Ok(new.clone())).unwrap_err();
        assert!(refused.to_string().contains("secret d'essai"), "{refused}");
        assert!(dir.join(MARK).exists());
        assert_eq!(fs::read(dir.join(&new[0].0)).ok(), before);
        fs::remove_dir_all(&dir).unwrap();
    }

    fn parts(byte: u8) -> Parts {
        Parts {
            loader: vec![byte; 3],
            kernel: vec![byte; 10],
            boot_image: basalte_image::pack(&[("init", &[byte])]).unwrap(),
            files: Vec::new(),
        }
    }

    /// Une mise à jour préparée par une construction qui ne joignait pas les
    /// licences du shell, ou portant un micrologiciel, n'est pas reprise :
    /// mêmes contrôles qu'à la construction, avant tout déplacement.
    #[test]
    fn resuming_checks_the_lot_as_building_does() {
        let dir = build::work_dir().join("test-cle-reprise-licences");
        let texts = [build::SHELL_LICENCE_FILE, build::SHELL_LICENCES_FILE];
        for (entry, joined, why) in [
            (build::SHELL_ENTRY, &texts[..0], build::SHELL_LICENCE_FILE),
            (build::SHELL_ENTRY, &texts[..], "empreinte"),
            (build::IWL_PNVM_ENTRY, &[], build::IWL_PNVM_ENTRY),
            (build::FIRMWARE_ENTRY, &[], build::REALTEK_OPTION),
        ] {
            let _ = fs::remove_dir_all(&dir);
            update(&dir, &lot(&parts(1), "1.0.0"), &mut |_| Ok(())).unwrap();
            let mut new = parts(2);
            new.boot_image = basalte_image::pack(&[("init", b"x"), (entry, b"y")]).unwrap();
            new.files = joined
                .iter()
                .map(|n| ((*n).into(), b"x".to_vec()))
                .collect();
            let cut = update(&dir, &lot(&new, "2.0.0"), &mut |step| {
                if step.starts_with("gardé") {
                    Err(io::Error::other("coupure"))
                } else {
                    Ok(())
                }
            });
            assert!(cut.is_err() && dir.join(MARK).exists());
            let staged = dir.join(STAGING).join("silex/boot.img");
            let lot = || Ok(lot(&new, "2.0.0"));
            let refused = resume(&dir, &drawn(), false, lot).unwrap_err().to_string();
            assert!(refused.contains(why), "{entry} : {refused}");
            assert!(staged.exists() && dir.join(MARK).exists());
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Une préparation d'une autre construction n'est pas reprise, même sans
    /// marque ni secret : un programme bâti avec `test-hooks` n'a rien qui le
    /// montre. Seul ce que la garde vient de juger est posé.
    #[test]
    fn resuming_lays_only_what_was_just_rebuilt() {
        let dir = build::work_dir().join("test-cle-reprise-jugee");
        let old = lot(&parts(1), "1.0.0");
        let judged = lot(&parts(3), "2.0.0");
        let staged = lot(&parts(2), "2.0.0");
        for posed in 0..staged.len() {
            let _ = fs::remove_dir_all(&dir);
            update(&dir, &old, &mut |_| Ok(())).unwrap();
            let mut left = posed;
            let cut = update(&dir, &staged, &mut |step| {
                let phase = if posed == 0 { "gardé" } else { "posé" };
                if !step.starts_with(phase) {
                    return Ok(());
                }
                left = left.saturating_sub(1);
                if left == 0 {
                    Err(io::Error::other("coupure"))
                } else {
                    Ok(())
                }
            });
            assert!(cut.is_err() && dir.join(MARK).exists(), "{posed}");
            let before = tree(&dir);
            let refused = resume(&dir, &drawn(), false, || Ok(judged.clone())).unwrap_err();
            assert!(refused.to_string().contains("reconstruit"), "{refused}");
            let failed = resume(&dir, &drawn(), false, || Err(io::Error::other("garde")));
            assert!(failed.unwrap_err().to_string().contains("garde"));
            assert_eq!(tree(&dir), before, "{posed} : clé touchée");
            // Changés pendant la reconstruction, préparés comme déjà posés :
            // ce qui est posé est ce qui a été jugé.
            let swapped = || {
                for (path, _) in &staged {
                    let ready = dir.join(STAGING).join(path);
                    let at = if ready.exists() {
                        ready
                    } else {
                        dir.join(path)
                    };
                    fs::write(at, b"autre").unwrap();
                }
                Ok(staged.clone())
            };
            if let Err(why) = resume(&dir, &drawn(), false, swapped) {
                panic!("{posed} : {why}");
            }
            for (path, content) in &staged {
                assert_eq!(&fs::read(dir.join(path)).unwrap(), content, "{path}");
                let kept = fs::read(dir.join(BACKUP).join(path)).unwrap();
                assert!(old.contains(&(path.clone(), kept)), "{path} : secours");
            }
            assert!(!dir.join(STAGING).exists() && !dir.join(MARK).exists());
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Chaque fichier sous `dir`, et son contenu.
    fn tree(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        let mut found = std::collections::BTreeMap::new();
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                found.extend(tree(&path));
            } else {
                found.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
        found
    }

    /// Une clé tenue à jour en place : la nouvelle version est préparée
    /// et relue dans un dossier neuf ; l'ancienne est gardée en secours ;
    /// ce qui n'est pas du lot reste.
    #[test]
    fn an_update_keeps_the_old_generation_and_leaves_nothing_behind() {
        let dir = build::work_dir().join("test-cle-maj");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("autre")).unwrap();
        fs::write(dir.join("autre/gardé.txt"), b"x").unwrap();
        write(&dir, &parts(1), "1.0.0", &drawn()).unwrap();
        write(&dir, &parts(2), "2.0.0", &drawn()).unwrap();
        assert_eq!(fs::read(dir.join("silex/kernel.elf")).unwrap(), [2; 10]);
        assert_eq!(
            fs::read(dir.join(BACKUP).join("silex/kernel.elf")).unwrap(),
            [1; 10]
        );
        assert!(
            fs::read_to_string(dir.join(BACKUP).join(README))
                .unwrap()
                .contains("Silex 1.0.0")
        );
        assert!(dir.join("autre/gardé.txt").is_file());
        assert!(!dir.join(STAGING).exists() && !dir.join(MARK).exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Une interruption après chaque fichier préparé, gardé ou remplacé :
    /// la clé est soit l'ancienne, entière et relue juste, soit marquée
    /// « mise à jour interrompue » ; une nouvelle écriture est alors
    /// refusée, et la reprise explicite pose la nouvelle, entière.
    #[test]
    fn an_update_cut_after_any_file_is_either_the_old_lot_or_resumed() {
        let dir = build::work_dir().join("test-cle-coupure");
        let old = lot(&parts(1), "1.0.0");
        let new = lot(&parts(2), "2.0.0");
        let mut cut = 1;
        loop {
            let _ = fs::remove_dir_all(&dir);
            update(&dir, &old, &mut |_| Ok(())).unwrap();
            let mut steps = 0;
            let result = update(&dir, &new, &mut |_| {
                steps += 1;
                if steps == cut {
                    Err(io::Error::other("coupure"))
                } else {
                    Ok(())
                }
            });
            if result.is_ok() {
                // Plus aucun pas où couper : chacun a été essayé.
                assert!(cut > 2 * new.len(), "{cut}");
                break;
            }
            if dir.join(MARK).exists() {
                let refused = update(&dir, &new, &mut |_| Ok(())).unwrap_err();
                assert!(refused.to_string().contains("reprendre"), "{refused}");
                resume(&dir, &drawn(), false, || Ok(new.clone())).unwrap();
                verify(&dir, &marks(&new)).unwrap();
            } else {
                verify(&dir, &marks(&old)).unwrap();
            }
            assert!(!dir.join(MARK).exists());
            cut += 1;
        }
        // Rien à reprendre : dit sans rien reconstruire.
        let none = resume(&dir, &drawn(), false, || panic!("reconstruit")).unwrap_err();
        assert!(none.to_string().contains("aucune mise à jour"), "{none}");
        fs::remove_dir_all(&dir).unwrap();
    }

    /// Un fichier préparé qui ne se relit pas juste arrête tout avant de
    /// toucher à la clé.
    #[test]
    fn a_staged_file_that_reads_back_wrong_stops_before_the_key_is_touched() {
        let dir = build::work_dir().join("test-cle-relue");
        let _ = fs::remove_dir_all(&dir);
        let old = lot(&parts(1), "1.0.0");
        update(&dir, &old, &mut |_| Ok(())).unwrap();
        let new = lot(&parts(2), "2.0.0");
        let staged = dir.join(STAGING).join("silex/boot.img");
        let err = update(&dir, &new, &mut |step| {
            if step.ends_with("silex/boot.img") && step.starts_with("prêt") {
                fs::write(&staged, b"abime")?;
            }
            Ok(())
        })
        .unwrap_err();
        assert!(err.to_string().contains("silex/boot.img"), "{err}");
        verify(&dir, &marks(&old)).unwrap();
        assert!(!dir.join(MARK).exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
