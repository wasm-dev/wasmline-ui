export const STORAGE_KEYS = {
  token: 'wasmline_ui_token',
  palette: 'wasmline_ui_palette',
  tone: 'wasmline_ui_tone',
  customSeeds: 'wasmline_ui_custom_seeds',
  locale: 'wasmline_ui_locale',
  updateMirror: 'wasmline_ui_update_mirror',
  sidebar: 'wl-sidebar-collapsed',
} as const

export function readStored(key: string, fallback = ''): string {
  try { return localStorage.getItem(key) ?? fallback } catch { return fallback }
}

export function writeStored(key: string, value: string | null): boolean {
  try {
    if (value === null) localStorage.removeItem(key)
    else localStorage.setItem(key, value)
    return true
  } catch { return false }
}
