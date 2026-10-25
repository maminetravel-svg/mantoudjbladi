<script lang="ts">
  let { children } = $props()
</script>

<main
  class="mx-auto flex min-h-dvh max-w-md flex-col px-5 pb-[calc(1.5rem+env(safe-area-inset-bottom))] pt-[calc(1.5rem+env(safe-area-inset-top))]"
>
  {@render children()}
</main>
