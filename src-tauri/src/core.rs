//! Logika murni MyDevice Linux: parsing /proc, /sys, dan keluaran perintah
//! sistem, plus SHA-256 untuk pencari duplikat.
//!
//! Modul ini sengaja TIDAK bergantung pada Tauri atau crate apa pun, supaya
//! bisa diuji sendiri dengan `rustc --test core.rs` tanpa membangun
//! seluruh aplikasi.

use std::collections::HashMap;
use std::path::{Component, Path};

// ---------------------------------------------------------------- CPU

#[derive(Debug, Clone, PartialEq)]
pub struct CpuTimes {
    pub label: String,
    pub total: u64,
    pub idle: u64,
}

/// Parse baris `cpu`, `cpu0`, ... dari /proc/stat.
pub fn parse_cpu_stat(content: &str) -> Vec<CpuTimes> {
    let mut out = Vec::new();
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let label = match parts.next() {
            Some(l)
                if l == "cpu"
                    || (l.starts_with("cpu") && l[3..].chars().all(|c| c.is_ascii_digit())) =>
            {
                l
            }
            _ => continue,
        };
        let nums: Vec<u64> = parts.filter_map(|p| p.parse::<u64>().ok()).collect();
        if nums.len() < 5 {
            continue;
        }
        // user nice system idle iowait irq softirq steal guest guest_nice
        let total: u64 = nums.iter().sum();
        let idle = nums[3] + nums[4]; // idle + iowait
        out.push(CpuTimes {
            label: label.to_string(),
            total,
            idle,
        });
    }
    out
}

/// Persentase sibuk antara dua sampel. 0 bila tidak ada selang waktu.
pub fn cpu_percent(prev: &CpuTimes, cur: &CpuTimes) -> f64 {
    let total_delta = cur.total.saturating_sub(prev.total);
    let idle_delta = cur.idle.saturating_sub(prev.idle);
    if total_delta == 0 {
        return 0.0;
    }
    let busy = total_delta.saturating_sub(idle_delta) as f64;
    (busy / total_delta as f64 * 100.0).clamp(0.0, 100.0)
}

/// Model CPU dari /proc/cpuinfo (baris "model name" pertama).
pub fn parse_cpu_model(cpuinfo: &str) -> Option<String> {
    for line in cpuinfo.lines() {
        if let Some((key, value)) = line.split_once(':') {
            if key.trim() == "model name" {
                let v = value.trim();
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

/// Frekuensi MHz dari /proc/cpuinfo (baris "cpu MHz" pertama), bila ada.
pub fn parse_cpu_mhz(cpuinfo: &str) -> Option<f64> {
    for line in cpuinfo.lines() {
        if let Some((key, value)) = line.split_once(':') {
            if key.trim() == "cpu MHz" {
                if let Ok(v) = value.trim().parse::<f64>() {
                    if v > 0.0 {
                        return Some(v);
                    }
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------- Memori

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MemInfo {
    pub total_kb: u64,
    pub available_kb: u64,
    pub free_kb: u64,
    pub buffers_kb: u64,
    pub cached_kb: u64,
    pub swap_total_kb: u64,
    pub swap_free_kb: u64,
}

pub fn parse_meminfo(content: &str) -> MemInfo {
    let mut m = MemInfo::default();
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let key = match parts.next() {
            Some(k) => k,
            None => continue,
        };
        let value: u64 = match parts.next().and_then(|v| v.parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        match key {
            "MemTotal:" => m.total_kb = value,
            "MemAvailable:" => m.available_kb = value,
            "MemFree:" => m.free_kb = value,
            "Buffers:" => m.buffers_kb = value,
            "Cached:" => m.cached_kb = value,
            "SwapTotal:" => m.swap_total_kb = value,
            "SwapFree:" => m.swap_free_kb = value,
            _ => {}
        }
    }
    if m.available_kb == 0 {
        // Kernel lama tanpa MemAvailable: perkiraan kasar.
        m.available_kb = m.free_kb + m.buffers_kb + m.cached_kb;
    }
    m
}

// ---------------------------------------------------------------- Umum

/// (uptime_detik, idle_detik) dari /proc/uptime.
pub fn parse_uptime(content: &str) -> Option<(f64, f64)> {
    let mut parts = content.split_whitespace();
    let up: f64 = parts.next()?.parse().ok()?;
    let idle: f64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    Some((up, idle))
}

/// Load average 1/5/15 menit dari /proc/loadavg.
pub fn parse_loadavg(content: &str) -> Option<(f64, f64, f64)> {
    let mut parts = content.split_whitespace();
    let a: f64 = parts.next()?.parse().ok()?;
    let b: f64 = parts.next()?.parse().ok()?;
    let c: f64 = parts.next()?.parse().ok()?;
    Some((a, b, c))
}

/// PRETTY_NAME (atau NAME) dari /etc/os-release.
pub fn parse_os_release(content: &str) -> Option<String> {
    let mut name: Option<String> = None;
    for line in content.lines() {
        if let Some((key, value)) = line.split_once('=') {
            let v = value.trim().trim_matches('"').to_string();
            match key.trim() {
                "PRETTY_NAME" => return Some(v),
                "NAME" => name = Some(v),
                _ => {}
            }
        }
    }
    name
}

// ---------------------------------------------------------------- Jaringan

#[derive(Debug, Clone, PartialEq)]
pub struct NetDev {
    pub name: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

/// Parse /proc/net/dev. Kolom: rx bytes ... tx bytes (kolom ke-9 sesudah nama).
pub fn parse_net_dev(content: &str) -> Vec<NetDev> {
    let mut out = Vec::new();
    for line in content.lines() {
        let (name, rest) = match line.split_once(':') {
            Some(pair) => pair,
            None => continue,
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        let nums: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|p| p.parse::<u64>().ok())
            .collect();
        if nums.len() < 16 {
            continue;
        }
        out.push(NetDev {
            name: name.to_string(),
            rx_bytes: nums[0],
            tx_bytes: nums[8],
        });
    }
    out
}

// ---------------------------------------------------------------- Disk I/O

#[derive(Debug, Clone, PartialEq)]
pub struct DiskIo {
    pub name: String,
    pub read_sectors: u64,
    pub write_sectors: u64,
}

/// Apakah nama perangkat ini disk utuh (bukan partisi)?
/// sda, vdb, nvme0n1, mmcblk0 -> ya; sda1, nvme0n1p2, mmcblk0p1 -> tidak.
pub fn is_whole_disk(name: &str) -> bool {
    if let Some(rest) = name.strip_prefix("nvme") {
        // nvme<ctrl>n<ns> tanpa p<partisi>
        if let Some((ctrl, ns)) = rest.split_once('n') {
            return !ctrl.is_empty()
                && ctrl.chars().all(|c| c.is_ascii_digit())
                && !ns.is_empty()
                && ns.chars().all(|c| c.is_ascii_digit());
        }
        return false;
    }
    if let Some(rest) = name.strip_prefix("mmcblk") {
        return !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
    }
    for prefix in ["sd", "vd", "hd", "xvd"] {
        if let Some(rest) = name.strip_prefix(prefix) {
            return rest.len() == 1 && rest.chars().all(|c| c.is_ascii_lowercase());
        }
    }
    false
}

/// Parse /proc/diskstats, hanya disk utuh.
pub fn parse_diskstats(content: &str) -> Vec<DiskIo> {
    let mut out = Vec::new();
    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 14 {
            continue;
        }
        let name = parts[2];
        if !is_whole_disk(name) {
            continue;
        }
        let read_sectors: u64 = parts[5].parse().unwrap_or(0);
        let write_sectors: u64 = parts[9].parse().unwrap_or(0);
        out.push(DiskIo {
            name: name.to_string(),
            read_sectors,
            write_sectors,
        });
    }
    out
}

// ---------------------------------------------------------------- Partisi (df)

#[derive(Debug, Clone, PartialEq)]
pub struct Partition {
    pub source: String,
    pub fstype: String,
    pub size: u64,
    pub used: u64,
    pub avail: u64,
    pub target: String,
}

const REAL_FSTYPES: &[&str] = &[
    "ext2", "ext3", "ext4", "btrfs", "xfs", "vfat", "exfat", "ntfs", "ntfs3", "f2fs", "zfs", "jfs",
    "reiserfs", "overlay",
];

/// Parse keluaran `df -B1 --output=source,fstype,size,used,avail,target`.
/// Target boleh mengandung spasi.
pub fn parse_df(content: &str) -> Vec<Partition> {
    let mut out: Vec<Partition> = Vec::new();
    for (i, line) in content.lines().enumerate() {
        if i == 0 {
            continue; // header
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 {
            continue;
        }
        let fstype = parts[1];
        if !REAL_FSTYPES.contains(&fstype) {
            continue;
        }
        let size: u64 = parts[2].parse().unwrap_or(0);
        let used: u64 = parts[3].parse().unwrap_or(0);
        let avail: u64 = parts[4].parse().unwrap_or(0);
        if size == 0 {
            continue;
        }
        let target = parts[5..].join(" ");
        if out.iter().any(|p: &Partition| p.target == target) {
            continue;
        }
        out.push(Partition {
            source: parts[0].to_string(),
            fstype: fstype.to_string(),
            size,
            used,
            avail,
            target,
        });
    }
    out.sort_by(|a, b| a.target.cmp(&b.target));
    out
}

/// Mount overlay/container (Waydroid, Docker, snap, …) yang ukurannya sama
/// dengan disk utama dan hanya membuat daftar partisi berantakan.
pub fn is_container_mount(source: &str, fstype: &str, target: &str) -> bool {
    if fstype == "overlay" || fstype == "squashfs" {
        return true;
    }
    let prefixes = [
        "/var/lib/waydroid",
        "/var/lib/docker",
        "/var/lib/containers",
        "/run/containers",
        "/snap/",
        "/var/snap/",
    ];
    if prefixes.iter().any(|pre| target.starts_with(pre)) {
        return true;
    }
    source == "overlay" || source.starts_with("/dev/loop")
}

/// Antarmuka jaringan fisik (Wi-Fi/Ethernet) vs virtual (bridge/veth/tunnel).
/// Nama predictable systemd: enp3s0/eno1 (Ethernet), wlp2s0 (Wi-Fi);
/// nama klasik: eth0, wlan0. Sisanya (lxbr0, waydroid0, veth*, docker0,
/// virbr0, tun*, wg*, tailscale0) dianggap virtual.
pub fn is_physical_iface(name: &str) -> bool {
    [
        "enp", "eno", "ens", "enx", "eth", "wlp", "wlo", "wlan", "wwp", "wwan",
    ]
    .iter()
    .any(|pre| name.starts_with(pre))
}

pub fn is_virtual_iface(name: &str) -> bool {
    !is_physical_iface(name)
}

// ---------------------------------------------------------------- Proses

#[derive(Debug, Clone, PartialEq)]
pub struct ProcStat {
    pub pid: i32,
    pub comm: String,
    pub utime_ticks: u64,
    pub stime_ticks: u64,
    pub starttime_ticks: u64,
    pub rss_pages: i64,
}

/// Parse /proc/<pid>/stat. Nama proses (comm) bisa mengandung spasi dan
/// tanda kurung, jadi ambil teks di antara '(' pertama dan ')' terakhir.
pub fn parse_proc_stat(content: &str) -> Option<ProcStat> {
    let open = content.find('(')?;
    let close = content.rfind(')')?;
    if close <= open {
        return None;
    }
    let pid: i32 = content[..open].trim().parse().ok()?;
    let comm = content[open + 1..close].to_string();
    // Sesudah comm: state(3) ppid(4) ... utime(14) stime(15) ...
    // starttime(22) vsize(23) rss(24). Indeks token = nomor_field - 3.
    let rest: Vec<&str> = content[close + 1..].split_whitespace().collect();
    if rest.len() < 22 {
        return None;
    }
    let utime_ticks: u64 = rest[11].parse().ok()?;
    let stime_ticks: u64 = rest[12].parse().ok()?;
    let starttime_ticks: u64 = rest[19].parse().ok()?;
    let rss_pages: i64 = rest[21].parse().unwrap_or(0);
    Some(ProcStat {
        pid,
        comm,
        utime_ticks,
        stime_ticks,
        starttime_ticks,
        rss_pages,
    })
}

/// UID nyata dari /proc/<pid>/status (baris "Uid:\t<real>\t<eff>...").
pub fn parse_status_uid(content: &str) -> Option<u32> {
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            return rest.split_whitespace().next()?.parse().ok();
        }
    }
    None
}

/// Peta uid -> username dari /etc/passwd.
pub fn parse_passwd(content: &str) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    for line in content.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() >= 3 {
            if let Ok(uid) = parts[2].parse::<u32>() {
                map.entry(uid).or_insert_with(|| parts[0].to_string());
            }
        }
    }
    map
}

/// argv[0] dari isi /proc/<pid>/cmdline (dipisah NUL).
pub fn parse_cmdline_argv0(content: &str) -> Option<String> {
    let first = content.split('\0').next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(first.to_string())
    }
}

/// Pilih nama proses paling utuh: comm terpotong 15 karakter oleh kernel,
/// jadi kandidat dari argv[0] (judul proses, mis. "Isolated Web Content")
/// atau basename exe (mis. "WebKitWebProcess") dipakai bila lebih panjang
/// dan masuk akal. Nama generik interpreter tidak menggantikan comm yang
/// lebih spesifik kecuali memang lebih panjang.

/// Nama tampilan proses dari comm + cmdline penuh + path exe.
///
/// Proses konten Firefox menyetel judulnya sendiri dan judul itu ikut
/// terpotong 15 karakter ("Isolated Web Co"), jadi argv[0] pun tidak
/// membantu. Bila exe/argv[0] jelas Firefox dan argumennya menunjukkan
/// proses anak (`-contentproc`) atau judul anak yang dikenal, tampilkan
/// nama lengkapnya. Proses non-Firefox tidak ditebak.
pub fn resolve_process_name(comm: &str, cmdline: &str, exe_path: Option<&str>) -> String {
    let args: Vec<&str> = cmdline
        .split('\0')
        .map(|a| a.trim())
        .filter(|a| !a.is_empty())
        .collect();
    let argv0 = args.first().copied();
    let exe_base = exe_path.and_then(|p| p.rsplit('/').next());
    let argv0_base = argv0.map(|a| a.rsplit('/').next().unwrap_or(a));
    let is_firefox = [exe_base, argv0_base]
        .into_iter()
        .flatten()
        .any(|name| name == "firefox" || name == "firefox-bin")
        || exe_path.is_some_and(|p| p.contains("/firefox/"))
        || argv0.is_some_and(|a| a.contains("/firefox/"));
    if is_firefox {
        let title = argv0.unwrap_or(comm).trim();
        // Judul anak Firefox yang dikenal. comm (dan kadang argv[0])
        // terpotong 15 karakter oleh kernel, jadi bentuk terpotongnya
        // ("Isolated Web Co", "Isolated Servic", "Privileged Cont")
        // ikut dicocokkan dari 15 karakter pertama judul utuh.
        let known_child = [
            "Isolated Web Content",
            "Isolated Service",
            "Privileged Content",
            "Web Content",
            "WebExtensions",
            "RDD Process",
            "Socket Process",
            "Utility Process",
            "GPU Process",
            "VR Process",
            "GMPlugin Process",
        ];
        for known in known_child {
            let truncated: String = known.chars().take(15).collect();
            if comm == known || title == known || comm == truncated || title == truncated {
                return format!("Firefox ({})", known);
            }
        }
        if args.contains(&"-contentproc") {
            return "Firefox (Web Content)".to_string();
        }
    }
    best_process_name(comm, argv0, exe_base)
}

pub fn best_process_name(comm: &str, argv0: Option<&str>, exe_basename: Option<&str>) -> String {
    let mut best = comm.to_string();
    if let Some(argv0) = argv0 {
        let candidate = if argv0.contains('/') {
            argv0.rsplit('/').next().unwrap_or(argv0)
        } else {
            argv0
        }
        .trim();
        // Judul proses boleh mengandung spasi; tolak yang jelas-jelas
        // baris perintah penuh (terlalu panjang / diawali tanda hubung).
        if candidate.len() > best.len() && candidate.len() <= 64 && !candidate.starts_with('-') {
            best = candidate.to_string();
        }
    }
    if let Some(exe) = exe_basename {
        let candidate = exe.trim();
        if candidate.len() > best.len() && candidate.len() <= 64 {
            best = candidate.to_string();
        }
    }
    best
}

/// Penilaian izin folder home. 750 adalah default umum Mint (grup boleh
/// baca/akses, pengguna lain tidak) dan dianggap OK; yang masalah adalah
/// grup/pengguna lain bisa menulis, atau pengguna lain bisa mengakses.
/// Mengembalikan ("ok"|"warn"|"bad", saran_chmod_bila_perlu).
pub fn home_perm_status(mode: u32) -> (&'static str, Option<&'static str>) {
    let mode = mode & 0o777;
    if mode & 0o022 != 0 {
        ("bad", Some("chmod 750 ~"))
    } else if mode & 0o007 != 0 {
        ("warn", Some("chmod 750 ~"))
    } else {
        ("ok", None)
    }
}

// ---------------------------------------------------------------- Port (ss)

#[derive(Debug, Clone, PartialEq)]
pub struct ListeningPort {
    /// "tcp" atau "udp" (tcp6/udp6 dinormalkan).
    pub proto: String,
    pub address: String,
    pub port: u16,
    pub loopback: bool,
    /// "loopback" | "all" (0.0.0.0/::) | "private" (alamat LAN/bridge/
    /// link-local tertentu) | "public".
    pub scope: String,
}

/// Klasifikasi jangkauan alamat bind.
pub fn address_scope(address: &str) -> &'static str {
    let addr = address.trim().trim_start_matches('[').trim_end_matches(']');
    if addr == "0.0.0.0" || addr == "::" || addr == "*" {
        return "all";
    }
    if addr.starts_with("127.") || addr == "::1" {
        return "loopback";
    }
    // IPv4 privat / link-local / CGNAT: terikat di antarmuka tertentu
    // (mis. bridge Waydroid/Docker 192.168.x), belum tentu internet.
    let octets: Vec<u32> = addr
        .split('.')
        .filter_map(|o| o.parse::<u32>().ok())
        .collect();
    if octets.len() == 4 {
        let (a, b) = (octets[0], octets[1]);
        if a == 10
            || (a == 172 && (16..=31).contains(&b))
            || (a == 192 && b == 168)
            || (a == 169 && b == 254)
            || (a == 100 && (64..=127).contains(&b))
        {
            return "private";
        }
        return "public";
    }
    let lower = addr.to_lowercase();
    if lower.starts_with("fe8")
        || lower.starts_with("fe9")
        || lower.starts_with("fea")
        || lower.starts_with("feb")
        || lower.starts_with("fc")
        || lower.starts_with("fd")
    {
        return "private";
    }
    "public"
}

fn peer_is_wildcard(peer: &str) -> bool {
    peer == "*:*"
        || peer == "0.0.0.0:*"
        || peer == "[::]:*"
        || peer.ends_with(":*") && (peer.starts_with('*') || peer.contains("::"))
}

/// Parse keluaran `ss -tulnH`.
///
/// Hanya socket yang benar-benar listening: TCP harus berstatus LISTEN,
/// UDP harus tidak terhubung ke peer tertentu (peer wildcard). Tanpa
/// saringan ini, ratusan socket UDP ephemeral milik browser/DNS (status
/// UNCONN tetapi peer-nya alamat server) ikut terhitung sebagai "port
/// terbuka" — itulah bug laporan "318 port" di v0.1.0.
pub fn parse_ss_listening(content: &str) -> Vec<ListeningPort> {
    let mut out: Vec<ListeningPort> = Vec::new();
    for line in content.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 {
            continue;
        }
        let proto = match parts[0] {
            "tcp" | "tcp6" => "tcp",
            "udp" | "udp6" => "udp",
            _ => continue,
        };
        let state = parts[1];
        let local = parts[4];
        let peer = parts[5];
        if proto == "tcp" && state != "LISTEN" {
            continue;
        }
        if proto == "udp" && !peer_is_wildcard(peer) {
            continue;
        }
        let (addr, port_str) = match local.rsplit_once(':') {
            Some(pair) => pair,
            None => continue,
        };
        let port: u16 = match port_str.parse() {
            Ok(p) if p > 0 => p,
            _ => continue,
        };
        let address = addr
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_string();
        let scope = address_scope(&address).to_string();
        let entry = ListeningPort {
            proto: proto.to_string(),
            address,
            port,
            loopback: scope == "loopback",
            scope,
        };
        if !out.contains(&entry) {
            out.push(entry);
        }
    }
    out.sort_by(|a, b| (a.port, &a.proto, &a.address).cmp(&(b.port, &b.proto, &b.address)));
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct PortSummary {
    pub proto: String,
    pub port: u16,
    /// Scope terluas di antara alamat-alamat port ini:
    /// public > all > private > loopback.
    pub scope: String,
    pub addresses: Vec<String>,
}

fn scope_rank(scope: &str) -> u32 {
    match scope {
        "public" => 3,
        "all" => 2,
        "private" => 1,
        _ => 0,
    }
}

/// Gabungkan socket per (proto, port): binding IPv4+IPv6 dan per-alamat
/// untuk port yang sama dihitung satu. Inilah angka yang masuk akal
/// dilaporkan sebagai "port listening unik".
pub fn summarize_ports(ports: &[ListeningPort]) -> Vec<PortSummary> {
    let mut out: Vec<PortSummary> = Vec::new();
    for p in ports {
        if let Some(existing) = out
            .iter_mut()
            .find(|s| s.proto == p.proto && s.port == p.port)
        {
            if scope_rank(&p.scope) > scope_rank(&existing.scope) {
                existing.scope = p.scope.clone();
            }
            if !existing.addresses.contains(&p.address) {
                existing.addresses.push(p.address.clone());
            }
        } else {
            out.push(PortSummary {
                proto: p.proto.clone(),
                port: p.port,
                scope: p.scope.clone(),
                addresses: vec![p.address.clone()],
            });
        }
    }
    out.sort_by(|a, b| (a.port, &a.proto).cmp(&(b.port, &b.proto)));
    out
}

// ---------------------------------------------------------------- Skor keamanan

/// Skor 0..100 dari cek berbobot. Status: Some(true)=lulus penuh,
/// Some(false)=gagal, None=tidak diketahui (dikeluarkan dari hitungan).
/// Cek "peringatan" diwakili pemanggil sebagai dua entri setengah bobot
/// bila perlu; di sini sederhana: (bobot, nilai 0.0..=1.0 atau None).
pub fn security_score(checks: &[(u32, Option<f64>)]) -> Option<u32> {
    let mut weighted = 0.0f64;
    let mut total_weight = 0u32;
    for (weight, value) in checks {
        if *weight == 0 {
            continue;
        }
        if let Some(v) = value {
            weighted += *weight as f64 * v.clamp(0.0, 1.0);
            total_weight += weight;
        }
    }
    if total_weight == 0 {
        return None;
    }
    Some((weighted / total_weight as f64 * 100.0).round() as u32)
}

// ---------------------------------------------------------------- Path & teks

/// Apakah `path` berada di dalam `base` (keduanya diasumsikan sudah
/// dikanonikalisasi pemanggil)? Perbandingan per komponen, bukan awalan teks,
/// supaya /home/agus2 tidak dianggap di dalam /home/agus.
pub fn is_within(base: &Path, path: &Path) -> bool {
    let base_parts: Vec<Component> = base.components().collect();
    let path_parts: Vec<Component> = path.components().collect();
    path_parts.len() >= base_parts.len() && path_parts[..base_parts.len()] == base_parts[..]
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Format epoch detik (UTC) menjadi "YYYY-MM-DD HH:MM:SS".
/// Konversi hari->tanggal memakai algoritma civil-from-days.
pub fn format_timestamp_utc(epoch_secs: i64) -> String {
    let days = epoch_secs.div_euclid(86_400);
    let secs = epoch_secs.rem_euclid(86_400);
    // Algoritma Howard Hinnant, digeser ke epoch 1970-01-01.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        year,
        m,
        d,
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

// ---------------------------------------------------------------- SHA-256
// Implementasi SHA-256 (FIPS 180-4) murni std, untuk pencari duplikat,
// supaya tidak perlu crate tambahan. Diverifikasi unit test vektor resmi.

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffer_len: usize,
    total_len: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    pub fn new() -> Self {
        Sha256 {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buffer: [0u8; 64],
            buffer_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buffer_len > 0 {
            let take = (64 - self.buffer_len).min(data.len());
            self.buffer[self.buffer_len..self.buffer_len + take].copy_from_slice(&data[..take]);
            self.buffer_len += take;
            data = &data[take..];
            if self.buffer_len == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffer_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.compress(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buffer_len = data.len();
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h) = (
            self.state[0],
            self.state[1],
            self.state[2],
            self.state[3],
            self.state[4],
            self.state[5],
            self.state[6],
            self.state[7],
        );
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }

    pub fn finalize_hex(mut self) -> String {
        let bit_len = self.total_len.wrapping_mul(8);
        // Padding: 0x80, nol sampai 56 mod 64, lalu panjang bit 64-bit.
        self.update(&[0x80]);
        while self.buffer_len != 56 {
            self.update(&[0]);
        }
        // Tulis panjang tanpa mengubah total_len lebih jauh: update() akan
        // menambah total_len, tapi bit_len sudah disimpan di atas.
        self.update(&bit_len.to_be_bytes());
        let mut out = String::with_capacity(64);
        for word in self.state {
            out.push_str(&format!("{:08x}", word));
        }
        out
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize_hex()
}

// ------------------------------------------------------------ tray/autostart

/// Apakah argumen baris perintah meminta mulai tersembunyi di tray
/// (dipakai file autostart: `Exec=... --minimized`).
pub fn wants_minimized(args: &[String]) -> bool {
    args.iter().any(|a| a == "--minimized")
}

/// Kutip satu argumen untuk kunci `Exec=` file .desktop (spesifikasi
/// freedesktop): argumen berkarakter khusus dibungkus tanda kutip ganda
/// dan `"` `\`` `$` `\` di-escape; `%` selalu digandakan menjadi `%%`
/// supaya tidak ditafsirkan sebagai field code.
pub fn desktop_exec_quote(arg: &str) -> String {
    let needs_quote = arg.is_empty()
        || arg.chars().any(|c| {
            matches!(
                c,
                ' ' | '\t'
                    | '\n'
                    | '"'
                    | '\''
                    | '\\'
                    | '>'
                    | '<'
                    | '~'
                    | '|'
                    | '&'
                    | ';'
                    | '$'
                    | '*'
                    | '?'
                    | '#'
                    | '('
                    | ')'
                    | '`'
            )
        });
    let mut out = String::new();
    if needs_quote {
        out.push('"');
    }
    for c in arg.chars() {
        match c {
            '%' => out.push_str("%%"),
            '"' | '`' | '$' | '\\' if needs_quote => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    if needs_quote {
        out.push('"');
    }
    out
}

/// Isi file `~/.config/autostart/mydevice-linux.desktop`.
/// `exec_path` adalah path executable saat ini; aplikasi dijalankan
/// dengan `--minimized` supaya mulai tersembunyi di tray.
pub fn autostart_desktop_content(exec_path: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=MyDevice Linux\n\
         Comment=Monitor sistem, pembersih aman, dan audit keamanan lokal\n\
         Exec={} --minimized\n\
         Icon=mydevice-linux\n\
         Terminal=false\n\
         Categories=Utility;System;Monitor;\n\
         X-GNOME-Autostart-enabled=true\n",
        desktop_exec_quote(exec_path)
    )
}

/// Baca nilai satu kunci dari isi file .desktop (untuk uji parse balik
/// dan pemeriksaan status). Mengembalikan nilai mentah sesudah `=`.
pub fn parse_desktop_value<'a>(content: &'a str, key: &str) -> Option<&'a str> {
    content.lines().find_map(|line| {
        let (k, v) = line.split_once('=')?;
        if k.trim() == key {
            Some(v.trim())
        } else {
            None
        }
    })
}

// ---------------------------------------------------------------- Test

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn cpu_stat_dan_persen() {
        let sample = "cpu  100 0 100 800 0 0 0 0 0 0\ncpu0 50 0 50 400 0 0 0 0 0 0\nintr 123\n";
        let parsed = parse_cpu_stat(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].label, "cpu");
        assert_eq!(parsed[0].total, 1000);
        assert_eq!(parsed[0].idle, 800);
        let later = parse_cpu_stat("cpu  200 0 200 1600 0 0 0 0 0 0\n");
        // total +1000, idle +800 -> sibuk 20%
        assert!((cpu_percent(&parsed[0], &later[0]) - 20.0).abs() < 0.001);
        assert_eq!(cpu_percent(&parsed[0], &parsed[0]), 0.0);
    }

    #[test]
    fn meminfo_dan_lainnya() {
        let m = parse_meminfo(
            "MemTotal:       16384000 kB\nMemFree:         1024000 kB\nMemAvailable:    8192000 kB\nBuffers:          512000 kB\nCached:          2048000 kB\nSwapTotal:       2097152 kB\nSwapFree:        2097152 kB\n",
        );
        assert_eq!(m.total_kb, 16_384_000);
        assert_eq!(m.available_kb, 8_192_000);
        assert_eq!(m.swap_total_kb, 2_097_152);

        assert_eq!(
            parse_uptime("12345.67 8901.23\n"),
            Some((12345.67, 8901.23))
        );
        assert_eq!(
            parse_loadavg("0.52 0.58 0.59 1/234 5678\n"),
            Some((0.52, 0.58, 0.59))
        );
        assert_eq!(
            parse_os_release("NAME=\"Linux Mint\"\nPRETTY_NAME=\"Linux Mint 22.1\"\n"),
            Some("Linux Mint 22.1".to_string())
        );
        assert_eq!(
            parse_cpu_model(
                "processor\t: 0\nmodel name\t: Intel(R) Core(TM) i5-7200U\ncpu MHz\t\t: 2712.0\n"
            ),
            Some("Intel(R) Core(TM) i5-7200U".to_string())
        );
        assert_eq!(parse_cpu_mhz("cpu MHz : 2712.5\n"), Some(2712.5));
    }

    #[test]
    fn net_dev_dan_diskstats() {
        let net = parse_net_dev(
            "Inter-|   Receive                                                |  Transmit\n face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed\n    lo: 1000 10 0 0 0 0 0 0 1000 10 0 0 0 0 0 0\n  eth0: 500000 100 0 0 0 0 0 0 250000 90 0 0 0 0 0 0\n",
        );
        assert_eq!(net.len(), 2);
        assert_eq!(net[1].name, "eth0");
        assert_eq!(net[1].rx_bytes, 500_000);
        assert_eq!(net[1].tx_bytes, 250_000);

        assert!(is_whole_disk("sda"));
        assert!(!is_whole_disk("sda1"));
        assert!(is_whole_disk("nvme0n1"));
        assert!(!is_whole_disk("nvme0n1p2"));
        assert!(is_whole_disk("mmcblk0"));
        assert!(!is_whole_disk("mmcblk0p1"));
        assert!(!is_whole_disk("loop0"));

        let disks = parse_diskstats(
            "   8       0 sda 100 0 8000 10 200 0 16000 20 0 30 40\n   8       1 sda1 90 0 7000 9 180 0 15000 18 0 25 35\n 259       0 nvme0n1 100 0 8000 10 200 0 16000 20 0 30 40\n",
        );
        assert_eq!(disks.len(), 2);
        assert_eq!(disks[0].read_sectors, 8000);
        assert_eq!(disks[0].write_sectors, 16000);
    }

    #[test]
    fn df_parse() {
        let parts = parse_df(
            "Filesystem     Type      1B-blocks        Used   Available Mounted on\n/dev/sda2      ext4    100000000000 40000000000 55000000000 /\ntmpfs          tmpfs      8000000000           0  8000000000 /run\n/dev/sdb1      ntfs3   500000000000 100000000000 400000000000 /media/agus/Data Saya\n",
        );
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].target, "/");
        assert_eq!(parts[1].target, "/media/agus/Data Saya");
        assert_eq!(parts[1].size, 500_000_000_000);
    }

    #[test]
    fn proc_stat_dengan_kurung_di_nama() {
        // comm mengandung spasi + kurung: "(Web Content)" gaya Firefox,
        // plus nama jahat "a)b (c".
        let line = "1234 (a)b (c) S 1 1234 1234 0 -1 4194560 100 0 0 0 500 300 0 0 20 0 5 0 99999 1000000 2500";
        let p = parse_proc_stat(line).expect("harus terparse");
        assert_eq!(p.pid, 1234);
        assert_eq!(p.comm, "a)b (c");
        assert_eq!(p.utime_ticks, 500);
        assert_eq!(p.stime_ticks, 300);
        assert_eq!(p.starttime_ticks, 99999);
        assert_eq!(p.rss_pages, 2500);

        assert_eq!(
            parse_status_uid("Name:\tx\nUid:\t1000\t1000\t1000\t1000\n"),
            Some(1000)
        );
        let passwd = parse_passwd(
            "root:x:0:0:root:/root:/bin/bash\nagus:x:1000:1000:Agus:/home/agus:/bin/bash\n",
        );
        assert_eq!(passwd.get(&1000).map(|s| s.as_str()), Some("agus"));
    }

    #[test]
    fn ss_parse() {
        let ports = parse_ss_listening(
            "tcp LISTEN 0 4096 127.0.0.1:631 0.0.0.0:*\ntcp LISTEN 0 128 0.0.0.0:22 0.0.0.0:*\nudp UNCONN 0 0 [::1]:323 [::]:*\ntcp LISTEN 0 4096 [::]:80 [::]:*\n",
        );
        assert_eq!(ports.len(), 4);
        assert_eq!(ports[0].port, 22);
        assert!(!ports[0].loopback);
        assert_eq!(ports[0].scope, "all");
        let cups = ports.iter().find(|p| p.port == 631).unwrap();
        assert!(cups.loopback);
        let ntp = ports.iter().find(|p| p.port == 323).unwrap();
        assert!(ntp.loopback);
        assert_eq!(ntp.address, "::1");
    }

    #[test]
    fn ss_udp_ephemeral_dan_duplikat() {
        // Regresi v0.1.0 "318 port": socket UDP terhubung (peer tertentu)
        // dan TCP non-LISTEN tidak boleh terhitung; binding ganda
        // IPv4/IPv6 + per-alamat untuk port sama digabung jadi satu.
        let sample = concat!(
            "udp UNCONN 0 0 192.168.1.10:53123 8.8.8.8:53\n",
            "udp UNCONN 0 0 192.168.1.10:41234 1.1.1.1:53\n",
            "tcp ESTAB 0 0 192.168.1.10:44000 93.184.216.34:443\n",
            "udp UNCONN 0 0 192.168.240.1:53 0.0.0.0:*\n",
            "udp UNCONN 0 0 192.168.240.1:53 0.0.0.0:*\n",
            "udp UNCONN 0 0 [fe80::1%lxbr0]:53 [::]:*\n",
            "tcp LISTEN 0 128 0.0.0.0:22 0.0.0.0:*\n",
            "tcp LISTEN 0 128 [::]:22 [::]:*\n",
            "tcp LISTEN 0 128 127.0.0.1:631 0.0.0.0:*\n",
            "udp UNCONN 0 0 0.0.0.0:67 0.0.0.0:*\n",
        );
        let ports = parse_ss_listening(sample);
        // 53/udp x2 alamat, 22/tcp x2, 631/tcp, 67/udp = 6 socket.
        assert_eq!(ports.len(), 6);
        let summary = summarize_ports(&ports);
        // Unik (proto,port): 22/tcp, 53/udp, 67/udp, 631/tcp.
        assert_eq!(summary.len(), 4);
        let dns = summary.iter().find(|s| s.port == 53).unwrap();
        assert_eq!(dns.proto, "udp");
        assert_eq!(dns.scope, "private");
        assert_eq!(dns.addresses.len(), 2);
        let ssh = summary.iter().find(|s| s.port == 22).unwrap();
        assert_eq!(ssh.scope, "all");
        assert_eq!(ssh.addresses.len(), 2);
        let exposed: Vec<_> = summary.iter().filter(|s| s.scope != "loopback").collect();
        assert_eq!(exposed.len(), 3);
        assert_eq!(address_scope("192.168.240.1"), "private");
        assert_eq!(address_scope("10.0.0.1"), "private");
        assert_eq!(address_scope("8.8.8.8"), "public");
        assert_eq!(address_scope("::"), "all");
    }

    #[test]
    fn mount_container_dan_iface() {
        assert!(is_container_mount(
            "overlay",
            "overlay",
            "/var/lib/waydroid/rootfs"
        ));
        assert!(is_container_mount(
            "overlay",
            "overlay",
            "/var/lib/waydroid/rootfs/vendor"
        ));
        assert!(is_container_mount(
            "/dev/loop3",
            "squashfs",
            "/snap/core/123"
        ));
        assert!(!is_container_mount("/dev/sdb2", "ext4", "/"));
        assert!(!is_container_mount("/dev/sdb1", "vfat", "/boot/efi"));
        assert!(is_physical_iface("wlp3s0"));
        assert!(is_physical_iface("enp2s0"));
        assert!(is_physical_iface("eth0"));
        assert!(is_virtual_iface("lxbr0"));
        assert!(is_virtual_iface("waydroid0"));
        assert!(is_virtual_iface("vethla5qqp"));
        assert!(is_virtual_iface("docker0"));
    }

    #[test]
    fn nama_proses_dan_izin_home() {
        assert_eq!(
            best_process_name("WebKitWebProces", None, Some("WebKitWebProcess")),
            "WebKitWebProcess"
        );
        assert_eq!(
            best_process_name(
                "Isolated Web Co",
                Some("Isolated Web Content"),
                Some("firefox")
            ),
            "Isolated Web Content"
        );
        assert_eq!(
            best_process_name(
                "firefox-bin",
                Some("/usr/lib/firefox/firefox"),
                Some("firefox")
            ),
            "firefox-bin"
        );
        assert_eq!(best_process_name("cinnamon", None, None), "cinnamon");
        assert_eq!(
            parse_cmdline_argv0("/usr/bin/firefox\0-contentproc\0"),
            Some("/usr/bin/firefox".to_string())
        );
        assert_eq!(parse_cmdline_argv0(""), None);
        // Judul proses konten Firefox terpotong di comm DAN argv[0];
        // exe firefox + -contentproc yang mengidentifikasinya.
        assert_eq!(
            resolve_process_name(
                "Isolated Web Co",
                "Isolated Web Co\0",
                Some("/usr/lib/firefox/firefox")
            ),
            "Firefox (Isolated Web Content)"
        );
        assert_eq!(
            resolve_process_name(
                "Isolated Web Co",
                "/usr/lib/firefox/firefox\0-contentproc\0-childID\0",
                Some("/usr/lib/firefox/firefox-bin")
            ),
            "Firefox (Isolated Web Content)"
        );
        assert_eq!(
            resolve_process_name(
                "Web Content",
                "/usr/bin/firefox\0-contentproc\0",
                Some("/usr/bin/firefox")
            ),
            "Firefox (Web Content)"
        );
        // "Isolated Servic" dari screenshot v0.1.2: judul utuhnya
        // "Isolated Service" (16 karakter, terpotong 15 di comm).
        assert_eq!(
            resolve_process_name(
                "Isolated Servic",
                "Isolated Service\0",
                Some("/usr/lib/firefox/firefox")
            ),
            "Firefox (Isolated Service)"
        );
        assert_eq!(
            resolve_process_name(
                "Isolated Servic",
                "Isolated Servic\0",
                Some("/usr/bin/firefox-bin")
            ),
            "Firefox (Isolated Service)"
        );
        // Tanpa bukti Firefox, judul yang sama tidak ditebak.
        assert_eq!(
            resolve_process_name("Isolated Servic", "Isolated Service\0", None),
            "Isolated Service"
        );
        // Proses utama Firefox dan proses non-Firefox tidak ditebak.
        assert_eq!(
            resolve_process_name(
                "firefox-bin",
                "/usr/lib/firefox/firefox\0",
                Some("/usr/lib/firefox/firefox")
            ),
            "firefox-bin"
        );
        assert_eq!(
            resolve_process_name(
                "Isolated Web Co",
                "Isolated Web Co\0",
                Some("/usr/bin/other")
            ),
            "Isolated Web Co"
        );
        // 750 = default Mint, OK; 755 peringatan; bisa-ditulis-lain masalah.
        assert_eq!(home_perm_status(0o750), ("ok", None));
        assert_eq!(home_perm_status(0o700), ("ok", None));
        assert_eq!(home_perm_status(0o755).0, "warn");
        assert_eq!(home_perm_status(0o775).0, "bad");
        assert_eq!(home_perm_status(0o777).0, "bad");
    }

    #[test]
    fn skor_keamanan() {
        // Semua lulus -> 100; semua gagal -> 0; tidak diketahui dikeluarkan.
        assert_eq!(
            security_score(&[(25, Some(1.0)), (75, Some(1.0))]),
            Some(100)
        );
        assert_eq!(security_score(&[(25, Some(0.0)), (75, Some(0.0))]), Some(0));
        assert_eq!(security_score(&[(25, None), (75, Some(1.0))]), Some(100));
        assert_eq!(security_score(&[(25, None)]), None);
        // Peringatan = 0.5: (25*0.5 + 75*1)/100 = 87.5 -> 88
        assert_eq!(
            security_score(&[(25, Some(0.5)), (75, Some(1.0))]),
            Some(88)
        );
    }

    #[test]
    fn path_dan_teks() {
        assert!(is_within(
            &PathBuf::from("/home/agus"),
            &PathBuf::from("/home/agus")
        ));
        assert!(is_within(
            &PathBuf::from("/home/agus"),
            &PathBuf::from("/home/agus/.cache")
        ));
        assert!(!is_within(
            &PathBuf::from("/home/agus"),
            &PathBuf::from("/home/agus2/.cache")
        ));
        assert!(!is_within(
            &PathBuf::from("/home/agus"),
            &PathBuf::from("/etc")
        ));
        assert_eq!(
            html_escape("<a href=\"x\">&'</a>"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;&lt;/a&gt;"
        );
        assert_eq!(format_timestamp_utc(0), "1970-01-01 00:00:00");
        assert_eq!(format_timestamp_utc(1_760_000_000), "2025-10-09 08:53:20");
        assert_eq!(format_timestamp_utc(1_766_130_000), "2025-12-19 07:40:00");
    }

    #[test]
    fn sha256_vektor_resmi() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // 56 byte: batas padding (harus masuk blok kedua).
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // Streaming per potongan kecil harus sama dengan sekali jalan.
        let data: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
        let mut h = Sha256::new();
        for chunk in data.chunks(7) {
            h.update(chunk);
        }
        assert_eq!(h.finalize_hex(), sha256_hex(&data));
    }

    #[test]
    fn autostart_desktop_dan_argumen() {
        assert!(wants_minimized(&[
            "mydevice-linux".to_string(),
            "--minimized".to_string()
        ]));
        assert!(!wants_minimized(&["mydevice-linux".to_string()]));
        assert!(!wants_minimized(&[]));
        // Path polos tidak dikutip; path berspasi dikutip; % digandakan.
        assert_eq!(
            desktop_exec_quote("/usr/bin/mydevice-linux"),
            "/usr/bin/mydevice-linux"
        );
        assert_eq!(
            desktop_exec_quote("/home/agus/My Apps/mydevice-linux"),
            "\"/home/agus/My Apps/mydevice-linux\""
        );
        assert_eq!(desktop_exec_quote("/home/a%b/app"), "/home/a%%b/app");
        assert_eq!(desktop_exec_quote("/home/a\"b/app"), "\"/home/a\\\"b/app\"");
        let content = autostart_desktop_content("/usr/bin/mydevice-linux");
        assert_eq!(
            parse_desktop_value(&content, "Exec"),
            Some("/usr/bin/mydevice-linux --minimized")
        );
        assert_eq!(
            parse_desktop_value(&content, "X-GNOME-Autostart-enabled"),
            Some("true")
        );
        assert_eq!(
            parse_desktop_value(&content, "Icon"),
            Some("mydevice-linux")
        );
        assert_eq!(parse_desktop_value(&content, "Terminal"), Some("false"));
        assert_eq!(parse_desktop_value(&content, "TidakAda"), None);
        let spaced = autostart_desktop_content("/home/agus/My Apps/mydevice-linux");
        assert_eq!(
            parse_desktop_value(&spaced, "Exec"),
            Some("\"/home/agus/My Apps/mydevice-linux\" --minimized")
        );
    }
}
