use crate::models::{Inventory, InventoryWithProduct, InventoryAlert};
use crate::db::init_db;
use tauri::AppHandle;


#[tauri::command]
pub fn get_all_inventory(app: AppHandle) -> Result<Vec<InventoryWithProduct>, String> {
    let conn = init_db(&app);
    let mut stmt = conn.prepare(
        "SELECT i.id, i.product_id, i.quantity, i.location, i.storage_location_id, i.updated_at,
                p.name, p.sku
         FROM inventory i
         JOIN products p ON i.product_id = p.id
         ORDER BY i.updated_at DESC"
    ).map_err(|e| e.to_string())?;
    
    let items = stmt.query_map([], |row| {
        Ok(InventoryWithProduct {
            inventory: Inventory {
                id: row.get(0)?,
                product_id: row.get(1)?,
                quantity: row.get(2)?,
                location: row.get(3)?,
                storage_location_id: row.get(4)?,
                updated_at: row.get(5)?,
            },
            product_name: row.get(6)?,
            product_sku: row.get(7)?,
        })
    }).map_err(|e| e.to_string())?;
    
    items.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_inventory_alerts(app: AppHandle) -> Result<Vec<InventoryAlert>, String> {
    let conn = init_db(&app);
    let mut stmt = conn.prepare(
        "SELECT i.product_id, p.name, i.quantity,
                CASE 
                    WHEN i.quantity < p.min_stock THEN 'LOW'
                    WHEN i.quantity > p.max_stock THEN 'HIGH'
                END as alert_type
         FROM inventory i
         JOIN products p ON i.product_id = p.id
         WHERE i.quantity < p.min_stock OR i.quantity > p.max_stock"
    ).map_err(|e| e.to_string())?;
    
    let alerts = stmt.query_map([], |row| {
        Ok(InventoryAlert {
            product_id: row.get(0)?,
            product_name: row.get(1)?,
            current_quantity: row.get(2)?,
            alert_type: row.get(3)?,
        })
    }).map_err(|e| e.to_string())?;
    
    alerts.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}