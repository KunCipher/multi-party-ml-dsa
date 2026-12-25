// stdin = raw group public key || raw signature || application message
import { createPublicKey, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'

const data = readFileSync(0)
const key = createPublicKey({
    key: data.subarray(0, 1312), format: 'raw-public', asymmetricKeyType: 'ml-dsa-44',
})
const context = Buffer.from(process.argv[2] ?? '', 'hex')
const options = context.length ? {key, context} : key
if (data.length < 3732 || !verify(null, data.subarray(3732), options, data.subarray(1312, 3732))) {
    throw new Error('Invalid threshold approval')
}
