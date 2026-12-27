//! every date is RFC 3339 in JSON: one test per date field

use dtz_identity::models::{
    ListAuthentication200ResponseApiKeyAuthInner, OauthRegister200Response,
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
fn list_authentication200_response_api_key_auth_inner_created_at_is_rfc3339() {
    assert_rfc3339::<ListAuthentication200ResponseApiKeyAuthInner>(json!({}), "createdAt");
    assert_optional::<ListAuthentication200ResponseApiKeyAuthInner>(json!({}), "createdAt");
}

#[test]
fn list_authentication200_response_api_key_auth_inner_last_used_at_is_rfc3339() {
    assert_rfc3339::<ListAuthentication200ResponseApiKeyAuthInner>(json!({}), "lastUsedAt");
    assert_optional::<ListAuthentication200ResponseApiKeyAuthInner>(json!({}), "lastUsedAt");
}

#[test]
fn oauth_register200_response_client_id_issued_at_is_rfc3339() {
    assert_rfc3339::<OauthRegister200Response>(json!({}), "client_id_issued_at");
    assert_optional::<OauthRegister200Response>(json!({}), "client_id_issued_at");
}

#[test]
fn oauth_register200_response_client_secret_expires_at_is_rfc3339() {
    assert_rfc3339::<OauthRegister200Response>(json!({}), "client_secret_expires_at");
    assert_optional::<OauthRegister200Response>(json!({}), "client_secret_expires_at");
}
