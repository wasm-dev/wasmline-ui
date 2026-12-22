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

export interface HostBuildRecommendation {
  hostLabel: string
  nativeTarget: string | null
  defaultGenerations: string
  defaultTargets: string[]
  autoDownload: boolean
}

function detectBrowserTargetFallback(): string | null {
  if (typeof navigator === 'undefined') return null
  const ua = `${navigator.userAgent || ''} ${(navigator as Navigator & { platform?: string }).platform || ''}`.toLowerCase()
  const isArm = /\b(arm64|aarch64|apple silicon)\b/.test(ua)
  if (ua.includes('android')) return isArm ? 'aarch64-android' : null
  if (ua.includes('win')) return 'x86_64-windows'
  if (ua.includes('mac') || ua.includes('darwin')) return isArm ? 'aarch64-macos' : null
  if (ua.includes('linux')) return isArm ? 'aarch64-linux' : 'x86_64-linux'
  return null
}

function mapBuildHostToTarget(buildHost?: string | null): string | null {
  const normalized = (buildHost || '').trim().toLowerCase()
  if (!normalized) return null
  if (TARGET_OPTIONS.includes(normalized)) return normalized
  if (normalized.includes('x86_64') && normalized.includes('linux')) return 'x86_64-linux'
  if ((normalized.includes('aarch64') || normalized.includes('arm64')) && normalized.includes('linux')) return 'aarch64-linux'
  if ((normalized.includes('aarch64') || normalized.includes('arm64')) && (normalized.includes('macos') || normalized.includes('darwin'))) return 'aarch64-macos'
  if (normalized.includes('x86_64') && normalized.includes('windows')) return 'x86_64-windows'
  if ((normalized.includes('aarch64') || normalized.includes('arm64')) && normalized.includes('android')) return 'aarch64-android'
  return null
}

/**
 * Recommends build presets tailored to the server's detected host platform:
 * - current AOT generation for fast, runtime-matched builds
 * - native host Cranelift target (when supported) + portable pulley64
 * - auto-download enabled when the server is online
 */
export function recommendHostBuildPreset(
  buildHost?: string | null,
  offline?: boolean,
): HostBuildRecommendation {
  const serverTarget = mapBuildHostToTarget(buildHost)
  const nativeTarget = serverTarget || detectBrowserTargetFallback()
  const hostLabel = (buildHost || '').trim() || nativeTarget || 'portable'

  const targets = new Set<string>(['pulley64'])
  if (nativeTarget && TARGET_OPTIONS.includes(nativeTarget)) {
    targets.add(nativeTarget)
  }

  const orderedTargets = TARGET_OPTIONS.filter((target) => targets.has(target))
  return {
    hostLabel,
    nativeTarget,
    defaultGenerations: 'current',
    defaultTargets: orderedTargets,
    autoDownload: !offline,
  }
}

export function isActiveBuild(status?: string): boolean { return status === 'queued' || status === 'running' }
export function statusLabel(status: string): string { const pair = STATUS_TEXT[status as BuildStatus]; return pair ? t(pair[0], pair[1]) : status }
export function statusVariant(status: string): BadgeVariant { return STATUS_VARIANTS[status as BuildStatus] || 'neutral' }
export function formatVariant(format: string): 'neutral' | 'info' | 'primary' {
  return format === 'RAW_WASM' ? 'neutral' : format === 'PWASM' ? 'info' : 'primary'
}
export function backendVariant(backend?: string | null): 'primary' | 'info' | 'neutral' {
  const upper = (backend || '').toUpperCase()
  if (upper === 'PULLEY') return 'info'
  if (upper === 'CRANELIFT') return 'primary'
  return 'neutral'
}
export function targetVariant(target?: string | null): 'primary' | 'info' | 'success' | 'warning' | 'neutral' {
  const lower = (target || '').toLowerCase()
  if (!lower) return 'neutral'
  if (lower.includes('pulley')) return 'info'
  if (lower.includes('android')) return 'success'
  if (lower.includes('windows')) return 'warning'
  if (lower.includes('linux')) return 'primary'
  return 'neutral'
}
export function targetTagLabel(target?: string | null): string {
  const raw = (target || '').trim()
  if (!raw) return ''
  const lower = raw.toLowerCase()
  if (lower === 'x86_64-unknown-linux-gnu') return 'x86_64-linux'
  if (lower === 'aarch64-unknown-linux-gnu') return 'aarch64-linux'
  if (lower === 'aarch64-linux-android') return 'aarch64-android'
  if (lower === 'aarch64-apple-darwin') return 'aarch64-macos'
  if (lower === 'x86_64-apple-darwin') return 'x86_64-macos'
  if (lower === 'x86_64-pc-windows-msvc') return 'x86_64-windows'
  return raw
}
export function artifactFilename(sha: string, format: ArtifactFormat | string): string {
  return `${sha}.${format === 'RAW_WASM' ? 'wasm' : format === 'PWASM' ? 'pwasm' : 'cwasm'}`
}
export function splitValues(value: string | string[] | null | undefined): string[] {
  return (Array.isArray(value) ? value : (value || '').split(',')).map((item) => item.trim()).filter(Boolean)
}
