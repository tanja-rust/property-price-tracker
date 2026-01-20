use crate::app::state::AppState;
use crate::in_models::PropertyInput;
use crate::out_models::property_response::{PriceSnapshotResponse, PropertyResponse};
use crate::repositories::PropertyRepository;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use uuid::Uuid;

use serde::Serialize;

#[derive(Serialize)]
pub struct PropertyOut<T> {
    pub data: T,
}

#[utoipa::path(
    post,
    path = "/api/property",
    request_body = PropertyInput,
    responses(
        (status = 201, description = "Property created", body = String),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Property"
)]
pub async fn create_property(
    State(state): State<AppState>,
    Json(payload): Json<PropertyInput>,
) -> Result<(StatusCode, Json<PropertyOut<String>>), (StatusCode, Json<PropertyOut<String>>)> {
    let id = PropertyRepository::create(&state.db, payload)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(PropertyOut {
                    data: format!("DB error: {}", e),
                }),
            )
        })?;

    Ok((
        StatusCode::CREATED,
        Json(PropertyOut {
            data: id.to_string(),
        }),
    ))
}

#[utoipa::path(
    get,
    path = "/api/property/{id}",
    params(
        ("id" = Uuid, Path, description = "Property ID")
    ),
    responses(
        (status = 200, description = "Property found", body = PropertyResponse),
        (status = 404, description = "Property not found"),
        (status = 401, description = "Unauthorized")
    ),
    tag = "Property"
)]
pub async fn get_property(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PropertyResponse>, StatusCode> {
    let result = PropertyRepository::find_by_id(&state.db, id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let (property, price) = result.ok_or(StatusCode::NOT_FOUND)?;

    let response = PropertyResponse {
        id: property.id,
        external_id: property.external_id,
        title: property.title,
        description: property.description,
        sqm: property.sqm,
        city: property.city,
        municipality: property.municipality,
        market_type: property.market_type,
        listed_at: property.listed_at,
        latest_price: price.map(|p| PriceSnapshotResponse {
            amount: p.price_amount,
            currency: p.currency,
            snapshot_at: p.snapshot_at,
        }),
    };

    Ok(Json(response))
}
