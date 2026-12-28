use chrono::{DateTime, Utc};
use ulid::Ulid;
use validator::Validate;

use crate::domain::model::{Email, Nid};

#[derive(Debug, Clone, PartialEq, Eq, Validate)]
pub struct Customer {
    pub id: Ulid,
    #[validate(length(min = 3))]
    pub name: String,
    pub nid: Nid,
    pub email: Email,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
