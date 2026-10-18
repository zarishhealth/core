//! Binary entry point for `zarish-server`.

use zarish_server::config::Config;

fn main() {
    // The router and the listener arrive with the later server tasks; this target
    // exists so the workspace has a runnable binary and links.
    let config = Config::default();
    println!(
        "zarish-server {} (skeleton), configured to bind {}",
        env!("CARGO_PKG_VERSION"),
        config.bind
    );
}
