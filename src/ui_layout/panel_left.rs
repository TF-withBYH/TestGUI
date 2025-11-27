use egui::response;

use crate::{
    ui_component::ebutton::{ui_button_show, ui_button_simple},
    ui_layout::UserPanel,
    MyApp,
};

pub struct PanelLeft {
    pub panel_item: LeftPanelItem,
    pub show: bool,
}

impl Default for PanelLeft {
    fn default() -> Self {
        Self {
            show: true,
            panel_item: LeftPanelItem::Item1, // Default to Item1
        }
    }
}

impl UserPanel for PanelLeft {
    fn show(&mut self, ctx: &egui::Context, app_state: &mut crate::AppState) {
        egui::SidePanel::left("Left Panel")
            .resizable(false)
            .default_width(if self.show { 150.0 } else { 25.0 })
            .show(ctx, |ui| {
                self.ui(ui, app_state);
            });
    }
}

impl PanelLeft {
    fn ui(&mut self, ui: &mut egui::Ui, app_state: &mut crate::AppState) {
        if !ui_button_show(ui, ("<", ">"), &mut self.show) {
            return;
        }
        ui.horizontal(|ui| {
            ui.label("Menu");
        });
        ui.separator();
        ui.vertical(|ui| {
            let current = &mut self.panel_item;
            ui.selectable_value(current, LeftPanelItem::Item1, "Item 1")
                .context_menu(|ui| {
                    ui.label("test");
                });
            ui.selectable_value(current, LeftPanelItem::Item2, "Item 2");
            ui.selectable_value(current, LeftPanelItem::Unknown, "Unknown Item");
        });
        context_menu_example(&ui.label("test"), "Left Panel ", app_state);
        app_state.app_item = self.panel_item.into();
    }
}

fn context_menu_example(response: &egui::Response, _info: &str, app_state: &mut crate::AppState) {
    response.context_menu(|ui| {
        if ui.button("Option 1").clicked() {
            app_state.add_log(_info);
        }
        if ui.button("Option 2").clicked() {
            println!("Option 2 selected");
        }
    });
}
#[derive(PartialEq, Debug, Copy, Clone)]
pub enum LeftPanelItem {
    Item1,
    Item2,
    Unknown,
}

impl From<LeftPanelItem> for u8 {
    fn from(value: LeftPanelItem) -> Self {
        value as u8
    }
}
