import { securityText, SecurityError } from '../i18n/security'
import { get, post } from '../api/http'
import { sendWs } from '../api/socket'
import { getKeys } from './keystore'
import { getBrowserSecret, setBrowserSecret } from './browserSecretStore'
import { encryptHybrid, decryptHybrid, initSodium, signMessage } from './ratchet'
import { deriveSafetyNumber } from './safetyNumber'
import { getPresentationSettings, isPresentationUnlocked, encryptIdentityText, decryptIdentityText } from './presentationCrypto'

const DOMAIN = 'PaperPhone-signed-private-v1'
const PREFIX = 'pps1.'
interface Trust { ik: string; sign: string; own: string; ownSign: string; nonce: string; received?: string; acknowledged?: boolean; answered?: string[] }
const account = () => JSON.parse(localStorage.getItem('user') || 'null')?.id as string
const recordName = (id: string) => `identity-verification-v1:${id}`
async function readTrust(id: string): Promise<Trust | null> {
  const raw = await getBrowserSecret(account(), recordName(id))
  return raw ? JSON.parse(raw) : null
}
async function saveTrust(id: string, value: Trust) {
  await setBrowserSecret(account(), recordName(id), JSON.stringify(value))
  window.dispatchEvent(new Event('paperphone:identity-changed'))
}
export async function identityVerified(id: string, ik?: string, sign?: string): Promise<boolean> {
  const state = await readTrust(id)
  return !!(state && state.own === getKeys()?.ik_pub && state.ownSign === getKeys()?.sign_pub && state.ik === ik && (!sign || state.sign === sign) && state.received && state.acknowledged)
}

async function checkPeer(id: string, ik: string, sign: string) {
  const trust = await readTrust(id)
  if (trust && (trust.ik !== ik || trust.sign !== sign || trust.own !== getKeys()?.ik_pub || trust.ownSign !== getKeys()?.sign_pub)) {
    await saveTrust(id, { ...trust, acknowledged: false, received: undefined })
    throw new SecurityError('crypto.key_changed')
  }
}

export interface FederatedChannel {
  identity: FederatedIdentity
  path: string
}
const proofPrefix = 'pp-fed-proof-v1:'

export interface FederatedIdentity {
  remark?: string | null
  local: string
  peer: { id: string; username: string; ik_pub: string; kem_pub: string }
}

export async function pinFederatedIdentity(identity: FederatedIdentity) {
  const owner = account()
  const { local, peer } = identity
  if (!local.startsWith(owner + '@') || !peer.id.includes('@')) throw new SecurityError('crypto.context')
  const sodium = await initSodium()
  if (sodium.from_base64(peer.ik_pub).length !== 32 || sodium.from_base64(peer.kem_pub).length !== 32) {
    throw new SecurityError('crypto.identity_mismatch')
  }
  const name = `federated-peer-v1:${local}:${peer.id}`
  const keys = JSON.stringify([peer.ik_pub, peer.kem_pub])
  const stored = await getBrowserSecret(owner, name)
  if (owner !== account()) throw new SecurityError('crypto.account_changed')
  if (stored && stored !== keys) throw new SecurityError('crypto.key_changed')
  if (!stored) await setBrowserSecret(owner, name, keys)
}

export async function encryptSignedPair(to: string, ik: string, sign: string, body: string, type: string, options?: { groupDistribution?: boolean; groupActor?: string; groupRecipientOnly?: boolean; federation?: FederatedIdentity }) {
  const keys = getKeys()
  if (!keys) throw new SecurityError('crypto.local_keys')
  if (!options?.groupDistribution) await checkPeer(to, ik, sign)
  const federation = options?.federation
  if (federation && (federation.peer.id !== to || federation.peer.ik_pub !== ik || federation.peer.kem_pub !== sign || type !== 'text')) {
    throw new SecurityError('crypto.context')
  }
  if (federation) await pinFederatedIdentity(federation)
  const from = federation?.local ?? (options?.groupDistribution ? options.groupActor : undefined) ?? account()
  async function seal(target: string, copy: 'recipient' | 'self') {
    // kem_pub is historically the Ed25519 public key in this client, not an ML-KEM key.
    const encrypted = await encryptHybrid(target, null, body)
    const fields = [DOMAIN, from, to, type, copy, keys!.ik_pub, ik, keys!.sign_pub, encrypted.header, encrypted.ciphertext]
    const signature = await signMessage(new TextEncoder().encode(JSON.stringify(fields)), keys!.sign_priv)
    return { ciphertext: encrypted.ciphertext, header: PREFIX + JSON.stringify({ fields: fields.slice(0, 9), signature }) }
  }
  if (options?.groupDistribution && options.groupRecipientOnly) {
    const own = to === from
    const sealed = await seal(own ? keys.ik_pub : ik, own ? 'self' : 'recipient')
    return own ? { ciphertext: '', header: '', self_ciphertext: sealed.ciphertext, self_header: sealed.header }
      : { ciphertext: sealed.ciphertext, header: sealed.header, self_ciphertext: '', self_header: '' }
  }
  const recipient = await seal(ik, 'recipient')
  const self = await seal(keys.ik_pub, 'self')
  return { ciphertext: recipient.ciphertext, header: recipient.header, self_ciphertext: self.ciphertext, self_header: self.header }
}

let proofQueue: Promise<unknown> = Promise.resolve()
export async function decryptSignedMessage(msg: any, options?: { processIdentity?: boolean; groupDistribution?: boolean; federation?: FederatedIdentity; groupIdentity?: { actor: string; peer: PublishedIdentity } }): Promise<string> {
  const keys = getKeys()
  if (!keys) throw new SecurityError('crypto.local_keys')
  const federation = options?.federation
  if (federation) {
    const { local, peer } = federation
    if (msg.msg_type !== 'text' || !((msg.from === local && msg.to === peer.id) || (msg.to === local && msg.from === peer.id))) {
      throw new SecurityError('crypto.context')
    }
  }
  const groupIdentity = options?.groupDistribution ? options.groupIdentity : undefined
  const own = msg.from === (federation?.local ?? groupIdentity?.actor ?? account())
  const header = own ? msg.self_header : msg.header
  const ciphertext = own ? msg.self_ciphertext : msg.ciphertext
  const peerId = own ? msg.to : msg.from
  const groupDistribution = options?.groupDistribution
  if (!header?.startsWith(PREFIX)) {
    if (groupDistribution || federation) throw new SecurityError('crypto.unsigned')
    // Legacy history is readable but explicitly never proves identity.
    if (await readTrust(peerId)) throw new SecurityError('crypto.unsigned')
    return securityText('verify.unsigned_history', { text: await decryptHybrid(header, keys.ik_priv, null, ciphertext) })
  }
  const envelope = JSON.parse(header.slice(PREFIX.length))
  const f = envelope.fields
  if (!Array.isArray(f) || f.length !== 9 || f[0] !== DOMAIN || f[1] !== msg.from || f[2] !== msg.to || f[3] !== msg.msg_type || f[4] !== (own ? 'self' : 'recipient') || (own ? f[5] : f[6]) !== keys.ik_pub) throw new SecurityError('crypto.context')
  const sodium = await initSodium()
  if (!sodium.crypto_sign_verify_detached(sodium.from_base64(envelope.signature), new TextEncoder().encode(JSON.stringify([...f, ciphertext])), sodium.from_base64(f[7]))) throw new SecurityError('crypto.signature')
  const peer = federation?.peer ?? groupIdentity?.peer ?? await get(`/api/users/${peerId}`).catch(async error => {
    if (groupDistribution) throw error
    const pinned = await readTrust(peerId)
    if (!pinned) throw error
    return { ik_pub: pinned.ik, kem_pub: pinned.sign }
  })
  if (!groupDistribution) await checkPeer(peerId, peer.ik_pub, peer.kem_pub)
  const sender = own ? keys : { ik_pub: peer.ik_pub, sign_pub: peer.kem_pub }
  if (f[5] !== sender.ik_pub || f[7] !== sender.sign_pub || f[6] !== (own ? peer.ik_pub : keys.ik_pub)) throw new SecurityError('crypto.identity_mismatch')
  const text = await decryptHybrid(f[8], keys.ik_priv, null, ciphertext)
  if (msg.msg_type === 'identity_verification') {
    if (options?.processIdentity === false) return text
    if (own) return securityText('verify.sent')
    if (!isPresentationUnlocked()) return securityText('verify.message_locked')
    const task = proofQueue.then(() => receiveProof(peerId, peer, text))
    proofQueue = task.catch(() => {})
    await task
    return securityText('verify.checked')
  }
  return text
}

async function sendProof(id: string, peer: any, state: Trust, ack?: string, ackOnly = false, channel?: FederatedChannel) {
  const keys = getKeys()!
  const safety = await deriveSafetyNumber(keys.ik_pub, peer.ik_pub)
  const binding = JSON.stringify({ from: channel?.identity.local ?? account(), to: id, ik: keys.ik_pub, recipient: peer.ik_pub, sign: keys.sign_pub, safety, nonce: ackOnly ? null : state.nonce, ack: ack || null })
  const protectedText = JSON.stringify({ binding, encrypted: await encryptIdentityText(binding) })
  if (channel) {
    const pair = await encryptSignedPair(id, peer.ik_pub, peer.kem_pub, proofPrefix + protectedText, 'text', { federation: channel.identity })
    await post(channel.path + '/messages', { id: crypto.randomUUID(), ...pair })
    return
  }
  const pair = await encryptSignedPair(id, peer.ik_pub, peer.kem_pub, protectedText, 'identity_verification')
  if (!sendWs({ type: 'message', to: id, msg_type: 'identity_verification', client_msg_id: crypto.randomUUID(), ...pair })) throw new SecurityError('crypto.disconnected')
}
export async function startIdentityVerification(id: string, channel?: FederatedChannel) {
  if (!getPresentationSettings().enabled || !isPresentationUnlocked()) throw new Error(securityText('crypto.setup_password') + '\n' + securityText('verify.notice'))
  if (channel) {
    if (channel.identity.peer.id !== id) throw new SecurityError('crypto.context')
    await pinFederatedIdentity(channel.identity)
  }
  const peer = channel ? channel.identity.peer : await get(`/api/users/${id}`)
  if (!peer?.ik_pub || !peer.kem_pub) throw new SecurityError('crypto.peer_keys')
  const previous = channel ? await readTrust(id) : undefined
  const state: Trust = { answered: previous?.answered, ik: peer.ik_pub, sign: peer.kem_pub, own: getKeys()!.ik_pub, ownSign: getKeys()!.sign_pub, nonce: crypto.randomUUID() }
  // Explicit initiation is the only action that can replace an old pin.
  await saveTrust(id, state)
  await sendProof(id, peer, state, state.received, false, channel)
}
async function receiveProof(id: string, peer: any, text: string, channel?: FederatedChannel) {
  let proof: any
  try {
    const envelope = JSON.parse(text)
    if (await decryptIdentityText(envelope.binding, envelope.encrypted) !== 'paperphone.app') throw new SecurityError('crypto.invalid_proof')
    proof = JSON.parse(envelope.binding)
  } catch { throw new SecurityError('crypto.password_mismatch') }
  const keys = getKeys()!
  if (proof.from !== id || proof.to !== (channel?.identity.local ?? account()) || proof.ik !== peer.ik_pub || proof.recipient !== keys.ik_pub || proof.sign !== peer.kem_pub || proof.safety !== await deriveSafetyNumber(keys.ik_pub, peer.ik_pub) || (proof.nonce !== null && (typeof proof.nonce !== 'string' || proof.nonce.length !== 36))) throw new SecurityError('crypto.proof_mismatch')
  let state = await readTrust(id)
  const previous = JSON.stringify(state)
  if (!state) state = { ik: peer.ik_pub, sign: peer.kem_pub, own: keys.ik_pub, ownSign: keys.sign_pub, nonce: crypto.randomUUID() }
  // Reopening a federated conversation decrypts the recent history again.
  // Old challenges must not replace the latest receipt or trigger another send.
  if (channel && proof.nonce && state.answered?.includes(proof.nonce)) return
  if (proof.ack === state.nonce) state.acknowledged = true
  const needsReply = proof.nonce && state.received !== proof.nonce
  if (proof.nonce) state.received = proof.nonce
  if (channel && needsReply) {
    await sendProof(id, peer, state, proof.nonce, proof.ack === state.nonce, channel)
    state.answered = [...(state.answered ?? []), proof.nonce].slice(-100)
  }
  if (JSON.stringify(state) !== previous) await saveTrust(id, state)
  if (!channel && needsReply) await sendProof(id, peer, state, proof.nonce, proof.ack === state.nonce)
}

// Only call after the signed envelope and both federated addresses have been verified.
export async function handleFederatedProof(channel: FederatedChannel, from: string, text: string) {
  if (!text.startsWith(proofPrefix)) return
  const { peer, local } = channel.identity
  if (from === local) return securityText('verify.sent')
  if (from !== peer.id) throw new SecurityError('crypto.context')
  if (!isPresentationUnlocked()) return securityText('verify.message_locked')
  const task = proofQueue.then(async () => {
    await pinFederatedIdentity(channel.identity)
    await receiveProof(peer.id, peer, text.slice(proofPrefix.length), channel)
  })
  proofQueue = task.catch(() => {})
  await task
  return securityText('verify.checked')
}

export type IdentityStatus = 'verified' | 'unverified' | 'pending' | 'locked' | 'changed'
export interface PublishedIdentity { id: string; ik_pub?: string; kem_pub?: string }

/** Refreshing may revoke trust, but may never replace an established pin. */
export async function refreshIdentityTrust(peer: PublishedIdentity): Promise<IdentityStatus> {
  const owner = account()
  const keys = getKeys()
  if (!keys || !peer.ik_pub || !peer.kem_pub) return 'unverified'
  if (peer.id === owner) return peer.ik_pub === keys.ik_pub && peer.kem_pub === keys.sign_pub ? 'verified' : 'changed'
  const pin = await readTrust(peer.id)
  if (account() !== owner) throw new SecurityError('crypto.account_changed')
  if (pin && (pin.ik !== peer.ik_pub || pin.sign !== peer.kem_pub || pin.own !== keys.ik_pub || pin.ownSign !== keys.sign_pub)) {
    if (pin.acknowledged || pin.received) await saveTrust(peer.id, { ...pin, acknowledged: false, received: undefined })
    return 'changed'
  }
  if (await identityVerified(peer.id, peer.ik_pub, peer.kem_pub)) return 'verified'
  if (!getPresentationSettings().enabled || !isPresentationUnlocked()) return 'locked'
  return pin ? 'pending' : 'unverified'
}

const refreshJobs = new Map<string, Promise<IdentityStatus>>()
const lastAutomaticProof = new Map<string, number>()
/** Profile entry recovers signed receipts already in history, then resumes the
 * existing challenge. Reopening never resets a verified or pending challenge. */
export function refreshContactVerification(peer: PublishedIdentity, channel?: FederatedChannel): Promise<IdentityStatus> {
  const owner = account()
  const jobId = `${owner}:${peer.id}`
  const existing = refreshJobs.get(jobId)
  if (existing) return existing
  const job = (async (): Promise<IdentityStatus> => {
    if (channel) await pinFederatedIdentity(channel.identity)
    let status = await refreshIdentityTrust(peer)
    if (status === 'changed' || status === 'locked' || (status === 'verified' && !isPresentationUnlocked())) return status
    const messages = await get(channel ? channel.path + '/messages' : `/api/messages/private/${peer.id}?limit=500`)
    if (account() !== owner) throw new SecurityError('crypto.account_changed')
    if (!Array.isArray(messages)) throw new SecurityError('crypto.invalid_history')
    for (const message of [...messages].reverse()) {
      if (message.from !== peer.id || message.to !== (channel?.identity.local ?? owner) || message.msg_type !== (channel ? 'text' : 'identity_verification')) continue
      try {
        const wire = await decryptSignedMessage(message, { processIdentity: false, federation: channel?.identity })
        if (channel && !wire.startsWith(proofPrefix)) continue
        const text = channel ? wire.slice(proofPrefix.length) : wire
        const binding = JSON.parse(JSON.parse(text).binding)
        const pin = await readTrust(peer.id)
        if (account() !== owner) throw new SecurityError('crypto.account_changed')
        // Replay only a receipt for this challenge, or the newest peer proof
        // still needed locally. Old challenges must not trigger a reply storm.
        if (pin && binding.ack !== pin.nonce && (!binding.nonce || binding.nonce === pin.received)) continue
        const task = proofQueue.then(() => receiveProof(peer.id, peer, text, channel))
        proofQueue = task.catch(() => {})
        await task
        if (binding.nonce && pin?.received !== binding.nonce) lastAutomaticProof.set(jobId, Date.now())
        status = await refreshIdentityTrust(peer)
        if (status === 'changed' || status === 'verified' || status === 'locked') return status
        if (binding.nonce) break
      } catch { /* Invalid proofs never establish trust. */ }
      if (account() !== owner) throw new SecurityError('crypto.account_changed')
    }
    status = await refreshIdentityTrust(peer)
    if (status === 'changed' || status === 'verified' || status === 'locked') return status
    // Focus/visibility and unlock events can arrive together. Coalesce them and
    // resend the same challenge at most once per 30 seconds.
    if (Date.now() - (lastAutomaticProof.get(jobId) || 0) < 30_000) return status
    let state = await readTrust(peer.id)
    if (account() !== owner) throw new SecurityError('crypto.account_changed')
    if (!state) {
      const keys = getKeys()!
      state = { ik: peer.ik_pub!, sign: peer.kem_pub!, own: keys.ik_pub, ownSign: keys.sign_pub, nonce: crypto.randomUUID() }
      await saveTrust(peer.id, state)
    }
    await sendProof(peer.id, peer, state, state.received, false, channel)
    lastAutomaticProof.set(jobId, Date.now())
    return refreshIdentityTrust(peer)
  })().finally(() => { refreshJobs.delete(jobId) })
  refreshJobs.set(jobId, job)
  return job
}

export const IDENTITY_STATUS_KEYS: Record<IdentityStatus | 'refreshing' | 'error', string> = {
  refreshing: 'verify.refreshing',
  verified: 'verify.verified',
  unverified: 'verify.unverified',
  pending: 'verify.pending',
  locked: 'verify.locked',
  changed: 'verify.changed',
  error: 'verify.error',
}
