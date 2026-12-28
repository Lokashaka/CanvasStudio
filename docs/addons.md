[English](addons.md) | [Bahasa Indonesia](addons.id.md)

# Making add-ons for CanvasStudio

An add-on is a small folder with two text files. It adds commands to the **Add-ons** menu, and those commands draw on the canvas.

Add-ons run in a sandbox. They can change the canvas, but they cannot open files, use the internet, or start other programs. Everything a command does becomes one undo step, and if a command fails the canvas goes back to how it was.

## Your first add-on

1. Choose **Add-ons > Manage add-ons… > Open folder**.
2. Make a folder called `my-dots`. The folder name must match the `id` below.
3. Save this as `addon.json`:

```json
{
  "id": "my-dots",
  "name": "My dots",
  "version": "1.0.0",
  "author": "You",
  "description": "Scatters dots over the page.",
  "api": 1,
  "commands": [
    {
      "id": "dots",
      "name": "Scatter dots",
      "inputs": [
        { "key": "count", "label": "How many", "type": "number", "min": 1, "max": 200, "default": 40 },
        { "key": "color", "label": "Color", "type": "color", "default": "#ff8800" }
      ]
    }
  ]
}
```

4. Save this as `main.rhai`:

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

5. Press **Reload**, then choose **Add-ons > Scatter dots**.

`main.rhai` is read again every time you run a command, so you can edit it and try again right away. After changing `addon.json`, press **Reload**.

The three examples in [`addons/`](../addons) are a good place to copy from: a [palette strip](../addons/palette-strip), [comic panels](../addons/comic-panels), and [manga lines](../addons/focus-lines).

## addon.json

| Field | Meaning |
| --- | --- |
| `id` | Unique name, 3 to 64 characters: `a-z`, `0-9`, `.`, `_`, `-`. Something like `yourname.dots` avoids clashes. |
| `name`, `description` | Shown in the menu and the manager. |
| `version`, `author`, `homepage` | Shown in the manager. `homepage` must start with `https://`. |
| `api` | `1` for now. |
| `commands` | 1 to 50 commands. Each `id` is the name of a function in `main.rhai`. |

A command may have an `about` text and a list of `inputs`. CanvasStudio asks for them in a window and passes them to your function as one map. Every input has a `key`, a `label`, and a `type`:

| Type | Extra fields | Value |
| --- | --- | --- |
| `number` | `min`, `max`, `default` | Whole number when `min`, `max`, and `default` are whole, otherwise a decimal |
| `color` | `default` | `"#rrggbb"`. Without a default it starts with the user's main color |
| `text` | `default` | Text |
| `check` | `default` | `true` or `false` |
| `choice` | `options`, `default` | One of the options |

Any text the user sees can be given in two languages: `{ "en": "Dots", "id": "Titik" }`. In `options`, use `{ "value": "top", "label": { "en": "Top", "id": "Atas" } }`.

## The script

Scripts are written in [Rhai](https://rhai.rs/book/), a small language that looks like JavaScript. Commands take their options in a map:

```rust
rect(#{ x: 10, y: 10, w: 200, h: 80, fill: "#ffcc00", radius: 12 });
```

- Coordinates are canvas pixels. `0, 0` is the top left corner.
- Colors are `"#rrggbb"`, `"main"`, or `"sub"`.
- `layer` is always optional. Without it, the active layer is used. `add_layer` makes the new layer active.
- Dividing two whole numbers drops the decimals. Write `1.0 / 3` when you need them.
- "Nothing" is written as `()`, for example `if canvas().selection == () { ... }`.
- `throw "Message"` stops the command, shows your message, and restores the canvas.

Extra functions: `rand()` from 0 to 1, `rand(a, b)`, `hsv(h, s, v)` with each value from 0 to 1, `mix(color1, color2, amount)`, and `print(x)`. What you print appears under **Log of the last script** in the manager.

## Commands

### Reading

| Command | Options | What it does |
| --- | --- | --- |
| `canvas` | - | The picture: width, height, dpi, name, paper, main, sub, layer (the active one), selection, whiteboard, and the app language (en or id). On the whiteboard also page and pages. |
| `layers` | - | All layers from bottom to top, each with id, name, kind, parent, and settings. |
| `brushes` | - | Names of the available brushes. |
| `bounds` | `layer` | Box [x, y, w, h] around the painted pixels of a layer, or nothing when it is empty. |
| `pixel` | `x` `y` | Color of the finished picture at a point, or nothing when it is transparent. |
| `palette` | `count` | The main colors of the finished picture, most used first. count: 1 to 16. |

### Layers

| Command | Options | What it does |
| --- | --- | --- |
| `add_layer` | `name` `opacity` `mode` `clip` `visible` `lock_alpha` `draft` `reference` | Adds an empty layer above the active one, or inside it when the active one is an open folder. The new layer becomes active. Returns its id. |
| `add_folder` | `name` `opacity` `mode` `clip` `visible` | Adds a folder and makes it active, so the next layers go inside it. Returns its id. |
| `select_layer` | `layer` | Makes a layer active. |
| `set_layer` | `layer` `name` `opacity` `mode` `clip` `visible` `locked` `lock_alpha` `draft` `reference` | Changes layer settings. opacity: 0 to 1. mode: normal, multiply, screen, overlay, and so on. |
| `delete_layer` | `layer` | Deletes a layer or folder. |
| `duplicate_layer` | `layer` | Copies a layer and makes the copy active. Returns its id. |
| `move_layer` | `layer` `to` `place` | Moves a layer next to another one. place: above, below, or inside (for folders). |
| `merge_down` | `layer` | Merges a layer into the one below it, or flattens a folder. |
| `clear_layer` | `layer` | Erases the layer, or only the selected area. |

### Drawing

| Command | Options | What it does |
| --- | --- | --- |
| `stroke` | `points` `brush` `size` `color` `opacity` `erase` `smooth` `taper` `layer` | Paints with one of the user's brushes. points: [[x, y], ...] or [[x, y, pressure], ...] with pressure 0 to 1. smooth: false keeps sharp corners. taper: thin ends. |
| `line` | `from` `to` `width` `color` `opacity` `erase` `arrow` `layer` | Straight line from [x, y] to [x, y]. |
| `rect` | `x` `y` `w` `h` `radius` `fill` `line` `width` `opacity` `erase` `layer` | Rectangle. fill and line are colors; width is the line width. Without either, it is filled with the main color. |
| `ellipse` | `x` `y` `w` `h` `fill` `line` `width` `opacity` `erase` `layer` | Ellipse inside the box x, y, w, h. |
| `polygon` | `points` `fill` `line` `width` `opacity` `erase` `closed` `layer` | Shape through the given points. closed: false draws an open line. |
| `fill` | `color` `layer` | Fills the whole layer, or only the selected area. |
| `bucket` | `x` `y` `color` `tolerance` `expand` `contiguous` `source` `layer` | Fills an area like the bucket tool. source: all (default) or layer. |
| `gradient` | `from` `to` `colors` `radial` `layer` | Gradient between two points. colors: two colors; the second may be "transparent". |
| `text` | `text` `x` `y` `size` `font` `bold` `italic` `align` `spacing` `color` `layer` | Adds a text layer with its top left corner at x, y. align: left, center, or right. With layer, changes that text layer. Returns layer, x, y, w, h. |
| `svg` | `code` `x` `y` `w` `h` `name` | Draws SVG markup on a new layer. Good for curves and detailed shapes. Returns the layer id. |

### Editing

| Command | Options | What it does |
| --- | --- | --- |
| `select` | `shape` `x` `y` `w` `h` `points` `op` `color` `tolerance` `grow` `feather` `layer` | Sets the selection. shape: rect, ellipse, polygon, all, none, invert, layer, or color (picked at x, y). op: replace, add, subtract, or intersect. Later drawing only affects the selection. |
| `filter` | `kind` `hue` `saturation` `lightness` `brightness` `contrast` `radius` `strength` `levels` `layer` | Applies a filter. kind: hsl, brightness, blur, sharpen, invert, or posterize. |
| `transform` | `move` `scale` `rotate` `flip` `layer` | Moves [dx, dy], scales (number or [x, y]), rotates (degrees), or flips (h or v) the layer around its centre. |
| `resize_canvas` | `width` `height` `x` `y` `scale` | Changes the canvas size. x, y: where the old picture goes. scale: true stretches the picture instead. |
| `page` | `number` `add` `delete` | Whiteboard only: shows page number (1 is the first), or add: true for a new page, or delete: true. Returns the current page number. |
| `set_color` | `main` `sub` | Changes the user's main or secondary color. |

### Messages

| Command | Options | What it does |
| --- | --- | --- |
| `message` | `text` | Shows a short message at the bottom of the screen. |
| `progress` | `value` | Shows how far a long job is, from 0 to 1. |

On the whiteboard every page is one layer, so commands that add, change, or remove layers are not available there. Check `canvas().whiteboard`.

## Sharing an add-on

Zip the files so that `addon.json` is at the top or inside one folder, and rename the file to `.csaddon`. Other people install it with **Install from file…** or by dropping it on the window. Only `.json`, `.rhai`, `.md`, `.txt`, and `.png` files are installed, up to 16 MB.

To put it in the gallery, send it at [canvasstudio.art/submit](https://canvasstudio.art/submit). You sign in with GitHub, and the review happens in a public issue in this repository.

To have your add-on listed in this repository, open a pull request that adds a folder to `addons/`. Everything in this repository is under the [CanvasStudio license](../LICENSE).

## Connecting your own program

Programs outside CanvasStudio can use the same commands. The [MCP add-on](../addons/mcp) for AI assistants works this way.

This is off until the user turns on **Add-ons > Manage add-ons… > Let programs on this computer connect**, and each program has to be allowed. Other computers can never connect.

Open the named pipe `\\.\pipe\CanvasStudio-<Windows user name>` and send one JSON object per line, in UTF-8:

```
> {"hello": "My program"}
< {"ok": true, "app": "CanvasStudio", "version": "1.4.1", "api": 1}
> {"id": 1, "call": "rect", "args": {"x": 10, "y": 10, "w": 200, "h": 80, "fill": "#ffcc00"}}
< {"id": 1, "result": null}
> {"id": 2, "call": "pixel", "args": {"x": 20, "y": 20}}
< {"id": 2, "result": "#FFCC00"}
```

A failed call returns `{"id": 1, "error": "..."}`. The answer to `hello` arrives once the user has answered. All commands above work, plus these:

| Call | Arguments | Result |
| --- | --- | --- |
| `run_script` | `code` `name` | Runs a Rhai script as one undo step, for up to 90 seconds. Returns `value` and `print` |
| `image` | `max` `x` `y` `w` `h` | The finished picture as base64 `png`, with `width`, `height`, and `area` |
| `export` | `name` `format` `scale` | Saves `png`, `jpg`, `webp`, or `psd` in Pictures\CanvasStudio without overwriting anything. Returns `path` |
| `new_canvas` | `width` `height` `dpi` | Refused while the open picture has unsaved changes |
| `undo`, `redo` | - | One step |
| `guide` | - | This command list as plain text |
