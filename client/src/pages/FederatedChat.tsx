import Chat from './Chat'
import { federatedPath, packFederatedMessage, unpackFederatedMessage } from '../utils/federatedChat'
import type { ReplyReference } from '../utils/messagePayload'
import type { ChatMessage } from '../store'
import { useEffect, useRef, useState } from 'react'
import { useParams } from 'react-router-dom'
import { get, post } from '../api/http'
import { onWs } from '../api/socket'
import {
  decryptSignedMessage, encryptSignedPair, pinFederatedIdentity, type FederatedIdentity,
} from '../crypto/authenticatedMessaging'
import { getKeys } from '../crypto/keystore'
import { deriveSafetyNumber } from '../crypto/safetyNumber'
import { useI18n } from '../hooks/useI18n'
import { securityErrorText } from '../i18n/security'
import { useStore } from '../store'
import { protectPresentationText, unprotectPresentationText } from '../crypto/presentationCrypto'

interface Message {
  seq: number
  id: string
  from: string
  to: string
  msg_type: 'text'
  ciphertext?: string
  header?: string
  self_ciphertext?: string
  self_header?: string
  read_at?: number
  ts: number
}
export interface FederatedSession {
  id: string
  home: string
  name: string
  ready: boolean
  error: string
  safetyNumber: string
  messages: ChatMessage[]
  send: (body: string, kind: string, reply: ReplyReference | null) => Promise<void>
  autoDelete: number
  setTimer: (seconds: number) => Promise<void>
  typing: () => void
  isTyping: boolean
}

export default function FederatedChat() {
  const { domain = '', requestId = '' } = useParams()
  const account = useStore(state => state.user?.id)
  return <Conversation key={`${account}:${domain}:${requestId}`} domain={domain} requestId={requestId} />
}

function Conversation({ domain, requestId }: { domain: string; requestId: string }) {
  const { t, lang } = useI18n()
  const [autoDelete, setAutoDelete] = useState(0)
  const [isTyping, setTyping] = useState(false)
  const lastTyping = useRef(0)
  const acknowledged = useRef(new Set<string>())
  const [revision, reload] = useState(0)
  const [identity, setIdentity] = useState<FederatedIdentity>()
  const [safetyNumber, setSafetyNumber] = useState('')
  const [messages, setMessages] = useState<ChatMessage[]>([])
  const [error, setError] = useState('')
  const [connected, setConnected] = useState(false)
  const refresh = useRef<() => void>(() => {})
  const pending = useRef<{ id: string; draft: string } | undefined>(undefined)
  const translate = useRef(t)
  translate.current = t
  const path = `/api/federated-contacts/${encodeURIComponent(domain)}/${encodeURIComponent(requestId)}`

  const id = federatedPath(domain, requestId)
  useEffect(() => {
    let timer: number | undefined
    const unsubscribe = onWs('federated_signal', data => {
      if (data.domain !== domain || data.request_id !== requestId) return
      const signal = data.signal
      if (signal.kind === 'typing') {
        setTyping(true)
        window.clearTimeout(timer)
        timer = window.setTimeout(() => setTyping(false), 3000)
      } else if (signal.kind === 'timer') {
        reload(v => v + 1)
      } else if (signal.kind === 'read') {
        setMessages(old => old.map(m => m.self_header && signal.ids.includes(m.id) ? { ...m, read_at: Date.now() } : m))
      }
    })
    const reset = () => { setMessages([]); reload(v => v + 1) }
    window.addEventListener('paperphone:presentation-state-changed', reset)
    return () => {
      window.removeEventListener('paperphone:presentation-state-changed', reset)
      window.clearTimeout(timer)
      unsubscribe()
    }
  }, [domain, requestId])

  useEffect(() => {
    let mounted = true
    let reading = false
    let again = false
    let cursor: number | undefined
    let peer: FederatedIdentity | undefined

    const load = async () => {
      if (!mounted) return
      if (reading) { again = true; return }
      reading = true
      try {
        if (!peer) {
          const loaded = await get<FederatedIdentity & { auto_delete?: number }>(path + '/identity')
          await pinFederatedIdentity(loaded)
          const keys = getKeys()
          if (!keys) throw new Error(translate.current('crypto.local_keys'))
          const localKey = await fingerprintMaterial(loaded.local, keys.ik_pub, keys.sign_pub)
          const remoteKey = await fingerprintMaterial(loaded.peer.id, loaded.peer.ik_pub, loaded.peer.kem_pub)
          const number = await deriveSafetyNumber(localKey, remoteKey)
          if (!mounted) return
          peer = loaded
          setIdentity(loaded)
          setAutoDelete(loaded.auto_delete ?? 0)
          setSafetyNumber(number)
        }
        const page = await get<Message[]>(path + '/messages' + (cursor === undefined ? '' : `?after=${cursor}`))
        const pinned = peer
        const complete: ChatMessage[] = await Promise.all(page.map(async message => {
          const own = message.from === pinned.local
          const base = {
            ...message, from: own ? pinned.local.split('@')[0] : message.from,
            from_nickname: own ? undefined : pinned.peer.username + '@' + domain,
            ciphertext: '', server_seq: message.seq,
          }
          try {
            const text = await unprotectPresentationText(await decryptSignedMessage(message, { federation: pinned }))
            return { ...base, ...unpackFederatedMessage(text, message.from), signature_valid: true }
          } catch (error) {
            return { ...base, decrypted: securityErrorText(error, 'chat.federated_unavailable') }
          }
        }))
        if (!mounted) return
        const initial = cursor === undefined
        if (complete.length || initial) {
          cursor = page.at(-1)?.seq ?? 0
          setMessages(old => initial ? complete : [...old, ...complete].slice(-500))
          const last = complete.at(-1)
          useStore.getState().setMessages(id, last ? [{
            id: last.id, from: last.from, ts: last.ts, msg_type: last.msg_type, ciphertext: '',
            decrypted: last.msg_type === 'text' ? last.decrypted : undefined,
          }] : [])
        }
        setConnected(true)
        setError('')
      } catch (error) {
        if (!mounted) return
        setConnected(false)
        setError(securityErrorText(error, 'chat.federated_unavailable'))
      } finally {
        reading = false
        if (again) { again = false; void load() }
      }
    }
    refresh.current = () => { void load() }
    refresh.current()
    const timer = window.setInterval(load, 5000)
    const unsubscribe = onWs('federated_text_received', () => { void load() })
    return () => { mounted = false; window.clearInterval(timer); unsubscribe(); refresh.current = () => {} }
  }, [path, revision, lang])

  useEffect(() => {
    if (!identity) return
    let active = true
    const markRead = async () => {
      const unread = messages.filter(m => m.from === identity.peer.id && m.signature_valid && !m.read_at && !acknowledged.current.has(m.id))
      for (let i = 0; i < unread.length && !document.hidden && active; i += 10) {
        const ids = unread.slice(i, i + 10).map(m => m.id)
        ids.forEach(id => acknowledged.current.add(id))
        await post(path + '/signal', { kind: 'read', ids }).catch(() => {
          ids.forEach(id => acknowledged.current.delete(id))
        })
      }
    }
    void markRead()
    document.addEventListener('visibilitychange', markRead)
    return () => { active = false; document.removeEventListener('visibilitychange', markRead) }
  }, [identity, messages.at(-1)?.server_seq, path])

  useEffect(() => {
    if (!autoDelete) return
    const expire = () => {
      const cutoff = Date.now() - autoDelete * 1000
      setMessages(old => old.filter(m => m.ts > cutoff))
      if ((useStore.getState().messages[id]?.at(-1)?.ts ?? Infinity) <= cutoff) useStore.getState().setMessages(id, [])
    }
    expire()
    const timer = window.setInterval(expire, 30000)
    return () => window.clearInterval(timer)
  }, [autoDelete, id, messages.at(-1)?.ts])

  const send: FederatedSession['send'] = async (body, kind, reply) => {
    const text = packFederatedMessage(body, kind, reply)
    if (!identity || !connected) throw new Error('Disconnected')
    if (!pending.current || pending.current.draft !== text) pending.current = { id: crypto.randomUUID(), draft: text }
    const current = await get<FederatedIdentity>(path + '/identity')
    const protectedText = await protectPresentationText(text)
    const pair = await encryptSignedPair(current.peer.id, current.peer.ik_pub, current.peer.kem_pub, protectedText, 'text', { federation: current })
    await post(path + '/messages', { id: pending.current.id, ...pair })
    pending.current = undefined
    refresh.current()
  }

  return <Chat remote={{
    id, send, messages, safetyNumber, error, autoDelete, isTyping,
    ready: connected,
    home: identity?.local.split('@')[1] || '',
    name: identity ? identity.peer.username + '@' + domain : domain,
    setTimer: async seconds => {
      try {
        await post(path + '/signal', { kind: 'timer', seconds })
        setAutoDelete(seconds)
      } catch (err) { alert(securityErrorText(err, 'chat.federated_upgrade')) }
    },
    typing: () => {
      if (!connected || Date.now() - lastTyping.current < 5000) return
      lastTyping.current = Date.now()
      void post(path + '/signal', { kind: 'typing' }).catch(() => {})
    },
  }} />
}

async function fingerprintMaterial(address: string, identity: string, signingKey: string) {
  const encoded = new TextEncoder().encode(JSON.stringify(['paperphone-federated-v1', address, identity, signingKey]))
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', encoded))
  return btoa(String.fromCharCode(...digest))
}
