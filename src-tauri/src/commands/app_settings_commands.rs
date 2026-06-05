use crate::models::{AppSettings, UpdateAppSettings};
use crate::db::init_db;
use tauri::AppHandle;
use rusqlite::params;
use chrono::Utc;

#[tauri::command]
pub fn get_app_settings(app: AppHandle) -> Result<AppSettings, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM app_settings", [], |r| r.get(0)).map_err(|e| e.to_string())?;

    if count == 0 {
        conn.execute(
            "INSERT INTO app_settings (id, app_name, company_name, company_address, company_phone, company_email, company_website, updated_at) VALUES (1, '库存管理系统', '', '', '', '', '', ?1)",
            params![now],
        ).map_err(|e| e.to_string())?;
    }

    conn.query_row(
        "SELECT id, app_name, company_name, company_address, company_phone, company_email, company_website, updated_at FROM app_settings WHERE id = 1",
        [],
        |row| Ok(AppSettings {
            id: row.get(0)?,
            app_name: row.get(1)?,
            company_name: row.get(2)?,
            company_address: row.get(3)?,
            company_phone: row.get(4)?,
            company_email: row.get(5)?,
            company_website: row.get(6)?,
            updated_at: row.get(7)?,
        }),
    ).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_app_settings(app: AppHandle, settings: UpdateAppSettings) -> Result<AppSettings, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM app_settings", [], |r| r.get(0)).map_err(|e| e.to_string())?;

    if count == 0 {
        conn.execute(
            "INSERT INTO app_settings (id, app_name, company_name, company_address, company_phone, company_email, company_website, updated_at) VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![settings.app_name, settings.company_name, settings.company_address, settings.company_phone, settings.company_email, settings.company_website, now],
        ).map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "UPDATE app_settings SET app_name=?1, company_name=?2, company_address=?3, company_phone=?4, company_email=?5, company_website=?6, updated_at=?7 WHERE id=1",
            params![settings.app_name, settings.company_name, settings.company_address, settings.company_phone, settings.company_email, settings.company_website, now],
        ).map_err(|e| e.to_string())?;
    }

    conn.query_row(
        "SELECT id, app_name, company_name, company_address, company_phone, company_email, company_website, updated_at FROM app_settings WHERE id = 1",
        [],
        |row| Ok(AppSettings {
            id: row.get(0)?,
            app_name: row.get(1)?,
            company_name: row.get(2)?,
            company_address: row.get(3)?,
            company_phone: row.get(4)?,
            company_email: row.get(5)?,
            company_website: row.get(6)?,
            updated_at: row.get(7)?,
        }),
    ).map_err(|e| e.to_string())
}