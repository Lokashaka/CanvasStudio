<img src="assets/icon.png" width="96" alt="Logo CanvasStudio">

# CanvasStudio

Aplikasi gambar digital untuk Windows, ditulis dengan Rust dan OpenGL. Satu file `.exe`, tanpa Electron atau webview.

## Fitur

- **Kuas**: 26 preset (pena, pensil, cat, airbrush, penghapus, baur warna, dekorasi) dengan stabilizer, tekanan pen, ujung meruncing, tekstur kertas, dan sebaran. Semua bisa diubah dan diduplikat.
- **Layer**: folder, mask, clipping, kunci transparansi, 24 mode campur, layer acuan, layer sketsa, warna garis, screentone.
- **Alat**: ember dengan tutup celah, isi laso, gradasi, bentuk, teks, seleksi, tongkat ajaib, transformasi bebas dan perspektif, simetri.
- **Filter**: rona/saturasi, kecerahan/kontras, balik warna, posterisasi, blur, pertajam, ekstrak garis.
- **File**: format `.cstudio`, buka dan ekspor PSD berlayer, ekspor PNG, JPG, dan WebP, simpan otomatis dengan pemulihan.

Tekan `F1` di aplikasi untuk melihat semua shortcut.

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

## Pengujian

```powershell
cargo test
cargo run --features selftest
```

Perintah kedua membuka jendela aplikasi dan mencobanya otomatis dengan mouse dan pen simulasi selama sekitar 25 detik. Jangan gerakkan mouse selama uji berjalan. Tangkapan layarnya masuk ke `target\uji`. Untuk memisahkannya dari pengaturanmu sendiri, isi variabel `CANVASSTUDIO_DATA` dengan folder kosong.
