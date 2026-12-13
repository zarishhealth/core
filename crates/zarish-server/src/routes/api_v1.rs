//! JSON API endpoints for the approved synthetic patient workflow.
#![allow(missing_docs)]

use std::{collections::BTreeMap, sync::Arc};

use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::state::AppState;

/// Base path of the JSON API.
pub const BASE_PATH: &str = "/api/v1";

/// One typed local identifier kept separate from the technical resource ID.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PatientIdentifier {
    pub system: String,
    pub value: String,
    #[serde(rename = "type")]
    pub kind: String,
}

/// Registration payload accepted by the native API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatientRegistrationRequest {
    #[serde(rename = "patientId")]
    pub patient_id: Uuid,
    pub identifiers: Vec<PatientIdentifier>,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(default)]
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    #[serde(default = "default_gender")]
    #[serde(rename = "administrativeGender")]
    pub administrative_gender: String,
    pub origin: String,
    #[serde(rename = "registrationCategory")]
    pub registration_category: String,
    #[serde(rename = "siteCode")]
    pub site_code: String,
}

/// Patient projection returned by the native API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatientRecord {
    #[serde(rename = "patientId")]
    pub patient_id: Uuid,
    pub identifiers: Vec<PatientIdentifier>,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "birthDate")]
    pub birth_date: Option<String>,
    #[serde(rename = "administrativeGender")]
    pub administrative_gender: String,
    pub origin: String,
    #[serde(rename = "registrationCategory")]
    pub registration_category: String,
    #[serde(rename = "siteCode")]
    pub site_code: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct PatientSearch {
    pub query: Option<String>,
    #[serde(rename = "identifier_system")]
    pub identifier_system: Option<String>,
    #[serde(rename = "identifier_value")]
    pub identifier_value: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct PatientPage {
    pub items: Vec<PatientRecord>,
    pub pagination: Pagination,
}

#[derive(Debug, Serialize)]
pub struct Pagination {
    #[serde(rename = "nextCursor")]
    pub next_cursor: Option<String>,
    #[serde(rename = "hasMore")]
    pub has_more: bool,
}

#[derive(Debug, Serialize)]
struct Problem {
    #[serde(rename = "type")]
    problem_type: String,
    title: String,
    status: u16,
    detail: String,
    instance: String,
}

fn default_gender() -> String {
    "unknown".to_owned()
}

fn problem(status: StatusCode, title: &str, detail: &str) -> impl IntoResponse {
    let body = Json(Problem {
        problem_type: "https://zarishhealth.github.io/docs/problems/authorization".to_owned(),
        title: title.to_owned(),
        status: status.as_u16(),
        detail: detail.to_owned(),
        instance: "about:blank".to_owned(),
    });
    (status, [("content-type", "application/problem+json")], body)
}

fn scopes(headers: &HeaderMap) -> Option<Vec<&str>> {
    let value = headers.get("authorization")?.to_str().ok()?;
    let token = value.strip_prefix("Bearer ")?;
    Some(
        token
            .split_whitespace()
            .filter_map(|item| item.strip_prefix("scope=").or(Some(item)))
            .flat_map(|value| value.split(','))
            .filter(|value| value.contains(':'))
            .collect(),
    )
}

fn require_scope(headers: &HeaderMap, required: &str) -> Result<(), axum::response::Response> {
    match scopes(headers) {
        Some(values) if values.contains(&required) => Ok(()),
        Some(_) => Err(problem(
            StatusCode::FORBIDDEN,
            "Forbidden",
            "The caller lacks the required scope.",
        )
        .into_response()),
        None => Err(problem(
            StatusCode::UNAUTHORIZED,
            "Unauthenticated",
            "A valid bearer token is required.",
        )
        .into_response()),
    }
}

fn validate(request: &PatientRegistrationRequest) -> Result<(), &'static str> {
    if request.patient_id.get_version_num() != 7 {
        return Err("patientId must be UUIDv7");
    }
    if request.identifiers.is_empty() || request.identifiers.len() > 4 {
        return Err("identifiers must contain between one and four values");
    }
    if !request.display_name.starts_with("SYNTHETIC-") {
        return Err("displayName must be synthetic");
    }
    if !request.site_code.starts_with("SYNTHETIC-") {
        return Err("siteCode must be synthetic");
    }
    Ok(())
}

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<PatientRegistrationRequest>,
) -> axum::response::Response {
    if let Err(response) = require_scope(&headers, "patient:write") {
        return response;
    }
    let key = headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    if key.is_empty() {
        return problem(
            StatusCode::BAD_REQUEST,
            "Malformed request",
            "Idempotency-Key is required.",
        )
        .into_response();
    }
    if let Err(detail) = validate(&request) {
        return problem(StatusCode::UNPROCESSABLE_ENTITY, "Validation failed", detail).into_response();
    }
    let mut store = state.store.write().await;
    if let Some(existing) = store.idempotency.get(&key) {
        return (StatusCode::OK, Json(existing.clone())).into_response();
    }
    if store.patients.contains_key(&request.patient_id) {
        return problem(
            StatusCode::CONFLICT,
            "Conflict",
            "The patient identifier is already registered.",
        )
        .into_response();
    }
    let record = PatientRecord {
        patient_id: request.patient_id,
        identifiers: request.identifiers,
        display_name: request.display_name,
        birth_date: request.birth_date,
        administrative_gender: request.administrative_gender,
        origin: request.origin,
        registration_category: request.registration_category,
        site_code: request.site_code,
        created_at: Utc::now(),
    };
    store.idempotency.insert(key, record.clone());
    store.patients.insert(record.patient_id, record.clone());
    (StatusCode::CREATED, Json(record)).into_response()
}

pub async fn search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PatientSearch>,
) -> axum::response::Response {
    if let Err(response) = require_scope(&headers, "patient:read") {
        return response;
    }
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let query_text = query.query.map(|value| value.to_ascii_lowercase());
    let store = state.store.read().await;
    let mut items: Vec<_> = store
        .patients
        .values()
        .filter(|patient| {
            let text_matches = query_text
                .as_ref()
                .is_none_or(|needle| patient.display_name.to_ascii_lowercase().contains(needle));
            let identifier_matches = match (&query.identifier_system, &query.identifier_value) {
                (Some(system), Some(value)) => patient
                    .identifiers
                    .iter()
                    .any(|item| &item.system == system && &item.value == value),
                (None, None) => true,
                _ => false,
            };
            text_matches && identifier_matches
        })
        .cloned()
        .collect();
    items.sort_by_key(|patient| patient.patient_id);
    let has_more = items.len() > limit;
    items.truncate(limit);
    Json(PatientPage {
        items,
        pagination: Pagination {
            next_cursor: None,
            has_more,
        },
    })
    .into_response()
}

pub async fn read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(patient_id): Path<Uuid>,
) -> axum::response::Response {
    if let Err(response) = require_scope(&headers, "patient:read") {
        return response;
    }
    let store = state.store.read().await;
    match store.patients.get(&patient_id) {
        Some(record) => (StatusCode::OK, Json(record.clone())).into_response(),
        None => problem(
            StatusCode::NOT_FOUND,
            "Not found",
            "The requested patient was not found.",
        )
        .into_response(),
    }
}

/// Mutable store used by the server boundary. It is intentionally behind a port so SQLite and
/// PostgreSQL adapters can replace it without changing route handlers.
#[derive(Debug, Default)]
pub struct PatientStore {
    pub patients: BTreeMap<Uuid, PatientRecord>,
    pub idempotency: BTreeMap<String, PatientRecord>,
}

/// Shared store handle used by route handlers.
pub type SharedPatientStore = Arc<tokio::sync::RwLock<PatientStore>>;
