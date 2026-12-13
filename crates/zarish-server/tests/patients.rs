#![allow(missing_docs)]
#![allow(clippy::expect_used)]

use axum::{body::Body, http::Request};
use tower::ServiceExt;
use uuid::Uuid;
use zarish_server::{config::Config, routes::app, state::AppState};

fn patient_request(path: &str, method: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(
            "authorization",
            "Bearer role=practitioner scope=patient:write patient:read",
        )
        .header("content-type", "application/json")
        .header("idempotency-key", "synthetic-registration-001")
        .body(Body::from(body.to_owned()))
        .expect("test request is valid")
}

#[tokio::test]
async fn registers_and_reads_back_a_synthetic_patient() {
    let patient_id = Uuid::now_v7();
    let request_body = format!(
        r#"{{"patientId":"{patient_id}","identifiers":[{{"system":"https://zarishhealth.github.io/fhir/sid/synthetic-mrn","value":"SYN-MRN-0001","type":"mrn"}}],"displayName":"SYNTHETIC-PATIENT-0001","origin":"synthetic-demo","registrationCategory":"synthetic-registration","siteCode":"SYNTHETIC-SITE-001"}}"#
    );
    let state = AppState::new(Config::default()).mark_ready();
    let application = app(state);

    let created = application
        .clone()
        .oneshot(patient_request("/api/v1/patients", "POST", &request_body))
        .await
        .expect("registration response");
    assert_eq!(created.status(), axum::http::StatusCode::CREATED);

    let read = application
        .oneshot(patient_request(&format!("/api/v1/patients/{patient_id}"), "GET", ""))
        .await
        .expect("read response");
    assert_eq!(read.status(), axum::http::StatusCode::OK);
}

#[tokio::test]
async fn rejects_registration_without_the_required_scope() {
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/patients")
        .header("authorization", "Bearer role=auditor scope=patient:read")
        .header("content-type", "application/json")
        .header("idempotency-key", "synthetic-registration-002")
        .body(Body::from(format!(
            r#"{{"patientId":"{}","identifiers":[{{"system":"https://zarishhealth.github.io/fhir/sid/synthetic-mrn","value":"SYN-MRN-0002","type":"mrn"}}],"displayName":"SYNTHETIC-PATIENT-0002","origin":"synthetic-demo","registrationCategory":"synthetic-registration","siteCode":"SYNTHETIC-SITE-001"}}"#,
            Uuid::now_v7()
        )))
        .expect("test request is valid");

    let response = app(AppState::new(Config::default()).mark_ready())
        .oneshot(request)
        .await
        .expect("forbidden response");
    assert_eq!(response.status(), axum::http::StatusCode::FORBIDDEN);
}
