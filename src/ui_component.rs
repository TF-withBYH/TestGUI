use egui::response;

pub mod component_container;
pub mod component_table;
pub mod context_menu;
pub mod ebutton;
pub mod einput;
pub mod etable;

pub trait ResponseExt {
    // fn id(self, id: &str) -> egui::Response;
    fn user_menu(self, info: Option<&str>, menu: impl FnOnce(&mut egui::Ui)) -> Self;
    fn with_id(self, id: &str) -> Self;
}

impl ResponseExt for egui::Response {
    fn user_menu(self, info: Option<&str>, menu: impl FnOnce(&mut egui::Ui)) -> Self {
        self.context_menu(|ui| {
            if let Some(info) = info {
                ui.label("[".to_owned() + info + "]");
            }
            if ui.button("menu item #1").clicked() {
                println!("Menu item #1 clicked");
            };
            let _ = ui.button("menu item #2");
            let _ = ui.button("menu item #3");
        });
        self
    }

    fn with_id(mut self, id: &str) -> Self {
        self.id = egui::Id::new(id);
        self
    }
}
