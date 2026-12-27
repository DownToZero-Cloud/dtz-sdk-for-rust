//! every date is RFC 3339 in JSON: one test per date field

use dtz_containers::models::{
    Domain, GetJobDefinitions200ResponseInner, Service, Volume, VolumeStats,
};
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
fn domain_created_is_rfc3339() {
    assert_rfc3339::<Domain>(
        json!({"contextId": "context-d8b951fb-01b4-45e6-875e-0d110de35c6e", "name": "example.com", "verified": true}),
        "created",
    );
}

#[test]
fn volume_stats_created_is_rfc3339() {
    assert_rfc3339::<VolumeStats>(json!({"volumeId": "volume-1", "name": "data"}), "created");
}

fn service() -> Value {
    json!({"contextId": "context-d8b951fb-01b4-45e6-875e-0d110de35c6e", "enabled": true, "serviceId": "service-d8b951fb-01b4-45e6-875e-0d110de35c6e", "prefix": "/", "containerImage": "nginx", "created": AT})
}

#[test]
fn service_created_is_rfc3339() {
    assert_rfc3339::<Service>(service(), "created");
}

#[test]
fn service_updated_is_rfc3339() {
    assert_rfc3339::<Service>(service(), "updated");
    assert_optional::<Service>(service(), "updated");
}

#[test]
fn get_job_definitions200_response_inner_created_is_rfc3339() {
    assert_rfc3339::<GetJobDefinitions200ResponseInner>(json!({}), "created");
    assert_optional::<GetJobDefinitions200ResponseInner>(json!({}), "created");
}

#[test]
fn volume_created_is_rfc3339() {
    assert_rfc3339::<Volume>(
        json!({"contextId": "context-d8b951fb-01b4-45e6-875e-0d110de35c6e", "volumeId": "volume-1", "name": "data"}),
        "created",
    );
}
