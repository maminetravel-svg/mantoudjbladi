<script lang="ts">
  import { createMutation, useQueryClient } from '@tanstack/svelte-query'
  import type { Schemas } from '@mfb/api-client'
  import {
    BottomSheet,
    Button,
    Card,
    ContactActions,
    RatingStars,
    StatusPill,
    Textarea,
    haptic,
    toasts,
  } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { requestTypeLabel, statusLabel } from '#lib/labels'
  import { ago, dzd, number, date } from '#lib/format'

  let { r, incoming }: { r: Schemas['RequestView']; incoming: boolean } = $props()
  const qc = useQueryClient()
  type Action = 'accept' | 'reject' | 'complete' | 'cancel'

  const act = createMutation(() => ({
    mutationFn: (a: Action) =>
      unwrap(
        api.POST(`/v1/requests/{type}/{id}/${a}`, { params: { path: { type: r.type, id: r.id } } }),
      ),
    // Optimistic status change; rolled back on error.
    onMutate: async (a: Action) => {
      const key = ['requests', incoming ? 'incoming' : 'outgoing']
      await qc.cancelQueries({ queryKey: key })
      const prev = qc.getQueryData(key)
      const status = {
        accept: 'accepted',
        reject: 'rejected',
        complete: 'completed',
        cancel: 'cancelled',
      }[a]
      qc.setQueryData(
        key,
        (d: Schemas['Page_RequestView'] | undefined) =>
          d && { ...d, items: d.items.map((x) => (x.id === r.id ? { ...x, status } : x)) },
      )
      return { prev, key }
    },
    onError: (e, _a, ctx) => {
      if (ctx) qc.setQueryData(ctx.key, ctx.prev)
      toasts.show(errorMessage(e), 'error')
    },
    onSuccess: (_d, a) => {
      haptic()
      toasts.show(
        {
          accept: m.request_accepted_toast,
          reject: m.request_rejected_toast,
          complete: m.request_completed_toast,
          cancel: m.request_cancelled_toast,
        }[a](),
        'success',
      )
    },
    onSettled: () => qc.invalidateQueries({ queryKey: ['requests'] }),
  }))

  let reviewOpen = $state(false)
  let rating = $state(0)
  let comment = $state('')
  const review = createMutation(() => ({
    mutationFn: () =>
      unwrap(
        api.POST('/v1/reviews', {
          body: { request_type: r.type, request_id: r.id, rating, comment: comment.trim() || null },
        }),
      ),
    onSuccess: () => {
      reviewOpen = false
      toasts.show(m.review_sent(), 'success')
      qc.invalidateQueries({ queryKey: ['requests'] })
    },
    onError: (e) => toasts.show(errorMessage(e), 'error'),
  }))
</script>

<Card>
  <div class="flex items-start justify-between gap-2">
    <div class="min-w-0">
      <p class="text-text-muted text-sm">{requestTypeLabel(r.type)} · {ago(r.created_at)}</p>
      <a href="/listings/{r.listing_id}" class="block truncate font-semibold">{r.listing_title}</a>
      {#if incoming && r.from_name}<p class="text-sm">
          {m.request_from({ name: r.from_name })}
        </p>{/if}
    </div>
    <StatusPill status={r.status} label={statusLabel(r.status)} />
  </div>
  {#if r.quantity_kg && r.price_per_kg_centimes}
    <p class="text-primary mt-2 font-semibold">
      {m.request_quantity_price({
        quantity: number(r.quantity_kg),
        price: dzd(r.price_per_kg_centimes),
      })}
    </p>
  {/if}
  {#if r.proposed_date}<p class="mt-1 text-sm">
      {m.request_proposed_date({ date: date(r.proposed_date) })}
    </p>{/if}
  {#if r.note}<p class="bg-surface-sunken mt-2 rounded-sm p-2 text-sm">{r.note}</p>{/if}

  {#if r.contact && (r.status === 'accepted' || r.status === 'completed')}
    <p class="text-success mt-3 text-sm">
      {m.request_contact_hint()}{r.contact.name ? ` · ${r.contact.name}` : ''}
    </p>
    <div class="mt-2">
      <ContactActions
        callUrl={r.contact.call_url}
        whatsappUrl={r.contact.whatsapp_url}
        callLabel={m.action_call()}
        whatsappLabel={m.action_whatsapp()}
      />
    </div>
  {/if}

  <div class="mt-3 flex flex-wrap justify-end gap-2 empty:hidden">
    {#if r.status === 'pending' && incoming}
      <Button
        size="sm"
        variant="ghost"
        disabled={act.isPending}
        onclick={() => act.mutate('reject')}>{m.action_reject()}</Button
      >
      <Button size="sm" disabled={act.isPending} onclick={() => act.mutate('accept')}
        >{m.action_accept()}</Button
      >
    {:else if r.status === 'pending'}
      <Button
        size="sm"
        variant="ghost"
        disabled={act.isPending}
        onclick={() => act.mutate('cancel')}>{m.request_cancel()}</Button
      >
    {:else if r.status === 'accepted' && incoming}
      <Button
        size="sm"
        variant="secondary"
        disabled={act.isPending}
        onclick={() => act.mutate('complete')}>{m.request_complete()}</Button
      >
    {:else if r.status === 'completed' && !r.reviewed}
      <Button size="sm" variant="accent" onclick={() => (reviewOpen = true)}
        >{m.request_review()}</Button
      >
    {/if}
  </div>
</Card>

<BottomSheet bind:open={reviewOpen} title={m.review_title()}>
  <div class="flex flex-col items-center gap-4">
    <RatingStars value={rating} label={m.review_rating()} onrate={(n) => (rating = n)} />
    <div class="w-full">
      <Textarea id="review-{r.id}" label={m.review_comment()} rows={3} bind:value={comment} />
    </div>
  </div>
  {#snippet footer()}<Button
      block
      size="lg"
      disabled={!rating}
      loading={review.isPending}
      onclick={() => review.mutate()}>{m.action_submit()}</Button
    >{/snippet}
</BottomSheet>
