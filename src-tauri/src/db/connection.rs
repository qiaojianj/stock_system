use rusqlite::Connection;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

pub fn get_db_path(app: &AppHandle) -> PathBuf {
    let app_dir = app.path().app_data_dir().expect("无法获取应用数据目录");
    std::fs::create_dir_all(&app_dir).expect("无法创建应用数据目录");
    app_dir.join("stock.db")
}

pub fn init_db(app: &AppHandle) -> Connection {
    let db_path = get_db_path(app);
    let conn = Connection::open(&db_path).expect("无法打开数据库");
    
    super::schema::create_tables(&conn);
    conn
}