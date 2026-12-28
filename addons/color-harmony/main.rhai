// "#rrggbb" to [hue, saturation, brightness], each from 0 to 1.
fn to_hsv(hex) {
    let r = parse_int(hex.sub_string(1, 2), 16) / 255.0;
    let g = parse_int(hex.sub_string(3, 2), 16) / 255.0;
    let b = parse_int(hex.sub_string(5, 2), 16) / 255.0;
    let top = max(r, max(g, b));
    let d = top - min(r, min(g, b));
    if d == 0.0 { return [0.0, 0.0, top]; }
    let h = if top == r { (g - b) / d } else if top == g { (b - r) / d + 2 } else { (r - g) / d + 4 };
    if h < 0 { h += 6; }
    [h / 6, d / top, top]
}

fn harmony(input) {
    let c = canvas();
    let k = to_hsv(input.base);
    if k[1] < 0.04 {
        throw if c.language == "id" { "Abu-abu, hitam, dan putih tidak punya pasangan. Pilih warna yang lebih hidup." } else { "Gray, black, and white have no match. Pick a livelier color." };
    }
    let turns = switch input.kind {
        "opposite" => [0.0, 0.5],
        "near" => [-0.083, 0.0, 0.083],
        "split" => [0.0, 0.417, 0.583],
        "three" => [0.0, 0.333, 0.667],
        _ => [0.0, 0.25, 0.5, 0.75]
    };

    // The card: one row for each color, five steps from dark to light.
    let rows = turns.len();
    let cell = min(c.width / 5.6, c.height / (rows + 0.6)) * input.size / 100;
    let pad = cell * 0.3;
    let cw = cell * 5 + pad * 2;
    let ch = cell * rows + pad * 2;
    let edge = min(c.width, c.height) * 0.03;
    if edge * 2 + cw > c.width || edge * 2 + ch > c.height { edge = 0.0; }
    let x = if input.place == "bl" || input.place == "tl" { edge } else { c.width - cw - edge };
    let y = if input.place == "tl" || input.place == "tr" { edge } else { c.height - ch - edge };

    if c.selection != () { select(#{ shape: "none" }); }
    if !c.whiteboard {
        add_layer(#{ name: if c.language == "id" { "Harmoni" } else { "Harmony" } });
    }
    rect(#{ x: x, y: y, w: cw, h: ch, radius: pad * 0.9, fill: "#FFFFFF" });
    let gap = cell * 0.06;
    for r in 0..rows {
        let h = k[0] + turns[r];
        let plain = hsv(h, k[1], k[2]);
        let steps = [mix(plain, "#0B1026", 0.6), mix(plain, "#0B1026", 0.3), plain, mix(plain, "#FFFFFF", 0.4), mix(plain, "#FFFFFF", 0.75)];
        for i in 0..5 {
            rect(#{
                x: x + pad + i * cell + gap, y: y + pad + r * cell + gap,
                w: cell - gap * 2, h: cell - gap * 2, radius: cell * 0.16, fill: steps[i]
            });
        }
    }
    if input.second {
        let i = if input.kind == "near" { 2 } else { 1 };
        set_color(#{ sub: hsv(k[0] + turns[i], k[1], k[2]) });
    }
}
