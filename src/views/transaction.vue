<template>
    <div class="transaction-page">
        <div class="toolbar">
            <div class="toolbar-left">
                <n-input v-model:value="searchKeyword" placeholder="关键词检索" clearable style="width: 240px">
                    <template #prefix>
                        <n-icon :component="SearchOutline" />
                    </template>
                </n-input>
            </div>
            <div class="toolbar-right">
                <n-button type="primary" @click="showModal = true">
                    入库/出库
                </n-button>
            </div>
        </div>

        <div class="table-container">
            <n-data-table :columns="columns" :data="filteredTransactions" :loading="loading"
                :pagination="paginationConfig" :bordered="true" :single-line="false" striped :scroll-x="1600"
                :max-height="tableMaxHeight" style="height:100%" />
        </div>

        <n-modal v-model:show="showModal" preset="card" :style="{ width: '600px' }" :bordered="false" segmented>
            <template #header>
                <div class="modal-header">
                    <n-icon :component="SwapHorizontalOutline" size="24" style="margin-right: 8px;" />
                    <span>库存操作</span>
                </div>
            </template>

            <n-form :model="formData" label-placement="left" label-width="90" require-mark-placement="right-hanging"
                class="modal-form-scroll">
                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="CubeOutline" size="16" color="var(--c-primary)" />
                        <span>商品信息</span>
                    </div>
                    <n-form-item label="选择商品" path="product_id" required>
                        <n-select v-model:value="formData.product_id" :options="productOptions" placeholder="请选择要操作的商品"
                            filterable @update:value="handleProductChange">
                            <template #action>
                                <div style="padding: 8px 12px;">
                                    <n-text depth="3" style="font-size: 12px;">
                                        共 {{ productOptions.length }} 个商品可选
                                    </n-text>
                                </div>
                            </template>
                        </n-select>
                    </n-form-item>
                    <n-form-item label="当前库存" v-if="currentStock !== null">
                        <n-tag :type="currentStock > 0 ? 'success' : 'warning'" size="large" round>
                            {{ currentStock }} 件
                        </n-tag>
                    </n-form-item>
                </div>

                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="SettingsOutline" size="16" color="var(--c-primary)" />
                        <span>操作详情</span>
                    </div>
                    <n-form-item label="操作类型" path="transaction_type" required>
                        <n-radio-group v-model:value="formData.transaction_type" name="transaction-type">
                            <n-space>
                                <n-radio value="IN">
                                    <n-space align="center" size="small">
                                        <n-icon :component="ArrowDownCircleOutline" style="color: #18a058;" />
                                        <span>入库</span>
                                    </n-space>
                                </n-radio>
                                <n-radio value="OUT">
                                    <n-space align="center" size="small">
                                        <n-icon :component="ArrowUpCircleOutline" style="color: #d03050;" />
                                        <span>出库</span>
                                    </n-space>
                                </n-radio>
                            </n-space>
                        </n-radio-group>
                    </n-form-item>

                    <n-form-item label="存储位置" path="storage_location_id" v-if="formData.transaction_type === 'IN'"
                        required>
                        <n-select v-model:value="formData.storage_location_id" :options="storageLocationOptions"
                            placeholder="请选择入库位置" filterable>
                            <template #prefix>
                                <n-icon :component="LocationOutline" />
                            </template>
                            <template #action>
                                <div style="padding: 8px 12px;">
                                    <n-text depth="3" style="font-size: 12px;">
                                        共 {{ storageLocationOptions.length }} 个位置可选
                                    </n-text>
                                </div>
                            </template>
                        </n-select>
                    </n-form-item>

                    <n-form-item label="操作数量" path="quantity" required>
                        <n-input-number v-model:value="formData.quantity" :min="1" style="width: 100%;"
                            placeholder="请输入数量">
                            <template #suffix>
                                <n-text depth="3">件</n-text>
                            </template>
                        </n-input-number>
                    </n-form-item>
                </div>

                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="CreateOutline" size="16" color="var(--c-primary)" />
                        <span>附加信息</span>
                    </div>
                    <n-form-item label="操作原因" path="reason">
                        <n-input v-model:value="formData.reason" type="textarea" :autosize="{ minRows: 2, maxRows: 4 }"
                            placeholder="请输入操作原因（选填）" />
                    </n-form-item>

                    <n-form-item label="操作人" path="operator">
                        <n-input v-model:value="formData.operator" placeholder="请输入操作人姓名（选填）">
                            <template #prefix>
                                <n-icon :component="PersonOutline" />
                            </template>
                        </n-input>
                    </n-form-item>
                </div>
            </n-form>

            <template #footer>
                <n-space justify="end">
                    <n-button @click="handleCancel">
                        <template #icon>
                            <n-icon :component="CloseOutline" />
                        </template>
                        取消
                    </n-button>
                    <n-button :type="formData.transaction_type === 'IN' ? 'success' : 'warning'" @click="handleSubmit">
                        <template #icon>
                            <n-icon :component="CheckmarkOutline" />
                        </template>
                        确认{{ formData.transaction_type === 'IN' ? '入库' : '出库' }}
                    </n-button>
                </n-space>
            </template>
        </n-modal>
    </div>
</template>

<script setup>
import { ref, h, computed, onMounted } from 'vue'
import { NTag, NIcon, NText, useMessage } from 'naive-ui'
import {
    SearchOutline,
    SwapHorizontalOutline,
    CubeOutline,
    SettingsOutline,
    ArrowDownCircleOutline,
    ArrowUpCircleOutline,
    PersonOutline,
    CloseOutline,
    CheckmarkOutline,
    LocationOutline,
    CreateOutline
} from '@vicons/ionicons5'
import { getAllProducts, createTransaction, getAllTransactions, getProductStock, getAllStorageLocations } from '../api/stock'
import { useTableHeight } from '../utils/use-table-height'
import { usePagination } from '../utils/use-pagination'

const { tableMaxHeight } = useTableHeight(200)
const { paginationConfig } = usePagination(20)

const message = useMessage()
const loading = ref(false)
const products = ref([])
const transactions = ref([])
const storageLocations = ref([])
const showModal = ref(false)
const searchKeyword = ref('')
const currentStock = ref(null)

const formData = ref({
    product_id: null,
    transaction_type: 'IN',
    quantity: 1,
    reason: '',
    operator: '',
    storage_location_id: null
})

const productOptions = computed(() => {
    return products.value.map(p => ({
        label: `${p.name} (${p.sku})`,
        value: p.id
    }))
})

const storageLocationOptions = computed(() => {
    const leafNodes = storageLocations.value.filter(loc => {
        const hasChildren = storageLocations.value.some(child => child.parent_id === loc.id)
        return !hasChildren
    })

    return leafNodes.map(loc => {
        const path = buildLocationPath(loc)
        return {
            label: path,
            value: loc.id
        }
    })
})

const buildLocationPath = (location) => {
    const pathParts = [`${location.name} (${location.code})`]
    let current = location

    while (current.parent_id) {
        const parent = storageLocations.value.find(loc => loc.id === current.parent_id)
        if (parent) {
            pathParts.unshift(`${parent.name}`)
            current = parent
        } else {
            break
        }
    }

    return pathParts.join(' > ')
}

const filteredTransactions = computed(() => {
    if (!searchKeyword.value) {
        return transactions.value
    }
    const keyword = searchKeyword.value.toLowerCase()
    return transactions.value.filter(item => {
        const product = products.value.find(p => p.id === item.product_id)
        return (
            (product && product.name.toLowerCase().includes(keyword)) ||
            (item.reason && item.reason.toLowerCase().includes(keyword)) ||
            (item.operator && item.operator.toLowerCase().includes(keyword))
        )
    })
})

const getProductName = (productId) => {
    const product = products.value.find(p => p.id === productId)
    return product ? product.name : `商品ID: ${productId}`
}

const getLocationPath = (locationId) => {
    if (!locationId) return '-'
    const location = storageLocations.value.find(loc => loc.id === locationId)
    if (!location) return '-'
    return buildLocationPath(location)
}

const formatDateTime = (dateTime) => {
    if (!dateTime) return '-'
    const date = new Date(dateTime)
    const year = date.getFullYear()
    const month = String(date.getMonth() + 1).padStart(2, '0')
    const day = String(date.getDate()).padStart(2, '0')
    const hours = String(date.getHours()).padStart(2, '0')
    const minutes = String(date.getMinutes()).padStart(2, '0')
    const seconds = String(date.getSeconds()).padStart(2, '0')
    return `${year}-${month}-${day} ${hours}:${minutes}:${seconds}`
}

const columns = [
    { title: 'ID', key: 'id', width: 80 },
    {
        title: '商品名称',
        key: 'product_id',
        render: (row) => getProductName(row.product_id)
    },
    {
        title: '类型',
        key: 'transaction_type',
        width: 100,
        render: (row) => {
            return h(NTag, {
                type: row.transaction_type === 'IN' ? 'success' : 'error',
                size: 'small'
            }, { default: () => row.transaction_type === 'IN' ? '入库' : '出库' })
        }
    },
    { title: '数量', key: 'quantity', width: 100 },
    {
        title: '存储位置',
        key: 'storage_location_id',
        width: 260,
        render: (row) => {
            const locationPath = getLocationPath(row.storage_location_id)
            return h(NText, { depth: locationPath === '-' ? 3 : 1 }, { default: () => locationPath })
        }
    },
    { title: '交易前', key: 'before_quantity', width: 100 },
    { title: '交易后', key: 'after_quantity', width: 100 },
    { title: '原因', key: 'reason' },
    { title: '操作人', key: 'operator', width: 120 },
    {
        title: '时间',
        key: 'created_at',
        width: 180,
        render: (row) => formatDateTime(row.created_at)
    }
]

const loadData = async () => {
    loading.value = true
    try {
        const [productData, transactionData, locationData] = await Promise.all([
            getAllProducts(),
            getAllTransactions(),
            getAllStorageLocations()
        ])
        products.value = productData || []
        transactions.value = transactionData || []
        storageLocations.value = locationData || []
    } catch (error) {
        message.error('加载数据失败: ' + error)
        products.value = []
        transactions.value = []
        storageLocations.value = []
    } finally {
        loading.value = false
    }
}

const handleProductChange = async (productId) => {
    if (productId) {
        try {
            const stock = await getProductStock(productId)
            currentStock.value = stock
        } catch (error) {
            console.error('获取库存失败:', error)
            currentStock.value = 0
        }
    } else {
        currentStock.value = null
    }
}

const handleSubmit = async () => {
    if (!formData.value.product_id) {
        message.error('请选择商品')
        return
    }
    if (!formData.value.quantity || formData.value.quantity < 1) {
        message.error('请输入有效数量')
        return
    }

    if (formData.value.transaction_type === 'IN' && !formData.value.storage_location_id) {
        message.error('请选择存储位置')
        return
    }

    if (formData.value.transaction_type === 'OUT') {
        if (currentStock.value === null) {
            await handleProductChange(formData.value.product_id)
        }
        if (currentStock.value < formData.value.quantity) {
            message.error(`库存不足！当前库存：${currentStock.value}，出库数量：${formData.value.quantity}`)
            return
        }
    }

    try {
        await createTransaction(formData.value)
        message.success('操作成功')
        showModal.value = false
        currentStock.value = null
        formData.value = {
            product_id: null,
            transaction_type: 'IN',
            quantity: 1,
            reason: '',
            operator: '',
            storage_location_id: null
        }
        loadData()
    } catch (error) {
        message.error('操作失败: ' + error)
    }
}
const handleCancel = () => {
    showModal.value = false
    currentStock.value = null
    formData.value = {
        product_id: null,
        transaction_type: 'IN',
        quantity: 1,
        reason: '',
        operator: '',
        storage_location_id: null
    }
}
onMounted(() => {
    loadData()
})
</script>

<style scoped>
.transaction-page {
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

.modal-header {
    display: flex;
    align-items: center;
    font-size: 18px;
    font-weight: 500;
}

:deep(.n-card-header) {
    padding: 20px 24px 16px;
}

:deep(.n-card__content) {
    padding: 0 24px;
}

:deep(.n-card__footer) {
    padding: 16px 24px 20px;
}

:deep(.n-divider) {
    margin: 16px 0;
}

:deep(.n-form-item) {
    margin-bottom: 20px;
}

.modal-form-scroll {
    max-height: 60vh;
    overflow-y: auto;
    padding-right: 8px;
}

.form-section {
    margin-bottom: 4px;
}

.form-section-title {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 13px;
    font-weight: 600;
    color: var(--c-text-base);
    margin-bottom: 12px;
    padding-bottom: 8px;
    border-bottom: 1px solid var(--c-border);
}
</style>