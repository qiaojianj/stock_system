# 登录界面优化文档

## 优化概述

对登录界面进行了全面的视觉优化和主题适配，提升用户体验和视觉效果。

## 主要优化内容

### 1. 主题适配

- **深色主题支持**：添加深色模式切换功能
- **动态主题监听**：监听全局主题变化事件 `theme-change`
- **主题状态同步**：从 localStorage 读取主题状态并保持同步
- **颜色动态调整**：Logo 图标颜色根据主题动态变化
  - 亮色主题：`#18a058` (绿色)
  - 深色主题：`#63e2b7` (青绿色)

### 2. 视觉效果增强

#### 背景优化
- **渐变背景**：
  - 亮色主题：紫色渐变 (`#667eea` → `#764ba2`)
  - 深色主题：深蓝渐变 (`#1a1a2e` → `#16213e` → `#0f3460`)
- **粒子动画**：添加 20 个浮动粒子，营造科技感
  - 亮色主题：白色半透明粒子
  - 深色主题：青绿色半透明粒子

#### 卡片优化
- **毛玻璃效果**：`backdrop-filter: blur(20px)`
- **圆角增大**：从 16px 增至 20px
- **阴影增强**：
  - 亮色主题：`0 20px 60px rgba(0, 0, 0, 0.3)`
  - 深色主题：`0 20px 60px rgba(0, 0, 0, 0.5)`
- **背景透明度**：95% 不透明度，保持通透感

#### Logo 动画
- **脉冲动画**：Logo 图标添加呼吸动画效果
- **尺寸增大**：从 60px 增至 64px

### 3. 布局优化

- **卡片宽度**：从 420px 增至 440px
- **内边距调整**：从 40px 增至 44px
- **标题字号**：从 28px 增至 32px
- **字重增强**：标题字重从 600 增至 700
- **字间距**：副标题添加 2px 字间距并转为大写

### 4. 交互优化

#### 登录按钮
- **高度增加**：44px
- **字号增大**：16px
- **字重增强**：600
- **悬停效果**：
  - 向上位移 2px
  - 添加阴影光晕效果
  - 亮色主题：绿色光晕
  - 深色主题：青绿色光晕

### 5. 响应式优化

- 移动端（< 480px）保持良好显示
- 卡片宽度自适应为 90%
- 标题字号调整为 26px

## 技术实现

### 主题切换机制

```javascript
const isDark = ref(false)

const handleThemeChange = (event) => {
    isDark.value = event.detail.isDark
}

onMounted(() => {
    const savedTheme = localStorage.getItem('theme')
    if (savedTheme === 'dark') {
        isDark.value = true
    }
    window.addEventListener('theme-change', handleThemeChange)
})

onUnmounted(() => {
    window.removeEventListener('theme-change', handleThemeChange)
})
```

### CSS 主题类

```css
.is-dark .login-background {
    background: linear-gradient(135deg, #1a1a2e 0%, #16213e 50%, #0f3460 100%);
}
```

### 粒子动画

```javascript
const getParticleStyle = (index) => {
    const size = Math.random() * 4 + 2
    const x = Math.random() * 100
    const y = Math.random() * 100
    const delay = Math.random() * 20
    const duration = Math.random() * 10 + 10
    
    return {
        left: `${x}%`,
        top: `${y}%`,
        width: `${size}px`,
        height: `${size}px`,
        animationDelay: `${delay}s`,
        animationDuration: `${duration}s`
    }
}
```

## 修复问题

同时修复了 `useMessage` 错误：
- 从 `useMessage()` 改为 `createDiscreteApi(['message'])`
- 避免组件上下文依赖问题

## 优化时间

2026-06-04

## 效果预览

### 亮色主题
- 紫色渐变背景
- 白色半透明卡片
- 绿色主题色
- 白色浮动粒子

### 深色主题
- 深蓝渐变背景
- 深色半透明卡片
- 青绿色主题色
- 青绿色浮动粒子