// How dark the tone is at a point, from 0 to 1.
fn level(x, y, box, fade, dark) {
    let u = (x - box[0]) / box[2];
    let v = (y - box[1]) / box[3];
    let k = switch fade {
        "down" => 1 - v,
        "up" => v,
        "right" => 1 - u,
        "left" => u,
        "center" => sqrt((u - 0.5) * (u - 0.5) + (v - 0.5) * (v - 0.5)) * 1.4,
        _ => 1.0
    };
    if k < 0 { k = 0.0; }
    if k > 1 { k = 1.0; }
    k * dark
}

// Rows of short bars whose thickness follows the darkness. dx, dy is the direction of the rows.
fn bars(box, s, dx, dy, input) {
    let d = "";
    let cx = box[0] + box[2] / 2;
    let cy = box[1] + box[3] / 2;
    let far = sqrt(box[2] * box[2] + box[3] * box[3]) / 2;
    let n = (far / s).to_int() + 1;
    let step = if input.fade == "none" { far * 2 } else { far / 24 };
    for i in -n..n + 1 {
        let ox = cx - dy * i * s;
        let oy = cy + dx * i * s;
        let top = "";
        let back = "";
        let t = -far;
        while t <= far + 0.5 {
            let x = ox + dx * t;
            let y = oy + dy * t;
            let half = level(x, y, box, input.fade, input.dark / 100.0) * s / 2;
            top += ` ${x - dy * half} ${y + dx * half}`;
            back = ` ${x + dy * half} ${y - dx * half}` + back;
            t += step;
        }
        d += `M${top}${back}z`;
    }
    d
}

fn tone(input) {
    let c = canvas();
    let area = if c.selection == () { [0, 0, c.width, c.height] } else { c.selection };
    let box = [area[0] * 1.0, area[1] * 1.0, area[2] * 1.0, area[3] * 1.0];
    let s = max(c.width, c.height) * 1.0 / input.fine;
    if s < 3 {
        throw if c.language == "id" { "Rasternya terlalu halus untuk ukuran gambar ini. Kurangi jumlah barisnya." } else { "The tone is too fine for this picture size. Use fewer rows." };
    }
    let d = "";
    if input.kind == "dots" {
        // Two shifted grids make the usual 45 degree pattern.
        let half = s * 0.70710678;
        let dark = input.dark / 100.0;
        let rows = (box[3] / half).to_int() + 2;
        let cols = (box[2] / half / 2).to_int() + 2;
        for row in 0..rows {
            let y = box[1] + row * half;
            for col in 0..cols {
                let x = box[0] + (col * 2 + row % 2) * half;
                // The area of a dot, compared with its cell, is the darkness.
                let r = s * sqrt(level(x, y, box, input.fade, dark) / PI());
                if r > 0.35 {
                    d += `M${x - r} ${y}a${r} ${r} 0 1 0 ${r * 2} 0a${r} ${r} 0 1 0 ${-r * 2} 0`;
                }
            }
            if row % 20 == 0 { progress(#{ value: row * 0.8 / rows }); }
        }
    } else {
        let k = 0.70710678;
        d = bars(box, s, k, -k, input);
        if input.kind == "cross" {
            // A second path, so that crossings do not cancel each other out.
            d += `"/><path d="${bars(box, s, k, k, input)}`;
        }
    }
    if d == "" { return; }

    svg(#{
        name: if c.language == "id" { "Raster" } else { "Screentone" },
        code: `<svg xmlns="http://www.w3.org/2000/svg" width="${c.width}" height="${c.height}"><clipPath id="a"><rect x="${box[0]}" y="${box[1]}" width="${box[2]}" height="${box[3]}"/></clipPath><g fill="${input.color}" clip-path="url(#a)"><path d="${d}"/></g></svg>`
    });
    if c.selection != () && !c.whiteboard {
        // SVG ignores the selection, so clear everything outside it and select the area again.
        select(#{ shape: "invert" });
        if canvas().selection != () {
            clear_layer();
            select(#{ shape: "invert" });
        } else {
            select(#{ shape: "all" });
        }
    }
}
