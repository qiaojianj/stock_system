# 分类管理功能更新文档

## 更新时间
2026-06-04

## 更新内容

### 1. 界面优化

#### 左侧检索栏
- 新增左侧侧边栏（240px宽度）
- 添加关键词检索输入框
- 支持按分类名称、编码、描述进行模糊搜索
- 检索框带搜索图标和清除功能

#### 布局调整
- 采用左右分栏布局：左侧检索栏 + 右侧内容区
- 移除外层 Card 组件，使用自定义 header
- 容器高度撑满父级（height: 100%）
- Table 使用 flex-height 属性自动撑满容器

### 2. 编辑功能

#### 前端实现
- 新增编辑按钮，操作列宽度调整为 150px
- 编辑时自动填充当前分类数据
- Modal 标题动态显示"添加分类"或"编辑分类"
- 统一的提交处理函数 `handleSubmit`

#### 后端实现
- 新增 `update_category` 命令（Rust）
- API 路径：`src/api/stock.js` - `updateCategory(id, category)`
- 后端命令：`src-tauri/src/commands/category_commands.rs`

### 3. 文件修改清单

#### 前端文件
- `src/views/category_management.vue`
  - 添加左侧检索栏
  - 实现关键词过滤逻辑
  - 新增编辑功能
  - 优化布局样式

- `src/api/stock.js`
  - 新增 `updateCategory` API 方法

#### 后端文件
- `src-tauri/src/commands/category_commands.rs`
  - 新增 `update_category` 命令实现

- `src-tauri/src/lib.rs`
  - 注册 `update_category` 命令到 invoke_handler

### 4. 技术实现细节

#### 关键词检索
```javascript
const filteredCategories = computed(() => {
  if (!searchKeyword.value) {
    return categories.value
  }
  const keyword = searchKeyword.value.toLowerCase()
  return categories.value.filter(item => 
    item.name.toLowerCase().includes(keyword) ||
    item.code.toLowerCase().includes(keyword) ||
    (item.description && item.description.toLowerCase().includes(keyword))
  )
})
```

#### 编辑功能
- 点击编辑按钮时，保存当前行 ID 到 `editId`
- 设置 `isEdit` 标志位为 true
- 填充表单数据到 `formData`
- 提交时根据 `isEdit` 判断调用 create 或 update API

#### 样式布局
```css
.category-management {
  height: 100%;
  display: flex;
  padding: 16px;
  gap: 16px;
}

.sidebar {
  width: 240px;
  flex-shrink: 0;
}

.content {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.table-container {
  flex: 1;
  overflow: hidden;
}
```

### 5. 依赖说明
- 使用 `@vicons/ionicons5` 的 `SearchOutline` 图标
- 使用 Naive UI 的 `NInput`、`NIcon`、`NSpace` 组件
- 使用 Vue 3 的 `computed` 进行响应式过滤

### 6. 后续优化建议
- 可考虑在左侧栏添加分类树形结构
- 可添加批量操作功能
- 可添加分类排序功能
- 可添加分类导入导出功能