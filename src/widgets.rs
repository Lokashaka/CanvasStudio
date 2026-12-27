//! Tema, ikon vektor, slider batang, dan roda warna.
use eframe::egui::{self, *};

pub const ACCENT: Color32 = Color32::from_rgb(0x45, 0x38, 0xF5);
pub const ACCENT_HI: Color32 = Color32::from_rgb(0xA9, 0xA2, 0xFF);
pub const BASE: Color32 = Color32::from_gray(38); pub const RAIL: Color32 = Color32::from_gray(30); pub const FIELD: Color32 = Color32::from_gray(26); pub const LINE: Color32 = Color32::from_gray(54);
pub const TEXT: Color32 = Color32::from_gray(222); pub const DIM: Color32 = Color32::from_gray(158);

pub fn theme(ctx: &Context) {
    let mut f = FontDefinitions::default();
    for (name, file) in [("ui", "segoeui.ttf"), ("ui-bold", "seguisb.ttf")] { if let Ok(d) = std::fs::read(format!("C:\\Windows\\Fonts\\{file}")) { f.font_data.insert(name.into(), std::sync::Arc::new(FontData::from_owned(d))); } }
    if f.font_data.contains_key("ui") { f.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "ui".into()); }
    let mut bold = f.families[&FontFamily::Proportional].clone(); if f.font_data.contains_key("ui-bold") { bold.insert(0, "ui-bold".into()); } f.families.insert(FontFamily::Name("bold".into()), bold); ctx.set_fonts(f);
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals; *v = Visuals::dark(); v.panel_fill = BASE; v.window_fill = Color32::from_gray(44); v.extreme_bg_color = FIELD; v.faint_bg_color = Color32::from_gray(43); v.window_stroke = Stroke::new(1.0, Color32::from_gray(66)); v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT; v.selection.stroke = Stroke::new(1.0, Color32::WHITE); v.hyperlink_color = ACCENT_HI; v.window_corner_radius = CornerRadius::same(8); v.menu_corner_radius = CornerRadius::same(6);
        for (w, bg) in [(&mut v.widgets.inactive, 52), (&mut v.widgets.hovered, 64), (&mut v.widgets.active, 74), (&mut v.widgets.open, 60)] { w.bg_fill = Color32::from_gray(bg + 34); w.weak_bg_fill = Color32::from_gray(bg); w.corner_radius = CornerRadius::same(4); w.bg_stroke = Stroke::NONE; w.expansion = 0.0; }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE); v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        s.spacing.item_spacing = vec2(6.0, 5.0); s.spacing.button_padding = vec2(8.0, 3.0); s.spacing.interact_size.y = 22.0; s.interaction.tooltip_delay = 0.35;
        for (t, z) in [(TextStyle::Body, 13.0), (TextStyle::Button, 13.0), (TextStyle::Small, 11.0), (TextStyle::Heading, 16.0)] { s.text_styles.insert(t, FontId::proportional(z)); }
    });
}
pub fn bold(t: &str) -> RichText { RichText::new(t).family(FontFamily::Name("bold".into())).size(12.5) }

/// Ikon di kisi 24x24. M/L/C/Z absolut, `O x y r` lingkaran, `F` berarti isi bentuk terakhir.
fn icon_path(n: &str) -> &'static str {
    match n {
        "pen" => "M4 20 L6 14 L15 5 L19 9 L10 18 Z M6 14 L10 18 M13 7 L17 11", "brush" => "M20 4 L11 13 M20 4 C19 9 16 13 13 15 M11 13 C7 12 6 15 6 17 C6 19 4 20 3 20 C8 22 13 20 13 15 Z",
        "air" => "M9 9 L15 9 L16 21 L8 21 Z M10 9 L10 6 L14 6 L14 9 M6 6 L6 6.1 M4 4 L4 4.1 M4 8 L4 8.1 M2 6 L2 6.1", "eraser" => "M9 20 L4 15 L14 5 L20 11 L11 20 Z M9 10 L15 16 M11 20 L20 20",
        "blend" => "M12 3 C16 9 18 11 18 15 C18 19 15 21 12 21 C9 21 6 19 6 15 C6 11 8 9 12 3 Z M9 15 C9 17 10 18 12 18", "deco" => "M12 3 L14.5 9 L21 9.5 L16 14 L17.5 20.5 L12 17 L6.5 20.5 L8 14 L3 9.5 L9.5 9 Z",
        "fill" => "M5 12 L12 5 L19 12 L12 19 Z M5 12 L19 12 M9 2 L12 5 M20 15 C21.5 17.5 22 18 22 19 C22 20.5 21 21 20 21 C19 21 18 20.5 18 19 C18 18 18.5 17.5 20 15 Z", "grad" => "M4 5 L20 5 L20 19 L4 19 Z M8 5 L8 19 M11 5 L11 19 M13.5 5 L13.5 19 M15.5 5 L15.5 19 M17 5 L17 19 M18.5 5 L18.5 19",
        "select" => "M4 8 L4 4 L8 4 M11 4 L13 4 M16 4 L20 4 L20 8 M20 11 L20 13 M20 16 L20 20 L16 20 M13 20 L11 20 M8 20 L4 20 L4 16 M4 13 L4 11", "ellipse" => "O 12 12 8", "rect" => "M4 6 L20 6 L20 18 L4 18 Z", "line" => "M5 19 L19 5", "poly" => "M12 4 L20 10 L17 19 L7 19 L4 10 Z",
        "lasso" => "M8 17 C3 15 2 10 5 7 C9 3 18 3 21 8 C23 13 16 18 9 16 M8 17 O 7.5 17 1.8 M8 19 C8 21 6 22 5 22", "polylasso" => "M7 18 L3 9 L10 4 L21 8 L17 16 L9 14 Z O 7 18 1.6", "wand" => "M4 20 L14 10 M17 3 L17 7 M15 5 L19 5 M20 10 L20 13 M18.5 11.5 L21.5 11.5 M10 4 L10 6 M9 5 L11 5",
        "lassofill" => "M5 14 C2 9 6 4 12 4 C18 4 22 8 20 13 C18 18 9 20 5 14 Z M8 13 L13 7 M10 15 L17 7 M14 15 L18 10", "shape" => "M3 10 L13 10 L13 20 L3 20 Z O 15.5 8.5 5.5", "text" => "M5 7 L5 5 L19 5 L19 7 M12 5 L12 19 M9 19 L15 19",
        "move" => "M12 3 L12 21 M3 12 L21 12 M9.5 5.5 L12 3 L14.5 5.5 M9.5 18.5 L12 21 L14.5 18.5 M5.5 9.5 L3 12 L5.5 14.5 M18.5 9.5 L21 12 L18.5 14.5", "pick" => "M14 6 L18 10 M12 8 L16 12 L8 20 L4 20 L4 16 Z M15 9 L18 4 L20 6 Z",
        "hand" => "M7 13 L7 7 M10 11 L10 4.5 M13 11 L13 4.5 M16 12 L16 6.5 M7 13 L5 11 C4 10.5 3 11.5 3.5 12.5 L8 20 L16 20 C18 18 19 16 19 13 L19 9", "rotate" => "M19 12 C19 16 16 19 12 19 C8 19 5 16 5 12 C5 8 8 5 12 5 C14 5 16 6 17.5 7.5 M18 3.5 L18 8 L13.5 8", "zoom" => "O 10.5 10.5 6 M15 15 L20.5 20.5 M8 10.5 L13 10.5 M10.5 8 L10.5 13",
        "eye" => "M2.5 12 C6 6 18 6 21.5 12 C18 18 6 18 2.5 12 Z O 12 12 2.6", "eyeoff" => "M4 12 L20 12", "plus" => "M12 5 L12 19 M5 12 L19 12", "folder" => "M3 7 L3 19 L21 19 L21 8 L12 8 L10 5 L3 5 Z", "folderplus" => "M3 5 L10 5 L12 8 L21 8 L21 19 L3 19 Z M12 11 L12 16 M9.5 13.5 L14.5 13.5",
        "trash" => "M5 7 L19 7 M10 7 L10 4 L14 4 L14 7 M7 7 L8 20 L16 20 L17 7 M10.5 10.5 L10.5 16.5 M13.5 10.5 L13.5 16.5", "copy" => "M8 8 L20 8 L20 20 L8 20 Z M16 8 L16 4 L4 4 L4 16 L8 16", "merge" => "M12 4 L12 15 M8 11 L12 15 L16 11 M5 20 L19 20", "mask" => "M4 5 L20 5 L20 19 L4 19 Z O 12 12 4",
        "lock" => "M6 11 L18 11 L18 20 L6 20 Z M8.5 11 L8.5 8 C8.5 3 15.5 3 15.5 8 L15.5 11", "alpha" => "M4 4 L20 4 L20 20 L4 20 Z M12 4 L12 20 M4 12 L20 12 M4 8 L12 8 M8 4 L8 12 M12 16 L20 16 M16 12 L16 20", "clip" => "M7 4 L7 14 L17 14 M13.5 10.5 L17 14 L13.5 17.5 M4 20 L20 20", "ref" => "M12 3 L12 9 M7 9 L17 9 L16 15 L8 15 Z M12 15 L12 21", "draft" => "M4 18 C7 8 9 8 10 13 C11 18 13 17 14 12 C15 8 17 9 20 13",
        "tint" => "M12 4 L12 20 C7.5 20 4 16.5 4 12 C4 7.5 7.5 4 12 4 Z O 12 12 8", "undo" => "M9 5 L4 10 L9 15 M4 10 L14 10 C21 10 21 19 14 19 L10 19", "redo" => "M15 5 L20 10 L15 15 M20 10 L10 10 C3 10 3 19 10 19 L14 19", "swap" => "M5 9 L5 5 L9 5 M5 5 L19 19 M19 15 L19 19 L15 19", "flip" => "M12 3 L12 21 M9 7 L3 18 L9 18 Z M15 7 L21 18 L15 18 Z", "fit" => "M4 9 L4 4 L9 4 M15 4 L20 4 L20 9 M20 15 L20 20 L15 20 M9 20 L4 20 L4 15",
        "marker" => "M8 15 L15 4 L20 7 L13 18 Z M8 15 L7 19 L10 20 L13 18 M4 21 L20 21", "arrow" => "M5 19 L19 5 M10 5 L19 5 L19 14", "laser" => "M3 20 C8 19.5 10.5 17 12.5 12.5 O 15.5 8.5 4.8 O 15.5 8.5 1.4",
        "board" => "M3 5 L21 5 L21 16 L3 16 Z M12 16 L12 20 M8 21 L12 17.5 L16 21 M7 12 C9 7 11 7 12 10 C13 12 15 12 17 9", "mic" => "M9 6 C9 2.5 15 2.5 15 6 L15 11 C15 14.5 9 14.5 9 11 Z M6 11 C6 18 18 18 18 11 M12 16.5 L12 20.5 M9 20.5 L15 20.5", "micoff" => "M9 6 C9 2.5 15 2.5 15 6 L15 11 C15 14.5 9 14.5 9 11 Z M6 11 C6 18 18 18 18 11 M12 16.5 L12 20.5 M4 4 L20 20",
        "pause" => "M9 6 L9 18 M15 6 L15 18", "play" => "M8 5 L18 12 L8 19 Z", "full" => "M14 4 L20 4 L20 10 M20 4 L14 10 M10 20 L4 20 L4 14 M4 20 L10 14", "close" => "M6 6 L18 18 M18 6 L6 18", "save" => "M12 4 L12 15 M7.5 10.5 L12 15 L16.5 10.5 M4 16 L4 20 L20 20 L20 16", "left" => "M14 7 L9 12 L14 17", "gear" => "M4 7 L20 7 M4 12 L20 12 M4 17 L20 17 O 9 7 2 O 15 12 2 O 8 17 2",
        "plug" => "M9 3 L9 8 M15 3 L15 8 M6 8 L18 8 L18 12 C18 18 6 18 6 12 Z M12 16.5 L12 21", "down" => "M7 10 L12 15 L17 10", "right" => "M10 7 L15 12 L10 17", "reset" => "M5 12 C5 8 8 5 12 5 C16 5 19 8 19 12 C19 16 16 19 12 19 C9.5 19 7.5 18 6 16 M5 7 L5 12 L10 12", _ => "O 12 12 6",
    }
}
pub fn icon(p: &Painter, r: Rect, name: &str, c: Color32) {
    let s = r.width().min(r.height()) / 24.0; let o = r.center() - vec2(12.0, 12.0) * s; let st = Stroke::new((1.6 * s).max(1.15), c); let mut pts: Vec<Pos2> = vec![]; let d: String = icon_path(name).chars().flat_map(|c| [Some(c), c.is_ascii_alphabetic().then_some(' ')]).flatten().collect(); let mut it = d.split_ascii_whitespace(); let at = |x: f32, y: f32| o + vec2(x, y) * s;
    let flush = |pts: &mut Vec<Pos2>, close: bool| { let v = std::mem::take(pts); if v.len() == 2 && v[0].distance(v[1]) < 1.0 { p.circle_filled(v[0], st.width * 0.9, c); } else if v.len() > 1 { p.add(if close { Shape::closed_line(v, st) } else { Shape::line(v, st) }); } };
    while let Some(k) = it.next() { let mut n = || it.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0); match k {
        "M" => { let q = at(n(), n()); flush(&mut pts, false); pts.push(q); } "L" => { let q = at(n(), n()); pts.push(q); }
        "C" => { let a = *pts.last().unwrap(); let (b, c2, d) = (at(n(), n()), at(n(), n()), at(n(), n())); for i in 1..=8 { let t = i as f32 / 8.0; let u = 1.0 - t; pts.push((a.to_vec2() * u * u * u + b.to_vec2() * 3.0 * u * u * t + c2.to_vec2() * 3.0 * u * t * t + d.to_vec2() * t * t * t).to_pos2()); } }
        "Z" => flush(&mut pts, true), "O" => { flush(&mut pts, false); let q = at(n(), n()); p.circle_stroke(q, n() * s, st); } _ => {} } } flush(&mut pts, false);
}
pub fn icon_btn(ui: &mut Ui, name: &str, tip: &str, on: bool, enabled: bool, size: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), if enabled { Sense::click() } else { Sense::hover() }); let hov = resp.hovered() && enabled;
    if on { ui.painter().rect_filled(r, 5.0, ACCENT); } else if hov { ui.painter().rect_filled(r, 5.0, Color32::from_gray(62)); }
    icon(ui.painter(), r.shrink(size * 0.17), name, if !enabled { Color32::from_gray(88) } else if on { Color32::WHITE } else if hov { TEXT } else { Color32::from_gray(190) });
    resp.widget_info(|| WidgetInfo::selected(Role::Button, enabled, on, tip)); resp.on_hover_text(tip)
}
/// Slider batang ringkas: label di kiri, nilai di kanan. Klik ganda untuk mengetik angka.
pub fn bar(ui: &mut Ui, label: &str, v: &mut f32, lo: f32, hi: f32, log: bool, fmt: impl Fn(f32) -> String) -> Response {
    let id = ui.scope_id().with(("bar", label)); let (r, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click_and_drag());
    if ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        let w = ui.put(r, DragValue::new(v).range(lo..=hi).max_decimals(2)); let first = !ui.data(|d| d.get_temp::<bool>(id.with(1)).unwrap_or(false)); if first { w.request_focus(); ui.data_mut(|d| d.insert_temp(id.with(1), true)); }
        if !first && (w.lost_focus() || !w.has_focus()) { ui.data_mut(|d| { d.remove::<bool>(id); d.remove::<bool>(id.with(1)); }); } if w.changed() { resp.mark_changed(); } return resp;
    }
    let to = |v: f32| if log { ((v / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0) } else { ((v - lo) / (hi - lo)).clamp(0.0, 1.0) }; let from = |t: f32| if log { lo * (hi / lo).powf(t) } else { lo + (hi - lo) * t };
    if resp.double_clicked() { ui.data_mut(|d| d.insert_temp(id, true)); } else if resp.dragged() || resp.clicked() { if let Some(p) = resp.interact_pointer_pos() { let n = from(((p.x - r.left()) / r.width()).clamp(0.0, 1.0)); if n != *v { *v = n; resp.mark_changed(); } } }
    let p = ui.painter(); p.rect_filled(r, 4.0, FIELD); let mut f = r; f.set_width(r.width() * to(*v)); p.with_clip_rect(f.intersect(p.clip_rect())).rect_filled(r, 4.0, if resp.hovered() || resp.dragged() { Color32::from_rgb(84, 76, 190) } else { Color32::from_rgb(68, 62, 146) });
    let font = FontId::proportional(12.0); p.text(r.left_center() + vec2(7.0, 0.0), Align2::LEFT_CENTER, label, font.clone(), TEXT); p.text(r.right_center() - vec2(7.0, 0.0), Align2::RIGHT_CENTER, fmt(*v), font, Color32::WHITE);
    let cur = *v as f64; resp.widget_info(|| WidgetInfo::slider(true, cur, label)); resp
}
pub fn pct(v: f32) -> String { format!("{:.0}%", v * 100.0) }

/// Tombol pemilih warna. Warna di aplikasi ini sRGB, sedangkan versi f32 bawaan egui menganggapnya linear.
pub fn color_btn(ui: &mut Ui, c: &mut [f32; 3]) -> Response { let q = rgb32(*c); let mut v = [q.r(), q.g(), q.b()]; let r = ui.color_edit_button_srgb(&mut v); if r.changed() { *c = v.map(|x| x as f32 / 255.0); } r }
pub fn rgb32(c: [f32; 3]) -> Color32 { let f = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8; Color32::from_rgb(f(c[0]), f(c[1]), f(c[2])) }
pub fn hsv2rgb([h, s, v]: [f32; 3]) -> [f32; 3] { [5.0, 3.0, 1.0].map(|n| { let k = (n + h * 6.0) % 6.0; v - v * s * k.min(4.0 - k).clamp(0.0, 1.0) }) }
pub fn rgb2hsv(c: [f32; 3], keep_h: f32) -> [f32; 3] { let v = c[0].max(c[1]).max(c[2]); let d = v - c[0].min(c[1]).min(c[2]); if d < 1e-5 { return [keep_h, 0.0, v]; } let h = if v == c[0] { ((c[1] - c[2]) / d).rem_euclid(6.0) } else if v == c[1] { (c[2] - c[0]) / d + 2.0 } else { (c[0] - c[1]) / d + 4.0 }; [h / 6.0, d / v, v] }
pub fn wheel(ui: &mut Ui, hsv: &mut [f32; 3], size: f32) -> Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(size, size), Sense::click_and_drag()); let c = r.center(); let ro = size / 2.0 - 1.0; let ri = ro - size * 0.085; let q = Rect::from_center_size(c, Vec2::splat((ri - 5.0) * std::f32::consts::SQRT_2)); let tau = std::f32::consts::TAU; let id = resp.id;
    if let Some(p) = resp.interact_pointer_pos() { if resp.drag_started() || resp.is_pointer_button_down_on() && !ui.data(|d| d.get_temp::<bool>(id.with("on")).unwrap_or(false)) { ui.data_mut(|d| { d.insert_temp(id, (p - c).length() > ri - 3.0); d.insert_temp(id.with("on"), true); }); }
        if ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) { hsv[0] = ((p - c).angle() / tau).rem_euclid(1.0); } else { hsv[1] = ((p.x - q.left()) / q.width()).clamp(0.0, 1.0); hsv[2] = 1.0 - ((p.y - q.top()) / q.height()).clamp(0.0, 1.0); } resp.mark_changed(); }
    if !resp.is_pointer_button_down_on() && !resp.dragged() { ui.data_mut(|d| d.remove::<bool>(id.with("on"))); }
    let mut m = Mesh::default(); let n = 96; for i in 0..=n { let t = i as f32 / n as f32; let d = Vec2::angled(t * tau); let k = rgb32(hsv2rgb([t % 1.0, 1.0, 1.0])); m.colored_vertex(c + d * ri, k); m.colored_vertex(c + d * ro, k); if i > 0 { let b = i * 2; m.add_triangle(b - 2, b - 1, b); m.add_triangle(b - 1, b, b + 1); } }
    let g = 16u32; let base = m.vertices.len() as u32; for y in 0..=g { for x in 0..=g { let (s, v) = (x as f32 / g as f32, 1.0 - y as f32 / g as f32); m.colored_vertex(q.lerp_inside(vec2(s, 1.0 - v)), rgb32(hsv2rgb([hsv[0], s, v]))); } } for y in 0..g { for x in 0..g { let a = base + y * (g + 1) + x; m.add_triangle(a, a + 1, a + g + 1); m.add_triangle(a + 1, a + g + 1, a + g + 2); } }
    let p = ui.painter(); p.add(m); let dot = |at: Pos2, z: f32| { p.circle_stroke(at, z, Stroke::new(3.0, Color32::from_black_alpha(160))); p.circle_stroke(at, z, Stroke::new(1.6, Color32::WHITE)); }; dot(c + Vec2::angled(hsv[0] * tau) * (ri + ro) / 2.0, (ro - ri) / 2.0 - 0.5); dot(q.lerp_inside(vec2(hsv[1], 1.0 - hsv[2])), 5.0); resp
}
#[cfg(test)] mod tests { use super::*; #[test] fn hsv_bolak_balik() { for c in [[0.2, 0.5, 0.9], [1.0, 0.0, 0.0], [0.27, 0.22, 0.96], [0.4, 0.4, 0.4]] { let r = hsv2rgb(rgb2hsv(c, 0.0)); assert!((0..3).all(|i| (r[i] - c[i]).abs() < 1e-4), "{c:?} {r:?}"); } } }
