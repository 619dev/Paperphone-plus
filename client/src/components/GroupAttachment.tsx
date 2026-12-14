import { useEffect, useRef, useState } from 'react'
import { useI18n } from '../hooks/useI18n'
import { openGroupAttachment, readGroupAttachment } from '../crypto/groupAttachments'

export default function GroupAttachment({ value, kind, save, view, label }: {
  value: string
  kind: string
  label?: string
  save: (blob: Blob, name: string, mime: string) => void
  view: (url: string) => void
}) {
  const { t } = useI18n()
  const [file, setFile] = useState<{ blob: Blob; url: string; name: string; mime: string }>()
  const [failed, setFailed] = useState(false)
  const [requested, setRequested] = useState(false)
  const trigger = useRef<HTMLButtonElement>(null)
  useEffect(() => {
    if (!label || kind === 'file' || requested || !trigger.current) return
    if (!window.IntersectionObserver) { setRequested(true); return }
    const observer = new IntersectionObserver(entries => {
      if (entries.some(entry => entry.isIntersecting)) setRequested(true)
    })
    observer.observe(trigger.current)
    return () => observer.disconnect()
  }, [kind, label, requested])
  useEffect(() => {
    if (!requested) return
    const controller = new AbortController()
    let url: string | undefined
    setFile(undefined)
    setFailed(false)
    const metadata = readGroupAttachment(value)
    if (!metadata) {
      setFailed(true)
      return
    }
    openGroupAttachment(metadata, controller.signal).then(blob => {
      if (controller.signal.aborted) return
      url = URL.createObjectURL(blob)
      setFile({ blob, url, name: metadata.name, mime: metadata.mime })
    }).catch(() => {
      if (!controller.signal.aborted) setFailed(true)
    })
    return () => {
      controller.abort()
      if (url) URL.revokeObjectURL(url)
    }
  }, [value, requested])

  if (!requested) return <button ref={trigger} className="btn btn-sm" type="button" onClick={() => setRequested(true)}>
    {(label && kind === 'file' && readGroupAttachment(value)?.name) || label || t('chat.open_encrypted_attachment')}
  </button>
  if (failed) return <span role="status">{t('chat.decrypt_failed')}</span>
  if (!file) return <span role="status">{t('common.loading')}</span>
  if (kind === 'image' && /^image\/(png|jpeg|gif|webp|avif|bmp)$/i.test(file.mime)) {
    return <img className="msg-image" src={file.url} alt="" onClick={() => view(file.url)} style={{ maxWidth: 'min(240px, 65vw)', borderRadius: 8 }} />
  }
  if (kind === 'video' && file.mime.startsWith('video/')) return <video src={file.url} controls style={{ maxWidth: 'min(260px, 65vw)' }} />
  if (kind === 'voice' && file.mime.startsWith('audio/')) return <audio src={file.url} controls style={{ height: 32, maxWidth: 'min(220px, 65vw)' }} />
  return <button className="btn btn-sm" onClick={() => save(file.blob, file.name, file.mime)}>{file.name}</button>
}
