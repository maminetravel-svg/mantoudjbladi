<script lang="ts">
  import type { Tab } from './types'
  let { tabs, current }: { tabs: Tab[]; current: string } = $props()
  const active = (href: string) => (href === '/' ? current === '/' : current.startsWith(href))
</script>

<nav
  class="border-border bg-surface/95 fixed inset-x-0 bottom-0 z-30 border-t pb-[env(safe-area-inset-bottom)] backdrop-blur"
>
  <ul class="mx-auto flex max-w-xl">
    {#each tabs as t (t.href)}
      {@const on = active(t.href)}
      <li class="flex-1">
        <a
          href={t.href}
          aria-current={on ? 'page' : undefined}
          class="flex min-h-16 flex-col items-center justify-center gap-0.5 text-xs font-medium {on
            ? 'text-primary'
            : 'text-text-muted'}"
        >
          <span class="rounded-pill relative px-4 py-1 transition {on ? 'bg-primary-soft' : ''}">
            <t.icon size={22} />
            {#if t.badge}
              <span
                class="rounded-pill bg-danger absolute -end-0.5 -top-0.5 min-w-5 px-1 text-center text-[11px] leading-5 text-white"
                >{t.badge > 99 ? '99+' : t.badge}</span
              >
            {/if}
          </span>
          {t.label}
        </a>
      </li>
    {/each}
  </ul>
</nav>
