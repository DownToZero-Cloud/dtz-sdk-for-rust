//! every date is RFC 3339 in JSON: one test per date field

use dtz_observability::models::MetricQueryRequest;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

const AT: &str = "2026-12-27T17:00:00.123456Z";

/// `field` of `sample` is read from AT and written as the same text again
fn assert_rfc3339<T: Serialize + DeserializeOwned>(mut sample: Value, field: &str) {
    sample[field] = json!(AT);
    let read: T = serde_json::from_value(sample).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap()[field], AT);
}

fn metric_query_request() -> Value {
    json!({"name": "up", "start": AT, "end": AT})
}

#[test]
fn metric_query_request_start_is_rfc3339() {
    assert_rfc3339::<MetricQueryRequest>(metric_query_request(), "start");
}

#[test]
fn metric_query_request_end_is_rfc3339() {
    assert_rfc3339::<MetricQueryRequest>(metric_query_request(), "end");
}
