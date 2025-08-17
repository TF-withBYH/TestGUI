#![allow(unused_imports, dead_code, unused_variables)]
mod ui_component;
mod util;
use eframe::egui;
// use egui::{
//     pos2, vec2, Align, Button, Color32, Frame, Label, Layout, ProgressBar, Rect, Stroke, Ui, Vec2,
//     Vec2b,
// };
use egui_extras::{Column, TableBuilder};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use ui_component::*;

use crate::ui_component::ui_bottom::MyBottom;
use crate::ui_component::ui_center::MyCenter;
use crate::ui_component::ui_left::MyLeft;
use crate::ui_component::ui_right::MyRight;
use crate::ui_component::ui_top::MyTop;
use crate::util::util_get_time_ms;

// #[derive(Default)]
pub struct MyApp {
    name: String,
    left: MyLeft,
    right: MyRight,
    top: MyTop,
    bottom: MyBottom,
    center: MyCenter,
    time_start:Instant,
    id_item: u32,
    log: Vec<String>,
}

impl Default for MyApp {
    fn default() -> Self {
        // let (tx, rx) = mpsc::channel();

        Self {
            name: "Arthur".to_owned(),
            left: MyLeft::default(),
            right: MyRight::default(),
            top: MyTop::default(),
            bottom: MyBottom::default(),
            center: MyCenter::default(),
            time_start:Instant::now(),
            id_item: Default::default(),
            log: vec![],
            // ch_tx: tx,
            // ch_rx: rx,
            // hashmap: std::collections::HashMap::new(),
            // messages: vec![
            //     CANMessage {
            //         id: 0x123,
            //         dlc: 4,
            //         data: vec![0x11, 0x22, 0x33, 0x44],
            //     },
            //     CANMessage {
            //         id: 0x456,
            //         dlc: 2,
            //         data: vec![0xAB, 0xCD],
            //     },
            // ],
            // messages_temp: vec![
            //     CanMessageTemp {
            //         id: 0x123,
            //         data: [0x11, 0x22, 0x33, 0x44, 0, 0, 0, 0],
            //         dlc: 4,
            //         timestamp: Instant::now().elapsed().as_millis() as u64,
            //     },
            //     CanMessageTemp {
            //         id: 0x456,
            //         data: [0xAB, 0xCD, 0, 0, 0, 0, 0, 0],
            //         dlc: 2,
            //         timestamp: Instant::now().elapsed().as_millis() as u64,
            //     },
            // ],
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

    // pub fn get_channel_tx(&self) -> Sender<String> {
    //     // self.ch_tx.clone()
    // }
    pub fn add_log(&mut self, log: String) {
        self.log.push(log);
        if self.log.len() > 10 {
            self.log.remove(0); // Keep the log size manageable
        }
    }

    pub fn get_time(&mut self) -> f64 {
        (Instant::now() - self.time_start).as_secs_f64()
    }


}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.component_layout(ctx);
    }
}
