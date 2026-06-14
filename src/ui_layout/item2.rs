use egui::Id;

use crate::ui_component::{
    component_container::component_popup,
    component_table::{component_show_grid, component_show_table, UiExt},
};

#[derive(Debug)]
struct FileItem {
    name: String,
    size: u64,
    modified: String,
}

#[derive(Debug)]
struct TestItem(u8, u32, String);

#[derive(Default)]
pub struct Item2State {
    tempitem: Vec<TestItem>,
    pub popup_flag1: bool,
    pub popup_flag2: bool,
}

pub fn item2_ui(state: &mut Item2State, ctx: &egui::Context, ui: &mut egui::Ui) {
    ui.label("Item 2");

    // ui_progress_bar(ui, self.center.progress);
    let files: Vec<FileItem> = vec![
        FileItem {
            name: "a.txt".into(),
            size: 1024,
            modified: "2025-11-20".into(),
        },
        FileItem {
            name: "b.txt".into(),
            size: 2048,
            modified: "2025-11-19".into(),
        },
    ];
    component_popup(Id::new("item2_1"), ui, &mut state.popup_flag1, |ui| {
        component_show_grid(ui, &files, &["Name", "Size", "Modified"], |file, ui| {
            ui.label(&file.name);
            ui.label(file.size.to_string());
            ui.label(&file.modified);
        });
    });

    ui.component_grid(&files, &["Name", "Size", "Modfied"], |file, ui| {
        ui.label(&file.name);
        ui.label(file.size.to_string());
        ui.label(&file.modified);
    });
    ui.component_table(&state.tempitem, &["id", "Size", "text", "_"], |item, row|{
        row.col(|ui| {
            ui.label(item.0.to_string());
        });
        row.col(|ui| {
            ui.label(item.1.to_string());
        });
        row.col(|ui| {
            ui.label(item.2.clone());
        });
        row.col(|ui| {
            //dummy for width control
        });
    });
    component_popup(Id::new("item2_2"), ui, &mut state.popup_flag2, |ui| {
        if ui.button("add item").clicked() {
            state
                .tempitem
                .push(TestItem(state.tempitem.len() as u8, 1, "test_item".into()));
        }

        component_show_table(
            ui,
            &state.tempitem,
            &["id", "Size", "text", "_"],
            |item, row| {
                row.col(|ui| {
                    ui.label(item.0.to_string());
                });
                row.col(|ui| {
                    ui.label(item.1.to_string());
                });
                row.col(|ui| {
                    ui.label(item.2.clone());
                });
                row.col(|ui| {
                    //dummy for width control
                });
            },
        );
    });
}
