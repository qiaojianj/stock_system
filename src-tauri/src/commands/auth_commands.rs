use crate::db::init_db;
use tauri::AppHandle;
use rusqlite::params;
use chrono::Utc;

#[tauri::command]
pub fn login(app: AppHandle, username: String, password: String) -> Result<serde_json::Value, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();

    let user_count: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0)).map_err(|e| e.to_string())?;

    if user_count == 0 {
        conn.execute(
            "INSERT INTO users (username, password, display_name, role, phone, email, status, created_at, updated_at) VALUES ('admin', 'admin123', '管理员', 'admin', '', '', 'active', ?1, ?1)",
            params![now],
        ).map_err(|e| e.to_string())?;
    }

    let result = conn.query_row(
        "SELECT id, username, display_name, role, status FROM users WHERE username = ?1 AND password = ?2",
        params![username, password],
        |row| Ok(serde_json::json!({
            "id": row.get::<_, i64>(0)?,
            "username": row.get::<_, String>(1)?,
            "display_name": row.get::<_, String>(2)?,
            "role": row.get::<_, String>(3)?,
            "status": row.get::<_, String>(4)?,
        })),
    );

    match result {
        Ok(user) => {
            if user["status"] == "disabled" {
                return Err("该账号已被禁用".to_string());
            }
            Ok(user)
        }
        Err(_) => Err("用户名或密码错误".to_string()),
    }
}