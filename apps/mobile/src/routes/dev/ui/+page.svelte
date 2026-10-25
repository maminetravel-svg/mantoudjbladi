<script lang="ts">
  import { page } from '$app/state'
  import { Heart, Plus } from '@lucide/svelte'
  import * as ui from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { prefs } from '#lib/prefs.svelte'

  // ?theme=dark&lang=fr selects the combination (used by screenshot tests).
  const q = page.url.searchParams
  $effect(() => {
    const lang = q.get('lang')
    if (lang === 'ar' || lang === 'fr') prefs.setLocale(lang)
    const theme = q.get('theme')
    if (theme === 'light' || theme === 'dark') prefs.setTheme(theme)
  })

  let phone = $state('0550123456')
  let otp = $state('123')
  let text = $state('')
  let price = $state<number | null>(250000)
  let tab = $state<'a' | 'b'>('a')
  let sheet = $state(false)
  let dialog = $state(false)
  let wilaya = $state<number | null>(9)
  const wilayas = [
    { code: 9, name: 'Blida' },
    { code: 16, name: 'Alger' },
  ]
</script>

<ui.TopAppBar title={m.dev_ui_title()} />
<div class="flex flex-col gap-6 p-4 pb-24">
  <section class="flex flex-wrap gap-2">
    <ui.Button>{m.action_save()}</ui.Button>
    <ui.Button variant="secondary">{m.action_edit()}</ui.Button>
    <ui.Button variant="ghost">{m.action_cancel()}</ui.Button>
    <ui.Button variant="danger">{m.action_delete()}</ui.Button>
    <ui.Button variant="accent">{m.cta_pre_order()}</ui.Button>
    <ui.Button loading>{m.state_loading()}</ui.Button>
    <ui.IconButton label={m.favorite_add()} tone="soft"><Heart /></ui.IconButton>
  </section>
  <section class="flex flex-wrap gap-2">
    <ui.Badge tone="primary">{m.kind_crop_one()}</ui.Badge><ui.Badge tone="accent"
      >{m.intent_wanted()}</ui.Badge
    >
    {#each ['pending', 'approved', 'rejected', 'completed'] as s (s)}<ui.StatusPill
        status={s}
        label={s}
      />{/each}
    <ui.Chip selected>{m.filter_all()}</ui.Chip><ui.Chip>{m.kind_land()}</ui.Chip>
  </section>
  <ui.Tabs
    bind:value={tab}
    tabs={[
      { key: 'a', label: m.requests_incoming(), count: 3 },
      { key: 'b', label: m.requests_outgoing() },
    ]}
  />
  <ui.Input id="t" label={m.field_title()} bind:value={text} hint={m.field_youtube_hint()} />
  <ui.Input id="e" label={m.field_display_name()} value="x" error={m.field_length()} />
  <ui.PhoneInput id="p" label={m.login_phone_label()} bind:value={phone} />
  <ui.OtpInput label={m.verify_title()} bind:value={otp} />
  <ui.PriceInput id="pr" label={m.field_price()} bind:centimes={price} />
  <ui.Combobox
    id="w"
    label={m.field_wilaya()}
    items={wilayas}
    key={(w) => w.code}
    text={(w) => w.name}
    bind:value={wilaya}
    placeholder={m.select_placeholder()}
    searchPlaceholder={m.search_placeholder()}
    emptyText={m.nothing_found()}
  />
  <ui.Stepper steps={['1', '2', '3', '4']} current={1} label="stepper" />
  <ui.Card
    ><div class="flex items-center gap-3">
      <ui.Avatar name="Karim Benali" /><ui.RatingStars value={4} label="4/5" />
    </div></ui.Card
  >
  <ui.ListingCard href="#" title="Tomates de Blida" price="80 DA/kg" place="Blida">
    {#snippet badges()}<ui.Badge tone="primary">{m.kind_crop_one()}</ui.Badge>{/snippet}
  </ui.ListingCard>
  <ui.ContactActions
    callUrl="tel:+213550000000"
    whatsappUrl="#"
    callLabel={m.action_call()}
    whatsappLabel={m.action_whatsapp()}
  />
  <div class="flex flex-col gap-2">
    <ui.Skeleton class="h-4 w-2/3" /><ui.Skeleton class="h-4 w-1/2" />
  </div>
  <ui.EmptyState title={m.inbox_empty()} kind="inbox"
    >{#snippet action()}<ui.Button size="sm"><Plus size={16} />{m.photo_add()}</ui.Button
      >{/snippet}</ui.EmptyState
  >
  <div class="flex gap-2">
    <ui.Button variant="secondary" onclick={() => (sheet = true)}>BottomSheet</ui.Button>
    <ui.Button variant="secondary" onclick={() => (dialog = true)}>Dialog</ui.Button>
    <ui.Button variant="secondary" onclick={() => ui.toasts.show(m.profile_saved(), 'success')}
      >Toast</ui.Button
    >
  </div>
</div>
<ui.BottomSheet bind:open={sheet} title={m.review_title()}><p>{m.about_text()}</p></ui.BottomSheet>
<ui.Dialog bind:open={dialog} title={m.listing_archive()}
  >{m.listing_archive_confirm()}{#snippet actions()}<ui.Button onclick={() => (dialog = false)}
      >{m.action_close()}</ui.Button
    >{/snippet}</ui.Dialog
>
