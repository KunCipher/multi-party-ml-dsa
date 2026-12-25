# KunCipher · Multi-Party ML-DSA

A Rust research implementation of threshold ML-DSA-44. A group of `n` participants establishes a shared public key. Any authorized subset of `t` participants can jointly produce one standard signature. A verifier needs the group public key, the message, the signing context, and the signature. The participant list stays off chain.

[BSC Chapel wallet](research/chapel/README.md) · [EVM and Solana compatibility](docs/evm-compatibility.md) · [Local protocol](docs/party-protocol.md) · [Network deployment](docs/network.md) · [Share refresh](research/rotation/README.md) · [Wallet recovery research](docs/hd-wallet-research.md)

> [!WARNING]
> Research software for disposable test wallets. The protocol adaptations have not undergone an independent security audit. Network tests used separate processes on one host. Do not use real assets.

## Protocol support

| Backend | Thresholds | Key generation and signing | Share refresh |
| --- | --- | --- | --- |
| [Mithril](src/threshold.rs) | `2 ≤ t ≤ n ≤ 6` | Distributed key generation (DKG) and interactive signing | Unsupported |
| [Confium TALUS](research/rotation/README.md) | 2-of-2, 2-of-3, 3-of-5 | DKG and signing with a trusted preprocessor and a separate combiner | All original participants, same public key and threshold |

Both backends produce a 1,312-byte group public key and a 2,420-byte ML-DSA-44 signature. Each uses its own share format. Create a separate wallet for each backend. A quorum of old shares from the same epoch can still sign after a refresh.

The separate [approval example](examples/approval.rs) uses two independent ML-DSA-65 keys and produces two signatures. The [EVM interoperability experiment](docs/evm-compatibility.md#threshold-verification-results) tests threshold ML-DSA-44 and ML-DSA-65 in one process. The persistent wallet drivers and Solana examples use ML-DSA-44.

## Quick start

Run the examples from the repository root on macOS or Linux. For the complete suite, install Rust 1.95 or later, a C toolchain, CMake, Python 3.9 or later, and Node.js with ML-DSA context and raw public key support. The tested environment used Node.js 24.24.0 and OpenSSL 3.5.10. Install Git and curl. The first build downloads dependencies.

Run `python3 scripts/prepare.py` once per checkout and after changes to the [dependency patches](patches/README.md). It verifies the two upstream crate archives and prepares the patched dependencies outside the repository.

```sh
# Prepare the pinned dependencies.
python3 scripts/prepare.py

# Run the in-process Mithril examples for 2-of-2 and 3-of-5.
cargo run --release --locked --example threshold

# Run a 2-of-3 TALUS wallet over mutually authenticated TLS on loopback.
python3 examples/network/cluster.py

# Verify the four recorded network-mode transfers offline.
python3 research/rotation/demo.py --verify tests/fixtures/edgenet-network.json
```

The network example signs with participants 0 and 1, refreshes all three shares, then signs with participants 0 and 2. The public key and address stay the same. The [deployment guide](docs/network.md) describes the role assignments, certificate enrollment, and recovery procedure.

### Keep a wallet across process restarts

The [local driver](examples/mpc.py) uses Unix sockets for peer traffic and a loopback HTTP service for coordination. The following commands leave a test wallet in `$WALLET`. Keep that directory private. It contains the unlock keys for every participant.

```sh
WALLET=$(mktemp -d)
python3 examples/mpc.py --root "$WALLET" keygen --backend talus --t 2 --n 3
printf 'payment-1' | python3 examples/mpc.py --root "$WALLET" sign --active 0,1 --epoch 0
python3 examples/mpc.py --root "$WALLET" refresh --epoch 0
printf 'payment-2' | python3 examples/mpc.py --root "$WALLET" sign --active 0,2 --epoch 1
```

See the [local protocol guide](docs/party-protocol.md) for manual startup, the storage layout, and the commit procedure.

## Mithril signing flow

The [Rust example](examples/threshold.rs) models a device and server signing together, then demonstrates a five-member group with signers 0, 2, and 4.

1. `Group::simulate(t, n)` runs DKG in one process and returns the public group information and participant objects.
2. `Group::sign_local` takes the message and exactly `t` participants. It orders them by ID and creates a fresh session ID for each attempt.
3. Each participant runs `commit`, `reveal`, and `respond` in sequence, checking incoming messages and consuming each round's state.
4. `Attempt::finish` combines the public responses and verifies the result with [RustCrypto ml-dsa](https://docs.rs/ml-dsa/0.1.3/ml_dsa/). Applications can call `threshold::verify` independently.

### Run a single ceremony in separate processes

The [launcher](examples/ceremony.py) starts one [Rust process](examples/party/main.rs) per participant. The processes communicate over [Unix sockets](crates/protocol/src/mesh.rs) in a private temporary directory. IDs start at zero. The length of `--active` sets the threshold for the new group.

```sh
python3 examples/ceremony.py --n 2 --active 0,1
python3 examples/ceremony.py --n 3 --active 0,2
python3 examples/ceremony.py --n 5 --active 0,2,4
```

| Phase | Participants | Completion condition |
| --- | --- | --- |
| Setup | All `n` | Agree on the roster and session context. |
| DKG | All `n` | Exchange commitments, random contributions, private messages, and public data. Match transcript digests and group keys. |
| Selection | Selected `t` | Check the exact message bytes. The other processes exit. |
| Signing | Selected `t` | Validate commitments, reveals, and responses. Use a fresh session ID on each retry. |
| Aggregation | Each signer | Verify the signature independently and return the same result. |
| Verification | Launcher | Check identities, public keys, and outputs, then verify with Node.js and OpenSSL. |

The launcher discards shares on exit. For an offline payment example, run `python3 examples/joint_mldsa.py --n 3 --active 0,2`. The in-memory ledger derives an account from the group public key, checks input ownership, amount, network, and signature, and consumes the input to prevent replay. The account ID and transaction hash are local to the simulation.

## Solana Edgenet

Two groups generated independent keys locally and used them to authorize transfers on the [Edgenet test cluster](https://edgenet.solana.com/). Wallet A sent 0.003 test SOL to B. Participants 0 and 2 of wallet B signed a return transfer of 0.001 test SOL. Each transaction carried one ML-DSA-44 signature and incurred a fee of 5,000 lamports.

| Sender | Transaction ID | Slot | Recorded status |
| --- | --- | ---: | --- |
| A (2-of-2) | `8d3982a277e81b0c910f5c49d743303530c8f25f3680b4a92338405199c5a7b4` | 917396 | finalized |
| B (2-of-3) | `5cc9e0911e1f2acab9007ad1615a0ad844ea55f7207fc7b7726a70389327ea18` | 917446 | finalized |

The [receipt](tests/fixtures/edgenet.json) includes transaction bytes, addresses, fees, and balances. Offline verification recomputes transaction IDs and addresses and checks signatures. Finality reflects the RPC response at the time of the run. The cluster can reset. These results apply to Edgenet only.

### Address derivation and transaction encoding

1. The [address implementation](examples/party/solana.rs) follows [SIMD-0759](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0759-typed-transaction-signers.md) and the [Edgenet SDK](https://github.com/blueshift-gg/solana-sdk/blob/68650ae75301f169e060698457594c9339b1bb4f/typed-signature/src/lib.rs). It derives a System Program address and canonical bump from `typed-signer`, the type byte `0x01`, and the SHA-256 digest of the group public key.
2. Each signer accepts one System Program transfer from that address, up to 0.01 test SOL. The signers sign the raw v2 message using the 32-byte sender address as the FIPS 204 context. The [local Mithril changes](patches/README.md#mithril) support this nonempty context.
3. The packet contains the message, signer type, bump, group public key, and signature. RustCrypto and Node.js/OpenSSL verify the signature independently. The transaction ID is the hexadecimal encoding of `BLAKE3("solana-tx-message-v1" || message)`.

```sh
# Generate two temporary wallets and verify the transfers offline.
python3 examples/solana_edgenet.py
python3 tests/test_solana.py

# Request test funds and broadcast two transactions on Edgenet.
python3 examples/solana_edgenet.py --live --receipt edgenet-run.json
```

The [live example](examples/solana_edgenet.py) checks the genesis hash, requests 0.01 test SOL from the faucet, simulates each transaction with signature verification enabled, and broadcasts it. It waits for finalization through `getTransaction` and compares the packet and balance changes. A cluster reset requires a fresh review of the protocol and genesis hash. The launcher supplies the recipient and discards all shares on exit. A wallet deployment must independently authorize the recipient and amount.

## Tests

```sh
cargo test --locked
cargo test --release --locked --test threshold -- --include-ignored
cargo test --release --locked -- --include-ignored
cargo test --release --locked --manifest-path crates/protocol/Cargo.toml
cargo test --release --locked --manifest-path research/rotation/Cargo.toml
python3 -m unittest discover -s tests -p 'test_*.py'
```

The exhaustive threshold test covers 99 signer subsets across 15 configurations. Negative cases include insufficient participants, duplicate IDs, group mismatches, modified messages, and session reuse. The interoperability tests verify 2-of-2, 2-of-3, and 3-of-5 signatures in Node.js and verify Node.js signatures in Rust.

## Research and provenance

The Mithril backend uses the MIT-licensed [threshold-ml-dsa 0.5.1](https://docs.rs/crate/threshold-ml-dsa/0.5.1) implementation for DKG and signing. The library defines the DKG messages and checks. KunCipher manages participant selection, round state, coordination, and cross-library verification.

- Sofía Celi, Rafael del Pino, Thomas Espitau, Guilhem Niot, and Thomas Prest. [Efficient Threshold ML-DSA](https://www.usenix.org/conference/usenixsecurity26/presentation/celi), USENIX Security 2026. [IACR ePrint 2026/013](https://eprint.iacr.org/2026/013) and [Mithril project overview](https://csrc.nist.gov/presentations/2026/mpts2026-3b7).
- [NIST FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) defines ML-DSA and the verification interface.
- [Share refresh experiment](research/rotation/README.md) documents the Confium adaptation, its assumptions, and its test evidence.
- [Hierarchical derivation and device recovery](docs/hd-wallet-research.md) records the recovery experiments. The wallet examples do not implement HD derivation.
- Dependency inventories cover the [root crate](DEPENDENCIES.md), [protocol driver](crates/protocol/DEPENDENCIES.md), and [refresh experiment](research/rotation/DEPENDENCIES.md).
