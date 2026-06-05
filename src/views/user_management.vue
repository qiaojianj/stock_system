<template>
    <div class="user-management">
        <div class="toolbar">
            <div class="toolbar-left">
                <n-input v-model:value="searchKeyword" placeholder="关键词检索" clearable style="width: 240px">
                    <template #prefix><n-icon :component="SearchOutline" /></template>
                </n-input>
            </div>
            <div class="toolbar-right">
                <n-button type="primary" @click="handleOpenAdd">添加用户</n-button>
            </div>
        </div>

        <div class="table-container">
            <n-data-table :columns="columns" :data="filteredUsers" :loading="loading" :pagination="false"
                :bordered="true" :single-line="false" striped :scroll-x="1000" :max-height="tableMaxHeight" />
        </div>

        <n-modal v-model:show="showModal" preset="card" :title="isEdit ? '编辑用户' : '添加用户'" style="width: 520px;" :bordered="true" :segmented="{ content: true }">
            <n-form ref="formRef" :model="formData" label-placement="top">
                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="PersonOutline" size="16" color="var(--c-primary)" />
                        <span>账号信息</span>
                    </div>
                    <n-grid :cols="2" :x-gap="16">
                        <n-gi>
                            <n-form-item label="用户名" path="username">
                                <n-input v-model:value="formData.username" placeholder="登录账号" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="显示名称" path="display_name">
                                <n-input v-model:value="formData.display_name" placeholder="如 张三" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                    <n-form-item label="密码" path="password">
                        <n-input v-model:value="formData.password" type="password" show-password-on="click" :placeholder="isEdit ? '留空则不修改' : '请输入密码'" />
                    </n-form-item>
                </div>

                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="SettingsOutline" size="16" color="var(--c-primary)" />
                        <span>角色与状态</span>
                    </div>
                    <n-grid :cols="2" :x-gap="16">
                        <n-gi>
                            <n-form-item label="角色" path="role">
                                <n-select v-model:value="formData.role" :options="roleOptions" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="状态" path="status">
                                <n-select v-model:value="formData.status" :options="statusOptions" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                </div>

                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="CallOutline" size="16" color="var(--c-primary)" />
                        <span>联系方式</span>
                    </div>
                    <n-grid :cols="2" :x-gap="16">
                        <n-gi>
                            <n-form-item label="手机号" path="phone">
                                <n-input v-model:value="formData.phone" placeholder="手机号" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="邮箱" path="email">
                                <n-input v-model:value="formData.email" placeholder="邮箱" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                </div>
            </n-form>
            <template #footer>
                <div class="modal-footer">
                    <n-button @click="showModal = false">取消</n-button>
                    <n-button type="primary" @click="handleSubmit">{{ isEdit ? '保存修改' : '确认添加' }}</n-button>
                </div>
            </template>
        </n-modal>
    </div>
</template>

<script setup>
import { ref, h, onMounted, computed } from 'vue'
import { NButton, NIcon, NSpace, NTag, useMessage } from 'naive-ui'
import { SearchOutline, PersonOutline, SettingsOutline, CallOutline } from '@vicons/ionicons5'
import { getAllUsers, createUser, updateUser, deleteUser } from '../api/stock'
import { useTableHeight } from '../utils/use-table-height'

const { tableMaxHeight } = useTableHeight(200)
const message = useMessage()
const loading = ref(false)
const users = ref([])
const showModal = ref(false)
const isEdit = ref(false)
const editId = ref(null)
const searchKeyword = ref('')

const defaultForm = () => ({
    username: '', password: '', display_name: '', role: 'user', phone: '', email: '', status: 'active'
})
const formData = ref(defaultForm())

const roleOptions = [
    { label: '管理员', value: 'admin' },
    { label: '操作员', value: 'operator' },
    { label: '普通用户', value: 'user' }
]
const statusOptions = [
    { label: '启用', value: 'active' },
    { label: '禁用', value: 'disabled' }
]

const roleMap = { admin: '管理员', operator: '操作员', user: '普通用户' }
const statusMap = { active: '启用', disabled: '禁用' }

const filteredUsers = computed(() => {
    if (!searchKeyword.value) return users.value
    const kw = searchKeyword.value.toLowerCase()
    return users.value.filter(u =>
        u.username.toLowerCase().includes(kw) ||
        u.display_name.toLowerCase().includes(kw) ||
        (u.phone && u.phone.includes(kw)) ||
        (u.email && u.email.toLowerCase().includes(kw))
    )
})

const columns = [
    { title: 'ID', key: 'id', width: 60 },
    { title: '用户名', key: 'username', width: 120 },
    { title: '显示名称', key: 'display_name', width: 100 },
    {
        title: '角色', key: 'role', width: 90,
        render: (row) => h(NTag, {
            size: 'small',
            type: row.role === 'admin' ? 'error' : row.role === 'operator' ? 'warning' : 'default'
        }, { default: () => roleMap[row.role] || row.role })
    },
    { title: '手机号', key: 'phone', width: 120 },
    { title: '邮箱', key: 'email', width: 160, ellipsis: { tooltip: true } },
    {
        title: '状态', key: 'status', width: 70,
        render: (row) => h(NTag, {
            size: 'small',
            type: row.status === 'active' ? 'success' : 'default'
        }, { default: () => statusMap[row.status] || row.status })
    },
    {
        title: '操作', key: 'actions', width: 120, fixed: 'right',
        render: (row) => h(NSpace, { size: 'small' }, {
            default: () => [
                h(NButton, { size: 'small', onClick: () => handleOpenEdit(row) }, { default: () => '编辑' }),
                h(NButton, { size: 'small', type: 'error', onClick: () => handleDelete(row.id) }, { default: () => '删除' })
            ]
        })
    }
]

const loadUsers = async () => {
    loading.value = true
    try { users.value = (await getAllUsers()) || [] }
    catch (e) { message.error('加载用户失败'); users.value = [] }
    finally { loading.value = false }
}

const handleOpenAdd = () => {
    isEdit.value = false; editId.value = null; formData.value = defaultForm(); showModal.value = true
}

const handleOpenEdit = (row) => {
    isEdit.value = true; editId.value = row.id
    formData.value = {
        username: row.username, password: '', display_name: row.display_name,
        role: row.role, phone: row.phone || '', email: row.email || '', status: row.status
    }
    showModal.value = true
}

const handleSubmit = async () => {
    if (!formData.value.username) { message.error('请填写用户名'); return }
    if (!isEdit.value && !formData.value.password) { message.error('请填写密码'); return }
    try {
        const data = { ...formData.value }
        if (isEdit.value && !data.password) {
            const orig = users.value.find(u => u.id === editId.value)
            data.password = orig ? orig.password : ''
        }
        if (isEdit.value) { await updateUser(editId.value, data); message.success('修改成功') }
        else { await createUser(data); message.success('添加成功') }
        showModal.value = false; formData.value = defaultForm(); loadUsers()
    } catch (e) { message.error(isEdit.value ? '修改失败: ' + e : '添加失败: ' + e) }
}

const handleDelete = async (id) => {
    try { await deleteUser(id); message.success('删除成功'); loadUsers() }
    catch (e) { message.error('删除失败') }
}

onMounted(() => loadUsers())
</script>

<style scoped>
.user-management { height: 100%; min-height: 0; display: flex; flex-direction: column; padding: 16px; }
.toolbar { display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px; flex-shrink: 0; }
.toolbar-left { display: flex; align-items: center; gap: 12px; }
.toolbar-right { display: flex; align-items: center; gap: 12px; }
.table-container { flex: 1; overflow: hidden; position: relative; }
.form-section { margin-bottom: 4px; }
.form-section-title { display: flex; align-items: center; gap: 6px; font-size: 13px; font-weight: 600; color: var(--c-text-base); margin-bottom: 12px; padding-bottom: 8px; border-bottom: 1px solid var(--c-border); }
.modal-footer { display: flex; justify-content: flex-end; gap: 8px; }
</style>