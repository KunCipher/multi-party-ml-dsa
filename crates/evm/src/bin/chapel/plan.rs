//! The relay commits to a precomputed, independently checked sequence of payments.
use alloy_primitives::{Address, B256, Bytes, U256, hex, keccak256};
use alloy_rlp::{Encodable, Header};
use alloy_sol_types::{SolCall, SolValue, sol};
use anyhow::{Context, Result, anyhow, ensure};
use fips204::{
    ml_dsa_65,
    traits::{SerDes, Verifier},
};
use k256::ecdsa::SigningKey;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    env,
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

sol! {
 function pay(address recipient,uint256 amount,uint256 sequence,uint256 deadline,bytes publicKey,bytes signature);
 function nonce() external view returns(uint256);
 function groupKeyHash() external view returns(bytes32);
}
pub const AMOUNTS: [u64; 3] = [10_000_000_000_000, 20_000_000_000_000, 30_000_000_000_000];
pub const DEPOSIT: u64 = 60_000_000_000_000;
const PAIRS: [[u8; 2]; 3] = [[0, 1], [0, 2], [1, 2]];
fn now() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

pub fn compile() -> Result<Vec<u8>> {
    let file = "ChapelWallet.sol";
    let source = include_str!("../../../../../contracts/ChapelWallet.sol");
    let input = json!({"language":"Solidity","sources":{(file):{"content":source}},"settings":{"evmVersion":"paris","optimizer":{"enabled":true,"runs":200},"outputSelection":{"*":{"*":["abi","evm.bytecode.object"]}}}});
    let mut child = Command::new(env::var_os("SOLC").unwrap_or_else(|| "solc".into()))
        .arg("--standard-json")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("install native solc 0.8.30 or set SOLC")?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&input)?)?;
    let out = child.wait_with_output()?;
    ensure!(out.status.success(), "solc failed");
    let obj: Value = serde_json::from_slice(&out.stdout)?;
    let code = hex::decode(
        obj["contracts"][file]["ChapelWallet"]["evm"]["bytecode"]["object"]
            .as_str()
            .with_context(|| format!("solc errors: {}", obj["errors"]))?,
    )?;
    ensure!(
        keccak256(&code)
            == alloy_primitives::b256!(
                "602fe3778e6d4fa7cadad48b3a308ae28289ddd7ffe94c34860dabf46a049f05"
            ),
        "unexpected Chapel bytecode, check solc 0.8.30 and contract"
    );
    Ok(code)
}

#[derive(Serialize, Deserialize)]
pub struct Payment {
    pub epoch: u8,
    pub signers: [u8; 2],
    signature: Bytes,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub from: Address,
    pub wallet: Address,
    pub start: u64,
    pub hash: B256,
    pk: Bytes,
    until: u64,
    pub payments: Vec<Payment>,
    bytecode_hash: B256,
}
fn digest(wallet: Address, hash: B256, from: Address, index: usize, until: u64) -> B256 {
    keccak256(
        (
            keccak256("KunCipher/Chapel/payment/v1"),
            U256::from(97),
            wallet,
            hash,
            from,
            U256::from(AMOUNTS[index]),
            U256::from(index),
            U256::from(until),
        )
            .abi_encode(),
    )
}
impl Plan {
    pub fn digest(&self, index: usize) -> B256 {
        digest(self.wallet, self.hash, self.from, index, self.until)
    }
    pub fn create(from: Address, start: u64, code: &[u8]) -> Result<Self> {
        let mut child = Command::new(env::current_exe()?)
            .env_clear()
            .arg("signer")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut input = child.stdin.take().unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut read = || -> Result<Value> {
            Ok(serde_json::from_str(
                &lines.next().context("signer terminated")??,
            )?)
        };
        let result = (|| -> Result<Self> {
            let pk = Bytes::from(serde_json::from_value::<Vec<u8>>(read()?["pk"].take())?);
            let mut plan = Self {
                from,
                start,
                wallet: from.create(start),
                hash: keccak256(&pk),
                pk,
                until: now()? + 86400,
                bytecode_hash: keccak256(code),
                payments: vec![],
            };
            for i in 0..3 {
                input.write_all(plan.digest(i).as_slice())?;
                let mut row = read()?;
                plan.payments.push(Payment {
                    epoch: serde_json::from_value(row["epoch"].take())?,
                    signers: serde_json::from_value(row["signers"].take())?,
                    signature: Bytes::from(serde_json::from_value::<Vec<u8>>(
                        row["signature"].take(),
                    )?),
                });
            }
            Ok(plan)
        })();
        drop(input);
        if result.is_err() {
            let _ = child.kill();
        }
        let status = child.wait()?;
        let plan = result?;
        ensure!(status.success(), "signer failed");
        Ok(plan)
    }
    pub fn validate(&self, from: Address, code: &[u8]) -> Result<()> {
        ensure!(
            self.start <= u64::MAX - 3
                && from == self.from
                && self.wallet == from.create(self.start)
                && self.hash == keccak256(&self.pk)
                && self.bytecode_hash == keccak256(code),
            "plan does not match relay, key or contract"
        );
        ensure!(
            self.until > now()? + 120 && self.payments.len() == 3,
            "expired or incomplete plan"
        );
        let key = ml_dsa_65::PublicKey::try_from_bytes(self.pk.as_ref().try_into()?)
            .map_err(|e| anyhow!(e))?;
        for (i, p) in self.payments.iter().enumerate() {
            ensure!(
                p.epoch == u8::from(i > 0)
                    && p.signers == PAIRS[i]
                    && key.verify(
                        self.digest(i).as_slice(),
                        p.signature.as_ref().try_into()?,
                        &[]
                    ),
                "payment {i} did not verify"
            );
        }
        Ok(())
    }
    pub fn encode(&self, i: usize, amount: u64) -> Vec<u8> {
        payCall {
            recipient: self.from,
            amount: U256::from(amount),
            sequence: U256::from(i),
            deadline: U256::from(self.until),
            publicKey: self.pk.clone(),
            signature: self.payments[i].signature.clone(),
        }
        .abi_encode()
    }
    pub fn requests(&self, mut code: Vec<u8>) -> Vec<Request> {
        code.extend_from_slice(self.hash.as_slice());
        let mut requests = vec![Request {
            to: None,
            data: code,
            value: DEPOSIT,
            gas: 650000,
        }];
        for (i, &amount) in AMOUNTS.iter().enumerate() {
            requests.push(Request {
                to: Some(self.wallet),
                data: self.encode(i, amount),
                value: 0,
                gas: 475000,
            });
        }
        requests
    }
}

pub struct Request {
    pub to: Option<Address>,
    pub data: Vec<u8>,
    pub value: u64,
    pub gas: u64,
}
impl Request {
    pub fn call(&self, from: Address) -> Value {
        let mut result = json!({"from":from,"data":hex::encode_prefixed(&self.data),"value":format!("0x{:x}",self.value)});
        if let Some(addr) = self.to {
            result["to"] = json!(addr);
        }
        result
    }
    /// EIP-155 legacy transaction, restricted to BSC testnet.
    pub fn signed(&self, key: &SigningKey, sequence: u64, price: u64) -> Result<Vec<u8>> {
        ensure!((1..=1_000_000_000).contains(&price), "unsafe gas price");
        let encode = |v: u64, r: U256, s: U256| {
            let mut fields = vec![];
            sequence.encode(&mut fields);
            price.encode(&mut fields);
            self.gas.encode(&mut fields);
            self.to
                .as_ref()
                .map_or(&[][..], |a| a.as_slice())
                .encode(&mut fields);
            self.value.encode(&mut fields);
            self.data.as_slice().encode(&mut fields);
            v.encode(&mut fields);
            r.encode(&mut fields);
            s.encode(&mut fields);
            let mut out = vec![];
            Header {
                list: true,
                payload_length: fields.len(),
            }
            .encode(&mut out);
            out.extend(fields);
            out
        };
        let hash = keccak256(encode(97, U256::ZERO, U256::ZERO));
        let (sig, recovery) = key.sign_prehash_recoverable(hash.as_slice())?;
        ensure!(!recovery.is_x_reduced(), "unsupported recovery ID");
        Ok(encode(
            97 * 2 + 35 + u64::from(recovery.to_byte()),
            U256::from_be_slice(&sig.r().to_bytes()),
            U256::from_be_slice(&sig.s().to_bytes()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ethers_reference_encoding() -> Result<()> {
        // Public, disposable fixture only.
        let key = SigningKey::from_slice(&[1; 32])?;
        let from = Address::from_private_key(&key);
        let wallet = from.create(3);
        assert_eq!(
            digest(wallet, B256::repeat_byte(3), from, 0, 1800000000),
            alloy_primitives::b256!(
                "5f4500e09400431cd8dac1e9a31e7b0df39412de6b6345d7d8ff2ffc104ffd22"
            )
        );
        let req = Request {
            to: Some(wallet),
            data: hex::decode("12345678")?,
            value: 0,
            gas: 475000,
        };
        assert_eq!(
            hex::encode(req.signed(&key, 3, 100000000)?),
            "f869038405f5e10083073f78942bea3833344507da3019f46dd77a67b34738bc6780841234567881e5a0c60282119efc6aafc8453ea62ef91b23e13af7e81d05711527f359dd28832af7a073c28979132e79f5471f4e1b9897e5fc0f3830f16d4a7410e89a7b9f071f699c"
        );
        assert!(req.signed(&key, 3, 1_000_000_001).is_err());
        Ok(())
    }
}
