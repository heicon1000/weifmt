//! Integer-only formatting of wei amounts into decimal denomination strings.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// Largest decimals value the formatter and parser accept.
pub const MAX_DECIMALS: u32 = 38;

const UNIT_TABLE: [(&str, u32); 4] = [
    ("wei", 0),
    ("gwei", 9),
    ("finney", 15),
    ("ether", 18),
];

/// Returns the denomination table as a name to decimals map.
pub fn unit_decimals() -> HashMap<&'static str, u32> {
    UNIT_TABLE.iter().copied().collect()
}

/// Looks up the decimals of a denomination name.
pub fn decimals_for(unit: &str) -> Option<u32> {
    UNIT_TABLE
        .iter()
        .find(|(name, _)| *name == unit)
        .map(|(_, decimals)| *decimals)
}

/// Renders a raw integer amount using `decimals` fractional digits.
///
/// Everything is integer arithmetic, so values above 2^53 keep every digit.
pub fn format_units(value: u128, decimals: u32, trim: bool) -> String {
    let decimals = decimals.min(MAX_DECIMALS);
    if decimals == 0 {
        return value.to_string();
    }
    let scale = 10u128.pow(decimals);
    let whole = value / scale;
    let fraction = value % scale;
    if fraction == 0 {
        return whole.to_string();
    }
    let mut digits = format!("{:0width$}", fraction, width = decimals as usize);
    if trim {
        while digits.ends_with('0') {
            digits.pop();
        }
    }
    format!("{}.{}", whole, digits)
}

/// Errors raised while reading a decimal amount.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    InvalidChar(char),
    TooManyDecimals { limit: u32 },
    Overflow,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "amount is empty"),
            ParseError::InvalidChar(ch) => write!(f, "unexpected character '{}' in amount", ch),
            ParseError::TooManyDecimals { limit } => {
                write!(f, "amount has more than {} decimals", limit)
            }
            ParseError::Overflow => write!(f, "amount does not fit in u128 wei"),
        }
    }
}

impl Error for ParseError {}

/// Reads a decimal string into a raw integer with `decimals` fractional digits.
pub fn parse_units(text: &str, decimals: u32) -> Result<u128, ParseError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ParseError::Empty);
    }
    let decimals = decimals.min(MAX_DECIMALS);
    let (whole, fraction) = match text.split_once('.') {
        Some((left, right)) => (left, right),
        None => (text, ""),
    };
    if fraction.len() > decimals as usize {
        return Err(ParseError::TooManyDecimals { limit: decimals });
    }
    let mut value: u128 = 0;
    for ch in whole.chars() {
        let digit = ch.to_digit(10).ok_or(ParseError::InvalidChar(ch))?;
        value = value.checked_mul(10).ok_or(ParseError::Overflow)?;
        value = value.checked_add(digit as u128).ok_or(ParseError::Overflow)?;
    }
    let scale = 10u128.pow(decimals);
    value = value.checked_mul(scale).ok_or(ParseError::Overflow)?;
    let mut tail: u128 = 0;
    let mut seen: u32 = 0;
    for ch in fraction.chars() {
        let digit = ch.to_digit(10).ok_or(ParseError::InvalidChar(ch))?;
        tail = tail * 10 + digit as u128;
        seen += 1;
    }
    let pad = 10u128.pow(decimals - seen);
    tail = tail.checked_mul(pad).ok_or(ParseError::Overflow)?;
    value.checked_add(tail).ok_or(ParseError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_one_ether() {
        assert_eq!(format_units(1_000_000_000_000_000_000, 18, true), "1");
    }

    #[test]
    fn keeps_fraction_digits() {
        assert_eq!(format_units(1_234_500_000_000_000_000, 18, true), "1.2345");
    }

    #[test]
    fn pads_when_trim_is_off() {
        assert_eq!(
            format_units(1_500_000_000_000_000_000, 18, false),
            "1.500000000000000000"
        );
    }

    #[test]
    fn formats_zero() {
        assert_eq!(format_units(0, 18, true), "0");
    }

    #[test]
    fn caps_decimals_at_max() {
        let rendered = format_units(1, 40, true);
        assert_eq!(rendered.matches('.').count(), 1);
        assert!(rendered.starts_with("0."));
    }

    #[test]
    fn gwei_uses_nine_decimals() {
        assert_eq!(decimals_for("gwei"), Some(9));
        assert_eq!(format_units(2_500_000_000, 9, true), "2.5");
    }

    #[test]
    fn table_is_complete() {
        let table = unit_decimals();
        assert_eq!(table.len(), 4);
        assert_eq!(table.get("ether"), Some(&18));
    }

    #[test]
    fn parses_decimal_input() {
        assert_eq!(parse_units("1.2345", 18), Ok(1_234_500_000_000_000_000));
    }

    #[test]
    fn rejects_too_many_decimals() {
        assert_eq!(
            parse_units("1.0000000001", 9),
            Err(ParseError::TooManyDecimals { limit: 9 })
        );
    }

    #[test]
    fn rejects_bad_characters() {
        assert_eq!(parse_units("12a", 0), Err(ParseError::InvalidChar('a')));
    }

    #[test]
    fn rejects_overflow() {
        assert_eq!(parse_units(&"9".repeat(40), 0), Err(ParseError::Overflow));
    }
}
