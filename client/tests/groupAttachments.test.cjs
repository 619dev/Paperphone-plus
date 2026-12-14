const { build } = require('esbuild')
const assert = require('node:assert/strict')
const { webcrypto } = require('node:crypto')
const path = require('node:path')

async function run() {
  global.crypto = webcrypto
  global.location = new URL('https://home.example.org')
  const result = await build({
    stdin: {
      contents: "export * from './src/crypto/groupAttachments'; export * from './src/utils/federatedChat'",
      resolveDir: path.resolve(__dirname, '..'),
    },
    bundle: true, platform: 'node', format: 'cjs', write: false,
    plugins: [{ name: 'media-url', setup(build) {
      build.onResolve({ filter: /api\/http$/ }, () => ({ path: 'http', namespace: 'mock' }))
      build.onLoad({ filter: /.*/, namespace: 'mock' }, () => ({
        contents: 'export const normalizeFileUrl = value => value',
      }))
    } }],
  })
  const module = { exports: {} }
  new Function('module', 'exports', result.outputFiles[0].text)(module, module.exports)
  const api = module.exports
  const source = new File(['private attachment'], 'picture.png', { type: 'image/png' })
  const encrypted = await api.encryptGroupAttachment(source)
  const ciphertext = await encrypted.file.arrayBuffer()
  assert.equal(ciphertext.byteLength, source.size + 16)
  assert.notEqual(Buffer.from(ciphertext).subarray(0, source.size).toString(), 'private attachment')
  const target = 'https://peer.example.org/api/files/temporary/00000000-0000-4000-8000-000000000001.bin'
  const sender = 'alice@peer.example.org'
  assert.equal(api.federatedPath('peer.example.org', 'req'), '/federated-chat/peer.example.org/req')
  for (const content of [
    { kind: 'text', text: 'hello 😀' },
    { kind: 'text', text: 'pp-fed-v1:literal' },
    { kind: 'sticker', type: 'animated', fileId: 'abc_123-4' },
    ...['image', 'voice', 'video', 'file'].map(kind => ({ kind, value: encrypted.describe(target) })),
  ]) {
    const body = api.encodeContent(content)
    assert.deepEqual(api.decodeContent(body, sender), content)
    if (content.value) assert.throws(() => api.decodeContent(body, 'alice@wrong.example.org'))
  }
  assert.throws(() => api.decodeContent(api.encodeContent({ kind: 'sticker', fileId: '../bad', type: 'static' }), sender))
  const reply = { id: 'reply-id', senderId: sender, senderName: 'alice', msgType: 'text', preview: 'hello' }
  const packed = api.packFederatedMessage(encrypted.describe(target), 'image', reply)
  const decoded = api.unpackFederatedMessage(packed, sender)
  assert.equal(decoded.msg_type, 'image')
  assert.deepEqual(JSON.parse(decoded.decrypted).reply, reply)
  assert.equal(JSON.parse(decoded.decrypted).body, encrypted.describe(target))
  assert.throws(() => api.unpackFederatedMessage(packed, 'alice@wrong.example.org'))
  const descriptor = api.readGroupAttachment(encrypted.describe(target))
  global.fetch = async (url, options) => {
    assert.equal(url.href, target)
    assert.equal(options.credentials, 'omit')
    assert.equal(options.redirect, 'error')
    return new Response(ciphertext)
  }
  const opened = await api.openGroupAttachment(descriptor)
  assert.equal(await opened.text(), 'private attachment')
  assert.equal(opened.type, 'image/png')
  const modified = new Uint8Array(ciphertext.slice(0))
  modified[0] ^= 1
  global.fetch = async () => new Response(modified)
  await assert.rejects(api.openGroupAttachment(descriptor))
  await assert.rejects(api.openGroupAttachment({ ...descriptor, url: target.replace('https:', 'http:') }))
  console.log('PASS: encrypted group upload, HTTPS attachment fetch, byte limits and tamper rejection')
}
run().catch(error => { console.error(error); process.exitCode = 1 })
