#![forbid(unsafe_code)]

use eframe::egui;

#[derive(Default)]
struct StudioSpike {
    selected: String,
    property_text: String,
}

impl eframe::App for StudioSpike {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("toolbox")
            .default_width(190.0)
            .show(context, |ui| {
                ui.heading("Toolbox");
                ui.separator();
                if ui.button("＋ Button").clicked() {
                    self.selected = "Button".to_owned();
                    self.property_text = "Button".to_owned();
                }
                if ui.button("＋ Label").clicked() {
                    self.selected = "Label".to_owned();
                    self.property_text = "Label".to_owned();
                }
            });

        egui::SidePanel::right("properties")
            .default_width(230.0)
            .show(context, |ui| {
                ui.heading("Properties");
                ui.separator();
                if self.selected.is_empty() {
                    ui.label("Select an element on the design surface.");
                } else {
                    ui.label(format!("Selected: {}", self.selected));
                    ui.label("Text");
                    ui.text_edit_singleline(&mut self.property_text);
                }
            });

        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("Design Surface");
            ui.label("Prototype: click an element to select it.");
            ui.add_space(12.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_size(egui::vec2(360.0, 260.0));
                ui.vertical_centered(|ui| {
                    if ui.button("Preview Button").clicked() {
                        self.selected = "Button".to_owned();
                        self.property_text = "Preview Button".to_owned();
                    }
                    if ui.selectable_label(
                        self.selected == "Label",
                        "Preview Label",
                    ).clicked() {
                        self.selected = "Label".to_owned();
                        self.property_text = "Preview Label".to_owned();
                    }
                });
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Visual OS Studio — egui Spike",
        options,
        Box::new(|_creation_context| Ok(Box::<StudioSpike>::default())),
    )
}
