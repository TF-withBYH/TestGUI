use crate::{ui_component::ebutton::ui_button_show, ui_layout::UserPanel};

#[derive(Default)]
pub struct PanelBottom {
    pub id_item: usize,
    pub show_all: bool, // Optional field to show/hide all logs
}

impl UserPanel for PanelBottom {
    fn show(&mut self, ctx: &egui::Context, app_state: &mut crate::AppState) {
        egui::TopBottomPanel::bottom("Bottom").show(ctx, |ui| {
            self.ui(ctx, ui, app_state);
        });
    }
}

impl PanelBottom {
    // Additional methods for PanelBottom can be added here
    fn ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, app_state: &mut crate::AppState) {
        // Additional UI elements can be added here
        //single line log
        ui.horizontal(|ui| {
            if ui.button("more..").clicked() {
                self.show_all = !self.show_all; // Toggle log visibility
            }
            if let Some(log) = app_state.logs.back() {
                ui.label(log);
            }
        });

        //multi line log
        if self.show_all {
            egui::Window::new("Logs").show(ctx, |ui| {
                if ui.button("[X]").clicked() {
                    self.show_all = false; // Hide logs when button is clicked
                };
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label("Log Messages:");
                    for msg in &app_state.logs {
                        ui.label(msg);
                    }
                });
            });
        }
    }
}
