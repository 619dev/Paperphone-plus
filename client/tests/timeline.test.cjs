// Run with node tests/timeline.test.cjs and CHROME_BIN set to a Chrome executable.
const { build } = require('esbuild')
const { execFile } = require('node:child_process')
const fs = require('node:fs')
const path = require('node:path')
const os = require('node:os')
const assert = require('node:assert/strict')

async function run() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'timeline-test-'))
  try {
    await build({
      stdin: { resolveDir: path.resolve(__dirname, '..'), loader: 'tsx', contents: `
        import { createRoot } from 'react-dom/client'
        import { HashRouter, Routes, Route } from 'react-router-dom'
        import Timeline from './src/pages/Timeline'
        import { cachedMediaBlob } from './src/utils/mediaCache'
        import { clearOfflineCache } from './src/utils/offlineCache'
        import './src/index.css'
        const wait = () => new Promise(resolve => setTimeout(resolve, 150))
        const root = createRoot(document.getElementById('root'))
        const mount = () => root.render(<HashRouter><Routes><Route path="/" element={<Timeline />} /></Routes></HashRouter>)
        async function test() {
          const posts = Array.from({ length: 60 }, (_, id) => ({
            id: id + 1, text_content: 'post ' + id, media: [{ media_type: 'video', url: 'https://test.invalid/' + id }]
          }))
          let feeds = 0, details = 0, downloads = 0
          let publishTimeline = true
          const published = []
          window.postData = (url, body) => {
            if (url === '/api/timeline') published.push(body.federate)
            return {}
          }
          window.fetch = async () => { downloads++; return new Response('media') }
          window.getData = async url => {
            if (url === '/api/timeline') { feeds++; return posts }
            if (url.endsWith('/sources')) return { servers: [], publish_timeline: publishTimeline }
            details++
            return { ...posts[10], media: [], likes: [], comments: [] }
          }
          mount()
          await wait()
          const list = document.querySelector('#timeline-page .page-body')
          list.scrollTop = 1320
          if (list.scrollTop !== 1320 || downloads || document.querySelector('video')) throw Error('feed layout or eager video')
          for (let i = 0; i < 2; i++) {
            list.firstElementChild.children[10].click()
            await wait()
            if (!document.querySelector('.page:not(#timeline-page)')) throw Error('missing detail')
            if (i) history.back()
            else document.querySelector('.page:not(#timeline-page) .back-btn').click()
            await wait()
            if (list.scrollTop !== 1320 || list.offsetHeight === 0) throw Error('lost position ' + list.scrollTop)
          }
          root.render(null)
          await wait()
          mount()
          await wait()
          if (feeds !== 1 || details !== 1 || downloads) throw Error([feeds, details, downloads].join(','))
          Object.defineProperty(window, 'caches', { value: undefined, configurable: true })
          const url = 'https://test.invalid/movie'
          await cachedMediaBlob(url)
          await cachedMediaBlob(url)
          if (downloads !== 1) throw Error('IndexedDB miss')
          delete window.caches
          await clearOfflineCache()
          await cachedMediaBlob(url)
          if (downloads !== 2) throw Error('cache clear')
          async function publish(expectedDefault, uncheck = false) {
            document.querySelector('#timeline-page .btn-primary').click()
            await wait()
            const composer = document.querySelector('.page:not(#timeline-page)')
            const checkbox = composer.querySelector('input[type=checkbox]')
            if ((checkbox?.checked ?? null) !== expectedDefault) throw Error('incorrect federation default')
            if (uncheck) checkbox.click()
            const text = composer.querySelector('textarea')
            Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value').set.call(text, 'test post')
            text.dispatchEvent(new Event('input', { bubbles: true }))
            await wait()
            composer.querySelector('.btn-primary').click()
            await wait()
          }
          await publish(true, true)
          await publish(true)
          publishTimeline = false
          root.render(null)
          await wait()
          mount()
          await wait()
          await publish(null)
          if (published.join() !== 'false,true,false') throw Error('incorrect submitted visibility: ' + published)

          return 'PASS'
        }
        test().catch(String).then(report)
      ` },
      bundle: true, jsx: 'automatic', outfile: path.join(dir, 'app.js'),
      define: { 'import.meta.env.VITE_API_URL': '""', 'process.env.NODE_ENV': '"production"' },
      plugins: [{ name: 'fixtures', setup(b) {
        b.onResolve({ filter: /\/(api\/http|store|hooks\/useI18n)$/ }, args => ({ path: args.path, namespace: 'fixture' }))
        b.onLoad({ filter: /.*/, namespace: 'fixture' }, () => ({ contents: `
          export const get = url => window.getData(url), normalizeFileUrl = url => url
          export const post = async (url, body) => window.postData(url, body), del = get, uploadFileWithProgress = get
          const state = { user: { id: 'test' }, blockedUsers: [] }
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
          '--headless', '--disable-background-networking', '--no-first-run', '--user-data-dir=' + path.join(dir, 'profile'),
          '--window-size=420,800', 'http://127.0.0.1:' + server.address().port,
        ], error => { if (error) reject(error) })
      })
      assert.equal(result, 'PASS')
    } finally {
      clearTimeout(timer)
      server.close()
      if (browser?.kill()) await new Promise(resolve => browser.once('exit', resolve))
    }
    console.log('PASS: timeline back, history, remount, video downloads, IndexedDB fallback and federation defaults')
  } finally {
    fs.rmSync(dir, { recursive: true, force: true, maxRetries: 3 })
  }
}
run().catch(error => { console.error(error); process.exitCode = 1 })
