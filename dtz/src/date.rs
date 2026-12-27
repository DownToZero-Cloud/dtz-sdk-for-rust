//! dates that may lie further in the future than [`Timestamp`] can hold
//!
//! [`Timestamp`] ends at `9999-12-30T22:00:00Z`. "Never expires" is often
//! written as a later date, `9999-12-31T23:59:59Z` for example, and such dates
//! are stored. Read here, every date after [`FOREVER`] is [`FOREVER`]; read by
//! [`Timestamp`] itself, it is an error.
//!
//! ```
//! #[derive(serde::Deserialize)]
//! struct Validity {
//!     #[serde(deserialize_with = "dtz::date::deserialize")]
//!     from: jiff::Timestamp,
//!     #[serde(default, deserialize_with = "dtz::date::deserialize_option")]
//!     to: Option<jiff::Timestamp>,
//! }
//! ```
use jiff::{Error, Timestamp, fmt::temporal::Pieces};
use serde::{Deserialize, Deserializer, de};
use std::borrow::Cow;

/// `9999-12-30T00:00:00Z`, the date that stands for "never"
pub const FOREVER: Timestamp = Timestamp::constant(253_402_128_000, 0);

/// the RFC 3339 date `text`, at most [`FOREVER`]
pub fn parse(text: &str) -> Result<Timestamp, Error> {
    match text.parse::<Timestamp>() {
        Ok(at) => Ok(at.min(FOREVER)),
        Err(_) if after_the_last_day(text) => Ok(FOREVER),
        Err(err) => Err(err),
    }
}

/// `second` after 1970, at most [`FOREVER`]
pub fn from_second(second: i64) -> Result<Timestamp, Error> {
    Timestamp::from_second(second.min(FOREVER.as_second()))
}

/// whether `text`, which [`Timestamp`] refused, is a date too late for it
fn after_the_last_day(text: &str) -> bool {
    // a year of more than four digits is written with a sign: +10000-01-01T…
    if let Some((year, rest)) = text.strip_prefix('+').and_then(|text| text.split_once('-')) {
        return year.len() > 4
            && year.bytes().all(|digit| digit.is_ascii_digit())
            && year.trim_start_matches('0').len() > 4
            && after_the_last_day_of_9999(&format!("9999-{rest}"));
    }
    after_the_last_day_of_9999(text)
}

/// whether `text` is a full date with an offset in the year 9999
fn after_the_last_day_of_9999(text: &str) -> bool {
    Pieces::parse(text).is_ok_and(|pieces| {
        pieces.date().year() == 9999 && pieces.time().is_some() && pieces.offset().is_some()
    })
}

/// for `#[serde(deserialize_with = "dtz::date::deserialize")]`
pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Timestamp, D::Error> {
    let text = Cow::<str>::deserialize(deserializer)?;
    parse(&text).map_err(de::Error::custom)
}

/// for `#[serde(default, deserialize_with = "dtz::date::deserialize_option")]`
pub fn deserialize_option<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Timestamp>, D::Error> {
    Option::<Cow<str>>::deserialize(deserializer)?
        .map(|text| parse(&text).map_err(de::Error::custom))
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn forever_is_the_30th() {
        assert_eq!(FOREVER.to_string(), "9999-12-30T00:00:00Z");
    }

    #[test]
    fn dates_too_late_for_a_timestamp_are_forever() {
        for text in [
            "9999-12-31T00:00:00Z",
            "9999-12-31T00:00:00+00:00",
            "9999-12-31T23:59:59Z",
            "9999-12-31T23:59:59.999999999Z",
            "9999-12-31T23:59:59-12:00",
            "9999-12-30T22:00:01Z",
            "+10000-01-01T00:00:00+00:00",
            "+11026-02-28T17:00:00.123456789+00:00",
            "+262142-12-31T23:59:59Z",
        ] {
            assert!(text.parse::<Timestamp>().is_err(), "{text}");
            assert_eq!(parse(text).unwrap(), FOREVER, "{text}");
        }
    }

    #[test]
    fn a_later_date_never_becomes_the_earlier_one() {
        let last = Timestamp::MAX.to_string();
        assert_eq!(parse(&last).unwrap(), FOREVER);
        assert_eq!(parse("9999-12-30T12:00:00Z").unwrap(), FOREVER);
        assert_eq!(
            parse("9999-12-29T23:59:59Z").unwrap().to_string(),
            "9999-12-29T23:59:59Z"
        );
    }

    #[test]
    fn other_dates_are_read_as_they_are() {
        for (text, utc) in [
            ("2026-12-27T17:00:00.123456Z", "2026-12-27T17:00:00.123456Z"),
            ("2026-12-27T17:00:00+02:00", "2026-12-27T15:00:00Z"),
            ("0001-01-01T00:00:00Z", "0001-01-01T00:00:00Z"),
        ] {
            assert_eq!(parse(text).unwrap().to_string(), utc);
        }
    }

    #[test]
    fn what_is_no_date_stays_an_error() {
        for text in [
            "",
            "never",
            "9999-12-31",
            "9999-12-31T23:59:59",
            "9999-13-31T00:00:00Z",
            "9999-12-32T00:00:00Z",
            "+10000",
            "+10000-01-01",
            "+10000-13-01T00:00:00Z",
            "+12ab5-01-01T00:00:00Z",
            "2026-12-27T25:00:00Z",
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn seconds_end_at_forever() {
        assert_eq!(from_second(0).unwrap(), Timestamp::UNIX_EPOCH);
        // 9999-12-31T23:59:59Z, "no well-defined expiration" of a certificate
        assert_eq!(from_second(253_402_300_799).unwrap(), FOREVER);
        assert_eq!(from_second(i64::MAX).unwrap(), FOREVER);
        assert!(from_second(i64::MIN).is_err());
    }

    #[derive(Deserialize)]
    struct Validity {
        #[serde(deserialize_with = "deserialize")]
        from: Timestamp,
        #[serde(default, deserialize_with = "deserialize_option")]
        to: Option<Timestamp>,
    }

    #[test]
    fn json_fields_are_read_the_same_way() {
        let late = "9999-12-31T00:00:00Z";
        let read: Validity = serde_json::from_value(json!({"from": late, "to": late})).unwrap();
        assert_eq!((read.from, read.to), (FOREVER, Some(FOREVER)));
        // from text, as from a file, and with an escaped character
        let read: Validity =
            serde_json::from_str(r#"{"from": "9999-12-31T00:00:00\u005a"}"#).unwrap();
        assert_eq!((read.from, read.to), (FOREVER, None));
        let read: Validity = serde_json::from_value(json!({"from": late, "to": null})).unwrap();
        assert_eq!(read.to, None);
        assert!(serde_json::from_value::<Validity>(json!({"from": "never"})).is_err());
    }
}
