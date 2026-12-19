const { build } = require('esbuild')
const assert = require('node:assert/strict')
const Module = require('node:module')
const path = require('node:path')
async function run() {
  global.__sodium = require('libsodium-wrappers-sumo')
  global.localStorage = { getItem: () => null, removeItem() {} }
  global.__secrets = new Map()
  const mocks = {
    'libsodium-wrappers-sumo': 'export default globalThis.__sodium',
    './browserSecretStore': `export const getBrowserSecret = async (a,n) => globalThis.__secrets.get(a+':'+n) || null;
      export const setBrowserSecret = async (a,n,v) => {globalThis.__secrets.set(a+':'+n,v)};
      export const deleteBrowserSecret = async (a,n) => {globalThis.__secrets.delete(a+':'+n)}`,
    './keystore': 'export const setKeys=async (keys,id)=>{globalThis.__saved={keys,id}}; export const loadFromIndexedDB=async id=>globalThis.__saved?.keys',
    './groupCrypto': 'export const clearAllSenderKeys=id=>{globalThis.__cleared=id}',
  }
  const out = await build({ entryPoints:['src/crypto/identityRepair.ts'], bundle:true, platform:'node', format:'cjs', write:false, external:['crystals-kyber-js'],
    plugins:[{name:'storage', setup(b){
      b.onResolve({filter:/.*/}, a => mocks[a.path] ? {path:a.path,namespace:'mock'} : undefined)
      b.onLoad({filter:/.*/,namespace:'mock'}, a => ({contents:mocks[a.path]}))
    }}] })
  const file=path.resolve(__dirname,'identity-repair.cjs')
  const mod=new Module(file,module)
  mod.paths=module.paths
  mod._compile(out.outputFiles[0].text,file)
  const { prepareRepair }=mod.exports
  const challenge={id:'alice', reset_id:'one', ik_pub:'', kem_pub:''}
  const plan=await prepareRepair(challenge)
  assert.equal(global.__saved,undefined)
  const bundle=plan.publicBundle
  assert.equal(bundle.prekeys.length,20)
  assert.ok(!JSON.stringify(bundle).includes('priv'))
  assert.ok(__sodium.crypto_sign_verify_detached(__sodium.from_base64(bundle.spk_sig),__sodium.from_base64(bundle.spk_pub),__sodium.from_base64(bundle.kem_pub)))
  const restored=await prepareRepair({...challenge,...bundle})
  assert.deepEqual(restored.publicBundle,bundle)
  await assert.rejects(restored.commit({id:'bob',ik_pub:bundle.ik_pub}))
  await restored.commit({id:'alice',ik_pub:bundle.ik_pub})
  assert.equal(__cleared,'alice')
  assert.equal(__saved.keys.ik_pub,bundle.ik_pub)
  assert.equal(__secrets.size,0)
  assert.deepEqual((await prepareRepair({...challenge,...bundle})).publicBundle,bundle)
  await assert.rejects(prepareRepair({...challenge,...bundle,ik_pub:'other-device'}))
  const rotated=await prepareRepair({...challenge,reset_id:'two'})
  assert.notEqual(rotated.publicBundle.ik_pub,bundle.ik_pub)
  assert.notEqual(rotated.publicBundle.kem_pub,bundle.kem_pub)
  console.log('PASS: fresh identity, signed prekey, staged recovery, device mismatch and account isolation')
}
run().catch(e=>{console.error(e);process.exitCode=1})
