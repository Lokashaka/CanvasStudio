// Straight lines from one vanishing point in every direction.
fn rays(x, y, count, far, color) {
    let d = "";
    for i in 0..count {
        let a = 2 * PI() * (i + 0.5) / count;
        let dx = cos(a);
        let dy = sin(a);
        d += `M${x + dx * 6} ${y + dy * 6}L${x + dx * far} ${y + dy * far}`;
    }
    `<path d="${d}" stroke="${color}"/>`
}

fn dot(x, y, r, color) {
    `<circle cx="${x}" cy="${y}" r="${r}" fill="${color}" stroke="none"/>`
}

fn grid(input) {
    let c = canvas();
    let w = c.width * 1.0;
    let h = c.height * 1.0;
    let far = (w + h) * 4;
    let hy = h * (100 - input.horizon) / 100.0;
    let mid = w * (50 + input.shift) / 100.0;
    let n = input.lines;
    let ink = ["#E5484D", "#2F6BFF", "#1B9E5A"];
    if !input.colors {
        ink = ["#2F6BFF", "#2F6BFF", "#2F6BFF"];
    }

    let points = switch input.points {
        "one" => [[mid, hy]],
        "two" => [[mid - w * 0.75, hy], [mid + w * 0.75, hy]],
        // The third point sits far above or below the picture.
        "up" => [[mid - w * 0.75, hy], [mid + w * 0.75, hy], [mid, hy - h * 1.6]],
        _ => [[mid - w * 0.75, hy], [mid + w * 0.75, hy], [mid, hy + h * 1.6]]
    };

    let body = "";
    for i in 0..points.len() {
        let p = points[i];
        // Points outside the picture need more lines to fill it equally.
        let k = if input.points == "one" { n } else if i == 2 { n * 4 } else { n * 2 };
        body += rays(p[0], p[1], k, far, ink[i]);
    }
    if input.points == "two" {
        let step = w / 12;
        let d = "";
        for i in 0..13 {
            d += `M${i * step} 0V${h}`;
        }
        body += `<path d="${d}" stroke="${ink[2]}"/>`;
    }
    let bold = input.width * 2.5;
    body += `<path d="M0 ${hy}H${w}" stroke="#111111" stroke-width="${bold}"/>`;
    for i in 0..points.len() {
        body += dot(points[i][0], points[i][1], bold * 2.5, ink[i]);
    }

    svg(#{
        name: if c.language == "id" { "Perspektif" } else { "Perspective" },
        code: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"><g fill="none" stroke-width="${input.width}">${body}</g></svg>`
    });
    if !c.whiteboard {
        set_layer(#{ draft: true, opacity: 0.55 });
    }
}
