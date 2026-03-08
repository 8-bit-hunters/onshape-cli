use clap::Parser;
use onshape_api::configuration::Config;
use schemars::schema_for;

/// A simple command-line tool to generate a JSON Schema for the project's
/// configuration file.
///
/// This program generates the schema and prints it to standard output
/// as a JSON string.
///
/// To generate the scema file, run:
/// `cargo run --bin generate_schema > config.schema.json`
#[derive(Parser, Debug)]
struct Args {}

fn main() {
    let _ = Args::parse();

    let schema = schema_for!(Config);

    let schema_json =
        serde_json::to_string_pretty(&schema).expect("Failed to serialize schema to JSON");

    println!("{}", schema_json);
}
