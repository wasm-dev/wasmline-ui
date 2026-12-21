export interface TextEvent { event: string; data: string; id?: string }

// SSE fields can cross transport chunks. Only a blank line dispatches an event.
export function createEventParser(onEvent: (event: TextEvent) => void) {
  let buffer = ''
  let event = ''
  let id: string | undefined
  let data: string[] = []
  let hasData = false

  function line(raw: string) {
    if (raw === '') {
      if (hasData) onEvent({ event: event || 'message', data: data.join('\n'), id })
      event = ''
      data = []
      hasData = false
      return
    }
    if (raw.startsWith(':')) return
    const colon = raw.indexOf(':')
    const field = colon < 0 ? raw : raw.slice(0, colon)
    let value = colon < 0 ? '' : raw.slice(colon + 1)
    if (value.startsWith(' ')) value = value.slice(1)
    if (field === 'data') { data.push(value); hasData = true }
    else if (field === 'event') event = value
    else if (field === 'id' && !value.includes('\0')) id = value
  }

  return {
    feed(chunk: string) {
      buffer += chunk
      let index = 0
      while (index < buffer.length) {
        const char = buffer[index]
        if (char !== '\n' && char !== '\r') { index++; continue }
        if (char === '\r' && index === buffer.length - 1) break
        line(buffer.slice(0, index))
        const consumed = char === '\r' && buffer[index + 1] === '\n' ? index + 2 : index + 1
        buffer = buffer.slice(consumed)
        index = 0
      }
    },
    finish() {
      // A trailing CR is a line ending; unfinished events without a blank line
      // are discarded, as required by SSE framing.
      if (buffer.endsWith('\r')) line(buffer.slice(0, -1))
      buffer = ''
      data = []
      hasData = false
    },
  }
}
