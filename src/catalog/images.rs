// SPDX-License-Identifier: GPL-3.0-only
//! Wallpaper image discovery.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ImageEntry {
    pub path: PathBuf,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub animated: bool,
    pub mtime: u64,
}

pub fn scan(dir: &Path, recursive: bool, extensions: &[String]) -> Vec<ImageEntry> {
    let mut entries = Vec::new();
    let mut visited = std::collections::HashSet::new();
    collect(dir, recursive, extensions, 0, &mut visited, &mut entries);
    entries.sort_by_key(|a| a.name.to_lowercase());
    entries
}

fn collect(
    dir: &Path,
    recursive: bool,
    extensions: &[String],
    depth: usize,
    visited: &mut std::collections::HashSet<PathBuf>,
    out: &mut Vec<ImageEntry>,
) {
    if depth > 12 {
        return;
    }
    let Ok(canonical) = std::fs::canonicalize(dir) else {
        return;
    };
    if !visited.insert(canonical) {
        return;
    }
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            if recursive {
                collect(&path, recursive, extensions, depth + 1, visited, out);
            }
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !extensions.contains(&ext) {
            continue;
        }
        let Some(metadata) = entry.metadata().ok() else {
            continue;
        };
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        out.push(ImageEntry {
            path,
            name,
            width: 0,
            height: 0,
            bytes: metadata.len(),
            animated: ext == "gif" || ext == "webp",
            mtime: metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0),
        });
    }
}

/// Read an image's dimensions on demand. Scanning a large directory does not
/// open every file, which keeps the picker fast to open.
pub fn read_dimensions(path: &Path) -> (u32, u32) {
    image::ImageReader::open(path)
        .ok()
        .and_then(|reader| reader.with_guessed_format().ok())
        .and_then(|reader| reader.into_dimensions().ok())
        .unwrap_or((0, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_filters_and_finds_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let nested = dir.path().join("anime");
        std::fs::create_dir_all(&nested).unwrap();
        let image = image::RgbaImage::from_pixel(40, 20, image::Rgba([20, 30, 40, 255]));
        image.save(dir.path().join("one.png")).unwrap();
        let rgb = image::RgbImage::from_pixel(40, 20, image::Rgb([20, 30, 40]));
        rgb.save(nested.join("two.jpg")).unwrap();
        std::fs::write(dir.path().join("notes.txt"), "not an image").unwrap();

        let entries = scan(dir.path(), true, &["png".into(), "jpg".into()]);
        assert_eq!(entries.len(), 2);
        assert_eq!(read_dimensions(&dir.path().join("one.png")), (40, 20));
        assert!(entries.iter().any(|entry| entry.name == "two.jpg"));
        assert!(
            entries
                .iter()
                .all(|entry| entry.width == 0 && entry.height == 0)
        );

        let flat = scan(dir.path(), false, &["png".into(), "jpg".into()]);
        assert_eq!(flat.len(), 1);
    }

    #[test]
    fn scan_handles_missing_directory() {
        let entries = scan(Path::new("/definitely/not/here"), true, &["png".into()]);
        assert!(entries.is_empty());
    }
}
