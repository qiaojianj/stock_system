<template>
    <div class="storage-location-management">

        <div class="tree-container">
            <n-card title="位置结构" size="small" style="height:calc(100vh - 40px)">
                <n-space vertical size="small">
                    <n-button block :type="selectedNodeId === null ? 'primary' : 'default'"
                        @click="selectedNodeId = null">
                        全部位置
                    </n-button>
                    <n-tree 
                        :data="treeData" 
                        :node-props="nodeProps"
                        :expanded-keys="expandedKeys"
                        :on-update:expanded-keys="handleExpand"
                        block-line
                    />
                </n-space>
            </n-card>
        </div>
        <div class="table-container">
            <div class="toolbar">
                <div class="toolbar-left">
                    <n-input v-model:value="searchKeyword" placeholder="关键词检索" clearable style="width: 240px">
                        <template #prefix>
                            <n-icon :component="SearchOutline" />
                        </template>
                    </n-input>
                </div>
                <div class="toolbar-right">
                    <n-button type="primary" @click="handleOpenAdd(null)">
                        添加库房
                    </n-button>
                </div>
            </div>
            <n-data-table :columns="columns" :data="filteredLocations" :loading="loading" :pagination="paginationConfig"
                :bordered="true" :single-line="false" striped :scroll-x="1200" :max-height="tableMaxHeight" style="height:calc(100vh - 130px);overflow: auto;"/>            
        </div>

        <n-modal v-model:show="showModal" preset="dialog" :title="modalTitle">
            <n-form ref="formRef" :model="formData" label-placement="left" label-width="80">
                <n-form-item label="名称" path="name">
                    <n-input v-model:value="formData.name" placeholder="请输入名称" />
                </n-form-item>
                <n-form-item label="编码" path="code">
                    <n-input-group>
                        <n-input v-model:value="formData.code" placeholder="位置编码" style="flex: 1" />
                        <n-button @click="handleGenerateCode" :loading="generatingCode">
                            自动生成
                        </n-button>
                    </n-input-group>
                </n-form-item>
                <n-form-item label="类型" path="location_type">
                    <n-select v-model:value="formData.location_type" :options="locationTypeOptions"
                        placeholder="请选择类型" />
                </n-form-item>
                <n-form-item label="父级位置" path="parent_id" v-if="formData.parent_id">
                    <n-text>{{ getParentName(formData.parent_id) }}</n-text>
                </n-form-item>
                <n-form-item label="描述" path="description">
                    <n-input v-model:value="formData.description" type="textarea" placeholder="请输入描述" />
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
import { NButton, NSpace, NIcon, NText, useMessage } from 'naive-ui'
import { SearchOutline, FolderOutline } from '@vicons/ionicons5'
import {
    getAllStorageLocations,
    getStorageLocationTree,
    createStorageLocation,
    updateStorageLocation,
    deleteStorageLocation,
    generateLocationCode
} from '../api/stock'
import { useTableHeight } from '../utils/use-table-height'
import { usePagination } from '../utils/use-pagination'

const { tableMaxHeight } = useTableHeight(240)
const { paginationConfig } = usePagination(20)

const message = useMessage()
const loading = ref(false)
const locations = ref([])
const treeData = ref([])
const showModal = ref(false)
const formRef = ref(null)
const searchKeyword = ref('')
const isEdit = ref(false)
const editId = ref(null)
const generatingCode = ref(false)
const selectedNodeId = ref(null)
const expandedKeys = ref([])

const formData = ref({
    name: '',
    code: '',
    description: '',
    parent_id: null,
    location_type: 'warehouse'
})

const locationTypeOptions = [
    { label: '库房', value: 'warehouse' },
    { label: '货架', value: 'shelf' },
    { label: '货位', value: 'bin' }
]

const modalTitle = computed(() => {
    if (isEdit.value) return '编辑位置'
    const type = formData.value.location_type
    const typeName = locationTypeOptions.find(t => t.value === type)?.label || '位置'
    return `添加${typeName}`
})

const filteredLocations = computed(() => {  
    let result = locations.value

    // 如果选中了节点，只显示该节点的直接子元素
    if (selectedNodeId.value !== null) {
        result = result.filter(item => item.parent_id === selectedNodeId.value)
    }

    // 如果有搜索关键词，进一步过滤
    if (searchKeyword.value) {
        const keyword = searchKeyword.value.toLowerCase()
        result = result.filter(item =>
            item.name.toLowerCase().includes(keyword) ||
            item.code.toLowerCase().includes(keyword) ||
            (item.description && item.description.toLowerCase().includes(keyword))
        )
    }

    return result
})

const getParentName = (parentId) => {
    const parent = locations.value.find(loc => loc.id === parentId)
    return parent ? `${parent.name} (${parent.code})` : ''
}

const getLocationTypeName = (type) => {
    const option = locationTypeOptions.find(t => t.value === type)
    return option ? option.label : type
}

const columns = [
    { title: 'ID', key: 'id', width: 80 },
    { title: '名称', key: 'name' },
    { title: '编码', key: 'code', width: 120 },
    {
        title: '类型',
        key: 'location_type',
        width: 100,
        render: (row) => getLocationTypeName(row.location_type)
    },
    {
        title: '父级',
        key: 'parent_id',
        render: (row) => row.parent_id ? getParentName(row.parent_id) : '-'
    },
    { title: '描述', key: 'description' },
    {
        title: '操作',
        key: 'actions',
        width: 260,
        fixed: 'right',
        render: (row) => {
            return h(NSpace, { size: 'small' }, {
                default: () => [
                    h(NButton, {
                        size: 'small',
                        onClick: () => handleOpenAdd(row.id)
                    }, { default: () => '添加子位置' }),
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

const nodeProps = ({ option }) => {
    return {
        onClick: (e) => {
            e.stopPropagation()
            selectedNodeId.value = option.key
        }
    }
}

const handleExpand = (keys) => {
    expandedKeys.value = keys
}

const getAllKeys = (data) => {
    const keys = []
    const traverse = (nodes) => {
        nodes.forEach(node => {
            keys.push(node.key)
            if (node.children && node.children.length > 0) {
                traverse(node.children)
            }
        })
    }
    traverse(data)
    return keys
}

const loadLocations = async () => {
    loading.value = true
    try {
        const [locationData, treeDataResult] = await Promise.all([
            getAllStorageLocations(),
            getStorageLocationTree()
        ])
        locations.value = locationData || []
        treeData.value = convertToTreeData(treeDataResult || [])
        selectedNodeId.value = null
    } catch (error) {
        message.error('加载数据失败: ' + error)
        locations.value = []
        treeData.value = []
    } finally {
        loading.value = false
    }
}

const convertToTreeData = (data) => {
    return data.map(item => ({
        key: item.id,
        label: `${item.name} (${item.code})`,
        children: item.children && item.children.length > 0 ? convertToTreeData(item.children) : undefined
    }))
}

const handleOpenAdd = (parentId) => {
    isEdit.value = false
    editId.value = null

    let locationType = 'warehouse'
    if (parentId) {
        const parent = locations.value.find(loc => loc.id === parentId)
        if (parent) {
            if (parent.location_type === 'warehouse') locationType = 'shelf'
            else if (parent.location_type === 'shelf') locationType = 'bin'
            else locationType = 'bin'
        }
    }

    formData.value = {
        name: '',
        code: '',
        description: '',
        parent_id: parentId,
        location_type: locationType
    }
    showModal.value = true
    handleGenerateCode()
}

const handleGenerateCode = async () => {
    generatingCode.value = true
    try {
        const code = await generateLocationCode(formData.value.location_type)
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
        description: row.description || '',
        parent_id: row.parent_id,
        location_type: row.location_type
    }
    showModal.value = true
}

const handleSubmit = async () => {
    if (!formData.value.name || !formData.value.code) {
        message.error('请填写名称和编码')
        return
    }

    try {
        if (isEdit.value) {
            await updateStorageLocation(editId.value, formData.value)
            message.success('修改成功')
        } else {
            await createStorageLocation(formData.value)
            message.success('添加成功')
        }
        showModal.value = false
        loadLocations()
    } catch (error) {
        message.error(isEdit.value ? '修改失败: ' + error : '添加失败: ' + error)
    }
}

const handleDelete = async (id) => {
    try {
        await deleteStorageLocation(id)
        message.success('删除成功')
        loadLocations()
    } catch (error) {
        message.error('删除失败: ' + error)
    }
}

onMounted(() => {
    loadLocations()
})
</script>

<style scoped>
.storage-location-management {
    height: 100%;
    min-height: 0;
    display: flex;
    gap: 16px;
    padding: 16px;
    overflow: hidden;
}

.tree-container {
    width: 240px;
    flex-shrink: 0;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
}

.tree-container :deep(.n-card) {
    height: 100%;
    display: flex;
    flex-direction: column;
}

.tree-container :deep(.n-card__content) {
    flex: 1;
    overflow-y: auto;
}

.right-container {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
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
    min-height: 0;
}
</style>