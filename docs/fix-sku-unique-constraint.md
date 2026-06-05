# SKU 唯一约束冲突修复文档

## 问题描述

运行库存管理系统时出现错误：
```
Error: SqliteFailure(Error { code: ConstraintViolation, extended_code: 2067 }, Some("UNIQUE constraint failed: products.sku"))
```

## 问题原因

数据库中 `products` 表的 `sku` 字段设置了唯一约束（UNIQUE constraint），当尝试插入已存在的 SKU 时会触发约束冲突。

## 解决方案

在 `src/services/product_service.rs` 的 `create_product` 函数中添加了 SKU 存在性检查：

1. 在插入新商品前，先查询该 SKU 是否已存在
2. 如果 SKU 已存在，直接返回现有商品记录
3. 如果 SKU 不存在，执行插入操作

## 修改内容

**文件：** `src/services/product_service.rs`

**修改位置：** `create_product` 函数（第 5-36 行）

**关键代码：**
```rust
// 查询 SKU 是否已存在
let mut stmt = conn.prepare(
    "SELECT id, name, sku, category, unit, min_stock, max_stock, created_at, updated_at
     FROM products WHERE sku = ?1"
)?;

let existing = stmt.query_row([&product.sku], |row| {
    Ok(Product { ... })
}).optional()?;

// 如果存在则返回现有记录
if let Some(product) = existing {
    return Ok(product);
}
```

## 验证结果

修复后程序运行成功，输出如下：
```
=== 库存管理系统启动 ===
✓ 数据库初始化完成
--- 添加测试商品 ---
✓ 创建商品: 笔记本电脑 (SKU: LAPTOP-001)
✓ 创建商品: 无线鼠标 (SKU: MOUSE-001)
...
=== 系统运行完成 ===
```

## 修复日期

2026-06-04