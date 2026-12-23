import type { CatalogRange, CatalogResponse } from '../api/types'
import { t } from '../i18n'

const VERSION_PATTERN = /^\d+(?:\.\d+)*(?:-(?:alpha|beta|rc)\.?\d+)?$/i

export function isValidWasmlineVersion(raw: string): boolean {
  return VERSION_PATTERN.test(raw.trim())
}

/**
 * Mirrors `crates/wasmline-ui-core/src/aot/catalog.rs::compare_wasmline_versions`.
 */
export function compareWasmlineVersions(left: string, right: string): number {
  const parse = (value: string): { parts: number[]; stage: number; num: number } => {
    const trimmed = value.trim()
    const dash = trimmed.indexOf('-')
    const base = dash >= 0 ? trimmed.slice(0, dash) : trimmed
    const suffix = dash >= 0 ? trimmed.slice(dash + 1) : ''
    const parts = base.split('.').map((p) => {
      const n = Number.parseInt(p, 10)
      return Number.isFinite(n) ? n : 0
    })
    let stage = 3
    let num = 0
    if (suffix) {
      if (suffix.startsWith('alpha')) {
        stage = 0
        num = Number.parseInt(suffix.slice(5).replace(/^\.+/, ''), 10) || 0
      } else if (suffix.startsWith('beta')) {
        stage = 1
        num = Number.parseInt(suffix.slice(4).replace(/^\.+/, ''), 10) || 0
      } else if (suffix.startsWith('rc')) {
        stage = 2
        num = Number.parseInt(suffix.slice(2).replace(/^\.+/, ''), 10) || 0
      } else {
        stage = 2
        num = 0
      }
    }
    return { parts, stage, num }
  }

  const l = parse(left)
  const r = parse(right)
  const maxLen = Math.max(l.parts.length, r.parts.length)
  for (let i = 0; i < maxLen; i += 1) {
    const a = l.parts[i] ?? 0
    const b = r.parts[i] ?? 0
    if (a !== b) return a < b ? -1 : 1
  }
  if (l.stage !== r.stage) return l.stage < r.stage ? -1 : 1
  if (l.num !== r.num) return l.num < r.num ? -1 : 1
  return 0
}

export interface AotSelectionResolution {
  valid: boolean
  generations: number[]
  ranges: CatalogRange[]
  error: string | null
  invalidTokens: string[]
}

/**
 * Resolves and validates AOT generation strategies against the server catalog.
 * Mirrors `crates/wasmline-ui-core/src/aot/catalog.rs::resolve_selection` with stricter syntax diagnostics.
 */
export function resolveAotSelection(
  catalog: CatalogResponse['catalog'] | null | undefined,
  tokens: string[],
): AotSelectionResolution {
  const ranges = catalog?.ranges || []
  const cleaned = tokens.map((item) => item.trim()).filter(Boolean)

  if (!ranges.length) {
    return { valid: true, generations: [], ranges: [], error: null, invalidTokens: [] }
  }

  const minVer = catalog?.minimumSupportedWasmlineVersion || ranges[0].fromWasmlineVersion
  const currentVer = catalog?.currentWasmlineVersion || ranges[ranges.length - 1].fromWasmlineVersion
  const effective = cleaned.length ? cleaned : ['current']
  const selected = new Set<number>()
  const errors: string[] = []
  const invalidTokens: string[] = []

  const addError = (token: string, msg: string) => {
    invalidTokens.push(token)
    errors.push(msg)
  }

  for (const strategy of effective) {
    if (strategy === 'current' || strategy === 'latest') {
      selected.add(ranges[ranges.length - 1].aotGeneration)
      continue
    }
    if (strategy === 'earliest') {
      selected.add(ranges[0].aotGeneration)
      continue
    }
    if (strategy === 'all') {
      for (const r of ranges) selected.add(r.aotGeneration)
      continue
    }

    if (strategy.includes('..')) {
      const parts = strategy.split('..')
      if (parts.length !== 2) {
        addError(
          strategy,
          t(`区间表达式「${strategy}」格式无效，应为 起始版本..结束版本`, `Invalid range "${strategy}"; expected start..end`),
        )
        continue
      }
      const [rawMin, rawMax] = parts
      if (rawMin && !isValidWasmlineVersion(rawMin)) {
        addError(
          strategy,
          t(`区间起始版本「${rawMin}」格式无效（示例：${minVer}）`, `Invalid start version "${rawMin}" (e.g. ${minVer})`),
        )
        continue
      }
      if (rawMax && !isValidWasmlineVersion(rawMax)) {
        addError(
          strategy,
          t(`区间结束版本「${rawMax}」格式无效（示例：${currentVer}）`, `Invalid end version "${rawMax}" (e.g. ${currentVer})`),
        )
        continue
      }
      const intervalStart = rawMin || minVer
      const intervalEnd = rawMax || currentVer
      if (compareWasmlineVersions(intervalStart, intervalEnd) > 0) {
        addError(
          strategy,
          t(
            `区间「${strategy}」起始版本大于结束版本`,
            `Range "${strategy}" has start version greater than end version`,
          ),
        )
        continue
      }

      let matchedCount = 0
      for (let i = 0; i < ranges.length; i += 1) {
        const range = ranges[i]
        const nextStart = ranges[i + 1]?.fromWasmlineVersion
        const afterStart = compareWasmlineVersions(range.fromWasmlineVersion, intervalEnd) <= 0
        const beforeEnd = nextStart
          ? compareWasmlineVersions(nextStart, intervalStart) > 0
          : compareWasmlineVersions(currentVer, intervalStart) >= 0
        if (afterStart && beforeEnd) {
          selected.add(range.aotGeneration)
          matchedCount += 1
        }
      }
      if (matchedCount === 0) {
        addError(
          strategy,
          t(
            `区间「${strategy}」未匹配任何兼容代际（当前支持 ${minVer} ~ ${currentVer}）`,
            `Range "${strategy}" matched no catalog generation (supported: ${minVer} ~ ${currentVer})`,
          ),
        )
      }
      continue
    }

    if (strategy.includes(':')) {
      const parts = strategy.split(':')
      const anchorName = parts[0]
      if (!['current', 'latest', 'earliest'].includes(anchorName) || parts.length < 2) {
        addError(
          strategy,
          t(
            `窗口表达式「${strategy}」锚点无效，请使用 latest:before=1 或 earliest:after=1`,
            `Invalid window anchor in "${strategy}"; use latest:before=1 or earliest:after=1`,
          ),
        )
        continue
      }
      let before = 0
      let after = 0
      let badClause = false
      for (const clause of parts.slice(1)) {
        if (/^before=\d+$/.test(clause)) {
          before = Number.parseInt(clause.slice(7), 10)
        } else if (/^after=\d+$/.test(clause)) {
          after = Number.parseInt(clause.slice(6), 10)
        } else if (/^\d+$/.test(clause)) {
          after = Number.parseInt(clause, 10)
        } else {
          badClause = true
          break
        }
      }
      if (badClause) {
        addError(
          strategy,
          t(
            `窗口表达式「${strategy}」参数无效，应为 before=N 或 after=N`,
            `Invalid window modifier in "${strategy}"; expected before=N or after=N`,
          ),
        )
        continue
      }
      const anchor = anchorName === 'earliest' ? 0 : ranges.length - 1
      const start = Math.max(0, anchor - before)
      const end = Math.min(ranges.length - 1, anchor + after)
      for (let i = start; i <= end; i += 1) {
        selected.add(ranges[i].aotGeneration)
      }
      continue
    }

    if (!isValidWasmlineVersion(strategy)) {
      addError(
        strategy,
        t(
          `无法识别的版本或策略「${strategy}」（示例：${minVer}、${minVer}..${currentVer}、latest:before=1）`,
          `Unrecognized version or strategy "${strategy}" (e.g. ${minVer}, ${minVer}..${currentVer}, latest:before=1)`,
        ),
      )
      continue
    }

    let matchedGen: number | null = null
    for (let i = 0; i < ranges.length; i += 1) {
      const range = ranges[i]
      const nextStart = ranges[i + 1]?.fromWasmlineVersion
      const afterStart = compareWasmlineVersions(strategy, range.fromWasmlineVersion) >= 0
      const beforeNext = nextStart ? compareWasmlineVersions(strategy, nextStart) < 0 : true
      if (afterStart && beforeNext) {
        matchedGen = range.aotGeneration
        break
      }
    }
    if (matchedGen === null) {
      addError(
        strategy,
        t(
          `版本「${strategy}」超出当前 catalog 支持范围（最早 ${minVer}）`,
          `Version "${strategy}" is outside the catalog range (minimum: ${minVer})`,
        ),
      )
    } else {
      selected.add(matchedGen)
    }
  }

  const sortedGens = [...selected].sort((a, b) => a - b)
  const matchedRanges = ranges.filter((r) => selected.has(r.aotGeneration))
  return {
    valid: errors.length === 0 && sortedGens.length > 0,
    generations: sortedGens,
    ranges: matchedRanges,
    error: errors[0] || null,
    invalidTokens,
  }
}

export function rangeVersionSpan(
  ranges: CatalogRange[],
  index: number,
  currentVersion?: string,
): string {
  const current = ranges[index]
  if (!current) return ''
  const next = ranges[index + 1]
  if (next) return `${current.fromWasmlineVersion} ~ <${next.fromWasmlineVersion}`
  if (currentVersion && currentVersion !== current.fromWasmlineVersion) {
    return `${current.fromWasmlineVersion} ~ ${currentVersion}`
  }
  return `${current.fromWasmlineVersion}+`
}
