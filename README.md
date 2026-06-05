# 库存管理系统

一款基于 Tauri 2 + Vue 3 构建的轻量级桌面端库存管理软件，采用 SQLite 本地存储，无需联网即可使用，数据安全可控。

## 功能特性

- **产品管理** — 支持商品代码、条形码、规格、型号、品牌、颜色、重量、产地、保质期、成本价、售价等多维度属性，支持 Excel 批量导入导出
- **库存查询** — 实时查看各库房/货架库存数量，分页浏览
- **出入库交易** — 记录入库、出库操作，自动更新库存
- **分类与单位** — 自定义商品分类和计量单位
- **库位管理** — 支持多库房、多货架的层级化库位管理
- **用户与权限** — 管理员/操作员/普通用户三级角色，账号启用/禁用控制
- **系统设置** — 数据存储位置管理、备份还原、测试数据生成、应用信息自定义
- **登录认证** — 首次启动自动创建管理员账号，支持用户登录验证

## 技术栈

| 层级 | 技术 |
|------|------|
| 框架 | Tauri 2 |
| 后端 | Rust |
| 前端 | Vue 3 + Vite |
| UI | Naive UI |
| 数据库 | SQLite (rusqlite) |
| 图标 | @vicons/ionicons5 |

## 快速开始

### 环境要求

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://www.rust-lang.org/tools/install) >= 1.70
- [Tauri CLI](https://tauri.app/start/prerequisites/)

### 安装依赖

```bash
npm install
```

### 开发模式

```bash
npm run tauri dev
```

### 构建打包

```bash
npm run tauri build
```

构建产物位于 `src-tauri/target/release/bundle/` 目录下。

## 项目结构

```
stock/
├── src/                        # 前端源码
│   ├── api/                    # Tauri invoke API 封装
│   ├── views/                  # 页面组件
│   ├── components/             # 公共组件
│   ├── utils/                  # 工具函数
│   ├── styles/                 # 样式与主题
│   └── App.vue                 # 主布局与路由
├── src-tauri/                  # Rust 后端
│   ├── src/
│   │   ├── commands/           # Tauri 命令
│   │   ├── models/             # 数据模型
│   │   ├── db/                 # 数据库连接与 Schema
│   │   └── lib.rs              # 命令注册入口
│   ├── capabilities/           # 权限配置
│   └── tauri.conf.json         # Tauri 应用配置
├── public/                     # 静态资源
└── package.json
```

## 默认账号

首次启动时自动创建管理员账号：

- 用户名：`admin`
- 密码：`admin123`

> 建议首次登录后立即修改密码。

## 适用场景

中小型仓库、门店、工作室的日常库存管理，零部署成本，开箱即用。

## License

MIT
