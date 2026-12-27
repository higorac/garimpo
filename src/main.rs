#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cleaner;
mod context;
mod drives;
mod games;
mod scanner;
mod util;

use rayon::prelude::*;
use scanner::*;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

const MB: u64 = 1024 * 1024;

struct ScanResult {
    roots: Vec<DirNode>,
    big_files: Vec<BigFile>,
    cat_bytes: [u64; 8],
    cat_count: [u64; 8],
    duration_ms: u64,
    finished_at: u64,
    denied: u64,
    cancelled: bool,
}

#[derive(Default)]
struct AppState {
    result: RwLock<Option<ScanResult>>,
    scanning: Mutex<Option<Arc<ScanCtx>>>,
    /// Itens de limpeza oferecidos à interface (id -> ação, tamanho estimado).
    plan: Mutex<HashMap<String, (cleaner::Action, u64)>>,
    games: Mutex<Vec<games::Game>>,
    access_reliable: std::sync::OnceLock<bool>,
}

impl AppState {
    fn access_ok(&self) -> bool {
        *self.access_reliable.get_or_init(util::access_time_reliable)
    }
}

// ---------------------------------------------------------------------------
// Tipos enviados à interface
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone)]
struct Progress {
    files: u64,
    dirs: u64,
    bytes: u64,
    denied: u64,
    current: String,
    elapsed_ms: u64,
}

#[derive(Serialize, Clone)]
struct ScanDone {
    cancelled: bool,
    duration_ms: u64,
}

#[derive(Serialize)]
struct Category {
    name: &'static str,
    bytes: u64,
    count: u64,
}

#[derive(Serialize)]
struct FileItem {
    name: String,
    path: String,
    parent: String,
    size: u64,
    category: &'static str,
    protected: bool,
    mtime: u32,
    atime: u32,
}

#[derive(Serialize, Default)]
struct Summary {
    access_reliable: bool,
    has_data: bool,
    scanning: bool,
    cancelled: bool,
    duration_ms: u64,
    finished_at: u64,
    total_bytes: u64,
    total_files: u64,
    total_dirs: u64,
    denied: u64,
    categories: Vec<Category>,
    roots: Vec<FolderItem>,
    heavy: Vec<FolderItem>,
    files: Vec<FileItem>,
    suggestions: Vec<FolderItem>,
}

#[derive(Serialize)]
struct Entry {
    name: String,
    path: String,
    is_dir: bool,
    size: u64,
    files: u64,
    dirs: u64,
    category: Option<&'static str>,
    protected: bool,
    denied: bool,
    mtime: u32,
    atime: u32,
}

#[derive(Serialize)]
struct Listing {
    path: String,
    name: String,
    parent: Option<String>,
    size: u64,
    files: u64,
    dirs: u64,
    entries: Vec<Entry>,
    hidden_files: usize,
    hidden_bytes: u64,
    from_scan: bool,
    denied: bool,
    protected: bool,
}

#[derive(Serialize)]
struct DeleteOutcome {
    freed: u64,
    permanent: bool,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Proteção: nunca deixar apagar o que quebra o Windows ou a pasta do usuário.
// ---------------------------------------------------------------------------

fn norm(p: &str) -> String {
    p.replace('/', "\\").trim_end_matches('\\').to_lowercase()
}

fn is_protected(p: &Path) -> bool {
    if p.parent().is_none() {
        return true; // raiz de um disco
    }
    let s = norm(&p.to_string_lossy());
    let env = |k: &str| std::env::var(k).ok().map(|v| norm(&v));

    // Tudo dentro do Windows fica fora de alcance.
    if let Some(win) = env("SystemRoot").or_else(|| Some("c:\\windows".into())) {
        if s == win || s.starts_with(&(win.clone() + "\\")) {
            return true;
        }
    }

    let mut exact: Vec<String> = Vec::new();
    for k in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData", "ALLUSERSPROFILE", "PUBLIC"] {
        if let Some(v) = env(k) {
            exact.push(v);
        }
    }
    if let Some(home) = env("USERPROFILE") {
        for sub in [
            "", "appdata", "appdata\\local", "appdata\\roaming", "appdata\\locallow",
            "desktop", "documents", "downloads", "pictures", "videos", "music", "onedrive",
            "appdata\\local\\temp",
        ] {
            exact.push(if sub.is_empty() { home.clone() } else { format!("{home}\\{sub}") });
        }
        if let Some(users) = Path::new(&home).parent() {
            exact.push(norm(&users.to_string_lossy()));
        }
    }
    if exact.iter().any(|e| *e == s) {
        return true;
    }

    // Itens de sistema na raiz de qualquer disco.
    if let Some(parent) = p.parent() {
        if parent.parent().is_none() {
            let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            if matches!(
                name.as_str(),
                "pagefile.sys" | "hiberfil.sys" | "swapfile.sys" | "dumpstack.log.tmp"
                    | "system volume information" | "recovery" | "boot" | "efi"
                    | "$recycle.bin" | "$windows.~bt" | "$winreagent" | "bootmgr"
            ) {
                return true;
            }
        }
    }

    // O próprio Garimpo.
    if let Ok(exe) = std::env::current_exe() {
        let e = norm(&exe.to_string_lossy());
        if e == s || e.starts_with(&(s.clone() + "\\")) {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Comandos
// ---------------------------------------------------------------------------

#[tauri::command]
async fn list_drives() -> Result<Vec<drives::DriveInfo>, String> {
    Ok(drives::list_drives())
}

#[tauri::command]
fn start_scan(app: AppHandle, state: State<'_, AppState>, roots: Option<Vec<String>>) -> Result<(), String> {
    let mut guard = state.scanning.lock().unwrap();
    if guard.is_some() {
        return Err("Já tem uma varredura em andamento.".into());
    }
    let roots: Vec<String> = match roots {
        Some(r) if !r.is_empty() => r,
        _ => drives::list_drives().into_iter().map(|d| d.root).collect(),
    };
    if roots.is_empty() {
        return Err("Nenhum disco encontrado.".into());
    }
    let ctx = Arc::new(ScanCtx::new());
    *guard = Some(ctx.clone());
    drop(guard);
    std::thread::spawn(move || run_scan(app, ctx, roots));
    Ok(())
}

fn snapshot(ctx: &ScanCtx, start: Instant) -> Progress {
    Progress {
        files: ctx.files.load(Ordering::Relaxed),
        dirs: ctx.dirs.load(Ordering::Relaxed),
        bytes: ctx.bytes.load(Ordering::Relaxed),
        denied: ctx.denied.load(Ordering::Relaxed),
        current: ctx.current.lock().map(|c| c.clone()).unwrap_or_default(),
        elapsed_ms: start.elapsed().as_millis() as u64,
    }
}

fn run_scan(app: AppHandle, ctx: Arc<ScanCtx>, roots: Vec<String>) {
    let start = Instant::now();
    let done = Arc::new(AtomicBool::new(false));
    {
        let (app, ctx, done) = (app.clone(), ctx.clone(), done.clone());
        std::thread::spawn(move || {
            while !done.load(Ordering::Relaxed) {
                let _ = app.emit("scan-progress", snapshot(&ctx, start));
                std::thread::sleep(Duration::from_millis(120));
            }
        });
    }

    let nodes: Vec<DirNode> = roots
        .par_iter()
        .map(|r| scan_dir(Path::new(r), r.clone().into_boxed_str(), &ctx))
        .collect();

    done.store(true, Ordering::Relaxed);
    let duration_ms = start.elapsed().as_millis() as u64;
    let cancelled = ctx.cancel.load(Ordering::Relaxed);
    let result = ScanResult {
        roots: nodes,
        big_files: ctx.take_big_files(),
        cat_bytes: std::array::from_fn(|i| ctx.cat_bytes[i].load(Ordering::Relaxed)),
        cat_count: std::array::from_fn(|i| ctx.cat_count[i].load(Ordering::Relaxed)),
        duration_ms,
        finished_at: now_secs(),
        denied: ctx.denied.load(Ordering::Relaxed),
        cancelled,
    };
    let state = app.state::<AppState>();
    *state.result.write().unwrap() = Some(result);
    *state.scanning.lock().unwrap() = None;
    let _ = app.emit("scan-progress", snapshot(&ctx, start));
    let _ = app.emit("scan-done", ScanDone { cancelled, duration_ms });
}

#[tauri::command]
fn cancel_scan(state: State<'_, AppState>) {
    if let Some(ctx) = state.scanning.lock().unwrap().as_ref() {
        ctx.cancel.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
async fn get_summary(state: State<'_, AppState>) -> Result<Summary, String> {
    let scanning = state.scanning.lock().unwrap().is_some();
    let access_reliable = state.access_ok();
    let guard = state.result.read().unwrap();
    let Some(r) = guard.as_ref() else {
        return Ok(Summary { scanning, access_reliable, ..Default::default() });
    };

    let mark = |mut v: Vec<FolderItem>| {
        for f in &mut v {
            f.protected = is_protected(Path::new(&f.path));
        }
        v
    };

    let files = r
        .big_files
        .iter()
        .map(|(size, p, mt, at)| {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            FileItem {
                category: CATEGORIES[category_of(&name)],
                name,
                path: p.to_string_lossy().into_owned(),
                parent: p.parent().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default(),
                size: *size,
                protected: is_protected(p),
                mtime: *mt,
                atime: *at,
            }
        })
        .collect();

    Ok(Summary {
        access_reliable,
        has_data: true,
        scanning,
        cancelled: r.cancelled,
        duration_ms: r.duration_ms,
        finished_at: r.finished_at,
        total_bytes: r.roots.iter().map(|n| n.size).sum(),
        total_files: r.roots.iter().map(|n| n.files).sum(),
        total_dirs: r.roots.iter().map(|n| n.dirs).sum(),
        denied: r.denied,
        categories: (0..8)
            .map(|i| Category { name: CATEGORIES[i], bytes: r.cat_bytes[i], count: r.cat_count[i] })
            .collect(),
        roots: mark(
            r.roots.iter().map(|n| folder_item(n, Path::new(&*n.name), 0, None)).collect(),
        ),
        heavy: mark(heavy_folders(&r.roots, 100 * MB, 150)),
        files,
        suggestions: mark(suggestions(&r.roots, 50 * MB, 80)),
    })
}

/// Lista o conteúdo de uma pasta: subpastas com tamanho (da varredura, ou
/// calculado na hora) e arquivos ordenados do maior para o menor.
#[tauri::command]
async fn browse(state: State<'_, AppState>, path: String) -> Result<Listing, String> {
    // "" = Este computador
    if path.is_empty() {
        let guard = state.result.read().unwrap();
        let mut entries: Vec<Entry> = Vec::new();
        if let Some(r) = guard.as_ref() {
            for n in &r.roots {
                entries.push(Entry {
                    name: n.name.to_string(),
                    path: n.name.to_string(),
                    is_dir: true,
                    size: n.size,
                    files: n.files,
                    dirs: n.dirs,
                    category: None,
                    protected: true,
                    denied: n.denied,
                    mtime: n.mtime,
                    atime: n.atime,
                });
            }
        } else {
            for d in drives::list_drives() {
                entries.push(Entry {
                    name: d.root.clone(),
                    path: d.root,
                    is_dir: true,
                    size: d.total - d.free,
                    files: 0,
                    dirs: 0,
                    category: None,
                    protected: true,
                    denied: false,
                    mtime: 0,
                    atime: 0,
                });
            }
        }
        let size = entries.iter().map(|e| e.size).sum();
        return Ok(Listing {
            path,
            name: "Este computador".into(),
            parent: None,
            size,
            files: 0,
            dirs: entries.len() as u64,
            entries,
            hidden_files: 0,
            hidden_bytes: 0,
            from_scan: guard.is_some(),
            denied: false,
            protected: true,
        });
    }

    let p = PathBuf::from(&path);
    // 1) Subpastas a partir da árvore da varredura, se possível.
    let mut dir_entries: Option<Vec<Entry>> = None;
    let mut known: Option<(u64, u64, u64)> = None;
    {
        let guard = state.result.read().unwrap();
        if let Some(n) = guard.as_ref().and_then(|r| find_node(&r.roots, &p)) {
            known = Some((n.size, n.files, n.dirs));
            if !n.pruned {
                dir_entries = Some(
                    n.children
                        .iter()
                        .map(|c| {
                            let cp = p.join(&*c.name);
                            Entry {
                                name: c.name.to_string(),
                                protected: is_protected(&cp),
                                path: cp.to_string_lossy().into_owned(),
                                is_dir: true,
                                size: c.size,
                                files: c.files,
                                dirs: c.dirs,
                                category: None,
                                denied: c.denied,
                                mtime: c.mtime,
                                atime: c.atime,
                            }
                        })
                        .collect(),
                );
            }
        }
    }
    let from_scan = known.is_some();

    let p2 = p.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<Listing, String> {
        let p = p2;
        let rd = fs::read_dir(&p).map_err(|e| format!("Não consegui abrir a pasta: {e}"))?;
        let mut files: Vec<Entry> = Vec::new();
        let mut live_dirs: Vec<(PathBuf, String)> = Vec::new();
        for entry in rd.flatten() {
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if ft.is_dir() {
                live_dirs.push((entry.path(), name));
            } else if ft.is_file() {
                let (size, mt, at) = entry
                    .metadata()
                    .map(|m| (m.len(), secs(m.modified()), secs(m.accessed())))
                    .unwrap_or((0, 0, 0));
                let ep = entry.path();
                files.push(Entry {
                    category: Some(CATEGORIES[category_of(&name)]),
                    protected: is_protected(&ep),
                    path: ep.to_string_lossy().into_owned(),
                    name,
                    is_dir: false,
                    size,
                    files: 1,
                    dirs: 0,
                    denied: false,
                    mtime: mt,
                    atime: at,
                });
            }
        }

        let mut dirs = match dir_entries {
            Some(d) => d,
            None => {
                // Pasta fora da varredura (ou podada): calcula agora, em paralelo.
                let ctx = ScanCtx::new();
                live_dirs
                    .into_par_iter()
                    .map(|(dp, name)| {
                        let n = scan_dir(&dp, name.clone().into_boxed_str(), &ctx);
                        Entry {
                            name,
                            protected: is_protected(&dp),
                            path: dp.to_string_lossy().into_owned(),
                            is_dir: true,
                            size: n.size,
                            files: n.files,
                            dirs: n.dirs,
                            category: None,
                            denied: n.denied,
                            mtime: n.mtime,
                            atime: n.atime,
                        }
                    })
                    .collect()
            }
        };

        files.sort_unstable_by(|a, b| b.size.cmp(&a.size));
        const MAX_FILES: usize = 400;
        let mut hidden_files = 0;
        let mut hidden_bytes = 0;
        if files.len() > MAX_FILES {
            hidden_files = files.len() - MAX_FILES;
            hidden_bytes = files[MAX_FILES..].iter().map(|f| f.size).sum();
            files.truncate(MAX_FILES);
        }

        let file_bytes: u64 = files.iter().map(|f| f.size).sum::<u64>() + hidden_bytes;
        let file_count = files.len() + hidden_files;
        let (size, nfiles, ndirs) = known.unwrap_or_else(|| {
            (
                dirs.iter().map(|d| d.size).sum::<u64>() + file_bytes,
                dirs.iter().map(|d| d.files).sum::<u64>() + file_count as u64,
                dirs.iter().map(|d| d.dirs + 1).sum::<u64>(),
            )
        });

        dirs.append(&mut files);
        dirs.sort_by(|a, b| b.size.cmp(&a.size));

        Ok(Listing {
            name: p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.to_string_lossy().into_owned()),
            parent: Some(p.parent().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()),
            path: p.to_string_lossy().into_owned(),
            size,
            files: nfiles,
            dirs: ndirs,
            entries: dirs,
            hidden_files,
            hidden_bytes,
            from_scan,
            denied: false,
            protected: is_protected(&p),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn delete_path(state: State<'_, AppState>, path: String, permanent: bool) -> Result<DeleteOutcome, String> {
    let p = PathBuf::from(&path);
    if is_protected(&p) {
        return Err("Essa pasta é protegida: apagar ela poderia quebrar o Windows ou seus dados. Abra e escolha o que remover lá dentro.".into());
    }
    let meta = fs::symlink_metadata(&p).map_err(|e| format!("Não encontrei o item: {e}"))?;
    let is_dir = meta.is_dir();

    let size_before = if is_dir {
        let known = {
            let g = state.result.read().unwrap();
            g.as_ref().and_then(|r| find_node(&r.roots, &p)).map(|n| n.size)
        };
        match known {
            Some(s) => s,
            None => {
                let pp = p.clone();
                tauri::async_runtime::spawn_blocking(move || scan_dir(&pp, "".into(), &ScanCtx::new()).size)
                    .await
                    .unwrap_or(0)
            }
        }
    } else {
        meta.len()
    };

    let pp = p.clone();
    let result = tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        if permanent {
            if is_dir { fs::remove_dir_all(&pp) } else { fs::remove_file(&pp) }.map_err(|e| e.to_string())
        } else {
            trash::delete(&pp).map_err(|e| e.to_string())
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    // Atualiza a árvore em memória, sem precisar vasculhar tudo de novo.
    let pp = p.clone();
    let remaining = tauri::async_runtime::spawn_blocking(move || {
        if pp.exists() && is_dir {
            Some(scan_dir(&pp, "".into(), &ScanCtx::new()))
        } else {
            None
        }
    })
    .await
    .unwrap_or(None);
    let remaining_size = remaining.as_ref().map(|n| n.size).unwrap_or(if p.exists() { size_before } else { 0 });
    update_tree(&state, &p, is_dir, meta.len(), remaining).await;

    match result {
        Ok(()) => Ok(DeleteOutcome { freed: size_before.saturating_sub(remaining_size), permanent }),
        Err(e) => {
            if remaining_size < size_before {
                Err(format!(
                    "Removi uma parte ({} liberados), mas alguns itens estão em uso ou sem permissão: {e}",
                    human(size_before - remaining_size)
                ))
            } else {
                Err(format!("Não foi possível remover: {e}"))
            }
        }
    }
}

fn human(b: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < units.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    format!("{:.1} {}", v, units[i])
}

async fn update_tree(state: &State<'_, AppState>, p: &Path, is_dir: bool, file_len: u64, remaining: Option<DirNode>) {
    let exists = p.exists();
    let mut fallback: Option<PathBuf> = None;
    {
        let mut guard = state.result.write().unwrap();
        let Some(r) = guard.as_mut() else { return };
        if !exists {
            if is_dir {
                r.big_files.retain(|b| !b.1.starts_with(p));
            } else {
                r.big_files.retain(|b| b.1 != p);
            }
        } else {
            r.big_files.retain(|b| b.1.exists());
        }
        let Some((ri, comps)) = split_path(&r.roots, p) else { return };
        if comps.is_empty() {
            return;
        }
        let (parent_comps, last) = comps.split_at(comps.len() - 1);
        let name = last[0].clone();
        let root = &mut r.roots[ri];

        let applied = if is_dir {
            let mut remaining = remaining;
            modify(root, parent_comps, &mut |parent: &mut DirNode| {
                let idx = parent.children.iter().position(|c| c.name.eq_ignore_ascii_case(&name))?;
                let d = match remaining.take() {
                    Some(mut new) => {
                        new.name = parent.children[idx].name.clone();
                        let d = delta_between(&parent.children[idx], &new);
                        parent.children[idx] = new;
                        d
                    }
                    None => {
                        let c = parent.children.remove(idx);
                        Delta { size: -(c.size as i64), files: -(c.files as i64), dirs: -(c.dirs as i64 + 1) }
                    }
                };
                apply_delta(parent, d);
                Some(d)
            })
        } else if !exists {
            modify(root, parent_comps, &mut |parent: &mut DirNode| {
                parent.own_size = parent.own_size.saturating_sub(file_len);
                parent.own_files = parent.own_files.saturating_sub(1);
                let d = Delta { size: -(file_len as i64), files: -1, dirs: 0 };
                apply_delta(parent, d);
                Some(d)
            })
        } else {
            Some(Delta::default())
        };

        if applied.is_none() {
            // O item estava dentro de uma pasta "podada": recalcula a pasta
            // mais profunda que conhecemos no caminho.
            let mut node = &r.roots[ri];
            let mut depth = 0;
            for c in parent_comps {
                match node.children.iter().find(|n| n.name.eq_ignore_ascii_case(c)) {
                    Some(n) => {
                        node = n;
                        depth += 1;
                    }
                    None => break,
                }
            }
            if depth > 0 {
                let mut fp = PathBuf::from(&*r.roots[ri].name);
                for c in &parent_comps[..depth] {
                    fp.push(c);
                }
                fallback = Some(fp);
            }
        }
    }

    if let Some(fp) = fallback {
        let fp2 = fp.clone();
        let Ok(new) = tauri::async_runtime::spawn_blocking(move || scan_dir(&fp2, "".into(), &ScanCtx::new())).await
        else {
            return;
        };
        let mut guard = state.result.write().unwrap();
        let Some(r) = guard.as_mut() else { return };
        let Some((ri, comps)) = split_path(&r.roots, &fp) else { return };
        let (pc, last) = comps.split_at(comps.len() - 1);
        let name = last[0].clone();
        let mut new = Some(new);
        modify(&mut r.roots[ri], pc, &mut |parent: &mut DirNode| {
            let idx = parent.children.iter().position(|c| c.name.eq_ignore_ascii_case(&name))?;
            let mut n = new.take()?;
            n.name = parent.children[idx].name.clone();
            let d = delta_between(&parent.children[idx], &n);
            parent.children[idx] = n;
            apply_delta(parent, d);
            Some(d)
        });
    }
}

// ---------------------------------------------------------------------------
// Análise de contexto, limpeza rápida e jogos
// ---------------------------------------------------------------------------

#[tauri::command]
async fn analyze_path(state: State<'_, AppState>, path: String) -> Result<context::ContextReport, String> {
    let p = PathBuf::from(&path);
    let stats = {
        let g = state.result.read().unwrap();
        g.as_ref().and_then(|r| find_node(&r.roots, &p)).map(|n| context::TreeStats {
            size: n.size,
            files: n.files,
            dirs: n.dirs,
            mtime: n.mtime,
            atime: n.atime,
        })
    };
    let ok = state.access_ok();
    let protected = is_protected(&p);
    let mut rep = tauri::async_runtime::spawn_blocking(move || context::analyze(&p, stats, ok))
        .await
        .map_err(|e| e.to_string())?;
    if protected {
        rep.risk = 2;
        rep.risk_label = "Protegido".into();
        rep.reasons.insert(0, "Item protegido: o Garimpo não deixa apagar (é do sistema ou uma pasta principal sua).".into());
    }
    Ok(rep)
}

fn register_plan(state: &AppState, groups: &[cleaner::CleanGroup]) {
    let mut plan = state.plan.lock().unwrap();
    for g in groups {
        for i in &g.items {
            if let Some(a) = &i.action {
                plan.insert(i.id.clone(), (a.clone(), i.size));
            }
        }
    }
}

#[derive(Serialize)]
struct JunkReport {
    groups: Vec<cleaner::CleanGroup>,
    total: u64,
}

#[tauri::command]
async fn analyze_junk(state: State<'_, AppState>) -> Result<JunkReport, String> {
    let extra = {
        let g = state.result.read().unwrap();
        g.as_ref().map(|r| games::backup_dirs_from_tree(&r.roots)).unwrap_or_default()
    };
    let groups = tauri::async_runtime::spawn_blocking(move || cleaner::analyze_junk(&extra))
        .await
        .map_err(|e| e.to_string())?;
    register_plan(&state, &groups);
    Ok(JunkReport { total: groups.iter().map(|g| g.size).sum(), groups })
}

#[tauri::command]
async fn clean_run(state: State<'_, AppState>, ids: Vec<String>, to_trash: bool) -> Result<cleaner::CleanOutcome, String> {
    let actions: Vec<(cleaner::Action, u64)> = {
        let plan = state.plan.lock().unwrap();
        ids.iter().filter_map(|id| plan.get(id).cloned()).collect()
    };
    if actions.is_empty() {
        return Err("Nada selecionado (ou a análise ficou velha — analise de novo).".into());
    }
    let mut refresh: Vec<PathBuf> = Vec::new();
    for (a, _) in &actions {
        match a {
            cleaner::Action::Paths(ps) => refresh.extend(ps.iter().filter_map(|p| p.parent().map(|x| x.to_path_buf()))),
            cleaner::Action::Contents { dirs, .. } => refresh.extend(dirs.iter().cloned()),
            cleaner::Action::EmptyRecycleBin => {}
        }
    }
    let out = tauri::async_runtime::spawn_blocking(move || cleaner::run(actions, to_trash))
        .await
        .map_err(|e| e.to_string())?;
    {
        let mut plan = state.plan.lock().unwrap();
        for id in &ids {
            plan.remove(id);
        }
    }
    refresh_paths(&state, refresh).await;
    Ok(out)
}

/// Recalcula trechos da árvore depois de uma limpeza.
async fn refresh_paths(state: &State<'_, AppState>, paths: Vec<PathBuf>) {
    let mut uniq: Vec<PathBuf> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for p in paths {
        // sobe até a pasta mais funda que existe na árvore
        let target = {
            let g = state.result.read().unwrap();
            let Some(r) = g.as_ref() else { return };
            let mut cur = Some(p.as_path());
            let mut found = None;
            while let Some(c) = cur {
                if let Some((_, comps)) = split_path(&r.roots, c) {
                    if comps.is_empty() {
                        break;
                    }
                    if find_node(&r.roots, c).is_some() {
                        found = Some(c.to_path_buf());
                        break;
                    }
                }
                cur = c.parent();
            }
            found
        };
        if let Some(t) = target {
            if seen.insert(util::lc(&t)) {
                uniq.push(t);
            }
        }
    }
    uniq.sort_by_key(|p| p.as_os_str().len());
    let mut chosen: Vec<PathBuf> = Vec::new();
    for p in uniq {
        if !chosen.iter().any(|c| p.starts_with(c)) {
            chosen.push(p);
        }
    }
    for p in chosen {
        let pp = p.clone();
        let Ok(new) = tauri::async_runtime::spawn_blocking(move || scan_dir(&pp, "".into(), &ScanCtx::new())).await else { continue };
        let mut g = state.result.write().unwrap();
        let Some(r) = g.as_mut() else { return };
        r.big_files.retain(|b| !b.1.starts_with(&p) || b.1.exists());
        let Some((ri, comps)) = split_path(&r.roots, &p) else { continue };
        if comps.is_empty() {
            continue;
        }
        let (pc, last) = comps.split_at(comps.len() - 1);
        let name = last[0].clone();
        let mut new = Some(new);
        modify(&mut r.roots[ri], pc, &mut |parent: &mut DirNode| {
            let idx = parent.children.iter().position(|c| c.name.eq_ignore_ascii_case(&name))?;
            let mut n = new.take()?;
            n.name = parent.children[idx].name.clone();
            let d = delta_between(&parent.children[idx], &n);
            parent.children[idx] = n;
            apply_delta(parent, d);
            Some(d)
        });
    }
}

#[tauri::command]
async fn scan_games(app: AppHandle, state: State<'_, AppState>) -> Result<games::GamesReport, String> {
    let drives: Vec<String> = drives::list_drives().into_iter().map(|d| d.root).collect();
    let ok = state.access_ok();
    let app2 = app.clone();
    let rep = tauri::async_runtime::spawn_blocking(move || {
        let st = app2.state::<AppState>();
        let g = st.result.read().unwrap();
        let empty: Vec<DirNode> = Vec::new();
        let roots: &[DirNode] = g.as_ref().map(|r| r.roots.as_slice()).unwrap_or(&empty);
        games::scan_games(roots, &drives, ok)
    })
    .await
    .map_err(|e| e.to_string())?;
    register_plan(&state, &rep.groups);
    *state.games.lock().unwrap() = rep.games.clone();
    Ok(rep)
}

#[tauri::command]
async fn game_uninstall(state: State<'_, AppState>, id: String) -> Result<String, String> {
    let g = state.games.lock().unwrap().iter().find(|g| g.id == id).cloned();
    match g {
        Some(g) => games::uninstall(&g),
        None => Err("Jogo não encontrado — atualize a lista.".into()),
    }
}

/// Abre a pasta no Explorador (ou seleciona o arquivo).
#[tauri::command]
fn open_in_explorer(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new("explorer.exe");
        if p.is_dir() {
            cmd.arg(&path);
        } else {
            cmd.raw_arg(format!("/select,\"{}\"", path));
        }
        cmd.spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let target = if p.is_dir() { p } else { p.parent().unwrap_or(p) };
        std::process::Command::new("xdg-open").arg(target).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() {
    let _ = rayon::ThreadPoolBuilder::new()
        .stack_size(8 * 1024 * 1024)
        .thread_name(|i| format!("garimpo-{i}"))
        .build_global();

    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            list_drives,
            start_scan,
            cancel_scan,
            get_summary,
            browse,
            delete_path,
            open_in_explorer,
            analyze_path,
            analyze_junk,
            clean_run,
            scan_games,
            game_uninstall
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Garimpo");
}
