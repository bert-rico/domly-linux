//! data-quicklook CLI — DomlyOS Columnar Inspector.
//!
//! This is the binary entry point. It parses CLI arguments and dispatches to
//! the appropriate handler.

use std::process;

use data_quicklook::Inspector;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("usage: data-quicklook <file>");
        eprintln!("");
        eprintln!("Inspect a data file and output JSON metadata.");
        eprintln!("");
        eprintln!("Supported formats: parquet, arrow, ipc, csv, json, jsonl, duckdb, ducklake, iceberg");
        process::exit(1);
    }

    let path = std::path::Path::new(&args[1]);

    let inspector = Inspector::new();

    match inspector.inspect(path) {
        Ok(result) => {
            match serde_json::to_string_pretty(&result) {
                Ok(json) => println!("{}", json),
                Err(e) => {
                    eprintln!("error: failed to serialize output: {}", e);
                    process::exit(1);
                }
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(1);
        }
    }
}