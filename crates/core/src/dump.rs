use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

use blake3::Hasher;

#[derive(Debug, thiserror::Error)]
pub enum DumpError {
    #[error("fichier illisible")]
    Io(#[from] std::io::Error),
    #[error("ce n'est pas un dump 3DS (magie NCSD absente)")]
    NotNcsd,
    #[error("dump tronqué")]
    Truncated,
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub enum Region {
    Usa,
    Eur,
    Jpn,
    Kor,
    Unknown,
}

#[derive(Debug, serde::Serialize)]
pub struct DumpInfo {
    pub title_id: u64,
    pub region: Region,
    pub size: u64,
    pub fingerprint: String,
}

pub fn inspect(path: &Path) -> Result<DumpInfo, DumpError> {
    let mut f = File::open(path)?;
    let size = f.metadata()?.len();
    if size < 0x4000 {
        return Err(DumpError::Truncated);
    }

    let mut head = [0u8; 0x200];
    f.read_exact(&mut head)?;
    if &head[0x100..0x104] != b"NCSD" {
        return Err(DumpError::NotNcsd);
    }

    let part_off = u32::from_le_bytes(head[0x120..0x124].try_into().unwrap()) as u64 * 0x200;

    let mut part = [0u8; 0x200];
    f.seek(SeekFrom::Start(part_off))?;
    f.read_exact(&mut part)?;
    if &part[0x100..0x104] != b"NCCH" {
        return Err(DumpError::NotNcsd);
    }

    let title_id = u64::from_le_bytes(part[0x118..0x120].try_into().unwrap());
    let region = match part[0x15F] {
        b'E' => Region::Usa,
        b'P' => Region::Eur,
        b'J' => Region::Jpn,
        b'K' => Region::Kor,
        _ => Region::Unknown,
    };

    let mut h = Hasher::new();
    h.update(&head);
    h.update(&part);
    h.update(&size.to_le_bytes());

    let mut buf = vec![0u8; 1 << 20];
    f.seek(SeekFrom::Start(part_off))?;
    f.read_exact(&mut buf)?;
    h.update(&buf);
    f.seek(SeekFrom::End(-(1 << 20)))?;
    f.read_exact(&mut buf)?;
    h.update(&buf);

    Ok(DumpInfo {
        title_id,
        region,
        size,
        fingerprint: h.finalize().to_hex().to_string(),
    })
}