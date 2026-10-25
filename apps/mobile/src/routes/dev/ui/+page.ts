import { error } from '@sveltejs/kit'

// Dev-only component gallery (plan 9.5).
export function load() {
  if (!import.meta.env.DEV) error(404)
}
