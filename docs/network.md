# Deploying threshold wallets over TLS

Each `kc-party net` process manages its own identity, local state, and signing share where applicable. All roles open outbound TCP connections to a relay. Only the relay needs an inbound port. Peers run the same threshold protocol as the [local driver](party-protocol.md) without sharing a filesystem or unlock key.

**Validation scope.** The integration tests used separate processes and directories on one macOS host over TCP loopback. Deployment across physical hosts remains untested. Use disposable wallets only.

## Run the loopback demonstration

From the repository root, follow the [build prerequisites](../README.md#quick-start) and run the following commands.

```sh
python3 examples/network/cluster.py
python3 -m unittest discover -s tests -p test_network.py -v
python3 research/rotation/demo.py --network
python3 research/rotation/demo.py --verify tests/fixtures/edgenet-network.json
```

The [test harness](../examples/network/cluster.py) starts a temporary relay and five roles. Client and Server sign first. After a share refresh, Client and Recovery sign. The harness can read every temporary directory and removes them on exit. The manual procedure below lets each role run under separate administration.

## Assign roles

This example uses a 2-of-3 TALUS wallet. The two signing columns show example quorums. The application decides which combinations to authorize.

| ID | Role | Holds a share | Sign with 0, 1 | Sign with 0, 2 | DKG, refresh, or commit recovery |
| --- | --- | --- | --- | --- | --- |
| 0 | Client | Yes | Online | Online | Online |
| 1 | Server | Yes | Online | Offline | Online |
| 2 | Recovery | Yes | Offline | Online | Online |
| 3 | Trusted preprocessor | No | Online | Online | Online |
| 4 | Combiner | No | Online | Online | Online |

Any two participants with matching shares from the same epoch form a quorum. Keep the preprocessor and combiner under separate administration. Both receive the message to be signed.

**Recovery** holds the third share. The `recover` command resolves an interrupted DKG or refresh decision. It cannot restore a lost device key.

## Provision the network

### 1. Start the relay

Run the [relay](../examples/network/relay.py) on a controlled network reachable by all roles. Replace `10.0.0.10` throughout this guide with its actual IP address. By default the relay listens only on loopback.

```sh
python3 examples/network/relay.py --host 10.0.0.10 --port 8370
```

The relay pairs connections and forwards bytes. It can observe source addresses, pairing tokens, handshake metadata, traffic size, and timing. It can interrupt traffic. The example limits concurrent connections to 256 and provides no application authentication or denial-of-service protection. Restrict access with network controls.

### 2. Create each identity locally

Run these commands from the repository root on each role host. Set `ID` to the local role number and choose a new directory for each wallet.

```sh
python3 scripts/prepare.py
cargo build --release --locked --manifest-path crates/protocol/Cargo.toml
export PATH="${CARGO_TARGET_DIR:-$PWD/crates/protocol/target}/release:$PATH"
ID=0
NODE="$HOME/kc-wallet-$ID"
RELAY=10.0.0.10:8370
kc-party net init "$NODE" "$ID" > "peer-$ID.json"
```

Exchange only the public `peer-<ID>.json` files. Keep the node directory on its original host. Each role generates its TLS private key independently of the wallet shares.

### 3. Verify and pin the roster

Collect the five public identity files on a host with `kc-party`. Verify the origin of each certificate, its role ID, the backend, and the threshold.

```sh
kc-party net roster talus 2 3 peer-0.json peer-1.json peer-2.json peer-3.json peer-4.json > roster.json
```

Distribute `roster.json` byte for byte, including the trailing newline. Each operator must verify the printed SHA-256 digest over an independent trusted channel. A single untrusted source could substitute both the file and the digest. On each host, enter the verified digest at the `read` prompt and pin the roster once.

```sh
read -r DIGEST
kc-party net pin "$NODE" roster.json "$DIGEST"
```

For Mithril, use `kc-party net roster mithril T N` followed by the `N` public identity files for IDs 0 through `N−1`. Mithril supports `2 ≤ T ≤ N ≤ 6` for DKG and signing. TALUS requires two additional identities, `N` and `N+1`, and supports fixed groups of 2-of-2, 2-of-3, and 3-of-5. The share formats are incompatible.

## Run a wallet session

For **each new operation**, one operator runs `kc-party net session` once and shares the resulting 32-character lowercase hexadecimal ID with the participating roles. Each role enters that same ID at the `read` prompt. Start the participating processes within 45 seconds of each other. Wait for each operation to finish before starting the next.

### Create the group

Run on roles 0, 1, 2, 3, and 4.

```sh
read -r SID
kc-party net run "$NODE" "$RELAY" "$SID" keygen
```

### Sign at epoch 0

Run on roles 0, 1, 3, and 4. Each role independently approves the same message bytes.

```sh
read -r SID
printf 'payment-1' | kc-party net run "$NODE" "$RELAY" "$SID" sign 0 0,1
```

### Refresh the shares

Run on all five roles. The argument identifies the current epoch. A successful refresh advances it to 1.

```sh
read -r SID
kc-party net run "$NODE" "$RELAY" "$SID" refresh 0
```

### Sign at epoch 1

Run on roles 0, 2, 3, and 4.

```sh
read -r SID
printf 'payment-2' | kc-party net run "$NODE" "$RELAY" "$SID" sign 1 0,2
```

Compare the JSON outputs across roles. All must agree on `pk`, `address`, and `epoch`. Signing also returns `signature`. The general signing command accepts up to 65,536 bytes.

For an Edgenet System Program transfer, review the recipient, amount, and recent blockhash independently at every participating role. Supply the same 164-byte v2 message and a fresh session ID.

```sh
read -r SID
kc-party net run "$NODE" "$RELAY" "$SID" edgenet 1 0,2 < transfer.bin
```

The driver validates the transfer format and sender, uses the sender address as the signing context, and returns the transaction packet and ID. Broadcasting is a separate step.

## Transport and commit recovery

The [transport](../crates/protocol/src/network/channel.rs) restricts rustls to TLS 1.3 with X25519MLKEM768 hybrid key exchange. Each endpoint validates the certificate chain and compares the peer's ML-DSA-44 certificate byte for byte with the pinned roster entry. TLS terminates at the peers. Before computation, they compare a digest covering the operation, wallet, epoch, participants, message, and session ID.

The [local journal](../crates/protocol/src/network/transaction.rs) tracks active and pending generations. During DKG or refresh, each share holder writes and authenticates its encrypted share before recording readiness. The roles compare public results, commit the new generation, remove obsolete share files, and compare active records.

If DKG or refresh times out, stop the original processes and restore connectivity. All roles, including those that already committed, must run the following command with **the original interrupted session ID**.

```sh
read -r SID
kc-party net run "$NODE" "$RELAY" "$SID" recover
```

| Observed state | Action |
| --- | --- |
| Every role prepared or committed the same generation | Complete the commit. Repeating recovery yields the same decision. |
| At least one role is unprepared and none committed | Discard the candidate. Retain the previous state, which may be empty after interrupted DKG. |
| A committed generation conflicts with another role's state, or a share fails authentication | Stop and inspect the journals and storage on all hosts. Preserve session markers and journals. Avoid restoring a single host from an old snapshot. |

For an interrupted signature, check whether the transaction was already broadcast before authorizing another attempt with a fresh ID. Signing rounds cannot resume. Mithril reserves counters before it sends signing messages.

## Security assumptions

- Recovery assumes honest roles that can reconnect. It provides no guarantee under malicious behavior, permanent loss of a participant, or disk rollback.
- XChaCha20-Poly1305 protects the stored shares. The demo keeps `unlock.key` and `tls.key` on the same host. A host compromise can expose both keys and the local share.
- A complete quorum from an earlier epoch retains signing authority. Deleting a file cannot invalidate backups or guarantee media erasure.
- Device key protection, independent transaction authorization, rollback protection, and an external security review remain deployment requirements.

## Solana Edgenet receipts

The [recorded packets](../tests/fixtures/edgenet-network.json) cover two temporary wallets before and after refresh. RPC checks reported `finalized` for all four transfers. Each wallet retained its public key and sender address. Offline verification checks packet contents and signatures. The packets alone cannot establish where the roles ran.

| Threshold | Epoch | Slot | Transaction ID |
| --- | --- | ---: | --- |
| 2/2 | 0 | 959813 | `7e4c6fa8d8d26c47f55747ce2b95609c0e7081279d715e857b71f8ed5917246d` |
| 2/3 | 0 | 959845 | `8cc3483af10b1d5383f9ea8aeb2d9a71ad78d34254d0ef4e209d053539e81925` |
| 2/2 | 1 | 959877 | `9d93f4c37f07d3d7598fc771d180e0d263153d05856af369ffee0b0556853689` |
| 2/3 | 1 | 959909 | `c5d1ce99ed3a44a8ed00803c61bfc1d77cb1898e6b92660ecad34c6fe8f7ff41` |

To broadcast a fresh set of four transfers, run the command below with network access, `curl`, a working faucet, and a matching Edgenet genesis hash. The driver creates temporary wallets and requests test funds.

```sh
python3 research/rotation/demo.py --network --live --receipt /tmp/kc-edgenet-new.json
```
