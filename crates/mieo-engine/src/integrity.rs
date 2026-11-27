//! File integrity: size check and optional SHA-256 verification.

use sha2::{Digest, Sha256};
use std::io::Read;
use crate::error::{EngineError, Result};

pub fn file_sha256(path: &std::path::Path) -> Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 { break; }
        h.update(&buf[..n]);
    }
    Ok(hex_encode(&h.finalize()))
}

pub fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Verify size, and hash when a trusted reference hash was supplied.
pub fn verify(path: &std::path::Path, expected_size: Option<u64>, expected_sha256: Option<&str>) -> Result<()> {
    if let Some(size) = expected_size {
        let actual = std::fs::metadata(path)?.len();
        if actual != size {
            return Err(EngineError::Integrity {
                expected: format!("{size} bytes"),
                actual: format!("{actual} bytes"),
            });
        }
    }
    if let Some(hash) = expected_sha256 {
        let actual = file_sha256(path)?;
        if !actual.eq_ignore_ascii_case(hash) {
            return Err(EngineError::Integrity {
                expected: hash.to_string(),
                actual,
            });
        }
    }
    Ok(())
}
