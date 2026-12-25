// This process exchanges only raw public keys, signatures and a test message.
import { createPublicKey, generateKeyPairSync, sign, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const input = readFileSync(0)
const algorithm = process.argv[2]
assert(['ml-dsa-44', 'ml-dsa-65'].includes(algorithm))
const [pkLen, sigLen] = algorithm === 'ml-dsa-44' ? [1312, 2420] : [1952, 3309]
const rustKey = createPublicKey({
    key: input.subarray(0, pkLen), format: 'raw-public', asymmetricKeyType: algorithm
})
const rustSignature = input.subarray(pkLen, pkLen + sigLen)
const msg = input.subarray(pkLen + sigLen)
assert(verify(null, msg, rustKey, rustSignature))
const { privateKey, publicKey } = generateKeyPairSync(algorithm)
const signature = sign(null, msg, privateKey)
process.stdout.write(Buffer.concat([publicKey.export({format: 'raw-public'}), signature]))
