//! Jogos: encontra o que está instalado (Steam, Epic, GOG, Xbox, EA, Ubisoft,
//! Minecraft e jogos "soltos"), estima quando foi jogado pela última vez e
//! aponta versões não oficiais (crack/repack), que não têm desinstalador da loja.

use crate::cleaner::{self, Action, CleanGroup, CleanItem};
use crate::scanner::DirNode;
use crate::util::*;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone, Default)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub launcher: String,
    pub appid: Option<String>,
    pub engine: Option<String>,
    pub last_played: u64,
    pub last_played_source: String,
    pub playtime_min: Option<u64>,
    pub installed_at: u64,
    pub unofficial: bool,
    pub markers: Vec<String>,
    /// steam | uninstaller | epic | xbox | launcher | folder
    pub uninstall_kind: String,
    pub uninstall_label: String,
    pub warnings: Vec<String>,
    pub saves: Vec<String>,
    pub stale: bool,
    pub stale_reason: Option<String>,
    #[serde(skip)]
    pub uninstall_target: String,
}

#[derive(Serialize)]
pub struct GamesReport {
    pub games: Vec<Game>,
    pub groups: Vec<CleanGroup>,
    pub access_reliable: bool,
    pub used_scan: bool,
}

// ---------------------------------------------------------------------------
// Indícios de versão não oficial
// ---------------------------------------------------------------------------

const PIRACY_FILES: &[(&str, &str)] = &[
    ("steam_emu.ini", "emulador da Steam (steam_emu.ini)"),
    ("steam_interfaces.txt", "Goldberg (steam_interfaces.txt)"),
    ("steamclient_loader.exe", "Goldberg (steamclient_loader)"),
    ("coldclientloader.ini", "ColdClientLoader"),
    ("smartsteamemu.ini", "SmartSteamEmu"),
    ("codex.ini", "CODEX"),
    ("codex64.dll", "CODEX"),
    ("cpy.ini", "CPY"),
    ("3dmgame.ini", "3DM"),
    ("3dmgame.dll", "3DM"),
    ("ali213.ini", "ALI213"),
    ("onlinefix.ini", "OnlineFix"),
    ("onlinefix64.dll", "OnlineFix"),
    ("skidrow.ini", "SKIDROW"),
    ("rld.ini", "RELOADED"),
    ("rld.dll", "RELOADED"),
    ("cream_api.ini", "CreamAPI (desbloqueio de DLC)"),
    ("lumaemu.ini", "LumaEmu"),
    ("dllinjector.ini", "GreenLuma"),
    ("steam_api64.cdx", "CODEX"),
    ("steam_api.cdx", "CODEX"),
    ("steam_api64.rne", "RUNE"),
    ("steam_api.rne", "RUNE"),
    ("empress.ini", "EMPRESS"),
    ("flt.ini", "FLT"),
    ("plaza.ini", "PLAZA"),
    ("uplay_r1_loader64.ini", "emulador da Ubisoft"),
    ("ds.ini", "emulador (ds.ini)"),
    ("verify bin files before installation.bat", "repack FitGirl"),
];
const PIRACY_DIRS: &[(&str, &str)] = &[
    ("steam_settings", "Goldberg (steam_settings)"),
    ("smartsteamemu", "SmartSteamEmu"),
    ("crack", "pasta 'crack'"),
    ("_crack", "pasta 'crack'"),
    ("empress", "EMPRESS"),
];
const PIRACY_WORDS: &[(&str, &str)] = &[
    ("fitgirl", "repack FitGirl"),
    ("dodi", "repack DODI"),
    ("elamigos", "repack ElAmigos"),
    ("igg-games", "IGG Games"),
    ("steamunlocked", "SteamUnlocked"),
    ("steamrip", "SteamRIP"),
    ("skidrowreloaded", "Skidrow Reloaded"),
    ("kaos", "repack KaOs"),
    ("gog-games", "GOG-Games"),
    ("online-fix", "OnlineFix"),
];

/// Procura arquivos típicos de crack/emulador até `depth` níveis.
pub fn piracy_markers(root: &Path, depth: u8) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut q: VecDeque<(PathBuf, u8)> = VecDeque::new();
    q.push_back((root.to_path_buf(), 0));
    let mut seen = 0;
    while let Some((d, lvl)) = q.pop_front() {
        for e in list(&d) {
            seen += 1;
            if seen > 25_000 {
                break;
            }
            let hit = if e.is_dir {
                PIRACY_DIRS.iter().find(|(n, _)| *n == e.lname).map(|x| x.1)
            } else {
                PIRACY_FILES.iter().find(|(n, _)| *n == e.lname).map(|x| x.1).or_else(|| {
                    if e.lname.ends_with(".url") || e.lname.ends_with(".txt") || e.lname.ends_with(".exe") || e.lname.ends_with(".bat") {
                        PIRACY_WORDS.iter().find(|(w, _)| e.lname.contains(w)).map(|x| x.1)
                    } else {
                        None
                    }
                })
            };
            if let Some(h) = hit {
                if !found.iter().any(|f| f == h) {
                    found.push(h.to_string());
                }
            }
            // atalhos .url pequenos: olha o endereço
            if !e.is_dir && e.lname.ends_with(".url") && e.size < 4096 && lvl <= 1 {
                if let Ok(t) = fs::read_to_string(&e.path) {
                    let t = t.to_lowercase();
                    if let Some((_, label)) = PIRACY_WORDS.iter().find(|(w, _)| t.contains(w)) {
                        if !found.iter().any(|f| f == label) {
                            found.push(label.to_string());
                        }
                    }
                }
            }
            if e.is_dir && lvl < depth && !matches!(e.lname.as_str(), "_commonredist" | "redist" | "directx" | "content" | "data" | "movies") {
                q.push_back((e.path, lvl + 1));
            }
        }
        if seen > 25_000 {
            break;
        }
    }
    found
}

// ---------------------------------------------------------------------------
// Steam
// ---------------------------------------------------------------------------

fn steam_root() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Some(p) = reg::read_str(false, r"Software\Valve\Steam", "SteamPath") {
        c.push(PathBuf::from(p.replace('/', "\\")));
    }
    if let Some(p) = reg::read_str(true, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath") {
        c.push(PathBuf::from(p));
    }
    c.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    c.push(PathBuf::from(r"C:\Program Files\Steam"));
    c.into_iter().find(|p| p.join("steamapps").is_dir())
}

pub fn steam_libraries(root: &Path) -> Vec<PathBuf> {
    let mut libs = vec![root.to_path_buf()];
    if let Ok(t) = fs::read_to_string(root.join(r"steamapps\libraryfolders.vdf")) {
        let v = parse_vdf(&t);
        if let Some(lf) = v.get("libraryfolders") {
            for (_, e) in lf.entries() {
                let p = e.s("path").map(|s| s.to_string()).or_else(|| e.str().map(|s| s.to_string()));
                if let Some(p) = p {
                    let p = PathBuf::from(p);
                    if p.join("steamapps").is_dir() && !libs.iter().any(|l| lc(l) == lc(&p)) {
                        libs.push(p);
                    }
                }
            }
        }
    }
    libs
}

/// appid -> (último jogo, minutos jogados), de todos os usuários da Steam no PC.
fn steam_playtimes(root: &Path) -> HashMap<String, (u64, u64)> {
    let mut out: HashMap<String, (u64, u64)> = HashMap::new();
    for user in list(&root.join("userdata")) {
        let Ok(t) = fs::read_to_string(user.path.join(r"config\localconfig.vdf")) else { continue };
        let v = parse_vdf(&t);
        let apps = v
            .path(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"])
            .or_else(|| v.path(&["UserLocalConfigStore", "Software", "Valve", "Steam", "Apps"]));
        if let Some(apps) = apps {
            for (id, a) in apps.entries() {
                let lp: u64 = a.s("LastPlayed").and_then(|s| s.parse().ok()).unwrap_or(0);
                let pt: u64 = a.s("Playtime").and_then(|s| s.parse().ok()).unwrap_or(0);
                let e = out.entry(id.clone()).or_default();
                e.0 = e.0.max(lp);
                e.1 = e.1.max(pt);
            }
        }
    }
    out
}

const STEAM_SKIP: &[&str] = &["228980", "1070560", "1391110", "1628350", "1493710", "250820"];

fn steam_games(root: &Path, libs: &[PathBuf]) -> Vec<Game> {
    let times = steam_playtimes(root);
    let mut out = Vec::new();
    for lib in libs {
        let sa = lib.join("steamapps");
        for e in list(&sa) {
            if !(e.lname.starts_with("appmanifest_") && e.lname.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = fs::read_to_string(&e.path) else { continue };
            let v = parse_vdf(&t);
            let Some(st) = v.get("AppState") else { continue };
            let appid = st.s("appid").unwrap_or("").to_string();
            if STEAM_SKIP.contains(&appid.as_str()) {
                continue;
            }
            let name = st.s("name").unwrap_or("?").to_string();
            let dir = sa.join("common").join(st.s("installdir").unwrap_or(""));
            if !dir.is_dir() {
                continue;
            }
            let size: u64 = st.s("SizeOnDisk").and_then(|s| s.parse().ok()).unwrap_or(0);
            let (lp, pt) = times.get(&appid).copied().unwrap_or((0, 0));
            let lp = if lp > 0 { lp } else { st.s("LastPlayed").and_then(|s| s.parse().ok()).unwrap_or(0) };
            out.push(Game {
                name,
                path: dir.to_string_lossy().into_owned(),
                size,
                launcher: "Steam".into(),
                last_played: lp,
                last_played_source: if lp > 0 { "Steam".into() } else { String::new() },
                playtime_min: if pt > 0 { Some(pt) } else { None },
                uninstall_kind: "steam".into(),
                uninstall_label: "Desinstalar pela Steam".into(),
                uninstall_target: format!("steam://uninstall/{appid}"),
                appid: Some(appid),
                ..Default::default()
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Epic, GOG, Xbox e registro
// ---------------------------------------------------------------------------

fn epic_games(k: &Known) -> Vec<Game> {
    let Some(dir) = join_opt(&k.programdata, r"Epic\EpicGamesLauncher\Data\Manifests") else { return Vec::new() };
    let mut out = Vec::new();
    for e in list(&dir) {
        if !e.lname.ends_with(".item") {
            continue;
        }
        let Ok(t) = fs::read_to_string(&e.path) else { continue };
        let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) else { continue };
        let loc = j["InstallLocation"].as_str().unwrap_or("");
        if loc.is_empty() || !Path::new(loc).is_dir() {
            continue;
        }
        out.push(Game {
            name: j["DisplayName"].as_str().unwrap_or("?").to_string(),
            path: loc.replace('/', "\\"),
            size: j["InstallSize"].as_u64().unwrap_or(0),
            launcher: "Epic Games".into(),
            uninstall_kind: "epic".into(),
            uninstall_label: "Desinstalar pela Epic".into(),
            uninstall_target: "com.epicgames.launcher://store".into(),
            ..Default::default()
        });
    }
    out
}

#[cfg(windows)]
fn gog_games() -> Vec<Game> {
    let mut out = Vec::new();
    for (_, key) in reg::subkeys(true, r"SOFTWARE\WOW6432Node\GOG.com\Games") {
        let name: String = key.get_value("gameName").unwrap_or_default();
        let path: String = key.get_value("path").unwrap_or_default();
        if name.is_empty() || !Path::new(&path).is_dir() {
            continue;
        }
        out.push(Game { name, path, launcher: "GOG".into(), ..Default::default() });
    }
    out
}
#[cfg(not(windows))]
fn gog_games() -> Vec<Game> { Vec::new() }

fn xbox_games(drives: &[String]) -> Vec<Game> {
    let mut out = Vec::new();
    for d in drives {
        let x = Path::new(d).join("XboxGames");
        for e in list(&x) {
            if e.is_dir && e.lname != "gamesave" {
                out.push(Game {
                    name: e.name.clone(),
                    path: e.path.to_string_lossy().into_owned(),
                    launcher: "Xbox / Microsoft Store".into(),
                    uninstall_kind: "xbox".into(),
                    uninstall_label: "Desinstalar pelo Windows".into(),
                    uninstall_target: "ms-settings:appsfeatures".into(),
                    ..Default::default()
                });
            }
        }
    }
    out
}

const PUBLISHERS: &[(&str, &str)] = &[
    ("electronic arts", "EA"), ("ubisoft", "Ubisoft"), ("riot games", "Riot"), ("blizzard", "Battle.net"),
    ("rockstar games", "Rockstar"), ("bethesda", "Bethesda"), ("cd projekt", "GOG"), ("hoyoverse", "HoYoverse"),
    ("mihoyo", "HoYoverse"), ("cognosphere", "HoYoverse"), ("wargaming", "Wargaming"), ("gaijin", "Gaijin"),
    ("square enix", "Square Enix"), ("bandai namco", "Bandai Namco"), ("sega", "SEGA"), ("2k", "2K"),
    ("activision", "Battle.net"), ("mojang", "Mojang"), ("grinding gear", "GGG"), ("epic games", "Epic Games"),
];

fn registry_games(entries: &[UninstallEntry]) -> Vec<Game> {
    let mut out = Vec::new();
    for e in entries {
        let p = e.publisher.to_lowercase();
        let Some((_, label)) = PUBLISHERS.iter().find(|(k, _)| p.contains(k)) else { continue };
        if e.location.is_empty() || !Path::new(&e.location).is_dir() {
            continue;
        }
        let n = e.name.to_lowercase();
        if n.contains("launcher") || n.contains("app") && !n.contains("apex") || n.contains("redistributable") || n.contains("anti-cheat") || n.contains("vanguard") || n.contains("connect") {
            continue;
        }
        if e.size_kb > 0 && e.size_kb < 300 * 1024 {
            continue;
        }
        out.push(Game {
            name: e.name.clone(),
            path: e.location.clone(),
            launcher: label.to_string(),
            uninstall_kind: if e.uninstall.is_empty() { "folder".into() } else { "uninstaller".into() },
            uninstall_label: "Desinstalar".into(),
            uninstall_target: e.uninstall.clone(),
            ..Default::default()
        });
    }
    out
}

// ---------------------------------------------------------------------------
// Minecraft (instâncias de launchers)
// ---------------------------------------------------------------------------

fn minecraft_games(k: &Known) -> Vec<Game> {
    let mut out = Vec::new();
    for (label, root) in cleaner::minecraft_roots(k) {
        if lc(&root).ends_with(".minecraft") || lc(&root).ends_with(".ftb") {
            continue;
        }
        for e in list(&root) {
            if !e.is_dir {
                continue;
            }
            let p = &e.path;
            let mc = if p.join(".minecraft").is_dir() { p.join(".minecraft") } else { p.clone() };
            if !mc.join("mods").is_dir() && !mc.join("saves").is_dir() && !p.join("minecraftinstance.json").exists() && !p.join("instance.cfg").exists() && !p.join("instance.json").exists() {
                continue;
            }
            let mut lp = 0u64;
            let mut src = String::new();
            if let Ok(t) = fs::read_to_string(p.join("minecraftinstance.json")) {
                if let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) {
                    lp = parse_iso(j["lastPlayed"].as_str().unwrap_or(""));
                }
                if lp > 0 { src = "CurseForge".into(); }
            }
            if lp == 0 {
                if let Ok(t) = fs::read_to_string(p.join("instance.cfg")) {
                    for line in t.lines() {
                        if let Some(v) = line.strip_prefix("lastLaunchTime=") {
                            lp = v.trim().parse::<u64>().unwrap_or(0) / 1000;
                        }
                    }
                    if lp > 0 { src = label.clone(); }
                }
            }
            if lp == 0 {
                if let Ok(t) = fs::read_to_string(p.join("instance.json")) {
                    if let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) {
                        lp = j["lastPlayed"].as_u64().map(|v| if v > 10_000_000_000 { v / 1000 } else { v }).unwrap_or(0);
                    }
                    if lp > 0 { src = label.clone(); }
                }
            }
            if lp == 0 {
                if let Ok(m) = fs::metadata(mc.join(r"logs\latest.log")) {
                    lp = crate::scanner::secs(m.modified()) as u64;
                    src = "log do jogo".into();
                }
            }
            let worlds = list(&mc.join("saves")).into_iter().filter(|w| w.is_dir).count();
            let mut warnings = vec![format!("Remova pelo {label} se possível — ele limpa a lista de instâncias.")];
            if worlds > 0 {
                warnings.push(format!("Tem {worlds} mundo(s) em saves/ que serão apagados junto. Faça backup se quiser guardar."));
            }
            out.push(Game {
                name: e.name.clone(),
                path: p.to_string_lossy().into_owned(),
                launcher: format!("Minecraft · {label}"),
                engine: Some("Minecraft".into()),
                last_played: lp,
                last_played_source: src,
                uninstall_kind: "folder".into(),
                uninstall_label: "Apagar instância".into(),
                warnings,
                saves: if worlds > 0 { vec![mc.join("saves").to_string_lossy().into_owned()] } else { Vec::new() },
                ..Default::default()
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Jogos "soltos" (sem launcher), detectados pelos arquivos da engine
// ---------------------------------------------------------------------------

fn engine_of(dir: &Path) -> Option<&'static str> {
    let ents = list(dir);
    let names: HashSet<&str> = ents.iter().map(|e| e.lname.as_str()).collect();
    let exes: Vec<&str> = ents.iter().filter(|e| !e.is_dir && e.lname.ends_with(".exe")).map(|e| e.lname.as_str()).collect();
    if names.contains("unityplayer.dll") || ents.iter().any(|e| e.is_dir && e.lname.ends_with("_data") && exes.contains(&format!("{}.exe", e.lname.trim_end_matches("_data")).as_str())) {
        return Some("Unity");
    }
    if names.contains("engine") && ents.iter().any(|e| e.is_dir && e.path.join(r"Binaries\Win64").is_dir() && e.lname != "engine") {
        return Some("Unreal Engine");
    }
    if names.contains("data.win") && !exes.is_empty() {
        return Some("GameMaker");
    }
    if names.contains("renpy") && names.contains("lib") {
        return Some("Ren'Py");
    }
    if ents.iter().any(|e| e.lname.ends_with(".rgss3a") || e.lname.ends_with(".rgssad") || e.lname.ends_with(".rgss2a")) || (names.contains("www") && names.contains("nw.dll")) {
        return Some("RPG Maker");
    }
    if !exes.is_empty() && ents.iter().any(|e| e.lname.ends_with(".pck")) {
        return Some("Godot");
    }
    if !exes.is_empty() && ents.iter().any(|e| e.lname.ends_with(".bsa") || e.lname.ends_with(".ba2")) {
        return Some("Creation Engine");
    }
    if names.contains("bin") && ents.iter().any(|e| e.is_dir && dir.join(&e.name).join("pak01_dir.vpk").exists()) {
        return Some("Source");
    }
    let steam_api = |d: &Path| list(d).iter().any(|e| e.lname == "steam_api64.dll" || e.lname == "steam_api.dll");
    if !exes.is_empty() && steam_api(dir) {
        return Some("Steam API");
    }
    for sub in ["bin", r"bin\x64", r"bin\win64", "x64", "game", r"binaries\win64"] {
        let d = dir.join(sub);
        if d.is_dir() && steam_api(&d) {
            return Some("Steam API");
        }
    }
    None
}

const CONTAINERS: &[&str] = &[
    "games", "jogos", "jogos pc", "common", "program files", "program files (x86)", "downloads", "desktop",
    "steamlibrary", "steamapps", "epic games", "gog games", "xboxgames", "área de trabalho",
];

fn is_container(p: &Path) -> bool {
    p.parent().is_none() || p.file_name().map(|n| CONTAINERS.contains(&n.to_string_lossy().to_lowercase().as_str())).unwrap_or(true)
}

/// Sobe de ".../Elden Ring/Game" para ".../Elden Ring" quando faz sentido.
fn climb_root(mut p: PathBuf) -> PathBuf {
    for _ in 0..2 {
        let Some(parent) = p.parent().map(|x| x.to_path_buf()) else { break };
        if is_container(&parent) {
            break;
        }
        let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        let generic = matches!(n.as_str(), "game" | "bin" | "binaries" | "win64" | "x64" | "x86" | "windows" | "client" | "retail" | "_retail_" | "live");
        let siblings = list(&parent).len();
        if generic || siblings <= 6 {
            p = parent;
        } else {
            break;
        }
    }
    p
}

fn loose_games(roots: &[DirNode], drives: &[String], k: &Known, known_paths: &HashSet<String>) -> Vec<Game> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let skip_prefixes: Vec<String> = [&k.windir, &k.programdata, &k.appdata, &k.local, &k.locallow, &k.temp]
        .into_iter().flatten().map(|p| lc(p)).collect();
    let skip = |p: &Path| {
        let s = lc(p);
        skip_prefixes.iter().any(|x| s == *x || s.starts_with(&(x.clone() + "\\")))
            || s.contains("\\$recycle.bin") || s.contains("\\node_modules") || s.contains("\\.git") || s.contains("\\windowsapps")
            || s.contains("\\curseforge\\minecraft") || s.contains("\\steamapps\\")
    };

    if !roots.is_empty() {
        // Usa a árvore da varredura: pastas >= 300 MB.
        fn walk(n: &DirNode, p: &Path, depth: u32, out: &mut Vec<PathBuf>) {
            if n.size < 300 * 1024 * 1024 || depth > 7 {
                return;
            }
            if depth > 0 {
                out.push(p.to_path_buf());
            }
            for c in &n.children {
                walk(c, &p.join(&*c.name), depth + 1, out);
            }
        }
        for r in roots {
            walk(r, Path::new(&*r.name), 0, &mut candidates);
        }
    } else {
        // Sem varredura: olha os lugares de costume.
        let mut bases: Vec<PathBuf> = Vec::new();
        for d in drives {
            let d = PathBuf::from(d);
            bases.push(d.clone());
            for s in ["Games", "Jogos", "Program Files", "Program Files (x86)"] {
                bases.push(d.join(s));
            }
        }
        if let Some(h) = &k.home {
            bases.push(h.join("Games"));
            bases.push(h.join("Desktop"));
        }
        if let Some(d) = &k.downloads {
            bases.push(d.clone());
        }
        for b in bases {
            for e in list(&b) {
                if e.is_dir {
                    candidates.push(e.path.clone());
                    for e2 in list(&e.path) {
                        if e2.is_dir {
                            candidates.push(e2.path);
                        }
                    }
                }
            }
        }
    }
    candidates.retain(|c| !skip(c) && !known_paths.iter().any(|k| { let s = lc(c); s == *k || s.starts_with(&(k.clone() + "\\")) }));

    let found: Vec<(PathBuf, &'static str)> = candidates.par_iter().filter_map(|c| engine_of(c).map(|e| (climb_root(c.clone()), e))).collect();
    // tira duplicados e jogos dentro de outros
    let mut roots_found: Vec<(PathBuf, &'static str)> = Vec::new();
    let mut sorted = found;
    sorted.sort_by_key(|(p, _)| lc(p).len());
    for (p, e) in sorted {
        let s = lc(&p);
        if is_container(&p) || roots_found.iter().any(|(q, _)| { let t = lc(q); s == t || s.starts_with(&(t + "\\")) }) {
            continue;
        }
        roots_found.push((p, e));
    }
    roots_found
        .into_iter()
        .map(|(p, engine)| Game {
            name: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            path: p.to_string_lossy().into_owned(),
            launcher: "Sem launcher".into(),
            engine: Some(engine.into()),
            uninstall_kind: "folder".into(),
            uninstall_label: "Apagar pasta do jogo".into(),
            ..Default::default()
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Enriquecimento: tamanho, último uso, crack, saves, avisos
// ---------------------------------------------------------------------------

fn save_roots(k: &Known) -> Vec<(PathBuf, &'static str)> {
    let mut v = Vec::new();
    let mut add = |b: &Option<PathBuf>, rel: &str, label: &'static str| {
        if let Some(p) = join_opt(b, rel) {
            v.push((p, label));
        }
    };
    add(&k.appdata, "Goldberg SteamEmu Saves", "Goldberg");
    add(&k.appdata, "GSE Saves", "Goldberg");
    add(&k.public, r"Documents\Steam\CODEX", "CODEX");
    add(&k.public, r"Documents\Steam\RUNE", "RUNE");
    add(&k.public, r"Documents\OnlineFix", "OnlineFix");
    add(&k.appdata, r"Steam\CODEX", "CODEX");
    add(&k.appdata, "EMPRESS", "EMPRESS");
    add(&k.local, "SKIDROW", "SKIDROW");
    add(&k.appdata, "SmartSteamEmu", "SmartSteamEmu");
    add(&k.programdata, "Steam", "emulador");
    v
}

fn find_saves(g: &Game, k: &Known, emu_roots: &[(PathBuf, &str)], save_dirs: &[(String, PathBuf)]) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(id) = &g.appid {
        for (r, label) in emu_roots {
            let p = r.join(id);
            if p.is_dir() {
                out.push(format!("{} ({label})", p.to_string_lossy()));
            }
        }
    }
    let gn = norm_name(&g.name);
    if gn.len() >= 4 {
        for (n, p) in save_dirs {
            if n.len() >= 4 && (*n == gn || n.len() >= 6 && gn.contains(n.as_str()) || gn.len() >= 6 && n.contains(gn.as_str())) {
                let s = p.to_string_lossy().into_owned();
                if !out.contains(&s) && !lc(p).starts_with(&g.path.to_lowercase()) {
                    out.push(s);
                }
            }
            if out.len() >= 4 {
                break;
            }
        }
    }
    let _ = k;
    out
}

fn save_dirs(k: &Known) -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Some(d) = &k.documents {
        bases.push(d.join("My Games"));
        bases.push(d.clone());
    }
    if let Some(h) = &k.home {
        bases.push(h.join("Saved Games"));
    }
    for b in [&k.appdata, &k.local].into_iter().flatten() {
        bases.push(b.clone());
    }
    if let Some(ll) = &k.locallow {
        for e in list(ll) {
            if e.is_dir {
                bases.push(e.path);
            }
        }
    }
    for b in bases {
        for e in list(&b) {
            if e.is_dir {
                v.push((norm_name(&e.name), e.path));
            }
        }
    }
    v
}

/// Estima o último uso olhando .exe (acesso) e arquivos de config/log/save.
fn estimate_last_played(root: &Path, access_ok: bool) -> (u64, &'static str) {
    let mut best = 0u64;
    let mut src = "";
    let mut q: VecDeque<(PathBuf, u8)> = VecDeque::new();
    q.push_back((root.to_path_buf(), 0));
    let mut seen = 0;
    while let Some((d, lvl)) = q.pop_front() {
        for e in list(&d) {
            seen += 1;
            if seen > 6000 {
                break;
            }
            if e.is_dir {
                if lvl < 2 {
                    q.push_back((e.path, lvl + 1));
                }
                continue;
            }
            let ext = ext_of(&e.lname);
            if access_ok && ext == "exe" && (e.atime as u64) > best && e.atime > e.ctime {
                best = e.atime as u64;
                src = "último acesso ao .exe";
            }
            if matches!(ext, "log" | "ini" | "cfg" | "sav" | "save" | "json" | "xml") && (e.mtime as u64) > best && e.mtime > e.ctime + 60 {
                best = e.mtime as u64;
                src = "arquivos de config/log do jogo";
            }
        }
    }
    (best, src)
}

pub fn scan_games(roots: &[DirNode], drives: &[String], access_ok: bool) -> GamesReport {
    let k = Known::get();
    let uninstall = reg::uninstall_entries();
    let mut games: Vec<Game> = Vec::new();

    let steam = steam_root();
    let libs = steam.as_ref().map(|s| steam_libraries(s)).unwrap_or_default();
    if let Some(s) = &steam {
        games.extend(steam_games(s, &libs));
    }
    games.extend(epic_games(&k));
    games.extend(gog_games());
    games.extend(xbox_games(drives));
    games.extend(registry_games(&uninstall));
    games.extend(minecraft_games(&k));

    // dedupe por caminho
    let mut seen = HashSet::new();
    games.retain(|g| seen.insert(g.path.to_lowercase().trim_end_matches('\\').to_string()));
    let known: HashSet<String> = games.iter().map(|g| g.path.to_lowercase().trim_end_matches('\\').to_string()).collect();
    games.extend(loose_games(roots, drives, &k, &known));

    let emu = save_roots(&k);
    let sdirs = save_dirs(&k);

    games.par_iter_mut().for_each(|g| {
        let p = PathBuf::from(&g.path);
        // tamanho: árvore da varredura > manifesto > medir agora
        let from_tree = roots_find(roots, &p);
        if let Some((size, mt, at)) = from_tree {
            g.size = size;
            if g.last_played == 0 {
                let _ = (mt, at);
            }
        } else if g.size == 0 {
            g.size = measure(&p).size;
        }
        g.installed_at = fs::metadata(&p).map(|m| crate::scanner::secs(m.created()) as u64).unwrap_or(0);
        if g.appid.is_none() {
            let mut cands = vec![p.join("steam_appid.txt"), p.join("steam_settings").join("steam_appid.txt")];
            for e in list(&p) {
                if e.is_dir {
                    cands.push(e.path.join("steam_appid.txt"));
                    cands.push(e.path.join("steam_settings").join("steam_appid.txt"));
                }
            }
            for f in cands {
                if let Ok(t) = fs::read_to_string(&f) {
                    let id = t.trim().to_string();
                    if !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()) {
                        g.appid = Some(id);
                        break;
                    }
                }
            }
        }
        if g.engine.is_none() {
            g.engine = engine_of(&p).map(|s| s.to_string());
        }
        if g.last_played == 0 {
            let (t, src) = estimate_last_played(&p, access_ok);
            g.last_played = t;
            g.last_played_source = if t > 0 { format!("estimado ({src})") } else { String::new() };
        }

        // crack / repack
        g.markers = piracy_markers(&p, 3);
        g.unofficial = !g.markers.is_empty();

        // desinstalador
        if g.uninstall_kind == "folder" || g.uninstall_kind.is_empty() {
            let lp = g.path.to_lowercase();
            if let Some(u) = uninstall.iter().find(|u| !u.uninstall.is_empty() && !u.location.is_empty() && u.location.to_lowercase() == lp.trim_end_matches('\\')) {
                g.uninstall_kind = "uninstaller".into();
                g.uninstall_label = "Desinstalar".into();
                g.uninstall_target = u.uninstall.clone();
            } else if let Some(un) = list(&p).into_iter().find(|e| !e.is_dir && e.lname.starts_with("unins") && e.lname.ends_with(".exe")) {
                g.uninstall_kind = "uninstaller".into();
                g.uninstall_label = format!("Rodar {}", un.name);
                g.uninstall_target = format!("\"{}\"", un.path.to_string_lossy());
            }
        }
        if g.uninstall_kind.is_empty() {
            g.uninstall_kind = "folder".into();
            g.uninstall_label = "Apagar pasta do jogo".into();
        }

        g.saves.extend(find_saves(g, &k, &emu, &sdirs));
        g.saves.dedup();
    });

    // avisos que dependem do conjunto todo (vizinhos na mesma pasta-mãe)
    let parents: Vec<String> = games.iter().map(|g| Path::new(&g.path).parent().map(|p| lc(p)).unwrap_or_default()).collect();
    let now_ = now();
    for (i, g) in games.iter_mut().enumerate() {
        let p = PathBuf::from(&g.path);
        let siblings = parents.iter().filter(|x| **x == parents[i]).count() - 1;
        let parent_name = p.parent().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default();
        if g.unofficial {
            g.launcher = if g.launcher == "Sem launcher" || g.launcher == "Steam" && g.uninstall_kind != "steam" { "Não oficial".into() } else { g.launcher.clone() };
            g.warnings.insert(0, "Versão não oficial (crack/repack): não atualiza pela loja e não tem desinstalador oficial.".into());
        }
        if g.uninstall_kind == "folder" && !g.launcher.starts_with("Minecraft") {
            g.warnings.push(format!("Sem desinstalador: desinstalar = apagar a pasta inteira ({}).", human_bytes(g.size)));
            if siblings > 0 {
                g.warnings.push(format!("Fica em \"{}\" junto com outros {} jogo(s). Apague só a pasta deste jogo, nunca a pasta-mãe.", parent_name, siblings));
            } else if p.parent().map(|x| x.parent().is_none()).unwrap_or(false) {
                g.warnings.push("Está direto na raiz do disco: confira se a pasta não tem outras coisas suas dentro.".into());
            }
        }
        if g.uninstall_kind == "uninstaller" && g.unofficial {
            g.warnings.push("Tem o desinstalador do instalador (unins000.exe): prefira ele — remove o que instalou e limpa atalhos.".into());
        }
        if !g.saves.is_empty() && !g.launcher.starts_with("Minecraft") {
            g.warnings.push("Os saves ficam fora da pasta do jogo e NÃO são apagados junto (veja abaixo).".into());
        }
        // vale desinstalar?
        let days = if g.last_played > 0 { now_.saturating_sub(g.last_played) / DAY } else { 0 };
        if g.size >= 500 * 1024 * 1024 {
            if g.last_played > 0 && days >= 90 {
                g.stale = true;
                g.stale_reason = Some(format!("Não joga {} — libera {}.", human_age(g.last_played), human_bytes(g.size)));
            } else if g.last_played == 0 && g.installed_at > 0 && now_.saturating_sub(g.installed_at) > 180 * DAY {
                g.stale = true;
                g.stale_reason = Some(format!("Sem registro de uso; instalado {}.", human_age(g.installed_at)));
            }
        }
        g.id = format!("g{i}");
    }
    games.sort_by(|a, b| b.size.cmp(&a.size));
    for (i, g) in games.iter_mut().enumerate() {
        g.id = format!("g{i}");
    }

    // ---- Arquivos de jogos (limpáveis) ----
    let mut groups: Vec<CleanGroup> = Vec::new();
    let extra = backup_dirs_from_tree(roots);
    groups.extend(cleaner::minecraft_backups(&k, &extra));
    groups.extend(cleaner::minecraft_logs(&k));
    groups.extend(steam_leftovers(steam.as_deref(), &libs));
    groups.extend(replays(&k));
    groups.extend(launcher_caches(&k));

    GamesReport { games, groups, access_reliable: access_ok, used_scan: !roots.is_empty() }
}

fn roots_find(roots: &[DirNode], p: &Path) -> Option<(u64, u32, u32)> {
    crate::scanner::find_node(roots, p).map(|n| (n.size, n.mtime, n.atime))
}

/// Pastas de backup do Minecraft encontradas na árvore (ex.: servidores em outros lugares).
pub fn backup_dirs_from_tree(roots: &[DirNode]) -> Vec<PathBuf> {
    fn walk(n: &DirNode, p: &Path, out: &mut Vec<PathBuf>) {
        if n.size < 20 * 1024 * 1024 {
            return;
        }
        let l = n.name.to_lowercase();
        if crate::context::BACKUP_NAMES.contains(&l.as_str()) {
            if let Some(parent) = p.parent() {
                if parent.join("mods").is_dir() || parent.join("saves").is_dir() || parent.join("server.properties").exists() || parent.join("world").is_dir() {
                    out.push(p.to_path_buf());
                }
            }
            return;
        }
        for c in &n.children {
            walk(c, &p.join(&*c.name), out);
        }
    }
    let mut out = Vec::new();
    for r in roots {
        walk(r, Path::new(&*r.name), &mut out);
    }
    out
}

fn mk(label: &str, path: &Path, size: u64, count: u64, note: &str, selected: bool, action: Action) -> CleanItem {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    CleanItem {
        id: format!("gf{}", N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)),
        label: label.into(),
        path: path.to_string_lossy().into_owned(),
        size,
        count,
        note: if note.is_empty() { None } else { Some(note.into()) },
        selected,
        action: Some(action),
    }
}

fn steam_leftovers(root: Option<&Path>, libs: &[PathBuf]) -> Option<CleanGroup> {
    let mut items = Vec::new();
    let mut installed: HashSet<String> = HashSet::new();
    for lib in libs {
        for e in list(&lib.join("steamapps")) {
            if let Some(id) = e.lname.strip_prefix("appmanifest_").and_then(|x| x.strip_suffix(".acf")) {
                installed.insert(id.to_string());
            }
        }
    }
    for lib in libs {
        let sa = lib.join("steamapps");
        for sub in ["downloading", "temp"] {
            let d = sa.join(sub);
            let n = measure(&d);
            if n.size > 0 {
                items.push(mk(&format!("Downloads incompletos ({sub})"), &d, n.size, n.files, "Sobras de downloads/atualizações interrompidos.", true, Action::Contents { dirs: vec![d.clone()], min_age: DAY }));
            }
        }
        // Workshop de jogos que não estão mais instalados
        let ws = sa.join(r"workshop\content");
        for e in list(&ws) {
            if e.is_dir && !installed.contains(&e.name) {
                let n = measure(&e.path);
                items.push(mk(&format!("Workshop de jogo desinstalado (app {})", e.name), &e.path, n.size, n.files, "Mods/conteúdo da oficina de um jogo que já foi removido.", true, Action::Paths(vec![e.path.clone()])));
            }
        }
        let sc = sa.join("shadercache");
        let n = measure(&sc);
        if n.size > 0 {
            items.push(mk("Cache de shaders da Steam", &sc, n.size, n.files, "A Steam baixa/recria. Os jogos podem compilar shaders na primeira abertura.", false, Action::Contents { dirs: vec![sc.clone()], min_age: 0 }));
        }
    }
    if let Some(r) = root {
        for (sub, label) in [("dumps", "Dumps de falha da Steam"), ("logs", "Logs da Steam")] {
            let d = r.join(sub);
            let n = measure(&d);
            if n.size > 0 {
                items.push(mk(label, &d, n.size, n.files, "", true, Action::Contents { dirs: vec![d.clone()], min_age: 3 * DAY }));
            }
        }
        let d = r.join("appcache").join("httpcache");
        let n = measure(&d);
        if n.size > 0 {
            items.push(mk("Cache web da Steam", &d, n.size, n.files, "", true, Action::Contents { dirs: vec![d.clone()], min_age: 0 }));
        }
    }
    CleanGroup::new("steam", "Sobras da Steam", "Downloads interrompidos, Workshop de jogos desinstalados, logs e caches.", "gamepad", items)
}

fn replays(k: &Known) -> Option<CleanGroup> {
    let limit = now().saturating_sub(30 * DAY);
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(h) = &k.home {
        for e in list(h) {
            if e.is_dir && e.lname.contains("replay") {
                dirs.push(e.path);
            }
        }
    }
    if let Some(mg) = k.documents.as_ref().map(|d| d.join("My Games")) {
        for g in list(&mg) {
            if g.is_dir {
                for sub in ["Replays", "Demos", r"TAGame\Demos"] {
                    let d = g.path.join(sub);
                    if d.is_dir() {
                        dirs.push(d);
                    }
                }
            }
        }
    }
    let items: Vec<CleanItem> = dirs.into_iter().filter_map(|d| {
        let files: Vec<_> = list(&d).into_iter().filter(|e| !e.is_dir && (e.mtime as u64) < limit).collect();
        if files.is_empty() { return None; }
        let size = files.iter().map(|f| f.size).sum();
        let name = d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Some(mk(&name, &d, size, files.len() as u64, "Replays com mais de 30 dias.", false, Action::Paths(files.into_iter().map(|f| f.path).collect())))
    }).collect();
    CleanGroup::new("replays", "Replays antigos", "Gravações de partidas (ex.: Brawlhalla). Desmarcados por padrão — confira antes.", "film", items)
}

fn launcher_caches(k: &Known) -> Option<CleanGroup> {
    let mut items = Vec::new();
    if let Some(saved) = join_opt(&k.local, r"EpicGamesLauncher\Saved") {
        let dirs: Vec<PathBuf> = list(&saved).into_iter().filter(|e| e.is_dir && (e.lname.starts_with("webcache") || e.lname == "logs")).map(|e| e.path).collect();
        if !dirs.is_empty() {
            let size: u64 = dirs.iter().map(|d| measure(d).size).sum();
            items.push(mk("Epic Games Launcher", &saved, size, 0, "Cache web e logs do launcher.", true, Action::Contents { dirs, min_age: 0 }));
        }
    }
    for (label, rel) in [("Battle.net", r"Battle.net\Cache"), ("Riot Client", r"Riot Games\Riot Client\Logs"), ("EA app", r"Electronic Arts\EA Desktop\Logs")] {
        if let Some(d) = join_opt(&k.local, rel).or_else(|| join_opt(&k.programdata, rel)) {
            let n = measure(&d);
            items.push(mk(label, &d, n.size, n.files, "Cache/logs do launcher.", true, Action::Contents { dirs: vec![d.clone()], min_age: 0 }));
        }
    }
    CleanGroup::new("launchers", "Cache de launchers", "Epic, Battle.net, Riot e EA guardam cache e logs que dá pra limpar.", "app", items)
}

pub fn uninstall(g: &Game) -> Result<String, String> {
    match g.uninstall_kind.as_str() {
        "steam" => shell_open(&g.uninstall_target).map(|_| "A Steam vai pedir confirmação para desinstalar.".into()),
        "epic" => shell_open(&g.uninstall_target).map(|_| "Abri a Epic: vá em Biblioteca › ⋯ › Desinstalar.".into()),
        "xbox" => shell_open(&g.uninstall_target).map(|_| "Abri Aplicativos instalados do Windows: procure o jogo e desinstale.".into()),
        "uninstaller" => run_command_line(&g.uninstall_target).map(|_| "O desinstalador foi aberto.".into()),
        _ => Err("Este jogo não tem desinstalador: use 'Apagar pasta do jogo'.".into()),
    }
}
