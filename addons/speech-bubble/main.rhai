// Letters that mean something in SVG have to be written another way.
fn safe(words) {
    words.replace("&", "&amp;");
    words.replace("<", "&lt;");
    words.replace(">", "&gt;");
    words
}

// Breaks the words into lines of about `most` letters.
fn wrap(words, most) {
    let lines = [];
    let line = "";
    for word in words.split() {
        if line != "" && line.len() + word.len() + 1 > most {
            lines.push(line);
            line = "";
        }
        line += if line == "" { word } else { " " + word };
    }
    if line != "" { lines.push(line); }
    lines
}

fn oval(rx, ry) {
    `M${-rx} 0A${rx} ${ry} 0 1 1 ${rx} 0A${rx} ${ry} 0 1 1 ${-rx} 0Z`
}

// A curved tail that starts inside the bubble and ends at the speaker.
fn tail(rx, ry, sx, sy) {
    let tx = sx * rx * 0.75;
    let ty = sy * (ry + min(rx, ry) * 0.75);
    `M${sx * rx * 0.12} ${sy * ry * 0.7}Q${sx * rx * 0.3} ${sy * ry * 1.25} ${tx} ${ty}Q${sx * rx * 0.62} ${sy * ry * 1.1} ${sx * rx * 0.58} ${sy * ry * 0.55}Z`
}

fn burst(rx, ry, sx, sy) {
    let n = 18;
    let d = "";
    for i in 0..n * 2 {
        let a = PI() * i / n - PI() / 2;
        let k = if i % 2 == 1 { 1.0 } else { rand(1.25, 1.5) };
        let x = cos(a) * rx * k;
        let y = sin(a) * ry * k;
        // The spike that points at the speaker is much longer.
        if sy != 0 && i % 2 == 0 && abs(a - atan(sy * 1.0, sx * 0.8)) < PI() / n * 0.99 {
            x = sx * rx * 1.15;
            y = sy * ry * 2.1;
            sy = 0;
        }
        d += if i == 0 { `M${x} ${y}` } else { `L${x} ${y}` };
    }
    d + "Z"
}

fn cloud(rx, ry) {
    let n = 11;
    let d = "";
    for i in 0..n + 1 {
        let a = 2 * PI() * i / n;
        let x = cos(a) * rx;
        let y = sin(a) * ry;
        let r = (rx + ry) / 2 * PI() / n * 1.15;
        d += if i == 0 { `M${x} ${y}` } else { `A${r} ${r} 0 0 1 ${x} ${y}` };
    }
    d + "Z"
}

fn bubble(input) {
    let c = canvas();
    let w = c.width * 1.0;
    let h = c.height * 1.0;
    let words = input.words;
    words.trim();
    if words == "" {
        throw if c.language == "id" { "Ketik dulu kata-katanya." } else { "Type some words first." };
    }

    // Longer words and more lines make the text smaller, so that it always fits.
    let size = min(w, h) * input.size / 100;
    let most = min(16.0, w * 0.55 / (size * 0.55)).to_int();
    let lines = wrap(words, max(most, 5));
    let longest = 1;
    for line in lines { longest = max(longest, line.len()); }
    size = min(size, w * 0.55 / (longest * 0.62));
    size = max(4.0, min(size, h * 0.5 / (lines.len() * 1.25)));
    let all = "";
    for line in lines { all += if all == "" { line } else { "\n" + line }; }

    let cx = w / 2;
    let cy = h * 0.35;
    if c.selection != () {
        cx = c.selection[0] + c.selection[2] / 2.0;
        cy = c.selection[1] + c.selection[3] / 2.0;
        select(#{ shape: "none" });
    }

    // Write the text once to measure it, then move it to its place.
    let look = #{ text: all, x: w * 0.2, y: h * 0.2, size: size, bold: input.bold, align: "center", spacing: 1.25, color: input.ink };
    // The whiteboard has one layer only, so there the size is a good guess.
    let t = if c.whiteboard { #{ x: 0, y: 0, w: longest * size * 0.56, h: lines.len() * size * 1.2 } } else { text(look) };
    let line = input.width * 1.0;
    let box = input.kind == "box";
    let rx = t.w / 2.0 * if box { 1.0 } else { 1.32 } + size * 0.6 + line;
    let ry = t.h / 2.0 * if box { 1.0 } else { 1.38 } + size * 0.6 + line;
    let side = switch input.tail { "left" => [-1, 1], "right" => [1, 1], "upleft" => [-1, -1], "upright" => [1, -1], _ => [0, 0] };
    // Keep the whole bubble inside the picture when there is room for it.
    let room = if input.kind == "shout" { 1.5 } else { 1.05 };
    if rx * room * 2 < w { cx = max(rx * room, min(cx, w - rx * room)); }
    let up = ry * room + if side[1] < 0 { ry * 0.8 } else { 0.0 };
    let down = ry * room + if side[1] > 0 { ry * 0.8 } else { 0.0 };
    if up + down < h { cy = max(up, min(cy, h - down)); }
    let nx = look.x + cx - (t.x + t.w / 2.0);
    let ny = look.y + cy - (t.y + t.h / 2.0);

    let sx = side[0];
    let sy = side[1];
    let parts = [];
    let dash = "";
    switch input.kind {
        "shout" => { parts.push(burst(rx, ry, sx, sy)); }
        "box" => { parts.push(`M${-rx} ${-ry}H${rx}V${ry}H${-rx}Z`); }
        "think" => {
            parts.push(cloud(rx, ry));
            if sy != 0 {
                let r = min(rx, ry);
                for i in 0..3 {
                    let k = r * (0.2 - i * 0.055);
                    let x = sx * (rx * 0.62 + i * r * 0.26);
                    let y = sy * (ry * 1.2 + r * 0.16 + i * r * 0.3);
                    parts.push(`M${x - k} ${y}a${k} ${k} 0 1 0 ${k * 2} 0a${k} ${k} 0 1 0 ${-k * 2} 0Z`);
                }
            }
        }
        _ => {
            parts.push(oval(rx, ry));
            if sy != 0 { parts.push(tail(rx, ry, sx, sy)); }
            if input.kind == "whisper" { dash = `stroke-dasharray="${line * 3} ${line * 2.5}"`; }
        }
    }
    // Outlines first, then all fills on top, so the tail melts into the bubble.
    let d = "";
    for p in parts { d += p; }
    let g = "";
    for p in parts { g += `<path d="${p}"/>`; }
    let code = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><g transform="translate(${cx} ${cy})" stroke-linejoin="round"><g fill="${input.fill}" stroke="${input.ink}" stroke-width="${line * 2}" ${dash}>${g}</g><g fill="${input.fill}">${g}</g></g></svg>`;

    look.x = nx;
    look.y = ny;
    if c.whiteboard {
        let rows = "";
        for i in 0..lines.len() {
            rows += `<text x="${cx}" y="${cy + (i - (lines.len() - 1) / 2.0) * size * 1.25 + size * 0.35}">${safe(lines[i])}</text>`;
        }
        code.replace("</svg>", `<g text-anchor="middle" font-family="Segoe UI" font-weight="${if input.bold { 700 } else { 400 }}" font-size="${size}" fill="${input.ink}">${rows}</g></svg>`);
        svg(#{ code: code });
    } else {
        look.layer = t.layer;
        text(look);
        let b = svg(#{ name: if c.language == "id" { "Balon" } else { "Bubble" }, code: code });
        move_layer(#{ layer: b, to: t.layer, place: "below" });
        select_layer(#{ layer: t.layer });
    }
}
