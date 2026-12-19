# MyDevice Linux

Monitor sistem, pembersih aman, pencari file besar & duplikat, audit keamanan
lokal, dan alat sistem untuk Linux — terinspirasi fitur aplikasi monitor
perangkat pada umumnya, diimplementasikan orisinal untuk Linux dengan
**Tauri v2 + Rust** dan frontend vanilla HTML/CSS/JS tanpa build step.

**100% lokal:** tanpa akun, tanpa telemetri, tanpa koneksi jaringan, tanpa
sudo. Data dibaca dari `/proc`, `/sys`, dan perintah sistem standar
(`df`, `ss`, `systemctl`, `lspci`, `powerprofilesctl`, `lsblk`).

Versi 0.1.3 · identifier `id.kreasiapps.mydevice` · target bundle **.deb saja**.

- Halaman unduhan: https://kreasiapps.github.io/MyDeviceLinux/
- Kode sumber & rilis .deb: https://github.com/kreasiapps/mydevice-linux
  (unduh paket dari halaman Releases repo tersebut)
- Lisensi: MIT (lihat `LICENSE`)

## Fitur

- **Ringkasan** — distro/kernel/hostname/pengguna, uptime, load average,
  CPU total + per-core + frekuensi + suhu (hwmon/thermal bila terbaca),
  RAM/swap, partisi utama, jaringan RX/TX per detik + total, I/O disk
  per detik (`/proc/diskstats`), baterai & status AC, nama GPU dari `lspci`
  (utilisasi GPU **tidak** dikarang — ditampilkan "tidak tersedia" bila tak
  terbaca), proses teratas, ringkasan penyimpanan, skor keamanan.
  Sparkline canvas, refresh ±2 detik (berhenti saat jendela tersembunyi).
- **Proses** — PID, nama, pengguna, CPU% dari delta antar-sampel, RAM;
  cari + sortir; diperbarui tiap ±3 detik, 50 baris teratas secara default
  (centang "Tampilkan 100" untuk lebih banyak); tombol Hentikan (SIGTERM)
  hanya untuk proses milik sendiri, dengan konfirmasi. PID 1 dan aplikasi
  ini sendiri ditolak backend.
- **Penyimpanan & Bersih**
  - Daftar partisi (mount, total, terpakai, kosong, %).
  - *Pembersih aman*: scan ukuran per kategori dari daftar tetap di backend —
    Sampah, thumbnail, fontconfig, shader Mesa, cache Flatpak, npm, pip,
    Yarn, registry Cargo, Gradle. Checkbox + konfirmasi berisi daftar dan
    total; yang dihapus hanya **isi** folder kategori, tanpa sudo, symlink
    tidak diikuti. Journal systemd & cache APT hanya info + saran perintah
    manual (butuh sudo, tidak dieksekusi).
  - *Analisis disk*: pindai folder di dalam home (default home; maks.
    60.000 file, kedalaman 14), tampilkan 30 file terbesar.
  - *Pencari duplikat*: file ≥1 MiB dikelompokkan menurut ukuran lalu hash
    SHA-256 isi (implementasi murni di `core.rs`, tanpa crate tambahan).
    Hasil hanya ditampilkan — **tidak ada tombol hapus duplikat**.
- **Keamanan** — audit read-only: firewall (UFW/firewalld; bila tak terbaca
  tanpa sudo statusnya "Tidak diketahui", tidak dikarang), server SSH, port
  listening (`ss`), unit systemd gagal, aplikasi startup
  (`~/.config/autostart`), izin folder home, enkripsi disk LUKS (sejauh
  `lsblk`), pembaruan keamanan dari daftar paket lokal (`apt-check`, tanpa
  network), Secure Boot. Skor dihitung transparan dari cek yang diketahui
  saja (OK penuh, Perhatian setengah, Masalah nol, Tidak diketahui dikeluarkan).
- **Alat Sistem** — profil daya `powerprofilesctl` (bila tersedia), unit
  gagal, buka folder home/Downloads (`xdg-open`), flush cache DNS
  (`resolvectl flush-caches`, hasil dilaporkan apa adanya), ekspor laporan
  HTML/JSON snapshot + audit ke `~/Downloads`, dan toggle **jalankan saat
  login** (menulis `~/.config/autostart/mydevice-linux.desktop` dengan
  argumen `--minimized`; status toggle dibaca dari keberadaan file itu).
- **Tray** — ikon gauge di tray (Cinnamon/GNOME/KDE lewat
  libayatana-appindicator): klik kiri tampil/sembunyi, menu klik-kanan
  "Tampilkan/Sembunyikan" dan "Keluar" mengikuti bahasa UI terakhir.
  Tombol tutup jendela (X) menyembunyikan ke tray, bukan keluar; selama
  tersembunyi refresh frontend berhenti (`document.hidden`) supaya idle
  tray benar-benar ringan. Keluar hanya dari menu tray. Bila tray tidak
  bisa dibuat (appindicator tidak terpasang), X menutup aplikasi seperti
  biasa dan `--minimized` tetap menampilkan jendela.
- **Bantuan & Panduan** — penjelasan tiap halaman + catatan keamanan cleaner.
- **Lainnya** — palet perintah `Ctrl+K`, tema gelap/terang, 5 warna aksen,
  bahasa ID/EN untuk UI utama termasuk teks dinamis, placeholder,
  konfirmasi, toast, Bantuan, label cleaner, dan detail audit yang dikenal.

## Perubahan v0.1.1

Dari screenshot pemakaian nyata di Linux Mint 22.3 (X405UQ):

- **CPU aplikasi sendiri diturunkan**: data statis (distro/kernel/hostname/
  model CPU/GPU) dibaca sekali; partisi di-cache 30 detik (df tidak lagi
  jalan tiap refresh), baterai/suhu 5 detik; daftar proses dipakai bersama
  snapshot & halaman Proses (tidak dobel, dan CPU% tidak lagi dihitung dari
  selang milidetik); UID proses dari metadata /proc, nama proses utuh
  di-cache per proses; frontend hanya memanggil backend untuk halaman aktif,
  render tabel proses dibatasi 100 baris teratas, refresh 2 detik dan
  berhenti saat jendela tersembunyi. Angka idle pastinya baru terbukti dari
  pemakaian berikutnya di mesin pengguna.
- Skor keamanan langsung tampil di Ringkasan (audit jalan sekali saat
  aplikasi dibuka).
- Laporan port diperbaiki: socket UDP ephemeral/terhubung tidak lagi
  terhitung, binding IPv4/IPv6 digabung per (proto, port), dan port yang
  terikat di alamat privat/bridge (mis. Waydroid) dibedakan dari yang
  terikat luas 0.0.0.0/::.
- Izin home mode 750 (default Mint) kini OK, bukan peringatan dengan saran
  chmod yang sama dengan kondisi sekarang.
- Mount overlay/container (Waydroid/Docker/snap) dilipat terpisah dari
  daftar partisi utama; antarmuka jaringan virtual diringkas satu baris.
- Nama proses tidak lagi terpotong 15 karakter (WebKitWebProcess, Isolated
  Web Content), tombol Hentikan disembunyikan untuk aplikasi sendiri,
  bar per-core berlabel persen, baterai pindah ke kartu Sistem dengan
  status Bahasa Indonesia.

## Perubahan v0.1.2

Dari screenshot halaman Processes v0.1.1 di Linux Mint 22.3 mode dev
(WebKitWebProcess turun 49,1% → 20,0%, mydevice-linux 22,9% → 11,5%;
`npm run tauri dev` sendiri 11,0%):

- **Render halaman Proses lebih hemat**: baris tabel dibuat sekali per PID
  lalu dipakai ulang — tiap refresh hanya sel yang berubah yang disentuh,
  bukan menggambar ulang 100 baris. Default 50 baris (centang
  "Tampilkan 100" untuk 100), interval halaman Proses 3 detik
  (Ringkasan/Penyimpanan tetap 2 detik), tabel `table-layout: fixed`
  supaya perubahan teks tidak memicu relayout penuh, dan CSS repaint
  diringankan (shadow lebih kecil, tanpa backdrop-blur, tanpa transisi
  lebar bar). Angka idle pastinya tetap baru terbukti di mesin pengguna,
  idealnya dari build release (lihat bagian pengukuran di bawah).
- **i18n ID/EN dituntaskan untuk UI utama**: placeholder pencarian,
  tombol Hentikan/Stop, uptime ("3 hari 11 jam" / "3 days 11 hours"),
  konfirmasi, toast, palet perintah, halaman Bantuan, label+catatan
  cleaner (dipetakan dari ID kategori backend), label cek keamanan, dan
  template detail audit yang dikenal kini mengikuti bahasa terpilih;
  mengganti bahasa me-render ulang semua bagian dinamis yang sudah
  berdata.
- **Nama proses Firefox**: proses konten yang judulnya terpotong
  ("Isolated Web Co") kini tampil "Firefox (Isolated Web Content)" bila
  exe/argumen `-contentproc` mengidentifikasinya sebagai Firefox.
  Proses non-Firefox tidak ditebak.
- CPU% tidak lagi dibulatkan di backend; pembulatan hanya untuk tampilan.
  Nilai kelipatan 0,5 pada interval 2 detik adalah kuantisasi tick
  kernel 100 Hz yang wajar, bukan bug.

## Perubahan v0.1.3

- **Tray + autostart**: ikon tray dengan menu Tampilkan/Sembunyikan &
  Keluar (label mengikuti bahasa ID/EN terakhir), klik kiri toggle
  jendela, tombol X menyembunyikan ke tray, toggle "Jalankan saat login
  (mulai tersembunyi di tray)" di Alat Sistem yang menulis/menghapus
  `~/.config/autostart/mydevice-linux.desktop` (`Exec=<executable>
  --minimized`, tanpa plugin tambahan, tidak menulis ke luar folder itu,
  symlink tidak diikuti). Paket .deb kini mendeklarasikan dependensi
  `libayatana-appindicator3-1` supaya tray jalan di mesin pengguna.
- Nama proses Firefox "Isolated Servic" kini tampil
  "Firefox (Isolated Service)"; pemetaan judul anak Firefox digeneralisasi
  dari bentuk terpotong 15 karakter judul utuhnya.
- **Siap repo publik**: `LICENSE` MIT, halaman unduhan mandiri di
  `docs/index.html` (dipakai juga di
  https://kreasiapps.github.io/MyDeviceLinux/), `package-lock.json`, dan
  workflow rilis `.github/workflows/release.yml` (tag `v*` → build .deb di
  Ubuntu 22.04 → unggah ke GitHub Release; belum teruji sampai tag
  pertama di-push).
- **Ikon tanpa file biner di repo**: `src-tauri/icons/icon.png` masuk
  `.gitignore`; bila file itu belum ada (mis. clone repo), `build.rs`
  men-generate ikon gauge 512×512 secara prosedural (encoder PNG +
  DEFLATE fixed-Huffman ditulis murni dengan std, tanpa crate tambahan).
  Ikon yang sudah ada di mesin pengembang tidak pernah ditimpa.

## Mengukur idle CPU yang sebenarnya

Angka di mode dev **bukan** angka idle aplikasi: `npm run tauri dev`
menjalankan build debug (tanpa optimasi) plus watcher npm/Vite, yang pada
pengukuran v0.1.1 di Mint 22.3 menyumbang sendiri sekitar 11% CPU, di luar
WebKitWebProcess 20,0% dan mydevice-linux 11,5% (baseline dev; bukan klaim
angka release).

Untuk angka yang sebenarnya:

1. Build dan pasang paket release `.deb` (lihat "Build .deb" di bawah),
   lalu jalankan aplikasi terinstall dari menu aplikasi atau perintah
   `mydevice-linux` — bukan `npm run tauri dev`.
2. Tutup aplikasi berat lain (browser dengan banyak tab, dll.), atau
   setidaknya catat aplikasi apa saja yang berjalan.
3. Diamkan ±1 menit di halaman **Ringkasan** tanpa menggerakkan mouse,
   lalu baca CPU% `mydevice-linux` dan `WebKitWebProcess` di halaman
   Proses (atau `top`). Ulangi di halaman Proses bila ingin membandingkan;
   halaman itu memang yang paling berat karena tabelnya.
4. Bandingkan dengan baseline dev di atas. Bila build release masih
   terasa berat, kirim screenshot halaman Proses-nya untuk dianalisis.

## Keamanan kode

- Semua input frontend divalidasi backend: PID, path analisis harus di dalam
  home pengguna, kategori cleaner hanya ID dari daftar tetap (path tidak
  pernah datang dari frontend).
- Perintah eksternal dipanggil dengan argumen terpisah (`std::process::Command`),
  tidak ada interpolasi string shell.
- Tidak ada jaringan/telemetri; dependensi Rust hanya `tauri`, `serde`,
  `serde_json` (hash SHA-256 ditulis murni di `src-tauri/src/core.rs` dan
  diverifikasi terhadap vektor uji resmi FIPS 180-4).

## Prasyarat di Linux Mint

Sudah terpasang di mesin pengembang (Rust via rustup + Node). Bila belum:

```bash
# Dependensi sistem Tauri v2 di Mint/Ubuntu
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev

# Rust (bila belum ada)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Node.js (bila belum ada) — pakai versi LTS dari nodejs.org / nvm
node --version
```

## Menjalankan mode dev

```bash
cd mydevice-linux
npm install
npm run tauri dev
```

## Build .deb

```bash
cd mydevice-linux
npm install
npm run tauri build
```

Hasilnya di:

```
src-tauri/target/release/bundle/deb/MyDevice Linux_0.1.3_amd64.deb
```

Pasang dengan:

```bash
sudo apt install "./src-tauri/target/release/bundle/deb/MyDevice Linux_0.1.3_amd64.deb"
```

Lalu jalankan dari menu aplikasi (**MyDevice Linux**) atau perintah
`mydevice-linux`.

> Target bundle sengaja hanya `deb` (tanpa AppImage) di
> `src-tauri/tauri.conf.json`.

## Struktur proyek

```
mydevice-linux/
├── package.json                  # @tauri-apps/cli saja (+ package-lock.json)
├── LICENSE                       # MIT
├── docs/index.html               # halaman unduhan mandiri (GitHub Pages)
├── .github/workflows/release.yml # tag v* -> build .deb -> GitHub Release
├── src/                          # frontend vanilla (frontendDist)
│   ├── index.html
│   ├── styles.css
│   └── main.js
└── src-tauri/
    ├── Cargo.toml                # tauri (fitur tray-icon), serde, serde_json
    ├── tauri.conf.json           # identifier id.kreasiapps.mydevice, bundle deb
    ├── build.rs                  # generate ikon prosedural bila belum ada
    ├── capabilities/default.json
    ├── icons/icon.png            # tidak di repo; digenerate build.rs
    └── src/
        ├── main.rs
        ├── lib.rs                # perintah Tauri, tray, autostart, cleaner, audit
        └── core.rs               # logika murni: parsing /proc, SHA-256, skor
```

`core.rs` tidak bergantung pada Tauri, jadi unit test-nya bisa jalan sendiri:

```bash
cd src-tauri/src
rustc --edition 2021 --test core.rs -o /tmp/core-test && /tmp/core-test
```

Membuka `src/index.html` langsung di browser menampilkan **mode pratinjau**
berlabel jelas dengan data contoh; data nyata hanya dari aplikasi Tauri.

## Batasan (jujur)

- Utilisasi & suhu GPU tidak ditampilkan (tidak ada cara aman membacanya
  tanpa alat vendor); hanya nama GPU dari `lspci`.
- Status firewall UFW umumnya butuh root, jadi sering tampil
  "Tidak diketahui" — itu disengaja, bukan bug.
- Analisis disk hanya di dalam home, maks. 60.000 file / kedalaman 14;
  duplikat maks. 2.000 file di-hash, ukuran ≥1 MiB, dan tidak bisa dihapus
  dari aplikasi.
- Cleaner hanya kategori cache/sampah pengguna pada daftar tetap; cache
  browser sengaja tidak disentuh.
- CPU% proses memakai `CLK_TCK` dari `getconf` (fallback 100) dan RAM dari
  RSS × ukuran halaman; proses multithread bisa di atas 100% (seperti `top`).
- UI utama dua bahasa (ID/EN), tetapi sebagian teks dari backend masih
  Bahasa Indonesia: detail pesan error backend, laporan ekspor HTML,
  dan keluaran perintah sistem (mis. ukuran journal dari `journalctl`)
  ditampilkan apa adanya. Template detail audit yang dikenal sudah
  diterjemahkan di frontend; teks backend baru yang belum dikenal akan
  tampil apa adanya sampai pemetaannya ditambah.
- Belum ada grafik riwayat panjang atau notifikasi. Tray butuh
  libayatana-appindicator (dependensi .deb sudah mendeklarasikannya);
  tanpa itu aplikasi tetap jalan, hanya tanpa ikon tray dan tombol X
  menutup aplikasi seperti biasa.
