import { decodeMessagePayload, encodeMessagePayload, type ReplyReference } from './messagePayload'
import { readGroupAttachment } from '../crypto/groupAttachments'

export interface FederatedContact {
  id: string
  domain: string
  username: string
  direction: 'incoming' | 'outgoing'
  status: 'pending' | 'accepted'
  message?: string
  remark?: string | null
}

export const federatedProfilePath = (domain: string, id: string) =>
  `/user/federated/${encodeURIComponent(domain)}/${encodeURIComponent(id)}`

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


export function packFederatedMessage(body: string, kind: string, reply: ReplyReference | null) {
  let content: Content
  if (kind === 'text') content = { kind, text: body }
  else if (kind === 'sticker') {
    const sticker = JSON.parse(body)
    content = { kind, fileId: sticker.fileId, type: sticker.stickerType || 'static' }
  } else if (kind === 'voice' || kind === 'image' || kind === 'video' || kind === 'file') {
    content = { kind, value: body }
  } else throw new Error('Unsupported federated content')
  return encodeMessagePayload(encodeContent(content), reply)
}

export function unpackFederatedMessage(text: string, from: string) {
  const { body, reply } = decodeMessagePayload(text)
  if (reply && ![reply.senderId, reply.senderName, reply.msgType, reply.preview].every(value => typeof value === 'string')) {
    throw new Error('Invalid reply')
  }
  const content = decodeContent(body, from)
  const display = content.kind === 'text' ? content.text : content.kind === 'sticker'
    ? JSON.stringify({ url: '/api/stickers/proxy/' + content.fileId, fileId: content.fileId, stickerType: content.type })
    : content.value
  return { msg_type: content.kind, decrypted: encodeMessagePayload(display, reply ?? null) }
}
