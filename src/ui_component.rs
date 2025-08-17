use egui::response;

use crate::{ui_component::econtainer::ui_inspector, MyApp};

pub mod ui_bottom;
pub mod ui_center;
pub mod ui_left;
pub mod ui_right;
pub mod ui_top;

pub mod ebutton;
pub mod einput;
pub mod econtainer;
pub mod emenu;
pub mod eprogress;
pub mod etable;

impl MyApp {
    pub fn component_layout(&mut self, ctx: &egui::Context) {
        // ui_inspector(ctx);
        if cfg!(debug_assertions) {
            // ctx.set_debug_on_hover(true);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            self.panel_bottom(ui, ctx);
            self.panel_left(ui, ctx);
            self.panel_right(ui, ctx);
            self.panel_top(ui, ctx);
            self.panel_center(ui, ctx);
        });
    }

    pub fn with_log(&mut self, mut resp: egui::Response, srcid: &str) -> egui::Response {
        resp.id = egui::Id::new(srcid);
        if resp.clicked() {
            self.add_log(format!("[clicked] {} (id: {:?})", srcid, resp.id));
        }
        resp
    }
}

pub trait ResponseExt {
    // fn id(self, id: &str) -> egui::Response;
    fn user_menu(self, info:Option<&str>, menu: impl FnOnce(&mut egui::Ui)) -> Self;
    fn with_id(self, id: &str) -> Self;
}

impl ResponseExt for egui::Response {
    fn user_menu(self, info:Option<&str>, menu: impl FnOnce(&mut egui::Ui)) -> Self {
        self.context_menu(|ui|{
            if let Some(info) = info {
                ui.label("[".to_owned()+info+"]");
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