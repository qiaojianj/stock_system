# 全局主题系统实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 为库存管理系统定义完整的全局样式系统（CSS 设计 Token + 全局样式 + Naive UI 主题配置）

**Architecture:** 创建 `src/styles/` 目录，包含三个文件：`tokens.css`（CSS 变量）、`global.css`（全局元素样式）、`theme.js`（Naive UI 主题覆盖）。修改 `main.js` 引入全局样式，修改 `App.vue` 使用集中式主题配置。

**Tech Stack:** Vue 3, Naive UI, CSS Custom Properties

---

### Task 1: 创建 CSS Design Tokens (`tokens.css`)

**Files:**
- Create: `src/styles/tokens.css`

- [ ] **Step 1: 创建 tokens.css，定义完整的颜色 token**

```css
/* Design Tokens */
/* 库存管理系统全局设计变量 */

:root {
  /* === Primary Colors === */
  --c-primary: #18a058;
  --c-primary-hover: #36ad6a;
  --c-primary-pressed: #0c7a43;
  --c-primary-suppl: #18a058;
  --c-primary-faded: rgba(24, 160, 88, 0.12);

  /* === Neutral Colors === */
  --c-bg: #f5f7fa;
  --c-bg-card: #ffffff;
  --c-bg-elevated: #ffffff;
  --c-bg-sidebar: #ffffff;
  --c-bg-header: rgba(255, 255, 255, 0.85);

  --c-text-base: #1f2937;
  --c-text-secondary: #6b7280;
  --c-text-tertiary: #9ca3af;
  --c-text-disabled: #d1d5db;

  --c-border: #e5e7eb;
  --c-border-strong: #d1d5db;

  /* === Semantic Colors === */
  --c-success: #18a058;
  --c-warning: #f0a020;
  --c-error: #d03050;
  --c-info: #2080f0;

  /* === Spacing (4px base) === */
  --space-xs: 4px;
  --space-sm: 8px;
  --space-md: 12px;
  --space-lg: 16px;
  --space-xl: 24px;
  --space-2xl: 32px;
  --space-3xl: 48px;

  /* === Border Radius === */
  --radius-sm: 4px;
  --radius-md: 8px;
  --radius-lg: 12px;
  --radius-xl: 16px;
  --radius-round: 50%;

  /* === Shadows === */
  --shadow-sm: 0 1px 3px rgba(0, 0, 0, 0.08);
  --shadow-md: 0 4px 12px rgba(0, 0, 0, 0.1);
  --shadow-lg: 0 8px 24px rgba(0, 0, 0, 0.12);

  /* === Typography === */
  --font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
  --font-mono: 'SF Mono', 'Fira Code', 'Cascadia Code', 'Consolas', monospace;

  --font-size-xs: 12px;
  --font-size-sm: 13px;
  --font-size-md: 14px;
  --font-size-lg: 16px;
  --font-size-xl: 20px;
  --font-size-2xl: 24px;
  --font-size-3xl: 32px;

  --font-weight-normal: 400;
  --font-weight-medium: 500;
  --font-weight-semibold: 600;
  --font-weight-bold: 700;

  --line-height: 1.6;

  /* === Transitions === */
  --transition-fast: 0.15s ease;
  --transition-base: 0.3s ease;
  --transition-slow: 0.5s ease;

  /* === Z-Index === */
  --z-header: 100;
  --z-modal: 1000;
  --z-message: 2000;
}

/* === Dark Theme Overrides === */
.is-dark {
  --c-primary: #63e2b7;
  --c-primary-hover: #7fe7c4;
  --c-primary-pressed: #3bc99a;
  --c-primary-suppl: #63e2b7;
  --c-primary-faded: rgba(99, 226, 183, 0.15);

  --c-bg: #101020;
  --c-bg-card: #1a1a2e;
  --c-bg-elevated: #1e1e36;
  --c-bg-sidebar: #151528;
  --c-bg-header: rgba(21, 21, 40, 0.95);

  --c-text-base: #e5e7eb;
  --c-text-secondary: #9ca3af;
  --c-text-tertiary: #6b7280;
  --c-text-disabled: #4b5563;

  --c-border: rgba(255, 255, 255, 0.10);
  --c-border-strong: rgba(255, 255, 255, 0.18);

  --c-success: #63e2b7;
  --c-warning: #f0a020;
  --c-error: #e88080;
  --c-info: #70b8ff;

  --shadow-sm: 0 1px 3px rgba(0, 0, 0, 0.4);
  --shadow-md: 0 4px 12px rgba(0, 0, 0, 0.5);
  --shadow-lg: 0 8px 24px rgba(0, 0, 0, 0.6);
}
```

- [ ] **Step 2: 确认 tokens.css 内容完整**

Run: 检查文件内容和语法，确保所有 token 成对出现（亮色 + 暗色）

### Task 2: 创建全局基础样式 (`global.css`)

**Files:**
- Create: `src/styles/global.css`

- [ ] **Step 1: 创建 global.css，引入 tokens.css 并定义全局元素样式**

```css
@import './tokens.css';

/* === Scrollbar === */
::-webkit-scrollbar {
  width: 6px;
  height: 6px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background-color: var(--c-border-strong);
  border-radius: 3px;
  transition: background var(--transition-fast);
}

::-webkit-scrollbar-thumb:hover {
  background-color: var(--c-text-tertiary);
}

/* === Text Selection === */
::selection {
  background: var(--c-primary-faded);
}

/* === Focus Ring === */
:focus-visible {
  outline: 2px solid var(--c-primary);
  outline-offset: 2px;
}

button:focus-visible,
a:focus-visible {
  outline-offset: 2px;
}

/* === Base Elements === */
html {
  scroll-behavior: smooth;
}

body {
  font-family: var(--font-family);
  font-size: var(--font-size-md);
  line-height: var(--line-height);
  color: var(--c-text-base);
  background-color: var(--c-bg);
  text-rendering: optimizeLegibility;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  transition:
    background-color var(--transition-base),
    color var(--transition-base);
}
```

- [ ] **Step 2: 确认 global.css 内容**

Run: 检查文件内容，确认引入和选择器覆盖正确

### Task 3: 创建 Naive UI 主题配置 (`theme.js`)

**Files:**
- Create: `src/styles/theme.js`

- [ ] **Step 1: 创建 theme.js，导出完整的 themeOverrides 配置**

```js
export const themeOverrides = {
  common: {
    primaryColor: '#18a058',
    primaryColorHover: '#36ad6a',
    primaryColorPressed: '#0c7a43',
    primaryColorSuppl: '#18a058',
    successColor: '#18a058',
    warningColor: '#f0a020',
    errorColor: '#d03050',
    infoColor: '#2080f0',
    borderRadius: '8px',
    borderRadiusSmall: '4px',
    fontWeight: '400',
    fontWeightStrong: '600',
    fontSize: '14px',
    fontSizeSmall: '12px',
    fontSizeMedium: '14px',
    fontSizeLarge: '16px',
    fontSizeHuge: '20px'
  },
  Layout: {
    color: 'var(--c-bg)',
    headerColor: 'var(--c-bg-header)',
    siderColor: 'var(--c-bg-sidebar)',
    siderBorderColor: 'var(--c-border)',
    headerColorModal: 'var(--c-bg-header)',
    bodyColor: 'var(--c-bg)'
  },
  Menu: {
    itemColorActive: 'var(--c-primary-faded)',
    itemColorActiveHover: 'var(--c-primary-faded)',
    itemTextColorActive: 'var(--c-primary)',
    itemIconColorActive: 'var(--c-primary)',
    borderRadius: '6px',
    itemHeight: '44px',
    arrowColorActive: 'var(--c-primary)',
    groupTextColor: 'var(--c-text-secondary)',
    itemTextColor: 'var(--c-text-base)',
    itemIconColor: 'var(--c-text-secondary)',
    itemColorHover: 'rgba(0,0,0,0.04)'
  },
  Card: {
    borderRadius: 'var(--radius-md)',
    paddingMedium: '24px',
    color: 'var(--c-bg-card)',
    borderColor: 'var(--c-border)',
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '600',
    closeColor: 'var(--c-text-secondary)',
    closeColorHover: 'var(--c-text-base)'
  },
  Button: {
    borderRadius: '8px',
    borderRadiusSmall: '6px',
    fontSize: '14px',
    fontSizeSmall: '12px',
    fontSizeLarge: '16px',
    heightMedium: '36px',
    heightSmall: '30px',
    heightLarge: '42px',
    fontWeight: '500',
    fontWeightStrong: '600',
    textColor: 'var(--c-text-base)',
    textColorPrimary: '#fff',
    textColorHoverPrimary: '#fff',
    colorPrimary: 'var(--c-primary)',
    colorHoverPrimary: 'var(--c-primary-hover)',
    colorPressedPrimary: 'var(--c-primary-pressed)',
    borderPrimary: 'var(--c-primary)',
    borderHoverPrimary: 'var(--c-primary-hover)',
    borderPressedPrimary: 'var(--c-primary-pressed)',
    rippleColor: 'rgba(24, 160, 88, 0.2)'
  },
  Input: {
    borderRadius: '8px',
    border: 'var(--c-border)',
    borderHover: 'var(--c-primary)',
    borderFocus: 'var(--c-primary)',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    placeholderColor: 'var(--c-text-tertiary)',
    heightMedium: '36px',
    heightSmall: '30px',
    heightLarge: '42px',
    fontSizeMedium: '14px',
    caretColor: 'var(--c-primary)'
  },
  Select: {
    borderRadius: '8px',
    menuBorderRadius: '8px',
    border: 'var(--c-border)',
    borderHover: 'var(--c-primary)',
    borderFocus: 'var(--c-primary)',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    menuColor: 'var(--c-bg-elevated)',
    menuBoxShadow: 'var(--shadow-md)'
  },
  DataTable: {
    borderRadius: '8px',
    thColor: 'var(--c-bg)',
    thTextColor: 'var(--c-text-secondary)',
    thFontWeight: '600',
    tdColor: 'var(--c-bg-card)',
    tdTextColor: 'var(--c-text-base)',
    tdColorStriped: 'rgba(0,0,0,0.02)',
    borderColor: 'var(--c-border)',
    thButtonColorHover: 'var(--c-primary-faded)',
    thIconColor: 'var(--c-text-tertiary)',
    thIconColorActive: 'var(--c-primary)',
    paginationColor: 'var(--c-text-base)'
  },
  Modal: {
    borderRadius: '12px',
    color: 'var(--c-bg-card)',
    boxShadow: 'var(--shadow-lg)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '600',
    closeColor: 'var(--c-text-secondary)',
    closeColorHover: 'var(--c-text-base)'
  },
  Tag: {
    borderRadius: '6px',
    heightMedium: '26px'
  },
  Divider: {
    titleTextColor: 'var(--c-text-base)',
    color: 'var(--c-border)'
  },
  Form: {
    labelTextColor: 'var(--c-text-base)',
    labelFontWeight: '500',
    feedbackTextColor: 'var(--c-error)',
    feedbackPadding: '4px 0 0 0'
  },
  Statistic: {
    labelTextColor: 'var(--c-text-secondary)',
    valueTextColor: 'var(--c-text-base)'
  },
  Notification: {
    borderRadius: '8px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)'
  },
  Message: {
    borderRadius: '8px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)'
  },
  Tooltip: {
    borderRadius: '6px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)'
  },
  Checkbox: {
    checkMarkColor: '#fff',
    colorChecked: 'var(--c-primary)',
    colorCheckedHover: 'var(--c-primary-hover)',
    borderChecked: 'var(--c-primary)',
    borderCheckedHover: 'var(--c-primary-hover)',
    textColor: 'var(--c-text-base)',
    sizeMedium: '18px'
  },
  Radio: {
    dotColorActive: 'var(--c-primary)',
    radioColorActive: 'var(--c-primary)',
    textColor: 'var(--c-text-base)'
  },
  Switch: {
    railColorActive: 'var(--c-primary)',
    buttonColor: '#fff'
  },
  Tree: {
    nodeTextColor: 'var(--c-text-base)',
    nodeTextColorActive: 'var(--c-primary)',
    arrowColor: 'var(--c-text-tertiary)',
    nodeColorActive: 'var(--c-primary-faded)'
  },
  Empty: {
    textColor: 'var(--c-text-tertiary)',
    iconColor: 'var(--c-text-tertiary)'
  },
  Progress: {
    railColor: 'var(--c-border)',
    color: 'var(--c-primary)',
    textColor: 'var(--c-text-secondary)'
  },
  Spin: {
    color: 'var(--c-primary)',
    textColor: 'var(--c-text-secondary)'
  },
  Slider: {
    fillColor: 'var(--c-primary)',
    fillColorHover: 'var(--c-primary-hover)',
    railColor: 'var(--c-border)',
    handleColor: 'var(--c-primary)',
    dotColor: 'var(--c-primary)'
  },
  DatePicker: {
    borderRadius: '8px',
    border: 'var(--c-border)',
    borderHover: 'var(--c-primary)',
    borderFocus: 'var(--c-primary)',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    itemColorActive: 'var(--c-primary)',
    itemTextColorActive: '#fff',
    panelColor: 'var(--c-bg-elevated)',
    panelBoxShadow: 'var(--shadow-md)'
  },
  Drawer: {
    borderRadius: '0',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '600'
  },
  Table: {
    borderRadius: '8px',
    thColor: 'var(--c-bg)',
    thTextColor: 'var(--c-text-secondary)',
    tdColor: 'var(--c-bg-card)',
    tdTextColor: 'var(--c-text-base)',
    borderColor: 'var(--c-border)'
  },
  Dialog: {
    borderRadius: '12px',
    color: 'var(--c-bg-card)',
    textColor: 'var(--c-text-base)',
    titleTextColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-lg)'
  },
  Popover: {
    borderRadius: '8px',
    color: 'var(--c-bg-elevated)',
    textColor: 'var(--c-text-base)',
    boxShadow: 'var(--shadow-md)',
    borderColor: 'var(--c-border)'
  },
  Collapse: {
    titleTextColor: 'var(--c-text-base)',
    titleFontWeight: '500',
    arrowColor: 'var(--c-text-secondary)',
    dividerColor: 'var(--c-border)'
  },
  Badge: {
    color: 'var(--c-error)',
    textColor: '#fff'
  }
}
```

- [ ] **Step 2: 确认 theme.js 导出正确**

Run: `node -e "const m = require('./src/styles/theme.js'); console.log(typeof m.themeOverrides)"` （或通过 Vite 构建时验证）

### Task 4: 修改入口文件以应用全局样式和主题配置

**Files:**
- Modify: `src/main.js`
- Modify: `src/App.vue`

- [ ] **Step 1: 在 `src/main.js` 中导入全局样式**

修改前：
```js
import { createApp } from 'vue'
import naive from 'naive-ui'
import App from './App.vue'

const app = createApp(App)
app.use(naive)
app.mount('#app')
```

修改后：
```js
import { createApp } from 'vue'
import naive from 'naive-ui'
import App from './App.vue'
import './styles/global.css'

const app = createApp(App)
app.use(naive)
app.mount('#app')
```

- [ ] **Step 2: 在 `src/App.vue` 中导入并使用集中式 themeOverrides**

在 Naive UI 导入后添加：
```js
import { themeOverrides as themeOverridesConfig } from './styles/theme'
```

找到 `themeOverrides` computed 属性（当前是返回内联对象），替换为：
```js
const themeOverrides = computed(() => {
    return themeOverridesConfig
})
```

- [ ] **Step 3: 删除 `App.vue` 中旧的 `<style>` 全局样式**

当前 `App.vue` 末尾的 `<style>` 块内容（reset + body font）已由 `global.css` 覆盖，整个 `<style>` 标签可以被移除。

### Task 5: 验证构建成功

**Files:** 无

- [ ] **Step 1: 运行 Vite 构建验证无错误**

Run: 在项目根目录下执行 `npm run build`

预期：构建成功，无报错

- [ ] **Step 2: 启动开发服务器验证**

Run: `npm run dev`（或 `npm run tauri dev`）

观察：应用正常启动，明暗主题切换时颜色正确过渡
