//! every date is RFC 3339 in JSON: one test per date field

use dtz_core::models::{
    CertificateInfo, Chat, ChatResponseMessage, ChatTimelineInner, ContextResponse,
    CreateTaskRequest, ListChat200ResponseInner, StorageCredentials, TaskRun, Validity,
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
fn list_chat200_response_inner_last_update_is_rfc3339() {
    assert_rfc3339::<ListChat200ResponseInner>(json!({}), "lastUpdate");
    assert_optional::<ListChat200ResponseInner>(json!({}), "lastUpdate");
}

fn certificate_info() -> Value {
    json!({"host": "example.com", "contextId": "context-d8b951fb-01b4-45e6-875e-0d110de35c6e", "validFrom": AT, "validTo": AT})
}

#[test]
fn certificate_info_valid_from_is_rfc3339() {
    assert_rfc3339::<CertificateInfo>(certificate_info(), "validFrom");
}

#[test]
fn certificate_info_valid_to_is_rfc3339() {
    assert_rfc3339::<CertificateInfo>(certificate_info(), "validTo");
}

fn task_run() -> Value {
    json!({"executionId": "execution-d8b951fb-01b4-45e6-875e-0d110de35c6e", "taskName": "test", "nodeId": "node-1", "created": AT, "started": AT})
}

#[test]
fn task_run_created_is_rfc3339() {
    assert_rfc3339::<TaskRun>(task_run(), "created");
}

#[test]
fn task_run_started_is_rfc3339() {
    assert_rfc3339::<TaskRun>(task_run(), "started");
}

#[test]
fn chat_timeline_inner_created_is_rfc3339() {
    assert_rfc3339::<ChatTimelineInner>(json!({}), "created");
    assert_optional::<ChatTimelineInner>(json!({}), "created");
}

#[test]
fn context_response_created_is_rfc3339() {
    assert_rfc3339::<ContextResponse>(
        json!({"contextId": "context-d8b951fb-01b4-45e6-875e-0d110de35c6e", "owner": "identity-d8b951fb-01b4-45e6-875e-0d110de35c6e"}),
        "created",
    );
}

#[test]
fn validity_valid_from_is_rfc3339() {
    assert_rfc3339::<Validity>(json!({}), "validFrom");
    assert_optional::<Validity>(json!({}), "validFrom");
}

#[test]
fn validity_valid_to_is_rfc3339() {
    assert_rfc3339::<Validity>(json!({}), "validTo");
    assert_optional::<Validity>(json!({}), "validTo");
}

#[test]
fn chat_response_message_created_is_rfc3339() {
    assert_rfc3339::<ChatResponseMessage>(json!({}), "created");
    assert_optional::<ChatResponseMessage>(json!({}), "created");
}

#[test]
fn storage_credentials_expiration_is_rfc3339() {
    assert_rfc3339::<StorageCredentials>(
        json!({"accessKeyId": "id", "secretAccessKey": "secret", "sessionToken": "token"}),
        "expiration",
    );
}

fn create_task_request() -> Value {
    json!({"taskName": "test", "service": "containers", "requireEcoMode": false, "taskDefinition": {"type": "container", "containerImage": "nginx"}, "earliestStart": AT, "latestStart": AT})
}

#[test]
fn create_task_request_earliest_start_is_rfc3339() {
    assert_rfc3339::<CreateTaskRequest>(create_task_request(), "earliestStart");
}

#[test]
fn create_task_request_latest_start_is_rfc3339() {
    assert_rfc3339::<CreateTaskRequest>(create_task_request(), "latestStart");
}

#[test]
fn chat_created_is_rfc3339() {
    assert_rfc3339::<Chat>(json!({}), "created");
    assert_optional::<Chat>(json!({}), "created");
}
