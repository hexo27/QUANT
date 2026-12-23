#![cfg_attr(windows, windows_subsystem = "windows")]

// The Windows application keeps the original module tree; its child modules
// resolve `super::*` against the `win` module exactly as they did at the root.
#[cfg(windows)]
mod win;

#[cfg(not(windows))]
#[path = "linux_app.rs"]
mod linux_app;

fn main() -> eframe::Result {
    #[cfg(windows)]
    {
        return win::main();
    }
    #[cfg(not(windows))]
    {
        linux_app::run()
    }
}
