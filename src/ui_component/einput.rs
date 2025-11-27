use egui::Ui;

/// Simple input field with a label and a text edit box.
/// UI : [Label] [TextEdit]
pub fn ui_input_simple(ui: &mut Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        let label = ui.label(label);
        ui.text_edit_singleline(value).labelled_by(label.id);
    });
}

/// File selector input field with a label and a button to open file dialog.
/// UI : [Label] [Button: Select File] [TextEdit]
pub fn ui_file_selector(ui: &mut Ui, label: &str, value: &mut String) {
    ui.horizontal(|ui| {
        let label = ui.label(label);
        if ui.button("Select File").clicked() {
            if let Some(path) = rfd::FileDialog::new().pick_file() {
                *value = path.display().to_string();
            }
        }
        ui.text_edit_singleline(value).labelled_by(label.id);
    });
}
