use crate::db::init_db;
use crate::models::{Category, NewCategory};
use rusqlite::params;
use tauri::AppHandle;

#[tauri::command]
pub fn get_all_categories(app: AppHandle) -> Result<Vec<Category>, String> {
    let conn = init_db(&app);
    let mut stmt = conn
        .prepare("SELECT id, name, code, description, created_at FROM categories ORDER BY id")
        .map_err(|e| e.to_string())?;

    let categories = stmt
        .query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                description: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(categories)
}

#[tauri::command]
pub fn create_category(app: AppHandle, category: NewCategory) -> Result<Category, String> {
    let conn = init_db(&app);
    let created_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    conn.execute(
        "INSERT INTO categories (name, code, description, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            category.name,
            category.code,
            category.description,
            created_at
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();

    Ok(Category {
        id,
        name: category.name,
        code: category.code,
        description: category.description,
        created_at,
    })
}

#[tauri::command]
pub fn delete_category(app: AppHandle, id: i64) -> Result<(), String> {
    let conn = init_db(&app);

    conn.execute("DELETE FROM categories WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn update_category(app: AppHandle, id: i64, category: NewCategory) -> Result<Category, String> {
    let conn = init_db(&app);

    conn.execute(
        "UPDATE categories SET name = ?1, code = ?2, description = ?3 WHERE id = ?4",
        params![category.name, category.code, category.description, id],
    )
    .map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT id, name, code, description, created_at FROM categories WHERE id = ?1")
        .map_err(|e| e.to_string())?;

    let updated_category = stmt
        .query_row(params![id], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                description: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(updated_category)
}

#[tauri::command]
pub fn generate_category_code(app: AppHandle) -> Result<String, String> {
    let conn = init_db(&app);
    
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM categories", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    
    let code = format!("CAT{:06}", count + 1);
    
    Ok(code)
}