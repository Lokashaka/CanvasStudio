fn panels(input) {
    let c = canvas();
    let w = c.width - input.margin * 2;
    let h = c.height - input.margin * 2;
    let ph = (h - input.gap * (input.rows - 1)) * 1.0 / input.rows;
    if ph < 10 || w - input.gap * (input.cols - 1) < input.cols * 10 {
        throw "The panels do not fit. Use a smaller margin or gutter.";
    }

    if !c.whiteboard {
        add_layer(#{ name: if c.language == "id" { "Panel" } else { "Panels" } });
    }
    for r in 0..input.rows {
        // Every row shares its width between the columns.
        let parts = [];
        let sum = 0.0;
        for i in 0..input.cols {
            let p = if input.varied { rand(0.7, 1.5) } else { 1.0 };
            parts.push(p);
            sum += p;
        }
        let room = w - input.gap * (input.cols - 1);
        let x = input.margin * 1.0;
        let y = input.margin + r * (ph + input.gap);
        for p in parts {
            let pw = room * p / sum;
            rect(#{ x: x, y: y, w: pw, h: ph, line: input.color, width: input.border });
            x += pw + input.gap;
        }
    }
}
