[English](addons.md) | [Bahasa Indonesia](addons.id.md)

# Membuat add-on untuk CanvasStudio

Add-on adalah folder kecil berisi dua file teks. Add-on menambah perintah di menu **Add-on**, dan perintah itu menggambar di kanvas.

Add-on berjalan di ruang tertutup. Add-on hanya bisa mengubah kanvas: tidak bisa membuka file, internet, atau program lain. Semua yang dikerjakan satu perintah menjadi satu langkah undo, dan kalau perintahnya gagal, kanvas kembali seperti semula.

## Add-on pertamamu

1. Pilih **Add-on > Kelola add-on… > Buka folder**.
2. Buat folder bernama `my-dots`. Nama folder harus sama dengan `id` di bawah.
3. Simpan ini sebagai `addon.json`:

```json
{
  "id": "my-dots",
  "name": "My dots",
  "version": "1.0.0",
  "author": "Namamu",
  "description": "Menebar titik di halaman.",
  "api": 1,
  "commands": [
    {
      "id": "dots",
      "name": "Tebar titik",
      "inputs": [
        { "key": "count", "label": "Jumlah", "type": "number", "min": 1, "max": 200, "default": 40 },
        { "key": "color", "label": "Warna", "type": "color", "default": "#ff8800" }
      ]
    }
  ]
}
```

4. Simpan ini sebagai `main.rhai`:

```rust
fn dots(input) {
    let c = canvas();
    add_layer(#{ name: "Dots" });
    for i in 0..input.count {
        let size = rand(10, 60);
        ellipse(#{
            x: rand(0, c.width), y: rand(0, c.height),
            w: size, h: size, fill: input.color
        });
    }
}
```

5. Tekan **Muat ulang**, lalu pilih **Add-on > Tebar titik**.

`main.rhai` dibaca ulang setiap kali perintah dijalankan, jadi kamu bisa mengedit dan langsung mencobanya lagi. Setelah mengubah `addon.json`, tekan **Muat ulang**.

Tiga contoh di [`addons/`](../addons) cocok untuk ditiru: [pita palet](../addons/palette-strip), [panel komik](../addons/comic-panels), dan [garis manga](../addons/focus-lines).

## addon.json

| Isian | Arti |
| --- | --- |
| `id` | Nama unik, 3 sampai 64 karakter: `a-z`, `0-9`, `.`, `_`, `-`. Pola seperti `namamu.titik` mencegah nama bentrok. |
| `name`, `description` | Tampil di menu dan jendela pengelola. |
| `version`, `author`, `homepage` | Tampil di jendela pengelola. `homepage` harus diawali `https://`. |
| `api` | Untuk sekarang `1`. |
| `commands` | 1 sampai 50 perintah. Setiap `id` adalah nama fungsi di `main.rhai`. |

Perintah boleh punya teks `about` dan daftar `inputs`. CanvasStudio menanyakannya di sebuah jendela, lalu memberikannya ke fungsimu sebagai satu map. Setiap isian punya `key`, `label`, dan `type`:

| Jenis | Isian tambahan | Nilai |
| --- | --- | --- |
| `number` | `min`, `max`, `default` | Bilangan bulat bila `min`, `max`, dan `default` bulat, selain itu desimal |
| `color` | `default` | `"#rrggbb"`. Tanpa default, dimulai dari warna utama pengguna |
| `text` | `default` | Teks |
| `check` | `default` | `true` atau `false` |
| `choice` | `options`, `default` | Salah satu pilihan |

Semua teks yang dilihat pengguna bisa ditulis dalam dua bahasa: `{ "en": "Dots", "id": "Titik" }`. Di `options`, pakai `{ "value": "top", "label": { "en": "Top", "id": "Atas" } }`.

## Skripnya

Skrip ditulis dengan [Rhai](https://rhai.rs/book/), bahasa kecil yang mirip JavaScript. Perintah menerima pilihannya dalam map:

```rust
rect(#{ x: 10, y: 10, w: 200, h: 80, fill: "#ffcc00", radius: 12 });
```

- Koordinat memakai piksel kanvas. `0, 0` adalah sudut kiri atas.
- Warna ditulis `"#rrggbb"`, `"main"` (warna utama), atau `"sub"` (warna kedua).
- `layer` selalu boleh dikosongkan. Tanpa itu, yang dipakai layer aktif. `add_layer` menjadikan layer barunya aktif.
- Pembagian dua bilangan bulat membuang desimalnya. Tulis `1.0 / 3` bila butuh desimal.
- "Kosong" ditulis `()`, misalnya `if canvas().selection == () { ... }`.
- `throw "Pesan"` menghentikan perintah, menampilkan pesanmu, dan mengembalikan kanvas.

Fungsi tambahan: `rand()` dari 0 sampai 1, `rand(a, b)`, `hsv(h, s, v)` dengan setiap nilai 0 sampai 1, `mix(warna1, warna2, kadar)`, dan `print(x)`. Hasil `print` muncul di **Catatan skrip terakhir** di jendela pengelola.

## Daftar perintah

### Membaca

| Perintah | Pilihan | Kegunaan |
| --- | --- | --- |
| `canvas` | - | Data gambar: width, height, dpi, name, paper, main, sub, layer (yang aktif), selection, whiteboard, dan language aplikasi (en atau id). Di papan tulis juga page dan pages. |
| `layers` | - | Semua layer dari bawah ke atas, masing-masing dengan id, nama, jenis, induk, dan pengaturannya. |
| `brushes` | - | Nama kuas yang tersedia. |
| `bounds` | `layer` | Kotak [x, y, w, h] di sekitar piksel yang terisi pada layer, atau kosong bila layernya kosong. |
| `pixel` | `x` `y` | Warna gambar akhir di satu titik, atau kosong bila transparan. |
| `palette` | `count` | Warna utama gambar akhir, dari yang paling banyak dipakai. count: 1 sampai 16. |

### Layer

| Perintah | Pilihan | Kegunaan |
| --- | --- | --- |
| `add_layer` | `name` `opacity` `mode` `clip` `visible` `lock_alpha` `draft` `reference` | Menambah layer kosong di atas layer aktif, atau di dalamnya bila yang aktif folder terbuka. Layer baru jadi aktif. Menghasilkan id-nya. |
| `add_folder` | `name` `opacity` `mode` `clip` `visible` | Menambah folder dan menjadikannya aktif, jadi layer berikutnya masuk ke dalamnya. Menghasilkan id-nya. |
| `select_layer` | `layer` | Menjadikan sebuah layer aktif. |
| `set_layer` | `layer` `name` `opacity` `mode` `clip` `visible` `locked` `lock_alpha` `draft` `reference` | Mengubah pengaturan layer. opacity: 0 sampai 1. mode: normal, multiply, screen, overlay, dan seterusnya. |
| `delete_layer` | `layer` | Menghapus layer atau folder. |
| `duplicate_layer` | `layer` | Menyalin layer dan menjadikan salinannya aktif. Menghasilkan id-nya. |
| `move_layer` | `layer` `to` `place` | Memindahkan layer ke dekat layer lain. place: above (di atas), below (di bawah), atau inside (di dalam folder). |
| `merge_down` | `layer` | Menggabungkan layer dengan layer di bawahnya, atau meratakan folder. |
| `clear_layer` | `layer` | Menghapus isi layer, atau hanya area yang diseleksi. |

### Menggambar

| Perintah | Pilihan | Kegunaan |
| --- | --- | --- |
| `stroke` | `points` `brush` `size` `color` `opacity` `erase` `smooth` `taper` `layer` | Melukis dengan salah satu kuas pengguna. points: [[x, y], ...] atau [[x, y, tekanan], ...] dengan tekanan 0 sampai 1. smooth: false membuat sudut tetap tajam. taper: ujung garis meruncing. |
| `line` | `from` `to` `width` `color` `opacity` `erase` `arrow` `layer` | Garis lurus dari [x, y] ke [x, y]. |
| `rect` | `x` `y` `w` `h` `radius` `fill` `line` `width` `opacity` `erase` `layer` | Persegi panjang. fill dan line adalah warna; width adalah tebal garis. Tanpa keduanya, diisi dengan warna utama. |
| `ellipse` | `x` `y` `w` `h` `fill` `line` `width` `opacity` `erase` `layer` | Elips di dalam kotak x, y, w, h. |
| `polygon` | `points` `fill` `line` `width` `opacity` `erase` `closed` `layer` | Bentuk yang melewati titik-titik itu. closed: false menggambar garis terbuka. |
| `fill` | `color` `layer` | Mengisi seluruh layer, atau hanya area yang diseleksi. |
| `bucket` | `x` `y` `color` `tolerance` `expand` `contiguous` `source` `layer` | Mengisi area seperti alat ember cat. source: all (bawaan) atau layer. |
| `gradient` | `from` `to` `colors` `radial` `layer` | Gradasi di antara dua titik. colors: dua warna; warna kedua boleh "transparent". |
| `text` | `text` `x` `y` `size` `font` `bold` `italic` `align` `spacing` `color` `layer` | Menambah layer teks dengan sudut kiri atas di x, y. align: left, center, atau right. Dengan layer, mengubah layer teks itu. Menghasilkan layer, x, y, w, h. |
| `svg` | `code` `x` `y` `w` `h` `name` | Menggambar kode SVG di layer baru. Cocok untuk lengkungan dan bentuk yang rumit. Menghasilkan id layernya. |

### Mengedit

| Perintah | Pilihan | Kegunaan |
| --- | --- | --- |
| `select` | `shape` `x` `y` `w` `h` `points` `op` `color` `tolerance` `grow` `feather` `layer` | Mengatur seleksi. shape: rect, ellipse, polygon, all, none, invert, layer, atau color (diambil di x, y). op: replace, add, subtract, atau intersect. Gambar sesudahnya hanya mengenai seleksi. |
| `filter` | `kind` `hue` `saturation` `lightness` `brightness` `contrast` `radius` `strength` `levels` `layer` | Memakai filter. kind: hsl, brightness, blur, sharpen, invert, atau posterize. |
| `transform` | `move` `scale` `rotate` `flip` `layer` | Menggeser [dx, dy], mengubah skala (angka atau [x, y]), memutar (derajat), atau membalik (h atau v) layer di sekitar tengahnya. |
| `resize_canvas` | `width` `height` `x` `y` `scale` | Mengubah ukuran kanvas. x, y: letak gambar lama. scale: true meregangkan gambarnya. |
| `page` | `number` `add` `delete` | Hanya di papan tulis: menampilkan halaman number (1 yang pertama), atau add: true untuk halaman baru, atau delete: true. Menghasilkan nomor halaman sekarang. |
| `set_color` | `main` `sub` | Mengganti warna utama atau warna kedua milik pengguna. |

### Pesan

| Perintah | Pilihan | Kegunaan |
| --- | --- | --- |
| `message` | `text` | Menampilkan pesan singkat di bagian bawah layar. |
| `progress` | `value` | Menunjukkan sejauh mana pekerjaan panjang berjalan, dari 0 sampai 1. |

Di papan tulis setiap halaman adalah satu layer, jadi perintah untuk menambah, mengubah, atau menghapus layer tidak tersedia di sana. Periksa dengan `canvas().whiteboard`.

## Membagikan add-on

Jadikan file-filenya satu zip dengan `addon.json` di bagian teratas atau di dalam satu folder, lalu ganti akhiran namanya menjadi `.csaddon`. Orang lain memasangnya lewat **Pasang dari file…** atau dengan menyeretnya ke jendela aplikasi. Yang dipasang hanya file `.json`, `.rhai`, `.md`, `.txt`, dan `.png`, paling besar 16 MB.

Supaya tampil di galeri, kirim lewat [canvasstudio.art/id/submit](https://canvasstudio.art/id/submit). Kamu masuk dengan GitHub, dan pemeriksaannya berlangsung di issue publik di repo ini.

Supaya add-on milikmu masuk ke repo ini, buka pull request yang menambah satu folder di `addons/`. Semua isi repo ini memakai [lisensi CanvasStudio](../LICENSE).

## Menyambungkan programmu sendiri

Program di luar CanvasStudio bisa memakai perintah yang sama. [Add-on MCP](../addons/mcp) untuk asisten AI bekerja dengan cara ini.

Fitur ini mati sampai pengguna menyalakan **Add-on > Kelola add-on… > Izinkan program di komputer ini tersambung**, dan setiap program harus diizinkan dulu. Komputer lain tidak pernah bisa tersambung.

Buka named pipe `\\.\pipe\CanvasStudio-<nama pengguna Windows>` lalu kirim satu objek JSON per baris, dalam UTF-8:

```
> {"hello": "Programku"}
< {"ok": true, "app": "CanvasStudio", "version": "1.4.1", "api": 1}
> {"id": 1, "call": "rect", "args": {"x": 10, "y": 10, "w": 200, "h": 80, "fill": "#ffcc00"}}
< {"id": 1, "result": null}
> {"id": 2, "call": "pixel", "args": {"x": 20, "y": 20}}
< {"id": 2, "result": "#FFCC00"}
```

Panggilan yang gagal menghasilkan `{"id": 1, "error": "..."}`. Jawaban `hello` datang setelah pengguna menjawab. Semua perintah di atas bisa dipakai, ditambah ini:

| Panggilan | Argumen | Hasil |
| --- | --- | --- |
| `run_script` | `code` `name` | Menjalankan skrip Rhai sebagai satu langkah undo, paling lama 90 detik. Menghasilkan `value` dan `print` |
| `image` | `max` `x` `y` `w` `h` | Gambar akhir sebagai `png` base64, dengan `width`, `height`, dan `area` |
| `export` | `name` `format` `scale` | Menyimpan `png`, `jpg`, `webp`, atau `psd` di Pictures\CanvasStudio tanpa menimpa apa pun. Menghasilkan `path` |
| `new_canvas` | `width` `height` `dpi` | Ditolak bila gambar yang terbuka belum disimpan |
| `undo`, `redo` | - | Satu langkah |
| `guide` | - | Daftar perintah ini sebagai teks biasa |
