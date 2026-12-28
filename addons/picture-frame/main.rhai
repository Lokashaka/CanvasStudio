fn box(x, y, w, h) { `M${x} ${y}h${w}v${h}h${-w}z` }

fn soft_box(x, y, w, h, r) {
    `M${x + r} ${y}h${w - r * 2}a${r} ${r} 0 0 1 ${r} ${r}v${h - r * 2}a${r} ${r} 0 0 1 ${-r} ${r}h${r * 2 - w}a${r} ${r} 0 0 1 ${-r} ${-r}v${r * 2 - h}a${r} ${r} 0 0 1 ${r} ${-r}z`
}

fn is_dark(hex) {
    let v = 0;
    for i in 0..3 { v += parse_int(hex.sub_string(1 + i * 2, 2), 16); }
    v < 384
}

fn frame(input) {
    let c = canvas();
    let id = c.language == "id";
    if c.selection != () { select(#{ shape: "none" }); }
    let s = (min(c.width, c.height) * input.size / 100.0).round().to_int();
    s = max(s, 2);

    // How far the frame reaches in from the left, top, right, and bottom.
    let m = switch input.kind {
        "photo" => [s, s, s, s * 3],
        "film" => [0, s * 2, 0, s * 2],
        _ => [s, s, s, s]
    };
    let w = c.width;
    let h = c.height;
    if input.grow && !c.whiteboard {
        w += m[0] + m[2];
        h += m[1] + m[3];
        if w > 12000 || h > 12000 {
            throw if id { "Kanvasnya jadi terlalu besar. Matikan pilihan perbesar kanvas." } else { "The canvas would be too large. Turn off the option that makes it bigger." };
        }
        resize_canvas(#{ width: w, height: h, x: m[0], y: m[1] });
    } else if m[0] + m[2] > w - 8 || m[1] + m[3] > h - 8 {
        throw if id { "Bingkainya menutupi seluruh gambar. Kecilkan lebarnya." } else { "The frame would cover the whole picture. Make it narrower." };
    }
    let iw = w - m[0] - m[2];
    let ih = h - m[1] - m[3];

    // The frame is a full page with a window cut out of it.
    let hole = if input.kind == "round" { soft_box(m[0], m[1], iw, ih, min(s * 2.0, min(iw, ih) / 2.0)) } else { box(m[0], m[1], iw, ih) };
    let line = if is_dark(input.color) { "#FFFFFF" } else { "#000000" };
    let extra = "";
    let cut = "";
    switch input.kind {
        "print" => {
            let g = s * 0.35;
            extra = `<path d="${box(m[0] - g, m[1] - g, iw + g * 2, ih + g * 2)}" fill="none" stroke="${line}" stroke-opacity="0.55" stroke-width="${max(1.0, s * 0.05)}"/>`;
        }
        "photo" => {
            extra = `<path d="${hole}" fill="none" stroke="#000000" stroke-opacity="0.18" stroke-width="${max(1.0, s * 0.06)}"/>`;
        }
        "film" => {
            // Evenly spaced holes along both edges.
            let n = max(3, (w / (s * 1.7)).to_int());
            let step = w * 1.0 / n;
            for i in 0..n {
                let x = (i + 0.5) * step - s * 0.42;
                cut += soft_box(x, s * 0.5, s * 0.84, s, s * 0.2) + soft_box(x, h - s * 1.5, s * 0.84, s, s * 0.2);
            }
            extra = `<path d="${cut}" fill="${line}" fill-opacity="0.92"/>`;
        }
        _ => {}
    }
    svg(#{
        name: if id { "Bingkai" } else { "Frame" },
        code: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><path fill-rule="evenodd" fill="${input.color}" d="${box(0, 0, w, h)}${hole}"/>${extra}</svg>`
    });

    let words = input.words;
    words.trim();
    if input.kind == "photo" && words != "" {
        let size = min(s * 1.3, iw / (words.len() * 0.62));
        let look = #{ text: words, x: m[0], y: h - s * 2.4, size: max(size, 4.0), font: "Segoe Print", color: if is_dark(input.color) { "#FFFFFF" } else { "#2A2A33" } };
        if c.whiteboard {
            // Only one layer here, so the width of the words is a good guess.
            look.x = max(4.0, w / 2.0 - words.len() * look.size * 0.31);
            text(look);
        } else {
            // Measure it, then center it in the space below the picture.
            let t = text(look);
            look.layer = t.layer;
            look.x += w / 2.0 - (t.x + t.w / 2.0);
            look.y += h - s * 1.5 - (t.y + t.h / 2.0);
            text(look);
        }
    }
}
