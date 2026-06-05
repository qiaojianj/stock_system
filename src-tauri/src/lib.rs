mod models;
mod db;
mod commands;


#[cfg(debug_assertions)]
use tauri::Manager;
use commands::{product_commands, inventory_commands, transaction_commands, category_commands, unit_commands, storage_location_commands, window_commands, db_commands, seed_commands, app_settings_commands, user_commands, auth_commands};

#[cfg_attr(mobile, tauri::entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let window = app.get_webview_window("main").unwrap();
                window.open_devtools();
            }
            #[cfg(not(debug_assertions))]
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            product_commands::get_all_products,
            product_commands::create_product,
            product_commands::update_product,
            product_commands::delete_product,
            inventory_commands::get_all_inventory,
            inventory_commands::get_inventory_alerts,
            transaction_commands::create_transaction,
            transaction_commands::get_all_transactions,
            transaction_commands::get_product_stock,
            category_commands::get_all_categories,
            category_commands::create_category,
            category_commands::update_category,
            category_commands::delete_category,
            category_commands::generate_category_code,
            unit_commands::get_all_units,
            unit_commands::create_unit,
            unit_commands::update_unit,
            unit_commands::delete_unit,
            unit_commands::generate_unit_code,
            storage_location_commands::get_all_storage_locations,
            storage_location_commands::get_storage_location_tree,
            storage_location_commands::create_storage_location,
            storage_location_commands::update_storage_location,
            storage_location_commands::delete_storage_location,
            storage_location_commands::generate_location_code,
            window_commands::resize_window_after_login,
            window_commands::resize_window_after_logout,
            db_commands::get_current_db_path,
            db_commands::backup_database,
            db_commands::change_db_path,
            db_commands::restore_database,
            seed_commands::seed_test_data,
            app_settings_commands::get_app_settings,
            app_settings_commands::update_app_settings,
            user_commands::get_all_users,
            user_commands::create_user,
            user_commands::update_user,
            user_commands::delete_user,
            auth_commands::login,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}