export type ToastKind = 'info' | 'success' | 'error'
export type ToastItem = { id: number; text: string; kind: ToastKind }

class Toasts {
  items = $state<ToastItem[]>([])
  #n = 0
  show(text: string, kind: ToastKind = 'info', ms = 3500) {
    const id = ++this.#n
    this.items.push({ id, text, kind })
    setTimeout(() => this.dismiss(id), ms)
  }
  dismiss(id: number) {
    this.items = this.items.filter((t) => t.id !== id)
  }
}

export const toasts = new Toasts()
