#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if mhxy_growth_ledger_lib::run_ocr_worker_if_requested() {
        return;
    }
    mhxy_growth_ledger_lib::run();
}
