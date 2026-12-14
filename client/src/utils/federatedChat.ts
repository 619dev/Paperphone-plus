import { readGroupAttachment } from '../crypto/groupAttachments'

export interface FederatedContact {
  id: string
  domain: string
  username: string
  direction: 'incoming' | 'outgoing'
  status: 'pending' | 'accepted'
  message?: string
}

export const federatedPath = (domain: string, id: string) =>
  `/federated-chat/${encodeURIComponent(domain)}/${encodeURIComponent(id)}`

export type MediaKind = 'image' | 'video' | 'voice' | 'file'
type Content =
  | { kind: 'text'; text: string }
  | { kind: 'sticker'; fileId: string; type: string }
  | { kind: MediaKind; value: string }

// Keep the server's signed 'text' envelope. Escape literal prefixes in user text.
const prefix = 'pp-fed-v1:'
export function encodeContent(content: Content) {
  if (content.kind === 'text' && !content.text.startsWith(prefix)) return content.text
  return prefix + JSON.stringify(content)
}

export function decodeContent(text: string, from: string): Content {
  if (!text.startsWith(prefix)) return { kind: 'text', text }
  const data = JSON.parse(text.slice(prefix.length))
  if (data?.kind === 'text' && typeof data.text === 'string') return { kind: 'text', text: data.text }
  if (data?.kind === 'sticker' && typeof data.fileId === 'string' && /^[a-zA-Z0-9_-]{1,512}$/.test(data.fileId)
    && ['static', 'animated', 'video'].includes(data.type)) return data
  if (['image', 'video', 'voice', 'file'].includes(data?.kind) && typeof data.value === 'string') {
    const meta = readGroupAttachment(data.value)
    if (meta && new URL(meta.url).origin === 'https://' + from.split('@')[1]) return data
  }
  throw new Error('Invalid federated message')
}
