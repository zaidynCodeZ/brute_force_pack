use hex;
use sha2::{Digest, Sha256};

pub trait Verifier {
    fn verify(&self, word: u64) -> bool;  
}

pub struct SHA256 {
    pub target: [u8; 32],
}

impl SHA256 {
    pub fn new(hex_string: &str) -> Result<Self, &'static str> {
        let mut decoded_bytes = [0u8; 32];
        hex::decode_to_slice(&hex_string, &mut decoded_bytes)
            .map_err(|_| "Invalid hex string")?;
        Ok(SHA256 { target: decoded_bytes })
    }

    pub fn from_plaintext(word: &str) -> Result<Self, &'static str> {
        if word.len() > 8 {
            return Err("Plaintext word must be 8 characters or less");
        }
        let target: [u8; 32] = Sha256::digest(word).into();
        Ok(SHA256 { target })
    }
}

impl Verifier for SHA256 {
    fn verify(&self, candidate: u64) -> bool {
        let bytes = candidate.to_be_bytes();
        let start = (candidate.leading_zeros() / 8) as usize;   // trims high (leading) zero bytes
        let digest: [u8; 32] = Sha256::digest(&bytes[start..8]).into();
        digest == self.target
    }
}

pub struct Plaintext {
    pub target: u64,
}

impl Plaintext {
    pub fn new(word: &str) -> Self {
        let mut packed = 0u64;
        let mut shift = 0;
        for c in word.chars().rev() {
            packed |= (c as u64) << shift;
            shift += 8;
        }

        Plaintext { target: packed }
    }
}

impl Verifier for Plaintext {
    fn verify(&self, candidate: u64) -> bool {
        self.target == candidate
    }
}


#[cfg(test)]
mod test {
    use super::*;
}