use eframe::egui;

struct CatApp;

impl eframe::App for CatApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui_extras::install_image_loaders(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let cat_img = egui::Image::new("file://assets/cats/orange/001.png")
                    .fit_to_exact_size(egui::vec2(200.0, 200.0));
                let resp = ui.add(cat_img);

                if resp.interact(egui::Sense::drag()).drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
            });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([200.0, 200.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top(), // 置顶写在这里
        ..Default::default()
    };
    eframe::run_native("小黑猫", native_options, Box::new(|_| Box::new(CatApp)))
}