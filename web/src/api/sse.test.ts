import { describe, expect, it } from 'vitest'
import { createEventParser, type TextEvent } from './sse'

describe('SSE text framing', () => {
  it('joins data fields and retains whitespace and repeated events', () => {
    const events: TextEvent[] = []
    const parser = createEventParser((event) => events.push(event))
    parser.feed('event: log\ndata:  indented  \ndata: second\n\nevent: log\ndata: repeat\n\ndata: repeat\n\n')
    expect(events.map((event) => event.data)).toEqual([' indented  \nsecond', 'repeat', 'repeat'])
    expect(events.map((event) => event.event)).toEqual(['log', 'log', 'message'])
  })
  it('handles CRLF split across chunks', () => {
    const events: TextEvent[] = []
    const parser = createEventParser((event) => events.push(event))
    for (const chunk of ['event: lo', 'g\r', '\ndata: hello\r', '\n\r', '\n']) parser.feed(chunk)
    expect(events).toEqual([{ event: 'log', data: 'hello', id: undefined }])
  })
  it('ignores comments, retry and unknown fields', () => {
    const events: TextEvent[] = []
    const parser = createEventParser((event) => events.push(event))
    parser.feed(': keepalive\nretry: 1000\nunknown: x\n\nid: 12\ndata: value\n\n')
    expect(events).toEqual([{ event: 'message', data: 'value', id: '12' }])
  })
  it('dispatches an empty data field but not an unfinished event', () => {
    const values: string[] = []
    const parser = createEventParser((event) => values.push(event.data))
    parser.feed('data:\n\ndata: incomplete')
    parser.finish()
    expect(values).toEqual([''])
  })
  it('handles standalone CR endings at EOF', () => {
    const values: string[] = []
    const parser = createEventParser((event) => values.push(event.data))
    parser.feed('data: complete\r\r')
    parser.finish()
    expect(values).toEqual(['complete'])
  })
})
