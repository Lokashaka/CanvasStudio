// One flat color over the picture.
fn wash(name, mode, color, opacity) {
    add_layer(#{ name: name, mode: mode, opacity: opacity });
    fill(#{ color: color });
}

fn mood(input) {
    let c = canvas();
    let id = c.language == "id";
    if c.whiteboard {
        throw if id { "Suasana cahaya butuh layer, jadi tidak bisa dipakai di papan tulis." } else { "Mood light needs layers, so it does not work on the whiteboard." };
    }
    let area = if c.selection == () { [0, 0, c.width, c.height] } else { c.selection };
    let k = input.strength / 100.0;
    let shade = if id { "Bayangan" } else { "Shadows" };
    let light = if id { "Cahaya" } else { "Light" };
    let tint = if id { "Warna" } else { "Tint" };

    // The folder goes above everything else, wherever the active layer is.
    let top = layers().filter(|l| l.parent == ()).pop().id;
    let folder = add_folder(#{ name: if id { "Suasana" } else { "Mood" }, mode: "through" });
    move_layer(#{ layer: folder, to: top, place: "above" });
    select_layer(#{ layer: folder });

    let x = area[0] * 1.0;
    let y = area[1] * 1.0;
    let w = area[2] * 1.0;
    let h = area[3] * 1.0;
    // The color of the dark edges belongs to the mood too.
    let dark = switch input.kind { "gold" => "#5A2410", "film" => "#3A2C24", "moon" => "#050A1C", "cold" => "#1C3350", _ => "#0A0A12" };
    switch input.kind {
        "gold" => {
            wash(tint, "color", "#FF8A2B", 0.55 * k);
            wash(shade, "soft-light", "#FFB765", 0.7 * k);
            // Lifts the browns to orange.
            wash(light, "screen", "#8A3F08", 0.6 * k);
            add_layer(#{ name: light, mode: "screen", opacity: 0.55 * k });
            gradient(#{ from: [x + w * 0.85, y], to: [x + w * 0.2, y + h * 0.9], colors: ["#FFA94A", "transparent"], radial: true });
        }
        "cold" => {
            wash(tint, "soft-light", "#2F8FE0", 0.8 * k);
            add_layer(#{ name: light, mode: "screen", opacity: 0.45 * k });
            gradient(#{ from: [x, y], to: [x, y + h], colors: ["#BFE3F5", "transparent"] });
        }
        "moon" => {
            wash(tint, "saturation", "#808080", 0.55 * k);
            wash(shade, "multiply", "#35539B", 0.92 * k);
            add_layer(#{ name: light, mode: "screen", opacity: 0.55 * k });
            gradient(#{ from: [x + w * 0.75, y + h * 0.1], to: [x + w * 0.25, y + h * 0.8], colors: ["#7FA8E8", "transparent"], radial: true });
        }
        "film" => {
            wash(tint, "color", "#C79A5B", 0.38 * k);
            wash(shade, "lighten", "#2B3A4A", 0.85 * k);
            wash(light, "soft-light", "#F2C27A", 0.55 * k);
        }
        _ => {
            wash(tint, "saturation", "#808080", 1.0);
            add_layer(#{ name: light, mode: "overlay", opacity: 0.6 * k });
            gradient(#{ from: [x, y], to: [x, y + h], colors: ["#C8C8C8", "#3A3A3A"] });
        }
    }
    if input.edges > 0 {
        // White does nothing in multiply, so only the edges get darker.
        add_layer(#{ name: if id { "Tepi gelap" } else { "Dark edges" }, mode: "multiply", opacity: input.edges / 100.0 });
        let r = sqrt(w * w + h * h) / 2;
        gradient(#{ from: [x + w / 2, y + h / 2], to: [x + w / 2 + r, y + h / 2], colors: ["#FFFFFF", dark], radial: true });
    }
    select_layer(#{ layer: c.layer });
}
