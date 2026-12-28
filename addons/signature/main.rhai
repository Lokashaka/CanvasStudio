// Letters that mean something in SVG have to be written another way.
fn safe(words) {
    words.replace("&", "&amp;");
    words.replace("<", "&lt;");
    words.replace(">", "&gt;");
    words
}

fn need(words) {
    words.trim();
    if words == "" {
        throw if canvas().language == "id" { "Ketik dulu namamu." } else { "Type your name first." };
    }
    words
}

// Roughly how wide the words are, in letter heights. Letters like 日 are wider than A.
fn wide(words) {
    let n = 0.0;
    for ch in words.chars() { n += if ch > '~' { 1.05 } else { 0.62 }; }
    n
}

fn bright(hex) {
    parse_int(hex.sub_string(1, 2), 16) * 0.3 + parse_int(hex.sub_string(3, 2), 16) * 0.59 + parse_int(hex.sub_string(5, 2), 16) * 0.11
}

// Looks at the picture behind the signature and returns black or white.
fn readable(c, x, y, w, h) {
    let sum = 0.0;
    let n = 0;
    for i in 0..7 {
        for j in 0..3 {
            let px = max(0, min(c.width - 1, (x + w * (i + 0.5) / 7).to_int()));
            let py = max(0, min(c.height - 1, (y + h * (j + 0.5) / 3).to_int()));
            let p = pixel(#{ x: px, y: py });
            if p != () {
                sum += bright(p);
                n += 1;
            }
        }
    }
    if n > 0 && sum / n < 140 { "#FFFFFF" } else { "#111111" }
}

fn sign(input) {
    let c = canvas();
    let words = need(input.words);
    let year = input.year;
    year.trim();
    if year != "" { words += " " + year; }
    let font = switch input.look { "hand" => "Segoe Script", "book" => "Georgia", _ => "Segoe UI" };
    let short = min(c.width, c.height) * 1.0;
    let size = max(4.0, min(short * input.size / 100, c.width * 0.9 / (wide(words) * 1.2)));
    let edge = short * 0.04;
    let right = input.place == "br" || input.place == "tr";
    let low = input.place == "br" || input.place == "bl";
    let w = wide(words) * size;
    let h = size * 1.3;
    let x = if right { c.width - edge - w } else { edge };
    let y = if low { c.height - edge - h } else { edge };
    let color = if input.auto { readable(c, x, y, w, h) } else { input.color };

    if c.whiteboard {
        svg(#{ code: `<svg xmlns="http://www.w3.org/2000/svg" width="${c.width}" height="${c.height}"><text x="${if right { c.width - edge } else { edge }}" y="${y + size}" text-anchor="${if right { "end" } else { "start" }}" font-family="${font}" font-size="${size}" fill="${color}">${safe(words)}</text></svg>` });
        return;
    }
    // Write it, measure it, then move it exactly into the corner.
    if c.selection != () { select(#{ shape: "none" }); }
    let look = #{ text: words, x: c.width * 0.05, y: c.height * 0.3, size: size, font: font, color: color };
    let t = text(look);
    look.layer = t.layer;
    look.x += if right { c.width - edge - t.w } else { edge } - t.x;
    look.y += if low { c.height - edge - t.h } else { edge } - t.y;
    text(look);
    set_layer(#{ layer: t.layer, name: if c.language == "id" { "Tanda tangan" } else { "Signature" } });
}

fn watermark(input) {
    let c = canvas();
    let words = need(input.words);
    let w = c.width * 1.0;
    let h = c.height * 1.0;
    let size = max(4.0, min(w, h) * input.size / 100);
    // One tile holds two rows, the second one half a step later, and the pattern repeats it everywhere.
    let step = (wide(words) + 2.5) * size;
    let row = size * 3.2;
    let word = safe(words);
    let tile = `<text x="${step / 2}" y="${row * 0.6}">${word}</text><text x="0" y="${row * 1.6}">${word}</text><text x="${step}" y="${row * 1.6}">${word}</text>`;
    // A faint edge keeps light letters readable on a light picture.
    let edge = if bright(input.color) > 140 { "#000000" } else { "#FFFFFF" };
    svg(#{
        name: if c.language == "id" { "Tanda air" } else { "Watermark" },
        code: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><defs><pattern id="a" width="${step}" height="${row * 2}" patternUnits="userSpaceOnUse" patternTransform="translate(${w / 2} ${h / 2}) rotate(${input.angle})"><g text-anchor="middle" font-family="Segoe UI" font-weight="700" font-size="${size}" fill="${input.color}" stroke="${edge}" stroke-opacity="0.35" stroke-width="${size * 0.05}">${tile}</g></pattern></defs><rect width="${w}" height="${h}" fill="url(#a)" opacity="${input.strength / 100.0}"/></svg>`
    });
}
