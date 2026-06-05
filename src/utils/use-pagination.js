import { ref, computed } from 'vue'

export function usePagination(defaultPageSize = 20) {
    const currentPage = ref(1)
    const pageSize = ref(defaultPageSize)
    
    const paginationConfig = computed(() => ({
        page: currentPage.value,
        pageSize: pageSize.value,
        showSizePicker: true,
        pageSizes: [10, 20, 50, 100],
        showQuickJumper: true,
        prefix: ({ itemCount }) => `共 ${itemCount} 条`,
        onChange: (page) => {
            currentPage.value = page
        },
        onUpdatePageSize: (size) => {
            pageSize.value = size
            currentPage.value = 1
        }
    }))
    
    const resetPage = () => {
        currentPage.value = 1
    }
    
    return {
        currentPage,
        pageSize,
        paginationConfig,
        resetPage
    }
}