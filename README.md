<img src="assets/icon.png" width="96" alt="CanvasStudio logo">

# CanvasStudio

**English** | [Indonesia](README.id.md)

A digital drawing app for Windows, written in Rust with OpenGL. One `.exe` file, with no Electron or webview.

<img src="assets/readme/draw-en.webp" alt="CanvasStudio with a moonlit landscape painting: brushes on the left, color wheel, navigator, and layers on the right">

## Download

The installer and the portable version for Windows 10 and 11 (64-bit) are on the [releases page](https://github.com/Lokashaka/CanvasStudio/releases). The app is not digitally signed yet, so Windows SmartScreen may show a warning the first time you open it.

## Features

<p>
  <a href="assets/readme/brushes-en.webp"><img src="assets/readme/brushes-en.webp" width="32%" alt="Sample strokes from the CanvasStudio brushes"></a>
  <a href="assets/readme/symmetry-en.webp"><img src="assets/readme/symmetry-en.webp" width="32%" alt="Drawing a mandala with twelve-way symmetry"></a>
  <a href="assets/readme/mood-en.webp"><img src="assets/readme/mood-en.webp" width="32%" alt="Changing the mood of a painting with the hue, saturation, and lightness filter"></a>
</p>

- **Brushes**: 26 presets (pens, pencils, paint, airbrushes, erasers, color blending, decoration) with a stabilizer, pen pressure, tapered ends, paper texture, and scatter. You can change and duplicate all of them.
- **Layers**: folders, masks, clipping, transparency lock, 24 blend modes, reference layers, draft layers, line color, and screentone.
- **Tools**: fill with gap closing, lasso fill, gradients, shapes, text, selections, magic wand, free and perspective transform, and symmetry.
- **Filters**: hue/saturation, brightness/contrast, invert, posterize, blur, sharpen, and line extraction.
- **Files**: the `.cstudio` format, layered PSD import and export, PNG, JPG, and WebP export, and autosave with recovery.
- **Whiteboard** (`F2`): a clean full-window board for streaming and teaching, with a pen, highlighter, arrows, text, laser pointer, pages, and white, black, chalkboard, or green screen backgrounds. Your drawing stays as you left it.
- **Recording** (`F9`): saves an MP4 (H.264) of the canvas or the whole window at 720p to 1440p and 30 or 60 fps, with optional microphone sound and pause.
- **Add-ons**: small scripts from the community that add new tools. They can only change the canvas, and everything they do can be undone.
- **Languages**: English and Indonesian. Switch in **Edit > Settings…** (`Ctrl+K`).

Press `F1` in the app to see every shortcut.

## Streaming and recording

- For OBS, add a **Window Capture** of CanvasStudio, press `F2`, then hide the toolbars with `Tab`. `F11` switches to full screen.
- To put your writing on top of a camera or game, choose the **Green screen** background and add a **Chroma Key** filter in OBS.
- Recordings go to `Videos\CanvasStudio`. The toolbars are left out unless you turn on **Include panels and toolbars**.
- The microphone is off until you turn it on. On Windows N editions, recording needs the Media Feature Pack.

## Add-ons

Open **Add-ons > Manage add-ons…** to install three examples (palette strip, comic panels, manga lines), or to install a `.csaddon` file that someone shared with you.

- **Make your own:** an add-on is a folder with two text files. The [add-on guide](docs/addons.md) starts with one you can finish in five minutes. Pull requests with new add-ons are welcome in [`addons/`](addons).
- **Draw with AI:** the [MCP add-on](addons/mcp) is a separate program that lets assistants such as Claude look at your canvas and draw on it. The connection is off until you turn it on, and CanvasStudio asks before any program connects.

## Formats you can open and import

| Type | Extensions |
| --- | --- |
| Layered documents | `cstudio`, `psd` |
| Images | `png`, `jpg`, `webp`, `gif`, `tiff`, `bmp`, `tga`, `ico`, `jxl`, `qoi`, `ppm` |
| HDR | `exr`, `hdr` |
| Vector and PDF | `svg`, `svgz`, `pdf`, PDF-compatible `ai`, `wmf`, `emf` |

- **Open** creates a new document. **Import** adds the file to the canvas you have open.
- Vector files are turned into pixels at the size of the canvas.
- Each PDF page or GIF frame becomes a layer. Only the first one is visible.
- CMYK, grayscale, and 16-bit PSD files open as a single merged layer.
- EPS, DWG, DXF, and EPUB are not supported yet. Export them as PDF or SVG first.

## Pen tablets

Pen pressure is read through Windows Ink. If your lines do not follow the pressure, turn on **Windows Ink** in your tablet driver settings.

## Building from source

You need [Rust](https://rustup.rs) and [MSYS2](https://www.msys2.org) with the `mingw-w64-ucrt-x86_64-gcc` package. `C:\msys64\ucrt64\bin` must be in your `PATH`.

```powershell
cargo build --release
```

The result is `target\release\canvasstudio.exe`.

To build the installer and the portable zip in `target\paket`, also install Python and [Inno Setup 6](https://jrsoftware.org/isinfo.php), then run:

```powershell
powershell -ExecutionPolicy Bypass -File tools\paket.ps1
```

## Testing

```powershell
cargo test
cargo run --features selftest
```

The second command opens the app window and tries it automatically with a simulated mouse and pen for about 45 seconds. Do not move the mouse while it runs. Screenshots go to `target\uji`. To keep your own settings separate, set `CANVASSTUDIO_DATA` to an empty folder.

## Adding interface text

Text in the code is written in Indonesian through `tl("…")` or `tf("… {0}", &[&value])`. The English version lives in `src/lang.rs`. `cargo test` fails if any text has no translation.

## Support the project

<a href="https://github.com/sponsors/HaqiKuy470"><img src="assets/readme/support-en.webp" alt="Buy the cat a coffee: support CanvasStudio on GitHub Sponsors"></a>

CanvasStudio is free. If it is useful to you, you can support its development:

- [GitHub Sponsors](https://github.com/sponsors/HaqiKuy470): monthly or one-time, from anywhere.
- [Trakteer](https://trakteer.id/Lokashaka/tip) or [Saweria](https://saweria.co/Lokashaka): one-time tips from Indonesia.

## License

The CanvasStudio source is available under [MIT + Commons Clause](LICENSE).

- **You may** use, study, change, and share it for free, as long as you keep the license text.
- **You may not** sell CanvasStudio or anything derived from it, including paid services whose value comes mainly from this app.
- **Your drawings are entirely yours**, and you can sell them.

This is only a summary; the [LICENSE](LICENSE) file is what applies. Because selling is restricted, this is not "open source" under the OSI definition. The accurate term is *source-available*.

Third-party libraries keep their own licenses. The full list and texts are included in every download.
