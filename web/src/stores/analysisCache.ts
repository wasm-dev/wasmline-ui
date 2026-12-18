let current: any = null

export function setCachedAnalysis(value: any) {
  current = value
}

export function getCachedAnalysis() {
  return current
}
