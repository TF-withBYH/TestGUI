use crate::ui_component::{
    component_container::with_resize,
    etable::{can_message_table, CanMessageTemp},
};

pub struct Item1State {
    pub progress: f32,
    pub messages: Vec<CanMessageTemp>,
    pub selected_row: Option<usize>,
}

impl Default for Item1State {
    fn default() -> Self {
        Self {
            progress: 0.0,
            messages: vec![],
            selected_row: None,
        }
    }
}

pub fn item1_ui(
    state: &mut Item1State,
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    app_state: &mut crate::AppState,
) {
    let resize_h = 150.0;
    with_resize(
        ui,
        "Resize_CANLOG",
        (ui.available_width(), resize_h),
        |ui| {
            ui.label("can log");
            can_message_table(
                ui,
                resize_h - 20.0 - 10.0,
                app_state.canlog.as_slices().0,
                &mut state.selected_row,
            );
            // self.component_can_table(ui, &self.center.messages);
        },
    );
    // if let Some(idx) = self.center.selected_row {
    //     self.add_log("text".to_owned());
    // };
}
