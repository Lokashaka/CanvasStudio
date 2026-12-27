fn strip(input) {
    let colors = palette(#{ count: input.count });
    if colors.is_empty() {
        throw "The picture is still empty.";
    }

    let c = canvas();
    let size = min(c.width, c.height) * 0.09;
    let gap = size * 0.2;
    let total = colors.len() * (size + gap) - gap;
    let x = (c.width - total) / 2.0;
    let y = if input.place == "top" { gap * 2 } else { c.height - size - gap * 2 };

    if !c.whiteboard {
        add_layer(#{ name: if c.language == "id" { "Palet" } else { "Palette" } });
    }
    for color in colors {
        rect(#{ x: x, y: y, w: size, h: size, radius: size * 0.18, fill: color });
        if input.codes {
            let ty = if input.place == "top" { y + size + gap * 0.4 } else { y - gap * 1.4 };
            text(#{ text: color, x: x, y: ty, size: size * 0.2, color: color });
        }
        x += size + gap;
    }
}
