use std::io;
use std::ops::Deref;
use std::path::Path;
use std::path::PathBuf;

use traccia::error;
use udisks2::drive::DriveProxy;
use udisks2::drive::RotationRate;
use udisks2::zbus;
use udisks2::zbus::message::Type;

use crate::assets::Icon;
use crate::util;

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

    pub fn icon(&self) -> Icon {
        match self {
            Self::HDD => Icon::new("hard-drive"),
            Self::SSD => Icon::new("hard-drive"),
            Self::Optical => Icon::new("disc"),
            Self::Flash => Icon::new("usb"),
            Self::Unknown => Icon::new("hard-drive"),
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

    pub fn icon(&self) -> Icon {
        match (self.kind, self.bus.as_str()) {
            (DeviceKind::Optical, _) => Icon::new("disc"),
            (_, "usb") => Icon::new("usb"),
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

    pub async fn eject(&self, client: &udisks2::Client) -> udisks2::Result<()> {
        if self.drive_id == "/" || self.is_root() {
            return Err(udisks2::Error::NotSupported);
        }

        let object = client.object(self.drive_id.as_str())?;
        let drive = object.drive().await?;

        let eject_media = drive.ejectable().await?;
        if !eject_media && !drive.can_power_off().await? {
            return Err(udisks2::Error::NotSupported);
        }

        let devices = list_devices(client).await?;
        let on_drive = devices.iter().filter(|d| d.drive_id == self.drive_id);

        if on_drive.clone().any(|d| d.is_root()) {
            return Err(udisks2::Error::NotSupported);
        }

        for volume in on_drive.filter(|d| d.is_mounted()) {
            let object = client.object(volume.id.as_str())?;
            let fs = object.filesystem().await?;
            fs.unmount(Default::default()).await?;
        }

        if eject_media {
            drive.eject(Default::default()).await
        } else {
            drive.power_off(Default::default()).await
        }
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

#[derive(Default)]
pub struct Devices {
    devices: Vec<Device>,
}

impl Deref for Devices {
    type Target = [Device];

    fn deref(&self) -> &Self::Target {
        &self.devices
    }
}

impl Devices {
    pub fn replace(&mut self, devices: Vec<Device>) {
        self.devices = devices;
    }
}
