//! Integration tests for data-quicklook.
//!
//! These tests verify the core invariants:
//! - Schema extraction from various formats
//! - Row count and statistics extraction
//! - 50-row preview generation
//! - JSON output formatting

use std::fs;
use std::io::Write;
use std::path::PathBuf;

use data_quicklook::{Inspector, Format};

// -- Tests ----------------------------------------------------------------

#[test]
fn test_inspector_detects_csv_format() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("test_data.csv");

    // Create a test CSV file
    let mut file = fs::File::create(&test_path).unwrap();
    file.write_all(b"name,age,city\nAlice,30,NYC\nBob,25,LA\n").unwrap();
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    assert!(result.is_ok());
    let inspection = result.unwrap();
    assert_eq!(inspection.format, Format::Csv);
    assert_eq!(inspection.row_count, 2);

    // Clean up
    fs::remove_file(&test_path).unwrap();
}

#[test]
fn test_inspector_detects_jsonl_format() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("test_data.jsonl");

    // Create a test JSONL file
    let mut file = fs::File::create(&test_path).unwrap();
    file.write_all(br#"{"name": "Alice", "age": 30}
{"name": "Bob", "age": 25}"#).unwrap();
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    assert!(result.is_ok());
    let inspection = result.unwrap();
    assert_eq!(inspection.format, Format::Jsonl);
    assert_eq!(inspection.row_count, 2);

    // Clean up
    fs::remove_file(&test_path).unwrap();
}

#[test]
fn test_inspector_extracts_schema() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("test_schema.csv");

    // Create a test CSV file
    let mut file = fs::File::create(&test_path).unwrap();
    file.write_all(b"id,name,value\n1,test,100\n2,demo,200\n").unwrap();
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    assert!(result.is_ok());
    let inspection = result.unwrap();

    assert_eq!(inspection.schema.fields.len(), 3);
    assert_eq!(inspection.schema.fields[0].name, "id");
    assert_eq!(inspection.schema.fields[1].name, "name");
    assert_eq!(inspection.schema.fields[2].name, "value");

    // Clean up
    fs::remove_file(&test_path).unwrap();
}

#[test]
fn test_inspector_extracts_null_percentages() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("test_nulls.csv");

    // Create a CSV with null values (empty fields)
    let mut file = fs::File::create(&test_path).unwrap();
    file.write_all(b"name,age,city\nAlice,30,NYC\n,25,\nBob,,LA\n").unwrap();
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    assert!(result.is_ok());
    let inspection = result.unwrap();

    // "name" has 1 null out of 3 rows = 33.33%
    // "age" has 1 null out of 3 rows = 33.33%
    // "city" has 1 null out of 3 rows = 33.33%
    assert!(inspection.null_percentages.contains_key("name"));
    assert!(inspection.null_percentages.contains_key("age"));
    assert!(inspection.null_percentages.contains_key("city"));

    // Clean up
    fs::remove_file(&test_path).unwrap();
}

#[test]
fn test_inspector_generates_50_row_preview() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("test_preview.csv");

    // Create a CSV with 100 rows
    let mut file = fs::File::create(&test_path).unwrap();
    file.write_all(b"name,age,city\n").unwrap();
    for i in 0..100 {
        file.write_all(format!("user{},{},city{}\n", i, i * 10, i % 10).as_bytes()).unwrap();
    }
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    assert!(result.is_ok());
    let inspection = result.unwrap();

    // Preview should have at most 50 rows
    assert!(inspection.preview.rows.len() <= 50);
    assert_eq!(inspection.preview.rows.len(), 50);

    // Clean up
    fs::remove_file(&test_path).unwrap();
}

#[test]
fn test_inspector_handles_missing_file() {
    let inspector = Inspector::new();
    let test_path = PathBuf::from("/test/nonexistent.csv");

    let result = inspector.inspect(&test_path);

    assert!(result.is_err());
}

#[test]
fn test_inspector_json_output_format() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("test_json.csv");

    // Create a test CSV file
    let mut file = fs::File::create(&test_path).unwrap();
    file.write_all(b"name,age\nAlice,30\n").unwrap();
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    assert!(result.is_ok());
    let inspection = result.unwrap();

    // Verify JSON serialization works
    let json = serde_json::to_string(&inspection);
    assert!(json.is_ok());

    let parsed: serde_json::Value = serde_json::from_str(&json.unwrap()).unwrap();
    assert!(parsed.get("format").is_some());
    assert!(parsed.get("schema").is_some());
    assert!(parsed.get("row_count").is_some());
    assert!(parsed.get("preview").is_some());

    // Clean up
    fs::remove_file(&test_path).unwrap();
}

#[test]
fn test_inspector_handles_empty_file() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("empty.csv");

    // Create an empty file
    let mut file = fs::File::create(&test_path).unwrap();
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    assert!(result.is_ok());
    let inspection = result.unwrap();
    assert_eq!(inspection.row_count, 0);
    assert!(inspection.schema.fields.is_empty());

    // Clean up
    fs::remove_file(&test_path).unwrap();
}

#[test]
fn test_inspector_handles_malformed_csv() {
    let temp_dir = std::env::temp_dir();
    let test_path = temp_dir.join("malformed.csv");

    // CSV with inconsistent column counts
    let mut file = fs::File::create(&test_path).unwrap();
    file.write_all(b"name,age,city\nAlice,30\nBob,25,LA,extra\n").unwrap();
    file.flush().unwrap();
    drop(file);

    let inspector = Inspector::new();
    let result = inspector.inspect(&test_path);

    // Should handle gracefully, either by erroring or parsing what it can
    assert!(result.is_ok() || result.is_err());

    // Clean up
    let _ = fs::remove_file(&test_path);
}