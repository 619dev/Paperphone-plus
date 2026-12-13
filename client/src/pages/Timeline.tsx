import { CachedImage, CachedVideo } from '../components/CachedMedia'
import { useEffect, useLayoutEffect, useState, useRef } from 'react'
import { useLocation, useNavigate } from 'react-router-dom'
import { get, post, del, uploadFileWithProgress, normalizeFileUrl } from '../api/http'
import { useStore } from '../store'
import { useI18n } from '../hooks/useI18n'
import { RefreshCw, ChevronLeft, ChevronRight, Film, Heart, ImageIcon, MessageCircle, Pencil, Trash2, VenetianMask, X, Play, FileText, User, Flag } from 'lucide-react'
import { readOfflineData, writeOfflineData } from '../utils/offlineCache'

/** Capture the first frame of a video File as a JPEG Blob */
const generateVideoThumbnail = (file: File): Promise<Blob | null> =>
  new Promise(resolve => {
    const video = document.createElement('video')
    video.preload = 'auto'
    video.muted = true
    video.playsInline = true
    const url = URL.createObjectURL(file)
    video.src = url

    video.onloadeddata = () => {
      video.currentTime = 0.1
    }
    video.onseeked = () => {
      const canvas = document.createElement('canvas')
      canvas.width = video.videoWidth
      canvas.height = video.videoHeight
      canvas.getContext('2d')!.drawImage(video, 0, 0)
      canvas.toBlob(blob => {
        URL.revokeObjectURL(url)
        resolve(blob)
      }, 'image/jpeg', 0.8)
    }
    video.onerror = () => { URL.revokeObjectURL(url); resolve(null) }
  })

const MAX_IMAGES = 50
const MAX_TEXT = 2048
const MAX_VIDEO_MINUTES = 10

const freshness = 5 * 60_000
function snapshot<T>(key: string) {
  return readOfflineData<{ data: T; time: number } | null>(key, null)
}
function persist(key: string, data: unknown) {
  writeOfflineData(key, { data, time: Date.now() })
}

export default function Timeline() {
  const { t } = useI18n()
  const navigate = useNavigate()
  const user = useStore(s => s.user)
  const [initial] = useState(() => snapshot<any[]>('timeline:feed'))
  const [posts, setPosts] = useState<any[]>(() => initial?.data ?? readOfflineData('timeline', []))
  const [sources, setSources] = useState<string[]>(() => readOfflineData('timeline:sources', []))
  const [canFederate, setCanFederate] = useState(false)
  const [server, setServer] = useState('')
  const [remotePosts, setRemotePosts] = useState<any[]>([])
  const [remoteLoading, setRemoteLoading] = useState(false)
  const [hasMoreRemote, setHasMoreRemote] = useState(false)
  const [remoteError, setRemoteError] = useState(false)
  const requestSequence = useRef(0)
  const listRef = useRef<HTMLDivElement>(null)
  const scrollPosition = useRef(0)
  const [loading, setLoading] = useState(!initial)
  const [showComposer, setShowComposer] = useState(false)
  const location = useLocation()
  const detail = location.state?.timelineDetail
  const selectedPost = detail?.server === server && detail?.account === user?.id ? detail.id : null
  const openPost = (id: number) => {
    scrollPosition.current = listRef.current?.scrollTop ?? 0
    navigate('.', { state: { timelineDetail: { id, server, account: user?.id } }, preventScrollReset: true })
  }
  useLayoutEffect(() => {
    if (!selectedPost && !showComposer && listRef.current) listRef.current.scrollTop = scrollPosition.current
  }, [selectedPost, showComposer])
  const blockedUsers = useStore(s => s.blockedUsers)

  const loadPosts = async () => {
    setLoading(true)
    try {
      const data = await get('/api/timeline')
      setPosts(data)
      persist('timeline:feed', data)
    } catch {}
    setLoading(false)
  }

  useEffect(() => {
    if (!initial || Date.now() - initial.time >= freshness) void loadPosts()
    get('/api/federation/sources').then(data => {
      setSources(data.servers)
      writeOfflineData('timeline:sources', data.servers)
      setCanFederate(data.publish_timeline)
    }).catch(() => {})
  }, [])

  const loadRemote = async (host: string, before?: number) => {
    const sequence = ++requestSequence.current
    setRemoteLoading(true)
    setRemoteError(false)
    try {
      const cursor = before === undefined ? '' : '&before=' + before
      const page = await get('/api/federation/timeline?server=' + encodeURIComponent(host) + cursor)
      if (sequence !== requestSequence.current) return
      const next = before === undefined ? page : [...remotePosts, ...page]
      setRemotePosts(next)
      persist('timeline:remote:' + host, next)
      setHasMoreRemote(page.length === 20)
    } catch {
      if (sequence === requestSequence.current) setRemoteError(true)
    } finally {
      if (sequence === requestSequence.current) setRemoteLoading(false)
    }
  }

  const selectServer = (host: string) => {
    ++requestSequence.current
    setServer(host)
    const cached = host ? snapshot<any[]>('timeline:remote:' + host) : null
    setRemotePosts(cached?.data ?? [])
    setHasMoreRemote(!!cached?.data.length && cached.data.length % 20 === 0)
    setRemoteLoading(false)
    setRemoteError(false)
    if (listRef.current) listRef.current.scrollTop = 0
    if (host && (!cached || Date.now() - cached.time >= freshness)) void loadRemote(host)
  }

  const displayedPosts = server ? remotePosts : posts
  const displayedLoading = server ? remoteLoading : loading
  const remoteDetail = server ? remotePosts.find(item => item.id === selectedPost) : undefined

  return (
    <>
      {showComposer && <PostComposer t={t} canFederate={canFederate} onBack={() => setShowComposer(false)} onPublished={() => { setShowComposer(false); loadPosts() }} />}
      {selectedPost && <PostDetail key={selectedPost} t={t} postId={selectedPost} user={user} remotePost={remoteDetail}
        onBack={() => navigate(-1)}
        onChange={post => {
          const next = post ? posts.map(item => item.id === selectedPost
            ? { ...item, like_count: post.likes?.length, comment_count: post.comments?.length } : item)
            : posts.filter(item => item.id !== selectedPost)
          setPosts(next)
          persist('timeline:feed', next)
        }} />}
    <div className="page" id="timeline-page" style={{ display: showComposer || selectedPost ? 'none' : undefined }}>
      <div className="page-header">
        <button className="back-btn" onClick={() => navigate(-1)}><ChevronLeft size={20} /></button>
        <h1>{t('timeline.title')}</h1>
        <button className="btn btn-sm" aria-label={t('timeline.refresh')} disabled={displayedLoading}
          onClick={() => server ? loadRemote(server) : loadPosts()}><RefreshCw size={16} /></button>
        <button className="btn btn-sm btn-primary" onClick={() => setShowComposer(true)} style={{ marginLeft: 'auto' }}>
          <Pencil size={14} /> {t('timeline.post')}
        </button>
      </div>
      {!!sources?.length && (
        <div aria-label={t('timeline.title')} style={{ padding: 8, display: 'flex', gap: 6, flexWrap: 'wrap' }}>
          <button type="button" className="btn btn-sm" aria-pressed={!server} onClick={() => selectServer('')}>{t('timeline.local_timeline')}</button>
          {sources.map(host => (
            <button type="button" className="btn btn-sm" key={host}
              aria-pressed={server === host} onClick={() => selectServer(host)}>{host}</button>
          ))}
        </div>
      )}
      <div ref={listRef} onScroll={e => { if (!selectedPost && !showComposer) scrollPosition.current = e.currentTarget.scrollTop }} className="page-body" style={{ padding: '4px 4px 80px' }}>
        {displayedLoading && <div className="loading-spinner" />}
        {remoteError && <div role="alert">{t('timeline.federation_unavailable')}</div>}

        {!displayedLoading && !remoteError && displayedPosts.length === 0 && (
          <div className="empty-state">
            <div className="icon"><FileText size={40} strokeWidth={1.5} /></div>
            <div>{t('timeline.empty')}</div>
          </div>
        )}

        {/* Masonry / Waterfall two-column grid */}
        <div style={{ columnCount: 2, columnGap: 4 }}>
          {displayedPosts.filter(p => server || !blockedUsers.includes(p.user_id)).map(p => {
            const cover = p.media?.[0]
            const isVideo = cover?.media_type === 'video'
            return (
              <div
                key={p.id}
                onClick={() => openPost(p.id)}
                style={{
                  breakInside: 'avoid',
                  marginBottom: 4,
                  borderRadius: 10,
                  overflow: 'hidden',
                  background: 'var(--bg-card)',
                  cursor: 'pointer',
                  boxShadow: '0 1px 3px rgba(0,0,0,0.08)',
                }}
              >
                {/* Cover image/video thumbnail */}
                {cover && (
                  <div style={{ position: 'relative' }}>
                    {isVideo && !cover.thumbnail ? (
                      <div style={{ aspectRatio: '4/5', display: 'grid', placeItems: 'center', background: '#24242a', color: 'white' }}>
                        <Play size={32} />
                      </div>
                    ) : (
                      <CachedImage
                        src={normalizeFileUrl(isVideo ? (cover.thumbnail || cover.url) : cover.url)}
                        alt=""
                        virtualize loading="lazy"
                        style={{ width: '100%', aspectRatio: '4/5', objectFit: 'cover', display: 'block' }}
                      />
                    )}
                    {isVideo && (
                      <div style={{
                        position: 'absolute', bottom: 6, right: 6,
                        background: 'rgba(0,0,0,0.6)', color: '#fff',
                        padding: '2px 6px', borderRadius: 4, fontSize: 11,
                        display: 'flex', alignItems: 'center', gap: 3,
                      }}>
                        <Play size={10} fill="#fff" /> {Math.floor((cover.duration || 0) / 60)}:{String((cover.duration || 0) % 60).padStart(2, '0')}
                      </div>
                    )}
                    {p.media?.length > 1 && !isVideo && (
                      <div style={{
                        position: 'absolute', top: 6, right: 6,
                        background: 'rgba(0,0,0,0.5)', color: '#fff',
                        padding: '1px 6px', borderRadius: 8, fontSize: 11,
                      }}>{p.media.length}</div>
                    )}
                  </div>
                )}
                {/* Text preview */}
                <div style={{ padding: '8px 10px 6px' }}>
                  <div style={{
                    fontSize: 13, fontWeight: 500, lineHeight: 1.4,
                    display: '-webkit-box', WebkitLineClamp: cover ? 2 : 8,
                    WebkitBoxOrient: 'vertical', overflow: 'hidden',
                    marginBottom: 6,
                  }}>
                    {p.text_content || ''}
                  </div>
                  <div style={{
                    display: 'flex', alignItems: 'center', justifyContent: 'space-between',
                    fontSize: 11, color: 'var(--text-muted)',
                  }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
                      <div className="avatar" style={{ width: 16, height: 16, fontSize: 9 }}>
                        {p.is_anonymous ? <VenetianMask size={18} /> : (p.user?.avatar ? <CachedImage src={p.user.avatar} alt="" /> : p.user?.nickname?.[0])}
                      </div>
                      <span style={{ overflowWrap: 'anywhere' }}>{p.is_anonymous ? t('timeline.anonymous') : server ? p.username : p.user?.nickname}</span>
                    </div>
                    <span><Heart size={14} fill="currentColor" /> {p.like_count || 0}</span>
                  </div>
                </div>
              </div>
            )
          })}
        </div>
        {server && hasMoreRemote && (
          <button className="btn btn-sm" type="button" disabled={remoteLoading}
            onClick={() => loadRemote(server, remotePosts[remotePosts.length - 1].id)}>{t('timeline.load_more')}</button>
        )}
      </div>
    </div>
    </>
  )
}

/* ═══════════════════════════════════════════════════════════════════════════
   Post Detail — full-screen view with comments
   ═══════════════════════════════════════════════════════════════════════════ */
function PostDetail({ t, postId, user, onBack, remotePost, onChange }: {
  onChange: (post: any) => void
  remotePost?: any
  t: (k: string) => string, postId: number, user: any, onBack: () => void
}) {
  const cacheKey = 'timeline:detail:' + postId
  const [cached] = useState(() => remotePost ? null : snapshot<any>(cacheKey))
  const [localPost, setPost] = useState<any>(cached?.data)
  const [failed, setFailed] = useState(false)
  const p = remotePost ?? localPost
  const [commentText, setCommentText] = useState('')
  const [isAnon, setIsAnon] = useState(false)
  const [imgIdx, setImgIdx] = useState(0)
  const [showReport, setShowReport] = useState(false)
  const [reportReason, setReportReason] = useState('')
  const [reportSubmitting, setReportSubmitting] = useState(false)
  const REPORT_REASONS = [
    { key: 'report.reason_offensive', value: 'offensive' },
    { key: 'report.reason_spam', value: 'spam' },
    { key: 'report.reason_harassment', value: 'harassment' },
    { key: 'report.reason_violence', value: 'violence' },
    { key: 'report.reason_other', value: 'other' },
  ]
  const handleReportPost = async () => {
    if (!reportReason) return
    setReportSubmitting(true)
    try {
      await post(`/api/report`, { target_type: 'timeline_post', target_id: String(postId), reason: reportReason })
      alert(t('report.success'))
      setShowReport(false)
      setReportReason('')
    } catch { alert(t('report.failed')) } finally { setReportSubmitting(false) }
  }

  const loadPost = async (changed = false) => {
    setFailed(false)
    try {
      const data = await get(`/api/timeline/${postId}`)
      setPost(data)
      persist(cacheKey, data)
      if (changed) onChange(data)
    } catch { setFailed(true) }
  }
  useEffect(() => {
    if (!remotePost && (!cached || Date.now() - cached.time >= freshness)) void loadPost()
  }, [postId, remotePost])

  const toggleLike = async () => {
    if (!p) return
    const liked = p.likes?.some((l: any) => l.id === user?.id)
    try {
      if (liked) await del(`/api/timeline/${postId}/like`)
      else await post(`/api/timeline/${postId}/like`, {})
      void loadPost(true)
    } catch {}
  }

  const submitComment = async () => {
    if (!commentText.trim()) return
    try {
      await post(`/api/timeline/${postId}/comments`, { text_content: commentText.trim(), is_anonymous: isAnon })
      setCommentText('')
      void loadPost(true)
    } catch {}
  }

  const deletePost = async () => {
    try { await del(`/api/timeline/${postId}`); writeOfflineData(cacheKey, null); onChange(null); onBack() } catch {}
  }

  if (!p) return <div className="page">
    <div className="page-header"><button className="back-btn" onClick={onBack}><ChevronLeft size={20} /></button></div>
    {failed ? <button className="btn" onClick={() => loadPost()}>{t('common.retry')}</button> : <div className="loading-spinner" />}
  </div>

  const liked = p.likes?.some((l: any) => l.id === user?.id)
  const isOwner = !remotePost && p.user_id === user?.id
  const images = p.media?.filter((m: any) => m.media_type === 'image') || []
  const video = p.media?.find((m: any) => m.media_type === 'video')

  return (
    <div className="page">
      <div className="page-header">
        <button className="back-btn" onClick={onBack}><ChevronLeft size={20} /></button>
        <h1>{t('timeline.detail')}</h1>
        {!remotePost && <button className="btn btn-sm" aria-label={t('timeline.refresh')} onClick={() => loadPost()}><RefreshCw size={16} /></button>}
        {isOwner && (
          <button className="icon-btn" onClick={deletePost} style={{ marginLeft: 'auto', color: 'var(--danger)' }}><Trash2 size={18} /></button>
        )}
        {!remotePost && !isOwner && (
          <button className="icon-btn" onClick={() => setShowReport(!showReport)} style={{ marginLeft: isOwner ? 0 : 'auto', color: 'var(--text-muted)' }} title={t('report.report_post')}><Flag size={18} /></button>
        )}
      </div>
      <div className="page-body" style={{ paddingBottom: 80 }}>
        {/* Media carousel / viewer */}
        {images.length > 0 && (
          <div>
            <div style={{ position: 'relative', background: '#000', minHeight: 200 }}>
              <CachedImage
                src={normalizeFileUrl(images[imgIdx]?.url)}
                alt=""
                style={{ width: '100%', maxHeight: '60vh', objectFit: 'contain', display: 'block' }}
              />
              {images.length > 1 && (
                <>
                  {imgIdx > 0 && (
                    <button onClick={() => setImgIdx(i => i - 1)} style={{
                      position: 'absolute', left: 8, top: '50%', transform: 'translateY(-50%)',
                      width: 32, height: 32, borderRadius: 16, background: 'rgba(0,0,0,0.5)',
                      color: '#fff', border: 'none', fontSize: 16, cursor: 'pointer',
                    }}><ChevronLeft size={20} /></button>
                  )}
                  {imgIdx < images.length - 1 && (
                    <button onClick={() => setImgIdx(i => i + 1)} style={{
                      position: 'absolute', right: 8, top: '50%', transform: 'translateY(-50%)',
                      width: 32, height: 32, borderRadius: 16, background: 'rgba(0,0,0,0.5)',
                      color: '#fff', border: 'none', fontSize: 16, cursor: 'pointer',
                    }}><ChevronRight size={14} /></button>
                  )}
                  <div style={{
                    position: 'absolute', bottom: 8, left: '50%', transform: 'translateX(-50%)',
                    background: 'rgba(0,0,0,0.5)', color: '#fff', padding: '2px 10px',
                    borderRadius: 10, fontSize: 12,
                  }}>{imgIdx + 1} / {images.length}</div>
                </>
              )}
            </div>
            {/* Thumbnail strip for many images */}
            {images.length > 1 && (
              <div style={{
                display: 'flex', gap: 2, overflowX: 'auto', padding: '4px 8px',
                background: 'var(--bg-card)',
              }}>
                {images.map((img: any, i: number) => (
                  <CachedImage
                    key={i}
                    src={normalizeFileUrl(img.url)}
                    alt=""
                    onClick={() => setImgIdx(i)}
                    style={{
                      width: 48, height: 48, objectFit: 'cover', borderRadius: 4,
                      border: i === imgIdx ? '2px solid var(--accent)' : '2px solid transparent',
                      cursor: 'pointer', flexShrink: 0, opacity: i === imgIdx ? 1 : 0.6,
                    }}
                  />
                ))}
              </div>
            )}
          </div>
        )}

        {video && (
          <CachedVideo
            src={normalizeFileUrl(video.url)}
            poster={video.thumbnail ? normalizeFileUrl(video.thumbnail) : undefined}
            controls
            playsInline
            preload="metadata"
            style={{ width: '100%', maxHeight: '60vh', background: '#000' }}
          />
        )}

        {/* Author + content */}
        <div style={{ padding: '16px' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 10, marginBottom: 12 }}>
            <div className="avatar avatar-sm">
              {p.is_anonymous ? <VenetianMask size={18} /> : (p.user?.avatar ? <CachedImage src={p.user.avatar} alt="" /> : p.user?.nickname?.[0]?.toUpperCase())}
            </div>
            <div>
              <div style={{ fontWeight: 600, fontSize: 14, overflowWrap: 'anywhere' }}>
                {p.is_anonymous ? t('timeline.anonymous') : remotePost ? p.username : p.user?.nickname}
              </div>
              <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>
                {new Date(p.created_at).toLocaleString()}
              </div>
            </div>
          </div>

          <div style={{ fontSize: 15, lineHeight: 1.7, whiteSpace: 'pre-wrap', marginBottom: 16 }}>
            {p.text_content}
          </div>

          {/* Actions */}
          {remotePost ? <span><Heart size={16} /> {p.like_count}</span> : <div style={{ display: 'flex', gap: 16, borderTop: '1px solid var(--border)', paddingTop: 12 }}>
            <button
              className={`btn btn-sm ${liked ? 'btn-primary' : 'btn-secondary'}`}
              onClick={toggleLike}
            >
              <Heart size={16} fill={liked ? 'currentColor' : 'none'} /> {p.likes?.length || 0}
            </button>
            <span style={{
              display: 'flex', alignItems: 'center', gap: 4,
              fontSize: 13, color: 'var(--text-muted)',
            }}>
              <MessageCircle size={16} /> {p.comments?.length || 0} {t('timeline.comments')}
            </span>
          </div>}
        </div>

        {/* Liked avatars */}
        {p.likes?.length > 0 && (
          <div style={{
            display: 'flex', flexWrap: 'wrap', gap: 4, padding: '0 16px 12px',
            alignItems: 'center',
          }}>
            <span style={{ fontSize: 12, color: 'var(--text-muted)', marginRight: 4 }}><Heart size={14} fill="currentColor" /></span>
            {p.likes.map((l: any) => (
              <div key={l.id} title={l.nickname} style={{
                width: 22, height: 22, borderRadius: 11, overflow: 'hidden',
                background: 'var(--bg-card)', border: '1px solid var(--border)',
                display: 'flex', alignItems: 'center', justifyContent: 'center',
                fontSize: 10, fontWeight: 600, color: 'var(--text-muted)',
              }}>
                {l.avatar ? <CachedImage src={l.avatar} alt="" style={{ width: '100%', height: '100%', objectFit: 'cover' }} /> : l.nickname?.[0]?.toUpperCase()}
              </div>
            ))}
          </div>
        )}

        {/* Comments */}
        {!remotePost && <div style={{ padding: '0 16px' }}>
          <div style={{ fontSize: 14, fontWeight: 600, marginBottom: 8 }}>
            <MessageCircle size={16} /> {t('timeline.comments')} ({p.comments?.length || 0})
          </div>
          {(p.comments || []).map((c: any) => (
            <div key={c.id} style={{
              padding: '8px 0', borderBottom: '1px solid var(--border)',
              display: 'flex', gap: 8,
            }}>
              <div className="avatar" style={{ width: 28, height: 28, fontSize: 12, flexShrink: 0 }}>
                {c.is_anonymous ? <VenetianMask size={18} /> : c.nickname?.[0]?.toUpperCase()}
              </div>
              <div>
                <div style={{ fontSize: 12, fontWeight: 600, marginBottom: 2 }}>
                  {c.is_anonymous ? t('timeline.anonymous') : c.nickname}
                  <span style={{ fontWeight: 400, color: 'var(--text-muted)', marginLeft: 8, fontSize: 11 }}>
                    {new Date(c.created_at).toLocaleString()}
                  </span>
                </div>
                <div style={{ fontSize: 14, lineHeight: 1.5 }}>{c.text_content}</div>
              </div>
            </div>
          ))}
        </div>}
        {showReport && (
          <div style={{ margin: '0 16px 12px', padding: 14, borderRadius: 12, background: 'var(--bg-card)', display: 'flex', flexDirection: 'column', gap: 8 }}>
            <div style={{ fontSize: 13, fontWeight: 600 }}>{t('report.reason')}</div>
            {REPORT_REASONS.map(r => (
              <div key={r.value} onClick={() => setReportReason(r.value)} style={{ display: 'flex', alignItems: 'center', gap: 6, padding: '6px 8px', borderRadius: 6, cursor: 'pointer', fontSize: 13, background: reportReason === r.value ? 'rgba(239,68,68,0.08)' : 'transparent' }}>
                <div style={{ width: 16, height: 16, borderRadius: 8, border: reportReason === r.value ? '2px solid #ef4444' : '2px solid var(--border)', display: 'flex', alignItems: 'center', justifyContent: 'center', flexShrink: 0 }}>
                  {reportReason === r.value && <div style={{ width: 8, height: 8, borderRadius: 4, background: '#ef4444' }} />}
                </div>
                <span>{t(r.key)}</span>
              </div>
            ))}
            <button className="btn btn-sm" onClick={handleReportPost} disabled={!reportReason || reportSubmitting} style={{ background: '#ef4444', color: '#fff', border: 'none', borderRadius: 8, padding: '10px 0', fontWeight: 600, fontSize: 13, opacity: !reportReason || reportSubmitting ? 0.5 : 1 }}>
              {reportSubmitting ? t('common.loading') : t('report.submit')}
            </button>
          </div>
        )}
      </div>

      {/* Comment input bar */}
      {!remotePost && <div style={{
        position: 'fixed', bottom: 0, left: 0, right: 0,
        display: 'flex', gap: 8, padding: '10px 12px',
        background: 'var(--bg-primary)', borderTop: '1px solid var(--border)',
        alignItems: 'center',
      }}>
        <button
          onClick={() => setIsAnon(!isAnon)}
          style={{
            width: 32, height: 32, borderRadius: 16, border: 'none',
            background: isAnon ? 'var(--accent)' : 'var(--bg-card)',
            fontSize: 16, cursor: 'pointer', flexShrink: 0,
          }}
          title={t('timeline.anonymous')}
        >{isAnon ? <VenetianMask size={18} /> : <User size={18} />}</button>
        <input
          className="input"
          placeholder={t('timeline.write_comment')}
          value={commentText}
          onChange={e => setCommentText(e.target.value)}
          onKeyDown={e => e.key === 'Enter' && submitComment()}
          style={{ flex: 1, fontSize: 14 }}
        />
        <button className="btn btn-sm btn-primary" onClick={submitComment}>
          {t('common.send')}
        </button>
      </div>}
    </div>
  )
}

/* ═══════════════════════════════════════════════════════════════════════════
   Post Composer — create new post
   ═══════════════════════════════════════════════════════════════════════════ */
function PostComposer({ t, onBack, onPublished, canFederate }: {
  canFederate: boolean
  t: (k: string) => string
  onBack: () => void
  onPublished: () => void
}) {
  const [text, setText] = useState('')
  const [images, setImages] = useState<string[]>([])
  const [videoUrl, setVideoUrl] = useState('')
  const [videoThumb, setVideoThumb] = useState('')
  const [videoDuration, setVideoDuration] = useState(0)
  const [mediaMode, setMediaMode] = useState<'none' | 'images' | 'video'>('none')
  const [isAnon, setIsAnon] = useState(false)
  const [federate, setFederate] = useState(false)
  const [submitting, setSubmitting] = useState(false)
  const [error, setError] = useState('')
  const [upload, setUpload] = useState<{ name: string; progress: number } | null>(null)
  const imageInputRef = useRef<HTMLInputElement>(null)
  const videoInputRef = useRef<HTMLInputElement>(null)

  const uploadOneFile = async (file: File): Promise<string> => {
    setUpload({ name: file.name, progress: 0 })
    const res = await uploadFileWithProgress(file, progress => setUpload({ name: file.name, progress }), 'permanent')
    return res.url
  }

  const handleImageSelect = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = Array.from(e.target.files || [])
    if (files.length === 0 || upload) return
    const remaining = MAX_IMAGES - images.length
    const toUpload = files.slice(0, remaining)
    setError('')
    for (const file of toUpload) {
      try {
        const url = await uploadOneFile(file)
        setImages(prev => [...prev, url])
        setMediaMode('images')
      } catch { setError(t('timeline.upload_failed')) }
    }
    setUpload(null)
    e.target.value = ''
  }

  const handleVideoSelect = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (!file || upload) return
    setUpload({ name: file.name, progress: 0 })
    setError('')
    const duration = await getVideoDuration(file)
    if (duration > MAX_VIDEO_MINUTES * 60) {
      setUpload(null)
      setError(t('timeline.video_too_long'))
      e.target.value = ''
      return
    }
    try {
      const url = await uploadOneFile(file)
      setVideoUrl(url)
      setVideoDuration(Math.round(duration))
      setMediaMode('video')

      // Generate and upload thumbnail from first frame
      const thumbBlob = await generateVideoThumbnail(file)
      if (thumbBlob) {
        const thumbFile = new File([thumbBlob], 'thumb.jpg', { type: 'image/jpeg' })
        const thumbUrl = await uploadOneFile(thumbFile)
        setVideoThumb(thumbUrl)
      }
    } catch { setError(t('timeline.upload_failed')) }
    setUpload(null)
    e.target.value = ''
  }

  const getVideoDuration = (file: File): Promise<number> => {
    return new Promise((resolve) => {
      const v = document.createElement('video')
      v.preload = 'metadata'
      v.onloadedmetadata = () => { URL.revokeObjectURL(v.src); resolve(v.duration) }
      v.onerror = () => resolve(0)
      v.src = URL.createObjectURL(file)
    })
  }

  const removeImage = (index: number) => {
    setImages(prev => prev.filter((_, i) => i !== index))
    if (images.length <= 1) setMediaMode('none')
  }

  const removeVideo = () => { setVideoUrl(''); setVideoThumb(''); setVideoDuration(0); setMediaMode('none') }

  const handlePublish = async () => {
    if (upload || (!text.trim() && images.length === 0 && !videoUrl)) return
    if (text.length > MAX_TEXT) { setError(t('timeline.text_too_long')); return }
    setSubmitting(true)
    setError('')

    const media: any[] = []
    if (mediaMode === 'images') {
      images.forEach(url => media.push({ url, media_type: 'image' }))
    }
    if (mediaMode === 'video' && videoUrl) {
      media.push({ url: videoUrl, media_type: 'video', duration: videoDuration, thumbnail: videoThumb || null })
    }

    try {
      await post('/api/timeline', {
        text_content: text.trim(),
        is_anonymous: isAnon,
        federate: canFederate && federate,
        media: media.length > 0 ? media : undefined,
      })
      onPublished()
    } catch { setError(t('timeline.publish_failed')) }
    finally { setSubmitting(false) }
  }

  return (
    <div className="page">
      <div className="page-header">
        <button className="back-btn" onClick={onBack}><ChevronLeft size={20} /></button>
        <h1>{t('timeline.new_post')}</h1>
        <button
          className="btn btn-sm btn-primary"
          onClick={handlePublish}
          disabled={!!upload || submitting || (!text.trim() && images.length === 0 && !videoUrl)}
          style={{ marginLeft: 'auto' }}
        >
          {submitting ? t('common.loading') : t('timeline.post')}
        </button>
      </div>
      <div className="page-body" style={{ padding: 16 }}>
        {/* Anonymous toggle */}
        <div style={{
          display: 'flex', alignItems: 'center', gap: 8, marginBottom: 12,
          padding: '8px 12px', borderRadius: 10, background: isAnon ? 'rgba(255,152,0,0.1)' : 'var(--bg-card)',
        }}>
          <button
            onClick={() => setIsAnon(!isAnon)}
            style={{
              width: 36, height: 36, borderRadius: 18, border: 'none',
              background: isAnon ? '#ff9800' : 'var(--border)',
              fontSize: 18, cursor: 'pointer',
            }}
          >{isAnon ? <VenetianMask size={18} /> : <User size={18} />}</button>
          <div>
            <div style={{ fontSize: 13, fontWeight: 600 }}>
              {isAnon ? t('timeline.posting_anonymous') : t('timeline.posting_public')}
            </div>
            <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>
              {isAnon ? t('timeline.anon_desc') : t('timeline.public_desc')}
            </div>
          </div>
        </div>

        {canFederate && <label>
          <input type="checkbox" checked={federate} onChange={event => setFederate(event.target.checked)} />
          {t('timeline.federate_post')}
        </label>}
        {/* Text input */}
        <textarea
          className="input"
          placeholder={t('timeline.write_something')}
          value={text}
          onChange={e => setText(e.target.value)}
          maxLength={MAX_TEXT}
          style={{ minHeight: 140, resize: 'vertical', fontSize: 15, lineHeight: 1.6 }}
        />
        <div style={{ textAlign: 'right', fontSize: 12, color: text.length > MAX_TEXT * 0.9 ? 'var(--danger)' : 'var(--text-muted)', marginBottom: 12 }}>
          {text.length}/{MAX_TEXT}
        </div>

        {error && <div className="error-msg" style={{ marginBottom: 12 }}>{error}</div>}

        {upload && <div role="status" aria-live="polite" style={{ marginBottom: 12 }}>
          <div style={{ fontSize: 13, marginBottom: 6, overflowWrap: 'anywhere' }}>{upload.name} · {upload.progress}%</div>
          <progress aria-label={upload.name} value={upload.progress} max={100} style={{ width: '100%' }} />
        </div>}
        {/* Image previews */}
        {mediaMode === 'images' && images.length > 0 && (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 4, marginBottom: 12 }}>
            {images.map((url, i) => (
              <div key={i} style={{ position: 'relative', paddingTop: '100%' }}>
                <CachedImage src={url} alt="" style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', objectFit: 'cover', borderRadius: 6 }} />
                <button
                  onClick={() => removeImage(i)}
                  style={{
                    position: 'absolute', top: 2, right: 2,
                    width: 20, height: 20, borderRadius: 10,
                    background: 'rgba(0,0,0,0.6)', color: '#fff',
                    border: 'none', fontSize: 11, cursor: 'pointer',
                    display: 'flex', alignItems: 'center', justifyContent: 'center',
                  }}
                ><X size={14} /></button>
              </div>
            ))}
          </div>
        )}

        {/* Video preview */}
        {mediaMode === 'video' && videoUrl && (
          <div style={{ position: 'relative', marginBottom: 12 }}>
            <CachedVideo src={videoUrl} controls style={{ width: '100%', borderRadius: 8, maxHeight: 260 }} />
            <button
              onClick={removeVideo}
              style={{
                position: 'absolute', top: 8, right: 8,
                width: 28, height: 28, borderRadius: 14,
                background: 'rgba(0,0,0,0.6)', color: '#fff',
                border: 'none', fontSize: 14, cursor: 'pointer',
              }}
            ><X size={14} /></button>
          </div>
        )}

        {/* Media buttons */}
        <div style={{ display: 'flex', gap: 12 }}>
          {mediaMode !== 'video' && (
            <button className="btn btn-secondary btn-sm" onClick={() => imageInputRef.current?.click()} disabled={!!upload || images.length >= MAX_IMAGES}>
              <ImageIcon size={16} /> {t('timeline.add_images')} ({images.length}/{MAX_IMAGES})
            </button>
          )}
          {(mediaMode !== 'images' || images.length === 0) && !videoUrl && (
            <button className="btn btn-secondary btn-sm" onClick={() => videoInputRef.current?.click()} disabled={!!upload}>
              <Film size={16} /> {t('timeline.add_video')}
            </button>
          )}
        </div>
        <input ref={imageInputRef} type="file" accept="image/*" multiple hidden onChange={handleImageSelect} />
        <input ref={videoInputRef} type="file" accept="video/*" hidden onChange={handleVideoSelect} />
      </div>
    </div>
  )
}
