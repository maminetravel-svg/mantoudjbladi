<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements'
  import Field from './Field.svelte'

  type Props = HTMLInputAttributes & {
    id: string
    label: string
    hint?: string
    error?: string
    value?: string | number | null
  }
  let { id, label, hint, error, value = $bindable(), class: cls = '', ...rest }: Props = $props()
</script>

<Field {id} {label} {hint} {error}>
  <input
    {id}
    bind:value
    aria-invalid={error ? true : undefined}
    aria-describedby={error || hint ? `${id}-msg` : undefined}
    class="bg-surface placeholder:text-text-muted focus:border-primary focus:ring-primary/20 min-h-12 w-full rounded-md border px-4
      text-base outline-none transition focus:ring-2
      {error ? 'border-danger' : 'border-border'} {cls}"
    {...rest}
  />
</Field>
