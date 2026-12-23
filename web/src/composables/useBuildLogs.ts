import { computed, onScopeDispose, ref, watch, type Ref } from 'vue'
import { errorMessage, streamBuildLogs } from '../api/client'
import { t } from '../i18n'

const MAX_LINES = 10_000
const MAX_CHARACTERS = 2 * 1024 * 1024
export type LogConnection = 'idle' | 'connecting' | 'live' | 'closed' | 'error'

export function useBuildLogs(jobId: Ref<string>, active: Ref<boolean>, snapshot: Ref<string>) {
  const lines = ref<string[]>([])
  const connection = ref<LogConnection>('idle')
  const error = ref('')
  const omitted = ref(0)
  let characters = 0
  let controller: AbortController | undefined
  let retryTimer: ReturnType<typeof setTimeout> | undefined
  let revision = 0
  let attempts = 0
  let lastEventId: string | undefined
  let streamFinished = false
  let disposed = false

  function clear() { lines.value = []; characters = 0; omitted.value = 0; lastEventId = undefined }
  function append(value: string) {
    for (const raw of value.split('\n')) {
      const line = raw.length > MAX_CHARACTERS ? raw.slice(-MAX_CHARACTERS) : raw
      if (line.length !== raw.length) omitted.value++
      lines.value.push(line)
      characters += line.length + 1
      while (lines.value.length > MAX_LINES || (characters > MAX_CHARACTERS && lines.value.length > 1)) {
        characters -= (lines.value.shift()?.length || 0) + 1
        omitted.value++
      }
    }
  }
  function useSnapshot() { clear(); if (snapshot.value) append(snapshot.value) }
  function stop() {
    revision++
    controller?.abort()
    controller = undefined
    clearTimeout(retryTimer)
    retryTimer = undefined
  }
  function connect() {
    stop()
    if (disposed || !jobId.value || !active.value) return
    const id = jobId.value
    const current = revision
    const ownController = new AbortController()
    controller = ownController
    connection.value = 'connecting'
    streamFinished = false
    const resuming = Boolean(lastEventId)
    let first = !resuming
    void streamBuildLogs(
      id,
      (line, eventId) => {
        if (current !== revision || disposed) return
        if (first) { clear(); first = false }
        if (eventId) lastEventId = eventId
        append(line)
        connection.value = 'live'
        error.value = ''
        attempts = 0
      },
      ownController.signal,
      {
        lastEventId,
        onDone: () => {
          if (current !== revision || disposed) return
          streamFinished = true
          connection.value = 'closed'
          error.value = ''
        },
      },
    ).then(() => {
      if (current === revision && !disposed && active.value && !streamFinished) {
        reconnect(t('日志连接已结束，正在重新连接', 'Log connection ended. Reconnecting…'))
      }
    }).catch((cause) => {
      if (current !== revision || disposed || ownController.signal.aborted) return
      reconnect(t(`日志连接失败：${errorMessage(cause)}`, `Log connection failed: ${errorMessage(cause)}`))
    })
  }
  function reconnect(message: string) {
    connection.value = 'error'
    error.value = message
    if (lines.value.length === 0) useSnapshot()
    const delay = Math.min(30_000, 1000 * 2 ** Math.min(attempts++, 5))
    retryTimer = setTimeout(connect, delay)
  }
  function reload() {
    attempts = 0
    lastEventId = undefined
    if (active.value) connect()
    else { stop(); useSnapshot(); connection.value = 'closed'; error.value = '' }
  }

  watch([jobId, active], ([id, running], previous) => {
    if (!previous || id !== previous[0]) { stop(); clear(); attempts = 0; error.value = '' }
    if (running) connect()
    else { stop(); useSnapshot(); connection.value = id ? 'closed' : 'idle'; error.value = '' }
  }, { immediate: true })
  watch(snapshot, () => { if (!active.value) useSnapshot() })
  onScopeDispose(() => { disposed = true; stop() })
  return { lines, connection, error, omitted, text: computed(() => lines.value.join('\n')), reload }
}
