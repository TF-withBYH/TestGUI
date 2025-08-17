use egui::{ProgressBar, Ui};

pub fn ui_progress_bar(ui: &mut Ui, value: f32) {
    ui.add(ProgressBar::new(value).show_percentage());
}