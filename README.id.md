<img src="assets/icon.png" width="96" alt="Logo CanvasStudio">

# CanvasStudio

[English](README.md) | **Indonesia**

Aplikasi gambar digital untuk Windows, ditulis dengan Rust dan OpenGL. Satu file `.exe`, tanpa Electron atau webview.

<img src="assets/readme/draw-id.webp" alt="CanvasStudio dengan lukisan malam terang bulan: kuas di kiri, roda warna, navigator, dan layer di kanan">

## Unduh

Installer dan versi portabel untuk Windows 10 dan 11 (64-bit) ada di [halaman rilis](https://github.com/Lokashaka/CanvasStudio/releases). Aplikasinya belum ditandatangani secara digital, jadi Windows SmartScreen bisa menampilkan peringatan saat pertama dibuka.

## Fitur

<p>
  <a href="assets/readme/brushes-id.webp"><img src="assets/readme/brushes-id.webp" width="32%" alt="Contoh goresan kuas CanvasStudio"></a>
  <a href="assets/readme/symmetry-id.webp"><img src="assets/readme/symmetry-id.webp" width="32%" alt="Menggambar mandala dengan simetri dua belas arah"></a>
  <a href="assets/readme/mood-id.webp"><img src="assets/readme/mood-id.webp" width="32%" alt="Mengubah suasana lukisan dengan filter rona, saturasi, dan kecerahan"></a>
</p>

- **Kuas**: 26 preset (pena, pensil, cat, airbrush, penghapus, baur warna, dekorasi) dengan stabilizer, tekanan pen, ujung meruncing, tekstur kertas, dan sebaran. Semua bisa diubah dan diduplikat.
- **Layer**: folder, mask, clipping, kunci transparansi, 24 mode campur, layer acuan, layer sketsa, warna garis, screentone.
- **Alat**: ember dengan tutup celah, isi laso, gradasi, bentuk, teks, seleksi, tongkat ajaib, transformasi bebas dan perspektif, simetri.
- **Filter**: rona/saturasi, kecerahan/kontras, balik warna, posterisasi, blur, pertajam, ekstrak garis.
- **File**: format `.cstudio`, buka dan ekspor PSD berlayer, ekspor PNG, JPG, dan WebP, simpan otomatis dengan pemulihan.
- **Papan tulis** (`F2`): papan bersih selebar jendela untuk siaran dan mengajar, dengan pena, stabilo, panah, teks, penunjuk laser, halaman, dan latar putih, hitam, papan kapur, atau layar hijau. Gambarmu tetap seperti saat ditinggalkan.
- **Rekaman** (`F9`): menyimpan MP4 (H.264) dari kanvas atau seluruh jendela, 720p sampai 1440p, 30 atau 60 fps, bisa dijeda dan bisa memakai suara mikrofon.
- **Add-on**: skrip kecil dari komunitas yang menambah alat baru. Add-on hanya bisa mengubah kanvas, dan semua hasilnya bisa diurungkan.

Tekan `F1` di aplikasi untuk melihat semua shortcut.

## Siaran dan rekaman

- Di OBS, tambahkan **Window Capture** untuk CanvasStudio, tekan `F2`, lalu sembunyikan bilah alat dengan `Tab`. `F11` untuk layar penuh.
- Supaya tulisanmu tampil di atas kamera atau game, pilih latar **Layar hijau** dan pasang filter **Chroma Key** di OBS.
- Rekaman masuk ke `Videos\CanvasStudio`. Bilah alat tidak ikut terekam, kecuali **Ikutkan panel dan bilah alat** dinyalakan.
- Mikrofon mati sampai kamu menyalakannya. Di Windows edisi N, perekam butuh Media Feature Pack.

## Bahasa

Bahasa bawaannya Inggris. Untuk bahasa Indonesia, buka **Edit > Settings…** (`Ctrl+K`), lalu pilih **Indonesia** di bagian atas.

## Add-on

Buka **Add-on > Kelola add-on…** untuk memasang tiga contoh (pita palet, panel komik, garis manga), atau memasang file `.csaddon` yang dibagikan orang lain.

- **Buat sendiri:** add-on adalah folder berisi dua file teks. [Panduan add-on](docs/addons.id.md) dimulai dari contoh yang bisa selesai dalam lima menit. Pull request berisi add-on baru diterima di [`addons/`](addons).
- **Menggambar dengan AI:** [add-on MCP](addons/mcp#bahasa-indonesia) adalah program terpisah yang membuat asisten seperti Claude bisa melihat kanvasmu dan menggambar di atasnya. Sambungannya mati sampai kamu menyalakannya, dan CanvasStudio selalu bertanya sebelum ada program yang tersambung.

## Format yang bisa dibuka dan diimpor

| Jenis | Ekstensi |
| --- | --- |
| Dokumen berlayer | `cstudio`, `psd` |
| Gambar | `png`, `jpg`, `webp`, `gif`, `tiff`, `bmp`, `tga`, `ico`, `jxl`, `qoi`, `ppm` |
| HDR | `exr`, `hdr` |
| Vektor dan PDF | `svg`, `svgz`, `pdf`, `ai` yang kompatibel PDF, `wmf`, `emf` |

- **Buka** membuat dokumen baru. **Impor** memasukkan file ke kanvas yang sedang dibuka.
- Vektor diubah menjadi piksel setajam ukuran kanvas.
- Tiap halaman PDF dan frame GIF menjadi satu layer. Yang tampil halaman pertama.
- PSD CMYK, abu-abu, atau 16-bit dibuka sebagai satu layer gabungan.
- EPS, DWG, DXF, dan EPUB belum didukung. Ekspor dulu sebagai PDF atau SVG.

## Tablet pen

Tekanan pen dibaca lewat Windows Ink. Jika garis tidak mengikuti tekanan, aktifkan **Windows Ink** di pengaturan driver tablet.

## Membangun dari kode

Butuh [Rust](https://rustup.rs) dan [MSYS2](https://www.msys2.org) dengan paket `mingw-w64-ucrt-x86_64-gcc`. Folder `C:\msys64\ucrt64\bin` harus ada di `PATH`.

```powershell
cargo build --release
```

Hasilnya `target\release\canvasstudio.exe`.

Untuk membuat installer dan zip portabel di `target\paket`, pasang juga Python dan [Inno Setup 6](https://jrsoftware.org/isinfo.php), lalu jalankan:

```powershell
powershell -ExecutionPolicy Bypass -File tools\paket.ps1
```

## Pengujian

```powershell
cargo test
cargo run --features selftest
```

Perintah kedua membuka jendela aplikasi dan mencobanya otomatis dengan mouse dan pen simulasi selama sekitar 45 detik. Jangan gerakkan mouse selama uji berjalan. Tangkapan layarnya masuk ke `target\uji`. Untuk memisahkannya dari pengaturanmu sendiri, isi variabel `CANVASSTUDIO_DATA` dengan folder kosong.

## Dukung proyek ini

<a href="https://trakteer.id/Lokashaka/tip"><img src="assets/readme/support-id.webp" alt="Traktir kucingnya kopi: dukung CanvasStudio lewat Trakteer"></a>

CanvasStudio gratis. Kalau bermanfaat buatmu, kamu bisa mendukung pengembangannya lewat:

- [Trakteer](https://trakteer.id/Lokashaka/tip) atau [Saweria](https://saweria.co/Lokashaka): sekali bayar, dari Indonesia.
- [GitHub Sponsors](https://github.com/sponsors/HaqiKuy470): bulanan atau sekali bayar, dari mana saja.

## Lisensi

Kode CanvasStudio terbuka dengan lisensi [MIT + Commons Clause](LICENSE).

- **Boleh**: memakai, mempelajari, mengubah, dan membagikan ulang secara gratis, asalkan teks lisensinya tetap disertakan.
- **Dilarang**: menjual CanvasStudio atau turunannya, termasuk layanan berbayar yang nilainya terutama berasal dari aplikasi ini.
- **Gambar buatanmu sepenuhnya milikmu** dan boleh dijual.

Ini hanya ringkasan. Yang berlaku adalah teks di file [LICENSE](LICENSE). Karena penjualan dibatasi, lisensi ini tidak termasuk "open source" menurut definisi OSI; istilah yang tepat adalah *source-available*.

Pustaka pihak ketiga tetap memakai lisensinya masing-masing. Daftar dan teks lengkapnya ikut di setiap paket unduhan.

## Menambah teks antarmuka

Teks di kode ditulis dalam bahasa Indonesia lewat `tl("…")` atau `tf("… {0}", &[&nilai])`. Padanan Inggrisnya ada di `src/lang.rs`. `cargo test` akan gagal bila ada teks yang belum diterjemahkan.
