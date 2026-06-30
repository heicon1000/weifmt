//! weifmt - render wei amounts as decimal denomination strings.

mod cli;
mod format;

use std::env;
use std::process::ExitCode;

use cli::{parse_args, CliError};
use format::{format_units, parse_units};

enum Failure {
    Help(String),
    Message(String),
}

fn run(args: &[String]) -> Result<String, Failure> {
    let config = match parse_args(args) {
        Ok(config) => config,
        Err(CliError::Help) => return Err(Failure::Help(cli::help_text())),
        Err(error) => return Err(Failure::Message(error.to_string())),
    };
    let wei = parse_units(&config.amount, config.input_decimals)
        .map_err(|error| Failure::Message(error.to_string()))?;
    let rendered = format_units(wei, config.decimals, config.trim);
    Ok(format!("{} {}", rendered, config.unit))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(line) => {
            println!("{}", line);
            ExitCode::SUCCESS
        }
        Err(Failure::Help(text)) => {
            println!("{}", text);
            ExitCode::SUCCESS
        }
        Err(Failure::Message(text)) => {
            eprintln!("error: {}", text);
            ExitCode::from(2)
        }
    }
}
