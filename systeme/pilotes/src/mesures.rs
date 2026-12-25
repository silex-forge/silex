//! Les mesures de « Moniteur » (Jaspe 0.74.0), tirées de la capacité
//! `stats` de Basalte (0.32.0, `stats_read` ; mémoire du noyau : 0.37.0) : temps de chaque cœur,
//! interruptions et appels `call` servis, mémoire en pages, et la liste
//! des processus par leur nom.
//!
//! Rien n'est inventé. Ce que le noyau ne mesure pas est `None` et se
//! montre « non mesuré » ([`UNMEASURED`]) : octets du réseau et du disque (aucun service
//! de Silex ne les expose), tampons de fichiers, appels IPC par processus.
//! La première lecture ne sert que de point de départ : l'occupation d'un
//! cœur est une différence entre deux lectures, la fenêtre attend donc une
//! seconde avant sa première mesure. Une page refusée (capacité absente,
//! version inconnue) ne rend aucune mesure : le moniteur dit alors
//! « Mesure indisponible ».

use alloc::string::String;
use alloc::vec::Vec;

use basalte_abi::{
    PROCESS_DEAD, STATS_CPU, STATS_CPU_WORDS, STATS_KERNEL, STATS_KERNEL_WORDS, STATS_MEMORY,
    STATS_MEMORY_WORDS, STATS_NEXT, STATS_PROCESS_BYTES, STATS_PROCESSES, STATS_PROCESSES_PER_READ,
    STATS_REWIND, STATS_VERSION,
};
use jaspe_bureau::{MAX_CORES, MAX_PROCESSES, MetricsSource, ProcessSample, Sample};

/// Octets d'une page de `stats_read` au plus : trois fiches de processus.
pub const PAGE_BYTES: usize = (STATS_PROCESS_BYTES * STATS_PROCESSES_PER_READ) as usize;
/// Octets d'une page de mémoire de Basalte.
const PAGE: u64 = 4096;
/// Intervalle entre deux mesures, en millisecondes.
const INTERVAL_MS: u64 = 1000;
/// Ce que le noyau ne mesure pas, et que la source rend `None`.
pub const UNMEASURED: &str =
    "network bytes, disk bytes, file buffers and per-process IPC are not measured, and said so";

/// Les processus de Quartz, pilotes de matériel : leur mémoire compte dans
/// celle « des pilotes et des tampons DMA » (noms des sections du
/// manifeste, que `init` donne à chaque service).
pub const DRIVERS: [&str; 10] = [
    "ps2",
    "devmgr",
    "xhci",
    "inventory",
    "nvme",
    "disk",
    "partition",
    "gpu",
    "net",
    "wifi",
];

/// La capacité `stats` vue de la source : une page lue dans `out`.
pub trait Stats {
    /// La page `page` d'argument `arg` : ses octets au début de `out`, le
    /// nombre de mots (ou de fiches) écrits et s'il en reste ; `None` si
    /// le noyau refuse.
    fn read(&mut self, page: u64, arg: u64, out: &mut [u8; PAGE_BYTES]) -> Option<(u64, bool)>;
}

/// Mot `index` (petit-boutiste) de `bytes`, 0 au-delà.
fn word(bytes: &[u8], index: usize) -> u64 {
    let start = index.saturating_mul(8);
    bytes
        .get(start..start.saturating_add(8))
        .and_then(|w| <[u8; 8]>::try_from(w).ok())
        .map_or(0, u64::from_le_bytes)
}

/// Les compteurs d'un cœur : (repos, processus, noyau) en battements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Ticks {
    idle: u64,
    process: u64,
    kernel: u64,
}

impl Ticks {
    /// Occupation de `self` depuis `before`, en millièmes.
    fn busy_since(self, before: Self) -> u16 {
        let busy =
            self.process.saturating_sub(before.process) + self.kernel.saturating_sub(before.kernel);
        let total = busy + self.idle.saturating_sub(before.idle);
        if total == 0 {
            return 0;
        }
        u16::try_from(busy.saturating_mul(1000) / total).unwrap_or(1000)
    }
}

/// Une lecture de tous les cœurs : leurs compteurs, interruptions et
/// appels servis cumulés.
struct Cores {
    ticks: Vec<Ticks>,
    irq: u64,
    calls: u64,
}

/// La source de mesures du Moniteur, sur la capacité `stats`.
pub struct KernelMetrics<S> {
    stats: S,
    /// La lecture précédente et son heure.
    last: Option<(u64, Vec<Ticks>)>,
}

impl<S: Stats> KernelMetrics<S> {
    /// Sur cette capacité.
    pub const fn new(stats: S) -> Self {
        Self { stats, last: None }
    }

    /// Les mots d'une page de `words` mots, version vérifiée.
    fn page(&mut self, page: u64, arg: u64, words: u64) -> Option<[u8; PAGE_BYTES]> {
        let mut out = [0u8; PAGE_BYTES];
        let (n, _) = self.stats.read(page, arg, &mut out)?;
        (n >= words && word(&out, 0) == STATS_VERSION).then_some(out)
    }

    fn cores(&mut self) -> Option<Cores> {
        let first = self.page(STATS_CPU, 0, STATS_CPU_WORDS)?;
        let count = usize::try_from(word(&first, 2)).ok()?.clamp(1, MAX_CORES);
        let mut cores = Cores {
            ticks: Vec::with_capacity(count),
            irq: 0,
            calls: 0,
        };
        for core in 0..count {
            let page = if core == 0 {
                first
            } else {
                self.page(STATS_CPU, core as u64, STATS_CPU_WORDS)?
            };
            cores.ticks.push(Ticks {
                idle: word(&page, 3),
                process: word(&page, 4),
                kernel: word(&page, 5),
            });
            cores.irq = cores.irq.saturating_add(word(&page, 7));
            cores.calls = cores.calls.saturating_add(word(&page, 8));
        }
        Some(cores)
    }

    /// Toute la liste des processus vivants, dans l'ordre de création.
    fn processes(&mut self) -> Option<Vec<ProcessSample>> {
        let mut list = Vec::new();
        let mut arg = STATS_REWIND;
        // Une lecture rend au plus trois fiches : la liste entière tient
        // en `MAX_PROCESSES / 3 + 1` lectures, jamais plus.
        for _ in 0..=MAX_PROCESSES / STATS_PROCESSES_PER_READ as usize {
            let mut out = [0u8; PAGE_BYTES];
            let (n, more) = self.stats.read(STATS_PROCESSES, arg, &mut out)?;
            arg = STATS_NEXT;
            let records = usize::try_from(n.min(STATS_PROCESSES_PER_READ)).unwrap_or(0);
            for record in out.chunks(STATS_PROCESS_BYTES as usize).take(records) {
                if let Some(process) = process(record)
                    && list.len() < MAX_PROCESSES
                {
                    list.push(process);
                }
            }
            if !more {
                return Some(list);
            }
        }
        Some(list)
    }
}

/// Une fiche de processus ; `None` pour un mort.
fn process(record: &[u8]) -> Option<ProcessSample> {
    if word(record, 2) & 0xFF == PROCESS_DEAD {
        return None;
    }
    let name = record.get(56..72).unwrap_or_default();
    let len = usize::from(name.first().copied().unwrap_or(0)).min(15);
    let name: String = name
        .get(1..=len)
        .unwrap_or_default()
        .iter()
        .map(|&b| {
            if b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' {
                char::from(b)
            } else {
                '?'
            }
        })
        .collect();
    let pages = word(record, 4);
    Some(ProcessSample {
        pid: u32::try_from(word(record, 0)).unwrap_or(u32::MAX),
        name,
        cpu_ns: word(record, 3),
        resident: pages.saturating_mul(PAGE),
        quota_used: pages.saturating_mul(PAGE),
        quota: word(record, 5).saturating_mul(PAGE),
        caps: u32::try_from(word(record, 6)).unwrap_or(u32::MAX),
        ipc: None,
    })
}

impl<S: Stats> MetricsSource for KernelMetrics<S> {
    fn sample(&mut self, now_ms: u64) -> Option<Sample> {
        if let Some((at, _)) = self.last
            && now_ms.saturating_sub(at) < INTERVAL_MS
        {
            return None;
        }
        let cores = self.cores()?;
        let memory = self.page(STATS_MEMORY, 0, STATS_MEMORY_WORDS)?;
        let kernel = self.page(STATS_KERNEL, 0, STATS_KERNEL_WORDS);
        let processes = self.processes()?;
        let Some((_, before)) = self.last.replace((now_ms, cores.ticks.clone())) else {
            // Le point de départ : aucune occupation ne se lit encore.
            return None;
        };
        let cpu = cores
            .ticks
            .iter()
            .enumerate()
            .map(|(at, now)| now.busy_since(before.get(at).copied().unwrap_or_default()))
            .collect();
        let pages = |index| word(&memory, index).saturating_mul(PAGE);
        let (total, charged) = (pages(1), pages(3));
        let drivers: u64 = processes
            .iter()
            .filter(|p| DRIVERS.contains(&p.name.as_str()))
            .map(|p| p.quota_used)
            .sum();
        Some(Sample {
            at_ms: now_ms,
            cpu,
            mem_total: total,
            // Les trames que le noyau compte pour lui (Basalte 0.37.0),
            // jamais déduites ; page refusée : non mesurée.
            mem_kernel: kernel.map(|page| word(&page, 5).saturating_mul(PAGE)),
            mem_services: charged.saturating_sub(drivers),
            mem_buffers: None,
            mem_drivers: drivers.min(charged),
            mem_free: Some(pages(2)),
            net_rx: None,
            net_tx: None,
            disk_read: None,
            disk_write: None,
            irq: cores.irq,
            ipc: cores.calls,
            processes,
        })
    }
}

/// Une ligne du journal qui résume une mesure : cœurs et leur occupation,
/// mémoire, et les noms des processus.
#[must_use]
pub fn describe(sample: &Sample) -> String {
    let mut names = String::new();
    for (at, process) in sample.processes.iter().enumerate() {
        if at > 0 {
            names.push(' ');
        }
        names.push_str(&process.name);
    }
    let busy: Vec<String> = sample.cpu.iter().map(|c| alloc::format!("{c}")).collect();
    let kernel = sample.mem_kernel.map_or_else(
        || String::from("kernel memory not measured"),
        |bytes| alloc::format!("kernel memory {} KiB", bytes / 1024),
    );
    alloc::format!(
        "{} cores busy {} per mille, {} interrupts and {} calls so far, memory {} of {} KiB charged, {kernel}, {} processes: {names}",
        sample.cpu.len(),
        busy.join("/"),
        sample.irq,
        sample.ipc,
        sample.mem_services.saturating_add(sample.mem_drivers) / 1024,
        sample.mem_total / 1024,
        sample.processes.len(),
    )
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use alloc::vec;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Un noyau d'essai : ses cœurs, sa mémoire et ses processus, que
    /// l'essai change entre deux lectures.
    #[derive(Default)]
    struct Machine {
        /// (repos, processus, noyau, interruptions, appels) par cœur.
        cores: Vec<[u64; 5]>,
        /// (total, libres, débitées) en pages.
        memory: [u64; 3],
        /// Prises par le noyau, en pages ; `None` : page refusée.
        kernel: Option<u64>,
        /// (identifiant, état, ns, pages, limite, poignées, nom).
        processes: Vec<(u64, u64, u64, u64, u64, u64, &'static str)>,
        version: u64,
        refuse: bool,
        cursor: usize,
        reads: usize,
    }

    #[derive(Clone, Default)]
    struct Kernel(Rc<RefCell<Machine>>);

    fn put(out: &mut [u8], index: usize, value: u64) {
        out[index * 8..index * 8 + 8].copy_from_slice(&value.to_le_bytes());
    }

    impl Stats for Kernel {
        fn read(&mut self, page: u64, arg: u64, out: &mut [u8; PAGE_BYTES]) -> Option<(u64, bool)> {
            let mut m = self.0.borrow_mut();
            m.reads += 1;
            if m.refuse {
                return None;
            }
            match page {
                STATS_CPU => {
                    let core = m.cores.get(arg as usize)?;
                    let words = [
                        m.version,
                        arg,
                        m.cores.len() as u64,
                        core[0],
                        core[1],
                        core[2],
                        10_000_000,
                        core[3],
                        core[4],
                        0,
                    ];
                    for (i, w) in words.iter().enumerate() {
                        put(out, i, *w);
                    }
                    Some((STATS_CPU_WORDS, false))
                }
                STATS_MEMORY => {
                    let [total, free, charged] = m.memory;
                    let n = m.processes.len() as u64;
                    for (i, w) in [m.version, total, free, charged, 0, n].iter().enumerate() {
                        put(out, i, *w);
                    }
                    Some((STATS_MEMORY_WORDS, false))
                }
                STATS_KERNEL => {
                    let taken = m.kernel?;
                    let words = [m.version, 1100, 1000, 600, 270, taken, 64];
                    for (i, w) in words.iter().enumerate() {
                        put(out, i, *w);
                    }
                    Some((STATS_KERNEL_WORDS, false))
                }
                STATS_PROCESSES => {
                    if arg == STATS_REWIND {
                        m.cursor = 0;
                    }
                    let start = m.cursor;
                    let end = (start + 3).min(m.processes.len());
                    for (slot, p) in m.processes[start..end].iter().enumerate() {
                        let r = &mut out[slot * 72..slot * 72 + 72];
                        for (i, w) in [p.0, 0, p.1, p.2, p.3, p.4, p.5].iter().enumerate() {
                            put(r, i, *w);
                        }
                        r[56] = p.6.len() as u8;
                        r[57..57 + p.6.len()].copy_from_slice(p.6.as_bytes());
                    }
                    m.cursor = end;
                    Some(((end - start) as u64, end < m.processes.len()))
                }
                _ => None,
            }
        }
    }

    fn machine() -> Kernel {
        let kernel = Kernel::default();
        {
            let mut m = kernel.0.borrow_mut();
            m.version = STATS_VERSION;
            m.cores = vec![[100, 0, 0, 5, 7], [100, 0, 0, 1, 2]];
            m.memory = [1000, 600, 300];
            m.kernel = Some(130);
            m.processes = vec![
                (1, 1, 50, 10, 0, 14, "init"),
                (2, 1, 20, 40, 256, 6, "ps2"),
                (3, 1, 900, 200, 38912, 11, "bureau"),
                (4, 3, 1, 1, 256, 1, "racine"),
                (5, 1, 5, 50, 256, 9, "gpu"),
            ];
        }
        kernel
    }

    /// Une seconde de calcul : le premier cœur occupé aux trois quarts
    /// (dont un quart dans le noyau), le second au repos.
    fn second(kernel: &Kernel) {
        let mut m = kernel.0.borrow_mut();
        let c0 = &mut m.cores[0];
        c0[0] += 25;
        c0[1] += 50;
        c0[2] += 25;
        c0[3] += 3;
        c0[4] += 10;
        m.cores[1][0] += 100;
        m.processes[2].2 += 750_000_000;
    }

    #[test]
    fn the_first_read_is_only_a_starting_point_then_one_sample_a_second() {
        let kernel = machine();
        let mut source = KernelMetrics::new(kernel.clone());
        assert_eq!(source.sample(0), None, "aucune occupation ne se lit encore");
        second(&kernel);
        assert_eq!(source.sample(999), None, "pas encore une seconde");
        let sample = source.sample(1000).expect("une mesure après une seconde");
        assert_eq!(sample.at_ms, 1000);
        assert_eq!(sample.cpu, vec![750, 0]);
        assert_eq!(source.sample(1500), None);
        assert!(!source.simulated());
    }

    #[test]
    fn counters_memory_and_processes_are_the_kernel_s_and_nothing_is_invented() {
        let kernel = machine();
        let mut source = KernelMetrics::new(kernel.clone());
        source.sample(0);
        second(&kernel);
        let s = source.sample(1000).unwrap();
        assert_eq!((s.irq, s.ipc), (5 + 3 + 1, 7 + 10 + 2));
        assert_eq!(s.mem_total, 1000 * 4096);
        // Pilotes : ps2 (40) et gpu (50) ; débitées 300 ; prises 400.
        assert_eq!(s.mem_drivers, 90 * 4096);
        assert_eq!(s.mem_services, 210 * 4096);
        // Celle du noyau est la sienne, pas un reste (1000 − 600 − 300).
        assert_eq!(s.mem_kernel, Some(130 * 4096));
        // La libre est celle que le noyau compte, pas un reste.
        assert_eq!(s.mem_free, Some(600 * 4096));
        assert_eq!(
            (s.mem_buffers, s.net_rx, s.net_tx, s.disk_read, s.disk_write),
            (None, None, None, None, None)
        );
        // Le mort (racine) n'est pas montré ; l'ordre est celui de création.
        let names: Vec<&str> = s.processes.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["init", "ps2", "bureau", "gpu"]);
        let bureau = &s.processes[2];
        assert_eq!(bureau.pid, 3);
        assert_eq!(bureau.cpu_ns, 750_000_900);
        assert_eq!(bureau.quota_used, 200 * 4096);
        assert_eq!(bureau.quota, 38912 * 4096);
        assert_eq!(bureau.caps, 11);
        assert_eq!(bureau.ipc, None);
        assert_eq!(
            describe(&s),
            "2 cores busy 750/0 per mille, 9 interrupts and 19 calls so far, memory 1200 of 4000 KiB charged, kernel memory 520 KiB, 4 processes: init ps2 bureau gpu"
        );
    }

    /// Sans la page du noyau, sa mémoire est « non mesurée », le reste est là.
    #[test]
    fn a_refused_kernel_page_leaves_its_memory_unmeasured() {
        let kernel = machine();
        kernel.0.borrow_mut().kernel = None;
        let mut source = KernelMetrics::new(kernel.clone());
        source.sample(0);
        second(&kernel);
        let s = source.sample(1000).unwrap();
        assert_eq!(s.mem_kernel, None);
        assert!(describe(&s).contains(", kernel memory not measured, "));
    }

    #[test]
    fn a_refused_capability_or_an_unknown_version_gives_no_sample() {
        let kernel = machine();
        kernel.0.borrow_mut().refuse = true;
        let mut source = KernelMetrics::new(kernel.clone());
        assert_eq!(source.sample(0), None);
        assert_eq!(source.sample(5000), None);
        let kernel = machine();
        kernel.0.borrow_mut().version = 2;
        let mut source = KernelMetrics::new(kernel.clone());
        source.sample(0);
        second(&kernel);
        assert_eq!(source.sample(1000), None);
    }

    #[test]
    fn a_hostile_list_is_bounded_and_names_are_kept_to_their_alphabet() {
        let kernel = machine();
        {
            let mut m = kernel.0.borrow_mut();
            m.processes = (0..400)
                .map(|i| (i, 1, 0, 1, 0, 0, if i == 7 { "A\x1b[2J" } else { "x" }))
                .collect();
            m.cores = vec![[0, 0, 0, 0, 0]; 100];
        }
        let mut source = KernelMetrics::new(kernel.clone());
        source.sample(0);
        let reads = kernel.0.borrow().reads;
        let s = source.sample(1000).unwrap();
        assert_eq!(s.processes.len(), MAX_PROCESSES);
        assert_eq!(s.processes[7].name, "???2?");
        assert_eq!(s.cpu.len(), MAX_CORES);
        // Les lectures de la liste sont bornées : au plus 86 par mesure.
        let per_sample = kernel.0.borrow().reads - reads;
        assert!(
            per_sample <= MAX_CORES + 2 + MAX_PROCESSES / 3 + 1,
            "{per_sample}"
        );
    }
}
