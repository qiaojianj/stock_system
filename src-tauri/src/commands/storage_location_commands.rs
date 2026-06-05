use crate::db::init_db;
use crate::models::{StorageLocation, NewStorageLocation, StorageLocationTree};
use rusqlite::params;
use tauri::AppHandle;

#[tauri::command]
pub fn get_all_storage_locations(app: AppHandle) -> Result<Vec<StorageLocation>, String> {
    let conn = init_db(&app);
    let mut stmt = conn
        .prepare("SELECT id, name, code, description, parent_id, location_type, created_at FROM storage_locations ORDER BY id")
        .map_err(|e| e.to_string())?;

    let locations = stmt
        .query_map([], |row| {
            Ok(StorageLocation {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                description: row.get(3)?,
                parent_id: row.get(4)?,
                location_type: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(locations)
}

#[tauri::command]
pub fn get_storage_location_tree(app: AppHandle) -> Result<Vec<StorageLocationTree>, String> {
    let locations = get_all_storage_locations(app)?;
    
    fn build_tree(locations: &[StorageLocation], parent_id: Option<i64>) -> Vec<StorageLocationTree> {
        locations
            .iter()
            .filter(|loc| loc.parent_id == parent_id)
            .map(|loc| StorageLocationTree {
                id: loc.id,
                name: loc.name.clone(),
                code: loc.code.clone(),
                location_type: loc.location_type.clone(),
                children: build_tree(locations, Some(loc.id)),
            })
            .collect()
    }
    
    Ok(build_tree(&locations, None))
}

#[tauri::command]
pub fn create_storage_location(app: AppHandle, location: NewStorageLocation) -> Result<StorageLocation, String> {
    let conn = init_db(&app);
    let created_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    conn.execute(
        "INSERT INTO storage_locations (name, code, description, parent_id, location_type, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            location.name,
            location.code,
            location.description,
            location.parent_id,
            location.location_type,
            created_at
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = conn.last_insert_rowid();

    Ok(StorageLocation {
        id,
        name: location.name,
        code: location.code,
        description: location.description,
        parent_id: location.parent_id,
        location_type: location.location_type,
        created_at,
    })
}

#[tauri::command]
pub fn update_storage_location(app: AppHandle, id: i64, location: NewStorageLocation) -> Result<StorageLocation, String> {
    let conn = init_db(&app);

    conn.execute(
        "UPDATE storage_locations SET name = ?1, code = ?2, description = ?3, parent_id = ?4, location_type = ?5 WHERE id = ?6",
        params![location.name, location.code, location.description, location.parent_id, location.location_type, id],
    )
    .map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare("SELECT id, name, code, description, parent_id, location_type, created_at FROM storage_locations WHERE id = ?1")
        .map_err(|e| e.to_string())?;

    let updated_location = stmt
        .query_row(params![id], |row| {
            Ok(StorageLocation {
                id: row.get(0)?,
                name: row.get(1)?,
                code: row.get(2)?,
                description: row.get(3)?,
                parent_id: row.get(4)?,
                location_type: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(updated_location)
}

#[tauri::command]
pub fn delete_storage_location(app: AppHandle, id: i64) -> Result<(), String> {
    let conn = init_db(&app);

    let child_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM storage_locations WHERE parent_id = ?1", params![id], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    if child_count > 0 {
        return Err("该位置下有子位置，无法删除".to_string());
    }

    conn.execute("DELETE FROM storage_locations WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub fn generate_location_code(app: AppHandle, location_type: String) -> Result<String, String> {
    let conn = init_db(&app);
    
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM storage_locations WHERE location_type = ?1", params![location_type], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    
    let prefix = match location_type.as_str() {
        "warehouse" => "WH",
        "shelf" => "SH",
        "bin" => "BN",
        _ => "LOC",
    };
    
    let code = format!("{}{:04}", prefix, count + 1);
    
    Ok(code)
}