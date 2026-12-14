import { useCallback, useEffect, useState } from 'react'
import { Clock, Sticker, Smile, Hand, Heart, PartyPopper, Cat, Sandwich, Rocket, Lightbulb } from 'lucide-react'
import { get } from '../api/http'
import { useI18n } from '../hooks/useI18n'
import StickerMedia from '../components/StickerMedia'
import { cacheStickerPack } from '../utils/stickerCache'
import { readOfflineData, writeOfflineData } from '../utils/offlineCache'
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

export default function EmojiPicker({ showEmojiPanel, onEmoji, sendSticker }: {
  showEmojiPanel: boolean
  onEmoji: (emoji: string) => void
  sendSticker: (sticker: { file_id: string; type?: string; url: string }) => void
}) {
  const { t } = useI18n()
  const [emojiTab, setEmojiTab] = useState<'emoji' | 'sticker'>('emoji')
  const [emojiCat, setEmojiCat] = useState(() => getRecentEmojis().length ? -1 : 0)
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
  // ── Recent emoji helpers ──
  function getRecentEmojis(): string[] {
    try { return JSON.parse(localStorage.getItem(RECENT_EMOJI_KEY) || '[]') } catch { return [] }
  }
  const addRecentEmoji = (em: string) => {
    let recent = getRecentEmojis().filter(e => e !== em)
    recent.unshift(em)
    if (recent.length > 24) recent = recent.slice(0, 24)
    localStorage.setItem(RECENT_EMOJI_KEY, JSON.stringify(recent))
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

  const insertEmoji = (emoji: string) => {
    addRecentEmoji(emoji)
    onEmoji(emoji)
  }
  if (!showEmojiPanel) return null
  return (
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
  )
}
