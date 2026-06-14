#![allow(unused_imports, dead_code, unused_variables)]
mod ui_component;
mod ui_layout;
mod util;
mod user_thread;
use eframe::egui;

use egui_extras::{Column, TableBuilder};
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

// use crate::ui_component::etable::CanMessageTemp;
use crate::user_thread::*;
use crate::ui_component::*;
use crate::ui_layout::*;
use crate::util::util_get_time_ms;

// #[derive(Default)]
pub struct MyApp {
    name: String,
    panels: Vec<Box<dyn ui_layout::UserPanel>>,
    app_state: AppState,
    id_item: u32,
    log: Vec<String>,
}

pub struct AppState {
    pub app_item: u8,
    time_start: Instant,
    pub logs: VecDeque<String>,
    pub canlog: VecDeque<etable::CanMessageTemp>,
    selected_row: Option<usize>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            app_item: 0,
            time_start: Instant::now(),
            logs: VecDeque::new(),
            canlog: VecDeque::new(),
            selected_row: None,
        }
    }
}
impl AppState {
    const MAX_LOGS: usize = 10;
    pub fn add_log(&mut self, message: impl Into<String>) {
        if self.logs.len() == Self::MAX_LOGS {
            self.logs.pop_front(); // 가장 오래된 로그 제거
        }
        self.logs.push_back(message.into());
    }

    pub fn add_canlog(&mut self, msg: etable::CanMessageTemp) {
        if self.canlog.len() == Self::MAX_LOGS {
            self.canlog.pop_front(); // 가장 오래된 로그 제거
        }
        self.canlog.push_back(msg);
    }

    pub fn clear_canlog(&mut self) {
        self.canlog.clear();
    }
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            name: "Arthur".to_owned(),
            panels: vec![
                Box::new(PanelLeft::default()),
                Box::new(PanelRight::default()),
                Box::new(PanelTop::default()),
                Box::new(PanelBottom::default()),
                Box::new(PanelCenter::default()),
            ],
            app_state: AppState::default(),
            id_item: Default::default(),
            log: vec![],
        }
    }
}

impl MyApp {
    pub fn run_gui() -> eframe::Result {
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
            ..Default::default()
        };
        eframe::run_native(
            "My egui App",
            options,
            Box::new(|cc| Ok(Box::<MyApp>::default())),
        )
    }

    pub fn add_log(&mut self, log: String) {
        self.log.push(log);
        if self.log.len() > 10 {
            self.log.remove(0); // Keep the log size manageable
        }
    }

    pub fn get_time(&mut self) -> f64 {
        (Instant::now() - self.app_state.time_start).as_secs_f64()
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if cfg!(debug_assertions) {
            // ctx.set_debug_on_hover(true);
        }
        ui_layout::show_layout(ctx, &mut self.panels, &mut self.app_state);
    }
}
