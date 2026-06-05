<template>
    <n-config-provider :theme="currentTheme" :theme-overrides="themeOverrides">
        <n-dialog-provider>
            <n-message-provider>
            <!-- 未登录时显示登录界面 -->
            <login-page v-if="!isLoggedIn" @login-success="handleLoginSuccess" />

            <!-- 已登录时显示主应用界面 -->
            <template v-else>
                <n-layout has-sider style="height: 100vh;">
                    <!-- 左侧菜单 -->
                    <n-layout-sider bordered collapse-mode="width" :collapsed-width="64" :width="240"
                        :collapsed="collapsed" show-trigger @collapse="collapsed = true" @expand="collapsed = false">
                        <n-menu :collapsed="collapsed" :collapsed-width="64" :collapsed-icon-size="22"
                            :options="menuOptions" @update:value="handleMenuSelect" style="height: 100%;" />
                    </n-layout-sider>

                    <!-- 右侧内容区 -->
                    <n-layout content-style="display:flex; flex-direction:column; overflow:hidden;">
                        <!-- 顶部窗口操作工具栏 -->
                        <window-controls :is-dark="isDarkTheme" />

                        <!-- 内容区域 -->
                        <n-layout-content content-style="padding: 0; overflow: hidden;">
                            <statistics-panel v-if="currentPage === 'dashboard'" />
                            <product-management v-else-if="currentPage === 'products'" />
                            <category-management v-else-if="currentPage === 'categories'" />
                            <unit-management v-else-if="currentPage === 'units'" />
                            <storage-location-management v-else-if="currentPage === 'storage'" />
                            <inventory-query v-else-if="currentPage === 'inventory'" />
                            <transaction-page v-else-if="currentPage === 'transaction'" />
                            <settings-page v-else-if="currentPage === 'settings'" @logout="handleLogout" />
                            <user-management v-else-if="currentPage === 'users'" />
                            <about-page v-else-if="currentPage === 'about'" />
                        </n-layout-content>
                    </n-layout>
                </n-layout>
            </template>
        </n-message-provider>
        </n-dialog-provider>
    </n-config-provider>
</template>

<script setup>
import { h, ref, computed, onMounted, onUnmounted } from 'vue'
import { NIcon, darkTheme, createDiscreteApi } from 'naive-ui'
import { invoke } from '@tauri-apps/api/core'
import {
    CubeOutline,
    SearchOutline,
    SwapHorizontalOutline,
    SettingsOutline,
    StatsChartOutline,
    FolderOutline,
    ResizeOutline,
    LocationOutline,
    InformationCircleOutline,
    PeopleOutline
} from '@vicons/ionicons5'
import ProductManagement from './views/product_management.vue'
import InventoryQuery from './views/inventory_query.vue'
import TransactionPage from './views/transaction.vue'
import StatisticsPanel from './components/statistics_panel.vue'
import CategoryManagement from './views/category_management.vue'
import UnitManagement from './views/unit_management.vue'
import StorageLocationManagement from './views/storage_location_management.vue'
import SettingsPage from './views/settings.vue'
import AboutPage from './views/about.vue'
import UserManagement from './views/user_management.vue'
import LoginPage from './views/login.vue'
import WindowControls from './components/window_controls.vue'
import { themeOverrides as themeOverridesConfig } from './styles/theme'

const { message } = createDiscreteApi(['message'])
const collapsed = ref(true)
const currentPage = ref('dashboard')
const isDarkTheme = ref(false)
const isLoggedIn = ref(false)

const currentTheme = computed(() => {
    return isDarkTheme.value ? darkTheme : null
})

const themeOverrides = computed(() => {
    return themeOverridesConfig
})

const handleThemeChange = (event) => {
    isDarkTheme.value = event.detail.isDark
    document.documentElement.classList.toggle('is-dark', event.detail.isDark)
}

const handleLoginSuccess = async (user) => {
    isLoggedIn.value = true
    try {
        await invoke('resize_window_after_login')
    } catch (error) {
        console.error('调整窗口大小失败:', error)
    }
}

const handleLogout = async () => {
    localStorage.removeItem('isLoggedIn')
    localStorage.removeItem('currentUser')
    isLoggedIn.value = false
    currentPage.value = 'dashboard'
    message.success('已退出登录')
    try {
        await invoke('resize_window_after_logout')
    } catch (error) {
        console.error('调整窗口大小失败:', error)
    }
}

const renderIcon = (icon) => {
    return () => h(NIcon, null, { default: () => h(icon) })
}

const menuOptions = [
    {
        label: '统计分析',
        key: 'dashboard',
        icon: renderIcon(StatsChartOutline)
    },
    {
        label: '商品管理',
        key: 'products',
        icon: renderIcon(CubeOutline)
    },
    {
        label: '分类管理',
        key: 'categories',
        icon: renderIcon(FolderOutline)
    },
    {
        label: '计量单位',
        key: 'units',
        icon: renderIcon(ResizeOutline)
    },
    {
        label: '库房位置',
        key: 'storage',
        icon: renderIcon(LocationOutline)
    },
    {
        label: '库存查询',
        key: 'inventory',
        icon: renderIcon(SearchOutline)
    },
    {
        label: '入库/出库',
        key: 'transaction',
        icon: renderIcon(SwapHorizontalOutline)
    },
    {
        label: '系统设置',
        key: 'settings',
        icon: renderIcon(SettingsOutline)
    },
    {
        label: '用户管理',
        key: 'users',
        icon: renderIcon(PeopleOutline)
    },
    {
        label: '关于我们',
        key: 'about',
        icon: renderIcon(InformationCircleOutline)
    }
]

const handleMenuSelect = (key) => {
    currentPage.value = key
    localStorage.setItem('currentPage', key)
}

onMounted(async () => {
    const loggedIn = localStorage.getItem('isLoggedIn')
    if (loggedIn === 'true') {
        isLoggedIn.value = true
        try {
            await invoke('resize_window_after_login')
        } catch (error) {
            console.error('调整窗口大小失败:', error)
        }
    }

    const savedPage = localStorage.getItem('currentPage')
    if (savedPage && menuOptions.some(option => option.key === savedPage)) {
        currentPage.value = savedPage
    }

    const savedTheme = localStorage.getItem('theme')
    if (savedTheme === 'dark') {
        isDarkTheme.value = true
        document.documentElement.classList.add('is-dark')
    }

    window.addEventListener('theme-change', handleThemeChange)
})

onUnmounted(() => {
    window.removeEventListener('theme-change', handleThemeChange)
})
</script>
