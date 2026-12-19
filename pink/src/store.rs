use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};

pub fn sanitize_filename(raw: &str) -> Option<String> {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base.chars().filter(|c| !c.is_control()).collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return None;
    }
    Some(trimmed.to_owned())
}

pub fn day_dir(root: &Path, date: NaiveDate) -> PathBuf {
    root.join(date.format("%Y-%m-%d").to_string())
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

pub fn split_name(name: &str) -> (String, Option<String>) {
    let path = Path::new(name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name)
        .to_owned();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_owned());
    (stem, ext)
}

pub fn unique_name(dir: &Path, name: &str) -> String {
    if !dir.join(name).exists() {
        return name.to_owned();
    }
    let (stem, ext) = split_name(name);
    for n in 1u64.. {
        let candidate = match &ext {
            Some(ext) => format!("{stem} ({n}).{ext}"),
            None => format!("{stem} ({n})"),
        };
        if !dir.join(&candidate).exists() {
            return candidate;
        }
    }
    unreachable!()
}

pub fn create_part(dir: &Path) -> io::Result<(PathBuf, File)> {
    fs::create_dir_all(dir)?;
    loop {
        let part = dir.join(format!(".upload-{}.part", crate::auth::generate_token()));
        match OpenOptions::new().write(true).create_new(true).open(&part) {
            Ok(file) => return Ok((part, file)),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
}

pub fn finish_upload(part: &Path, dir: &Path, name: &str) -> io::Result<PathBuf> {
    let final_name = unique_name(dir, name);
    let dest = dir.join(final_name);
    fs::rename(part, &dest)?;
    Ok(dest)
}

#[cfg(test)]
pub fn write_atomic(dir: &Path, name: &str, data: &[u8]) -> io::Result<PathBuf> {
    use std::io::Write;
    let (part, mut file) = create_part(dir)?;
    file.write_all(data)?;
    file.sync_all()?;
    drop(file);
    finish_upload(&part, dir, name)
}

pub fn is_visible(name: &str) -> bool {
    !name.starts_with('.')
}

fn encode_segment(name: &str) -> String {
    use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
    const KEEP: &percent_encoding::AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~');
    utf8_percent_encode(name, KEEP).to_string()
}

#[derive(serde::Serialize)]
pub struct FileEntry {
    pub name: String,
    pub date: String,
    pub size: u64,
    pub mtime: i64,
    pub url: String,
}

#[derive(serde::Serialize)]
pub struct DateGroup {
    pub date: String,
    pub files: Vec<FileEntry>,
}

pub fn list_all(root: &Path) -> io::Result<Vec<DateGroup>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err),
    };
    let mut groups = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(date) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_err() {
            continue;
        }
        let mut files = Vec::new();
        let Ok(day_entries) = fs::read_dir(&path) else {
            continue;
        };
        for file in day_entries.flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            if !is_visible(&name) {
                continue;
            }
            let Ok(meta) = file.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            files.push(FileEntry {
                url: format!("/f/{date}/{}", encode_segment(&name)),
                name,
                date: date.clone(),
                size: meta.len(),
                mtime,
            });
        }
        files.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| a.name.cmp(&b.name)));
        groups.push(DateGroup { date, files });
    }
    groups.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("pink-store-{name}-{}", crate::auth::generate_token()));
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn sanitize_traversal_takes_basename() {
        assert_eq!(sanitize_filename("../../.bashrc").as_deref(), Some(".bashrc"));
        assert_eq!(sanitize_filename(r"a\b\c.png").as_deref(), Some("c.png"));
        assert_eq!(sanitize_filename("/etc/passwd").as_deref(), Some("passwd"));
    }

    #[test]
    fn sanitize_strips_control_chars_and_rejects_empty() {
        assert_eq!(sanitize_filename("a\x00b\n.png").as_deref(), Some("ab.png"));
        assert_eq!(sanitize_filename(".."), None);
        assert_eq!(sanitize_filename("."), None);
        assert_eq!(sanitize_filename(""), None);
        assert_eq!(sanitize_filename("   "), None);
        assert_eq!(sanitize_filename("dir/"), None);
    }

    #[test]
    fn unique_name_adds_numbered_suffix() {
        let dir = tmp("unique");
        assert_eq!(unique_name(&dir, "shot.png"), "shot.png");
        fs::write(dir.join("shot.png"), b"x").unwrap();
        assert_eq!(unique_name(&dir, "shot.png"), "shot (1).png");
        fs::write(dir.join("shot (1).png"), b"x").unwrap();
        assert_eq!(unique_name(&dir, "shot.png"), "shot (2).png");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn unique_name_handles_no_extension_and_dotfiles() {
        let dir = tmp("ext");
        fs::write(dir.join("README"), b"x").unwrap();
        assert_eq!(unique_name(&dir, "README"), "README (1)");
        fs::write(dir.join(".bashrc"), b"x").unwrap();
        assert_eq!(unique_name(&dir, ".bashrc"), ".bashrc (1)");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn atomic_write_leaves_only_final_file() {
        let dir = tmp("atomic");
        let dest = write_atomic(&dir, "shot.png", b"hello").unwrap();
        assert_eq!(dest, dir.join("shot.png"));
        assert_eq!(fs::read(&dest).unwrap(), b"hello");
        let names: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["shot.png".to_owned()]);
        let dest2 = write_atomic(&dir, "shot.png", b"world").unwrap();
        assert_eq!(dest2, dir.join("shot (1).png"));
        assert_eq!(fs::read(dir.join("shot.png")).unwrap(), b"hello");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn day_dir_uses_iso_date() {
        let root = Path::new("/tmp/drops");
        let date = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
        assert_eq!(day_dir(root, date), PathBuf::from("/tmp/drops/2026-12-19"));
    }

    #[test]
    fn dotfiles_are_hidden() {
        assert!(!is_visible(".upload-abc.part"));
        assert!(is_visible("shot (1).png"));
    }

    fn set_mtime(path: &Path, secs: u64) {
        let file = OpenOptions::new().write(true).open(path).unwrap();
        file.set_times(
            fs::FileTimes::new()
                .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs)),
        )
        .unwrap();
    }

    #[test]
    fn list_all_orders_groups_and_files_and_hides_dotfiles() {
        let root = tmp("list");
        let d18 = root.join("2026-12-18");
        let d19 = root.join("2026-12-19");
        fs::create_dir_all(&d18).unwrap();
        fs::create_dir_all(&d19).unwrap();
        fs::create_dir_all(root.join("not-a-date")).unwrap();
        fs::create_dir_all(d19.join("nested")).unwrap();
        fs::write(d18.join("a.png"), b"a").unwrap();
        fs::write(d19.join("b.png"), b"b").unwrap();
        set_mtime(&d19.join("b.png"), 200);
        fs::write(d19.join("a.txt"), b"aa").unwrap();
        set_mtime(&d19.join("a.txt"), 300);
        fs::write(d19.join(".upload-xyz.part"), b"x").unwrap();
        fs::write(d19.join("sp ace.png"), b"c").unwrap();
        set_mtime(&d19.join("sp ace.png"), 100);

        let groups = list_all(&root).unwrap();
        let dates: Vec<_> = groups.iter().map(|g| g.date.as_str()).collect();
        assert_eq!(dates, vec!["2026-12-19", "2026-12-18"]);
        let names: Vec<_> = groups[0].files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["a.txt", "b.png", "sp ace.png"]);
        assert_eq!(groups[0].files[1].size, 1);
        assert_eq!(groups[0].files[1].mtime, 200);
        assert_eq!(groups[0].files[1].url, "/f/2026-12-19/b.png");
        assert_eq!(groups[0].files[2].url, "/f/2026-12-19/sp%20ace.png");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn list_all_missing_root_is_empty() {
        let root = tmp("missing").join("nope");
        assert!(list_all(&root).unwrap().is_empty());
    }
}
