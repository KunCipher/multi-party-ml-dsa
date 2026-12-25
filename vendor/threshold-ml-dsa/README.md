# threshold-ml-dsa 0.5.1

This directory contains the source from [crates.io](https://crates.io/crates/threshold-ml-dsa/0.5.1) and the original [MIT license and copyright notice](LICENSE).

| Source | Identifier |
| --- | --- |
| Upstream commit | [e9c677c](https://github.com/lattice-safe/threshold-ml-dsa/tree/e9c677c4f39d479192d9df82da15ea94b9828c1b) |
| SHA-256 of the published crate | `42ce67c2c040e41727eb17b72e7324e11b0cf9001f23a3cbc148f9633ebe3c2b` |

## Local changes

- [sign.rs](src/sign.rs) and [coordinator.rs](src/coordinator.rs) accept a FIPS 204 context when computing the message digest, running signing rounds, checking public messages, aggregating responses, and verifying the signature. Existing entry points retain the empty context.
- [rss.rs](src/rss.rs) adds `matches_group` so each participant can check the public key in a decrypted share against the expected group.
- [Cargo.toml](Cargo.toml) omits benchmark targets that are absent from this distribution.

The distributed key generation implementation is unchanged. The local modifications have not undergone an independent security audit.
