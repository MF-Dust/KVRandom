use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

pub(crate) fn clamp_f64(value: f64, min: f64, max: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}

pub(crate) fn clamp_i32(value: i32, min: i32, max: i32, fallback: i32) -> i32 {
    if min <= max {
        value.clamp(min, max)
    } else {
        fallback
    }
}

fn asset_candidate_from_base(base: &Path, relative: &str) -> PathBuf {
    base.join("public").join(relative)
}

fn normalize_asset_relative_path(path: &str) -> Option<&str> {
    let trimmed = path.trim().trim_start_matches('/');
    let without_public = trimmed
        .strip_prefix("public/")
        .or_else(|| trimmed.strip_prefix("public\\"))
        .unwrap_or(trimmed);
    if Path::new(without_public)
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return None;
    }
    Some(without_public)
}

pub(crate) fn load_asset_bytes(app: &AppHandle, asset_path: &str) -> Vec<u8> {
    let trimmed_path = asset_path.trim();
    let direct_path = Path::new(trimmed_path);
    if direct_path.is_absolute() || trimmed_path.starts_with("\\\\") {
        return fs::read(direct_path).unwrap_or_default();
    }
    let Some(relative) = normalize_asset_relative_path(asset_path) else {
        return Vec::new();
    };
    let mut candidates = Vec::new();
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidates.push(asset_candidate_from_base(exe_dir, relative));
        }
    }
    if let Ok(current_dir) = std::env::current_dir() {
        candidates.push(asset_candidate_from_base(&current_dir, relative));
        if current_dir
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name == "src-tauri")
        {
            if let Some(project_dir) = current_dir.parent() {
                candidates.push(asset_candidate_from_base(project_dir, relative));
            }
        }
    }
    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(asset_candidate_from_base(&resource_dir, relative));
    }
    candidates
        .into_iter()
        .find_map(|path| fs::read(path).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_asset_relative_path_strips_public_and_rejects_parent_traversal() {
        assert_eq!(
            normalize_asset_relative_path("/public/sound/bgm.mp3"),
            Some("sound/bgm.mp3")
        );
        assert_eq!(
            normalize_asset_relative_path("sound/bgm.mp3"),
            Some("sound/bgm.mp3")
        );
        assert_eq!(normalize_asset_relative_path("../secret.mp3"), None);
    }

    #[test]
    fn asset_candidate_uses_public_resource_layout() {
        let base = Path::new("app");
        let candidate = asset_candidate_from_base(base, "sound/bgm.mp3");

        assert_eq!(candidate, PathBuf::from("app/public/sound/bgm.mp3"));
    }

    #[test]
    fn clamp_i32_uses_fallback_for_invalid_range() {
        assert_eq!(clamp_i32(10, 20, 1, 7), 7);
    }
}
