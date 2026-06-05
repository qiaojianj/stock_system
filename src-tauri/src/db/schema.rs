use rusqlite::Connection;

pub fn create_tables(conn: &Connection) {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            code TEXT UNIQUE NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            code TEXT DEFAULT '',
            sku TEXT UNIQUE NOT NULL,
            barcode TEXT DEFAULT '',
            category TEXT,
            unit TEXT,
            spec TEXT DEFAULT '',
            model TEXT DEFAULT '',
            brand TEXT DEFAULT '',
            color TEXT DEFAULT '',
            weight TEXT DEFAULT '',
            origin TEXT DEFAULT '',
            shelf_life TEXT DEFAULT '',
            cost_price REAL DEFAULT 0.0,
            sell_price REAL DEFAULT 0.0,
            min_stock INTEGER DEFAULT 0,
            max_stock INTEGER DEFAULT 0,
            remark TEXT DEFAULT '',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS inventory (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            product_id INTEGER UNIQUE NOT NULL,
            quantity INTEGER DEFAULT 0,
            location TEXT,
            storage_location_id INTEGER,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (product_id) REFERENCES products(id),
            FOREIGN KEY (storage_location_id) REFERENCES storage_locations(id)
        );

        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            product_id INTEGER NOT NULL,
            transaction_type TEXT NOT NULL,
            quantity INTEGER NOT NULL,
            before_quantity INTEGER NOT NULL,
            after_quantity INTEGER NOT NULL,
            storage_location_id INTEGER,
            reason TEXT,
            operator TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (product_id) REFERENCES products(id),
            FOREIGN KEY (storage_location_id) REFERENCES storage_locations(id)
        );

        CREATE TABLE IF NOT EXISTS units (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            code TEXT UNIQUE NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS storage_locations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            code TEXT UNIQUE NOT NULL,
            description TEXT,
            parent_id INTEGER,
            location_type TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (parent_id) REFERENCES storage_locations(id)
        );

        CREATE TABLE IF NOT EXISTS app_settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            app_name TEXT NOT NULL DEFAULT '库存管理系统',
            company_name TEXT NOT NULL DEFAULT '',
            company_address TEXT NOT NULL DEFAULT '',
            company_phone TEXT NOT NULL DEFAULT '',
            company_email TEXT NOT NULL DEFAULT '',
            company_website TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT UNIQUE NOT NULL,
            password TEXT NOT NULL,
            display_name TEXT NOT NULL DEFAULT '',
            role TEXT NOT NULL DEFAULT 'user',
            phone TEXT DEFAULT '',
            email TEXT DEFAULT '',
            status TEXT NOT NULL DEFAULT 'active',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        "#,
    ).expect("创建数据表失败");

    migrate_products_table(conn);
    migrate_inventory_table(conn);
    migrate_transactions_table(conn);
}

fn migrate_products_table(conn: &Connection) {
    let new_columns = [
        ("code", "TEXT DEFAULT ''"),
        ("barcode", "TEXT DEFAULT ''"),
        ("spec", "TEXT DEFAULT ''"),
        ("model", "TEXT DEFAULT ''"),
        ("brand", "TEXT DEFAULT ''"),
        ("color", "TEXT DEFAULT ''"),
        ("weight", "TEXT DEFAULT ''"),
        ("origin", "TEXT DEFAULT ''"),
        ("shelf_life", "TEXT DEFAULT ''"),
        ("cost_price", "REAL DEFAULT 0.0"),
        ("sell_price", "REAL DEFAULT 0.0"),
        ("remark", "TEXT DEFAULT ''"),
    ];
    for (col, col_type) in &new_columns {
        let sql = format!("ALTER TABLE products ADD COLUMN {} {}", col, col_type);
        conn.execute_batch(&sql).ok();
    }
}

fn migrate_inventory_table(conn: &Connection) {
    let sql = "ALTER TABLE inventory ADD COLUMN storage_location_id INTEGER";
    conn.execute_batch(sql).ok();
}

fn migrate_transactions_table(conn: &Connection) {
    let sql = "ALTER TABLE transactions ADD COLUMN storage_location_id INTEGER";
    conn.execute_batch(sql).ok();
}