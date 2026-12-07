#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod app;
mod model;
mod network;
mod ocr;
mod site;
mod vpn_auth;

use app::XkApp;

fn main() -> eframe::Result<()> {
    if std::env::args().any(|arg| arg == "--vpn-auth-helper") {
        vpn_auth::run_helper();
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(format!(
                "金智教务抢课工具 v{}（Rust） By Msz / RealHowever",
                env!("CARGO_PKG_VERSION")
            ))
            .with_inner_size([1_380.0, 820.0])
            .with_min_inner_size([980.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "金智教务抢课工具（Rust） By Msz / RealHowever",
        options,
        Box::new(|cc| Ok(Box::new(XkApp::new(cc)))),
    )
}
