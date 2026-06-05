use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transaction {
    pub id: i64,
    pub product_id: i64,
    pub transaction_type: String,
    pub quantity: i64,
    pub before_quantity: i64,
    pub after_quantity: i64,
    pub storage_location_id: Option<i64>,
    pub reason: String,
    pub operator: String,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct NewTransaction {
    pub product_id: i64,
    pub transaction_type: String,
    pub quantity: i64,
    pub storage_location_id: Option<i64>,
    pub reason: String,
    pub operator: String,
}