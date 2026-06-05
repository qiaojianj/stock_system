use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct StorageLocation {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub parent_id: Option<i64>,
    pub location_type: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewStorageLocation {
    pub name: String,
    pub code: String,
    pub description: Option<String>,
    pub parent_id: Option<i64>,
    pub location_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StorageLocationTree {
    pub id: i64,
    pub name: String,
    pub code: String,
    pub location_type: String,
    pub children: Vec<StorageLocationTree>,
}