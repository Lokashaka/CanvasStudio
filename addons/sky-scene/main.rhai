fn page_of(w, h, body) {
    `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">${body}</svg>`
}

// A puffy cloud with a flat bottom, about `s` wide around x, y.
fn cloud(x, y, s) {
    let d = `<rect x="${x - s * 0.5}" y="${y - s * 0.09}" width="${s}" height="${s * 0.1}" rx="${s * 0.05}"/>`;
    let n = rand(4, 7).to_int();
    for i in 0..n {
        let u = (i + 0.5) / n;
        let r = s * (0.07 + 0.13 * sin(u * PI())) * rand(0.8, 1.15);
        d += `<circle cx="${x + (u - 0.5) * s * 0.8}" cy="${y - r * 0.75}" r="${r}"/>`;
    }
    d
}

// One row of hills: a few waves added together, closed at the bottom of the page.
fn hill(w, h, base, tall) {
    let a = rand(0.0, 6.2);
    let b = rand(0.0, 6.2);
    let e = rand(0.0, 6.2);
    let k = rand(0.8, 1.5);
    let d = `M0 ${h}`;
    for i in 0..121 {
        let t = i / 120.0 * 2 * PI();
        let v = sin(t * k + a) * 0.55 + sin(t * k * 2.3 + b) * 0.3 + sin(t * k * 5.1 + e) * 0.1;
        d += `L${w * i / 120.0} ${base - v * tall}`;
    }
    d + `L${w} ${h}Z`
}

fn sky(input) {
    let c = canvas();
    let id = c.language == "id";
    let w = c.width * 1.0;
    let h = c.height * 1.0;
    let short = min(w, h);
    // Sky from top to horizon, far and near hills, clouds, and the light.
    let look = switch input.time {
        "morning" => #{ sky: ["#7FB9DC", "#BFDDE4", "#FCE7CF"], far: "#C9D3D6", near: "#2F5A5C", cloud: "#FFFFFF", light: "#FFF4D6", glow: "#FFE3AE", at: 0.52 },
        "day" => #{ sky: ["#2C84D2", "#6DB6EA", "#CFEBF7"], far: "#A9CFE0", near: "#23684A", cloud: "#FFFFFF", light: "#FFFBE6", glow: "#FFF6C8", at: 0.2 },
        "night" => #{ sky: ["#050B1E", "#0F2247", "#2C4A78"], far: "#2A4470", near: "#050A18", cloud: "#5E7BA8", light: "#F6F1DC", glow: "#A9C4F0", at: 0.24 },
        _ => #{ sky: ["#24406E", "#E0705A", "#FFCF87"], far: "#E08A66", near: "#2A1B2E", cloud: "#FFD9B0", light: "#FFF3CF", glow: "#FFC56B", at: 0.5 }
    };
    let horizon = h * 0.68;
    let sx = w * rand(0.25, 0.75);
    let sy = h * look.at;

    // Sky, stars, and the sun or moon.
    let body = `<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${look.sky[0]}"/><stop offset="0.42" stop-color="${look.sky[1]}"/><stop offset="0.72" stop-color="${look.sky[2]}"/></linearGradient><radialGradient id="g"><stop offset="0" stop-color="${look.glow}" stop-opacity="0.85"/><stop offset="1" stop-color="${look.glow}" stop-opacity="0"/></radialGradient></defs><rect width="${w}" height="${h}" fill="url(#s)"/>`;
    if input.time == "night" {
        for i in 0..260 {
            let r = short * rand(0.0006, 0.0022);
            body += `<circle cx="${rand(0.0, 1.0) * w}" cy="${rand(0.0, 1.0) * horizon}" r="${r}" fill="#FFFFFF" fill-opacity="${rand(0.35, 1.0)}"/>`;
        }
    }
    if input.sun {
        let r = short * if input.time == "night" { 0.05 } else { 0.065 };
        body += `<circle cx="${sx}" cy="${sy}" r="${r * 6}" fill="url(#g)"/><circle cx="${sx}" cy="${sy}" r="${r}" fill="${look.light}"/>`;
    }

    let folder = 0;
    if !c.whiteboard {
        if c.selection != () { select(#{ shape: "none" }); }
        let bottom = layers().filter(|l| l.parent == ())[0].id;
        folder = add_folder(#{ name: if id { "Langit dan bukit" } else { "Sky and hills" } });
        if input.behind {
            move_layer(#{ layer: folder, to: bottom, place: "below" });
            select_layer(#{ layer: folder });
        }
    }
    svg(#{ name: if id { "Langit" } else { "Sky" }, code: page_of(w, h, body) });

    if input.clouds > 0 {
        body = "";
        for i in 0..input.clouds {
            // Higher clouds are closer, so they are larger.
            let v = rand(0.08, 0.6);
            let s = w * (0.34 - v * 0.38) * rand(0.7, 1.2);
            body += `<g opacity="${rand(0.45, 0.85)}">${cloud(rand(0.0, 1.0) * w, v * h, s)}</g>`;
        }
        svg(#{ name: if id { "Awan" } else { "Clouds" }, code: page_of(w, h, `<g fill="${look.cloud}">${body}</g>`) });
    }

    if input.hills > 0 {
        body = "";
        for i in 0..input.hills {
            let u = if input.hills == 1 { 1.0 } else { i * 1.0 / (input.hills - 1) };
            let base = horizon + (h * 0.94 - horizon) * u;
            let tall = h * input.peaks / 100 * (0.32 - u * 0.17);
            body += `<path d="${hill(w, h, base, tall)}" fill="${mix(look.far, look.near, u)}"/>`;
        }
        svg(#{ name: if id { "Bukit" } else { "Hills" }, code: page_of(w, h, body) });
    }
    if input.behind && !c.whiteboard {
        select_layer(#{ layer: c.layer });
    }
}
