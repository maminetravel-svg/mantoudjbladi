<script lang="ts">
  import { goto } from '$app/navigation'
  import { useQueryClient } from '@tanstack/svelte-query'
  import {
    ChevronLeft,
    PlaySquare,
    BookOpen,
    Sparkles,
    Info,
    ShieldCheck,
    Handshake,
    Heart,
    CloudOff,
    LogOut,
    Trash2,
    UserPen,
  } from '@lucide/svelte'
  import { Avatar, Badge, Button, Card, Chip, Dialog, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { api, unwrap, errorMessage } from '#lib/api'
  import { session, deviceId } from '#lib/session.svelte'
  import { prefs, type Theme } from '#lib/prefs.svelte'
  import { sync } from '#lib/sync/engine.svelte'
  import { wilayasQuery, wilayaName } from '#lib/geo'
  import { unregisterPush } from '#lib/push'

  const qc = useQueryClient()
  const wilayas = wilayasQuery()
  let confirmDelete = $state(false)
  const role = $derived(
    session.role === 'farmer'
      ? m.role_farmer()
      : session.role === 'agent'
        ? m.role_agent()
        : m.role_buyer(),
  )

  async function setPref(channel: 'requests' | 'moderation' | 'general', on: boolean) {
    const prefsNow = { ...session.user!.notification_prefs, [channel]: on }
    try {
      await session.setUser(
        await unwrap(api.PATCH('/v1/me', { body: { notification_prefs: prefsNow } })),
      )
    } catch (e) {
      toasts.show(errorMessage(e), 'error')
    }
  }

  async function setLocale(l: 'ar' | 'fr') {
    await prefs.setLocale(l)
    // The server renders pushes in this language.
    api.PATCH('/v1/me', { body: { locale: l } }).then((r) => r.data && session.setUser(r.data))
  }

  async function logout() {
    await unregisterPush().catch(() => {})
    await api
      .POST('/v1/auth/logout', {
        body: { refresh_token: session.tokens?.refresh ?? '', device_id: await deviceId() },
      })
      .catch(() => {})
    await session.clear()
    qc.clear()
    goto('/login', { replaceState: true })
  }

  async function deleteAccount() {
    try {
      await unwrap(api.DELETE('/v1/me'))
      await session.clear()
      qc.clear()
      goto('/login', { replaceState: true })
    } catch (e) {
      toasts.show(errorMessage(e), 'error')
    }
  }

  const links = $derived([
    { href: '/favorites', icon: Heart, label: m.buyer_favorites() },
    ...(session.role !== 'buyer'
      ? [{ href: '/mandates', icon: Handshake, label: m.nav_mandates() }]
      : []),
    { href: '/videos', icon: PlaySquare, label: m.nav_videos() },
    { href: '/knowledge', icon: BookOpen, label: m.nav_knowledge() },
    { href: '/assistant', icon: Sparkles, label: m.nav_assistant() },
    ...(session.isAdmin ? [{ href: '/admin', icon: ShieldCheck, label: m.nav_admin() }] : []),
    { href: '/about', icon: Info, label: m.nav_about() },
  ])
  const themes: { t: Theme; label: () => string }[] = [
    { t: 'system', label: m.theme_system },
    { t: 'light', label: m.theme_light },
    { t: 'dark', label: m.theme_dark },
  ]
</script>

<TopAppBar title={m.profile_title()} />
<div class="flex flex-col gap-4 px-4">
  <Card>
    <div class="flex items-center gap-4">
      <Avatar name={session.user?.display_name} size={64} />
      <div class="flex-1">
        <p class="text-lg font-semibold">{session.user?.display_name}</p>
        <p class="text-text-muted text-sm" dir="ltr">{session.user?.phone}</p>
        <div class="mt-1 flex gap-1">
          <Badge tone="primary">{role}</Badge><Badge
            >{wilayaName(wilayas.data, session.user?.wilaya_code)}</Badge
          >
        </div>
      </div>
    </div>
    <Button variant="secondary" block class="mt-3" href="/profile/edit"
      ><UserPen size={18} />{m.profile_edit()}</Button
    >
  </Card>

  {#if sync.items.length}
    <Card href="/sync">
      <div class="flex items-center gap-3">
        <CloudOff class="text-info" /><span class="flex-1 font-semibold">{m.sync_title()}</span>
        <Badge tone={sync.needsAttention.length ? 'danger' : 'info'}
          >{sync.needsAttention.length
            ? m.sync_needs_attention()
            : m.sync_pending({ count: sync.pending })}</Badge
        >
      </div>
    </Card>
  {/if}

  <Card padded={false}>
    <ul>
      {#each links as l (l.href)}
        <li>
          <a
            href={l.href}
            class="border-border flex min-h-14 items-center gap-3 border-b px-4 last:border-0"
          >
            <l.icon size={20} class="text-primary" /><span class="flex-1">{l.label}</span
            ><ChevronLeft size={18} class="text-text-muted ltr:rotate-180" />
          </a>
        </li>
      {/each}
    </ul>
  </Card>

  <Card>
    <p class="mb-2 font-semibold">{m.profile_language()}</p>
    <div class="flex gap-2">
      <Chip selected={prefs.locale === 'ar'} onclick={() => setLocale('ar')}>العربية</Chip>
      <Chip selected={prefs.locale === 'fr'} onclick={() => setLocale('fr')}>Français</Chip>
    </div>
    <p class="mb-2 mt-4 font-semibold">{m.profile_theme()}</p>
    <div class="flex flex-wrap gap-2">
      {#each themes as x (x.t)}<Chip
          selected={prefs.theme === x.t}
          onclick={() => prefs.setTheme(x.t)}>{x.label()}</Chip
        >{/each}
    </div>
  </Card>

  {#if session.user}
    <Card>
      <p class="mb-2 font-semibold">{m.profile_notifications()}</p>
      {#each [['requests', m.notif_channel_requests], ['moderation', m.notif_channel_moderation], ['general', m.notif_channel_general]] as [ch, label] (ch)}
        {@const c = ch as 'requests' | 'moderation' | 'general'}
        <label class="flex min-h-12 items-center justify-between">
          <span>{(label as () => string)()}</span>
          <input
            type="checkbox"
            role="switch"
            checked={session.user.notification_prefs[c]}
            onchange={(e) => setPref(c, e.currentTarget.checked)}
            class="size-5 accent-[var(--color-primary)]"
          />
        </label>
      {/each}
    </Card>
  {/if}

  <Button variant="secondary" block onclick={logout}
    ><LogOut size={18} />{m.profile_logout()}</Button
  >
  <Button variant="ghost" block class="text-danger" onclick={() => (confirmDelete = true)}
    ><Trash2 size={18} />{m.profile_delete()}</Button
  >
</div>

<Dialog bind:open={confirmDelete} title={m.profile_delete()}>
  {m.profile_delete_confirm()}
  {#snippet actions()}
    <Button variant="ghost" onclick={() => (confirmDelete = false)}>{m.action_cancel()}</Button>
    <Button variant="danger" onclick={deleteAccount}>{m.action_delete()}</Button>
  {/snippet}
</Dialog>
