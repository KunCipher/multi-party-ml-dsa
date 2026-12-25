# Rust dependency licenses

The root crate depends directly on `ml-dsa`, `threshold-ml-dsa`, and `rand_core`. Examples and tests also use `rand_chacha`, `serde`, `serde_json`, `zeroize`, `solana-address`, `sha2`, and `blake3`. See the [Mithril source and local changes](vendor/threshold-ml-dsa/README.md).

This inventory lists the 88 third-party packages resolved from the local `Cargo.lock` by `cargo metadata --locked --format-version 1`, including platform-specific dependencies. The license expressions come from package metadata. Review the original license texts, copyright notices, and attribution requirements for the components you distribute.

| Package | Version | Declared license |
| --- | --- | --- |
| [allocator-api2](https://crates.io/crates/allocator-api2/0.2.22) | 0.2.22 | `MIT OR Apache-2.0` |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.9) | 0.7.9 | `MIT OR Apache-2.0` |
| [autocfg](https://crates.io/crates/autocfg/1.5.2) | 1.5.2 | `Apache-2.0 OR MIT` |
| [base64ct](https://crates.io/crates/base64ct/1.8.3) | 1.8.3 | `Apache-2.0 OR MIT` |
| [blake3](https://crates.io/crates/blake3/1.8.9) | 1.8.9 | `CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception` |
| [block-buffer](https://crates.io/crates/block-buffer/0.10.4) | 0.10.4 | `MIT OR Apache-2.0` |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.3) | 0.12.3 | `MIT OR Apache-2.0` |
| [cc](https://crates.io/crates/cc/1.16.0) | 1.16.0 | `MIT OR Apache-2.0` |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | `MIT OR Apache-2.0` |
| [cmov](https://crates.io/crates/cmov/0.5.4) | 0.5.4 | `Apache-2.0 OR MIT` |
| [const-oid](https://crates.io/crates/const-oid/0.10.3) | 0.10.3 | `Apache-2.0 OR MIT` |
| [constant_time_eq](https://crates.io/crates/constant_time_eq/0.6.2) | 0.6.2 | `CC0-1.0 OR MIT-0 OR Apache-2.0` |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.2.17) | 0.2.17 | `MIT OR Apache-2.0` |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.2) | 0.3.2 | `MIT OR Apache-2.0` |
| [crypto-common](https://crates.io/crates/crypto-common/0.1.7) | 0.1.7 | `MIT OR Apache-2.0` |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | `MIT OR Apache-2.0` |
| [ctutils](https://crates.io/crates/ctutils/0.4.9) | 0.4.9 | `Apache-2.0 OR MIT` |
| [curve25519-dalek-derive](https://crates.io/crates/curve25519-dalek-derive/0.1.1) | 0.1.1 | `MIT/Apache-2.0` |
| [der](https://crates.io/crates/der/0.8.3) | 0.8.3 | `Apache-2.0 OR MIT` |
| [digest](https://crates.io/crates/digest/0.10.7) | 0.10.7 | `MIT OR Apache-2.0` |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | `MIT OR Apache-2.0` |
| [dilithium-rs](https://crates.io/crates/dilithium-rs/0.2.0) | 0.2.0 | `MIT` |
| [ed25519](https://crates.io/crates/ed25519/2.2.3) | 2.2.3 | `Apache-2.0 OR MIT` |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | `Apache-2.0 OR MIT` |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.18) | 0.1.18 | `MIT OR Apache-2.0` |
| [five8](https://crates.io/crates/five8/1.0.0) | 1.0.0 | `MIT` |
| [five8_const](https://crates.io/crates/five8_const/1.0.0) | 1.0.0 | `MIT` |
| [five8_core](https://crates.io/crates/five8_core/1.0.0) | 1.0.0 | `MIT` |
| [foldhash](https://crates.io/crates/foldhash/0.1.5) | 0.1.5 | `Zlib` |
| [generic-array](https://crates.io/crates/generic-array/0.14.7) | 0.14.7 | `MIT` |
| [getrandom](https://crates.io/crates/getrandom/0.2.17) | 0.2.17 | `MIT OR Apache-2.0` |
| [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.4.4 | `MIT OR Apache-2.0` |
| [hashbrown](https://crates.io/crates/hashbrown/0.15.5) | 0.15.5 | `MIT OR Apache-2.0` |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.16) | 0.4.16 | `MIT OR Apache-2.0` |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | `MIT OR Apache-2.0` |
| [keccak](https://crates.io/crates/keccak/0.1.6) | 0.1.6 | `Apache-2.0 OR MIT` |
| [keccak](https://crates.io/crates/keccak/0.2.2) | 0.2.2 | `Apache-2.0 OR MIT` |
| [libc](https://crates.io/crates/libc/0.2.192) | 0.2.192 | `MIT OR Apache-2.0` |
| [libm](https://crates.io/crates/libm/0.2.16) | 0.2.16 | `MIT` |
| [memchr](https://crates.io/crates/memchr/2.8.4) | 2.8.4 | `Unlicense OR MIT` |
| [ml-dsa](https://crates.io/crates/ml-dsa/0.1.3) | 0.1.3 | `Apache-2.0 OR MIT` |
| [module-lattice](https://crates.io/crates/module-lattice/0.2.7) | 0.2.7 | `Apache-2.0 OR MIT` |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | `MIT OR Apache-2.0` |
| [pkcs8](https://crates.io/crates/pkcs8/0.11.0) | 0.11.0 | `Apache-2.0 OR MIT` |
| [ppv-lite86](https://crates.io/crates/ppv-lite86/0.2.21) | 0.2.21 | `MIT OR Apache-2.0` |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | `MIT OR Apache-2.0` |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | `MIT OR Apache-2.0` |
| [r-efi](https://crates.io/crates/r-efi/7.2.0) | 7.2.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` |
| [rand_chacha](https://crates.io/crates/rand_chacha/0.3.1) | 0.3.1 | `MIT OR Apache-2.0` |
| [rand_core](https://crates.io/crates/rand_core/0.10.1) | 0.10.1 | `MIT OR Apache-2.0` |
| [rand_core](https://crates.io/crates/rand_core/0.6.4) | 0.6.4 | `MIT OR Apache-2.0` |
| [rustc_version](https://crates.io/crates/rustc_version/0.4.1) | 0.4.1 | `MIT OR Apache-2.0` |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | `MIT OR Apache-2.0` |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | `MIT OR Apache-2.0` |
| [serde](https://crates.io/crates/serde/1.0.230) | 1.0.230 | `MIT OR Apache-2.0` |
| [serde_core](https://crates.io/crates/serde_core/1.0.230) | 1.0.230 | `MIT OR Apache-2.0` |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.230) | 1.0.230 | `MIT OR Apache-2.0` |
| [serde_json](https://crates.io/crates/serde_json/1.0.157) | 1.0.157 | `MIT OR Apache-2.0` |
| [sha2](https://crates.io/crates/sha2/0.10.9) | 0.10.9 | `MIT OR Apache-2.0` |
| [sha2](https://crates.io/crates/sha2/0.11.0) | 0.11.0 | `MIT OR Apache-2.0` |
| [sha2-const-stable](https://crates.io/crates/sha2-const-stable/0.1.0) | 0.1.0 | `MIT OR Apache-2.0` |
| [sha3](https://crates.io/crates/sha3/0.10.9) | 0.10.9 | `MIT OR Apache-2.0` |
| [shake](https://crates.io/crates/shake/0.1.0) | 0.1.0 | `MIT OR Apache-2.0` |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | `MIT OR Apache-2.0` |
| [signature](https://crates.io/crates/signature/2.2.0) | 2.2.0 | `Apache-2.0 OR MIT` |
| [signature](https://crates.io/crates/signature/3.0.0) | 3.0.0 | `Apache-2.0 OR MIT` |
| [solana-address](https://crates.io/crates/solana-address/2.9.1) | 2.9.1 | `Apache-2.0` |
| [solana-define-syscall](https://crates.io/crates/solana-define-syscall/4.0.1) | 4.0.1 | `Apache-2.0` |
| [solana-define-syscall](https://crates.io/crates/solana-define-syscall/5.4.0) | 5.4.0 | `Apache-2.0` |
| [solana-ed25519](https://crates.io/crates/solana-ed25519/0.3.0) | 0.3.0 | `BSD-3-Clause` |
| [solana-hash](https://crates.io/crates/solana-hash/4.2.0) | 4.2.0 | `Apache-2.0` |
| [solana-program-error](https://crates.io/crates/solana-program-error/3.0.1) | 3.0.1 | `Apache-2.0` |
| [solana-sha256-hasher](https://crates.io/crates/solana-sha256-hasher/3.1.0) | 3.1.0 | `Apache-2.0` |
| [spki](https://crates.io/crates/spki/0.8.1) | 0.8.1 | `Apache-2.0 OR MIT` |
| [sponge-cursor](https://crates.io/crates/sponge-cursor/0.1.0) | 0.1.0 | `MIT OR Apache-2.0` |
| [subtle](https://crates.io/crates/subtle/2.6.1) | 2.6.1 | `BSD-3-Clause` |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | `MIT OR Apache-2.0` |
| [syn](https://crates.io/crates/syn/3.0.10) | 3.0.10 | `MIT OR Apache-2.0` |
| [threshold-ml-dsa](https://crates.io/crates/threshold-ml-dsa/0.5.1) | 0.5.1 | `MIT` |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | `MIT OR Apache-2.0` |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | `(MIT OR Apache-2.0) AND Unicode-3.0` |
| [version_check](https://crates.io/crates/version_check/0.9.5) | 0.9.5 | `MIT/Apache-2.0` |
| [wasi](https://crates.io/crates/wasi/0.11.1+wasi-snapshot-preview1) | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.66) | 0.8.66 | `BSD-2-Clause OR Apache-2.0 OR MIT` |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.66) | 0.8.66 | `BSD-2-Clause OR Apache-2.0 OR MIT` |
| [zeroize](https://crates.io/crates/zeroize/1.9.2) | 1.9.2 | `Apache-2.0 OR MIT` |
| [zeroize_derive](https://crates.io/crates/zeroize_derive/1.5.0) | 1.5.0 | `Apache-2.0 OR MIT` |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | `MIT` |
