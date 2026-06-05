<template>
    <div class="login-container" :class="{ 'is-dark': isDark }">
        <div class="login-background">
            <div class="particles">
                <div v-for="i in 20" :key="i" class="particle" :style="getParticleStyle(i)"></div>
            </div>

            <div class="login-content">
                <div class="login-header">
                    <div class="logo-title-row">
                        <n-icon size="56" :color="isDark ? '#63e2b7' : '#18a058'" class="logo-icon">
                            <CubeOutline />
                        </n-icon>
                        <div class="title-group">
                            <h1 class="login-title">库存管理系统</h1>
                            <p class="login-subtitle">Stock Management System</p>
                        </div>
                    </div>
                </div>

                <div class="login-form-wrapper">
                    <n-form ref="formRef" :model="formValue" :rules="rules" class="login-form">
                        <n-form-item path="username" class="form-item">
                            <n-input v-model:value="formValue.username" placeholder="请输入用户名" size="large"
                                @keyup.enter="handleLogin">
                                <template #prefix>
                                    <n-icon :component="PersonOutline" />
                                </template>
                            </n-input>
                        </n-form-item>

                        <n-form-item path="password" class="form-item">
                            <n-input v-model:value="formValue.password" type="password" placeholder="请输入密码" size="large"
                                show-password-on="click" @keyup.enter="handleLogin">
                                <template #prefix>
                                    <n-icon :component="LockClosedOutline" />
                                </template>
                            </n-input>
                        </n-form-item>

                        <div class="form-options">
                            <n-checkbox v-model:checked="formValue.remember">
                                记住我
                            </n-checkbox>
                        </div>

                        <n-button type="primary" size="large" block :loading="loading" @click="handleLogin"
                            class="login-button">
                            登录
                        </n-button>
                    </n-form>
                </div>

                <div class="login-footer">
                    <n-text>
                        © 2024 库存管理系统 · 基于Tauri + Vue 3
                    </n-text>
                </div>
            </div>
        </div>
    </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import { createDiscreteApi } from 'naive-ui'
import { CubeOutline, PersonOutline, LockClosedOutline } from '@vicons/ionicons5'
import { authLogin } from '../api/stock'

const { message } = createDiscreteApi(['message'])
const formRef = ref(null)
const loading = ref(false)
const isDark = ref(false)

const formValue = ref({
    username: '',
    password: '',
    remember: false
})

const rules = {
    username: {
        required: true,
        message: '请输入用户名',
        trigger: 'blur'
    },
    password: {
        required: true,
        message: '请输入密码',
        trigger: 'blur'
    }
}

const emit = defineEmits(['login-success'])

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

const handleLogin = async () => {
    try {
        await formRef.value?.validate()
        loading.value = true

        const { username, password, remember } = formValue.value

        try {
            const user = await authLogin(username, password)

            if (remember) {
                localStorage.setItem('rememberedUsername', username)
                localStorage.setItem('rememberMe', 'true')
            } else {
                localStorage.removeItem('rememberedUsername')
                localStorage.removeItem('rememberMe')
            }

            localStorage.setItem('isLoggedIn', 'true')
            localStorage.setItem('currentUser', user.display_name || user.username)
            localStorage.setItem('userRole', user.role)
            localStorage.setItem('userId', String(user.id))

            message.success('登录成功！')
            emit('login-success', { username: user.username, role: user.role })
        } catch (e) {
            message.error(String(e))
        }

        loading.value = false
    } catch (error) {
        loading.value = false
    }
}


const handleThemeChange = (event) => {
    isDark.value = event.detail.isDark
}

onMounted(() => {
    const rememberedUsername = localStorage.getItem('rememberedUsername')
    const rememberMe = localStorage.getItem('rememberMe')
    const savedTheme = localStorage.getItem('theme')

    if (rememberMe === 'true' && rememberedUsername) {
        formValue.value.username = rememberedUsername
        formValue.value.remember = true
    }

    if (savedTheme === 'dark') {
        isDark.value = true
    }

    window.addEventListener('theme-change', handleThemeChange)
})

onUnmounted(() => {
    window.removeEventListener('theme-change', handleThemeChange)
})
</script>

<style scoped>
.login-container {
    width: 100%;
    height: 100vh;
    overflow: hidden;
}

.login-background {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    position: relative;
    transition: background 0.3s ease;
}

.is-dark .login-background {
    background: linear-gradient(135deg, #1a1a2e 0%, #16213e 50%, #0f3460 100%);
}

.particles {
    position: absolute;
    width: 100%;
    height: 100%;
    overflow: hidden;
    pointer-events: none;
    z-index: 1;
}

.particle {
    position: absolute;
    background: rgba(255, 255, 255, 0.3);
    border-radius: 50%;
    animation: float linear infinite;
}

.is-dark .particle {
    background: rgba(99, 226, 183, 0.2);
}

@keyframes float {

    0%,
    100% {
        transform: translateY(0) translateX(0);
        opacity: 0;
    }

    10% {
        opacity: 1;
    }

    90% {
        opacity: 1;
    }

    100% {
        transform: translateY(-100vh) translateX(20px);
        opacity: 0;
    }
}

.login-content {
    position: relative;
    z-index: 2;
    width: 100%;
    max-width: 420px;
    padding: 80px 40px 40px 40px;
    display: flex;
    flex-direction: column;
    align-items: center;
}

.login-header {
    width: 100%;
    margin-bottom: 28px;
}

.logo-title-row {
    display: flex;
    align-items: center;
    gap: 16px;
}

.logo-icon {
    animation: pulse 2s ease-in-out infinite;
    filter: drop-shadow(0 4px 12px rgba(0, 0, 0, 0.15));
    flex-shrink: 0;
}

@keyframes pulse {

    0%,
    100% {
        transform: scale(1);
    }

    50% {
        transform: scale(1.05);
    }
}

.title-group {
    display: flex;
    flex-direction: column;
    gap: 4px;
}

.login-title {
    font-size: 32px;
    font-weight: 700;
    color: #fff;
    margin: 0;
    letter-spacing: 1px;
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.2);
}

.is-dark .login-title {
    color: #fff;
}

.login-subtitle {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.85);
    margin: 0;
    letter-spacing: 2px;
    text-transform: uppercase;
    font-weight: 500;
}

.is-dark .login-subtitle {
    color: rgba(255, 255, 255, 0.75);
}

.login-form-wrapper {
    width: 100%;
    padding: 18px 22px;
    border: 1px solid rgba(255, 255, 255, 0.3);
    border-radius: 12px;
}

.is-dark .login-form-wrapper {
    border: 1px solid rgba(255, 255, 255, 0.15);
}

.login-form {
    width: 100%;
}

.form-item {
    margin-bottom: 12px;
}

.form-options {
    margin-bottom: 14px;
    display: flex;
    align-items: center;
}

.login-button {
    width: 100%;
    height: 40px;
    font-size: 15px;
    font-weight: 600;
    border-radius: 8px;
    transition: all 0.3s ease;
}

.login-button:hover {
    transform: translateY(-2px);
    box-shadow: 0 6px 20px rgba(24, 160, 88, 0.4);
}

.is-dark .login-button:hover {
    box-shadow: 0 6px 20px rgba(99, 226, 183, 0.4);
}

.login-footer {
    margin-top: 24px;
    text-align: center;
}

.login-footer .n-text {
    color: rgba(255, 255, 255, 0.7);
    font-size: 13px;
}

.is-dark .login-footer .n-text {
    color: rgba(255, 255, 255, 0.6);
}

@media (max-width: 480px) {
    .login-content {
        padding: 70px 20px 40px 20px;
        max-width: 100%;
    }
    
    .login-form-wrapper {
        padding: 24px;
    }
    
    .logo-title-row {
        gap: 16px;
    }
    
    .login-title {
        font-size: 26px;
    }
    
    .login-subtitle {
        font-size: 11px;
        letter-spacing: 1.5px;
    }
}
</style>
