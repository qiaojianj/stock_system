use crate::db::init_db;
use tauri::AppHandle;
use rusqlite::params;
use chrono::Utc;

#[tauri::command]
pub fn seed_test_data(app: AppHandle) -> Result<String, String> {
    let conn = init_db(&app);
    let now = Utc::now().naive_utc();

    let category_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM categories", [], |r| r.get(0)
    ).map_err(|e| e.to_string())?;

    if category_count > 0 {
        return Ok("数据库已有数据，跳过测试数据插入".to_string());
    }

    let categories = [
        ("电子产品", "DZCP"),
        ("办公用品", "BGYP"),
        ("食品饮料", "SPYL"),
        ("日用百货", "RYYP"),
        ("五金工具", "WJGJ"),
    ];
    for (name, code) in &categories {
        conn.execute(
            "INSERT INTO categories (name, code, created_at) VALUES (?1, ?2, ?3)",
            params![name, code, now],
        ).map_err(|e| e.to_string())?;
    }

    let units = [
        ("个", "GE"),
        ("台", "TAI"),
        ("箱", "XIANG"),
        ("瓶", "PING"),
        ("包", "BAO"),
        ("件", "JIAN"),
        ("套", "TAO"),
        ("kg", "KG"),
    ];
    for (name, code) in &units {
        conn.execute(
            "INSERT INTO units (name, code, created_at) VALUES (?1, ?2, ?3)",
            params![name, code, now],
        ).map_err(|e| e.to_string())?;
    }

    let locations = [
        ("A号库房", "WH-A", "warehouse", None::<i64>),
        ("B号库房", "WH-B", "warehouse", None::<i64>),
    ];
    for (name, code, lt, pid) in &locations {
        conn.execute(
            "INSERT INTO storage_locations (name, code, location_type, parent_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![name, code, lt, pid, now],
        ).map_err(|e| e.to_string())?;
    }
    let wh_a_id = conn.last_insert_rowid() - 1;

    let shelves = [
        ("A-1号货架", "SH-A1", "shelf", wh_a_id),
        ("A-2号货架", "SH-A2", "shelf", wh_a_id),
    ];
    for (name, code, lt, pid) in &shelves {
        conn.execute(
            "INSERT INTO storage_locations (name, code, location_type, parent_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![name, code, lt, pid, now],
        ).map_err(|e| e.to_string())?;
    }

    let products = [
        ("笔记本电脑", "P001", "DZCP-NB-0001", "6901234567890", "DZCP", "台", "14英寸/16GB/512GB", "ThinkPad X1", "联想", "深空灰", "1.4kg", "北京", "36个月", 5999.0, 7999.0, 5, 50),
        ("无线鼠标", "P002", "DZCP-MS-0002", "6901234567891", "DZCP", "个", "2.4G无线", "M720", "罗技", "黑色", "0.1kg", "苏州", "24个月", 89.0, 149.0, 20, 200),
        ("机械键盘", "P003", "DZCP-KB-0003", "6901234567892", "DZCP", "个", "87键/青轴", "K8 Pro", "Keychron", "银色", "0.8kg", "深圳", "12个月", 299.0, 499.0, 10, 100),
        ("A4打印纸", "P004", "BGYP-PZ-0004", "6902345678901", "BGYP", "箱", "70g/500张", "A4-70", "得力", "白色", "2.5kg", "宁波", "36个月", 18.0, 32.0, 50, 500),
        ("中性笔", "P005", "BGYP-PN-0005", "6902345678902", "BGYP", "箱", "0.5mm/12支", "S65", "晨光", "黑色", "0.15kg", "上海", "24个月", 8.0, 15.0, 30, 300),
        ("文件夹", "P006", "BGYP-FD-0006", "6902345678903", "BGYP", "个", "A4/双夹", "A4-2", "得力", "蓝色", "0.2kg", "宁波", "36个月", 3.5, 8.0, 50, 500),
        ("矿泉水", "P007", "SPYL-WA-0007", "6903456789012", "SPYL", "箱", "550ml/24瓶", "550ml", "农夫山泉", "透明", "12kg", "千岛湖", "12个月", 8.0, 16.0, 100, 1000),
        ("方便面", "P008", "SPYL-ND-0008", "6903456789013", "SPYL", "箱", "五连包", "红烧牛肉", "康师傅", "红色", "0.6kg", "天津", "6个月", 10.0, 18.0, 50, 500),
        ("洗衣液", "P009", "RYYP-DT-0009", "6904567890123", "RYYP", "瓶", "2kg/薰衣草", "2kg", "蓝月亮", "紫色", "2.1kg", "广州", "36个月", 22.0, 39.9, 20, 200),
        ("抽纸", "P010", "RYYP-TP-0010", "6904567890124", "RYYP", "包", "3层/100抽", "3层", "维达", "白色", "0.3kg", "东莞", "24个月", 3.0, 6.5, 100, 1000),
        ("扳手套装", "P011", "WJGJ-WS-0011", "6905678901234", "WJGJ", "套", "8件套/铬钒钢", "8PC", "世达", "银色", "1.8kg", "上海", "60个月", 89.0, 159.0, 10, 100),
        ("螺丝刀", "P012", "WJGJ-SD-0012", "6905678901235", "WJGJ", "个", "十字/PH2", "PH2", "博世", "绿黑", "0.15kg", "杭州", "60个月", 12.0, 25.0, 20, 200),
        ("显示器", "P013", "DZCP-MO-0013", "6901234567893", "DZCP", "台", "27英寸/4K", "U2723QE", "戴尔", "黑色", "5.6kg", "厦门", "36个月", 2499.0, 3499.0, 5, 30),
        ("移动硬盘", "P014", "DZCP-HD-0014", "6901234567894", "DZCP", "个", "1TB/USB3.0", "Elements", "WD", "黑色", "0.13kg", "泰国", "36个月", 299.0, 459.0, 10, 100),
        ("订书机", "P015", "BGYP-ST-0015", "6902345678904", "BGYP", "个", "标准型", "0368", "得力", "黑色", "0.3kg", "宁波", "36个月", 8.0, 18.0, 20, 200),
    ];

    for (name, code, sku, barcode, cat, unit, spec, model, brand, color, weight, origin, shelf_life, cost, sell, min_s, max_s) in &products {
        conn.execute(
            "INSERT INTO products (name, code, sku, barcode, category, unit, spec, model, brand, color, weight, origin, shelf_life, cost_price, sell_price, min_stock, max_stock, remark, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,'',?18,?18)",
            params![name, code, sku, barcode, cat, unit, spec, model, brand, color, weight, origin, shelf_life, cost, sell, min_s, max_s, now],
        ).map_err(|e| e.to_string())?;
    }

    let mut product_ids: Vec<i64> = Vec::new();
    let mut stmt = conn.prepare("SELECT id FROM products ORDER BY id").map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |r| r.get(0)).map_err(|e| e.to_string())?;
    for row in rows {
        product_ids.push(row.map_err(|e| e.to_string())?);
    }

    let quantities = [25, 80, 45, 200, 150, 300, 500, 120, 60, 400, 35, 90, 12, 55, 100];
    for (i, &pid) in product_ids.iter().enumerate() {
        let qty = quantities.get(i).copied().unwrap_or(50);
        conn.execute(
            "INSERT INTO inventory (product_id, quantity, location, updated_at) VALUES (?1, ?2, 'A号库房', ?3)",
            params![pid, qty, now],
        ).map_err(|e| e.to_string())?;
    }

    let tx_data = [
        (0, "in", 50, "采购入库", "张三"),
        (1, "in", 100, "采购入库", "张三"),
        (2, "in", 60, "采购入库", "李四"),
        (6, "in", 200, "采购入库", "张三"),
        (0, "out", 25, "部门领用", "王五"),
        (1, "out", 20, "部门领用", "王五"),
        (6, "out", 100, "销售出库", "李四"),
        (3, "in", 300, "采购入库", "张三"),
        (7, "in", 80, "采购入库", "李四"),
        (9, "in", 200, "采购入库", "张三"),
    ];
    for (idx, tx_type, qty, reason, operator) in &tx_data {
        if let Some(&pid) = product_ids.get(*idx) {
            let before: i64 = conn.query_row(
                "SELECT quantity FROM inventory WHERE product_id = ?1",
                params![pid], |r| r.get(0)
            ).unwrap_or(0);
            let after = if *tx_type == "in" { before + qty } else { before.saturating_sub(*qty) };
            conn.execute(
                "INSERT INTO transactions (product_id, transaction_type, quantity, before_quantity, after_quantity, reason, operator, created_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                params![pid, tx_type, qty, before, after, reason, operator, now],
            ).map_err(|e| e.to_string())?;
            conn.execute(
                "UPDATE inventory SET quantity = ?1, updated_at = ?2 WHERE product_id = ?3",
                params![after, now, pid],
            ).map_err(|e| e.to_string())?;
        }
    }

    Ok("测试数据插入成功".to_string())
}