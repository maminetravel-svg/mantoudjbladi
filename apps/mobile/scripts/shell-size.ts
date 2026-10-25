// Budget: initial JS for the app shell (start + app entry + root layout and their
// static imports) must stay ≤ 120 KB gzip. Run after `vite build`.
import { readFileSync } from 'node:fs'
import { gzipSync } from 'node:zlib'

const LIMIT = 120 * 1024
const dir = '.svelte-kit/output/client'
type Chunk = { file: string; imports?: string[]; isEntry?: boolean; src?: string }
const manifest: Record<string, Chunk> = JSON.parse(
  readFileSync(`${dir}/.vite/manifest.json`, 'utf8'),
)

const roots = Object.entries(manifest)
  .filter(
    ([k, c]) =>
      c.isEntry &&
      (/entry\/(start|app)/.test(c.file) ||
        /nodes\/0\./.test(c.file) ||
        k.endsWith('generated/client-optimized/nodes/0.js')),
  )
  .map(([k]) => k)
const seen = new Set<string>()
const walk = (k: string) => {
  if (seen.has(k) || !manifest[k]) return
  seen.add(k)
  manifest[k].imports?.forEach(walk)
}
roots.forEach(walk)

let total = 0
for (const k of seen) total += gzipSync(readFileSync(`${dir}/${manifest[k].file}`)).length
const kb = (n: number) => `${(n / 1024).toFixed(1)} KB`
console.log(`app shell: ${kb(total)} gzip across ${seen.size} chunks (limit ${kb(LIMIT)})`)
if (total > LIMIT) process.exit(1)
