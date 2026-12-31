//! FNV-1a 128-bit non-cryptographic fingerprint, per RFC 9923.
//!
//! This is a *fingerprint*, not a cryptographic digest: it exists to pin
//! goldens byte-identically across runs and machines, not to resist
//! adversaries (RFC 9923 section 1.2 is explicit that FNV is not
//! collision-resistant).

/// 128-bit FNV prime: 2^88 + 2^8 + 0x3B (RFC 9923, section 5).
pub const FNV1A128_PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013B;

/// 128-bit FNV-1a offset basis.
///
/// RFC 9923 section 2.2 derives the offset bases by applying the n-bit FNV-0
/// algorithm (FNV-1 with offset basis zero: `h = h * prime`, then
/// `h ^= octet`) to the 32-octet ASCII string
/// `chongo <Landon Curt Noll> /\../\`. The same derivation reproduces the
/// published 32-bit basis `0x811c9dc5` and the published 64-bit basis
/// `0xcbf29ce484222325` exactly, which validates the procedure; the
/// 128-bit value below is the result of that derivation.
pub const FNV1A128_OFFSET_BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;

/// FNV-1a 128-bit hash of `data`.
pub fn fnv1a128(data: &[u8]) -> u128 {
    let mut h = FNV1A128_OFFSET_BASIS;
    for &b in data {
        h ^= b as u128;
        h = h.wrapping_mul(FNV1A128_PRIME);
    }
    h
}

/// Lowercase hex rendering (`{:032x}`) of the 128-bit hash — the pinned
/// golden form used throughout this crate's tests and reports.
pub fn fnv1a128_hex(data: &[u8]) -> String {
    format!("{:032x}", fnv1a128(data))
}
