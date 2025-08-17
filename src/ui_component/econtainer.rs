use egui::{vec2, Id, Margin, Rect, Resize, ScrollArea, Sense, Vec2};

pub fn layout(ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.label("This is a layout example.");
        ui.horizontal(|ui| {
            ui.label("Left side");
            ui.add(egui::widgets::Button::new("Right side"));
        });
    });
}

pub fn layout_left(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label("Left side");
        ui.add(egui::widgets::Button::new("Right side"));
    });
}

pub fn with_resize(
    ui: &mut egui::Ui,
    id: &str,
    size: (f32, f32),
    inner: impl FnOnce(&mut egui::Ui),
) {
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
pub fn with_scroll_vertical(
    ui: &mut egui::Ui,
    size: (f32, f32),
    inner: impl FnOnce(&mut egui::Ui),
) {
    ui.allocate_ui(vec2(size.0, size.1), |ui| {
        ScrollArea::vertical()
            // .auto_shrink([false; 2])
            .show(ui, |ui| {
                inner(ui);
            });
    });
}

pub fn with_scroll_horizontal(ui: &mut egui::Ui, inner: impl FnOnce(&mut egui::Ui)) {
    ScrollArea::horizontal()
        // .auto_shrink(auto_shrink)
        .show(ui, |ui| {
            inner(ui);
        });
}

/// Displays a simple inspector window for debugging.
pub fn ui_inspector(ctx: &egui::Context) {
    egui::Window::new("Inspector").show(ctx, |ui| {
        ctx.inspection_ui(ui); // 창 내부에 디버그 UI 출력
    });
}
