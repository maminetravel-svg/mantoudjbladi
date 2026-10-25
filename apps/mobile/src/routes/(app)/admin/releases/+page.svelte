<script lang="ts">
  import { Button, Input, Textarea, TopAppBar, toasts } from '@mfb/ui'
  import { m } from '#lib/paraglide/messages.js'
  import { errorMessage, ApiError, authFetch } from '#lib/api'
  import { API_URL } from '#lib/platform'

  let code = $state<number | null>(null)
  let name = $state('')
  let min = $state<number | null>(null)
  let notesAr = $state('')
  let notesFr = $state('')
  let file = $state<File | null>(null)
  let busy = $state(false)

  async function publish() {
    busy = true
    try {
      const form = new FormData()
      form.append('version_code', String(code))
      form.append('version_name', name.trim())
      form.append('min_supported_code', String(min ?? code))
      form.append('notes_ar', notesAr)
      form.append('notes_fr', notesFr)
      form.append('apk', file!)
      const res = await authFetch(
        new Request(`${API_URL}/v1/admin/releases`, { method: 'POST', body: form }),
      )
      if (!res.ok) throw new ApiError(res.status, await res.json().catch(() => null))
      toasts.show(m.admin_release_done(), 'success')
      history.back()
    } catch (e) {
      toasts.show(errorMessage(e), 'error')
    } finally {
      busy = false
    }
  }
</script>

<TopAppBar
  title={m.admin_releases()}
  large={false}
  back={() => history.back()}
  backLabel={m.action_back()}
/>
<div class="flex flex-col gap-4 p-4">
  <div class="grid grid-cols-2 gap-2">
    <Input id="code" label={m.admin_release_code()} type="number" bind:value={code} />
    <Input id="min" label={m.admin_release_min()} type="number" bind:value={min} />
  </div>
  <Input id="name" label={m.admin_release_name()} bind:value={name} dir="ltr" placeholder="1.2.0" />
  <Textarea id="nar" label={m.admin_release_notes_ar()} rows={3} bind:value={notesAr} dir="rtl" />
  <Textarea id="nfr" label={m.admin_release_notes_fr()} rows={3} bind:value={notesFr} dir="ltr" />
  <label class="flex flex-col gap-1.5 text-sm font-medium"
    >{m.admin_release_file()}
    <input
      type="file"
      accept=".apk,application/vnd.android.package-archive"
      onchange={(e) => (file = e.currentTarget.files?.[0] ?? null)}
      class="border-border bg-surface rounded-md border p-3"
    />
  </label>
  <Button size="lg" block loading={busy} disabled={!code || !name || !file} onclick={publish}
    >{m.admin_release_upload()}</Button
  >
</div>
