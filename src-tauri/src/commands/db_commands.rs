use rusqlite::Connection;
use std::path::PathBuf;
use tauri::AppHandle;
use crate::db::get_db_path;

#[tauri::command]
pub fn get_current_db_path(app: AppHandle) -> Result<String, String> {
    let db_path = get_db_path(&app);
    Ok(db_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn backup_database(app: AppHandle, backup_path: String) -> Result<String, String> {
    let db_path = get_db_path(&app);
    if !db_path.exists() {
        return Err("数据库文件不存在".to_string());
    }

    let backup = PathBuf::from(&backup_path);
    if let Some(parent) = backup.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建备份目录失败: {}", e))?;
    }

    let conn = Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("打开数据库失败: {}", e))?;

    conn.execute("VACUUM INTO ?", [backup.to_string_lossy().as_ref()])
        .map_err(|e| format!("备份数据库失败: {}", e))?;

    Ok(backup_path)
}

#[tauri::command]
pub fn change_db_path(app: AppHandle, new_dir: String) -> Result<String, String> {
    let new_path = PathBuf::from(&new_dir);
    std::fs::create_dir_all(&new_path).map_err(|e| format!("创建目录失败: {}", e))?;

    let new_db = new_path.join("stock.db");
    let old_db = get_db_path(&app);

    if new_db.exists() {
        let conn = Connection::open(&new_db).map_err(|e| format!("打开目标数据库失败: {}", e))?;
        crate::db::schema::create_tables(&conn);
    } else if old_db.exists() {
        std::fs::copy(&old_db, &new_db).map_err(|e| format!("复制数据库失败: {}", e))?;
    } else {
        let conn = Connection::open(&new_db).map_err(|e| format!("创建新数据库失败: {}", e))?;
        crate::db::schema::create_tables(&conn);
    }

    Ok(new_db.to_string_lossy().to_string())
}

#[tauri::command]
pub fn restore_database(app: AppHandle, restore_path: String) -> Result<String, String> {
    let source = PathBuf::from(&restore_path);
    if !source.exists() {
        return Err("备份文件不存在".to_string());
    }

    let _conn = Connection::open(&source).map_err(|e| format!("备份文件不是有效的数据库: {}", e))?;

    let db_path = get_db_path(&app);
    std::fs::copy(&source, &db_path).map_err(|e| format!("还原数据库失败: {}", e))?;

    Ok(db_path.to_string_lossy().to_string())
}