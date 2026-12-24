// HTTP contracts. Preserve the server's camelCase keys and legacy digest keys.
export type JsonValue = string | number | boolean | null | JsonValue[] | { [key: string]: JsonValue }
export type JsonObject = { [key: string]: JsonValue }
export type BuildStatus = 'queued' | 'running' | 'succeeded' | 'failed' | 'cancelled'
export type ArtifactBackend = 'CRANELIFT' | 'PULLEY'
export type ArtifactFormat = 'CWASM' | 'PWASM' | 'RAW_WASM'
export type ExecutionModel = 'CORE_WASM' | 'COMPONENT_MODEL'
export type InvocationProtocol = 'WASMLINE_SERVICE' | 'COMPONENT_EXPORT' | 'RAW_EXPORT'

export interface ServiceStatus {
  version?: string
  buildHost: string
  offline: boolean
  authEnabled: boolean
  signingConfigured: boolean
  trustedKeyCount: number
  catalog: { currentWasmlineVersion: string; generations: number; profiles: number }
  compilers: { installedAssets: number; totalAssets: number; cacheBytes: number }
  jobs: { total: number; active: number; succeeded: number; failed: number }
  artifacts: { count: number; bytes: number; bytesOnDisk: number }
  packages: number
}

export interface AotProfile {
  id: string
  artifactBackend: ArtifactBackend
  wasmtimeVersion: string
  wasmtimeDistributionVersion: string
  wasmtimeSourceRevision: string
  compileProfileSchemaVersion: number
  introducedInWasmlineVersion?: string
  known?: boolean
}

export interface CompilerAsset {
  profileId: string
  buildHost: string
  archiveName: string
  archiveSize: number
  archiveSha256: string
  executableSha256: string
  archiveFormat: string
  distribution?: string
  downloadUrl?: string
  profile?: AotProfile
  installed?: boolean
}

export interface CatalogRange {
  aotGeneration: number
  fromWasmlineVersion: string
  wasmtimeDistributionVersion: string
  changedBackends: ArtifactBackend[]
  profileIdsByBackend: Record<string, string>
}

export interface MatrixEntry {
  generation: number
  backendEpoch: number
  fromWasmlineVersion: string
  profile: AotProfile
  compilerAssets: CompilerAsset[]
  assets?: CompilerAsset[]
}

export interface CatalogResponse {
  catalog: {
    currentWasmlineVersion: string
    minimumSupportedWasmlineVersion: string
    ranges: CatalogRange[]
  }
  lock: { profiles: AotProfile[]; compilerAssets: CompilerAsset[] }
  matrix: MatrixEntry[]
  validation: { ok: boolean; error?: string | null }
}

export interface CompilerList {
  assets: CompilerAsset[]
  buildHost: string
  cacheDir: string
  offline: boolean
}

export interface CompilerDownloadProgress {
  key: string
  profileId: string
  archiveName: string
  buildHost: string
  cacheDir: string
  status: string
  downloadedBytes: number
  totalBytes: number
  speedBytesPerSec: number
  percent: number
  error?: string | null
}

export interface BuildRequest {
  executionModel: ExecutionModel
  invocationProtocol: InvocationProtocol
  exportName?: string
  generations: string[]
  targets: string[]
  backends: ArtifactBackend[]
  autoDownload: boolean
  publishRawWasm: boolean
  maxParallel: number
  forceRebuild?: boolean
}

export interface RuntimeContract {
  executionModel: ExecutionModel | number
  invocationProtocol: InvocationProtocol | number
  exportName?: string
}

export interface CompiledOutput {
  format: ArtifactFormat
  normalizedTarget: string
  artifactBackend: ArtifactBackend | null
  aotCompatibilityProfileId: string | null
  sha256: string
  sizeBytes: number
}

export interface CompilerProvenance {
  profileId: string
  buildHost: string
  wasmtimeVersion: string
  compilerArchiveSha256: string
  compilerExecutableSha256: string
}

export interface BuildRecord {
  schemaVersion: number
  runtimeContract: RuntimeContract
  selectedAotGenerations: number[]
  requestedTargets: string[]
  compileOptions: JsonObject
  compiledOutputs: CompiledOutput[]
  resolvedProfiles: AotProfile[]
  compilerProvenance: CompilerProvenance[]
}

export interface StoredBuildRequest {
  executionModel?: ExecutionModel | null
  invocationProtocol?: InvocationProtocol | null
  exportName?: string | null
  generations?: string[]
  targets?: string[]
  backends?: string[]
  autoDownload?: boolean | null
  publishRawWasm?: boolean | null
  maxParallel?: number | null
  contractMetadata?: Record<string, string>
}

export interface BuildJob {
  id: string
  status: BuildStatus
  inputName: string
  inputSize: number
  inputSha256: string
  createdAt: string
  updatedAt: string
  request: StoredBuildRequest
  record?: BuildRecord | null
  logs?: string | null
  error?: string | null
}

export interface Artifact {
  sha256: string
  format: ArtifactFormat
  sizeBytes: number
  backend?: ArtifactBackend | null
  normalizedTarget?: string | null
  profileId?: string | null
  sourceJob?: string | null
  createdAt: string
}

export interface WasmSection {
  id: number
  name: string
  offset: number
  sizeBytes: number
  percentage: number
  itemCount?: number | null
}

export interface WasmFunction {
  index: number
  name: string
  sizeBytes: number
  percentage: number
  instructionCount: number
  calls?: number[]
  calledByCount?: number
}

export interface WasmImport { module: string; name: string; kind: string; typeDesc: string }
export interface WasmExport { name: string; kind: string; index: number }
export interface WasmCustomSection {
  name: string
  offset: number
  sizeBytes: number
  preview?: string
  textPreview?: string | null
}

export interface WasmAnalysis {
  sha256: string
  fileSize: number
  kind: string
  encoding: string
  version: number
  valid: boolean
  validationError?: string | null
  functionCount: number
  typeCount: number
  memoryCount: number
  tableCount: number
  globalCount: number
  dataSegmentCount: number
  codeBytes: number
  dataBytes: number
  nameSectionBytes: number
  sections: WasmSection[]
  functions: WasmFunction[]
  imports: WasmImport[]
  exports: WasmExport[]
  customSections: WasmCustomSection[]
  features: string[]
  strings: string[]
}

export interface SectionSizeBreakdown {
  id: number
  name: string
  bytes: number
  percentage: number
  itemCount?: number | null
}
export interface FunctionSizeBreakdown {
  index: number
  name: string
  bytes: number
  percentage: number
  instructionCount: number
}
export interface SizeAnalysis {
  totalBytes: number
  sectionBytes: number
  codeBytes: number
  dataBytes: number
  customSectionBytes: number
  nameSectionBytes: number
  sections: SectionSizeBreakdown[]
  functions: FunctionSizeBreakdown[]
  topSections: SectionSizeBreakdown[]
  topFunctions: FunctionSizeBreakdown[]
}

export interface ArtifactComparison {
  sha256: string
  format: ArtifactFormat
  backend: string | null
  target: string | null
  profileId?: string | null
  sizeBytes: number
  ratioToInput?: number | null
}

export interface PreflightDiagnostic {
  level: 'pass' | 'warning' | 'error'
  code: string
  message: string
  detail?: string | null
}

export interface AnalysisReport {
  wasm: WasmAnalysis
  size: SizeAnalysis
  artifacts: ArtifactComparison[]
  diagnostics?: PreflightDiagnostic[]
}

export interface AnalysisSummary {
  sha256: string
  kind: string
  fileSize: number
  functionCount: number
  exportCount: number
  valid: boolean
  features: string[]
  createdAt: string
}

export interface DisassembledInstruction {
  offset: number
  text: string
  depth: number
}

export interface FunctionDisassembly {
  index: number
  name: string
  sizeBytes: number
  instructionCount: number
  truncated: boolean
  locals: string[]
  calls: number[]
  callers: number[]
  instructions: DisassembledInstruction[]
}

export interface ModuleDisassembly {
  totalFunctions: number
  offset: number
  limit: number
  totalInstructions: number
  truncated: boolean
  functions: FunctionDisassembly[]
}

export interface ByteDelta {
  left: number
  right: number
  delta: number
  deltaPercent: number | null
}

export interface WasmDiffReport {
  leftSha256: string
  rightSha256: string
  leftKind: string
  rightKind: string
  fileSize: ByteDelta
  codeBytes: ByteDelta
  dataBytes: ByteDelta
  customSectionBytes: ByteDelta
  nameSectionBytes: ByteDelta
  functionCount: ByteDelta
  sections: Array<{ name: string; leftBytes: number; rightBytes: number; deltaBytes: number; deltaPercent: number | null }>
  functions: Array<{ name: string; status: string; leftBytes: number; rightBytes: number; deltaBytes: number; leftInstructions: number; rightInstructions: number }>
  addedFunctionCount: number
  removedFunctionCount: number
  changedFunctionCount: number
  imports: { added: string[]; removed: string[] }
  exports: { added: string[]; removed: string[] }
  features: { added: string[]; removed: string[] }
}

export interface BuildDiffReport {
  left: { id: string; inputName: string; inputSha256: string; inputSize: number; status: string; createdAt: string }
  right: { id: string; inputName: string; inputSha256: string; inputSize: number; status: string; createdAt: string }
  inputSize: ByteDelta
  totalOutputSize: ByteDelta
  outputs: Array<{
    key: string
    status: string
    leftSha256?: string | null
    rightSha256?: string | null
    leftBytes: number
    rightBytes: number
    deltaBytes: number
  }>
}

export interface ManifestDiffReport {
  leftSha256: string
  rightSha256: string
  manifestSize: ByteDelta
  artifactSize: ByteDelta
  metadata: Array<{ field: string; left: JsonValue; right: JsonValue; changed: boolean }>
  profiles: { added: string[]; removed: string[] }
  targets: Array<{ label: string; leftBytes: number; rightBytes: number; deltaBytes: number }>
  leftSignature?: SignatureInspection | null
  rightSignature?: SignatureInspection | null
}

export interface ArtifactDetail extends Artifact {
  requestedTarget?: string | null
  sourceInputSha256?: string | null
  relativePath?: string
  downloadUrl?: string
  referencingJobs?: Array<{ id: string; inputName: string; status: string; createdAt: string }>
  referencingPackages?: Array<{ sha256: string; pluginId?: string | null; version?: string | null; createdAt: string }>
}

export interface BuildPreset {
  id: string
  name: string
  description: string
  config: Partial<BuildRequest> & { generationsText?: string }
  createdAt: string
  updatedAt: string
}

export interface TrustedKeyEntry {
  publicKeyHex: string
  keyId?: string | null
  label: string
  createdAt: string
  source: 'config' | 'database'
}

export interface GeneratedKeyPair {
  algorithm: string
  keyId: string
  publicKeyHex: string
  seedHex: string
  trusted: boolean
  envHint: string
  cliHint: string
}

export interface ManifestPreviewResult {
  valid: boolean
  validationError?: string | null
  payloadBytes: number
  payloadSha256: string
  profileCount: number
  targetCount: number
  hasRawAbi: boolean
  manifest: JsonValue
}

export interface WebhookConfig {
  id: string
  name: string
  url: string
  hasSecret: boolean
  events: string[]
  enabled: boolean
  createdAt: string
}

export interface WebhookDelivery {
  id: number
  webhookId: string
  event: string
  statusCode?: number | null
  ok: boolean
  error?: string | null
  durationMs: number
  createdAt: string
}

export interface AuditEntry {
  id: number
  timestamp: string
  action: string
  resourceType: string
  resourceId?: string | null
  status: string
  detail?: JsonValue
}

export interface ServerMetrics {
  version: string
  pid: number
  uptimeSeconds: number
  rssBytes: number | null
  aotCacheHits: number
  activeSlots: number
  maxConcurrentJobs: number
  jobs: { total: number; succeeded: number; failed: number; active: number }
  artifacts: { count: number; bytes: number; bytesOnDisk: number }
  packages: number
  analyses: { count: number; bytes: number }
  compilerCacheBytes: number
}

export interface ServiceLogsResponse {
  available: boolean
  source: string
  lines: string[]
  note?: string | null
}

export interface SignatureInspection {
  status: string
  algorithm?: string
  formatVersion?: number
  publicKeyId?: string
  envelopeSizeBytes?: number
}

export interface ManifestMetadata {
  pluginId: string
  version: string
  versionCode: number
  displayName?: string
  author?: string
  description?: string
  buildTimestamp?: string | number
}

export interface ManifestVariant {
  aotCompatibilityProfileIds: string[]
  sha256: string
  sizeBytes: number
  compatible: boolean
}

export interface ManifestTarget { format: string; label: string; variants: ManifestVariant[] }

export interface InspectedProfile {
  id: string
  artifactBackend: string
  wasmtimeVersion: string
  wasmtimeDistributionVersion: string
  compileProfileSchemaVersion: number
  known: boolean
}

export interface ManifestInspection {
  source?: string
  sha256: string
  sizeBytes: number
  valid: boolean
  error?: string | null
  validationError?: string | null
  signature?: SignatureInspection | null
  manifest?: ManifestMetadata | null
  runtimeContract?: RuntimeContract
  profiles: InspectedProfile[]
  targets: ManifestTarget[]
  compatibility?: { knownProfileIds: string[]; unknownProfileIds: string[] }
  sizeComposition?: {
    artifactCount: number
    artifactBytes: number
    payloadBytes: number
    signatureBytes: number
    otherBytes: number
    artifacts: { sha256: string; sizeBytes: number }[]
  }
}

export interface GitHubAsset { name: string; size: number; contentType: string; downloadUrl: string }
export interface GitHubRelease {
  tagName: string
  name: string
  publishedAt?: string
  assets: GitHubAsset[]
  manifestInspection?: ManifestInspection | null
}

export interface GitHubResult {
  kind: string
  owner?: string
  repo?: string
  repositoryUrl?: string
  rawUrl?: string
  downloadUrl?: string
  assetName?: string
  releases?: GitHubRelease[]
  manifestInspection?: ManifestInspection | null
}

export type ManifestInspectResponse = ManifestInspection | { source: 'github'; github: GitHubResult }
export interface ManifestPackage {
  pluginId: string
  version: string
  sha256: string
  sizeBytes: number
  createdAt: string
  downloadUrl: string
}

export interface SignManifestRequest {
  buildId: string
  pluginId: string
  version: string
  versionCode: number
  displayName?: string
  author?: string
  description?: string
  iconUrl?: string
  homePageUrl?: string
  publicKeyId?: string
}

export interface SignedManifest {
  sha256: string
  sizeBytes: number
  pluginId?: string
  version?: string
  publicKeyHex: string
  publicKeyId?: string | null
  downloadUrl: string
  bundleUrl?: string
  report?: ManifestInspection
}
export interface UiPreferences {
  defaultGenerations?: string | string[]
  defaultTargets?: string | string[]
  autoDownload?: boolean
}

export interface SettingsResponse {
  service: {
    version: string
    host?: string
    port?: number
    buildHost: string
    offline: boolean
    authEnabled: boolean
    signingConfigured: boolean
    trustedKeyCount: number
  }
  paths: { wasmlineHome: string; dataDir: string; cacheDir: string; artifactsDir: string; packagesDir: string }
  ui?: unknown
}

export interface HealthInfo {
  status: string
  service: string
  version: string
  pid?: number
  startedAt?: string
}

export interface DaemonStatus {
  supported: boolean
  manager: 'systemd' | 'launchd' | 'unsupported' | string
  unitName: string
  unitPath?: string | null
  installed: boolean
  active: boolean
  enabled: boolean
  runningUnderDaemon: boolean
  detail: string
}

export interface ServiceOverview {
  name: string
  version: string
  pid: number
  host: string
  port: number
  defaultPort?: number
  requestedPort?: number
  portFallback?: boolean
  url: string
  lanEnabled: boolean
  configuredHost: string
  configuredPort: number
  pendingRestart: boolean
  startedAt: string
  uptimeSeconds: number
  executablePath: string
  configPath: string
  activeJobs: number
  daemon: DaemonStatus
}

export interface ServiceConfigUpdateRequest {
  host: string
  port: number
  restart?: boolean
}

export interface ServiceConfigUpdateResult {
  ok: boolean
  host: string
  port: number
  targetUrl: string
  daemonSynced: boolean
  restarting: boolean
  service: ServiceOverview
}

export interface ServiceRestartResult {
  ok: boolean
  restarting: boolean
  mode: 'daemon' | 'exec' | string
  daemonSynced: boolean
  host: string
  port: number
  targetUrl: string
}

export type DaemonAction = 'install' | 'uninstall' | 'enable' | 'disable' | 'start' | 'stop' | 'restart'

export interface ChangelogEntry {
  tagName: string
  version: string
  body: string
}

export interface ChangelogHistoryResponse {
  currentVersion: string
  releases: ChangelogEntry[]
}

export interface DaemonControlRequest {
  action: DaemonAction
  host?: string
  port?: number
}

export interface DaemonControlResult {
  ok: boolean
  action: DaemonAction
  restarting?: boolean
  stopping?: boolean
  message: string
  daemon: DaemonStatus
}

export interface UpdateCheckResult {
  currentVersion: string
  latestVersion: string
  tagName: string
  updateAvailable: boolean
  publishedAt?: string
  releaseUrl: string
  releaseNotes: string
  target: string
  assetName: string
  downloadUrl: string
  checksumUrl?: string | null
  expectedSha256?: string | null
  assetSize?: number | null
  installPath: string
  canSelfReplace: boolean
  managedByPackageManager: boolean
  packageManagerCommand?: string | null
  suggestedUserPath?: string | null
}

export interface ApplyUpdateResult {
  updated: boolean
  previousVersion: string
  newVersion: string
  tagName: string
  installPath: string
  checksumVerified: boolean
  restarting: boolean
  restartedService: boolean
  message: string
}

export type UpdateTaskStatus =
  | 'idle'
  | 'starting'
  | 'downloading'
  | 'verifying'
  | 'installing'
  | 'restarting'
  | 'completed'
  | 'cancelled'
  | 'failed'

export interface UpdateTaskProgress {
  id: string
  status: UpdateTaskStatus
  version: string
  assetName: string
  downloadedBytes: number
  totalBytes?: number | null
  speedBytesPerSec: number
  percent?: number | null
  message: string
  error?: string | null
  installPath?: string | null
  startedAt?: string | null
}

export type CleanupTarget = 'analysisCache' | 'jobInputs' | 'tempFiles' | 'compilerCache' | 'orphanArtifacts' | 'vacuumDb'

export interface StorageOverview {
  process: {
    rssBytes: number | null
    activeJobs: number
    maxConcurrentJobs: number
  }
  database: {
    bytes: number
    analysisCount: number
    analysisBytes: number
    jobCount: number
    activeJobCount: number
    artifactCount: number
    orphanArtifactCount?: number
    orphanArtifactBytes?: number
    packageCount: number
  }
  directories: {
    compilerCacheBytes: number
    artifactsBytes: number
    packagesBytes: number
    jobInputsBytes: number
    tempBytes: number
  }
}

export interface CleanupResult {
  ok: boolean
  cleared: CleanupTarget[]
  freedBytes: number
  storage: StorageOverview
}
