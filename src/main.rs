//! weifmt - render wei amounts as decimal denomination strings.

mod format;

use std::env;
use std::process::ExitCode;

use format::{format_units, parse_units};

fn run(args: &[String]) -> Result<String, String> {
    let raw = args.first().ok_or_else(|| String::from("no amount given"))?;
    let wei = parse_units(raw, 0).map_err(|error| error.to_string())?;
    Ok(format!("{} ether", format_units(wei, 18, true)))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(line) => {
            println!("{}", line);
            ExitCode::SUCCESS
        }
        Err(text) => {
            eprintln!("error: {}", text);
            ExitCode::from(2)
        }
    }
}
