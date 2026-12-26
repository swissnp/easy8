#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod decoder;
mod demo;
mod diag;
mod easylive;
mod i18n;
mod layouts;
mod p2pa;
mod policy;
mod recorder;
mod sdk_lan;
mod sdk_p2p;
mod session;
mod settings;
mod vault;

use eframe::egui;

fn main() -> eframe::Result<()> {
    if !demo::enabled() {
        decoder::preload_video();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(if demo::enabled() {
                "Channel One · Rust preview · Simulated cameras"
            } else {
                "Channel One"
            })
            .with_inner_size([1280.0, 780.0])
            .with_min_inner_size([860.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Channel One",
        options,
        Box::new(|cc| Ok(Box::new(app::ChannelOneApp::new(cc)))),
    )
}
