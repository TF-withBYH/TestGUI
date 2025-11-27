use egui::{Grid, Label, RichText, ScrollArea, Ui};
use egui_extras::{Column, TableBuilder};

#[derive(Debug, Clone)]
pub struct CanMessageTemp {
    pub id: u32,
    pub data: Vec<u8>,
    pub timestamp: f64,
}

impl CanMessageTemp {
    pub fn new(id: u32, data: Vec<u8>, timestamp: f64) -> Self {
        Self {
            id,
            data,
            timestamp,
        }
    }
}

/// Displays a table of CAN messages.
/// UI : [ID] [Data] [DLC] [Timestamp
pub fn can_message_table(
    ui: &mut Ui,
    min_scroll_y: f32,
    messages: &[CanMessageTemp],
    select: &mut Option<usize>,
) {
    TableBuilder::new(ui)
        .min_scrolled_height(min_scroll_y)
        .striped(true)
        .resizable(true)
        .stick_to_bottom(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .columns(Column::auto(), 3)
        .column(Column::auto().at_least(200.0))
        // .column(Column::remainder())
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
            for msg in messages {
                body.row(20.0, |mut row| {
                    let mut click_flag = false;
                    let row_idx = row.index();

                    if let Some(idx) = *select {
                        if idx == row_idx {
                            row.set_selected(true);
                        }
                    }
                    row.col(|ui| {
                        // ui.label(format!("{}", row_idx));
                        if ui
                            .label(format!("{} {:.4}", row_idx, msg.timestamp))
                            .clicked()
                        {
                            click_flag = true;
                        }
                    });
                    row.col(|ui| {
                        if ui.label(format!("{:#X}", msg.id)).clicked() {
                            click_flag = true;
                        }
                    });
                    row.col(|ui| {
                        if ui.label(format!("{}", msg.data.len())).clicked() {
                            click_flag = true;
                        }
                    });
                    row.col(|ui| {
                        // if ui.label(
                        //     msg.data
                        //         .iter()
                        //         .take(msg.data.len() as usize)
                        //         .map(|b| format!("{:02X}", b))
                        //         .collect::<Vec<_>>()
                        //         .join(" "),
                        // ).clicked() {
                        //     click_flag = true;
                        // }
                        if ui
                            .add(
                                Label::new(
                                    msg.data
                                        .iter()
                                        .take(msg.data.len())
                                        .map(|b| format!("{:02X}", b))
                                        .collect::<Vec<_>>()
                                        .join(" "),
                                )
                                .wrap_mode(egui::TextWrapMode::Truncate),
                            )
                            .clicked()
                        {
                            click_flag = true;
                        }
                    });
                    if click_flag {
                        *select = Some(row_idx);
                    }
                });
            }
        });
}

pub struct CANMessage {
    pub id: u32,
    pub dlc: u8,
    pub data: Vec<u8>,
}
pub fn ui_test_table(ui: &mut Ui, messages: &[CANMessage]) {
    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::auto()) // ID
        .column(Column::auto()) // DLC
        .column(Column::remainder()) // Data
        .header(20.0, |mut header| {
            header.col(|ui| {
                ui.strong("ID");
            });
            header.col(|ui| {
                ui.strong("DLC");
            });
            header.col(|ui| {
                ui.strong("Data");
            });
        })
        .body(|mut body| {
            for msg in messages {
                body.row(18.0, |mut row| {
                    row.col(|ui| {
                        ui.label(format!("0x{:03X}", msg.id));
                    });
                    row.col(|ui| {
                        ui.label(format!("{}", msg.dlc));
                    });
                    row.col(|ui| {
                        let bytes = &msg.data[..msg.dlc as usize];
                        let text = bytes
                            .iter()
                            .map(|b| format!("{:02X}", b))
                            .collect::<Vec<_>>()
                            .join(" ");
                        ui.label(text);
                    });
                });
            }
        });
}

/// helper: 리스트 데이터를 표 형태로 표시
pub fn show_table<T>(ui: &mut Ui, items: &[T], columns: &[&str], render_row: impl Fn(&T, &mut Ui)) {
    ScrollArea::vertical().show(ui, |ui| {
        // 헤더
        Grid::new("table_grid").striped(true).show(ui, |ui| {
            for col in columns {
                ui.label(*col);
            }
            ui.end_row();

            // 각 행
            for item in items {
                render_row(item, ui);
                ui.end_row();
            }
        });
    });
}
