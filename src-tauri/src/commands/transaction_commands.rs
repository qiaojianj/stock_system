use crate::models::{Transaction, NewTransaction};
use crate::db::init_db;
use tauri::AppHandle;
use rusqlite::params;
use chrono::Utc;

#[tauri::command]
pub fn create_transaction(app: AppHandle, transaction: NewTransaction) -> Result<Transaction, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();
    
    let before_quantity: i64 = conn.query_row(
        "SELECT quantity FROM inventory WHERE product_id = ?1",
        params![transaction.product_id],
        |row| row.get(0),
    ).unwrap_or(0);
    
    if transaction.transaction_type == "OUT" {
        if before_quantity < transaction.quantity {
            return Err(format!(
                "库存不足！当前库存：{}，出库数量：{}",
                before_quantity, transaction.quantity
            ));
        }
    }
    
    let after_quantity = if transaction.transaction_type == "IN" {
        before_quantity + transaction.quantity
    } else {
        before_quantity - transaction.quantity
    };
    
    conn.execute(
        "INSERT INTO transactions (product_id, transaction_type, quantity, before_quantity, 
         after_quantity, storage_location_id, reason, operator, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![transaction.product_id, transaction.transaction_type, transaction.quantity,
                before_quantity, after_quantity, transaction.storage_location_id, 
                transaction.reason, transaction.operator, now],
    ).map_err(|e| e.to_string())?;
    
    let id = conn.last_insert_rowid();
    
    conn.execute(
        "INSERT OR REPLACE INTO inventory (product_id, quantity, location, storage_location_id, updated_at)
         VALUES (?1, ?2, '', ?3, ?4)",
        params![transaction.product_id, after_quantity, transaction.storage_location_id, now],
    ).map_err(|e| e.to_string())?;
    
    Ok(Transaction {
        id,
        product_id: transaction.product_id,
        transaction_type: transaction.transaction_type,
        quantity: transaction.quantity,
        before_quantity,
        after_quantity,
        storage_location_id: transaction.storage_location_id,
        reason: transaction.reason,
        operator: transaction.operator,
        created_at: now,
    })
}

#[tauri::command]
pub fn get_all_transactions(app: AppHandle) -> Result<Vec<Transaction>, String> {
    let conn = init_db(&app);
    let mut stmt = conn.prepare(
        "SELECT id, product_id, transaction_type, quantity, before_quantity, 
         after_quantity, storage_location_id, reason, operator, created_at
         FROM transactions ORDER BY created_at DESC"
    ).map_err(|e| e.to_string())?;
    
    let transactions = stmt.query_map([], |row| {
        Ok(Transaction {
            id: row.get(0)?,
            product_id: row.get(1)?,
            transaction_type: row.get(2)?,
            quantity: row.get(3)?,
            before_quantity: row.get(4)?,
            after_quantity: row.get(5)?,
            storage_location_id: row.get(6)?,
            reason: row.get(7)?,
            operator: row.get(8)?,
            created_at: row.get(9)?,
        })
    }).map_err(|e| e.to_string())?;
    
    transactions.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_product_stock(app: AppHandle, product_id: i64) -> Result<i64, String> {
    let conn = init_db(&app);
    
    let quantity: i64 = conn.query_row(
        "SELECT quantity FROM inventory WHERE product_id = ?1",
        params![product_id],
        |row| row.get(0),
    ).unwrap_or(0);
    
    Ok(quantity)
}