fn focus(input) {
    let c = canvas();
    let cx = c.width / 2.0;
    let cy = c.height / 2.0;
    if c.selection != () {
        let s = c.selection;
        cx = s[0] + s[2] / 2.0;
        cy = s[1] + s[3] / 2.0;
        select(#{ shape: "none" });
    }
    let far = c.width + c.height;
    let inner = min(c.width, c.height) * input.inner / 200.0;

    if !c.whiteboard {
        add_layer(#{ name: if c.language == "id" { "Garis fokus" } else { "Focus lines" } });
    }
    for i in 0..input.count {
        let a = (i + rand(-0.4, 0.4)) * 2 * PI() / input.count;
        let r = inner * rand(0.9, 1.6);
        // A thin wedge: a point near the centre, wide at the edge.
        let half = PI() / input.count * input.width / 100.0 * rand(0.4, 1.4);
        polygon(#{
            points: [
                [cx + cos(a) * r, cy + sin(a) * r],
                [cx + cos(a - half) * far, cy + sin(a - half) * far],
                [cx + cos(a + half) * far, cy + sin(a + half) * far]
            ],
            fill: input.color
        });
    }
}

fn speed(input) {
    let c = canvas();
    let a = input.angle * PI() / 180;
    let dx = cos(a);
    let dy = sin(a);
    let far = c.width + c.height;

    if !c.whiteboard {
        add_layer(#{ name: if c.language == "id" { "Garis kecepatan" } else { "Speed lines" } });
    }
    for i in 0..input.count {
        let off = rand(-0.5, 0.5) * far;
        let from = rand(-0.6, 0.1) * far;
        let to = from + rand(0.3, 0.9) * far;
        let half = c.height * input.width / 8000.0 * rand(0.2, 1.0);
        let x = c.width / 2.0 - dy * off;
        let y = c.height / 2.0 + dx * off;
        polygon(#{
            points: [
                [x + dx * from - dy * half, y + dy * from + dx * half],
                [x + dx * from + dy * half, y + dy * from - dx * half],
                [x + dx * to, y + dy * to]
            ],
            fill: input.color
        });
    }
}
