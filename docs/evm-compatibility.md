# ML-DSA wallet compatibility across EVM networks

Research snapshot · 26 December 2026

KunCipher produces one threshold ML-DSA-44 signature under one group public key. The separate ML-DSA-65 approval example uses independent keys. A threshold implementation for ML-DSA-65 requires a compatible backend and a new group key.

## Network support

A native transaction signer authorizes the outer transaction under the chain's rules. A precompile lets a contract verify a signature efficiently. The contract must still bind authorization to a specific action and prevent replay. A contract-only verifier performs the checks in EVM code.

The sources below do not establish a production transaction type on these networks that directly accepts KunCipher's ML-DSA-44 signature as the outer transaction signature.

| Network | Status and implications |
| --- | --- |
| [Ethereum](https://pq.ethereum.org/plan/) | Programmable accounts and hash-based signatures are under development. ML-DSA precompiles remain proposals. |
| [BNB Smart Chain](https://docs.bnbchain.org/announce/hooke-bsc/) | Hooke activated on Chapel on 21 December. Mainnet activation is targeted for mid to late January 2027. [BEP-736](https://github.com/bnb-chain/BEPs/blob/master/BEPs/BEP-736.md) verifies ML-DSA-65 at `0x71` for 9,000 gas, excluding calldata and transaction overhead. |
| [Polygon PoS](https://polygon.technology/blog/polygon-post-quantum-readiness) | Polygon reports ML-DSA-65 verification on its development network. Amoy and mainnet are subsequent milestones. |
| [Avalanche](https://www.avalanche.com/about/blog/introducing-quill-quantum-resistance-on-avalanche) | Quill runs on a dedicated testnet L1. C-Chain activation requires a separate upgrade. |
| [Base](https://www.base.org/blog/post-quantum-roadmap) | Base targets post-quantum account support in Q1 2027. Confirm the final algorithm before selecting a backend. |
| [Arbitrum](https://blog.arbitrum.io/post-quantum-roadmap-2027/) | The roadmap identifies leanSPHINCS as a candidate for account keys. |
| [OP Mainnet](https://optimism.io/blog/accelerating-the-post-quantum-roadmap-for-op-stack-chains) | The OP Stack roadmap describes a staged transition. Check activation separately on each chain. |
| [X Layer](https://ethresear.ch/t/a-dos-with-no-attacker-two-inscription-mints-left-x-layer-128-mb-behind/26545) | Mainnet contracts can call an ML-DSA-65 verifier. The [example transfer](https://web3.okx.com/explorer/x-layer/evm/tx/0x8d8a899356f95b456b7362bdfda11b0a08500f97b4194b9112b0b5f0b64ccc86) used a legacy outer transaction. |

### BSC read-only checks

We generated an ephemeral ML-DSA-65 key in Node.js and signed a 32-byte message with an empty context. The `eth_call` input to `0x71` concatenated the 1,952-byte public key, the message, and the 3,309-byte signature. A second call changed one message bit and retained the signature.

| Network | Chain ID | Block | Original message | Changed message |
| --- | ---: | ---: | --- | --- |
| Chapel | 97 | 150585951 | 32-byte integer 1 | 32-byte integer 0 |
| BSC mainnet | 56 | 141459414 | Empty response | Empty response |

Only Chapel returned a well-formed result. An empty response must never authorize a payment. The checks used a single key and broadcast no transactions.

## Ethereum integration

The [Ethereum roadmap](https://pq.ethereum.org/transition/) separates account authentication, validator signatures, and data availability. [EIP-8141](https://eips.ethereum.org/EIPS/eip-8141) proposes frame transactions. The [development network](https://pq.ethereum.org/plan/) tests leanSPHINCS signatures and account migration. [EIP-7851](https://eips.ethereum.org/EIPS/eip-7851) proposes a way to disable residual ECDSA authority after delegation. An account with an active ECDSA override still depends on that key.

[EIP-8355](https://eips.ethereum.org/EIPS/eip-8355) includes ML-DSA-44, 65, and 87. The reviewed revision of [EIP-8051](https://eips.ethereum.org/EIPS/eip-8051) covers 65 and 87. Neither proposal establishes current mainnet availability.

### Proposed Sepolia experiment

1. Generate a fresh ML-DSA-44 group for the EVM experiment. Bind the group public key to a dedicated wallet contract. With [CREATE2](https://eips.ethereum.org/EIPS/eip-1014), constructor arguments that include the public key commitment also affect the deployed address.
2. Bind the chain ID, wallet address, nonce, deadline, target, value, and calldata in a canonical encoding. Have each participant review the decoded operation before signing.
3. Let a relayer submit the signed request and pay gas. Require successful verification before execution. Consume the nonce before external calls and exclude unilateral administrative overrides.
4. Test successful transfers, duplicate nonces, modified amounts, expired requests, cross-chain replay, and continued use of the same public key after refresh. Record calldata size, gas, and receipts.

[Fireblocks reports](https://www.fireblocks.com/blog/post-quantum-signatures-ethereum-cheaper-gas) about 1.23 million gas for one Solidity ML-DSA-44 verification. The [ERC-4337 bundler rules](https://eips.ethereum.org/EIPS/eip-4337) set `MAX_VERIFICATION_GAS` to 500,000. That benchmark exceeds the standard public mempool validation budget. Start with a direct contract call from a relayer and measure the deployed verifier before considering a bundler integration.

This project has not deployed an Ethereum wallet contract.

## Solana compatibility

The [Solana v2 signer format](https://solana.com/upgrades/post-quantum-transaction-signing) retains Ed25519 under `0x00` and adds ML-DSA-44 under `0x01`. The [SDK revision used by the examples](https://github.com/blueshift-gg/solana-sdk/blob/68650ae75301f169e060698457594c9339b1bb4f/typed-signature/src/lib.rs) rejects unknown scheme identifiers. One ML-DSA-44 signer occupies 3,734 bytes including its type and bump. The example transfer adds 164 bytes, for a 3,898-byte packet.

An ML-DSA-65 public key and signature alone occupy 5,261 bytes. This exceeds the 4,096-byte limit described in the Solana upgrade documentation. A larger size limit would still require a separate scheme identifier, address derivation rules, and validator and SDK support. Retain ML-DSA-44 for Edgenet and evaluate ML-DSA-65 as a separate backend target.
