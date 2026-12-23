import { defineStore } from 'pinia'
import { ref, shallowRef } from 'vue'
import type { ManifestInspection, StoredBuildRequest } from '../api/types'

/**
 * In-memory handoff store for cross-view power-user workflows:
 * - Global drag-and-drop (.wasm -> Build or Analyze, .wlm -> Inspect)
 * - Build Detail "Clone config" -> Build Center pre-filled form
 * - Compatibility Matrix heatmap cell click -> Build Center target or Artifact Store filter
 * - Build Detail "Inspect signed manifest" -> wlm Inspector report
 */
export const useHandoffStore = defineStore('handoff', () => {
  const buildFile = shallowRef<File | null>(null)
  const wasmFile = shallowRef<File | null>(null)
  const wlmFile = shallowRef<File | null>(null)
  const wlmReport = shallowRef<{ report: ManifestInspection; label: string } | null>(null)
  const buildConfig = ref<StoredBuildRequest | null>(null)
  const artifactFilters = ref<{ target?: string; backend?: string; format?: string } | null>(null)

  function consumeBuildFile(): File | null {
    const f = buildFile.value
    buildFile.value = null
    return f
  }
  function consumeWasmFile(): File | null {
    const f = wasmFile.value
    wasmFile.value = null
    return f
  }
  function consumeWlmFile(): File | null {
    const f = wlmFile.value
    wlmFile.value = null
    return f
  }
  function consumeWlmReport() {
    const r = wlmReport.value
    wlmReport.value = null
    return r
  }
  function consumeBuildConfig(): StoredBuildRequest | null {
    const c = buildConfig.value
    buildConfig.value = null
    return c
  }
  function consumeArtifactFilters() {
    const f = artifactFilters.value
    artifactFilters.value = null
    return f
  }

  return {
    buildFile,
    wasmFile,
    wlmFile,
    wlmReport,
    buildConfig,
    artifactFilters,
    consumeBuildFile,
    consumeWasmFile,
    consumeWlmFile,
    consumeWlmReport,
    consumeBuildConfig,
    consumeArtifactFilters,
  }
})
