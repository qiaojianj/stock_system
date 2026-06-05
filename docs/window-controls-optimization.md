# 无标题栏窗口优化文档

## 优化概述

为无标题栏窗口添加自定义窗口控制按钮（最小化、最大化、关闭），并适配主题。

## 主要优化内容

### 1. 创建窗口控制组件

**文件：** `src/components/window_controls.vue`

**功能特性：**
- 最小化按钮：点击最小化窗口
- 最大化按钮：点击切换最大化/还原状态
- 关闭按钮：点击关闭窗口（红色悬停效果）
- 拖拽区域：除按钮外区域可拖拽移动窗口
- 主题适配：按钮颜色根据主题动态变化

**技术实现：**
```vue
<template>
  <div class="window-controls" :class="{ 'is-dark': isDark }">
    <div class="drag-region"></div>
    <div class="controls">
      <button class="control-btn minimize" @click="handleMinimize">
        <!-- 最小化图标 -->
      </button>
      <button class="control-btn maximize" @click="handleMaximize">
        <!-- 最大化图标 -->
      </button>
      <button class="control-btn close" @click="handleClose">
        <!-- 关闭图标 -->
      </button>
    </div>
  </div>
</template>
```

**Tauri API 调用：**
```javascript
import { getCurrentWindow } from '@tauri-apps/api/window'

const appWindow = getCurrentWindow()

const handleMinimize = async () => {
    await appWindow.minimize()
}

const handleMaximize = async () => {
    await appWindow.toggleMaximize()
}

const handleClose = async () => {
    await appWindow.close()
}
```

### 2. Tauri 配置修改

**文件：** `src-tauri/tauri.conf.json`

添加 `decorations: false` 配置，移除系统标题栏：

```json
{
  "title": "库存管理系统",
  "width": 800,
  "height": 500,
  "resizable": true,
  "fullscreen": false,
  "center": true,
  "decorations": false
}
```

### 3. 登录界面集成

**文件：** `src/views/login.vue`

**修改内容：**
- 引入 `WindowControls` 组件
- 添加窗口控制按钮到顶部
- 调整容器 padding-top: 32px，为控制栏留出空间

```vue
<template>
  <div class="login-container" :class="{ 'is-dark': isDark }">
    <window-controls :is-dark="isDark" />
    <!-- 登录表单内容 -->
  </div>
</template>

<style scoped>
.login-container {
    padding-top: 32px;
}
</style>
```

### 4. 主应用界面集成

**文件：** `src/App.vue`

**修改内容：**
- 引入 `WindowControls` 组件
- 在已登录状态下显示窗口控制按钮
- 主布局添加 padding-top: 32px

```vue
<template v-else>
    <window-controls :is-dark="isDarkTheme" />
    <n-layout has-sider style="height: 100vh; padding-top: 32px;">
        <!-- 主应用内容 -->
    </n-layout>
</template>
```

### 5. 样式设计

**窗口控制栏样式：**

```css
.window-controls {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: 32px;
    z-index: 9999;
}

.drag-region {
    flex: 1;
    height: 100%;
    -webkit-app-region: drag;  /* 可拖拽区域 */
}

.control-btn {
    width: 46px;
    height: 100%;
    color: rgba(255, 255, 255, 0.8);
}

.control-btn:hover {
    background: rgba(255, 255, 255, 0.1);
}

.control-btn.close:hover {
    background: #e81123;  /* 关闭按钮红色悬停 */
    color: #fff;
}
```

**主题适配：**
- 亮色主题：白色半透明按钮
- 深色主题：降低按钮透明度

### 6. 按钮图标

使用 SVG 绘制简洁的窗口控制图标：

**最小化：** 水平横线
**最大化：** 空心方框
**关闭：** X 形状

## 技术要点

### 1. 窗口拖拽

使用 CSS 属性 `-webkit-app-region: drag` 实现窗口拖拽：
- 拖拽区域：除按钮外的整个顶部栏
- 按钮区域：`-webkit-app-region: no-drag` 禁用拖拽

### 2. 层级管理

窗口控制栏 `z-index: 9999`，确保始终在最上层。

### 3. 主题同步

通过 props 传递主题状态：
```vue
<window-controls :is-dark="isDark" />
```

### 4. 响应式布局

所有页面内容添加 `padding-top: 32px`，避免被控制栏遮挡。

## 优化效果

### 视觉效果
- 自定义窗口控制按钮，风格统一
- 悬停效果流畅
- 关闭按钮红色警示效果
- 主题完美适配

### 交互体验
- 可拖拽移动窗口
- 最小化、最大化、关闭功能完整
- 按钮响应灵敏

### 技术优势
- 无标题栏，界面更简洁
- 自定义控制，样式可控
- 跨平台一致体验

## 优化时间

2026-06-04

## 相关文件

- `src/components/window_controls.vue` - 窗口控制组件
- `src/views/login.vue` - 登录界面
- `src/App.vue` - 主应用
- `src-tauri/tauri.conf.json` - Tauri 配置