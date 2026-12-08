import { del, post } from './http'

export interface FederatedGroupInvite {
  id: string
  host: string
  domain: string
  username: string
  group_id: string
  group_name: string
  status: 'pending' | 'accepted'
}

export const federatedGroupInvitesPath = '/api/federated-group-invites'

export function respondToFederatedGroupInvite(invite: FederatedGroupInvite, accept: boolean) {
  const path = federatedGroupInvitesPath + '/' + encodeURIComponent(invite.host) + '/' + encodeURIComponent(invite.id)
  return accept ? post(path + '/accept', {}) : del(path)
}
