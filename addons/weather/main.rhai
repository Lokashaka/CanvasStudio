fn one_of(list) { list[rand(0, list.len()).to_int()] }

// One piece around 0, 0 about 1 unit large.
fn piece(kind, color) {
    switch kind {
        "petals" => `<path fill="${color}" d="M0 -0.5C0.42 -0.3 0.4 0.25 0.08 0.5L0 0.38L-0.08 0.5C-0.4 0.25 -0.42 -0.3 0 -0.5Z"/>`,
        "leaves" => `<path fill="${color}" d="M0 -0.6C0.36 -0.3 0.36 0.15 0.03 0.45L0.03 0.7H-0.03L-0.03 0.45C-0.36 0.15 -0.36 -0.3 0 -0.6Z"/><path d="M0 -0.4V0.45M0 -0.05L0.17 -0.2M0 -0.05L-0.17 -0.2M0 0.2L0.17 0.05M0 0.2L-0.17 0.05" stroke="#5A2A12" stroke-opacity="0.45" stroke-width="0.035" fill="none"/>`,
        _ => ""
    }
}

fn weather(input) {
    let c = canvas();
    let w = c.width * 1.0;
    let h = c.height * 1.0;
    let unit = min(w, h) * input.size / 100.0;
    let lean = input.wind * PI() / 180;
    let colors = switch input.kind {
        "petals" => ["#FFC4D4", "#FFAFC5", "#FFE1E8", "#F792B0"],
        "leaves" => ["#D9541E", "#E88A1A", "#B5341A", "#F2B632"],
        _ => ["#FFFFFF"]
    };
    let body = "";
    // Rain needs many more drops to look like rain.
    let count = input.amount * if input.kind == "rain" { 3 } else { 1 };

    for i in 0..count {
        // Far pieces come first, so the near ones are drawn over them.
        let near = i * 1.0 / count;
        near = near * near * near;
        let x = rand(-0.05, 1.05) * w;
        let y = rand(-0.05, 1.05) * h;
        if input.clear {
            let dx = x / w - 0.5;
            let dy = y / h - 0.5;
            if dx * dx + dy * dy < 0.09 { continue; }
        }
        let fade = 0.45 + near * 0.5;
        switch input.kind {
            "rain" => {
                let long = unit * (0.05 + near * 0.13) * rand(0.7, 1.2);
                let thick = unit * (0.0013 + near * 0.0032);
                body += `<path d="M${x} ${y}l${sin(lean) * long} ${cos(lean) * long}" stroke="#DCEBFA" stroke-opacity="${fade * 0.8}" stroke-width="${thick}"/>`;
            }
            "snow" => {
                let r = unit * (0.003 + near * 0.016) * rand(0.7, 1.3);
                body += `<circle cx="${x}" cy="${y}" r="${r}" fill="#FFFFFF" fill-opacity="${1.0 - near * 0.35}"/>`;
            }
            "fireflies" => {
                let r = unit * (0.012 + near * 0.035) * rand(0.7, 1.3);
                body += `<circle cx="${x}" cy="${y}" r="${r}" fill="url(#g)" fill-opacity="${fade}"/><circle cx="${x}" cy="${y}" r="${r * 0.16}" fill="#FFFCE0"/>`;
            }
            _ => {
                let s = unit * (0.016 + near * 0.05) * rand(0.8, 1.2);
                // Turning a flat piece in the air makes it look thinner.
                let turn = rand(0, 359) + input.wind;
                body += `<g transform="translate(${x} ${y}) rotate(${turn}) scale(${s * rand(0.45, 1.0)} ${s})" opacity="${0.7 + near * 0.3}">${piece(input.kind, one_of(colors))}</g>`;
            }
        }
        if i % 100 == 0 { progress(#{ value: i * 0.9 / count }); }
    }
    if body == "" { return; }

    let glow = if input.kind == "fireflies" { `<defs><radialGradient id="g"><stop offset="0" stop-color="#FFF3A0" stop-opacity="0.95"/><stop offset="0.35" stop-color="#FFD84A" stop-opacity="0.4"/><stop offset="1" stop-color="#FFC21A" stop-opacity="0"/></radialGradient></defs>` } else { "" };
    let id = c.language == "id";
    svg(#{
        name: switch input.kind {
            "rain" => if id { "Hujan" } else { "Rain" },
            "snow" => if id { "Salju" } else { "Snow" },
            "petals" => if id { "Kelopak" } else { "Petals" },
            "leaves" => if id { "Daun gugur" } else { "Leaves" },
            _ => if id { "Kunang-kunang" } else { "Fireflies" }
        },
        code: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">${glow}<g fill="none" stroke-linecap="round">${body}</g></svg>`
    });
}
