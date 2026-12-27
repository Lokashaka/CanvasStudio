[English](#canvasstudio-mcp) | [Bahasa Indonesia](#bahasa-indonesia)

# CanvasStudio MCP

An add-on that lets an AI assistant look at your canvas and draw on it, through the [Model Context Protocol](https://modelcontextprotocol.io). It is a small program of its own, so CanvasStudio stays light if you don't use AI. It needs nothing else installed.

You stay in charge:

- It cannot connect until you turn it on in CanvasStudio and allow it.
- Everything the assistant draws is an undo step, and you can press **Stop** or **Disconnect** at any time.
- It can only export new files to `Pictures\CanvasStudio`. It never overwrites or opens your files.

**Privacy:** CanvasStudio itself sends nothing to the internet. When the assistant looks at your canvas, that picture goes to the AI service you connected, under that service's own policy.

## Setup

1. In CanvasStudio, choose **Add-ons > Manage add-ons…** and turn on **Let programs on this computer connect**.
2. Get the add-on from the [releases page](https://github.com/Lokashaka/CanvasStudio/releases) and connect it:
   - **Claude Desktop:** open `canvasstudio.mcpb`, then press Install.
   - **Claude Code:** unzip `canvasstudio-mcp.zip`, then run `claude mcp add canvasstudio -- "C:\path\to\canvasstudio-mcp.exe"`.
   - **Other apps with MCP support:** add a stdio server that runs `canvasstudio-mcp.exe` without arguments.
3. Ask for something, such as "Look at my canvas and add a sunset behind the character". CanvasStudio asks whether you allow the connection.

## Tools

| Tool | What it does |
| --- | --- |
| `canvasstudio_guide` | Lists every drawing command |
| `canvasstudio_canvas_info` | Canvas size, colors, selection, and layers |
| `canvasstudio_view` | Returns the picture, or one area of it |
| `canvasstudio_run_script` | Draws with a script, as one undo step |
| `canvasstudio_undo` | Undoes the latest steps |
| `canvasstudio_export` | Saves a PNG, JPG, WebP, or PSD |
| `canvasstudio_new_canvas` | Starts a new canvas if nothing is unsaved |

## Building

```
cd addons/mcp
cargo build --release
```

---

## Bahasa Indonesia

Add-on ini membuat asisten AI bisa melihat kanvasmu dan menggambar di atasnya lewat [Model Context Protocol](https://modelcontextprotocol.io). Bentuknya program kecil terpisah, jadi CanvasStudio tetap ringan kalau kamu tidak memakai AI. Tidak perlu memasang apa pun lagi.

Kamu tetap yang memegang kendali:

- Tidak bisa tersambung sebelum kamu menyalakannya di CanvasStudio dan mengizinkannya.
- Semua yang digambar asisten bisa diurungkan, dan kamu bisa menekan **Hentikan** atau **Putuskan** kapan saja.
- Asisten hanya bisa mengekspor file baru ke `Pictures\CanvasStudio`, tidak pernah menimpa atau membuka file milikmu.

**Privasi:** CanvasStudio sendiri tidak mengirim apa pun ke internet. Saat asisten melihat kanvasmu, gambar itu terkirim ke layanan AI yang kamu sambungkan dan mengikuti kebijakan layanan tersebut.

1. Di CanvasStudio, pilih **Add-on > Kelola add-on…** lalu nyalakan **Izinkan program di komputer ini tersambung**.
2. Ambil add-on ini dari [halaman rilis](https://github.com/Lokashaka/CanvasStudio/releases) lalu sambungkan:
   - **Claude Desktop:** buka `canvasstudio.mcpb`, lalu tekan Install.
   - **Claude Code:** ekstrak `canvasstudio-mcp.zip`, lalu jalankan `claude mcp add canvasstudio -- "C:\lokasi\canvasstudio-mcp.exe"`.
   - **Aplikasi lain yang mendukung MCP:** tambahkan server stdio yang menjalankan `canvasstudio-mcp.exe` tanpa argumen.
3. Minta sesuatu, misalnya "Lihat kanvasku lalu tambahkan matahari terbenam di belakang karakternya". CanvasStudio akan menanyakan izinmu.
