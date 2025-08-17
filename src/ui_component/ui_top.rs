use crate::MyApp;

pub struct MyTop {
    pub id_item: usize,
}   

static TOP_PANEL_NAME: &str = "Top Panel";

impl Default for MyTop {
    fn default() -> Self {
        Self {
            id_item: 0,
        }
    }
}

impl MyApp {
    pub fn panel_top(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::TopBottomPanel::top("Top").show_inside(ui, |ui| {
            ui.label(TOP_PANEL_NAME);
        });
    }
}
