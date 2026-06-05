<template>
    <div class="window-controls" :class="{ 'is-dark': isDark }">
        <div class="drag-region"></div>
        <div class="controls">
            <button class="control-btn minimize" @click="handleMinimize" title="最小化">
                <svg width="12" height="12" viewBox="0 0 12 12">
                    <rect y="5" width="12" height="2" fill="currentColor"/>
                </svg>
            </button>
            <button class="control-btn maximize" @click="handleMaximize" title="最大化">
                <svg width="12" height="12" viewBox="0 0 12 12">
                    <rect x="1" y="1" width="10" height="10" stroke="currentColor" stroke-width="2" fill="none"/>
                </svg>
            </button>
            <button class="control-btn close" @click="handleClose" title="关闭">
                <svg width="12" height="12" viewBox="0 0 12 12">
                    <path d="M1 1L11 11M11 1L1 11" stroke="currentColor" stroke-width="2"/>
                </svg>
            </button>
        </div>
    </div>
</template>

<script setup>
import { getCurrentWindow } from '@tauri-apps/api/window'

const props = defineProps({
    isDark: {
        type: Boolean,
        default: false
    }
})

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
</script>

<style scoped>
.window-controls {
    position: relative;
    height: 48px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    z-index: 100;
    backdrop-filter: blur(12px);
    border-bottom: 1px solid rgba(0, 0, 0, 0.06);
}

.is-dark .window-controls {
    background: rgba(30, 30, 46, 0.95);
    border-bottom: 1px solid rgba(255, 255, 255, 0.35);
}

.drag-region {
    flex: 1;
    height: 100%;
    -webkit-app-region: drag;
}

.controls {
    display: flex;
    height: 100%;
    -webkit-app-region: no-drag;
}

.control-btn {
    width: 46px;
    height: 100%;
    border: none;
    background: transparent;
    color: rgba(0, 0, 0, 0.65);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: all 0.15s ease;
}

.is-dark .control-btn {
    color: rgba(255, 255, 255, 0.75);
}

.control-btn:hover {
    background: rgba(24, 160, 88, 0.08);
    color: #18a058;
}

.is-dark .control-btn:hover {
    background: rgba(99, 226, 183, 0.15);
    color: #63e2b7;
}

.control-btn.close:hover {
    background: #e81123;
    color: #fff;
}

.is-dark .control-btn.close:hover {
    background: #e81123;
    color: #fff;
}

.control-btn svg {
    pointer-events: none;
}
</style>