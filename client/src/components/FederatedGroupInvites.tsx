import { useCallback, useEffect, useState } from 'react'
import { get, post } from '../api/http'
import { onWs } from '../api/socket'
import { useI18n } from '../hooks/useI18n'
import {
  federatedGroupInvitesPath, respondToFederatedGroupInvite, type FederatedGroupInvite,
} from '../api/federatedGroups'

interface Contact {
  id: string
  domain: string
  username: string
  status: 'pending' | 'accepted'
}

export default function FederatedGroupInvites({ groupId }: { groupId: string }) {
  const { t } = useI18n()
  const [contacts, setContacts] = useState<Contact[]>([])
  const [invites, setInvites] = useState<FederatedGroupInvite[]>([])
  const [target, setTarget] = useState('')
  const [working, setWorking] = useState(false)
  const [failed, setFailed] = useState(false)
  const path = federatedGroupInvitesPath + '/groups/' + encodeURIComponent(groupId)

  const reload = useCallback(async () => {
    const result = await get<FederatedGroupInvite[]>(path)
    setInvites(result)
  }, [path])

  useEffect(() => {
    let active = true
    get<Contact[]>('/api/federated-contacts').then(data => {
      if (active) setContacts(data.filter(contact => contact.status === 'accepted'))
    }).catch(() => {})
    void reload().catch(() => {})
    const unsubscribe = onWs('federated_group_invite_changed', () => { void reload().catch(() => {}) })
    return () => { active = false; unsubscribe() }
  }, [reload])

  const candidates = contacts.filter(contact =>
    !invites.some(invite => invite.domain === contact.domain && invite.username === contact.username))
  const selected = candidates.find(contact => contact.id + '@' + contact.domain === target)

  async function apply(action: () => Promise<unknown>) {
    setFailed(false)
    setWorking(true)
    try {
      await action()
      setTarget('')
      await reload()
    } catch {
      setFailed(true)
    } finally {
      setWorking(false)
    }
  }

  if (!contacts.length && !invites.length) return null
  return (
    <section style={{ padding: 16 }}>
      <h2 className="section-title">{t('group.federated_invites')}</h2>
      <p className="preview" style={{ margin: '8px 0' }}>{t('group.federated_invite_explanation')}</p>
      {candidates.length > 0 && (
        <form style={{ display: 'flex', gap: 8 }} onSubmit={event => {
          event.preventDefault()
          if (!selected || working) return
          void apply(() => post(path, { domain: selected.domain, contact: selected.id }))
        }}>
          <select className="input" aria-label={t('group.federated_invite_friend')} value={target}
            onChange={event => setTarget(event.target.value)}>
            <option value="">{t('group.federated_invite_friend')}</option>
            {candidates.map(contact => (
              <option key={contact.id + '@' + contact.domain} value={contact.id + '@' + contact.domain}>
                {contact.username}@{contact.domain}
              </option>
            ))}
          </select>
          <button className="btn btn-sm btn-primary" type="submit" disabled={!selected || working}>
            {t('group.federated_invite_send')}
          </button>
        </form>
      )}
      {invites.map(invite => (
        <div className="list-item" key={invite.host + ':' + invite.id}>
          <div className="list-content">
            <div className="name">{invite.username}@{invite.domain}</div>
            <div className="preview">
              {t(invite.status === 'pending' ? 'contacts.remote_request_pending' : 'group.federated_invite_accepted')}
            </div>
          </div>
          <button type="button" className="btn btn-sm" disabled={working} onClick={() => {
            if (confirm(t('group.federated_invite_cancel_confirm'))) {
              void apply(() => respondToFederatedGroupInvite(invite, false))
            }
          }}>{t('group.federated_invite_cancel')}</button>
        </div>
      ))}
      {failed && <p role="alert">{t('common.error')}</p>}
    </section>
  )
}
