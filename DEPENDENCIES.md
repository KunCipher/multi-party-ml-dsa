# Rust dependency licenses

The [main workspace](Cargo.toml) and [preparation tool](tools/prepare/Cargo.toml) each use a locked dependency graph. See the modification notes for [Mithril](patches/README.md#mithril) and [Confium](patches/README.md#confium).

This inventory combines third-party package versions from both manifests using `cargo metadata --locked --format-version 1`, including platform-specific dependencies. The license expressions come from package metadata. Review the original license texts, copyright notices, and attribution requirements for the components you distribute.

| Package | Version | Declared license |
| --- | --- | --- |
| [adler2](https://crates.io/crates/adler2/2.0.1) | 2.0.1 | `0BSD OR MIT OR Apache-2.0` |
| [aead](https://crates.io/crates/aead/0.5.2) | 0.5.2 | `MIT OR Apache-2.0` |
| [allocator-api2](https://crates.io/crates/allocator-api2/0.2.22) | 0.2.22 | `MIT OR Apache-2.0` |
| [alloy-json-abi](https://crates.io/crates/alloy-json-abi/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [alloy-primitives](https://crates.io/crates/alloy-primitives/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [alloy-rlp](https://crates.io/crates/alloy-rlp/0.3.17) | 0.3.17 | `MIT OR Apache-2.0` |
| [alloy-sol-macro](https://crates.io/crates/alloy-sol-macro/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [alloy-sol-macro-expander](https://crates.io/crates/alloy-sol-macro-expander/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [alloy-sol-macro-input](https://crates.io/crates/alloy-sol-macro-input/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [alloy-sol-type-parser](https://crates.io/crates/alloy-sol-type-parser/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [alloy-sol-types](https://crates.io/crates/alloy-sol-types/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [anstream](https://crates.io/crates/anstream/1.0.1) | 1.0.1 | `MIT OR Apache-2.0` |
| [anstyle](https://crates.io/crates/anstyle/1.0.15) | 1.0.15 | `MIT OR Apache-2.0` |
| [anstyle-parse](https://crates.io/crates/anstyle-parse/1.0.1) | 1.0.1 | `MIT OR Apache-2.0` |
| [anstyle-query](https://crates.io/crates/anstyle-query/1.1.6) | 1.1.6 | `MIT OR Apache-2.0` |
| [anstyle-wincon](https://crates.io/crates/anstyle-wincon/3.0.12) | 3.0.12 | `MIT OR Apache-2.0` |
| [anyhow](https://crates.io/crates/anyhow/1.0.105) | 1.0.105 | `MIT OR Apache-2.0` |
| [ar_archive_writer](https://crates.io/crates/ar_archive_writer/0.5.1) | 0.5.1 | `Apache-2.0 WITH LLVM-exception` |
| [ark-ff](https://crates.io/crates/ark-ff/0.3.0) | 0.3.0 | `MIT/Apache-2.0` |
| [ark-ff](https://crates.io/crates/ark-ff/0.4.2) | 0.4.2 | `MIT/Apache-2.0` |
| [ark-ff](https://crates.io/crates/ark-ff/0.5.0) | 0.5.0 | `MIT OR Apache-2.0` |
| [ark-ff-asm](https://crates.io/crates/ark-ff-asm/0.3.0) | 0.3.0 | `MIT/Apache-2.0` |
| [ark-ff-asm](https://crates.io/crates/ark-ff-asm/0.4.2) | 0.4.2 | `MIT/Apache-2.0` |
| [ark-ff-asm](https://crates.io/crates/ark-ff-asm/0.5.0) | 0.5.0 | `MIT OR Apache-2.0` |
| [ark-ff-macros](https://crates.io/crates/ark-ff-macros/0.3.0) | 0.3.0 | `MIT/Apache-2.0` |
| [ark-ff-macros](https://crates.io/crates/ark-ff-macros/0.4.2) | 0.4.2 | `MIT/Apache-2.0` |
| [ark-ff-macros](https://crates.io/crates/ark-ff-macros/0.5.0) | 0.5.0 | `MIT OR Apache-2.0` |
| [ark-serialize](https://crates.io/crates/ark-serialize/0.3.0) | 0.3.0 | `MIT/Apache-2.0` |
| [ark-serialize](https://crates.io/crates/ark-serialize/0.4.2) | 0.4.2 | `MIT/Apache-2.0` |
| [ark-serialize](https://crates.io/crates/ark-serialize/0.5.0) | 0.5.0 | `MIT OR Apache-2.0` |
| [ark-std](https://crates.io/crates/ark-std/0.3.0) | 0.3.0 | `MIT/Apache-2.0` |
| [ark-std](https://crates.io/crates/ark-std/0.4.0) | 0.4.0 | `MIT/Apache-2.0` |
| [ark-std](https://crates.io/crates/ark-std/0.5.0) | 0.5.0 | `MIT/Apache-2.0` |
| [arrayvec](https://crates.io/crates/arrayvec/0.7.9) | 0.7.9 | `MIT OR Apache-2.0` |
| [ascii](https://crates.io/crates/ascii/1.1.0) | 1.1.0 | `Apache-2.0 OR MIT` |
| [asn1-rs](https://crates.io/crates/asn1-rs/0.7.2) | 0.7.2 | `MIT OR Apache-2.0` |
| [asn1-rs-derive](https://crates.io/crates/asn1-rs-derive/0.6.0) | 0.6.0 | `MIT OR Apache-2.0` |
| [asn1-rs-impl](https://crates.io/crates/asn1-rs-impl/0.2.0) | 0.2.0 | `MIT/Apache-2.0` |
| [auto_impl](https://crates.io/crates/auto_impl/1.4.0) | 1.4.0 | `MIT OR Apache-2.0` |
| [autocfg](https://crates.io/crates/autocfg/1.5.2) | 1.5.2 | `Apache-2.0 OR MIT` |
| [aws-lc-rs](https://crates.io/crates/aws-lc-rs/1.20.0) | 1.20.0 | `ISC AND (Apache-2.0 OR ISC)` |
| [aws-lc-sys](https://crates.io/crates/aws-lc-sys/0.48.0) | 0.48.0 | `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)` |
| [base16ct](https://crates.io/crates/base16ct/0.2.0) | 0.2.0 | `Apache-2.0 OR MIT` |
| [base16ct](https://crates.io/crates/base16ct/1.0.0) | 1.0.0 | `Apache-2.0 OR MIT` |
| [base64](https://crates.io/crates/base64/0.22.1) | 0.22.1 | `MIT OR Apache-2.0` |
| [base64ct](https://crates.io/crates/base64ct/1.8.3) | 1.8.3 | `Apache-2.0 OR MIT` |
| [bit-vec](https://crates.io/crates/bit-vec/0.9.1) | 0.9.1 | `Apache-2.0 OR MIT` |
| [bitcoin-consensus-encoding](https://crates.io/crates/bitcoin-consensus-encoding/1.3.0) | 1.3.0 | `CC0-1.0` |
| [bitcoin-internals](https://crates.io/crates/bitcoin-internals/0.7.0) | 0.7.0 | `CC0-1.0` |
| [bitcoin-io](https://crates.io/crates/bitcoin-io/0.1.101) | 0.1.101 | `CC0-1.0` |
| [bitcoin_hashes](https://crates.io/crates/bitcoin_hashes/0.14.101) | 0.14.101 | `CC0-1.0` |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | `MIT OR Apache-2.0` |
| [bitvec](https://crates.io/crates/bitvec/1.1.1) | 1.1.1 | `MIT` |
| [blake3](https://crates.io/crates/blake3/1.8.9) | 1.8.9 | `CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception` |
| [block-buffer](https://crates.io/crates/block-buffer/0.10.4) | 0.10.4 | `MIT OR Apache-2.0` |
| [block-buffer](https://crates.io/crates/block-buffer/0.12.3) | 0.12.3 | `MIT OR Apache-2.0` |
| [bs58](https://crates.io/crates/bs58/0.5.1) | 0.5.1 | `MIT/Apache-2.0` |
| [byte-slice-cast](https://crates.io/crates/byte-slice-cast/1.2.3) | 1.2.3 | `MIT` |
| [byteorder](https://crates.io/crates/byteorder/1.5.1) | 1.5.1 | `Unlicense OR MIT` |
| [bytes](https://crates.io/crates/bytes/1.12.2) | 1.12.2 | `MIT` |
| [cc](https://crates.io/crates/cc/1.16.0) | 1.16.0 | `MIT OR Apache-2.0` |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | `MIT OR Apache-2.0` |
| [chacha20](https://crates.io/crates/chacha20/0.9.1) | 0.9.1 | `Apache-2.0 OR MIT` |
| [chacha20poly1305](https://crates.io/crates/chacha20poly1305/0.10.1) | 0.10.1 | `Apache-2.0 OR MIT` |
| [chunked_transfer](https://crates.io/crates/chunked_transfer/1.5.0) | 1.5.0 | `MIT OR Apache-2.0` |
| [cipher](https://crates.io/crates/cipher/0.4.4) | 0.4.4 | `MIT OR Apache-2.0` |
| [clap](https://crates.io/crates/clap/4.6.10) | 4.6.10 | `MIT OR Apache-2.0` |
| [clap_builder](https://crates.io/crates/clap_builder/4.6.10) | 4.6.10 | `MIT OR Apache-2.0` |
| [clap_derive](https://crates.io/crates/clap_derive/4.6.9) | 4.6.9 | `MIT OR Apache-2.0` |
| [clap_lex](https://crates.io/crates/clap_lex/1.1.2) | 1.1.2 | `MIT OR Apache-2.0` |
| [cmake](https://crates.io/crates/cmake/0.1.58) | 0.1.58 | `MIT OR Apache-2.0` |
| [cmov](https://crates.io/crates/cmov/0.5.4) | 0.5.4 | `Apache-2.0 OR MIT` |
| [colorchoice](https://crates.io/crates/colorchoice/1.0.6) | 1.0.6 | `MIT OR Apache-2.0` |
| [confium-tc](https://crates.io/crates/confium-tc/0.10.22) | 0.10.22 | `BSD-2-Clause` |
| [confium-tc-core](https://crates.io/crates/confium-tc-core/0.10.22) | 0.10.22 | `BSD-2-Clause` |
| [confium-tc-ml-dsa](https://crates.io/crates/confium-tc-ml-dsa/0.10.22) | 0.10.22 | `BSD-2-Clause` |
| [const-hex](https://crates.io/crates/const-hex/1.20.0) | 1.20.0 | `MIT OR Apache-2.0` |
| [const-oid](https://crates.io/crates/const-oid/0.10.3) | 0.10.3 | `Apache-2.0 OR MIT` |
| [const-oid](https://crates.io/crates/const-oid/0.9.6) | 0.9.6 | `Apache-2.0 OR MIT` |
| [const_format](https://crates.io/crates/const_format/0.2.37) | 0.2.37 | `Zlib` |
| [const_format_proc_macros](https://crates.io/crates/const_format_proc_macros/0.2.37) | 0.2.37 | `Zlib` |
| [constant_time_eq](https://crates.io/crates/constant_time_eq/0.6.2) | 0.6.2 | `CC0-1.0 OR MIT-0 OR Apache-2.0` |
| [convert_case](https://crates.io/crates/convert_case/0.10.0) | 0.10.0 | `MIT` |
| [cpubits](https://crates.io/crates/cpubits/0.1.1) | 0.1.1 | `MIT OR Apache-2.0` |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.2.17) | 0.2.17 | `MIT OR Apache-2.0` |
| [cpufeatures](https://crates.io/crates/cpufeatures/0.3.2) | 0.3.2 | `MIT OR Apache-2.0` |
| [crc32fast](https://crates.io/crates/crc32fast/1.5.6) | 1.5.6 | `MIT OR Apache-2.0` |
| [crunchy](https://crates.io/crates/crunchy/0.2.4) | 0.2.4 | `MIT` |
| [crypto-bigint](https://crates.io/crates/crypto-bigint/0.5.5) | 0.5.5 | `Apache-2.0 OR MIT` |
| [crypto-bigint](https://crates.io/crates/crypto-bigint/0.7.12) | 0.7.12 | `Apache-2.0 OR MIT` |
| [crypto-common](https://crates.io/crates/crypto-common/0.1.7) | 0.1.7 | `MIT OR Apache-2.0` |
| [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.2.2 | `MIT OR Apache-2.0` |
| [ctutils](https://crates.io/crates/ctutils/0.4.9) | 0.4.9 | `Apache-2.0 OR MIT` |
| [curve25519-dalek-derive](https://crates.io/crates/curve25519-dalek-derive/0.1.1) | 0.1.1 | `MIT/Apache-2.0` |
| [data-encoding](https://crates.io/crates/data-encoding/2.11.1) | 2.11.1 | `MIT` |
| [der](https://crates.io/crates/der/0.7.10) | 0.7.10 | `Apache-2.0 OR MIT` |
| [der](https://crates.io/crates/der/0.8.3) | 0.8.3 | `Apache-2.0 OR MIT` |
| [der-parser](https://crates.io/crates/der-parser/10.0.0) | 10.0.0 | `MIT OR Apache-2.0` |
| [deranged](https://crates.io/crates/deranged/0.5.9) | 0.5.9 | `MIT OR Apache-2.0` |
| [derivative](https://crates.io/crates/derivative/2.2.0) | 2.2.0 | `MIT/Apache-2.0` |
| [derive_more](https://crates.io/crates/derive_more/2.1.1) | 2.1.1 | `MIT` |
| [derive_more-impl](https://crates.io/crates/derive_more-impl/2.1.1) | 2.1.1 | `MIT` |
| [digest](https://crates.io/crates/digest/0.10.7) | 0.10.7 | `MIT OR Apache-2.0` |
| [digest](https://crates.io/crates/digest/0.11.3) | 0.11.3 | `MIT OR Apache-2.0` |
| [digest](https://crates.io/crates/digest/0.9.0) | 0.9.0 | `MIT OR Apache-2.0` |
| [dilithium-rs](https://crates.io/crates/dilithium-rs/0.2.0) | 0.2.0 | `MIT` |
| [displaydoc](https://crates.io/crates/displaydoc/0.2.7) | 0.2.7 | `MIT OR Apache-2.0` |
| [dunce](https://crates.io/crates/dunce/1.0.5) | 1.0.5 | `CC0-1.0 OR MIT-0 OR Apache-2.0` |
| [ecdsa](https://crates.io/crates/ecdsa/0.16.9) | 0.16.9 | `Apache-2.0 OR MIT` |
| [ecdsa](https://crates.io/crates/ecdsa/0.17.1) | 0.17.1 | `Apache-2.0 OR MIT` |
| [ed25519](https://crates.io/crates/ed25519/2.2.3) | 2.2.3 | `Apache-2.0 OR MIT` |
| [educe](https://crates.io/crates/educe/0.6.0) | 0.6.0 | `MIT` |
| [either](https://crates.io/crates/either/1.19.0) | 1.19.0 | `MIT OR Apache-2.0` |
| [elliptic-curve](https://crates.io/crates/elliptic-curve/0.13.8) | 0.13.8 | `Apache-2.0 OR MIT` |
| [elliptic-curve](https://crates.io/crates/elliptic-curve/0.14.3) | 0.14.3 | `Apache-2.0 OR MIT` |
| [enum-ordinalize](https://crates.io/crates/enum-ordinalize/4.3.2) | 4.3.2 | `MIT` |
| [enum-ordinalize-derive](https://crates.io/crates/enum-ordinalize-derive/4.3.2) | 4.3.2 | `MIT` |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | `Apache-2.0 OR MIT` |
| [errno](https://crates.io/crates/errno/0.3.15) | 0.3.15 | `MIT OR Apache-2.0` |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | `Apache-2.0 OR MIT` |
| [fastrlp](https://crates.io/crates/fastrlp/0.3.1) | 0.3.1 | `MPL-2.0` |
| [fastrlp](https://crates.io/crates/fastrlp/0.4.0) | 0.4.0 | `MPL-2.0` |
| [ff](https://crates.io/crates/ff/0.13.1) | 0.13.1 | `MIT/Apache-2.0` |
| [ff](https://crates.io/crates/ff/0.14.0) | 0.14.0 | `MIT/Apache-2.0` |
| [filetime](https://crates.io/crates/filetime/0.2.30) | 0.2.30 | `MIT/Apache-2.0` |
| [find-msvc-tools](https://crates.io/crates/find-msvc-tools/0.1.18) | 0.1.18 | `MIT OR Apache-2.0` |
| [fips204](https://crates.io/crates/fips204/0.4.6) | 0.4.6 | `MIT OR Apache-2.0` |
| [five8](https://crates.io/crates/five8/1.0.0) | 1.0.0 | `MIT` |
| [five8_const](https://crates.io/crates/five8_const/1.0.0) | 1.0.0 | `MIT` |
| [five8_core](https://crates.io/crates/five8_core/1.0.0) | 1.0.0 | `MIT` |
| [fixed-cache](https://crates.io/crates/fixed-cache/0.1.11) | 0.1.11 | `MIT OR Apache-2.0` |
| [fixed-hash](https://crates.io/crates/fixed-hash/0.8.0) | 0.8.0 | `MIT OR Apache-2.0` |
| [flate2](https://crates.io/crates/flate2/1.1.11) | 1.1.11 | `MIT OR Apache-2.0` |
| [foldhash](https://crates.io/crates/foldhash/0.1.5) | 0.1.5 | `Zlib` |
| [foldhash](https://crates.io/crates/foldhash/0.2.0) | 0.2.0 | `Zlib` |
| [form_urlencoded](https://crates.io/crates/form_urlencoded/1.2.3) | 1.2.3 | `MIT OR Apache-2.0` |
| [funty](https://crates.io/crates/funty/2.0.0) | 2.0.0 | `MIT` |
| [generic-array](https://crates.io/crates/generic-array/0.14.7) | 0.14.7 | `MIT` |
| [getrandom](https://crates.io/crates/getrandom/0.2.17) | 0.2.17 | `MIT OR Apache-2.0` |
| [getrandom](https://crates.io/crates/getrandom/0.3.4) | 0.3.4 | `MIT OR Apache-2.0` |
| [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.4.4 | `MIT OR Apache-2.0` |
| [group](https://crates.io/crates/group/0.13.0) | 0.13.0 | `MIT/Apache-2.0` |
| [group](https://crates.io/crates/group/0.14.0) | 0.14.0 | `MIT/Apache-2.0` |
| [hashbrown](https://crates.io/crates/hashbrown/0.15.5) | 0.15.5 | `MIT OR Apache-2.0` |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.17.2 | `MIT OR Apache-2.0` |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | `MIT OR Apache-2.0` |
| [hex](https://crates.io/crates/hex/0.4.3) | 0.4.3 | `MIT OR Apache-2.0` |
| [hex-conservative](https://crates.io/crates/hex-conservative/0.2.3) | 0.2.3 | `CC0-1.0` |
| [hex-conservative](https://crates.io/crates/hex-conservative/1.3.0) | 1.3.0 | `CC0-1.0` |
| [hmac](https://crates.io/crates/hmac/0.12.1) | 0.12.1 | `MIT OR Apache-2.0` |
| [hmac](https://crates.io/crates/hmac/0.13.0) | 0.13.0 | `MIT OR Apache-2.0` |
| [httpdate](https://crates.io/crates/httpdate/1.0.4) | 1.0.4 | `MIT OR Apache-2.0` |
| [hybrid-array](https://crates.io/crates/hybrid-array/0.4.16) | 0.4.16 | `MIT OR Apache-2.0` |
| [icu_collections](https://crates.io/crates/icu_collections/2.4.0) | 2.4.0 | `Unicode-3.0` |
| [icu_locale_core](https://crates.io/crates/icu_locale_core/2.4.0) | 2.4.0 | `Unicode-3.0` |
| [icu_normalizer](https://crates.io/crates/icu_normalizer/2.4.0) | 2.4.0 | `Unicode-3.0` |
| [icu_normalizer_data](https://crates.io/crates/icu_normalizer_data/2.4.0) | 2.4.0 | `Unicode-3.0` |
| [icu_properties](https://crates.io/crates/icu_properties/2.4.0) | 2.4.0 | `Unicode-3.0` |
| [icu_properties_data](https://crates.io/crates/icu_properties_data/2.4.0) | 2.4.0 | `Unicode-3.0` |
| [icu_provider](https://crates.io/crates/icu_provider/2.4.0) | 2.4.0 | `Unicode-3.0` |
| [idna](https://crates.io/crates/idna/1.1.0) | 1.1.0 | `MIT OR Apache-2.0` |
| [idna_adapter](https://crates.io/crates/idna_adapter/1.2.2) | 1.2.2 | `Apache-2.0 OR MIT` |
| [impl-codec](https://crates.io/crates/impl-codec/0.6.0) | 0.6.0 | `MIT OR Apache-2.0` |
| [impl-trait-for-tuples](https://crates.io/crates/impl-trait-for-tuples/0.2.3) | 0.2.3 | `Apache-2.0/MIT` |
| [indexmap](https://crates.io/crates/indexmap/2.15.0) | 2.15.0 | `Apache-2.0 OR MIT` |
| [inout](https://crates.io/crates/inout/0.1.4) | 0.1.4 | `MIT OR Apache-2.0` |
| [inventory](https://crates.io/crates/inventory/0.3.29) | 0.3.29 | `MIT OR Apache-2.0` |
| [is_terminal_polyfill](https://crates.io/crates/is_terminal_polyfill/1.70.2) | 1.70.2 | `MIT OR Apache-2.0` |
| [itertools](https://crates.io/crates/itertools/0.10.5) | 0.10.5 | `MIT/Apache-2.0` |
| [itertools](https://crates.io/crates/itertools/0.13.0) | 0.13.0 | `MIT OR Apache-2.0` |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | `MIT OR Apache-2.0` |
| [jiff](https://crates.io/crates/jiff/1.1.1) | 1.1.1 | `Unlicense OR MIT` |
| [jiff-core](https://crates.io/crates/jiff-core/1.1.1) | 1.1.1 | `Unlicense OR MIT` |
| [jiff-static](https://crates.io/crates/jiff-static/1.1.1) | 1.1.1 | `Unlicense OR MIT` |
| [jiff-tzdb](https://crates.io/crates/jiff-tzdb/1.0.0) | 1.0.0 | `Unlicense OR MIT` |
| [jiff-tzdb-platform](https://crates.io/crates/jiff-tzdb-platform/1.0.0) | 1.0.0 | `Unlicense OR MIT` |
| [jobserver](https://crates.io/crates/jobserver/0.1.36) | 0.1.36 | `MIT OR Apache-2.0` |
| [k256](https://crates.io/crates/k256/0.13.4) | 0.13.4 | `Apache-2.0 OR MIT` |
| [keccak](https://crates.io/crates/keccak/0.1.6) | 0.1.6 | `Apache-2.0 OR MIT` |
| [keccak](https://crates.io/crates/keccak/0.2.2) | 0.2.2 | `Apache-2.0 OR MIT` |
| [keccak-asm](https://crates.io/crates/keccak-asm/0.1.8) | 0.1.8 | `BSD-3-Clause` |
| [konst](https://crates.io/crates/konst/0.2.20) | 0.2.20 | `Zlib` |
| [konst_macro_rules](https://crates.io/crates/konst_macro_rules/0.2.19) | 0.2.19 | `Zlib` |
| [lazy_static](https://crates.io/crates/lazy_static/1.5.1) | 1.5.1 | `MIT OR Apache-2.0` |
| [libc](https://crates.io/crates/libc/0.2.192) | 0.2.192 | `MIT OR Apache-2.0` |
| [libm](https://crates.io/crates/libm/0.2.16) | 0.2.16 | `MIT` |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [litemap](https://crates.io/crates/litemap/0.8.3) | 0.8.3 | `Unicode-3.0` |
| [log](https://crates.io/crates/log/0.4.35) | 0.4.35 | `MIT OR Apache-2.0` |
| [macro-string](https://crates.io/crates/macro-string/0.3.0) | 0.3.0 | `MIT OR Apache-2.0` |
| [memchr](https://crates.io/crates/memchr/2.8.4) | 2.8.4 | `Unlicense OR MIT` |
| [minimal-lexical](https://crates.io/crates/minimal-lexical/0.2.1) | 0.2.1 | `MIT/Apache-2.0` |
| [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.9.1 | `MIT OR Zlib OR Apache-2.0` |
| [mio](https://crates.io/crates/mio/1.2.6) | 1.2.6 | `MIT` |
| [ml-dsa](https://crates.io/crates/ml-dsa/0.1.3) | 0.1.3 | `Apache-2.0 OR MIT` |
| [module-lattice](https://crates.io/crates/module-lattice/0.2.7) | 0.2.7 | `Apache-2.0 OR MIT` |
| [nom](https://crates.io/crates/nom/7.1.3) | 7.1.3 | `MIT` |
| [num-bigint](https://crates.io/crates/num-bigint/0.4.8) | 0.4.8 | `MIT OR Apache-2.0` |
| [num-conv](https://crates.io/crates/num-conv/0.2.2) | 0.2.2 | `MIT OR Apache-2.0` |
| [num-integer](https://crates.io/crates/num-integer/0.1.47) | 0.1.47 | `MIT OR Apache-2.0` |
| [num-traits](https://crates.io/crates/num-traits/0.2.19) | 0.2.19 | `MIT OR Apache-2.0` |
| [object](https://crates.io/crates/object/0.37.3) | 0.37.3 | `Apache-2.0 OR MIT` |
| [oid-registry](https://crates.io/crates/oid-registry/0.8.1) | 0.8.1 | `MIT OR Apache-2.0` |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | `MIT OR Apache-2.0` |
| [once_cell_polyfill](https://crates.io/crates/once_cell_polyfill/1.70.2) | 1.70.2 | `MIT OR Apache-2.0` |
| [opaque-debug](https://crates.io/crates/opaque-debug/0.3.1) | 0.3.1 | `MIT OR Apache-2.0` |
| [p256](https://crates.io/crates/p256/0.14.0) | 0.14.0 | `Apache-2.0 OR MIT` |
| [parity-scale-codec](https://crates.io/crates/parity-scale-codec/3.8.0) | 3.8.0 | `Apache-2.0` |
| [parity-scale-codec-derive](https://crates.io/crates/parity-scale-codec-derive/3.8.0) | 3.8.0 | `Apache-2.0` |
| [paste](https://crates.io/crates/paste/1.0.15) | 1.0.15 | `MIT OR Apache-2.0` |
| [pem-rfc7468](https://crates.io/crates/pem-rfc7468/1.0.0) | 1.0.0 | `Apache-2.0 OR MIT` |
| [percent-encoding](https://crates.io/crates/percent-encoding/2.3.2) | 2.3.2 | `MIT OR Apache-2.0` |
| [pest](https://crates.io/crates/pest/2.9.5) | 2.9.5 | `MIT OR Apache-2.0` |
| [pest_stack_guard](https://crates.io/crates/pest_stack_guard/1.0.1) | 1.0.1 | `MIT OR Apache-2.0` |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.19) | 0.2.19 | `Apache-2.0 OR MIT` |
| [pkcs8](https://crates.io/crates/pkcs8/0.10.2) | 0.10.2 | `Apache-2.0 OR MIT` |
| [pkcs8](https://crates.io/crates/pkcs8/0.11.0) | 0.11.0 | `Apache-2.0 OR MIT` |
| [pkg-config](https://crates.io/crates/pkg-config/0.3.34) | 0.3.34 | `MIT OR Apache-2.0` |
| [poly1305](https://crates.io/crates/poly1305/0.8.0) | 0.8.0 | `Apache-2.0 OR MIT` |
| [portable-atomic](https://crates.io/crates/portable-atomic/1.15.0) | 1.15.0 | `Apache-2.0 OR MIT` |
| [portable-atomic-util](https://crates.io/crates/portable-atomic-util/0.2.8) | 0.2.8 | `Apache-2.0 OR MIT` |
| [potential_utf](https://crates.io/crates/potential_utf/0.1.6) | 0.1.6 | `Unicode-3.0` |
| [powerfmt](https://crates.io/crates/powerfmt/0.2.1) | 0.2.1 | `MIT OR Apache-2.0` |
| [ppv-lite86](https://crates.io/crates/ppv-lite86/0.2.21) | 0.2.21 | `MIT OR Apache-2.0` |
| [primefield](https://crates.io/crates/primefield/0.14.0) | 0.14.0 | `Apache-2.0 OR MIT` |
| [primeorder](https://crates.io/crates/primeorder/0.14.0) | 0.14.0 | `Apache-2.0 OR MIT` |
| [primitive-types](https://crates.io/crates/primitive-types/0.12.2) | 0.12.2 | `MIT OR Apache-2.0` |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | `MIT OR Apache-2.0` |
| [proc-macro-error-attr3](https://crates.io/crates/proc-macro-error-attr3/3.1.1) | 3.1.1 | `MIT OR Apache-2.0` |
| [proc-macro-error3](https://crates.io/crates/proc-macro-error3/3.1.1) | 3.1.1 | `MIT OR Apache-2.0` |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | `MIT OR Apache-2.0` |
| [proptest](https://crates.io/crates/proptest/1.11.0) | 1.11.0 | `MIT OR Apache-2.0` |
| [psm](https://crates.io/crates/psm/0.1.31) | 0.1.31 | `MIT OR Apache-2.0` |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | `MIT OR Apache-2.0` |
| [r-efi](https://crates.io/crates/r-efi/5.3.0) | 5.3.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` |
| [r-efi](https://crates.io/crates/r-efi/7.2.0) | 7.2.0 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` |
| [radium](https://crates.io/crates/radium/0.7.0) | 0.7.0 | `MIT` |
| [rand](https://crates.io/crates/rand/0.8.8) | 0.8.8 | `MIT OR Apache-2.0` |
| [rand](https://crates.io/crates/rand/0.9.5) | 0.9.5 | `MIT OR Apache-2.0` |
| [rand_chacha](https://crates.io/crates/rand_chacha/0.3.1) | 0.3.1 | `MIT OR Apache-2.0` |
| [rand_chacha](https://crates.io/crates/rand_chacha/0.9.0) | 0.9.0 | `MIT OR Apache-2.0` |
| [rand_core](https://crates.io/crates/rand_core/0.10.1) | 0.10.1 | `MIT OR Apache-2.0` |
| [rand_core](https://crates.io/crates/rand_core/0.6.4) | 0.6.4 | `MIT OR Apache-2.0` |
| [rand_core](https://crates.io/crates/rand_core/0.9.5) | 0.9.5 | `MIT OR Apache-2.0` |
| [rand_xorshift](https://crates.io/crates/rand_xorshift/0.4.0) | 0.4.0 | `MIT OR Apache-2.0` |
| [rapidhash](https://crates.io/crates/rapidhash/4.5.1) | 4.5.1 | `MIT OR Apache-2.0` |
| [rcgen](https://crates.io/crates/rcgen/0.14.12) | 0.14.12 | `MIT OR Apache-2.0` |
| [regex-syntax](https://crates.io/crates/regex-syntax/0.8.12) | 0.8.12 | `MIT OR Apache-2.0` |
| [rfc6979](https://crates.io/crates/rfc6979/0.4.0) | 0.4.0 | `Apache-2.0 OR MIT` |
| [rfc6979](https://crates.io/crates/rfc6979/0.6.0) | 0.6.0 | `Apache-2.0 OR MIT` |
| [ring](https://crates.io/crates/ring/0.17.14) | 0.17.14 | `Apache-2.0 AND ISC` |
| [rlp](https://crates.io/crates/rlp/0.5.2) | 0.5.2 | `MIT OR Apache-2.0` |
| [ruint](https://crates.io/crates/ruint/1.17.2) | 1.17.2 | `MIT` |
| [ruint-macro](https://crates.io/crates/ruint-macro/1.2.1) | 1.2.1 | `MIT` |
| [rustc-hash](https://crates.io/crates/rustc-hash/2.1.5) | 2.1.5 | `Apache-2.0 OR MIT` |
| [rustc-hex](https://crates.io/crates/rustc-hex/2.1.0) | 2.1.0 | `MIT/Apache-2.0` |
| [rustc_version](https://crates.io/crates/rustc_version/0.3.3) | 0.3.3 | `MIT/Apache-2.0` |
| [rustc_version](https://crates.io/crates/rustc_version/0.4.1) | 0.4.1 | `MIT OR Apache-2.0` |
| [rusticata-macros](https://crates.io/crates/rusticata-macros/4.1.0) | 4.1.0 | `MIT/Apache-2.0` |
| [rustix](https://crates.io/crates/rustix/1.1.7) | 1.1.7 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [rustls](https://crates.io/crates/rustls/0.23.49) | 0.23.49 | `Apache-2.0 OR ISC OR MIT` |
| [rustls-pki-types](https://crates.io/crates/rustls-pki-types/1.16.0) | 1.16.0 | `MIT OR Apache-2.0` |
| [rustls-webpki](https://crates.io/crates/rustls-webpki/0.103.17) | 0.103.17 | `ISC` |
| [rustversion](https://crates.io/crates/rustversion/1.0.23) | 1.0.23 | `MIT OR Apache-2.0` |
| [sec1](https://crates.io/crates/sec1/0.7.3) | 0.7.3 | `Apache-2.0 OR MIT` |
| [sec1](https://crates.io/crates/sec1/0.8.1) | 0.8.1 | `Apache-2.0 OR MIT` |
| [secp256k1](https://crates.io/crates/secp256k1/0.31.1) | 0.31.1 | `CC0-1.0` |
| [secp256k1-sys](https://crates.io/crates/secp256k1-sys/0.11.0) | 0.11.0 | `CC0-1.0` |
| [semver](https://crates.io/crates/semver/0.11.0) | 0.11.0 | `MIT/Apache-2.0` |
| [semver](https://crates.io/crates/semver/1.0.28) | 1.0.28 | `MIT OR Apache-2.0` |
| [semver-parser](https://crates.io/crates/semver-parser/0.10.3) | 0.10.3 | `MIT/Apache-2.0` |
| [serde](https://crates.io/crates/serde/1.0.230) | 1.0.230 | `MIT OR Apache-2.0` |
| [serde_core](https://crates.io/crates/serde_core/1.0.230) | 1.0.230 | `MIT OR Apache-2.0` |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.230) | 1.0.230 | `MIT OR Apache-2.0` |
| [serde_json](https://crates.io/crates/serde_json/1.0.157) | 1.0.157 | `MIT OR Apache-2.0` |
| [serdect](https://crates.io/crates/serdect/0.4.3) | 0.4.3 | `Apache-2.0 OR MIT` |
| [sha2](https://crates.io/crates/sha2/0.10.9) | 0.10.9 | `MIT OR Apache-2.0` |
| [sha2](https://crates.io/crates/sha2/0.11.3) | 0.11.3 | `MIT OR Apache-2.0` |
| [sha2-const-stable](https://crates.io/crates/sha2-const-stable/0.1.0) | 0.1.0 | `MIT OR Apache-2.0` |
| [sha3](https://crates.io/crates/sha3/0.10.9) | 0.10.9 | `MIT OR Apache-2.0` |
| [sha3](https://crates.io/crates/sha3/0.11.0) | 0.11.0 | `MIT OR Apache-2.0` |
| [sha3-asm](https://crates.io/crates/sha3-asm/0.1.8) | 0.1.8 | `BSD-3-Clause` |
| [shake](https://crates.io/crates/shake/0.1.0) | 0.1.0 | `MIT OR Apache-2.0` |
| [shlex](https://crates.io/crates/shlex/2.0.1) | 2.0.1 | `MIT OR Apache-2.0` |
| [signature](https://crates.io/crates/signature/2.2.0) | 2.2.0 | `Apache-2.0 OR MIT` |
| [signature](https://crates.io/crates/signature/3.0.0) | 3.0.0 | `Apache-2.0 OR MIT` |
| [simd-adler32](https://crates.io/crates/simd-adler32/0.3.10) | 0.3.10 | `MIT` |
| [smallvec](https://crates.io/crates/smallvec/1.16.7) | 1.16.7 | `MIT OR Apache-2.0` |
| [snafu](https://crates.io/crates/snafu/0.9.2) | 0.9.2 | `MIT OR Apache-2.0` |
| [snafu-derive](https://crates.io/crates/snafu-derive/0.9.2) | 0.9.2 | `MIT OR Apache-2.0` |
| [socket2](https://crates.io/crates/socket2/0.6.7) | 0.6.7 | `MIT OR Apache-2.0` |
| [solana-address](https://crates.io/crates/solana-address/2.9.1) | 2.9.1 | `Apache-2.0` |
| [solana-define-syscall](https://crates.io/crates/solana-define-syscall/4.0.1) | 4.0.1 | `Apache-2.0` |
| [solana-define-syscall](https://crates.io/crates/solana-define-syscall/5.4.0) | 5.4.0 | `Apache-2.0` |
| [solana-ed25519](https://crates.io/crates/solana-ed25519/0.3.0) | 0.3.0 | `BSD-3-Clause` |
| [solana-hash](https://crates.io/crates/solana-hash/4.7.0) | 4.7.0 | `Apache-2.0` |
| [solana-program-error](https://crates.io/crates/solana-program-error/3.0.1) | 3.0.1 | `Apache-2.0` |
| [solana-sha256-hasher](https://crates.io/crates/solana-sha256-hasher/3.1.0) | 3.1.0 | `Apache-2.0` |
| [spki](https://crates.io/crates/spki/0.7.3) | 0.7.3 | `Apache-2.0 OR MIT` |
| [spki](https://crates.io/crates/spki/0.8.1) | 0.8.1 | `Apache-2.0 OR MIT` |
| [sponge-cursor](https://crates.io/crates/sponge-cursor/0.1.0) | 0.1.0 | `MIT OR Apache-2.0` |
| [stable_deref_trait](https://crates.io/crates/stable_deref_trait/1.2.1) | 1.2.1 | `MIT OR Apache-2.0` |
| [stacker](https://crates.io/crates/stacker/0.1.25) | 0.1.25 | `MIT OR Apache-2.0` |
| [static_assertions](https://crates.io/crates/static_assertions/1.1.0) | 1.1.0 | `MIT OR Apache-2.0` |
| [strsim](https://crates.io/crates/strsim/0.11.1) | 0.11.1 | `MIT` |
| [subtle](https://crates.io/crates/subtle/2.6.1) | 2.6.1 | `BSD-3-Clause` |
| [syn](https://crates.io/crates/syn/1.0.109) | 1.0.109 | `MIT OR Apache-2.0` |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | `MIT OR Apache-2.0` |
| [syn](https://crates.io/crates/syn/3.0.10) | 3.0.10 | `MIT OR Apache-2.0` |
| [syn-solidity](https://crates.io/crates/syn-solidity/1.8.1) | 1.8.1 | `MIT OR Apache-2.0` |
| [synstructure](https://crates.io/crates/synstructure/0.13.2) | 0.13.2 | `MIT` |
| [synstructure](https://crates.io/crates/synstructure/0.14.0) | 0.14.0 | `MIT` |
| [tap](https://crates.io/crates/tap/1.0.1) | 1.0.1 | `MIT` |
| [tar](https://crates.io/crates/tar/0.4.47) | 0.4.47 | `MIT OR Apache-2.0` |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | `MIT OR Apache-2.0` |
| [thiserror](https://crates.io/crates/thiserror/2.0.24) | 2.0.24 | `MIT OR Apache-2.0` |
| [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.24) | 2.0.24 | `MIT OR Apache-2.0` |
| [threshold-ml-dsa](https://crates.io/crates/threshold-ml-dsa/0.5.1) | 0.5.1 | `MIT` |
| [time](https://crates.io/crates/time/0.3.55) | 0.3.55 | `MIT OR Apache-2.0` |
| [time-core](https://crates.io/crates/time-core/0.1.9) | 0.1.9 | `MIT OR Apache-2.0` |
| [time-macros](https://crates.io/crates/time-macros/0.2.32) | 0.2.32 | `MIT OR Apache-2.0` |
| [tiny-keccak](https://crates.io/crates/tiny-keccak/2.0.2) | 2.0.2 | `CC0-1.0` |
| [tiny_http](https://crates.io/crates/tiny_http/0.12.0) | 0.12.0 | `MIT OR Apache-2.0` |
| [tinystr](https://crates.io/crates/tinystr/0.8.5) | 0.8.5 | `Unicode-3.0` |
| [tinyvec](https://crates.io/crates/tinyvec/1.13.3) | 1.13.3 | `Zlib OR Apache-2.0 OR MIT` |
| [tokio](https://crates.io/crates/tokio/1.55.0) | 1.55.0 | `MIT` |
| [tokio-macros](https://crates.io/crates/tokio-macros/2.7.2) | 2.7.2 | `MIT` |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | 1.1.3+spec-1.1.0 | `MIT OR Apache-2.0` |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.22+spec-1.1.0) | 0.25.22+spec-1.1.0 | `MIT OR Apache-2.0` |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) | 1.1.7+spec-1.1.0 | `MIT OR Apache-2.0` |
| [typenum](https://crates.io/crates/typenum/1.20.1) | 1.20.1 | `MIT OR Apache-2.0` |
| [ucd-trie](https://crates.io/crates/ucd-trie/0.1.8) | 0.1.8 | `MIT OR Apache-2.0` |
| [uint](https://crates.io/crates/uint/0.9.5) | 0.9.5 | `MIT OR Apache-2.0` |
| [unarray](https://crates.io/crates/unarray/0.1.4) | 0.1.4 | `MIT OR Apache-2.0` |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | `(MIT OR Apache-2.0) AND Unicode-3.0` |
| [unicode-segmentation](https://crates.io/crates/unicode-segmentation/1.14.0) | 1.14.0 | `MIT OR Apache-2.0` |
| [unicode-xid](https://crates.io/crates/unicode-xid/0.2.6) | 0.2.6 | `MIT OR Apache-2.0` |
| [universal-hash](https://crates.io/crates/universal-hash/0.5.1) | 0.5.1 | `MIT OR Apache-2.0` |
| [untrusted](https://crates.io/crates/untrusted/0.7.1) | 0.7.1 | `ISC` |
| [untrusted](https://crates.io/crates/untrusted/0.9.0) | 0.9.0 | `ISC` |
| [ureq](https://crates.io/crates/ureq/2.12.1) | 2.12.1 | `MIT OR Apache-2.0` |
| [url](https://crates.io/crates/url/2.5.9) | 2.5.9 | `MIT OR Apache-2.0` |
| [utf8_iter](https://crates.io/crates/utf8_iter/1.1.0) | 1.1.0 | `Apache-2.0 OR MIT` |
| [utf8parse](https://crates.io/crates/utf8parse/0.2.2) | 0.2.2 | `Apache-2.0 OR MIT` |
| [utf_types](https://crates.io/crates/utf_types/1.0.0) | 1.0.0 | `Apache-2.0 OR MIT` |
| [valuable](https://crates.io/crates/valuable/0.1.1) | 0.1.1 | `MIT` |
| [version_check](https://crates.io/crates/version_check/0.9.5) | 0.9.5 | `MIT/Apache-2.0` |
| [wasi](https://crates.io/crates/wasi/0.11.1+wasi-snapshot-preview1) | 0.11.1+wasi-snapshot-preview1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [wasip2](https://crates.io/crates/wasip2/1.0.4+wasi-0.2.12) | 1.0.4+wasi-0.2.12 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [webpki-roots](https://crates.io/crates/webpki-roots/0.26.11) | 0.26.11 | `CDLA-Permissive-2.0` |
| [webpki-roots](https://crates.io/crates/webpki-roots/1.0.12) | 1.0.12 | `CDLA-Permissive-2.0` |
| [windows-link](https://crates.io/crates/windows-link/0.101.0) | 0.101.0 | `MIT OR Apache-2.0` |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | `MIT OR Apache-2.0` |
| [windows-sys](https://crates.io/crates/windows-sys/0.101.0) | 0.101.0 | `MIT OR Apache-2.0` |
| [windows-sys](https://crates.io/crates/windows-sys/0.52.0) | 0.52.0 | `MIT OR Apache-2.0` |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | `MIT OR Apache-2.0` |
| [windows-targets](https://crates.io/crates/windows-targets/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_i686_gnullvm](https://crates.io/crates/windows_i686_gnullvm/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.52.6) | 0.52.6 | `MIT OR Apache-2.0` |
| [winnow](https://crates.io/crates/winnow/1.0.5) | 1.0.5 | `MIT` |
| [wit-bindgen](https://crates.io/crates/wit-bindgen/0.57.1) | 0.57.1 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| [wnaf](https://crates.io/crates/wnaf/0.14.1) | 0.14.1 | `Apache-2.0 OR MIT` |
| [writeable](https://crates.io/crates/writeable/0.6.4) | 0.6.4 | `Unicode-3.0` |
| [wyz](https://crates.io/crates/wyz/0.5.1) | 0.5.1 | `MIT` |
| [x509-parser](https://crates.io/crates/x509-parser/0.18.1) | 0.18.1 | `MIT OR Apache-2.0` |
| [yasna](https://crates.io/crates/yasna/0.6.0) | 0.6.0 | `MIT OR Apache-2.0` |
| [yoke](https://crates.io/crates/yoke/0.8.4) | 0.8.4 | `Unicode-3.0` |
| [yoke-derive](https://crates.io/crates/yoke-derive/0.8.4) | 0.8.4 | `Unicode-3.0` |
| [zerocopy](https://crates.io/crates/zerocopy/0.8.66) | 0.8.66 | `BSD-2-Clause OR Apache-2.0 OR MIT` |
| [zerocopy-derive](https://crates.io/crates/zerocopy-derive/0.8.66) | 0.8.66 | `BSD-2-Clause OR Apache-2.0 OR MIT` |
| [zerofrom](https://crates.io/crates/zerofrom/0.1.8) | 0.1.8 | `Unicode-3.0` |
| [zerofrom-derive](https://crates.io/crates/zerofrom-derive/0.1.8) | 0.1.8 | `Unicode-3.0` |
| [zeroize](https://crates.io/crates/zeroize/1.9.2) | 1.9.2 | `Apache-2.0 OR MIT` |
| [zeroize_derive](https://crates.io/crates/zeroize_derive/1.5.0) | 1.5.0 | `Apache-2.0 OR MIT` |
| [zerotrie](https://crates.io/crates/zerotrie/0.2.5) | 0.2.5 | `Unicode-3.0` |
| [zerovec](https://crates.io/crates/zerovec/0.11.9) | 0.11.9 | `Unicode-3.0` |
| [zerovec-derive](https://crates.io/crates/zerovec-derive/0.11.7) | 0.11.7 | `Unicode-3.0` |
| [zlib-rs](https://crates.io/crates/zlib-rs/0.6.10) | 0.6.10 | `Zlib` |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | `MIT` |
