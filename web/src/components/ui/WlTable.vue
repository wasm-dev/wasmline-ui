<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import WlButton from './WlButton.vue'
import WlEmptyState from './WlEmptyState.vue'
import WlIcon from './WlIcon.vue'
import WlInput from './WlInput.vue'
import WlSkeleton from './WlSkeleton.vue'
import { locale, t } from '../../i18n'

// Cell renderers are intentionally open; HTTP/domain data is typed before it
// reaches this presentation component.
export interface TableColumn {
  key: string; label: string; align?: 'left' | 'right' | 'center'; sortable?: boolean
  format?: (value: any, row: Record<string, any>) => string; width?: string; mono?: boolean; compact?: boolean
}
const props = withDefaults(defineProps<{
  columns: TableColumn[]; rows: Record<string, any>[]; rowKey?: string | ((row: Record<string, any>) => string)
  searchable?: boolean; searchPlaceholder?: string; searchFields?: string[]; searchText?: (row: Record<string, any>) => string
  pageSize?: number; initialSort?: string; initialSortDesc?: boolean
  emptyText?: string; emptyDescription?: string; emptyIcon?: string; loading?: boolean; maxHeight?: string
  clickableRows?: boolean; ariaLabel?: string
}>(), { searchable: false, pageSize: 0, emptyDescription: '', emptyIcon: 'inbox', initialSortDesc: true, loading: false, clickableRows: false })
const resolvedSearchPlaceholder = computed(() => props.searchPlaceholder ?? t('搜索…', 'Search…'))
const resolvedEmptyText = computed(() => props.emptyText ?? t('暂无数据', 'No data'))
const resolvedAriaLabel = computed(() => props.ariaLabel ?? t('数据表', 'Data table'))
const paginationLabel = computed(() => t(`${resolvedAriaLabel.value}分页`, `${resolvedAriaLabel.value} pagination`))
const emit = defineEmits<{ (event: 'rowClick', row: Record<string, any>): void }>()
const search = ref('')
const sortKey = ref(props.initialSort || '')
const sortDesc = ref(props.initialSortDesc)
const page = ref(1)
const jumpInput = ref('')
watch([search, sortKey, sortDesc], () => { page.value = 1 })
function isCompact(column: TableColumn): boolean {
  if (column.compact !== undefined) return column.compact
  return !column.width && (column.align === 'right' || column.align === 'center')
}
function cellValue(row: Record<string, any>, column: TableColumn) { return row[column.key] }
function isEmptyValue(row: Record<string, any>, column: TableColumn): boolean {
  if (column.format) return false
  const value = cellValue(row, column)
  return value === null || value === undefined || value === ''
}
function formatCell(row: Record<string, any>, column: TableColumn): string {
  const value = cellValue(row, column)
  if (column.format) return column.format(value, row)
  if (value === null || value === undefined || value === '') return '—'
  return typeof value === 'object' ? JSON.stringify(value) : String(value)
}
function compare(a: unknown, b: unknown): number {
  if (a == null && b == null) return 0
  if (a == null) return -1
  if (b == null) return 1
  return typeof a === 'number' && typeof b === 'number' ? a - b : String(a).localeCompare(String(b), locale.value === 'en' ? 'en' : 'zh-CN', { numeric: true })
}
function matchesSearch(row: Record<string, any>, query: string): boolean {
  if (props.columns.some((column) => formatCell(row, column).toLowerCase().includes(query))) return true
  if (props.searchFields?.some((field) => {
    const val = row[field]
    if (val === null || val === undefined) return false
    const text = Array.isArray(val) ? val.join(' ') : typeof val === 'object' ? JSON.stringify(val) : String(val)
    return text.toLowerCase().includes(query)
  })) return true
  if (props.searchText && props.searchText(row).toLowerCase().includes(query)) return true
  return false
}
const filtered = computed(() => {
  const query = search.value.trim().toLowerCase()
  let rows = query ? props.rows.filter((row) => matchesSearch(row, query)) : props.rows
  if (sortKey.value && props.columns.some((column) => column.key === sortKey.value)) {
    rows = [...rows].sort((a, b) => compare(a[sortKey.value], b[sortKey.value]) * (sortDesc.value ? -1 : 1))
  }
  return rows
})
const totalPages = computed(() => props.pageSize > 0 ? Math.max(1, Math.ceil(filtered.value.length / props.pageSize)) : 1)
watch(totalPages, (count) => { page.value = Math.min(page.value, count) })
const paged = computed(() => props.pageSize > 0 ? filtered.value.slice((page.value - 1) * props.pageSize, page.value * props.pageSize) : filtered.value)
const isSearchEmpty = computed(() => !!search.value.trim() && !filtered.value.length && !!props.rows.length)
const pageNumbers = computed<Array<number | 'ellipsis'>>(() => {
  const total = totalPages.value
  const current = page.value
  if (total <= 5) return Array.from({ length: total }, (_, i) => i + 1)
  const items: Array<number | 'ellipsis'> = [1]
  const start = Math.max(2, current - 1)
  const end = Math.min(total - 1, current + 1)
  if (start > 2) items.push('ellipsis')
  for (let p = start; p <= end; p++) items.push(p)
  if (end < total - 1) items.push('ellipsis')
  items.push(total)
  return items
})
function goToPage(target: number) {
  const clamped = Math.max(1, Math.min(totalPages.value, Math.trunc(target)))
  page.value = clamped
}
function submitJump() {
  const parsed = Number.parseInt(String(jumpInput.value ?? '').trim(), 10)
  if (Number.isFinite(parsed)) goToPage(parsed)
  jumpInput.value = ''
}
function toggleSort(column: TableColumn) {
  if (!column.sortable) return
  if (sortKey.value === column.key) sortDesc.value = !sortDesc.value
  else { sortKey.value = column.key; sortDesc.value = true }
}
function keyFor(row: Record<string, any>, index: number) {
  return typeof props.rowKey === 'function' ? props.rowKey(row) : typeof props.rowKey === 'string' ? String(row[props.rowKey] ?? index) : String(index)
}
function onRowKeydown(event: KeyboardEvent, row: Record<string, any>) {
  if (!props.clickableRows || event.target !== event.currentTarget || !['Enter', ' '].includes(event.key)) return
  event.preventDefault()
  emit('rowClick', row)
}
</script>

<template>
  <div class="wl-table-shell" :class="{ 'is-refreshing': loading && rows.length > 0 }" :aria-busy="loading || undefined">
    <div v-if="searchable || $slots.toolbar" class="wl-table-toolbar">
      <div v-if="searchable" class="wl-table-search"><WlInput v-model="search" type="search" size="sm" prefix-icon="search" clearable :placeholder="resolvedSearchPlaceholder" :aria-label="resolvedSearchPlaceholder" /></div>
      <div class="wl-row"><slot name="toolbar" /><span v-if="searchable" class="wl-section-sub">{{ filtered.length }} / {{ rows.length }} {{ t('条', 'rows') }}</span></div>
    </div>
    <div class="wl-table-wrap" :style="maxHeight ? { maxHeight } : undefined">
      <WlSkeleton v-if="loading && !rows.length" variant="table" :rows="Math.min(pageSize || 5, 6)" :cols="Math.min(columns.length, 5)" />
      <table v-else class="wl-table" :aria-label="resolvedAriaLabel">
        <thead><tr>
          <th v-for="column in columns" :key="column.key" scope="col" :tabindex="column.sortable ? 0 : undefined"
            :class="{ 'is-sortable': column.sortable, 'is-right': column.align === 'right', 'is-center': column.align === 'center', 'is-compact': isCompact(column) }"
            :style="column.width ? { minWidth: column.width } : undefined"
            :aria-sort="column.sortable ? sortKey === column.key ? sortDesc ? 'descending' : 'ascending' : 'none' : undefined"
            @click="toggleSort(column)" @keydown.enter.prevent="toggleSort(column)" @keydown.space.prevent="toggleSort(column)">
            <span class="wl-th-inner"><span>{{ column.label }}</span><span v-if="column.sortable" class="wl-sort-icon"
              :class="{ 'is-active': sortKey === column.key, 'is-asc': sortKey === column.key && !sortDesc }" aria-hidden="true"><WlIcon :name="sortKey === column.key ? 'chevron' : 'chevrons-up-down'" :size="13" /></span></span>
          </th>
        </tr></thead>
        <tbody>
          <tr v-if="!paged.length"><td :colspan="Math.max(columns.length, 1)" class="wl-table-empty-cell">
            <WlEmptyState compact :icon="isSearchEmpty ? 'search' : emptyIcon" :title="isSearchEmpty ? t('没有匹配搜索条件的记录', 'No records match your search') : resolvedEmptyText"
              :description="isSearchEmpty ? t(`未找到包含 “${search.trim()}” 的条目`, `No items contain “${search.trim()}”`) : emptyDescription">
              <template #action><WlButton v-if="isSearchEmpty" variant="outlined" size="sm" @click="search = ''">{{ t('清除搜索', 'Clear search') }}</WlButton><slot v-else name="empty-action" /></template>
            </WlEmptyState>
          </td></tr>
          <tr v-for="(row, index) in paged" :key="keyFor(row, index)" class="wl-list-in" :style="{ '--list-index': index }" :class="{ 'is-clickable': clickableRows }"
            :tabindex="clickableRows ? 0 : undefined" @click="clickableRows && emit('rowClick', row)" @keydown="onRowKeydown($event, row)">
            <td v-for="column in columns" :key="column.key" :data-wl-tooltip="column.mono ? String(cellValue(row, column) ?? '') : undefined"
              :data-wl-tooltip-mono="column.mono ? 'true' : undefined"
              :class="{ 'is-right': column.align === 'right', 'is-center': column.align === 'center', 'is-compact': isCompact(column), 'wl-mono': column.mono }">
              <slot :name="`cell-${column.key}`" :row="row" :value="cellValue(row, column)">
                <span v-if="isEmptyValue(row, column)" class="wl-cell-empty">{{ t('暂无', '—') }}</span>
                <template v-else>{{ formatCell(row, column) }}</template>
              </slot>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
    <div v-if="pageSize > 0 && totalPages > 1" class="wl-table-footer">
      <span class="wl-section-sub">{{ t(`共 ${filtered.length} 条 · 第 ${page} / ${totalPages} 页`, `${filtered.length} items · Page ${page} of ${totalPages}`) }}<span v-if="loading"> · {{ t('正在刷新', 'Refreshing') }}</span></span>
      <nav class="wl-table-pagination" :aria-label="paginationLabel">
        <WlButton variant="outlined" size="sm" icon="chevrons-left" class="wl-page-first" :disabled="page <= 1" :aria-label="t('首页', 'First page')" @click="goToPage(1)">{{ t('首页', 'First') }}</WlButton>
        <WlButton variant="outlined" size="sm" icon="chevron-left" class="wl-page-prev" :disabled="page <= 1" :aria-label="t('上一页', 'Previous page')" @click="goToPage(page - 1)">{{ t('上一页', 'Prev') }}</WlButton>
        <div class="wl-table-page-nums">
          <template v-for="(item, idx) in pageNumbers" :key="`${item}-${idx}`">
            <span v-if="item === 'ellipsis'" class="wl-table-page-ellipsis" aria-hidden="true">…</span>
            <button
              v-else
              type="button"
              class="wl-table-page-btn"
              :class="{ 'is-active': item === page }"
              :aria-current="item === page ? 'page' : undefined"
              @click="goToPage(item)"
            >
              {{ item }}
            </button>
          </template>
        </div>
        <span class="wl-table-page-info" aria-live="polite">{{ page }} / {{ totalPages }}</span>
        <WlButton variant="outlined" size="sm" icon-right="chevron-right" class="wl-page-next" :disabled="page >= totalPages" :aria-label="t('下一页', 'Next page')" @click="goToPage(page + 1)">{{ t('下一页', 'Next') }}</WlButton>
        <WlButton variant="outlined" size="sm" icon-right="chevrons-right" class="wl-page-last" :disabled="page >= totalPages" :aria-label="t('末页', 'Last page')" @click="goToPage(totalPages)">{{ t('末页', 'Last') }}</WlButton>
        <form v-if="totalPages > 2" class="wl-table-jump" @submit.prevent="submitJump">
          <span class="wl-table-jump-label">{{ t('跳至', 'Go to') }}</span>
          <input
            v-model="jumpInput"
            type="number"
            inputmode="numeric"
            class="wl-table-jump-input"
            :min="1"
            :max="totalPages"
            :placeholder="String(page)"
            :aria-label="t('跳转页码', 'Jump to page')"
          />
          <button type="submit" class="wl-table-jump-btn">{{ t('页', 'Go') }}</button>
        </form>
      </nav>
    </div>
  </div>
</template>
