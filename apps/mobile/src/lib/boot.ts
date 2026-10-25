// Loads persisted prefs and session once, before the first route renders.
import { prefs } from './prefs.svelte'
import { session } from './session.svelte'

let booted: Promise<void> | undefined

export function boot(): Promise<void> {
  booted ??= Promise.all([prefs.load(), session.load()]).then(() => {})
  return booted
}
