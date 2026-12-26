#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use wasm_bindgen::prelude::*;

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().into()
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len() / 2);
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char).to_digit(16)?;
        let lo = (b[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
        i += 2;
    }
    Some(out)
}

fn proof_span(html: &str) -> Option<(usize, usize)> {
    let marker = "<meta name=\"merkle-proof\" content=\"";
    let start = html.find(marker)? + marker.len();
    let end = html[start..].find('"')? + start;
    Some((start, end))
}

pub fn strip_proof(html: &str) -> String {
    match proof_span(html) {
        Some((a, b)) => format!("{}{}{}", &html[..a], "", &html[b..]),
        None => html.to_string(),
    }
}

pub fn leaf_of_html(html: &str) -> [u8; 32] {
    sha256(strip_proof(html).as_bytes())
}

pub fn fold_proof(leaf: &[u8; 32], proof: &str, root: &[u8; 32]) -> bool {
    let mut cur = *leaf;
    if proof.is_empty() {
        return &cur == root;
    }
    for entry in proof.split(',') {
        if entry == "U" {
            continue;
        }
        let Some((side, hexpart)) = entry.split_at_checked(1) else {
            return false;
        };
        let Some(sib) = hex_decode(hexpart) else {
            return false;
        };
        if sib.len() != 32 {
            return false;
        }
        let mut pair = Vec::with_capacity(64);
        if side == "L" {
            pair.extend_from_slice(&sib);
            pair.extend_from_slice(&cur);
        } else if side == "R" {
            pair.extend_from_slice(&cur);
            pair.extend_from_slice(&sib);
        } else {
            return false;
        }
        cur = sha256(&pair);
    }
    &cur == root
}

pub fn verify_root_signature(pubkey_raw: &[u8], root_raw: &[u8], sig_raw: &[u8]) -> bool {
    use ed25519_dalek::{Signature, Verifier, VerifyingKey};
    if pubkey_raw.len() != 32 || sig_raw.len() != 64 {
        return false;
    }
    let Ok(key) = VerifyingKey::from_bytes(pubkey_raw.try_into().unwrap()) else {
        return false;
    };
    let sig = Signature::from_bytes(sig_raw.try_into().unwrap());
    key.verify(root_raw, &sig).is_ok()
}

#[wasm_bindgen]
pub fn verify_page(html: &str, proof: &str, root_hex: &str) -> bool {
    let Some(root_bytes) = hex_decode(root_hex.trim()) else {
        return false;
    };
    if root_bytes.len() != 32 {
        return false;
    }
    let root: [u8; 32] = root_bytes.try_into().unwrap();
    fold_proof(&leaf_of_html(html), proof, &root)
}

pub const PINNED_PUBKEY_HEX: &str =
    "e20530b6b032fe9c6fd88bb82e3537f3647c87dc26109827be89c7803364194d";

#[wasm_bindgen]
pub fn verify_root(signed_hex: &str, sig_hex: &str) -> bool {
    let (Some(pk), Some(signed), Some(sig)) = (
        hex_decode(PINNED_PUBKEY_HEX),
        hex_decode(signed_hex.trim()),
        hex_decode(sig_hex.trim()),
    ) else {
        return false;
    };
    verify_root_signature(&pk, &signed, &sig)
}

#[wasm_bindgen]
pub fn verify_page_anchored(
    html: &str,
    proof: &str,
    root_hex: &str,
    signed_hex: &str,
    sig_hex: &str,
) -> bool {
    verify_root(signed_hex, sig_hex) && verify_page(html, proof, root_hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex32(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    #[test]
    fn sha256_empty_vector() {
        assert_eq!(
            hex32(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn rfc8032_vector_verifies() {
        let pk = hex_decode("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a").unwrap();
        let sig = hex_decode("18d0b7f5338df220d1ec7c8e820a9f59afcb5dbd480d04842e5d3a8f139efd9b5ab4fe6ff283ab7667f4736530bf8ea25f189083283280c5acc05ac4a5fdc609").unwrap();
        assert!(verify_root_signature(&pk, b"x", &sig));
        assert!(!verify_root_signature(&pk, b"", &sig));
    }

    #[test]
    fn merkle_fold_roundtrip() {
        let leaf = sha256(b"leaf");
        let sib = sha256(b"sib");
        let mut pair = leaf.to_vec();
        pair.extend_from_slice(&sib);
        let root = sha256(&pair);
        let proof = format!("R{}", hex32(&sib));
        assert!(fold_proof(&leaf, &proof, &root));
        assert!(!fold_proof(&leaf, &format!("L{}", hex32(&sib)), &root));
    }

    #[test]
    fn malformed_proof_entries_rejected() {
        let leaf = sha256(b"leaf");
        for bad in [",", "R", "é00", ",,", "Rzz"] {
            assert!(!fold_proof(&leaf, bad, &leaf), "proof {bad:?}");
        }
    }

    #[test]
    fn rfc_vector_rejected_under_pinned_key() {
        let sig = "18d0b7f5338df220d1ec7c8e820a9f59afcb5dbd480d04842e5d3a8f139efd9b5ab4fe6ff283ab7667f4736530bf8ea25f189083283280c5acc05ac4a5fdc609";
        let signed = "78";
        assert!(!verify_root(signed, sig));
    }

    #[test]
    fn page_proof_ignores_embedded_value() {
        let html = "<meta name=\"merkle-proof\" content=\"anything\"><p>x</p>";
        let leaf = leaf_of_html(html);
        let root = leaf;
        assert!(verify_page(html, "", &hex32(&root)));
    }
}
