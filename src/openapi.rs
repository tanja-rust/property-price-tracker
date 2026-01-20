use utoipa::OpenApi;

use crate::in_models::property_input::{PropertyInput, PropertyMarketTypeInput};
use crate::out_models::property_response::{PriceSnapshotResponse, PropertyResponse};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::property_handler::create_property,
        crate::handlers::property_handler::get_property,
    ),
    components(
        schemas(
            PropertyInput,
            PropertyMarketTypeInput,
            PropertyResponse,
            PriceSnapshotResponse
        )
    ),
    security(
        ("ApiKeyAuth" = [])
    ),
    tags(
        (name = "Property", description = "Property management endpoints")
    )
)]
pub struct ApiDoc;
