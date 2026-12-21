import type { UiPreferences } from '../api/types'

// Settings intentionally accepts arbitrary JSON. Only supported UI fields are
// applied to forms; malformed historical values must not crash page setup.
export function readUiPreferences(input: unknown): UiPreferences {
  if (!input || typeof input !== 'object' || Array.isArray(input)) return {}
  const value = input as Record<string, unknown>
  const strings = (field: unknown): field is string | string[] => typeof field === 'string' || Array.isArray(field) && field.every((item) => typeof item === 'string')
  return {
    defaultGenerations: strings(value.defaultGenerations) ? value.defaultGenerations : undefined,
    defaultTargets: strings(value.defaultTargets) ? value.defaultTargets : undefined,
    autoDownload: typeof value.autoDownload === 'boolean' ? value.autoDownload : undefined,
  }
}