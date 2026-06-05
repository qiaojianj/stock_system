# Naive UI useMessage 错误修复文档

## 问题描述

**错误信息：**
```
[Vue warn]: Unhandled error during execution of setup function 
Uncaught Error: [naive/use-message]: No outer <n-message-provider /> founded.
```

**错误位置：** `App.vue:64:17`

## 问题原因

在 `App.vue` 组件的 setup 函数顶层直接调用 `useMessage()`，但 `<n-message-provider>` 组件在同一组件的模板中定义。由于 setup 执行时模板尚未渲染，导致 `useMessage()` 无法找到外层的 `<n-message-provider>` 上下文。

## 解决方案

使用 Naive UI 提供的 `createDiscreteApi` 方法创建独立的 message API，该方法不依赖于组件上下文。

### 修改前代码

```javascript
import { NIcon, darkTheme, useMessage } from 'naive-ui'

const message = useMessage()
```

### 修改后代码

```javascript
import { NIcon, darkTheme, createDiscreteApi } from 'naive-ui'

const { message } = createDiscreteApi(['message'])
```

## 技术说明

- **`useMessage()`**: 必须在 `<n-message-provider>` 组件的子组件中使用，依赖注入上下文
- **`createDiscreteApi(['message'])`**: 创建独立的 API 实例，可在任何地方使用，不依赖组件树

## 修复时间

2026-06-04

## 相关链接

- [Naive UI Message 文档](https://www.naiveui.com/zh-CN/os-theme/components/message)
- [Naive UI Q&A - 在 setup 外部使用](https://www.naiveui.com/zh-CN/os-theme/components/message#Q-&-A)