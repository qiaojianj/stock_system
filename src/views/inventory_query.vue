<template>
    <div class="inventory-query">
        <div class="stats-cards">
            <n-card size="small" style="flex: 1;">
                <n-statistic label="商品总数" :value="statistics.total" />
            </n-card>
            <n-card size="small" style="flex: 1;">
                <n-statistic label="库存正常" :value="statistics.normal">
                    <template #suffix>
                        <n-text type="success">件</n-text>
                    </template>
                </n-statistic>
            </n-card>
            <n-card size="small" style="flex: 1;">
                <n-statistic label="库存不足" :value="statistics.low">
                    <template #suffix>
                        <n-text type="error">件</n-text>
                    </template>
                </n-statistic>
            </n-card>
            <n-card size="small" style="flex: 1;">
                <n-statistic label="库存过剩" :value="statistics.high">
                    <template #suffix>
                        <n-text type="warning">件</n-text>
                    </template>
                </n-statistic>
            </n-card>
        </div>

        <div class="toolbar">
            <div class="toolbar-left">
                <n-input v-model:value="searchKeyword" placeholder="关键词检索" clearable style="width: 240px">
                    <template #prefix>
                        <n-icon :component="SearchOutline" />
                    </template>
                </n-input>
                <n-select v-model:value="alertFilter" :options="alertFilterOptions" placeholder="库存状态" clearable
                    style="width: 150px" />
            </div>
            <div class="toolbar-right">
                <n-button @click="loadData" :loading="loading">
                    <template #icon>
                        <n-icon :component="RefreshOutline" />
                    </template>
                    刷新
                </n-button>
            </div>
        </div>

        <div class="table-container">
            <n-data-table :columns="columns" :data="filteredInventory" :loading="loading" :pagination="paginationConfig"
                :bordered="true" :single-line="false" striped :scroll-x="1200" :max-height="tableMaxHeight"
                style="height:calc(100vh - 240px)" />
        </div>
    </div>
</template>

<script setup>
import { ref, h, computed, onMounted } from 'vue'
import { NTag, NIcon, NText, useMessage } from 'naive-ui'
import { SearchOutline, RefreshOutline } from '@vicons/ionicons5'
import { getAllInventory, getInventoryAlerts, getAllStorageLocations } from '../api/stock'
import { useTableHeight } from '../utils/use-table-height'
import { usePagination } from '../utils/use-pagination'

const { tableMaxHeight } = useTableHeight(280)

const message = useMessage()
const loading = ref(false)
const inventory = ref([])
const alerts = ref([])
const storageLocations = ref([])
const searchKeyword = ref('')
const alertFilter = ref(null)

const { paginationConfig } = usePagination(20)

const alertFilterOptions = [
    { label: '全部', value: null },
    { label: '库存正常', value: 'normal' },
    { label: '库存不足', value: 'low' },
    { label: '库存过剩', value: 'high' }
]

const statistics = computed(() => {
    const low = alerts.value.filter(a => a.alert_type === 'LOW').length
    const high = alerts.value.filter(a => a.alert_type === 'HIGH').length
    const total = inventory.value.length
    const normal = total - low - high
    return { total, normal, low, high }
})

const filteredInventory = computed(() => {
    let result = inventory.value

    if (searchKeyword.value) {
        const keyword = searchKeyword.value.toLowerCase()
        result = result.filter(item =>
            item.product_name.toLowerCase().includes(keyword) ||
            item.product_sku.toLowerCase().includes(keyword) ||
            (item.inventory.location && item.inventory.location.toLowerCase().includes(keyword))
        )
    }

    if (alertFilter.value) {
        const alertProductIds = alerts.value
            .filter(a => {
                if (alertFilter.value === 'low') return a.alert_type === 'LOW'
                if (alertFilter.value === 'high') return a.alert_type === 'HIGH'
                return false
            })
            .map(a => a.product_id)

        if (alertFilter.value === 'normal') {
            result = result.filter(item => !alerts.value.some(a => a.product_id === item.inventory.product_id))
        } else {
            result = result.filter(item => alertProductIds.includes(item.inventory.product_id))
        }
    }

    return result
})

const getAlertType = (productId) => {
    const alert = alerts.value.find(a => a.product_id === productId)
    return alert ? alert.alert_type : 'NORMAL'
}

const buildLocationPath = (locationId) => {
    if (!locationId) return null
    const location = storageLocations.value.find(loc => loc.id === locationId)
    if (!location) return null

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
    {
        title: '商品名称',
        key: 'product_name',
        ellipsis: { tooltip: true }
    },
    {
        title: 'SKU',
        key: 'product_sku',
        width: 150
    },
    {
        title: '库存数量',
        key: 'quantity',
        width: 120,
        render: (row) => {
            const alertType = getAlertType(row.inventory.product_id)
            const color = alertType === 'LOW' ? 'error' : alertType === 'HIGH' ? 'warning' : 'default'
            return h(NText, { type: color, strong: true }, { default: () => row.inventory.quantity })
        }
    },
    {
        title: '状态',
        key: 'status',
        width: 100,
        render: (row) => {
            const alertType = getAlertType(row.inventory.product_id)
            if (alertType === 'LOW') {
                return h(NTag, { type: 'error', size: 'small' }, { default: () => '库存不足' })
            } else if (alertType === 'HIGH') {
                return h(NTag, { type: 'warning', size: 'small' }, { default: () => '库存过剩' })
            }
            return h(NTag, { type: 'success', size: 'small' }, { default: () => '正常' })
        }
    },
    {
        title: '存储位置',
        key: 'storage_location_id',
        width: 260,
        render: (row) => {
            const locationPath = buildLocationPath(row.inventory.storage_location_id)
            return h(NText, { depth: locationPath ? 1 : 3 }, { default: () => locationPath || '-' })
        }
    },
    {
        title: '更新时间',
        key: 'updated_at',
        width: 180,
        render: (row) => formatDateTime(row.inventory.updated_at)
    }
]

const loadData = async () => {
    loading.value = true
    try {
        const [inventoryData, alertsData, locationData] = await Promise.all([
            getAllInventory(),
            getInventoryAlerts(),
            getAllStorageLocations()
        ])
        inventory.value = inventoryData || []
        alerts.value = alertsData || []
        storageLocations.value = locationData || []
    } catch (error) {
        console.error('加载数据失败:', error)
        message.error('加载数据失败: ' + error)
        inventory.value = []
        alerts.value = []
        storageLocations.value = []
    } finally {
        loading.value = false
    }
}

onMounted(() => {
    loadData()
})
</script>

<style scoped>
.inventory-query {
    height: 100%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 16px;
    gap: 16px;
}

.toolbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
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

.stats-cards {
    display: flex;
    gap: 16px;
    flex-shrink: 0;
}

.table-container {
    flex: 1;
    overflow: hidden;
    position: relative;
    display: flex;
    flex-direction: column;
}
</style>