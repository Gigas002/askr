//! Pure-Rust `[sx-aes-1]` (`GcrSecretExchange`) Diffie-Hellman + AES-128-CBC secret exchange.
//!
//! Wire-compatible with both `gnome-keyring-daemon` (libgcr) and `oo7-daemon`.

use aes::Aes128;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use cbc::cipher::block_padding::Pkcs7;
use cbc::cipher::{BlockModeDecrypt, BlockModeEncrypt, KeyIvInit};
use crypto_bigint::modular::{FixedMontyForm, FixedMontyParams};
use crypto_bigint::{NonZero, Odd, U1536};
use hkdf::Hkdf;
use rand::Rng;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::error::CoreError;
use crate::secret::SecretString;

#[cfg(test)]
mod tests;

const SECTION: &str = "[sx-aes-1]";

/// 1536-bit IKE / RFC 3526 MODP Group 5 prime used by GcrSecretExchange and oo7.
const PRIME: U1536 = U1536::from_be_hex(concat!(
    "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD1",
    "29024E088A67CC74020BBEA63B139B22514A08798E3404DD",
    "EF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245",
    "E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7ED",
    "EE386BFB5A899FA5AE9F24117C4B1FE649286651ECE45B3D",
    "C2007CB8A163BF0598DA48361C55D39A69163FA8FD24CF5F",
    "83655D23DCA3AD961C62F356208552BB9ED529077096966D",
    "670C354E4ABC9804F1746C08CA237327FFFFFFFFFFFFFFFF",
));

/// Ephemeral Diffie-Hellman key pair for one `org.gnome.keyring.internal.Prompter` session.
#[derive(Clone)]
pub struct GcrSecretExchange {
    private: Zeroizing<U1536>,
    public: U1536,
}

impl std::fmt::Debug for GcrSecretExchange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GcrSecretExchange")
            .field("private", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

impl GcrSecretExchange {
    /// Generate a fresh ephemeral 1536-bit DH key pair using the OS CSPRNG.
    #[must_use]
    pub fn generate() -> Self {
        let mut bytes = Zeroizing::new([0u8; U1536::BYTES]);
        rand::rng().fill_bytes(&mut *bytes);
        Self::from_private_bytes(&bytes)
    }

    /// Construct from raw big-endian private key bytes (normalized into `2..p-1`).
    fn from_private_bytes(raw: &[u8; U1536::BYTES]) -> Self {
        let modulus = NonZero::new(PRIME.wrapping_sub(&U1536::from_u8(3)))
            .expect("MODP-1536 prime minus 3 is non-zero");
        let private =
            Zeroizing::new((U1536::from_be_slice(raw) % modulus).wrapping_add(&U1536::from_u8(2)));
        let public = modpow(&U1536::from_u8(2), &private);
        Self { private, public }
    }

    /// Format the initial `[sx-aes-1]` message advertising only our public key.
    #[must_use]
    pub fn public_message(&self) -> String {
        format!(
            "{SECTION}\npublic={}\n",
            BASE64_STANDARD.encode(to_minimal_be(&self.public))
        )
    }

    /// Derive the 16-byte AES-128 transport key from the peer's `[sx-aes-1]` message.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::InvalidExchange`] if the message lacks the `[sx-aes-1]` header,
    /// has a missing/oversized/trivial public key, or HKDF expansion fails.
    pub fn transport_key(&self, peer_message: &str) -> Result<Zeroizing<[u8; 16]>, CoreError> {
        ensure_protocol_header(peer_message)?;
        let raw_pub = extract_field(peer_message, "public")?;
        let peer_public = load_u1536(&raw_pub)?;
        // Reject trivial/out-of-range DH public values (0, 1, or >= p - 1).
        let max_valid = PRIME.wrapping_sub(&U1536::from_u8(1));
        if peer_public <= U1536::from_u8(1) || peer_public >= max_valid {
            return Err(CoreError::InvalidExchange {
                reason: "peer public key out of range",
            });
        }
        let shared = modpow(&peer_public, &self.private);
        let shared_bytes = Zeroizing::new(to_minimal_be(&shared));
        let mut key = Zeroizing::new([0u8; 16]);
        Hkdf::<Sha256>::new(None, &shared_bytes)
            .expand(&[], &mut *key)
            .map_err(|_| CoreError::InvalidExchange {
                reason: "HKDF-SHA256 expansion failed",
            })?;
        Ok(key)
    }

    /// Encrypt `secret` with `key` and a fresh random IV, returning a complete `[sx-aes-1]`
    /// payload carrying `public`, `secret`, and `iv`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::CipherFailed`] if AES-128-CBC initialization fails.
    pub fn encrypted_message(
        &self,
        key: &[u8; 16],
        secret: &SecretString,
    ) -> Result<String, CoreError> {
        let mut iv = [0u8; 16];
        rand::rng().fill_bytes(&mut iv);
        self.encrypted_message_with_iv(key, secret.as_bytes(), &iv)
    }

    fn encrypted_message_with_iv(
        &self,
        key: &[u8; 16],
        plaintext: &[u8],
        iv: &[u8; 16],
    ) -> Result<String, CoreError> {
        let encryptor = cbc::Encryptor::<Aes128>::new_from_slices(key, iv).map_err(|_| {
            CoreError::CipherFailed {
                reason: "invalid AES-128-CBC key or IV length",
            }
        })?;
        let ciphertext = encryptor.encrypt_padded_vec::<Pkcs7>(plaintext);
        Ok(format!(
            "{SECTION}\npublic={}\nsecret={}\niv={}\n",
            BASE64_STANDARD.encode(to_minimal_be(&self.public)),
            BASE64_STANDARD.encode(&ciphertext),
            BASE64_STANDARD.encode(iv),
        ))
    }

    /// Decrypt a `[sx-aes-1]` message using a derived AES-128 `key`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::InvalidExchange`] or [`CoreError::CipherFailed`] on invalid
    /// header, missing fields, bad padding, or non-UTF-8 plaintext.
    pub fn decrypt_message(key: &[u8; 16], message: &str) -> Result<SecretString, CoreError> {
        ensure_protocol_header(message)?;
        let iv = extract_field(message, "iv")?;
        let ciphertext = extract_field(message, "secret")?;
        if ciphertext.is_empty() || !ciphertext.len().is_multiple_of(16) {
            return Err(CoreError::InvalidExchange {
                reason: "ciphertext length is not a positive multiple of 16 bytes",
            });
        }
        let decryptor = cbc::Decryptor::<Aes128>::new_from_slices(key, &iv).map_err(|_| {
            CoreError::CipherFailed {
                reason: "invalid AES-128-CBC key or IV length",
            }
        })?;
        let plain = Zeroizing::new(decryptor.decrypt_padded_vec::<Pkcs7>(&ciphertext).map_err(
            |_| CoreError::CipherFailed {
                reason: "AES-128-CBC PKCS7 decryption failed",
            },
        )?);
        let text = String::from_utf8(plain.to_vec()).map_err(|_| CoreError::CipherFailed {
            reason: "decrypted secret is not valid UTF-8",
        })?;
        Ok(SecretString::new(text))
    }
}

fn modpow(base: &U1536, exponent: &U1536) -> U1536 {
    let params = FixedMontyParams::new(Odd::new(PRIME).expect("MODP-1536 prime is odd"));
    FixedMontyForm::new(base, &params).pow(exponent).retrieve()
}

fn to_minimal_be(value: &U1536) -> Vec<u8> {
    let bytes = value.to_be_bytes();
    let start = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
    bytes[start..].to_vec()
}

fn load_u1536(bytes: &[u8]) -> Result<U1536, CoreError> {
    let width = U1536::BYTES;
    if bytes.is_empty() || bytes.len() > width {
        return Err(CoreError::InvalidExchange {
            reason: "public key length out of bounds",
        });
    }
    let mut buf = [0u8; U1536::BYTES];
    buf[width - bytes.len()..].copy_from_slice(bytes);
    Ok(U1536::from_be_slice(&buf))
}

fn ensure_protocol_header(message: &str) -> Result<(), CoreError> {
    let has_section = message.lines().any(|line| line.trim() == SECTION);
    if has_section {
        Ok(())
    } else {
        Err(CoreError::InvalidExchange {
            reason: "missing [sx-aes-1] header",
        })
    }
}

fn extract_field(message: &str, key: &str) -> Result<Vec<u8>, CoreError> {
    let value = message
        .lines()
        .find_map(|line| {
            let (name, val) = line.split_once('=')?;
            (name.trim() == key).then(|| val.trim())
        })
        .ok_or(CoreError::InvalidExchange {
            reason: "missing required key=value field",
        })?;
    BASE64_STANDARD
        .decode(value)
        .map_err(|_| CoreError::InvalidExchange {
            reason: "field is not valid base64",
        })
}
