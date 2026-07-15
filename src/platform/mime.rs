//! System-wide MIME and File Type Service
//!
//! Provides file type resolution based on extensions.
//! Used by applications to determine how to open or render files.

use alloc::string::String;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MimeType {
    Image,
    Text,
    Executable,
    Archive,
    Directory,
    Config,
    Unknown,
}

/// Look up the internal MimeType for a given filename
pub fn lookup(filename: &str) -> MimeType {
    if filename.is_empty() || filename == "/" {
        return MimeType::Directory;
    }

    if let Some(ext) = extract_extension(filename) {
        match ext {
            "png" | "jpg" | "jpeg" | "bmp" => MimeType::Image,
            "txt" | "md" | "rs" | "json" => MimeType::Text,
            "exe" | "bin" | "elf" => MimeType::Executable,
            "zip" | "tar" | "gz" => MimeType::Archive,
            "cfg" | "toml" | "ini" => MimeType::Config,
            _ => MimeType::Unknown,
        }
    } else {
        // If there's no extension, it could be a binary or unknown
        MimeType::Unknown
    }
}

/// Returns the NDL icon name/glyph for a given filename
pub fn icon(filename: &str, is_dir: bool) -> &'static str {
    if is_dir {
        return "📁";
    }

    match lookup(filename) {
        MimeType::Image => "🖼️",
        MimeType::Text => "📄",
        MimeType::Executable => "⚙️",
        MimeType::Archive => "📦",
        MimeType::Config => "🛠️",
        MimeType::Directory => "📁",
        MimeType::Unknown => "📄",
    }
}

/// Helper to get the extension part of a filename
fn extract_extension(filename: &str) -> Option<&str> {
    if let Some(idx) = filename.rfind('.') {
        if idx > 0 && idx < filename.len() - 1 {
            return Some(&filename[idx + 1..]);
        }
    }
    None
}
