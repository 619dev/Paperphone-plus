import { useEffect, useRef, useState } from 'react'
import { Film, ImageIcon, Mic, Paperclip, Plus, SendHorizonal, Smile, X } from 'lucide-react'
import { useI18n } from '../hooks/useI18n'
import { encodeContent, type MediaKind } from '../utils/federatedChat'
import { encryptGroupAttachment, MAX_GROUP_ATTACHMENT_BYTES } from '../crypto/groupAttachments'
import { uploadFileWithProgress } from '../api/http'
import { securityErrorText } from '../i18n/security'
import EmojiPicker from './EmojiPicker'

const options = [
  ['image', 'image/*', ImageIcon], ['video', 'video/*', Film], ['file', '*/*', Paperclip],
] as const

export default function FederatedComposer({ disabled, send, home }: {
  disabled: boolean
  send: (text: string) => Promise<void>
  home: string
}) {
  const { t } = useI18n()
  const [draft, setDraft] = useState('')
  const [panel, setPanel] = useState<'emoji' | 'more'>()
  const [busy, setBusy] = useState(false)
  const [progress, setProgress] = useState<number>()
  const [error, setError] = useState('')
  const [seconds, setSeconds] = useState<number>()
  const input = useRef<HTMLTextAreaElement>(null)
  const recorder = useRef<MediaRecorder | null>(null)
  const alive = useRef(true)
  const recording = seconds !== undefined
  const blocked = disabled || busy || recording

  useEffect(() => {
    alive.current = true
    return () => {
      alive.current = false
      const rec = recorder.current
      if (rec && rec.state !== 'inactive') rec.stop()
      rec?.stream.getTracks().forEach(track => track.stop())
    }
  }, [])

  async function submit(item: { kind: 'text'; text: string } | { kind: 'sticker'; fileId: string; type: string } | { kind: MediaKind; file: File }) {
    setPanel(undefined)
    setError('')
    setBusy(true)
    try {
      if (!('file' in item)) {
        await send(encodeContent(item))
        if (item.kind === 'text') setDraft('')
      } else {
        const { file: payload, kind } = item
        if (payload.size > MAX_GROUP_ATTACHMENT_BYTES) {
          setError(t('chat.attach_file') + ' ≤ 64 MiB')
          return
        }
        setProgress(0)
        const encrypted = await encryptGroupAttachment(payload)
        if (!alive.current) return
        const { url } = await uploadFileWithProgress(encrypted.file, setProgress)
        if (!alive.current) return
        const location = new URL(url, window.location.href)
        const value = encrypted.describe('https://' + home + location.pathname)
        await send(encodeContent({ kind, value }))
      }
    } catch (err) {
      setError(securityErrorText(err, 'file' in item ? 'chat.upload_failed' : 'chat.federated_unavailable'))
    } finally {
      setBusy(false)
      setProgress(undefined)
    }
  }

  async function record() {
    setPanel(undefined)
    setError('')
    setBusy(true)
    let stream: MediaStream | undefined
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: true })
      if (!alive.current) {
        stream.getTracks().forEach(track => track.stop())
        return
      }
      const rec = new MediaRecorder(stream)
      const chunks: Blob[] = []
      rec.ondataavailable = event => { if (event.data.size) chunks.push(event.data) }
      rec.start()
      recorder.current = rec
      setSeconds(0)
      const start = Date.now()
      const timer = window.setInterval(() => {
        const duration = Math.floor((Date.now() - start) / 1000)
        setSeconds(duration)
        if (duration >= 120 && rec.state === 'recording') rec.stop()
      }, 500)
      rec.onstop = () => {
        window.clearInterval(timer)
        rec.stream.getTracks().forEach(track => track.stop())
        setSeconds(undefined)
        if (!alive.current || recorder.current !== rec) return
        recorder.current = null
        const mime = chunks[0]?.type || rec.mimeType
        if (!chunks.length) return setError(t('chat.mic_failed'))
        void submit({ kind: 'voice', file: new File(chunks, mime.includes('mp4') ? 'voice.m4a' : 'voice.webm', { type: mime }) })
      }
    } catch {
      stream?.getTracks().forEach(track => track.stop())
      setError(t('chat.mic_failed'))
    } finally {
      setBusy(false)
    }
  }

  const sendText = () => {
    if (draft.trim() && !blocked) void submit({ kind: 'text', text: draft.trim() })
  }
  return <>
    {error && <div role="alert" style={{ padding: 8, color: 'var(--danger)' }}>{error}</div>}
    {progress !== undefined && <progress max={100} value={progress} style={{ width: '100%' }} />}
    <EmojiPicker showEmojiPanel={panel === 'emoji'} onEmoji={emoji => {
      const field = input.current
      if (!field) return
      const start = field.selectionStart
      const value = draft.slice(0, start) + emoji + draft.slice(field.selectionEnd)
      if (value.length <= 2048) setDraft(value)
      setPanel(undefined)
      field.focus()
      requestAnimationFrame(() => field.setSelectionRange(start + emoji.length, start + emoji.length))
    }} sendSticker={sticker => {
      if (!blocked) void submit({ kind: 'sticker', fileId: sticker.file_id, type: sticker.type || 'static' })
    }} />
    {panel === 'more' && <div className="chat-attachment-grid" style={{ padding: 16 }}>
      {options.map(([kind, accept, Icon]) => (
        <label key={kind} className="chat-attachment-item">
          <Icon size={24} />{t('chat.attach_' + kind)}
          <input hidden type="file" disabled={blocked} accept={accept} onChange={event => {
            const file = event.target.files?.[0]
            event.target.value = ''
            if (file) void submit({ file, kind })
          }} />
        </label>
      ))}
    </div>}
    <div className="chat-input-bar">
      {recording ? <>
        <button className="icon-btn" aria-label={t('common.cancel')} onClick={() => {
          const rec = recorder.current
          recorder.current = null
          if (rec?.state === 'recording') rec.stop()
        }}><X /></button>
        <span role="timer" style={{ flex: 1, alignSelf: 'center' }}>{t('chat.recording')} {seconds}s</span>
        <button className="send-btn" aria-label={t('common.send')} onClick={() => {
          if (recorder.current?.state === 'recording') recorder.current.stop()
        }}><SendHorizonal size={18} /></button>
      </> : <>
        <button className="icon-btn" disabled={blocked} aria-label={t('chat.attach_voice')} onClick={record}><Mic size={22} /></button>
        <textarea ref={input} rows={1} maxLength={2048} value={draft} disabled={busy}
          placeholder={t('chat.placeholder')} onChange={e => setDraft(e.target.value)}
          onFocus={() => setPanel(undefined)} onKeyDown={e => {
            if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && !e.nativeEvent.isComposing) {
              e.preventDefault()
              sendText()
            }
          }} />
        <button className="icon-btn" disabled={busy} aria-label="Emoji" aria-expanded={panel === 'emoji'}
          onClick={() => setPanel(panel === 'emoji' ? undefined : 'emoji')}><Smile size={22} /></button>
        {draft.trim()
          ? <button className="send-btn" disabled={blocked} onClick={sendText} aria-label={t('common.send')}><SendHorizonal size={18} /></button>
          : <button className="icon-btn" disabled={blocked} aria-label={t('chat.attach_more')} aria-expanded={panel === 'more'}
              onClick={() => setPanel(panel === 'more' ? undefined : 'more')}><Plus size={22} /></button>}
      </>}
    </div>
  </>
}
