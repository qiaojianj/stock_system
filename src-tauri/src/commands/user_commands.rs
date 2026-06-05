use crate::models::{User, NewUser};
use crate::db::init_db;
use tauri::AppHandle;
use rusqlite::params;
use chrono::Utc;

const SELECT_FIELDS: &str = "id, username, password, display_name, role, phone, email, status, created_at, updated_at";

fn row_to_user(row: &rusqlite::Row) -> Result<User, rusqlite::Error> {
    Ok(User {
        id: row.get(0)?,
        username: row.get(1)?,
        password: row.get(2)?,
        display_name: row.get(3)?,
        role: row.get(4)?,
        phone: row.get(5)?,
        email: row.get(6)?,
        status: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

#[tauri::command]
pub fn get_all_users(app: AppHandle) -> Result<Vec<User>, String> {
    let conn = init_db(&app);
    let mut stmt = conn.prepare(
        &format!("SELECT {} FROM users ORDER BY created_at DESC", SELECT_FIELDS)
    ).map_err(|e| e.to_string())?;
    let users = stmt.query_map([], row_to_user).map_err(|e| e.to_string())?;
    users.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_user(app: AppHandle, user: NewUser) -> Result<User, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();
    conn.execute(
        "INSERT INTO users (username, password, display_name, role, phone, email, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
        params![user.username, user.password, user.display_name, user.role, user.phone, user.email, user.status, now],
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    let mut stmt = conn.prepare(&format!("SELECT {} FROM users WHERE id = ?1", SELECT_FIELDS)).map_err(|e| e.to_string())?;
    stmt.query_row(params![id], row_to_user).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_user(app: AppHandle, id: i64, user: NewUser) -> Result<User, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();
    conn.execute(
        "UPDATE users SET username=?1, password=?2, display_name=?3, role=?4, phone=?5, email=?6, status=?7, updated_at=?8 WHERE id=?9",
        params![user.username, user.password, user.display_name, user.role, user.phone, user.email, user.status, now, id],
    ).map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(&format!("SELECT {} FROM users WHERE id = ?1", SELECT_FIELDS)).map_err(|e| e.to_string())?;
    stmt.query_row(params![id], row_to_user).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_user(app: AppHandle, id: i64) -> Result<(), String> {
    let conn = init_db(&app);
    conn.execute("DELETE FROM users WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}