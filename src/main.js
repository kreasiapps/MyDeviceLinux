"use strict";
/* MyDevice Linux — frontend vanilla, tanpa build step.
   Data nyata datang dari backend Rust lewat Tauri invoke.
   Bila dibuka di browser biasa, tampil mode pratinjau berlabel jelas. */

// ------------------------------------------------------------- i18n
const I18N = {
  id: {
    brandSub: "100% lokal · tanpa telemetri", searchHint: "Cari perintah…",
    navOverview: "Ringkasan", navProcesses: "Proses", navStorage: "Penyimpanan & Bersih",
    navSecurity: "Keamanan", navTools: "Alat Sistem", navHelp: "Bantuan & Panduan",
    theme: "Tema", dark: "Gelap", light: "Terang", accent: "Aksen", language: "Bahasa",
    cpu: "CPU", memory: "Memori", netDiskIo: "Jaringan & I/O Disk",
    gpuNote: "Utilisasi GPU tidak terbaca aman di Linux tanpa alat vendor; ditampilkan apa adanya.",
    download: "Unduh", upload: "Unggah", read: "baca", write: "tulis",
    system: "Sistem", topApps: "Aplikasi teratas", process: "Proses",
    storageHealth: "Penyimpanan & keamanan", securityScore: "Skor keamanan",
    viewAudit: "Lihat audit", onlyMine: "Hanya milikku", user: "Pengguna",
    procNote: "Tombol Hentikan mengirim SIGTERM (minta berhenti baik-baik) dan hanya untuk proses milikmu sendiri.",
    partitions: "Partisi", safeCleaner: "Pembersih aman", scan: "Pindai",
    cleanSelected: "Bersihkan terpilih",
    cleanerNote: "Hanya kategori cache/sampah milik pengguna dari daftar tetap. Tanpa sudo, folder kategori tidak dihapus, symlink tidak diikuti.",
    notScanned: "Belum dipindai.", diskAnalyzer: "Analisis disk & duplikat", analyze: "Analisis",
    analyzerNote: "Memindai di dalam home saja (maks. 60.000 file). Duplikat = ukuran sama ≥1 MiB dan hash SHA-256 sama. Hasil hanya ditampilkan, tidak dihapus otomatis.",
    securityAudit: "Audit keamanan lokal", runAudit: "Jalankan audit",
    scoreNote: "Dihitung transparan dari cek yang diketahui saja; yang tidak terbaca tanpa sudo dikeluarkan dari hitungan.",
    listeningPorts: "Port listening", autostart: "Aplikasi startup & unit gagal",
    powerProfile: "Profil daya", quickActions: "Aksi cepat",
    openHome: "Buka folder home", openDownloads: "Buka Downloads",
    flushDns: "Bersihkan cache DNS", exportReport: "Ekspor laporan",
    exportNote: "Snapshot sistem + audit keamanan disimpan ke folder Downloads.",
    failedUnits: "Unit systemd gagal", helpTitle: "Bantuan & Panduan",
    paletteNav: "pilih", paletteRun: "jalankan", paletteClose: "tutup",
    cancel: "Batal", confirm: "Ya, lanjutkan",
    containerMounts: "Mount container (Waydroid/Docker/snap)",
    virtualIfaces: "virtual", battery: "Baterai", selfProc: "aplikasi ini",
    previewBanner: "Mode pratinjau browser: data contoh, bukan data perangkat ini. Jalankan aplikasi Tauri untuk data nyata.",
    previewOnly: "Mode pratinjau: fitur ini hanya jalan di aplikasi Tauri.",
    procSearchPlaceholder: "Cari nama / PID / pengguna…",
    analyzePlaceholder: "~/ (folder home)", palettePlaceholder: "Ketik perintah…",
    show100: "Tampilkan 100", stop: "Hentikan", noProcesses: "Tidak ada proses yang cocok.",
    showingProcesses: "Menampilkan {shown} dari {matches} hasil ({total} proses)",
    narrowSearch: " — persempit pencarian untuk sisanya",
    killTitle: "Hentikan proses?",
    killBody: "Kirim SIGTERM ke <strong>{name}</strong> (PID {pid})?<br>Proses diminta berhenti baik-baik; pekerjaan yang belum disimpan di aplikasi itu bisa hilang.",
    killConfirm: "Ya, hentikan", killSent: "Sinyal berhenti (SIGTERM) dikirim ke PID {pid}.",
    failed: "Gagal: {error}", snapshotFailed: "Gagal membaca snapshot sistem: {error}",
    processesFailed: "Gagal membaca daftar proses: {error}",
    free: "kosong", partitionsUnreadable: "Partisi tidak terbaca.", cores: "core",
    available: "tersedia", noSwap: "Tanpa swap", notDetected: "Tidak terdeteksi",
    notDetectedLower: "tidak terdeteksi", noNetwork: "Tidak ada antarmuka jaringan aktif",
    runningProcesses: "Proses berjalan", processesCount: "({count} proses)",
    acConnected: "AC terhubung", onBattery: "tanpa AC",
    scanning: "Memindai…", cleaning: "Membersihkan…", auditing: "Mengaudit…",
    manualSuggestion: "Saran manual", notExists: "tidak ada", files: "file", partial: "sebagian",
    cleanConfirmTitle: "Bersihkan kategori terpilih?",
    cleanConfirmBody: "<br><br>Total sekitar <strong>{total}</strong> akan dihapus permanen (isi folder saja, foldernya tetap). Khusus Sampah: file di dalamnya tidak bisa dikembalikan.",
    cleanConfirm: "Ya, bersihkan", cleanDone: "Selesai — {freed} dibebaskan.",
    cleanToast: "Pembersihan selesai: {freed} dibebaskan.", items: "item",
    cleanScanFailed: "Pindai gagal: {error}", cleanFailed: "Bersih-bersih gagal: {error}",
    cleanResultClean: "Bersih.", cleanResultNoChange: "Tidak ada yang dibersihkan.",
    cleanResultErrors: "Selesai dengan {count} item gagal dihapus (mungkin sedang dipakai).",
    analyzeScanning: "Memindai… (folder besar bisa agak lama)",
    analyzeDone: "{files} file · {bytes}", analyzeTruncated: " · hasil terpotong batas pindai",
    copies: "salinan", wasted: "boros", largestIn: "File terbesar di {root}", size: "Ukuran",
    duplicates: "Duplikat", duplicateSummary: "(total boros {wasted}, {count} file di-hash)",
    noDuplicates: "Tidak ada duplikat ≥1 MiB yang ditemukan di hasil pindai ini.",
    duplicateNote: "Hanya menampilkan duplikat. Hapus manual lewat file manager setelah memastikan salinan mana yang dipertahankan.",
    analyzeFailed: "Analisis gagal: {error}",
    statusOk: "OK", statusWarn: "Perhatian", statusBad: "Masalah", statusUnknown: "Tidak diketahui",
    weight: "bobot {weight}", scoreNoData: "Belum cukup data yang terbaca.",
    scoreKnown: "Dari cek yang terbaca tanpa sudo.", address: "Alamat", reach: "Jangkauan",
    scopeLocal: "lokal", scopePrivate: "antarmuka/privat", scopeWide: "terikat luas",
    noListening: "Tidak ada port listening yang terbaca.", startupApps: "Aplikasi startup",
    failedUnitsCount: "Unit systemd gagal", none: "Tidak ada.", noneCelebrate: "Tidak ada. 🎉",
    auditFailed: "Audit gagal: {error}",
    activeProfile: "Aktif:", powerSaver: "Hemat daya", balanced: "Seimbang", performance: "Performa",
    noPowerDaemon: "power-profiles-daemon tidak terdeteksi di sistem ini, jadi profil daya tidak bisa diubah dari sini.",
    detail: "Detail", noFailedUnits: "Tidak ada unit yang gagal. 🎉",
    resolvedActive: "systemd-resolved aktif.",
    resolvedInactive: "systemd-resolved tidak aktif; flush DNS mungkin tidak berpengaruh.",
    toolsFailed: "Gagal membaca info alat sistem: {error}",
    powerChanged: "Profil daya diubah ke {profile}.", folderOpened: "Folder dibuka.",
    dnsFlushed: "Cache DNS systemd-resolved dibersihkan.",
    savedTo: "Tersimpan: {path}", reportSaved: "Laporan tersimpan ke Downloads.",
    exportFailed: "Ekspor gagal: {error}",
    pageHint: "halaman", actionHint: "aksi", appearanceHint: "tampilan",
    noCommands: "Tidak ada perintah yang cocok.",
    cmdOverview: "Ke Ringkasan", cmdProcesses: "Ke Proses",
    cmdStorage: "Ke Penyimpanan & Bersih", cmdSecurity: "Ke Keamanan",
    cmdTools: "Ke Alat Sistem", cmdHelp: "Ke Bantuan & Panduan",
    cmdScanCleaner: "Pindai pembersih aman", cmdAnalyze: "Analisis disk (home)",
    cmdAudit: "Jalankan audit keamanan", cmdExportHtml: "Ekspor laporan HTML",
    cmdExportJson: "Ekspor laporan JSON", cmdOpenHome: "Buka folder home",
    cmdOpenDownloads: "Buka Downloads", cmdFlushDns: "Bersihkan cache DNS",
    cmdToggleTheme: "Ganti tema gelap/terang",
    accentTeal: "Teal", accentBlue: "Biru", accentViolet: "Ungu",
    accentAmber: "Kuning", accentRose: "Merah muda",
    trayAutostart: "Tray & autostart",
    runAtLogin: "Jalankan saat login (mulai tersembunyi di tray)",
    runAtLoginNote: "Menulis ~/.config/autostart/mydevice-linux.desktop. Tombol tutup (X) menyembunyikan aplikasi ke tray; keluar lewat menu tray “Keluar”.",
    autostartOn: "Autostart aktif: aplikasi akan mulai tersembunyi di tray saat login.",
    autostartOff: "Autostart dimatikan.",
  },
  en: {
    brandSub: "100% local · no telemetry", searchHint: "Search commands…",
    navOverview: "Overview", navProcesses: "Processes", navStorage: "Storage & Clean",
    navSecurity: "Security", navTools: "System Tools", navHelp: "Help & Guide",
    theme: "Theme", dark: "Dark", light: "Light", accent: "Accent", language: "Language",
    cpu: "CPU", memory: "Memory", netDiskIo: "Network & Disk I/O",
    gpuNote: "GPU utilization can't be read safely on Linux without vendor tools; shown as-is.",
    download: "Download", upload: "Upload", read: "read", write: "write",
    system: "System", topApps: "Top apps", process: "Process",
    storageHealth: "Storage & security", securityScore: "Security score",
    viewAudit: "View audit", onlyMine: "Only mine", user: "User",
    procNote: "Stop sends SIGTERM (asks nicely) and only works for your own processes.",
    partitions: "Partitions", safeCleaner: "Safe cleaner", scan: "Scan",
    cleanSelected: "Clean selected",
    cleanerNote: "Only fixed user cache/trash categories. No sudo, category folders are kept, symlinks are not followed.",
    notScanned: "Not scanned yet.", diskAnalyzer: "Disk & duplicate analyzer", analyze: "Analyze",
    analyzerNote: "Scans inside your home only (max 60,000 files). Duplicates = same size ≥1 MiB and same SHA-256 hash. Results are only shown, never auto-deleted.",
    securityAudit: "Local security audit", runAudit: "Run audit",
    scoreNote: "Computed transparently from known checks only; anything unreadable without sudo is excluded.",
    listeningPorts: "Listening ports", autostart: "Startup apps & failed units",
    powerProfile: "Power profile", quickActions: "Quick actions",
    openHome: "Open home folder", openDownloads: "Open Downloads",
    flushDns: "Flush DNS cache", exportReport: "Export report",
    exportNote: "System snapshot + security audit saved to your Downloads folder.",
    failedUnits: "Failed systemd units", helpTitle: "Help & Guide",
    paletteNav: "select", paletteRun: "run", paletteClose: "close",
    cancel: "Cancel", confirm: "Yes, continue",
    containerMounts: "Container mounts (Waydroid/Docker/snap)",
    virtualIfaces: "virtual", battery: "Battery", selfProc: "this app",
    previewBanner: "Browser preview mode: sample data, not this device's data. Run the Tauri app for real data.",
    previewOnly: "Preview mode: this feature only works in the Tauri app.",
    procSearchPlaceholder: "Search name / PID / user…",
    analyzePlaceholder: "~/ (home folder)", palettePlaceholder: "Type a command…",
    show100: "Show 100", stop: "Stop", noProcesses: "No matching processes.",
    showingProcesses: "Showing {shown} of {matches} matches ({total} processes)",
    narrowSearch: " — narrow the search for the rest",
    killTitle: "Stop this process?",
    killBody: "Send SIGTERM to <strong>{name}</strong> (PID {pid})?<br>The process will be asked to quit gracefully; unsaved work in that app may be lost.",
    killConfirm: "Yes, stop it", killSent: "Stop signal (SIGTERM) sent to PID {pid}.",
    failed: "Failed: {error}", snapshotFailed: "Failed to read the system snapshot: {error}",
    processesFailed: "Failed to read the process list: {error}",
    free: "free", partitionsUnreadable: "Partitions could not be read.", cores: "cores",
    available: "available", noSwap: "No swap", notDetected: "Not detected",
    notDetectedLower: "not detected", noNetwork: "No active network interfaces",
    runningProcesses: "Running processes", processesCount: "({count} processes)",
    acConnected: "AC connected", onBattery: "on battery",
    scanning: "Scanning…", cleaning: "Cleaning…", auditing: "Auditing…",
    manualSuggestion: "Manual suggestion", notExists: "not present", files: "files", partial: "partial",
    cleanConfirmTitle: "Clean the selected categories?",
    cleanConfirmBody: "<br><br>About <strong>{total}</strong> will be permanently deleted (folder contents only; the folders stay). For Trash: files inside cannot be restored.",
    cleanConfirm: "Yes, clean", cleanDone: "Done — {freed} freed.",
    cleanToast: "Cleanup finished: {freed} freed.", items: "items",
    cleanScanFailed: "Scan failed: {error}", cleanFailed: "Cleanup failed: {error}",
    cleanResultClean: "Clean.", cleanResultNoChange: "Nothing was cleaned.",
    cleanResultErrors: "Finished with {count} items that could not be deleted (they may be in use).",
    analyzeScanning: "Scanning… (large folders can take a while)",
    analyzeDone: "{files} files · {bytes}", analyzeTruncated: " · results truncated at the scan limit",
    copies: "copies", wasted: "wasted", largestIn: "Largest files in {root}", size: "Size",
    duplicates: "Duplicates", duplicateSummary: "(total wasted {wasted}, {count} files hashed)",
    noDuplicates: "No duplicates ≥1 MiB were found in this scan.",
    duplicateNote: "Duplicates are only shown. Delete them manually in your file manager after deciding which copy to keep.",
    analyzeFailed: "Analysis failed: {error}",
    statusOk: "OK", statusWarn: "Warning", statusBad: "Problem", statusUnknown: "Unknown",
    weight: "weight {weight}", scoreNoData: "Not enough readable data yet.",
    scoreKnown: "From checks readable without sudo.", address: "Address", reach: "Reach",
    scopeLocal: "local", scopePrivate: "interface/private", scopeWide: "bound widely",
    noListening: "No listening ports could be read.", startupApps: "Startup apps",
    failedUnitsCount: "Failed systemd units", none: "None.", noneCelebrate: "None. 🎉",
    auditFailed: "Audit failed: {error}",
    activeProfile: "Active:", powerSaver: "Power saver", balanced: "Balanced", performance: "Performance",
    noPowerDaemon: "power-profiles-daemon was not detected on this system, so the power profile can't be changed from here.",
    detail: "Detail", noFailedUnits: "No failed units. 🎉",
    resolvedActive: "systemd-resolved is active.",
    resolvedInactive: "systemd-resolved is not active; flushing DNS may have no effect.",
    toolsFailed: "Failed to read system tools info: {error}",
    powerChanged: "Power profile changed to {profile}.", folderOpened: "Folder opened.",
    dnsFlushed: "systemd-resolved DNS cache flushed.",
    savedTo: "Saved: {path}", reportSaved: "Report saved to Downloads.",
    exportFailed: "Export failed: {error}",
    pageHint: "page", actionHint: "action", appearanceHint: "appearance",
    noCommands: "No matching commands.",
    cmdOverview: "Go to Overview", cmdProcesses: "Go to Processes",
    cmdStorage: "Go to Storage & Clean", cmdSecurity: "Go to Security",
    cmdTools: "Go to System Tools", cmdHelp: "Go to Help & Guide",
    cmdScanCleaner: "Scan the safe cleaner", cmdAnalyze: "Analyze disk (home)",
    cmdAudit: "Run the security audit", cmdExportHtml: "Export HTML report",
    cmdExportJson: "Export JSON report", cmdOpenHome: "Open home folder",
    cmdOpenDownloads: "Open Downloads", cmdFlushDns: "Flush DNS cache",
    cmdToggleTheme: "Toggle dark/light theme",
    accentTeal: "Teal", accentBlue: "Blue", accentViolet: "Violet",
    accentAmber: "Amber", accentRose: "Pink",
    trayAutostart: "Tray & autostart",
    runAtLogin: "Run at login (start hidden in the tray)",
    runAtLoginNote: "Writes ~/.config/autostart/mydevice-linux.desktop. The close button (X) hides the app to the tray; quit from the tray menu “Quit”.",
    autostartOn: "Autostart on: the app will start hidden in the tray at login.",
    autostartOff: "Autostart turned off.",
  },
};

// ------------------------------------------------------------- helper murni
function fmtBytes(bytes) {
  if (bytes == null || isNaN(bytes)) return "–";
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  let v = Number(bytes), u = 0;
  while (v >= 1024 && u < units.length - 1) { v /= 1024; u++; }
  if (u === 0) return Math.round(v) + " B";
  return v.toFixed(v >= 100 ? 0 : 1).replace(/\.0$/, "") + " " + units[u];
}
function fmtRate(bytesPerSec) {
  if (bytesPerSec == null || isNaN(bytesPerSec)) return "–";
  return fmtBytes(bytesPerSec) + "/s";
}
function fmtUptime(secs, lang) {
  secs = Math.max(0, Math.floor(secs || 0));
  const d = Math.floor(secs / 86400), h = Math.floor((secs % 86400) / 3600),
        m = Math.floor((secs % 3600) / 60);
  if (lang === "en") {
    if (d > 0) return d + (d === 1 ? " day " : " days ") + h + (h === 1 ? " hour" : " hours");
    if (h > 0) return h + (h === 1 ? " hour " : " hours ") + m + (m === 1 ? " minute" : " minutes");
    return m + (m === 1 ? " minute" : " minutes");
  }
  if (d > 0) return d + " hari " + h + " jam";
  if (h > 0) return h + " jam " + m + " menit";
  return m + " menit";
}
function fmtTemplate(template, vars) {
  return String(template).replace(/\{(\w+)\}/g, (whole, key) =>
    vars && vars[key] != null ? String(vars[key]) : whole);
}
function esc(s) {
  return String(s == null ? "" : s)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;").replace(/'/g, "&#39;");
}
function scoreClass(score) {
  if (score == null) return "";
  if (score >= 80) return "good";
  if (score >= 55) return "mid";
  return "poor";
}
function barClass(pct) {
  if (pct >= 90) return "bar-fill hot";
  if (pct >= 75) return "bar-fill warm";
  return "bar-fill";
}
function filterProcesses(list, query, onlyMine) {
  const q = (query || "").trim().toLowerCase();
  return list.filter((p) => {
    if (onlyMine && !p.is_mine) return false;
    if (!q) return true;
    return p.name.toLowerCase().includes(q)
      || String(p.pid).includes(q)
      || (p.user || "").toLowerCase().includes(q);
  });
}
function sortProcesses(list, key, dir) {
  const mul = dir === "asc" ? 1 : -1;
  return list.slice().sort((a, b) => {
    const av = a[key], bv = b[key];
    if (typeof av === "string") return av.localeCompare(bv) * mul;
    return ((av || 0) - (bv || 0)) * mul;
  });
}

function batteryStatusLabel(status, lang) {
  const map = {
    id: {
      "Charging": "Mengisi daya", "Discharging": "Memakai baterai",
      "Not charging": "Tidak mengisi", "Full": "Penuh", "Unknown": "Tidak diketahui",
    },
    en: {
      "Charging": "Charging", "Discharging": "Discharging",
      "Not charging": "Not charging", "Full": "Full", "Unknown": "Unknown",
    },
  };
  return (map[lang] && map[lang][status]) || status || "";
}


// Label + catatan kategori cleaner dipetakan dari ID backend supaya
// mode EN tidak menampilkan teks Bahasa Indonesia dari backend.
const CLEANER_TEXT = {
  id: {
    trash: ["Sampah (Trash)", "Isi tempat sampah pengguna. File di dalamnya hilang permanen."],
    thumbnails: ["Cache thumbnail", "Pratinjau gambar dari file manager; akan dibuat ulang otomatis."],
    fontconfig: ["Cache fontconfig", "Cache daftar font; dibuat ulang otomatis."],
    mesa: ["Cache shader Mesa", "Cache shader grafis; game/aplikasi mungkin kompilasi ulang sekali."],
    "flatpak-cache": ["Cache Flatpak", "Cache unduhan Flatpak (bukan data aplikasi di ~/.var)."],
    npm: ["Cache npm", "Cache paket npm; unduhan berikutnya mengambil ulang dari registry."],
    pip: ["Cache pip", "Cache paket Python pip."],
    yarn: ["Cache Yarn", "Cache paket Yarn."],
    "cargo-cache": ["Cache registry Cargo", "Arsip .crate hasil unduhan; source hasil ekstrak tidak disentuh."],
    gradle: ["Cache Gradle", "Cache build Gradle; build berikutnya bisa lebih lambat sekali."],
    journal: ["Journal systemd (sistem)", "Butuh sudo, tidak dieksekusi aplikasi."],
    "apt-cache": ["Cache paket APT (sistem)", "Butuh sudo, tidak dieksekusi aplikasi."],
  },
  en: {
    trash: ["Trash", "Your trash contents. Files inside are permanently deleted."],
    thumbnails: ["Thumbnail cache", "Image previews from the file manager; recreated automatically."],
    fontconfig: ["Fontconfig cache", "Font list cache; recreated automatically."],
    mesa: ["Mesa shader cache", "Graphics shader cache; games/apps may recompile once."],
    "flatpak-cache": ["Flatpak cache", "Flatpak download cache (not app data in ~/.var)."],
    npm: ["npm cache", "npm package cache; the next download fetches from the registry again."],
    pip: ["pip cache", "Python pip package cache."],
    yarn: ["Yarn cache", "Yarn package cache."],
    "cargo-cache": ["Cargo registry cache", "Downloaded .crate archives; extracted sources are not touched."],
    gradle: ["Gradle cache", "Gradle build cache; the next build may be slower once."],
    journal: ["systemd journal (system)", "Needs sudo; not run by this app."],
    "apt-cache": ["APT package cache (system)", "Needs sudo; not run by this app."],
  },
};
function cleanerText(item, lang) {
  const mapped = CLEANER_TEXT[lang] && CLEANER_TEXT[lang][item.id];
  if (!mapped) return { label: item.label, note: item.note };
  let note = mapped[1];
  // Journal: backend menyertakan keluaran journalctl sesudah kalimat
  // pertama; pertahankan info ukurannya apa adanya.
  if (item.id === "journal" && item.note) {
    const extra = item.note.replace(/^Butuh sudo, tidak dieksekusi aplikasi\. ?/, "").trim();
    if (extra) note += " " + extra;
  }
  return { label: mapped[0], note };
}

const SECURITY_LABELS = {
  id: {
    firewall: "Firewall", ssh: "Server SSH", ports: "Port terbuka",
    "failed-units": "Layanan sistem", "home-perms": "Izin folder home",
    encryption: "Enkripsi disk", updates: "Pembaruan keamanan",
    "secure-boot": "Secure Boot", autostart: "Aplikasi startup",
  },
  en: {
    firewall: "Firewall", ssh: "SSH server", ports: "Open ports",
    "failed-units": "System services", "home-perms": "Home folder permissions",
    encryption: "Disk encryption", updates: "Security updates",
    "secure-boot": "Secure Boot", autostart: "Startup apps",
  },
};
// Detail audit datang dari backend dalam Bahasa Indonesia; template
// yang dikenal diterjemahkan di sini. Teks tak dikenal ditampilkan apa
// adanya (dicatat sebagai batasan di README).
function securityDetailText(check, lang) {
  const detail = check.detail || "";
  if (lang !== "en") return detail;
  const exact = {
    "UFW aktif.": "UFW is active.",
    "firewalld aktif.": "firewalld is active.",
    "UFW terpasang tetapi tidak aktif. Aktifkan dengan: sudo ufw enable":
      "UFW is installed but not active. Enable it with: sudo ufw enable",
    "Status firewall tidak terbaca tanpa sudo (normal untuk UFW). Cek manual: sudo ufw status":
      "Firewall status can't be read without sudo (normal for UFW). Check manually: sudo ufw status",
    "SSH aktif: pastikan login kata sandi dimatikan / hanya kunci, dan port tidak terbuka ke internet bila tidak perlu.":
      "SSH is active: make sure password login is disabled / key-only, and the port isn't open to the internet unless needed.",
    "Server SSH tidak aktif.": "The SSH server is not active.",
    "Status layanan SSH tidak diketahui (mungkin tidak terpasang).":
      "SSH service status is unknown (it may not be installed).",
    "Daftar port tidak terbaca (perintah ss tidak tersedia?).":
      "The port list could not be read (is the ss command unavailable?).",
    "Tidak ada port yang listening.": "No ports are listening.",
    "Tidak ada unit systemd yang gagal.": "No systemd units have failed.",
    "Izin folder home tidak terbaca.": "Home folder permissions could not be read.",
    "Perangkat terenkripsi (LUKS/crypt) terdeteksi.": "An encrypted device (LUKS/crypt) was detected.",
    "Enkripsi disk (LUKS) tidak terdeteksi. Bila laptop hilang, data bisa dibaca dari disk.":
      "Disk encryption (LUKS) was not detected. If the laptop is lost, data can be read from the disk.",
    "lsblk tidak tersedia, status enkripsi tidak diketahui.":
      "lsblk is unavailable; encryption status is unknown.",
    "Tidak ada pembaruan keamanan menunggu menurut daftar paket lokal.":
      "No security updates are pending according to the local package lists.",
    "Hasil apt-check tidak terbaca.": "The apt-check result could not be read.",
    "apt-check tidak bisa dijalankan.": "apt-check could not be run.",
    "Pemeriksa pembaruan lokal tidak ditemukan; status tidak diketahui.":
      "The local update checker was not found; status is unknown.",
    "Secure Boot aktif.": "Secure Boot is active.",
    "Secure Boot tidak aktif.": "Secure Boot is not active.",
    "Status Secure Boot tidak diketahui (mokutil tidak tersedia / bukan UEFI).":
      "Secure Boot status is unknown (mokutil unavailable / not UEFI).",
    "Tidak ada aplikasi startup pengguna.": "No user startup apps.",
  };
  if (exact[detail]) return exact[detail];
  let m;
  if ((m = detail.match(/^(\d+) port listening unik, semuanya hanya loopback \(lokal\)\.$/))) {
    return `${m[1]} unique listening ports, all loopback only (local).`;
  }
  if ((m = detail.match(/^(\d+) port listening unik di luar loopback: ([^.]+)\. ([\s\S]+) Pastikan memang disengaja\.$/))) {
    let note = m[3];
    const wide = note.match(/^(\d+) di antaranya terikat luas \(0\.0\.0\.0\/:: atau alamat publik\): (.+)\.$/);
    if (wide) {
      note = `${wide[1]} of them ${wide[1] === "1" ? "is" : "are"} bound widely (0.0.0.0/:: or a public address): ${wide[2]}.`;
    } else if (note.startsWith("Semuanya terikat di alamat antarmuka/privat tertentu")) {
      note = "All are bound to specific interface/private addresses (e.g. a Waydroid/Docker bridge or LAN), not 0.0.0.0/:: — not necessarily open to the internet, but reachable from that local network/bridge.";
    }
    return `${m[1]} unique listening ports beyond loopback: ${m[2]}. ${note} Make sure this is intentional.`;
  }
  if ((m = detail.match(/^(\d+) unit gagal: (.+)$/))) {
    return `${m[1]} failed units: ${m[2]}`;
  }
  if ((m = detail.match(/^Folder home bisa ditulis grup\/pengguna lain \(mode (\d+)\)\. Perbaiki: (.+)$/))) {
    return `The home folder is writable by the group/other users (mode ${m[1]}). Fix: ${m[2]}`;
  }
  if ((m = detail.match(/^Folder home bisa diakses pengguna lain \(mode (\d+)\)\. Pertimbangkan (.+) supaya hanya kamu dan grupmu yang bisa masuk\.$/))) {
    return `The home folder is accessible to other users (mode ${m[1]}). Consider ${m[2]} so only you and your group can enter.`;
  }
  if ((m = detail.match(/^Izin folder home wajar \(mode (\d+); 750 adalah default umum Mint\)\. Untuk privat penuh bisa chmod 700 ~\.$/))) {
    return `Home folder permissions look reasonable (mode ${m[1]}; 750 is the usual Mint default). For full privacy, chmod 700 ~ is an option.`;
  }
  if ((m = detail.match(/^(\d+) pembaruan keamanan menunggu \(dari (\d+) total, menurut daftar paket lokal\)\.$/))) {
    return `${m[1]} security updates pending (of ${m[2]} total, according to the local package lists).`;
  }
  if ((m = detail.match(/^(\d+) aplikasi jalan saat login: (.+)$/))) {
    return `${m[1]} apps run at login: ${m[2]}`;
  }
  return detail;
}

if (typeof module !== "undefined" && module.exports) {
  module.exports = { fmtBytes, fmtRate, fmtUptime, fmtTemplate, esc, scoreClass, barClass, filterProcesses, sortProcesses, batteryStatusLabel, cleanerText, securityDetailText, CLEANER_TEXT, SECURITY_LABELS, I18N };
}

// ------------------------------------------------------------- aplikasi
if (typeof document !== "undefined") {
const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => Array.from(document.querySelectorAll(sel));
const invoke = (window.__TAURI__ && window.__TAURI__.core)
  ? window.__TAURI__.core.invoke
  : null;
const isPreview = !invoke;

const state = {
  page: "overview",
  lang: localStorage.getItem("md-lang") || "id",
  snapshot: null,
  processes: [],
  procSort: { key: "cpu_percent", dir: "desc" },
  cleanItems: [],
  security: null,
  history: { cpu: [], mem: [], net: [] },
  securityLoaded: false,
  toolsLoaded: false,
  selfPid: null,
  accentColor: "#2dd4bf",
  tickBusy: false,
  procShow100: false,
  procRows: new Map(), // PID -> {tr, cells...} untuk reuse baris tabel
  procOrder: "",
  cleanResults: null,
  analyzeResult: null,
  toolsInfo: null,
  exportPath: "",
  lastSnapshotAt: 0,
  lastProcessesAt: 0,
};

function t(key) { return (I18N[state.lang] && I18N[state.lang][key]) || I18N.id[key] || key; }
function tf(key, vars) { return fmtTemplate(t(key), vars); }
function numLocale() { return state.lang === "id" ? "id-ID" : "en-US"; }

function toast(msg, ms) {
  const el = $("#toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(toast._timer);
  toast._timer = setTimeout(() => el.classList.add("hidden"), ms || 4200);
}
function showError(msg) {
  const el = $("#error-banner");
  if (!msg) { el.classList.add("hidden"); return; }
  el.textContent = msg;
  el.classList.remove("hidden");
}

let modalResolve = null;
function confirmModal(title, bodyHtml, okLabel) {
  $("#modal-title").textContent = title;
  $("#modal-body").innerHTML = bodyHtml;
  $("#modal-ok").textContent = okLabel || t("confirm");
  $("#modal").classList.remove("hidden");
  return new Promise((resolve) => { modalResolve = resolve; });
}
function closeModal(value) {
  $("#modal").classList.add("hidden");
  if (modalResolve) { modalResolve(value); modalResolve = null; }
}
$("#modal-cancel").addEventListener("click", () => closeModal(false));
$("#modal-ok").addEventListener("click", () => closeModal(true));
$("#modal").addEventListener("click", (e) => { if (e.target.id === "modal") closeModal(false); });

// ---------------------------------------------------------- demo pratinjau
let demoTick = 0;
function demoSnapshot() {
  demoTick++;
  const wave = (base, amp, speed) => Math.max(2, Math.min(96, base + Math.sin(demoTick / speed) * amp + (Math.random() - .5) * 6));
  const cpu = wave(34, 22, 3), mem = wave(58, 8, 9);
  const gib = 1024 ** 3;
  return {
    distro: state.lang === "id" ? "Linux Mint 22.1 (pratinjau)" : "Linux Mint 22.1 (preview)",
    kernel: state.lang === "id" ? "6.8.0-pratinjau" : "6.8.0-preview",
    hostname: state.lang === "id" ? "laptop-contoh" : "sample-laptop", user: "agus", home: "/home/agus",
    uptime_secs: 90000 + demoTick * 1.5, load: [0.62, 0.55, 0.48],
    cpu_model: state.lang === "id" ? "Intel(R) Core(TM) i5 (contoh)" : "Intel(R) Core(TM) i5 (sample)", cpu_percent: Math.round(cpu * 10) / 10,
    cpu_cores: [cpu, wave(28, 18, 4), wave(41, 20, 2.5), wave(22, 14, 5)].map((v) => Math.round(v)),
    cpu_freq_mhz: 2700, cpu_temp_c: 57,
    mem_total: 16 * gib, mem_used: 16 * gib * mem / 100, mem_available: 16 * gib * (1 - mem / 100),
    swap_total: 2 * gib, swap_used: 120 * 1024 * 1024,
    partitions: [
      { source: "/dev/sda2", fstype: "ext4", size: 240 * gib, used: 132 * gib, avail: 96 * gib, target: "/", percent: 55 },
      { source: "/dev/sdb1", fstype: "ntfs3", size: 500 * gib, used: 210 * gib, avail: 290 * gib, target: "/media/agus/Data", percent: 42 },
    ],
    container_partitions: [
      { source: "overlay", fstype: "overlay", size: 240 * gib, used: 132 * gib, avail: 96 * gib, target: "/var/lib/waydroid/rootfs", percent: 55 },
    ],
    net: [
      { name: "wlp2s0", rx_rate: 240000, tx_rate: 48000, rx_total: 3.2 * gib, tx_total: 0.7 * gib, virtual_iface: false },
      { name: "waydroid0", rx_rate: 0, tx_rate: 0, rx_total: 12 * 1024 * 1024, tx_total: 2 * 1024 * 1024, virtual_iface: true },
    ],
    net_rx_rate: 240000 + Math.random() * 900000, net_tx_rate: 48000 + Math.random() * 60000,
    disk_read_rate: 1200000, disk_write_rate: 640000,
    battery: { percent: 82, status: "Discharging", ac_online: false },
    gpu: state.lang === "id" ? "Intel Corporation UHD Graphics (contoh)" : "Intel Corporation UHD Graphics (sample)",
    top_processes: demoProcesses().slice(0, 8),
    process_count: 214,
    self_pid: 2405,
  };
}
function demoProcesses() {
  return [
    { pid: 2101, name: "firefox", user: "agus", uid: 1000, cpu_percent: 18.4, mem_bytes: 1.4 * 1024 ** 3, is_mine: true, is_self: false },
    { pid: 1877, name: "cinnamon", user: "agus", uid: 1000, cpu_percent: 6.2, mem_bytes: 420 * 1024 ** 2, is_mine: true, is_self: false },
    { pid: 2405, name: "mydevice-linux", user: "agus", uid: 1000, cpu_percent: 1.2, mem_bytes: 150 * 1024 ** 2, is_mine: true, is_self: true },
    { pid: 921, name: "systemd", user: "root", uid: 0, cpu_percent: 0.4, mem_bytes: 14 * 1024 ** 2, is_mine: false, is_self: false },
  ];
}
async function call(cmd, args) {
  if (isPreview) throw new Error(t("previewOnly"));
  return invoke(cmd, args || {});
}

// ---------------------------------------------------------- sparkline
function drawSpark(canvasId, data, maxValue) {
  const canvas = document.getElementById(canvasId);
  if (!canvas || !canvas.getContext) return;
  const ctx = canvas.getContext("2d");
  const w = canvas.width, h = canvas.height;
  ctx.clearRect(0, 0, w, h);
  if (data.length < 2) return;
  const accent = state.accentColor || "#2dd4bf";
  const max = maxValue || Math.max(...data, 1);
  ctx.beginPath();
  data.forEach((v, i) => {
    const x = (i / (data.length - 1)) * (w - 4) + 2;
    const y = h - 3 - (Math.min(v, max) / max) * (h - 8);
    if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  });
  ctx.strokeStyle = accent;
  ctx.lineWidth = 2;
  ctx.lineJoin = "round";
  ctx.stroke();
  ctx.lineTo(w - 2, h);
  ctx.lineTo(2, h);
  ctx.closePath();
  ctx.globalAlpha = 0.16;
  ctx.fillStyle = accent;
  ctx.fill();
  ctx.globalAlpha = 1;
}
function pushHistory(key, value) {
  const arr = state.history[key];
  arr.push(value);
  if (arr.length > 48) arr.shift();
}

// ---------------------------------------------------------- overview
function partitionHtml(p, detailed) {
  const pct = Math.round(p.percent);
  return `<div class="partition">
    <div class="partition-head">
      <strong>${esc(p.target)}</strong>
      <span class="muted">${esc(p.fstype)}${detailed ? " · " + esc(p.source) : ""}</span>
    </div>
    <div class="bar"><div class="${barClass(p.percent)}" style="width:${Math.min(100, p.percent)}%"></div></div>
    <div class="muted small" style="margin-top:5px">${fmtBytes(p.used)} / ${fmtBytes(p.size)} (${pct}%) · ${esc(t("free"))} ${fmtBytes(p.avail)}</div>
  </div>`;
}

function setHtmlIfChanged(el, html) {
  if (el && el._lastHtml !== html) { el.innerHTML = html; el._lastHtml = html; }
}

function renderPartitions(s) {
  setHtmlIfChanged($("#ov-partitions"),
    s.partitions.slice(0, 3).map((p) => partitionHtml(p, false)).join("")
    || `<p class="muted">${esc(t("partitionsUnreadable"))}</p>`);
  const container = s.container_partitions || [];
  setHtmlIfChanged($("#storage-partitions"),
    (s.partitions.map((p) => partitionHtml(p, true)).join("")
      || `<p class="muted">${esc(t("partitionsUnreadable"))}</p>`)
    + (container.length
      ? `<details class="container-mounts"><summary>${esc(t("containerMounts"))} (${container.length})</summary>`
        + container.map((p) => partitionHtml(p, true)).join("") + `</details>`
      : ""));
}

function updateSubtitle(s) {
  if (!s) return;
  $("#page-subtitle").textContent =
    `${s.distro} · ${s.hostname} · uptime ${fmtUptime(s.uptime_secs, state.lang)}`;
}
function renderSnapshot(s, rerenderOnly) {
  state.snapshot = s;
  if (s.self_pid) state.selfPid = s.self_pid;
  updateSubtitle(s);
  // Halaman Penyimpanan hanya butuh daftar partisi; jangan render
  // ulang seluruh Ringkasan yang sedang tidak terlihat.
  if (state.page === "storage") { renderPartitions(s); return; }
  if (state.page !== "overview") return;
  const memPct = s.mem_total > 0 ? s.mem_used / s.mem_total * 100 : 0;
  if (!rerenderOnly) {
    pushHistory("cpu", s.cpu_percent);
    pushHistory("mem", memPct);
    pushHistory("net", s.net_rx_rate + s.net_tx_rate);
  }

  $("#ov-cpu").textContent = Math.round(s.cpu_percent);
  $("#ov-cpu-temp").textContent = s.cpu_temp_c != null ? Math.round(s.cpu_temp_c) + "°C" : "";
  $("#ov-cpu-model").textContent = s.cpu_model
    + (s.cpu_freq_mhz ? " · " + (s.cpu_freq_mhz / 1000).toFixed(2) + " GHz" : "")
    + " · " + s.cpu_cores.length + " " + t("cores");
  setHtmlIfChanged($("#ov-cpu-cores"), s.cpu_cores.map((v, i) =>
    `<div class="core-row"><span class="core-label">C${i}</span>
       <div class="core-track"><div class="core-fill" style="width:${Math.max(0, Math.min(100, v))}%"></div></div>
       <span class="core-pct">${Math.round(v)}%</span></div>`).join(""));

  $("#ov-mem").textContent = Math.round(memPct);
  $("#ov-mem-detail").textContent = fmtBytes(s.mem_used) + " / " + fmtBytes(s.mem_total)
    + " · " + t("available") + " " + fmtBytes(s.mem_available);
  const memBar = $("#ov-mem-bar");
  memBar.style.width = Math.min(100, memPct) + "%";
  memBar.className = barClass(memPct);
  $("#ov-swap").textContent = s.swap_total > 0
    ? "Swap " + fmtBytes(s.swap_used) + " / " + fmtBytes(s.swap_total)
    : t("noSwap");

  $("#ov-gpu").textContent = s.gpu || t("notDetected");

  $("#ov-net-rx").textContent = fmtRate(s.net_rx_rate);
  $("#ov-net-tx").textContent = fmtRate(s.net_tx_rate);
  $("#ov-disk-r").textContent = fmtRate(s.disk_read_rate);
  $("#ov-disk-w").textContent = fmtRate(s.disk_write_rate);
  const physical = s.net.filter((n) => !n.virtual_iface);
  const virtual = s.net.filter((n) => n.virtual_iface);
  const shownIfaces = physical.length ? physical : s.net;
  let ifaceText = shownIfaces.map((n) =>
    `${n.name}: ↓ ${fmtBytes(n.rx_total)} · ↑ ${fmtBytes(n.tx_total)}`).join("  |  ");
  if (physical.length && virtual.length) {
    const vRx = virtual.reduce((sum, n) => sum + n.rx_total, 0);
    const vTx = virtual.reduce((sum, n) => sum + n.tx_total, 0);
    ifaceText += `  |  ${virtual.length} ${t("virtualIfaces")} (${virtual.map((n) => n.name).join(", ")}): ↓ ${fmtBytes(vRx)} · ↑ ${fmtBytes(vTx)}`;
  }
  $("#ov-net-ifaces").textContent = ifaceText || t("noNetwork");

  const batteryText = s.battery
    ? `${s.battery.percent}% · ${batteryStatusLabel(s.battery.status, state.lang)}`
      + (s.battery.ac_online === true
        ? " · " + t("acConnected")
        : s.battery.ac_online === false
          ? " · " + t("onBattery") : "")
    : t("notDetectedLower");
  setHtmlIfChanged($("#ov-system"), [
    ["Distro", s.distro], ["Kernel", s.kernel], ["Hostname", s.hostname],
    [t("user"), s.user], ["Uptime", fmtUptime(s.uptime_secs, state.lang)],
    ["Load average", s.load.map((v) => v.toFixed(2)).join(" · ")],
    [t("runningProcesses"), String(s.process_count)],
    [t("battery"), batteryText],
  ].map(([k, v]) => `<div><dt>${esc(k)}</dt><dd>${esc(v)}</dd></div>`).join(""));

  $("#ov-proc-count").textContent = tf("processesCount", { count: s.process_count });
  setHtmlIfChanged($("#ov-top"), s.top_processes.map((p) =>
    `<tr><td>${esc(p.name)} <span class="muted small">#${p.pid}</span></td>
     <td class="num">${p.cpu_percent.toFixed(1)}</td><td class="num">${fmtBytes(p.mem_bytes)}</td></tr>`).join("")
    || `<tr><td colspan="3" class="muted">—</td></tr>`);

  renderPartitions(s);

  updateSubtitle(s);

  drawSpark("spark-cpu", state.history.cpu, 100);
  drawSpark("spark-mem", state.history.mem, 100);
  drawSpark("spark-net", state.history.net, null);
}

async function refreshSnapshot(forceSlow) {
  state.lastSnapshotAt = Date.now();
  try {
    const s = isPreview ? demoSnapshot() : await call("get_snapshot", { forceSlow: !!forceSlow });
    renderSnapshot(s);
    showError("");
  } catch (err) {
    showError(tf("snapshotFailed", { error: err }));
  }
}

// ---------------------------------------------------------- processes
function setTextIfChanged(el, text) {
  if (el && el.textContent !== text) el.textContent = text;
}
// Baris tabel proses dibuat sekali per PID lalu dipakai ulang: tiap
// refresh hanya sel yang berubah yang disentuh, bukan innerHTML 100
// baris. Ini penekan CPU render utama di halaman Proses (v0.1.2).
function createProcRow() {
  const tr = document.createElement("tr");
  tr.innerHTML = `<td></td><td><strong></strong></td><td></td>
    <td class="num"></td><td class="num"></td><td class="num"></td>`;
  const cells = tr.children;
  return {
    tr, pid: cells[0], name: cells[1].firstElementChild, user: cells[2],
    cpu: cells[3], ram: cells[4], action: cells[5], actionKey: "",
  };
}
function updateProcRow(row, p) {
  setTextIfChanged(row.pid, String(p.pid));
  setTextIfChanged(row.name, p.name);
  if (row.name.title !== p.name) row.name.title = p.name;
  setTextIfChanged(row.user, p.user || "");
  setTextIfChanged(row.cpu, p.cpu_percent.toFixed(1));
  setTextIfChanged(row.ram, fmtBytes(p.mem_bytes));
  const kind = (p.is_self || p.pid === state.selfPid) ? "self"
    : (p.is_mine && p.pid > 1) ? "kill" : "none";
  const actionKey = kind + "|" + state.lang + "|" + p.name;
  if (row.actionKey !== actionKey) {
    row.actionKey = actionKey;
    row.action.innerHTML = kind === "self"
      ? `<span class="muted small">${esc(t("selfProc"))}</span>`
      : kind === "kill"
        ? `<button type="button" class="btn small-btn" data-kill="${p.pid}" data-kill-name="${esc(p.name)}">${esc(t("stop"))}</button>`
        : "";
  }
}
function renderProcesses() {
  const query = $("#proc-search").value;
  const onlyMine = $("#proc-mine").checked;
  const rows = sortProcesses(
    filterProcesses(state.processes, query, onlyMine),
    state.procSort.key, state.procSort.dir);
  // Default 50 baris; 100 hanya bila pengguna memintanya.
  const shown = rows.slice(0, state.procShow100 ? 100 : 50);
  setTextIfChanged($("#proc-count"),
    tf("showingProcesses", {
      shown: shown.length, matches: rows.length, total: state.processes.length,
    }) + (rows.length > shown.length ? t("narrowSearch") : ""));
  const tbody = $("#proc-body");
  if (!shown.length) {
    state.procRows.clear();
    state.procOrder = "";
    setHtmlIfChanged(tbody,
      `<tr><td colspan="6" class="muted">${esc(t("noProcesses"))}</td></tr>`);
    return;
  }
  if (!state.procRows.size && tbody.firstElementChild) {
    tbody.innerHTML = "";
    tbody._lastHtml = null;
  }
  const desired = new Set(shown.map((p) => p.pid));
  for (const [pid, row] of state.procRows) {
    if (!desired.has(pid)) { row.tr.remove(); state.procRows.delete(pid); }
  }
  const order = shown.map((p) => p.pid).join(",");
  const orderChanged = order !== state.procOrder;
  for (const p of shown) {
    let row = state.procRows.get(p.pid);
    if (!row) { row = createProcRow(); state.procRows.set(p.pid, row); }
    updateProcRow(row, p);
    // appendChild baris yang sudah ada = memindah node; hanya lakukan
    // bila urutan tampil benar-benar berubah.
    if (orderChanged) tbody.appendChild(row.tr);
  }
  state.procOrder = order;
}
// Satu listener delegasi untuk semua tombol Hentikan (bukan 100
// listener baru tiap render).
$("#proc-body").addEventListener("click", (e) => {
  const btn = e.target.closest("[data-kill]");
  if (btn) killProcessFlow(Number(btn.dataset.kill), btn.dataset.killName);
});

async function refreshProcesses() {
  state.lastProcessesAt = Date.now();
  try {
    state.processes = isPreview ? demoProcesses() : await call("get_processes");
    renderProcesses();
  } catch (err) {
    showError(tf("processesFailed", { error: err }));
  }
}

async function killProcessFlow(pid, name) {
  const ok = await confirmModal(
    t("killTitle"),
    tf("killBody", { name: esc(name), pid }),
    t("killConfirm"));
  if (!ok) return;
  try {
    await call("kill_process", { pid });
    toast(tf("killSent", { pid }));
    setTimeout(refreshProcesses, 600);
  } catch (err) {
    toast(tf("failed", { error: err }), 6000);
  }
}

$("#proc-search").addEventListener("input", renderProcesses);
$("#proc-mine").addEventListener("change", renderProcesses);
$("#proc-show100").addEventListener("change", (e) => {
  state.procShow100 = e.target.checked;
  renderProcesses();
});
$$("#proc-table th.sortable").forEach((th) => {
  th.addEventListener("click", () => {
    const key = th.dataset.sort;
    if (state.procSort.key === key) {
      state.procSort.dir = state.procSort.dir === "desc" ? "asc" : "desc";
    } else {
      state.procSort = { key, dir: key === "name" || key === "user" ? "asc" : "desc" };
    }
    renderProcesses();
  });
});

// ---------------------------------------------------------- storage & clean
function renderCleanItems() {
  const items = state.cleanItems;
  if (!items.length) return;
  const checkedBefore = new Set(
    $$("#clean-list input[data-clean-id]:checked").map((cb) => cb.dataset.cleanId));
  $("#clean-list").innerHTML = items.map((item) => {
    const text = cleanerText(item, state.lang);
    if (!item.executable) {
      return `<div class="check-item">
        <span class="pill info">info</span>
        <div class="grow">
          <div class="title">${esc(text.label)}</div>
          <div class="path mono">${esc(item.path)}</div>
          <div class="muted small">${esc(text.note)}</div>
          ${item.suggestion ? `<div class="mono small" style="margin-top:4px">${esc(t("manualSuggestion"))}: ${esc(item.suggestion)}</div>` : ""}
        </div>
      </div>`;
    }
    const disabled = !item.exists || item.size_bytes === 0;
    return `<label class="clean-item" style="${disabled ? "opacity:.55" : "cursor:pointer"}">
      <input type="checkbox" data-clean-id="${esc(item.id)}" ${disabled ? "disabled" : ""} ${checkedBefore.has(item.id) && !disabled ? "checked" : ""}>
      <div class="grow">
        <div class="title">${esc(text.label)}</div>
        <div class="path mono">${esc(item.path)}</div>
        <div class="muted small">${esc(text.note)}</div>
      </div>
      <div class="size">${item.exists ? fmtBytes(item.size_bytes) : esc(t("notExists"))}
        <div class="muted small" style="font-weight:400;text-align:right">${item.exists ? item.file_count.toLocaleString(numLocale()) + " " + esc(t("files")) + (item.truncated ? " (" + esc(t("partial")) + ")" : "") : ""}</div>
      </div>
    </label>`;
  }).join("");
  const updateBtn = () => {
    const any = $$("#clean-list input[data-clean-id]:checked").length > 0;
    $("#clean-run").disabled = !any;
  };
  $$("#clean-list input[data-clean-id]").forEach((cb) => cb.addEventListener("change", updateBtn));
  updateBtn();
}

function renderCleanResults() {
  const results = state.cleanResults;
  if (!results) return;
  const freed = results.reduce((sum, r) => sum + r.freed_bytes, 0);
  $("#clean-result").innerHTML = `<div class="result-box">
    <strong>${esc(tf("cleanDone", { freed: fmtBytes(freed) }))}</strong>
    <ul>${results.map((r) => {
      const label = cleanerText(r, state.lang).label;
      const note = r.errors > 0
        ? tf("cleanResultErrors", { count: r.errors })
        : r.removed_entries > 0 ? t("cleanResultClean") : t("cleanResultNoChange");
      return `<li>${esc(label)}: ${fmtBytes(r.freed_bytes)} (${r.removed_entries} ${esc(t("items"))}) — ${esc(note)}</li>`;
    }).join("")}</ul>
  </div>`;
}

async function scanCleaner() {
  const btn = $("#clean-scan");
  btn.disabled = true;
  btn.textContent = t("scanning");
  try {
    state.cleanItems = await call("cleaner_scan");
    renderCleanItems();
  } catch (err) {
    toast(tf("cleanScanFailed", { error: err }), 6000);
  } finally {
    btn.disabled = false;
    btn.textContent = t("scan");
  }
}
$("#clean-scan").addEventListener("click", scanCleaner);

$("#clean-run").addEventListener("click", async () => {
  const ids = $$("#clean-list input[data-clean-id]:checked").map((cb) => cb.dataset.cleanId);
  if (!ids.length) return;
  const chosen = state.cleanItems.filter((i) => ids.includes(i.id));
  const total = chosen.reduce((sum, i) => sum + i.size_bytes, 0);
  const ok = await confirmModal(
    t("cleanConfirmTitle"),
    chosen.map((i) => `• <strong>${esc(cleanerText(i, state.lang).label)}</strong> — ${fmtBytes(i.size_bytes)}`).join("<br>") +
    tf("cleanConfirmBody", { total: fmtBytes(total) }),
    t("cleanConfirm"));
  if (!ok) return;
  const btn = $("#clean-run");
  btn.disabled = true;
  btn.textContent = t("cleaning");
  try {
    const results = await call("cleaner_clean", { ids });
    state.cleanResults = results;
    renderCleanResults();
    const freed = results.reduce((sum, r) => sum + r.freed_bytes, 0);
    toast(tf("cleanToast", { freed: fmtBytes(freed) }));
    await scanCleaner();
    refreshSnapshot(true);
  } catch (err) {
    toast(tf("cleanFailed", { error: err }), 6000);
  } finally {
    btn.textContent = t("cleanSelected");
    btn.disabled = $$("#clean-list input[data-clean-id]:checked").length === 0;
  }
});

// ---------------------------------------------------------- disk analyzer
function renderAnalyzeResult() {
  const r = state.analyzeResult;
  if (!r) return;
  $("#analyze-status").textContent =
    tf("analyzeDone", {
      files: r.scanned_files.toLocaleString(numLocale()),
      bytes: fmtBytes(r.scanned_bytes),
    }) + (r.truncated ? t("analyzeTruncated") : "");
  const dupHtml = r.duplicates.length
    ? r.duplicates.map((d) => `<div class="dup-group">
        <strong>${fmtBytes(d.size)}</strong> × ${d.paths.length} ${esc(t("copies"))}
        <span class="muted small">(${esc(t("wasted"))} ${fmtBytes(d.wasted_bytes)} · SHA-256 ${esc(d.hash.slice(0, 12))}…)</span>
        <ul>${d.paths.map((path) => `<li class="mono small">${esc(path)}</li>`).join("")}</ul>
      </div>`).join("")
    : `<p class="muted">${esc(t("noDuplicates"))}</p>`;
  $("#analyze-result").innerHTML = `
    <h3 style="margin:16px 0 6px">${esc(tf("largestIn", { root: r.root }))}</h3>
    <table class="table compact"><thead><tr><th>File</th><th class="num">${esc(t("size"))}</th></tr></thead>
    <tbody>${r.largest.map((f) => `<tr><td class="mono small">${esc(f.path)}</td><td class="num">${fmtBytes(f.size)}</td></tr>`).join("")}</tbody></table>
    <h3 style="margin:20px 0 6px">${esc(t("duplicates"))} <span class="muted small">${esc(tf("duplicateSummary", { wasted: fmtBytes(r.duplicate_wasted_bytes), count: r.hashed_files }))}</span></h3>
    ${dupHtml}
    <p class="muted small">${esc(t("duplicateNote"))}</p>`;
}
$("#analyze-run").addEventListener("click", async () => {
  const btn = $("#analyze-run");
  const path = $("#analyze-path").value.trim();
  btn.disabled = true;
  $("#analyze-status").textContent = t("analyzeScanning");
  try {
    state.analyzeResult = await call("analyze_disk", { path: path || null });
    renderAnalyzeResult();
  } catch (err) {
    $("#analyze-status").textContent = "";
    toast(tf("analyzeFailed", { error: err }), 7000);
  } finally {
    btn.disabled = false;
  }
});

// ---------------------------------------------------------- security
function statusLabel(status) {
  return t({ ok: "statusOk", warn: "statusWarn", bad: "statusBad", unknown: "statusUnknown" }[status] || "statusUnknown");
}

function setScore(el, score) {
  el.textContent = score == null ? "–" : String(score);
  el.className = el.className.replace(/\b(good|mid|poor)\b/g, "").trim()
    + (scoreClass(score) ? " " + scoreClass(score) : "");
}

function renderSecurity(report) {
  state.security = report;
  state.securityLoaded = true;
  setScore($("#sec-score"), report.score);
  setScore($("#ov-score"), report.score);
  $("#ov-score-note").textContent = report.score == null
    ? t("scoreNoData") : t("scoreKnown");
  $("#sec-checks").innerHTML = report.checks.map((c) => `<div class="check-item">
      <span class="pill ${esc(c.status)}">${esc(statusLabel(c.status))}</span>
      <div class="grow">
        <div class="title">${esc((SECURITY_LABELS[state.lang] || {})[c.id] || c.label)}${c.weight ? ` <span class="muted small">(${esc(tf("weight", { weight: c.weight }))})</span>` : ""}</div>
        <div class="muted small">${esc(securityDetailText(c, state.lang))}</div>
      </div>
    </div>`).join("");
  $("#sec-ports").innerHTML = report.listening_ports.length
    ? `<table class="table compact"><thead><tr><th>Port</th><th>Proto</th><th>${esc(t("address"))}</th><th>${esc(t("reach"))}</th></tr></thead>
       <tbody>${report.listening_ports.map((p) => `<tr>
         <td><strong>${p.port}</strong></td><td>${esc(p.proto)}</td>
         <td class="mono small">${esc(p.address)}</td>
         <td>${p.scope === "loopback" ? `<span class="pill ok">${esc(t("scopeLocal"))}</span>`
           : p.scope === "private" ? `<span class="pill warn">${esc(t("scopePrivate"))}</span>`
           : `<span class="pill warn">${esc(t("scopeWide"))}</span>`}</td>
       </tr>`).join("")}</tbody></table>`
    : `<p class="muted">${esc(t("noListening"))}</p>`;
  $("#sec-extra").innerHTML = `
    <div class="muted small" style="margin-bottom:6px">${esc(t("startupApps"))} (${report.autostart_apps.length})</div>
    ${report.autostart_apps.length
      ? `<ul style="margin:0 0 14px;padding-left:18px">${report.autostart_apps.map((a) => `<li>${esc(a)}</li>`).join("")}</ul>`
      : `<p class="muted" style="margin:0 0 14px">${esc(t("none"))}</p>`}
    <div class="muted small" style="margin-bottom:6px">${esc(t("failedUnitsCount"))} (${report.failed_units.length})</div>
    ${report.failed_units.length
      ? `<ul style="margin:0;padding-left:18px">${report.failed_units.map((u) => `<li class="mono small">${esc(u)}</li>`).join("")}</ul>`
      : `<p class="muted" style="margin:0">${esc(t("noneCelebrate"))}</p>`}`;
}

async function runSecurity() {
  const btn = $("#security-run");
  btn.disabled = true;
  btn.textContent = t("auditing");
  try {
    renderSecurity(await call("security_audit"));
  } catch (err) {
    toast(tf("auditFailed", { error: err }), 6000);
  } finally {
    btn.disabled = false;
    btn.textContent = t("runAudit");
  }
}
$("#security-run").addEventListener("click", runSecurity);

// ---------------------------------------------------------- tools
function powerLabel(profile) {
  return t({ "power-saver": "powerSaver", balanced: "balanced", performance: "performance" }[profile] || profile);
}
function renderTools(info) {
  state.toolsInfo = info;
  state.toolsLoaded = true;
  $("#tools-power").innerHTML = info.power_profile
    ? `<p style="margin-top:0">${esc(t("activeProfile"))} <strong>${esc(powerLabel(info.power_profile))}</strong></p>
       <div class="btn-row">${info.power_profiles_available.map((profile) =>
         `<button type="button" class="btn ${profile === info.power_profile ? "primary" : ""}" data-power="${esc(profile)}">${esc(powerLabel(profile))}</button>`).join("")}</div>`
    : `<p class="muted">${esc(t("noPowerDaemon"))}</p>`;
  $$("#tools-power [data-power]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      try {
        await call("set_power_profile", { profile: btn.dataset.power });
        toast(tf("powerChanged", { profile: powerLabel(btn.dataset.power) }));
        loadTools();
      } catch (err) { toast(tf("failed", { error: err }), 6000); }
    });
  });
  $("#tools-failed").innerHTML = info.failed_units.length
    ? `<ul style="margin:0;padding-left:18px">${info.failed_units.map((u) => `<li class="mono small">${esc(u)}</li>`).join("")}</ul>
       <p class="muted small">${esc(t("detail"))}: <span class="mono">systemctl status &lt;unit&gt;</span></p>`
    : `<p class="muted" style="margin:0">${esc(t("noFailedUnits"))}</p>`;
  const autostartToggle = $("#autostart-toggle");
  if (autostartToggle) autostartToggle.checked = !!info.autostart_enabled;
  $("#tools-dns-note").textContent = info.resolved_active === true
    ? t("resolvedActive")
    : info.resolved_active === false ? t("resolvedInactive") : "";
}
async function loadTools() {
  try {
    renderTools(await call("system_tools"));
  } catch (err) {
    toast(tf("toolsFailed", { error: err }), 6000);
  }
}

$$("[data-open-folder]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    try { await call("open_folder", { kind: btn.dataset.openFolder }); toast(t("folderOpened")); }
    catch (err) { toast(tf("failed", { error: err }), 6000); }
  });
});
$("#flush-dns").addEventListener("click", async () => {
  try { await call("flush_dns"); toast(t("dnsFlushed")); }
  catch (err) { toast(tf("failed", { error: err }), 7000); }
});
$("#autostart-toggle").addEventListener("change", async (e) => {
  const wanted = e.target.checked;
  e.target.disabled = true;
  try {
    const status = await call("set_autostart", { enabled: wanted });
    e.target.checked = !!status.enabled;
    $("#autostart-path").textContent = status.path || "";
    if (state.toolsInfo) state.toolsInfo.autostart_enabled = !!status.enabled;
    toast(t(status.enabled ? "autostartOn" : "autostartOff"));
  } catch (err) {
    e.target.checked = !wanted;
    toast(tf("failed", { error: err }), 7000);
  } finally { e.target.disabled = false; }
});
$$("[data-export]").forEach((btn) => {
  btn.addEventListener("click", async () => {
    btn.disabled = true;
    try {
      const path = await call("export_report", { format: btn.dataset.export });
      state.exportPath = path;
      $("#export-result").textContent = tf("savedTo", { path });
      toast(t("reportSaved"));
    } catch (err) {
      toast(tf("exportFailed", { error: err }), 7000);
    } finally { btn.disabled = false; }
  });
});

// ---------------------------------------------------------- help
const HELP_HTML = {
  id: `
    <p>MyDevice Linux adalah monitor sistem, pembersih aman, dan audit keamanan
    yang berjalan <strong>100% lokal</strong>: tanpa akun, tanpa telemetri, tanpa
    koneksi jaringan, dan tanpa sudo. Data dibaca dari <span class="mono">/proc</span>,
    <span class="mono">/sys</span>, dan perintah sistem standar.</p>
    <h3>Ringkasan</h3>
    <p>CPU total &amp; per-core, suhu CPU (bila sensor terbaca), memori/swap,
    jaringan dan I/O disk per detik, baterai, partisi, proses teratas, dan skor
    keamanan. Diperbarui tiap ±2 detik, dan berhenti saat jendela tidak terlihat.
    Utilisasi GPU tidak ditampilkan karena di Linux tidak ada cara aman
    membacanya tanpa alat khusus vendor — nama GPU tetap ditampilkan dari
    <span class="mono">lspci</span>.</p>
    <h3>Proses</h3>
    <p>Daftar proses dengan CPU% (dari selisih waktu CPU antar-sampel), RAM,
    pencarian, dan sortir; diperbarui tiap ±3 detik dan menampilkan 50 baris
    teratas (centang “Tampilkan 100” untuk lebih banyak).
    <strong>Hentikan</strong> mengirim SIGTERM dan hanya untuk proses milikmu
    sendiri; PID 1 dan aplikasi ini sendiri ditolak.</p>
    <h3>Penyimpanan &amp; Bersih</h3>
    <p>Pembersih hanya menyentuh kategori cache/sampah milik pengguna dari daftar
    tetap di backend (Sampah, thumbnail, fontconfig, shader Mesa, cache
    Flatpak/npm/pip/Yarn/Cargo/Gradle). Yang dihapus hanya <em>isi</em> folder
    kategori, foldernya tetap ada, symlink tidak diikuti, dan selalu ada
    konfirmasi berisi daftar + total ukuran. Kategori sistem (journal, cache
    APT) hanya ditampilkan sebagai info + saran perintah manual karena butuh sudo.</p>
    <p>Analisis disk memindai folder di dalam home (maks. 60.000 file, kedalaman
    14), menampilkan file terbesar dan duplikat berukuran ≥1 MiB yang hash
    SHA-256-nya sama. Duplikat <strong>tidak</strong> dihapus otomatis —
    periksa dulu, lalu hapus manual lewat file manager.</p>
    <h3>Keamanan</h3>
    <p>Audit read-only (dijalankan sekali saat aplikasi dibuka supaya skor
    langsung tampil di Ringkasan): firewall, server SSH, port listening, unit
    systemd gagal, izin folder home, enkripsi disk (LUKS), pembaruan keamanan
    dari daftar paket lokal, Secure Boot, dan aplikasi startup. Yang tidak
    terbaca tanpa sudo dilaporkan <strong>“Tidak diketahui”</strong> — bukan
    ditebak — dan dikeluarkan dari skor. Skor = rata-rata berbobot cek yang
    diketahui (OK penuh, Perhatian setengah, Masalah nol).</p>
    <h3>Alat Sistem</h3>
    <p>Profil daya lewat power-profiles-daemon (bila terpasang), buka folder,
    flush cache DNS systemd-resolved, daftar unit gagal, dan ekspor laporan
    HTML/JSON ke Downloads. Di sini juga ada toggle <strong>jalankan saat
    login</strong>: aplikasi mulai tersembunyi di tray. Tombol tutup (X)
    menyembunyikan jendela ke tray (refresh berhenti selama tersembunyi);
    klik ikon tray untuk tampil/sembunyi, dan keluar lewat menu tray
    “Keluar”.</p>
    <h3>Pintasan</h3>
    <ul>
      <li><kbd>Ctrl</kbd>+<kbd>K</kbd> — palet perintah (pindah halaman &amp; aksi cepat)</li>
      <li>Tema gelap/terang, warna aksen, dan bahasa ID/EN ada di sidebar kiri bawah.</li>
    </ul>
    <h3>Catatan keamanan cleaner</h3>
    <ul>
      <li>Frontend hanya mengirim ID kategori; path ditentukan backend dari daftar tetap.</li>
      <li>Path kanonis kategori harus berada di dalam home, selain itu ditolak.</li>
      <li>Tidak ada perintah shell: semua perintah eksternal memakai argumen terpisah.</li>
      <li>Tidak ada sudo di mana pun di aplikasi ini.</li>
    </ul>`,
  en: `
    <p>MyDevice Linux is a system monitor, safe cleaner, and security audit
    that runs <strong>100% locally</strong>: no account, no telemetry, no
    network connection, and no sudo. Data is read from <span class="mono">/proc</span>,
    <span class="mono">/sys</span>, and standard system commands.</p>
    <h3>Overview</h3>
    <p>Total &amp; per-core CPU, CPU temperature (when a sensor is readable),
    memory/swap, network and disk I/O per second, battery, partitions, top
    processes, and the security score. Updated every ±2 seconds, and paused
    while the window is hidden. GPU utilization is not shown because Linux
    has no safe way to read it without vendor-specific tools — the GPU name
    is still shown from <span class="mono">lspci</span>.</p>
    <h3>Processes</h3>
    <p>Process list with CPU% (from CPU-time deltas between samples), RAM,
    search, and sorting; updated every ±3 seconds showing the top 50 rows
    (tick “Show 100” for more). <strong>Stop</strong> sends SIGTERM and only
    works for your own processes; PID 1 and this app itself are refused.</p>
    <h3>Storage &amp; Clean</h3>
    <p>The cleaner only touches user cache/trash categories from a fixed
    backend list (Trash, thumbnails, fontconfig, Mesa shaders, and
    Flatpak/npm/pip/Yarn/Cargo/Gradle caches). Only the <em>contents</em> of
    each category folder are deleted, the folder itself stays, symlinks are
    not followed, and there is always a confirmation listing the categories
    and total size. System categories (journal, APT cache) are shown as info
    plus a manual command suggestion because they need sudo.</p>
    <p>The disk analyzer scans a folder inside your home (max 60,000 files,
    depth 14), showing the largest files and duplicates of ≥1 MiB with the
    same SHA-256 hash. Duplicates are <strong>never</strong> deleted
    automatically — check first, then delete manually in your file manager.</p>
    <h3>Security</h3>
    <p>A read-only audit (run once when the app opens so the score shows on
    the Overview right away): firewall, SSH server, listening ports, failed
    systemd units, home folder permissions, disk encryption (LUKS), security
    updates from local package lists, Secure Boot, and startup apps. Anything
    unreadable without sudo is reported as <strong>“Unknown”</strong> — never
    guessed — and excluded from the score. The score is the weighted average
    of known checks (OK full, Warning half, Problem zero).</p>
    <h3>System Tools</h3>
    <p>Power profile via power-profiles-daemon (when installed), open folders,
    flush the systemd-resolved DNS cache, failed unit list, and HTML/JSON
    report export to Downloads. This page also has the <strong>run at
    login</strong> toggle: the app starts hidden in the tray. The close
    button (X) hides the window to the tray (refresh pauses while hidden);
    click the tray icon to show/hide, and quit from the tray menu
    “Quit”.</p>
    <h3>Shortcuts</h3>
    <ul>
      <li><kbd>Ctrl</kbd>+<kbd>K</kbd> — command palette (page jumps &amp; quick actions)</li>
      <li>Dark/light theme, accent color, and ID/EN language live at the bottom of the left sidebar.</li>
    </ul>
    <h3>Cleaner safety notes</h3>
    <ul>
      <li>The frontend only sends category IDs; paths come from the backend's fixed list.</li>
      <li>A category's canonical path must be inside your home, or it is refused.</li>
      <li>No shell commands: every external command uses separate arguments.</li>
      <li>No sudo anywhere in this app.</li>
    </ul>`,
};
function renderHelp() {
  $("#help-body").innerHTML = HELP_HTML[state.lang] || HELP_HTML.id;
}

// ---------------------------------------------------------- navigasi
const PAGE_TITLES = {
  overview: "navOverview", processes: "navProcesses", storage: "navStorage",
  security: "navSecurity", tools: "navTools", help: "navHelp",
};
function gotoPage(page) {
  state.page = page;
  $$("#nav button").forEach((b) => b.classList.toggle("active", b.dataset.page === page));
  $$(".page").forEach((s) => s.classList.toggle("active", s.id === "page-" + page));
  $("#page-title").textContent = t(PAGE_TITLES[page]);
  if (page === "processes") refreshProcesses();
  if (page === "overview" || page === "storage") refreshSnapshot();
  if (page === "security" && !state.securityLoaded && !isPreview) runSecurity();
  if (page === "tools" && !state.toolsLoaded && !isPreview) loadTools();
}
$$("#nav button").forEach((b) => b.addEventListener("click", () => gotoPage(b.dataset.page)));
$$("[data-goto]").forEach((b) => b.addEventListener("click", () => gotoPage(b.dataset.goto)));

// ---------------------------------------------------------- palet perintah
const COMMANDS = [
  { labelKey: "cmdOverview", hintKey: "pageHint", run: () => gotoPage("overview") },
  { labelKey: "cmdProcesses", hintKey: "pageHint", run: () => gotoPage("processes") },
  { labelKey: "cmdStorage", hintKey: "pageHint", run: () => gotoPage("storage") },
  { labelKey: "cmdSecurity", hintKey: "pageHint", run: () => gotoPage("security") },
  { labelKey: "cmdTools", hintKey: "pageHint", run: () => gotoPage("tools") },
  { labelKey: "cmdHelp", hintKey: "pageHint", run: () => gotoPage("help") },
  { labelKey: "cmdScanCleaner", hintKey: "actionHint", run: () => { gotoPage("storage"); scanCleaner(); } },
  { labelKey: "cmdAnalyze", hintKey: "actionHint", run: () => { gotoPage("storage"); $("#analyze-run").click(); } },
  { labelKey: "cmdAudit", hintKey: "actionHint", run: () => { gotoPage("security"); runSecurity(); } },
  { labelKey: "cmdExportHtml", hintKey: "actionHint", run: () => { gotoPage("tools"); document.querySelector('[data-export="html"]').click(); } },
  { labelKey: "cmdExportJson", hintKey: "actionHint", run: () => { gotoPage("tools"); document.querySelector('[data-export="json"]').click(); } },
  { labelKey: "cmdOpenHome", hintKey: "actionHint", run: () => document.querySelector('[data-open-folder="home"]').click() },
  { labelKey: "cmdOpenDownloads", hintKey: "actionHint", run: () => document.querySelector('[data-open-folder="downloads"]').click() },
  { labelKey: "cmdFlushDns", hintKey: "actionHint", run: () => $("#flush-dns").click() },
  { labelKey: "cmdToggleTheme", hintKey: "appearanceHint", run: () => toggleTheme() },
];
let paletteIndex = 0;
let paletteFiltered = COMMANDS.slice();

function renderPalette() {
  $("#palette-list").innerHTML = paletteFiltered.map((c, i) =>
    `<li data-idx="${i}" class="${i === paletteIndex ? "selected" : ""}">
       <span>${esc(t(c.labelKey))}</span><span class="hint">${esc(t(c.hintKey))}</span></li>`).join("")
    || `<li class="muted">${esc(t("noCommands"))}</li>`;
  $$("#palette-list li[data-idx]").forEach((li) => {
    li.addEventListener("click", () => runPaletteCommand(Number(li.dataset.idx)));
  });
}
function openPalette() {
  $("#palette").classList.remove("hidden");
  const input = $("#palette-input");
  input.value = "";
  paletteFiltered = COMMANDS.slice();
  paletteIndex = 0;
  renderPalette();
  input.focus();
}
function closePalette() { $("#palette").classList.add("hidden"); }
function runPaletteCommand(idx) {
  const cmd = paletteFiltered[idx];
  closePalette();
  if (cmd) cmd.run();
}
$("#palette-open").addEventListener("click", openPalette);
$("#palette").addEventListener("click", (e) => { if (e.target.id === "palette") closePalette(); });
$("#palette-input").addEventListener("input", (e) => {
  const q = e.target.value.trim().toLowerCase();
  paletteFiltered = COMMANDS.filter((c) =>
    t(c.labelKey).toLowerCase().includes(q)
    || I18N.id[c.labelKey].toLowerCase().includes(q)
    || I18N.en[c.labelKey].toLowerCase().includes(q));
  paletteIndex = 0;
  renderPalette();
});
document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    if ($("#palette").classList.contains("hidden")) openPalette(); else closePalette();
    return;
  }
  if (e.key === "Escape") { closePalette(); closeModal(false); return; }
  if ($("#palette").classList.contains("hidden")) return;
  if (e.key === "ArrowDown") {
    e.preventDefault();
    paletteIndex = Math.min(paletteIndex + 1, paletteFiltered.length - 1);
    renderPalette();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    paletteIndex = Math.max(paletteIndex - 1, 0);
    renderPalette();
  } else if (e.key === "Enter") {
    e.preventDefault();
    runPaletteCommand(paletteIndex);
  }
});

// ---------------------------------------------------------- tema / aksen / bahasa
function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  localStorage.setItem("md-theme", theme);
  $("#theme-toggle").innerHTML = (theme === "dark" ? "☾ " : "☀ ")
    + `<span>${esc(t(theme === "dark" ? "dark" : "light"))}</span>`;
}
function toggleTheme() {
  applyTheme(document.documentElement.dataset.theme === "dark" ? "light" : "dark");
  if (state.snapshot) renderSnapshot(state.snapshot, true);
}
$("#theme-toggle").addEventListener("click", toggleTheme);

function applyAccent(accent) {
  document.documentElement.dataset.accent = accent;
  state.accentColor = getComputedStyle(document.documentElement)
    .getPropertyValue("--accent").trim() || "#2dd4bf";
  localStorage.setItem("md-accent", accent);
  $$(".accent-dot").forEach((d) => d.classList.toggle("active", d.dataset.accent === accent));
}
$$(".accent-dot").forEach((d) => d.addEventListener("click", () => {
  applyAccent(d.dataset.accent);
  if (state.snapshot) renderSnapshot(state.snapshot, true);
}));

function applyLang(lang) {
  state.lang = lang;
  localStorage.setItem("md-lang", lang);
  document.documentElement.lang = lang;
  $$("[data-i18n]").forEach((el) => { el.textContent = t(el.dataset.i18n); });
  $$("[data-i18n-placeholder]").forEach((el) => {
    el.placeholder = t(el.dataset.i18nPlaceholder);
  });
  $$("[data-i18n-aria]").forEach((el) => {
    el.setAttribute("aria-label", t(el.dataset.i18nAria));
  });
  $$(".lang-switch button").forEach((b) => b.classList.toggle("active", b.dataset.lang === lang));
  if (!isPreview) invoke("set_tray_language", { lang }).catch(() => {});
  $("#page-title").textContent = t(PAGE_TITLES[state.page]);
  applyTheme(document.documentElement.dataset.theme || "dark");
  // Render ulang semua bagian dinamis yang sudah punya data supaya
  // tidak ada sisa bahasa sebelumnya di UI.
  renderHelp();
  if (state.snapshot) {
    // Data contoh pratinjau dibuat ulang supaya kata "(pratinjau)/
    // (preview)" ikut bahasa; data nyata cukup di-render ulang.
    if (isPreview) state.snapshot = demoSnapshot();
    updateSubtitle(state.snapshot);
    renderSnapshot(state.snapshot, true);
  }
  if (state.processes.length) renderProcesses();
  if (state.cleanItems.length) renderCleanItems();
  if (state.cleanResults) renderCleanResults();
  if (state.analyzeResult) renderAnalyzeResult();
  if (state.security) renderSecurity(state.security);
  if (state.toolsInfo) renderTools(state.toolsInfo);
  if (state.exportPath) {
    $("#export-result").textContent = tf("savedTo", { path: state.exportPath });
  }
  if (!$("#palette").classList.contains("hidden")) renderPalette();
}
$$(".lang-switch button").forEach((b) => b.addEventListener("click", () => applyLang(b.dataset.lang)));

// ---------------------------------------------------------- init
function tickClock() {
  $("#clock").textContent = new Date().toLocaleTimeString(
    state.lang === "id" ? "id-ID" : "en-GB", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
}
applyTheme(localStorage.getItem("md-theme") || "dark");
applyAccent(localStorage.getItem("md-accent") || "teal");
applyLang(state.lang);
renderHelp();
if (isPreview) $("#preview-banner").classList.remove("hidden");
tickClock();
refreshSnapshot();
// Audit sekali di awal supaya skor keamanan langsung tampil di
// Ringkasan (v0.1.0 menampilkan "—" sampai halaman Keamanan dibuka).
if (!isPreview) setTimeout(() => { if (!state.securityLoaded) runSecurity(); }, 900);
// Tick utama 1 detik hanya untuk jam + cek jadwal: snapshot
// Ringkasan/Penyimpanan tiap 2 detik, daftar Proses tiap 3 detik
// (render tabel adalah beban WebKit terbesar). Satu panggilan backend
// per tick untuk halaman aktif saja, berhenti saat jendela
// tersembunyi, dan tidak tumpang tindih.
setInterval(async () => {
  if (document.hidden) return;
  tickClock();
  if (state.tickBusy) return;
  const now = Date.now();
  const dueSnapshot = (state.page === "overview" || state.page === "storage")
    && now - state.lastSnapshotAt >= 2000;
  const dueProcesses = state.page === "processes"
    && now - state.lastProcessesAt >= 3000;
  if (!dueSnapshot && !dueProcesses) return;
  state.tickBusy = true;
  try {
    if (dueSnapshot) await refreshSnapshot();
    else await refreshProcesses();
  } finally {
    state.tickBusy = false;
  }
}, 1000);
}
