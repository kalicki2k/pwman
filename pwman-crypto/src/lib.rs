use anyhow::{anyhow, Result};
use base64::{engine::general_purpose, Engine as _};
use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng as ChaOsRng, Payload, rand_core::RngCore},
    XChaCha20Poly1305, XNonce,
};
use argon2::{Algorithm, Argon2, Params, Version};
use pwman_domain::{Aead as AeadTrait, EncBlob, Kdf as KdfTrait, KdfParams};
use zeroize::Zeroizing;

/// AEAD: XChaCha20-Poly1305
pub struct XChaChaAead;

/// KDF: Argon2id
pub struct Argon2Kdf;

impl AeadTrait for XChaChaAead {
    fn encrypt(&self, key: &[u8; 32], plaintext: &[u8], ad: &[u8]) -> Result<EncBlob> {
        let cipher = XChaCha20Poly1305::new(key.into());
        let nonce: XNonce = XChaCha20Poly1305::generate_nonce(&mut ChaOsRng);
        let ct = cipher
            .encrypt(&nonce, Payload { msg: plaintext, aad: ad })
            .map_err(|_| anyhow!("encryption failed"))?;
        let nonce_b64 = general_purpose::STANDARD.encode(nonce.as_ref() as &[u8]);
        let ciphertext_b64 = general_purpose::STANDARD.encode(ct);
        Ok(EncBlob { nonce_b64, ciphertext_b64 })
    }

    fn decrypt(&self, key: &[u8; 32], blob: &EncBlob, ad: &[u8]) -> Result<Vec<u8>> {
        let cipher = XChaCha20Poly1305::new(key.into());
        let nonce_bytes = general_purpose::STANDARD.decode(&blob.nonce_b64)?;
        let nonce_arr: [u8; 24] = nonce_bytes
            .as_slice()
            .try_into()
            .map_err(|_| anyhow!("invalid nonce length"))?;
        let nonce = XNonce::from(nonce_arr);
        let ct = general_purpose::STANDARD.decode(&blob.ciphertext_b64)?;
        let pt = cipher
            .decrypt(&nonce, Payload { msg: &ct, aad: ad })
            .map_err(|_| anyhow!("decryption failed (wrong key or corrupted data)"))?;
        Ok(pt)
    }
}

impl KdfTrait for Argon2Kdf {
    fn derive(&self, password: &str, params: &KdfParams) -> Result<Zeroizing<[u8; 32]>> {
        let argon2 = Argon2::new(
            Algorithm::Argon2id,
            Version::V0x13,
            Params::new(params.m_cost_kib, params.t_cost, params.p_cost, None)
                .map_err(|e| anyhow!("invalid Argon2 params: {e}"))?,
        );
        let salt = general_purpose::STANDARD.decode(&params.salt_b64)?;
        let mut key = Zeroizing::new([0u8; 32]);
        argon2
            .hash_password_into(password.as_bytes(), &salt, &mut *key)
            .map_err(|e| anyhow!("argon2 derive failed: {e}"))?;
        Ok(key)
    }
}

/// Default-KDF-Parameter (Desktop-freundlich)
pub fn default_kdf_params() -> KdfParams {
    let mut salt = [0u8; 16];
    let mut rng = ChaOsRng;
    rng.fill_bytes(&mut salt);

    KdfParams {
        m_cost_kib: 256 * 1024,
        t_cost: 3,
        p_cost: 1,
        salt_b64: general_purpose::STANDARD.encode(salt),
    }
}

pub fn generate_key32() -> Zeroizing<[u8; 32]> {
    use chacha20poly1305::aead::rand_core::RngCore;
    let mut key = Zeroizing::new([0u8; 32]);
    let mut rng = ChaOsRng;
    rng.fill_bytes(&mut *key);
    key
}
