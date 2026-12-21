import { computed, onMounted, ref, watch } from 'vue'
import { api } from '../../api/services'
import type { BuildRequest, ExecutionModel, InvocationProtocol } from '../../api/types'
import { errorMessage } from '../../api/client'
import { useAsyncTask } from '../../composables/useAsyncTask'
import { splitValues } from '../../utils/build'
import { createBuildRequest, protocolsFor } from './buildRequest'
import { readUiPreferences } from '../../utils/preferences'
import { t } from '../../i18n'

export function useBuildForm() {
  const file = ref<File | null>(null)
  const executionModel = ref<ExecutionModel>('CORE_WASM')
  const invocationProtocol = ref<InvocationProtocol>('WASMLINE_SERVICE')
  const exportName = ref('')
  const generations = ref('current')
  const targets = ref(['pulley64', 'x86_64-linux'])
  const backends = ref(['CRANELIFT', 'PULLEY'])
  const autoDownload = ref(true)
  const publishRawWasm = ref(true)
  const maxParallel = ref(2)
  const validationError = ref('')
  const defaults = useAsyncTask((signal) => api.settings.get(signal))
  const submission = useAsyncTask((signal, selected: File, request: BuildRequest) => api.builds.create(selected, request, signal))
  const protocolOptions = computed(() => protocolsFor(executionModel.value))
  let dirty = false
  let applyingDefaults = false
  watch([file, executionModel, invocationProtocol, exportName, generations, targets, backends, autoDownload, publishRawWasm, maxParallel], () => {
    if (!applyingDefaults) dirty = true
  }, { flush: 'sync' })
  watch(executionModel, () => {
    if (!protocolOptions.value.includes(invocationProtocol.value)) invocationProtocol.value = protocolOptions.value[0]
  })
  function setModel(value: string | number) {
    if (value === 'CORE_WASM' || value === 'COMPONENT_MODEL') executionModel.value = value
  }
  function setProtocol(value: string | number) {
    if (protocolOptions.value.includes(value as InvocationProtocol)) invocationProtocol.value = value as InvocationProtocol
  }
  async function submit() {
    if (submission.pending.value) return { ok: false as const }
    validationError.value = ''
    if (!file.value) { validationError.value = t('请先选择 .wasm 文件', 'Select a .wasm file first'); return { ok: false as const } }
    try {
      return await submission.run(file.value, createBuildRequest({
        executionModel: executionModel.value, invocationProtocol: invocationProtocol.value,
        exportName: exportName.value, generations: generations.value, targets: targets.value,
        backends: backends.value, autoDownload: autoDownload.value, publishRawWasm: publishRawWasm.value,
        maxParallel: maxParallel.value,
      }))
    } catch (cause) { validationError.value = errorMessage(cause); return { ok: false as const } }
  }
  onMounted(async () => {
    const result = await defaults.run()
    if (!result.ok || dirty || !result.value.ui) return
    applyingDefaults = true
    const preferences = readUiPreferences(result.value.ui)
    if (preferences.defaultGenerations) generations.value = splitValues(preferences.defaultGenerations).join(', ')
    if (preferences.defaultTargets) targets.value = splitValues(preferences.defaultTargets)
    if (typeof preferences.autoDownload === 'boolean') autoDownload.value = preferences.autoDownload
    applyingDefaults = false
  })
  return {
    file, executionModel, invocationProtocol, exportName, generations, targets, backends, autoDownload,
    publishRawWasm, maxParallel, protocolOptions, setModel, setProtocol, submit, defaults,
    submitting: submission.pending, error: computed(() => validationError.value || submission.error.value),
  }
}
