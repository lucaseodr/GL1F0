#[cfg(windows)]
#[path = "../resources/windows.rs"]
mod resources;

fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        resources::embed(
            "glifo-create",
            "glifo-create.exe",
            "GL1F0 Studio - media converter",
        );
    }
}
