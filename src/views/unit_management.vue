<template>
    <div class="unit-management">
        <div class="toolbar">
            <div class="toolbar-left">
                <n-input v-model:value="searchKeyword" placeholder="关键词检索" clearable style="width: 240px">
                    <template #prefix>
                        <n-icon :component="SearchOutline" />
                    </template>
                </n-input>
            </div>
            <div class="toolbar-right">
                <n-button type="primary" @click="handleOpenAdd">
                    添加单位
                </n-button>
            </div>
        </div>

        <div class="table-container">
            <n-data-table :columns="columns" :data="filteredUnits" :loading="loading" :pagination="paginationConfig"
                :bordered="true" :single-line="false" striped :scroll-x="800" :max-height="tableMaxHeight" style="height:100%"/>
        </div>

        <n-modal v-model:show="showModal" preset="dialog" :title="isEdit ? '编辑单位' : '添加单位'">
            <n-form ref="formRef" :model="formData" label-placement="left" label-width="80">
                <n-form-item label="单位名称" path="name">
                    <n-input v-model:value="formData.name" placeholder="请输入单位名称" />
                </n-form-item>
                <n-form-item label="单位编码" path="code">
                    <n-input-group>
                        <n-input v-model:value="formData.code" placeholder="请输入单位编码" style="flex: 1" />
                        <n-button @click="handleGenerateCode" :disabled="isEdit" :loading="generatingCode">
                            自动生成
                        </n-button>
                    </n-input-group>
                </n-form-item>
                <n-form-item label="描述" path="description">
                    <n-input v-model:value="formData.description" type="textarea" placeholder="请输入单位描述" />
                </n-form-item>
            </n-form>

            <template #action>
                <n-button @click="showModal = false">取消</n-button>
                <n-button type="primary" @click="handleSubmit">确定</n-button>
            </template>
        </n-modal>
    </div>
</template>

<script setup>
import { ref, h, computed, onMounted } from 'vue'
import { NButton, NSpace, NIcon, useMessage } from 'naive-ui'
import { SearchOutline } from '@vicons/ionicons5'
import { getAllUnits, createUnit, updateUnit, deleteUnit, generateUnitCode } from '../api/stock'
import { useTableHeight } from '../utils/use-table-height'
import { usePagination } from '../utils/use-pagination'

const { tableMaxHeight } = useTableHeight(200)
const { paginationConfig } = usePagination(20)

const message = useMessage()
const loading = ref(false)
const units = ref([])
const showModal = ref(false)
const formRef = ref(null)
const searchKeyword = ref('')
const isEdit = ref(false)
const editId = ref(null)
const generatingCode = ref(false)

const formData = ref({
    name: '',
    code: '',
    description: ''
})

const filteredUnits = computed(() => {
    if (!searchKeyword.value) {
        return units.value
    }
    const keyword = searchKeyword.value.toLowerCase()
    return units.value.filter(item =>
        item.name.toLowerCase().includes(keyword) ||
        item.code.toLowerCase().includes(keyword) ||
        (item.description && item.description.toLowerCase().includes(keyword))
    )
})

const columns = [
    { title: 'ID', key: 'id', width: 80 },
    { title: '单位名称', key: 'name' },
    { title: '单位编码', key: 'code' },
    { title: '描述', key: 'description' },
    {
        title: '操作',
        key: 'actions',
        width: 150,
        fixed: 'right',
        render: (row) => {
            return h(NSpace, { size: 'small' }, {
                default: () => [
                    h(NButton, {
                        size: 'small',
                        onClick: () => handleOpenEdit(row)
                    }, { default: () => '编辑' }),
                    h(NButton, {
                        size: 'small',
                        type: 'error',
                        onClick: () => handleDelete(row.id)
                    }, { default: () => '删除' })
                ]
            })
        }
    }
]

const loadUnits = async () => {
    loading.value = true
    try {
        const data = await getAllUnits()
        units.value = data || []
    } catch (error) {
        message.error('加载单位失败: ' + error)
        units.value = []
    } finally {
        loading.value = false
    }
}

const handleOpenAdd = () => {
    isEdit.value = false
    editId.value = null
    formData.value = { name: '', code: '', description: '' }
    showModal.value = true
    handleGenerateCode()
}

const handleGenerateCode = async () => {
    if (isEdit.value) return

    generatingCode.value = true
    try {
        const code = await generateUnitCode()
        formData.value.code = code
    } catch (error) {
        message.error('生成编码失败: ' + error)
    } finally {
        generatingCode.value = false
    }
}

const handleOpenEdit = (row) => {
    isEdit.value = true
    editId.value = row.id
    formData.value = {
        name: row.name,
        code: row.code,
        description: row.description || ''
    }
    showModal.value = true
}

const handleSubmit = async () => {
    if (!formData.value.name || !formData.value.code) {
        message.error('请填写单位名称和编码')
        return
    }

    try {
        if (isEdit.value) {
            await updateUnit(editId.value, formData.value)
            message.success('修改成功')
        } else {
            await createUnit(formData.value)
            message.success('添加成功')
        }
        showModal.value = false
        formData.value = { name: '', code: '', description: '' }
        loadUnits()
    } catch (error) {
        message.error(isEdit.value ? '修改失败: ' + error : '添加失败: ' + error)
    }
}

const handleDelete = async (id) => {
    try {
        await deleteUnit(id)
        message.success('删除成功')
        loadUnits()
    } catch (error) {
        message.error('删除失败: ' + error)
    }
}

onMounted(() => {
    loadUnits()
})
</script>

<style scoped>
.unit-management {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 16px;
}

.toolbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 16px;
    flex-shrink: 0;
}

.toolbar-left {
    display: flex;
    align-items: center;
    gap: 12px;
}

.toolbar-right {
    display: flex;
    align-items: center;
    gap: 12px;
}

.table-container {
    flex: 1;
    overflow: hidden;
    position: relative;
}
</style>