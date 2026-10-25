// Photo compression and upload with progress.
import type { Schemas } from '@mfb/api-client'
import { API_URL } from './platform'
import { session } from './session.svelte'
import { ApiError } from './api'

export type MediaView = Schemas['MediaView']

export function compress(file: Blob, max = 2048): Promise<Blob> {
  if (typeof OffscreenCanvas === 'undefined') return Promise.resolve(file)
  return new Promise((resolve) => {
    const w = new Worker(new URL('./compress.worker.ts', import.meta.url), { type: 'module' })
    w.onmessage = (e) => {
      w.terminate()
      resolve(e.data.blob ?? file) // undecodable here: let the server try
    }
    w.postMessage({ file, max })
  })
}

/** XHR so we get upload progress (fetch has none). */
export function upload(blob: Blob, onProgress?: (f: number) => void): Promise<MediaView> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open('POST', `${API_URL}/v1/media/images`)
    if (session.tokens) xhr.setRequestHeader('authorization', `Bearer ${session.tokens.access}`)
    xhr.upload.onprogress = (e) => e.lengthComputable && onProgress?.(e.loaded / e.total)
    xhr.onload = () => {
      let body: unknown = null
      try {
        body = JSON.parse(xhr.responseText)
      } catch {
        /* empty */
      }
      if (xhr.status >= 200 && xhr.status < 300) resolve(body as MediaView)
      else reject(new ApiError(xhr.status, body as Schemas['Problem']))
    }
    xhr.onerror = () => reject(new ApiError(0, null))
    const form = new FormData()
    form.append('file', blob, 'photo.jpg')
    xhr.send(form)
  })
}

export const blobToDataUrl = (b: Blob) =>
  new Promise<string>((res, rej) => {
    const r = new FileReader()
    r.onload = () => res(r.result as string)
    r.onerror = rej
    r.readAsDataURL(b)
  })

export const dataUrlToBlob = (u: string) => fetch(u).then((r) => r.blob())
