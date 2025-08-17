use crate::{
    ui_component::ebutton::{ui_button_show, ui_button_simple},
    MyApp,
};

pub struct MyLeft {
    pub id_item: usize,
    pub panel_item: LeftPanelItem,
    pub show: bool,
}

impl Default for MyLeft {
    fn default() -> Self {
        Self {
            id_item: 0,
            show: true,
            panel_item: LeftPanelItem::Item1, // Default to Item1
        }
    }
}

#[derive(PartialEq, Debug)]
pub enum LeftPanelItem {
    Item1,
    Item2,
    Unknown,
}

impl MyApp {
    pub fn panel_left(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::SidePanel::left("Left Panel")
            .resizable(false)
            .default_width(if self.left.show { 150.0 } else { 25.0 })
            .show_inside(ui, |ui| {
                if ui_button_show(ui, ("<", ">"), &mut self.left.show) == false {
                    return;
                }
                ui.horizontal(|ui| {
                    ui.label("Menu");
                });
                ui.separator();
                ui.vertical(|ui| {
                    let current = &mut self.left.panel_item;
                    ui.selectable_value(current, LeftPanelItem::Item1, "Item 1");
                    ui.selectable_value(current, LeftPanelItem::Item2, "Item 2");
                    ui.selectable_value(current, LeftPanelItem::Unknown, "Unknown Item");
                });

                match self.left.panel_item {
                    LeftPanelItem::Item1 => self.id_item = 0,
                    LeftPanelItem::Item2 => self.id_item = 1,
                    LeftPanelItem::Unknown => self.id_item = 2,
                }
            });
    }
}
