//! KunCipher research API for threshold ML-DSA-44 and ML-DSA-65 approvals.
//!
//! See [`threshold`] for joint signing. The separate [`ApprovalPolicy`] uses two independent signatures.

#![forbid(unsafe_code)]

pub mod threshold;

use ml_dsa::{KeyInit, MlDsa65, Verifier};

pub use ml_dsa::{Generate, Keypair, Signer};
pub type SigningKey = ml_dsa::SigningKey<MlDsa65>;
pub type PublicKey = ml_dsa::VerifyingKey<MlDsa65>;
pub type Signature = ml_dsa::Signature<MlDsa65>;

/// Verify one standard ML-DSA-65 signature (pure mode, empty FIPS 204 context).
/// The caller must supply a previously authenticated public key.
pub fn verify_detached(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<(), ml_dsa::Error> {
    let key = PublicKey::new_from_slice(public_key).map_err(|_| ml_dsa::Error::new())?;
    key.verify(message, &Signature::try_from(signature)?)
}

/// A pair of public keys enrolled independently by the application.
/// A single key cannot be registered in both slots.
pub struct ApprovalPolicy {
    device: PublicKey,
    service: PublicKey,
}

/// Inputs shared by both signers. The application issues and consumes each
/// request ID once and defines a single canonical representation of the action.
pub struct Request<'a> {
    pub id: [u8; 32],
    pub action: &'a [u8],
}

impl ApprovalPolicy {
    pub fn new(device: PublicKey, service: PublicKey) -> Result<Self, ml_dsa::Error> {
        if device == service {
            return Err(ml_dsa::Error::new());
        }
        Ok(Self { device, service })
    }

    // All fields before action have fixed lengths in v1. The ordered public
    // keys bind approvals to this policy, including each participant's role.
    fn message(&self, request: &Request<'_>) -> Vec<u8> {
        let mut buf = b"KunCipher/dual-approval/ML-DSA-65/v1\0".to_vec();
        buf.extend_from_slice(&self.device.encode());
        buf.extend_from_slice(&self.service.encode());
        buf.extend_from_slice(&request.id);
        buf.extend_from_slice(request.action);
        buf
    }

    /// Call separately on each participant after local authorization.
    /// No signing operation needs the other participant's secret key.
    pub fn approve(
        &self,
        signer: &SigningKey,
        request: &Request<'_>,
    ) -> Result<Signature, ml_dsa::Error> {
        let key = signer.verifying_key();
        if key != self.device && key != self.service {
            return Err(ml_dsa::Error::new());
        }
        signer.try_sign(&self.message(request))
    }

    /// Require both signatures in role order. Never take the policy itself
    /// from the party presenting the signatures.
    pub fn verify(
        &self,
        request: &Request<'_>,
        device_signature: &[u8],
        service_signature: &[u8],
    ) -> Result<(), ml_dsa::Error> {
        let message = self.message(request);
        self.device
            .verify(&message, &Signature::try_from(device_signature)?)?;
        self.service
            .verify(&message, &Signature::try_from(service_signature)?)
    }
}
