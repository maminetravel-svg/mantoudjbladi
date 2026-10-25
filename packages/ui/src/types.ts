import type { Component } from 'svelte'

export type Variant = { width: number; height: number; avif: string; webp: string }
export type Media = {
  id: string
  width: number
  height: number
  blurhash?: string | null
  thumb: Variant
  card: Variant
  full: Variant
}
export type Tab = {
  href: string
  label: string
  icon: Component<{ size?: number; class?: string }>
  badge?: number
}
export type PickedImage = { key: string; preview: string; progress: number; error?: string }
