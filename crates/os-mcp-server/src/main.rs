//! os-mcp-server — DomlyOS Agent & Data Bridge.
//!
//! This is the binary entry point. It loads the config from the environment
//! and runs the server.

use os_mcp_server::{config::McpServerConfig, server::Server};

fn main() {
    // Load the config from the environment.
    let config = McpServerConfig::from_env();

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