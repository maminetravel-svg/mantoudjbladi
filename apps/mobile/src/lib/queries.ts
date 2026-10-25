// Query keys and fetchers shared by screens.
import { createQuery, createInfiniteQuery } from '@tanstack/svelte-query'
import type { Schemas } from '@mfb/api-client'
import type { paths } from '@mfb/api-client/schema'
import { api, unwrap } from './api'
import { prefs } from './prefs.svelte'

export type ListingSummary = Schemas['ListingSummary']
export type Listing = Schemas['Listing']
export type SearchParams = NonNullable<paths['/v1/listings']['get']['parameters']['query']>

export const keys = {
  listings: (q: SearchParams) => ['listings', 'search', q] as const,
  listing: (id: string) => ['listings', 'one', id] as const,
  mine: ['listings', 'mine'] as const,
  incoming: ['requests', 'incoming'] as const,
  outgoing: ['requests', 'outgoing'] as const,
  mandates: ['mandates', 'me'] as const,
  myFarmers: ['farmers', 'mine'] as const,
  farmer: (id: string) => ['farmers', 'one', id] as const,
  unread: ['notifications', 'unread'] as const,
  notifications: ['notifications', 'list'] as const,
  me: ['me'] as const,
}

export const searchListings = (q: () => SearchParams) =>
  createInfiniteQuery(() => ({
    queryKey: keys.listings(q()),
    queryFn: ({ pageParam }) =>
      unwrap(
        api.GET('/v1/listings', { params: { query: { ...q(), cursor: pageParam, limit: 20 } } }),
      ),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: (last) => last.next_cursor ?? undefined,
  }))

export const listingQuery = (id: () => string) =>
  createQuery(() => ({
    queryKey: keys.listing(id()),
    queryFn: () => unwrap(api.GET('/v1/listings/{id}', { params: { path: { id: id() } } })),
  }))

export const myListings = () =>
  createQuery(() => ({
    queryKey: keys.mine,
    queryFn: () => unwrap(api.GET('/v1/listings/mine', { params: { query: { limit: 50 } } })),
  }))

export const incomingRequests = () =>
  createQuery(() => ({
    queryKey: keys.incoming,
    queryFn: () => unwrap(api.GET('/v1/requests/incoming', { params: { query: { limit: 50 } } })),
  }))

export const outgoingRequests = () =>
  createQuery(() => ({
    queryKey: keys.outgoing,
    queryFn: () => unwrap(api.GET('/v1/requests/outgoing', { params: { query: { limit: 50 } } })),
  }))

export const myMandates = () =>
  createQuery(() => ({
    queryKey: keys.mandates,
    queryFn: () => unwrap(api.GET('/v1/mandates/me')),
  }))

export const myFarmers = () =>
  createQuery(() => ({
    queryKey: keys.myFarmers,
    queryFn: () => unwrap(api.GET('/v1/agents/me/farmers', { params: { query: { limit: 50 } } })),
  }))

export const unreadCount = () =>
  createQuery(() => ({
    queryKey: keys.unread,
    queryFn: () => unwrap(api.GET('/v1/notifications/unread-count')),
    refetchInterval: 60_000,
  }))

const catalogKey = (kind: 'crop' | 'equipment') => ['catalog', kind, prefs.locale] as const
export const cropTypes = () =>
  createQuery(() => ({
    queryKey: catalogKey('crop'),
    queryFn: () => unwrap(api.GET('/v1/catalog/crop-types')),
    staleTime: 60 * 60_000,
  }))
export const equipmentTypes = () =>
  createQuery(() => ({
    queryKey: catalogKey('equipment'),
    queryFn: () => unwrap(api.GET('/v1/catalog/equipment-types')),
    staleTime: 60 * 60_000,
  }))
