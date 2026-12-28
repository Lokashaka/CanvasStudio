// All lines are made in a box of w by h that starts at 0, 0.
fn cross_at(w, h, k) {
    `M${w * k} 0V${h}M${w * (1 - k)} 0V${h}M0 ${h * k}H${w}M0 ${h * (1 - k)}H${w}`
}

// Quarter circles inside squares that shrink by the golden ratio, stretched to the box.
fn spiral(w, h) {
    let phi = 1.6180339887;
    let x = 0.0;
    let y = 0.0;
    let a = phi;
    let b = 1.0;
    let kx = w / phi;
    let ky = h;
    let boxes = "";
    let curve = `M0 ${h}`;
    for i in 0..9 {
        let s = min(a, b);
        let rx = s * kx;
        let ry = s * ky;
        let sx = x;
        let sy = y;
        let ex = 0.0;
        let ey = 0.0;
        switch i % 4 {
            0 => { ex = x + s; ey = y; x += s; a -= s; }
            1 => { sx = x + a - s; ex = x + s; ey = y + s; y += s; b -= s; }
            2 => { sx = x + a - s; ex = sx; ey = y + s; a -= s; }
            _ => { sy = y + b - s; ex = x; ey = sy; b -= s; }
        }
        boxes += `M${sx * kx} ${sy * ky}h${rx}v${ry}h${-rx}z`;
        curve += `A${rx} ${ry} 0 0 1 ${ex * kx} ${ey * ky}`;
    }
    [boxes, curve]
}

fn guide(input) {
    let c = canvas();
    let area = if c.selection == () { [0, 0, c.width, c.height] } else { c.selection };
    let w = area[2] * 1.0;
    let h = area[3] * 1.0;
    let thin = "";
    let main = "";

    switch input.kind {
        "thirds" => { main = cross_at(w, h, 1.0 / 3); }
        "golden" => { main = cross_at(w, h, 0.381966); }
        "spiral" => {
            let s = spiral(w, h);
            thin = s[0];
            main = s[1];
        }
        "diagonal" => {
            main = `M0 0L${w} ${h}M${w} 0L0 ${h}`;
            thin = `M${w / 2} 0L${w} ${h / 2}L${w / 2} ${h}L0 ${h / 2}ZM0 0L${w / 2} ${h}L${w} 0M0 ${h}L${w / 2} 0L${w} ${h}`;
        }
        "triangle" => {
            // The foot of a right angle from each free corner to the diagonal.
            let t = h * h / (w * w + h * h);
            main = `M0 ${h}L${w} 0M0 0L${w * t} ${h * (1 - t)}M${w} ${h}L${w * (1 - t)} ${h * t}`;
        }
        _ => {
            main = `M${w / 2} 0V${h}M0 ${h / 2}H${w}`;
            thin = `M${w / 4} ${h / 4}h${w / 2}v${h / 2}h${-w / 2}z`;
        }
    }

    let sx = if input.fliph { -1 } else { 1 };
    let sy = if input.flipv { -1 } else { 1 };
    let ox = area[0] + if input.fliph { w } else { 0.0 };
    let oy = area[1] + if input.flipv { h } else { 0.0 };
    svg(#{
        name: if c.language == "id" { "Komposisi" } else { "Composition" },
        code: `<svg xmlns="http://www.w3.org/2000/svg" width="${c.width}" height="${c.height}"><g transform="translate(${ox} ${oy}) scale(${sx} ${sy})" fill="none" stroke="${input.color}"><path d="${thin}" stroke-width="${input.width * 0.5}" opacity="0.7"/><path d="${main}" stroke-width="${input.width}"/></g></svg>`
    });
    if !c.whiteboard {
        set_layer(#{ draft: true, opacity: 0.85 });
    }
}
