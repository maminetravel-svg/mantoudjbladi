<script lang="ts">
  // Thumbnail first; the iframe (≈500 KB) loads only on tap.
  let { id, title, playLabel }: { id: string; title: string; playLabel: string } = $props()
  let playing = $state(false)
</script>

<div class="relative aspect-video overflow-hidden rounded-md bg-black">
  {#if playing}
    <iframe
      class="absolute inset-0 size-full"
      src="https://www.youtube-nocookie.com/embed/{id}?autoplay=1&rel=0"
      {title}
      allow="accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture"
      allowfullscreen
    ></iframe>
  {:else}
    <button
      class="group absolute inset-0"
      onclick={() => (playing = true)}
      aria-label="{playLabel}: {title}"
    >
      <img
        src="https://i.ytimg.com/vi/{id}/hqdefault.jpg"
        alt=""
        loading="lazy"
        class="size-full object-cover opacity-90"
      />
      <span
        class="rounded-pill bg-danger shadow-raised absolute inset-0 m-auto flex size-16 items-center justify-center text-white transition group-active:scale-95"
      >
        <svg width="26" height="26" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"
          ><path d="M8 5v14l11-7z" /></svg
        >
      </span>
    </button>
  {/if}
</div>
