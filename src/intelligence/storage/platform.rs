//! Windows cleanup pins every path component and deletes only through verified handles.
use super::{FileStamp, invalid};
use std::{
    fs::{File, OpenOptions},
    io,
    path::{Component, Path, PathBuf},
};

#[cfg(windows)]
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
#[cfg(windows)]
use windows::Win32::{Foundation::HANDLE, Storage::FileSystem::*};

pub struct Anchor {
    _directories: Vec<File>,
}

#[cfg(windows)]
fn open(path: &Path, exclusive: bool, deletable: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0 | FILE_FLAG_BACKUP_SEMANTICS.0)
        .share_mode(if exclusive {
            FILE_SHARE_READ.0
        } else {
            FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0
        });
    if deletable {
        options.access_mode(FILE_GENERIC_READ.0 | DELETE.0);
    }
    options.open(path)
}
#[cfg(not(windows))]
fn open(path: &Path, _exclusive: bool, _deletable: bool) -> io::Result<File> {
    File::open(path)
}

pub fn anchor(root: &Path) -> io::Result<Anchor> {
    if root.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(invalid("Ambiguous archive path"));
    }
    let absolute = std::path::absolute(root)?;
    let mut path = PathBuf::new();
    let mut directories = Vec::new();
    for component in absolute.components() {
        match component {
            Component::ParentDir => return Err(invalid("Ambiguous archive path")),
            Component::CurDir => continue,
            Component::Prefix(prefix) => {
                #[cfg(windows)]
                if !matches!(
                    prefix.kind(),
                    std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)
                ) {
                    return Err(invalid("Cleanup requires a local disk path"));
                }
                path.push(prefix.as_os_str());
                continue;
            }
            _ => path.push(component.as_os_str()),
        }
        let file = open(&path, false, false)?;
        if stamp_file(&file, &path)?.reparse || !file.metadata()?.is_dir() {
            return Err(invalid("Reparse point or non-directory in archive path"));
        }
        directories.push(file);
    }
    Ok(Anchor {
        _directories: directories,
    })
}

pub fn stamp(path: &Path) -> io::Result<FileStamp> {
    stamp_file(&snapshot_file(path)?, path)
}
#[cfg(windows)]
pub(super) fn snapshot_file(path: &Path) -> io::Result<File> {
    // Inventory must not deny the recorder's atomic manifest replacement.
    OpenOptions::new()
        .read(true)
        .access_mode(FILE_READ_ATTRIBUTES.0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0 | FILE_FLAG_BACKUP_SEMANTICS.0)
        .share_mode(FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0 | FILE_SHARE_DELETE.0)
        .open(path)
}
#[cfg(not(windows))]
pub(super) fn snapshot_file(path: &Path) -> io::Result<File> {
    File::open(path)
}

#[cfg(windows)]
pub fn stamp_file(file: &File, path: &Path) -> io::Result<FileStamp> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }
        .map_err(io::Error::other)?;
    if info.nFileIndexHigh == 0 && info.nFileIndexLow == 0 {
        return Err(invalid("Filesystem does not expose a stable file identity"));
    }
    Ok(FileStamp {
        name: path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .into(),
        bytes: if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY.0 != 0 {
            0
        } else {
            (u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow)
        },
        identity: format!(
            "{:x}:{:x}:{:x}",
            info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow
        ),
        modified_ns: u128::from(
            (u64::from(info.ftLastWriteTime.dwHighDateTime) << 32)
                | u64::from(info.ftLastWriteTime.dwLowDateTime),
        ) * 100,
        links: u64::from(info.nNumberOfLinks),
        reparse: info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0,
        locked: false,
    })
}
#[cfg(not(windows))]
pub fn stamp_file(file: &File, path: &Path) -> io::Result<FileStamp> {
    use std::os::unix::fs::MetadataExt;
    let metadata = file.metadata()?;
    Ok(FileStamp {
        name: path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .into(),
        bytes: metadata.len(),
        identity: format!("{}:{}", metadata.dev(), metadata.ino()),
        modified_ns: metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        links: metadata.nlink(),
        reparse: std::fs::symlink_metadata(path)?.is_symlink(),
        locked: false,
    })
}

pub fn lock(path: &Path, deletable: bool) -> io::Result<File> {
    let file = open(path, true, deletable)?;
    let stamp = stamp_file(&file, path)?;
    if stamp.reparse || stamp.links != 1 || !file.metadata()?.is_file() {
        return Err(invalid("Cleanup requires an unshared regular file"));
    }
    Ok(file)
}

#[cfg(windows)]
pub fn delete(file: &File) -> io::Result<()> {
    let stamp = stamp_file(file, Path::new("locked"))?;
    if stamp.reparse || stamp.links != 1 {
        return Err(invalid("File became shared before deletion"));
    }
    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            &disposition as *const _ as *const _,
            std::mem::size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    }
    .map_err(io::Error::other)
}
#[cfg(not(windows))]
pub fn delete(_file: &File) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Handle-based cleanup is Windows-only",
    ))
}
