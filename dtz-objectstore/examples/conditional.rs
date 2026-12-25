//! conditional requests: claim something once, change an object only if
//! nobody else did, and hold a lease that ends by itself

use dtz::objectstore::apis::{
    DeleteObjectHeaders, Error, PutObjectHeaders, delete_object, get_object, put_object,
};

/// 412: the condition was not met, nothing was written or deleted
fn condition_failed<T>(err: &Error<T>) -> bool {
    matches!(err, Error::ResponseError(resp) if resp.status.as_u16() == 412)
}

/// writes the marker `key` only if it does not exist; true for the one
/// caller that came first
async fn claim_once(config: &dtz::Configuration, key: &str) -> bool {
    let headers = PutObjectHeaders {
        if_none_match: Some("*".to_string()),
        x_dtz_expire_in: Some("P7D".to_string()),
        ..Default::default()
    };
    match put_object(config, key, Some(b"claimed".to_vec()), Some(headers)).await {
        Ok(_) => true,
        Err(Error::ResponseError(resp)) if resp.status.as_u16() == 412 => false,
        Err(err) => panic!("claim of {key} failed: {err}"),
    }
}

/// reads a JSON document, changes it and writes it back, as often as it
/// takes until no other writer came in between
async fn update_if_unchanged(config: &dtz::Configuration, key: &str) {
    loop {
        let response = get_object(config, key, None).await.unwrap();
        let etag = response.headers()["etag"].to_str().unwrap().to_string();
        let mut settings: serde_json::Value =
            serde_json::from_slice(&response.bytes().await.unwrap()).unwrap();
        settings["maintenance"] = true.into();

        let headers = PutObjectHeaders {
            if_match: Some(etag),
            ..Default::default()
        };
        let body = serde_json::to_vec(&settings).unwrap();
        match put_object(config, key, Some(body), Some(headers)).await {
            Ok(_) => return,
            Err(err) if condition_failed(&err) => continue,
            Err(err) => panic!("update of {key} failed: {err}"),
        }
    }
}

/// takes the lease `key` for a minute, renews it once and gives it back
async fn hold_lease(config: &dtz::Configuration, key: &str) {
    // unique for this holder: the ETag names the content, not the write
    let me = format!(
        "{}-{:?}",
        std::process::id(),
        std::time::SystemTime::now()
    );

    // take it, only if nobody holds it
    let headers = PutObjectHeaders {
        if_none_match: Some("*".to_string()),
        x_dtz_expire_in: Some("PT60S".to_string()),
        ..Default::default()
    };
    let etag = match put_object(config, key, Some(me.clone().into_bytes()), Some(headers)).await {
        Ok(headers) => headers["etag"].to_str().unwrap().to_string(),
        Err(err) if condition_failed(&err) => {
            println!("somebody else holds the lease");
            return;
        }
        Err(err) => panic!("taking the lease failed: {err}"),
    };

    // ... work ...

    // renew it, only if it is still ours
    let headers = PutObjectHeaders {
        if_match: Some(etag.clone()),
        x_dtz_expire_in: Some("PT60S".to_string()),
        ..Default::default()
    };
    match put_object(config, key, Some(me.into_bytes()), Some(headers)).await {
        Ok(_) => println!("lease renewed"),
        Err(err) if condition_failed(&err) => {
            println!("lease lost, stop working");
            return;
        }
        Err(err) => panic!("renewing the lease failed: {err}"),
    }

    // ... more work ...

    // give it back
    let headers = DeleteObjectHeaders {
        if_match: Some(etag),
        ..Default::default()
    };
    match delete_object(config, key, Some(headers)).await {
        Ok(()) => println!("lease released"),
        Err(err) if condition_failed(&err) => println!("lease was already gone"),
        Err(err) => panic!("releasing the lease failed: {err}"),
    }
}

#[tokio::main]
async fn main() {
    let api_key = std::env::var("DTZ_API_KEY").expect("DTZ_API_KEY must be set");
    let config = dtz::Configuration {
        api_key: Some(api_key),
        ..Default::default()
    };
    if !claim_once(&config, "processed/order-4711").await {
        println!("order-4711 was already claimed");
    }
    update_if_unchanged(&config, "config/settings.json").await;
    hold_lease(&config, "leases/nightly-report").await;
}
