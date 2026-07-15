//! Disk persistence for the in-memory VFS.
//!
//! Sector 0: header (magic + blob length)
//! Sector 1+: serialized file archive

use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;
use super::{write_file, read_file, list_dir, create_dir, remove_node, resolve_path};

const MAGIC: &[u8; 8] = b"NOVOS001";
const HEADER_SECTOR: u32 = 0;
const DATA_START_SECTOR: u32 = 1;

pub fn disk_available() -> bool {
    *crate::ata::DISK_PRESENT.lock()
}

/// Serialize all files under / into a blob.
pub fn export_vfs() -> Vec<u8> {
    let mut blob = Vec::new();
    collect_files("/", &mut blob);
    blob
}

fn collect_files(path: &str, blob: &mut Vec<u8>) {
    if let Ok(entries) = list_dir(path) {
        for (name, is_dir) in entries {
            let full = if path == "/" {
                format!("/{}", name)
            } else {
                format!("{}/{}", path, name)
            };
            if is_dir {
                collect_files(&full, blob);
            } else if let Ok(data) = read_file(&full) {
                let path_bytes = full.as_bytes();
                let plen = path_bytes.len() as u16;
                blob.extend_from_slice(&plen.to_le_bytes());
                blob.extend_from_slice(path_bytes);
                let dlen = data.len() as u32;
                blob.extend_from_slice(&dlen.to_le_bytes());
                blob.extend_from_slice(&data);
            }
        }
    }
}

/// Restore VFS from a blob (keeps / structure, replaces file contents).
pub fn import_vfs(blob: &[u8]) -> Result<u32, &'static str> {
    let mut offset = 0usize;
    let mut count = 0u32;

    // Clear user-created files but keep default dirs
    for path in ["/garage", "/logs", "/config"] {
        if let Ok(entries) = list_dir(path) {
            for (name, is_dir) in entries {
                if !is_dir {
                    let full = format!("/{}/{}", path.trim_start_matches('/'), name);
                    let _ = remove_node(&full);
                }
            }
        }
    }

    while offset + 6 <= blob.len() {
        let plen = u16::from_le_bytes([blob[offset], blob[offset + 1]]) as usize;
        offset += 2;
        if offset + plen + 4 > blob.len() {
            break;
        }
        let path = core::str::from_utf8(&blob[offset..offset + plen])
            .map_err(|_| "Invalid path encoding")?;
        offset += plen;

        let dlen = u32::from_le_bytes([
            blob[offset], blob[offset + 1], blob[offset + 2], blob[offset + 3],
        ]) as usize;
        offset += 4;
        if offset + dlen > blob.len() {
            break;
        }
        let data = blob[offset..offset + dlen].to_vec();
        offset += dlen;

        ensure_parent_dirs(path)?;
        let _ = write_file(path, data);
        count += 1;
    }
    Ok(count)
}

fn ensure_parent_dirs(path: &str) -> Result<(), &'static str> {
    let norm = super::normalize_path("/", path);
    let mut parts = norm.split('/').filter(|s| !s.is_empty()).peekable();
    let mut current = String::from("/");
    while let Some(part) = parts.next() {
        if parts.peek().is_some() {
            let dir_path = if current == "/" {
                format!("/{}", part)
            } else {
                format!("{}/{}", current, part)
            };
            if resolve_path(&dir_path).is_none() {
                let _ = create_dir(&dir_path);
            }
            current = dir_path;
        }
    }
    Ok(())
}

pub fn save_to_disk() -> Result<u32, &'static str> {
    if !disk_available() {
        return Err("No ATA disk attached");
    }

    let blob = export_vfs();
    let total_sectors = 1 + (blob.len() + 511) / 512;

    let mut header = [0u8; 512];
    header[..8].copy_from_slice(MAGIC);
    header[8..12].copy_from_slice(&(blob.len() as u32).to_le_bytes());
    header[12..16].copy_from_slice(&(total_sectors as u32).to_le_bytes());

    crate::ata::write_sector(HEADER_SECTOR, &header)?;

    let mut sector = [0u8; 512];
    let mut blob_offset = 0usize;
    let mut lba = DATA_START_SECTOR;

    while blob_offset < blob.len() {
        sector.fill(0);
        let end = (blob_offset + 512).min(blob.len());
        sector[..end - blob_offset].copy_from_slice(&blob[blob_offset..end]);
        crate::ata::write_sector(lba, &sector)?;
        blob_offset = end;
        lba += 1;
    }

    Ok(blob.len() as u32)
}

pub fn load_from_disk() -> Result<u32, &'static str> {
    if !disk_available() {
        return Err("No ATA disk attached");
    }

    let mut header = [0u8; 512];
    crate::ata::read_sector(HEADER_SECTOR, &mut header)?;

    if &header[..8] != MAGIC {
        return Err("No NovOS data on disk");
    }

    let blob_len = u32::from_le_bytes([header[8], header[9], header[10], header[11]]) as usize;
    if blob_len == 0 {
        return Ok(0);
    }

    let mut blob = Vec::with_capacity(blob_len);
    let mut lba = DATA_START_SECTOR;
    let mut remaining = blob_len;

    while remaining > 0 {
        let mut sector = [0u8; 512];
        crate::ata::read_sector(lba, &mut sector)?;
        let take = remaining.min(512);
        blob.extend_from_slice(&sector[..take]);
        remaining -= take;
        lba += 1;
    }

    import_vfs(&blob)
}
