// Latency check for list endpoints (plan 05 acceptance: p95 < 50 ms at 10k listings).
// Run the API with APP_ENV=test on :8089 against a DB with ~10k approved listings, then: bun run server/scripts/bench-listings.ts
const base = 'http://127.0.0.1:8089/v1'
const endpoints = {
  'feed (recent)': '/listings?limit=20',
  'feed page 50': '', // filled below
  'filter wilaya+kind': '/listings?wilaya_code=16&kind=crop&intent=offer',
  'full-text q': '/listings?q=dattes',
  'typo q (trigram)': '/listings?q=Pomes%20de%20tere',
  'nearest + radius': '/listings?lat=36.7&lng=3.0&sort=nearest&radius_km=100',
  'price sort': '/listings?sort=price_asc&crop_type_id=3',
  'map bbox': '/listings/map?bbox=0,34,5,37',
}
// a deep cursor
let cursor = ''
for (let i = 0; i < 50; i++) {
  const r = await (await fetch(`${base}/listings?limit=20${cursor ? `&cursor=${cursor}` : ''}`)).json()
  cursor = r.next_cursor
}
endpoints['feed page 50'] = `/listings?limit=20&cursor=${cursor}`

for (const [name, path] of Object.entries(endpoints)) {
  const times: number[] = []
  const N = 200, C = 10
  let next = 0
  await Promise.all(Array.from({ length: C }, async () => {
    while (next < N) {
      next++
      const t = performance.now()
      const res = await fetch(base + path)
      await res.arrayBuffer()
      if (!res.ok) throw new Error(`${name}: ${res.status}`)
      times.push(performance.now() - t)
    }
  }))
  times.sort((a, b) => a - b)
  const p = (q: number) => times[Math.floor(q * (times.length - 1))].toFixed(1)
  console.log(`${name.padEnd(22)} p50 ${p(0.5).padStart(6)} ms   p95 ${p(0.95).padStart(6)} ms`)
}
