use crate::models::{Product, NewProduct};
use crate::db::init_db;
use tauri::AppHandle;
use rusqlite::params;
use chrono::Utc;

const SELECT_FIELDS: &str = "id, name, code, sku, barcode, category, unit, spec, model, brand, color, weight, origin, shelf_life, cost_price, sell_price, min_stock, max_stock, remark, created_at, updated_at";

fn row_to_product(row: &rusqlite::Row) -> Result<Product, rusqlite::Error> {
    Ok(Product {
        id: row.get(0)?,
        name: row.get(1)?,
        code: row.get(2)?,
        sku: row.get(3)?,
        barcode: row.get(4)?,
        category: row.get(5)?,
        unit: row.get(6)?,
        spec: row.get(7)?,
        model: row.get(8)?,
        brand: row.get(9)?,
        color: row.get(10)?,
        weight: row.get(11)?,
        origin: row.get(12)?,
        shelf_life: row.get(13)?,
        cost_price: row.get(14)?,
        sell_price: row.get(15)?,
        min_stock: row.get(16)?,
        max_stock: row.get(17)?,
        remark: row.get(18)?,
        created_at: row.get(19)?,
        updated_at: row.get(20)?,
    })
}

#[tauri::command]
pub fn get_all_products(app: AppHandle) -> Result<Vec<Product>, String> {
    let conn = init_db(&app);
    let mut stmt = conn.prepare(
        &format!("SELECT {} FROM products ORDER BY created_at DESC", SELECT_FIELDS)
    ).map_err(|e| e.to_string())?;
    let products = stmt.query_map([], row_to_product).map_err(|e| e.to_string())?;
    products.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_product(app: AppHandle, product: NewProduct) -> Result<Product, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();
    conn.execute(
        "INSERT INTO products (name, code, sku, barcode, category, unit, spec, model, brand, color, weight, origin, shelf_life, cost_price, sell_price, min_stock, max_stock, remark, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
        params![product.name, product.code, product.sku, product.barcode,
                product.category, product.unit, product.spec, product.model, product.brand,
                product.color, product.weight, product.origin, product.shelf_life,
                product.cost_price, product.sell_price, product.min_stock, product.max_stock,
                product.remark, now, now],
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    let mut stmt = conn.prepare(&format!("SELECT {} FROM products WHERE id = ?1", SELECT_FIELDS)).map_err(|e| e.to_string())?;
    stmt.query_row(params![id], row_to_product).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_product(app: AppHandle, id: i64, product: NewProduct) -> Result<Product, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();
    conn.execute(
        "UPDATE products SET name=?1, code=?2, sku=?3, barcode=?4, category=?5, unit=?6,
         spec=?7, model=?8, brand=?9, color=?10, weight=?11, origin=?12, shelf_life=?13,
         cost_price=?14, sell_price=?15, min_stock=?16, max_stock=?17, remark=?18, updated_at=?19 WHERE id=?20",
        params![product.name, product.code, product.sku, product.barcode,
                product.category, product.unit, product.spec, product.model, product.brand,
                product.color, product.weight, product.origin, product.shelf_life,
                product.cost_price, product.sell_price, product.min_stock, product.max_stock,
                product.remark, now, id],
    ).map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(&format!("SELECT {} FROM products WHERE id = ?1", SELECT_FIELDS)).map_err(|e| e.to_string())?;
    stmt.query_row(params![id], row_to_product).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_product(app: AppHandle, id: i64) -> Result<(), String> {
    let conn = init_db(&app);
    conn.execute("DELETE FROM products WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}
