use egui::{vec2, Id, RichText};
use egui_extras::{Column, TableBuilder};

use crate::{
    ui_component::{
        econtainer::{with_resize, with_scroll_vertical},
        eprogress::ui_progress_bar,
        etable::{can_message_table, CanMessageTemp},
        ui_left::LeftPanelItem,
        ResponseExt,
    },
    MyApp,
};

pub struct MyCenter {
    pub id_item: usize,
    pub progress: f32,
    pub messages: Vec<CanMessageTemp>,
    pub selected_row: Option<usize>,
}

impl Default for MyCenter {
    fn default() -> Self {
        Self {
            id_item: 0,
            progress: 0.0,    // Initialize progress
            messages: vec![], // Initialize messages
            selected_row: None,
        }
    }
}

impl MyApp {
    pub fn panel_center(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::CentralPanel::default().show_inside(ui, |ui| match self.left.panel_item {
            LeftPanelItem::Item1 => self.panel_item1(ui),
            LeftPanelItem::Item2 => self.panel_item2(ui),
            _ => panel_unknown(ui),
        });
    }

    fn panel_item1(&mut self, ui: &mut egui::Ui) {
        let resize_h = 150.0;
        with_resize(
            ui,
            "Resize_CANLOG",
            (ui.available_width(), resize_h),
            |ui| {
                ui.label("can log");
                can_message_table(ui, resize_h - 20.0 - 10.0, &self.center.messages, &mut self.center.selected_row);
                // self.component_can_table(ui, &self.center.messages);
            },
        );
        if let Some(idx) = self.center.selected_row {
            self.add_log("text".to_owned());
        };
    }

    fn panel_item2(&mut self, ui: &mut egui::Ui) {
        ui.label("Item 2");
        ui_progress_bar(ui, self.center.progress);
    }

    pub fn add_can_msg(&mut self, item: CanMessageTemp) {
        self.center.messages.push(item);
        if self.center.messages.len() > 30 {
            self.center.messages.remove(0); // Keep the log size manageable
        }
    }

    pub fn clear_can_msg(&mut self) {
        self.center.messages.clear();
    }

    fn component_can_table(&mut self, ui: &mut egui::Ui, messages:&[CanMessageTemp]) {
        // can_message_table(ui: &mut Ui, min_scroll_y: f32, messages: &[CanMessageTemp])
        TableBuilder::new(ui)
            .min_scrolled_height(100.0)
            .striped(true)
            .resizable(true)
            .stick_to_bottom(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .columns(Column::auto(), 3)
            .column(Column::remainder())
            .header(20.0, |mut header| {
                // header.col(|ui|{
                //     ui.label("#");
                // });
                header.col(|ui| {
                    ui.label(RichText::new("Timestamp").strong());
                });
                header.col(|ui| {
                    ui.label(RichText::new("ID").strong());
                });
                header.col(|ui| {
                    ui.label(RichText::new("DLC").strong());
                });
                header.col(|ui| {
                    ui.label(RichText::new("Data").strong());
                });
            })
            .body(|mut body| {
                for msg in &self.center.messages {
                    body.row(20.0, |mut row| {
                        let row_idx = row.index();

                        if let Some(idx) = self.center.selected_row {
                            if idx == row_idx {
                                row.set_selected(true);
                            }
                        }

                        row.col(|ui| {
                            // ui.label(format!("{}", row_idx));
                            ui.label(format!("{} {:.4}", row_idx, msg.timestamp));
                        });
                        row.col(|ui| {
                            ui.label(format!("{:#X}", msg.id));
                        });
                        row.col(|ui| {
                            ui.label(format!("{}", msg.data.len()));
                        });
                        row.col(|ui| {
                            ui.label(
                                msg.data
                                    .iter()
                                    .take(msg.data.len() as usize)
                                    .map(|b| format!("{:02X}", b))
                                    .collect::<Vec<_>>()
                                    .join(" "),
                            );
                        });
                    });
                }
            });

    }
}

fn panel_unknown(ui: &mut egui::Ui) {
    ui.label("Unknown Item");
}
