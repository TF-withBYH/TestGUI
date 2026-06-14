use crate::{MyApp, ui_component::component_table::UiExt, ui_layout::UserPanel};

static TOP_PANEL_NAME: &str = "Top Panel";
pub struct PanelTop {
    height: f32,
}

impl Default for PanelTop {
    fn default() -> Self {
        Self { height: 50.0 }
    }
}

impl UserPanel for PanelTop {
    fn show(&mut self, ctx: &egui::Context, app_state: &mut crate::AppState) {
        egui::TopBottomPanel::top("Top").show(ctx, |ui| {
            self.ui(ui, app_state);
        });
    }
}

impl PanelTop {
    // Additional methods for PanelTop can be added here
    fn ui(&mut self, ui: &mut egui::Ui, app_state: &mut crate::AppState) {
        ui.label(TOP_PANEL_NAME);
        ui.label(format!("Height: {}", self.height));
    }
}
