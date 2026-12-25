# BSC Chapel threshold payment experiment

This disposable wallet exercises the [BEP-736 precompile](https://github.com/bnb-chain/BEPs/blob/master/BEPs/BEP-736.md) at `0x71` on chain 97. A single Rust process holds three TALUS shares and emits one ML-DSA-65 signature per payment. The relay's ordinary ECDSA account pays gas and funds the contract at deployment. The three payments return the deposit to that same relay.

| Sequence | Epoch | Signers | Amount (tBNB) |
| ---: | ---: | --- | ---: |
| 0 | 0 | 0, 1 | 0.00001 |
| 1 | 1 | 0, 2 | 0.00002 |
| 2 | 1 | 1, 2 | 0.00003 |

The [signer](../rotation/examples/chapel.rs) refreshes the shares after the first signature and checks that the group public key is unchanged. The [contract](ChapelWallet.sol) commits to the hash of this key. It checks the chain ID, wallet, key hash, recipient, amount, sequence, and expiry through the signed digest. Each successful payment increments the nonce. Only the launcher knows which parties signed and when the refresh happened.

## Run on a disposable account

From the repository root, follow the [build prerequisites](../../README.md#quick-start). Use a new private directory outside the repository. Retain the same directory for all steps in a run.

```sh
python3 scripts/prepare.py
cargo build --release --locked --manifest-path research/rotation/Cargo.toml --example chapel
cd research/chapel
npm ci --ignore-scripts
export CHAPEL_HOME="$(mktemp -d)"
node run.mjs address
node run.mjs simulate
```

The address command creates a test-only relay key. The simulation command uses `eth_simulateV1` to execute deployment, three transfers, and a nonce query in sequence. It supplies a temporary balance via a state override. Independent `eth_call` checks reject changed amounts and reused nonces. A successful run saves `simulation.json`. Simulation creates no on-chain contract, transaction hash, or balance change.

## Broadcast on Chapel only

Fund the displayed relay address with testnet tBNB. The runner reports a conservative balance requirement based on the current gas price. Never transfer mainnet assets. Run the following command only when ready to broadcast.

```sh
node run.mjs send
```

The sender checks chain ID 97 and validates the signed payment plan before deploying. It records each signed transaction hash before submission and records the receipt status through the confirmed block, event checks, and gas usage. If interrupted, inspect the transaction hashes on [Chapel BscScan](https://testnet.bscscan.com/) and rerun with the same directory. A completed run checks the final nonce and empty contract balance.

Keep `relay.key`, `plan.json`, and `receipt.json` private. Payment authorizations expire after 24 hours. Shares disappear when the signer exits, so an expired plan can strand any unspent test deposit. The example assumes a trusted local launcher. It has no production recovery mechanism or independent device authorization.
