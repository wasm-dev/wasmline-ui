import { computed, onMounted, ref, watch } from 'vue'
import { api } from '../../api/services'
import type { ArtifactBackend, BuildRequest, ExecutionModel, InvocationProtocol, StoredBuildRequest } from '../../api/types'
import { errorMessage } from '../../api/client'
import { useAsyncTask } from '../../composables/useAsyncTask'
import { splitValues } from '../../utils/build'
import { createBuildRequest, protocolsFor } from './buildRequest'
import { readUiPreferences } from '../../utils/preferences'
import { t } from '../../i18n'

export interface WasmHeaderProbe {
  valid: boolean
  kind: 'core-module' | 'component' | 'invalid'
  version: number
}

/** Inspects the first 8 bytes of a dropped Wasm file in-browser without uploading. */
export async function probeWasmHeader(file: File): Promise<WasmHeaderProbe> {
  try {
    const slice = file.slice(0, 8)
    let buf: ArrayBuffer
    if (typeof slice.arrayBuffer === 'function') {
      buf = await slice.arrayBuffer()
    } else if (typeof FileReader !== 'undefined') {
      buf = await new Promise<ArrayBuffer>((resolve, reject) => {
        const reader = new FileReader()
        reader.onload = () => resolve(reader.result instanceof ArrayBuffer ? reader.result : new ArrayBuffer(0))
        reader.onerror = () => reject(reader.error)
        reader.readAsArrayBuffer(slice)
      })
    } else {
      buf = new ArrayBuffer(0)
    }
    const bytes = new Uint8Array(buf)
    if (bytes.length < 8 || bytes[0] !== 0x00 || bytes[1] !== 0x61 || bytes[2] !== 0x73 || bytes[3] !== 0x6d) {
      return { valid: false, kind: 'invalid', version: 0 }
    }
    const version = bytes[4] | (bytes[5] << 8)
    const layer = bytes[6] | (bytes[7] << 8)
    if (layer === 0x0001 || version >= 0x0d) {
      return { valid: true, kind: 'component', version }
    }
    return { valid: true, kind: 'core-module', version }
  } catch {
    return { valid: false, kind: 'invalid', version: 0 }
  }
}

export function useBuildForm() {
  const file = ref<File | null>(null)
  const headerProbe = ref<WasmHeaderProbe | null>(null)
  const executionModel = ref<ExecutionModel>('CORE_WASM')
  const invocationProtocol = ref<InvocationProtocol>('WASMLINE_SERVICE')
  const exportName = ref('')
  const generations = ref('current')
  const targets = ref(['pulley64', 'x86_64-linux'])
  const backends = ref<ArtifactBackend[]>(['CRANELIFT', 'PULLEY'])
  const autoDownload = ref(true)
  const publishRawWasm = ref(true)
  const forceRebuild = ref(false)
  const maxParallel = ref(2)
  const validationError = ref('')
  const defaults = useAsyncTask((signal) => api.settings.get(signal))
  const submission = useAsyncTask((signal, selected: File, request: BuildRequest) => api.builds.create(selected, request, signal))
  const batchSubmission = useAsyncTask((signal, files: File[], request: BuildRequest) => api.builds.createBatch(files, request, signal))
  const protocolOptions = computed(() => protocolsFor(executionModel.value))
  let dirty = false
  let applyingDefaults = false

  watch(
    [file, executionModel, invocationProtocol, exportName, generations, targets, backends, autoDownload, publishRawWasm, forceRebuild, maxParallel],
    () => { if (!applyingDefaults) dirty = true },
    { flush: 'sync' },
  )
  watch(file, async (next) => {
    if (!next) { headerProbe.value = null; return }
    const probe = await probeWasmHeader(next)
    headerProbe.value = probe
    if (probe.valid) {
      executionModel.value = probe.kind === 'component' ? 'COMPONENT_MODEL' : 'CORE_WASM'
    }
  })
  watch(executionModel, () => {
    if (!protocolOptions.value.includes(invocationProtocol.value)) invocationProtocol.value = protocolOptions.value[0]
  })

  function setModel(value: string | number) {
    if (value === 'CORE_WASM' || value === 'COMPONENT_MODEL') executionModel.value = value
  }
  function setProtocol(value: string | number) {
    if (protocolOptions.value.includes(value as InvocationProtocol)) invocationProtocol.value = value as InvocationProtocol
  }

  function applyConfig(cfg: StoredBuildRequest & { generationsText?: string }) {
    applyingDefaults = true
    if (cfg.executionModel === 'CORE_WASM' || cfg.executionModel === 'COMPONENT_MODEL') {
      executionModel.value = cfg.executionModel
    }
    if (cfg.invocationProtocol && protocolsFor(executionModel.value).includes(cfg.invocationProtocol)) {
      invocationProtocol.value = cfg.invocationProtocol
    }
    if (typeof cfg.exportName === 'string') exportName.value = cfg.exportName
    if (cfg.generationsText) generations.value = cfg.generationsText
    else if (Array.isArray(cfg.generations) && cfg.generations.length) generations.value = cfg.generations.join(', ')
    if (Array.isArray(cfg.targets) && cfg.targets.length) targets.value = [...cfg.targets]
    if (Array.isArray(cfg.backends) && cfg.backends.length) {
      backends.value = cfg.backends.filter((b): b is ArtifactBackend => b === 'CRANELIFT' || b === 'PULLEY')
    }
    if (typeof cfg.autoDownload === 'boolean') autoDownload.value = cfg.autoDownload
    if (typeof cfg.publishRawWasm === 'boolean') publishRawWasm.value = cfg.publishRawWasm
    if (typeof cfg.maxParallel === 'number' && cfg.maxParallel >= 1 && cfg.maxParallel <= 16) {
      maxParallel.value = cfg.maxParallel
    }
    applyingDefaults = false
    dirty = true
  }

  function buildRequestPayload(): BuildRequest {
    return createBuildRequest({
      executionModel: executionModel.value,
      invocationProtocol: invocationProtocol.value,
      exportName: exportName.value,
      generations: generations.value,
      targets: targets.value,
      backends: backends.value,
      autoDownload: autoDownload.value,
      publishRawWasm: publishRawWasm.value,
      forceRebuild: forceRebuild.value,
      maxParallel: maxParallel.value,
    })
  }

  async function submit() {
    if (submission.pending.value) return { ok: false as const }
    validationError.value = ''
    if (!file.value) { validationError.value = t('请先选择 .wasm 文件', 'Select a .wasm file first'); return { ok: false as const } }
    try {
      return await submission.run(file.value, buildRequestPayload())
    } catch (cause) { validationError.value = errorMessage(cause); return { ok: false as const } }
  }

  async function submitBatch(files: File[]) {
    if (batchSubmission.pending.value) return { ok: false as const }
    validationError.value = ''
    if (!files.length) { validationError.value = t('请至少选择一个 .wasm 文件', 'Select at least one .wasm file'); return { ok: false as const } }
    try {
      return await batchSubmission.run(files, buildRequestPayload())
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
    file, headerProbe, executionModel, invocationProtocol, exportName, generations, targets, backends,
    autoDownload, publishRawWasm, forceRebuild, maxParallel, protocolOptions,
    setModel, setProtocol, applyConfig, buildRequestPayload, submit, submitBatch, defaults,
    submitting: computed(() => submission.pending.value || batchSubmission.pending.value),
    error: computed(() => validationError.value || submission.error.value || batchSubmission.error.value),
  }
}
