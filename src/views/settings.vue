<template>
    <div class="settings-page">
        <div class="section-grid">
            <div class="section-card">
                <div class="section-header">
                    <div class="section-icon-wrapper">
                        <n-icon :component="isDarkTheme ? MoonOutline : SunnyOutline" size="20" color="var(--c-primary)" />
                    </div>
                    <span class="section-title">外观设置</span>
                </div>
                <div class="setting-row">
                    <div class="setting-info">
                        <span class="setting-label">主题模式</span>
                        <span class="setting-desc">切换深色主题或浅色主题</span>
                    </div>
                    <n-button @click="toggleTheme" :type="isDarkTheme ? 'warning' : 'default'" size="small">
                        <template #icon>
                            <n-icon :component="isDarkTheme ? SunnyOutline : MoonOutline" size="16" />
                        </template>
                        {{ isDarkTheme ? '浅色主题' : '深色主题' }}
                    </n-button>
                </div>
            </div>

            <div class="section-card">
                <div class="section-header">
                    <div class="section-icon-wrapper">
                        <n-icon :component="ServerOutline" size="20" color="var(--c-primary)" />
                    </div>
                    <span class="section-title">数据管理</span>
                </div>

                <div class="setting-row">
                    <div class="setting-info">
                        <span class="setting-label">存储位置</span>
                        <span class="setting-desc path-text">{{ dbPath || '加载中...' }}</span>
                    </div>
                    <n-button size="small" @click="handleChangePath" :loading="changingPath">
                        <template #icon>
                            <n-icon :component="FolderOpenOutline" size="16" />
                        </template>
                        更改
                    </n-button>
                </div>

                <div class="divider-line"></div>

                <div class="setting-row">
                    <div class="setting-info">
                        <span class="setting-label">备份数据库</span>
                        <span class="setting-desc">将数据库导出到指定位置</span>
                    </div>
                    <n-button size="small" type="info" @click="handleBackup" :loading="backingUp">
                        <template #icon>
                            <n-icon :component="DownloadOutline" size="16" />
                        </template>
                        备份
                    </n-button>
                </div>

                <div class="divider-line"></div>

                <div class="setting-row">
                    <div class="setting-info">
                        <span class="setting-label">还原数据库</span>
                        <span class="setting-desc">从备份文件恢复数据</span>
                    </div>
                    <n-button size="small" type="warning" @click="handleRestore" :loading="restoring">
                        <template #icon>
                            <n-icon :component="CloudUploadOutline" size="16" />
                        </template>
                        还原
                    </n-button>
                </div>

                <div class="divider-line"></div>

                <div class="setting-row">
                    <div class="setting-info">
                        <span class="setting-label">测试数据</span>
                        <span class="setting-desc">插入示例商品、分类、交易等数据</span>
                    </div>
                    <n-button size="small" @click="handleSeed" :loading="seeding">
                        <template #icon>
                            <n-icon :component="AddOutline" size="16" />
                        </template>
                        插入
                    </n-button>
                </div>
            </div>

            <div class="section-card">
                <div class="section-header">
                    <div class="section-icon-wrapper">
                        <n-icon :component="PersonOutline" size="20" color="var(--c-primary)" />
                    </div>
                    <span class="section-title">账号管理</span>
                </div>
                <div class="setting-row">
                    <div class="setting-info">
                        <span class="setting-label">当前用户</span>
                        <span class="setting-desc">{{ currentUser }}</span>
                    </div>
                    <n-button type="error" size="small" @click="handleLogout">
                        <template #icon>
                            <n-icon :component="LogOutOutline" size="16" />
                        </template>
                        退出登录
                    </n-button>
                </div>
            </div>

            <div class="section-card">
                <div class="section-header">
                    <div class="section-icon-wrapper">
                        <n-icon :component="BusinessOutline" size="20" color="var(--c-primary)" />
                    </div>
                    <span class="section-title">应用信息</span>
                </div>
                <div class="info-form">
                    <n-grid :cols="2" :x-gap="12" :y-gap="8">
                        <n-gi>
                            <div class="info-field">
                                <span class="info-label">应用名称</span>
                                <n-input v-model:value="appSettings.app_name" size="small" placeholder="应用名称" />
                            </div>
                        </n-gi>
                        <n-gi>
                            <div class="info-field">
                                <span class="info-label">公司名称</span>
                                <n-input v-model:value="appSettings.company_name" size="small" placeholder="公司名称" />
                            </div>
                        </n-gi>
                        <n-gi>
                            <div class="info-field">
                                <span class="info-label">公司地址</span>
                                <n-input v-model:value="appSettings.company_address" size="small" placeholder="公司地址" />
                            </div>
                        </n-gi>
                        <n-gi>
                            <div class="info-field">
                                <span class="info-label">联系电话</span>
                                <n-input v-model:value="appSettings.company_phone" size="small" placeholder="联系电话" />
                            </div>
                        </n-gi>
                        <n-gi>
                            <div class="info-field">
                                <span class="info-label">公司邮箱</span>
                                <n-input v-model:value="appSettings.company_email" size="small" placeholder="公司邮箱" />
                            </div>
                        </n-gi>
                        <n-gi>
                            <div class="info-field">
                                <span class="info-label">公司网站</span>
                                <n-input v-model:value="appSettings.company_website" size="small" placeholder="公司网站" />
                            </div>
                        </n-gi>
                    </n-grid>
                    <div class="info-save-row">
                        <n-button size="small" type="primary" @click="handleSaveSettings" :loading="savingSettings">保存</n-button>
                    </div>
                </div>
            </div>

            <div class="section-card">
                <div class="section-header">
                    <div class="section-icon-wrapper">
                        <n-icon :component="InformationCircleOutline" size="20" color="var(--c-primary)" />
                    </div>
                    <span class="section-title">关于</span>
                </div>
                <div class="about-info">
                    <div class="about-row">
                        <span class="about-label">应用名称</span>
                        <span class="about-value">{{ appSettings.app_name || '库存管理系统' }}</span>
                    </div>
                    <div class="about-row">
                        <span class="about-label">版本</span>
                        <span class="about-value">1.0.0</span>
                    </div>
                    <div class="about-row">
                        <span class="about-label">技术栈</span>
                        <span class="about-value">Tauri + Vue 3 + Naive UI</span>
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useMessage, useDialog } from 'naive-ui'
import { open } from '@tauri-apps/plugin-dialog'
import {
    MoonOutline,
    SunnyOutline,
    LogOutOutline,
    ServerOutline,
    FolderOpenOutline,
    DownloadOutline,
    CloudUploadOutline,
    PersonOutline,
    InformationCircleOutline,
    AddOutline,
    BusinessOutline
} from '@vicons/ionicons5'
import { getCurrentDbPath, backupDatabase, changeDbPath, restoreDatabase, seedTestData, getAppSettings, updateAppSettings } from '../api/stock'

const message = useMessage()
const dialog = useDialog()
const isDarkTheme = ref(false)
const dbPath = ref('')
const currentUser = ref('admin')
const backingUp = ref(false)
const changingPath = ref(false)
const restoring = ref(false)
const seeding = ref(false)
const savingSettings = ref(false)

const appSettings = ref({
    app_name: '库存管理系统',
    company_name: '',
    company_address: '',
    company_phone: '',
    company_email: '',
    company_website: ''
})

const emit = defineEmits(['logout'])

const loadDbPath = async () => {
    try {
        dbPath.value = await getCurrentDbPath()
    } catch (e) {
        dbPath.value = '获取失败'
    }
}

const loadAppSettings = async () => {
    try {
        const s = await getAppSettings()
        appSettings.value = {
            app_name: s.app_name || '库存管理系统',
            company_name: s.company_name || '',
            company_address: s.company_address || '',
            company_phone: s.company_phone || '',
            company_email: s.company_email || '',
            company_website: s.company_website || ''
        }
    } catch (e) {}
}

const handleSaveSettings = async () => {
    savingSettings.value = true
    try {
        await updateAppSettings(appSettings.value)
        message.success('应用信息已保存')
    } catch (e) {
        message.error('保存失败: ' + e)
    } finally {
        savingSettings.value = false
    }
}

const toggleTheme = () => {
    isDarkTheme.value = !isDarkTheme.value
    localStorage.setItem('theme', isDarkTheme.value ? 'dark' : 'light')
    window.dispatchEvent(new CustomEvent('theme-change', {
        detail: { isDark: isDarkTheme.value }
    }))
    message.success(`已切换到${isDarkTheme.value ? '深色' : '浅色'}主题`)
}

const handleBackup = async () => {
    const selected = await open({
        directory: true,
        title: '选择备份保存位置'
    })
    if (!selected) return

    backingUp.value = true
    try {
        const dir = typeof selected === 'string' ? selected : selected.path
        const now = new Date()
        const ts = `${now.getFullYear()}${String(now.getMonth() + 1).padStart(2, '0')}${String(now.getDate()).padStart(2, '0')}_${String(now.getHours()).padStart(2, '0')}${String(now.getMinutes()).padStart(2, '0')}`
        const backupPath = `${dir}/stock_backup_${ts}.db`
        await backupDatabase(backupPath)
        message.success('备份成功')
    } catch (e) {
        message.error(`备份失败: ${e}`)
    } finally {
        backingUp.value = false
    }
}

const handleChangePath = async () => {
    const selected = await open({
        directory: true,
        title: '选择新的数据存储位置'
    })
    if (!selected) return

    dialog.warning({
        title: '更改存储位置',
        content: '更改存储位置后，当前数据将复制到新位置。确认更改？',
        positiveText: '确认',
        negativeText: '取消',
        onPositiveClick: async () => {
            changingPath.value = true
            try {
                const dir = typeof selected === 'string' ? selected : selected.path
                const newPath = await changeDbPath(dir)
                dbPath.value = newPath
                message.success('存储位置已更改')
            } catch (e) {
                message.error(`更改失败: ${e}`)
            } finally {
                changingPath.value = false
            }
        }
    })
}

const handleRestore = async () => {
    const selected = await open({
        multiple: false,
        filters: [{ name: '数据库文件', extensions: ['db'] }],
        title: '选择备份文件'
    })
    if (!selected) return

    dialog.warning({
        title: '还原数据库',
        content: '还原操作将覆盖当前所有数据，此操作不可撤销。确认还原？',
        positiveText: '确认还原',
        negativeText: '取消',
        onPositiveClick: async () => {
            restoring.value = true
            try {
                const filePath = typeof selected === 'string' ? selected : selected.path
                await restoreDatabase(filePath)
                message.success('数据库已还原，部分功能可能需要重启应用生效')
            } catch (e) {
                message.error(`还原失败: ${e}`)
            } finally {
                restoring.value = false
            }
        }
    })
}

const handleLogout = () => {
    emit('logout')
}

const handleSeed = async () => {
    dialog.warning({
        title: '插入测试数据',
        content: '将插入示例分类、单位、库房、商品和交易数据。仅当数据库为空时生效，确认？',
        positiveText: '确认',
        negativeText: '取消',
        onPositiveClick: async () => {
            seeding.value = true
            try {
                const result = await seedTestData()
                message.success(result)
            } catch (e) {
                message.error(`插入失败: ${e}`)
            } finally {
                seeding.value = false
            }
        }
    })
}

onMounted(() => {
    const savedTheme = localStorage.getItem('theme')
    if (savedTheme === 'dark') {
        isDarkTheme.value = true
    }
    const user = localStorage.getItem('currentUser')
    if (user) {
        currentUser.value = user
    }
    loadDbPath()
    loadAppSettings()
})
</script>

<style scoped>
.settings-page {
    padding: 24px;
    height: 100%;
    overflow-y: auto;
    background: var(--c-bg);
}

.section-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 16px;
}

.section-card {
    background: var(--c-bg-card);
    border-radius: var(--radius-lg);
    padding: 20px;
    box-shadow: var(--shadow-sm);
    border: 1px solid var(--c-border);
}

.section-header {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 16px;
}

.section-icon-wrapper {
    width: 32px;
    height: 32px;
    border-radius: var(--radius-md);
    background: var(--c-primary-faded);
    display: flex;
    align-items: center;
    justify-content: center;
}

.section-title {
    font-size: 15px;
    font-weight: 600;
    color: var(--c-text-base);
}

.setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 0;
}

.setting-info {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1;
}

.setting-label {
    font-size: 13px;
    font-weight: 500;
    color: var(--c-text-base);
}

.setting-desc {
    font-size: 12px;
    color: var(--c-text-tertiary);
}

.path-text {
    word-break: break-all;
    font-family: var(--font-mono);
    font-size: 11px;
}

.divider-line {
    height: 1px;
    background: var(--c-border);
    margin: 4px 0;
}

.about-info {
    display: flex;
    flex-direction: column;
    gap: 8px;
}

.about-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 6px 0;
}

.about-label {
    font-size: 12px;
    color: var(--c-text-tertiary);
}

.about-value {
    font-size: 13px;
    font-weight: 500;
    color: var(--c-text-base);
}

.info-form {
    margin-top: 4px;
}

.info-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
}

.info-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--c-text-secondary);
}

.info-save-row {
    display: flex;
    justify-content: flex-end;
    margin-top: 12px;
}
</style>
