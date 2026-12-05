mod app;
mod rendering;
mod state;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("GeoGebraX {APP_VERSION}");
        return;
    }
    app::run();
}
