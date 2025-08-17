
pub fn ui_button_simple(ui: &mut egui::Ui, label: &str, on_click: impl FnOnce()) {
    if ui.button(label).clicked() {
        on_click();
    }
}

pub fn ui_button_show(ui: &mut egui::Ui, label: (&str, &str), show: &mut bool) -> bool {

    let my_lebel;
    if *show {
        my_lebel = label.0;
    }
    else {
        my_lebel = label.1;
    }

    if ui.button(my_lebel).clicked() {
        *show = !*show;
    }
    return *show;
}