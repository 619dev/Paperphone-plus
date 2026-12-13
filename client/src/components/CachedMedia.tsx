import { forwardRef, useEffect, useState, useRef, useImperativeHandle } from 'react'
import type { ComponentPropsWithoutRef } from 'react'
import { cachedMediaBlob } from '../utils/mediaCache'

function useMedia(src?: string) {
  const [resolved, setResolved] = useState<{ src: string; url: string }>()
  const [generation, setGeneration] = useState(0)
  useEffect(() => {
    if (!src || resolved?.src !== src || resolved.url !== src) return
    const refresh = () => setGeneration(value => value + 1)
    window.addEventListener('online', refresh)
    return () => window.removeEventListener('online', refresh)
  }, [resolved, src])
  const remote = !!src && !/^(blob:|data:)/i.test(src)
  useEffect(() => {
    if (!src || !remote) { setResolved(undefined); return }
    const controller = new AbortController()
    let objectUrl = ''
    const apply = (blob: Blob) => {
      if (controller.signal.aborted) return
      if (objectUrl) URL.revokeObjectURL(objectUrl)
      objectUrl = URL.createObjectURL(blob)
      setResolved({ src, url: objectUrl + (src.includes('#') ? '#' + src.split('#')[1] : '') })
    }
    cachedMediaBlob(src, undefined, controller.signal).then(apply).catch(() => { if (!controller.signal.aborted) setResolved({ src, url: src }) })
    return () => { controller.abort(); if (objectUrl) URL.revokeObjectURL(objectUrl) }
  }, [src, remote, generation])
  return remote ? (resolved?.src === src ? resolved.url : undefined) : src
}
export const CachedImage = forwardRef<HTMLImageElement, ComponentPropsWithoutRef<'img'> & { virtualize?: boolean }>(({ virtualize, ...props }, ref) => {
  const element = useRef<HTMLImageElement>(null)
  useImperativeHandle(ref, () => element.current!, [])
  const [visible, setVisible] = useState(false)
  const lazy = virtualize && typeof IntersectionObserver !== 'undefined'
  useEffect(() => {
    if (!lazy || !element.current) return
    const observer = new IntersectionObserver(([entry]) => setVisible(entry.isIntersecting), { rootMargin: '600px' })
    observer.observe(element.current)
    return () => observer.disconnect()
  }, [lazy])
  const src = useMedia(!lazy || visible ? props.src : undefined)
  return <img {...props} src={src} ref={element} />
})
export const CachedVideo = forwardRef<HTMLVideoElement, ComponentPropsWithoutRef<'video'>>((props, ref) => {
  const src = useMedia(props.src)
  const poster = useMedia(props.poster)
  return <video {...props} src={src} poster={poster} ref={ref} />
})
export const CachedAudio = forwardRef<HTMLAudioElement, ComponentPropsWithoutRef<'audio'>>((props, ref) => {
  const src = useMedia(props.src)
  return <audio {...props} src={src} ref={ref} />
})
