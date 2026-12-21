//! ai-supervisor — DomlyOS inference proxy.
//!
//! This is the binary entry point. It loads the config from the environment
//! and runs the server.

use ai_supervisor::{Server, SupervisorConfig};

fn main() {
    // Load the config from the environment.
    let config = SupervisorConfig::from_env();

    // Validate the config.
    if let Err(e) = config.validate() {
        eprintln!("invalid config: {e}");
        std::process::exit(1);
    }

    // Create and run the server.
    let mut server = Server::new(config);

    if let Err(e) = server.run() {
        eprintln!("server error: {e}");
        std::process::exit(1);
    }
}