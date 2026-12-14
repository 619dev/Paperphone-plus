import FederatedComposer from '../components/FederatedComposer'
import GroupAttachment from '../components/GroupAttachment'
import StickerMedia from '../components/StickerMedia'
import { decodeContent, federatedPath } from '../utils/federatedChat'
import { saveAttachmentBlob } from '../utils/saveAttachment'
import { useEffect, useRef, useState } from 'react'
import { useNavigate, useParams, useLocation } from 'react-router-dom'
import { ChevronLeft, Lock, X } from 'lucide-react'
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
  ts: number
}
interface ReadMessage extends Message { content: ReturnType<typeof decodeContent> }

export default function FederatedChat() {
  const { domain = '', requestId = '' } = useParams()
  const account = useStore(state => state.user?.id)
  return <Conversation key={`${account}:${domain}:${requestId}`} domain={domain} requestId={requestId} />
}

function Conversation({ domain, requestId }: { domain: string; requestId: string }) {
  const { t, lang } = useI18n()
  const navigate = useNavigate()
  const [identity, setIdentity] = useState<FederatedIdentity>()
  const [safetyNumber, setSafetyNumber] = useState('')
  const [messages, setMessages] = useState<ReadMessage[]>([])
  const [image, setImage] = useState('')
  const location = useLocation()
  const [error, setError] = useState('')
  const [connected, setConnected] = useState(false)
  const messageList = useRef<HTMLDivElement>(null)
  const refresh = useRef<() => void>(() => {})
  const pending = useRef<{ id: string; draft: string } | undefined>(undefined)
  const translate = useRef(t)
  translate.current = t
  const path = `/api/federated-contacts/${encodeURIComponent(domain)}/${encodeURIComponent(requestId)}`

  useEffect(() => {
    let mounted = true
    let reading = false
    let cursor: number | undefined
    let peer: FederatedIdentity | undefined

    const load = async () => {
      if (reading || !mounted) return
      reading = true
      try {
        if (!peer) {
          const loaded = await get<FederatedIdentity>(path + '/identity')
          await pinFederatedIdentity(loaded)
          const keys = getKeys()
          if (!keys) throw new Error(translate.current('crypto.local_keys'))
          const localKey = await fingerprintMaterial(loaded.local, keys.ik_pub, keys.sign_pub)
          const remoteKey = await fingerprintMaterial(loaded.peer.id, loaded.peer.ik_pub, loaded.peer.kem_pub)
          const number = await deriveSafetyNumber(localKey, remoteKey)
          if (!mounted) return
          peer = loaded
          setIdentity(loaded)
          setSafetyNumber(number)
        }
        const page = await get<Message[]>(path + '/messages' + (cursor === undefined ? '' : `?after=${cursor}`))
        const pinned = peer
        const complete: ReadMessage[] = await Promise.all(page.map(async message => {
          try {
            const text = await unprotectPresentationText(await decryptSignedMessage(message, { federation: pinned }))
            return { ...message, content: decodeContent(text, message.from) }
          } catch (error) {
            return { ...message, content: { kind: 'text' as const, text: securityErrorText(error, 'chat.federated_unavailable') } }
          }
        }))
        if (!mounted) return
        if (complete.length) {
          const last = complete[complete.length - 1]
          cursor = last.seq
          useStore.getState().setMessages(federatedPath(domain, requestId), [{
            id: last.id, from: last.from, ts: last.ts, msg_type: last.content.kind, ciphertext: '',
            decrypted: last.content.kind === 'text' ? last.content.text : undefined,
          }])
          setMessages(old => [...old, ...complete].slice(-500))
        }
        setConnected(true)
        setError('')
      } catch (error) {
        if (!mounted) return
        setConnected(false)
        setError(securityErrorText(error, 'chat.federated_unavailable'))
      } finally {
        reading = false
      }
    }
    refresh.current = () => { void load() }
    refresh.current()
    const timer = window.setInterval(load, 5000)
    const unsubscribe = onWs('federated_text_received', () => { void load() })
    return () => { mounted = false; window.clearInterval(timer); unsubscribe(); refresh.current = () => {} }
  }, [path])

  useEffect(() => {
    const list = messageList.current
    if (list) list.scrollTop = list.scrollHeight
  }, [messages])

  const send = async (text: string) => {
    if (!identity || !connected) throw new Error('Disconnected')
    if (!pending.current || pending.current.draft !== text) pending.current = { id: crypto.randomUUID(), draft: text }
    const current = await get<FederatedIdentity>(path + '/identity')
    const protectedText = await protectPresentationText(text)
    const pair = await encryptSignedPair(current.peer.id, current.peer.ik_pub, current.peer.kem_pub, protectedText, 'text', { federation: current })
    await post(path + '/messages', { id: pending.current.id, ...pair })
    pending.current = undefined
    refresh.current()
  }

  const renderContent = (content: ReadMessage['content']) => {
    if (content.kind === 'text') return content.text
    if (content.kind === 'sticker') return <StickerMedia fileId={content.fileId} type={content.type}
      width={128} height={128} alt={t('chat.stickers')} />
    return <GroupAttachment value={content.value} kind={content.kind} view={setImage}
      label={t('chats.' + content.kind)}
      save={(blob, name, mime) => void saveAttachmentBlob(blob, name, mime).catch(() => setError(t('chat.download_failed')))} />
  }

  return (
    <div className="page" id="chat-page">
      <header className="page-header">
        <button className="back-btn" onClick={() => navigate(location.state?.from === '/contacts' ? '/contacts' : '/chats')} aria-label={t('verify.back')}><ChevronLeft size={20} /></button>
        <h1 style={{ overflowWrap: 'anywhere' }}>{identity ? `${identity.peer.username}@${domain}` : domain}</h1>
      </header>
      <div style={{ padding: '8px 16px', color: 'var(--text-muted)', fontSize: 12 }}>
        <Lock size={13} /> {t('chat.encrypted')} {t('call.local_friends_only')}
        {safetyNumber && <details style={{ marginTop: 6 }}>
          <summary>{t('chat.federated_safety_number')}</summary>
          <span style={{ overflowWrap: 'anywhere' }}>{safetyNumber}</span>
        </details>}
      </div>
      <div className="chat-messages" style={{ flex: 1, overflow: 'auto' }} ref={messageList}>
        {messages.map(message => (
          <div key={message.seq} style={{
            alignSelf: message.from === identity?.local ? 'flex-end' : 'flex-start',
            background: 'var(--bg-card)', border: '1px solid var(--border)', borderRadius: 12,
            padding: '8px 12px', marginBottom: 8, maxWidth: '85%', whiteSpace: 'pre-wrap', overflowWrap: 'anywhere',
          }}>
            {renderContent(message.content)}
            <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>
              {new Date(message.ts).toLocaleTimeString(lang, { hour: '2-digit', minute: '2-digit' })}
            </div>
          </div>
        ))}
      </div>
      {error && <p role="alert" style={{ padding: '8px 16px', color: 'var(--danger)' }}>{error}</p>}
      <FederatedComposer disabled={!connected || !identity} send={send} home={identity?.local.split('@')[1] || ''} />
      {image && <button aria-label={t('verify.back')} onClick={() => setImage('')} style={{
        position: 'fixed', inset: 0, background: '#000d', zIndex: 1000, color: 'white',
      }}>
        <X style={{ position: 'absolute', top: '10%', right: 20 }} />
        <img src={image} alt="" style={{ maxWidth: '100%', maxHeight: '90vh' }} />
      </button>}
    </div>
  )
}

async function fingerprintMaterial(address: string, identity: string, signingKey: string) {
  const encoded = new TextEncoder().encode(JSON.stringify(['paperphone-federated-v1', address, identity, signingKey]))
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', encoded))
  return btoa(String.fromCharCode(...digest))
}
