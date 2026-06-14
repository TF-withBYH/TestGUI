use egui::{Grid, Label, RichText, ScrollArea, Ui};
use egui_extras::{Column, TableBuilder};

pub trait UiExt {
    fn component_grid<T>(
        &mut self,
        items: &[T],
        columns: &[&str],
        render_row: impl Fn(&T, &mut Ui),
    );
    fn component_table<T>(
        &mut self,
        items: &[T],
        columns: &[&str],
        render_row: impl Fn(&T, &mut egui_extras::TableRow),
    );
}

impl UiExt for Ui {
    fn component_grid<T>(
        &mut self,
        items: &[T],
        columns: &[&str],
        render_row: impl Fn(&T, &mut Ui),
    ) {
        ScrollArea::vertical().show(self, |ui| {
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

    fn component_table<T>(
        &mut self,
        items: &[T],
        columns: &[&str],
        render_row: impl Fn(&T, &mut egui_extras::TableRow),
    ) {
        
        TableBuilder::new(self)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .columns(Column::auto(), columns.len() - 1)
            .column(Column::remainder())
            .header(20.0, |mut header| {
                for col in columns {
                    header.col(|ui| {
                        ui.strong(*col);
                    });
                }
            })
            .body(|mut body| {
                for item in items {
                    body.row(18.0, |mut row| {
                        render_row(item, &mut row);
                    });
                }
            });
    }
}

/// 입력받은 열(columns)과 항목들(items)을 기반으로 테이블을 생성하는 컴포넌트.
///
pub fn component_show_grid<T>(
    ui: &mut Ui,
    items: &[T],
    columns: &[&str],
    render_row: impl Fn(&T, &mut Ui),
) {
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

pub fn component_show_table<T>(
    ui: &mut Ui,
    items: &[T],
    columns: &[&str],
    // render_row: impl Fn(&T, &mut Ui),
    render_row: impl Fn(&T, &mut egui_extras::TableRow),
) {
    TableBuilder::new(ui)
        .striped(true)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .columns(Column::auto(), columns.len() - 1)
        .column(Column::remainder())
        .header(20.0, |mut header| {
            for col in columns {
                header.col(|ui| {
                    ui.strong(*col);
                });
            }
        })
        .body(|mut body| {
            for item in items {
                body.row(18.0, |mut row| {
                    render_row(item, &mut row);
                });
            }
        });
}

// pub fn ui_test_table(ui: &mut Ui, messages: &[CANMessage]) {
//     TableBuilder::new(ui)
//         .striped(true)
//         .resizable(true)
//         .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
//         .column(Column::auto()) // ID
//         .column(Column::auto()) // DLC
//         .column(Column::remainder()) // Data
//         .header(20.0, |mut header| {
//             header.col(|ui| {
//                 ui.strong("ID");
//             });
//             header.col(|ui| {
//                 ui.strong("DLC");
//             });
//             header.col(|ui| {
//                 ui.strong("Data");
//             });
//         })
//         .body(|mut body| {
//             for msg in messages {
//                 body.row(18.0, |mut row| {
//                     row.col(|ui| {
//                         ui.label(format!("0x{:03X}", msg.id));
//                     });
//                     row.col(|ui| {
//                         ui.label(format!("{}", msg.dlc));
//                     });
//                     row.col(|ui| {
//                         let bytes = &msg.data[..msg.dlc as usize];
//                         let text = bytes
//                             .iter()
//                             .map(|b| format!("{:02X}", b))
//                             .collect::<Vec<_>>()
//                             .join(" ");
//                         ui.label(text);
//                     });
//                 });
//             }
//         });
// }
