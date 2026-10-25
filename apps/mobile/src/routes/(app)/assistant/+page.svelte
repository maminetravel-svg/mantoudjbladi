<script lang="ts">
  import { page } from '$app/state'
  import { tick } from 'svelte'
  import { SendHorizontal, ImagePlus, X, RotateCcw } from '@lucide/svelte'
  import type { Schemas } from '@mfb/api-client'
  import { IconButton, Illustration, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { ApiError, authFetch, errorMessage } from '#lib/api'
  import { API_URL } from '#lib/platform'
  import { prefs } from '#lib/prefs.svelte'
  import { compress, upload } from '#lib/media'
  import { readSse } from '#lib/sse'

  type Msg = Schemas['ChatMessage'] & { photo?: string }
  let messages = $state<Msg[]>([])
  let input = $state('')
  let streaming = $state(false)
  let photo = $state<{ preview: string; id?: string } | null>(null)
  let remaining = $state<number | null>(null)
  let list: HTMLElement
  const listingId = page.url.searchParams.get('listing')

  async function scroll() {
    await tick()
    list?.scrollTo({ top: list.scrollHeight, behavior: 'smooth' })
  }

  async function attach(e: Event) {
    const f = (e.currentTarget as HTMLInputElement).files?.[0]
    if (!f) return
    photo = { preview: URL.createObjectURL(f) }
    try {
      photo.id = (await upload(await compress(f, 1280))).id
    } catch (err) {
      photo = null
      toasts.show(errorMessage(err), 'error')
    }
  }

  async function send() {
    const text = input.trim()
    if (!text || streaming) return
    input = ''
    messages.push({ role: 'user', text, photo: photo?.preview })
    const mediaId = photo?.id ?? null
    photo = null
    messages.push({ role: 'assistant', text: '' })
    const reply = messages[messages.length - 1]
    streaming = true
    scroll()
    try {
      const res = await authFetch(
        new Request(`${API_URL}/v1/ai/chat`, {
          method: 'POST',
          headers: { 'content-type': 'application/json', accept: 'text/event-stream' },
          body: JSON.stringify({
            messages: messages.slice(0, -1).map(({ role, text }) => ({ role, text })),
            locale: prefs.locale,
            media_id: mediaId,
            context: { listing_id: listingId },
          }),
        }),
      )
      if (!res.ok) throw new ApiError(res.status, await res.json().catch(() => null))
      for await (const ev of readSse(res)) {
        const data = JSON.parse(ev.data || '{}')
        if (ev.event === 'delta') {
          reply.text += data.text
          scroll()
        } else if (ev.event === 'refused') reply.text = m.assistant_refused()
        else if (ev.event === 'error') throw new ApiError(502, data)
        else if (ev.event === 'done') remaining = data.remaining_today ?? null
      }
    } catch (e) {
      if (!reply.text) messages.pop()
      toasts.show(errorMessage(e), 'error')
    } finally {
      streaming = false
    }
  }
</script>

<div class="flex h-dvh flex-col">
  <TopAppBar
    title={m.assistant_title()}
    large={false}
    back={() => history.back()}
    backLabel={m.action_back()}
  >
    {#snippet actions()}
      {#if messages.length}<IconButton
          label={m.assistant_new_chat()}
          onclick={() => (messages = [])}><RotateCcw size={20} /></IconButton
        >{/if}
    {/snippet}
  </TopAppBar>

  <div
    bind:this={list}
    class="flex flex-1 flex-col gap-3 overflow-y-auto px-4 py-2"
    aria-live="polite"
  >
    {#if !messages.length}
      <div class="m-auto flex flex-col items-center text-center">
        <Illustration kind="field" />
        <p class="text-text-muted mt-3 max-w-xs">{m.assistant_intro()}</p>
      </div>
    {/if}
    {#each messages as msg, i (i)}
      <div
        class="max-w-[85%] rounded-lg px-4 py-2.5 {msg.role === 'user'
          ? 'bg-primary text-on-primary self-end'
          : 'bg-surface shadow-soft self-start'}"
      >
        {#if msg.photo}<img src={msg.photo} alt="" class="mb-2 max-h-48 rounded-md" />{/if}
        <p class="whitespace-pre-line">
          {msg.text}{#if streaming && i === messages.length - 1}<span class="animate-pulse">▍</span
            >{/if}
        </p>
      </div>
    {/each}
  </div>

  <div
    class="border-border bg-surface border-t px-3 pb-[calc(0.5rem+env(safe-area-inset-bottom))] pt-2"
  >
    {#if photo}
      <div class="relative mb-2 inline-block">
        <img
          src={photo.preview}
          alt=""
          class="size-16 rounded-md object-cover {photo.id ? '' : 'opacity-50'}"
        />
        <button
          class="rounded-pill absolute -end-2 -top-2 bg-black/70 p-1 text-white"
          aria-label={m.photo_remove()}
          onclick={() => (photo = null)}><X size={14} /></button
        >
      </div>
    {/if}
    <form
      class="flex items-end gap-1"
      onsubmit={(e) => {
        e.preventDefault()
        send()
      }}
    >
      <label
        class="rounded-pill text-text-muted hover:bg-surface-sunken flex size-12 shrink-0 cursor-pointer items-center justify-center"
        aria-label={m.assistant_attach()}
      >
        <ImagePlus size={22} /><input type="file" accept="image/*" hidden onchange={attach} />
      </label>
      <textarea
        bind:value={input}
        rows="1"
        placeholder={m.assistant_placeholder()}
        aria-label={m.assistant_placeholder()}
        onkeydown={(e) => {
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault()
            send()
          }
        }}
        class="bg-surface-sunken max-h-32 min-h-12 flex-1 resize-none rounded-md px-4 py-3 outline-none"
      ></textarea>
      <IconButton
        label={m.assistant_send()}
        type="submit"
        disabled={!input.trim() || streaming}
        class="bg-primary text-on-primary disabled:opacity-40"
        ><SendHorizontal size={20} class="rtl:-scale-x-100" /></IconButton
      >
    </form>
    <p class="text-text-muted mt-1 text-center text-xs">
      {m.assistant_disclaimer()}{remaining != null
        ? ` · ${m.assistant_remaining({ count: remaining })}`
        : ''}
    </p>
  </div>
</div>
