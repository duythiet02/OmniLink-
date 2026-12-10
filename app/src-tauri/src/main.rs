//! Desktop binary entry point for OmniLink.

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    omnilink_app_lib::run();
}
