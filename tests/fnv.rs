//! FNV-1a-128 test vectors.
//!
//! The empty-string vector is the RFC 9923 Test128 offset-basis value
//! (FNV128svalues[0], stored little-endian per RFC 9923 section 2.3):
//! bytes 6c 62 27 2e 07 bb 01 42 62 b8 21 75 62 95 c5 8d.

use ramsey_cert::fnv::{fnv1a128, fnv1a128_hex, FNV1A128_OFFSET_BASIS, FNV1A128_PRIME};

#[test]
fn empty_string_hashes_to_offset_basis() {
    assert_eq!(fnv1a128(b""), FNV1A128_OFFSET_BASIS);
    assert_eq!(FNV1A128_OFFSET_BASIS, 0x6c62272e07bb014262b821756295c58d);
}

#[test]
fn prime_matches_rfc9923() {
    // 2^88 + 2^8 + 0x3B
    assert_eq!(FNV1A128_PRIME, (1u128 << 88) + (1u128 << 8) + 0x3b);
}

#[test]
fn single_byte_a_vector_from_rfc9923() {
    // RFC 9923 Test128 FNV128svalues[1] (test string "a"), stored
    // little-endian: d2 28 cb 69 6f 1a 8c af 78 91 2b 70 4e 4a 89 64
    assert_eq!(fnv1a128(b"a"), 0xd228cb696f1a8caf78912b704e4a8964);
}

#[test]
fn deterministic_and_sensitive() {
    let a = fnv1a128(b"ramsey-cert");
    let b = fnv1a128(b"ramsey-cert");
    assert_eq!(a, b);
    assert_ne!(a, fnv1a128(b"ramsey-cerT"));
    assert_ne!(a, fnv1a128(b"ramsey-cer"));
}

#[test]
fn hex_rendering_is_32_lowercase() {
    let h = fnv1a128_hex(b"");
    assert_eq!(h.len(), 32);
    assert_eq!(h, "6c62272e07bb014262b821756295c58d");
    assert!(h.chars().all(|c| c.is_ascii_hexdigit()));
}
