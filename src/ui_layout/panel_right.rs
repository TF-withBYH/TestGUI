use egui::{Id, Key};

use crate::{
    ui_component::{ebutton::ui_button_simple, etable::CanMessageTemp, ResponseExt},
    ui_layout::UserPanel,
    util::util_get_time_now,
    MyApp,
};

static RIGHT_PANEL_NAME: &str = "Right Panel";

#[derive(Default)]
pub struct PanelRight {
    pub id_item: usize,
    clickcount: u32,
}

impl UserPanel for PanelRight {
    fn show(&mut self, ctx: &egui::Context, app_state: &mut crate::AppState) {
        egui::SidePanel::right("Right Panel").show(ctx, |ui| {
            self.ui(ctx, ui, app_state);
        });
    }
}

impl PanelRight {
    // Additional methods for PanelRight can be added here
    fn ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, app_state: &mut crate::AppState) {
        ui.label(RIGHT_PANEL_NAME).user_menu(Some("info"), |ui| {});
        ui.button("Click Me3").user_menu(None, |ui| {});
        if ui.button("add log").clicked() {
            self.clickcount += 1;
            println!("clicked!");
            app_state.add_log(format!(
                "Button clicked {} in Right Panel (id:{})",
                self.clickcount, "right"
            ));
        }
        if ui.button("can log").clicked() {
            let data = vec![0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
            let timestamp = (util_get_time_now() - app_state.time_start).as_secs_f64();
            app_state.add_canlog(CanMessageTemp::new(0x456, data, timestamp));
        }
        if ui.button("bt_clear").with_id("bt_clear").clicked() {
            app_state.clear_canlog();
            app_state.add_log(format!(
                "Button clicked in Right Panel {}",
                "(id: bt_clear)"
            ));
        }
        ctx.input(|i| {
            if i.key_pressed(Key::A) {
                let data = [0x12, 0x34];
                let timestamp = util_get_time_now() - app_state.time_start;
                // self.add_can_msg(CanMessageTemp::new(0x111, data, timestamp));
            }
        });
    }
}
