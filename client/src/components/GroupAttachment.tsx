import { useEffect, useState } from 'react'
import { useI18n } from '../hooks/useI18n'
import { openGroupAttachment, readGroupAttachment } from '../crypto/groupAttachments'

export default function GroupAttachment({ value, kind, save, view }: {
  value: string
  kind: string
  save: (blob: Blob, name: string, mime: string) => void
  view: (url: string) => void
}) {
  const { t } = useI18n()
  const [file, setFile] = useState<{ blob: Blob; url: string; name: string; mime: string }>()
  const [failed, setFailed] = useState(false)
  const [requested, setRequested] = useState(false)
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

  if (!requested) return <button className="btn btn-sm" type="button" onClick={() => setRequested(true)}>
    {t('chat.open_encrypted_attachment')}
  </button>
  if (failed) return <span role="status">{t('chat.decrypt_failed')}</span>
  if (!file) return <span role="status">{t('common.loading')}</span>
  if (kind === 'image' && /^image\/(png|jpeg|gif|webp|avif|bmp)$/i.test(file.mime)) {
    return <img src={file.url} alt="" onClick={() => view(file.url)} style={{ maxWidth: 240, borderRadius: 8 }} />
  }
  if (kind === 'video' && file.mime.startsWith('video/')) return <video src={file.url} controls style={{ maxWidth: 260 }} />
  if (kind === 'voice' && file.mime.startsWith('audio/')) return <audio src={file.url} controls style={{ maxWidth: 220 }} />
  return <button className="btn btn-sm" onClick={() => save(file.blob, file.name, file.mime)}>{file.name}</button>
}
