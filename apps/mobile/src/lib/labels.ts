// Enum values → translated labels, and price/place text for cards.
import type { Schemas } from '@mfb/api-client'
import { m } from '#lib/paraglide/messages.js'
import { dzd } from './format'

type Fn = () => string
const pick = <K extends string>(table: Record<K, Fn>, k: K | null | undefined) =>
  k ? (table[k]?.() ?? k) : ''

export const kindLabel = (k: Schemas['Kind'] | string) =>
  pick(
    { crop: m.kind_crop_one, land: m.kind_land_one, equipment: m.kind_equipment_one } as Record<
      string,
      Fn
    >,
    k,
  )
export const intentLabel = (k: Schemas['Intent'] | string) =>
  pick({ offer: m.intent_offer, wanted: m.intent_wanted } as Record<string, Fn>, k)
export const dealLabel = (k: Schemas['DealType'] | null | undefined) =>
  pick({ sale: m.deal_sale, rent: m.deal_rent, partnership: m.deal_partnership }, k)
export const stageLabel = (k: Schemas['CropStage'] | null | undefined) =>
  pick(
    {
      seeds: m.stage_seeds,
      growth: m.stage_growth,
      flowering: m.stage_flowering,
      ready: m.stage_ready,
      harvested: m.stage_harvested,
    },
    k,
  )
export const conditionLabel = (k: Schemas['Condition'] | null | undefined) =>
  pick(
    {
      new: m.condition_new,
      used_good: m.condition_used_good,
      used_fair: m.condition_used_fair,
      needs_repair: m.condition_needs_repair,
    },
    k,
  )
export const statusLabel = (s: string) =>
  pick(
    {
      pending: m.status_pending,
      approved: m.status_approved,
      rejected: m.status_rejected,
      archived: m.status_archived,
      accepted: m.status_accepted,
      completed: m.status_completed,
      cancelled: m.status_cancelled,
      requested: m.status_requested,
      active: m.status_active,
      declined: m.status_declined,
      ended: m.status_ended,
    } as Record<string, Fn>,
    s,
  )
export const requestTypeLabel = (t: Schemas['RequestType'] | string) =>
  pick(
    {
      pre_order: m.request_pre_order,
      inspection: m.request_inspection,
      inquiry: m.request_inquiry,
    } as Record<string, Fn>,
    t,
  )

const UNITS: Record<Schemas['PriceUnit'], () => string> = {
  per_kg: m.unit_per_kg,
  total: () => '',
  per_month: m.unit_per_month,
  per_day: m.unit_per_day,
  per_hectare: m.unit_per_hectare,
}
export const unitLabel = (u: Schemas['PriceUnit']) => UNITS[u]()

export function priceText(p: Schemas['Price'] | null | undefined, negotiable = false): string {
  if (!p) return m.price_on_request()
  return `${dzd(p.dzd_centimes)}${UNITS[p.unit]()}${negotiable ? ` · ${m.price_negotiable()}` : ''}`
}

/** Inbox line for a notification. */
export function notificationText(n: Schemas['Notification']): string {
  const p = n.payload as Record<string, string | number | undefined>
  const s = (k: string) => String(p[k] ?? '')
  switch (n.type) {
    case 'mandate_requested':
      return m.notif_mandate_requested()
    case 'mandate_accepted':
      return m.notif_mandate_accepted()
    case 'mandate_declined':
      return m.notif_mandate_declined()
    case 'mandate_ended':
      return m.notif_mandate_ended()
    case 'listing_approved':
      return m.notif_listing_approved({ title: s('title') })
    case 'listing_rejected':
      return m.notif_listing_rejected({ title: s('title'), reason: s('reason') })
    case 'request_received':
      return `${m.notif_request_received()} · ${requestTypeLabel(s('request_type'))}`
    case 'request_accepted':
      return m.notif_request_accepted()
    case 'request_rejected':
      return m.notif_request_rejected()
    case 'request_cancelled':
      return m.notif_request_cancelled()
    case 'request_completed':
      return m.notif_request_completed()
    case 'review_received':
      return m.notif_review_received()
    case 'app_update_available':
      return m.notif_app_update_available({ version: s('version_name') })
    default:
      return m.notif_unknown()
  }
}

/** In-app route for a notification (same rules as the push deep link). */
export function notificationLink(n: Schemas['Notification']): string {
  const p = n.payload as Record<string, string | undefined>
  if (n.type.startsWith('request_')) return `/requests/${p.request_id}`
  if (n.type.startsWith('listing_')) return `/listings/${p.listing_id}`
  if (n.type.startsWith('mandate_')) return '/mandates'
  if (n.type === 'review_received') return '/profile'
  if (n.type === 'app_update_available') return '/update'
  return '/inbox'
}
