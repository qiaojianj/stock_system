<template>
    <div class="product-management">
        <div class="toolbar">
            <div class="toolbar-left">
                <n-input v-model:value="searchKeyword" placeholder="关键词检索" clearable style="width: 240px">
                    <template #prefix><n-icon :component="SearchOutline" /></template>
                </n-input>
            </div>
            <div class="toolbar-right">
                <n-button @click="handleImport" :loading="importing">
                    <template #icon><n-icon :component="CloudUploadOutline" /></template>导入
                </n-button>
                <n-button @click="handleExport" :loading="exporting">
                    <template #icon><n-icon :component="DownloadOutline" /></template>导出
                </n-button>
                <n-button type="primary" @click="handleOpenAdd">添加商品</n-button>
            </div>
        </div>

        <div class="table-container">
            <n-data-table :columns="columns" :data="filteredProducts" :loading="loading" :pagination="paginationConfig"
                :bordered="true" :single-line="false" striped :scroll-x="2200" :max-height="tableMaxHeight"
                style="height:100%" />
        </div>

        <n-modal v-model:show="showModal" preset="card" :title="isEdit ? '编辑商品' : '添加商品'" style="width: 680px;"
            :bordered="true" :segmented="{ content: true }">
            <n-form ref="formRef" :model="formData" label-placement="top" class="modal-form-scroll">
                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="CubeOutline" size="16" color="var(--c-primary)" />
                        <span>基本信息</span>
                    </div>
                    <n-grid :cols="2" :x-gap="16">
                        <n-gi>
                            <n-form-item label="商品名称" path="name">
                                <n-input v-model:value="formData.name" placeholder="请输入商品名称" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="分类" path="category">
                                <n-select v-model:value="formData.category" :options="categoryOptions"
                                    placeholder="请选择分类" clearable />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                    <n-grid :cols="3" :x-gap="16">
                        <n-gi>
                            <n-form-item label="商品代码" path="code">
                                <n-input v-model:value="formData.code" placeholder="自定义编号" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="SKU 编码" path="sku">
                                <n-input-group>
                                    <n-input v-model:value="formData.sku" placeholder="库存编码" style="flex: 1" />
                                    <n-button @click="handleGenerateSku" :disabled="isEdit" :loading="generatingSku"
                                        type="primary" ghost>
                                        <template #icon><n-icon :component="RefreshOutline" size="14" /></template>生成
                                    </n-button>
                                </n-input-group>
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="条形码" path="barcode">
                                <n-input v-model:value="formData.barcode" placeholder="EAN/UPC" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                    <div class="sku-hint">
                        <n-icon :component="InformationCircleOutline" size="12" />
                        SKU格式：分类代码-序号-时间戳（如 RCSH-0001-567890）
                    </div>
                </div>

                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="ConstructOutline" size="16" color="var(--c-primary)" />
                        <span>规格属性</span>
                    </div>
                    <n-grid :cols="3" :x-gap="16">
                        <n-gi>
                            <n-form-item label="规格" path="spec">
                                <n-input v-model:value="formData.spec" placeholder="如 500ml" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="型号" path="model">
                                <n-input v-model:value="formData.model" placeholder="如 Pro Max" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="品牌" path="brand">
                                <n-input v-model:value="formData.brand" placeholder="如 华为" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                    <n-grid :cols="3" :x-gap="16">
                        <n-gi>
                            <n-form-item label="颜色" path="color">
                                <n-input v-model:value="formData.color" placeholder="如 黑色" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="重量" path="weight">
                                <n-input v-model:value="formData.weight" placeholder="如 1.5kg" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="产地" path="origin">
                                <n-input v-model:value="formData.origin" placeholder="如 深圳" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                </div>

                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="WalletOutline" size="16" color="var(--c-primary)" />
                        <span>价格与库存</span>
                    </div>
                    <n-grid :cols="3" :x-gap="16">
                        <n-gi>
                            <n-form-item label="成本价" path="cost_price">
                                <n-input-number v-model:value="formData.cost_price" :min="0" :precision="2"
                                    placeholder="0.00" style="width:100%;">
                                    <template #prefix>¥</template>
                                </n-input-number>
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="售价" path="sell_price">
                                <n-input-number v-model:value="formData.sell_price" :min="0" :precision="2"
                                    placeholder="0.00" style="width:100%;">
                                    <template #prefix>¥</template>
                                </n-input-number>
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="保质期" path="shelf_life">
                                <n-input v-model:value="formData.shelf_life" placeholder="如 12个月" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                    <n-grid :cols="3" :x-gap="16">
                        <n-gi>
                            <n-form-item label="计量单位" path="unit">
                                <n-select v-model:value="formData.unit" :options="unitOptions" placeholder="请选择"
                                    clearable />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="最小库存" path="min_stock">
                                <n-input-number v-model:value="formData.min_stock" :min="0" placeholder="下限"
                                    style="width:100%;" />
                            </n-form-item>
                        </n-gi>
                        <n-gi>
                            <n-form-item label="最大库存" path="max_stock">
                                <n-input-number v-model:value="formData.max_stock" :min="0" placeholder="上限"
                                    style="width:100%;" />
                            </n-form-item>
                        </n-gi>
                    </n-grid>
                </div>

                <div class="form-section">
                    <div class="form-section-title">
                        <n-icon :component="CreateOutline" size="16" color="var(--c-primary)" />
                        <span>备注</span>
                    </div>
                    <n-form-item path="remark" :show-label="false">
                        <n-input v-model:value="formData.remark" type="textarea" :rows="2" placeholder="可选，补充说明" />
                    </n-form-item>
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
import { NButton, NIcon, NSpace, useMessage } from 'naive-ui'
import { SearchOutline, InformationCircleOutline, CloudUploadOutline, DownloadOutline, CubeOutline, ConstructOutline, WalletOutline, CreateOutline, RefreshOutline } from '@vicons/ionicons5'
import { getAllProducts, createProduct, updateProduct, deleteProduct, getAllCategories, getAllUnits } from '../api/stock'
import * as XLSX from 'xlsx'
import { open, save } from '@tauri-apps/plugin-dialog'
import { readFile, writeFile } from '@tauri-apps/plugin-fs'
import { useTableHeight } from '../utils/use-table-height'
import { usePagination } from '../utils/use-pagination'

const { tableMaxHeight } = useTableHeight(200)
const { paginationConfig } = usePagination(20)
const message = useMessage()
const loading = ref(false)
const products = ref([])
const categories = ref([])
const importing = ref(false)
const exporting = ref(false)
const units = ref([])
const showModal = ref(false)
const formRef = ref(null)
const searchKeyword = ref('')
const isEdit = ref(false)
const editId = ref(null)
const generatingSku = ref(false)

const defaultForm = () => ({
    name: '', code: '', sku: '', barcode: '', category: '', unit: '',
    spec: '', model: '', brand: '', color: '', weight: '', origin: '', shelf_life: '',
    cost_price: 0, sell_price: 0, min_stock: 0, max_stock: 0, remark: ''
})
const formData = ref(defaultForm())

const categoryOptions = computed(() => categories.value.map(cat => ({ label: `${cat.name} (${cat.code})`, value: cat.code })))
const unitOptions = computed(() => units.value.map(unit => ({ label: unit.name, value: unit.name })))

const filteredProducts = computed(() => {
    if (!searchKeyword.value) return products.value
    const kw = searchKeyword.value.toLowerCase()
    return products.value.filter(item =>
        item.name.toLowerCase().includes(kw) ||
        item.sku.toLowerCase().includes(kw) ||
        (item.code && item.code.toLowerCase().includes(kw)) ||
        (item.barcode && item.barcode.toLowerCase().includes(kw)) ||
        (item.brand && item.brand.toLowerCase().includes(kw)) ||
        (item.model && item.model.toLowerCase().includes(kw))
    )
})

const columns = [
    { title: 'ID', key: 'id', width: 55, fixed: 'left' },
    { title: '商品名称', key: 'name', width: 130, ellipsis: { tooltip: true } },
    { title: '商品代码', key: 'code', width: 100 },
    { title: 'SKU', key: 'sku', width: 170, ellipsis: { tooltip: true } },
    { title: '条形码', key: 'barcode', width: 120 },
    { title: '分类', key: 'category', width: 80 },
    { title: '规格', key: 'spec', width: 80, ellipsis: { tooltip: true } },
    { title: '型号', key: 'model', width: 90, ellipsis: { tooltip: true } },
    { title: '品牌', key: 'brand', width: 80 },
    { title: '颜色', key: 'color', width: 60 },
    { title: '重量', key: 'weight', width: 70 },
    { title: '产地', key: 'origin', width: 70 },
    { title: '保质期', key: 'shelf_life', width: 80 },
    { title: '成本价', key: 'cost_price', width: 80, render: (row) => row.cost_price ? `¥${row.cost_price.toFixed(2)}` : '-' },
    { title: '售价', key: 'sell_price', width: 80, render: (row) => row.sell_price ? `¥${row.sell_price.toFixed(2)}` : '-' },
    { title: '单位', key: 'unit', width: 55 },
    { title: '最小库存', key: 'min_stock', width: 75 },
    { title: '最大库存', key: 'max_stock', width: 75 },
    { title: '备注', key: 'remark', width: 100, ellipsis: { tooltip: true } },
    {
        title: '操作', key: 'actions', width: 110, fixed: 'right',
        render: (row) => h(NSpace, { size: 'small' }, {
            default: () => [
                h(NButton, { size: 'small', onClick: () => handleOpenEdit(row) }, { default: () => '编辑' }),
                h(NButton, { size: 'small', type: 'error', onClick: () => handleDelete(row.id) }, { default: () => '删除' })
            ]
        })
    }
]

const loadCategories = async () => { try { categories.value = await getAllCategories() } catch (e) { message.error('加载分类失败') } }
const loadUnits = async () => { try { units.value = (await getAllUnits()) || [] } catch (e) { message.error('加载单位失败') } }
const loadProducts = async () => {
    loading.value = true
    try { products.value = (await getAllProducts()) || [] }
    catch (e) { message.error('加载商品失败'); products.value = [] }
    finally { loading.value = false }
}

const handleOpenAdd = () => { isEdit.value = false; editId.value = null; formData.value = defaultForm(); showModal.value = true }

const handleGenerateSku = () => {
    if (!formData.value.name) { message.warning('请先输入商品名称'); return }
    generatingSku.value = true
    const code = formData.value.category || 'GEN'
    const cnt = products.value.length + 1
    const ts = Date.now().toString().slice(-6)
    setTimeout(() => { formData.value.sku = `${code}-${cnt.toString().padStart(4, '0')}-${ts}`; generatingSku.value = false; message.success('SKU已生成') }, 300)
}

const handleOpenEdit = (row) => {
    isEdit.value = true; editId.value = row.id
    formData.value = {
        name: row.name, code: row.code || '', sku: row.sku, barcode: row.barcode || '',
        category: row.category || '', unit: row.unit || '',
        spec: row.spec || '', model: row.model || '', brand: row.brand || '',
        color: row.color || '', weight: row.weight || '', origin: row.origin || '', shelf_life: row.shelf_life || '',
        cost_price: row.cost_price || 0, sell_price: row.sell_price || 0,
        min_stock: row.min_stock || 0, max_stock: row.max_stock || 0, remark: row.remark || ''
    }
    showModal.value = true
}

const handleSubmit = async () => {
    if (!formData.value.name) { message.error('请填写商品名称'); return }
    if (!formData.value.sku) { message.error('请填写SKU'); return }
    if (!/^[A-Z0-9\-]+$/.test(formData.value.sku.toUpperCase())) { message.error('SKU只能包含字母、数字和横线'); return }
    try {
        if (isEdit.value) { await updateProduct(editId.value, formData.value); message.success('修改成功') }
        else { await createProduct(formData.value); message.success('添加成功') }
        showModal.value = false; formData.value = defaultForm(); loadProducts()
    } catch (e) { message.error(isEdit.value ? '修改失败: ' + e : '添加失败: ' + e) }
}

const handleDelete = async (id) => { try { await deleteProduct(id); message.success('删除成功'); loadProducts() } catch (e) { message.error('删除失败') } }

const CN_MAP = {
    id: 'ID', name: '商品名称', code: '商品代码', sku: 'SKU', barcode: '条形码',
    category: '分类', spec: '规格', model: '型号', brand: '品牌', color: '颜色',
    weight: '重量', origin: '产地', shelf_life: '保质期', cost_price: '成本价',
    sell_price: '售价', unit: '单位', min_stock: '最小库存', max_stock: '最大库存', remark: '备注'
}

const handleExport = async () => {
    if (!filteredProducts.value.length) { message.warning('没有可导出的数据'); return }
    const filePath = await save({ defaultPath: '商品数据.xlsx', filters: [{ name: 'Excel', extensions: ['xlsx'] }] })
    if (!filePath) return
    exporting.value = true
    try {
        const data = filteredProducts.value.map(p => {
            const row = {}
            for (const [en, cn] of Object.entries(CN_MAP)) row[cn] = p[en]
            return row
        })
        const ws = XLSX.utils.json_to_sheet(data)
        const wb = XLSX.utils.book_new()
        XLSX.utils.book_append_sheet(wb, ws, '商品数据')
        const buf = XLSX.write(wb, { type: 'array', bookType: 'xlsx' })
        await writeFile(filePath, new Uint8Array(buf))
        message.success('导出成功')
    } catch (e) { message.error('导出失败: ' + e) }
    finally { exporting.value = false }
}

const handleImport = async () => {
    const filePath = await open({ multiple: false, filters: [{ name: 'Excel', extensions: ['xlsx', 'xls'] }], title: '选择商品数据文件' })
    if (!filePath) return
    importing.value = true
    try {
        const path = typeof filePath === 'string' ? filePath : filePath.path
        const wb = XLSX.read(await readFile(path), { type: 'array' })
        const data = XLSX.utils.sheet_to_json(wb.Sheets[wb.SheetNames[0]])
        if (!data.length) { message.warning('文件中没有数据'); return }
        let ok = 0, fail = 0
        for (const row of data) {
            const p = {}
            for (const [en, cn] of Object.entries(CN_MAP)) {
                const v = row[cn] ?? row[en]
                if (en === 'cost_price' || en === 'sell_price') p[en] = Number(v || 0)
                else if (en === 'min_stock' || en === 'max_stock') p[en] = Number(v || 0)
                else p[en] = v != null ? String(v) : ''
            }
            if (!p.name || !p.sku) { fail++; continue }
            try { await createProduct(p); ok++ } catch { fail++ }
        }
        message.success(`导入完成：成功 ${ok} 条，失败 ${fail} 条`)
        loadProducts()
    } catch (e) { message.error('导入失败: ' + e) }
    finally { importing.value = false }
}

onMounted(() => { loadCategories(); loadUnits(); loadProducts() })
</script>

<style scoped>
.product-management {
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

.sku-hint {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    color: var(--c-text-tertiary);
    margin-bottom: 8px;
    padding-left: 2px;
}

.modal-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
}
</style>
