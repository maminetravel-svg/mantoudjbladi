// Resize to ≤2048 px and re-encode as JPEG q0.85 off the main thread (plan 06.3).
self.onmessage = async (e: MessageEvent<{ file: Blob; max: number }>) => {
  try {
    const bmp = await createImageBitmap(e.data.file, { imageOrientation: 'from-image' })
    const scale = Math.min(1, e.data.max / Math.max(bmp.width, bmp.height))
    const w = Math.round(bmp.width * scale)
    const h = Math.round(bmp.height * scale)
    const canvas = new OffscreenCanvas(w, h)
    canvas.getContext('2d')!.drawImage(bmp, 0, 0, w, h)
    const blob = await canvas.convertToBlob({ type: 'image/jpeg', quality: 0.85 })
    self.postMessage({ blob })
  } catch (err) {
    self.postMessage({ error: String(err) })
  }
}
