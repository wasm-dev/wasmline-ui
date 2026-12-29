import type {
  AnalysisReport, AnalysisSummary, AotProfile, Artifact, BuildJob, BuildPreset,
  BuildRecord, CatalogResponse, ChangelogHistoryResponse, CompilerAsset, CompilerList, FunctionDisassembly,
  HealthInfo, ManifestPackage, MatrixEntry, ModuleDisassembly, ServerMetrics, ServiceLogsResponse,
  ServiceOverview, ServiceStatus, SettingsResponse, StorageOverview, TrustedKeyEntry, UpdateCheckResult,
  UpdateTaskProgress, WasmAnalysis,
} from './types'
import { t } from '../i18n'

const APP_VERSION = typeof __APP_VERSION__ !== 'undefined' ? __APP_VERSION__ : '0.0.0'
const repeatHash = (seed: string) => seed.repeat(8).slice(0, 64)

const DEMO_INPUT_SHA = repeatHash('d1e2f3a4')
const DEMO_CWASM_SHA = repeatHash('c1a2b3c4')
const DEMO_PWASM_SHA = repeatHash('e5f6a7b8')
const DEMO_RAW_SHA = repeatHash('9a8b7c6d')
const DEMO_FAILED_SHA = repeatHash('f1e2d3c4')
const DEMO_PACKAGE_SHA = repeatHash('b7c8d9e0')

const CRANELIFT_PROFILE: AotProfile = {
  id: 'sha256:18f5da949af7c22ac2291a80b1a5480872bcc35094cf6728aa40d67e91bffe66',
  artifactBackend: 'CRANELIFT',
  wasmtimeVersion: '50.0.1',
  wasmtimeDistributionVersion: '50.0.1.1',
  wasmtimeSourceRevision: '7d3ff703570ad0b434d3a446d99dbd092fd137d0',
  compileProfileSchemaVersion: 1,
  introducedInWasmlineVersion: '1.0.0-beta1',
  known: true,
}

const PULLEY_PROFILE: AotProfile = {
  id: 'sha256:ac41aed97d6a1b15d2ccbc63670e06f888c6af100b3cad1ad55db4951e6ee08b',
  artifactBackend: 'PULLEY',
  wasmtimeVersion: '50.0.1',
  wasmtimeDistributionVersion: '50.0.1.1',
  wasmtimeSourceRevision: '7d3ff703570ad0b434d3a446d99dbd092fd137d0',
  compileProfileSchemaVersion: 1,
  introducedInWasmlineVersion: '1.0.0-beta1',
  known: true,
}

interface CompilerSeed {
  buildHost: string
  archiveName: string
  archiveSize: number
  archiveFormat: string
  archiveSha256: string
  executableSha256: string
}

const COMPILER_SEEDS: CompilerSeed[] = [
  {
    buildHost: 'x86_64-windows',
    archiveName: 'wasmtime-v50.0.1.1-x86_64-windows.zip',
    archiveSize: 20183057,
    archiveFormat: 'ZIP',
    archiveSha256: '032c8135050f6b44cc23852b49b6871c73fc1e9a66d473bb46fe3577b37a4a92',
    executableSha256: '123aba5fa2b14e3bb3cdf061afc1d62a0d253a91fc65136c1c936fdc2116fb74',
  },
  {
    buildHost: 'aarch64-linux',
    archiveName: 'wasmtime-v50.0.1.1-aarch64-linux.tar.gz',
    archiveSize: 17118428,
    archiveFormat: 'TAR_GZ',
    archiveSha256: '2a973f8ab064e68395791918331e345b6104dbe1b95c292b6efaba10bee63bcf',
    executableSha256: 'a193d4b8f916d85e2d29ddb9dcb413de0fb2f5e19254178d174295d4cab9a186',
  },
  {
    buildHost: 'x86_64-linux',
    archiveName: 'wasmtime-v50.0.1.1-x86_64-linux.tar.gz',
    archiveSize: 15807457,
    archiveFormat: 'TAR_GZ',
    archiveSha256: '2f6d2a592516886c993f8f3e7863457ebbd1d084dc7700d5bc57706d65d32ace',
    executableSha256: '537ec3198501b2d92ab25398dfd75f179db7516de1ade7f1c541f53473e1c0d4',
  },
  {
    buildHost: 'aarch64-macos',
    archiveName: 'wasmtime-v50.0.1.1-aarch64-macos.tar.gz',
    archiveSize: 13720519,
    archiveFormat: 'TAR_GZ',
    archiveSha256: '39a8475869f9a37bf61494e7aa3eba8df145aa08badfa7c7db68cf6ce7a8ee9c',
    executableSha256: '338a942ec9b15b0c1e0f2e5f460b4ba3d887fb0b40a585a240b6c46219da8366',
  },
  {
    buildHost: 'x86_64-macos',
    archiveName: 'wasmtime-v50.0.1.1-x86_64-macos.tar.gz',
    archiveSize: 14865996,
    archiveFormat: 'TAR_GZ',
    archiveSha256: '904742ec8d27b4e379d37c5d87029c7cd6e5c9fd95b9cc7a9ab9d99b6ae7bdad',
    executableSha256: 'd0afe647b23bdfe2b582088c881ed811d2e344b153f3806b17dba63a4a146b6b',
  },
]

function assetsFor(profile: AotProfile): CompilerAsset[] {
  return COMPILER_SEEDS.map((seed) => ({
    profileId: profile.id,
    buildHost: seed.buildHost,
    distribution: 'FULL',
    archiveFormat: seed.archiveFormat,
    archiveName: seed.archiveName,
    downloadUrl: `https://github.com/wasm-dev/wasmtime/releases/download/v50.0.1.1/${seed.archiveName}`,
    archiveSha256: seed.archiveSha256,
    archiveSize: seed.archiveSize,
    executableSha256: seed.executableSha256,
    profile,
    installed: seed.buildHost === 'x86_64-linux',
  }))
}

const CATALOG_RESPONSE: CatalogResponse = {
  catalog: {
    currentWasmlineVersion: '1.0.0-beta3',
    minimumSupportedWasmlineVersion: '1.0.0-beta1',
    ranges: [{
      aotGeneration: 1,
      fromWasmlineVersion: '1.0.0-beta1',
      wasmtimeDistributionVersion: '50.0.1.1',
      changedBackends: ['CRANELIFT', 'PULLEY'],
      profileIdsByBackend: { CRANELIFT: CRANELIFT_PROFILE.id, PULLEY: PULLEY_PROFILE.id },
    }],
  },
  lock: {
    profiles: [CRANELIFT_PROFILE, PULLEY_PROFILE],
    compilerAssets: [...assetsFor(CRANELIFT_PROFILE), ...assetsFor(PULLEY_PROFILE)],
  },
  matrix: [
    { generation: 1, backendEpoch: 1, fromWasmlineVersion: '1.0.0-beta1', profile: CRANELIFT_PROFILE, compilerAssets: assetsFor(CRANELIFT_PROFILE) },
    { generation: 1, backendEpoch: 1, fromWasmlineVersion: '1.0.0-beta1', profile: PULLEY_PROFILE, compilerAssets: assetsFor(PULLEY_PROFILE) },
  ] satisfies MatrixEntry[],
  validation: { ok: true, error: null },
}

const DEMO_ARTIFACTS: Artifact[] = [
  { sha256: DEMO_CWASM_SHA, format: 'CWASM', sizeBytes: 48213, backend: 'CRANELIFT', normalizedTarget: 'x86_64-unknown-linux-gnu', profileId: CRANELIFT_PROFILE.id, sourceJob: 'demo-job-0001', createdAt: '2026-12-20T08:15:42Z' },
  { sha256: DEMO_PWASM_SHA, format: 'PWASM', sizeBytes: 30122, backend: 'PULLEY', normalizedTarget: 'pulley64', profileId: PULLEY_PROFILE.id, sourceJob: 'demo-job-0001', createdAt: '2026-12-20T08:15:42Z' },
  { sha256: DEMO_RAW_SHA, format: 'RAW_WASM', sizeBytes: 48213, backend: null, normalizedTarget: null, profileId: null, sourceJob: 'demo-job-0001', createdAt: '2026-12-20T08:15:42Z' },
]

const X86_LINUX_ASSET = COMPILER_SEEDS.find((asset) => asset.buildHost === 'x86_64-linux')!

const DEMO_BUILD_RECORD: BuildRecord = {
  schemaVersion: 1,
  runtimeContract: { executionModel: 'CORE_WASM', invocationProtocol: 'WASMLINE_SERVICE', exportName: '' },
  selectedAotGenerations: [1],
  requestedTargets: ['pulley64', 'x86_64-linux'],
  compileOptions: { schemaVersion: 1, collector: 'drc', gc: true, componentModel: true, optLevel: 0 },
  compiledOutputs: [
    { format: 'CWASM', normalizedTarget: 'x86_64-unknown-linux-gnu', artifactBackend: 'CRANELIFT', aotCompatibilityProfileId: CRANELIFT_PROFILE.id, sha256: DEMO_CWASM_SHA, sizeBytes: 48213 },
    { format: 'PWASM', normalizedTarget: 'pulley64', artifactBackend: 'PULLEY', aotCompatibilityProfileId: PULLEY_PROFILE.id, sha256: DEMO_PWASM_SHA, sizeBytes: 30122 },
  ],
  resolvedProfiles: [CRANELIFT_PROFILE, PULLEY_PROFILE],
  compilerProvenance: [
    { profileId: CRANELIFT_PROFILE.id, buildHost: 'x86_64-linux', wasmtimeVersion: '50.0.1', compilerArchiveSha256: X86_LINUX_ASSET.archiveSha256, compilerExecutableSha256: X86_LINUX_ASSET.executableSha256 },
    { profileId: PULLEY_PROFILE.id, buildHost: 'x86_64-linux', wasmtimeVersion: '50.0.1', compilerArchiveSha256: X86_LINUX_ASSET.archiveSha256, compilerExecutableSha256: X86_LINUX_ASSET.executableSha256 },
  ],
}

const DEMO_JOBS: BuildJob[] = [
  {
    id: 'demo-job-0001',
    status: 'succeeded',
    inputName: 'hello-plugin.wasm',
    inputSize: 48213,
    inputSha256: DEMO_INPUT_SHA,
    createdAt: '2026-12-20T08:15:00Z',
    updatedAt: '2026-12-20T08:15:42Z',
    request: {
      executionModel: 'CORE_WASM',
      invocationProtocol: 'WASMLINE_SERVICE',
      exportName: '',
      generations: ['current'],
      targets: ['pulley64', 'x86_64-linux'],
      backends: ['CRANELIFT', 'PULLEY'],
      autoDownload: true,
      publishRawWasm: true,
      maxParallel: 2,
    },
    record: DEMO_BUILD_RECORD,
    logs: [
      '[info] wasmline-ui static preview sample log',
      '[info] validating hello-plugin.wasm',
      '[cache] reusing verified AOT artifact for x86_64-unknown-linux-gnu',
      '[info] build succeeded',
    ].join('\n'),
    error: null,
  },
  {
    id: 'demo-job-0002',
    status: 'failed',
    inputName: 'legacy-plugin.wasm',
    inputSize: 92160,
    inputSha256: DEMO_FAILED_SHA,
    createdAt: '2026-12-19T14:20:00Z',
    updatedAt: '2026-12-19T14:20:18Z',
    request: {
      executionModel: 'CORE_WASM',
      invocationProtocol: 'WASMLINE_SERVICE',
      exportName: 'run',
      generations: ['current'],
      targets: ['x86_64-linux'],
      backends: ['CRANELIFT'],
      autoDownload: true,
      publishRawWasm: false,
      maxParallel: 1,
    },
    record: null,
    logs: [
      '[info] validating legacy-plugin.wasm',
      '[error] unsupported section: legacy exception handling',
      '[error] build failed',
    ].join('\n'),
    error: 'Wasmtime compile failed for x86_64-unknown-linux-gnu: unsupported feature',
  },
]

const DEMO_PRESETS: BuildPreset[] = [
  {
    id: 'preset-preview-default',
    name: 'Preview Default',
    description: 'pulley64 + x86_64-linux, current generation',
    config: {
      executionModel: 'CORE_WASM',
      invocationProtocol: 'WASMLINE_SERVICE',
      generations: ['current'],
      targets: ['pulley64', 'x86_64-linux'],
      backends: ['CRANELIFT', 'PULLEY'],
      autoDownload: true,
      publishRawWasm: true,
      maxParallel: 2,
    },
    createdAt: '2026-12-01T00:00:00Z',
    updatedAt: '2026-12-01T00:00:00Z',
  },
]

const DEMO_WASM: WasmAnalysis = {
  sha256: DEMO_INPUT_SHA,
  fileSize: 48213,
  kind: 'core-module',
  encoding: 'module',
  version: 1,
  valid: true,
  validationError: null,
  functionCount: 4,
  typeCount: 3,
  memoryCount: 1,
  tableCount: 0,
  globalCount: 2,
  dataSegmentCount: 1,
  codeBytes: 21504,
  dataBytes: 4096,
  nameSectionBytes: 512,
  sections: [
    { id: 1, name: 'type', offset: 8, sizeBytes: 128, percentage: 0.27, itemCount: 3 },
    { id: 3, name: 'function', offset: 136, sizeBytes: 64, percentage: 0.13, itemCount: 4 },
    { id: 5, name: 'memory', offset: 200, sizeBytes: 8, percentage: 0.02, itemCount: 1 },
    { id: 7, name: 'export', offset: 208, sizeBytes: 96, percentage: 0.2, itemCount: 3 },
    { id: 10, name: 'code', offset: 304, sizeBytes: 21504, percentage: 44.6, itemCount: 4 },
    { id: 11, name: 'data', offset: 21808, sizeBytes: 4096, percentage: 8.5, itemCount: 1 },
    { id: 0, name: 'custom', offset: 25904, sizeBytes: 512, percentage: 1.06, itemCount: 1 },
  ],
  functions: [
    { index: 0, name: 'add', sizeBytes: 4200, percentage: 8.71, instructionCount: 96, calls: [1], calledByCount: 1 },
    { index: 1, name: 'multiply', sizeBytes: 6100, percentage: 12.65, instructionCount: 140, calls: [], calledByCount: 2 },
    { index: 2, name: 'run', sizeBytes: 8200, percentage: 17.01, instructionCount: 188, calls: [0, 1], calledByCount: 1 },
    { index: 3, name: 'helper', sizeBytes: 3004, percentage: 6.23, instructionCount: 72, calls: [], calledByCount: 1 },
  ],
  imports: [{ module: 'env', name: 'log', kind: 'function', typeDesc: '(i32, i32) -> ()' }],
  exports: [
    { name: 'run', kind: 'function', index: 2 },
    { name: 'memory', kind: 'memory', index: 0 },
  ],
  customSections: [{ name: 'name', offset: 25904, sizeBytes: 512, preview: 'function names' }],
  features: ['bulk-memory', 'mutable-globals', 'sign-ext'],
  strings: ['hello-plugin', 'wasmline preview', '/assets/icon.png'],
}

const DEMO_SECTION_BREAKDOWN = DEMO_WASM.sections.map(({ id, name, sizeBytes, percentage, itemCount }) => ({
  id, name, bytes: sizeBytes, percentage, itemCount,
}))
const DEMO_FUNCTION_BREAKDOWN = DEMO_WASM.functions.map(({ index, name, sizeBytes, percentage, instructionCount }) => ({
  index, name, bytes: sizeBytes, percentage, instructionCount,
}))

const DEMO_REPORT: AnalysisReport = {
  wasm: DEMO_WASM,
  size: {
    totalBytes: DEMO_WASM.fileSize,
    sectionBytes: DEMO_WASM.sections.reduce((sum, section) => sum + section.sizeBytes, 0),
    codeBytes: DEMO_WASM.codeBytes,
    dataBytes: DEMO_WASM.dataBytes,
    customSectionBytes: 512,
    nameSectionBytes: DEMO_WASM.nameSectionBytes,
    sections: DEMO_SECTION_BREAKDOWN,
    functions: DEMO_FUNCTION_BREAKDOWN,
    topSections: [...DEMO_SECTION_BREAKDOWN].sort((a, b) => b.bytes - a.bytes).slice(0, 5),
    topFunctions: [...DEMO_FUNCTION_BREAKDOWN].sort((a, b) => b.bytes - a.bytes).slice(0, 5),
  },
  artifacts: [
    { sha256: DEMO_CWASM_SHA, format: 'CWASM', backend: 'CRANELIFT', target: 'x86_64-unknown-linux-gnu', profileId: CRANELIFT_PROFILE.id, sizeBytes: 48213, ratioToInput: 1 },
    { sha256: DEMO_PWASM_SHA, format: 'PWASM', backend: 'PULLEY', target: 'pulley64', profileId: PULLEY_PROFILE.id, sizeBytes: 30122, ratioToInput: 0.62 },
  ],
  diagnostics: [{ level: 'pass', code: 'aot-compatible', message: 'Module matches the locked wasmline-aot-v1 profile.' }],
}

const DEMO_ANALYSES: AnalysisSummary[] = [
  {
    sha256: DEMO_INPUT_SHA,
    kind: DEMO_WASM.kind,
    fileSize: DEMO_WASM.fileSize,
    functionCount: DEMO_WASM.functionCount,
    exportCount: DEMO_WASM.exports.length,
    valid: true,
    features: DEMO_WASM.features,
    createdAt: '2026-12-20T08:14:30Z',
  },
]

const DEMO_FUNCTION_DISASM: FunctionDisassembly = {
  index: 0,
  name: 'add',
  sizeBytes: 4200,
  instructionCount: 4,
  truncated: false,
  locals: ['i32', 'i32'],
  calls: [1],
  callers: [2],
  instructions: [
    { offset: 0x40, text: 'local.get 0', depth: 0 },
    { offset: 0x42, text: 'local.get 1', depth: 0 },
    { offset: 0x44, text: 'i32.add', depth: 0 },
    { offset: 0x45, text: 'return', depth: 0 },
  ],
}

const DEMO_MODULE_DISASM: ModuleDisassembly = {
  totalFunctions: DEMO_WASM.functions.length,
  offset: 0,
  limit: 20,
  totalInstructions: 4,
  truncated: false,
  functions: [DEMO_FUNCTION_DISASM],
}

const DEMO_PACKAGES: ManifestPackage[] = [
  {
    pluginId: 'crow.wasmline.hello',
    version: '1.0.0',
    sha256: DEMO_PACKAGE_SHA,
    sizeBytes: 128456,
    createdAt: '2026-12-20T09:30:00Z',
    downloadUrl: `/api/wlm/packages/${DEMO_PACKAGE_SHA}/download`,
  },
]

const DEMO_KEYS: TrustedKeyEntry[] = [
  {
    publicKeyHex: 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855',
    keyId: 'preview-release-key',
    label: 'Preview Release Key',
    createdAt: '2026-12-01T00:00:00Z',
    source: 'database',
  },
]

const DEMO_AUDIT = [
  { id: 2, timestamp: '2026-12-20T09:30:00Z', action: 'manifest.sign', resourceType: 'manifest', resourceId: DEMO_PACKAGE_SHA, status: 'ok' },
  { id: 1, timestamp: '2026-12-20T08:15:00Z', action: 'build.create', resourceType: 'build', resourceId: 'demo-job-0001', status: 'ok' },
]

const SERVICE_STATUS: ServiceStatus = {
  version: APP_VERSION,
  buildHost: 'x86_64-linux',
  offline: false,
  authEnabled: false,
  signingConfigured: false,
  trustedKeyCount: DEMO_KEYS.length,
  catalog: { currentWasmlineVersion: CATALOG_RESPONSE.catalog.currentWasmlineVersion, generations: 1, profiles: 2 },
  compilers: { installedAssets: 2, totalAssets: COMPILER_SEEDS.length, cacheBytes: 2 * 1024 * 1024 },
  jobs: { total: DEMO_JOBS.length, active: 0, succeeded: 1, failed: 1 },
  artifacts: { count: DEMO_ARTIFACTS.length, bytes: 126548, bytesOnDisk: 126548 },
  packages: DEMO_PACKAGES.length,
}

const SETTINGS_RESPONSE: SettingsResponse = {
  service: {
    version: APP_VERSION,
    host: '127.0.0.1',
    port: 3475,
    buildHost: 'x86_64-linux',
    offline: false,
    authEnabled: false,
    signingConfigured: false,
    trustedKeyCount: DEMO_KEYS.length,
  },
  paths: {
    wasmlineHome: '~/.wasmline',
    dataDir: '~/.wasmline/ui',
    cacheDir: '~/.wasmline/ui/cache',
    artifactsDir: '~/.wasmline/ui/artifacts',
    packagesDir: '~/.wasmline/ui/packages',
  },
  ui: { defaultGenerations: 'current', defaultTargets: ['pulley64', 'x86_64-linux'], autoDownload: true },
}

const SERVICE_OVERVIEW: ServiceOverview = {
  name: 'wasmline-ui',
  version: APP_VERSION,
  pid: 0,
  host: '127.0.0.1',
  port: 3475,
  defaultPort: 3475,
  requestedPort: 3475,
  portFallback: false,
  url: 'http://127.0.0.1:3475',
  lanEnabled: false,
  configuredHost: '127.0.0.1',
  configuredPort: 3475,
  pendingRestart: false,
  startedAt: '2026-12-20T08:00:00Z',
  uptimeSeconds: 3600,
  executablePath: '/usr/local/bin/wasmline-ui',
  configPath: '~/.wasmline/ui/server.json',
  activeJobs: 0,
  daemon: {
    supported: false,
    manager: 'unsupported',
    unitName: 'wasmline-ui.service',
    unitPath: null,
    installed: false,
    active: false,
    enabled: false,
    runningUnderDaemon: false,
    detail: 'Static UI preview',
  },
}

const SERVER_METRICS: ServerMetrics = {
  version: APP_VERSION,
  pid: 0,
  uptimeSeconds: 3600,
  rssBytes: 48 * 1024 * 1024,
  aotCacheHits: 2,
  activeSlots: 0,
  maxConcurrentJobs: 2,
  jobs: { total: DEMO_JOBS.length, succeeded: 1, failed: 1, active: 0 },
  artifacts: { count: DEMO_ARTIFACTS.length, bytes: 126548, bytesOnDisk: 126548 },
  packages: DEMO_PACKAGES.length,
  analyses: { count: DEMO_ANALYSES.length, bytes: 24576 },
  compilerCacheBytes: 2 * 1024 * 1024,
}

const STORAGE_OVERVIEW: StorageOverview = {
  process: { rssBytes: 48 * 1024 * 1024, activeJobs: 0, maxConcurrentJobs: 2 },
  database: {
    bytes: 65536,
    analysisCount: DEMO_ANALYSES.length,
    analysisBytes: 24576,
    jobCount: DEMO_JOBS.length,
    activeJobCount: 0,
    artifactCount: DEMO_ARTIFACTS.length,
    orphanArtifactCount: 0,
    orphanArtifactBytes: 0,
    packageCount: DEMO_PACKAGES.length,
  },
  directories: {
    compilerCacheBytes: 2 * 1024 * 1024,
    artifactsBytes: 126548,
    packagesBytes: 128456,
    jobInputsBytes: 140373,
    tempBytes: 0,
  },
}

const HEALTH: HealthInfo = {
  status: 'ok',
  service: 'wasmline-ui',
  version: APP_VERSION,
  pid: 0,
  startedAt: '2026-12-20T08:00:00Z',
}

const UPDATE_CHECK: UpdateCheckResult = {
  currentVersion: APP_VERSION,
  latestVersion: APP_VERSION,
  tagName: `v${APP_VERSION}`,
  updateAvailable: false,
  releaseUrl: 'https://github.com/wasm-dev/wasmline-ui/releases',
  releaseNotes: '',
  target: 'x86_64-unknown-linux-gnu',
  assetName: '',
  downloadUrl: '',
  checksumUrl: null,
  expectedSha256: null,
  assetSize: null,
  installPath: '',
  canSelfReplace: false,
  managedByPackageManager: false,
  packageManagerCommand: null,
  suggestedUserPath: null,
}

const UPDATE_PROGRESS: UpdateTaskProgress = {
  id: 'preview',
  status: 'idle',
  version: APP_VERSION,
  assetName: '',
  downloadedBytes: 0,
  totalBytes: null,
  speedBytesPerSec: 0,
  percent: null,
  message: '',
}

const COMPILER_LIST: CompilerList = {
  assets: [...assetsFor(CRANELIFT_PROFILE), ...assetsFor(PULLEY_PROFILE)],
  buildHost: 'x86_64-linux',
  cacheDir: '~/.wasmline/ui/cache',
  offline: false,
}

const CHANGELOG: ChangelogHistoryResponse = { currentVersion: APP_VERSION, releases: [] }

function jsonResponse(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), { status, headers: { 'Content-Type': 'application/json' } })
}

function previewUnavailable(): Response {
  return jsonResponse({
    error: t('静态 UI 预览：此功能需要本地运行 wasmline-ui 服务', 'Static UI preview: this feature requires running wasmline-ui locally'),
  }, 501)
}

function exportMatrix(format: string): Response {
  const entries = CATALOG_RESPONSE.matrix
  if (format === 'csv') {
    const lines = ['generation,backend,wasmtime_version,distribution,backend_epoch,from_wasmline_version,profile_id,build_hosts']
    for (const entry of entries) {
      lines.push([
        entry.generation,
        entry.profile.artifactBackend,
        entry.profile.wasmtimeVersion,
        entry.profile.wasmtimeDistributionVersion,
        entry.backendEpoch,
        entry.fromWasmlineVersion,
        entry.profile.id,
        entry.compilerAssets.map((asset) => asset.buildHost).join(';'),
      ].join(','))
    }
    return new Response(lines.join('\n'), { headers: { 'Content-Type': 'text/csv; charset=utf-8' } })
  }
  if (format === 'markdown' || format === 'md') {
    const lines = [
      '# Wasmline AOT Compatibility Matrix', '',
      '| Gen | Backend | Wasmtime | Epoch | From Wasmline | Profile ID |',
      '| ---: | --- | --- | ---: | --- | --- |',
      ...entries.map((entry) => `| G${entry.generation} | \`${entry.profile.artifactBackend}\` | \`${entry.profile.wasmtimeVersion}\` | ${entry.backendEpoch} | \`${entry.fromWasmlineVersion}\` | \`${entry.profile.id}\` |`),
    ]
    return new Response(lines.join('\n'), { headers: { 'Content-Type': 'text/markdown; charset=utf-8' } })
  }
  return new Response(JSON.stringify({ catalog: CATALOG_RESPONSE.catalog, matrix: entries }, null, 2), {
    headers: { 'Content-Type': 'application/json' },
  })
}

export async function previewRequest(input: string, init: RequestInit = {}): Promise<Response> {
  const url = new URL(input, 'http://preview.local')
  const path = url.pathname
  const query = url.searchParams
  const method = (init.method || 'GET').toUpperCase()

  if (method === 'POST' && path === '/api/catalog/validate') {
    return jsonResponse({ ok: true, errors: [] })
  }
  if (method !== 'GET') return previewUnavailable()

  if (path === '/api/health') return jsonResponse(HEALTH)
  if (path === '/api/status') return jsonResponse(SERVICE_STATUS)
  if (path === '/api/catalog') return jsonResponse(CATALOG_RESPONSE)
  if (path === '/api/metrics') return jsonResponse(SERVER_METRICS)
  if (path === '/api/settings') return jsonResponse(SETTINGS_RESPONSE)
  if (path === '/api/service') return jsonResponse(SERVICE_OVERVIEW)
  if (path === '/api/service/logs') {
    return jsonResponse({
      available: false,
      source: 'preview',
      lines: [],
      note: t('静态 UI 预览不连接本地服务，不提供后台日志。', 'Static UI preview is not connected to a local service; daemon logs are unavailable.'),
    } satisfies ServiceLogsResponse)
  }
  if (path === '/api/maintenance/storage') return jsonResponse(STORAGE_OVERVIEW)
  if (path === '/api/compilers') return jsonResponse(COMPILER_LIST)
  if (path === '/api/compilers/downloads') return jsonResponse({ downloads: [] })
  if (path === '/api/presets') return jsonResponse({ presets: DEMO_PRESETS })
  if (path === '/api/wlm/packages') return jsonResponse({ packages: DEMO_PACKAGES })
  if (path === '/api/keys/trusted') return jsonResponse({ signingConfigured: false, keys: DEMO_KEYS })
  if (path === '/api/webhooks') return jsonResponse({ webhooks: [] })
  if (path === '/api/audit') return jsonResponse({ entries: DEMO_AUDIT })
  if (path === '/api/changelog') return jsonResponse(CHANGELOG)
  if (path === '/api/update/check') return jsonResponse(UPDATE_CHECK)
  if (path === '/api/update/progress') return jsonResponse(UPDATE_PROGRESS)

  if (path === '/api/matrix') {
    const backend = (query.get('backend') || '').trim().toUpperCase()
    const profileId = (query.get('profileId') || '').trim()
    const target = (query.get('target') || '').trim().toLowerCase()
    const version = (query.get('wasmlineVersion') || '').trim()
    let matrix = CATALOG_RESPONSE.matrix
    if (backend) matrix = matrix.filter((entry) => entry.profile.artifactBackend === backend)
    if (profileId) matrix = matrix.filter((entry) => entry.profile.id === profileId)
    if (target) {
      const wanted = target.startsWith('pulley') ? 'PULLEY' : 'CRANELIFT'
      matrix = matrix.filter((entry) => entry.profile.artifactBackend === wanted)
    }
    if (version && !['1.0.0-beta1', '1.0.0-beta2', '1.0.0-beta3'].includes(version)) matrix = []
    return jsonResponse({ matrix, catalog: CATALOG_RESPONSE.catalog, profiles: CATALOG_RESPONSE.lock.profiles })
  }
  if (path === '/api/matrix/export') return exportMatrix((query.get('format') || 'json').trim().toLowerCase())

  if (path === '/api/builds') return jsonResponse({ jobs: DEMO_JOBS })
  const logsStream = path.match(/^\/api\/builds\/([^/]+)\/logs\/stream$/)
  if (logsStream) {
    return new Response('event: done\ndata: succeeded\n\n', { headers: { 'Content-Type': 'text/event-stream' } })
  }
  const buildMatch = path.match(/^\/api\/builds\/([^/]+)$/)
  if (buildMatch) {
    const job = DEMO_JOBS.find((item) => item.id === decodeURIComponent(buildMatch[1]))
    return job ? jsonResponse(job) : jsonResponse({ error: 'build job not found' }, 404)
  }

  if (path === '/api/artifacts') return jsonResponse({ artifacts: DEMO_ARTIFACTS })
  const artifactMatch = path.match(/^\/api\/artifacts\/([^/]+)$/)
  if (artifactMatch) {
    const sha = decodeURIComponent(artifactMatch[1])
    const artifact = DEMO_ARTIFACTS.find((item) => item.sha256 === sha)
    if (!artifact) return jsonResponse({ error: 'artifact not found' }, 404)
    return jsonResponse({
      ...artifact,
      requestedTarget: artifact.normalizedTarget ?? null,
      sourceInputSha256: DEMO_INPUT_SHA,
      relativePath: `artifacts/sha256/${artifact.sha256}`,
      downloadUrl: `/api/artifacts/${artifact.sha256}/download`,
      referencingJobs: [{ id: 'demo-job-0001', inputName: 'hello-plugin.wasm', status: 'succeeded', createdAt: '2026-12-20T08:15:00Z' }],
      referencingPackages: [],
    })
  }

  if (path === '/api/analyses') return jsonResponse({ analyses: DEMO_ANALYSES })
  const disasmFnMatch = path.match(/^\/api\/analysis\/([^/]+)\/functions\/(\d+)\/disasm$/)
  if (disasmFnMatch) {
    const index = Number(disasmFnMatch[2])
    const fn = DEMO_WASM.functions.find((item) => item.index === index)
    return jsonResponse({ ...DEMO_FUNCTION_DISASM, index: fn?.index ?? index, name: fn?.name ?? DEMO_FUNCTION_DISASM.name })
  }
  const disasmAllMatch = path.match(/^\/api\/analysis\/([^/]+)\/disasm$/)
  if (disasmAllMatch) return jsonResponse(DEMO_MODULE_DISASM)
  const analysisMatch = path.match(/^\/api\/analysis\/([^/]+)$/)
  if (analysisMatch) {
    return decodeURIComponent(analysisMatch[1]) === DEMO_INPUT_SHA
      ? jsonResponse(DEMO_REPORT)
      : jsonResponse({ error: 'analysis not found' }, 404)
  }

  return previewUnavailable()
}
