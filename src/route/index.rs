use axum::Json;
use serde_json::json;

pub async fn home() -> Json<serde_json::Value> {
    Json(json!({
        "test": "mode"
    }))
}
