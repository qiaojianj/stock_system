# 重启应用以应用无标题栏配置

## 问题说明

修改 `tauri.conf.json` 中的 `decorations: false` 配置后，需要重启开发服务器才能生效。

## 解决步骤

### 1. 关闭当前运行的应用

如果应用正在运行，请先关闭应用窗口。

### 2. 停止开发服务器

在终端按 `Ctrl + C` 停止当前的 `npm run tauri dev` 进程。

### 3. 重新启动开发服务器

```bash
npm run tauri dev
```

### 4. 验证效果

重启后，系统默认标题栏应该消失，只显示自定义的窗口控制按钮。

## 配置说明

**文件位置：** `src-tauri/tauri.conf.json`

```json
{
  "app": {
    "windows": [
      {
        "title": "库存管理系统",
        "width": 800,
        "height": 500,
        "resizable": true,
        "fullscreen": false,
        "center": true,
        "decorations": false  // false = 无系统标题栏
      }
    ]
  }
}
```

**关键配置项：**
- `decorations: false` - 移除系统标题栏和边框
- `resizable: true` - 保持窗口可调整大小（通过自定义按钮）

## 注意事项

1. **Windows 平台**：`decorations: false` 会移除整个系统标题栏
2. **macOS 平台**：同样会移除标题栏，但可能保留红绿灯按钮（需额外配置）
3. **Linux 平台**：效果与 Windows 类似

## 如果仍有问题

如果重启后仍有标题栏，请检查：

1. **确认配置文件已保存**
   ```bash
   cat src-tauri/tauri.conf.json
   ```

2. **清理构建缓存**
   ```bash
   # 删除构建缓存
   rm -rf src-tauri/target
   rm -rf node_modules/.vite
   
   # 重新安装依赖（可选）
   npm install
   
   # 重新启动
   npm run tauri dev
   ```

3. **检查 Tauri 版本**
   ```bash
   npm list @tauri-apps/api
   npm list @tauri-apps/cli
   ```

## 时间

2026-06-04