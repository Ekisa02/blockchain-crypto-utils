use bip39::{Language, Mnemonic, MnemonicType, Seed};
use ed25519_dalek::{Keypair, PublicKey, SecretKey, Signature, Signer, Verifier};
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};
use ripemd160::Ripemd160;
use hex;

/// Generate a new mnemonic and ed25519 keypair derived from its seed.
pub fn generate_mnemonic() -> (String, Vec<u8>) {
    let mnemonic = Mnemonic::new(MnemonicType::Words12, Language::English);
    let seed = Seed::new(&mnemonic, "");
    (mnemonic.phrase().to_string(), seed.as_bytes().to_vec())
}

/// Derive an Ed25519 keypair from raw seed bytes (uses first 32 bytes).
pub fn keypair_from_seed(seed: &[u8]) -> Keypair {
    let seed32 = {
        let mut s = [0u8; 32];
        let n = std::cmp::min(32, seed.len());
        s[..n].copy_from_slice(&seed[..n]);
        s
    };
    let secret = SecretKey::from_bytes(&seed32).expect("32 bytes");
    let public = PublicKey::from(&secret);
    Keypair { secret, public }
}

/// Export private key as hex
pub fn private_key_hex(kp: &Keypair) -> String {
    hex::encode(kp.secret.to_bytes())
}

/// Export public key as hex
pub fn public_key_hex(kp: &Keypair) -> String {
    hex::encode(kp.public.to_bytes())
}

/// Simple address derivation: SHA256(pubkey) -> RIPEMD160 -> hex
pub fn address_from_public(pubkey_bytes: &[u8]) -> String {
    let sha = Sha256::digest(pubkey_bytes);
    let rip = Ripemd160::digest(&sha);
    hex::encode(rip)
}

/// Sign a message with the Keypair
pub fn sign_message(kp: &Keypair, msg: &[u8]) -> Signature {
    kp.sign(msg)
}

/// Verify a signature
pub fn verify_signature(pubkey: &PublicKey, msg: &[u8], sig: &Signature) -> bool {
    pubkey.verify(msg, sig).is_ok()
}
