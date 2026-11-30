use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        transparent: true,
        decorations: false,
        initial_window_size: Some(egui::vec2(300.0, 300.0)),
        ..Default::default()
    };
    eframe::run_native("cat_pet", options, Box::new(|_cc| Box::new(CatApp::default())))
}

#[derive(Default)]
struct CatApp;

impl eframe::App for CatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                ui.label("🐱 我的桌面小猫");
            });
    }
}
