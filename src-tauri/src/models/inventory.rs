use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Inventory {
    pub id: i64,
    pub product_id: i64,
    pub quantity: i64,
    pub location: String,
    pub storage_location_id: Option<i64>,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InventoryWithProduct {
    pub inventory: Inventory,
    pub product_name: String,
    pub product_sku: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InventoryAlert {
    pub product_id: i64,
    pub product_name: String,
    pub current_quantity: i64,
    pub alert_type: String,
}