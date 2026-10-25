<script lang="ts">
  import { useQueryClient } from '@tanstack/svelte-query'
  import { BottomSheet, Button, Input, PriceInput, Textarea, toasts, haptic } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage, fieldMessage, ApiError } from '#lib/api'
  import { keys, type Listing } from '#lib/queries'
  import { dzd } from '#lib/format'
  import { askPushOnce } from '#lib/push'

  // Pre-order, Inspection Request or inquiry on a Listing.
  let {
    listing,
    type = $bindable(),
  }: { listing: Listing; type: 'pre_order' | 'inspection' | 'inquiry' | null } = $props()

  let quantity = $state<number | null>(null)
  let price = $state<number | null>(null)
  $effect(() => {
    if (open && price == null && listing.price?.unit === 'per_kg')
      price = listing.price.dzd_centimes
  })
  let date = $state('')
  let note = $state('')
  let busy = $state(false)
  let errors = $state<Record<string, string | undefined>>({})
  const qc = useQueryClient()

  let open = $state(false)
  $effect(() => {
    open = type != null
  })
  $effect(() => {
    if (!open) type = null
  })

  const title = $derived(
    type === 'pre_order'
      ? m.pre_order_title()
      : type === 'inspection'
        ? m.inspection_title()
        : m.inquiry_title(),
  )

  async function submit() {
    errors = {}
    busy = true
    try {
      const n = note.trim() || null
      const path = { params: { path: { id: listing.id } } }
      if (type === 'pre_order') {
        await unwrap(
          api.POST('/v1/listings/{id}/pre-orders', {
            ...path,
            body: { quantity_kg: Number(quantity), price_per_kg_centimes: price ?? 0, note: n },
          }),
        )
      } else if (type === 'inspection') {
        await unwrap(
          api.POST('/v1/listings/{id}/inspection-requests', {
            ...path,
            body: { proposed_date: date || null, note: n },
          }),
        )
      } else {
        await unwrap(api.POST('/v1/listings/{id}/inquiries', { ...path, body: { note: n } }))
      }
      haptic('success')
      void askPushOnce()
      toasts.show(m.request_sent(), 'success')
      qc.invalidateQueries({ queryKey: keys.outgoing })
      open = false
    } catch (e) {
      if (e instanceof ApiError && Object.keys(e.fields).length)
        errors = Object.fromEntries(Object.entries(e.fields).map(([k, v]) => [k, fieldMessage(v)]))
      else toasts.show(errorMessage(e), 'error')
    } finally {
      busy = false
    }
  }
</script>

<BottomSheet bind:open {title}>
  <div class="flex flex-col gap-4">
    {#if type === 'pre_order'}
      <Input
        id="qty"
        label={m.pre_order_quantity()}
        type="number"
        inputmode="numeric"
        min="1"
        bind:value={quantity}
        error={errors.quantity_kg}
      />
      <PriceInput
        id="ppk"
        label={m.pre_order_price()}
        bind:centimes={price}
        error={errors.price_per_kg_centimes}
      />
      {#if quantity && price}<p class="text-primary font-semibold">
          {m.pre_order_total({ total: dzd(Number(quantity) * price) })}
        </p>{/if}
    {:else if type === 'inspection'}
      <Input
        id="date"
        label={m.inspection_date()}
        type="date"
        bind:value={date}
        error={errors.proposed_date}
      />
    {/if}
    <Textarea id="note" label={m.field_note()} rows={3} bind:value={note} error={errors.note} />
  </div>
  {#snippet footer()}
    <Button
      block
      size="lg"
      loading={busy}
      disabled={type === 'pre_order' && (!quantity || !price)}
      onclick={submit}>{m.action_submit()}</Button
    >
  {/snippet}
</BottomSheet>
