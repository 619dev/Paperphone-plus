import { federatedProfilePath, federatedPath, type FederatedContact } from '../utils/federatedChat'
import { CachedImage } from '../components/CachedMedia'
import { securityText } from '../i18n/security'
import IdentityBadge from '../components/IdentityBadge'
import { useEffect, useState, useCallback, useRef } from 'react'
import { useNavigate } from 'react-router-dom'
import { get, post, del, put } from '../api/http'
import { federatedGroupInvitesPath, respondToFederatedGroupInvite, type FederatedGroupInvite } from '../api/federatedGroups'
import { useStore, Friend, Group } from '../store'
import { useI18n } from '../hooks/useI18n'
import { onWs } from '../api/socket'
import { ChevronLeft, Plus, Tag, Users, X, Pencil, Check, UserPlus } from 'lucide-react'

type Tab = 'friends' | 'groups' | 'requests' | 'tags'


interface Tag {
  id: number
  name: string
  color: string
}

// tag_id (string key from JSON) → friend_id[]
type AssignmentMap = Record<string, string[]>

export default function Contacts() {
  const { t } = useI18n()
  const navigate = useNavigate()
  const friends = useStore(s => s.friends)
  const groups = useStore(s => s.groups)
  const setFriends = useStore(s => s.setFriends)
  const setGroups = useStore(s => s.setGroups)

  const [tab, setTab] = useState<Tab>('friends')
  const [requests, setRequests] = useState<any[]>([])
  const [showAdd, setShowAdd] = useState(false)
  const [searchQ, setSearchQ] = useState('')
  const [searchResults, setSearchResults] = useState<any[]>([])
  const searchInputRef = useRef<HTMLInputElement>(null)

  const [requestMsg, setRequestMsg] = useState('')
  const [sentIds, setSentIds] = useState<Set<string>>(new Set())

  // Create group state
  const [showCreateGroup, setShowCreateGroup] = useState(false)
  const [newGroupName, setNewGroupName] = useState('')
  const [selectedMembers, setSelectedMembers] = useState<Set<string>>(new Set())

  // Tags state
  const [tags, setTags] = useState<Tag[]>([])
  const [assignments, setAssignments] = useState<AssignmentMap>({})
  const [newTagName, setNewTagName] = useState('')
  const [newTagColor, setNewTagColor] = useState('#2196F3')
  const [showTagCreate, setShowTagCreate] = useState(false)

  // Tag management sub-views
  const [editingTag, setEditingTag] = useState<Tag | null>(null) // assign friends to tag
  const [filterTag, setFilterTag] = useState<Tag | null>(null) // filter friends by tag

  // Friends tab: group by tag toggle
  const [groupByTag, setGroupByTag] = useState(false)

  const [remoteContacts, setRemoteContacts] = useState<FederatedContact[]>([])
  const refreshRemoteContacts = useCallback(() =>
    get<FederatedContact[]>('/api/federated-contacts').then(setRemoteContacts).catch(() => {}), [])
  const pendingRemote = remoteContacts.filter(contact => contact.status === 'pending')
  const acceptedRemote = remoteContacts.filter(contact => contact.status === 'accepted')
  const [groupInvites, setGroupInvites] = useState<FederatedGroupInvite[]>([])
  const [workingInvite, setWorkingInvite] = useState<string>()
  const refreshGroupInvites = useCallback(() =>
    get<FederatedGroupInvite[]>(federatedGroupInvitesPath).then(setGroupInvites).catch(() => {}), [])

  const incomingCount = requests.length + pendingRemote.filter(contact => contact.direction === 'incoming').length
    + groupInvites.filter(invite => invite.status === 'pending').length

  const loadContacts = useCallback(() => {
    get<Friend[]>('/api/friends').then(setFriends).catch(() => {})
    get('/api/groups').then(setGroups).catch(() => {})
    get('/api/friends/requests').then(setRequests).catch(() => {})
    void refreshRemoteContacts()
    void refreshGroupInvites()
    loadTagData()
  }, [refreshRemoteContacts, refreshGroupInvites])

  useEffect(() => {
    loadContacts()
    // Auto-refresh when user switches back to this tab (e.g. after friend accepted)
    const onFocus = () => loadContacts()
    window.addEventListener('focus', onFocus)
    return () => window.removeEventListener('focus', onFocus)
  }, [])

  // Listen for real-time friend events via WebSocket
  useEffect(() => {
    const unsub1 = onWs('friend_accepted', () => {
      alert(securityText('verify.new_contact') + '\n' + securityText('verify.notice'))
      // Someone accepted our request — refresh friends list
      get<Friend[]>('/api/friends').then(setFriends).catch(() => {})
    })
    const unsub2 = onWs('friend_request', () => {
      // Someone sent us a request — refresh requests
      get('/api/friends/requests').then(setRequests).catch(() => {})
    })
    const unsub3 = onWs('friendship_changed', () => {
      get('/api/friends/requests').then(setRequests).catch(() => {})
      void refreshRemoteContacts()
    })
    const unsub4 = onWs('federated_group_invite_changed', () => { void refreshGroupInvites() })
    return () => { unsub1(); unsub2(); unsub3(); unsub4() }
  }, [refreshGroupInvites, refreshRemoteContacts])

  const loadTagData = useCallback(async () => {
    try {
      const [t, a] = await Promise.all([
        get<Tag[]>('/api/tags'),
        get<AssignmentMap>('/api/tags/assignments'),
      ])
      setTags(t)
      setAssignments(a)
    } catch {}
  }, [])

  // Build reverse map: friend_id → Tag[]
  const friendTagMap = useCallback((): Record<string, Tag[]> => {
    const map: Record<string, Tag[]> = {}
    for (const tag of tags) {
      const friendIds = assignments[String(tag.id)] || []
      for (const fid of friendIds) {
        if (!map[fid]) map[fid] = []
        map[fid].push(tag)
      }
    }
    return map
  }, [tags, assignments])

  const searchUsers = async (inputValue?: string) => {
    // Normalize user-entered Unicode so visually identical usernames (for
    // example, characters entered through different IMEs) produce the same
    // query. URLSearchParams also guarantees that the UTF-8 query is encoded
    // exactly once. Read the input element directly when an action triggers
    // the search: Android IMEs can update the visible composing text before
    // React has committed the corresponding state update.
    const query = (inputValue ?? searchInputRef.current?.value ?? searchQ)
      .trim()
      .normalize('NFC')
    if (!query) return
    try {
      const params = new URLSearchParams({ q: query })
      const res = await get(`/api/users/search?${params.toString()}`)
      setSearchResults(res)
      if (res.length === 0) {
        alert(t('contacts.search_no_results'))
      }
    } catch (error: any) {
      console.error('[Contacts] User search failed:', error)
      alert(`${t('contacts.search_failed')}: ${error?.message || t('common.error')}`)
    }
  }

  const sendFriendRequest = async (friendId: string) => {
    try {
      const result = await post<{ ok: boolean; already_friends?: boolean }>(
        '/api/friends/request',
        { friend_id: friendId, message: requestMsg || null },
      )
      if (result.already_friends) {
        const updated = await get<Friend[]>('/api/friends')
        setFriends(updated)
      }
      setRequestMsg('')
      setSentIds(prev => new Set(prev).add(friendId))
      setSearchResults([])
      setSearchQ('')
      setShowAdd(false)
      alert(t(result.already_friends ? 'contacts.already_friend' : 'contacts.request_sent'))
    } catch (err: any) {
      alert(err.message || t('common.error'))
    }
  }

  const requestRemoteContact = async (id: string, username: string, domain: string) => {
    try {
      const result = await post<{ already_friends?: boolean }>('/api/federated-contacts/request', {
        id, username, domain, message: requestMsg || null,
      })
      setRequestMsg('')
      setSearchResults([])
      setSearchQ('')
      setShowAdd(false)
      await refreshRemoteContacts()
      alert(t(result.already_friends ? 'contacts.already_friend' : 'contacts.remote_request_queued'))
    } catch { alert(t('common.error')) }
  }

  const updateRemoteContact = async (contact: FederatedContact, accept: boolean) => {
    if (!accept && !confirm(t('contacts.remote_remove_confirm'))) return
    const path = '/api/federated-contacts/' + encodeURIComponent(contact.domain) + '/' + encodeURIComponent(contact.id)
    try {
      if (accept) await post(path + '/accept', {})
      else await del(path)
      await refreshRemoteContacts()
    } catch { alert(t('common.error')) }
  }

  const respondToGroupInvite = async (invite: FederatedGroupInvite, accept: boolean) => {
    if (workingInvite || (!accept && !confirm(t('group.federated_invite_cancel_confirm')))) return
    setWorkingInvite(invite.id)
    try {
      await respondToFederatedGroupInvite(invite, accept)
      get('/api/groups').then(setGroups).catch(() => {})
      await refreshGroupInvites()
    } catch { alert(t('common.error')) }
    finally { setWorkingInvite(undefined) }
  }

  const acceptRequest = async (friendId: string) => {
    try {
      await post('/api/friends/accept', { friend_id: friendId })
      setRequests(prev => prev.filter(r => r.id !== friendId))
      // Refresh friends list to show the newly added friend
      const updated = await get<Friend[]>('/api/friends')
      setFriends(updated)
      alert(t('verify.setup_notice') + '\n' + t('verify.notice'))
      navigate(`/user/${friendId}`)
    } catch (err: any) {
      alert(err.message || t('common.error'))
    }
  }

  const createGroup = async () => {
    if (!newGroupName.trim()) return
    try {
      const res = await post<{ id: string }>('/api/groups', {
        name: newGroupName.trim(),
        member_ids: Array.from(selectedMembers),
      })
      setShowCreateGroup(false)
      setNewGroupName('')
      setSelectedMembers(new Set())
      // Refresh groups and navigate to new group
      get('/api/groups').then(setGroups).catch(() => {})
      navigate(`/chat/${res.id}?group=1`)
    } catch (err: any) {
      alert(err.message || t('common.error'))
    }
  }

  const createTag = async () => {
    if (!newTagName.trim()) return
    try {
      const res = await post<Tag>('/api/tags', { name: newTagName, color: newTagColor })
      setTags(prev => [...prev, res])
      setNewTagName('')
      setShowTagCreate(false)
    } catch {}
  }

  const deleteTag = async (id: number) => {
    try {
      await del(`/api/tags/${id}`)
      setTags(prev => prev.filter(t => t.id !== id))
      const newAssign = { ...assignments }
      delete newAssign[String(id)]
      setAssignments(newAssign)
      if (editingTag?.id === id) setEditingTag(null)
      if (filterTag?.id === id) setFilterTag(null)
    } catch {}
  }

  const toggleFriendTag = async (tagId: number, friendId: string) => {
    const key = String(tagId)
    const current = assignments[key] || []
    const isAssigned = current.includes(friendId)
    try {
      if (isAssigned) {
        await post(`/api/tags/${tagId}/unassign`, { friend_id: friendId })
        setAssignments(prev => ({
          ...prev,
          [key]: (prev[key] || []).filter(id => id !== friendId),
        }))
      } else {
        await post(`/api/tags/${tagId}/assign`, { friend_id: friendId })
        setAssignments(prev => ({
          ...prev,
          [key]: [...(prev[key] || []), friendId],
        }))
      }
    } catch {}
  }

  const TAG_COLORS = ['#2196F3', '#4CAF50', '#FF9800', '#E91E63', '#9C27B0', '#00BCD4', '#FF5722', '#607D8B']

  // ═══════════════════════════════════════════════════════════════════
  // SUB-VIEW: Assign friends to a tag (multi-select)
  // ═══════════════════════════════════════════════════════════════════
  if (editingTag) {
    const tagFriends = assignments[String(editingTag.id)] || []
    return (
      <div className="page" id="contacts-page">
        <div className="page-header">
          <button className="back-btn" onClick={() => setEditingTag(null)}><ChevronLeft size={20} /></button>
          <h1 style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span style={{ width: 12, height: 12, borderRadius: 6, background: editingTag.color, display: 'inline-block' }} />
            {editingTag.name}
          </h1>
          <span style={{ marginLeft: 'auto', fontSize: 13, color: 'var(--text-muted)' }}>
            {tagFriends.length} {t('tags.assigned_count')}
          </span>
        </div>
        <div className="page-body">
          <div style={{ padding: '8px 16px', fontSize: 13, color: 'var(--text-muted)' }}>{t('tags.select_friends')}</div>
          {friends.map(f => {
            const assigned = tagFriends.includes(f.id)
            return (
              <div key={f.id} className="list-item" onClick={() => toggleFriendTag(editingTag.id, f.id)} style={{ cursor: 'pointer' }}>
                <div className="avatar avatar-sm" style={{ position: 'relative' }}>
                  {f.avatar ? <CachedImage src={f.avatar} alt="" /> : f.nickname[0]?.toUpperCase()}
                </div>
                <div className="list-content">
                  <div className="name">{f.nickname}<IdentityBadge id={f.id} ik={f.ik_pub} sign={f.kem_pub} /></div>
                  <div className="preview">@{f.username}</div>
                </div>
                <span style={{
                  width: 22, height: 22, borderRadius: 6,
                  border: assigned ? 'none' : '2px solid var(--text-muted)',
                  background: assigned ? editingTag.color : 'transparent',
                  display: 'flex', alignItems: 'center', justifyContent: 'center',
                  color: '#fff', fontSize: 14, fontWeight: 700,
                  transition: 'all 0.15s ease',
                }}>
                  {assigned ? <Check size={14} /> : ''}
                </span>
              </div>
            )
          })}
        </div>
      </div>
    )
  }

  // ═══════════════════════════════════════════════════════════════════
  // SUB-VIEW: Filter friends by tag
  // ═══════════════════════════════════════════════════════════════════
  if (filterTag) {
    const tagFriendIds = assignments[String(filterTag.id)] || []
    const filtered = friends.filter(f => tagFriendIds.includes(f.id))
    const ftm = friendTagMap()
    return (
      <div className="page" id="contacts-page">
        <div className="page-header">
          <button className="back-btn" onClick={() => setFilterTag(null)}><ChevronLeft size={20} /></button>
          <h1 style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span style={{ width: 12, height: 12, borderRadius: 6, background: filterTag.color, display: 'inline-block' }} />
            {filterTag.name}
          </h1>
          <span style={{ marginLeft: 'auto', fontSize: 13, color: 'var(--text-muted)' }}>
            {filtered.length}
          </span>
        </div>
        <div className="page-body">
          {filtered.map(f => (
            <div key={f.id} className="list-item" onClick={() => navigate(`/chat/${f.id}`)}>
              <div className="avatar" style={{ position: 'relative' }}>
                {f.avatar ? <CachedImage src={f.avatar} alt="" /> : f.nickname[0]?.toUpperCase()}
                {f.is_online && <span className="online-dot" />}
              </div>
              <div className="list-content">
                <div className="name">{f.nickname}<IdentityBadge id={f.id} ik={f.ik_pub} sign={f.kem_pub} /></div>
                <div className="preview">@{f.username}</div>
              </div>
              <div style={{ display: 'flex', gap: 4, flexWrap: 'wrap', maxWidth: 100 }}>
                {(ftm[f.id] || []).map(tg => (
                  <span key={tg.id} style={{
                    fontSize: 10, padding: '1px 6px', borderRadius: 8,
                    background: tg.color + '22', color: tg.color, fontWeight: 600,
                  }}>{tg.name}</span>
                ))}
              </div>
            </div>
          ))}
          {filtered.length === 0 && (
            <div className="empty-state">
              <div className="icon"><Tag size={16} /></div>
              <div>{t('tags.no_friends_in_tag')}</div>
            </div>
          )}
        </div>
      </div>
    )
  }

  // Build grouped friends for "group by tag" view
  const ftm = friendTagMap()
  const groupedSections: { tag: Tag; friends: Friend[] }[] = tags.map(tag => ({
    tag,
    friends: friends.filter(f => (assignments[String(tag.id)] || []).includes(f.id)),
  })).filter(s => s.friends.length > 0)

  // Friends without any tag
  const untaggedFriends = friends.filter(f => !ftm[f.id] || ftm[f.id].length === 0)

  // ═══════════════════════════════════════════════════════════════════
  // MAIN VIEW
  // ═══════════════════════════════════════════════════════════════════
  return (
    <div className="page" id="contacts-page">
      <div className="page-header">
        <h1>{t('contacts.title')}</h1>
        <button className="btn btn-sm btn-secondary" onClick={() => setShowAdd(!showAdd)} style={{ marginLeft: 'auto' }}>
          {showAdd ? <X size={16} /> : <UserPlus size={16} />}
        </button>
      </div>

      {showAdd && (
        <div style={{ padding: '8px 16px' }}>
          <div style={{ display: 'flex', gap: 8 }}>
            <input
              ref={searchInputRef}
              className="input" id="search-user-input" aria-describedby="friend-search-help"
              type="search"
              enterKeyHint="search"
              autoComplete="off"
              placeholder={t('contacts.search_user')}
              value={searchQ} onChange={e => setSearchQ(e.target.value)}
              onKeyDown={e => {
                // Android and desktop Chinese IMEs emit Enter while committing
                // a candidate. Searching at that point uses the previous React
                // state and makes Chinese usernames appear unsearchable.
                if (e.key === 'Enter' && !e.nativeEvent.isComposing && e.keyCode !== 229) {
                  e.preventDefault()
                  void searchUsers(e.currentTarget.value)
                }
              }}
              style={{ flex: 1 }}
            />
            <button
              className="btn btn-primary btn-sm"
              onClick={() => void searchUsers(searchInputRef.current?.value)}
            >
              {t('common.search')}
            </button>
          </div>
          <p id="friend-search-help" style={{ fontSize: 12, color: 'var(--text-muted)', marginTop: 8 }}>
            {t('contacts.federated_search_help')}
          </p>
          {searchResults.length > 0 && (
            <div style={{ marginTop: 8 }}>
              <div style={{ position: 'relative' }}>
                <textarea
                  className="input" id="friend-request-msg"
                  placeholder={t('contacts.request_message_hint')}
                  value={requestMsg}
                  onChange={e => { if (e.target.value.length <= 512) setRequestMsg(e.target.value) }}
                  maxLength={512}
                  rows={2}
                  style={{ width: '100%', resize: 'none', fontSize: 13, boxSizing: 'border-box' }}
                />
                <div style={{
                  textAlign: 'right', fontSize: 11, color: requestMsg.length > 480 ? 'var(--danger, #ff3b30)' : 'var(--text-muted)',
                  marginTop: 2,
                }}>
                  {requestMsg.length}/512
                </div>
              </div>
            </div>
          )}
          {searchResults.map(u => (
            <div key={u.id} className="list-item">
              <div className="avatar avatar-sm">{u.avatar ? <CachedImage src={u.avatar} alt="" /> : u.nickname?.[0]}</div>
              <div className="list-content">
                <div className="name">{u.nickname}</div>
                <div className="preview">{u.remote_domain ? `${u.username}@${u.remote_domain}` : `@${u.username}`}</div>
              </div>
              <button
                className="btn btn-sm btn-primary"
                disabled={friends.some(friend => friend.id === u.id)}
                onClick={() => u.remote_domain ? requestRemoteContact(u.id, u.username, u.remote_domain) : sendFriendRequest(u.id)}
              >
                {friends.some(friend => friend.id === u.id) ? t('contacts.already_friend') : t('contacts.add_friend')}
              </button>
            </div>
          ))}
        </div>
      )}

      <div style={{ display: 'flex', borderBottom: '1px solid var(--border)' }}>
        {(['friends', 'groups', 'requests', 'tags'] as const).map(tb => (
          <button
            key={tb}
            onClick={() => setTab(tb)}
            style={{
              flex: 1, padding: '10px 0', background: 'none', border: 'none',
              color: tab === tb ? 'var(--accent)' : 'var(--text-muted)',
              borderBottom: tab === tb ? '2px solid var(--accent)' : 'none',
              fontWeight: tab === tb ? 600 : 400, fontSize: 14, cursor: 'pointer',
            }}
          >
            {t(`contacts.${tb}`)}
            {tb === 'requests' && incomingCount > 0 && ` (${incomingCount})`}
          </button>
        ))}
      </div>

      <div className="page-body">
        {/* ── Friends Tab ─────────────────────────────── */}
        {tab === 'friends' && (
          <>
            {/* Group-by-tag toggle */}
            {tags.length > 0 && (
              <div style={{
                display: 'flex', alignItems: 'center', justifyContent: 'space-between',
                padding: '8px 16px', borderBottom: '1px solid var(--border)',
              }}>
                <span style={{ fontSize: 13, color: 'var(--text-muted)' }}><Tag size={16} /> {t('tags.group_by_tag')}</span>
                <div
                  className={`toggle ${groupByTag ? 'active' : ''}`}
                  onClick={() => setGroupByTag(!groupByTag)}
                  style={{ cursor: 'pointer' }}
                />
              </div>
            )}

            {!groupByTag ? (
              // Flat list
              friends.map(f => (
                <div key={f.id} className="list-item" onClick={() => navigate(`/chat/${f.id}`)}>
                  <div className="avatar" style={{ position: 'relative' }}>
                    {f.avatar ? <CachedImage src={f.avatar} alt="" /> : f.nickname[0]?.toUpperCase()}
                    {f.is_online && <span className="online-dot" />}
                  </div>
                  <div className="list-content">
                    <div className="name">{f.nickname}<IdentityBadge id={f.id} ik={f.ik_pub} sign={f.kem_pub} /></div>
                    <div className="preview" style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
                      <span>@{f.username}</span>
                      {(ftm[f.id] || []).map(tg => (
                        <span key={tg.id} style={{
                          fontSize: 9, padding: '0px 5px', borderRadius: 6,
                          background: tg.color + '22', color: tg.color, fontWeight: 600,
                        }}>{tg.name}</span>
                      ))}
                    </div>
                  </div>
                </div>
              ))
            ) : (
              // Grouped by tag
              <>
                {groupedSections.map(({ tag, friends: taggedFriends }) => (
                  <div key={tag.id}>
                    <div style={{
                      padding: '10px 16px 4px',
                      display: 'flex', alignItems: 'center', gap: 8,
                      fontSize: 13, fontWeight: 600, color: tag.color,
                    }}>
                      <span style={{ width: 10, height: 10, borderRadius: 5, background: tag.color }} />
                      {tag.name}
                      <span style={{ fontWeight: 400, color: 'var(--text-muted)', fontSize: 12 }}>({taggedFriends.length})</span>
                    </div>
                    {taggedFriends.map(f => (
                      <div key={f.id} className="list-item" onClick={() => navigate(`/chat/${f.id}`)}>
                        <div className="avatar" style={{ position: 'relative' }}>
                          {f.avatar ? <CachedImage src={f.avatar} alt="" /> : f.nickname[0]?.toUpperCase()}
                          {f.is_online && <span className="online-dot" />}
                        </div>
                        <div className="list-content">
                          <div className="name">{f.nickname}<IdentityBadge id={f.id} ik={f.ik_pub} sign={f.kem_pub} /></div>
                          <div className="preview">@{f.username}</div>
                        </div>
                      </div>
                    ))}
                  </div>
                ))}
                {untaggedFriends.length > 0 && (
                  <div>
                    <div style={{
                      padding: '10px 16px 4px',
                      display: 'flex', alignItems: 'center', gap: 8,
                      fontSize: 13, fontWeight: 600, color: 'var(--text-muted)',
                    }}>
                      {t('tags.untagged')}
                      <span style={{ fontWeight: 400, fontSize: 12 }}>({untaggedFriends.length})</span>
                    </div>
                    {untaggedFriends.map(f => (
                      <div key={f.id} className="list-item" onClick={() => navigate(`/chat/${f.id}`)}>
                        <div className="avatar" style={{ position: 'relative' }}>
                          {f.avatar ? <CachedImage src={f.avatar} alt="" /> : f.nickname[0]?.toUpperCase()}
                          {f.is_online && <span className="online-dot" />}
                        </div>
                        <div className="list-content">
                          <div className="name">{f.nickname}<IdentityBadge id={f.id} ik={f.ik_pub} sign={f.kem_pub} /></div>
                          <div className="preview">@{f.username}</div>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </>
            )}

            {acceptedRemote.length > 0 && (
              <section>
                <h2 className="section-title">{t('contacts.remote_contacts')}</h2>
                {acceptedRemote.map(contact => (
                  <div className="list-item" key={contact.id + '@' + contact.domain}>
                    <button type="button" className="list-content" style={{ textAlign: 'left', background: 'none', border: 0, color: 'inherit', cursor: 'pointer' }}
                      onClick={() => navigate(federatedProfilePath(contact.domain, contact.id))}>
                      <div className="name">{contact.remark || contact.username + '@' + contact.domain}</div>
                      <div className="preview">{contact.remark ? contact.username + '@' + contact.domain : t('contacts.remote_profile')}</div>
                    </button>
                    <button className="btn btn-sm btn-primary" onClick={() => navigate(
                      federatedPath(contact.domain, contact.id), { state: { from: '/contacts' } }
                    )}>{t('contacts.remote_chat')}</button>
                    <button className="btn btn-sm" onClick={() => updateRemoteContact(contact, false)}>{t('common.delete')}</button>
                  </div>
                ))}
              </section>
            )}
            {friends.length === 0 && acceptedRemote.length === 0 && (
              <div className="empty-state"><div className="icon"><Users size={18} /></div><div>{t('contacts.empty')}</div></div>
            )}
          </>
        )}

        {/* ── Groups Tab ─────────────────────────────── */}
        {tab === 'groups' && (
          <>
            <div style={{ padding: 16 }}>
              <button className="btn btn-primary btn-full" onClick={() => setShowCreateGroup(true)}>
                {t('group.create')}
              </button>
            </div>
            {groups.map(g => (
              <div key={g.id} className="list-item" onClick={() => navigate(`/chat/${g.id}?group=1`)}>
                <div className="avatar">{g.avatar ? <CachedImage src={g.avatar} alt="" /> : <Users size={20} />}</div>
                <div className="list-content">
                  <div className="name">{g.name}</div>
                </div>
              </div>
            ))}
          </>
        )}

        {/* ── Create Group Modal ──────────────────────── */}
        {showCreateGroup && (
          <div className="modal-overlay" onClick={() => setShowCreateGroup(false)}>
            <div className="modal" onClick={e => e.stopPropagation()}>
              <h2 style={{ fontSize: 17, fontWeight: 600, marginBottom: 16 }}>{t('group.create')}</h2>
              <div className="input-group" style={{ marginBottom: 16 }}>
                <label>{t('group.name')}</label>
                <input
                  className="input"
                  id="create-group-name"
                  placeholder={t('group.name_hint')}
                  value={newGroupName}
                  onChange={e => setNewGroupName(e.target.value)}
                  maxLength={64}
                  autoFocus
                />
              </div>
              {friends.length > 0 && (
                <div style={{ marginBottom: 16 }}>
                  <label style={{ fontSize: 13, fontWeight: 500, color: 'var(--text-secondary)', marginBottom: 8, display: 'block' }}>
                    {t('group.add_members')} ({selectedMembers.size})
                  </label>
                  <div style={{ maxHeight: 200, overflowY: 'auto' }}>
                    {friends.map(f => (
                      <div
                        key={f.id}
                        className="list-item"
                        style={{ padding: '8px 0' }}
                        onClick={() => {
                          setSelectedMembers(prev => {
                            const next = new Set(prev)
                            next.has(f.id) ? next.delete(f.id) : next.add(f.id)
                            return next
                          })
                        }}
                      >
                        <div style={{
                          width: 22, height: 22, borderRadius: 6,
                          border: selectedMembers.has(f.id) ? 'none' : '2px solid var(--border)',
                          background: selectedMembers.has(f.id) ? 'var(--accent)' : 'transparent',
                          display: 'flex', alignItems: 'center', justifyContent: 'center',
                          color: 'white', fontSize: 14, flexShrink: 0,
                        }}>
                          {selectedMembers.has(f.id) && <Check size={12} />}
                        </div>
                        <div className="avatar avatar-sm">{f.avatar ? <CachedImage src={f.avatar} alt="" /> : f.nickname?.[0]}</div>
                        <div className="list-content">
                          <div className="name" style={{ fontSize: 14 }}>{f.nickname}<IdentityBadge id={f.id} ik={f.ik_pub} sign={f.kem_pub} /></div>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              )}
              <div style={{ display: 'flex', gap: 12 }}>
                <button className="btn btn-secondary btn-full" onClick={() => setShowCreateGroup(false)}>
                  {t('common.cancel')}
                </button>
                <button
                  className="btn btn-primary btn-full"
                  onClick={createGroup}
                  disabled={!newGroupName.trim()}
                  style={{ opacity: newGroupName.trim() ? 1 : 0.5 }}
                >
                  {t('common.confirm')}
                </button>
              </div>
            </div>
          </div>
        )}

        {/* ── Requests Tab ───────────────────────────── */}
        {tab === 'requests' && requests.map(r => (
          <div key={r.id} className="list-item">
            <div className="avatar">{r.avatar ? <CachedImage src={r.avatar} alt="" /> : r.nickname?.[0]}</div>
            <div className="list-content">
              <div className="name">{r.nickname}</div>
              {r.message && <div className="preview">{r.message}</div>}
            </div>
            <button className="btn btn-sm btn-primary" onClick={() => acceptRequest(r.id)}>
              {t('contacts.accept')}
            </button>
          </div>
        ))}

        {tab === 'requests' && pendingRemote.map(contact => (
          <div key={contact.id + '@' + contact.domain} className="list-item">
            <div className="list-content">
              <div className="name">{contact.username}@{contact.domain}</div>
              {contact.direction === 'outgoing' && <div className="preview">{t('contacts.remote_request_pending')}</div>}
              {contact.message && <div className="preview">{contact.message}</div>}
            </div>
            {contact.direction === 'incoming' && (
              <button className="btn btn-sm btn-primary" onClick={() => updateRemoteContact(contact, true)}>{t('contacts.accept')}</button>
            )}
            <button className="btn btn-sm" onClick={() => updateRemoteContact(contact, false)}>{t('common.delete')}</button>
          </div>
        ))}

        {tab === 'requests' && groupInvites.length > 0 && <section>
          <h2 className="section-title">{t('group.federated_invites')}</h2>
          {groupInvites.map(invite => (
            <div key={invite.host + ':' + invite.id} className="list-item">
              <div className="list-content">
                <div className="name">{invite.group_name}</div>
                <div className="preview">{invite.username}@{invite.domain}</div>
                <div className="preview">
                  {t(invite.status === 'pending' ? 'group.federated_invite_explanation' : 'group.federated_invite_accepted')}
                </div>
              </div>
              {invite.status === 'pending' && (
                <button className="btn btn-sm btn-primary" disabled={!!workingInvite}
                  onClick={() => respondToGroupInvite(invite, true)}>{t('contacts.accept')}</button>
              )}
              {invite.status === 'accepted' && (
                <button className="btn btn-sm btn-primary" onClick={() => navigate(
                  `/chat/${encodeURIComponent(invite.group_id)}?group=1`
                )}>{t('contacts.remote_chat')}</button>
              )}
              <button className="btn btn-sm" disabled={!!workingInvite}
                onClick={() => respondToGroupInvite(invite, false)}>{t('group.federated_invite_cancel')}</button>
            </div>
          ))}
        </section>}

        {/* ── Tags Tab ───────────────────────────────── */}
        {tab === 'tags' && (
          <>
            <div style={{ padding: 16 }}>
              {showTagCreate ? (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  <input className="input" placeholder={t('tags.name')} value={newTagName} onChange={e => setNewTagName(e.target.value)} onKeyDown={e => e.key === 'Enter' && createTag()} />
                  <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                    {TAG_COLORS.map(c => (
                      <div
                        key={c}
                        onClick={() => setNewTagColor(c)}
                        style={{
                          width: 28, height: 28, borderRadius: 14, background: c, cursor: 'pointer',
                          border: c === newTagColor ? '3px solid var(--text-primary)' : '3px solid transparent',
                        }}
                      />
                    ))}
                  </div>
                  <div style={{ display: 'flex', gap: 8 }}>
                    <button className="btn btn-secondary btn-sm" onClick={() => setShowTagCreate(false)}>{t('common.cancel')}</button>
                    <button className="btn btn-primary btn-sm" onClick={createTag}>{t('common.save')}</button>
                  </div>
                </div>
              ) : (
                <button className="btn btn-primary btn-full" onClick={() => setShowTagCreate(true)}>
                  <Plus size={14} /> {t('tags.create')}
                </button>
              )}
            </div>

            {tags.map(tag => {
              const count = (assignments[String(tag.id)] || []).length
              return (
                <div key={tag.id} className="list-item" style={{ cursor: 'pointer' }}>
                  {/* Click color dot to filter */}
                  <div
                    onClick={() => setFilterTag(tag)}
                    style={{ width: 16, height: 16, borderRadius: 8, background: tag.color, marginRight: 12, flexShrink: 0, cursor: 'pointer' }}
                  />
                  <div className="list-content" onClick={() => setFilterTag(tag)}>
                    <div className="name">{tag.name}</div>
                    <div className="preview">{count} {t('tags.friends_count')}</div>
                  </div>
                  <div style={{ display: 'flex', gap: 4 }}>
                    <button
                      className="btn btn-sm btn-secondary"
                      onClick={e => { e.stopPropagation(); setEditingTag(tag) }}
                      style={{ padding: '2px 8px', fontSize: 12 }}
                    >
                      <Pencil size={12} />
                    </button>
                    <button
                      className="btn btn-sm btn-danger"
                      onClick={e => { e.stopPropagation(); deleteTag(tag.id) }}
                      style={{ padding: '2px 8px', fontSize: 12 }}
                    >
                      <X size={12} />
                    </button>
                  </div>
                </div>
              )
            })}

            {tags.length === 0 && !showTagCreate && (
              <div className="empty-state">
                <div className="icon"><Tag size={16} /></div>
                <div>{t('tags.empty')}</div>
              </div>
            )}
          </>
        )}
      </div>
    </div>
  )
}
