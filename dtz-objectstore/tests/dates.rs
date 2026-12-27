//! every date is RFC 3339 in JSON: one test per date field

use dtz_objectstore::models::ObjectMetadata;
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

fn object_metadata() -> Value {
    json!({"id": "1", "key": "file.txt", "size": 1, "lastModified": AT, "lastAccessed": AT})
}

#[test]
fn object_metadata_last_modified_is_rfc3339() {
    assert_rfc3339::<ObjectMetadata>(object_metadata(), "lastModified");
}

#[test]
fn object_metadata_last_accessed_is_rfc3339() {
    assert_rfc3339::<ObjectMetadata>(object_metadata(), "lastAccessed");
}

#[test]
fn object_metadata_expiration_is_rfc3339() {
    assert_rfc3339::<ObjectMetadata>(object_metadata(), "expiration");
    assert_optional::<ObjectMetadata>(object_metadata(), "expiration");
}
