<script lang="ts">
  import { page } from '$app/state'
  import { BottomTabBar, type Tab } from '@mfb/ui'
  import {
    Home,
    Store,
    Inbox,
    User,
    ArrowLeftRight,
    Users,
    ShieldCheck,
    CloudOff,
  } from '@lucide/svelte'
  import { sync } from '#lib/sync/engine.svelte'
  import { m } from '#lib/paraglide/messages.js'
  import { session } from '#lib/session.svelte'
  import { unreadCount } from '#lib/queries'
  import UpdateGate from '#lib/components/UpdateGate.svelte'
  import { startPush } from '#lib/push'
  import { api, unwrap } from '#lib/api'
  import { onMount } from 'svelte'

  let { children } = $props()
  const unread = unreadCount()
  onMount(() => {
    void startPush()
    void session.refresh(() => unwrap(api.GET('/v1/me')))
  })

  const tabs = $derived.by((): Tab[] => {
    const t: Tab[] = [{ href: '/', label: m.tab_home(), icon: Home }]
    if (session.role === 'agent') t.push({ href: '/farmers', label: m.tab_farmers(), icon: Users })
    else if (session.role === 'farmer')
      t.push({ href: '/market', label: m.tab_market(), icon: Store })
    t.push({ href: '/requests', label: m.tab_requests(), icon: ArrowLeftRight })
    t.push({ href: '/inbox', label: m.tab_inbox(), icon: Inbox, badge: unread.data?.unread })
    if (session.isAdmin) t.push({ href: '/admin', label: m.tab_moderation(), icon: ShieldCheck })
    t.push({ href: '/profile', label: m.tab_profile(), icon: User })
    return t
  })
  // Detail and form screens hide the tab bar.
  const showTabs = $derived(
    tabs.some((t) => t.href === page.url.pathname) || page.url.pathname === '/market',
  )
</script>

<UpdateGate />
{#if sync.pending || sync.needsAttention.length}
  <a
    href="/sync"
    class="rounded-pill shadow-soft fixed end-3 top-[calc(0.6rem+env(safe-area-inset-top))] z-30 flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold
    {sync.needsAttention.length ? 'bg-danger text-white' : 'bg-info-soft text-info'}"
  >
    <CloudOff size={14} />{sync.needsAttention.length
      ? m.sync_needs_attention()
      : m.sync_pending({ count: sync.pending })}
  </a>
{/if}
<div
  class="mx-auto min-h-dvh max-w-xl {showTabs
    ? 'pb-[calc(5rem+env(safe-area-inset-bottom))]'
    : 'pb-[env(safe-area-inset-bottom)]'}"
>
  {@render children()}
</div>
{#if showTabs}<BottomTabBar {tabs} current={page.url.pathname} />{/if}
