import type { ArtifactFormat, BuildStatus } from '../api/types'

export const TARGET_OPTIONS = ['pulley32', 'pulley64', 'x86_64-linux', 'aarch64-linux', 'aarch64-android', 'aarch64-macos', 'x86_64-windows']
export const BACKEND_OPTIONS = ['CRANELIFT', 'PULLEY']
export const STATUS_LABELS: Record<BuildStatus, string> = {
  queued: '排队中', running: '构建中', succeeded: '已成功', failed: '已失败', cancelled: '已取消',
}
export type BadgeVariant = 'success' | 'error' | 'info' | 'warning' | 'neutral'
const STATUS_VARIANTS: Record<BuildStatus, BadgeVariant> = {
  queued: 'neutral', running: 'info', succeeded: 'success', failed: 'error', cancelled: 'warning',
}

export function isActiveBuild(status?: string): boolean { return status === 'queued' || status === 'running' }
export function statusLabel(status: string): string { return STATUS_LABELS[status as BuildStatus] || status }
export function statusVariant(status: string): BadgeVariant { return STATUS_VARIANTS[status as BuildStatus] || 'neutral' }
export function formatVariant(format: string): 'neutral' | 'info' | 'primary' {
  return format === 'RAW_WASM' ? 'neutral' : format === 'PWASM' ? 'info' : 'primary'
}
export function artifactFilename(sha: string, format: ArtifactFormat | string): string {
  return `${sha}.${format === 'RAW_WASM' ? 'wasm' : format === 'PWASM' ? 'pwasm' : 'cwasm'}`
}
export function splitValues(value: string | string[] | null | undefined): string[] {
  return (Array.isArray(value) ? value : (value || '').split(',')).map((item) => item.trim()).filter(Boolean)
}
