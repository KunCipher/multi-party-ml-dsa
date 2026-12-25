# Running a threshold wallet on one host

The local driver starts a loopback HTTP coordinator and a Rust process for each required role. Each signer loads its own share and unlock file. The default launcher runs under one operating system account that can read every directory. This setup tests process boundaries while trusting the host and launcher.

For independent identities, encrypted peer connections, and recovery of interrupted commits, see the [network deployment guide](network.md).

## Create, sign, and refresh

Follow the [build prerequisites](../README.md#quick-start). Run the commands from the repository root on macOS or Linux.

```sh
WALLET=$(mktemp -d)
python3 examples/mpc.py --root "$WALLET" keygen --backend talus --t 2 --n 3
printf 'payment-1' | python3 examples/mpc.py --root "$WALLET" sign --epoch 0 --active 0,1
python3 examples/mpc.py --root "$WALLET" refresh --epoch 0
printf 'payment-2' | python3 examples/mpc.py --root "$WALLET" sign --epoch 1 --active 0,2
```

`--t` sets the threshold. Participant IDs start at zero. Each command writes JSON containing the sender address, epoch, and group public key. Signatures use hexadecimal encoding. Standard input is read verbatim, so a trailing newline changes the signed message.

| Backend | Group sizes | Signers | Share refresh |
| --- | --- | --- | --- |
| `mithril` | `2 ≤ t ≤ n ≤ 6` | Exactly `t` | The driver rejects refresh requests. |
| `talus` | 2-of-2, 2-of-3, 3-of-5 | Exactly `t` | All original members participate. The group key stays fixed. |

Use a fresh directory for Mithril. The two backends use incompatible share formats.

```sh
OTHER=$(mktemp -d)
python3 examples/mpc.py --root "$OTHER" keygen --backend mithril --t 2 --n 3
printf 'demo' | python3 examples/mpc.py --root "$OTHER" sign --epoch 0 --active 0,2
```

### Start participants manually

Place `--manual` before the subcommand. The following example uses the TALUS wallet at epoch 1.

```sh
printf 'manual' | python3 examples/mpc.py --root "$WALLET" --manual sign --epoch 1 --active 0,2
```

The launcher prints two `kc-party` commands with the current session directory. Run each command once in a separate terminal on the same host. Preserve the output redirection. Start the remaining roles within 40 seconds of the first participant joining.

Manual startup also works with `keygen` and `refresh`. The launcher still manages coordination, the two TALUS auxiliary roles, public output checks, and the local commit. All roles trust the launcher to supply the transaction, session plan, and roster.

## Protocol components

| Component | Responsibility |
| --- | --- |
| [Python launcher](../examples/mpc.py) | Lock the wallet, generate a random session ID, prepare the public plan, start processes, compare results, and verify signatures through Node.js/OpenSSL. |
| [HTTP coordinator](../examples/manager/server.py) | Listen on an ephemeral loopback port. Collect join and readiness digests with per-role tokens. Reject duplicate roles, invalid ordering, and conflicting digests. |
| [Round API](../crates/protocol/src/round.rs) | Validate session, channel, round, sender, and recipient. Reject duplicate frames, misrouted messages, and incomplete rounds. |
| [Local transport](../crates/protocol/src/mesh.rs) | Use Unix sockets in a private temporary directory for broadcasts and directed messages. The HTTP service receives only digests. |
| [Mithril](../crates/protocol/src/mithril.rs) | Run DKG, exchange commitments, reveals, and responses, then verify the signature at each signer. |
| [TALUS](../crates/protocol/src/talus.rs) | Run DKG, refresh, preprocessing, online signing, and aggregation. Auxiliary roles use IDs `n` and `n+1`. |
| [Share store](../crates/protocol/src/store.rs) | Encrypt shares with XChaCha20-Poly1305. Authenticate the backend, threshold, group size, participant ID, public key, generation ID, and epoch. |

The TALUS preprocessor delivers one-time material directly to each signer. Signers send their responses only to the combiner. The combiner returns a valid signature or requests a retry. It keeps rejected candidates private. The two auxiliary roles require separate trust domains. The local example provides no hardware or account isolation.

## State transitions

During refresh, each original member generates a contribution for each recipient. Each recipient prepares a candidate share independently. Every eligible signer subset must produce a valid test signature under the original public key.

The participants persist the new encrypted shares. After the coordinator confirms agreement on the output digest, the launcher atomically replaces `wallet.json` to select the new generation. A failure before that replacement leaves the old generation active.

Before signing, Mithril reserves a range of counters large enough for all retries. The reservation persists even when signing fails.

## Storage and trust assumptions

- `party-i/<generation>.share` contains the encrypted share. `unlock/i.key` contains the plaintext unlock key. Both reside under the wallet root. Keep that directory private and exclude it from uploads and synchronization.
- File locks, epochs, and atomic replacement assume an honest local host. They cannot prevent whole-directory rollback, access by other processes under the same account, or a malicious launcher. Power loss may leave uncommitted files. File deletion cannot guarantee erasure of device or backup copies.
- An old quorum from the same epoch can still sign. Membership changes, threshold changes, recovery of a lost device, and hierarchical derivation are outside this example.
- Keep the HTTP coordinator on loopback. Remote deployments also need independent transaction authorization. TALUS assumes trusted preprocessing and aggregation. The implementation has not undergone an independent audit or validation against malicious participants.

## Solana Edgenet

```sh
# Sign before and after refresh with two temporary wallets, without broadcasting.
python3 research/rotation/demo.py --multiprocess

# Verify the four recorded packets offline.
python3 research/rotation/demo.py --verify tests/fixtures/edgenet-multiprocess.json

# Request 0.01 test SOL and broadcast on the pinned Edgenet cluster.
python3 research/rotation/demo.py --multiprocess --live --receipt new-run.json
```

RPC queries reported `finalized` for all four [recorded transactions](../tests/fixtures/edgenet-multiprocess.json). The packets show that each wallet retained the same sender public key and address. Refresh events, signer IDs, and epochs come from the local run. Offline verification checks the transaction bytes, signatures, and consistency of the recorded data.

| Threshold | Epoch | Signers | Slot | Transaction ID |
| --- | --- | --- | ---: | --- |
| 2/2 | 0 | 0, 1 | 955926 | `6b91534fe66a7613020be86d453103f590d7e62e7cb4570355c8c24672bf30d1` |
| 2/3 | 0 | 0, 1 | 955960 | `a262f1a0d96e14bfac587fa196fdcafc07e89661ac1245e3ae557a309a4cd4a8` |
| 2/2 | 1 | 0, 1 | 955993 | `b406aee49dd9fc5f30b2ee32dca664f862b66cbd314b8d34b30ef19644d8bff0` |
| 2/3 | 1 | 0, 2 | 956053 | `b11d3430d8cb3007729a68bc4da48b8367ffa17984c23696f84048a6a91870fa` |

The `sign --edgenet` command reads a 164-byte v2 System Program transfer from standard input. It validates the group address, instruction, and amount limit, then uses the sender address as the signing context. It returns the complete transaction packet and ID without broadcasting.

## Tests

```sh
cargo test --release --locked --manifest-path crates/protocol/Cargo.toml
python3 -m unittest discover -s tests -p 'test_*.py'
```

The [driver dependency inventory](../crates/protocol/DEPENDENCIES.md) covers the standalone protocol crate. The driver enables the Confium IPC interface and local storage support. The root library leaves local storage disabled by default.
