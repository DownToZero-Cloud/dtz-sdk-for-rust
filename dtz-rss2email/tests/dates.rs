//! every date is RFC 3339 in JSON: one test per date field

use dtz_rss2email::models::Feed;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

const AT: &str = "2026-12-27T17:00:00.123456Z";

/// `field` of `sample` is read from AT and written as the same text again
fn assert_rfc3339<T: Serialize + DeserializeOwned>(mut sample: Value, field: &str) {
    sample[field] = json!(AT);
    let read: T = serde_json::from_value(sample).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap()[field], AT);
}

fn feed() -> Value {
    json!({"id": "feed-d8b951fb-01b4-45e6-875e-0d110de35c6e", "url": "https://example.com", "enabled": true, "name": "test", "lastCheck": AT, "lastDataFound": AT})
}

#[test]
fn feed_last_check_is_rfc3339() {
    assert_rfc3339::<Feed>(feed(), "lastCheck");
}

#[test]
fn feed_last_data_found_is_rfc3339() {
    assert_rfc3339::<Feed>(feed(), "lastDataFound");
}
