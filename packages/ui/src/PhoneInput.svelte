<script lang="ts">
  import Field from './Field.svelte'

  // Algerian mobile: shows +213 prefix, accepts 0XXXXXXXXX or XXXXXXXXX, groups digits.
  let {
    id,
    label,
    error,
    value = $bindable(''),
    autofocus = false,
  }: { id: string; label: string; error?: string; value?: string; autofocus?: boolean } = $props()

  function group(raw: string) {
    const d = raw.replace(/\D/g, '').replace(/^213/, '').slice(0, 10)
    return d.replace(/^(\d{4})(\d{0,2})(\d{0,2})(\d{0,2}).*/, (_, a, b, c, e) =>
      [a, b, c, e].filter(Boolean).join(' '),
    )
  }
  function onInput(e: Event) {
    const el = e.currentTarget as HTMLInputElement
    value = group(el.value)
    el.value = value
  }
</script>

<Field {id} {label} {error}>
  <div
    dir="ltr"
    class="bg-surface focus-within:border-primary focus-within:ring-primary/20 flex min-h-14 items-center overflow-hidden rounded-md border focus-within:ring-2
      {error ? 'border-danger' : 'border-border'}"
  >
    <span
      class="border-border bg-surface-sunken flex h-full items-center gap-1.5 border-e px-3 text-base font-medium"
    >
      <span aria-hidden="true">🇩🇿</span>+213
    </span>
    <!-- svelte-ignore a11y_autofocus -->
    <input
      {id}
      {value}
      oninput={onInput}
      {autofocus}
      type="tel"
      inputmode="tel"
      autocomplete="tel-national"
      placeholder="0550 12 34 56"
      aria-invalid={error ? true : undefined}
      aria-describedby={error ? `${id}-msg` : undefined}
      class="min-w-0 flex-1 bg-transparent px-3 text-lg tracking-wide outline-none"
    />
  </div>
</Field>
