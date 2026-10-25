<script lang="ts" generics="T">
  import { ChevronDown, Check, Search } from '@lucide/svelte'
  import BottomSheet from './BottomSheet.svelte'
  import Field from './Field.svelte'

  // Searchable picker in a bottom sheet (Wilaya/Commune lists are long).
  type Props = {
    id: string
    label: string
    items: T[]
    key: (item: T) => string | number
    text: (item: T) => string
    value?: string | number | null
    placeholder: string
    searchPlaceholder: string
    emptyText: string
    error?: string
    disabled?: boolean
    onchange?: (item: T) => void
  }
  let {
    id,
    label,
    items,
    key,
    text,
    value = $bindable(null),
    placeholder,
    searchPlaceholder,
    emptyText,
    error,
    disabled = false,
    onchange,
  }: Props = $props()

  let open = $state(false)
  let q = $state('')
  const fold = (s: string) =>
    s
      .toLowerCase()
      .normalize('NFD')
      .replace(/[̀-ًͯ-ٟ]/g, '')
      .replace(/[أإآ]/g, 'ا')
  const filtered = $derived(q ? items.filter((i) => fold(text(i)).includes(fold(q))) : items)
  const selected = $derived(items.find((i) => key(i) === value))

  function pick(item: T) {
    value = key(item)
    open = false
    q = ''
    onchange?.(item)
  }
</script>

<Field {id} {label} {error}>
  <button
    {id}
    type="button"
    {disabled}
    onclick={() => (open = true)}
    aria-haspopup="listbox"
    class="bg-surface flex min-h-12 w-full items-center justify-between gap-2 rounded-md border px-4 text-start text-base disabled:opacity-50
      {error ? 'border-danger' : 'border-border'}"
  >
    <span class={selected ? '' : 'text-text-muted'}>{selected ? text(selected) : placeholder}</span>
    <ChevronDown size={18} class="text-text-muted" />
  </button>
</Field>

<BottomSheet bind:open title={label}>
  <div class="bg-surface sticky top-0 pb-2">
    <label class="bg-surface-sunken flex min-h-12 items-center gap-2 rounded-md px-3">
      <Search size={18} class="text-text-muted" />
      <input
        bind:value={q}
        placeholder={searchPlaceholder}
        aria-label={searchPlaceholder}
        class="flex-1 bg-transparent outline-none"
      />
    </label>
  </div>
  <ul role="listbox" aria-label={label} class="flex flex-col">
    {#each filtered as item (key(item))}
      <li role="option" aria-selected={key(item) === value}>
        <button
          type="button"
          onclick={() => pick(item)}
          class="hover:bg-surface-sunken flex min-h-12 w-full items-center justify-between rounded-sm px-3 text-start"
        >
          {text(item)}
          {#if key(item) === value}<Check size={18} class="text-primary" />{/if}
        </button>
      </li>
    {:else}
      <li class="p-6 text-center text-text-muted">{emptyText}</li>
    {/each}
  </ul>
</BottomSheet>
