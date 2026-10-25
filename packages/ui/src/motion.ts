import { cubicOut } from 'svelte/easing'
import type { TransitionConfig } from 'svelte/transition'

const reduced = () =>
  typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches

export function fadeUp(_: Element, { delay = 0, duration = 200, y = 12 } = {}): TransitionConfig {
  if (reduced()) return { duration: 0 }
  return {
    delay,
    duration,
    easing: cubicOut,
    css: (t) => `opacity:${t};transform:translateY(${(1 - t) * y}px)`,
  }
}

export function scaleIn(
  _: Element,
  { delay = 0, duration = 200, start = 0.94 } = {},
): TransitionConfig {
  if (reduced()) return { duration: 0 }
  return {
    delay,
    duration,
    easing: cubicOut,
    css: (t) => `opacity:${t};transform:scale(${start + (1 - start) * t})`,
  }
}
