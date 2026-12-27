//! Varredura paralela do disco.
//!
//! Estratégia de desempenho:
//! - `std::fs::read_dir` no Windows usa `FindFirstFileW/FindNextFileW`, que já
//!   devolvem tamanho e tipo de cada entrada: não há chamada extra por arquivo.
//! - Cada subpasta vira uma tarefa do rayon (work-stealing), então todos os
//!   núcleos ficam ocupados mesmo em árvores desbalanceadas.
//! - A árvore é "podada": pastas menores que `PRUNE_BELOW` guardam só os totais,
//!   o que mantém a memória baixa mesmo com milhões de pastas.
//! - Atalhos/junções (reparse points) são ignorados para não contar nada em dobro.

use rayon::prelude::*;
use serde::Serialize;
use std::cmp::Reverse;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

/// Pastas abaixo deste tamanho não guardam filhos na memória.
pub const PRUNE_BELOW: u64 = 8 * 1024 * 1024;
/// Tamanho mínimo para um arquivo entrar na disputa de "arquivos grandes".
pub const BIG_FILE_MIN: u64 = 16 * 1024 * 1024;
/// Quantos arquivos grandes manter.
pub const TOP_FILES: usize = 300;

pub const CATEGORIES: [&str; 8] = [
    "Vídeos",
    "Imagens",
    "Áudio",
    "Documentos",
    "Compactados",
    "Programas & jogos",
    "Desenvolvimento",
    "Outros",
];

pub struct DirNode {
    pub name: Box<str>,
    /// Tamanho total (arquivos diretos + subpastas).
    pub size: u64,
    /// Soma só dos arquivos que estão diretamente nesta pasta.
    pub own_size: u64,
    /// Total de arquivos na subárvore.
    pub files: u64,
    /// Total de subpastas na subárvore.
    pub dirs: u64,
    pub own_files: u64,
    /// Modificação mais recente na subárvore (segundos Unix; 0 = desconhecido).
    pub mtime: u32,
    /// Último acesso mais recente na subárvore (segundos Unix; 0 = desconhecido).
    pub atime: u32,
    /// `true` quando os filhos foram descartados para economizar memória.
    pub pruned: bool,
    /// `true` quando o Windows negou acesso à pasta.
    pub denied: bool,
    /// Ordenados do maior para o menor.
    pub children: Vec<DirNode>,
}

impl DirNode {
    fn empty(name: Box<str>) -> Self {
        DirNode {
            name,
            size: 0,
            own_size: 0,
            files: 0,
            dirs: 0,
            own_files: 0,
            mtime: 0,
            atime: 0,
            pruned: false,
            denied: false,
            children: Vec::new(),
        }
    }
}

/// (tamanho, caminho, modificação, acesso)
pub type BigFile = (u64, PathBuf, u32, u32);

pub fn secs(t: std::io::Result<std::time::SystemTime>) -> u32 {
    t.ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs().min(u32::MAX as u64) as u32)
        .unwrap_or(0)
}

pub struct ScanCtx {
    pub cancel: AtomicBool,
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub denied: AtomicU64,
    pub current: Mutex<String>,
    big: Mutex<Vec<BigFile>>,
    big_floor: AtomicU64,
    pub cat_bytes: [AtomicU64; 8],
    pub cat_count: [AtomicU64; 8],
}

impl ScanCtx {
    pub fn new() -> Self {
        ScanCtx {
            cancel: AtomicBool::new(false),
            files: AtomicU64::new(0),
            dirs: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            denied: AtomicU64::new(0),
            current: Mutex::new(String::new()),
            big: Mutex::new(Vec::with_capacity(TOP_FILES * 4)),
            big_floor: AtomicU64::new(BIG_FILE_MIN),
            cat_bytes: Default::default(),
            cat_count: Default::default(),
        }
    }

    fn offer_big_file(&self, size: u64, path: PathBuf, mt: u32, at: u32) {
        if size < self.big_floor.load(Ordering::Relaxed) {
            return;
        }
        let mut big = self.big.lock().unwrap();
        big.push((size, path, mt, at));
        if big.len() >= TOP_FILES * 4 {
            big.sort_unstable_by_key(|b| Reverse(b.0));
            big.truncate(TOP_FILES);
            if let Some(last) = big.last() {
                self.big_floor.store(last.0.max(BIG_FILE_MIN), Ordering::Relaxed);
            }
        }
    }

    pub fn take_big_files(&self) -> Vec<BigFile> {
        let mut big = std::mem::take(&mut *self.big.lock().unwrap());
        big.sort_unstable_by_key(|b| Reverse(b.0));
        big.truncate(TOP_FILES);
        big
    }
}

/// Escaneia uma pasta (e tudo abaixo dela) em paralelo.
pub fn scan_dir(path: &Path, name: Box<str>, ctx: &ScanCtx) -> DirNode {
    let mut node = DirNode::empty(name);
    if ctx.cancel.load(Ordering::Relaxed) {
        return node;
    }

    let rd = match fs::read_dir(path) {
        Ok(rd) => rd,
        Err(_) => {
            ctx.denied.fetch_add(1, Ordering::Relaxed);
            node.denied = true;
            return node;
        }
    };

    let mut subdirs: Vec<(PathBuf, Box<str>)> = Vec::new();
    let mut local_cat_bytes = [0u64; 8];
    let mut local_cat_count = [0u64; 8];

    for entry in rd.flatten() {
        let ft = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        // Junções e links simbólicos apontam para outro lugar: contar seria duplicar.
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            let fname = entry.file_name();
            let n: Box<str> = fname.to_string_lossy().into();
            subdirs.push((entry.path(), n));
        } else if ft.is_file() {
            let (len, mt, at) = match entry.metadata() {
                Ok(m) => (m.len(), secs(m.modified()), secs(m.accessed())),
                Err(_) => (0, 0, 0),
            };
            node.mtime = node.mtime.max(mt);
            node.atime = node.atime.max(at);
            node.own_size += len;
            node.own_files += 1;
            let fname = entry.file_name();
            let cat = category_of(&fname.to_string_lossy());
            local_cat_bytes[cat] += len;
            local_cat_count[cat] += 1;
            if len >= BIG_FILE_MIN {
                ctx.offer_big_file(len, entry.path(), mt, at);
            }
        }
    }

    for i in 0..8 {
        if local_cat_count[i] > 0 {
            ctx.cat_bytes[i].fetch_add(local_cat_bytes[i], Ordering::Relaxed);
            ctx.cat_count[i].fetch_add(local_cat_count[i], Ordering::Relaxed);
        }
    }
    ctx.files.fetch_add(node.own_files, Ordering::Relaxed);
    ctx.bytes.fetch_add(node.own_size, Ordering::Relaxed);
    let d = ctx.dirs.fetch_add(1, Ordering::Relaxed);
    if d % 97 == 0 {
        if let Ok(mut cur) = ctx.current.try_lock() {
            cur.clear();
            cur.push_str(&path.to_string_lossy());
        }
    }

    let mut children: Vec<DirNode> = subdirs
        .into_par_iter()
        .map(|(p, n)| scan_dir(&p, n, ctx))
        .collect();

    node.size = node.own_size;
    node.files = node.own_files;
    node.dirs = children.len() as u64;
    for c in &children {
        node.size += c.size;
        node.files += c.files;
        node.dirs += c.dirs;
        node.mtime = node.mtime.max(c.mtime);
        node.atime = node.atime.max(c.atime);
    }
    if node.mtime == 0 {
        // Pasta sem arquivos: usa as datas da própria pasta.
        if let Ok(m) = fs::metadata(path) {
            node.mtime = secs(m.modified());
            node.atime = secs(m.accessed());
        }
    }

    if node.size < PRUNE_BELOW {
        node.pruned = !children.is_empty();
        children = Vec::new();
    } else {
        children.sort_unstable_by_key(|c| Reverse(c.size));
        children.shrink_to_fit();
    }
    node.children = children;
    node
}

/// Classifica um arquivo pela extensão, sem alocar.
pub fn category_of(name: &str) -> usize {
    let ext = match name.rsplit_once('.') {
        Some((_, e)) if !e.is_empty() && e.len() <= 8 => e,
        _ => return 7,
    };
    let mut buf = [0u8; 8];
    for (i, b) in ext.bytes().enumerate() {
        buf[i] = b.to_ascii_lowercase();
    }
    let e = &buf[..ext.len()];
    match e {
        b"mp4" | b"mkv" | b"avi" | b"mov" | b"wmv" | b"flv" | b"webm" | b"m4v" | b"mpg"
        | b"mpeg" | b"3gp" | b"vob" | b"m2ts" => 0,
        b"jpg" | b"jpeg" | b"png" | b"gif" | b"bmp" | b"webp" | b"tif" | b"tiff" | b"heic"
        | b"raw" | b"cr2" | b"nef" | b"arw" | b"dng" | b"psd" | b"svg" | b"ico" | b"avif" => 1,
        b"mp3" | b"wav" | b"flac" | b"aac" | b"ogg" | b"m4a" | b"wma" | b"opus" | b"mid"
        | b"aiff" => 2,
        b"pdf" | b"doc" | b"docx" | b"xls" | b"xlsx" | b"ppt" | b"pptx" | b"txt" | b"odt"
        | b"ods" | b"odp" | b"rtf" | b"csv" | b"epub" | b"md" | b"pages" => 3,
        b"zip" | b"rar" | b"7z" | b"tar" | b"gz" | b"bz2" | b"xz" | b"iso" | b"img" | b"cab"
        | b"zst" | b"tgz" | b"vhd" | b"vhdx" | b"wim" | b"esd" => 4,
        b"exe" | b"dll" | b"msi" | b"sys" | b"appx" | b"msix" | b"pak" | b"vpk" | b"bundle"
        | b"assets" | b"ucas" | b"utoc" | b"bnk" | b"wem" | b"forge" | b"rpf" | b"big"
        | b"bsa" | b"ba2" | b"vdf" => 5,
        b"rs" | b"js" | b"ts" | b"tsx" | b"jsx" | b"java" | b"class" | b"jar" | b"py" | b"pyc"
        | b"c" | b"cpp" | b"h" | b"hpp" | b"o" | b"obj" | b"lib" | b"pdb" | b"rlib"
        | b"rmeta" | b"node" | b"json" | b"xml" | b"lock" | b"gradle" | b"kt" | b"cs"
        | b"go" | b"ipch" | b"map" | b"wasm" | b"d" => 6,
        _ => 7,
    }
}

// ---------------------------------------------------------------------------
// Consultas na árvore
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone)]
pub struct FolderItem {
    pub name: String,
    pub path: String,
    pub parent: String,
    pub size: u64,
    pub own_size: u64,
    pub files: u64,
    pub dirs: u64,
    pub depth: u32,
    pub tag: Option<String>,
    pub top_child: Option<String>,
    pub top_child_size: u64,
    pub protected: bool,
    pub mtime: u32,
    pub atime: u32,
}

pub fn folder_item(node: &DirNode, path: &Path, depth: u32, tag: Option<String>) -> FolderItem {
    FolderItem {
        name: node.name.to_string(),
        path: path.to_string_lossy().into_owned(),
        parent: path
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default(),
        size: node.size,
        own_size: node.own_size,
        files: node.files,
        dirs: node.dirs,
        depth,
        tag,
        top_child: node.children.first().map(|c| c.name.to_string()),
        top_child_size: node.children.first().map(|c| c.size).unwrap_or(0),
        protected: false,
        mtime: node.mtime,
        atime: node.atime,
    }
}

/// "Pastas pesadas de verdade": pastas grandes cujo peso não vem quase todo de
/// uma única subpasta. Assim a lista mostra onde o espaço realmente se acumula,
/// em vez de repetir C:\ > Users > fulano > ...
pub fn heavy_folders(roots: &[DirNode], min: u64, limit: usize) -> Vec<FolderItem> {
    fn walk(n: &DirNode, path: &Path, depth: u32, min: u64, out: &mut Vec<FolderItem>) {
        if n.size < min {
            return;
        }
        if depth > 0 {
            let largest = n.children.first().map(|c| c.size).unwrap_or(0);
            if (largest as f64) < 0.55 * n.size as f64 {
                out.push(folder_item(n, path, depth, None));
            }
        }
        for c in &n.children {
            if c.size < min {
                break; // filhos estão ordenados
            }
            walk(c, &path.join(&*c.name), depth + 1, min, out);
        }
    }
    let mut out = Vec::new();
    for r in roots {
        walk(r, Path::new(&*r.name), 0, min, &mut out);
    }
    out.sort_unstable_by_key(|f| Reverse(f.size));
    out.truncate(limit);
    out
}

/// Pastas que costumam ser seguras de limpar (caches, temporários, builds...).
pub fn suggestions(roots: &[DirNode], min: u64, limit: usize) -> Vec<FolderItem> {
    fn kind(n: &DirNode) -> Option<&'static str> {
        let lower = n.name.to_lowercase();
        let has_child = |want: &str| n.children.iter().any(|c| c.name.eq_ignore_ascii_case(want));
        Some(match lower.as_str() {
            "node_modules" => "Dependências Node — recriáveis com npm install",
            "target" if has_child("debug") || has_child("release") => {
                "Build do Rust/Cargo — recriável com cargo build"
            }
            "__pycache__" | ".pytest_cache" | ".mypy_cache" => "Cache do Python",
            "temp" | "tmp" => "Arquivos temporários",
            "cache" | "caches" | ".cache" | "code cache" | "gpucache" | "shadercache"
            | "dxcache" | "glcache" | "inetcache" | "cache_data" | "cachestorage"
            | "npm-cache" | "yarn-cache" | ".npm" | "d3dscache" | "nvidia corporation_cache" => {
                "Cache — o programa recria quando precisar"
            }
            ".gradle" => "Caches do Gradle",
            "crashdumps" | "minidump" | "crashpad" | "crashreports" => "Relatórios de falha",
            "$recycle.bin" => "Lixeira do Windows",
            "downloads" => "Downloads — revise o que já não usa",
            "logs" => "Registros (logs) antigos",
            _ => return None,
        })
    }
    fn walk(n: &DirNode, path: &Path, depth: u32, min: u64, out: &mut Vec<FolderItem>) {
        if n.size < min {
            return;
        }
        if depth > 0 {
            if let Some(k) = kind(n) {
                out.push(folder_item(n, path, depth, Some(k.to_string())));
                return;
            }
        }
        for c in &n.children {
            if c.size < min {
                break;
            }
            walk(c, &path.join(&*c.name), depth + 1, min, out);
        }
    }
    let mut out = Vec::new();
    for r in roots {
        walk(r, Path::new(&*r.name), 0, min, &mut out);
    }
    out.sort_unstable_by_key(|f| Reverse(f.size));
    out.truncate(limit);
    out
}

fn name_eq(a: &str, b: &str) -> bool {
    a == b || a.to_lowercase() == b.to_lowercase()
}

/// Divide `path` em (índice da raiz, componentes abaixo da raiz).
pub fn split_path(roots: &[DirNode], path: &Path) -> Option<(usize, Vec<String>)> {
    let ps = path.to_string_lossy();
    for (i, r) in roots.iter().enumerate() {
        let rs: &str = &r.name;
        let rest = if ps.len() >= rs.len() && name_eq(&ps[..rs.len()], rs) {
            &ps[rs.len()..]
        } else {
            continue;
        };
        let comps: Vec<String> = rest
            .split(|c| c == '\\' || c == '/')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        return Some((i, comps));
    }
    None
}

pub fn find_node<'a>(roots: &'a [DirNode], path: &Path) -> Option<&'a DirNode> {
    let (ri, comps) = split_path(roots, path)?;
    let mut node = &roots[ri];
    for c in &comps {
        node = node.children.iter().find(|n| name_eq(&n.name, c))?;
    }
    Some(node)
}

#[derive(Default, Clone, Copy)]
pub struct Delta {
    pub size: i64,
    pub files: i64,
    pub dirs: i64,
}

fn add(v: u64, d: i64) -> u64 {
    if d >= 0 {
        v.saturating_add(d as u64)
    } else {
        v.saturating_sub(d.unsigned_abs())
    }
}

/// Desce até `comps` e chama `f` no nó encontrado; o delta devolvido por `f`
/// é propagado para todos os ancestrais.
pub fn modify<F>(node: &mut DirNode, comps: &[String], f: &mut F) -> Option<Delta>
where
    F: FnMut(&mut DirNode) -> Option<Delta>,
{
    if comps.is_empty() {
        return f(node);
    }
    let idx = node.children.iter().position(|c| name_eq(&c.name, &comps[0]))?;
    let d = modify(&mut node.children[idx], &comps[1..], f)?;
    node.size = add(node.size, d.size);
    node.files = add(node.files, d.files);
    node.dirs = add(node.dirs, d.dirs);
    node.children.sort_unstable_by_key(|c| Reverse(c.size));
    Some(d)
}

pub fn apply_delta(node: &mut DirNode, d: Delta) {
    node.size = add(node.size, d.size);
    node.files = add(node.files, d.files);
    node.dirs = add(node.dirs, d.dirs);
}

pub fn delta_between(old: &DirNode, new: &DirNode) -> Delta {
    Delta {
        size: new.size as i64 - old.size as i64,
        files: new.files as i64 - old.files as i64,
        dirs: new.dirs as i64 - old.dirs as i64,
    }
}
