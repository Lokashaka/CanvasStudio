// Returns the thin lines and the bold lines as two SVG paths.
fn squares(w, h, s, major) {
    let thin = "";
    let bold = "";
    for i in 1..(w / s).to_int() + 1 {
        let d = `M${i * s} 0V${h}`;
        if major > 0 && i % major == 0 { bold += d; } else { thin += d; }
    }
    for i in 1..(h / s).to_int() + 1 {
        let d = `M0 ${i * s}H${w}`;
        if major > 0 && i % major == 0 { bold += d; } else { thin += d; }
    }
    [thin, bold]
}

fn iso(w, h, s, major) {
    let thin = "";
    let bold = "";
    let rise = w * 0.57735027;
    let step = s * 1.15470054;
    for i in 1..(w / s).to_int() + 1 {
        thin += `M${i * s} 0V${h}`;
    }
    let k = -(rise / step).to_int() - 1;
    while k * step < h + rise {
        let y = k * step;
        let d = `M0 ${y}L${w} ${y + rise}M0 ${y}L${w} ${y - rise}`;
        if major > 0 && k % major == 0 { bold += d; } else { thin += d; }
        k += 1;
    }
    [thin, bold]
}

fn hexagons(w, h, s) {
    let r = s / 1.7320508;
    let d = "";
    for row in 0..(h / (r * 1.5)).to_int() + 2 {
        let y = row * r * 1.5;
        let x = if row % 2 == 0 { 0.0 } else { -s / 2 };
        d += `M${x} ${y}`;
        while x < w {
            d += `l${s / 2} ${-r / 2}l${s / 2} ${r / 2}v${r}m0 ${-r}`;
            x += s;
        }
    }
    d
}

fn paper(input) {
    let c = canvas();
    let w = c.width * 1.0;
    let h = c.height * 1.0;
    let s = w / input.cells;
    if s < input.width * 2 {
        throw if c.language == "id" { "Kotaknya terlalu rapat. Kurangi jumlahnya atau tipiskan garisnya." } else { "The cells are too small. Use fewer cells or a thinner line." };
    }
    let thin = "";
    let bold = "";
    let extra = "";

    switch input.kind {
        "square" => {
            let p = squares(w, h, s, input.major);
            thin = p[0];
            bold = p[1];
        }
        "iso" => {
            let p = iso(w, h, s, input.major);
            thin = p[0];
            bold = p[1];
        }
        "hex" => { thin = hexagons(w, h, s); }
        "dots" => {
            // A dash of length 0 with round ends is a dot, so one line makes a whole row.
            for i in 0..(h / s).to_int() + 1 {
                extra += `M${s / 2} ${(i + 0.5) * s}H${w}`;
            }
            extra = `<path d="${extra}" stroke-width="${input.width * 2.5}" stroke-linecap="round" stroke-dasharray="0 ${s}"/>`;
        }
        "lines" => {
            for i in 2..(h / s).to_int() + 1 {
                thin += `M0 ${i * s}H${w}`;
            }
            extra = `<path d="M${s * 3} 0V${h}" stroke="#E98A9A" stroke-width="${input.width * 1.5}"/>`;
        }
        _ => {
            // Five lines, then room for notes above and below.
            let gap = min(s / 2, h / 15);
            let y = gap * 4;
            while y + gap * 4 < h - gap * 2 {
                for i in 0..5 {
                    thin += `M${s} ${y + i * gap}H${w - s}`;
                }
                bold += `M${s} ${y}V${y + gap * 4}M${w - s} ${y}V${y + gap * 4}`;
                y += gap * 10;
            }
        }
    }

    let sheet = if input.back { `<rect width="${w}" height="${h}" fill="${input.paper}"/>` } else { "" };
    svg(#{
        name: if c.language == "id" { "Kisi" } else { "Grid" },
        code: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">${sheet}<g fill="none" stroke="${input.color}"><path d="${thin}" stroke-width="${input.width}"/><path d="${bold}" stroke-width="${input.width * 2}"/>${extra}</g></svg>`
    });
}
