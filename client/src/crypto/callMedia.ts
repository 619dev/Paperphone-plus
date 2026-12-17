import {
  BaseKeyProvider, Room, RoomEvent, isE2EESupported,
  type RemoteParticipant, type RemoteTrackPublication,
} from 'livekit-client'
import MediaWorker from 'livekit-client/e2ee-worker?worker'
import { get, post } from '../api/http'
import { securityText } from '../i18n/security'
import { decryptSignedMessage, encryptSignedPair } from './authenticatedMessaging'
import { getKeys } from './keystore'
import { initSodium } from './ratchet'

const topic = 'paperphone-media-key-v1'
const failure = () => new Error(securityText('call.crypto_failed'))
type Token = { media_e2ee: number; room: string; peers: string[]; token: string; url: string; is_host: boolean }
type Keys = { ik_pub: string; kem_pub: string }

class SenderKeys extends BaseKeyProvider {
  constructor() {
    super({ sharedKey: false, ratchetWindowSize: 0, keyringSize: 256 })
  }
  async install(id: string, epoch: number, bytes: Uint8Array<ArrayBuffer>) {
    if (bytes.length !== 32) throw failure()
    const key = await crypto.subtle.importKey('raw', bytes, 'HKDF', false, ['deriveBits', 'deriveKey'])
    this.onSetEncryptionKey(key, id, epoch % 256)
  }
}

export async function secureCall(request: { call_id: string } & ({ peer_id: string } | { group_id: string }),
  onFailure: (room: Room, error: Error) => void, onPeerReady?: (room: Room) => void) {
  if (!isE2EESupported() || !globalThis.Worker || !crypto.subtle) throw new Error(securityText('call.crypto_unsupported'))
  const me = JSON.parse(localStorage.getItem('user') || 'null')?.id
  if (!me || !getKeys()) throw failure()
  const direct = 'peer_id' in request
  const auth = await post<Token>(direct ? '/api/calls/direct-token' : '/api/calls/meeting-token',
    { ...request, media_e2ee: 1 }).catch(() => { throw failure() })
  const url = new URL(auth.url)
  if (auth.media_e2ee !== 1 || !Array.isArray(auth.peers) || !auth.room ||
      !(url.protocol === 'wss:' || (url.protocol === 'ws:' && ['localhost','127.0.0.1','[::1]'].includes(url.hostname)))) throw failure()

  const sodium = await initSodium()
  const provider = new SenderKeys()
  let epoch = 0
  const fresh = () => crypto.getRandomValues(new Uint8Array(32))
  await provider.install(me, epoch, fresh())
  const worker = new MediaWorker()
  // SDK 2.x media-only mode: reliable data must carry the individually sealed
  // bootstrap packets before peers have any shared media keys.
  const room = new Room({ adaptiveStream: true, dynacast: true, disconnectOnPageLeave: true,
    e2ee: { keyProvider: provider, worker } })
  const local = room.localParticipant
  const ready = new Set<string>()
  const received = new Map<string, number>()
  const pending = new Map<string, ReturnType<typeof setTimeout>>()
  const keys = new Map<string, Promise<Keys>>()
  let active = false
  let closed = false
  function fail() {
    if (closed) return
    closed = true
    pending.forEach(timer => clearTimeout(timer))
    onFailure(room, failure())
    worker.terminate()
  }
  function clearWait(sid: string) {
    clearTimeout(pending.get(sid))
    pending.delete(sid)
  }
  function waitForKey(sid: string) {
    if (!pending.has(sid)) pending.set(sid, setTimeout(fail, 15000))
  }
  function authorize(p: RemoteParticipant) {
    if (!p.sid || p.identity === me || !auth.peers.includes(p.identity) ||
        (direct && p.identity !== request.peer_id)) throw failure()
  }
  function subscribe(pub: RemoteTrackPublication, p: RemoteParticipant) {
    if (closed) return
    if (!pub.isEncrypted) return fail()
    if (active && ready.has(p.sid) && !pub.isSubscribed) pub.setSubscribed(true)
  }
  let installs = Promise.resolve()
  async function rotate() {
    if (!active || closed) return
    const current = ++epoch
    const bytes = fresh()
    const peers = [...room.remoteParticipants.values()]
    for (const p of peers) {
      authorize(p)
      if (!received.has(p.sid)) waitForKey(p.sid)
      p.trackPublications.forEach(pub => subscribe(pub, p))
    }
    // Stop using the old sender key before doing any network I/O.
    installs = installs.then(() => provider.install(me, current, bytes))
    await installs
    if (current !== epoch || closed) return
    await Promise.all(peers.map(async p => {
      if (!keys.has(p.identity)) keys.set(p.identity, get<Keys>('/api/users/' + encodeURIComponent(p.identity)))
      const peer = await keys.get(p.identity)!
      if (!peer.ik_pub || !peer.kem_pub) throw failure()
      const body = JSON.stringify([auth.room, local.sid, p.sid, current, sodium.to_base64(bytes)])
      const { header, ciphertext } = await encryptSignedPair(p.identity, peer.ik_pub, peer.kem_pub, body, topic)
      if (closed || current !== epoch || room.remoteParticipants.get(p.identity)?.sid !== p.sid) return
      await local.publishData(new TextEncoder().encode(JSON.stringify({ header, ciphertext })),
        { reliable: true, topic, destinationIdentities: [p.identity] })
    }))
  }
  async function receive(payload: Uint8Array, p: RemoteParticipant) {
    authorize(p)
    const { header, ciphertext } = JSON.parse(new TextDecoder().decode(payload))
    if (!header?.startsWith('pps1.')) throw failure()
    const body = await decryptSignedMessage({ from: p.identity, to: me, msg_type: topic, header, ciphertext })
    const [name, sender, recipient, next, encoded] = JSON.parse(body)
    if (name !== auth.room || sender !== p.sid || recipient !== local.sid || !Number.isSafeInteger(next) || next < 1) throw failure()
    if (closed || room.remoteParticipants.get(p.identity)?.sid !== sender || next <= (received.get(sender) ?? 0)) return
    received.set(sender, next)
    await provider.install(p.identity, next, sodium.from_base64(encoded))
    if (closed || room.remoteParticipants.get(p.identity)?.sid !== sender || received.get(sender) !== next) return
    ready.add(sender)
    if (active) onPeerReady?.(room)
    clearWait(sender)
    p.trackPublications.forEach(pub => subscribe(pub, p))
  }
  const rekey = () => { void rotate().catch(fail) }
  worker.addEventListener('error', fail)
  room.on(RoomEvent.Disconnected, () => {
    closed = true
    pending.forEach(timer => clearTimeout(timer))
    keys.clear()
    worker.terminate()
  })
  room.on(RoomEvent.ParticipantConnected, rekey)
  room.on(RoomEvent.ParticipantDisconnected, p => {
    clearWait(p.sid)
    ready.delete(p.sid)
    received.delete(p.sid)
    keys.delete(p.identity)
    rekey()
  })
  room.on(RoomEvent.Reconnected, () => {
    rekey()
    if (ready.size && !closed) onPeerReady?.(room)
  })
  room.on(RoomEvent.DataReceived, (payload, p, _, channel) => {
    if (!closed && p && channel === topic) void receive(payload, p).catch(fail)
  })
  room.on(RoomEvent.TrackPublished, subscribe)
  room.on(RoomEvent.LocalTrackPublished, pub => { if (!pub.isEncrypted) fail() })
  room.on(RoomEvent.ParticipantEncryptionStatusChanged, (enabled, p) => {
    if (!enabled && (!p || p === local || p.trackPublications.size)) fail()
  })
  room.on(RoomEvent.EncryptionError, (error, p) => {
    // A rotated key can arrive after the first frames. The SDK drops these frames.
    const missing = /^MissingKey: missing key at index (\d+) /.exec(error?.message)
    if (!p || p === local || !missing) return fail()
    const latest = received.get(p.sid)
    // Ignore late frames from a skipped epoch after a burst of joins/leaves.
    const distance = (Number(missing[1]) - (latest ?? 0) + 256) % 256
    if (latest === undefined || (distance > 0 && distance < 128)) waitForKey(p.sid)
  })
  async function connect() {
    await room.setE2EEEnabled(true)
    await room.connect(auth.url, auth.token, { autoSubscribe: false })
    if (!room.isE2EEEnabled) {
      await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(() => reject(failure()), 5000)
        room.on(RoomEvent.ParticipantEncryptionStatusChanged, (enabled, p) => {
          if (enabled && p === local) { clearTimeout(timer); resolve() }
        })
      })
    }
    if (closed || !room.isE2EEEnabled || !local.isE2EEEnabled || local.identity !== me || room.name !== auth.room) throw failure()
    active = true
    await rotate().catch(() => { throw failure() })
    if (ready.size && !closed) onPeerReady?.(room)
    if (closed || !room.isE2EEEnabled || !local.isE2EEEnabled) throw failure()
  }
  return { room, auth, connect }
}
