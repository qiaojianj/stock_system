<template>
    <div class="statistics-panel">
        <n-spin :show="loading" size="large">
            <n-grid :cols="4" :x-gap="16">
                <n-gi>
                    <n-card title="商品总数" size="small">
                        <n-statistic :value="statistics.totalProducts">
                        <template #prefix>
                            <n-icon :component="CubeOutline" />
                        </template>
                    </n-statistic>
                </n-card>
            </n-gi>
            <n-gi>
                <n-card title="库存总量" size="small">
                    <n-statistic :value="statistics.totalStock">
                        <template #prefix>
                            <n-icon :component="ArchiveOutline" />
                        </template>
                    </n-statistic>
                </n-card>
            </n-gi>
            <n-gi>
                <n-card title="今日入库" size="small">
                    <n-statistic :value="statistics.todayIn">
                        <template #prefix>
                            <n-icon :component="ArrowDownCircleOutline" style="color: #18a058;" />
                        </template>
                    </n-statistic>
                </n-card>
            </n-gi>
            <n-gi>
                <n-card title="今日出库" size="small">
                    <n-statistic :value="statistics.todayOut">
                        <template #prefix>
                            <n-icon :component="ArrowUpCircleOutline" style="color: #d03050;" />
                        </template>
                    </n-statistic>
                </n-card>
            </n-gi>
        </n-grid>

        <n-grid :cols="2" :x-gap="16" style="margin-top: 16px;">
            <n-gi>
                <n-card title="库存趋势" size="small">
                    <div ref="trendChartRef" style="height: 280px;"></div>
                </n-card>
            </n-gi>
            <n-gi>
                <n-card title="分类占比" size="small">
                    <div ref="categoryChartRef" style="height: 280px;"></div>
                </n-card>
            </n-gi>
        </n-grid>
        </n-spin>
    </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { NIcon, useMessage } from 'naive-ui'
import {
    CubeOutline,
    ArchiveOutline,
    ArrowDownCircleOutline,
    ArrowUpCircleOutline
} from '@vicons/ionicons5'
import * as echarts from 'echarts'
import { getAllProducts, getAllInventory, getAllTransactions, getAllCategories } from '../api/stock'

const message = useMessage()
const trendChartRef = ref(null)
const categoryChartRef = ref(null)
let trendChart = null
let categoryChart = null

const products = ref([])
const inventory = ref([])
const transactions = ref([])
const categories = ref([])
const loading = ref(false)

const statistics = computed(() => {
    const totalProducts = products.value.length
    const totalStock = inventory.value.reduce((sum, item) => sum + (item.inventory?.quantity || 0), 0)

    const now = new Date()
    const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate())

    const todayTx = transactions.value.filter(t => {
        const d = new Date(t.created_at)
        return d >= todayStart
    })

    const todayIn = todayTx.filter(t => t.transaction_type === 'IN').reduce((s, t) => s + t.quantity, 0)
    const todayOut = todayTx.filter(t => t.transaction_type === 'OUT').reduce((s, t) => s + t.quantity, 0)

    return { totalProducts, totalStock, todayIn, todayOut }
})

const buildTrendOption = () => {
    const days = []
    const now = new Date()
    for (let i = 6; i >= 0; i--) {
        const d = new Date(now)
        d.setDate(d.getDate() - i)
        days.push({
            key: d.toDateString(),
            label: `${d.getMonth() + 1}/${d.getDate()}`
        })
    }

    const txList = transactions.value
    const inData = days.map(day =>
        txList.filter(t => t.transaction_type === 'IN' && new Date(t.created_at).toDateString() === day.key)
            .reduce((s, t) => s + t.quantity, 0)
    )
    const outData = days.map(day =>
        txList.filter(t => t.transaction_type === 'OUT' && new Date(t.created_at).toDateString() === day.key)
            .reduce((s, t) => s + t.quantity, 0)
    )

    return {
        tooltip: { trigger: 'axis' },
        legend: { data: ['入库', '出库'], bottom: 0 },
        grid: { left: '3%', right: '4%', bottom: '15%', top: '10%', containLabel: true },
        xAxis: { type: 'category', boundaryGap: false, data: days.map(d => d.label) },
        yAxis: { type: 'value' },
        series: [
            {
                name: '入库',
                type: 'line',
                smooth: true,
                data: inData,
                itemStyle: { color: '#18a058' },
                areaStyle: {
                    color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
                        { offset: 0, color: 'rgba(24, 160, 88, 0.3)' },
                        { offset: 1, color: 'rgba(24, 160, 88, 0.05)' }
                    ])
                }
            },
            {
                name: '出库',
                type: 'line',
                smooth: true,
                data: outData,
                itemStyle: { color: '#d03050' },
                areaStyle: {
                    color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
                        { offset: 0, color: 'rgba(208, 48, 80, 0.3)' },
                        { offset: 1, color: 'rgba(208, 48, 80, 0.05)' }
                    ])
                }
            }
        ]
    }
}

const buildCategoryOption = () => {
    const catMap = {}
    categories.value.forEach(c => { catMap[c.code] = c.name })

    const count = {}
    products.value.forEach(p => {
        const code = p.category
        count[code] = (count[code] || 0) + 1
    })

    const colors = ['#2080f0', '#18a058', '#f0a020', '#d03050', '#909399', '#63e2b7', '#e88080', '#70b8ff']
    const pieData = Object.entries(count).map(([code, value], i) => ({
        value,
        name: catMap[code] || code,
        itemStyle: { color: colors[i % colors.length] }
    }))

    return {
        tooltip: { trigger: 'item', formatter: '{b}: {c} ({d}%)' },
        legend: { orient: 'vertical', right: '5%', top: 'center' },
        series: [{
            type: 'pie',
            radius: ['40%', '70%'],
            center: ['35%', '50%'],
            avoidLabelOverlap: false,
            itemStyle: { borderRadius: 10, borderColor: '#fff', borderWidth: 2 },
            label: { show: false },
            emphasis: {
                label: { show: true, fontSize: 14, fontWeight: 'bold' }
            },
            labelLine: { show: false },
            data: pieData.length > 0 ? pieData : [{ value: 1, name: '暂无数据', itemStyle: { color: '#d1d5db' } }]
        }]
    }
}

const initCharts = () => {
    if (!trendChartRef.value || !categoryChartRef.value) return

    trendChart = echarts.init(trendChartRef.value)
    trendChart.setOption(buildTrendOption())

    categoryChart = echarts.init(categoryChartRef.value)
    categoryChart.setOption(buildCategoryOption())
}

const loadData = async () => {
    loading.value = true
    try {
        const [p, i, t, c] = await Promise.all([
            getAllProducts(),
            getAllInventory(),
            getAllTransactions(),
            getAllCategories()
        ])
        products.value = p || []
        inventory.value = i || []
        transactions.value = t || []
        categories.value = c || []
        initCharts()
    } catch (error) {
        console.error('加载统计数据失败:', error)
        message.error('加载统计数据失败')
    } finally {
        loading.value = false
    }
}

const handleResize = () => {
    trendChart?.resize()
    categoryChart?.resize()
}

onMounted(async () => {
    await loadData()
    window.addEventListener('resize', handleResize)
})

onUnmounted(() => {
    window.removeEventListener('resize', handleResize)
    trendChart?.dispose()
    categoryChart?.dispose()
})
</script>

<style scoped>
.statistics-panel {
    padding: 16px;
    height: 100%;
    min-height: 0;
    overflow-y: auto;
}
</style>