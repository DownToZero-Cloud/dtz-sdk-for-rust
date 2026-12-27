//! every date is RFC 3339 in JSON: one test per date field

use dtz_billing::models::{Consumption, GetStats200Response};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

const AT: &str = "2026-12-27T17:00:00.123456Z";

/// `field` of `sample` is read from AT and written as the same text again
fn assert_rfc3339<T: Serialize + DeserializeOwned>(mut sample: Value, field: &str) {
    sample[field] = json!(AT);
    let read: T = serde_json::from_value(sample).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap()[field], AT);
}

/// a missing `field` is read as no date and is left out again
fn assert_optional<T: Serialize + DeserializeOwned>(mut sample: Value, field: &str) {
    sample.as_object_mut().unwrap().remove(field);
    let read: T = serde_json::from_value(sample).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap().get(field), None);
}

#[test]
fn consumption_interval_start_is_rfc3339() {
    assert_rfc3339::<Consumption>(
        json!({"service": "containers", "contextId": "context-d8b951fb-01b4-45e6-875e-0d110de35c6e", "intervalEnd": AT, "values": []}),
        "intervalStart",
    );
}

#[test]
fn get_stats200_response_last_updated_is_rfc3339() {
    assert_rfc3339::<GetStats200Response>(json!({}), "lastUpdated");
    assert_optional::<GetStats200Response>(json!({}), "lastUpdated");
}
