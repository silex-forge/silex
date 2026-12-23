//! Le manifeste de l'assemblage, lu à la compilation : l'indice de chaque
//! service, celui que portent ses points d'appel (`endpoint:<nom>`).
//!
//! Un processus de Silex lit chaque poignée de son bloc de départ par sa
//! capacité (`StartBlock::handle`), jamais par son rang :
//! `Cap::Endpoint(service("gpu"))` est le point d'appel du pilote de la
//! carte graphique, où qu'il soit dans `caps`. L'indice est celui que
//! `basalte_manifest::text::parse` donne au service — sa place dans
//! l'ordre de lancement : chacun après ceux qu'il suit (`after`), sinon
//! dans l'ordre écrit —, calculé ici à la compilation de la même façon ;
//! un nom absent du manifeste arrête la compilation. `cargo xtask` vérifie,
//! pour chaque service, que cet indice est celui de Basalte.

/// Le manifeste de l'assemblage (`systeme/manifestes/bureau.silex`).
pub const MANIFEST: &str = include_str!("../../manifestes/bureau.silex");

/// Indice du service `name` du [`MANIFEST`].
///
/// # Panics
/// Si le manifeste n'a pas de service `name` : à la compilation, quand
/// l'indice sert à une constante.
#[must_use]
pub const fn service(name: &str) -> u8 {
    match index_in(MANIFEST, name) {
        Some(index) => index,
        None => panic!("service absent du manifeste"),
    }
}

/// Services d'un manifeste, au plus (`basalte_manifest::MAX_SERVICES`).
const MAX_SERVICES: usize = 63;

/// Indice du service `name` dans le manifeste `text` : sa place dans
/// l'ordre de lancement de Basalte (tri topologique de `after`, le plus
/// petit indice écrit d'abord) ; `None` s'il n'y est pas, ou pour un
/// manifeste que Basalte refuserait (trop de services, `after` vers un
/// service inconnu, cycle).
#[must_use]
pub const fn index_in(text: &str, name: &str) -> Option<u8> {
    // Premier passage : les noms, dans l'ordre écrit.
    let mut names: [&[u8]; MAX_SERVICES] = [&[]; MAX_SERVICES];
    let mut count = 0;
    let mut rest = text.as_bytes();
    while !rest.is_empty() {
        let (line, tail) = split_once(rest, b'\n');
        rest = tail;
        if let Some(section) = section(line)
            && !same(section, b"system")
        {
            if count == MAX_SERVICES {
                return None;
            }
            names[count] = section;
            count += 1;
        }
    }
    // Second passage : ceux que chacun suit (`after`).
    let mut after = [0u64; MAX_SERVICES];
    let mut current = None;
    rest = text.as_bytes();
    while !rest.is_empty() {
        let (line, tail) = split_once(rest, b'\n');
        rest = tail;
        if let Some(section) = section(line) {
            current = position(&names, count, section);
            continue;
        }
        let (key, value) = split_once(uncommented(line), b'=');
        if let Some(at) = current
            && same(trim(key), b"after")
        {
            let mut list = match trim(value) {
                [b'[', inner @ .., b']'] => inner,
                _ => return None,
            };
            while !list.is_empty() {
                let (item, others) = split_once(list, b',');
                list = others;
                match position(&names, count, trim(item)) {
                    Some(followed) => after[at] |= 1 << followed,
                    None => return None,
                }
            }
        }
    }
    let Some(wanted) = position(&names, count, name.as_bytes()) else {
        return None;
    };
    // L'ordre de lancement : à chaque place, le premier service écrit
    // dont tous ceux qu'il suit sont lancés.
    let mut placed = 0u64;
    let mut slot = 0u8;
    loop {
        let mut next = 0;
        while next < count && (placed & (1 << next) != 0 || after[next] & !placed != 0) {
            next += 1;
        }
        if next == count {
            return None;
        }
        if next == wanted {
            return Some(slot);
        }
        placed |= 1 << next;
        slot += 1;
    }
}

/// Place de `name` parmi les `count` premiers `names`.
const fn position(names: &[&[u8]; MAX_SERVICES], count: usize, name: &[u8]) -> Option<usize> {
    let mut at = 0;
    while at < count {
        if same(names[at], name) {
            return Some(at);
        }
        at += 1;
    }
    None
}

/// `line` sans son commentaire (`#` et la suite).
const fn uncommented(line: &[u8]) -> &[u8] {
    split_once(line, b'#').0
}

/// Ce qui précède le premier `stop` de `bytes`, et ce qui le suit (vide
/// sans `stop`).
const fn split_once(bytes: &[u8], stop: u8) -> (&[u8], &[u8]) {
    let mut before = 0;
    let mut rest = bytes;
    while let [byte, tail @ ..] = rest {
        if *byte == stop {
            let (head, _) = bytes.split_at(before);
            return (head, tail);
        }
        before += 1;
        rest = tail;
    }
    (bytes, &[])
}

/// `bytes` sans les blancs de ses deux bouts.
const fn trim(mut bytes: &[u8]) -> &[u8] {
    while let [b' ' | b'\t' | b'\r', tail @ ..] = bytes {
        bytes = tail;
    }
    while let [head @ .., b' ' | b'\t' | b'\r'] = bytes {
        bytes = head;
    }
    bytes
}

/// Le nom d'une ligne `[nom]`, sans blancs ; `None` pour une autre ligne.
const fn section(line: &[u8]) -> Option<&[u8]> {
    match trim(uncommented(line)) {
        [b'[', inner @ .., b']'] => Some(trim(inner)),
        _ => None,
    }
}

/// Vrai si `a` et `b` sont les mêmes octets.
const fn same(mut a: &[u8], mut b: &[u8]) -> bool {
    loop {
        match (a, b) {
            ([], []) => return true,
            ([x, a_tail @ ..], [y, b_tail @ ..]) if *x == *y => {
                a = a_tail;
                b = b_tail;
            }
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La table des droits par puce de l'image, lue par le lecteur même du
    /// gestionnaire de Quartz : chaque pilote Wi-Fi ne reçoit que sa puce,
    /// la RTL8851B (`10ec:b851`) pour l'un, l'AX211 (`8086:7e40`) pour
    /// l'autre, et jamais celle de l'autre.
    #[test]
    fn the_chip_table_opens_each_wifi_driver_to_its_chip_alone() {
        use quartz_wire::chips::Chips;
        let chips = Chips::parse(include_bytes!("../../manifestes/puces.txt")).unwrap();
        assert_eq!(chips.len(), 2);
        assert!(chips.allows(0x0102_8000, 0x10ec, 0xb851));
        assert!(chips.allows(0x0302_8000, 0x8086, 0x7e40));
        assert!(!chips.allows(0x0302_8000, 0x10ec, 0xb851));
        assert!(!chips.allows(0x0102_8000, 0x8086, 0x7e40));
    }

    /// Sans `after`, l'ordre écrit, `[system]` exceptée, commentaires et
    /// blancs ignorés.
    #[test]
    fn a_service_is_numbered_by_its_section() {
        let text = "# [faux]\n[system]\nreserve = 2M\n\n  [ a ]  # commentaire\nx = 1\n[b]\r\n[c]";
        assert_eq!(index_in(text, "a"), Some(0));
        assert_eq!(index_in(text, "b"), Some(1));
        assert_eq!(index_in(text, "c"), Some(2));
        assert_eq!(index_in(text, "system"), None);
        assert_eq!(index_in(text, "faux"), None);
        assert_eq!(index_in(text, ""), None);
        assert_eq!(index_in("[ab]", "a"), None);
    }

    /// Un service vient après ceux qu'il suit, même écrits après lui ; à
    /// chaque place, le premier écrit qui est prêt.
    #[test]
    fn a_service_comes_after_those_it_follows() {
        let text = "[a]\nafter = [ c , b ] # x\n[b]\n[c]\nafter = [b]\n[d]";
        assert_eq!(index_in(text, "b"), Some(0));
        assert_eq!(index_in(text, "c"), Some(1));
        assert_eq!(index_in(text, "a"), Some(2));
        assert_eq!(index_in(text, "d"), Some(3));
        // Un cycle, un service inconnu, une liste mal faite : refusés.
        assert_eq!(index_in("[a]\nafter = [b]\n[b]\nafter = [a]", "a"), None);
        assert_eq!(index_in("[a]\nafter = [z]", "a"), None);
        assert_eq!(index_in("[a]\nafter = b\n[b]", "a"), None);
    }

    /// Les services du manifeste de l'assemblage, à la compilation.
    #[test]
    fn the_assembly_manifest_has_its_services() {
        const PS2: u8 = service("ps2");
        assert_eq!(PS2, 0);
        // Le bureau est lancé après les services qu'il appelle.
        for called in ["fs", "memoire", "gpu", "inventory", "reglages", "arret"] {
            assert!(service("bureau") > service(called), "{called}");
        }
    }
}
