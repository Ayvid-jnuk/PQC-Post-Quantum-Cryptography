//! Unit tests for the ML-KEM-768 adapter and official NIST vectors.

use super::*;

const KEYGEN_VECTORS: &str = include_str!("../../tests/vectors/ml-kem-768-keygen.tsv");
const ENCAPSULATION_VECTORS: &str =
    include_str!("../../tests/vectors/ml-kem-768-encapsulation.tsv");
const DECAPSULATION_VECTORS: &str =
    include_str!("../../tests/vectors/ml-kem-768-decapsulation.tsv");
const DECAPSULATION_KEY_CHECK_VECTORS: &str =
    include_str!("../../tests/vectors/ml-kem-768-decapsulation-key-check.tsv");
const ENCAPSULATION_KEY_CHECK_VECTORS: &str =
    include_str!("../../tests/vectors/ml-kem-768-encapsulation-key-check.tsv");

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
fn decapsulation_key_from_expanded(bytes: &[u8]) -> Option<MlKem768DecapsulationKey> {
    let mut expanded = ml_kem::ExpandedDecapsulationKey::<MlKem768>::default();
    if bytes.len() != expanded.as_slice().len() {
        return None;
    }
    expanded.copy_from_slice(bytes);
    <DecapsulationKey768 as ml_kem::ExpandedKeyEncoding>::from_expanded_bytes(&expanded)
        .ok()
        .map(|inner| MlKem768DecapsulationKey { inner })
}

#[test]
#[allow(deprecated)]
fn official_nist_keygen_vectors_match_adapter() {
    let provider = MlKem768Provider::new();
    let vectors = rows(KEYGEN_VECTORS);
    assert_eq!(vectors.len(), 25);

    for row in vectors {
        assert_eq!(row.len(), 5, "keygen row shape");
        let d = decode_hex(row[1]);
        let z = decode_hex(row[2]);
        assert_eq!(d.len(), 32);
        assert_eq!(z.len(), 32);
        let mut seed = [0u8; DECAPSULATION_KEY_SEED_LENGTH];
        seed[..32].copy_from_slice(&d);
        seed[32..].copy_from_slice(&z);

        let keypair = provider
            .keypair_from_seed_bytes(&seed)
            .expect("seed-based keygen must succeed");
        assert_eq!(
            keypair.encapsulation_key().as_bytes().as_slice(),
            decode_hex(row[3]).as_slice(),
            "encapsulation key mismatch for tcId {}",
            row[0]
        );
        let expanded = <DecapsulationKey768 as ml_kem::ExpandedKeyEncoding>::to_expanded_bytes(
            &keypair.decapsulation_key.inner,
        );
        assert_eq!(
            expanded.as_slice(),
            decode_hex(row[4]).as_slice(),
            "expanded decapsulation key mismatch for tcId {}",
            row[0]
        );
    }
}

#[test]
fn official_nist_encapsulation_vectors_match_adapter() {
    let provider = MlKem768Provider::new();
    let vectors = rows(ENCAPSULATION_VECTORS);
    assert_eq!(vectors.len(), 25);

    for row in vectors {
        assert_eq!(row.len(), 6, "encapsulation row shape");
        let key = MlKem768EncapsulationKey::from_bytes(&decode_hex(row[1]))
            .expect("vector encapsulation key must validate");
        let mut m = [0u8; 32];
        m.copy_from_slice(&decode_hex(row[5]));
        let encapsulation = provider
            .encapsulate_deterministic_bytes(&key, &m)
            .expect("deterministic encapsulation must succeed");
        assert_eq!(
            encapsulation.ciphertext().as_bytes().as_slice(),
            decode_hex(row[3]).as_slice(),
            "ciphertext mismatch for tcId {}",
            row[0]
        );
        assert_eq!(
            encapsulation.shared_secret().expose_secret().as_slice(),
            decode_hex(row[4]).as_slice(),
            "shared secret mismatch for tcId {}",
            row[0]
        );

        let decapsulation_key = decapsulation_key_from_expanded(&decode_hex(row[2]))
            .expect("vector decapsulation key must validate");
        let recovered = provider
            .decapsulate(&decapsulation_key, encapsulation.ciphertext())
            .expect("decapsulation must succeed");
        assert_eq!(
            recovered.expose_secret(),
            encapsulation.shared_secret().expose_secret(),
            "sender and receiver shared secrets differ for tcId {}",
            row[0]
        );
    }
}

#[test]
fn official_nist_decapsulation_vectors_include_implicit_rejection() {
    let provider = MlKem768Provider::new();
    let vectors = rows(DECAPSULATION_VECTORS);
    assert_eq!(vectors.len(), 10);
    let mut saw_valid = false;
    let mut saw_modified = false;

    for row in vectors {
        assert_eq!(row.len(), 7, "decapsulation row shape");
        let test_passed = parse_bool(row[1]);
        let decapsulation_key = decapsulation_key_from_expanded(&decode_hex(row[4]))
            .expect("vector decapsulation key must validate");
        let ciphertext = MlKem768Ciphertext::from_bytes(&decode_hex(row[5]))
            .expect("vector ciphertext must have valid length");
        let shared = provider
            .decapsulate(&decapsulation_key, &ciphertext)
            .expect("decapsulation must succeed even for modified ciphertexts");
        assert_eq!(
            shared.expose_secret().as_slice(),
            decode_hex(row[6]).as_slice(),
            "shared secret mismatch for tcId {} ({})",
            row[0],
            row[2]
        );
        if test_passed {
            saw_valid = true;
        } else {
            saw_modified = true;
        }
    }
    assert!(saw_valid && saw_modified);
}

#[test]
fn official_nist_encapsulation_key_check_vectors_match_adapter() {
    let provider = MlKem768Provider::new();
    let vectors = rows(ENCAPSULATION_KEY_CHECK_VECTORS);
    assert_eq!(vectors.len(), 10);

    for row in vectors {
        assert_eq!(row.len(), 5, "encapsulationKeyCheck row shape");
        let expected_valid = parse_bool(row[1]);
        let bytes = decode_hex(row[3]);
        let imported = MlKem768EncapsulationKey::from_bytes(&bytes);
        assert_eq!(
            imported.is_ok(),
            expected_valid,
            "key validation outcome mismatch for tcId {} ({})",
            row[0],
            row[2]
        );
        assert_eq!(
            provider.import_encapsulation_key(&bytes).is_ok(),
            expected_valid
        );
        if !expected_valid {
            assert!(matches!(
                imported,
                Err(MlKem768Error::InvalidEncapsulationKeyEncoding)
            ));
        }
    }
}

#[test]
fn official_nist_decapsulation_key_check_vectors_validate_expanded_keys() {
    let vectors = rows(DECAPSULATION_KEY_CHECK_VECTORS);
    assert_eq!(vectors.len(), 10);

    for row in vectors {
        assert_eq!(row.len(), 5, "decapsulationKeyCheck row shape");
        let expected_valid = parse_bool(row[1]);
        let decapsulation_key = decapsulation_key_from_expanded(&decode_hex(row[4]));
        assert_eq!(
            decapsulation_key.is_some(),
            expected_valid,
            "decapsulation key validation outcome mismatch for tcId {} ({})",
            row[0],
            row[2]
        );
    }
}
