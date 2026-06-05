import { ref, onMounted, onUnmounted } from 'vue'

export function useTableHeight(offset = 180) {
    const tableMaxHeight = ref(400)

    const update = () => {
        tableMaxHeight.value = window.innerHeight - offset - 10
    }

    onMounted(() => {
        update()
        window.addEventListener('resize', update)
    })

    onUnmounted(() => {
        window.removeEventListener('resize', update)
    })

    return { tableMaxHeight }
}