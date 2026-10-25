<script lang="ts">
  import Field from './Field.svelte'
  // Edits dinars; `centimes` (integer DZD × 100) is the bound value.
  let {
    id,
    label,
    centimes = $bindable(null),
    suffix = 'DA',
    error,
    hint,
  }: {
    id: string
    label: string
    centimes?: number | null
    suffix?: string
    error?: string
    hint?: string
  } = $props()

  let text = $state(centimes == null ? '' : String(centimes / 100))
  function onInput(e: Event) {
    const raw = (e.currentTarget as HTMLInputElement).value
      .replace(/[^\d.,]/g, '')
      .replace(',', '.')
    text = raw
    const n = Number.parseFloat(raw)
    centimes = Number.isFinite(n) ? Math.round(n * 100) : null
  }
</script>

<Field {id} {label} {error} {hint}>
  <div
    class="bg-surface focus-within:border-primary flex min-h-12 items-center rounded-md border {error
      ? 'border-danger'
      : 'border-border'}"
  >
    <input
      {id}
      value={text}
      oninput={onInput}
      inputmode="decimal"
      dir="ltr"
      class="min-w-0 flex-1 bg-transparent px-4 text-base outline-none"
    />
    <span class="text-text-muted pe-4">{suffix}</span>
  </div>
</Field>
