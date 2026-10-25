// Fails when ar/fr catalogs differ in keys, a message is empty, or parameters don't match.
import ar from '../messages/ar.json'
import fr from '../messages/fr.json'

const params = (s: string) =>
  [...s.matchAll(/\{(\w+)\}/g)]
    .map((x) => x[1])
    .sort()
    .join(',')
const problems: string[] = []
const a = ar as Record<string, string>
const f = fr as Record<string, string>
for (const k of new Set([...Object.keys(a), ...Object.keys(f)])) {
  if (k === '$schema') continue
  if (!(k in a)) problems.push(`missing in ar: ${k}`)
  else if (!(k in f)) problems.push(`missing in fr: ${k}`)
  else if (!a[k].trim() || !f[k].trim()) problems.push(`empty: ${k}`)
  else if (params(a[k]) !== params(f[k])) problems.push(`params differ: ${k}`)
}
if (problems.length) {
  console.error(problems.join('\n'))
  process.exit(1)
}
console.log(`i18n ok: ${Object.keys(a).length - 1} messages`)
