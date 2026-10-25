import { describe, expect, it } from 'vitest'
import { readSse } from './sse'

const res = (chunks: string[]) =>
  new Response(
    new ReadableStream({
      start(c) {
        chunks.forEach((s) => c.enqueue(new TextEncoder().encode(s)))
        c.close()
      },
    }),
  )

describe('readSse', () => {
  it('parses events split across chunks', async () => {
    const out = []
    for await (const e of readSse(
      res(['event: delta\ndata: {"text":"he', 'llo"}\n\nevent: done\ndata: {}\n\n']),
    ))
      out.push(e)
    expect(out).toEqual([
      { event: 'delta', data: '{"text":"hello"}' },
      { event: 'done', data: '{}' },
    ])
  })
})
