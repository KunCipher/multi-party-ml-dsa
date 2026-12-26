# Dependency patches

KunCipher tracks only the changes required by its protocol adapters. Cargo resolves the exact versions declared in the manifests. The `[patch.crates-io]` entries point to an ignored `.deps` symlink. The symlink targets a directory under `$CARGO_HOME/kuncipher/multi-party-ml-dsa`, outside the checkout. The default Cargo home is `~/.cargo`.

## Prepare a checkout

Run from the repository root before using Cargo, the examples, or an IDE. Repeat after a patch or the preparation tool changes.

```sh
cargo run --locked --manifest-path tools/prepare/Cargo.toml
cargo test --workspace --release --locked
```

The [preparation tool](../tools/prepare/src/main.rs) checks Cargo's archive cache first. It downloads missing packages from crates.io over HTTPS, verifies the SHA-256 digest of each archive, extracts a separate copy, and applies the local changes with Git. It leaves Cargo's registry sources untouched. The cache key covers the tool source, pinned versions, archive digests, patch files, and IPC adapter.

For a disconnected build, first cache the archives and Cargo dependencies for the workspace and bootstrap tool on a connected machine. Then use `cargo run --offline --locked --manifest-path tools/prepare/Cargo.toml -- --offline` and Cargo's `--offline --locked` flags. A missing or invalid archive stops offline preparation.

## Mithril

[threshold-ml-dsa 0.5.1](https://crates.io/crates/threshold-ml-dsa/0.5.1) · [Upstream commit](https://github.com/lattice-safe/threshold-ml-dsa/tree/e9c677c4f39d479192d9df82da15ea94b9828c1b) · [MIT license](../licenses/threshold-ml-dsa.txt)

Archive SHA-256: `42ce67c2c040e41727eb17b72e7324e11b0cf9001f23a3cbc148f9633ebe3c2b`

The [Mithril patch](threshold-ml-dsa-0.5.1.patch) adds FIPS 204 context support to signing, public message checks, aggregation, and final verification. Existing entry points retain the empty context. The `matches_group` method checks the public key associated with a decrypted share. DKG remains unchanged.

## Confium

[confium-tc-ml-dsa 0.10.22](https://crates.io/crates/confium-tc-ml-dsa/0.10.22) · [Upstream commit](https://github.com/confium/confium/tree/1f9992daed39c9730b4980af5472ade6612b485c/crates/confium-tc-ml-dsa) · [BSD-2-Clause license](../licenses/confium-tc-ml-dsa.md)

Archive SHA-256: `d9384ebe080f40addc6ce943466e038963240a846a18deb71e7ed59f565af534`

The [Confium patch](confium-tc-ml-dsa-0.10.22.patch) adapts refresh to TALUS shares and exposes the [IPC adapter](ipc.rs) under the `local-ipc` feature. The [refresh experiment](../crates/rotation/README.md) documents the trust assumptions. Neither patch has undergone an independent security audit.

## Updating dependencies

Use a normal Cargo dependency whenever upstream provides the required API. For a patched dependency, review the new upstream release, update its exact version and archive digest, and regenerate the minimal patch against that release. Remove any changes that upstream has adopted. Verify all workspace packages, the interoperability tests, and the recorded transaction packets before merging.
