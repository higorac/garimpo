//! Utilidades compartilhadas: pastas conhecidas, leitura de diretórios,
//! datas, parser de VDF (Steam) e registro do Windows.

use crate::scanner::{scan_dir, secs, DirNode, ScanCtx};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DAY: u64 = 86_400;

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn env_path(k: &str) -> Option<PathBuf> {
    std::env::var_os(k).map(PathBuf::from).filter(|p| p.exists())
}

/// Pastas importantes do usuário/sistema.
pub struct Known {
    pub home: Option<PathBuf>,
    pub appdata: Option<PathBuf>,
    pub local: Option<PathBuf>,
    pub locallow: Option<PathBuf>,
    pub temp: Option<PathBuf>,
    pub programdata: Option<PathBuf>,
    pub windir: Option<PathBuf>,
    pub public: Option<PathBuf>,
    pub documents: Option<PathBuf>,
    pub downloads: Option<PathBuf>,
}

impl Known {
    pub fn get() -> Self {
        let home = env_path("USERPROFILE").or_else(|| env_path("HOME"));
        let local = env_path("LOCALAPPDATA");
        let locallow = local.as_ref().and_then(|l| l.parent()).map(|p| p.join("LocalLow")).filter(|p| p.exists());
        let documents = home.as_ref().map(|h| h.join("Documents")).filter(|p| p.exists())
            .or_else(|| home.as_ref().map(|h| h.join("OneDrive").join("Documents")).filter(|p| p.exists()));
        Known {
            downloads: home.as_ref().map(|h| h.join("Downloads")).filter(|p| p.exists()),
            documents,
            appdata: env_path("APPDATA"),
            temp: env_path("TEMP"),
            programdata: env_path("ProgramData"),
            windir: env_path("SystemRoot"),
            public: env_path("PUBLIC"),
            locallow,
            local,
            home,
        }
    }
}

pub fn join_opt(base: &Option<PathBuf>, rel: &str) -> Option<PathBuf> {
    #[cfg(not(windows))]
    let rel = &rel.replace('\\', "/");
    base.as_ref().map(|b| b.join(rel)).filter(|p| p.exists())
}

pub struct DirEnt {
    pub name: String,
    pub lname: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub mtime: u32,
    pub atime: u32,
    pub ctime: u32,
}

/// Lista uma pasta (sem seguir atalhos/junções).
pub fn list(path: &Path) -> Vec<DirEnt> {
    let Ok(rd) = fs::read_dir(path) else { return Vec::new() };
    let mut out = Vec::new();
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let (size, mtime, atime, ctime) = match e.metadata() {
            Ok(m) => (if ft.is_file() { m.len() } else { 0 }, secs(m.modified()), secs(m.accessed()), secs(m.created())),
            Err(_) => (0, 0, 0, 0),
        };
        out.push(DirEnt { lname: name.to_lowercase(), name, path: e.path(), is_dir: ft.is_dir(), size, mtime, atime, ctime });
    }
    out
}

pub fn measure(path: &Path) -> DirNode {
    scan_dir(path, "".into(), &ScanCtx::new())
}

pub fn size_of(path: &Path) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => measure(path).size,
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

pub fn lc(p: &Path) -> String {
    p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

pub fn ext_of(lname: &str) -> &str {
    lname.rsplit_once('.').map(|(_, e)| e).unwrap_or("")
}

/// "AAAA-MM-DDTHH:MM:SS..." -> segundos Unix (UTC, ignora fuso).
pub fn parse_iso(s: &str) -> u64 {
    let b = s.as_bytes();
    if b.len() < 10 {
        return 0;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i64> { s.get(r)?.parse().ok() };
    let (Some(y), Some(m), Some(d)) = (num(0..4), num(5..7), num(8..10)) else { return 0 };
    let hh = num(11..13).unwrap_or(0);
    let mm = num(14..16).unwrap_or(0);
    let ss = num(17..19).unwrap_or(0);
    // days_from_civil (Howard Hinnant)
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let t = days * 86400 + hh * 3600 + mm * 60 + ss;
    if t > 0 { t as u64 } else { 0 }
}

pub fn fmt_date(t: u64) -> String {
    // dd/mm/aaaa a partir de segundos Unix (UTC)
    let z = (t / 86400) as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:02}/{:02}/{}", d, m, y)
}

pub fn human_age(t: u64) -> String {
    if t == 0 {
        return "data desconhecida".into();
    }
    let d = now().saturating_sub(t) / DAY;
    match d {
        0 => "hoje".into(),
        1 => "ontem".into(),
        2..=59 => format!("há {d} dias"),
        60..=729 => format!("há {} meses", d / 30),
        _ => format!("há {} anos", d / 365),
    }
}

pub fn human_bytes(b: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    let s = if i >= 3 { format!("{:.1}", v) } else { format!("{:.0}", v) };
    format!("{} {}", s.replace('.', ","), units[i])
}

// ---------------------------------------------------------------------------
// VDF (KeyValues da Valve)
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum Vdf {
    Str(String),
    Obj(Vec<(String, Vdf)>),
}

impl Vdf {
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Obj(v) => v.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn path(&self, keys: &[&str]) -> Option<&Vdf> {
        let mut cur = self;
        for k in keys {
            cur = cur.get(k)?;
        }
        Some(cur)
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Vdf::Str(s) => Some(s),
            _ => None,
        }
    }
    pub fn s(&self, key: &str) -> Option<&str> {
        self.get(key)?.str()
    }
    pub fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Obj(v) => v,
            _ => &[],
        }
    }
}

pub fn parse_vdf(text: &str) -> Vdf {
    let mut toks: Vec<Option<String>> = Vec::new(); // None = '{', Some("}")? usamos marcadores
    let mut kinds: Vec<u8> = Vec::new(); // 0 = string, 1 = '{', 2 = '}'
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '"' => {
                let mut s = String::new();
                i += 1;
                while i < c.len() && c[i] != '"' {
                    if c[i] == '\\' && i + 1 < c.len() {
                        i += 1;
                        s.push(match c[i] {
                            'n' => '\n',
                            't' => '\t',
                            o => o,
                        });
                    } else {
                        s.push(c[i]);
                    }
                    i += 1;
                }
                toks.push(Some(s));
                kinds.push(0);
            }
            '{' => {
                toks.push(None);
                kinds.push(1);
            }
            '}' => {
                toks.push(None);
                kinds.push(2);
            }
            '/' if i + 1 < c.len() && c[i + 1] == '/' => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            ch if ch.is_whitespace() => {}
            _ => {
                // token sem aspas
                let mut s = String::new();
                while i < c.len() && !c[i].is_whitespace() && c[i] != '{' && c[i] != '}' && c[i] != '"' {
                    s.push(c[i]);
                    i += 1;
                }
                toks.push(Some(s));
                kinds.push(0);
                continue;
            }
        }
        i += 1;
    }
    fn obj(toks: &mut Vec<Option<String>>, kinds: &[u8], pos: &mut usize) -> Vec<(String, Vdf)> {
        let mut out = Vec::new();
        while *pos < kinds.len() {
            match kinds[*pos] {
                2 => {
                    *pos += 1;
                    break;
                }
                0 => {
                    let key = toks[*pos].take().unwrap_or_default();
                    *pos += 1;
                    if *pos >= kinds.len() {
                        break;
                    }
                    if kinds[*pos] == 1 {
                        *pos += 1;
                        let v = obj(toks, kinds, pos);
                        out.push((key, Vdf::Obj(v)));
                    } else if kinds[*pos] == 0 {
                        let v = toks[*pos].take().unwrap_or_default();
                        *pos += 1;
                        out.push((key, Vdf::Str(v)));
                    }
                }
                _ => *pos += 1,
            }
        }
        out
    }
    let mut pos = 0;
    Vdf::Obj(obj(&mut toks, &kinds, &mut pos))
}

// ---------------------------------------------------------------------------
// Registro do Windows
// ---------------------------------------------------------------------------

#[derive(Clone, Default)]
pub struct UninstallEntry {
    pub name: String,
    pub location: String,
    pub uninstall: String,
    pub publisher: String,
    pub size_kb: u64,
}

#[cfg(windows)]
pub mod reg {
    use super::UninstallEntry;
    use winreg::enums::*;
    use winreg::RegKey;

    pub fn read_str(hklm: bool, path: &str, name: &str) -> Option<String> {
        let root = RegKey::predef(if hklm { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER });
        root.open_subkey(path).ok()?.get_value::<String, _>(name).ok()
    }
    pub fn read_u32(hklm: bool, path: &str, name: &str) -> Option<u32> {
        let root = RegKey::predef(if hklm { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER });
        root.open_subkey(path).ok()?.get_value::<u32, _>(name).ok()
    }
    pub fn subkeys(hklm: bool, path: &str) -> Vec<(String, RegKey)> {
        let root = RegKey::predef(if hklm { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER });
        let Ok(k) = root.open_subkey(path) else { return Vec::new() };
        k.enum_keys().flatten().filter_map(|n| k.open_subkey(&n).ok().map(|s| (n, s))).collect()
    }
    pub fn uninstall_entries() -> Vec<UninstallEntry> {
        let mut out = Vec::new();
        for (hklm, p) in [
            (true, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
            (true, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
            (false, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        ] {
            for (_, k) in subkeys(hklm, p) {
                let g = |n: &str| k.get_value::<String, _>(n).unwrap_or_default();
                let name = g("DisplayName");
                if name.is_empty() {
                    continue;
                }
                out.push(UninstallEntry {
                    name,
                    location: g("InstallLocation").trim_matches('"').trim_end_matches('\\').to_string(),
                    uninstall: g("UninstallString"),
                    publisher: g("Publisher"),
                    size_kb: k.get_value::<u32, _>("EstimatedSize").unwrap_or(0) as u64,
                });
            }
        }
        out
    }
}

#[cfg(not(windows))]
pub mod reg {
    use super::UninstallEntry;
    pub fn read_str(_: bool, _: &str, _: &str) -> Option<String> { None }
    pub fn read_u32(_: bool, _: &str, _: &str) -> Option<u32> { None }
    pub fn uninstall_entries() -> Vec<UninstallEntry> { Vec::new() }
}

/// O Windows só registra "último acesso" se isso estiver ligado no NTFS.
pub fn access_time_reliable() -> bool {
    match reg::read_u32(true, r"SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate") {
        Some(v) => v & 1 == 0,
        None => true,
    }
}

/// Abre um endereço/protocolo (steam://, ms-settings:, pasta) com o shell.
pub fn shell_open(target: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer.exe")
            .raw_arg(format!("\"{}\"", target))
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open").arg(target).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Executa uma linha de desinstalação do registro (ex.: "C:\..\unins000.exe" /x).
pub fn run_command_line(cmdline: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd.exe")
            .raw_arg(format!("/C \"start \"\" {}\"", cmdline))
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let _ = cmdline;
    }
    Ok(())
}

/// Normaliza nomes para comparação aproximada ("The Witcher 3" -> "witcher3").
pub fn norm_name(s: &str) -> String {
    let s = s.to_lowercase();
    let s = s.strip_prefix("the ").unwrap_or(&s).to_string();
    s.chars().filter(|c| c.is_alphanumeric()).collect()
}
