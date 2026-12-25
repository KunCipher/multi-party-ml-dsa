# ML-DSA-44 share refresh

This experiment replaces signing shares while preserving the group public key, Solana sender address, threshold, and membership. The 2-of-2 and 2-of-3 groups each signed transfers before and after refresh on [Solana Edgenet](https://edgenet.solana.com/). The 3-of-5 group was tested locally.

**Use disposable wallets only.** The default simulator runs every participant and all preprocessing for a wallet in one process. It uses Confium's Shamir shares and TALUS signing. The main library uses Mithril. The two share formats are incompatible, and the experiment creates new wallets without importing or migrating existing ones.

## Reproduce the experiment

Follow the [build prerequisites](../../README.md#quick-start), then run these commands from `research/rotation`. Use Rust 1.95 or later, Python 3.9 or later, and Node.js 24.24 or a compatible release with ML-DSA support. Cargo downloads dependencies on the first build.

```sh
python3 ../../scripts/prepare.py
cargo test --release --locked
python3 demo.py --verify edgenet.json
python3 demo.py
```

1. The Rust tests refresh each group twice, exercise every valid quorum, and check mixed epochs and failed transitions.
2. The receipt verifier uses the main project's Solana packet parser and Node.js/OpenSSL to check the signatures, sender addresses, and 1,312-byte group public keys. Offline verification cannot establish whether a node still retains the transactions.
3. The simulator creates two new wallets and signs four transfers offline.

The default mode runs in one process. To exercise the same payment sequence across processes, use `python3 demo.py --multiprocess` for [Unix sockets](../../docs/party-protocol.md) or `python3 demo.py --network` for [mutually authenticated TLS through a TCP relay](../../docs/network.md).

### Broadcast test transactions

The live run requires `curl` and a working faucet. It checks the Edgenet genesis hash, requests 0.01 test SOL, and broadcasts four transfers. A genesis hash mismatch stops the run. Temporary shares are unavailable after the processes exit.

```sh
python3 demo.py --live --receipt new-run.json
```

## Recorded Edgenet transfers

The [receipt](edgenet.json) includes four complete packets, participant IDs, fees, and balances.

| Wallet | Threshold | Sender address |
| --- | --- | --- |
| A | 2-of-2 | `5pCSzEoGYB2UMWZp37fQBkbVLZwTP2n6jDqoRwEK6JUh` |
| B | 2-of-3 | `7z3RNp7eAjCo2uPwrCFvodivbbumjuT2rz2CZCnEdtbm` |

| Threshold | Epoch | Local signers | Test SOL | Slot | Transaction ID |
| --- | --- | --- | ---: | ---: | --- |
| 2/2 | 0 | 0, 1 | 0.003 | 950552 | `ff9c459bd2c2db1934a696934267ee91643bc963b6d39885c3942a6dd596d61e` |
| 2/3 | 0 | 0, 1 | 0.001 | 950582 | `968379d40e4d0caf282509d940b37eea341d489d2b69701c0172e7526808d51e` |
| 2/2 | 1 | 0, 1 | 0.002 | 950613 | `e6ef45e7b13606a06fe3a0a03a7e26c948959cdc8e48c8eed84372422aa477b6` |
| 2/3 | 1 | 0, 2 | 0.0015 | 950643 | `f738ea92ced03aae833204c8ea4f23415b4c457aa7df238ef762e194c072cfb2` |

Both `getTransaction` and `getSignatureStatuses` reported finality for all four transactions. Refresh took place locally and required no asset transfer. The transaction packets establish the public key, address, and signature. Evidence of the threshold, signer IDs, epoch, and refresh operation comes from the local execution records.

## Refresh procedure

1. The [controller](src/lib.rs) creates a new group with Confium's in-process dealerless DKG simulator. The external API numbers participants from zero. The library numbers them from one.
2. The [refresh module](https://github.com/confium/confium/blob/1f9992daed39c9730b4980af5472ade6612b485c/crates/confium-tc-ml-dsa/src/refresh.rs) generates contributions for the new epoch. The [TALUS adaptation](../../patches/confium-tc-ml-dsa-0.10.22.patch) applies them to the signing shares, checks the group parameters and senders, and confirms that every share changed. This procedure never imports a complete private key.
3. Every eligible subset signs a test message with the candidate shares. The message binds the public key, threshold, group size, epoch, and signer set. The test uses a dedicated FIPS 204 context and verifies against the original public key. Any failure leaves the active group intact.
4. After all checks pass, the controller replaces the active group in memory. The library's `Drop` implementation attempts to clear the old objects. Payment signatures use the sender address as their context. Each request must specify the current epoch and consumes fresh preprocessing material.

## Limitations

- Tests reject shares mixed across epochs or candidate groups, stale epochs, and missing participants. A retained quorum of matching old shares can still sign new messages. **Share refresh cannot revoke an already compromised quorum.**
- Refresh requires every original member. Replacing a participant, changing the threshold, and reconstructing a missing share are unsupported.
- The single-process simulator can access every share. It keeps the epoch in memory and provides no cross-device authentication, private delivery, malicious contribution checks, durable commit, rollback protection, backup erasure, or device revocation. A deployment must isolate preprocessing according to the protocol's trust model.
- The adaptation has not undergone an independent audit. Review the [Confium security notes](https://github.com/confium/confium/blob/1f9992daed39c9730b4980af5472ade6612b485c/crates/confium-tc-ml-dsa/SECURITY.md) and the [TALUS paper](https://arxiv.org/abs/2603.22109). The paper does not validate these implementation changes.

## Source and local changes

This experiment uses a separate Cargo manifest and lockfile. See the [dependency inventory](DEPENDENCIES.md). The upstream [confium-tc-ml-dsa 0.10.22](https://docs.rs/confium-tc-ml-dsa/0.10.22/confium_tc_ml_dsa/) crate uses the [BSD-2-Clause license](../../licenses/confium-tc-ml-dsa.md). The [preparation script](../../scripts/prepare.py) verifies the published archive and applies the local patch outside the checkout.

| Source | Identifier |
| --- | --- |
| Upstream commit | [1f9992d](https://github.com/confium/confium/tree/1f9992daed39c9730b4980af5472ade6612b485c/crates/confium-tc-ml-dsa) |
| SHA-256 of the published crate | `d9384ebe080f40addc6ce943466e038963240a846a18deb71e7ed59f565af534` |

The single-process changes in `refresh.rs` and `talus.rs` reuse internal vector updates, clear temporary contributions, and adapt refresh to DKG-generated shares. The protocol driver enables the [IPC adapter](../../patches/ipc.rs) through the `local-ipc` feature for directed message encoding, local storage, and per-participant contributions. The single-process build leaves that feature disabled.
