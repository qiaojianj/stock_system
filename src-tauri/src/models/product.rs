use serde::{Deserialize, Serialize};
use chrono::NaiveDateTime;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub sku: String,
    pub barcode: String,
    pub category: String,
    pub unit: String,
    pub spec: String,
    pub model: String,
    pub brand: String,
    pub color: String,
    pub weight: String,
    pub origin: String,
    pub shelf_life: String,
    pub cost_price: f64,
    pub sell_price: f64,
    pub min_stock: i64,
    pub max_stock: i64,
    pub remark: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Deserialize)]
pub struct NewProduct {
    pub name: String,
    pub code: String,
    pub sku: String,
    pub barcode: String,
    pub category: String,
    pub unit: String,
    pub spec: String,
    pub model: String,
    pub brand: String,
    pub color: String,
    pub weight: String,
    pub origin: String,
    pub shelf_life: String,
    pub cost_price: f64,
    pub sell_price: f64,
    pub min_stock: i64,
    pub max_stock: i64,
    pub remark: String,
}
