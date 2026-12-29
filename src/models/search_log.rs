use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model(table = "search_logs")]
pub struct SearchLog {
    pub id: Uuid,
    #[column("query")]
    pub search_query: String,
    pub normalized_query: String,
    #[default]
    pub results_count: i32,
    #[default]
    pub search_source: String,
    pub ip_address: Option<String>,
    #[default]
    pub location_label: String,
    #[default]
    pub device_type: String,
    pub user_agent: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl SearchLog {
    pub async fn record(
        query: &str,
        results_count: usize,
        search_source: &str,
        ip_address: Option<String>,
        location_label: String,
        device_type: String,
        user_agent: Option<String>,
    ) {
        let trimmed = query.trim();
        if trimmed.chars().count() < 2 {
            return;
        }
        let normalized = trimmed.to_lowercase();
        let _ = create!(SearchLog {
            search_query: trimmed.chars().take(120).collect::<String>(),
            normalized_query: normalized.chars().take(120).collect::<String>(),
            results_count: results_count.min(i32::MAX as usize) as i32,
            search_source: search_source.to_owned(),
            ip_address,
            location_label,
            device_type,
            user_agent,
        })
        .await;
    }
}
