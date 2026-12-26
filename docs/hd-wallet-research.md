# Hierarchical derivation and device recovery for threshold ML-DSA-44 wallets

KunCipher research note · 26 December 2026 · `threshold-ml-dsa` 0.5.1 and the Solana Edgenet v2 examples in this repository

## Findings

The experiments reproduced a wallet address when all participants supplied their original key generation inputs. With one participant missing from a 2-of-3 group, the existing DKG procedure stopped. In a separate experiment, any two unused shares restored from per-account backups could sign under the original group key.

For a wallet implementation, generate independent accounts with DKG, back up each participant's encrypted share, and allocate receiving addresses from a verified pool. The open research question is whether **any two participants can recover historical child accounts using only their initial backups and public information** after the third participant becomes permanently unavailable.

| Requirement | Evidence | Remaining work |
| --- | --- | --- |
| Reuse one receiving address | A fixed group public key reproduces the canonical address. | Preserve the ability to sign for that address. |
| Isolate account keys | A separate DKG creates an independent key for each account. | Persist shares, maintain the account directory, and confirm backups. |
| Minimize manual backups during device replacement | Two unused, serialized shares restored signing capability. | Automate encryption and upload, protect against rollback, and retain per-account backup files. |
| Recover from root material alone | Fixing every participant's initial test inputs reproduced the group public key. | Specify and review threshold derivation, recovery with an absent participant, and path discovery. |
| Derive new public keys from one server-side extended public key | The ML-DSA-44 constructions reviewed here do not provide this capability. | Precompute a finite address pool and replenish it as needed. |

## Scope of the specifications and papers

- [BIP32](https://bips.dev/32/) allows a holder of an extended public key to derive non-hardened child public keys. Hardened derivation requires private material. A path encodes a hierarchy and indices. Reproducing addresses across implementations also requires a common derivation algorithm.
- [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final), Algorithm 6, generates an ML-DSA key pair from a 32-byte input. The public key contains rounded information, so the elliptic-curve technique of adding an offset to a parent public key does not carry over directly. The standard defines key generation and verification. Hierarchical trees and threshold backups fall outside its scope.
- [Lattice HD Wallets, Sections 4 and 5](https://opencryptology.org/2026/380/text) and the [authors' prototype](https://github.com/p-11/lattice-hd-wallets) describe two constructions. Their ML-DSA construction supports hardened derivation using parent private material and a chain code. Raccoon-G supports public derivation but requires a different verifier. Edgenet's ML-DSA-44 transaction format cannot directly use it. The single-holder construction leaves the multiparty protocol unspecified.
- The [Mithril paper](https://www.usenix.org/conference/usenixsecurity26/presentation/celi) and [NIST threshold project submission](https://csrc.nist.gov/csrc/media/Projects/threshold-cryptography/documents/TCall-1/Mithril-PW01.pdf) discuss threshold signing, DKG, and sharing an existing secret key. The [upstream implementation](https://github.com/lattice-safe/threshold-ml-dsa/blob/e9c677c4f39d479192d9df82da15ea94b9828c1b/src/dkg.rs) distinguishes the trusted-dealer proof from the informal DKG security argument. The repeated DKG experiment below has no established security proof.
- [SIMD-0759](https://github.com/solana-foundation/solana-improvement-documents/blob/main/proposals/0759-typed-transaction-signers.md), reviewed at the Idea stage, proposes hashing a domain-separated wallet seed with SHA-256 to obtain standard key generation input. Validators check the relationship between the public key, address, and signature. The public key does not reveal the key generation procedure. **On-chain verification and seed recovery are separate interoperability requirements.**
- The [Solana PQ Key Registry protocol](https://github.com/solana-program/pq-key-registry/blob/main/docs/PROTOCOL.md) defines a separate derivation rule based on the original wallet seed and algorithm ID. Its public key import path accommodates threshold wallets without a single seed. A recovery implementation must distinguish the registry rules from the SIMD-0759 rules.

### Multiple addresses under one public key

SIMD-0759 allows different valid bump values to yield multiple addresses for one public key and recommends the canonical bump. The [address implementation](../crates/solana/src/lib.rs) uses that canonical value and binds the sender address into the verification context. Alternative bumps share signing authority and require separate balance tracking. They provide no account key isolation. Keep the bump separate from the HD account index.

## Offline experiments

The [integration tests](../crates/solana/tests/hd_research.rs) simulate the parties in one process. All deterministic inputs are public test data. The deterministic random number generator is a development dependency. Normal key generation, signing, and live examples use operating system randomness. These experiments requested no funds and broadcast no transactions.

| Experiment | Controls | Observed result |
| --- | --- | --- |
| Standard and threshold seed APIs | Process a 32-byte seed once under the SIMD-0759 rule and supply identical bytes to RustCrypto and `rss::keygen_from_seed`. | For 2-of-2, 2-of-3, and 3-of-5, the threshold keys and addresses differed from the standard outputs. Repeating the same configuration reproduced its result. Changing the threshold configuration could change the address. |
| Fixed DKG context | Hold the context and group parameters constant. Generate fresh random inputs for every party. | All three configurations produced new addresses. |
| Repeated key generation inputs | Fix each participant's round-zero test stream, ID, and context. Use fresh private randomness in round two and fresh signing sessions. | Both 2-of-2 and 2-of-3 reproduced the key and address and signed an offline-verifiable v2 transfer. Changing the index or one participant's input changed the address. |
| One missing participant | Supply only two round-zero commitments to the 2-of-3 DKG. | The round-one sender check rejected the incomplete set. This result applies to the existing DKG replay procedure. |
| Restored account shares | Drop the original participant objects. Omit each of IDs 0, 1, and 2 in turn. Restore two unused serialized shares and the public group information. | All three pairs produced valid signatures under the original group public key. A single share was insufficient. See the [recovery unit tests](../crates/core/src/threshold.rs). |

The [threshold seed API](https://github.com/lattice-safe/threshold-ml-dsa/blob/e9c677c4f39d479192d9df82da15ea94b9828c1b/src/rss.rs) returns every share to a single caller. That caller acts as a trusted dealer and retains full signing capability even behind an authenticated gateway. The dealerless DKG flow produces no master seed that a conventional wallet can import.

The account indices in these tests are public labels. Fixed test streams isolate the inputs that affect an address. Never use them for wallet key generation. The tests pin SHA-256 digests of two public keys to detect encoding changes during dependency upgrades. Reproducibility here means recovering the public key and signing capability. Secret state and signature bytes can vary.

### Reproduce the results

Follow the [build prerequisites](../README.md#quick-start), then run from the repository root.

```sh
cargo test --release --locked -p kuncipher-solana --test hd_research -- --nocapture
cargo test --release --locked -p multi-party-ml-dsa --lib recovery_tests
```

## Proposed wallet architecture

### Automate per-account backups

Consider a 2-of-3 wallet with a device, a server, and an independent recovery provider. Each party manages its own recovery key. On account creation, each party automatically encrypts and backs up its own share. After device replacement, the user authenticates independently, retrieves and decrypts the device backup, and checks the public key, address, and version before signing with the server.

**Losing all corresponding ciphertexts makes the recovery key alone insufficient to restore child accounts.**

Use an independent data encryption key and authenticated encryption for each backup object. Protect the data key through the participant's key management system. Bind the wallet ID, protocol version, threshold, participant identity, account index, public key digest, and backup version as authenticated data. Keep administrative domains separate so no one domain can decrypt two parties' shares. See [NIST SP 800-57 Part 1](https://csrc.nist.gov/pubs/sp/800/57/pt1/r5/final) and the [OWASP Cryptographic Storage Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Cryptographic_Storage_Cheat_Sheet.html).

The following measurements cover serialized share bytes per participant. Estimates exclude encryption envelopes, database indexes, earlier versions, and replicas.

| Threshold | One account | 10,000 accounts |
| --- | ---: | ---: |
| 2-of-2 | 2,182 bytes | 20.8 MiB |
| 2-of-3 | 4,231 bytes | 40.3 MiB |
| 3-of-5 | 12,427 bytes | 118.5 MiB |

### Allocate addresses while the device is offline

Generate batches of independent accounts when all parties are available. Admit an address to the pool only after each party confirms the group public key, address, and successful backup. The receiving service keeps an authenticated public directory, allocates addresses idempotently by order ID, and updates inventory atomically. Stop allocating when the pool is empty and request replenishment.

Protect the directory against substitution and rollback. Clients must independently verify control of the receiving address. Restrict directory queries because the directory can reveal links between accounts.

### Preserve signing state across device changes

The [participant implementation](../crates/core/src/threshold.rs) uses `InMemoryNonceGuard`. The [nonce interface](https://github.com/lattice-safe/threshold-ml-dsa/blob/e9c677c4f39d479192d9df82da15ea94b9828c1b/src/nonce.rs) requires durable implementations to persist a reservation before returning. Serializing a raw share omits the reservation history. The [local protocol driver](party-protocol.md#state-transitions) reserves counters locally, but a device migration still needs monotonic state, retirement of the previous device, and single-writer enforcement.

Reject stale versions, identity mismatches, modified ciphertexts, and concurrent signing instances. Never resume an unfinished signing round from a snapshot. The restoration tests cover unused shares only.

## Acceptance criteria for threshold HD recovery

Choose the compatibility target first. Conventional Solana seed recovery requires byte-for-byte agreement with the specified public key generation procedure and a way to execute that procedure jointly while producing compatible shares. A KunCipher-specific format can target on-chain signature compatibility while maintaining its own recovery tooling, versioned encoding, and test vectors.

| Criterion | Required evidence |
| --- | --- |
| Root backups | Back up every participant's root material before creating account 0. Create accounts 1 and 2 later, remove all child shares, and recover all accounts from the original backups. |
| Availability | Demonstrate recovery and signing with each pair in a 2-of-3 group while the third party remains permanently offline. Test new account creation separately. |
| Account discovery | Specify wallet ID, network, algorithm, configuration version, path encoding, and the highest allocated index. A zero balance cannot establish that an account was never used. |
| Secret isolation | No participant, coordinator, or backup domain can sign alone. Define the impact of child account exposure, participant replacement, and root backup revocation. |
| State continuity | Validate fixed vectors across versions and devices. Keep signing randomness independent of derivation material. Test restarts, stale snapshots, concurrent restores, and interrupted retries. |
| Recovery cost and review | Account for the size and update frequency of public data. Count any per-account secret helper data as incremental backups. Obtain independent protocol review before and after simulation. |

The first research milestone is recovery of historical accounts by any two members of a 2-of-3 group without centralizing all shares. Extended public key compatibility remains unproven.
