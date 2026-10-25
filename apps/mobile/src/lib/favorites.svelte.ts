// Saved Listings, kept on the device only (plan 10.5).
import type { ListingSummary } from './queries'
import { kv } from './kv'

class Favorites {
  items = $state<ListingSummary[]>([])
  #loaded = kv.get<ListingSummary[]>('favorites').then((v) => (this.items = v ?? []))

  has(id: string) {
    return this.items.some((l) => l.id === id)
  }
  async toggle(l: ListingSummary) {
    await this.#loaded
    this.items = this.has(l.id)
      ? this.items.filter((x) => x.id !== l.id)
      : [
          {
            ...l,
            ...('media' in l
              ? { cover: (l as { media: ListingSummary['cover'][] }).media[0] ?? null }
              : {}),
          },
          ...this.items,
        ]
    await kv.set('favorites', $state.snapshot(this.items))
  }
}

export const favorites = new Favorites()
