import { createQuery } from '@tanstack/svelte-query'
import type { Schemas } from '@mfb/api-client'
import { api, unwrap } from './api'
import { prefs } from './prefs.svelte'

export type Wilaya = Schemas['Wilaya']
export type Commune = Schemas['Commune']

const DAY = 24 * 60 * 60_000

export const wilayasQuery = () =>
  createQuery(() => ({
    queryKey: ['geo', 'wilayas'],
    queryFn: () => unwrap(api.GET('/v1/geo/wilayas')),
    staleTime: DAY,
  }))

export const communesQuery = (code: () => number | null | undefined) =>
  createQuery(() => ({
    queryKey: ['geo', 'communes', code()],
    queryFn: () =>
      unwrap(api.GET('/v1/geo/wilayas/{code}/communes', { params: { path: { code: code()! } } })),
    enabled: !!code(),
    staleTime: DAY,
  }))

/** "Blida" / "البليدة" for a name pair in the current locale. */
export const placeName = (p: { name_ar: string; name_fr: string }) =>
  prefs.locale === 'ar' ? p.name_ar : p.name_fr

/** Wilaya name by code from a loaded list, with the code as fallback. */
export function wilayaName(list: Wilaya[] | undefined, code: number | null | undefined): string {
  const w = list?.find((x) => x.code === code)
  return w ? placeName(w) : code ? String(code) : ''
}
