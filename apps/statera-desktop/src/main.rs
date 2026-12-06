mod icons;
mod statera;
mod theme;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("Statera {APP_VERSION}");
        return;
    }
    statera::run();
}
