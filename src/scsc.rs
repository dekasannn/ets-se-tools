//! Déchiffrement des sauvegardes SII « ScsC » (AES-256-CBC + zlib).
//!
//! En-tête de 56 octets :
//!   0..4   « ScsC »
//!   4..36  HMAC-SHA256 (non vérifié à la lecture)
//!   36..52 IV (16 octets)
//!   52..56 taille décompressée (u32 LE)
//!   56..   données AES-256-CBC (padding PKCS7) -> flux zlib -> texte SiiNunit (ou BSII)
//!
//! ETS-SII Edit ne chiffre pas : il écrit game.sii en texte SiiNunit, que le jeu relit
//! directement (vérifié en jeu par d'autres éditeurs de sauvegarde ETS2 1.62).

use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use std::io::Read;

// Clé publique fixe utilisée par tous les jeux SCS pour les fichiers « ScsC ».
const KEY: [u8; 32] = [
    0x2a, 0x5f, 0xcb, 0x17, 0x91, 0xd2, 0x2f, 0xb6, 0x02, 0x45, 0xb3, 0xd8, 0x36, 0x9e, 0xd0, 0xb2,
    0xc2, 0x73, 0x71, 0x56, 0x3f, 0xbf, 0x1f, 0x3c, 0x9e, 0xdf, 0x6b, 0x11, 0x82, 0x5a, 0x5d, 0x0a,
];
const HEADER_LEN: usize = 56;

/// Déchiffre et décompresse un fichier « ScsC ». Renvoie le contenu clair.
pub fn decrypt_scsc(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < HEADER_LEN + 16 || &bytes[0..4] != b"ScsC" {
        return Err("Invalid ScsC header.".into());
    }
    let mut iv = [0u8; 16];
    iv.copy_from_slice(&bytes[36..52]);
    let expected = u32::from_le_bytes([bytes[52], bytes[53], bytes[54], bytes[55]]) as usize;
    if expected > 512 * 1024 * 1024 {
        return Err("Invalid declared size.".into());
    }
    let data = &bytes[HEADER_LEN..];
    let padded = data.len() / 16 * 16;
    if padded == 0 {
        return Err("Empty encrypted data.".into());
    }
    let mut buf = data[..padded].to_vec();
    let plain = cbc::Decryptor::<aes::Aes256>::new(&KEY.into(), &iv.into())
        .decrypt_padded_vec_mut::<Pkcs7>(&mut buf)
        .map_err(|_| "Decryption failed (invalid data).".to_string())?;
    let mut out = Vec::with_capacity(expected.min(16 * 1024 * 1024));
    flate2::read::ZlibDecoder::new(&plain[..])
        .read_to_end(&mut out)
        .map_err(|e| format!("Decompression failed: {}", e))?;
    if out.len() != expected {
        return Err(format!(
            "Unexpected decompressed size ({} instead of {}).",
            out.len(),
            expected
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Test manuel : ETSSE_TEST_SII pointe vers une copie de sauvegarde chiffrée (ScsC).
    #[test]
    fn decrypte_une_vraie_sauvegarde() {
        let Ok(path) = std::env::var("ETSSE_TEST_SII") else {
            return;
        };
        let bytes = std::fs::read(&path).expect("lecture");
        assert_eq!(&bytes[0..4], b"ScsC");
        let out = decrypt_scsc(&bytes).expect("déchiffrement");
        assert!(out.starts_with(b"SiiNunit"), "le contenu clair doit être du texte SII");
        assert!(out.windows(15).any(|w| w == b"money_account: "));
    }
}
