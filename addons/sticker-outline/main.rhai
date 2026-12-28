// A new layer below `under`, filled in the shape of `art` grown by `grow` pixels.
fn back(art, under, grow, soft, color, name) {
    let id = add_layer(#{ name: name });
    move_layer(#{ layer: id, to: under, place: "below" });
    select(#{ shape: "layer", layer: art, grow: grow, feather: soft });
    fill(#{ layer: id, color: color });
    select(#{ shape: "none" });
    id
}

fn sticker(input) {
    let c = canvas();
    let id = c.language == "id";
    if c.whiteboard {
        throw if id { "Garis stiker butuh layer, jadi tidak bisa dipakai di papan tulis." } else { "A sticker needs layers, so it does not work on the whiteboard." };
    }
    let art = c.layer;
    let kind = layers().filter(|l| l.id == art)[0].kind;
    if kind == "folder" {
        throw if id { "Pilih dulu satu layer, bukan folder." } else { "Choose a layer first, not a folder." };
    }
    if c.selection != () { select(#{ shape: "none" }); }
    let b = bounds(#{ layer: art });
    if b == () {
        throw if id { "Layer ini masih kosong. Pilih layer yang ada gambarnya." } else { "This layer is empty. Choose the layer with your drawing." };
    }
    if b[2] >= c.width && b[3] >= c.height {
        message(#{ text: if id { "Gambarnya memenuhi kanvas, jadi garis tepinya mungkin tidak terlihat." } else { "The drawing fills the whole canvas, so the outline may not show." } });
    }

    let out = back(art, art, input.width, 0, input.color, if id { "Garis stiker" } else { "Sticker outline" });
    let wide = input.width;
    if input.second {
        wide += max(2, input.width / 5);
        out = back(art, out, wide, 0, input.edge, if id { "Garis tipis" } else { "Thin line" });
    }
    if input.shadow {
        let drop = max(4, wide * 0.6);
        let s = back(art, out, wide, drop, "#000000", if id { "Bayangan" } else { "Shadow" });
        transform(#{ layer: s, move: [drop * 0.4, drop] });
        set_layer(#{ layer: s, opacity: 0.35 });
    }
    select_layer(#{ layer: art });
}
