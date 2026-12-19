#![windows_subsystem = "windows"]
#[cfg(windows)]
mod panel;
#[cfg(windows)]
mod studio;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    let prefs = studio::daily::Daily::load();
    prefs.language.apply();
    match window::Window::open() {
        Ok(Some(window)) => studio::run(window, prefs),
        Ok(None) => (),
        Err(e) => window::message(e),
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("O GL1F0 requer o Windows. Use --example bench para testar o renderizador.");
}
