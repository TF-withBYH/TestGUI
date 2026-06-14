use egui::{vec2, Id, Margin, Rect, Resize, ScrollArea, Sense, Ui, UiBuilder, Vec2};

pub trait UiExt {
    fn component_popup(
        &mut self,
        id: Id,
        pop_state: &mut bool,
        inner: impl FnOnce(&mut Ui),
    );
}

impl UiExt for Ui {
    fn component_popup(
        &mut self,
        id: Id,
        pop_state: &mut bool,
        inner: impl FnOnce(&mut Ui),
    ) {
        if *pop_state {
            egui::Window::new("Popup")
                .id(id)
                .collapsible(true)
                .resizable(true)
                .default_width(300.0)
                .default_height(200.0)
                .open(pop_state)
                .show(self.ctx(), |ui| {
                    inner(ui);
                });
        } else {
            //make scope builder
            let resp = self
                .scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
                    inner(ui);
                })
                .response;
            //set context menu
            resp.context_menu(|ui| {
                if ui.button("Open Popup").clicked() {
                    *pop_state = true;
                }
            });
        }
    }
}


// pub fn component_popup(inner: impl FnOnce(&mut egui::Ui)) {
pub fn component_popup(id: Id, ui: &mut Ui, pop_state: &mut bool, inner: impl FnOnce(&mut Ui)) {
    if *pop_state {
        egui::Window::new("Popup")
            .id(id)
            .collapsible(true)
            .resizable(true)
            .default_width(300.0)
            .default_height(200.0)
            .open(pop_state)
            .show(ui.ctx(), |ui| {
                inner(ui);
            });
    } else {
        //make scope builder
        let resp = ui
            .scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
                inner(ui);
            })
            .response;
        //set context menu
        resp.context_menu(|ui| {
            if ui.button("Open Popup").clicked() {
                *pop_state = true;
            }
        });
    }
}

pub fn layout(ui: &mut Ui) {
    ui.vertical_centered(|ui| {
        ui.label("This is a layout example.");
        ui.horizontal(|ui| {
            ui.label("Left side");
            ui.add(egui::widgets::Button::new("Right side"));
        });
    });
}

pub fn layout_left(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.label("Left side");
        ui.add(egui::widgets::Button::new("Right side"));
    });
}

pub fn with_resize(ui: &mut Ui, id: &str, size: (f32, f32), inner: impl FnOnce(&mut Ui)) {
    ScrollArea::horizontal().max_width(size.0).show(ui, |ui| {
        Resize::default()
            .id_salt(id)
            .default_size(vec2(size.0, size.1))
            .min_size(vec2(100.0, size.1))
            .max_height(300.0)
            .show(ui, |ui| {
                inner(ui);
            });
        ui.add_space(10.0);
    });
}
pub fn with_scroll_vertical(ui: &mut Ui, size: (f32, f32), inner: impl FnOnce(&mut Ui)) {
    ui.allocate_ui(vec2(size.0, size.1), |ui| {
        ScrollArea::vertical()
            // .auto_shrink([false; 2])
            .show(ui, |ui| {
                inner(ui);
            });
    });
}

pub fn with_scroll_horizontal(ui: &mut Ui, inner: impl FnOnce(&mut Ui)) {
    ScrollArea::horizontal()
        // .auto_shrink(auto_shrink)
        .show(ui, |ui| {
            inner(ui);
        });
}
