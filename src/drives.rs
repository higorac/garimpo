use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct DriveInfo {
    /// Ex.: "C:\"
    pub root: String,
    pub letter: String,
    pub label: String,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
}

#[cfg(windows)]
pub fn list_drives() -> Vec<DriveInfo> {
    use std::ptr::null_mut;
    use windows_sys::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;

    let mut out = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = format!("{}:\\", letter);
        let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
        let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
        if kind != DRIVE_FIXED && kind != DRIVE_REMOVABLE {
            continue;
        }
        let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
        let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) };
        if ok == 0 || total == 0 {
            continue;
        }
        let mut label_buf = [0u16; 261];
        let got = unsafe {
            GetVolumeInformationW(
                wide.as_ptr(),
                label_buf.as_mut_ptr(),
                label_buf.len() as u32,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
                0,
            )
        };
        let mut label = String::new();
        if got != 0 {
            let len = label_buf.iter().position(|&c| c == 0).unwrap_or(0);
            label = String::from_utf16_lossy(&label_buf[..len]);
        }
        if label.is_empty() {
            label = if kind == DRIVE_REMOVABLE { "Disco removível".into() } else { "Disco local".into() };
        }
        out.push(DriveInfo {
            root,
            letter: letter.to_string(),
            label,
            total,
            free,
            removable: kind == DRIVE_REMOVABLE,
        });
    }
    out
}

#[cfg(not(windows))]
pub fn list_drives() -> Vec<DriveInfo> {
    vec![DriveInfo {
        root: "/".into(),
        letter: "/".into(),
        label: "Raiz".into(),
        total: 0,
        free: 0,
        removable: false,
    }]
}
