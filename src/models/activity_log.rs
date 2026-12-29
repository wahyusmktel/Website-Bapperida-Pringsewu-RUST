use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct ActivityLog {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub action: String,
    pub description: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub properties: Option<Value>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl ActivityLog {
    pub async fn record(
        action: impl Into<String>,
        description: impl Into<String>,
        user_id: Option<Uuid>,
        ip_address: Option<String>,
        user_agent: Option<String>,
        properties: Option<Value>,
    ) {
        let _ = create!(ActivityLog {
            user_id,
            action: action.into(),
            description: description.into(),
            ip_address,
            user_agent,
            properties,
            created_by: user_id,
            updated_by: user_id,
        })
        .await;
    }
}
