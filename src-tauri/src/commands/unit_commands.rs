use crate::db::init_db;
use crate::models::{Unit, NewUnit};
use rusqlite::params;
use tauri::AppHandle;

#[tauri::command]
pub fn get_all_units(app: AppHandle) -> Result<Vec<Unit>, String> {
    let conn = init_db(&app);
    let mut stmt = conn
        .prepare("SELECT id, name, code, description, created_at FROM units ORDER BY id")
        .map_err(|e| e.to_string())?;

    let units = stmt
        .query_map([], |row| {
            Ok(Unit {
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

    Ok(units)
}

#[tauri::command]
pub fn create_unit(app: AppHandle, unit: NewUnit) -> Result<Unit, String> {
    let conn = init_db(&app);
    let created_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    conn.execute(
        "INSERT INTO units (name, code, description, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            unit.name,
            unit.code,
            unit.description,
            created_at
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();

    Ok(Unit {
        id,
        name: unit.name,
        code: unit.code,
        description: unit.description,
        created_at,
    })
}

#[tauri::command]
pub fn update_unit(app: AppHandle, id: i64, unit: NewUnit) -> Result<Unit, String> {
    let conn = init_db(&app);

    conn.execute(
        "UPDATE units SET name = ?1, code = ?2, description = ?3 WHERE id = ?4",
        params![unit.name, unit.code, unit.description, id],
    )
    .map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT id, name, code, description, created_at FROM units WHERE id = ?1")
        .map_err(|e| e.to_string())?;

    let updated_unit = stmt
        .query_row(params![id], |row| {
            Ok(Unit {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                description: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(updated_unit)
}

#[tauri::command]
pub fn delete_unit(app: AppHandle, id: i64) -> Result<(), String> {
    let conn = init_db(&app);

    conn.execute("DELETE FROM units WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn generate_unit_code(app: AppHandle) -> Result<String, String> {
    let conn = init_db(&app);
    
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM units", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    
    let code = format!("UNIT{:06}", count + 1);
    
    Ok(code)
}