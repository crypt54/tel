use crate::error::AppError;
use aws_lc_rs::{agreement, error::Unspecified, rand::SystemRandom};

pub fn generate_keypair() -> Result<(agreement::EphemeralPrivateKey, Vec<u8>), AppError> {
    let rng = SystemRandom::new();
    let private_key = agreement::EphemeralPrivateKey::generate(&agreement::X25519, &rng)?;
    let public_key = private_key.compute_public_key()?;

    Ok((private_key, public_key.as_ref().to_vec()))
}

pub fn generate_sharedkey(
    private_key: agreement::EphemeralPrivateKey,
    peer_public_key: Vec<u8>,
) -> Result<Vec<u8>, AppError> {
    let peer_public_bytes = agreement::UnparsedPublicKey::new(&agreement::X25519, peer_public_key);
    let sharedkey =
        agreement::agree_ephemeral(private_key, peer_public_bytes, Unspecified, |key| {
            Ok(key.to_vec())
        })
        .map_err(|e| AppError::KeyError(e))?;
    Ok(sharedkey)
}
