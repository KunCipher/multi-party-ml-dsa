// Read-only RPC checks for the public, single-process TALUS test vectors.
// Usage: node check_evm.mjs [--rpc] < vectors.json
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash, createPublicKey, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'

const args = process.argv.slice(2)
assert(args.length === 0 || (args.length === 1 && args[0] === '--rpc'), 'expected --rpc or no option')
const input = JSON.parse(readFileSync(0, 'utf8'))
const recorded = !Array.isArray(input)
const vectors = recorded ? input.vectors : input
const decode = value => typeof value === 'string' ? Buffer.from(value, 'base64') : Buffer.from(value)
const expected = new Set()
for (const alg of ['ML-DSA-44', 'ML-DSA-65']) {
  for (const roster of ['2/2', '2/3', '3/5']) {
    for (const epoch of [0, 1]) expected.add(`${alg} ${roster} ${epoch}`)
  }
}
const groups = new Map()
const cases = vectors.map(({algorithm, t, n, epoch, signers, pk, message, signature}) => {
  const group = `${algorithm} ${t}/${n}`
  const label = `${group} ${epoch}`
  assert(expected.delete(label), 'duplicate or unexpected vector')
  pk = decode(pk)
  signature = decode(signature)
  message = decode(message)
  assert.equal(message.length, 32)
  assert.equal(pk.length, algorithm === 'ML-DSA-44' ? 1312 : 1952)
  assert.equal(signature.length, algorithm === 'ML-DSA-44' ? 2420 : 3309)
  const ids = Array.from({length: t}, (_, i) => i)
  if (epoch) ids[t - 1] = n - 1
  assert.deepEqual(signers, ids)
  const key = pk
  if (groups.has(group)) assert.deepEqual(key, groups.get(group))
  groups.set(group, key)
  const pub = createPublicKey({key, format: 'raw-public', asymmetricKeyType: algorithm.toLowerCase()})
  const sig = signature
  const challenge = createHash('sha256').update('KunCipher/EVM/verification-only/v1')
    .update(key).update(Buffer.from([t, n, epoch])).digest()
  assert.deepEqual(message, challenge, 'unexpected test challenge')
  const original = message
  const altered = Buffer.from(original)
  altered[0] ^= 1
  assert(verify(null, original, pub, sig))
  assert(!verify(null, altered, pub, sig))
  return {algorithm, label, key, sig, original, altered}
})
assert.equal(expected.size, 0)

function rpc(url, method, params = []) {
  const response = JSON.parse(execFileSync('curl', ['-q', '-fsS', '--max-time', '20',
    '--retry', '2', '-H', 'Content-Type: application/json', '--data-binary', '@-', url],
    {input: JSON.stringify({jsonrpc: '2.0', id: 1, method, params})}))
  if (response.error) throw Error(response.error.message)
  assert.equal(response.id, 1)
  return response.result
}

const output = {local: {verified: cases.length, alteredRejected: cases.length, unchangedGroups: groups.size}}
if (recorded) assert.deepEqual(output.local, input.local)
if (args.length) {
  output.networks = []
  for (const [id, url] of [
    [97, 'https://bsc-testnet-dataseed.bnbchain.org'],
    [56, 'https://bsc-dataseed.bnbchain.org'],
    [1, 'https://ethereum-rpc.publicnode.com'],
    [11155111, 'https://ethereum-sepolia-rpc.publicnode.com'],
  ]) {
    assert.equal(Number(rpc(url, 'eth_chainId')), id)
    const block = rpc(url, 'eth_blockNumber')
    const checks = []
    const network = {id, url, block: Number(block), checks}
    output.networks.push(network)
    console.error('Checking chain', id, 'block', network.block)
    const inputs = id === 97 ? cases.filter(c => c.algorithm === 'ML-DSA-65') :
      cases.filter(c => c.label.endsWith('2/3 1') && (id !== 56 || c.algorithm === 'ML-DSA-65'))
    for (const v of inputs) {
      const addresses = id === 97 || id === 56 ? ['71'] :
        v.algorithm === 'ML-DSA-44' ? ['12'] : ['13', '25']
      for (const address of addresses) {
        const call = msg => {
          const fields = address === '71' ? [v.key, msg, v.sig] :
            address === '25' ? [msg, v.sig, v.key] : [v.key, v.sig, msg]
          const data = '0x' + Buffer.concat(fields).toString('hex')
          const to = '0x' + address.padStart(40, '0')
          return rpc(url, 'eth_call', [{to, data}, block])
        }
        const original = call(v.original)
        const altered = call(v.altered)
        const ok = original === '0x' + '1'.padStart(64, '0') && altered === '0x' + '0'.repeat(64)
        const empty = original === '0x' && altered === '0x'
        const status = ok ? 'verified' : empty ? 'empty' : 'unexpected'
        checks.push({label: v.label, address: '0x' + address, original, altered, status})
        console.error(v.label, address, status)
        if (!ok && (!empty || id === 97)) process.exitCode = 1
      }
    }
  }
}
console.log(JSON.stringify(output, null, 2))
