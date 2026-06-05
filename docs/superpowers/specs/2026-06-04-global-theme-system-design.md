# 全局主题系统设计

## 概述
为库存管理系统定义完整的全局样式系统，包括 CSS 设计 Token、全局元素样式、Naive UI 主题配置。

## 文件结构

```
src/
├── styles/                # 新增
│   ├── tokens.css         # CSS 自定义属性（颜色、间距、圆角、阴影、字体等）
│   ├── global.css         # 全局元素样式（滚动条、选中、焦点、过渡）
│   └── theme.js           # Naive UI themeOverrides 完整配置
├── main.js                # 修改：引入 global.css
├── App.vue                # 修改：使用独立 theme.js 替代内联 themeOverrides
```

## 1. CSS Design Tokens (`tokens.css`)

### 颜色系统
| Token | 亮色 | 暗色 |
|-------|------|------|
| `--c-primary` | `#18a058` | `#63e2b7` |
| `--c-primary-hover` | `#36ad6a` | `#7fe7c4` |
| `--c-primary-pressed` | `#0c7a43` | `#3bc99a` |
| `--c-primary-suppl` | `#18a058` | `#63e2b7` |
| `--c-primary-faded` | `rgba(24,160,88,0.12)` | `rgba(99,226,183,0.15)` |
| `--c-bg` | `#f5f7fa` | `#101020` |
| `--c-bg-card` | `#ffffff` | `#1a1a2e` |
| `--c-bg-elevated` | `#ffffff` | `#1e1e36` |
| `--c-bg-sidebar` | `#ffffff` | `#151528` |
| `--c-bg-header` | `rgba(255,255,255,0.85)` | `rgba(21,21,40,0.95)` |
| `--c-text-base` | `#1f2937` | `#e5e7eb` |
| `--c-text-secondary` | `#6b7280` | `#9ca3af` |
| `--c-text-tertiary` | `#9ca3af` | `#6b7280` |
| `--c-text-disabled` | `#d1d5db` | `#4b5563` |
| `--c-border` | `#e5e7eb` | `rgba(255,255,255,0.10)` |
| `--c-border-strong` | `#d1d5db` | `rgba(255,255,255,0.18)` |
| `--c-success` | `#18a058` | `#63e2b7` |
| `--c-warning` | `#f0a020` | `#f0a020` |
| `--c-error` | `#d03050` | `#e88080` |
| `--c-info` | `#2080f0` | `#70b8ff` |

### 间距系统 (4px 为基础单位)
| Token | 值 |
|-------|-----|
| `--space-xs` | `4px` |
| `--space-sm` | `8px` |
| `--space-md` | `12px` |
| `--space-lg` | `16px` |
| `--space-xl` | `24px` |
| `--space-2xl` | `32px` |
| `--space-3xl` | `48px` |

### 圆角系统
| Token | 值 |
|-------|-----|
| `--radius-sm` | `4px` |
| `--radius-md` | `8px` |
| `--radius-lg` | `12px` |
| `--radius-xl` | `16px` |
| `--radius-round` | `50%` |

### 阴影
| Token | 亮色 | 暗色 |
|-------|------|------|
| `--shadow-sm` | `0 1px 3px rgba(0,0,0,0.08)` | `0 1px 3px rgba(0,0,0,0.4)` |
| `--shadow-md` | `0 4px 12px rgba(0,0,0,0.1)` | `0 4px 12px rgba(0,0,0,0.5)` |
| `--shadow-lg` | `0 8px 24px rgba(0,0,0,0.12)` | `0 8px 24px rgba(0,0,0,0.6)` |

### 排版
| Token | 值 |
|-------|-----|
| `--font-family` | `-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif` |
| `--font-mono` | `'SF Mono', 'Fira Code', 'Consolas', monospace` |
| `--font-size-xs` | `12px` |
| `--font-size-sm` | `13px` |
| `--font-size-md` | `14px` |
| `--font-size-lg` | `16px` |
| `--font-size-xl` | `20px` |
| `--font-size-2xl` | `24px` |
| `--font-size-3xl` | `32px` |
| `--font-weight-normal` | `400` |
| `--font-weight-medium` | `500` |
| `--font-weight-semibold` | `600` |
| `--font-weight-bold` | `700` |
| `--line-height` | `1.6` |

### 过渡
| Token | 值 |
|-------|-----|
| `--transition-fast` | `0.15s ease` |
| `--transition-base` | `0.3s ease` |
| `--transition-slow` | `0.5s ease` |

### z-index 层级
| Token | 值 |
|-------|-----|
| `--z-header` | `100` |
| `--z-modal` | `1000` |
| `--z-message` | `2000` |

## 2. 全局基础样式 (`global.css`)

- 引用 `tokens.css` 作为 `@import`
- **滚动条**: 宽度 `8px`，thumb 使用 `--c-primary-faded` 颜色，hover 加深
- **选中颜色**: `::selection` 使用 `--c-primary` 半透明
- **Focus 样式**: 统一 outline 为主色（配合 not(:focus-visible) 策略）
- **字体渲染**: `text-rendering: optimizeLegibility` + `-webkit-font-smoothing: antialiased`
- **全局过渡**: color/background-color/border-color 应用 `--transition-base`
- **body**: 背景 `var(--c-bg)`，颜色 `var(--c-text-base)`，自动切换

## 3. Naive UI 主题配置 (`theme.js`)

导出 `themeOverrides` 对象，覆盖以下组件：
- **Common**: 颜色 token 与 CSS 变量保持一致
- **Layout**: header 模糊背景、sider 背景色
- **Menu**: 选中项圆角 6px、悬停背景、图标颜色
- **Card**: 圆角 8px、内边距 24px、标题颜色
- **Button**: 圆角 8px、高度（small/medium/large）
- **Input**: 圆角 8px、边框颜色、高度
- **Select**: 圆角 8px、菜单圆角
- **DataTable**: 表头背景 `--c-bg`、td 行高、条纹色
- **Modal**: 圆角 12px、内边距
- **Tag**: 圆角 6px
- **Divider**: 标题颜色
- **Form**: label 字重
- **Statistic**: 标签颜色

## 4. 修改的文件

- `src/main.js`: 添加 `import './styles/global.css'`
- `src/App.vue`: `import { themeOverrides } from './styles/theme'`，替换内联对象
