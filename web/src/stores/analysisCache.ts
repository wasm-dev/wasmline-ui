import type { AnalysisReport } from '../api/types'

// A bounded in-memory handoff between artifacts and the analyzer. No file
// contents or credentials are serialized into browser storage.
let current: AnalysisReport | null = null
export function setCachedAnalysis(value: AnalysisReport) { current = value }
export function getCachedAnalysis(): AnalysisReport | null { return current }
export function clearCachedAnalysis() { current = null }
