// Run with node tests/timeline.test.cjs and CHROME_BIN set to a Chrome executable.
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
        import FederatedComposer from './src/components/FederatedComposer'
        import { decodeContent } from './src/utils/federatedChat'
        import './src/index.css'
        const wait = () => new Promise(resolve => setTimeout(resolve, 180))
        const root = createRoot(document.getElementById('root'))
        const sent = []
        const send = async body => sent.push(decodeContent(body, 'alice@home.example'))
        async function test() {
          window.getData = async url => {
            if (url === '/api/federated-contacts') return ['accepted','pending'].map(status => ({
              id: status, username: 'saya', domain: 'peer.example', status,
            }))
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
            <Route path="/federated-chat/:domain/:id" element={<FederatedComposer disabled={false} send={send} home="home.example" />} />
          </Routes></HashRouter>)
          await wait()
          if (document.querySelectorAll('.list-item').length !== 1 || !document.body.innerText.includes('saya@peer.example')) throw Error('contacts')
          for (const selector of ['.page-header h1', '.list-item .name', '.list-item .preview']) {
            if (getComputedStyle(document.querySelector(selector)).userSelect !== 'none') throw Error(selector)
          }
          if (getComputedStyle(document.querySelector('#chat-search')).userSelect !== 'text') throw Error('search selection')
          await click('.list-item')
          if (getComputedStyle(document.querySelector('textarea')).userSelect !== 'text') throw Error('draft selection')
          if (location.hash !== '#/federated-chat/peer.example/accepted') throw Error('route')
          await click('[aria-label=Emoji]')
          const smile = [...document.querySelectorAll('button')].find(b => b.textContent === '😀')
          smile.click()
          await wait()
          await click('.send-btn')
          await click('[aria-label=Emoji]')
          const stickers = [...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'chat.stickers')
          stickers.click()
          await wait()
          await click('[title="chat.stickers"]')
          for (const accept of ['image/*', 'video/*', '*/*']) {
            await click('[aria-label="chat.attach_more"]')
            const input = document.querySelector('input[accept="' + accept + '"]')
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
          await click('.send-btn')
          await wait()
          if (sent.map(item => item.kind).join() !== 'text,sticker,image,video,file,voice' || sent[0].text !== '😀') throw Error(JSON.stringify(sent.map(x => x.kind)) + document.body.innerText)
          return 'PASS'
        }
        test().catch(e => e.stack + document.body.innerText.slice(0,200)).then(report)
      ` },
      bundle: true, jsx: 'automatic', outfile: path.join(dir, 'app.js'),
      define: { 'import.meta.env.VITE_API_URL': '""', 'process.env.NODE_ENV': '"production"' },
      plugins: [{ name: 'fixtures', setup(b) {
        b.onResolve({ filter: /\/(api\/http|store|hooks\/useI18n|api\/socket|components\/IdentityBadge|utils\/stickerCache)$/ }, args => ({ path: args.path, namespace: 'fixture' }))
        b.onLoad({ filter: /.*/, namespace: 'fixture' }, () => ({ contents: `
          export const get = url => window.getData(url), normalizeFileUrl = url => url
          export default () => null
          export const onWs = () => () => {}, cacheStickerPack = async () => {}, cachedStickerObjectUrl = async () => ''
          export const uploadFileWithProgress = async file => {
            if (file.name !== 'encrypted.bin' || file.size <= 16) throw Error('unencrypted')
            return {url:'/api/files/temporary/00000000-0000-4000-8000-000000000001.bin'}
          }
          const state = { user: { id: 'test' }, friends: [], groups: [], messages: {}, unread: {}, clearUnread() {} }
          export const useStore = select => select(state), useI18n = () => ({ t: k => k })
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
    console.log('PASS: federated chat list, emoji, sticker, encrypted media, recording and cancellation')
  } finally {
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 3 })
  }
}
run().catch(error => { console.error(error); process.exitCode = 1 })
