<script lang="ts">
  import { page } from '$app/state'
  import { BottomTabBar, type Tab } from '@mfb/ui'
  import { Home, Store, Inbox, User, ArrowLeftRight, Users, ShieldCheck } from '@lucide/svelte'
  import { m } from '#lib/paraglide/messages.js'
  import { session } from '#lib/session.svelte'
  import { unreadCount } from '#lib/queries'
  import UpdateGate from '#lib/components/UpdateGate.svelte'

  let { children } = $props()
  const unread = unreadCount()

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
<div
  class="mx-auto min-h-dvh max-w-xl {showTabs
    ? 'pb-[calc(5rem+env(safe-area-inset-bottom))]'
    : 'pb-[env(safe-area-inset-bottom)]'}"
>
  {@render children()}
</div>
{#if showTabs}<BottomTabBar {tabs} current={page.url.pathname} />{/if}
