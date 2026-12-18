use aes_gcm::{
    aead::{Aead, KeyInit, Payload},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use rand::{rngs::OsRng, RngCore};
use sha2::{Digest, Sha256};
use std::path::Path;
use thiserror::Error;
use zeroize::Zeroizing;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("encryption failed")]
    EncryptFailed,
    #[error("decryption failed (corrupted data or wrong key/AAD)")]
    DecryptFailed,
    #[error("invalid nonce length")]
    InvalidNonce,
    #[error("keyring error: {0}")]
    Keyring(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeySource {
    OsKeyring,
    LocalKeyFile,
    EphemeralTest,
}

pub struct CryptoService {
    key: Zeroizing<[u8; 32]>,
}

impl CryptoService {
    pub fn from_raw_key(key: [u8; 32]) -> Self {
        Self {
            key: Zeroizing::new(key),
        }
    }

    pub fn load_or_create(
        service: &str,
        account: &str,
        fallback_key_path: Option<&Path>,
    ) -> Result<(Self, KeySource), CryptoError> {
        match Self::try_keyring(service, account) {
            Ok(svc) => Ok((svc, KeySource::OsKeyring)),
            Err(keyring_err) => {
                if let Some(path) = fallback_key_path {
                    let svc = Self::load_or_create_keyfile(path)?;
                    Ok((svc, KeySource::LocalKeyFile))
                } else {
                    Err(keyring_err)
                }
            }
        }
    }

    fn try_keyring(service: &str, account: &str) -> Result<Self, CryptoError> {
        let entry = keyring::Entry::new(service, account)
            .map_err(|e| CryptoError::Keyring(e.to_string()))?;

        match entry.get_password() {
            Ok(encoded) => {
                let decoded = Zeroizing::new(
                    B64.decode(encoded.trim())
                        .map_err(|e| CryptoError::Keyring(e.to_string()))?,
                );
                if decoded.len() != 32 {
                    return Err(CryptoError::Keyring("invalid master key length".into()));
                }
                let mut raw = [0u8; 32];
                raw.copy_from_slice(&decoded);
                Ok(Self::from_raw_key(raw))
            }
            Err(keyring::Error::NoEntry) => {
                let mut raw = Zeroizing::new([0u8; 32]);
                OsRng.fill_bytes(&mut *raw);
                let encoded = Zeroizing::new(B64.encode(*raw));
                entry
                    .set_password(&encoded)
                    .map_err(|e| CryptoError::Keyring(e.to_string()))?;
                Ok(Self::from_raw_key(*raw))
            }
            Err(e) => Err(CryptoError::Keyring(e.to_string())),
        }
    }

    fn load_or_create_keyfile(path: &Path) -> Result<Self, CryptoError> {
        if path.exists() {
            let content = Zeroizing::new(std::fs::read_to_string(path)?);
            let decoded = Zeroizing::new(
                B64.decode(content.trim())
                    .map_err(|e| CryptoError::Keyring(e.to_string()))?,
            );
            if decoded.len() != 32 {
                return Err(CryptoError::Keyring("invalid keyfile length".into()));
            }
            let mut raw = [0u8; 32];
            raw.copy_from_slice(&decoded);
            restrict_file_permissions(path)?;
            return Ok(Self::from_raw_key(raw));
        }

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut raw = Zeroizing::new([0u8; 32]);
        OsRng.fill_bytes(&mut *raw);
        let encoded = Zeroizing::new(B64.encode(*raw));
        std::fs::write(path, encoded.as_bytes())?;
        restrict_file_permissions(path)?;
        Ok(Self::from_raw_key(*raw))
    }

    pub fn encrypt(&self, plaintext: &[u8], aad: &[u8]) -> Result<(Vec<u8>, [u8; 12]), CryptoError> {
        let cipher = Aes256Gcm::new_from_slice(&*self.key).map_err(|_| CryptoError::EncryptFailed)?;
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = cipher
            .encrypt(nonce, Payload { msg: plaintext, aad })
            .map_err(|_| CryptoError::EncryptFailed)?;
        Ok((ciphertext, nonce_bytes))
    }

    pub fn decrypt(
        &self,
        ciphertext: &[u8],
        nonce: &[u8],
        aad: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, CryptoError> {
        if nonce.len() != 12 {
            return Err(CryptoError::InvalidNonce);
        }
        let cipher = Aes256Gcm::new_from_slice(&*self.key).map_err(|_| CryptoError::DecryptFailed)?;
        let nonce = Nonce::from_slice(nonce);
        let plaintext = cipher
            .decrypt(nonce, Payload { msg: ciphertext, aad })
            .map_err(|_| CryptoError::DecryptFailed)?;
        Ok(Zeroizing::new(plaintext))
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub fn restrict_file_permissions(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(path, perms)?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_decrypt_roundtrip_with_aad() {
        let crypto = CryptoService::from_raw_key([42u8; 32]);
        let plaintext = b"secret clipboard payload";
        let aad = b"payload:hash123";

        let (ciphertext, nonce) = crypto.encrypt(plaintext, aad).expect("encrypt should succeed");
        assert_ne!(ciphertext.as_slice(), plaintext);
        assert_eq!(nonce.len(), 12);

        let decrypted = crypto.decrypt(&ciphertext, &nonce, aad).expect("decrypt should succeed");
        assert_eq!(decrypted.as_slice(), plaintext);
    }

    #[test]
    fn unique_nonces_per_encryption() {
        let crypto = CryptoService::from_raw_key([7u8; 32]);
        let (_, n1) = crypto.encrypt(b"same", b"aad").unwrap();
        let (_, n2) = crypto.encrypt(b"same", b"aad").unwrap();
        assert_ne!(n1, n2);
    }

    #[test]
    fn decrypt_fails_on_wrong_aad_or_tampered_ciphertext() {
        let crypto = CryptoService::from_raw_key([9u8; 32]);
        let (mut ct, nonce) = crypto.encrypt(b"hello", b"col:payload").unwrap();

        assert!(crypto.decrypt(&ct, &nonce, b"col:thumbnail").is_err());

        ct[0] ^= 0xff;
        assert!(crypto.decrypt(&ct, &nonce, b"col:payload").is_err());
    }

    #[test]
    fn sha256_hex_matches_known_digest() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
