//! Command line parsing for the formatter binary.

use crate::format::{decimals_for, unit_decimals, MAX_DECIMALS};

/// Resolved options for a single conversion.
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub amount: String,
    pub input_decimals: u32,
    pub unit: String,
    pub decimals: u32,
    pub trim: bool,
}

/// Things that can go wrong before the amount is parsed.
#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    Help,
    MissingAmount,
    MissingValue(String),
    UnknownFlag(String),
    UnknownUnit(String),
    BadDecimals(String),
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::Help => write!(f, "usage: weifmt <amount> [options]"),
            CliError::MissingAmount => write!(f, "no amount given"),
            CliError::MissingValue(flag) => write!(f, "{} needs a value", flag),
            CliError::UnknownFlag(flag) => write!(f, "unknown flag {}", flag),
            CliError::UnknownUnit(unit) => write!(f, "unknown unit {}", unit),
            CliError::BadDecimals(value) => write!(f, "bad decimals value {}", value),
        }
    }
}

/// Full help text, including the denomination table.
pub fn help_text() -> String {
    let mut units: Vec<(&str, u32)> = unit_decimals().into_iter().collect();
    units.sort_by_key(|(_, decimals)| *decimals);
    let table: Vec<String> = units
        .iter()
        .map(|(name, decimals)| format!("{} ({})", name, decimals))
        .collect();
    format!(
        "weifmt - format wei amounts as decimal strings\n\n\
usage: weifmt <amount> [options]\n\n\
options:\n\
  -u, --unit <name>     output denomination [default: ether]\n\
  -d, --decimals <n>    override output decimals (max {})\n\
      --from <name>     treat the amount as this denomination [default: wei]\n\
      --keep-zeros      do not trim trailing fractional zeros\n\
  -h, --help            show this text\n\n\
units: {}",
        MAX_DECIMALS,
        table.join(", ")
    )
}

fn resolve_unit(unit: &str) -> Result<u32, CliError> {
    decimals_for(unit).ok_or_else(|| CliError::UnknownUnit(unit.to_string()))
}

/// Parses the raw argument list, without the program name.
pub fn parse_args(args: &[String]) -> Result<Config, CliError> {
    let mut unit = String::from("ether");
    let mut from: Option<String> = None;
    let mut decimals: Option<u32> = None;
    let mut trim = true;
    let mut amount: Option<String> = None;
    let mut index = 0;

    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "-h" | "--help" => return Err(CliError::Help),
            "-u" | "--unit" | "-d" | "--decimals" | "--from" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| CliError::MissingValue(arg.to_string()))?
                    .clone();
                match arg {
                    "-u" | "--unit" => unit = value,
                    "--from" => from = Some(value),
                    _ => {
                        let parsed: u32 = value
                            .parse()
                            .map_err(|_| CliError::BadDecimals(value.clone()))?;
                        if parsed > MAX_DECIMALS {
                            return Err(CliError::BadDecimals(value));
                        }
                        decimals = Some(parsed);
                    }
                }
            }
            "--keep-zeros" => trim = false,
            other
                if other.starts_with('-')
                    && other.len() > 1
                    && !other.as_bytes()[1].is_ascii_digit() =>
            {
                return Err(CliError::UnknownFlag(other.to_string()));
            }
            other => {
                if amount.is_some() {
                    return Err(CliError::UnknownFlag(other.to_string()));
                }
                amount = Some(other.to_string());
            }
        }
        index += 1;
    }

    let amount = amount.ok_or(CliError::MissingAmount)?;
    let input_decimals = match from {
        Some(ref name) => resolve_unit(name)?,
        None => 0,
    };
    let decimals = match decimals {
        Some(value) => value,
        None => resolve_unit(&unit)?,
    };
    Ok(Config {
        amount,
        input_decimals,
        unit,
        decimals,
        trim,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn defaults_to_ether() {
        let config = parse_args(&args(&["1234500000000000000"])).unwrap();
        assert_eq!(config.decimals, 18);
        assert_eq!(config.input_decimals, 0);
        assert!(config.trim);
    }

    #[test]
    fn reads_unit_and_decimals() {
        let config = parse_args(&args(&["2500000000", "--unit", "gwei"])).unwrap();
        assert_eq!(config.unit, "gwei");
        assert_eq!(config.decimals, 9);
    }

    #[test]
    fn keep_zeros_disables_trim() {
        let config = parse_args(&args(&["1", "--from", "ether", "--keep-zeros"])).unwrap();
        assert_eq!(config.input_decimals, 18);
        assert!(!config.trim);
    }

    #[test]
    fn decimals_override_wins() {
        let config = parse_args(&args(&["1", "--unit", "gwei", "--decimals", "6"])).unwrap();
        assert_eq!(config.decimals, 6);
    }

    #[test]
    fn rejects_unknown_unit() {
        let error = parse_args(&args(&["1", "--unit", "szabo"])).unwrap_err();
        assert_eq!(error, CliError::UnknownUnit("szabo".to_string()));
    }

    #[test]
    fn rejects_overflowing_decimals() {
        let error = parse_args(&args(&["1", "--decimals", "99"])).unwrap_err();
        assert_eq!(error, CliError::BadDecimals("99".to_string()));
    }
}
