// Run with node tests/federatedChat.test.cjs and CHROME_BIN set to a Chrome executable.
const { build } = require('esbuild')
const { execFile } = require('node:child_process')
const fs = require('node:fs')
const path = require('node:path')
const os = require('node:os')
const assert = require('node:assert/strict')

async function run() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'fed-chat-'))
  try {
    await build({
      stdin: { resolveDir: path.resolve(__dirname, '..'), loader: 'tsx', contents: `
        import { createRoot } from 'react-dom/client'
        import { HashRouter, Routes, Route } from 'react-router-dom'
        import Chats from './src/pages/Chats'
        import Contacts from './src/pages/Contacts'
        import UserProfile from './src/pages/UserProfile'
        import FederatedChat from './src/pages/FederatedChat'
        import TabBar from './src/components/TabBar'
        import { encryptGroupAttachment } from './src/crypto/groupAttachments'
        import { encodeContent, decodeContent } from './src/utils/federatedChat'
        import './src/index.css'
        const wait = () => new Promise(resolve => setTimeout(resolve, 180))
        const root = createRoot(document.getElementById('root'))
        const sent = []
        window.sendBody = async body => sent.push(decodeContent(body, 'alice@home.example'))
        async function test() {
          const pixel = Uint8Array.from(atob('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII='), c => c.charCodeAt(0))
          const photo = await encryptGroupAttachment(new File([pixel], 'photo.png', { type: 'image/png' }))
          const value = photo.describe('https://peer.example/api/files/temporary/00000000-0000-4000-8000-000000000001.bin')
          window.fetch = async () => new Response(photo.file)
          window.getData = async url => {
            if (url === '/api/federated-contacts') return ['accepted','pending'].map(status => ({
              id: status, username: 'saya', domain: 'peer.example', status,
            }))
            if (url.endsWith('/profile')) return { nickname: 'Saya', is_online: true }
            if (url.endsWith('/identity')) return { local: 'test@home.example', peer: { id: 's@peer.example', username: 'saya', ik_pub:'ik', kem_pub:'sign' } }
            if (url.endsWith('/messages')) return [{id:'first', from:'s@peer.example', ts:Date.now(), seq:1, msg_type:'text', ciphertext:'hello'},
              {id:'img', from:'s@peer.example', ts:Date.now(), seq:2, msg_type:'text', ciphertext:encodeContent({kind:'image',value})}]
            if (url.endsWith('/packs')) return { packs: [{ name: 'pack', label: 'Pack' }] }
            if (url.endsWith('/pack/pack')) return { stickers: [{ file_id: 'foo', type: 'static' }] }
            return []
          }
          const click = async selector => {
            for (let i = 0; i < 20 && !document.querySelector(selector); i++) await wait()
            const element = document.querySelector(selector)
            if (!element) throw Error('Missing ' + selector)
            element.click()
            await wait()
          }
          root.render(<HashRouter><Routes>
            <Route path="/" element={<Chats />} />
            <Route path="/contacts" element={<Contacts />} />
            <Route path="/user/federated/:domain/:requestId" element={<UserProfile />} />
            <Route path="/federated-chat/:domain/:requestId" element={<FederatedChat />} />
          </Routes><TabBar /></HashRouter>)
          await wait()
          if (document.querySelectorAll('.list-item').length !== 1 || !document.body.innerText.includes('saya@peer.example')) throw Error('contacts')
          for (const selector of ['.page-header h1', '.list-item .name', '.list-item .preview']) {
            if (getComputedStyle(document.querySelector(selector)).userSelect !== 'none') throw Error(selector)
          }
          if (getComputedStyle(document.querySelector('#chat-search')).userSelect !== 'text') throw Error('search selection')
          await click('.list-item')
          if (getComputedStyle(document.querySelector('textarea')).userSelect !== 'text') throw Error('draft selection')
          if (location.hash !== '#/federated-chat/peer.example/accepted') throw Error('route')
          if (document.querySelector('#main-tabbar, [aria-label="call.voice"], [aria-label="call.video"]')) throw Error('extra chrome')
          if (!document.querySelector('.msg-row .msg-bubble') || !document.querySelector('[title="chat.batch_download"]')) throw Error('shared layout')
          await click('#chat-page .page-header h1')
          if (!document.querySelector('#user-profile-page') || document.querySelector('#main-tabbar, .lucide-phone')) throw Error('profile layout')
          for (const item of ['Saya', 'saya@peer.example', 'contacts.online', 'contacts.remote_moments', 'verify.send', 'safety.title']) {
            if (!document.body.textContent.includes(item)) throw Error('profile missing ' + item)
          }
          await click('.settings-item')
          const remark = document.querySelector('input[maxlength="128"]')
          Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(remark, 'Alias')
          remark.dispatchEvent(new Event('input', {bubbles:true}))
          await wait()
          await click('.btn-sm.btn-primary')
          if (window.savedRemark !== 'Alias' || !document.querySelector('h1').innerText.includes('Alias')) throw Error('private alias')
          await click('.btn-primary.btn-full')
          if (location.hash !== '#/federated-chat/peer.example/accepted') throw Error('chat return')
          await click('img.msg-image')
          if (!document.querySelector('.lucide-zoom-in')) throw Error('image viewer')
          await click('button:has(.lucide-x)')
          await click('[title="chat.settings"]')
          if (!document.querySelector('details') || !document.querySelector('.settings-item')) throw Error('settings')
          await click('.back-btn')
          await click('[aria-label=Emoji]')
          const smile = [...document.querySelectorAll('button')].find(b => b.textContent === '😀')
          smile.click()
          await wait()
          await click('[aria-label="common.send"]')
          await click('[aria-label=Emoji]')
          const stickers = [...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'chat.stickers')
          stickers.click()
          await wait()
          await click('[title="chat.stickers"]')
          for (const accept of ['image/*', 'video/*', '*/*']) {
            await click('[aria-label="chat.attach_more"]')
            const input = accept === '*/*' ? document.querySelector('input[type=file]:not([accept])') : document.querySelector('input[accept="' + accept + '"]')
            const files = new DataTransfer()
            files.items.add(new File(['secret'], 'test.txt'))
            input.files = files.files
            input.dispatchEvent(new Event('change', { bubbles: true }))
            await wait()
          }
          await click('[aria-label="chat.attach_voice"]')
          await wait()
          await click('[aria-label="common.cancel"]')
          await click('[aria-label="chat.attach_voice"]')
          await wait()
          await click('[aria-label="common.send"]')
          await wait()
          if (sent.map(item => item.kind).join() !== 'text,sticker,image,video,file,voice' || sent[0].text !== '😀') throw Error(JSON.stringify(sent.map(x => x.kind)) + document.body.innerText)
          location.hash = '#/contacts'
          await wait()
          await click('button.list-content')
          if (location.hash !== '#/user/federated/peer.example/accepted' || !document.querySelector('#user-profile-page')) throw Error('contact profile')
          await click('.back-btn')
          if (location.hash !== '#/contacts') throw Error('contact return')
          return 'PASS'
        }
        test().catch(e => e.stack + document.body.innerText.slice(0,200)).then(report)
      ` },
      bundle: true, jsx: 'automatic', outfile: path.join(dir, 'app.js'),
      define: { 'import.meta.env.VITE_API_URL': '""', 'process.env.NODE_ENV': '"production"' },
      plugins: [{ name: 'fixtures', setup(b) {
        b.onResolve({ filter: /\/(http|api\/http|store|hooks\/useI18n|api\/socket|components\/IdentityBadge|utils\/stickerCache|contexts\/(Group)?CallContext|crypto\/(keystore|ratchet|authenticatedMessaging|presentationCrypto|signedGroups|safetyNumber)|api\/groupHistory)$/ }, args => ({ path: args.path, namespace: 'fixture' }))
        b.onLoad({ filter: /.*/, namespace: 'fixture' }, () => ({ contents: `
          export const get = url => window.getData(url), normalizeFileUrl = url => url
          export default () => null
          export const IdentityPrompt = () => null, useCallContext = () => ({}), useGroupCallContext = useCallContext
          export const pinFederatedIdentity = async () => {}, getKeys = () => ({}), deriveSafetyNumber = async () => '123456'
          export const encryptSignedPair = async (id,ik,kem,body) => ({body}), decryptSignedMessage = async msg => msg.ciphertext
          export const protectPresentationText = text => text, unprotectPresentationText = text => text
          export const inspectHybridProtocol = () => null, sendWs = () => {throw Error('local transport')}
          export const post = async (url, data) => { if (url.endsWith('/messages')) await window.sendBody(data.body) }
          export const refreshFriendIdentityKeys = () => {}, IDENTITY_STATUS_KEYS = {}, del = get
          export const startIdentityVerification = get, refreshContactVerification = async () => 'locked', refreshIdentityTrust = get
          export const federatedSafetyNumber = async () => '123456', handleFederatedProof = async () => undefined
          export const put=async (url, data) => {
            if (url !== '/api/federated-contacts/peer.example/accepted/profile') throw Error('wrong route')
            window.savedRemark = data.remark
          }, downloadFileFromServer=get, getGroupHistory=get, getNewGroupMessages=get
          export const encryptGroupMessage=get, decryptGroupMessage=get, fetchGroupKeys=get, MissingGroupKey=Error
          export const cacheSticker = async () => {}
          export const onWs = () => () => {}, cacheStickerPack = async () => {}, cachedStickerObjectUrl = async () => ''
          export const uploadFileWithProgress = async file => {
            if (file.name !== 'encrypted.bin' || file.size <= 16) throw Error('unencrypted')
            return {url:'/api/files/temporary/00000000-0000-4000-8000-000000000001.bin'}
          }
          const state = { user: { id: 'test' }, friends: [], blockedUsers: [], setFriends() {}, setGroups() {}, groups: [], messages: {}, unread: {}, clearUnread() {}, setMessages() {} }
          export const useStore = select => select(state), useI18n = () => ({ t: k => k })
          useStore.getState = () => state
        ` }))
      } }],
    })
    const file = path.join(dir, 'index.html')
    fs.writeFileSync(file, '<!doctype html><title>pending</title><link rel="stylesheet" href="app.css"><div id="root"></div><script>function report(value){navigator.sendBeacon("/result",value)} window.onerror = report</script><script src="app.js"></script>')
    const chrome = process.env.CHROME_BIN || '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
    const server = require('node:http').createServer()
    let browser, timer
    try {
      await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
      const result = await new Promise((resolve, reject) => {
        server.on('request', (req, res) => {
          if (req.url === '/result') {
            let body = ''
            req.on('data', chunk => body += chunk)
            req.on('end', () => { res.end(); resolve(body) })
          } else if (['/', '/app.js', '/app.css'].includes(req.url)) {
            res.setHeader('Content-Type', req.url === '/' ? 'text/html' : req.url.endsWith('js') ? 'text/javascript' : 'text/css')
            res.end(fs.readFileSync(req.url === '/' ? file : path.join(dir, req.url)))
          } else res.writeHead(404).end()
        })
        timer = setTimeout(() => reject(Error('Browser test timed out')), 20000)
        browser = execFile(chrome, [
          '--headless', '--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream', '--disable-background-networking', '--no-first-run', '--user-data-dir=' + path.join(dir, 'profile'),
          '--window-size=420,800', 'http://127.0.0.1:' + server.address().port,
        ], error => { if (error) reject(error) })
      })
      assert.equal(result, 'PASS')
    } finally {
      clearTimeout(timer)
      server.close()
      if (browser?.kill()) await new Promise(resolve => browser.once('exit', resolve))
    }
    console.log('PASS: profile entry, alias, chat return, federated chat list, emoji, sticker, encrypted media, recording and cancellation')
  } finally {
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 3 })
  }
}
run().catch(error => { console.error(error); process.exitCode = 1 })
