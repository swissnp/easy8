#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod decoder;
mod easylive;
mod layouts;
mod policy;
mod p2pa;
mod sdk_lan;
mod sdk_p2p;
mod session;
mod settings;
mod vault;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Channel One")
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([800.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Channel One",
        options,
        Box::new(|cc| Ok(Box::new(app::ChannelOneApp::new(cc)))),
    )
}
