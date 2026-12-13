const LOOKUP_MS = 15_000
const SEEK_MS = 1_500
const COVER_EDGE = 640

function waitForVideo(video: HTMLVideoElement, event: string, milliseconds: number): Promise<boolean> {
  return new Promise(resolve => {
    const finish = (ready: boolean) => {
      clearTimeout(timer)
      video.removeEventListener(event, onReady)
      video.removeEventListener('error', onError)
      resolve(ready)
    }
    const onReady = () => finish(true)
    const onError = () => finish(false)
    const timer = setTimeout(onError, milliseconds)
    video.addEventListener(event, onReady)
    video.addEventListener('error', onError)
  })
}

export function isBlackVideoFrame(rgba: Uint8ClampedArray): boolean {
  let visible = 0
  const required = rgba.length / 4 * 0.03
  for (let i = 0; i < rgba.length; i += 4) {
    const luma = 0.299 * rgba[i] + 0.587 * rgba[i + 1] + 0.114 * rgba[i + 2]
    if (luma >= 28 && ++visible > required) return false
  }
  return true
}

export async function prepareVideoCover(file: File, maxSeconds: number):
  Promise<{ duration: number; cover: Blob | null }> {
  const url = URL.createObjectURL(file)
  const video = document.createElement('video')
  video.preload = 'auto'
  video.muted = true
  video.playsInline = true

  try {
    const loaded = waitForVideo(video, 'loadeddata', 5_000)
    video.src = url
    const ready = await loaded
    const duration = Number.isNaN(video.duration) ? 0 : video.duration
    if (!ready || duration > maxSeconds || !video.videoWidth || !video.videoHeight) {
      return { duration, cover: null }
    }

    const canvas = document.createElement('canvas')
    const scale = Math.min(1, COVER_EDGE / Math.max(video.videoWidth, video.videoHeight))
    canvas.width = Math.max(1, Math.round(video.videoWidth * scale))
    canvas.height = Math.max(1, Math.round(video.videoHeight * scale))
    const context = canvas.getContext('2d', { willReadFrequently: true })
    if (!context) return { duration, cover: null }

    const deadline = performance.now() + LOOKUP_MS
    // Sample randomized positions from across the duration, then use a denser
    // sweep to find scenes missed by the random seeks.
    const end = Math.max(0, duration - 0.02)
    const segments = Array.from({ length: 12 }, (_, index) => index)
    for (let index = segments.length - 1; index > 0; index--) {
      const other = Math.floor(Math.random() * (index + 1))
      const segment = segments[index]
      segments[index] = segments[other]
      segments[other] = segment
    }
    const steps = Math.min(64, Math.max(1, Math.ceil(duration * 4)))
    const times = [
      0,
      ...segments.map(segment => end * (segment + Math.random()) / segments.length),
      ...Array.from({ length: steps }, (_, index) => end * (index + 1) / steps),
    ]

    for (const time of times) {
      const remaining = deadline - performance.now()
      if (remaining <= 0 || video.error) break
      if (video.seeking || Math.abs(time - video.currentTime) > 0.001) {
        const ready = waitForVideo(video, 'seeked', Math.min(SEEK_MS, remaining))
        video.currentTime = time
        if (!await ready) continue
      }
      if (video.readyState < HTMLMediaElement.HAVE_CURRENT_DATA) continue
      context.drawImage(video, 0, 0, canvas.width, canvas.height)
      if (isBlackVideoFrame(context.getImageData(0, 0, canvas.width, canvas.height).data)) continue
      const cover = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, 'image/jpeg', 0.85))
      if (cover) return { duration, cover }
    }
    return { duration, cover: null }
  } finally {
    video.removeAttribute('src')
    video.load()
    URL.revokeObjectURL(url)
  }
}
