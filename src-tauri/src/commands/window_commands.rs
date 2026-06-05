use tauri::{AppHandle, Manager};

/// 登录成功后调整窗口大小
#[tauri::command]
pub fn resize_window_after_login(app: AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("未找到主窗口")?;
    
    let size = tauri::Size::Logical(tauri::LogicalSize {
        width: 1100.0,
        height: 700.0,
    });
    
    window.set_size(size).map_err(|e| e.to_string())?;
    window.center().map_err(|e| e.to_string())?;
    
    Ok(())
}

/// 退出登录后还原窗口大小
#[tauri::command]
pub fn resize_window_after_logout(app: AppHandle) -> Result<(), String> {
    let window = app.get_webview_window("main").ok_or("未找到主窗口")?;
    
    let size = tauri::Size::Logical(tauri::LogicalSize {
        width: 750.0,
        height: 600.0,
    });
    
    window.set_size(size).map_err(|e| e.to_string())?;
    window.center().map_err(|e| e.to_string())?;
    
    Ok(())
}
