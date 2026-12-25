export const STORAGE_KEYS = {
  token: 'wasmline_ui_token',
  palette: 'wasmline_ui_palette',
  tone: 'wasmline_ui_tone',
  cardStyle: 'wasmline_ui_card_style',
  customSeeds: 'wasmline_ui_custom_seeds',
  fontPreset: 'wasmline_ui_font_preset',
  customFont: 'wasmline_ui_custom_font',
  fontSize: 'wasmline_ui_font_size',
  locale: 'wasmline_ui_locale',
  motion: 'wasmline_ui_motion',
  autoCheckUpdates: 'wasmline_ui_auto_check_updates',
  updateCheckInterval: 'wasmline_ui_update_check_interval',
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
