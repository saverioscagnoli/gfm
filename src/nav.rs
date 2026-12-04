use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::SystemTime;

use traccia::error;
use udisks2::drive::DriveProxy;
use udisks2::drive::RotationRate;
use udisks2::zbus::message::Type;
use udisks2::zbus::{self};

use crate::settings::Settings;
use crate::settings::SortingBy;
use crate::settings::SortingOrder;
use crate::util;

static FILE_ICONS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    HashMap::from([
        ("txt", "file-text.svg"),
        ("log", "file-text.svg"),
        ("iso", "cd.svg"),
        ("json", "code.svg"),
        ("js", "code.svg"),
        ("java", "code.svg"),
        ("py", "code.svg"),
        ("zip", "archive.svg"),
        ("rar", "archive.svg"),
        ("tar", "archive.svg"),
        ("cbz", "book-bookmark.svg"),
        ("mobi", "book-bookmark.svg"),
        ("epub", "book-bookmark.svg"),
        ("awz", "book-bookmark.svg"),
        ("pdf", "documents.svg"),
        ("csv", "file-spreadsheet.svg"),
        ("xlsx", "file-spreadsheet.svg"),
        ("jpg", "image.svg"),
        ("jpeg", "image.svg"),
        ("png", "image.svg"),
        ("webp", "image.svg"),
        ("avif", "image.svg"),
        ("jfif", "image.svg"),
        ("gif", "image-play.svg"),
    ])
});

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum EntryKind {
    File,
    Directory,
}

impl fmt::Display for EntryKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File => write!(f, "File"),
            Self::Directory => write!(f, "Folder",),
        }
    }
}

impl EntryKind {
    pub fn from_meta(meta: &fs::Metadata) -> Self {
        if meta.is_dir() {
            return Self::Directory;
        }

        Self::File
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    path: PathBuf,
    name: String,
    kind: EntryKind,
    ext: Option<String>,
    size: u64,
    modified: SystemTime,
    created: Option<SystemTime>,
    exec: bool,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.path == other.path
    }
}

impl Eq for Entry {}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.path.cmp(&other.path)
    }
}

impl Entry {
    fn from_fs(e: fs::DirEntry) -> io::Result<Self> {
        let meta = e.metadata()?;
        let name = e.file_name().to_string_lossy().to_string();
        let kind = EntryKind::from_meta(&meta);
        let ext = e
            .path()
            .extension()
            .map(|ex| ex.to_string_lossy().to_string());

        Ok(Self {
            path: e.path(),
            name,
            kind,
            ext,
            size: meta.size(),
            modified: meta.modified()?,
            created: meta.created().ok(),
            exec: meta.is_file() && meta.permissions().mode() & 0o111 != 0,
        })
    }

    pub fn from_path<P>(path: P) -> io::Result<Self>
    where
        P: AsRef<Path>,
    {
        let path = path.as_ref();
        let meta = path.metadata()?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| String::from("?"));
        let kind = EntryKind::from_meta(&meta);
        let ext = path.extension().map(|ex| ex.to_string_lossy().to_string());

        Ok(Self {
            path: path.to_path_buf(),
            name,
            kind,
            ext,
            size: meta.size(),
            modified: meta.modified()?,
            created: meta.created().ok(),
            exec: meta.is_file() && meta.permissions().mode() & 0o111 != 0,
        })
    }

    #[inline]
    pub fn path(&self) -> &Path {
        &self.path
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[inline]
    pub fn ext(&self) -> Option<&str> {
        self.ext.as_deref()
    }

    #[inline]
    pub fn kind(&self) -> EntryKind {
        self.kind
    }

    #[inline]
    pub fn size(&self) -> u64 {
        self.size
    }

    #[inline]
    pub fn is_executable(&self) -> bool {
        self.exec
    }

    #[inline]
    pub fn modified(&self) -> SystemTime {
        self.modified
    }

    #[inline]
    pub fn created(&self) -> Option<SystemTime> {
        self.created
    }

    #[inline]
    pub fn is_dir(&self) -> bool {
        self.kind == EntryKind::Directory
    }

    #[inline]
    pub fn is_hidden(&self) -> bool {
        self.path
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
    }

    pub fn icon(&self) -> &'static str {
        match self.kind {
            EntryKind::Directory => "folder.svg",
            EntryKind::File => {
                FILE_ICONS
                    .get(self.ext().unwrap_or(""))
                    .copied()
                    .unwrap_or(if self.exec {
                        "file-cog.svg"
                    } else {
                        "file.svg"
                    })
            }
        }
    }
}

pub fn list_dir<P: AsRef<Path>>(path: P, settings: &Settings) -> io::Result<Vec<Entry>> {
    let mut entries = fs::read_dir(&path)?
        .map(|e| e.map(|e| Entry::from_fs(e))?)
        .collect::<io::Result<Vec<_>>>()?;

    let cmp_str = |a: &str, b: &str| {
        if settings.case_sensitive {
            a.cmp(b)
        } else {
            a.to_lowercase().cmp(&b.to_lowercase())
        }
    };

    entries.sort_by(|a, b| {
        // Folders first
        let folders = if settings.folders_first {
            b.is_dir().cmp(&a.is_dir())
        } else {
            Ordering::Equal
        };

        // Hidden entries first
        let hidden = if settings.hidden_first {
            b.is_hidden().cmp(&a.is_hidden())
        } else {
            Ordering::Equal
        };

        folders.then(hidden).then_with(|| {
            let cmp = match settings.sorting {
                SortingBy::Name => cmp_str(a.name(), b.name()),
                SortingBy::Size => a.size().cmp(&b.size()),
                SortingBy::Type => match (a.ext(), b.ext()) {
                    (Some(a), Some(b)) => cmp_str(a, b),
                    (None, Some(_)) => Ordering::Less,
                    (Some(_), None) => Ordering::Greater,
                    (None, None) => Ordering::Equal,
                },
                SortingBy::ModificationDate => a.modified().cmp(&b.modified()),
                SortingBy::CreationDate => a.created().cmp(&b.created()),
            }
            .then_with(|| cmp_str(a.name(), b.name()));

            match settings.sorting_order {
                SortingOrder::Ascending => cmp,
                SortingOrder::Descending => cmp.reverse(),
            }
        })
    });

    Ok(entries)
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum DeviceKind {
    HDD,
    SSD,
    Optical,
    Flash,
    Unknown,
}

impl DeviceKind {
    async fn from_drive(drive: &DriveProxy<'_>) -> Self {
        use udisks2::drive::MediaCompatibility::*;

        let media = drive.media_compatibility().await.unwrap_or_default();

        if media.iter().any(|m| {
            matches!(
                m,
                Optical
                    | OpticalCd
                    | OpticalCdR
                    | OpticalCdRw
                    | OpticalDvd
                    | OpticalDvdR
                    | OpticalDvdRw
                    | OpticalDvdRam
                    | OpticalDvdPlusR
                    | OpticalDvdPlusRw
                    | OpticalDvdPlusRDl
                    | OpticalDvdPlusRwDl
                    | OpticalBd
                    | OpticalBdR
                    | OpticalBdRe
                    | OpticalHddvd
                    | OpticalHddvdR
                    | OpticalHddvdRw
                    | OpticalMo
                    | OpticalMrw
                    | OpticalMrwW
            )
        }) {
            return Self::Optical;
        }

        if media.iter().any(|m| {
            matches!(
                m,
                Thumb
                    | Flash
                    | FlashCf
                    | FlashMs
                    | FlashSm
                    | FlashSd
                    | FlashSdhc
                    | FlashSdxc
                    | FlashSdio
                    | FlashSdCombo
                    | FlashMmc
            )
        }) {
            return Self::Flash;
        }

        let bus = drive.connection_bus().await.unwrap_or_default();

        match drive.rotation_rate().await {
            Ok(RotationRate::NonRotating) => Self::SSD,
            Ok(RotationRate::Rotating(_)) => Self::HDD,
            _ if bus == "usb" => Self::Flash,
            _ => Self::Unknown,
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::HDD => "hdd.svg",
            Self::SSD => "ssd.svg",
            Self::Optical => "cd.svg",
            Self::Flash => "usb.svg",
            Self::Unknown => "hdd.svg",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Device {
    pub id: String,
    pub path: PathBuf,
    pub model: String,
    pub label: String,
    pub kind: DeviceKind,
    pub bus: String,
    pub size: u64,
    pub removable: bool,
    pub ejectable: bool,
    pub partition: bool,
    pub parent: Option<String>,
    pub filesystem: String,
    pub mount_points: Vec<PathBuf>,
    pub hidden: bool,
    pub system: bool,
    pub has_filesystem: bool,

    // Filesystem statistics
    pub usage: Option<DiskUsage>,

    // Physical drive statistics
    pub drive_id: String,
    pub drive_size: u64,
    pub drive_usage: Option<DiskUsage>,
}

impl Device {
    pub fn is_mounted(&self) -> bool {
        !self.mount_points.is_empty()
    }

    pub fn is_root(&self) -> bool {
        self.mount_points.iter().any(|p| p == Path::new("/"))
    }

    pub fn mount_point(&self) -> Option<&Path> {
        self.mount_points.first().map(PathBuf::as_path)
    }

    pub fn visible(&self) -> bool {
        self.is_root()
            || (!self.hidden && self.has_filesystem && (self.removable || self.bus == "usb"))
    }

    pub fn name(&self) -> String {
        if self.is_root() {
            "File System".into()
        } else if !self.label.is_empty() {
            self.label.clone()
        } else if !self.model.is_empty() {
            self.model.clone()
        } else {
            self.path.to_string_lossy().into_owned()
        }
    }

    pub fn icon(&self) -> &'static str {
        match (self.kind, self.bus.as_str()) {
            (DeviceKind::Optical, _) => "cd.svg",
            (_, "usb") => "usb.svg",
            (kind, _) => kind.icon(),
        }
    }

    pub fn display_usage(&self) -> Option<DiskUsage> {
        self.drive_usage.or(self.usage)
    }

    pub async fn mount(&self, client: &udisks2::Client) -> udisks2::Result<PathBuf> {
        let object = client.object(self.id.as_str())?;
        let fs = object.filesystem().await?;

        if let Some(path) = fs.mount_points().await?.into_iter().next() {
            return Ok(util::bytes_to_path(path));
        }

        let path = fs.mount(Default::default()).await?;

        Ok(PathBuf::from(path))
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct DiskUsage {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub available: u64,
}

impl DiskUsage {
    pub fn from_path(path: &Path) -> io::Result<Self> {
        let stat = nix::sys::statvfs::statvfs(path)?;
        let block_size = stat.fragment_size() as u64;

        let total = stat.blocks() as u64 * block_size;
        let free = stat.blocks_free() as u64 * block_size;
        let available = stat.blocks_available() as u64 * block_size;

        Ok(Self {
            total,
            used: total.saturating_sub(free),
            free,
            available,
        })
    }

    pub fn percentage(&self) -> f32 {
        if self.total == 0 {
            return 0.;
        }

        (self.used as f64 / self.total as f64 * 100.).clamp(0., 100.) as f32
    }
}

pub async fn list_devices(client: &udisks2::Client) -> udisks2::Result<Vec<Device>> {
    let objects = client.object_manager().get_managed_objects().await?;
    let mut devices = Vec::new();

    for (id, interfaces) in objects {
        let has_interface = |name: &str| interfaces.keys().any(|i| i.as_str() == name);

        if !has_interface("org.freedesktop.UDisks2.Block") {
            continue;
        }

        let object = client.object(id.clone())?;
        let block = object.block().await?;

        let partition = has_interface("org.freedesktop.UDisks2.Partition");

        let has_filesystem = has_interface("org.freedesktop.UDisks2.Filesystem");

        let parent = if partition {
            Some(object.partition().await?.table().await?.to_string())
        } else {
            None
        };

        let mount_points: Vec<PathBuf> = if has_filesystem {
            object
                .filesystem()
                .await?
                .mount_points()
                .await?
                .into_iter()
                .map(util::bytes_to_path)
                .collect()
        } else {
            Vec::new()
        };

        let usage = mount_points
            .first()
            .and_then(|path| DiskUsage::from_path(path).ok());

        let drive_id = block.drive().await?.to_string();

        let mut drive_size = 0;
        let mut kind = DeviceKind::Unknown;
        let mut bus = String::new();
        let mut model = String::new();
        let mut removable = false;
        let mut ejectable = false;

        match client.drive_for_block(&block).await {
            Ok(drive) => {
                kind = DeviceKind::from_drive(&drive).await;
                bus = drive.connection_bus().await?;
                model = drive.model().await?;
                removable = drive.removable().await?;
                ejectable = drive.ejectable().await?;
                drive_size = drive.size().await?;
            }
            Err(e) => {
                error!("{id} | failed to get drive: {e}");
            }
        }

        devices.push(Device {
            id: id.to_string(),
            path: util::bytes_to_path(block.device().await?),
            model,
            label: block.id_label().await?,
            kind,
            bus,
            size: block.size().await?,
            removable,
            ejectable,
            partition,
            parent,
            filesystem: block.id_type().await?,
            mount_points,
            hidden: block.hint_ignore().await?,
            system: block.hint_system().await?,
            has_filesystem,
            usage,
            drive_id,
            drive_size,
            drive_usage: None,
        });
    }

    util::aggregate_drive_usage(&mut devices);
    devices.sort_by(|a, b| a.path.cmp(&b.path));

    Ok(devices)
}

pub async fn watch_devices(connection: &zbus::Connection) -> zbus::Result<zbus::MessageStream> {
    let rule = zbus::MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.UDisks2")
        .path_namespace("/org/freedesktop/UDisks2")
        .build()?;

    zbus::MessageStream::for_match_rule(rule, connection, None).await
}

pub fn search_dir<P>(root: P, query: &str, show_hidden: bool) -> Vec<PathBuf>
where
    P: AsRef<Path>,
{
    let root = root.as_ref();
    let query = query.to_lowercase();

    if query.is_empty() {
        return Vec::new();
    }

    jwalk::WalkDir::new(root)
        .skip_hidden(!show_hidden)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.depth > 0)
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .to_lowercase()
                .contains(&query)
        })
        .map(|entry| entry.path())
        .collect()
}

pub fn list_templates() -> io::Result<Vec<Entry>> {
    let Some(templates) = dirs::template_dir() else {
        return Ok(Vec::new());
    };

    list_dir(&templates, &Settings::permissive())
}
