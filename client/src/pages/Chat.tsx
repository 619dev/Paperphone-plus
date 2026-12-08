import GroupAttachment from '../components/GroupAttachment'
import { encryptGroupAttachment, openGroupAttachment, readGroupAttachment, MAX_GROUP_ATTACHMENT_BYTES } from '../crypto/groupAttachments'
import { CachedImage, CachedVideo, CachedAudio } from '../components/CachedMedia'
import { SecurityError, securityErrorText } from '../i18n/security'
import { getGroupHistory, getNewGroupMessages } from '../api/groupHistory'
import { encryptSignedPair, decryptSignedMessage } from '../crypto/authenticatedMessaging'
import IdentityBadge, { IdentityPrompt } from '../components/IdentityBadge'
import { useEffect, useRef, useState, useCallback, ReactNode } from 'react'
import { Capacitor, registerPlugin } from '@capacitor/core'
import { useParams, useNavigate, useSearchParams } from 'react-router-dom'
import { useStore } from '../store'
import { useI18n } from '../hooks/useI18n'
import { useCallContext } from '../contexts/CallContext'
import { useGroupCallContext } from '../contexts/GroupCallContext'
import { get, post, put, uploadFileWithProgress, normalizeFileUrl, downloadFileFromServer } from '../api/http'
import { sendWs, onWs } from '../api/socket'
import { getKeys } from '../crypto/keystore'
import { inspectHybridProtocol } from '../crypto/ratchet'
import { protectPresentationText, unprotectPresentationText } from '../crypto/presentationCrypto'
import { encryptGroupMessage, decryptGroupMessage, fetchGroupKeys, MissingGroupKey } from '../crypto/signedGroups'
import { ChevronLeft, ChevronDown, Lock, Settings, Timer, ImageIcon, Film, Plus, Mic, Download, Paperclip, AlertTriangle, Clock, Package as PackageIcon, FileText, File as FileIcon, Image as LucideImage, Music, Video, Check, CheckCheck, Phone, VideoIcon, SendHorizonal, Shield, Sticker, Smile, Hand, Heart, PartyPopper, Cat, Sandwich, Rocket, Lightbulb, Turtle, Rabbit, Volume2, ArrowDown, WifiOff, X, ZoomIn, ZoomOut } from 'lucide-react'
import StickerMedia from '../components/StickerMedia'
import { decodeMessagePayload, encodeMessagePayload, type ReplyReference } from '../utils/messagePayload'
import { cacheSticker, cacheStickerPack } from '../utils/stickerCache'
import { readOfflineData, writeOfflineData } from '../utils/offlineCache'
import { useKeepAwake } from '../hooks/useKeepAwake'

interface AttachmentSaverPlugin {
  begin(options: { fileName: string; mimeType: string }): Promise<{ id: string }>
  append(options: { id: string; data: string }): Promise<void>
  finish(options: { id: string }): Promise<void>
  abort(options: { id: string }): Promise<void>
}

const AttachmentSaver = registerPlugin<AttachmentSaverPlugin>('AttachmentSaver')
const NATIVE_SAVE_CHUNK_SIZE = 512 * 1024

// Auto-delete options (seconds)
const AUTO_DELETE_OPTIONS = [
  { value: 0, key: 'auto_delete.off' },
  { value: 86400, key: 'auto_delete.1d' },
  { value: 259200, key: 'auto_delete.3d' },
  { value: 604800, key: 'auto_delete.7d' },
  { value: 2592000, key: 'auto_delete.30d' },
]

const MAX_BATCH_DOWNLOADS = 20
const DOWNLOADABLE_MESSAGE_TYPES = new Set(['image', 'video', 'voice', 'file'])

interface DownloadableMessage {
  url: string
  fileName: string
  encryptedGroupMedia?: ReturnType<typeof readGroupAttachment>
}

function downloadableMessage(msgType: string, text: string): DownloadableMessage | null {
  if (!DOWNLOADABLE_MESSAGE_TYPES.has(msgType) || !text) return null
  const encrypted = readGroupAttachment(text)
  if (encrypted) return { url: encrypted.url, fileName: encrypted.name, encryptedGroupMedia: encrypted }
  let url = text
  let fileName = ''
  if (msgType === 'video' || msgType === 'file') {
    try {
      const meta = JSON.parse(text)
      url = meta.url || ''
      fileName = meta.fileName || ''
    } catch { /* Backward-compatible messages may contain a plain URL. */ }
  }
  if (!url) return null
  if (!fileName) {
    try { fileName = decodeURIComponent(new URL(normalizeFileUrl(url)).pathname.split('/').pop() || '') } catch {}
  }
  const fallbackExtension = msgType === 'image' ? 'jpg' : msgType === 'video' ? 'mp4' : msgType === 'voice' ? 'wav' : 'bin'
  return { url: normalizeFileUrl(url), fileName: fileName || `${msgType}.${fallbackExtension}` }
}

// Emoji data
const EMOJI_CATEGORIES = [
  { icon: Smile, label: 'Smileys', emojis: ['😀','😃','😄','😁','😆','😅','🤣','😂','🙂','😉','😊','😇','🥰','😍','🤩','😘','😗','☺️','😚','😙','🥲','😋','😛','😜','🤪','😝','🤑','🤗','🤭','🫡','🤫','🤔','🫠','🤐','🤨','😐','😑','😶','🫥','😏','😒','🙄','😬','🤥','😌','😔','😪','🤤','😴','😷','🤒','🤕','🤢','🤮','🥴','😵','🤯','🥶','🥵','😱','😨','😰','😥','😢','😭','😤','😠','😡','🤬','😈','👿','💀','☠️','💩','🤡','👹','👺','👻','👽','👾','🤖'] },
  { icon: Hand, label: 'Gestures', emojis: ['👋','🤚','🖐️','✋','🖖','🫱','🫲','🫳','🫴','👌','🤌','🤏','✌️','🤞','🫰','🤟','🤘','🤙','👈','👉','👆','🖕','👇','☝️','🫵','👍','👎','✊','👊','🤛','🤜','👏','🙌','🫶','👐','🤲','🤝','🙏','💪','🦵','🦶','👂','🦻','👃','🧠','🦷','🦴','👀','👁️','👅','👄'] },
  { icon: Heart, label: 'Hearts', emojis: ['❤️','🧡','💛','💚','💙','💜','🖤','🤍','🤎','💔','❤️‍🔥','❤️‍🩹','❣️','💕','💞','💓','💗','💖','💘','💝','💟','♥️','🫀','💋','💌','💐','🌹','🥀','🌷','🌸','🌺','🌻','🌼','💎','✨','🌟','⭐','🔥','💫','⚡','☀️','🌈'] },
  { icon: PartyPopper, label: 'Celebrate', emojis: ['🎉','🎊','🎈','🎁','🎀','🎗️','🏆','🏅','🥇','🥈','🥉','⚽','🏀','🏈','⚾','🎾','🏐','🏉','🎱','🏓','🏸','🥊','🎿','🏂','🏋️','🤸','⛹️','🤾','🚴','🏊','🤽','🧗','🏄','🎮','🎯','🎲','🎰','🎵','🎶','🎤','🎸','🎹','🎺','🎻','🥁','📷','🎬','🎨'] },
  { icon: Cat, label: 'Animals', emojis: ['🐶','🐱','🐭','🐹','🐰','🦊','🐻','🐼','🐻‍❄️','🐨','🐯','🦁','🐮','🐷','🐸','🐵','🙈','🙉','🙊','🐒','🐔','🐧','🐦','🐤','🦄','🐴','🫏','🐝','🪱','🐛','🦋','🐌','🐞','🐜','🪲','🪳','🐢','🐍','🦎','🐙','🦑','🦐','🦞','🦀','🐡','🐠','🐟','🐬','🐳','🐋','🦈','🐊'] },
  { icon: Sandwich, label: 'Food', emojis: ['🍏','🍎','🍐','🍊','🍋','🍌','🍉','🍇','🍓','🫐','🍈','🍒','🍑','🥭','🍍','🥥','🥝','🍅','🍆','🥑','🥦','🥬','🥒','🌶️','🫑','🌽','🥕','🫒','🧄','🧅','🥔','🍠','🥐','🍞','🥖','🥨','🧀','🥚','🍳','🧈','🥞','🧇','🥓','🥩','🍗','🍖','🌭','🍔','🍟','🍕','🌮','🌯','🫔','🥙','🧆','🥗','🍝','🍜','🍲','🍛','🍣','🍱','🥟','🍤','🍙','🍚','🍘','🍥','🥮','🍢','🧁','🎂','🍰','🍩','🍪','🍫','🍬','🍭','🍮','🍯','🍼','🥤','☕','🍵','🧃','🍶','🍺','🍷','🥂','🍹'] },
  { icon: Rocket, label: 'Travel', emojis: ['🚗','🚕','🚙','🚌','🚎','🏎️','🚓','🚑','🚒','🚐','🛻','🚚','🚛','🚜','🏍️','🛵','🚲','🛴','🛹','🛼','🚁','🛸','🚀','✈️','🛩️','🛰️','🚢','⛵','🛥️','🚤','⛴️','🏠','🏡','🏢','🏬','🏭','🏗️','🗼','🗽','⛪','🕌','🕍','⛩️','🕋','⛲','⛺','🌁','🌃','🌆','🌇','🌉','🌌','🎠','🎡','🎢','🏖️','🏝️','🏰','🗻','🌋'] },
  { icon: Lightbulb, label: 'Objects', emojis: ['💡','🔦','🕯️','📱','💻','⌨️','🖥️','🖨️','🖱️','🖲️','💾','💿','📀','📷','📹','🎥','📞','☎️','📺','📻','🎙️','⏰','⌚','📡','🔋','🪫','🔌','💰','💸','💳','💎','⚖️','🔧','🪛','🔨','⛏️','🪚','🔩','⚙️','🧲','🔬','🔭','📡','💉','💊','🩹','🩺','🚪','🪞','🛏️','🪑','🚽','🧹','🧺','🧼','📦','📮','📬','📨','📩','📝','📁','📂','📅','📆','📎','📌','📍','✂️','🔒','🔓','🗝️','🔑'] },
]

const RECENT_EMOJI_KEY = 'pp_recent_emoji'
const STICKER_PACKS_CACHE_KEY = 'sticker-packs'
const STICKER_PACK_CACHE_PREFIX = 'sticker-pack:'
const MAX_VOICE_DURATION_SECONDS = 120
const MAX_IMAGES_PER_SEND = 20

function formatFileSize(bytes: number): string {
  if (bytes < 1024) return bytes + ' B'
  if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB'
  return (bytes / (1024 * 1024)).toFixed(1) + ' MB'
}

// ── Upload progress overlay component ──────────────────────────
function UploadOverlay({ progress, label }: { progress: number; label: string }) {
  return (
    <div style={{
      position: 'fixed', inset: 0, zIndex: 9999,
      background: 'rgba(0,0,0,0.55)', backdropFilter: 'blur(4px)',
      display: 'flex', alignItems: 'center', justifyContent: 'center',
      animation: 'fade-in .2s ease',
    }}>
      <div style={{
        background: 'var(--bg-card)', borderRadius: 20, padding: '32px 48px',
        display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 16,
        minWidth: 220, boxShadow: '0 8px 32px rgba(0,0,0,0.3)',
      }}>
        {/* Animated ring */}
        <div style={{ position: 'relative', width: 72, height: 72 }}>
          <svg width={72} height={72} viewBox="0 0 72 72" style={{ transform: 'rotate(-90deg)' }}>
            <circle cx={36} cy={36} r={30} fill="none" stroke="var(--border)" strokeWidth={5} />
            <circle cx={36} cy={36} r={30} fill="none" stroke="var(--accent)" strokeWidth={5}
              strokeDasharray={188.5} strokeDashoffset={188.5 * (1 - progress / 100)}
              strokeLinecap="round"
              style={{ transition: 'stroke-dashoffset .3s ease' }}
            />
          </svg>
          <div style={{
            position: 'absolute', inset: 0, display: 'flex', alignItems: 'center', justifyContent: 'center',
            fontWeight: 700, fontSize: 16, color: 'var(--accent)',
          }}>
            {progress}%
          </div>
        </div>
        <div style={{ fontSize: 14, color: 'var(--text-primary)', fontWeight: 500, textAlign: 'center' }}>
          {label}
        </div>
      </div>
    </div>
  )
}

// ── Image Viewer Component ──────────────────────────────────────
function ImageViewer({ src, onClose }: { src: string; onClose: () => void }) {
  const [scale, setScale] = useState(1)
  const [position, setPosition] = useState({ x: 0, y: 0 })
  const [isDragging, setIsDragging] = useState(false)
  const [dragStart, setDragStart] = useState({ x: 0, y: 0 })
  const [lastTap, setLastTap] = useState(0)
  const [initialPinchDist, setInitialPinchDist] = useState(0)
  const [initialPinchScale, setInitialPinchScale] = useState(1)
  const imgRef = useRef<HTMLDivElement>(null)

  const handleDoubleClick = () => {
    if (scale > 1) {
      setScale(1)
      setPosition({ x: 0, y: 0 })
    } else {
      setScale(2.5)
    }
  }

  const handleTouchStart = (e: React.TouchEvent) => {
    if (e.touches.length === 2) {
      // Pinch start
      const dist = Math.hypot(
        e.touches[0].clientX - e.touches[1].clientX,
        e.touches[0].clientY - e.touches[1].clientY
      )
      setInitialPinchDist(dist)
      setInitialPinchScale(scale)
    } else if (e.touches.length === 1) {
      // Double tap detection
      const now = Date.now()
      if (now - lastTap < 300) {
        handleDoubleClick()
        setLastTap(0)
        return
      }
      setLastTap(now)

      // Drag start (only when zoomed)
      if (scale > 1) {
        setIsDragging(true)
        setDragStart({
          x: e.touches[0].clientX - position.x,
          y: e.touches[0].clientY - position.y,
        })
      }
    }
  }

  const handleTouchMove = (e: React.TouchEvent) => {
    if (e.touches.length === 2) {
      // Pinch zoom
      const dist = Math.hypot(
        e.touches[0].clientX - e.touches[1].clientX,
        e.touches[0].clientY - e.touches[1].clientY
      )
      if (initialPinchDist > 0) {
        const newScale = Math.min(5, Math.max(0.5, initialPinchScale * (dist / initialPinchDist)))
        setScale(newScale)
      }
      e.preventDefault()
    } else if (e.touches.length === 1 && isDragging && scale > 1) {
      setPosition({
        x: e.touches[0].clientX - dragStart.x,
        y: e.touches[0].clientY - dragStart.y,
      })
      e.preventDefault()
    }
  }

  const handleTouchEnd = () => {
    setIsDragging(false)
    setInitialPinchDist(0)
    if (scale <= 0.8) {
      onClose()
    } else if (scale < 1) {
      setScale(1)
      setPosition({ x: 0, y: 0 })
    }
  }

  const handleMouseDown = (e: React.MouseEvent) => {
    if (scale > 1) {
      setIsDragging(true)
      setDragStart({ x: e.clientX - position.x, y: e.clientY - position.y })
    }
  }

  const handleMouseMove = (e: React.MouseEvent) => {
    if (isDragging && scale > 1) {
      setPosition({ x: e.clientX - dragStart.x, y: e.clientY - dragStart.y })
    }
  }

  const handleMouseUp = () => {
    setIsDragging(false)
  }

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault()
    const delta = e.deltaY > 0 ? -0.2 : 0.2
    setScale(prev => Math.min(5, Math.max(0.5, prev + delta)))
  }

  const handleBackdropClick = (e: React.MouseEvent) => {
    if (e.target === e.currentTarget) onClose()
  }

  const handleDownload = async () => {
    try {
      const response = await fetch(src)
      const blob = await response.blob()
      const blobUrl = URL.createObjectURL(blob)
      const a = document.createElement('a')
      a.href = blobUrl
      a.download = `image_${Date.now()}.${blob.type.split('/')[1] || 'jpg'}`
      document.body.appendChild(a)
      a.click()
      document.body.removeChild(a)
      URL.revokeObjectURL(blobUrl)
    } catch {
      // Fallback: open in new tab
      window.open(src, '_blank')
    }
  }

  return (
    <div
      style={{
        position: 'fixed', inset: 0, zIndex: 10000,
        background: 'rgba(0,0,0,0.92)', display: 'flex',
        flexDirection: 'column', animation: 'fade-in .2s ease',
      }}
      onClick={handleBackdropClick}
    >
      {/* Top bar */}
      <div style={{
        display: 'flex', justifyContent: 'space-between', alignItems: 'center',
        padding: '12px 16px', paddingTop: 'max(12px, env(safe-area-inset-top))',
        flexShrink: 0,
      }}>
        <button onClick={onClose} style={{
          width: 36, height: 36, borderRadius: 18,
          background: 'rgba(255,255,255,0.15)', border: 'none',
          color: '#fff', cursor: 'pointer',
          display: 'flex', alignItems: 'center', justifyContent: 'center',
        }}><X size={20} /></button>
        <div style={{ display: 'flex', gap: 8 }}>
          <button onClick={() => setScale(s => Math.max(0.5, s - 0.5))} style={{
            width: 36, height: 36, borderRadius: 18,
            background: 'rgba(255,255,255,0.15)', border: 'none',
            color: '#fff', cursor: 'pointer',
            display: 'flex', alignItems: 'center', justifyContent: 'center',
          }}><ZoomOut size={18} /></button>
          <button onClick={() => setScale(s => Math.min(5, s + 0.5))} style={{
            width: 36, height: 36, borderRadius: 18,
            background: 'rgba(255,255,255,0.15)', border: 'none',
            color: '#fff', cursor: 'pointer',
            display: 'flex', alignItems: 'center', justifyContent: 'center',
          }}><ZoomIn size={18} /></button>
        </div>
      </div>

      {/* Image area */}
      <div
        ref={imgRef}
        style={{
          flex: 1, display: 'flex', alignItems: 'center', justifyContent: 'center',
          overflow: 'hidden', cursor: scale > 1 ? 'grab' : 'default',
          touchAction: 'none',
        }}
        onDoubleClick={handleDoubleClick}
        onTouchStart={handleTouchStart}
        onTouchMove={handleTouchMove}
        onTouchEnd={handleTouchEnd}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        onWheel={handleWheel}
      >
        <CachedImage
          src={src}
          alt=""
          draggable={false}
          style={{
            maxWidth: '100%', maxHeight: '100%', objectFit: 'contain',
            transform: `translate(${position.x}px, ${position.y}px) scale(${scale})`,
            transition: isDragging ? 'none' : 'transform 0.2s ease',
            userSelect: 'none',
          }}
        />
      </div>

      {/* Bottom bar */}
      <div style={{
        display: 'flex', justifyContent: 'center', gap: 24,
        padding: '12px 16px', paddingBottom: 'max(12px, env(safe-area-inset-bottom))',
        flexShrink: 0,
      }}>
        <button onClick={handleDownload} style={{
          display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 4,
          background: 'none', border: 'none', color: '#fff',
          cursor: 'pointer', fontSize: 11,
        }}>
          <div style={{
            width: 44, height: 44, borderRadius: 22,
            background: 'rgba(255,255,255,0.15)',
            display: 'flex', alignItems: 'center', justifyContent: 'center',
          }}><Download size={20} /></div>
          Save
        </button>
      </div>
    </div>
  )
}

const EMPTY_MSGS: any[] = []

export default function Chat() {
  const { id } = useParams<{ id: string }>()
  const [searchParams] = useSearchParams()
  const isGroup = searchParams.get('group') === '1'
  const { t, lang } = useI18n()
  const navigate = useNavigate()
  const user = useStore(s => s.user)
  const messages = useStore(s => s.messages[id!] ?? EMPTY_MSGS)
  const setMessages = useStore(s => s.setMessages)
  const clearUnread = useStore(s => s.clearUnread)
  const friends = useStore(s => s.friends)
  const groups = useStore(s => s.groups)
  const wsConnected = useStore(s => s.wsConnected)

  // ── WebRTC Call (global context) ──
  const call = useCallContext()
  const groupCall = useGroupCallContext()

  const [input, setInput] = useState('')
  const [typing, setTyping] = useState(false)
  const [showSettings, setShowSettings] = useState(false)
  const [presentationStateVersion, setPresentationStateVersion] = useState(0)

  useEffect(() => {
    const update = () => {
      setPresentationStateVersion(v => v + 1)
    }
    window.addEventListener('paperphone:presentation-state-changed', update)
    return () => window.removeEventListener('paperphone:presentation-state-changed', update)
  }, [])
  const [sending, setSending] = useState(false)
  const [showEmojiPanel, setShowEmojiPanel] = useState(false)
  const [viewingImage, setViewingImage] = useState<string | null>(null)
  const [showAttachPanel, setShowAttachPanel] = useState(false)
  const [historyLoaded, setHistoryLoaded] = useState(false)
  const [showJumpToBottom, setShowJumpToBottom] = useState(false)
  const [replyingTo, setReplyingTo] = useState<ReplyReference | null>(null)
  const [messageMenu, setMessageMenu] = useState<{ reply: ReplyReference; x: number; y: number } | null>(null)
  const [downloadSelectionMode, setDownloadSelectionMode] = useState(false)
  const [selectedDownloads, setSelectedDownloads] = useState<Map<string, DownloadableMessage>>(new Map())
  const [downloadProgress, setDownloadProgress] = useState<{ completed: number; total: number } | null>(null)
  const [emojiTab, setEmojiTab] = useState<'emoji' | 'sticker'>('emoji')
  const [emojiCat, setEmojiCat] = useState(-1)
  const [stickerPacks, setStickerPacks] = useState<any[]>(() => readOfflineData(STICKER_PACKS_CACHE_KEY, []))
  const [currentPack, setCurrentPack] = useState(0)
  const [stickerCache, setStickerCache] = useState<Record<string, any[]>>(() => {
    const packs = readOfflineData<any[]>(STICKER_PACKS_CACHE_KEY, [])
    return Object.fromEntries(packs.map(pack => [
      pack.name,
      readOfflineData<any[]>(`${STICKER_PACK_CACHE_PREFIX}${pack.name}`, []),
    ]).filter(([, stickers]) => stickers.length > 0))
  })
  const [loadingStickers, setLoadingStickers] = useState(false)
  // Upload progress
  const [uploadProgress, setUploadProgress] = useState(-1) // -1 = hidden
  const [uploadLabel, setUploadLabel] = useState('')
  const [savingAttachmentUrl, setSavingAttachmentUrl] = useState<string | null>(null)
  // Voice recording
  const [isRecording, setIsRecording] = useState(false)
  const [recordDuration, setRecordDuration] = useState(0)
  const [recordVoiceMode, setRecordVoiceMode] = useState<'normal'|'slow'|'fast'>('normal')

  const bottomRef = useRef<HTMLDivElement>(null)
  const messagesContainerRef = useRef<HTMLDivElement>(null)
  const scrollRestoredRef = useRef(false)
  const isNearBottomRef = useRef(true)
  const typingTimer = useRef<any>(null)
  const inputRef = useRef<HTMLTextAreaElement>(null)
  const imageInputRef = useRef<HTMLInputElement>(null)
  const videoInputRef = useRef<HTMLInputElement>(null)
  const fileInputRef = useRef<HTMLInputElement>(null)
  const sendingRef = useRef(false)
  const fileUploadRef = useRef(false)
  const attachmentSaveRef = useRef(false)
  const mediaRecRef = useRef<MediaRecorder | null>(null)
  const recChunksRef = useRef<Blob[]>([])
  const recStartRef = useRef<number>(0)
  const recIntervalRef = useRef<any>(null)
  const recTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const mediaStreamRef = useRef<MediaStream | null>(null)
  const recordVoiceModeRef = useRef<'normal'|'slow'|'fast'>('normal')
  const longPressTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const longPressOriginRef = useRef<{ x: number; y: number } | null>(null)
  const suppressMessageClickRef = useRef(false)
  recordVoiceModeRef.current = recordVoiceMode
  useKeepAwake(isRecording)

  const resizeInput = useCallback((element?: HTMLTextAreaElement | null) => {
    const textarea = element || inputRef.current
    if (!textarea) return
    textarea.style.height = 'auto'
    const nextHeight = Math.min(textarea.scrollHeight, 132)
    textarea.style.height = `${Math.max(40, nextHeight)}px`
    textarea.style.overflowY = textarea.scrollHeight > 132 ? 'auto' : 'hidden'
  }, [])

  useEffect(() => {
    resizeInput()
  }, [input, resizeInput])

  useEffect(() => () => {
    clearInterval(recIntervalRef.current)
    if (recTimeoutRef.current) clearTimeout(recTimeoutRef.current)
    const recorder = mediaRecRef.current
    if (recorder && recorder.state !== 'inactive') {
      recorder.onstop = null
      recorder.stop()
    }
    mediaStreamRef.current?.getTracks().forEach(track => track.stop())
  }, [])

  const friend = friends.find(f => f.id === id)
  const group = groups.find(g => g.id === id)
  const groupActor = group?.self_id || user?.id
  const remoteGroup = !!group?.host_domain
  const chatName = isGroup ? (group?.name || id) : (friend?.nickname || id)
  const isOwner = isGroup && group?.owner_id === user?.id
  const currentAutoDelete = isGroup ? (group?.auto_delete ?? 0) : (friend?.auto_delete ?? 0)
  const scrollStorageKey = `pp_chat_scroll_v1:${user?.id || 'anonymous'}:${isGroup ? 'group' : 'private'}:${id || ''}`

  const updateScrollState = useCallback(() => {
    const container = messagesContainerRef.current
    if (!container || !scrollRestoredRef.current) return
    const nearBottom = container.scrollHeight - container.scrollTop - container.clientHeight < 80
    isNearBottomRef.current = nearBottom
    setShowJumpToBottom(!nearBottom)
    try { localStorage.setItem(scrollStorageKey, String(container.scrollTop)) } catch {}
  }, [scrollStorageKey])

  const jumpToBottom = useCallback((behavior: ScrollBehavior = 'smooth') => {
    const container = messagesContainerRef.current
    if (!container) return
    container.scrollTo({ top: container.scrollHeight, behavior })
    isNearBottomRef.current = true
    setShowJumpToBottom(false)
    try { localStorage.setItem(scrollStorageKey, String(container.scrollHeight)) } catch {}
  }, [scrollStorageKey])

  const messagePreview = useCallback((msgType: string, body: string) => {
    if (msgType === 'text') return body.replace(/\s+/g, ' ').trim().slice(0, 100)
    const keys: Record<string, string> = {
      image: 'notification.image',
      voice: 'notification.voice',
      file: 'notification.file',
      video: 'notification.video',
      sticker: 'notification.sticker',
    }
    return keys[msgType] ? t(keys[msgType]) : `[${msgType}]`
  }, [t])

  const buildReplyReference = useCallback((msg: any, displayText: string): ReplyReference => {
    const payload = decodeMessagePayload(displayText)
    const isMe = msg.from === (isGroup ? groupActor : user?.id)
    const senderName = isMe
      ? (user?.nickname || user?.username || t('common.me'))
      : (msg.from_nickname || friend?.nickname || friend?.username || msg.from)
    return {
      id: msg.id,
      senderId: msg.from,
      senderName,
      msgType: msg.msg_type || 'text',
      preview: messagePreview(msg.msg_type || 'text', payload.body),
    }
  }, [friend, groupActor, isGroup, messagePreview, t, user])

  const openMessageMenu = useCallback((reply: ReplyReference, x: number, y: number) => {
    const menuWidth = 132
    const menuHeight = 52
    setMessageMenu({
      reply,
      x: Math.max(12, Math.min(x, window.innerWidth - menuWidth - 12)),
      y: Math.max(12, Math.min(y, window.innerHeight - menuHeight - 12)),
    })
  }, [])

  const startMessageLongPress = useCallback((event: React.TouchEvent, reply: ReplyReference) => {
    const touch = event.touches[0]
    if (!touch) return
    longPressOriginRef.current = { x: touch.clientX, y: touch.clientY }
    if (longPressTimerRef.current) clearTimeout(longPressTimerRef.current)
    longPressTimerRef.current = setTimeout(() => {
      suppressMessageClickRef.current = true
      openMessageMenu(reply, touch.clientX, touch.clientY)
      if (navigator.vibrate) navigator.vibrate(20)
      setTimeout(() => { suppressMessageClickRef.current = false }, 700)
    }, 500)
  }, [openMessageMenu])

  const cancelMessageLongPress = useCallback(() => {
    if (longPressTimerRef.current) clearTimeout(longPressTimerRef.current)
    longPressTimerRef.current = null
    longPressOriginRef.current = null
  }, [])

  const exitDownloadSelection = useCallback(() => {
    if (downloadProgress) return
    setDownloadSelectionMode(false)
    setSelectedDownloads(new Map())
  }, [downloadProgress])

  const toggleDownloadSelection = useCallback((key: string, item: DownloadableMessage) => {
    setSelectedDownloads(previous => {
      const next = new Map(previous)
      if (next.has(key)) next.delete(key)
      else if (next.size < MAX_BATCH_DOWNLOADS) next.set(key, item)
      else alert(t('chat.batch_download_limit'))
      return next
    })
  }, [t])

  const downloadSelectedFiles = useCallback(async () => {
    if (!selectedDownloads.size || downloadProgress) return
    const items = Array.from(selectedDownloads.values()).slice(0, MAX_BATCH_DOWNLOADS)
    setDownloadProgress({ completed: 0, total: items.length })
    let failed = 0
    const usedNames = new Set<string>()
    for (let index = 0; index < items.length; index++) {
      const item = items[index]
      try {
        const blobUrl = URL.createObjectURL(await (item.encryptedGroupMedia
          ? openGroupAttachment(item.encryptedGroupMedia) : downloadFileFromServer(item.url)))
        let fileName = item.fileName.replace(/[\\/:*?"<>|]/g, '_')
        if (usedNames.has(fileName)) {
          const dot = fileName.lastIndexOf('.')
          fileName = dot > 0 ? `${fileName.slice(0, dot)}_${index + 1}${fileName.slice(dot)}` : `${fileName}_${index + 1}`
        }
        usedNames.add(fileName)
        const anchor = document.createElement('a')
        anchor.href = blobUrl
        anchor.download = fileName
        document.body.appendChild(anchor)
        anchor.click()
        anchor.remove()
        setTimeout(() => URL.revokeObjectURL(blobUrl), 10_000)
      } catch (error) {
        failed += 1
        console.warn('[Chat] Batch download failed:', item.url, error)
      }
      setDownloadProgress({ completed: index + 1, total: items.length })
      await new Promise(resolve => setTimeout(resolve, 120))
    }
    setDownloadProgress(null)
    setDownloadSelectionMode(false)
    setSelectedDownloads(new Map())
    alert(failed ? t('chat.batch_download_partial').replace('{count}', String(failed)) : t('chat.batch_download_complete'))
  }, [downloadProgress, selectedDownloads, t])

  const moveMessageLongPress = useCallback((event: React.TouchEvent) => {
    const touch = event.touches[0]
    const origin = longPressOriginRef.current
    if (!touch || !origin) return
    if (Math.hypot(touch.clientX - origin.x, touch.clientY - origin.y) > 10) {
      cancelMessageLongPress()
    }
  }, [cancelMessageLongPress])

  useEffect(() => {
    setReplyingTo(null)
    setMessageMenu(null)
    return cancelMessageLongPress
  }, [cancelMessageLongPress, id])

  const scrollToQuotedMessage = useCallback((messageId: string) => {
    document.getElementById(`message-${messageId}`)?.scrollIntoView({
      behavior: 'smooth',
      block: 'center',
    })
  }, [])

  // ── Recent emoji helpers ──
  const getRecentEmojis = (): string[] => {
    try { return JSON.parse(localStorage.getItem(RECENT_EMOJI_KEY) || '[]') } catch { return [] }
  }
  const addRecentEmoji = (em: string) => {
    let recent = getRecentEmojis().filter(e => e !== em)
    recent.unshift(em)
    if (recent.length > 24) recent = recent.slice(0, 24)
    localStorage.setItem(RECENT_EMOJI_KEY, JSON.stringify(recent))
  }

  // ── Upload helper with progress ──
  const uploadWithProgress = async (file: File, label: string): Promise<{ url: string }> => {
    if (isGroup && file.size > MAX_GROUP_ATTACHMENT_BYTES) throw new SecurityError('chat.group_attachment_limit')
    setUploadProgress(0)
    setUploadLabel(label)
    try {
      const encrypted = isGroup ? await encryptGroupAttachment(file) : undefined
      const res = await uploadFileWithProgress(encrypted?.file || file, (pct) => setUploadProgress(pct))
      setUploadProgress(-1)
      return encrypted ? { url: encrypted.describe(res.url) } : res
    } catch (err) {
      setUploadProgress(-1)
      throw err
    }
  }

  // ── Load history + decrypt + merge with cache ──
  useEffect(() => {
    // A chat can be opened from a push/toast or a deep link, bypassing the
    // conversation-list click handler that also clears this counter.
    if (id) clearUnread(id)
  }, [id, clearUnread])

  useEffect(() => {
    if (!id) return
    setHistoryLoaded(false)
    scrollRestoredRef.current = false
    isNearBottomRef.current = true
    setShowJumpToBottom(false)
    const path = isGroup ? `/api/messages/group/${id}?limit=50000` : `/api/messages/private/${id}?limit=50000`

    let latest: number | undefined
    const loadMessages = async () => {
      const after = remoteGroup ? latest : undefined
      if (isGroup && after === undefined) await fetchGroupKeys(id).catch(() => {})

      const msgs = isGroup ? after === undefined ? await getGroupHistory(id) : await getNewGroupMessages(id, after) : await get(path)
      if (!Array.isArray(msgs)) return
      if (remoteGroup) latest = Math.max(latest || 0, ...msgs.map(message => message.server_seq || 0))

      // Client-side defense: filter out expired messages based on auto_delete
      const autoDeleteSec = isGroup ? (group?.auto_delete ?? 0) : (friend?.auto_delete ?? 0)
      let filtered = msgs
      if (autoDeleteSec > 0) {
        const cutoff = Date.now() - autoDeleteSec * 1000
        filtered = msgs.filter(m => m.ts > cutoff)
      }

      let serverMessages: any[]
      if (!isGroup) {
        serverMessages = await Promise.all(filtered.map(async (msg) => {
          try {
            const isMe = msg.from === (isGroup ? groupActor : user?.id)
            if (isMe && msg.self_ciphertext && msg.self_header) {
              const decrypted = await decryptSignedMessage(msg)
              const text = await unprotectPresentationText(decrypted)
              return { ...msg, decrypted: text }
            } else if (!isMe && msg.ciphertext && msg.header) {
              const decrypted = await decryptSignedMessage(msg)
              const text = await unprotectPresentationText(decrypted)
              return { ...msg, decrypted: text }
            }
          } catch { return { ...msg, decrypted: t('verify.signature_failed') } }
          return { ...msg, decrypted: undefined }
        }))
      } else {
        serverMessages = await Promise.all(filtered.map(async msg => {
          try { return { ...msg, group_id: id, ...await decryptGroupMessage({ ...msg, group_id: id }, true) } }
          catch (error) { return { ...msg, group_id: id, signature_valid: false, decryption_pending: error instanceof MissingGroupKey, decrypted: error instanceof MissingGroupKey ? error.message : securityErrorText(error) } }
        }))
      }

      if (useStore.getState().user?.id !== user?.id) return
      // Merge: use server messages as base, append any local-only messages
      // (messages received via WebSocket that aren't in the server response yet)
      const serverIds = new Set(serverMessages.filter(m => m.id).map(m => m.id))
      const localMsgs = useStore.getState().messages[id] || []
      const localOnly = localMsgs.filter(m => m.id && !serverIds.has(m.id))
      const merged = [...serverMessages, ...localOnly].sort((a, b) => (a.ts || 0) - (b.ts || 0))
      setMessages(id, merged)
    }

    let pending = false
    const refresh = () => {
      if (pending) return
      pending = true
      loadMessages().catch(() => {}).finally(() => { pending = false; setHistoryLoaded(true) })
    }
    refresh()
    if (!remoteGroup) return
    const timer = window.setInterval(refresh, 5000)
    return () => window.clearInterval(timer)
  }, [id, presentationStateVersion, lang, remoteGroup])

  useEffect(() => {
    if (!historyLoaded || scrollRestoredRef.current) return
    requestAnimationFrame(() => {
      const container = messagesContainerRef.current
      if (!container) return
      const stored = localStorage.getItem(scrollStorageKey)
      if (stored !== null && Number.isFinite(Number(stored))) {
        container.scrollTop = Math.min(Number(stored), container.scrollHeight - container.clientHeight)
      } else {
        container.scrollTop = container.scrollHeight
      }
      scrollRestoredRef.current = true
      updateScrollState()
    })
  }, [historyLoaded, scrollStorageKey, updateScrollState])

  useEffect(() => {
    if (!scrollRestoredRef.current) return
    if (isNearBottomRef.current) requestAnimationFrame(() => jumpToBottom('auto'))
    else setShowJumpToBottom(true)
  }, [messages.length, jumpToBottom])

  useEffect(() => {
    // Send read receipts for unread incoming private messages
    if (!isGroup && id && user) {
      const unreadIds = messages
        .filter(m => m.from !== user.id && !m.read_at && m.id)
        .map(m => m.id)
      if (unreadIds.length > 0) {
        sendWs({ type: 'msg_read', msg_ids: unreadIds })
      }
    }
  }, [messages.length, id, isGroup, user])

  useEffect(() => {
    const unsub = onWs('typing', (data: any) => {
      if (data.from !== user?.id) {
        setTyping(true)
        if (typingTimer.current) clearTimeout(typingTimer.current)
        typingTimer.current = setTimeout(() => setTyping(false), 3000)
      }
    })
    return unsub
  }, [])

  // NOTE: The duplicate onWs('message') handler has been removed.
  // All incoming messages are now handled by the global useSocket.ts handler,
  // which performs decryption and deduplication via addMessage in the store.

  // ── Send message ──
  const sendMessage = async (text?: string, msgType = 'text', _extra: any = {}) => {
    const content = text || input.trim()
    if (msgType === 'text' && !content) return
    if (!id || !user || sendingRef.current) return
    sendingRef.current = true
    const reply = replyingTo
    const displayWireContent = encodeMessagePayload(content, reply)
    const clientMsgId = crypto.randomUUID()
    setSending(true)
    try {
      const wireContent = isGroup ? displayWireContent : await protectPresentationText(displayWireContent)
      if (msgType === 'text') setInput('')

      // Prepare pending message metadata for ack handler (real-time display)
      // For encrypted groups, do NOT put plaintext in ciphertext field.
      // The real ciphertext is on the server; ciphertext here is only for display fallback.
      const pendingMsg: any = {
        id: clientMsgId,
        client_msg_id: clientMsgId,
        ts: Date.now(),
        delivery_status: 'queued',
        from: isGroup ? groupActor : user.id,
        msg_type: msgType,
        // Private messages use their protected body when text appearance encryption is enabled.
        decrypted: wireContent,
        ciphertext: '',
      }
      if (isGroup) {
        pendingMsg.group_id = id
      } else {
        pendingMsg.to = id
      }
      ;(window as any).__pendingMsg = pendingMsg

      let sent = false
      if (isGroup) {
        const encrypted = await encryptGroupMessage(id, wireContent, msgType, clientMsgId)
        Object.assign(pendingMsg, encrypted, { signature_valid: true })
        const envelope = { type: 'message', client_msg_id: clientMsgId, msg_type: msgType, group_id: id, ...encrypted }
        if (remoteGroup || !group) {
          const ack = await post(`/api/groups/${id}/send`, envelope)
          Object.assign(pendingMsg, { id: ack.msg_id, server_seq: ack.server_seq, delivery_status: 'sent' })
          ;(window as any).__pendingMsg = null
          sent = true
        } else {
          sent = sendWs(envelope)
        }
      } else {
        const keys = getKeys()
        const recipientPub = friend?.ik_pub
        const recipientKem = friend?.kem_pub
        if (!recipientPub || !keys) {
          throw new Error(t('crypto.peer_keys'))
        } else {
          try {
            const pair = await encryptSignedPair(id!, recipientPub, recipientKem || '', wireContent, msgType)
            Object.assign(pendingMsg, pair)
            sent = sendWs({ type: 'message', client_msg_id: clientMsgId, msg_type: msgType, to: id, ...pair })
          } catch (encErr) {
            console.error('[Chat] Private-message encryption failed; message blocked:', encErr)
            throw encErr
          }
        }
      }

      if (!sent) {
        ;(window as any).__pendingMsg = null
        if (msgType === 'text' && content) setInput(content)
        alert(t('chat.ws_disconnected') || 'Connection lost. Please check your network and try again.')
      } else {
        useStore.getState().addMessage(id, pendingMsg)
        setReplyingTo(null)
      }
    } catch (err) {
      console.error('[Chat] sendMessage error:', err)
      ;(window as any).__pendingMsg = null
      if (msgType === 'text' && content) setInput(content)
      alert(securityErrorText(err, 'chat.encryption_send_failed'))
    } finally {
      sendingRef.current = false
      setSending(false)
    }
  }

  // ── Media upload handlers ──
  const handleImageUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const selectedFiles = Array.from(e.target.files || [])
    e.target.value = ''
    if (!selectedFiles.length) return
    setShowAttachPanel(false)

    const files = selectedFiles.slice(0, MAX_IMAGES_PER_SEND)
    if (selectedFiles.length > MAX_IMAGES_PER_SEND) alert(t('chat.image_limit'))

    let failed = false
    let tooLarge = false
    // Preserve the selection order and reuse the existing per-file progress UI.
    for (let index = 0; index < files.length; index++) {
      try {
        const label = `${t('chat.uploading_image')} (${index + 1}/${files.length})`
        const { url } = await uploadWithProgress(files[index], label)
        await sendMessage(url, 'image', { url })
      } catch (error) {
        if (error instanceof SecurityError && error.key === 'chat.group_attachment_limit') tooLarge = true
        else failed = true
      }
    }
    if (tooLarge) alert(t('chat.group_attachment_limit'))
    if (failed) alert(t('chat.upload_failed'))
  }

  const handleVideoUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (!file) return
    e.target.value = ''
    setShowAttachPanel(false)
    try {
      const { url } = await uploadWithProgress(file, t('chat.uploading_video'))
      const meta = isGroup ? url : JSON.stringify({ url, fileName: file.name, fileSize: file.size, fileType: file.type })
      sendMessage(meta, 'video', { url })
    } catch (error) {
      alert(securityErrorText(error, 'chat.upload_failed'))
    }
  }

  const handleFileUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    e.target.value = ''
    if (!file) return
    if (fileUploadRef.current) return
    fileUploadRef.current = true
    setShowAttachPanel(false)
    try {
      const { url } = await uploadWithProgress(file, t('chat.uploading_file'))
      const meta = isGroup ? url : JSON.stringify({ url, fileName: file.name, fileSize: file.size, fileType: file.type })
      await sendMessage(meta, 'file', { url, fileName: file.name, fileSize: file.size, fileType: file.type })
    } catch (error) {
      alert(securityErrorText(error, 'chat.upload_failed'))
    } finally {
      fileUploadRef.current = false
    }
  }

  // ── Voice recording ──
  // 将离线渲染得到的 AudioBuffer 编码为 16-bit PCM WAV
  const encodeWav = (buffer: AudioBuffer): Blob => {
    const numChannels = buffer.numberOfChannels
    const sampleRate = buffer.sampleRate
    const numFrames = buffer.length
    const bytesPerSample = 2
    const blockAlign = numChannels * bytesPerSample
    const dataSize = numFrames * blockAlign
    const ab = new ArrayBuffer(44 + dataSize)
    const view = new DataView(ab)
    const writeStr = (offset: number, s: string) => {
      for (let i = 0; i < s.length; i++) view.setUint8(offset + i, s.charCodeAt(i))
    }
    writeStr(0, 'RIFF')
    view.setUint32(4, 36 + dataSize, true)
    writeStr(8, 'WAVE')
    writeStr(12, 'fmt ')
    view.setUint32(16, 16, true)
    view.setUint16(20, 1, true) // PCM
    view.setUint16(22, numChannels, true)
    view.setUint32(24, sampleRate, true)
    view.setUint32(28, sampleRate * blockAlign, true)
    view.setUint16(32, blockAlign, true)
    view.setUint16(34, 8 * bytesPerSample, true)
    writeStr(36, 'data')
    view.setUint32(40, dataSize, true)

    const channels: Float32Array[] = []
    for (let c = 0; c < numChannels; c++) channels.push(buffer.getChannelData(c))
    let offset = 44
    for (let i = 0; i < numFrames; i++) {
      for (let c = 0; c < numChannels; c++) {
        const sample = Math.max(-1, Math.min(1, channels[c][i]))
        view.setInt16(offset, sample < 0 ? sample * 0x8000 : sample * 0x7fff, true)
        offset += 2
      }
    }
    return new Blob([ab], { type: 'audio/wav' })
  }

  // 录音结束后离线变速：normal 原样返回 webm，slow/fast 重采样为 WAV
  const processVoiceBlob = async (
    blob: Blob,
    mode: 'slow' | 'normal' | 'fast',
  ): Promise<{ blob: Blob; ext: string; mime: string; rateApplied: number }> => {
    if (mode === 'normal') {
      return { blob, ext: 'webm', mime: 'audio/webm', rateApplied: 1 }
    }
    const rate = mode === 'slow' ? 0.8 : 1.2
    let audioCtx: AudioContext | null = null
    try {
      const arrayBuf = await blob.arrayBuffer()
      audioCtx = new AudioContext()
      const srcBuffer = await audioCtx.decodeAudioData(arrayBuf)
      const offline = new OfflineAudioContext(
        srcBuffer.numberOfChannels,
        Math.min(
          Math.ceil(srcBuffer.length / rate),
          srcBuffer.sampleRate * MAX_VOICE_DURATION_SECONDS,
        ),
        srcBuffer.sampleRate,
      )
      const source = offline.createBufferSource()
      source.buffer = srcBuffer
      source.playbackRate.value = rate
      source.connect(offline.destination)
      source.start()
      const rendered = await offline.startRendering()
      const wav = encodeWav(rendered)
      return { blob: wav, ext: 'wav', mime: 'audio/wav', rateApplied: rate }
    } catch (err) {
      console.warn('[Chat] Voice effect failed, sending original:', err)
      return { blob, ext: 'webm', mime: 'audio/webm', rateApplied: 1 }
    } finally {
      if (audioCtx) audioCtx.close().catch(() => {})
    }
  }

  const startVoice = async () => {
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true })
      mediaStreamRef.current = stream
      const rec = new MediaRecorder(stream)
      recChunksRef.current = []
      recStartRef.current = Date.now()
      setRecordDuration(0)
      rec.ondataavailable = (e) => recChunksRef.current.push(e.data)
      rec.start()
      mediaRecRef.current = rec
      setIsRecording(true)
      recIntervalRef.current = setInterval(() => {
        setRecordDuration(Math.min(
          MAX_VOICE_DURATION_SECONDS,
          Math.floor((Date.now() - recStartRef.current) / 1000),
        ))
      }, 500)
      recTimeoutRef.current = setTimeout(() => {
        void stopVoice()
      }, MAX_VOICE_DURATION_SECONDS * 1000)
    } catch {
      alert(t('chat.mic_failed'))
    }
  }

  const stopVoice = async () => {
    const rec = mediaRecRef.current
    if (!rec || rec.state === 'inactive') return
    clearInterval(recIntervalRef.current)
    if (recTimeoutRef.current) {
      clearTimeout(recTimeoutRef.current)
      recTimeoutRef.current = null
    }
    setIsRecording(false)
    const duration = Math.min(
      MAX_VOICE_DURATION_SECONDS,
      Math.round((Date.now() - recStartRef.current) / 1000),
    )
    const mode = recordVoiceModeRef.current
    rec.onstop = async () => {
      const raw = new Blob(recChunksRef.current, { type: 'audio/webm' })
      try {
        const { blob, ext, mime, rateApplied } = await processVoiceBlob(raw, mode)
        const file = new File([blob], `voice_${Date.now()}.${ext}`, { type: mime })
        // 变速会改变时长：实际时长 = 原时长 / rate
        const finalDuration = Math.min(
          MAX_VOICE_DURATION_SECONDS,
          Math.max(1, Math.round(duration / rateApplied)),
        )
        const { url } = await uploadWithProgress(file, t('chat.uploading_voice'))
        sendMessage(url, 'voice', { url, duration: finalDuration })
      } catch (error) {
        alert(securityErrorText(error, 'chat.upload_failed'))
      }
    }
    rec.stop()
    rec.stream.getTracks().forEach(t => t.stop())
    if (mediaStreamRef.current) {
      mediaStreamRef.current.getTracks().forEach(t => t.stop())
      mediaStreamRef.current = null
    }
    setRecordVoiceMode('normal')
  }

  const handleTyping = () => {
    const payload: any = { type: 'typing' }
    if (isGroup) payload.group_id = id
    else payload.to = id
    sendWs(payload)
  }

  const handleAutoDelete = async (seconds: number) => {
    try {
      if (isGroup) {
        await put(`/api/groups/${id}/auto-delete`, { auto_delete: seconds })
      } else {
        await post('/api/friends/auto-delete', { friend_id: id, auto_delete: seconds })
      }
      if (isGroup) {
        const g = await get('/api/groups')
        useStore.getState().setGroups(g)
      } else {
        const f = await get('/api/friends')
        useStore.getState().setFriends(f)
      }
    } catch {}
  }

  const formatTime = (ts: number) => {
    const d = new Date(ts)
    return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
  }

  const autoDeleteLabel = (seconds: number) => {
    const opt = AUTO_DELETE_OPTIONS.find(o => o.value === seconds)
    return opt ? t(opt.key) : t('auto_delete.off')
  }

  // ── Sticker loading ──
  const loadStickerPacks = useCallback(async () => {
    if (stickerPacks.length > 0) return
    try {
      const data = await get('/api/stickers/packs')
      const packs = data.packs || []
      setStickerPacks(packs)
      writeOfflineData(STICKER_PACKS_CACHE_KEY, packs)
    } catch {
      // Keep the persisted list available offline and during server failures.
    }
  }, [stickerPacks.length])

  const loadStickerPack = useCallback(async (packName: string) => {
    if (stickerCache[packName]) return
    setLoadingStickers(true)
    try {
      const data = await get(`/api/stickers/pack/${encodeURIComponent(packName)}`)
      const stickers = data.stickers || []
      setStickerCache(prev => ({ ...prev, [packName]: stickers }))
      writeOfflineData(`${STICKER_PACK_CACHE_PREFIX}${packName}`, stickers)
      void cacheStickerPack(stickers)
    } catch {
      const persisted = readOfflineData<any[]>(`${STICKER_PACK_CACHE_PREFIX}${packName}`, [])
      setStickerCache(prev => ({ ...prev, [packName]: persisted }))
    }
    setLoadingStickers(false)
  }, [stickerCache])

  useEffect(() => {
    if (showEmojiPanel && emojiTab === 'sticker') loadStickerPacks()
  }, [showEmojiPanel, emojiTab])

  useEffect(() => {
    if (stickerPacks.length > 0 && emojiTab === 'sticker') {
      const pack = stickerPacks[currentPack]
      if (pack) loadStickerPack(pack.name)
    }
  }, [stickerPacks, currentPack, emojiTab])

  const sendSticker = async (sticker: any) => {
    const stickerType = sticker.type || 'static'
    const fileId = sticker.file_id || ''
    // Finish the local persistent write before the message leaves the device.
    if (fileId) await cacheSticker(fileId).catch(() => undefined)
    const payload = JSON.stringify({ url: sticker.url, stickerType, fileId })
    sendMessage(payload, 'sticker', { url: sticker.url })
    setShowEmojiPanel(false)
  }

  const insertEmoji = (emoji: string) => {
    setInput(prev => prev + emoji)
    addRecentEmoji(emoji)
    setShowEmojiPanel(false)
    inputRef.current?.focus()
  }

  // ── Parse file meta from message text ──
  const parseFileMeta = (text: string) => {
    try {
      const m = JSON.parse(text)
      return m as { url: string; fileName?: string; fileSize?: number; fileType?: string }
    } catch { return null }
  }

  const saveAttachment = async (url: string, requestedName?: string, fileType?: string, plain?: Blob) => {
    if (attachmentSaveRef.current) return
    attachmentSaveRef.current = true
    setSavingAttachmentUrl(url)
    let nativeSaveId: string | undefined
    try {
      const blob = plain ?? await downloadFileFromServer(url)
      const fileName = (requestedName || 'attachment').replace(/[\\/:*?"<>|]/g, '_')

      // Android WebView does not reliably honor downloads whose source is a
      // blob: URL. Stream the authenticated response into a native temporary
      // file, then open Android's share/save chooser.
      if (Capacitor.getPlatform() === 'android' && Capacitor.isNativePlatform() && Capacitor.isPluginAvailable('AttachmentSaver')) {
        const started = await AttachmentSaver.begin({
          fileName,
          mimeType: fileType || blob.type || 'application/octet-stream',
        })
        nativeSaveId = started.id
        for (let offset = 0; offset < blob.size; offset += NATIVE_SAVE_CHUNK_SIZE) {
          const bytes = new Uint8Array(await blob.slice(offset, offset + NATIVE_SAVE_CHUNK_SIZE).arrayBuffer())
          let binary = ''
          for (let i = 0; i < bytes.length; i += 0x8000) {
            binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000))
          }
          await AttachmentSaver.append({ id: nativeSaveId, data: btoa(binary) })
        }
        await AttachmentSaver.finish({ id: nativeSaveId })
        nativeSaveId = undefined
        return
      }

      // Browser/PWA path.
      if (typeof File !== 'undefined' && navigator.share) {
        const file = new File([blob], fileName, { type: fileType || blob.type || 'application/octet-stream' })
        if (!navigator.canShare || navigator.canShare({ files: [file] })) {
          try {
            await navigator.share({ files: [file], title: fileName })
            return
          } catch (error) {
            if (error instanceof DOMException && error.name === 'AbortError') return
          }
        }
      }

      const objectUrl = URL.createObjectURL(blob)
      const anchor = document.createElement('a')
      anchor.href = objectUrl
      anchor.download = fileName
      anchor.style.display = 'none'
      document.body.appendChild(anchor)
      anchor.click()
      anchor.remove()
      window.setTimeout(() => URL.revokeObjectURL(objectUrl), 60_000)
    } catch (error) {
      if (nativeSaveId) void AttachmentSaver.abort({ id: nativeSaveId }).catch(() => undefined)
      console.error('[Chat] attachment download failed:', error)
      alert(t('chat.download_failed'))
    } finally {
      attachmentSaveRef.current = false
      setSavingAttachmentUrl(null)
    }
  }

  // ── Render message bubble content ──
  const renderBubble = (msg: any, displayText: string, isEncFailed: boolean) => {
    if (isGroup && (!msg.signature_valid || msg.decryption_pending)) {
      const StatusIcon = msg.decryption_pending || !msg.decrypted ? Lock : AlertTriangle
      return <span style={{ color: 'var(--text-muted)' }}><StatusIcon size={14} style={{ verticalAlign: 'middle' }} /> {msg.decrypted || t('grouptrust.verifying')}</span>
    }
    if (isEncFailed) {
      return <span style={{ fontStyle: 'italic', color: 'var(--text-muted)' }}><Lock size={16} /> {t('chat.decrypt_failed')}</span>
    }
    if (isGroup && displayText.startsWith('pp-media-v1.')) {
      return <GroupAttachment value={displayText} kind={msg.msg_type} view={setViewingImage}
        save={(blob, name, mime) => { void saveAttachment('', name, mime, blob) }} />
    }
    if (msg.msg_type === 'image') {
      const imgUrl = normalizeFileUrl(displayText)
      return <CachedImage className="msg-image" src={imgUrl} alt="" style={{ maxWidth: 240, borderRadius: 8, cursor: 'pointer' }} onClick={() => setViewingImage(imgUrl)} />
    }
    if (msg.msg_type === 'sticker') {
      // Try to parse as JSON for animated/video stickers
      let stickerUrl = displayText
      let stickerType = 'static'
      let fileId = ''
      try {
        const parsed = JSON.parse(displayText)
        if (parsed.url) {
          stickerUrl = parsed.url
          stickerType = parsed.stickerType || 'static'
          fileId = parsed.fileId || ''
        }
      } catch {
        // Plain URL = static sticker (backward compatible)
      }

      return <StickerMedia fileId={fileId} fallbackUrl={normalizeFileUrl(stickerUrl)}
        type={stickerType} width={160} height={160} alt="sticker" />
    }
    if (msg.msg_type === 'voice') {
      return (
        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <span style={{ fontSize: 20 }}><Mic size={20} /></span>
          <CachedAudio src={normalizeFileUrl(displayText)} controls style={{ height: 32, maxWidth: 200 }} />
        </div>
      )
    }
    if (msg.msg_type === 'video') {
      const meta = parseFileMeta(displayText)
      const videoUrl = meta?.url || displayText
      return <CachedVideo src={normalizeFileUrl(videoUrl)} controls style={{ maxWidth: 260, borderRadius: 8 }} />
    }
    if (msg.msg_type === 'file') {
      const meta = parseFileMeta(displayText)
      if (meta) {
        const icon = getFileIcon(meta.fileType || '')
        return (
          <button type="button" disabled={savingAttachmentUrl === meta.url} onClick={() => void saveAttachment(meta.url, meta.fileName, meta.fileType)}
            style={{
              display: 'flex', alignItems: 'center', gap: 10, textDecoration: 'none', color: 'inherit',
              padding: 8, borderRadius: 8, background: 'rgba(0,0,0,0.05)', minWidth: 180,
              border: 'none', width: '100%', cursor: 'pointer', textAlign: 'left',
            }}>
            <span style={{ fontSize: 28 }}>{icon}</span>
            <div style={{ flex: 1, minWidth: 0 }}>
              <div style={{ fontSize: 13, fontWeight: 500, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                {meta.fileName || t('chat.file')}
              </div>
              {meta.fileSize && <div style={{ fontSize: 11, color: 'var(--text-muted)' }}>{formatFileSize(meta.fileSize)}</div>}
            </div>
            <span style={{ fontSize: 18, color: 'var(--accent)' }}>{savingAttachmentUrl === meta.url ? <Clock size={18} /> : <Download size={18} />}</span>
          </button>
        )
      }
      return <button type="button" onClick={() => void saveAttachment(displayText)} style={{ color: 'var(--accent)', display: 'flex', alignItems: 'center', gap: 4, border: 'none', background: 'none', padding: 0, cursor: 'pointer' }}><Paperclip size={14} /> {t('chat.file')}</button>
    }
    return displayText
  }

  // ── Settings panel ──
  if (showSettings) {
    const canEdit = isGroup ? isOwner : true
    return (
      <div className="page" id="chat-page">
        <div className="page-header">
          <button className="back-btn" onClick={() => setShowSettings(false)}><ChevronLeft size={20} /></button>
          <h1>{t('chat.settings')}</h1>
        </div>
        <div className="page-body">
          <p style={{ padding: '12px 16px 4px', fontSize: 13, color: 'var(--text-muted)' }}>
            {t(isGroup ? 'call.local_group_only' : 'call.local_friends_only')}
          </p>
          {!isGroup && (
            <div style={{ padding: 16, display: 'flex', alignItems: 'center', gap: 12, background: 'var(--bg-card)', margin: '8px 16px', borderRadius: 12 }}>
              <span style={{ fontSize: 24 }}><Lock size={16} /></span>
              <div>
                <div style={{ fontWeight: 600, fontSize: 14 }}>{t('chat.e2e_enabled')}</div>
                <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t('chat.e2e_desc')}</div>
              </div>
            </div>
          )}
          <div className="section-title" style={{ padding: '16px 16px 8px' }}><Timer size={14} /> {t('auto_delete.title')}</div>
          <div style={{ padding: '0 16px 8px', fontSize: 12, color: 'var(--text-muted)' }}>
            {isGroup ? t('auto_delete.group_desc') : t('auto_delete.private_desc')}
          </div>
          {!canEdit && (
            <div style={{ padding: '8px 16px', fontSize: 13, color: 'var(--text-muted)', fontStyle: 'italic' }}>{t('auto_delete.owner_only')}</div>
          )}
          {AUTO_DELETE_OPTIONS.map(opt => {
            const selected = currentAutoDelete === opt.value
            return (
              <div key={opt.value} className="settings-item"
                onClick={() => canEdit && handleAutoDelete(opt.value)}
                style={{ cursor: canEdit ? 'pointer' : 'default', opacity: canEdit ? 1 : 0.5, background: selected ? 'var(--bg-card)' : undefined }}>
                <span className="label">{t(opt.key)}</span>
                {selected && <span style={{ color: 'var(--accent)', fontWeight: 600 }}><Check size={16} /></span>}
              </div>
            )
          })}
        </div>
      </div>
    )
  }

  return (
    <div className="page" id="chat-page" style={{ position: 'relative' }}>

      {/* Image viewer overlay */}
      {viewingImage && <ImageViewer src={viewingImage} onClose={() => setViewingImage(null)} />}

      {/* Upload progress overlay */}
      {uploadProgress >= 0 && <UploadOverlay progress={uploadProgress} label={uploadLabel} />}

      {/* Voice recording overlay */}
      {isRecording && (
        <div style={{
          position: 'fixed', inset: 0, zIndex: 9999,
          background: 'rgba(0,0,0,0.55)', backdropFilter: 'blur(4px)',
          display: 'flex', alignItems: 'center', justifyContent: 'center',
          animation: 'fade-in .2s ease',
        }}>
          <div style={{
            background: 'var(--bg-card)', borderRadius: 20, padding: '32px 48px',
            display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 16,
            boxShadow: '0 8px 32px rgba(0,0,0,0.3)',
          }}>
            <div style={{
              width: 72, height: 72, borderRadius: '50%',
              background: 'linear-gradient(135deg, #ff4444, #ff6666)',
              display: 'flex', alignItems: 'center', justifyContent: 'center',
              animation: 'pulse-ring 1.5s infinite',
            }}>
              <span style={{ fontSize: 28 }}><Mic size={28} /></span>
            </div>
            <div style={{ fontSize: 22, fontWeight: 700, fontVariantNumeric: 'tabular-nums', color: 'var(--text-primary)' }}>
              {Math.floor(recordDuration / 60).toString().padStart(2, '0')}:{(recordDuration % 60).toString().padStart(2, '0')}
              <span style={{ fontSize: 14, fontWeight: 500, color: 'var(--text-muted)' }}> / 02:00</span>
            </div>
            <div style={{ fontSize: 13, color: 'var(--text-muted)' }}>{t('chat.recording')}</div>

            <div style={{ display: 'flex', gap: 8, marginTop: 8 }}>
              {(['slow', 'normal', 'fast'] as const).map(mode => (
                <button
                  key={mode}
                  onClick={() => setRecordVoiceMode(mode)}
                  style={{
                    padding: '6px 12px',
                    display: 'inline-flex', alignItems: 'center', gap: 4,
                    borderRadius: 16,
                    border: 'none',
                    background: recordVoiceMode === mode ? 'linear-gradient(135deg, #667eea, #764ba2)' : 'rgba(128,128,128,0.2)',
                    color: recordVoiceMode === mode ? '#fff' : 'var(--text-secondary)',
                    fontSize: 12,
                    fontWeight: 600,
                    cursor: 'pointer',
                    boxShadow: recordVoiceMode === mode ? '0 2px 8px rgba(102,126,234,0.4)' : 'none',
                    transition: 'all 0.2s ease'
                  }}
                >
                  {mode === 'slow' ? <Turtle size={14} /> : mode === 'fast' ? <Rabbit size={14} /> : <Volume2 size={14} />}
                  {t(`call.voice_${mode}`)}
                </button>
              ))}
            </div>
            <button onClick={stopVoice} style={{
              marginTop: 8, padding: '10px 36px', borderRadius: 12, border: 'none',
              background: 'var(--accent)', color: '#fff', fontWeight: 600, fontSize: 14, cursor: 'pointer',
            }}>{t('chat.stop_recording')}</button>
          </div>
        </div>
      )}

      {/* Hidden file inputs */}
      <input ref={imageInputRef} type="file" accept="image/*" multiple style={{ display: 'none' }} onChange={handleImageUpload} />
      <input ref={videoInputRef} type="file" accept="video/*" style={{ display: 'none' }} onChange={handleVideoUpload} />
      <input ref={fileInputRef} type="file" style={{ display: 'none' }} onChange={handleFileUpload} />

      <div className="page-header">
        <button className="back-btn" onClick={() => downloadSelectionMode ? exitDownloadSelection() : navigate(-1)}>
          {downloadSelectionMode ? <X size={20} /> : <ChevronLeft size={20} />}
        </button>
        {downloadSelectionMode ? (
          <h1>{t('chat.batch_download_selected').replace('{count}', String(selectedDownloads.size)).replace('{max}', String(MAX_BATCH_DOWNLOADS))}</h1>
        ) : (
        <h1 style={{ display: 'flex', alignItems: 'center', gap: 6, cursor: 'pointer' }}
          onClick={() => isGroup ? navigate(`/group/${id}`) : navigate(`/user/${id}`)}>
          {chatName}{!isGroup && id && <IdentityBadge id={id} ik={friend?.ik_pub} sign={friend?.kem_pub} />}
          {!isGroup && <span style={{ fontSize: 14, opacity: 0.7 }} title={t('chat.e2e_enabled')}><Lock size={16} /></span>}
          {isGroup && <span style={{ fontSize: 14, opacity: 0.7, color: 'var(--accent)' }} title={t('group.encryption_on')}><Shield size={16} /></span>}
        </h1>
        )}
        <div style={{ marginLeft: 'auto', display: 'flex', gap: 4, alignItems: 'center' }}>
          {downloadSelectionMode ? (
            <button className="icon-btn" disabled={!selectedDownloads.size || !!downloadProgress}
              onClick={downloadSelectedFiles} title={t('chat.batch_download')} style={{ fontSize: 18, opacity: selectedDownloads.size ? 1 : 0.45 }}>
              <Download size={18} />
            </button>
          ) : (
          <>
          {!isGroup && (
            <>
              <button className="icon-btn" aria-label={t('call.voice')} title={t('call.voice') + ' · ' + t('call.local_friends_only')}
                onClick={() => call.startCall(id!, false)}
                style={{ fontSize: 18 }}><Phone size={18} /></button>
              <button className="icon-btn" aria-label={t('call.video')} title={t('call.video') + ' · ' + t('call.local_friends_only')}
                onClick={() => call.startCall(id!, true)}
                style={{ fontSize: 18 }}><VideoIcon size={18} /></button>
            </>
          )}
          {isGroup && group && !remoteGroup && (
            <>
              <button className="icon-btn" aria-label={t('call.group_voice')} title={t('call.group_voice') + ' · ' + t('call.local_group_only')}
                onClick={() => groupCall.startGroupCall(id!, false, group?.name)}
                style={{ fontSize: 18 }}><Phone size={18} /></button>
              <button className="icon-btn" aria-label={t('call.group_video')} title={t('call.group_video') + ' · ' + t('call.local_group_only')}
                onClick={() => groupCall.startGroupCall(id!, true, group?.name)}
                style={{ fontSize: 18 }}><VideoIcon size={18} /></button>
            </>
          )}
          <button className="icon-btn" onClick={() => setShowSettings(true)} style={{ fontSize: 18 }} title={t('chat.settings')}><Settings size={18} /></button>
          <button className="icon-btn" onClick={() => { setDownloadSelectionMode(true); setShowAttachPanel(false); setShowEmojiPanel(false); setMessageMenu(null) }}
            style={{ fontSize: 18 }} title={t('chat.batch_download')}><Download size={18} /></button>
          </>
          )}
        </div>
      </div>

      {downloadProgress && (
        <div style={{ padding: '6px 12px', textAlign: 'center', fontSize: 12, color: 'var(--accent)', background: 'var(--bg-card)', borderBottom: '1px solid var(--border)' }}>
          {t('chat.batch_downloading').replace('{completed}', String(downloadProgress.completed)).replace('{total}', String(downloadProgress.total))}
        </div>
      )}
      {!isGroup && id && <IdentityPrompt id={id} ik={friend?.ik_pub} sign={friend?.kem_pub} onVerify={() => navigate(`/user/${id}`)} />}

      {!wsConnected && (
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', gap: 6, padding: '6px 12px', fontSize: 12, color: '#fff', background: '#ef4444', animation: 'fade-in .3s ease' }}>
          <WifiOff size={14} /> {t('chat.ws_disconnected') || 'Connection lost, reconnecting...'}
        </div>
      )}

      {currentAutoDelete > 0 && (
        <div style={{ textAlign: 'center', padding: '4px 12px', fontSize: 11, color: 'var(--text-muted)', background: 'var(--bg-card)', borderBottom: '1px solid var(--border)' }}>
          <Timer size={14} /> {t('auto_delete.active_indicator')} {autoDeleteLabel(currentAutoDelete)}
        </div>
      )}

      {isGroup && (
        <div style={{
          display: 'flex', alignItems: 'center', gap: 6,
          padding: '6px 14px', fontSize: 12,
          color: 'var(--accent)', background: 'rgba(76, 175, 80, 0.08)',
          borderBottom: '1px solid rgba(76, 175, 80, 0.15)',
        }}>
          <span style={{ fontSize: 14, flexShrink: 0 }}><Shield size={14} /></span>
          <span>{t('grouptrust.banner')}</span>
        </div>
      )}

      <div className="chat-messages-shell">
      <div ref={messagesContainerRef} className="chat-messages" onScroll={updateScrollState}>
        {messages.map((msg, i) => {
          const isMe = msg.from === (isGroup ? groupActor : user?.id)
          const rawDisplayText = msg.decrypted || msg.ciphertext
          const payload = decodeMessagePayload(rawDisplayText)
          const displayText = payload.body
          const isEncFailed = !isGroup && !msg.decrypted && msg.header
          const isSticker = msg.msg_type === 'sticker'
          const protocol = !isGroup ? inspectHybridProtocol(msg.header) : null
          const protocolLabel = protocol
            ? `${protocol.name}${protocol.downgraded ? ` · ${t('chat.crypto_downgraded')}` : ''}`
            : (isGroup && msg.sender_key_version ? `Sender Key v${msg.sender_key_version}` : null)
          const replyReference = isEncFailed
            ? { ...buildReplyReference(msg, rawDisplayText), preview: t('chat.decrypt_failed') }
            : buildReplyReference(msg, rawDisplayText)
          const downloadItem = isEncFailed ? null : downloadableMessage(msg.msg_type, displayText)
          const downloadKey = String(msg.id || msg.client_msg_id || `${i}-${msg.ts || ''}`)
          const downloadSelected = selectedDownloads.has(downloadKey)
          return (
            <div
              key={msg.id || i}
              id={msg.id ? `message-${msg.id}` : undefined}
              className={`msg-row ${isMe ? 'outgoing' : ''}`}
              style={{ WebkitTouchCallout: 'none', cursor: downloadSelectionMode && downloadItem ? 'pointer' : undefined, opacity: downloadSelectionMode && !downloadItem ? 0.48 : 1 }}
              onTouchStart={event => { if (!downloadSelectionMode) startMessageLongPress(event, replyReference) }}
              onTouchMove={moveMessageLongPress}
              onTouchEnd={cancelMessageLongPress}
              onTouchCancel={cancelMessageLongPress}
              onContextMenu={event => {
                event.preventDefault()
                if (!downloadSelectionMode) openMessageMenu(replyReference, event.clientX, event.clientY)
              }}
              onClickCapture={event => {
                if (downloadSelectionMode) {
                  event.preventDefault()
                  event.stopPropagation()
                  if (downloadItem) toggleDownloadSelection(downloadKey, downloadItem)
                  return
                }
                if (suppressMessageClickRef.current) {
                  event.preventDefault()
                  event.stopPropagation()
                }
              }}
            >
              {downloadSelectionMode && (
                <div aria-hidden="true" style={{
                  width: 22, height: 22, borderRadius: '50%', flexShrink: 0, alignSelf: 'center',
                  border: `2px solid ${downloadSelected ? 'var(--accent)' : 'var(--text-muted)'}`,
                  background: downloadSelected ? 'var(--accent)' : 'transparent', color: '#fff',
                  display: 'flex', alignItems: 'center', justifyContent: 'center',
                }}>{downloadSelected && <Check size={14} />}</div>
              )}
              {!isMe && isGroup && (
                <div className="avatar avatar-sm">
                  {msg.from_avatar ? <CachedImage src={normalizeFileUrl(msg.from_avatar)} alt="" /> : (msg.from_nickname?.[0] || '?')}
                </div>
              )}
              <div>
                {isGroup && (
                  <div style={{ fontSize: 12, color: 'var(--text-muted)', marginBottom: 2 }}>{msg.from_nickname || (isMe ? user?.nickname : msg.from)}{msg.signature_valid && <span style={{ color: '#22c55e', marginLeft: 4 }} title={t('grouptrust.signature_title', { id: msg.from })}><Check size={14} style={{ verticalAlign: 'middle' }} /></span>}</div>
                )}
                <div className="msg-bubble" style={isSticker && !payload.reply ? { background: 'transparent', boxShadow: 'none', padding: 0 } : undefined}>
                  {payload.reply && (
                    <button
                      type="button"
                      onClick={() => scrollToQuotedMessage(payload.reply!.id)}
                      style={{
                        display: 'block', width: '100%', minWidth: 150, maxWidth: 260,
                        margin: '0 0 7px', padding: '6px 8px', border: 'none',
                        borderLeft: '3px solid var(--accent)', borderRadius: 4,
                        background: 'rgba(0,0,0,0.08)', color: 'inherit',
                        textAlign: 'left', cursor: 'pointer',
                      }}
                    >
                      <div style={{ color: 'var(--accent)', fontSize: 12, fontWeight: 650, marginBottom: 2 }}>
                        {payload.reply.senderName}
                      </div>
                      <div style={{
                        fontSize: 12, opacity: 0.72, overflow: 'hidden',
                        textOverflow: 'ellipsis', whiteSpace: 'nowrap',
                      }}>
                        {payload.reply.preview}
                      </div>
                    </button>
                  )}
                  {renderBubble(msg, displayText, !!isEncFailed)}
                </div>
                <div className="msg-time">
                  {formatTime(msg.ts)}
                  {protocolLabel && (
                    <span
                      title={protocolLabel}
                      style={{ marginLeft: 5, color: protocol?.downgraded ? '#d97706' : 'var(--accent)', fontWeight: 600 }}
                    >
                      {protocol?.downgraded ? <>X25519 <ArrowDown size={12} style={{ verticalAlign: 'middle' }} /></> : protocol ? 'PQ v2' : `SK v${msg.sender_key_version}`}
                    </span>
                  )}
                  {isMe && msg.delivery_status === 'queued' && (
                    <Clock size={12} style={{ marginLeft: 3, opacity: 0.65, verticalAlign: 'middle' }} />
                  )}
                  {isMe && !isGroup && msg.delivery_status !== 'queued' && (
                    <span style={{ marginLeft: 3, display: 'inline-flex', verticalAlign: 'middle' }}>
                      {msg.read_at
                        ? <CheckCheck size={13} style={{ color: '#3b82f6' }} />
                        : <Check size={13} style={{ opacity: 0.5 }} />}
                    </span>
                  )}
                </div>
              </div>
            </div>
          )
        })}

        {typing && (
          <div className="msg-row" style={{ opacity: 0.6 }}>
            <div className="msg-bubble" style={{ fontStyle: 'italic', fontSize: 13 }}>{t('chat.typing')}</div>
          </div>
        )}
        <div ref={bottomRef} />
      </div>
      {showJumpToBottom && (
        <button
          type="button"
          className="chat-jump-bottom"
          onClick={() => jumpToBottom()}
          title={t('chat.jump_to_bottom')}
          aria-label={t('chat.jump_to_bottom')}
        >
          <ChevronDown size={22} />
        </button>
      )}
      </div>

      {/* ═══ Emoji / Sticker Panel ═══ */}
      {showEmojiPanel && (
        <div style={{
          position: 'relative', flexShrink: 0,
          background: 'var(--bg-primary)', borderTop: '1px solid var(--border)',
          display: 'flex', flexDirection: 'column', height: 280, zIndex: 100,
          animation: 'slide-up .2s ease',
        }}>
          <div style={{ flex: 1, overflow: 'hidden', display: 'flex', flexDirection: 'column', minHeight: 0 }}>
            {emojiTab === 'emoji' ? (
              <>
                <div style={{ display: 'flex', gap: 2, padding: '6px 8px', overflowX: 'auto', borderBottom: '1px solid var(--border)', flexShrink: 0 }}>
                  <button aria-label={t('chat.recent_emoji')} aria-pressed={emojiCat === -1} onClick={() => setEmojiCat(-1)} style={{ width: 32, height: 32, border: 'none', borderRadius: 8, background: emojiCat === -1 ? 'var(--accent)' : 'transparent', cursor: 'pointer', fontSize: 16, flexShrink: 0, display: 'flex', alignItems: 'center', justifyContent: 'center', color: emojiCat === -1 ? '#fff' : 'var(--text-secondary)' }}><Clock size={16} /></button>
                  {EMOJI_CATEGORIES.map((cat, i) => (
                    <button key={cat.label} aria-label={cat.label} aria-pressed={emojiCat === i} onClick={() => setEmojiCat(i)} style={{ width: 32, height: 32, border: 'none', borderRadius: 8, background: emojiCat === i ? 'var(--accent)' : 'transparent', cursor: 'pointer', flexShrink: 0, display: 'grid', placeItems: 'center', color: emojiCat === i ? '#fff' : 'var(--text-secondary)' }}><cat.icon size={16} /></button>
                  ))}
                </div>
                <div style={{ flex: 1, overflowY: 'auto', padding: 8, display: 'flex', flexWrap: 'wrap', alignContent: 'flex-start', gap: 2 }}>
                  {emojiCat === -1 ? (
                    getRecentEmojis().length === 0 ? (
                      <div style={{ width: '100%', textAlign: 'center', color: 'var(--text-muted)', padding: 32, fontSize: 13 }}>{t('chat.no_recent_emoji')}</div>
                    ) : (
                      getRecentEmojis().map((em, i) => (
                        <button key={i} onClick={() => insertEmoji(em)} style={{ width: 36, height: 36, border: 'none', background: 'none', cursor: 'pointer', fontSize: 22, borderRadius: 6 }}>{em}</button>
                      ))
                    )
                  ) : (
                    EMOJI_CATEGORIES[emojiCat]?.emojis.map((em, i) => (
                      <button key={i} onClick={() => insertEmoji(em)} style={{ width: 36, height: 36, border: 'none', background: 'none', cursor: 'pointer', fontSize: 22, borderRadius: 6 }}>{em}</button>
                    ))
                  )}
                </div>
              </>
            ) : (
              <>
                <div style={{ display: 'flex', gap: 4, padding: '6px 8px', overflowX: 'auto', borderBottom: '1px solid var(--border)', flexShrink: 0 }}>
                  {stickerPacks.length === 0 && <div style={{ fontSize: 12, color: 'var(--text-muted)', padding: 4 }}>{t('chat.loading_stickers')}</div>}
                  {stickerPacks.map((pack, i) => (
                    <button key={pack.name} onClick={() => setCurrentPack(i)} style={{
                      padding: '4px 10px', border: 'none', borderRadius: 12,
                      background: currentPack === i ? 'var(--accent)' : 'var(--bg-card)',
                      color: currentPack === i ? '#fff' : 'var(--text-primary)',
                      cursor: 'pointer', fontSize: 12, whiteSpace: 'nowrap', flexShrink: 0,
                      fontWeight: currentPack === i ? 600 : 400,
                    }}>{pack.label}</button>
                  ))}
                </div>
                <div style={{ flex: 1, overflowY: 'auto', padding: 8, display: 'flex', flexWrap: 'wrap', alignContent: 'flex-start', gap: 4, justifyContent: 'center' }}>
                  {loadingStickers ? (
                    <div style={{ width: '100%', textAlign: 'center', color: 'var(--text-muted)', padding: 32, fontSize: 13 }}>{t('common.loading')}</div>
                  ) : !stickerPacks[currentPack] ? (
                    <div style={{ width: '100%', textAlign: 'center', color: 'var(--text-muted)', padding: 32 }}>{t('chat.no_stickers')}</div>
                  ) : (() => {
                    const packName = stickerPacks[currentPack]?.name
                    const stickers = stickerCache[packName] || []
                    if (stickers.length === 0) return <div style={{ width: '100%', textAlign: 'center', color: 'var(--text-muted)', padding: 32 }}>{t('chat.no_stickers')}</div>
                    return stickers.map((sticker: any, i: number) => {
                      const sType = sticker.type || (sticker.is_video ? 'video' : sticker.is_animated ? 'animated' : 'static')
                      return (
                        <div key={sticker.file_id || i} onClick={() => sendSticker(sticker)} title={t('chat.stickers')}
                          style={{ width: 72, height: 72, cursor: 'pointer', display: 'flex', alignItems: 'center', justifyContent: 'center', borderRadius: 8, transition: 'background .15s' }}
                          onMouseEnter={e => (e.currentTarget.style.background = 'var(--bg-card)')}
                          onMouseLeave={e => (e.currentTarget.style.background = 'transparent')}>
                          <StickerMedia fileId={sticker.file_id} fallbackUrl={sticker.url}
                            type={sType} width={64} height={64} alt={t('chat.stickers')} hoverPlay />
                        </div>
                      )
                    })
                  })()}
                </div>
              </>
            )}
          </div>
          <div style={{ display: 'flex', borderTop: '1px solid var(--border)', background: 'var(--bg-card)' }}>
            <button onClick={() => setEmojiTab('emoji')} style={{
              flex: 1, padding: '10px 0', border: 'none',
              background: emojiTab === 'emoji' ? 'var(--bg-primary)' : 'transparent',
              cursor: 'pointer', fontSize: 13, fontWeight: emojiTab === 'emoji' ? 600 : 400,
              color: emojiTab === 'emoji' ? 'var(--accent)' : 'var(--text-primary)',
              borderBottom: emojiTab === 'emoji' ? '2px solid var(--accent)' : '2px solid transparent',
            }}><Smile size={14} /> Emoji</button>
            <button onClick={() => setEmojiTab('sticker')} style={{
              flex: 1, padding: '10px 0', border: 'none',
              background: emojiTab === 'sticker' ? 'var(--bg-primary)' : 'transparent',
              cursor: 'pointer', fontSize: 13, fontWeight: emojiTab === 'sticker' ? 600 : 400,
              color: emojiTab === 'sticker' ? 'var(--accent)' : 'var(--text-primary)',
              borderBottom: emojiTab === 'sticker' ? '2px solid var(--accent)' : '2px solid transparent',
            }}><Sticker size={14} /> {t('chat.stickers')}</button>
          </div>
        </div>
      )}

      {/* ═══ Attachment Panel ═══ */}
      {showAttachPanel && (
        <>
          <div style={{ position: 'fixed', inset: 0, zIndex: 90 }} onClick={() => setShowAttachPanel(false)} />
          <div style={{
            position: 'relative', flexShrink: 0,
            background: 'var(--bg-primary)', borderTop: '1px solid var(--border)',
            padding: 16, zIndex: 100, animation: 'slide-up .2s ease',
          }}>
            <div className="chat-attachment-grid">
              {/* Image */}
              <button onClick={() => { setShowAttachPanel(false); imageInputRef.current?.click() }}
                className="chat-attachment-item">
                <div style={{ width: 52, height: 52, borderRadius: 14, background: 'linear-gradient(135deg, #56ab2f, #a8e063)', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                  <span style={{ fontSize: 24, color: '#fff' }}><ImageIcon size={24} /></span>
                </div>
                <span>{t('chat.attach_image')}</span>
              </button>
              {/* Video */}
              <button onClick={() => { setShowAttachPanel(false); videoInputRef.current?.click() }}
                className="chat-attachment-item">
                <div style={{ width: 52, height: 52, borderRadius: 14, background: 'linear-gradient(135deg, #667eea, #764ba2)', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                  <span style={{ fontSize: 24, color: '#fff' }}><Film size={24} /></span>
                </div>
                <span>{t('chat.attach_video')}</span>
              </button>
              {/* File */}
              <button onClick={() => { setShowAttachPanel(false); fileInputRef.current?.click() }}
                className="chat-attachment-item">
                <div style={{ width: 52, height: 52, borderRadius: 14, background: 'linear-gradient(135deg, #11998e, #38ef7d)', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                  <span style={{ fontSize: 24, color: '#fff' }}><FileIcon size={24} /></span>
                </div>
                <span>{t('chat.attach_file')}</span>
              </button>
            </div>
            <button onClick={() => setShowAttachPanel(false)} style={{
              display: 'block', width: '100%', marginTop: 12, padding: '10px 0',
              border: 'none', borderRadius: 10, background: 'var(--bg-card)',
              color: 'var(--text-muted)', fontSize: 14, cursor: 'pointer',
            }}>{t('common.cancel')}</button>
          </div>
        </>
      )}

      {messageMenu && (
        <>
          <div
            style={{ position: 'fixed', inset: 0, zIndex: 10020 }}
            onClick={() => setMessageMenu(null)}
          />
          <div style={{
            position: 'fixed', zIndex: 10021,
            left: messageMenu.x, top: messageMenu.y,
            width: 132, padding: 6,
            background: 'var(--bg-card)', border: '1px solid var(--border)',
            borderRadius: 12, boxShadow: '0 10px 30px rgba(0,0,0,0.24)',
          }}>
            <button
              type="button"
              onClick={() => {
                setReplyingTo(messageMenu.reply)
                setMessageMenu(null)
                setShowEmojiPanel(false)
                setShowAttachPanel(false)
                requestAnimationFrame(() => inputRef.current?.focus())
              }}
              style={{
                width: '100%', border: 'none', borderRadius: 8,
                padding: '10px 12px', background: 'transparent',
                color: 'var(--text-primary)', textAlign: 'left',
                fontSize: 14, cursor: 'pointer',
              }}
            >
              {t('chat.reply')}
            </button>
          </div>
        </>
      )}

      {/* ═══ Input Bar ═══ */}
      {!downloadSelectionMode && (<>
      {replyingTo && (
        <div style={{
          display: 'flex', alignItems: 'center', gap: 10,
          padding: '8px 12px', flexShrink: 0,
          background: 'var(--bg-primary)', borderTop: '1px solid var(--border)',
        }}>
          <div style={{ width: 3, alignSelf: 'stretch', borderRadius: 2, background: 'var(--accent)' }} />
          <div style={{ flex: 1, minWidth: 0 }}>
            <div style={{ color: 'var(--accent)', fontSize: 12, fontWeight: 650 }}>
              {t('chat.replying_to')} {replyingTo.senderName}
            </div>
            <div style={{
              color: 'var(--text-muted)', fontSize: 12,
              overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap',
            }}>
              {replyingTo.preview}
            </div>
          </div>
          <button
            type="button"
            className="icon-btn"
            onClick={() => setReplyingTo(null)}
            aria-label={t('common.cancel')}
          >
            <X size={18} />
          </button>
        </div>
      )}
      <div className="chat-input-bar">
        {/* WeChat-style primary row: voice, expanding text, emoji, more/send. */}
        <button className="icon-btn" title={t('chat.attach_voice')}
          onClick={() => isRecording ? stopVoice() : startVoice()}
          style={{ color: isRecording ? '#ef4444' : undefined }}><Mic size={22} /></button>
        <textarea ref={inputRef} id="chat-input" rows={1}
          placeholder={t('chat.placeholder')} value={input}
          onChange={e => { setInput(e.target.value); resizeInput(e.currentTarget); handleTyping() }}
          onKeyDown={e => {
            if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && !e.nativeEvent.isComposing) {
              e.preventDefault()
              sendMessage()
            }
          }}
          onFocus={() => { setShowEmojiPanel(false); setShowAttachPanel(false) }}
        />
        <button className="icon-btn" title="Emoji" aria-label="Emoji" aria-expanded={showEmojiPanel}
          onClick={() => { setShowEmojiPanel(!showEmojiPanel); setShowAttachPanel(false) }}
          style={{ color: showEmojiPanel ? 'var(--accent)' : undefined }}><Smile size={22} /></button>
        {input.trim() ? (
          <button className="send-btn" id="send-btn" onClick={() => sendMessage()} disabled={sending}><SendHorizonal size={18} /></button>
        ) : (
          <button className="icon-btn" title={t('chat.attach_more')}
            onClick={() => { setShowAttachPanel(!showAttachPanel); setShowEmojiPanel(false) }}
            style={{ color: showAttachPanel ? 'var(--accent)' : undefined }}><Plus size={22} /></button>
        )}
      </div>
      </>)}
    </div>
  )
}


function getFileIcon(fileType: string): ReactNode {
  if (fileType.startsWith('image/')) return <LucideImage size={22} />
  if (fileType.startsWith('video/')) return <Video size={22} />
  if (fileType.startsWith('audio/')) return <Music size={22} />
  if (fileType.includes('pdf')) return <FileText size={22} />
  if (fileType.includes('word') || fileType.includes('document')) return <FileText size={22} />
  if (fileType.includes('sheet') || fileType.includes('excel')) return <FileText size={22} />
  if (fileType.includes('presentation') || fileType.includes('powerpoint')) return <FileText size={22} />
  if (fileType.includes('zip') || fileType.includes('rar') || fileType.includes('7z') || fileType.includes('tar')) return <PackageIcon size={22} />
  if (fileType.includes('text')) return <FileText size={22} />
  return <FileIcon size={22} />
}
