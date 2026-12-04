use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io::Read;
use std::io::{self};
use std::os::unix;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;
use time::OffsetDateTime;
use time::UtcOffset;
use time::macros::format_description;
use url::Url;
use wl_clipboard_rs::paste::ClipboardType;
use wl_clipboard_rs::paste::MimeType;
use wl_clipboard_rs::paste::Seat;
use wl_clipboard_rs::paste::get_contents;
use wl_clipboard_rs::paste::get_mime_types;

use crate::nav;

pub fn bytes_to_path(mut bytes: Vec<u8>) -> PathBuf {
    if bytes.last() == Some(&0) {
        bytes.pop();
    }

    PathBuf::from(OsString::from_vec(bytes))
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];

    let mut size = bytes as f64;
    let mut unit = 0;

    while size >= 1024. && unit < UNITS.len() - 1 {
        size /= 1024.;
        unit += 1;
    }

    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{:.1} {}", size, UNITS[unit])
    }
}

pub fn aggregate_drive_usage(devices: &mut [nav::Device]) {
    let mut drives: HashMap<String, nav::DiskUsage> = HashMap::new();

    for device in devices.iter() {
        if device.drive_id == "/" {
            continue;
        }

        let usage = drives.entry(device.drive_id.clone()).or_default();

        usage.total = usage.total.max(device.drive_size);

        if !device.partition {
            usage.total = usage.total.max(device.size);
        }

        if let Some(stats) = device.usage {
            usage.free += stats.free;
            usage.available += stats.available;
        }
    }

    for usage in drives.values_mut() {
        usage.free = usage.free.min(usage.total);
        usage.available = usage.available.min(usage.free);
        usage.used = usage.total.saturating_sub(usage.free);
    }

    for device in devices.iter_mut() {
        device.drive_usage = drives
            .get(&device.drive_id)
            .filter(|usage| usage.total > 0)
            .copied();
    }
}

pub fn format_time(time: SystemTime) -> String {
    let datetime = OffsetDateTime::from(time);
    let offset = UtcOffset::local_offset_at(datetime).unwrap_or(UtcOffset::UTC);

    datetime
        .to_offset(offset)
        .format(format_description!("[day]/[month]/[year] [hour]:[minute]"))
        .unwrap_or_default()
}

pub fn clipboard_has_paths() -> bool {
    get_mime_types(ClipboardType::Regular, Seat::Unspecified)
        .map(|types| {
            types.contains("x-special/gnome-copied-files") || types.contains("text/uri-list")
        })
        .unwrap_or(false)
}

pub fn clipboard_get_paths() -> io::Result<Vec<PathBuf>> {
    let (mut pipe, _) = get_contents(
        ClipboardType::Regular,
        Seat::Unspecified,
        MimeType::Specific("x-special/gnome-copied-files"),
    )
    .map_err(io::Error::other)?;

    let mut contents = String::new();
    pipe.read_to_string(&mut contents)?;

    Ok(contents
        .lines()
        .skip(1)
        .filter_map(|line| Url::parse(line).ok())
        .filter_map(|url| url.to_file_path().ok())
        .collect())
}

pub fn copy(src: &Path, dst: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(src)?;

    if meta.is_symlink() {
        unix::fs::symlink(fs::read_link(src)?, dst)?;
    } else if meta.is_dir() {
        fs::create_dir(dst)?;

        for entry in fs::read_dir(src)? {
            let entry = entry?;

            copy(&entry.path(), &dst.join(entry.file_name()))?;
        }

        fs::set_permissions(dst, meta.permissions())?;
    } else if meta.is_file() {
        fs::copy(src, dst)?;
    } else {
        return Err(io::Error::other("Unsupported file type"));
    }

    Ok(())
}
