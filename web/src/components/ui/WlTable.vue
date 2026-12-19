<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import WlButton from './WlButton.vue'
import WlEmptyState from './WlEmptyState.vue'
import WlIcon from './WlIcon.vue'
import WlInput from './WlInput.vue'
import WlSkeleton from './WlSkeleton.vue'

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
    emptyDescription?: string
    emptyIcon?: string
    loading?: boolean
    maxHeight?: string
    clickableRows?: boolean
  }>(),
  {
    searchable: false,
    searchPlaceholder: '搜索…',
    pageSize: 0,
    emptyText: '暂无数据',
    emptyDescription: '',
    emptyIcon: 'inbox',
    initialSortDesc: true,
    loading: false,
    clickableRows: false,
  },
)

const emit = defineEmits<{ (event: 'rowClick', row: Record<string, any>): void }>()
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

const isSearchEmpty = computed(() => search.value.trim().length > 0 && filtered.value.length === 0 && props.rows.length > 0)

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
  <div class="wl-table-shell">
    <div v-if="searchable || $slots.toolbar" class="wl-table-toolbar">
      <div v-if="searchable" class="wl-table-search">
        <WlInput
          v-model="search"
          type="search"
          size="sm"
          prefix-icon="search"
          clearable
          :placeholder="searchPlaceholder"
          :aria-label="searchPlaceholder"
        />
      </div>
      <div class="wl-row">
        <slot name="toolbar" />
        <span v-if="searchable" class="wl-section-sub">{{ filtered.length }} / {{ rows.length }} 条</span>
      </div>
    </div>

    <div class="wl-table-wrap" :style="maxHeight ? { maxHeight } : undefined">
      <WlSkeleton v-if="loading" variant="table" :rows="Math.min(pageSize || 5, 6)" :cols="Math.min(columns.length, 5)" />
      <table v-else class="wl-table">
        <thead>
          <tr>
            <th
              v-for="column in columns"
              :key="column.key"
              :class="{
                'is-sortable': column.sortable,
                'is-right': column.align === 'right',
                'is-center': column.align === 'center',
              }"
              :style="column.width ? { minWidth: column.width } : undefined"
              :aria-sort="column.sortable ? (sortKey === column.key ? (sortDesc ? 'descending' : 'ascending') : 'none') : undefined"
              @click="toggleSort(column)"
            >
              <span class="wl-th-inner">
                <span>{{ column.label }}</span>
                <span
                  v-if="column.sortable"
                  class="wl-sort-icon"
                  :class="{
                    'is-active': sortKey === column.key,
                    'is-asc': sortKey === column.key && !sortDesc,
                  }"
                  aria-hidden="true"
                >
                  <WlIcon name="chevron" :size="13" />
                </span>
              </span>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="paged.length === 0">
            <td :colspan="columns.length" class="wl-table-empty-cell">
              <WlEmptyState
                compact
                :icon="isSearchEmpty ? 'search' : emptyIcon"
                :title="isSearchEmpty ? '没有匹配搜索条件的记录' : emptyText"
                :description="isSearchEmpty ? `未找到包含 “${search.trim()}” 的条目` : emptyDescription"
              >
                <template #action>
                  <WlButton v-if="isSearchEmpty" variant="outlined" size="sm" @click="search = ''">
                    清除搜索
                  </WlButton>
                  <slot v-else name="empty-action" />
                </template>
              </WlEmptyState>
            </td>
          </tr>
          <tr
            v-for="(row, index) in paged"
            :key="keyFor(row, index)"
            :class="{ 'is-clickable': clickableRows }"
            @click="emit('rowClick', row)"
          >
            <td
              v-for="column in columns"
              :key="column.key"
              :class="{
                'is-right': column.align === 'right',
                'is-center': column.align === 'center',
                'wl-mono': column.mono,
              }"
            >
              <slot :name="`cell-${column.key}`" :row="row" :value="cellValue(row, column)">
                {{ formatCell(row, column) }}
              </slot>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="!loading && pageSize > 0 && totalPages > 1" class="wl-table-footer">
      <span class="wl-section-sub">共 {{ filtered.length }} 条</span>
      <div class="wl-table-pagination">
        <WlButton variant="outlined" size="sm" icon="chevron-left" :disabled="page <= 1" @click="page -= 1">
          上一页
        </WlButton>
        <span class="wl-table-page-info">{{ page }} / {{ totalPages }}</span>
        <WlButton variant="outlined" size="sm" icon-right="chevron-right" :disabled="page >= totalPages" @click="page += 1">
          下一页
        </WlButton>
      </div>
    </div>
  </div>
</template>
