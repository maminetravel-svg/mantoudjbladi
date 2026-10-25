// WCAG AA check (≥ 4.5:1) for every semantic text/background pair, light and dark (plan 9.1).
import { readFileSync } from 'node:fs'
import { parse, wcagContrast } from 'culori'

const css = readFileSync(new URL('../theme.css', import.meta.url), 'utf8')
const block = (re: RegExp) =>
  Object.fromEntries(
    [...(css.match(re)?.[1] ?? '').matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [
      m[1],
      m[2].trim(),
    ]),
  )
const light = block(/@theme \{([\s\S]*?)\n\}/)
const dark = { ...light, ...block(/:root\[data-theme='dark'\] \{([\s\S]*?)\n {2}\}/) }

function resolve(vars: Record<string, string>, name: string): string {
  let v = vars[name]
  for (let i = 0; v?.startsWith('var(') && i < 5; i++) v = vars[v.slice(6, -1)]
  if (!v) throw new Error(`unknown token ${name}`)
  return v
}

const pairs: [string, string][] = [
  ['color-text', 'color-bg'],
  ['color-text', 'color-surface'],
  ['color-text', 'color-surface-sunken'],
  ['color-text-muted', 'color-bg'],
  ['color-text-muted', 'color-surface'],
  ['color-on-primary', 'color-primary'],
  ['color-on-primary-soft', 'color-primary-soft'],
  ['color-primary', 'color-surface'],
  ['color-on-accent', 'color-accent'],
  ['color-danger', 'color-surface'],
  ['color-danger', 'color-danger-soft'],
  ['color-success', 'color-success-soft'],
  ['color-warning', 'color-warning-soft'],
  ['color-info', 'color-info-soft'],
]

let failed = 0
for (const [theme, vars] of [
  ['light', light],
  ['dark', dark],
] as const) {
  for (const [fg, bg] of pairs) {
    const ratio = wcagContrast(parse(resolve(vars, fg))!, parse(resolve(vars, bg))!)
    if (ratio < 4.5) {
      failed++
      console.error(`${theme}: ${fg} on ${bg} = ${ratio.toFixed(2)} (< 4.5)`)
    }
  }
}
if (failed) process.exit(1)
console.log(`contrast ok: ${pairs.length * 2} pairs ≥ 4.5:1`)
