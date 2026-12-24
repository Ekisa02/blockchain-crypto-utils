use sha2::{Sha256, Digest};
use ripemd160::Ripemd160;
use hex;

/// SHA-256 hash of input bytes -> hex
pub fn sha256_hex(data: &[u8]) -> String {
    let h = Sha256::digest(data);
    hex::encode(h)
}

/// RIPEMD-160 hash of input bytes -> hex
pub fn ripemd160_hex(data: &[u8]) -> String {
    let h = Ripemd160::digest(data);
    hex::encode(h)
}

/// Double SHA-256 (Bitcoin-style)
pub fn double_sha256_hex(data: &[u8]) -> String {
    let first = Sha256::digest(data);
    let second = Sha256::digest(&first);
    hex::encode(second)
}
