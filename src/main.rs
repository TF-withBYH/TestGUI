#![windows_subsystem = "windows"]

use nwg_gui::*;

fn main(){
    MyApp::run_gui().expect("Failed to run the GUI application");
}