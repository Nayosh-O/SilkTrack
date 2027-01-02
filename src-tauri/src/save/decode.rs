//! Décodage d'une sauvegarde `userX.dat` vers JSON, en lecture seule.
//!
//! Format du fichier :
//! en-tête .NET (22 octets) | longueur (LEB128) | Base64(AES-256-ECB(JSON)) | 0x0B

use std::fmt;
use std::fs;
use std::path::Path;

use aes::cipher::{generic_array::GenericArray, BlockDecrypt, KeyInit};
use aes::Aes256;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;

const HEADER: [u8; 22] = [
    0x00, 0x01, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x06, 0x01, 0x00, 0x00, 0x00,
];
const FOOTER: u8 = 0x0B;
const KEY: &[u8; 32] = b"UKu52ePUBwetZ9wNX88o54dnfKRu0T1l";
const BLOCK_SIZE: usize = 16;

#[derive(Debug)]
pub enum DecodeError {
    Io(std::io::Error),
    /// Le fichier n'a pas la structure attendue (ou est incomplet).
    Format(&'static str),
    Base64(base64::DecodeError),
    Json(serde_json::Error),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "lecture impossible : {e}"),
            Self::Format(msg) => write!(f, "sauvegarde non reconnue : {msg}"),
            Self::Base64(e) => write!(f, "Base64 invalide : {e}"),
            Self::Json(e) => write!(f, "JSON invalide : {e}"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Lit et décode une sauvegarde. Le fichier n'est jamais ouvert en écriture.
pub fn decode_file(path: &Path) -> Result<Value, DecodeError> {
    let bytes = fs::read(path).map_err(DecodeError::Io)?;
    decode_bytes(&bytes)
}

/// Lit une sauvegarde `.dat`, ou un `.json` déjà décodé. Le fichier n'est jamais ouvert en écriture.
pub fn read_save(path: &Path) -> Result<Value, DecodeError> {
    let is_json = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
    if !is_json {
        return decode_file(path);
    }
    let bytes = fs::read(path).map_err(DecodeError::Io)?;
    // Un fichier enregistré par un éditeur Windows peut commencer par un BOM UTF-8.
    let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    serde_json::from_slice(json).map_err(DecodeError::Json)
}

/// Décode le contenu d'une sauvegarde déjà chargé en mémoire.
pub fn decode_bytes(bytes: &[u8]) -> Result<Value, DecodeError> {
    let rest = bytes
        .strip_prefix(&HEADER)
        .ok_or(DecodeError::Format("en-tête inattendu"))?;
    let rest = rest
        .strip_suffix(&[FOOTER])
        .ok_or(DecodeError::Format("octet de fin absent"))?;

    let (length, payload) = read_length(rest)?;
    if payload.len() != length {
        return Err(DecodeError::Format("longueur incohérente"));
    }

    let data = STANDARD.decode(payload).map_err(DecodeError::Base64)?;
    let json = decrypt(data)?;
    serde_json::from_slice(&json).map_err(DecodeError::Json)
}

/// Lit la longueur encodée en LEB128 et renvoie aussi les octets qui suivent.
fn read_length(bytes: &[u8]) -> Result<(usize, &[u8]), DecodeError> {
    let mut length = 0usize;
    // Une longueur .NET tient sur 5 octets au maximum.
    for (i, &byte) in bytes.iter().take(5).enumerate() {
        length |= usize::from(byte & 0x7F) << (7 * i);
        if byte & 0x80 == 0 {
            return Ok((length, &bytes[i + 1..]));
        }
    }
    Err(DecodeError::Format("longueur illisible"))
}

/// Déchiffre en AES-256-ECB puis retire le remplissage PKCS7.
fn decrypt(mut data: Vec<u8>) -> Result<Vec<u8>, DecodeError> {
    if data.is_empty() || !data.len().is_multiple_of(BLOCK_SIZE) {
        return Err(DecodeError::Format("taille chiffrée invalide"));
    }

    let cipher = Aes256::new(GenericArray::from_slice(KEY));
    for block in data.as_chunks_mut::<BLOCK_SIZE>().0 {
        cipher.decrypt_block(GenericArray::from_mut_slice(block));
    }

    let padding = usize::from(data[data.len() - 1]);
    let valid = (1..=BLOCK_SIZE).contains(&padding)
        && data[data.len() - padding..]
            .iter()
            .all(|&b| usize::from(b) == padding);
    if !valid {
        return Err(DecodeError::Format("remplissage invalide"));
    }
    data.truncate(data.len() - padding);
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_decoded_json_file_with_or_without_bom() {
        let folder = std::env::temp_dir().join(format!("silktrack-json-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let plain = folder.join("user1.json");
        let bom = folder.join("user2.JSON");
        fs::write(&plain, r#"{"playerData":{"geo":5}}"#).unwrap();
        fs::write(&bom, b"\xEF\xBB\xBF{\"playerData\":{\"geo\":7}}").unwrap();

        assert_eq!(read_save(&plain).unwrap()["playerData"]["geo"], 5);
        assert_eq!(read_save(&bom).unwrap()["playerData"]["geo"], 7);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn refuses_a_file_that_is_not_a_save() {
        let folder = std::env::temp_dir().join(format!("silktrack-bad-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("notes.dat");
        fs::write(&file, "bonjour").unwrap();

        assert!(matches!(read_save(&file), Err(DecodeError::Format(_))));
        fs::remove_dir_all(folder).unwrap();
    }
}
