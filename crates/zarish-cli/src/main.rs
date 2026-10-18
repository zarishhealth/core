//! The `zarish` command.

fn main() {
    // Subcommands arrive with the CLI tasks; the binary exists so the workspace has
    // a runnable command and links.
    println!("zarish {} (skeleton)", env!("CARGO_PKG_VERSION"));
}
