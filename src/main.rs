//! weifmt - early skeleton, formatter inlined.

use std::env;
use std::process::ExitCode;

fn format_ether(value: u128) -> String {
    let scale = 10u128.pow(18);
    let whole = value / scale;
    let fraction = value % scale;
    format!("{}.{}", whole, fraction)
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let raw = match args.next() {
        Some(value) => value,
        None => {
            eprintln!("error: no amount given");
            return ExitCode::from(2);
        }
    };
    match raw.parse::<u128>() {
        Ok(wei) => {
            println!("{} ether", format_ether(wei));
            ExitCode::SUCCESS
        }
        Err(_) => {
            eprintln!("error: amount is not an integer");
            ExitCode::from(2)
        }
    }
}
