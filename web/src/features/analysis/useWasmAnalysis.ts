import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { api } from '../../api/services'
import { useAsyncTask } from '../../composables/useAsyncTask'
import { getCachedAnalysis, setCachedAnalysis } from '../../stores/analysisCache'
import { useThemeStore } from '../../stores/theme'
import { createWasmCharts, type ChartOption } from './charts'
import { t } from '../../i18n'

type Source = { kind: 'file'; file: File } | { kind: 'sha'; sha: string }
export function useWasmAnalysis() {
  const route = useRoute()
  const router = useRouter()
  const theme = useThemeStore()
  const selectedFile = ref<File | null>(null)
  const activeTab = ref('overview')
  const validationError = ref('')
  const resource = useAsyncTask((signal, source: Source) => source.kind === 'file' ? api.analysis.upload(source.file, signal) : api.analysis.get(source.sha, signal))
  resource.data.value = getCachedAnalysis()
  let currentSource: Source | undefined
  async function run(source: Source, reset = true) {
    if (reset) resource.reset()
    validationError.value = ''
    currentSource = source
    const result = await resource.run(source)
    if (result.ok) { setCachedAnalysis(result.value); if (reset) activeTab.value = 'overview' }
    return result
  }
  async function analyzeSelected() {
    if (resource.pending.value) return
    if (!selectedFile.value) { validationError.value = t('请先选择 .wasm 文件', 'Select a .wasm file first'); return }
    const result = await run({ kind: 'file', file: selectedFile.value })
    if (result.ok) await router.push(`/wasm?sha=${encodeURIComponent(result.value.wasm.sha256)}`)
  }
  function refresh() { if (resource.data.value) return run({ kind: 'sha', sha: resource.data.value.wasm.sha256 }, false) }
  function retry() { if (currentSource) return run(currentSource, false) }
  watch(() => typeof route.query.sha === 'string' ? route.query.sha : '', (sha) => {
    if (sha) {
      if (resource.data.value?.wasm.sha256 !== sha) void run({ kind: 'sha', sha })
    } else {
      resource.reset()
      currentSource = undefined
      validationError.value = ''
      resource.data.value = getCachedAnalysis()
    }
  }, { immediate: true })
  const report = resource.data
  const charts = computed(() => {
    // These dependencies also refresh the explicit per-entity colors.
    void theme.tone; void theme.palette; void theme.customSeeds
    return report.value ? createWasmCharts(report.value) : null
  })
  function option(name: 'sectionPie' | 'sectionBar' | 'functionBar' | 'treemap' | 'sunburst' | 'artifactBar') {
    return computed<ChartOption>(() => charts.value?.[name] || { series: [] })
  }
  return { selectedFile, activeTab, report, analyzeSelected, refresh, retry, loading: resource.pending,
    error: computed(() => validationError.value || resource.error.value), canRetry: computed(() => !!resource.error.value && !!currentSource), overlapping: computed(() => charts.value?.overlapping || false),
    sectionPieOption: option('sectionPie'), sectionBarOption: option('sectionBar'), functionBarOption: option('functionBar'),
    treemapOption: option('treemap'), sunburstOption: option('sunburst'), artifactBarOption: option('artifactBar'),
  }
}
