#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments)]
mod addon; mod api; mod app; mod brush; mod engine; mod files; mod formats; mod gl; mod io; mod lang; mod logo; mod papan; mod pen; mod pixels; mod raster; mod rekam; mod sambung; mod shaders; mod skrip; mod textures; mod ui; mod widgets;
#[cfg(feature = "selftest")] mod selftest;
use eframe::egui;

fn main() {
    lang::set(files::load_prefs().lang);
    let icon = egui::IconData { rgba: logo::icon(64), width: 64, height: 64 };
    let opt = eframe::NativeOptions { viewport: egui::ViewportBuilder::default().with_title("CanvasStudio").with_app_id("CanvasStudio").with_inner_size([1400.0, 860.0]).with_min_inner_size([820.0, 560.0]).with_maximized(!cfg!(feature = "selftest")).with_icon(icon), ..Default::default() };
    if let Err(e) = eframe::run_native("CanvasStudio", opt, Box::new(|cc| Ok(Box::new(app::App::new(cc)?)))) {
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title("CanvasStudio").set_description(lang::tf("Aplikasi tidak bisa dibuka.\n\n{0}\n\nCoba perbarui driver kartu grafis.", &[&e])).show();
    }
}
