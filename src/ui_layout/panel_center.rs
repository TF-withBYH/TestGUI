use crate::ui_layout::item1::{item1_ui, Item1State};
use crate::ui_layout::item2::{item2_ui, Item2State};
use crate::ui_layout::UserPanel;
use crate::{AppState, MyApp};

#[derive(Default)]
pub struct PanelCenter {
    pub id_item: usize,
    pub item1_state: Item1State,
    pub item2_state: Item2State,
}

impl UserPanel for PanelCenter {
    fn show(&mut self, ctx: &egui::Context, app_state: &mut crate::AppState) {
        egui::CentralPanel::default().show(ctx, |ui| match app_state.app_item {
            0 => self.panel_item1(ctx, ui, app_state),
            1 => self.panel_item2(ctx, ui),
            _ => self.panel_unknown(ui),
        });
    }
}

impl PanelCenter {
    fn panel_item1(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        app_state: &mut crate::AppState,
    ) {
        item1_ui(&mut self.item1_state, ctx, ui, app_state);
    }

    fn panel_item2(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        item2_ui(&mut self.item2_state, ctx, ui);
    }

    fn panel_unknown(&mut self, ui: &mut egui::Ui) {
        ui.label("Unknown Item");
    }
}
