import { deleteJson, downloadBlob, getJson, postJson, putJson, uploadForm } from './client'
import type {
  AnalysisReport, ApplyUpdateResult, Artifact, BuildJob, BuildRequest, CatalogResponse, ChangelogHistoryResponse,
  CleanupResult, CleanupTarget, CompilerAsset, CompilerDownloadProgress, CompilerList, DaemonControlRequest,
  DaemonControlResult, GitHubResult, HealthInfo, ManifestInspection, ManifestInspectResponse, ManifestPackage,
  MatrixEntry, ServiceConfigUpdateRequest, ServiceConfigUpdateResult, ServiceOverview, ServiceRestartResult,
  ServiceStatus, SettingsResponse, SignedManifest, SignManifestRequest, StorageOverview, UiPreferences,
  UpdateCheckResult, UpdateTaskProgress,
} from './types'

const segment = encodeURIComponent
function query(path: string, values: Record<string, string | undefined>): string {
  const params = new URLSearchParams()
  for (const [key, value] of Object.entries(values)) if (value) params.set(key, value)
  return params.size ? `${path}?${params}` : path
}
function fileForm(file: File): FormData {
  const form = new FormData()
  form.append('file', file)
  return form
}

export const api = {
  status: (signal?: AbortSignal) => getJson<ServiceStatus>('/api/status', { signal }),
  catalog: (signal?: AbortSignal) => getJson<CatalogResponse>('/api/catalog', { signal }),
  matrix: (filters: Record<string, string>, signal?: AbortSignal) =>
    getJson<{ matrix: MatrixEntry[] }>(query('/api/matrix', filters), { signal }),
  builds: {
    list: (signal?: AbortSignal) => getJson<{ jobs: BuildJob[] }>('/api/builds', { signal }),
    get: (id: string, signal?: AbortSignal) => getJson<BuildJob>(`/api/builds/${segment(id)}`, { signal }),
    create: (file: File, request: BuildRequest, signal?: AbortSignal) => {
      const form = fileForm(file)
      form.append('request', JSON.stringify(request))
      return uploadForm<BuildJob>('/api/builds', form, 'POST', { signal })
    },
    cancel: (id: string, signal?: AbortSignal) => postJson(`/api/builds/${segment(id)}/cancel`, undefined, { signal }),
    retry: (id: string, signal?: AbortSignal) => postJson<BuildJob>(`/api/builds/${segment(id)}/retry`, undefined, { signal }),
  },
  artifacts: {
    list: (signal?: AbortSignal) => getJson<{ artifacts: Artifact[] }>('/api/artifacts', { signal }),
    remove: (sha: string, signal?: AbortSignal) => deleteJson(`/api/artifacts/${segment(sha)}`, { signal }),
    download: (sha: string, signal?: AbortSignal) => downloadBlob(`/api/artifacts/${segment(sha)}/download`, { signal }),
    analyze: (sha: string, signal?: AbortSignal) => postJson<AnalysisReport>(`/api/analyze/artifact/${segment(sha)}`, undefined, { signal }),
  },
  analysis: {
    get: (sha: string, signal?: AbortSignal) => getJson<AnalysisReport>(`/api/analysis/${segment(sha)}`, { signal }),
    upload: (file: File, signal?: AbortSignal) => uploadForm<AnalysisReport>('/api/analyze/wasm', fileForm(file), 'POST', { signal }),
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
    inspectFile: (file: File, signal?: AbortSignal) => uploadForm<ManifestInspection>('/api/wlm/inspect', fileForm(file), 'POST', { signal }),
    inspectUrl: (url: string, signal?: AbortSignal) => {
      const form = new FormData()
      form.append('url', url)
      return uploadForm<ManifestInspectResponse>('/api/wlm/inspect', form, 'POST', { signal })
    },
    sign: (request: SignManifestRequest, signal?: AbortSignal) => postJson<SignedManifest>('/api/wlm/sign', request, { signal }),
    list: (signal?: AbortSignal) => getJson<{ packages: ManifestPackage[] }>('/api/wlm/packages', { signal }),
    download: (sha: string, signal?: AbortSignal) => downloadBlob(`/api/wlm/packages/${segment(sha)}/download`, { signal }),
  },
  github: (url: string, signal?: AbortSignal) => postJson<GitHubResult>('/api/github/resolve', { url }, { signal }),
  settings: {
    get: (signal?: AbortSignal) => getJson<SettingsResponse>('/api/settings', { signal }),
    save: (preferences: UiPreferences, signal?: AbortSignal) => putJson('/api/settings', preferences, { signal }),
  },
  service: {
    get: (signal?: AbortSignal) => getJson<ServiceOverview>('/api/service', { signal }),
    updateConfig: (payload: ServiceConfigUpdateRequest, signal?: AbortSignal) =>
      putJson<ServiceConfigUpdateResult>('/api/service/config', payload, { signal }),
    restart: (signal?: AbortSignal) => postJson<ServiceRestartResult>('/api/service/restart', {}, { signal }),
    daemon: (payload: DaemonControlRequest, signal?: AbortSignal) =>
      postJson<DaemonControlResult>('/api/service/daemon', payload, { signal }),
  },
  maintenance: {
    storage: (signal?: AbortSignal) => getJson<StorageOverview>('/api/maintenance/storage', { signal }),
    cleanup: (targets: CleanupTarget[], signal?: AbortSignal) => postJson<CleanupResult>('/api/maintenance/cleanup', { targets }, { signal }),
  },
  health: (signal?: AbortSignal) => getJson<HealthInfo>('/api/health', { signal }),
  changelog: (signal?: AbortSignal) => getJson<ChangelogHistoryResponse>('/api/changelog', { signal }),
  update: {
    check: (mirror?: string, signal?: AbortSignal) => getJson<UpdateCheckResult>(query('/api/update/check', { mirror }), { signal }),
    apply: (payload: { mirror?: string; force?: boolean; installToUser?: boolean }, signal?: AbortSignal) => postJson<ApplyUpdateResult>('/api/update/apply', payload, { signal }),
    start: (payload: { mirror?: string; force?: boolean; installToUser?: boolean }, signal?: AbortSignal) =>
      postJson<{ ok: boolean; task: UpdateTaskProgress }>('/api/update/start', payload, { signal }),
    progress: (signal?: AbortSignal) => getJson<UpdateTaskProgress>('/api/update/progress', { signal }),
    cancel: (signal?: AbortSignal) => postJson<{ ok: boolean; task: UpdateTaskProgress }>('/api/update/cancel', {}, { signal }),
  },
}
