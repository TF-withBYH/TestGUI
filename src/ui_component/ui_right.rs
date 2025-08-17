use egui::{Id, Key};

use crate::{
    ui_component::{ebutton::ui_button_simple, etable::CanMessageTemp, ResponseExt},
    util::util_get_time_ms,
    MyApp,
};

static RIGHT_PANEL_NAME: &str = "Right Panel";

pub struct MyRight {
    pub id_item: usize,
}

impl Default for MyRight {
    fn default() -> Self {
        Self { id_item: 0 }
    }
}

impl MyApp {
    pub fn panel_right(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::SidePanel::right("Right Panel").show_inside(ui, |ui| {
            ui.label(RIGHT_PANEL_NAME).user_menu(Some("info"), |ui| {});
            ui.button("Click Me3").user_menu(None, |ui| {});
            if self.with_log(ui.button("add log"), "bt_add_log").clicked() {
                self.right.id_item += 1; // Increment item ID on button click
                let data = vec![0xaa;32];
                let timestamp = self.get_time();
                self.add_can_msg(CanMessageTemp::new(0x123, data, timestamp));
            }
            if ui.button("bt_clear").with_id("bt_clear").clicked() {
                self.clear_can_msg();
                self.add_log("Button clicked in Right Panel (id: bt_clear)".to_owned());
            }
            ctx.input(|i| {
                if i.key_pressed(Key::A) {
                    let data = vec![0x12, 0x34];
                    let timestamp = self.get_time();
                    self.add_can_msg(CanMessageTemp::new(0x111, data, timestamp));
                }
            });
        });
    }
}
