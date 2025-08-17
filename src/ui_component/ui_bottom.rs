use crate::{ui_component::ebutton::ui_button_show, MyApp};

pub struct MyBottom {
    pub id_item: usize,
    pub show_all: bool,      // Optional field to show/hide all logs
}

impl Default for MyBottom {
    fn default() -> Self {
        Self {
            id_item: 0,
            show_all: false,                     // Default to showing all logs
        }
    }
}

impl MyApp {
    pub fn panel_bottom(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("Bottom").show_inside(ui, |ui| {
            //single line log
            ui.horizontal(|ui| {
                if ui.button("more..").clicked() {
                    self.bottom.show_all = !self.bottom.show_all; // Toggle log visibility
                }
                if let Some(log) = self.log.last() {
                    ui.label(log);
                }

            });

            //multi line log
            if self.bottom.show_all {
                egui::Window::new("Logs").show(ctx, |ui| {
                    if ui.button("[X]").clicked() {
                        self.bottom.show_all = false; // Hide logs when button is clicked
                    };
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label("Log Messages:");
                        for msg in &self.log {
                            ui.label(msg);
                        }
                    });
                });
            }
        });
    }
}
