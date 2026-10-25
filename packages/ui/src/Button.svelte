<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { HTMLButtonAttributes } from 'svelte/elements'
  import Spinner from './Spinner.svelte'

  type Props = HTMLButtonAttributes & {
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger' | 'accent'
    size?: 'md' | 'lg' | 'sm'
    loading?: boolean
    block?: boolean
    href?: string
    children: Snippet
  }
  let {
    variant = 'primary',
    size = 'md',
    loading = false,
    block = false,
    href,
    disabled,
    children,
    class: cls = '',
    ...rest
  }: Props = $props()

  const variants = {
    primary: 'bg-primary text-on-primary hover:bg-primary-hover shadow-soft',
    accent: 'bg-accent text-on-accent shadow-soft',
    secondary: 'bg-primary-soft text-on-primary-soft',
    ghost: 'text-primary hover:bg-primary-soft',
    danger: 'bg-danger text-white',
  }
  const sizes = {
    sm: 'min-h-10 px-3 text-sm',
    md: 'min-h-12 px-5 text-base',
    lg: 'min-h-14 px-6 text-lg',
  }
  const classes = $derived(
    `inline-flex items-center justify-center gap-2 rounded-md font-semibold select-none
     transition duration-[var(--duration-fast)] ease-[var(--ease-out-soft)] active:scale-[0.97]
     disabled:pointer-events-none disabled:opacity-50 ${variants[variant]} ${sizes[size]} ${block ? 'w-full' : ''} ${cls}`,
  )
</script>

{#if href}
  <a {href} class={classes}>{@render children()}</a>
{:else}
  <button class={classes} disabled={disabled || loading} aria-busy={loading} {...rest}>
    {#if loading}<Spinner size={18} />{/if}
    {@render children()}
  </button>
{/if}
