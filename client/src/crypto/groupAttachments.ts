import { normalizeFileUrl } from '../api/http'

const PREFIX = 'pp-media-v1.'
export const MAX_GROUP_ATTACHMENT_BYTES = 64 * 1024 * 1024

interface Descriptor {
  url: string
  key: string
  nonce: string
  name: string
  mime: string
  bytes: number
}
const base64 = (value: ArrayBuffer | Uint8Array) =>
  btoa(String.fromCharCode(...new Uint8Array(value instanceof Uint8Array ? value.buffer : value)))
const unbase64 = (value: string) => Uint8Array.from(atob(value), char => char.charCodeAt(0))

export async function encryptGroupAttachment(file: File) {
  if (file.size > MAX_GROUP_ATTACHMENT_BYTES) throw new Error('Group attachment exceeds size limit')
  const nonce = crypto.getRandomValues(new Uint8Array(12))
  const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, true, ['encrypt'])
  const bytes = await crypto.subtle.encrypt({ name: 'AES-GCM', iv: nonce }, key, await file.arrayBuffer())
  const descriptor = {
    key: base64(await crypto.subtle.exportKey('raw', key)), nonce: base64(nonce),
    name: file.name, mime: file.type || 'application/octet-stream', bytes: file.size,
  }
  return {
    file: new File([bytes], 'encrypted.bin', { type: 'application/octet-stream' }),
    describe(url: string) {
      return PREFIX + JSON.stringify({ ...descriptor, url: new URL(normalizeFileUrl(url), location.href).href })
    },
  }
}

export function readGroupAttachment(value: string): Descriptor | undefined {
  if (!value.startsWith(PREFIX)) return
  try {
    const meta: Descriptor = JSON.parse(value.slice(PREFIX.length))
    if (typeof meta.url !== 'string' || typeof meta.name !== 'string' || typeof meta.mime !== 'string'
      || !Number.isSafeInteger(meta.bytes) || meta.bytes < 0 || meta.bytes > MAX_GROUP_ATTACHMENT_BYTES
      || unbase64(meta.key).length !== 32 || unbase64(meta.nonce).length !== 12) return
    return meta
  } catch { return }
}

export async function openGroupAttachment(meta: Descriptor, signal?: AbortSignal): Promise<Blob> {
  const url = new URL(meta.url)
  const local = new URL(normalizeFileUrl('/api/files/'), location.href)
  if ((url.protocol !== 'https:' && url.origin !== local.origin) || url.username || url.password || url.search
    || !/^\/api\/files\/temporary\/[0-9a-f-]{36}\.bin$/.test(url.pathname)) throw new Error('Invalid group attachment location')

  const res = await fetch(url, { credentials: 'omit', redirect: 'error', referrerPolicy: 'no-referrer', signal })
  if (!res.ok || !res.body) throw new Error('Group attachment download failed')
  const expected = meta.bytes + 16
  const payload = new Uint8Array(expected)
  const reader = res.body.getReader()
  let offset = 0
  try {
    while (true) {
      const { done, value } = await reader.read()
      if (done) break
      if (value.length > expected - offset) throw new Error('Invalid group attachment size')
      payload.set(value, offset)
      offset += value.length
    }
    if (offset !== expected) throw new Error('Incomplete group attachment')
  } finally {
    if (offset !== expected) await reader.cancel().catch(() => {})
    reader.releaseLock()
  }
  const key = await crypto.subtle.importKey('raw', unbase64(meta.key), { name: 'AES-GCM' }, false, ['decrypt'])
  const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: unbase64(meta.nonce) }, key, payload)
  return new Blob([plain], { type: meta.mime })
}
