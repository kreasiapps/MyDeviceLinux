//! Backend MyDevice Linux (Tauri v2).
//!
//! Semua data dibaca lokal dari /proc, /sys, dan perintah sistem standar
//! (df, ss, systemctl, lspci, powerprofilesctl) yang dipanggil dengan
//! argumen terpisah — tidak ada shell, tidak ada jaringan, tidak ada
//! telemetri, tidak ada sudo.

mod core;

use core::*;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

// ------------------------------------------------------------ state

#[derive(Default)]
struct PrevState {
    cpu: Vec<CpuTimes>,
    net: HashMap<String, (u64, u64)>,
    disk: HashMap<String, (u64, u64)>,
    /// pid -> (total ticks, starttime) untuk delta CPU proses.
    procs: HashMap<i32, (u64, u64)>,
    /// (pid, starttime) -> nama proses utuh. Diisi sekali per proses
    /// (baca cmdline/exe), sesudahnya tidak dibaca lagi tiap refresh.
    name_cache: HashMap<(i32, u64), String>,
    last: Option<Instant>,
    proc_last: Option<Instant>,
}

/// Cache data lambat (v0.1.1): di v0.1.0 setiap refresh 1,5 dtk
/// menjalankan df, membaca /proc/cpuinfo penuh, dan memindai
/// hwmon/power_supply — aplikasi sendiri jadi boros CPU. Sekarang
/// partisi di-cache 30 dtk, baterai/suhu 5 dtk, dan daftar proses
/// dipakai bersama snapshot & halaman Proses (tidak dobel).
#[derive(Default)]
struct SlowCache {
    partitions: Vec<Partition>,
    partitions_at: Option<Instant>,
    battery: Option<Battery>,
    cpu_temp_c: Option<f64>,
    battery_temp_at: Option<Instant>,
    proc_cache: Vec<ProcInfo>,
    proc_cache_at: Option<Instant>,
}

#[derive(Default)]
struct AppState {
    prev: Mutex<PrevState>,
    slow: Mutex<SlowCache>,
    /// Item menu tray (toggle, keluar) disimpan supaya labelnya bisa
    /// mengikuti bahasa UI terakhir lewat perintah set_tray_language.
    tray_items: Mutex<Option<(MenuItem<tauri::Wry>, MenuItem<tauri::Wry>)>>,
    /// true bila ikon tray berhasil dibuat. Tombol tutup jendela hanya
    /// menyembunyikan ke tray bila tray memang ada; bila tidak (mis.
    /// libayatana-appindicator tidak terpasang), X menutup aplikasi
    /// seperti biasa supaya pengguna tidak terjebak tanpa jendela.
    tray_ok: AtomicBool,
}

/// Info yang tidak berubah selama aplikasi jalan: dibaca sekali saja.
#[derive(Clone)]
struct StaticInfo {
    distro: String,
    kernel: String,
    hostname: String,
    user: String,
    home: String,
    cpu_model: String,
    gpu: Option<String>,
    self_pid: i32,
}

fn static_info() -> StaticInfo {
    static INFO: OnceLock<StaticInfo> = OnceLock::new();
    INFO.get_or_init(|| StaticInfo {
        distro: parse_os_release(&read_file("/etc/os-release"))
            .unwrap_or_else(|| "Linux".to_string()),
        kernel: read_file("/proc/sys/kernel/osrelease").trim().to_string(),
        hostname: read_file("/proc/sys/kernel/hostname").trim().to_string(),
        user: std::env::var("USER").unwrap_or_default(),
        home: home_dir().to_string_lossy().to_string(),
        cpu_model: parse_cpu_model(&read_file("/proc/cpuinfo"))
            .unwrap_or_else(|| "CPU tidak dikenal".to_string()),
        gpu: gpu_name(),
        self_pid: std::process::id() as i32,
    })
    .clone()
}

// ------------------------------------------------------------ helper umum

fn read_file(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn home_dir() -> PathBuf {
    if let Ok(h) = std::env::var("HOME") {
        if !h.is_empty() {
            return PathBuf::from(h);
        }
    }
    PathBuf::from("/")
}

fn current_uid() -> Option<u32> {
    parse_status_uid(&read_file("/proc/self/status"))
}

fn passwd_map() -> &'static HashMap<u32, String> {
    static MAP: OnceLock<HashMap<u32, String>> = OnceLock::new();
    MAP.get_or_init(|| parse_passwd(&read_file("/etc/passwd")))
}

fn username_for(uid: u32) -> String {
    passwd_map()
        .get(&uid)
        .cloned()
        .unwrap_or_else(|| uid.to_string())
}

/// Jalankan perintah eksternal, kembalikan stdout bila proses berhasil
/// dijalankan (kode keluar tidak diperiksa; banyak alat sistem memakai
/// kode keluar bukan-nol untuk status "tidak aktif").
fn run_cmd(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    Some(String::from_utf8_lossy(&output.stdout).to_string())
}

fn run_cmd_full(program: &str, args: &[&str]) -> Option<(bool, String, String)> {
    let output = Command::new(program).args(args).output().ok()?;
    Some((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    ))
}

fn getconf(name: &str, fallback: u64) -> u64 {
    run_cmd("getconf", &[name])
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(fallback)
}

fn ticks_per_second() -> u64 {
    static V: OnceLock<u64> = OnceLock::new();
    *V.get_or_init(|| getconf("CLK_TCK", 100))
}

fn page_size() -> u64 {
    static V: OnceLock<u64> = OnceLock::new();
    *V.get_or_init(|| getconf("PAGESIZE", 4096))
}

fn gpu_name() -> Option<String> {
    static GPU: OnceLock<Option<String>> = OnceLock::new();
    GPU.get_or_init(|| {
        let out = run_cmd("lspci", &[])?;
        for line in out.lines() {
            if line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller")
            {
                // "00:02.0 VGA compatible controller: Intel Corporation ..."
                if let Some((_, rest)) = line.split_once(": ") {
                    return Some(rest.trim().to_string());
                }
            }
        }
        None
    })
    .clone()
}

/// Suhu CPU (derajat C) dari hwmon yang dikenal, fallback thermal zone.
fn cpu_temp_c() -> Option<f64> {
    let preferred = ["coretemp", "k10temp", "zenpower", "cpu_thermal", "acpitz"];
    let mut fallback: Option<f64> = None;
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let dir = entry.path();
            let name = fs::read_to_string(dir.join("name"))
                .unwrap_or_default()
                .trim()
                .to_string();
            // Ambil temp1_input; bila tidak ada, temp*_input pertama.
            let mut candidates: Vec<PathBuf> = Vec::new();
            if let Ok(files) = fs::read_dir(&dir) {
                for f in files.flatten() {
                    let fname = f.file_name().to_string_lossy().to_string();
                    if fname.starts_with("temp") && fname.ends_with("_input") {
                        candidates.push(f.path());
                    }
                }
            }
            candidates.sort();
            for path in candidates {
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Ok(milli) = raw.trim().parse::<f64>() {
                        let c = milli / 1000.0;
                        if (0.0..=130.0).contains(&c) {
                            if preferred.contains(&name.as_str()) {
                                return Some(c);
                            }
                            if fallback.is_none() {
                                fallback = Some(c);
                            }
                        }
                    }
                }
                break; // satu sensor per hwmon cukup
            }
        }
    }
    if fallback.is_some() {
        return fallback;
    }
    if let Ok(entries) = fs::read_dir("/sys/class/thermal") {
        for entry in entries.flatten() {
            let path = entry.path().join("temp");
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(milli) = raw.trim().parse::<f64>() {
                    let c = milli / 1000.0;
                    if (0.0..=130.0).contains(&c) {
                        return Some(c);
                    }
                }
            }
        }
    }
    None
}

#[derive(Serialize, Clone)]
struct Battery {
    percent: u32,
    status: String,
    ac_online: Option<bool>,
}

fn battery() -> Option<Battery> {
    let mut ac_online: Option<bool> = None;
    let mut result: Option<Battery> = None;
    let entries = fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in entries.flatten() {
        let dir = entry.path();
        let kind = fs::read_to_string(dir.join("type"))
            .unwrap_or_default()
            .trim()
            .to_string();
        if kind == "Mains" {
            if let Ok(v) = fs::read_to_string(dir.join("online")) {
                ac_online = Some(v.trim() == "1");
            }
        } else if kind == "Battery" && result.is_none() {
            let percent = fs::read_to_string(dir.join("capacity"))
                .ok()
                .and_then(|v| v.trim().parse::<u32>().ok())?;
            let status = fs::read_to_string(dir.join("status"))
                .unwrap_or_default()
                .trim()
                .to_string();
            result = Some(Battery {
                percent,
                status,
                ac_online: None,
            });
        }
    }
    result.map(|mut b| {
        b.ac_online = ac_online;
        b
    })
}

fn cpu_freq_mhz() -> Option<f64> {
    if let Ok(raw) = fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq") {
        if let Ok(khz) = raw.trim().parse::<f64>() {
            if khz > 0.0 {
                return Some(khz / 1000.0);
            }
        }
    }
    // Fallback /proc/cpuinfo dibaca sekali saja (nilainya statis di
    // mesin tanpa cpufreq sysfs), bukan tiap refresh.
    static FALLBACK: OnceLock<Option<f64>> = OnceLock::new();
    *FALLBACK.get_or_init(|| parse_cpu_mhz(&read_file("/proc/cpuinfo")))
}

fn partitions() -> Vec<Partition> {
    match run_cmd(
        "df",
        &["-B1", "--output=source,fstype,size,used,avail,target"],
    ) {
        Some(out) => parse_df(&out),
        None => Vec::new(),
    }
}

// ------------------------------------------------------------ proses

#[derive(Serialize, Clone)]
struct ProcInfo {
    pid: i32,
    name: String,
    user: String,
    uid: u32,
    cpu_percent: f64,
    mem_bytes: u64,
    is_mine: bool,
    is_self: bool,
}

/// Baca semua proses dan hitung CPU% dari delta terhadap sampel sebelumnya.
/// State diperbarui di sini; pemanggil harus memegang lock prev.
fn collect_processes(prev: &mut PrevState) -> Vec<ProcInfo> {
    let now = Instant::now();
    let elapsed_secs = prev
        .proc_last
        .map(|t| now.duration_since(t).as_secs_f64())
        .unwrap_or(0.0);
    prev.proc_last = Some(now);
    let my_uid = current_uid().unwrap_or(u32::MAX);
    let tps = ticks_per_second() as f64;
    let page = page_size();
    let mut new_prev: HashMap<i32, (u64, u64)> = HashMap::new();
    let mut out: Vec<ProcInfo> = Vec::new();

    let entries = match fs::read_dir("/proc") {
        Ok(e) => e,
        Err(_) => return out,
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let pid: i32 = match name.parse() {
            Ok(p) => p,
            Err(_) => continue,
        };
        let stat_content = match fs::read_to_string(entry.path().join("stat")) {
            Ok(c) => c,
            Err(_) => continue, // proses sudah berakhir
        };
        let stat = match parse_proc_stat(&stat_content) {
            Some(s) => s,
            None => continue,
        };
        // UID dari metadata folder /proc/<pid> (satu stat), bukan
        // membuka+memparse /proc/<pid>/status untuk 300+ proses.
        let uid = entry.metadata().map(|m| m.uid()).unwrap_or(u32::MAX);
        let total_ticks = stat.utime_ticks + stat.stime_ticks;
        new_prev.insert(pid, (total_ticks, stat.starttime_ticks));
        let cpu_percent = if elapsed_secs > 0.05 {
            match prev.procs.get(&pid) {
                // starttime sama = proses yang sama (bukan PID daur ulang).
                Some((prev_ticks, prev_start)) if *prev_start == stat.starttime_ticks => {
                    let delta = total_ticks.saturating_sub(*prev_ticks) as f64;
                    (delta / tps / elapsed_secs * 100.0).clamp(0.0, 6400.0)
                }
                _ => 0.0,
            }
        } else {
            0.0
        };
        let mem_bytes = if stat.rss_pages > 0 {
            stat.rss_pages as u64 * page
        } else {
            0
        };
        // Nama utuh (comm terpotong 15 karakter) hanya dibaca sekali
        // per proses lalu di-cache berdasarkan (pid, starttime).
        let name_key = (pid, stat.starttime_ticks);
        let name = match prev.name_cache.get(&name_key) {
            Some(cached) => cached.clone(),
            None => {
                let cmdline = fs::read(entry.path().join("cmdline"))
                    .map(|b| String::from_utf8_lossy(&b).to_string())
                    .unwrap_or_default();
                let exe_path = fs::read_link(entry.path().join("exe"))
                    .ok()
                    .map(|p| p.to_string_lossy().to_string());
                let resolved = resolve_process_name(&stat.comm, &cmdline, exe_path.as_deref());
                prev.name_cache.insert(name_key, resolved.clone());
                resolved
            }
        };
        out.push(ProcInfo {
            pid,
            name,
            user: username_for(uid),
            uid,
            cpu_percent,
            mem_bytes,
            is_mine: uid == my_uid,
            is_self: pid as u32 == std::process::id(),
        });
    }
    prev.procs = new_prev;
    // Buang cache nama proses yang sudah berakhir.
    let alive: HashSet<(i32, u64)> = prev
        .procs
        .iter()
        .map(|(pid, (_, start))| (*pid, *start))
        .collect();
    prev.name_cache.retain(|key, _| alive.contains(key));
    out.sort_by(|a, b| {
        b.cpu_percent
            .partial_cmp(&a.cpu_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.mem_bytes.cmp(&a.mem_bytes))
    });
    out
}

/// Daftar proses bersama untuk snapshot Ringkasan dan halaman Proses.
/// Bila sampel terakhir < 1,5 dtk, kembalikan cache: selain menghemat
/// CPU, ini mencegah CPU% proses dihitung dari selang milidetik yang
/// hasilnya melonjak-lonjak (bug v0.1.0 saat snapshot + get_processes
/// dipanggil berurutan dalam satu tick).
fn processes_cached(state: &AppState) -> Vec<ProcInfo> {
    {
        let slow = state.slow.lock().unwrap();
        if let Some(at) = slow.proc_cache_at {
            if at.elapsed().as_secs_f64() < 1.5 && !slow.proc_cache.is_empty() {
                return slow.proc_cache.clone();
            }
        }
    }
    let procs = {
        let mut prev = state.prev.lock().unwrap();
        collect_processes(&mut prev)
    };
    let mut slow = state.slow.lock().unwrap();
    slow.proc_cache = procs.clone();
    slow.proc_cache_at = Some(Instant::now());
    procs
}

/// Partisi dari cache 30 dtk (df tidak dijalankan tiap refresh).
fn partitions_cached(state: &AppState, force: bool) -> Vec<Partition> {
    {
        let slow = state.slow.lock().unwrap();
        if !force {
            if let Some(at) = slow.partitions_at {
                if at.elapsed().as_secs() < 30 && !slow.partitions.is_empty() {
                    return slow.partitions.clone();
                }
            }
        }
    }
    let fresh = partitions();
    let mut slow = state.slow.lock().unwrap();
    slow.partitions = fresh.clone();
    slow.partitions_at = Some(Instant::now());
    fresh
}

/// Baterai + suhu dari cache 5 dtk (scan /sys tidak tiap refresh).
fn battery_temp_cached(state: &AppState, force: bool) -> (Option<Battery>, Option<f64>) {
    {
        let slow = state.slow.lock().unwrap();
        if !force {
            if let Some(at) = slow.battery_temp_at {
                if at.elapsed().as_secs() < 5 {
                    return (slow.battery.clone(), slow.cpu_temp_c);
                }
            }
        }
    }
    let fresh_battery = battery();
    let fresh_temp = cpu_temp_c();
    let mut slow = state.slow.lock().unwrap();
    slow.battery = fresh_battery.clone();
    slow.cpu_temp_c = fresh_temp;
    slow.battery_temp_at = Some(Instant::now());
    (fresh_battery, fresh_temp)
}

// ------------------------------------------------------------ snapshot

#[derive(Serialize)]
struct PartitionOut {
    source: String,
    fstype: String,
    size: u64,
    used: u64,
    avail: u64,
    target: String,
    percent: f64,
}

impl From<&Partition> for PartitionOut {
    fn from(p: &Partition) -> Self {
        PartitionOut {
            source: p.source.clone(),
            fstype: p.fstype.clone(),
            size: p.size,
            used: p.used,
            avail: p.avail,
            target: p.target.clone(),
            percent: if p.size > 0 {
                p.used as f64 / p.size as f64 * 100.0
            } else {
                0.0
            },
        }
    }
}

#[derive(Serialize)]
struct NetIface {
    name: String,
    rx_rate: f64,
    tx_rate: f64,
    rx_total: u64,
    tx_total: u64,
    virtual_iface: bool,
}

#[derive(Serialize)]
struct Snapshot {
    distro: String,
    kernel: String,
    hostname: String,
    user: String,
    home: String,
    uptime_secs: f64,
    load: [f64; 3],
    cpu_model: String,
    cpu_percent: f64,
    cpu_cores: Vec<f64>,
    cpu_freq_mhz: Option<f64>,
    cpu_temp_c: Option<f64>,
    mem_total: u64,
    mem_used: u64,
    mem_available: u64,
    swap_total: u64,
    swap_used: u64,
    partitions: Vec<PartitionOut>,
    container_partitions: Vec<PartitionOut>,
    net: Vec<NetIface>,
    net_rx_rate: f64,
    net_tx_rate: f64,
    disk_read_rate: f64,
    disk_write_rate: f64,
    battery: Option<Battery>,
    gpu: Option<String>,
    top_processes: Vec<ProcInfo>,
    process_count: usize,
    self_pid: i32,
}

fn build_snapshot(state: &AppState, force_slow: bool) -> Snapshot {
    let info = static_info();
    let cpu_now = parse_cpu_stat(&read_file("/proc/stat"));
    let mem = parse_meminfo(&read_file("/proc/meminfo"));
    let (uptime_secs, _) = parse_uptime(&read_file("/proc/uptime")).unwrap_or((0.0, 0.0));
    let load = parse_loadavg(&read_file("/proc/loadavg")).unwrap_or((0.0, 0.0, 0.0));
    let net_now: Vec<NetDev> = parse_net_dev(&read_file("/proc/net/dev"))
        .into_iter()
        .filter(|d| d.name != "lo")
        .collect();
    let disk_now = parse_diskstats(&read_file("/proc/diskstats"));

    let mut prev = state.prev.lock().unwrap();
    let now = Instant::now();
    let elapsed = prev
        .last
        .map(|t| now.duration_since(t).as_secs_f64())
        .unwrap_or(0.0);

    // CPU total + per-core
    let prev_by_label: HashMap<&str, &CpuTimes> =
        prev.cpu.iter().map(|c| (c.label.as_str(), c)).collect();
    let mut cpu_percent_total = 0.0;
    let mut cpu_cores: Vec<f64> = Vec::new();
    for cur in &cpu_now {
        let pct = prev_by_label
            .get(cur.label.as_str())
            .map(|p| cpu_percent(p, cur))
            .unwrap_or(0.0);
        if cur.label == "cpu" {
            cpu_percent_total = pct;
        } else {
            cpu_cores.push(pct);
        }
    }

    // Jaringan
    let mut net: Vec<NetIface> = Vec::new();
    let (mut net_rx_rate, mut net_tx_rate) = (0.0f64, 0.0f64);
    for dev in &net_now {
        let (rx_rate, tx_rate) = if elapsed > 0.05 {
            match prev.net.get(&dev.name) {
                Some((prx, ptx)) => (
                    dev.rx_bytes.saturating_sub(*prx) as f64 / elapsed,
                    dev.tx_bytes.saturating_sub(*ptx) as f64 / elapsed,
                ),
                None => (0.0, 0.0),
            }
        } else {
            (0.0, 0.0)
        };
        net.push(NetIface {
            name: dev.name.clone(),
            rx_rate,
            tx_rate,
            rx_total: dev.rx_bytes,
            tx_total: dev.tx_bytes,
            virtual_iface: is_virtual_iface(&dev.name),
        });
    }

    // Total rate hanya dari antarmuka fisik (Wi-Fi/Ethernet) supaya
    // trafik bridge/container tidak terhitung dobel; bila tidak ada
    // antarmuka fisik (mis. VM), pakai semuanya.
    let has_physical = net.iter().any(|n| !n.virtual_iface);
    for n in &net {
        if !has_physical || !n.virtual_iface {
            net_rx_rate += n.rx_rate;
            net_tx_rate += n.tx_rate;
        }
    }

    // Disk I/O (sektor 512 byte)
    let (mut disk_read_rate, mut disk_write_rate) = (0.0f64, 0.0f64);
    if elapsed > 0.05 {
        for d in &disk_now {
            if let Some((pr, pw)) = prev.disk.get(&d.name) {
                disk_read_rate += d.read_sectors.saturating_sub(*pr) as f64 * 512.0 / elapsed;
                disk_write_rate += d.write_sectors.saturating_sub(*pw) as f64 * 512.0 / elapsed;
            }
        }
    }

    prev.cpu = cpu_now;
    prev.net = net_now
        .iter()
        .map(|d| (d.name.clone(), (d.rx_bytes, d.tx_bytes)))
        .collect();
    prev.disk = disk_now
        .iter()
        .map(|d| (d.name.clone(), (d.read_sectors, d.write_sectors)))
        .collect();
    prev.last = Some(now);
    drop(prev);

    let processes = processes_cached(state);
    let process_count = processes.len();
    let top_processes: Vec<ProcInfo> = processes.into_iter().take(8).collect();
    let all_partitions = partitions_cached(state, force_slow);
    let (main_partitions, container_partitions): (Vec<&Partition>, Vec<&Partition>) =
        all_partitions
            .iter()
            .partition(|p| !is_container_mount(&p.source, &p.fstype, &p.target));
    let (battery_now, temp_now) = battery_temp_cached(state, force_slow);

    let mem_total = mem.total_kb * 1024;
    let mem_available = mem.available_kb * 1024;
    Snapshot {
        distro: info.distro.clone(),
        kernel: info.kernel.clone(),
        hostname: info.hostname.clone(),
        user: info.user.clone(),
        home: info.home.clone(),
        uptime_secs,
        load: [load.0, load.1, load.2],
        cpu_model: info.cpu_model.clone(),
        cpu_percent: cpu_percent_total,
        cpu_cores,
        cpu_freq_mhz: cpu_freq_mhz(),
        cpu_temp_c: temp_now,
        mem_total,
        mem_used: mem_total.saturating_sub(mem_available),
        mem_available,
        swap_total: mem.swap_total_kb * 1024,
        swap_used: mem.swap_total_kb.saturating_sub(mem.swap_free_kb) * 1024,
        partitions: main_partitions
            .iter()
            .map(|p| PartitionOut::from(*p))
            .collect(),
        container_partitions: container_partitions
            .iter()
            .map(|p| PartitionOut::from(*p))
            .collect(),
        net,
        net_rx_rate,
        net_tx_rate,
        disk_read_rate,
        disk_write_rate,
        battery: battery_now,
        gpu: info.gpu.clone(),
        top_processes,
        process_count,
        self_pid: info.self_pid,
    }
}

#[tauri::command]
fn get_snapshot(state: tauri::State<'_, AppState>, force_slow: Option<bool>) -> Snapshot {
    build_snapshot(&state, force_slow.unwrap_or(false))
}

#[tauri::command]
fn get_processes(state: tauri::State<'_, AppState>) -> Vec<ProcInfo> {
    let mut procs = processes_cached(&state);
    procs.truncate(400);
    procs
}

#[tauri::command]
fn kill_process(pid: i32) -> Result<String, String> {
    if pid <= 1 {
        return Err("PID tidak valid.".to_string());
    }
    if pid as u32 == std::process::id() {
        return Err("Tidak bisa menghentikan MyDevice Linux sendiri.".to_string());
    }
    let target_uid = fs::read_to_string(format!("/proc/{}/status", pid))
        .ok()
        .and_then(|c| parse_status_uid(&c))
        .ok_or_else(|| "Proses tidak ditemukan (mungkin sudah berakhir).".to_string())?;
    let my_uid = current_uid().ok_or_else(|| "UID pengguna tidak terbaca.".to_string())?;
    if target_uid != my_uid {
        return Err(
            "Proses ini milik pengguna lain; MyDevice Linux hanya menghentikan proses milikmu sendiri (tanpa sudo)."
                .to_string(),
        );
    }
    // SIGTERM: minta proses berhenti baik-baik, bukan SIGKILL paksa.
    match run_cmd_full("kill", &["-TERM", &pid.to_string()]) {
        Some((true, _, _)) => Ok(format!("Sinyal berhenti (SIGTERM) dikirim ke PID {}.", pid)),
        Some((false, _, stderr)) => {
            Err(format!("Gagal menghentikan PID {}: {}", pid, stderr.trim()))
        }
        None => Err("Perintah kill tidak ditemukan.".to_string()),
    }
}

// ------------------------------------------------------------ cleaner
//
// Keamanan cleaner: kategori adalah daftar tetap di backend. Frontend
// hanya mengirim ID kategori; path tidak pernah datang dari frontend.
// Yang dihapus hanya ISI folder kategori, bukan foldernya, tanpa sudo,
// dan symlink tidak diikuti (symlink dihapus sebagai symlink).

struct CleanCategory {
    id: &'static str,
    label: &'static str,
    /// Path relatif terhadap home.
    rel: &'static str,
    note: &'static str,
}

const CLEAN_CATEGORIES: &[CleanCategory] = &[
    CleanCategory {
        id: "trash",
        label: "Sampah (Trash)",
        rel: ".local/share/Trash",
        note: "Isi tempat sampah pengguna. File di dalamnya hilang permanen.",
    },
    CleanCategory {
        id: "thumbnails",
        label: "Cache thumbnail",
        rel: ".cache/thumbnails",
        note: "Pratinjau gambar dari file manager; akan dibuat ulang otomatis.",
    },
    CleanCategory {
        id: "fontconfig",
        label: "Cache fontconfig",
        rel: ".cache/fontconfig",
        note: "Cache daftar font; dibuat ulang otomatis.",
    },
    CleanCategory {
        id: "mesa",
        label: "Cache shader Mesa",
        rel: ".cache/mesa_shader_cache",
        note: "Cache shader grafis; game/aplikasi mungkin kompilasi ulang sekali.",
    },
    CleanCategory {
        id: "flatpak-cache",
        label: "Cache Flatpak",
        rel: ".cache/flatpak",
        note: "Cache unduhan Flatpak (bukan data aplikasi di ~/.var).",
    },
    CleanCategory {
        id: "npm",
        label: "Cache npm",
        rel: ".npm/_cacache",
        note: "Cache paket npm; unduhan berikutnya mengambil ulang dari registry.",
    },
    CleanCategory {
        id: "pip",
        label: "Cache pip",
        rel: ".cache/pip",
        note: "Cache paket Python pip.",
    },
    CleanCategory {
        id: "yarn",
        label: "Cache Yarn",
        rel: ".cache/yarn",
        note: "Cache paket Yarn.",
    },
    CleanCategory {
        id: "cargo-cache",
        label: "Cache registry Cargo",
        rel: ".cargo/registry/cache",
        note: "Arsip .crate hasil unduhan; source hasil ekstrak tidak disentuh.",
    },
    CleanCategory {
        id: "gradle",
        label: "Cache Gradle",
        rel: ".gradle/caches",
        note: "Cache build Gradle; build berikutnya bisa lebih lambat sekali.",
    },
];

const MAX_WALK_ENTRIES: usize = 250_000;

/// Ukuran total isi folder (tanpa mengikuti symlink).
/// Mengembalikan (byte, jumlah_file, terpotong_karena_batas).
fn dir_size(root: &Path) -> (u64, u64, bool) {
    let mut total: u64 = 0;
    let mut files: u64 = 0;
    let mut seen: usize = 0;
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            seen += 1;
            if seen > MAX_WALK_ENTRIES {
                return (total, files, true);
            }
            let path = entry.path();
            let meta = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file() {
                total += meta.len();
                files += 1;
            }
        }
    }
    (total, files, false)
}

#[derive(Serialize)]
struct CleanScanItem {
    id: String,
    label: String,
    path: String,
    note: String,
    exists: bool,
    size_bytes: u64,
    file_count: u64,
    truncated: bool,
    /// false = hanya info (butuh sudo), tidak bisa dieksekusi dari aplikasi.
    executable: bool,
    suggestion: Option<String>,
}

fn cleaner_scan_impl() -> Vec<CleanScanItem> {
    let home = home_dir();
    let mut out: Vec<CleanScanItem> = Vec::new();
    for cat in CLEAN_CATEGORIES {
        let path = home.join(cat.rel);
        let exists = path.is_dir();
        let (size, files, truncated) = if exists {
            dir_size(&path)
        } else {
            (0, 0, false)
        };
        out.push(CleanScanItem {
            id: cat.id.to_string(),
            label: cat.label.to_string(),
            path: path.to_string_lossy().to_string(),
            note: cat.note.to_string(),
            exists,
            size_bytes: size,
            file_count: files,
            truncated,
            executable: true,
            suggestion: None,
        });
    }
    // Kategori sistem: hanya info + saran perintah manual, tidak dieksekusi.
    let journal_size = run_cmd("journalctl", &["--disk-usage"])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    out.push(CleanScanItem {
        id: "journal".to_string(),
        label: "Journal systemd (sistem)".to_string(),
        path: "/var/log/journal".to_string(),
        note: match journal_size {
            Some(s) => format!("Butuh sudo, tidak dieksekusi aplikasi. {}", s),
            None => "Butuh sudo, tidak dieksekusi aplikasi.".to_string(),
        },
        exists: Path::new("/var/log/journal").exists(),
        size_bytes: 0,
        file_count: 0,
        truncated: false,
        executable: false,
        suggestion: Some("sudo journalctl --vacuum-time=14d".to_string()),
    });
    out.push(CleanScanItem {
        id: "apt-cache".to_string(),
        label: "Cache paket APT (sistem)".to_string(),
        path: "/var/cache/apt/archives".to_string(),
        note: "Butuh sudo, tidak dieksekusi aplikasi.".to_string(),
        exists: Path::new("/var/cache/apt/archives").exists(),
        size_bytes: 0,
        file_count: 0,
        truncated: false,
        executable: false,
        suggestion: Some("sudo apt clean".to_string()),
    });
    out
}

#[tauri::command]
async fn cleaner_scan() -> Vec<CleanScanItem> {
    tauri::async_runtime::spawn_blocking(cleaner_scan_impl)
        .await
        .unwrap_or_default()
}

#[derive(Serialize)]
struct CleanResultItem {
    id: String,
    label: String,
    freed_bytes: u64,
    removed_entries: u64,
    errors: u64,
    message: String,
}

fn cleaner_clean_impl(ids: Vec<String>) -> Vec<CleanResultItem> {
    let home = home_dir();
    let home_canon = fs::canonicalize(&home).unwrap_or_else(|_| home.clone());
    let mut out: Vec<CleanResultItem> = Vec::new();
    let mut seen_ids: HashSet<String> = HashSet::new();
    for id in ids {
        if !seen_ids.insert(id.clone()) {
            continue;
        }
        let cat = match CLEAN_CATEGORIES.iter().find(|c| c.id == id) {
            Some(c) => c,
            None => {
                out.push(CleanResultItem {
                    id: id.clone(),
                    label: id,
                    freed_bytes: 0,
                    removed_entries: 0,
                    errors: 1,
                    message: "Kategori tidak dikenal, dilewati.".to_string(),
                });
                continue;
            }
        };
        let path = home.join(cat.rel);
        // Lapisan keamanan terakhir: path kanonis harus di dalam home dan
        // bukan home itu sendiri.
        let canon = match fs::canonicalize(&path) {
            Ok(c) => c,
            Err(_) => {
                out.push(CleanResultItem {
                    id: cat.id.to_string(),
                    label: cat.label.to_string(),
                    freed_bytes: 0,
                    removed_entries: 0,
                    errors: 0,
                    message: "Folder tidak ada, tidak ada yang dibersihkan.".to_string(),
                });
                continue;
            }
        };
        if canon == home_canon || !is_within(&home_canon, &canon) {
            out.push(CleanResultItem {
                id: cat.id.to_string(),
                label: cat.label.to_string(),
                freed_bytes: 0,
                removed_entries: 0,
                errors: 1,
                message: "Path di luar home, ditolak demi keamanan.".to_string(),
            });
            continue;
        }
        let (size_before, _, _) = dir_size(&canon);
        let mut removed: u64 = 0;
        let mut errors: u64 = 0;
        if let Ok(entries) = fs::read_dir(&canon) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                let meta = match fs::symlink_metadata(&entry_path) {
                    Ok(m) => m,
                    Err(_) => {
                        errors += 1;
                        continue;
                    }
                };
                // Symlink dihapus sebagai symlink, targetnya tidak disentuh.
                let result = if meta.is_dir() && !meta.file_type().is_symlink() {
                    fs::remove_dir_all(&entry_path)
                } else {
                    fs::remove_file(&entry_path)
                };
                match result {
                    Ok(_) => removed += 1,
                    Err(_) => errors += 1,
                }
            }
        }
        let (size_after, _, _) = dir_size(&canon);
        out.push(CleanResultItem {
            id: cat.id.to_string(),
            label: cat.label.to_string(),
            freed_bytes: size_before.saturating_sub(size_after),
            removed_entries: removed,
            errors,
            message: if errors == 0 {
                "Bersih.".to_string()
            } else {
                format!(
                    "Selesai dengan {} item gagal dihapus (mungkin sedang dipakai).",
                    errors
                )
            },
        });
    }
    out
}

#[tauri::command]
async fn cleaner_clean(ids: Vec<String>) -> Vec<CleanResultItem> {
    tauri::async_runtime::spawn_blocking(move || cleaner_clean_impl(ids))
        .await
        .unwrap_or_default()
}

// ------------------------------------------------------------ disk analyzer

#[derive(Serialize)]
struct LargeFile {
    path: String,
    size: u64,
}

#[derive(Serialize)]
struct DuplicateGroup {
    size: u64,
    hash: String,
    paths: Vec<String>,
    wasted_bytes: u64,
}

#[derive(Serialize)]
struct AnalyzeResult {
    root: String,
    scanned_files: u64,
    scanned_bytes: u64,
    truncated: bool,
    largest: Vec<LargeFile>,
    duplicates: Vec<DuplicateGroup>,
    duplicate_wasted_bytes: u64,
    hashed_files: u64,
}

const ANALYZE_MAX_FILES: usize = 60_000;
const ANALYZE_MAX_DEPTH: usize = 14;
const DUP_MIN_SIZE: u64 = 1024 * 1024; // 1 MiB
const DUP_MAX_HASH_FILES: usize = 2_000;

fn hash_file(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(_) => return None,
        }
    }
    Some(hasher.finalize_hex())
}

fn analyze_impl(requested: Option<String>) -> Result<AnalyzeResult, String> {
    let home = home_dir();
    let home_canon =
        fs::canonicalize(&home).map_err(|e| format!("Folder home tidak terbaca: {}", e))?;
    let root_input = match requested {
        Some(p) if !p.trim().is_empty() => {
            let p = p.trim().to_string();
            if let Some(rest) = p.strip_prefix("~/") {
                home.join(rest)
            } else if p == "~" {
                home.clone()
            } else {
                PathBuf::from(p)
            }
        }
        _ => home.clone(),
    };
    let root = fs::canonicalize(&root_input)
        .map_err(|_| format!("Folder tidak ditemukan: {}", root_input.display()))?;
    if !root.is_dir() {
        return Err("Path bukan folder.".to_string());
    }
    if !is_within(&home_canon, &root) {
        return Err("Demi keamanan v0.1 hanya memindai folder di dalam home pengguna.".to_string());
    }

    let mut files: Vec<(PathBuf, u64)> = Vec::new();
    let mut scanned_bytes: u64 = 0;
    let mut truncated = false;
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.clone(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            if files.len() >= ANALYZE_MAX_FILES {
                truncated = true;
                break;
            }
            let path = entry.path();
            let meta = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                if depth < ANALYZE_MAX_DEPTH {
                    stack.push((path, depth + 1));
                } else {
                    truncated = true;
                }
            } else if meta.is_file() {
                scanned_bytes += meta.len();
                files.push((path, meta.len()));
            }
        }
        if truncated && files.len() >= ANALYZE_MAX_FILES {
            break;
        }
    }
    let scanned_files = files.len() as u64;

    let mut by_size_desc = files.clone();
    by_size_desc.sort_by(|a, b| b.1.cmp(&a.1));
    let largest: Vec<LargeFile> = by_size_desc
        .iter()
        .take(30)
        .map(|(p, s)| LargeFile {
            path: p.to_string_lossy().to_string(),
            size: *s,
        })
        .collect();

    // Duplikat: kelompokkan ukuran sama (>= 1 MiB), lalu hash isi SHA-256.
    let mut size_groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for (path, size) in &files {
        if *size >= DUP_MIN_SIZE {
            size_groups.entry(*size).or_default().push(path.clone());
        }
    }
    let mut hash_groups: HashMap<(u64, String), Vec<String>> = HashMap::new();
    let mut hashed_files: u64 = 0;
    let mut candidate_sizes: Vec<u64> = size_groups
        .iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|(size, _)| *size)
        .collect();
    candidate_sizes.sort_unstable_by(|a, b| b.cmp(a)); // terbesar dulu
    for size in candidate_sizes {
        if hashed_files as usize >= DUP_MAX_HASH_FILES {
            truncated = true;
            break;
        }
        if let Some(paths) = size_groups.get(&size) {
            for path in paths {
                if hashed_files as usize >= DUP_MAX_HASH_FILES {
                    truncated = true;
                    break;
                }
                if let Some(hash) = hash_file(path) {
                    hashed_files += 1;
                    hash_groups
                        .entry((size, hash))
                        .or_default()
                        .push(path.to_string_lossy().to_string());
                }
            }
        }
    }
    let mut duplicates: Vec<DuplicateGroup> = hash_groups
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|((size, hash), mut paths)| {
            paths.sort();
            let wasted = size * (paths.len() as u64 - 1);
            DuplicateGroup {
                size,
                hash,
                paths,
                wasted_bytes: wasted,
            }
        })
        .collect();
    duplicates.sort_by(|a, b| b.wasted_bytes.cmp(&a.wasted_bytes));
    duplicates.truncate(50);
    let duplicate_wasted_bytes: u64 = duplicates.iter().map(|d| d.wasted_bytes).sum();

    Ok(AnalyzeResult {
        root: root.to_string_lossy().to_string(),
        scanned_files,
        scanned_bytes,
        truncated,
        largest,
        duplicates,
        duplicate_wasted_bytes,
        hashed_files,
    })
}

#[tauri::command]
async fn analyze_disk(path: Option<String>) -> Result<AnalyzeResult, String> {
    tauri::async_runtime::spawn_blocking(move || analyze_impl(path))
        .await
        .map_err(|e| format!("Pemindaian gagal: {}", e))?
}

// ------------------------------------------------------------ keamanan
//
// Audit read-only: tidak mengubah apa pun, tidak memakai sudo, tidak
// mengarang status. Yang tidak terbaca tanpa sudo dilaporkan "unknown"
// dan dikeluarkan dari perhitungan skor.

#[derive(Serialize, Clone)]
struct SecurityCheck {
    id: String,
    label: String,
    /// "ok" | "warn" | "bad" | "unknown"
    status: String,
    detail: String,
    weight: u32,
}

#[derive(Serialize, Clone)]
struct PortOut {
    proto: String,
    address: String,
    addresses: Vec<String>,
    port: u16,
    loopback: bool,
    scope: String,
}

#[derive(Serialize, Clone)]
struct SecurityReport {
    score: Option<u32>,
    checks: Vec<SecurityCheck>,
    listening_ports: Vec<PortOut>,
    failed_units: Vec<String>,
    autostart_apps: Vec<String>,
}

fn systemctl_is_active(unit: &str) -> Option<String> {
    let out = run_cmd("systemctl", &["is-active", unit])?;
    let status = out.trim().to_string();
    if status.is_empty() {
        None
    } else {
        Some(status)
    }
}

fn failed_units() -> Vec<String> {
    match run_cmd(
        "systemctl",
        &["--failed", "--no-legend", "--plain", "--no-pager"],
    ) {
        Some(out) => out
            .lines()
            .filter_map(|line| line.split_whitespace().next().map(|s| s.to_string()))
            .filter(|s| s.contains('.'))
            .collect(),
        None => Vec::new(),
    }
}

fn security_impl() -> SecurityReport {
    let mut checks: Vec<SecurityCheck> = Vec::new();
    let mut push = |id: &str, label: &str, status: &str, detail: String, weight: u32| {
        checks.push(SecurityCheck {
            id: id.to_string(),
            label: label.to_string(),
            status: status.to_string(),
            detail,
            weight,
        });
    };

    // Firewall: ufw biasanya butuh root untuk status; firewalld bisa dicek.
    let ufw = run_cmd_full("ufw", &["status"]);
    let firewalld = systemctl_is_active("firewalld");
    match &ufw {
        Some((_, stdout, _)) if stdout.contains("Status: active") => {
            push("firewall", "Firewall", "ok", "UFW aktif.".to_string(), 25);
        }
        Some((_, stdout, _)) if stdout.contains("Status: inactive") => {
            push(
                "firewall",
                "Firewall",
                "bad",
                "UFW terpasang tetapi tidak aktif. Aktifkan dengan: sudo ufw enable".to_string(),
                25,
            );
        }
        _ if firewalld.as_deref() == Some("active") => {
            push(
                "firewall",
                "Firewall",
                "ok",
                "firewalld aktif.".to_string(),
                25,
            );
        }
        _ => {
            push(
                "firewall",
                "Firewall",
                "unknown",
                "Status firewall tidak terbaca tanpa sudo (normal untuk UFW). Cek manual: sudo ufw status".to_string(),
                25,
            );
        }
    }

    // SSH server
    let ssh = systemctl_is_active("ssh").or_else(|| systemctl_is_active("sshd"));
    match ssh.as_deref() {
        Some("active") => push(
            "ssh",
            "Server SSH",
            "warn",
            "SSH aktif: pastikan login kata sandi dimatikan / hanya kunci, dan port tidak terbuka ke internet bila tidak perlu.".to_string(),
            10,
        ),
        Some("inactive") | Some("failed") => push(
            "ssh",
            "Server SSH",
            "ok",
            "Server SSH tidak aktif.".to_string(),
            10,
        ),
        _ => push(
            "ssh",
            "Server SSH",
            "unknown",
            "Status layanan SSH tidak diketahui (mungkin tidak terpasang).".to_string(),
            10,
        ),
    }

    // Port listening. Bedakan "ss gagal jalan" (tidak diketahui) dari
    // "ss jalan dan memang tidak ada port listening" (bagus). Socket
    // digabung per (proto, port) — binding IPv4/IPv6 dan per-alamat
    // untuk port yang sama bukan port yang berbeda (v0.1.0 melaporkan
    // "318 port" dari socket UDP ephemeral + duplikat).
    let ss_output = run_cmd("ss", &["-tulnH"]);
    let ports: Vec<ListeningPort> = ss_output
        .as_deref()
        .map(parse_ss_listening)
        .unwrap_or_default();
    let port_summary = summarize_ports(&ports);
    let exposed: Vec<&PortSummary> = port_summary
        .iter()
        .filter(|p| p.scope != "loopback")
        .collect();
    let wide_open: Vec<&PortSummary> = exposed
        .iter()
        .filter(|p| p.scope == "all" || p.scope == "public")
        .cloned()
        .collect();
    if ss_output.is_none() {
        push(
            "ports",
            "Port terbuka",
            "unknown",
            "Daftar port tidak terbaca (perintah ss tidak tersedia?).".to_string(),
            15,
        );
    } else if port_summary.is_empty() {
        push(
            "ports",
            "Port terbuka",
            "ok",
            "Tidak ada port yang listening.".to_string(),
            15,
        );
    } else if exposed.is_empty() {
        push(
            "ports",
            "Port terbuka",
            "ok",
            format!(
                "{} port listening unik, semuanya hanya loopback (lokal).",
                port_summary.len()
            ),
            15,
        );
    } else {
        let list: Vec<String> = exposed
            .iter()
            .take(8)
            .map(|p| format!("{}/{}", p.port, p.proto))
            .collect();
        let scope_note = if wide_open.is_empty() {
            "Semuanya terikat di alamat antarmuka/privat tertentu (mis. bridge Waydroid/Docker atau LAN), bukan 0.0.0.0/:: — belum tentu terbuka ke internet, tetapi bisa dijangkau dari jaringan lokal/bridge itu.".to_string()
        } else {
            format!(
                "{} di antaranya terikat luas (0.0.0.0/:: atau alamat publik): {}.",
                wide_open.len(),
                wide_open
                    .iter()
                    .take(8)
                    .map(|p| format!("{}/{}", p.port, p.proto))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        push(
            "ports",
            "Port terbuka",
            "warn",
            format!(
                "{} port listening unik di luar loopback: {}. {} Pastikan memang disengaja.",
                exposed.len(),
                list.join(", "),
                scope_note
            ),
            15,
        );
    }

    // Unit systemd gagal
    let failed = failed_units();
    if failed.is_empty() {
        push(
            "failed-units",
            "Layanan sistem",
            "ok",
            "Tidak ada unit systemd yang gagal.".to_string(),
            10,
        );
    } else {
        push(
            "failed-units",
            "Layanan sistem",
            "warn",
            format!("{} unit gagal: {}", failed.len(), failed.join(", ")),
            10,
        );
    }

    // Izin folder home. 750 (default Mint) itu OK; saran chmod harus
    // benar-benar mengubah kondisi (bug teks v0.1.0 menyarankan 750
    // padahal mode-nya sudah 750).
    let home = home_dir();
    match fs::metadata(&home) {
        Ok(meta) => {
            let mode = meta.permissions().mode() & 0o777;
            let (status, suggestion) = home_perm_status(mode);
            let detail = match status {
                "bad" => format!(
                    "Folder home bisa ditulis grup/pengguna lain (mode {:o}). Perbaiki: {}",
                    mode,
                    suggestion.unwrap_or("chmod 750 ~")
                ),
                "warn" => format!(
                    "Folder home bisa diakses pengguna lain (mode {:o}). Pertimbangkan {} supaya hanya kamu dan grupmu yang bisa masuk.",
                    mode,
                    suggestion.unwrap_or("chmod 750 ~")
                ),
                _ => format!(
                    "Izin folder home wajar (mode {:o}; 750 adalah default umum Mint). Untuk privat penuh bisa chmod 700 ~.",
                    mode
                ),
            };
            push("home-perms", "Izin folder home", status, detail, 15);
        }
        Err(_) => push(
            "home-perms",
            "Izin folder home",
            "unknown",
            "Izin folder home tidak terbaca.".to_string(),
            15,
        ),
    }

    // Enkripsi disk (LUKS) sebatas lsblk
    match run_cmd("lsblk", &["-o", "NAME,TYPE,FSTYPE", "-n"]) {
        Some(out) => {
            let encrypted = out.lines().any(|line| {
                line.split_whitespace()
                    .any(|tok| tok == "crypt" || tok == "crypto_LUKS")
            });
            if encrypted {
                push(
                    "encryption",
                    "Enkripsi disk",
                    "ok",
                    "Perangkat terenkripsi (LUKS/crypt) terdeteksi.".to_string(),
                    15,
                );
            } else {
                push(
                    "encryption",
                    "Enkripsi disk",
                    "warn",
                    "Enkripsi disk (LUKS) tidak terdeteksi. Bila laptop hilang, data bisa dibaca dari disk.".to_string(),
                    15,
                );
            }
        }
        None => push(
            "encryption",
            "Enkripsi disk",
            "unknown",
            "lsblk tidak tersedia, status enkripsi tidak diketahui.".to_string(),
            15,
        ),
    }

    // Update keamanan dari daftar paket lokal (tanpa network/sudo).
    let apt_check = "/usr/lib/update-notifier/apt-check";
    if Path::new(apt_check).exists() {
        match run_cmd_full(apt_check, &[]) {
            Some((_, stdout, stderr)) => {
                // apt-check menulis "total;keamanan" ke stderr.
                let text = if stderr.trim().is_empty() {
                    stdout
                } else {
                    stderr
                };
                let mut parts = text.trim().split(';');
                let total: i64 = parts
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(-1);
                let security: i64 = parts
                    .next()
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(-1);
                if security > 0 {
                    push(
                        "updates",
                        "Pembaruan keamanan",
                        "warn",
                        format!(
                            "{} pembaruan keamanan menunggu (dari {} total, menurut daftar paket lokal).",
                            security, total
                        ),
                        10,
                    );
                } else if security == 0 {
                    push(
                        "updates",
                        "Pembaruan keamanan",
                        "ok",
                        "Tidak ada pembaruan keamanan menunggu menurut daftar paket lokal."
                            .to_string(),
                        10,
                    );
                } else {
                    push(
                        "updates",
                        "Pembaruan keamanan",
                        "unknown",
                        "Hasil apt-check tidak terbaca.".to_string(),
                        10,
                    );
                }
            }
            None => push(
                "updates",
                "Pembaruan keamanan",
                "unknown",
                "apt-check tidak bisa dijalankan.".to_string(),
                10,
            ),
        }
    } else {
        push(
            "updates",
            "Pembaruan keamanan",
            "unknown",
            "Pemeriksa pembaruan lokal tidak ditemukan; status tidak diketahui.".to_string(),
            10,
        );
    }

    // Secure Boot (info saja, bobot 0)
    match run_cmd_full("mokutil", &["--sb-state"]) {
        Some((_, stdout, _)) if stdout.contains("SecureBoot enabled") => {
            push(
                "secure-boot",
                "Secure Boot",
                "ok",
                "Secure Boot aktif.".to_string(),
                0,
            );
        }
        Some((_, stdout, _)) if stdout.contains("SecureBoot disabled") => {
            push(
                "secure-boot",
                "Secure Boot",
                "warn",
                "Secure Boot tidak aktif.".to_string(),
                0,
            );
        }
        _ => push(
            "secure-boot",
            "Secure Boot",
            "unknown",
            "Status Secure Boot tidak diketahui (mokutil tidak tersedia / bukan UEFI).".to_string(),
            0,
        ),
    }

    // Aplikasi startup (info saja, bobot 0)
    let autostart_dir = home.join(".config/autostart");
    let mut autostart_apps: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(&autostart_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".desktop") {
                autostart_apps.push(name.trim_end_matches(".desktop").to_string());
            }
        }
    }
    autostart_apps.sort();
    push(
        "autostart",
        "Aplikasi startup",
        "ok",
        if autostart_apps.is_empty() {
            "Tidak ada aplikasi startup pengguna.".to_string()
        } else {
            format!(
                "{} aplikasi jalan saat login: {}",
                autostart_apps.len(),
                autostart_apps.join(", ")
            )
        },
        0,
    );

    let score_input: Vec<(u32, Option<f64>)> = checks
        .iter()
        .map(|c| {
            let value = match c.status.as_str() {
                "ok" => Some(1.0),
                "warn" => Some(0.5),
                "bad" => Some(0.0),
                _ => None,
            };
            (c.weight, value)
        })
        .collect();
    let score = security_score(&score_input);

    SecurityReport {
        score,
        checks,
        listening_ports: port_summary
            .iter()
            .map(|p| PortOut {
                proto: p.proto.clone(),
                address: p.addresses.join(", "),
                addresses: p.addresses.clone(),
                port: p.port,
                loopback: p.scope == "loopback",
                scope: p.scope.clone(),
            })
            .collect(),
        failed_units: failed,
        autostart_apps,
    }
}

#[tauri::command]
async fn security_audit() -> SecurityReport {
    tauri::async_runtime::spawn_blocking(security_impl)
        .await
        .unwrap_or(SecurityReport {
            score: None,
            checks: Vec::new(),
            listening_ports: Vec::new(),
            failed_units: Vec::new(),
            autostart_apps: Vec::new(),
        })
}

// ------------------------------------------------------------ system tools

#[derive(Serialize)]
struct ToolsInfo {
    power_profile: Option<String>,
    power_profiles_available: Vec<String>,
    failed_units: Vec<String>,
    resolved_active: Option<bool>,
    autostart_enabled: bool,
}

fn tools_impl() -> ToolsInfo {
    let power_profile = run_cmd("powerprofilesctl", &["get"])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let mut available: Vec<String> = Vec::new();
    if let Some(out) = run_cmd("powerprofilesctl", &["list"]) {
        for line in out.lines() {
            let trimmed = line.trim().trim_start_matches('*').trim();
            if let Some((name, _)) = trimmed.split_once(':') {
                let name = name.trim();
                if ["power-saver", "balanced", "performance"].contains(&name)
                    && !available.contains(&name.to_string())
                {
                    available.push(name.to_string());
                }
            }
        }
    }
    ToolsInfo {
        power_profile,
        power_profiles_available: available,
        failed_units: failed_units(),
        resolved_active: systemctl_is_active("systemd-resolved").map(|s| s == "active"),
        autostart_enabled: autostart_enabled(),
    }
}

#[tauri::command]
async fn system_tools() -> ToolsInfo {
    tauri::async_runtime::spawn_blocking(tools_impl)
        .await
        .unwrap_or(ToolsInfo {
            power_profile: None,
            power_profiles_available: Vec::new(),
            failed_units: Vec::new(),
            resolved_active: None,
            autostart_enabled: false,
        })
}

#[tauri::command]
fn set_power_profile(profile: String) -> Result<String, String> {
    if !["power-saver", "balanced", "performance"].contains(&profile.as_str()) {
        return Err("Profil daya tidak dikenal.".to_string());
    }
    match run_cmd_full("powerprofilesctl", &["set", &profile]) {
        Some((true, _, _)) => Ok(format!("Profil daya diubah ke {}.", profile)),
        Some((false, _, stderr)) => Err(format!("Gagal mengubah profil daya: {}", stderr.trim())),
        None => Err("powerprofilesctl tidak ditemukan di sistem ini.".to_string()),
    }
}

#[tauri::command]
fn open_folder(kind: String) -> Result<String, String> {
    let home = home_dir();
    let path = match kind.as_str() {
        "home" => home.clone(),
        "downloads" => home.join("Downloads"),
        "documents" => home.join("Documents"),
        _ => return Err("Folder tidak dikenal.".to_string()),
    };
    if !path.is_dir() {
        return Err(format!("Folder tidak ada: {}", path.display()));
    }
    Command::new("xdg-open")
        .arg(&path)
        .spawn()
        .map_err(|e| format!("xdg-open gagal: {}", e))?;
    Ok(format!("Membuka {}", path.display()))
}

#[tauri::command]
fn flush_dns() -> Result<String, String> {
    match run_cmd_full("resolvectl", &["flush-caches"]) {
        Some((true, _, _)) => Ok("Cache DNS systemd-resolved dibersihkan.".to_string()),
        Some((false, _, stderr)) => Err(format!(
            "Flush DNS gagal (mungkin butuh izin atau systemd-resolved tidak aktif): {}",
            stderr.trim()
        )),
        None => {
            Err("resolvectl tidak ditemukan; systemd-resolved mungkin tidak dipakai.".to_string())
        }
    }
}

// ------------------------------------------------------------ autostart
//
// Toggle "jalankan saat login" tanpa plugin tambahan: backend menulis /
// menghapus satu file tetap ~/.config/autostart/mydevice-linux.desktop.
// Path tidak pernah datang dari frontend; tidak ada tulisan ke luar
// folder itu. File berisi Exec=<executable saat ini> --minimized supaya
// aplikasi mulai tersembunyi di tray.

fn autostart_path() -> Result<PathBuf, String> {
    let home = home_dir();
    if !home.is_absolute() || home == Path::new("/") {
        return Err("Folder home tidak terbaca; autostart tidak diubah.".to_string());
    }
    let path = home
        .join(".config")
        .join("autostart")
        .join("mydevice-linux.desktop");
    if !path.starts_with(&home) {
        return Err("Path autostart di luar home, ditolak.".to_string());
    }
    Ok(path)
}

fn autostart_enabled() -> bool {
    autostart_path().map(|p| p.is_file()).unwrap_or(false)
}

#[derive(Serialize)]
struct AutostartStatus {
    enabled: bool,
    path: String,
}

#[tauri::command]
fn autostart_status() -> Result<AutostartStatus, String> {
    let path = autostart_path()?;
    Ok(AutostartStatus {
        enabled: path.is_file(),
        path: path.to_string_lossy().to_string(),
    })
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<AutostartStatus, String> {
    let path = autostart_path()?;
    if enabled {
        let exe =
            std::env::current_exe().map_err(|e| format!("Path executable tidak terbaca: {}", e))?;
        let exe_str = exe
            .to_str()
            .ok_or_else(|| "Path executable bukan UTF-8.".to_string())?;
        if exe_str.contains('\n') {
            return Err("Path executable tidak valid.".to_string());
        }
        let parent = path
            .parent()
            .ok_or_else(|| "Path autostart tidak valid.".to_string())?;
        fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder autostart: {}", e))?;
        // Jangan mengikuti symlink yang mungkin menunjuk keluar home:
        // hapus symlink-nya dulu, lalu tulis file biasa.
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if meta.file_type().is_symlink() {
                fs::remove_file(&path)
                    .map_err(|e| format!("Gagal mengganti symlink autostart: {}", e))?;
            } else if meta.is_dir() {
                return Err("Path autostart adalah folder, tidak diubah.".to_string());
            }
        }
        fs::write(&path, autostart_desktop_content(exe_str))
            .map_err(|e| format!("Gagal menulis file autostart: {}", e))?;
    } else {
        match fs::symlink_metadata(&path) {
            Ok(meta) => {
                if meta.is_dir() && !meta.file_type().is_symlink() {
                    return Err("Path autostart adalah folder, tidak diubah.".to_string());
                }
                // remove_file pada symlink menghapus link-nya, bukan target.
                fs::remove_file(&path)
                    .map_err(|e| format!("Gagal menghapus file autostart: {}", e))?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("Gagal memeriksa file autostart: {}", e)),
        }
    }
    Ok(AutostartStatus {
        enabled: path.is_file(),
        path: path.to_string_lossy().to_string(),
    })
}

/// Label menu tray mengikuti bahasa UI terakhir (frontend memanggil ini
/// saat aplikasi dibuka dan setiap bahasa diganti).
#[tauri::command]
fn set_tray_language(lang: String, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let (toggle_label, quit_label) = match lang.as_str() {
        "id" => ("Tampilkan/Sembunyikan", "Keluar"),
        "en" => ("Show/Hide", "Quit"),
        _ => return Err("Bahasa tidak dikenal.".to_string()),
    };
    if let Ok(items) = state.tray_items.lock() {
        if let Some((toggle, quit)) = items.as_ref() {
            let _ = toggle.set_text(toggle_label);
            let _ = quit.set_text(quit_label);
        }
    }
    Ok(())
}

// ------------------------------------------------------------ ekspor laporan

fn fmt_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", bytes)
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

#[tauri::command]
async fn export_report(
    state: tauri::State<'_, AppState>,
    format: String,
) -> Result<String, String> {
    if format != "json" && format != "html" {
        return Err("Format laporan harus json atau html.".to_string());
    }
    let snapshot = build_snapshot(&state, false);
    let security = tauri::async_runtime::spawn_blocking(security_impl)
        .await
        .map_err(|e| format!("Audit keamanan gagal: {}", e))?;

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let stamp = format_timestamp_utc(now_secs);
    let file_stamp = stamp.replace(['-', ' ', ':'], "");
    let downloads = home_dir().join("Downloads");
    let dir = if downloads.is_dir() {
        downloads
    } else {
        home_dir()
    };
    let path = dir.join(format!("mydevice-report-{}.{}", file_stamp, format));

    let content = if format == "json" {
        let value = serde_json::json!({
            "generated_utc": stamp,
            "app": "MyDevice Linux 0.1.3",
            "snapshot": serde_json::to_value(&snapshot).unwrap_or(serde_json::Value::Null),
            "security": serde_json::to_value(&security).unwrap_or(serde_json::Value::Null),
        });
        serde_json::to_string_pretty(&value).map_err(|e| format!("Gagal membuat JSON: {}", e))?
    } else {
        let mut checks_html = String::new();
        for check in &security.checks {
            checks_html.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                html_escape(&check.label),
                html_escape(&check.status),
                html_escape(&check.detail)
            ));
        }
        let mut partitions_html = String::new();
        for p in &snapshot.partitions {
            partitions_html.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{} / {}</td><td>{:.0}%</td></tr>",
                html_escape(&p.target),
                html_escape(&p.fstype),
                fmt_bytes(p.used),
                fmt_bytes(p.size),
                p.percent
            ));
        }
        format!(
            "<!DOCTYPE html>\n<html lang=\"id\"><head><meta charset=\"utf-8\">\
<title>Laporan MyDevice Linux</title>\
<style>body{{font-family:system-ui,sans-serif;margin:2rem;color:#1c2430}}\
table{{border-collapse:collapse;margin:1rem 0}}td,th{{border:1px solid #ccd;padding:.4rem .7rem;text-align:left}}</style></head><body>\
<h1>Laporan MyDevice Linux</h1>\
<p>Dibuat {} UTC — 100% lokal, tanpa telemetri.</p>\
<h2>Sistem</h2><ul>\
<li>Distro: {}</li><li>Kernel: {}</li><li>Hostname: {}</li>\
<li>CPU: {} ({:.0}%)</li>\
<li>Memori: {} / {}</li>\
<li>Skor keamanan: {}</li></ul>\
<h2>Partisi</h2><table><tr><th>Mount</th><th>FS</th><th>Terpakai</th><th>%</th></tr>{}</table>\
<h2>Audit keamanan</h2><table><tr><th>Cek</th><th>Status</th><th>Detail</th></tr>{}</table>\
</body></html>",
            html_escape(&stamp),
            html_escape(&snapshot.distro),
            html_escape(&snapshot.kernel),
            html_escape(&snapshot.hostname),
            html_escape(&snapshot.cpu_model),
            snapshot.cpu_percent,
            fmt_bytes(snapshot.mem_used),
            fmt_bytes(snapshot.mem_total),
            security
                .score
                .map(|s| s.to_string())
                .unwrap_or_else(|| "tidak diketahui".to_string()),
            partitions_html,
            checks_html
        )
    };

    fs::write(&path, content).map_err(|e| format!("Gagal menulis laporan: {}", e))?;
    Ok(path.to_string_lossy().to_string())
}

// ------------------------------------------------------------ entry

fn toggle_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }
}

/// Buat ikon tray + menu klik-kanan. Klik kiri toggle tampil/sembunyi.
/// Label awal Bahasa Indonesia; frontend menyelaraskannya dengan bahasa
/// terakhir lewat set_tray_language begitu UI termuat.
fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, "toggle", "Tampilkan/Sembunyikan", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &quit])?;
    let mut builder = TrayIconBuilder::with_id("mydevice-linux-tray")
        .tooltip("MyDevice Linux")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => toggle_main_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    let state = app.state::<AppState>();
    if let Ok(mut items) = state.tray_items.lock() {
        *items = Some((toggle, quit));
    }
    state.tray_ok.store(true, Ordering::SeqCst);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // --minimized (dari file autostart): mulai tersembunyi di tray.
    let minimized = wants_minimized(&std::env::args().collect::<Vec<_>>());
    tauri::Builder::default()
        .manage(AppState::default())
        .setup(move |app| {
            // Jendela dibuat tidak terlihat (tauri.conf.json) supaya mode
            // --minimized tidak berkedip; di sini diputuskan tampil atau
            // tetap tersembunyi di tray. Bila tray gagal dibuat, jendela
            // selalu ditampilkan supaya pengguna tidak terjebak.
            let tray_ready = match setup_tray(app) {
                Ok(()) => true,
                Err(e) => {
                    eprintln!("MyDevice Linux: ikon tray gagal dibuat: {}", e);
                    false
                }
            };
            if let Some(window) = app.get_webview_window("main") {
                if minimized && tray_ready {
                    let _ = window.hide();
                } else {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Tombol X menyembunyikan ke tray, bukan keluar. Keluar hanya
            // dari menu tray "Keluar". Saat tersembunyi, frontend berhenti
            // refresh (document.hidden), jadi idle tray benar-benar ringan.
            if let WindowEvent::CloseRequested { api, .. } = event {
                let tray_ok = window
                    .app_handle()
                    .state::<AppState>()
                    .tray_ok
                    .load(Ordering::SeqCst);
                if tray_ok {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_processes,
            kill_process,
            cleaner_scan,
            cleaner_clean,
            analyze_disk,
            security_audit,
            system_tools,
            set_power_profile,
            open_folder,
            flush_dns,
            export_report,
            autostart_status,
            set_autostart,
            set_tray_language
        ])
        .run(tauri::generate_context!())
        .expect("error saat menjalankan MyDevice Linux");
}
