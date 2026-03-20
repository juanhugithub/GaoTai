mod app;
mod models;
mod storage;
mod ui;
mod xmind;

use app::GaoTaiApp;
use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if let Ok(yahei) = std::fs::read(r"C:\Windows\Fonts\msyh.ttc") {
        fonts
            .font_data
            .insert("microsoft_yahei".into(), FontData::from_owned(yahei).into());
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "microsoft_yahei".into());
        }
        if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
            family.insert(0, "microsoft_yahei".into());
        }
    }

    if let Ok(segoe) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe_ui".into(), FontData::from_owned(segoe).into());
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "segoe_ui".into());
        }
    }

    ctx.set_fonts(fonts);
}

fn install_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.indent = 18.0;
    style.visuals.window_corner_radius = 14.0.into();
    style.visuals.menu_corner_radius = 12.0.into();
    style.visuals.widgets.noninteractive.corner_radius = 10.0.into();
    style.visuals.widgets.inactive.corner_radius = 10.0.into();
    style.visuals.widgets.hovered.corner_radius = 10.0.into();
    style.visuals.widgets.active.corner_radius = 10.0.into();
    style.visuals.window_fill = egui::Color32::from_rgb(246, 247, 249);
    style.visuals.panel_fill = egui::Color32::from_rgb(246, 247, 249);
    ctx.set_style(style);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1520.0, 920.0])
            .with_min_inner_size([1280.0, 820.0]),
        ..Default::default()
    };

    eframe::run_native(
        "高台工作台",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            install_theme(&cc.egui_ctx);
            Ok(Box::new(GaoTaiApp::new(cc)))
        }),
    )
}
