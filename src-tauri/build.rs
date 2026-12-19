//! Build script MyDevice Linux.
//!
//! Selain `tauri_build::build()`, script ini memastikan
//! `icons/icon.png` ada sebelum Tauri memvalidasinya. Ikon biner tidak
//! selalu ikut ter-push ke repo GitHub (jalur push hanya file teks),
//! jadi bila file ikon belum ada, ikon gauge 512×512 digenerate secara
//! prosedural di sini — encoder PNG ditulis murni dengan std (DEFLATE
//! fixed-Huffman + LZ77 sederhana, CRC32 + Adler32 manual), tanpa crate
//! tambahan. Ikon yang sudah ada (mis. di mesin pengembang) TIDAK
//! pernah ditimpa.

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let icon_path = PathBuf::from(manifest).join("icons").join("icon.png");
    if let Err(e) = ensure_icon(&icon_path) {
        // Gagal generate ikon bukan alasan build berhenti diam-diam:
        // laporkan jelas, lalu biarkan tauri_build yang memutuskan.
        println!(
            "cargo:warning=Gagal menyiapkan ikon {}: {}",
            icon_path.display(),
            e
        );
    }
    #[cfg(not(test))]
    tauri_build::build();
}

/// Buat ikon bila belum ada. Mengembalikan true bila file baru dibuat.
fn ensure_icon(path: &Path) -> std::io::Result<bool> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let png = render_icon_png();
    // Tulis ke file sementara lalu rename, supaya tidak ada ikon
    // setengah jadi bila build terputus di tengah.
    let tmp = path.with_extension(format!("png.tmp{}", std::process::id()));
    fs::write(&tmp, &png)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(true),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            // Proses lain mungkin baru saja membuatnya; itu bukan error.
            if path.exists() {
                Ok(false)
            } else {
                Err(e)
            }
        }
    }
}

// ------------------------------------------------------------ gambar gauge

type Rgba = [f32; 4]; // r,g,b,a dalam 0..=1

const TEAL: Rgba = [45.0 / 255.0, 212.0 / 255.0, 191.0 / 255.0, 1.0];
const SKY: Rgba = [125.0 / 255.0, 211.0 / 255.0, 252.0 / 255.0, 1.0];
const WHITE: Rgba = [240.0 / 255.0, 249.0 / 255.0, 1.0, 1.0];
const SLATE: Rgba = [70.0 / 255.0, 90.0 / 255.0, 110.0 / 255.0, 1.0];

fn blend(dst: Rgba, src: Rgba, alpha: f32) -> Rgba {
    let a = (src[3] * alpha).clamp(0.0, 1.0);
    [
        src[0] * a + dst[0] * (1.0 - a),
        src[1] * a + dst[1] * (1.0 - a),
        src[2] * a + dst[2] * (1.0 - a),
        a + dst[3] * (1.0 - a),
    ]
}

/// Alpha anti-alias dari signed distance (negatif = di dalam bentuk).
fn coverage(sdf: f32) -> f32 {
    (0.5 - sdf).clamp(0.0, 1.0)
}

fn dist_point_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (dx, dy) = (bx - ax, by - ay);
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 0.0 {
        (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (cx, cy) = (ax + t * dx, ay + t * dy);
    ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt()
}

fn icon_pixel(x: f32, y: f32) -> Rgba {
    // Latar: kotak membulat gradien biru gelap (selaras ikon asli).
    let (cx, cy) = (256.0f32, 256.0f32);
    let (half, radius) = (224.0f32, 96.0f32);
    let qx = (x - cx).abs() - (half - radius);
    let qy = (y - cy).abs() - (half - radius);
    let sdf_box = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - radius;
    let t = ((y - 32.0) / 448.0).clamp(0.0, 1.0);
    let bg: Rgba = [
        (16.0 + (13.0 - 16.0) * t) / 255.0,
        (64.0 + (42.0 - 64.0) * t) / 255.0,
        (96.0 + (67.0 - 96.0) * t) / 255.0,
        1.0,
    ];
    let mut px = blend([0.0, 0.0, 0.0, 0.0], bg, coverage(sdf_box));
    // Garis tepi tipis warna langit.
    px = blend(px, SKY, coverage(sdf_box.abs() - 2.0) * 0.35);

    // Busur gauge: setengah lingkaran atas, pusat (256, 300), R=150.
    let (gx, gy, gr, thick) = (256.0f32, 300.0f32, 150.0f32, 44.0f32);
    let dx = x - gx;
    let dy = y - gy;
    let r = (dx * dx + dy * dy).sqrt();
    // Sudut 0° di kanan, 180° di kiri (setengah lingkaran atas),
    // dinormalkan ke 0..360 supaya ujung busur membulat juga di bawah
    // garis tengah.
    let mut angle = (-dy).atan2(dx).to_degrees();
    if angle < 0.0 {
        angle += 360.0;
    }
    let d_left = ((x - (gx - gr)).powi(2) + (y - gy).powi(2)).sqrt();
    let d_right = ((x - (gx + gr)).powi(2) + (y - gy).powi(2)).sqrt();
    // Jarak ke busur penuh: radial bila sudut di setengah atas, selain
    // itu jarak ke titik ujung terdekat (ujung membulat).
    let track_dist = if angle <= 180.0 {
        (r - gr).abs()
    } else {
        d_left.min(d_right)
    };
    // Progres teal dari ujung kiri (180°) sampai sudut 45° (±75%).
    let prog_end = (
        gx + gr * 45.0f32.to_radians().cos(),
        gy - gr * 45.0f32.to_radians().sin(),
    );
    let d_prog_end = ((x - prog_end.0).powi(2) + (y - prog_end.1).powi(2)).sqrt();
    let prog_dist = if (45.0..=180.0).contains(&angle) {
        (r - gr).abs()
    } else {
        d_left.min(d_prog_end)
    };
    px = blend(px, SLATE, coverage(track_dist - thick / 2.0));
    px = blend(px, TEAL, coverage(prog_dist - thick / 2.0));

    // Jarum menunjuk sudut 50°, putih, ujung membulat.
    let needle_end = (
        gx + 112.0 * 50.0f32.to_radians().cos(),
        gy - 112.0 * 50.0f32.to_radians().sin(),
    );
    let sdf_needle = dist_point_segment(x, y, gx, gy, needle_end.0, needle_end.1) - 10.0;
    px = blend(px, WHITE, coverage(sdf_needle));
    // Poros tengah.
    let sdf_hub = ((x - gx).powi(2) + (y - gy).powi(2)).sqrt() - 27.0;
    px = blend(px, WHITE, coverage(sdf_hub));
    let sdf_hub_core = ((x - gx).powi(2) + (y - gy).powi(2)).sqrt() - 13.0;
    px = blend(px, TEAL, coverage(sdf_hub_core));
    px
}

fn render_icon_rgba() -> Vec<u8> {
    let mut out = Vec::with_capacity(512 * 512 * 4);
    for y in 0..512 {
        for x in 0..512 {
            let px = icon_pixel(x as f32 + 0.5, y as f32 + 0.5);
            for c in px {
                out.push((c.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
    }
    out
}

// ------------------------------------------------------------ encoder PNG

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc_data = Vec::with_capacity(4 + data.len());
    crc_data.extend_from_slice(kind);
    crc_data.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

/// Penulis bit DEFLATE (LSB-first; kode Huffman ditulis terbalik).
struct BitWriter {
    out: Vec<u8>,
    acc: u32,
    bits: u32,
}

impl BitWriter {
    fn new() -> Self {
        BitWriter {
            out: Vec::new(),
            acc: 0,
            bits: 0,
        }
    }
    fn write_bits(&mut self, value: u32, count: u32) {
        self.acc |= value << self.bits;
        self.bits += count;
        while self.bits >= 8 {
            self.out.push((self.acc & 0xFF) as u8);
            self.acc >>= 8;
            self.bits -= 8;
        }
    }
    fn write_huffman(&mut self, code: u32, count: u32) {
        // Kode Huffman DEFLATE dikirim bit paling signifikan dulu.
        let reversed = code.reverse_bits() >> (32 - count);
        self.write_bits(reversed, count);
    }
    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.out.push((self.acc & 0xFF) as u8);
        }
        self.out
    }
}

/// Bangun kode kanonis Huffman dari panjang kode per simbol.
fn canonical_codes(lengths: &[u32]) -> Vec<(u32, u32)> {
    let max_bits = *lengths.iter().max().unwrap_or(&0);
    let mut bl_count = vec![0u32; (max_bits + 1) as usize];
    for &len in lengths {
        if len > 0 {
            bl_count[len as usize] += 1;
        }
    }
    let mut next_code = vec![0u32; (max_bits + 1) as usize];
    let mut code = 0u32;
    for bits in 1..=max_bits as usize {
        code = (code + bl_count[bits - 1]) << 1;
        next_code[bits] = code;
    }
    lengths
        .iter()
        .map(|&len| {
            if len == 0 {
                (0, 0)
            } else {
                let c = next_code[len as usize];
                next_code[len as usize] += 1;
                (c, len)
            }
        })
        .collect()
}

const LENGTH_BASE: [usize; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u32; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [usize; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

/// Kompresi DEFLATE satu blok fixed-Huffman dengan LZ77 greedy
/// (hash chain 3 byte, jendela 32 KiB, match maks 258). Cukup untuk
/// ikon yang sebagian besar bidang warna rata; bukan pengganti zlib
/// untuk data umum.
fn deflate_fixed(data: &[u8]) -> Vec<u8> {
    // Panjang kode fixed-Huffman (RFC 1951 §3.2.6).
    let mut lit_lengths = [0u32; 288];
    for (i, len) in lit_lengths.iter_mut().enumerate() {
        *len = match i {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            _ => 8,
        };
    }
    let lit_codes = canonical_codes(&lit_lengths);
    let dist_codes = canonical_codes(&[5u32; 30]);

    let mut writer = BitWriter::new();
    writer.write_bits(1, 1); // BFINAL
    writer.write_bits(0b01, 2); // BTYPE=01 fixed Huffman

    const HASH_BITS: u32 = 15;
    const HASH_SIZE: usize = 1 << HASH_BITS;
    let hash3 = |i: usize| -> usize {
        let v = (data[i] as u32) << 16 | (data[i + 1] as u32) << 8 | data[i + 2] as u32;
        ((v.wrapping_mul(0x9E37_79B1)) >> (32 - HASH_BITS)) as usize & (HASH_SIZE - 1)
    };
    let mut head = vec![usize::MAX; HASH_SIZE];
    let mut prev = vec![usize::MAX; data.len()];

    let mut i = 0usize;
    while i < data.len() {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if i + 3 <= data.len() {
            let mut candidate = head[hash3(i)];
            let mut tries = 0;
            while candidate != usize::MAX && i - candidate <= 32768 && tries < 64 {
                let max_len = (data.len() - i).min(258);
                let mut len = 0;
                while len < max_len && data[candidate + len] == data[i + len] {
                    len += 1;
                }
                if len >= 3 && len > best_len {
                    best_len = len;
                    best_dist = i - candidate;
                    if len >= max_len {
                        break;
                    }
                }
                candidate = prev[candidate];
                tries += 1;
            }
        }
        if best_len >= 3 {
            // Simbol panjang 257..=285 + bit ekstra.
            let mut sym = 28usize;
            while sym > 0 && LENGTH_BASE[sym] > best_len {
                sym -= 1;
            }
            let (code, bits) = lit_codes[257 + sym];
            writer.write_huffman(code, bits);
            if LENGTH_EXTRA[sym] > 0 {
                writer.write_bits((best_len - LENGTH_BASE[sym]) as u32, LENGTH_EXTRA[sym]);
            }
            let mut dsym = 29usize;
            while dsym > 0 && DIST_BASE[dsym] > best_dist {
                dsym -= 1;
            }
            let (dcode, dbits) = dist_codes[dsym];
            writer.write_huffman(dcode, dbits);
            if DIST_EXTRA[dsym] > 0 {
                writer.write_bits((best_dist - DIST_BASE[dsym]) as u32, DIST_EXTRA[dsym]);
            }
            // Daftarkan posisi yang dilewati match ke hash chain.
            let end = i + best_len;
            while i < end {
                if i + 3 <= data.len() {
                    let h = hash3(i);
                    prev[i] = head[h];
                    head[h] = i;
                }
                i += 1;
            }
        } else {
            let (code, bits) = lit_codes[data[i] as usize];
            writer.write_huffman(code, bits);
            if i + 3 <= data.len() {
                let h = hash3(i);
                prev[i] = head[h];
                head[h] = i;
            }
            i += 1;
        }
    }
    let (code, bits) = lit_codes[256]; // end of block
    writer.write_huffman(code, bits);
    writer.finish()
}

/// Encode RGBA menjadi PNG: filter Sub per baris (bidang warna rata
/// jadi deretan nol yang mudah dikompresi LZ77), lalu stream zlib
/// (header 0x78 0x9C + DEFLATE fixed-Huffman + Adler32).
fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let stride = width as usize * 4;
    let mut raw = Vec::with_capacity((stride + 1) * height as usize);
    for row in 0..height as usize {
        raw.push(1u8); // filter Sub
        let line = &rgba[row * stride..(row + 1) * stride];
        for (i, &byte) in line.iter().enumerate() {
            let left = if i >= 4 { line[i - 4] } else { 0 };
            raw.push(byte.wrapping_sub(left));
        }
    }
    let mut zlib = vec![0x78, 0x9C];
    zlib.extend_from_slice(&deflate_fixed(&raw));
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 64);
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA, tanpa interlace
    png_chunk(&mut png, b"IHDR", &ihdr);
    png_chunk(&mut png, b"IDAT", &zlib);
    png_chunk(&mut png, b"IEND", &[]);
    png
}

fn render_icon_png() -> Vec<u8> {
    encode_png_rgba(512, 512, &render_icon_rgba())
}

// ------------------------------------------------------------ test

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_dan_adler_vektor_dikenal() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(crc32(b""), 0);
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn png_hasil_generate_valid() {
        let png = render_icon_png();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        // Jalan menyusuri chunk: panjang + tipe + data + CRC harus cocok.
        let mut pos = 8usize;
        let mut seen = Vec::new();
        while pos < png.len() {
            let len = u32::from_be_bytes(png[pos..pos + 4].try_into().unwrap()) as usize;
            let kind = &png[pos + 4..pos + 8];
            let data = &png[pos + 8..pos + 8 + len];
            let crc = u32::from_be_bytes(png[pos + 8 + len..pos + 12 + len].try_into().unwrap());
            let mut crc_data = kind.to_vec();
            crc_data.extend_from_slice(data);
            assert_eq!(crc, crc32(&crc_data), "CRC chunk {:?}", kind);
            if kind == b"IHDR" {
                assert_eq!(u32::from_be_bytes(data[0..4].try_into().unwrap()), 512);
                assert_eq!(u32::from_be_bytes(data[4..8].try_into().unwrap()), 512);
                assert_eq!(data[8], 8); // bit depth
                assert_eq!(data[9], 6); // RGBA
            }
            seen.push(String::from_utf8_lossy(kind).to_string());
            pos += 12 + len;
        }
        assert_eq!(pos, png.len());
        assert_eq!(seen, vec!["IHDR", "IDAT", "IEND"]);
        // DEFLATE harus benar-benar mengompresi bidang warna rata ikon
        // (PNG stored tanpa kompresi akan >1 MB).
        assert!(png.len() < 200_000, "PNG ikon {} byte", png.len());
    }

    #[test]
    fn ensure_icon_tidak_menimpa_yang_ada() {
        let dir = std::env::temp_dir().join(format!("mydevice-icon-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let icon = dir.join("icons").join("icon.png");
        // Belum ada -> dibuat.
        assert!(ensure_icon(&icon).unwrap());
        let generated = fs::read(&icon).unwrap();
        assert_eq!(&generated[..8], b"\x89PNG\r\n\x1a\n");
        // Sudah ada (isi lain) -> tidak ditimpa.
        fs::write(&icon, b"ikon-asli-pengembang").unwrap();
        assert!(!ensure_icon(&icon).unwrap());
        assert_eq!(fs::read(&icon).unwrap(), b"ikon-asli-pengembang");
        let _ = fs::remove_dir_all(&dir);
    }
}
