//! Lenient deserialization of plain dates.
//!
//! Block data is validated by dbx-core with `%Y-%m-%d`, which accepts unpadded months and days
//! (`2025-1-5`). jiff's own serde impl only accepts the padded form, so dates coming from block
//! data go through these helpers instead.

use jiff::civil::Date;
use serde::{Deserialize, Deserializer};

const DATE_FORMAT: &str = "%Y-%m-%d";

/// Parses `YYYY-MM-DD`, tolerating unpadded months and days.
pub fn parse(value: &str) -> Result<Date, jiff::Error> {
    Date::strptime(DATE_FORMAT, value)
}

/// `deserialize_with` for a required [`Date`].
pub fn required<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Date, D::Error> {
    let value = String::deserialize(deserializer)?;
    parse(&value).map_err(serde::de::Error::custom)
}

/// `deserialize_with` for an optional [`Date`]; combine with `#[serde(default)]`.
pub fn optional<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Date>, D::Error> {
    match Option::<String>::deserialize(deserializer)? {
        Some(value) => parse(&value).map(Some).map_err(serde::de::Error::custom),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Probe {
        #[serde(deserialize_with = "required")]
        at: Date,
        #[serde(default, deserialize_with = "optional")]
        until: Option<Date>,
    }

    #[test]
    fn accepts_padded_and_unpadded_dates() {
        let probe: Probe =
            serde_json::from_str(r#"{"at":"2025-1-5","until":"2025-01-06"}"#).unwrap();
        assert_eq!(probe.at, jiff::civil::date(2025, 1, 5));
        assert_eq!(probe.until, Some(jiff::civil::date(2025, 1, 6)));
    }

    #[test]
    fn missing_and_null_optional_dates_are_none() {
        let missing: Probe = serde_json::from_str(r#"{"at":"2025-01-05"}"#).unwrap();
        let null: Probe = serde_json::from_str(r#"{"at":"2025-01-05","until":null}"#).unwrap();
        assert_eq!(missing.until, None);
        assert_eq!(null.until, None);
    }

    #[test]
    fn rejects_impossible_dates() {
        assert!(serde_json::from_str::<Probe>(r#"{"at":"2025-02-30"}"#).is_err());
    }
}
