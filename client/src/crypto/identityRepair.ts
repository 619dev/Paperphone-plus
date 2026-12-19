import { getBrowserSecret, setBrowserSecret, deleteBrowserSecret } from './browserSecretStore'
import { loadFromIndexedDB, setKeys, type KeyBundle } from './keystore'
import { generateKeyPair, generateSignKeyPair, initSodium, signMessage } from './ratchet'
import { securityText } from '../i18n/security'
import { clearAllSenderKeys } from './groupCrypto'

interface Challenge { id: string; reset_id: string; ik_pub: string; kem_pub: string }
const mismatch = () => new Error(securityText('auth.repair_device'))

async function generate(): Promise<KeyBundle> {
  const sodium = await initSodium()
  const ik = await generateKeyPair()
  const spk = await generateKeyPair()
  const sign = await generateSignKeyPair()
  const opks: KeyBundle['opks'] = []
  for (let key_id = 0; key_id < 20; key_id++) {
    const pair = await generateKeyPair()
    opks.push({ key_id, pub: pair.publicKey, priv: pair.privateKey })
  }
  return {
    ik_pub: ik.publicKey, ik_priv: ik.privateKey, sign_pub: sign.publicKey, sign_priv: sign.privateKey,
    spk_pub: spk.publicKey, spk_priv: spk.privateKey,
    spk_sig: await signMessage(sodium.from_base64(spk.publicKey), sign.privateKey), opks,
  }
}

// Save a candidate before sending its public half. A lost login response must
// not strand the account. Do not replace the live identity until TOTP succeeds.
export async function prepareRepair(c: Challenge) {
  const pending = 'pending-identity:' + c.reset_id
  let keys: KeyBundle
  const saved = await getBrowserSecret(c.id, pending)
  if (saved) keys = JSON.parse(saved)
  else if (!c.ik_pub) {
    keys = await generate()
    await setBrowserSecret(c.id, pending, JSON.stringify(keys))
  } else {
    const existing = await loadFromIndexedDB(c.id)
    if (!existing) throw mismatch()
    keys = existing
  }
  if (c.ik_pub && (keys.ik_pub !== c.ik_pub || keys.sign_pub !== c.kem_pub)) throw mismatch()
  const sodium = await initSodium()
  if (sodium.to_base64(sodium.crypto_scalarmult_base(sodium.from_base64(keys.ik_priv))) !== keys.ik_pub ||
      sodium.to_base64(sodium.crypto_sign_ed25519_sk_to_pk(sodium.from_base64(keys.sign_priv))) !== keys.sign_pub) throw mismatch()
  return {
    publicBundle: {
      reset_id: c.reset_id, ik_pub: keys.ik_pub, kem_pub: keys.sign_pub,
      spk_pub: keys.spk_pub, spk_sig: keys.spk_sig,
      prekeys: keys.opks.map(k => ({ key_id: k.key_id, opk_pub: k.pub })),
    },
    async commit(user: { id: string; ik_pub: string }) {
      if (user.id !== c.id || user.ik_pub !== keys.ik_pub) throw mismatch()
      if (!saved && c.ik_pub) return
      await setKeys(keys, c.id)
      clearAllSenderKeys(c.id)
      await deleteBrowserSecret(c.id, pending)
    },
  }
}
