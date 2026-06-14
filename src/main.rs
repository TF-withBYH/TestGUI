//#![windows_subsystem = "windows"]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use nwg_gui::*;

fn main() {
    MyApp::run_gui().expect("Failed to run the GUI application");
}

mod tests {
    #[test]
    fn test_sample() {
        let arr: Vec<_> = [3, 3, 4, 5, 6, 1, 3, 2].iter().take(4).cloned().collect();
        let marr: Vec<_> = arr.iter().map(|x| x + 1).collect();
        let farr: Vec<_> = arr.iter().filter(|x| *x % 2 == 1).collect();
        println!("{:?}", arr);
        println!("{:?}", marr);
        println!("{:?}", farr);

        let iter1 = [1, 2, 3, 4, 5].iter();
        let iter2 = [6, 7, 8, 9, 10].iter();
        let iter3 = iter1.chain(iter2);

        let itervalue: Vec<_> = iter3.collect();
        println!("{:?}", itervalue);
    }
}
