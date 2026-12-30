use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct SupportTicket {
    pub id: Uuid,
    pub ticket_code: String,
    pub subject: String,
    #[default]
    pub category: String,
    #[default]
    pub priority: String,
    #[default]
    pub status: String,
    pub sender_user_id: Uuid,
    pub sender_name: String,
    pub sender_role: String,
    pub sender_district: Option<String>,
    pub sender_village: Option<String>,
    pub target_role: String,
    pub target_district: Option<String>,
    pub target_village: Option<String>,
    pub target_user_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct SupportTicketMessage {
    pub id: Uuid,
    pub ticket_id: Uuid,
    pub sender_user_id: Uuid,
    pub sender_name: String,
    pub sender_role: String,
    pub body: String,
    pub attachment_path: Option<String>,
    pub attachment_name: Option<String>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}
