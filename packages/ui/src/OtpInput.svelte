<script lang="ts">
  // Six boxes, one hidden-but-focusable input so SMS autofill (one-time-code) and paste work.
  let {
    value = $bindable(''),
    length = 6,
    label,
    error = false,
    oncomplete,
  }: {
    value?: string
    length?: number
    label: string
    error?: boolean
    oncomplete?: (code: string) => void
  } = $props()

  let input: HTMLInputElement
  let focused = $state(false)

  function onInput(e: Event) {
    const v = (e.currentTarget as HTMLInputElement).value.replace(/\D/g, '').slice(0, length)
    value = v
    if (v.length === length) oncomplete?.(v)
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="relative" dir="ltr" onclick={() => input.focus()}>
  <input
    bind:this={input}
    {value}
    oninput={onInput}
    onfocus={() => (focused = true)}
    onblur={() => (focused = false)}
    aria-label={label}
    inputmode="numeric"
    autocomplete="one-time-code"
    maxlength={length}
    class="absolute inset-0 opacity-0"
  />
  <div class="flex justify-center gap-2" aria-hidden="true">
    {#each Array.from({ length }, (_, k) => k) as i (i)}
      {@const active = focused && i === Math.min(value.length, length - 1)}
      <div
        class="bg-surface flex h-14 w-12 items-center justify-center rounded-md border-2 text-2xl font-semibold transition
          {error ? 'border-danger' : active ? 'border-primary' : 'border-border'}"
      >
        {value[i] ?? ''}
      </div>
    {/each}
  </div>
</div>
