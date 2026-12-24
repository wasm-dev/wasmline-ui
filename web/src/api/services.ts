import { deleteJson, downloadBlob, getJson, postJson, putJson, uploadForm } from './client'
import type {
  AnalysisReport, AnalysisSummary, ApplyUpdateResult, Artifact, ArtifactDetail, AuditEntry,
  BuildDiffReport, BuildJob, BuildPreset, BuildRequest, CatalogResponse, ChangelogHistoryResponse,
  CleanupResult, CleanupTarget, CompilerAsset, CompilerDownloadProgress, CompilerList,
  DaemonControlRequest, DaemonControlResult, FunctionDisassembly, GeneratedKeyPair, GitHubResult,
  HealthInfo, ManifestDiffReport, ManifestInspection, ManifestInspectResponse, ManifestPackage,
  ManifestPreviewResult, MatrixEntry, ModuleDisassembly, ServerMetrics, ServiceConfigUpdateRequest,
  ServiceConfigUpdateResult, ServiceLogsResponse, ServiceOverview, ServiceRestartResult,
  ServiceStatus, SettingsResponse, SignedManifest, SignManifestRequest, StorageOverview,
  TrustedKeyEntry, UiPreferences, UpdateCheckResult, UpdateTaskProgress, WasmDiffReport,
  WebhookConfig, WebhookDelivery,
} from './types'

const segment = encodeURIComponent
function query(path: string, values: Record<string, string | number | undefined>): string {
  const params = new URLSearchParams()
  for (const [key, value] of Object.entries(values)) {
    if (value !== undefined && value !== '') params.set(key, String(value))
  }
  return params.size ? `${path}?${params}` : path
}
function fileForm(file: File): FormData {
  const form = new FormData()
  form.append('file', file)
  return form
}

export const api = {
  status: (signal?: AbortSignal) => getJson<ServiceStatus>('/api/status', { signal }),
  metrics: (signal?: AbortSignal) => getJson<ServerMetrics>('/api/metrics', { signal }),
  catalog: (signal?: AbortSignal) => getJson<CatalogResponse>('/api/catalog', { signal }),
  validateCatalog: (signal?: AbortSignal) =>
    postJson<{ ok: boolean; errors: string[] }>('/api/catalog/validate', undefined, { signal }),
  matrix: (filters: Record<string, string>, signal?: AbortSignal) =>
    getJson<{ matrix: MatrixEntry[] }>(query('/api/matrix', filters), { signal }),
  matrixExport: (format: 'json' | 'csv' | 'markdown', signal?: AbortSignal) =>
    downloadBlob(query('/api/matrix/export', { format }), { signal }),
  builds: {
    list: (signal?: AbortSignal, filters?: { status?: string; q?: string; limit?: number; offset?: number }) =>
      getJson<{ jobs: BuildJob[] }>(filters ? query('/api/builds', filters) : '/api/builds', { signal }),
    get: (id: string, signal?: AbortSignal) => getJson<BuildJob>(`/api/builds/${segment(id)}`, { signal }),
    create: (file: File, request: BuildRequest, signal?: AbortSignal) => {
      const form = fileForm(file)
      form.append('request', JSON.stringify(request))
      return uploadForm<BuildJob>('/api/builds', form, 'POST', { signal })
    },
    createBatch: (files: File[], request: BuildRequest, signal?: AbortSignal) => {
      const form = new FormData()
      for (const f of files) form.append('files', f)
      form.append('request', JSON.stringify(request))
      return uploadForm<{ batchId: string; jobs: BuildJob[] }>('/api/builds/batch', form, 'POST', { signal })
    },
    cancel: (id: string, signal?: AbortSignal) => postJson(`/api/builds/${segment(id)}/cancel`, undefined, { signal }),
    retry: (id: string, signal?: AbortSignal) => postJson<BuildJob>(`/api/builds/${segment(id)}/retry`, undefined, { signal }),
    remove: (id: string, signal?: AbortSignal) => deleteJson<{ ok: boolean }>(`/api/builds/${segment(id)}`, { signal }),
    bundle: (id: string, layout: 'standard' | 'readable' = 'standard', signal?: AbortSignal) =>
      downloadBlob(query(`/api/builds/${segment(id)}/bundle`, layout === 'readable' ? { layout } : {}), { signal }),
  },
  presets: {
    list: (signal?: AbortSignal) => getJson<{ presets: BuildPreset[] }>('/api/presets', { signal }),
    create: (payload: { name: string; description?: string; config: Record<string, unknown> }, signal?: AbortSignal) =>
      postJson<BuildPreset>('/api/presets', payload, { signal }),
    update: (id: string, payload: { name: string; description?: string; config: Record<string, unknown> }, signal?: AbortSignal) =>
      putJson<BuildPreset>(`/api/presets/${segment(id)}`, payload, { signal }),
    remove: (id: string, signal?: AbortSignal) => deleteJson<{ ok: boolean }>(`/api/presets/${segment(id)}`, { signal }),
  },
  artifacts: {
    list: (signal?: AbortSignal) => getJson<{ artifacts: Artifact[] }>('/api/artifacts', { signal }),
    get: (sha: string, signal?: AbortSignal) => getJson<ArtifactDetail>(`/api/artifacts/${segment(sha)}`, { signal }),
    remove: (sha: string, signal?: AbortSignal) => deleteJson(`/api/artifacts/${segment(sha)}`, { signal }),
    download: (sha: string, signal?: AbortSignal) => downloadBlob(`/api/artifacts/${segment(sha)}/download`, { signal }),
    analyze: (sha: string, signal?: AbortSignal) => postJson<AnalysisReport>(`/api/analyze/artifact/${segment(sha)}`, undefined, { signal }),
  },
  analysis: {
    list: (signal?: AbortSignal) => getJson<{ analyses: AnalysisSummary[] }>('/api/analyses', { signal }),
    get: (sha: string, signal?: AbortSignal) => getJson<AnalysisReport>(`/api/analysis/${segment(sha)}`, { signal }),
    upload: (file: File, signal?: AbortSignal) => uploadForm<AnalysisReport>('/api/analyze/wasm', fileForm(file), 'POST', { signal }),
    disasm: (sha: string, index: number, signal?: AbortSignal) =>
      getJson<FunctionDisassembly>(`/api/analysis/${segment(sha)}/functions/${index}/disasm`, { signal }),
    disasmAll: (
      sha: string,
      opts?: { offset?: number; limit?: number; maxOpsPerFn?: number; maxTotalOps?: number },
      signal?: AbortSignal,
    ) =>
      getJson<ModuleDisassembly>(
        query(`/api/analysis/${segment(sha)}/disasm`, {
          offset: opts?.offset,
          limit: opts?.limit,
          maxOpsPerFn: opts?.maxOpsPerFn,
          maxTotalOps: opts?.maxTotalOps,
        }),
        { signal },
      ),
    disasmExport: (sha: string, signal?: AbortSignal) =>
      downloadBlob(`/api/analysis/${segment(sha)}/disasm/export`, { signal }),
  },
  diff: {
    wasmBySha: (leftSha256: string, rightSha256: string, signal?: AbortSignal) =>
      postJson<WasmDiffReport>('/api/diff/wasm', { leftSha256, rightSha256 }, { signal }),
    wasmUpload: (left: File, right: File, signal?: AbortSignal) => {
      const form = new FormData()
      form.append('left', left)
      form.append('right', right)
      return uploadForm<WasmDiffReport>('/api/diff/wasm/upload', form, 'POST', { signal })
    },
    builds: (leftJobId: string, rightJobId: string, signal?: AbortSignal) =>
      postJson<BuildDiffReport>('/api/diff/builds', { leftJobId, rightJobId }, { signal }),
    manifestsBySha: (leftSha256: string, rightSha256: string, signal?: AbortSignal) =>
      postJson<ManifestDiffReport>('/api/diff/manifests', { leftSha256, rightSha256 }, { signal }),
    manifestsUpload: (left: File, right: File, signal?: AbortSignal) => {
      const form = new FormData()
      form.append('left', left)
      form.append('right', right)
      return uploadForm<ManifestDiffReport>('/api/diff/manifests/upload', form, 'POST', { signal })
    },
  },
  compilers: {
    list: (signal?: AbortSignal) => getJson<CompilerList>('/api/compilers', { signal }),
    downloads: (signal?: AbortSignal) => getJson<{ downloads: CompilerDownloadProgress[] }>('/api/compilers/downloads', { signal }),
    install: (asset: Pick<CompilerAsset, 'profileId' | 'buildHost'>, signal?: AbortSignal) => postJson(
      query(`/api/compilers/${segment(asset.profileId)}/install`, { buildHost: asset.buildHost }), undefined, { signal },
    ),
    cancel: (asset: Pick<CompilerAsset, 'profileId' | 'buildHost'>, signal?: AbortSignal) => postJson<{ ok: boolean; cancelled: boolean }>(
      query(`/api/compilers/${segment(asset.profileId)}/cancel`, { buildHost: asset.buildHost }), undefined, { signal },
    ),
    remove: (asset: Pick<CompilerAsset, 'profileId' | 'buildHost'>, signal?: AbortSignal) => deleteJson(
      query(`/api/compilers/${segment(asset.profileId)}`, { buildHost: asset.buildHost }), { signal },
    ),
  },
  manifests: {
    inspectFile: (file: File, signal?: AbortSignal, trustedPublicKeys?: string[]) => {
      const form = fileForm(file)
      if (trustedPublicKeys?.length) form.append('trustedPublicKeys', JSON.stringify(trustedPublicKeys))
      return uploadForm<ManifestInspection>('/api/wlm/inspect', form, 'POST', { signal })
    },
    inspectUrl: (url: string, signal?: AbortSignal) => {
      const form = new FormData()
      form.append('url', url)
      return uploadForm<ManifestInspectResponse>('/api/wlm/inspect', form, 'POST', { signal })
    },
    preview: (request: SignManifestRequest, signal?: AbortSignal) =>
      postJson<ManifestPreviewResult>('/api/wlm/preview', request, { signal }),
    sign: (request: SignManifestRequest, signal?: AbortSignal) => postJson<SignedManifest>('/api/wlm/sign', request, { signal }),
    list: (signal?: AbortSignal) => getJson<{ packages: ManifestPackage[] }>('/api/wlm/packages', { signal }),
    download: (sha: string, signal?: AbortSignal) => downloadBlob(`/api/wlm/packages/${segment(sha)}/download`, { signal }),
    bundle: (sha: string, signal?: AbortSignal) => downloadBlob(`/api/wlm/packages/${segment(sha)}/bundle`, { signal }),
    remove: (sha: string, signal?: AbortSignal) => deleteJson<{ ok: boolean }>(`/api/wlm/packages/${segment(sha)}`, { signal }),
  },
  keys: {
    list: (signal?: AbortSignal) => getJson<{ signingConfigured: boolean; keys: TrustedKeyEntry[] }>('/api/keys/trusted', { signal }),
    add: (payload: { publicKeyHex: string; keyId?: string; label?: string }, signal?: AbortSignal) =>
      postJson<TrustedKeyEntry>('/api/keys/trusted', payload, { signal }),
    remove: (publicKeyHex: string, signal?: AbortSignal) =>
      deleteJson<{ ok: boolean }>(`/api/keys/trusted/${segment(publicKeyHex)}`, { signal }),
    generate: (payload?: { label?: string; keyId?: string; trustPublicKey?: boolean }, signal?: AbortSignal) =>
      postJson<GeneratedKeyPair>('/api/keys/generate', payload || {}, { signal }),
  },
  webhooks: {
    list: (signal?: AbortSignal) => getJson<{ webhooks: WebhookConfig[] }>('/api/webhooks', { signal }),
    create: (payload: { name: string; url: string; secret?: string; events: string[]; enabled?: boolean }, signal?: AbortSignal) =>
      postJson<WebhookConfig>('/api/webhooks', payload, { signal }),
    update: (id: string, payload: { name: string; url: string; secret?: string; events: string[]; enabled?: boolean }, signal?: AbortSignal) =>
      putJson<WebhookConfig>(`/api/webhooks/${segment(id)}`, payload, { signal }),
    remove: (id: string, signal?: AbortSignal) => deleteJson<{ ok: boolean }>(`/api/webhooks/${segment(id)}`, { signal }),
    test: (id: string, signal?: AbortSignal) =>
      postJson<{ ok: boolean; statusCode?: number | null; error?: string | null; durationMs: number }>(`/api/webhooks/${segment(id)}/test`, {}, { signal }),
    deliveries: (id: string, signal?: AbortSignal) =>
      getJson<{ deliveries: WebhookDelivery[] }>(`/api/webhooks/${segment(id)}/deliveries`, { signal }),
  },
  audit: {
    list: (filters?: { action?: string; resourceType?: string; limit?: number }, signal?: AbortSignal) =>
      getJson<{ entries: AuditEntry[] }>(filters ? query('/api/audit', filters) : '/api/audit', { signal }),
  },
  github: (url: string, signal?: AbortSignal) => postJson<GitHubResult>('/api/github/resolve', { url }, { signal }),
  settings: {
    get: (signal?: AbortSignal) => getJson<SettingsResponse>('/api/settings', { signal }),
    save: (preferences: UiPreferences, signal?: AbortSignal) => putJson('/api/settings', preferences, { signal }),
  },
  service: {
    get: (signal?: AbortSignal) => getJson<ServiceOverview>('/api/service', { signal }),
    logs: (lines = 150, signal?: AbortSignal) =>
      getJson<ServiceLogsResponse>(query('/api/service/logs', { lines }), { signal }),
    updateConfig: (payload: ServiceConfigUpdateRequest, signal?: AbortSignal) =>
      putJson<ServiceConfigUpdateResult>('/api/service/config', payload, { signal }),
    restart: (signal?: AbortSignal) => postJson<ServiceRestartResult>('/api/service/restart', {}, { signal }),
    daemon: (payload: DaemonControlRequest, signal?: AbortSignal) =>
      postJson<DaemonControlResult>('/api/service/daemon', payload, { signal }),
  },
  maintenance: {
    storage: (signal?: AbortSignal) => getJson<StorageOverview>('/api/maintenance/storage', { signal }),
    cleanup: (targets: CleanupTarget[], signal?: AbortSignal) => postJson<CleanupResult>('/api/maintenance/cleanup', { targets }, { signal }),
    backup: (signal?: AbortSignal) => getJson<Record<string, unknown>>('/api/maintenance/backup', { signal }),
    restore: (payload: Record<string, unknown>, signal?: AbortSignal) =>
      postJson<{ ok: boolean; restoredSettings: boolean; restoredPresets: number; restoredKeys: number }>('/api/maintenance/restore', payload, { signal }),
  },
  health: (signal?: AbortSignal) => getJson<HealthInfo>('/api/health', { signal }),
  changelog: (signal?: AbortSignal) => getJson<ChangelogHistoryResponse>('/api/changelog', { signal }),
  update: {
    check: (mirror?: string, force?: boolean, signal?: AbortSignal) =>
      getJson<UpdateCheckResult>(query('/api/update/check', { mirror, force: force ? 'true' : undefined }), { signal }),
    apply: (payload: { mirror?: string; force?: boolean; installToUser?: boolean }, signal?: AbortSignal) => postJson<ApplyUpdateResult>('/api/update/apply', payload, { signal }),
    start: (payload: { mirror?: string; force?: boolean; installToUser?: boolean }, signal?: AbortSignal) =>
      postJson<{ ok: boolean; task: UpdateTaskProgress }>('/api/update/start', payload, { signal }),
    progress: (signal?: AbortSignal) => getJson<UpdateTaskProgress>('/api/update/progress', { signal }),
    cancel: (signal?: AbortSignal) => postJson<{ ok: boolean; task: UpdateTaskProgress }>('/api/update/cancel', {}, { signal }),
  },
}
