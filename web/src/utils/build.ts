import type { ArtifactFormat, BuildStatus } from '../api/types'
import { t } from '../i18n'

export const TARGET_OPTIONS = ['pulley32', 'pulley64', 'x86_64-linux', 'aarch64-linux', 'aarch64-android', 'aarch64-macos', 'x86_64-windows']
export const BACKEND_OPTIONS = ['CRANELIFT', 'PULLEY']
const STATUS_TEXT: Record<BuildStatus, [string, string]> = {
  queued: ['排队中', 'Queued'], running: ['构建中', 'Building'], succeeded: ['已成功', 'Succeeded'], failed: ['已失败', 'Failed'], cancelled: ['已取消', 'Cancelled'],
}
export type BadgeVariant = 'success' | 'error' | 'info' | 'warning' | 'neutral'
const STATUS_VARIANTS: Record<BuildStatus, BadgeVariant> = {
  queued: 'neutral', running: 'info', succeeded: 'success', failed: 'error', cancelled: 'warning',
}

export function isActiveBuild(status?: string): boolean { return status === 'queued' || status === 'running' }
export function statusLabel(status: string): string { const pair = STATUS_TEXT[status as BuildStatus]; return pair ? t(pair[0], pair[1]) : status }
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
