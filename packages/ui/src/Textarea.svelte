<script lang="ts">
  import type { HTMLTextareaAttributes } from 'svelte/elements'
  import Field from './Field.svelte'

  type Props = HTMLTextareaAttributes & {
    id: string
    label: string
    hint?: string
    error?: string
    value?: string | null
  }
  let { id, label, hint, error, value = $bindable(), rows = 4, ...rest }: Props = $props()
</script>

<Field {id} {label} {hint} {error}>
  <textarea
    {id}
    {rows}
    bind:value
    aria-invalid={error ? true : undefined}
    aria-describedby={error || hint ? `${id}-msg` : undefined}
    class="bg-surface focus:border-primary focus:ring-primary/20 w-full rounded-md border px-4 py-3 text-base outline-none focus:ring-2
      {error ? 'border-danger' : 'border-border'}"
    {...rest}
  ></textarea>
</Field>
