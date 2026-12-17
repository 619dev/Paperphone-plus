// Exercise the installed SDK's real frame transforms with synthetic encoded frames.
const assert = require('node:assert/strict')
const { BaseKeyProvider } = require('livekit-client')
const { pathToFileURL } = require('node:url')
const errors = []
global.self = global
global.onmessage = null
global.postMessage = message => {
  if (message.kind === 'error') errors.push(message.data.error.message)
}
const send = (kind, data) => global.onmessage({ data: { kind, data } })
let seq = 0
function transform(kind, bytes, video) {
  const frame = { data: bytes.slice().buffer, timestamp: 1000 + seq,
    getMetadata: () => ({ synchronizationSource: 42 }) }
  if (video) frame.type = 'key'
  return new Promise((resolve, reject) => {
    let output
    const readableStream = new ReadableStream({ start(c) { c.enqueue(frame); c.close() } })
    const writableStream = new WritableStream({
      write(f) { output = new Uint8Array(f.data) },
      close() { resolve(output) }, abort: reject,
    })
    send(kind, { participantIdentity: 'a', trackId: 'test' + ++seq, encrypted: true,
      codec: video ? 'vp8' : undefined, readableStream, writableStream })
  })
}
async function run() {
  await import(pathToFileURL(require.resolve('livekit-client/e2ee-worker')))
  const keyProviderOptions = new BaseKeyProvider({ sharedKey: false, keyringSize: 256, ratchetWindowSize: 0 }).getOptions()
  send('init', { keyProviderOptions, loglevel: 4 })
  send('enable', { enabled: true, local: true, participantIdentity: 'a' })
  async function rotate(keyIndex) {
    const key = await crypto.subtle.importKey('raw', crypto.getRandomValues(new Uint8Array(32)), 'HKDF', false, ['deriveBits','deriveKey'])
    send('setKey', { key, participantIdentity: 'a', keyIndex, updateCurrentKeyIndex: true })
  }
  const plain = crypto.getRandomValues(new Uint8Array(128))
  for (const video of [false, true]) {
    await rotate(video ? 2 : 1)
    const encrypted = await transform('encode', plain, video)
    assert.ok(encrypted?.length > plain.length, errors.join(', '))
    assert.notDeepEqual(encrypted.slice(-64), plain.slice(-64))
    assert.deepEqual(await transform('decode', encrypted, video), plain)
    encrypted[30] ^= 1
    assert.equal(await transform('decode', encrypted, video), undefined)
  }
  console.log('PASS: LiveKit audio/video frame encryption, rotation, decryption and tamper rejection')
}
const timeout = setTimeout(() => { throw Error('Worker timed out: ' + errors.join(', ')) }, 5000)
run().finally(() => clearTimeout(timeout))
