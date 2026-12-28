fn strip(input) {
    let colors = palette(#{ count: input.count });
    if colors.is_empty() {
        throw "The picture is still empty.";
    }

    let c = canvas();
    if c.selection != () {
        select(#{ shape: "none" });
    }
    let size = min(c.width, c.height) * 0.09;
    let gap = size * 0.2;
    let total = colors.len() * (size + gap) - gap;
    let x = (c.width - total) / 2.0;
    let y = if input.place == "top" { gap * 2 } else { c.height - size - gap * 2 };

    if !c.whiteboard {
        add_layer(#{ name: if c.language == "id" { "Palet" } else { "Palette" } });
    }
    let step = size + gap;
    for i in 0..colors.len() {
        rect(#{ x: x + i * step, y: y, w: size, h: size, radius: size * 0.18, fill: colors[i] });
    }
    if input.codes {
        // Text goes on its own layers, so it comes after every swatch.
        let ty = if input.place == "top" { y + size + gap * 0.4 } else { y - gap * 1.4 };
        for i in 0..colors.len() {
            text(#{ text: colors[i], x: x + i * step, y: ty, size: max(size * 0.2, 4.0), color: colors[i] });
        }
    }
}
