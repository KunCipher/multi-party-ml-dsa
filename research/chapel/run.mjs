// Disposable, self-funded Chapel test. The relay receives all three transfers.
import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { createPublicKey, verify } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { createInterface } from 'node:readline'
import { setTimeout as sleep } from 'node:timers/promises'
import { fileURLToPath } from 'node:url'
import { AbiCoder, Interface, Wallet, concat, getAddress, getBytes, getCreateAddress,
  hexlify, id, keccak256, toQuantity } from 'ethers'
import solc from 'solc'

const here = fileURLToPath(new URL('.', import.meta.url))
const dir = resolve(process.env.CHAPEL_HOME ?? join(process.env.HOME, '.kuncipher-chapel'))
const mode = process.argv[2] ?? 'address'
assert(['address', 'simulate', 'send'].includes(mode))
mkdirSync(dir, { recursive: true, mode: 0o700 })
const keyPath = join(dir, 'relay.key')
if (!existsSync(keyPath)) writeFileSync(keyPath, Wallet.createRandom().privateKey, {mode: 0o600, flag: 'wx'})
const relay = new Wallet(readFileSync(keyPath, 'utf8').trim())
const from = relay.address
const state = join(dir, 'plan.json')
const receipt = join(dir, 'receipt.json')
const rpcUrl = 'https://bsc-testnet-dataseed.bnbchain.org'
function save(file, json) {
  writeFileSync(file + '.new', JSON.stringify(json, null, 2) + '\n', {mode: 0o600})
  renameSync(file + '.new', file)
}
function rpc(method, ...params) {
  const result = JSON.parse(execFileSync('curl', ['-q', '-fsS', '--max-time', '25',
    '-H', 'Content-Type: application/json', '--data-binary', '@-', rpcUrl],
    {input: JSON.stringify({jsonrpc:'2.0',id:1,method,params})}))
  if (result.error) throw Error(method + ': ' + result.error.message)
  assert.equal(result.id, 1)
  return result.result
}
assert.equal(Number(rpc('eth_chainId')), 97)
const balance = a => BigInt(rpc('eth_getBalance',a,'latest'))
const funds = balance(from)
console.log('Chapel relay', from, 'balance (wei)', funds.toString())
if (mode === 'address') process.exit(0)
const file = 'ChapelWallet.sol'
const source = readFileSync(join(here, file),'utf8')
const compiled = JSON.parse(solc.compile(JSON.stringify({
  language:'Solidity', sources:{[file]:{content:source}},
  settings:{evmVersion:'paris', optimizer:{enabled:true,runs:200},
    outputSelection:{'*':{'*':['abi','evm.bytecode.object']}}}
})))
if (compiled.errors?.some(e => e.severity === 'error')) throw Error(JSON.stringify(compiled.errors))
const artifact = compiled.contracts[file].ChapelWallet
const abi = new Interface(artifact.abi)
const code = '0x' + artifact.evm.bytecode.object
const amounts = [10000000000000n,20000000000000n,30000000000000n]
const deposit = amounts.reduce((a,b) => a+b)
const digest = (wallet,hash,i,until) => keccak256(AbiCoder.defaultAbiCoder().encode(
  ['bytes32','uint256','address','bytes32','address','uint256','uint256','uint256'],
  [id('KunCipher/Chapel/payment/v1'),97,wallet,hash,from,amounts[i],i,until]))
const encode = (p, i, amount = amounts[i]) => abi.encodeFunctionData('pay',
  [from, amount, i, p.until, p.pk, p.payments[i].signature])
async function prepare() {
  const start = Number(rpc('eth_getTransactionCount', from, 'pending'))
  const wallet = getCreateAddress({from, nonce:start})
  const until = Math.floor(Date.now()/1000) + 86400
  const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--locked','--format-version','1','--no-deps'], {cwd:join(here,'../rotation')}))
  const signer = spawn(join(metadata.target_directory,'release/examples/chapel'), [],
    {stdio:['pipe','pipe','inherit']})
  try {
    const lines = createInterface({input:signer.stdout})[Symbol.asyncIterator]()
    const read = async () => JSON.parse((await lines.next()).value)
    const pk = hexlify(Uint8Array.from((await read()).pk))
    const hash = keccak256(pk)
    const payments = []
    for (const i of amounts.keys()) {
      signer.stdin.write(getBytes(digest(wallet,hash,i,until)))
      const {epoch,signers,signature} = await read()
      payments.push({epoch,signers,signature:hexlify(Uint8Array.from(signature))})
    }
    return {from, start, wallet, pk, hash, until, payments, bytecodeHash:keccak256(code)}
  } finally {
    signer.stdin.end()
    signer.kill()
  }
}
const plan = existsSync(state) ? JSON.parse(readFileSync(state)) : await prepare()
const {wallet,hash,pk,start,until,payments} = plan
assert.equal(plan.from, from)
assert.equal(wallet,getCreateAddress({from,nonce:start}))
assert.equal(hash,keccak256(pk))
assert.equal(plan.bytecodeHash,keccak256(code))
assert(until > Date.now()/1000 + 120, 'expired payment plan')
const pub = createPublicKey({key:getBytes(pk),format:'raw-public',asymmetricKeyType:'ml-dsa-65'})
for (const i of amounts.keys()) {
  assert.deepEqual(payments[i].signers,[[0,1],[0,2],[1,2]][i])
  assert.equal(payments[i].epoch,Number(i>0))
  assert(verify(null,getBytes(digest(wallet,hash,i,until)),pub,getBytes(payments[i].signature)))
}
if (!existsSync(state)) save(state, plan)
const deployment = concat([code,abi.encodeDeploy([hash])])
console.log('Predicted contract', wallet, 'group key hash', hash)
const gasPrice = BigInt(rpc('eth_gasPrice'))
assert(gasPrice > 0n && gasPrice <= 1000000000n)
const requests = [{data:deployment,value:deposit,gasLimit:650000n},
  ...amounts.map((_,i) => ({to:wallet,data:encode(plan,i),value:0n,gasLimit:475000n}))]
const needed = deposit + requests.reduce((s,r) => s+r.gasLimit*gasPrice,0n)
console.log('Conservative maximum including deposit (wei)',needed.toString())
if (mode === 'simulate') {
  // Apply all four calls to the same temporary state on a Chapel RPC node.
  const calls = requests.map((req,i) => ({from,to:req.to,nonce:toQuantity(start+i),
    value:toQuantity(req.value),gas:toQuantity(req.gasLimit),data:req.data}))
  calls.push({from,to:wallet,data:abi.encodeFunctionData('nonce')})
  const [block] = rpc('eth_simulateV1',{blockStateCalls:[{
    stateOverrides:{[from]:{balance:toQuantity(needed)}},calls
  }]},'latest')
  for (const call of block.calls) assert.equal(call.status,'0x1',JSON.stringify(call.error))
  assert.equal(BigInt(block.calls.at(-1).returnData),3n)
  const runtime = block.calls[0].returnData
  assert(runtime.length > 100)
  const summary={mode:'simulation',chainId:97,from,wallet,hash,finalNonce:3,
    deploymentGas:Number(block.calls[0].gasUsed),payments:[]}
  for (const i of amounts.keys()) {
    const call = block.calls[i+1]
    const event = call.logs.find(log=>getAddress(log.address)===wallet)
    const parsed = abi.parseLog(event)
    assert.equal(parsed.name,'Paid')
    assert.deepEqual(Array.from(parsed.args),[BigInt(i),from,amounts[i],digest(wallet,hash,i,until)])
    summary.payments.push({sequence:i,signers:payments[i].signers,epoch:payments[i].epoch,
      recipient:from,amountWei:amounts[i].toString(),gasUsed:Number(call.gasUsed),digest:parsed.args[3]})
  }
  console.log('Chapel sequential simulation',JSON.stringify(summary))
  for (const i of amounts.keys()) {
    const override = {[wallet]:{code:runtime,balance:toQuantity(deposit),
      stateDiff:{['0x'+'0'.repeat(64)]:'0x'+i.toString(16).padStart(64,'0')}}}
    const call = data => rpc('eth_call',{from,to:wallet,data},'latest',override)
    assert.equal(call(encode(plan,i)), '0x')
    assert.throws(() => call(encode(plan,i,amounts[i]+1n)),/unauthorized/)
    if (i>0) assert.throws(() => call(encode(plan,i-1)),/stale/)
    console.log('Simulated',i,payments[i].signers,amounts[i].toString())
  }
  save(join(dir,'simulation.json'),summary)
  process.exit(0)
}
if (funds < needed && !existsSync(receipt)) throw Error('Insufficient tBNB')
const record = existsSync(receipt) ? JSON.parse(readFileSync(receipt)) :
  {chainId:97,from,wallet,hash,transactions:[]}
assert.equal(record.wallet,wallet)
assert.equal(record.hash,hash)
const readNonce = () => Number(BigInt(rpc('eth_call',{to:wallet,data:abi.encodeFunctionData('nonce')},'latest')))
for (const [i,req] of requests.entries()) {
  const entry = record.transactions[i]
  if (entry?.block) continue
  const nonce = start+i
  const price = entry ? BigInt(entry.gasPrice) : gasPrice
  assert(price>0n && price<=1000000000n)
  const raw = await relay.signTransaction({...req,gasPrice:price,nonce,chainId:97,type:0})
  const txid = keccak256(raw)
  if (entry) assert.equal(entry.txid,txid)
  if (!entry || !rpc('eth_getTransactionByHash',txid)) {
    assert.equal(Number(rpc('eth_getTransactionCount',from,'pending')),nonce)
    if (i) assert.equal(readNonce(),i-1)
    const gas = BigInt(rpc('eth_estimateGas',{from,to:req.to,data:req.data,value:toQuantity(req.value)}))
    assert(gas <= req.gasLimit)
    record.transactions[i]={txid,gasPrice:price.toString()}
    save(receipt,record)
    assert.equal(rpc('eth_sendRawTransaction',raw),txid)
    console.log('Submitted',i,txid)
  }
  let r
  for (let poll=0;poll<30;poll++) {
    await sleep(800)
    r=rpc('eth_getTransactionReceipt',txid)
    if (r) break
  }
  assert(r && r.status === '0x1', 'pending or unsuccessful transaction')
  const row=record.transactions[i]
  if (i===0) {
    assert.equal(getAddress(r.contractAddress),wallet)
    assert.equal(rpc('eth_call',{to:wallet,data:abi.encodeFunctionData('groupKeyHash')},'latest'),hash)
  } else {
    const event = r.logs.find(log=>getAddress(log.address)===wallet)
    const parsed = abi.parseLog(event)
    const j=i-1
    assert.equal(parsed.name,'Paid')
    assert.deepEqual(Array.from(parsed.args),[BigInt(j),from,amounts[j],digest(wallet,hash,j,until)])
    Object.assign(row,{signers:payments[j].signers,epoch:payments[j].epoch,amountWei:amounts[j].toString()})
  }
  row.gasUsed=Number(r.gasUsed)
  row.block=Number(r.blockNumber)
  save(receipt,record)
  console.log('Confirmed',row)
}
assert.equal(readNonce(),3)
assert.equal(balance(wallet),0n)
console.log('Remaining relay balance',String(balance(from)))
