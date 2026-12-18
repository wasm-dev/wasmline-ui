<script setup lang="ts">
import { computed, ref, useSlots, watch } from 'vue'

export interface TableColumn {
  key: string
  label: string
  align?: 'left' | 'right' | 'center'
  sortable?: boolean
  format?: (value: any, row: Record<string, any>) => string
  width?: string
  mono?: boolean
}

const props = withDefaults(
  defineProps<{
    columns: TableColumn[]
    rows: Record<string, any>[]
    rowKey?: string | ((row: Record<string, any>) => string)
    searchable?: boolean
    searchPlaceholder?: string
    pageSize?: number
    initialSort?: string
    initialSortDesc?: boolean
    emptyText?: string
    maxHeight?: string
  }>(),
  {
    searchable: false,
    searchPlaceholder: '搜索…',
    pageSize: 0,
    emptyText: '暂无数据',
    initialSortDesc: true,
  },
)

const emit = defineEmits<{ (event: 'rowClick', row: Record<string, any>): void }>()
const slots = useSlots()
const search = ref('')
const sortKey = ref(props.initialSort || '')
const sortDesc = ref(props.initialSortDesc)
const page = ref(1)

watch(() => props.rows, () => { page.value = 1 })
watch([search, sortKey, sortDesc], () => { page.value = 1 })

function cellValue(row: Record<string, any>, column: TableColumn) {
  return row[column.key]
}

function formatCell(row: Record<string, any>, column: TableColumn): string {
  const value = cellValue(row, column)
  if (column.format) return column.format(value, row)
  if (value === null || value === undefined || value === '') return '—'
  if (typeof value === 'object') return JSON.stringify(value)
  return String(value)
}

function compareValues(a: any, b: any): number {
  if (a === null || a === undefined) return -1
  if (b === null || b === undefined) return 1
  if (typeof a === 'number' && typeof b === 'number') return a - b
  return String(a).localeCompare(String(b), 'zh-CN', { numeric: true })
}

const filtered = computed(() => {
  const query = search.value.trim().toLowerCase()
  let result = props.rows
  if (query) {
    result = result.filter((row) =>
      props.columns.some((column) => formatCell(row, column).toLowerCase().includes(query)),
    )
  }
  if (sortKey.value) {
    const column = props.columns.find((item) => item.key === sortKey.value)
    if (column) {
      result = [...result].sort((left, right) => {
        const order = compareValues(left[column.key], right[column.key])
        return sortDesc.value ? -order : order
      })
    }
  }
  return result
})

const totalPages = computed(() => (props.pageSize > 0 ? Math.max(1, Math.ceil(filtered.value.length / props.pageSize)) : 1))
const paged = computed(() => {
  if (props.pageSize <= 0) return filtered.value
  const start = (page.value - 1) * props.pageSize
  return filtered.value.slice(start, start + props.pageSize)
})

function toggleSort(column: TableColumn) {
  if (!column.sortable) return
  if (sortKey.value === column.key) {
    sortDesc.value = !sortDesc.value
  } else {
    sortKey.value = column.key
    sortDesc.value = true
  }
}

function keyFor(row: Record<string, any>, index: number): string {
  if (typeof props.rowKey === 'function') return props.rowKey(row)
  if (typeof props.rowKey === 'string') return String(row[props.rowKey] ?? index)
  return String(index)
}
</script>

<template>
  <div class="wl-stack" style="gap: 10px;">
    <div v-if="searchable" class="wl-spread">
      <div class="wl-search-field" style="flex: 1; max-width: 420px;">
        <svg class="wl-icon wl-inline" viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 3.5a7 7 0 1 0 0 14a7 7 0 1 0 0 -14zM16 16l5 5" /></svg>
        <input v-model="search" type="search" :placeholder="searchPlaceholder" />
      </div>
      <span class="wl-card-sub">{{ filtered.length }} / {{ rows.length }} 条</span>
    </div>
    <div class="wl-table-wrap" :style="maxHeight ? { maxHeight } : undefined">
      <table class="wl-table">
        <thead>
          <tr>
            <th
              v-for="column in columns"
              :key="column.key"
              :class="{ sortable: column.sortable, 'wl-num': column.align === 'right' }"
              :style="column.width ? { minWidth: column.width } : undefined"
              @click="toggleSort(column)"
            >
              {{ column.label }}
              <span v-if="column.sortable">{{ sortKey === column.key ? (sortDesc ? '↓' : '↑') : '↕' }}</span>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="paged.length === 0" class="wl-empty">
            <td :colspan="columns.length">{{ emptyText }}</td>
          </tr>
          <tr v-for="(row, index) in paged" :key="keyFor(row, index)" style="cursor: pointer;" @click="emit('rowClick', row)">
            <td
              v-for="column in columns"
              :key="column.key"
              :class="{ 'wl-num': column.align === 'right', 'wl-mono': column.mono, 'wl-break': column.mono }"
              :style="column.align === 'center' ? { textAlign: 'center' } : undefined"
            >
              <slot :name="`cell-${column.key}`" :row="row" :value="cellValue(row, column)">
                {{ formatCell(row, column) }}
              </slot>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
    <div v-if="pageSize > 0 && totalPages > 1" class="wl-row" style="justify-content: flex-end;">
      <button class="wl-btn wl-btn-outlined wl-btn-sm" type="button" :disabled="page <= 1" @click="page -= 1">上一页</button>
      <span class="wl-card-sub">{{ page }} / {{ totalPages }}</span>
      <button class="wl-btn wl-btn-outlined wl-btn-sm" type="button" :disabled="page >= totalPages" @click="page += 1">下一页</button>
    </div>
  </div>
</template>
