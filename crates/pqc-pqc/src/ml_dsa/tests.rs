//! Unit tests for the ML-DSA-65 adapter, official NIST vectors, and
//! randomness-failure mapping.

use super::*;

const KEYGEN_VECTORS: &str = include_str!("../../tests/vectors/ml-dsa-65-keygen.tsv");
const SIGGEN_DETERMINISTIC_VECTORS: &str =
    include_str!("../../tests/vectors/ml-dsa-65-siggen-deterministic.tsv");
const SIGGEN_RANDOMIZED_VECTORS: &str =
    include_str!("../../tests/vectors/ml-dsa-65-siggen-randomized.tsv");
const SIGVER_VECTORS: &str = include_str!("../../tests/vectors/ml-dsa-65-sigver.tsv");

const EXPANDED_SIGNING_KEY_LENGTH: usize = 4032;

fn rows(contents: &str) -> Vec<Vec<&str>> {
    contents
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').collect())
        .collect()
}

fn decode_hex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "hex string must have even length");
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = match pair[0] {
                b'0'..=b'9' => pair[0] - b'0',
                b'a'..=b'f' => pair[0] - b'a' + 10,
                b'A'..=b'F' => pair[0] - b'A' + 10,
                other => panic!("invalid hex byte: {other}"),
            };
            let low = match pair[1] {
                b'0'..=b'9' => pair[1] - b'0',
                b'a'..=b'f' => pair[1] - b'a' + 10,
                b'A'..=b'F' => pair[1] - b'A' + 10,
                other => panic!("invalid hex byte: {other}"),
            };
            (high << 4) | low
        })
        .collect()
}

fn parse_bool(value: &str) -> bool {
    match value {
        "true" => true,
        "false" => false,
        other => panic!("invalid boolean fixture value: {other}"),
    }
}

#[allow(deprecated)]
fn signing_key_from_expanded(bytes: &[u8]) -> Option<MlDsa65SigningKey> {
    let mut expanded = ml_dsa::ExpandedSigningKeyBytes::<MlDsa65>::default();
    if bytes.len() != expanded.as_slice().len() {
        return None;
    }
    expanded.copy_from_slice(bytes);
    Some(MlDsa65SigningKey {
        inner: ExpandedSigningKey::from_expanded(&expanded),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FailingRngError;

impl fmt::Display for FailingRngError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("synthetic randomness failure")
    }
}

impl std::error::Error for FailingRngError {}

struct FailingRng;

impl TryRng for FailingRng {
    type Error = FailingRngError;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Err(FailingRngError)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Err(FailingRngError)
    }

    fn try_fill_bytes(&mut self, _dst: &mut [u8]) -> Result<(), Self::Error> {
        Err(FailingRngError)
    }
}

impl TryCryptoRng for FailingRng {}

#[test]
#[allow(deprecated)]
fn official_nist_keygen_vectors_match_adapter() {
    let provider = MlDsa65Provider::new();
    let vectors = rows(KEYGEN_VECTORS);
    assert_eq!(vectors.len(), 25);

    for row in vectors {
        assert_eq!(row.len(), 4, "keygen row shape");
        let seed = decode_hex(row[1]);
        assert_eq!(seed.len(), SIGNING_KEY_SEED_LENGTH);
        let mut seed_array = [0u8; SIGNING_KEY_SEED_LENGTH];
        seed_array.copy_from_slice(&seed);

        let keypair = provider
            .keypair_from_seed_bytes(&seed_array)
            .expect("seed-based keygen must succeed");
        assert_eq!(
            keypair.verifying_key().as_bytes().as_slice(),
            decode_hex(row[2]).as_slice(),
            "verifying key mismatch for tcId {}",
            row[0]
        );
        let expanded = keypair.signing_key().inner.to_expanded();
        assert_eq!(
            expanded.as_slice(),
            decode_hex(row[3]).as_slice(),
            "expanded signing key mismatch for tcId {}",
            row[0]
        );
        assert_eq!(expanded.len(), EXPANDED_SIGNING_KEY_LENGTH);
    }
}

#[test]
fn official_nist_deterministic_siggen_vectors_match_adapter() {
    let provider = MlDsa65Provider::new();
    let vectors = rows(SIGGEN_DETERMINISTIC_VECTORS);
    assert_eq!(vectors.len(), 15);

    for row in vectors {
        assert_eq!(row.len(), 6, "deterministic siggen row shape");
        let message = decode_hex(row[1]);
        let context = decode_hex(row[2]);
        let pk = decode_hex(row[3]);
        let sk = decode_hex(row[4]);
        let expected_signature = decode_hex(row[5]);
        let signing_key =
            signing_key_from_expanded(&sk).expect("vector expanded signing key length");
        assert_eq!(
            signing_key.inner.verifying_key().encode().as_slice(),
            pk.as_slice(),
            "derived verifying key mismatch for tcId {}",
            row[0]
        );

        let signature = provider
            .sign_deterministic_bytes(&signing_key, &message, &context)
            .expect("deterministic signing must succeed");
        assert_eq!(
            signature.as_bytes().as_slice(),
            expected_signature.as_slice(),
            "signature mismatch for tcId {}",
            row[0]
        );

        let verifying_key = MlDsa65VerifyingKey::from_bytes(&pk).unwrap();
        provider
            .verify(&verifying_key, &message, &context, &signature)
            .expect("generated signature must verify");
    }
}

#[test]
fn official_nist_randomized_siggen_vectors_match_adapter() {
    let provider = MlDsa65Provider::new();
    let vectors = rows(SIGGEN_RANDOMIZED_VECTORS);
    assert_eq!(vectors.len(), 15);

    for row in vectors {
        assert_eq!(row.len(), 7, "randomized siggen row shape");
        let rnd = decode_hex(row[1]);
        assert_eq!(rnd.len(), 32);
        let mut randomness = [0u8; 32];
        randomness.copy_from_slice(&rnd);
        let message = decode_hex(row[2]);
        let context = decode_hex(row[3]);
        let pk = decode_hex(row[4]);
        let sk = decode_hex(row[5]);
        let expected_signature = decode_hex(row[6]);
        let signing_key =
            signing_key_from_expanded(&sk).expect("vector expanded signing key length");

        let signature = provider
            .sign_with_fixed_randomness_bytes(&signing_key, &message, &context, &randomness)
            .expect("fixed-randomness signing must succeed");
        assert_eq!(
            signature.as_bytes().as_slice(),
            expected_signature.as_slice(),
            "signature mismatch for tcId {}",
            row[0]
        );

        let verifying_key = MlDsa65VerifyingKey::from_bytes(&pk).unwrap();
        provider
            .verify(&verifying_key, &message, &context, &signature)
            .expect("generated signature must verify");
    }
}

#[test]
fn official_nist_sigver_vectors_match_adapter() {
    let provider = MlDsa65Provider::new();
    let vectors = rows(SIGVER_VECTORS);
    assert_eq!(vectors.len(), 15);
    let mut saw_valid = false;
    let mut saw_invalid = false;

    for row in vectors {
        assert_eq!(row.len(), 7, "sigver row shape");
        let expected = parse_bool(row[1]);
        let pk = decode_hex(row[3]);
        let message = decode_hex(row[4]);
        let context = decode_hex(row[5]);
        let signature = decode_hex(row[6]);

        let outcome = match (
            MlDsa65VerifyingKey::from_bytes(&pk),
            MlDsa65Signature::from_bytes(&signature),
        ) {
            (Ok(verifying_key), Ok(signature)) => provider
                .verify(&verifying_key, &message, &context, &signature)
                .is_ok(),
            _ => false,
        };
        assert_eq!(
            outcome, expected,
            "verification outcome mismatch for tcId {} ({})",
            row[0], row[2]
        );
        if expected {
            saw_valid = true;
        } else {
            saw_invalid = true;
        }
    }
    assert!(saw_valid && saw_invalid);
}

#[test]
fn randomness_failures_map_to_typed_errors() {
    let provider = MlDsa65Provider::new();
    assert_eq!(
        MlDsa65Provider::keypair_from_rng(&mut FailingRng).unwrap_err(),
        MlDsa65Error::RandomnessUnavailable
    );

    let keypair = provider
        .keypair_from_seed_bytes(&[0x42u8; SIGNING_KEY_SEED_LENGTH])
        .unwrap();
    assert_eq!(
        sign_randomized_with_rng(keypair.signing_key(), b"message", b"", &mut FailingRng)
            .unwrap_err(),
        MlDsa65Error::RandomnessUnavailable
    );
}

#[test]
fn context_length_limit_is_enforced_before_signing() {
    let provider = MlDsa65Provider::new();
    let keypair = provider
        .keypair_from_seed_bytes(&[0x24u8; SIGNING_KEY_SEED_LENGTH])
        .unwrap();
    let long_context = [0u8; MAX_CONTEXT_LENGTH + 1];
    assert_eq!(
        provider
            .sign_deterministic_bytes(keypair.signing_key(), b"message", &long_context)
            .unwrap_err(),
        MlDsa65Error::InvalidContextLength {
            maximum: MAX_CONTEXT_LENGTH,
            actual: MAX_CONTEXT_LENGTH + 1,
        }
    );
}
