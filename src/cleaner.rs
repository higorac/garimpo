//! Limpeza rápida: encontra lixo que dá pra apagar sem se preocupar.
//!
//! Cada item guarda uma "ação" no servidor; a interface só manda os ids
//! escolhidos, então nunca dá pra apagar um caminho arbitrário por aqui.

use crate::context::BACKUP_NAMES;
use crate::util::*;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
fn new_id() -> String {
    format!("c{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

#[derive(Clone, Debug)]
pub enum Action {
    /// Apaga o arquivo/pasta inteiro.
    Paths(Vec<PathBuf>),
    /// Apaga o conteúdo destas pastas (mantém a pasta), só o que for mais velho que `min_age` segundos.
    Contents { dirs: Vec<PathBuf>, min_age: u64 },
    EmptyRecycleBin,
}

#[derive(Serialize, Clone)]
pub struct CleanItem {
    pub id: String,
    pub label: String,
    pub path: String,
    pub size: u64,
    pub count: u64,
    pub note: Option<String>,
    pub selected: bool,
    #[serde(skip)]
    pub action: Option<Action>,
}

#[derive(Serialize, Clone)]
pub struct CleanGroup {
    pub id: String,
    pub title: String,
    pub description: String,
    pub icon: String,
    pub items: Vec<CleanItem>,
    pub size: u64,
}

impl CleanGroup {
    pub fn new(id: &str, title: &str, description: &str, icon: &str, mut items: Vec<CleanItem>) -> Option<Self> {
        items.retain(|i| i.size >= 512 * 1024 || matches!(i.action, Some(Action::EmptyRecycleBin)) && i.size > 0);
        if items.is_empty() {
            return None;
        }
        items.sort_by(|a, b| b.size.cmp(&a.size));
        Some(CleanGroup {
            id: id.into(),
            title: title.into(),
            description: description.into(),
            icon: icon.into(),
            size: items.iter().map(|i| i.size).sum(),
            items,
        })
    }
}

fn item(label: impl Into<String>, path: &Path, size: u64, count: u64, note: Option<String>, selected: bool, action: Action) -> CleanItem {
    CleanItem { id: new_id(), label: label.into(), path: path.to_string_lossy().into_owned(), size, count, note, selected, action: Some(action) }
}

/// Mede o que `Contents` apagaria.
fn measure_contents(dirs: &[PathBuf], min_age: u64) -> (u64, u64) {
    let limit = now().saturating_sub(min_age);
    dirs.par_iter()
        .map(|d| {
            let mut size = 0;
            let mut count = 0;
            for e in list(d) {
                if e.is_dir {
                    let n = measure(&e.path);
                    if min_age == 0 || (n.mtime as u64) < limit {
                        size += n.size;
                        count += n.files.max(1);
                    }
                } else if min_age == 0 || (e.mtime as u64) < limit {
                    size += e.size;
                    count += 1;
                }
            }
            (size, count)
        })
        .reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

fn contents_item(label: &str, dirs: Vec<PathBuf>, min_age: u64, note: Option<String>, selected: bool) -> Option<CleanItem> {
    let dirs: Vec<PathBuf> = dirs.into_iter().filter(|d| d.is_dir()).collect();
    if dirs.is_empty() {
        return None;
    }
    let (size, count) = measure_contents(&dirs, min_age);
    let shown = dirs[0].clone();
    Some(item(label, &shown, size, count, note, selected, Action::Contents { dirs, min_age }))
}

// ---------------------------------------------------------------------------
// Fontes de lixo
// ---------------------------------------------------------------------------

fn temp_group(k: &Known) -> Option<CleanGroup> {
    let mut items = Vec::new();
    if let Some(t) = &k.temp {
        items.extend(contents_item("Temp do usuário", vec![t.clone()], DAY, Some("Só arquivos com mais de 1 dia; o que estiver em uso é pulado.".into()), true));
    }
    if let Some(w) = &k.windir {
        items.extend(contents_item("Temp do Windows", vec![w.join("Temp")], DAY, Some("Precisa abrir como administrador para limpar tudo.".into()), true));
        items.extend(contents_item("Downloads do Windows Update", vec![w.join("SoftwareDistribution").join("Download")], 3 * DAY,
            Some("Atualizações já instaladas. O Windows baixa de novo se precisar.".into()), true));
    }
    CleanGroup::new("temp", "Arquivos temporários", "Sobras que os programas criam e esquecem de apagar.", "clock", items)
}

fn browser_group(k: &Known) -> Option<CleanGroup> {
    let mut items = Vec::new();
    let chromium = [
        ("Google Chrome", join_opt(&k.local, r"Google\Chrome\User Data")),
        ("Microsoft Edge", join_opt(&k.local, r"Microsoft\Edge\User Data")),
        ("Brave", join_opt(&k.local, r"BraveSoftware\Brave-Browser\User Data")),
        ("Vivaldi", join_opt(&k.local, r"Vivaldi\User Data")),
        ("Opera", join_opt(&k.local, r"Opera Software\Opera Stable")),
        ("Opera GX", join_opt(&k.local, r"Opera Software\Opera GX Stable")),
    ];
    for (name, ud) in chromium {
        let Some(ud) = ud else { continue };
        let mut dirs = vec![ud.join("ShaderCache"), ud.join("GrShaderCache"), ud.join("Cache"), ud.join("Code Cache"), ud.join("GPUCache")];
        let mut profiles = 0;
        for e in list(&ud) {
            if e.is_dir && (e.lname == "default" || e.lname.starts_with("profile ") || e.lname == "guest profile") {
                profiles += 1;
                for sub in ["Cache", "Code Cache", "GPUCache", r"Service Worker\ScriptCache"] {
                    dirs.push(e.path.join(sub));
                }
            }
        }
        items.extend(contents_item(name, dirs, 0, Some(format!("Cache de páginas e imagens ({} perfil(is)). Logins e histórico ficam.", profiles.max(1))), true));
    }
    if let Some(ff) = join_opt(&k.local, r"Mozilla\Firefox\Profiles") {
        let dirs: Vec<PathBuf> = list(&ff).into_iter().filter(|e| e.is_dir).map(|e| e.path.join("cache2")).collect();
        items.extend(contents_item("Firefox", dirs, 0, Some("Cache de páginas. Logins e histórico ficam.".into()), true));
    }
    if let Some(ie) = join_opt(&k.local, r"Microsoft\Windows\INetCache") {
        items.extend(contents_item("Cache de internet do Windows", vec![ie], 0, None, true));
    }
    CleanGroup::new("browsers", "Cache de navegadores", "Cópias de páginas e imagens. O navegador baixa de novo quando precisar.", "globe", items)
}

fn apps_group(k: &Known) -> Option<CleanGroup> {
    let mut items = Vec::new();
    let skip = ["google", "microsoft", "bravesoftware", "mozilla", "opera software", "vivaldi", "temp", "packages", "nvidia", "amd", "intel", "d3dscache", "crashdumps"];
    let names = ["cache", "code cache", "gpucache", "cacheddata", "cachedextensionvsixs", "shadercache", "htmlcache", "dawncache", "dawngraphitecache", "dawnwebgpucache"];
    for base in [&k.appdata, &k.local].into_iter().flatten() {
        for app in list(base) {
            if !app.is_dir || skip.contains(&app.lname.as_str()) {
                continue;
            }
            let mut dirs: Vec<PathBuf> = list(&app.path).into_iter().filter(|e| e.is_dir && names.contains(&e.lname.as_str())).map(|e| e.path).collect();
            if app.lname == "spotify" {
                dirs.push(app.path.join("Data"));
            }
            if dirs.is_empty() {
                continue;
            }
            items.extend(contents_item(&app.name, dirs, 0, Some("Cache do aplicativo; ele recria sozinho.".into()), true));
        }
    }
    CleanGroup::new("apps", "Cache de aplicativos", "Discord, VS Code, Spotify, Steam e outros apps guardam cópias temporárias aqui.", "app", items)
}

fn graphics_group(k: &Known) -> Option<CleanGroup> {
    let mut items = Vec::new();
    let list_ = [
        ("DirectX (D3DSCache)", join_opt(&k.local, "D3DSCache")),
        ("NVIDIA DXCache", join_opt(&k.local, r"NVIDIA\DXCache")),
        ("NVIDIA GLCache", join_opt(&k.local, r"NVIDIA\GLCache")),
        ("NVIDIA (ProgramData)", join_opt(&k.programdata, r"NVIDIA Corporation\NV_Cache")),
        ("AMD DxCache", join_opt(&k.local, r"AMD\DxCache")),
        ("AMD DxcCache", join_opt(&k.local, r"AMD\DxcCache")),
        ("AMD VkCache", join_opt(&k.local, r"AMD\VkCache")),
        ("AMD GLCache", join_opt(&k.local, r"AMD\GLCache")),
        ("Intel ShaderCache", join_opt(&k.locallow, r"Intel\ShaderCache")),
    ];
    for (name, p) in list_ {
        if let Some(p) = p {
            items.extend(contents_item(name, vec![p], 0, None, true));
        }
    }
    CleanGroup::new("shaders", "Cache de shaders (placa de vídeo)", "Recriado automaticamente. Jogos podem engasgar um pouquinho na primeira vez.", "chip", items)
}

fn crash_group(k: &Known) -> Option<CleanGroup> {
    let mut items = Vec::new();
    if let Some(p) = join_opt(&k.local, "CrashDumps") {
        items.extend(contents_item("Crash dumps de programas", vec![p], 0, None, true));
    }
    let wer: Vec<PathBuf> = [&k.local, &k.programdata].into_iter().flatten()
        .flat_map(|b| [b.join(r"Microsoft\Windows\WER\ReportArchive"), b.join(r"Microsoft\Windows\WER\ReportQueue")])
        .collect();
    items.extend(contents_item("Relatórios de erro do Windows", wer, 0, None, true));
    if let Some(w) = &k.windir {
        items.extend(contents_item("Minidumps de tela azul", vec![w.join("Minidump")], 0, None, true));
        let md = w.join("MEMORY.DMP");
        if let Ok(m) = fs::metadata(&md) {
            items.push(item("MEMORY.DMP", &md, m.len(), 1, Some("Despejo de memória de um travamento antigo.".into()), true, Action::Paths(vec![md.clone()])));
        }
    }
    CleanGroup::new("crash", "Relatórios de falha", "Arquivos gerados quando algo travou. Só servem para diagnóstico.", "alert", items)
}

fn dev_group(k: &Known) -> Option<CleanGroup> {
    let mut items = Vec::new();
    let sel = [
        ("Cache do npm", join_opt(&k.local, "npm-cache"), true, "Pacotes baixados; o npm baixa de novo se precisar."),
        ("Cache do pip", join_opt(&k.local, r"pip\cache"), true, "Pacotes Python baixados."),
        ("Cache do Yarn", join_opt(&k.local, r"Yarn\Cache"), true, "Pacotes baixados."),
        ("Cache do Go", join_opt(&k.local, "go-build"), true, "Compilações intermediárias do Go."),
        ("Cache do NuGet", join_opt(&k.local, r"NuGet\v3-cache"), true, "Pacotes .NET baixados."),
        ("Cache do Cargo (.crate)", join_opt(&k.home, r".cargo\registry\cache"), true, "Pacotes Rust compactados; o Cargo baixa de novo se precisar."),
        ("Caches do Gradle", join_opt(&k.home, r".gradle\caches"), false, "Grande, mas os seus mods vão baixar todas as dependências de novo no próximo build."),
        ("Repositório Maven (.m2)", join_opt(&k.home, r".m2\repository"), false, "Dependências Java; baixadas de novo no próximo build."),
        ("Pacotes NuGet", join_opt(&k.home, r".nuget\packages"), false, "Restaurados no próximo build .NET."),
    ];
    for (name, p, s, note) in sel {
        if let Some(p) = p {
            items.extend(contents_item(name, vec![p], 0, Some(note.into()), s));
        }
    }
    CleanGroup::new("dev", "Caches de programação", "Pacotes baixados por gerenciadores (npm, pip, Cargo, Gradle...). Os desmarcados custam um download grande depois.", "code", items)
}

fn installers_group(k: &Known) -> Option<CleanGroup> {
    let dl = k.downloads.as_ref()?;
    let limit = now().saturating_sub(30 * DAY);
    let files: Vec<_> = list(dl).into_iter().filter(|e| !e.is_dir && matches!(ext_of(&e.lname), "exe" | "msi") && (e.mtime as u64) < limit).collect();
    if files.is_empty() {
        return None;
    }
    let size = files.iter().map(|f| f.size).sum();
    let paths: Vec<PathBuf> = files.iter().map(|f| f.path.clone()).collect();
    let names: Vec<String> = files.iter().take(4).map(|f| f.name.clone()).collect();
    CleanGroup::new("installers", "Instaladores antigos", "Instaladores (.exe/.msi) que estão na pasta Downloads há mais de 30 dias.", "download", vec![item(
        "Instaladores em Downloads", dl, size, files.len() as u64,
        Some(format!("{}{}", names.join(", "), if files.len() > 4 { "…" } else { "" })), false, Action::Paths(paths),
    )])
}

fn recycle_group() -> Option<CleanGroup> {
    let (size, count) = recycle_bin_info();
    if size == 0 {
        return None;
    }
    CleanGroup::new("recycle", "Lixeira", "Itens que você já apagou. Enquanto estiverem na Lixeira, continuam ocupando espaço.", "trash", vec![CleanItem {
        id: new_id(), label: "Esvaziar a Lixeira".into(), path: "Lixeira (todos os discos)".into(), size, count,
        note: Some("Não dá pra recuperar depois.".into()), selected: false, action: Some(Action::EmptyRecycleBin),
    }])
}

#[cfg(windows)]
pub fn recycle_bin_info() -> (u64, u64) {
    use windows_sys::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let mut info = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, i64Size: 0, i64NumItems: 0 };
    let hr = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
    if hr < 0 { (0, 0) } else { (info.i64Size.max(0) as u64, info.i64NumItems.max(0) as u64) }
}
#[cfg(not(windows))]
pub fn recycle_bin_info() -> (u64, u64) { (0, 0) }

#[cfg(windows)]
fn empty_recycle_bin() -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::SHEmptyRecycleBinW;
    let hr = unsafe { SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), 0x1 | 0x2 | 0x4) };
    if hr < 0 { Err(format!("erro 0x{:08X}", hr as u32)) } else { Ok(()) }
}
#[cfg(not(windows))]
fn empty_recycle_bin() -> Result<(), String> { Ok(()) }

// ---------------------------------------------------------------------------
// Minecraft
// ---------------------------------------------------------------------------

/// Pastas onde launchers de Minecraft guardam instâncias.
pub fn minecraft_roots(k: &Known) -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    let mut add = |label: &str, p: Option<PathBuf>| {
        if let Some(p) = p {
            v.push((label.to_string(), p));
        }
    };
    add("CurseForge", join_opt(&k.home, r"curseforge\minecraft\Instances"));
    add("Minecraft", join_opt(&k.appdata, ".minecraft"));
    add("Prism Launcher", join_opt(&k.appdata, r"PrismLauncher\instances"));
    add("MultiMC", join_opt(&k.appdata, r"MultiMC\instances"));
    add("FTB App", join_opt(&k.local, r".ftba\instances"));
    add("FTB App", join_opt(&k.home, r".ftba\instances"));
    add("FTB", join_opt(&k.home, ".ftb"));
    add("Modrinth", join_opt(&k.appdata, r"ModrinthApp\profiles"));
    add("Modrinth", join_opt(&k.appdata, r"com.modrinth.theseus\profiles"));
    add("GDLauncher", join_opt(&k.appdata, r"gdlauncher_next\instances"));
    add("ATLauncher", join_opt(&k.appdata, r"ATLauncher\instances"));
    add("Technic", join_opt(&k.appdata, r".technic\modpacks"));
    v
}

const MC_SKIP: &[&str] = &["saves", "mods", "libraries", "assets", "versions", "resourcepacks", "shaderpacks", "config", "kubejs", "logs", "crash-reports", "screenshots", "defaultconfigs", "scripts", "journeymap", ".git", "natives"];

fn find_backup_dirs(root: &Path, depth: u8, out: &mut Vec<PathBuf>) {
    for e in list(root) {
        if !e.is_dir {
            continue;
        }
        if BACKUP_NAMES.contains(&e.lname.as_str()) {
            out.push(e.path);
            continue;
        }
        if depth > 0 && !MC_SKIP.contains(&e.lname.as_str()) {
            find_backup_dirs(&e.path, depth - 1, out);
        }
    }
}

fn is_archive(lname: &str) -> bool {
    matches!(ext_of(lname), "zip" | "7z" | "rar" | "tar" | "gz" | "tgz" | "zst" | "xz")
}

fn backup_key(name: &str) -> String {
    let mut s = name.to_lowercase();
    for ext in [".tar.gz", ".tar.zst", ".zip", ".7z", ".rar", ".tar", ".tgz", ".zst", ".gz", ".xz"] {
        if let Some(x) = s.strip_suffix(ext) {
            s = x.to_string();
            break;
        }
    }
    for w in ["backup", "partial", "full", "differential", "diff", "incremental", "manual", "auto"] {
        s = s.replace(w, "");
    }
    let k: String = s.chars().filter(|c| c.is_alphabetic()).collect();
    if k.is_empty() { "_".into() } else { k }
}

fn is_partial(name: &str) -> bool {
    let l = name.to_lowercase();
    l.contains("partial") || l.contains("diff") || l.contains("incremental")
}

pub struct BackupPlan {
    pub delete: Vec<PathBuf>,
    pub size: u64,
    pub kept: Vec<(String, u64)>,
    pub total: usize,
}

/// Decide quais backups apagar: por mundo, mantém só o mais recente
/// (e, se o mais recente for parcial/diferencial, mantém também o último completo).
pub fn plan_backups(dir: &Path) -> BackupPlan {
    let mut groups: HashMap<String, Vec<(PathBuf, String, u64, u32)>> = HashMap::new();
    let mut add_entries = |prefix: &str, base: &Path| {
        for e in list(base) {
            if e.is_dir {
                // backup em forma de pasta (cópia do mundo)
                if base == dir && fs::metadata(e.path.join("level.dat")).is_ok() {
                    let size = measure(&e.path).size;
                    groups.entry(format!("{prefix}{}", backup_key(&e.name))).or_default().push((e.path, e.name, size, e.mtime));
                }
            } else if is_archive(&e.lname) {
                groups.entry(format!("{prefix}{}", backup_key(&e.name))).or_default().push((e.path, e.name, e.size, e.mtime));
            }
        }
    };
    add_entries("", dir);
    // backups por mundo em subpastas (Advanced Backups, Textile...)
    for e in list(dir) {
        if e.is_dir && fs::metadata(e.path.join("level.dat")).is_err() {
            add_entries(&format!("{}/", e.lname), &e.path);
        }
    }
    let mut plan = BackupPlan { delete: Vec::new(), size: 0, kept: Vec::new(), total: 0 };
    for (_, mut v) in groups {
        plan.total += v.len();
        v.sort_by(|a, b| b.3.cmp(&a.3)); // mais novo primeiro
        let mut keep = 1;
        if is_partial(&v[0].1) {
            // mantém tudo até (e incluindo) o último completo
            keep = v.iter().position(|x| !is_partial(&x.1)).map(|i| i + 1).unwrap_or(v.len());
        }
        for (i, (p, name, size, mt)) in v.into_iter().enumerate() {
            if i < keep {
                plan.kept.push((name, mt as u64));
            } else {
                plan.size += size;
                plan.delete.push(p);
            }
        }
    }
    plan
}

fn instance_name(backup_dir: &Path) -> String {
    let mut p = backup_dir.parent();
    while let Some(x) = p {
        let n = x.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let l = n.to_lowercase();
        if l != ".minecraft" && l != "minecraft" && l != "instances" && l != "world" {
            return n;
        }
        p = x.parent();
    }
    "Minecraft".into()
}

pub fn minecraft_backups(k: &Known, extra_dirs: &[PathBuf]) -> Option<CleanGroup> {
    let mut dirs = Vec::new();
    for (_, root) in minecraft_roots(k) {
        find_backup_dirs(&root, 3, &mut dirs);
    }
    dirs.extend(extra_dirs.iter().cloned());
    let mut seen = std::collections::HashSet::new();
    dirs.retain(|d| seen.insert(lc(d)));
    let items: Vec<CleanItem> = dirs
        .par_iter()
        .filter_map(|d| {
            let plan = plan_backups(d);
            if plan.delete.is_empty() {
                return None;
            }
            let mut kept = plan.kept.clone();
            kept.sort_by(|a, b| b.1.cmp(&a.1));
            let note = format!(
                "Apaga {} de {} backups. Mantém: {} ({})",
                plan.delete.len(), plan.total, kept[0].0, fmt_date(kept[0].1)
            );
            Some(item(format!("{} — backups", instance_name(d)), d, plan.size, plan.delete.len() as u64, Some(note), true, Action::Paths(plan.delete)))
        })
        .collect();
    CleanGroup::new("mc-backups", "Backups antigos do Minecraft", "Para cada mundo, mantém só o backup mais recente e apaga os anteriores.", "cube", items)
}

pub fn minecraft_logs(k: &Known) -> Option<CleanGroup> {
    let limit = now().saturating_sub(7 * DAY);
    let mut instances: Vec<(String, PathBuf)> = Vec::new();
    for (label, root) in minecraft_roots(k) {
        if lc(&root).ends_with(".minecraft") {
            instances.push((label, root));
        } else {
            for e in list(&root) {
                if e.is_dir {
                    let mc = e.path.join(".minecraft");
                    instances.push((e.name.clone(), if mc.is_dir() { mc } else { e.path }));
                }
            }
        }
    }
    let items: Vec<CleanItem> = instances
        .into_iter()
        .filter_map(|(name, inst)| {
            let mut files = Vec::new();
            let mut size = 0;
            for sub in ["logs", "crash-reports", "debug"] {
                for e in list(&inst.join(sub)) {
                    if !e.is_dir && (e.mtime as u64) < limit && e.lname != "latest.log" && e.lname != "debug.log" {
                        size += e.size;
                        files.push(e.path);
                    }
                }
            }
            if files.is_empty() {
                return None;
            }
            Some(item(name, &inst, size, files.len() as u64, Some("Logs e crash-reports com mais de 7 dias.".into()), true, Action::Paths(files)))
        })
        .collect();
    CleanGroup::new("mc-logs", "Logs do Minecraft", "Registros antigos de sessões e de crashes.", "cube", items)
}

// ---------------------------------------------------------------------------
// Análise e execução
// ---------------------------------------------------------------------------

pub fn analyze_junk(extra_backup_dirs: &[PathBuf]) -> Vec<CleanGroup> {
    let k = Known::get();
    let tasks: Vec<Box<dyn Fn() -> Option<CleanGroup> + Send + Sync>> = vec![
        Box::new(|| temp_group(&Known::get())),
        Box::new(|| browser_group(&Known::get())),
        Box::new(|| apps_group(&Known::get())),
        Box::new(|| graphics_group(&Known::get())),
        Box::new(|| crash_group(&Known::get())),
        Box::new(|| dev_group(&Known::get())),
        Box::new(|| installers_group(&Known::get())),
        Box::new(|| minecraft_logs(&Known::get())),
        Box::new(recycle_group),
    ];
    let _ = &k;
    let mut groups: Vec<CleanGroup> = tasks.par_iter().filter_map(|t| t()).collect();
    if let Some(g) = minecraft_backups(&k, extra_backup_dirs) {
        groups.push(g);
    }
    let order = ["mc-backups", "temp", "browsers", "apps", "shaders", "crash", "mc-logs", "dev", "installers", "recycle"];
    groups.sort_by_key(|g| order.iter().position(|o| *o == g.id).unwrap_or(99));
    groups
}

#[derive(Serialize, Default)]
pub struct CleanOutcome {
    pub freed: u64,
    pub removed: u64,
    pub skipped: u64,
    pub errors: Vec<String>,
}

fn remove_one(p: &Path, to_trash: bool, out: &mut CleanOutcome) {
    let before = size_of(p);
    let is_dir = p.is_dir();
    let res = if to_trash {
        trash::delete(p).map_err(|e| e.to_string())
    } else if is_dir {
        fs::remove_dir_all(p).map_err(|e| e.to_string())
    } else {
        fs::remove_file(p).map_err(|e| e.to_string())
    };
    match res {
        Ok(()) => {
            out.freed += before;
            out.removed += 1;
        }
        Err(e) => {
            // pasta pode ter sido apagada pela metade
            let after = if p.exists() { size_of(p) } else { 0 };
            out.freed += before.saturating_sub(after);
            out.skipped += 1;
            if out.errors.len() < 5 {
                out.errors.push(format!("{}: {}", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), e));
            }
        }
    }
}

pub fn run(actions: Vec<(Action, u64)>, to_trash: bool) -> CleanOutcome {
    let mut out = CleanOutcome::default();
    for (a, _) in actions {
        match a {
            Action::Paths(ps) => {
                for p in ps {
                    if p.exists() {
                        remove_one(&p, to_trash, &mut out);
                    }
                }
            }
            Action::Contents { dirs, min_age } => {
                let limit = now().saturating_sub(min_age);
                for d in dirs {
                    for e in list(&d) {
                        let old = min_age == 0 || if e.is_dir { (measure(&e.path).mtime as u64) < limit } else { (e.mtime as u64) < limit };
                        if old {
                            remove_one(&e.path, to_trash, &mut out);
                        }
                    }
                }
            }
            Action::EmptyRecycleBin => {
                let (size, n) = recycle_bin_info();
                match empty_recycle_bin() {
                    Ok(()) => {
                        out.freed += size;
                        out.removed += n;
                    }
                    Err(e) => out.errors.push(format!("Lixeira: {e}")),
                }
            }
        }
    }
    out
}
