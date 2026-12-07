//! Mensagens trocadas entre os dois PCs: quadro de 4 bytes (tamanho) + JSON.
//! O conteúdo de um arquivo vem logo depois da mensagem `File`, em bytes crus.

use crate::index::Entry;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Write};

const MAX_FRAME: u32 = 256 * 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum Msg {
    Hello { device: String, nonce: String },
    Proof { mac: String },
    Index { files: BTreeMap<String, Entry> },
    Want { paths: Vec<String> },
    File { path: String, size: u64 },
    FileMissing { path: String },
    Done,
}

pub fn send<W: Write>(w: &mut W, msg: &Msg) -> Result<()> {
    let body = serde_json::to_vec(msg)?;
    w.write_all(&(body.len() as u32).to_be_bytes())?;
    w.write_all(&body)?;
    Ok(())
}

pub fn recv<R: Read>(r: &mut R) -> Result<Msg> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len);
    if len > MAX_FRAME {
        bail!("mensagem grande demais ({len} bytes)");
    }
    let mut body = vec![0u8; len as usize];
    r.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

/// Chave de 32 bytes derivada da senha de pareamento.
pub fn derive_key(secret: &str) -> [u8; 32] {
    blake3::derive_key("espelho v1 pareamento", secret.as_bytes())
}

/// Prova de que conhecemos a senha, amarrada ao nonce do outro lado.
pub fn proof(key: &[u8; 32], their_nonce: &str, my_device: &str) -> String {
    let mut data = their_nonce.as_bytes().to_vec();
    data.push(0);
    data.extend_from_slice(my_device.as_bytes());
    blake3::keyed_hash(key, &data).to_hex().to_string()
}
