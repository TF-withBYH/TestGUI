pub mod panel_bottom;
pub mod panel_center;
pub mod panel_left;
pub mod panel_right;
pub mod panel_top;

pub mod item1;
pub mod item2;
pub use panel_bottom::PanelBottom;
pub use panel_center::PanelCenter;
pub use panel_left::PanelLeft;
pub use panel_right::PanelRight;
pub use panel_top::PanelTop;

use crate::{AppState, MyApp};

pub trait UserPanel {
    fn show(&mut self, ctx: &egui::Context, app_state: &mut AppState);
}

pub fn show_layout(
    ctx: &egui::Context,
    panels: &mut [Box<dyn UserPanel>],
    app_state: &mut AppState,
) {
    // ui_inspector(ctx);
    for panel in panels.iter_mut() {
        panel.show(ctx, app_state);
    }
}
