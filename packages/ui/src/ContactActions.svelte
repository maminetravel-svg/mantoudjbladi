<script lang="ts">
  import { Phone, MessageCircle } from '@lucide/svelte'
  let {
    callUrl,
    whatsappUrl,
    callLabel,
    whatsappLabel,
  }: { callUrl: string; whatsappUrl: string; callLabel: string; whatsappLabel: string } = $props()
</script>

<div class="grid grid-cols-2 gap-2">
  <a
    href={callUrl}
    class="bg-primary text-on-primary flex min-h-12 items-center justify-center gap-2 rounded-md font-semibold"
    ><Phone size={18} />{callLabel}</a
  >
  <a
    href={whatsappUrl}
    target="_blank"
    rel="noopener"
    class="flex min-h-12 items-center justify-center gap-2 rounded-md bg-[#1f9d55] font-semibold text-white"
    ><MessageCircle size={18} />{whatsappLabel}</a
  >
</div>
