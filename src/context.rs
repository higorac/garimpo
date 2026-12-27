//! Análise de contexto: antes de apagar, entender O QUE é aquilo.
//!
//! Olha nome, caminho, arquivos-marcadores (level.dat, .git, unins000.exe,
//! UnityPlayer.dll...), a composição por tipo de arquivo e as datas de uso,
//! e devolve um tipo, um nível de risco e os motivos.

use crate::games::piracy_markers;
use crate::scanner::{category_of, CATEGORIES};
use crate::util::*;
use serde::Serialize;
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Serialize, Default)]
pub struct ContextReport {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub exists: bool,
    pub kind: String,
    pub icon: String,
    /// 0 = baixo, 1 = atenção, 2 = alto
    pub risk: u8,
    pub risk_label: String,
    pub verdict: String,
    pub reasons: Vec<String>,
    pub owner: Option<String>,
    pub recreatable: bool,
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    pub mtime: u64,
    pub atime: u64,
    pub composition: Vec<(String, u64)>,
    pub partial: bool,
}

struct Finding {
    prio: u8,
    risk: u8,
    kind: &'static str,
    icon: &'static str,
    verdict: String,
    owner: Option<String>,
    recreatable: bool,
}

pub const BACKUP_NAMES: &[&str] = &[
    "backups", "backup", "simplebackups", "ftbbackups", "ftb_backups", "aromabackup", "world_backups",
    "minecraft_backups", "textile_backup", "advancedbackups",
];

const CACHE_NAMES: &[&str] = &[
    "cache", "caches", ".cache", "code cache", "gpucache", "shadercache", "dxcache", "glcache", "inetcache",
    "cache_data", "cachestorage", "npm-cache", "yarn-cache", "d3dscache", "grshadercache", "cacheddata",
    "htmlcache", "webcache",
];

struct Walk {
    cat_bytes: [u64; 8],
    cat_count: [u64; 8],
    size: u64,
    files: u64,
    dirs: u64,
    mtime: u32,
    atime: u32,
    /// nomes (minúsculos) até profundidade 2 -> menor profundidade vista
    names: Vec<(String, u8, bool)>,
    worlds: u64,
    git_repos: u64,
    vdisks: u64,
    saves: u64,
    partial: bool,
}

fn walk(root: &Path) -> Walk {
    let mut w = Walk {
        cat_bytes: [0; 8], cat_count: [0; 8], size: 0, files: 0, dirs: 0, mtime: 0, atime: 0,
        names: Vec::new(), worlds: 0, git_repos: 0, vdisks: 0, saves: 0, partial: false,
    };
    let start = Instant::now();
    let mut q: VecDeque<(PathBuf, u8)> = VecDeque::new();
    q.push_back((root.to_path_buf(), 0));
    let mut seen = 0u64;
    while let Some((dir, depth)) = q.pop_front() {
        if seen > 250_000 || start.elapsed() > Duration::from_millis(2500) {
            w.partial = true;
            break;
        }
        for e in list(&dir) {
            seen += 1;
            if depth <= 2 {
                w.names.push((e.lname.clone(), depth, e.is_dir));
            }
            if e.is_dir {
                w.dirs += 1;
                if e.lname == ".git" {
                    w.git_repos += 1;
                    continue;
                }
                if e.lname == "node_modules" && depth > 0 {
                    continue;
                }
                q.push_back((e.path, depth + 1));
            } else {
                w.files += 1;
                w.size += e.size;
                w.mtime = w.mtime.max(e.mtime);
                w.atime = w.atime.max(e.atime);
                let c = category_of(&e.lname);
                w.cat_bytes[c] += e.size;
                w.cat_count[c] += 1;
                match e.lname.as_str() {
                    "level.dat" => w.worlds += 1,
                    n if n.ends_with(".sav") || n.ends_with(".save") => w.saves += 1,
                    n if n.ends_with(".vhdx") || n.ends_with(".vhd") || n.ends_with(".vmdk") || n.ends_with(".vdi") || n.ends_with(".qcow2") => w.vdisks += 1,
                    _ => {}
                }
            }
        }
    }
    w
}

pub struct TreeStats {
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    pub mtime: u32,
    pub atime: u32,
}

pub fn analyze(path: &Path, stats: Option<TreeStats>, access_reliable: bool) -> ContextReport {
    let mut r = ContextReport {
        path: path.to_string_lossy().into_owned(),
        name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.to_string_lossy().into_owned()),
        ..Default::default()
    };
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        r.kind = "Não encontrado".into();
        r.icon = "alert".into();
        r.verdict = "Esse item não existe mais.".into();
        return r;
    };
    r.exists = true;
    r.is_dir = meta.is_dir();
    let k = Known::get();
    let lp = lc(path);
    let lname = r.name.to_lowercase();
    let mut findings: Vec<Finding> = Vec::new();
    let mut reasons: Vec<String> = Vec::new();
    let mut extra_risk = 0u8;

    let under = |base: &Option<PathBuf>| base.as_ref().map(|b| { let s = lc(b); lp == s || lp.starts_with(&(s + "\\")) }).unwrap_or(false);

    // Nuvem
    if lp.contains("\\onedrive") || lp.contains("\\google drive") || lp.contains("\\dropbox") || lp.contains("\\icloud") {
        reasons.push("Está numa pasta sincronizada com a nuvem: apagar aqui apaga lá também.".into());
        extra_risk = 2;
    }

    if r.is_dir {
        let w = walk(path);
        let st = stats.unwrap_or(TreeStats { size: w.size, files: w.files, dirs: w.dirs, mtime: w.mtime, atime: w.atime });
        r.size = st.size;
        r.files = st.files;
        r.dirs = st.dirs;
        r.mtime = st.mtime as u64;
        r.atime = st.atime as u64;
        r.partial = w.partial;
        let mut comp: Vec<(String, u64)> = (0..8).filter(|&i| w.cat_bytes[i] > 0).map(|i| (CATEGORIES[i].to_string(), w.cat_bytes[i])).collect();
        comp.sort_by(|a, b| b.1.cmp(&a.1));
        r.composition = comp;

        let at0: HashSet<&str> = w.names.iter().filter(|n| n.1 == 0).map(|n| n.0.as_str()).collect();
        let any: HashSet<&str> = w.names.iter().map(|n| n.0.as_str()).collect();
        let has0 = |n: &str| at0.contains(n);
        let exes0: Vec<&str> = at0.iter().copied().filter(|n| n.ends_with(".exe")).collect();

        // --- Minecraft ---
        if has0("level.dat") {
            findings.push(Finding { prio: 95, risk: 2, kind: "Mundo do Minecraft", icon: "cube",
                verdict: "É um mundo salvo. Só apague se tiver certeza ou se houver backup recente.".into(), owner: Some("Minecraft".into()), recreatable: false });
        }
        if lname == "saves" && w.worlds > 0 {
            findings.push(Finding { prio: 94, risk: 2, kind: "Saves do Minecraft", icon: "cube",
                verdict: format!("Tem {} mundo(s) salvos aqui dentro.", w.worlds), owner: Some("Minecraft".into()), recreatable: false });
        }
        let mc_instance = has0("mods") && (has0("config") || has0("options.txt") || has0("saves") || has0("minecraftinstance.json") || has0("instance.cfg") || has0(".minecraft"))
            || has0("minecraftinstance.json") || has0("instance.cfg") && any.contains("mods");
        if mc_instance {
            let launcher = if lp.contains("curseforge") { "CurseForge" } else if lp.contains("prism") { "Prism Launcher" } else if lp.contains(".ftba") || lp.contains("ftb") { "FTB App" } else if lp.contains("modrinth") { "Modrinth" } else { "launcher" };
            let mut v = format!("Instância/modpack de Minecraft. O ideal é remover pelo {launcher}.");
            if w.worlds > 0 {
                v.push_str(&format!(" Atenção: tem {} mundo(s) em saves/ que vão junto.", w.worlds));
            }
            findings.push(Finding { prio: 90, risk: if w.worlds > 0 { 2 } else { 1 }, kind: "Instância de Minecraft", icon: "cube", verdict: v, owner: Some(launcher.into()), recreatable: false });
        }
        if BACKUP_NAMES.contains(&lname.as_str()) {
            let archives = w.names.iter().filter(|n| !n.2 && matches!(ext_of(&n.0), "zip" | "7z" | "rar" | "gz" | "tar" | "zst")).count();
            findings.push(Finding { prio: 85, risk: 1, kind: "Pasta de backups", icon: "archive",
                verdict: format!("Tem {archives} backup(s). Na Limpeza rápida dá pra apagar só os antigos e manter o mais recente."), owner: None, recreatable: false });
        }

        // --- Programação ---
        if has0(".git") {
            findings.push(Finding { prio: 92, risk: 2, kind: "Projeto de programação (Git)", icon: "code",
                verdict: "Tem código-fonte com histórico Git. Se não estiver no GitHub/GitLab, você perde tudo.".into(), owner: None, recreatable: false });
        } else if ["cargo.toml", "package.json", "pom.xml", "build.gradle", "build.gradle.kts", "pyproject.toml", "go.mod", "gradlew"].iter().any(|m| has0(m))
            || at0.iter().any(|n| n.ends_with(".sln") || n.ends_with(".csproj"))
        {
            findings.push(Finding { prio: 88, risk: 2, kind: "Projeto de programação", icon: "code",
                verdict: "Parece um projeto seu (sem Git). Confira se tem cópia em outro lugar antes.".into(), owner: None, recreatable: false });
        } else if w.git_repos > 0 {
            reasons.push(format!("Contém {} projeto(s) com Git dentro.", w.git_repos));
            extra_risk = extra_risk.max(2);
        }

        // --- Recriáveis ---
        if lname == "node_modules" {
            findings.push(Finding { prio: 80, risk: 0, kind: "Dependências do Node", icon: "broom",
                verdict: "Seguro: dá pra recriar com npm install.".into(), owner: Some("npm".into()), recreatable: true });
        } else if lname == "target" && (has0("debug") || has0("release") || has0("cachedir.tag")) {
            findings.push(Finding { prio: 80, risk: 0, kind: "Build do Rust (Cargo)", icon: "broom",
                verdict: "Seguro: é saída de compilação, dá pra recriar com cargo build.".into(), owner: Some("Cargo".into()), recreatable: true });
        } else if ["__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache"].contains(&lname.as_str()) {
            findings.push(Finding { prio: 80, risk: 0, kind: "Cache do Python", icon: "broom", verdict: "Seguro: o Python recria sozinho.".into(), owner: None, recreatable: true });
        } else if CACHE_NAMES.contains(&lname.as_str()) {
            findings.push(Finding { prio: 78, risk: 0, kind: "Cache", icon: "broom", verdict: "Seguro: o programa recria quando precisar (pode ficar um pouco mais lento na primeira vez).".into(), owner: None, recreatable: true });
        } else if lname == "temp" || lname == "tmp" {
            findings.push(Finding { prio: 78, risk: 0, kind: "Arquivos temporários", icon: "broom", verdict: "Seguro na maior parte. Arquivos em uso são pulados.".into(), owner: None, recreatable: true });
        } else if ["crashdumps", "crash-reports", "minidump", "crashpad", "logs"].contains(&lname.as_str()) {
            findings.push(Finding { prio: 70, risk: 0, kind: "Registros e relatórios de falha", icon: "broom", verdict: "Seguro: só servem para diagnosticar erros antigos.".into(), owner: None, recreatable: true });
        }

        // --- Jogos ---
        if lname == "steamapps" || has0("steamapps") && has0("steam.exe") {
            findings.push(Finding { prio: 93, risk: 2, kind: "Biblioteca da Steam", icon: "gamepad",
                verdict: "Desinstale jogos pela aba Jogos ou pela Steam, não apagando esta pasta.".into(), owner: Some("Steam".into()), recreatable: false });
        }
        let is_game = has0("unityplayer.dll") || has0("steam_api64.dll") || has0("steam_api.dll") || (has0("engine") && exes0.len() > 0)
            || at0.iter().any(|n| n.ends_with("_data") && exes0.iter().any(|e| e.trim_end_matches(".exe") == n.trim_end_matches("_data")))
            || has0("data.win") || has0("renpy")
            || path.parent().map(|p| lc(p).ends_with("\\steamapps\\common")).unwrap_or(false);
        let markers = piracy_markers(path, 3);
        if is_game || !markers.is_empty() {
            let mut v = "É um jogo. Use a aba Jogos para desinstalar do jeito certo (launcher ou desinstalador).".to_string();
            if !markers.is_empty() {
                v = "Jogo em versão não oficial (crack/repack): não tem desinstalador da loja — remover = apagar a pasta inteira. Os saves costumam ficar em outra pasta.".into();
                reasons.push(format!("Indícios: {}", markers.iter().take(4).cloned().collect::<Vec<_>>().join(", ")));
            }
            findings.push(Finding { prio: 87, risk: 1, kind: if markers.is_empty() { "Jogo instalado" } else { "Jogo (versão não oficial)" }, icon: "gamepad", verdict: v, owner: None, recreatable: false });
        }

        // --- Programas ---
        let has_uninst = at0.iter().any(|n| n.starts_with("unins") && n.ends_with(".exe") || *n == "uninstall.exe" || *n == "uninst.exe");
        if has_uninst || lp.contains("\\program files") {
            findings.push(Finding { prio: 60, risk: 2, kind: "Programa instalado", icon: "app",
                verdict: "Desinstale por Configurações › Aplicativos (ou pelo desinstalador dele). Apagar a pasta deixa lixo no registro e atalhos quebrados.".into(), owner: None, recreatable: false });
        }
        if lp.contains("\\.ollama\\models") {
            findings.push(Finding { prio: 75, risk: 1, kind: "Modelos do Ollama", icon: "app", verdict: "Remova com `ollama rm <modelo>` para não corromper o índice de modelos.".into(), owner: Some("Ollama".into()), recreatable: false });
        }
        if under(&k.appdata) || under(&k.local) || under(&k.locallow) {
            let base = [&k.appdata, &k.local, &k.locallow].iter().filter_map(|b| b.as_ref()).map(|b| lc(b)).find(|b| lp.starts_with(&(b.clone() + "\\")));
            let app = base.and_then(|b| lp[b.len() + 1..].split('\\').next().map(|s| s.to_string()));
            findings.push(Finding { prio: 40, risk: 1, kind: "Dados de programa (AppData)", icon: "app",
                verdict: format!("Configurações/dados de {}. Apagar pode resetar o programa, deslogar ou perder dados salvos.", app.as_deref().unwrap_or("um programa")),
                owner: app, recreatable: false });
        }
        if lp.contains("\\saved games") || lp.contains("\\my games") {
            findings.push(Finding { prio: 89, risk: 2, kind: "Saves de jogos", icon: "gamepad", verdict: "Aqui ficam progressos de jogos. Apagar = perder o save.".into(), owner: None, recreatable: false });
        }
        if lname == "downloads" {
            findings.push(Finding { prio: 50, risk: 1, kind: "Downloads", icon: "folder", verdict: "Revise item por item: costuma ter instaladores e ZIPs esquecidos, mas também coisas importantes.".into(), owner: None, recreatable: false });
        }

        // --- Pessoal ---
        let personal_b = w.cat_bytes[0] + w.cat_bytes[1] + w.cat_bytes[2] + w.cat_bytes[3];
        let personal_n = w.cat_count[0] + w.cat_count[1] + w.cat_count[3];
        let mut parts = Vec::new();
        if w.cat_count[1] > 0 { parts.push(format!("{} imagens", w.cat_count[1])); }
        if w.cat_count[0] > 0 { parts.push(format!("{} vídeos", w.cat_count[0])); }
        if w.cat_count[3] > 0 { parts.push(format!("{} documentos", w.cat_count[3])); }
        if w.cat_count[2] > 0 { parts.push(format!("{} áudios", w.cat_count[2])); }
        let is_recreatable = findings.iter().any(|f| f.recreatable);
        if !is_recreatable && personal_n >= 5 && w.size > 0 && personal_b as f64 / w.size as f64 >= 0.5 {
            findings.push(Finding { prio: 86, risk: 2, kind: "Arquivos pessoais", icon: "image",
                verdict: format!("Tem {} — parecem ser seus. Veja se tem cópia antes.", parts.join(", ")), owner: None, recreatable: false });
        } else if !is_recreatable && !parts.is_empty() && personal_n >= 3 {
            reasons.push(format!("Contém {}.", parts.join(", ")));
        }
        if w.vdisks > 0 {
            reasons.push("Contém disco virtual (WSL, Docker ou máquina virtual) — apagar perde o sistema inteiro dele.".into());
            extra_risk = 2;
        }
        if w.worlds > 0 && !findings.iter().any(|f| f.kind.contains("Minecraft")) {
            reasons.push(format!("Contém {} mundo(s) do Minecraft.", w.worlds));
            extra_risk = extra_risk.max(2);
        }
        if w.saves > 0 && !is_recreatable {
            reasons.push(format!("Tem {} arquivo(s) de save (.sav).", w.saves));
            extra_risk = extra_risk.max(1);
        }
        if w.partial {
            reasons.push("Pasta muito grande: a análise olhou só uma parte.".into());
        }
    } else {
        // ---------------- Arquivo ----------------
        r.size = meta.len();
        r.files = 1;
        r.mtime = crate::scanner::secs(meta.modified()) as u64;
        r.atime = crate::scanner::secs(meta.accessed()) as u64;
        let ext = ext_of(&lname).to_string();
        let in_dl = under(&k.downloads);
        let in_tmp = under(&k.temp) || lp.contains("\\cache");
        let parent_l = path.parent().map(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default()).unwrap_or_default();
        let f = |prio, risk, kind, icon, verdict: &str| Finding { prio, risk, kind, icon, verdict: verdict.into(), owner: None, recreatable: risk == 0 };
        let finding = match ext.as_str() {
            "vhdx" | "vhd" | "vmdk" | "vdi" | "qcow2" => f(95, 2, "Disco virtual", "drive", "Disco do WSL, Docker ou de uma máquina virtual. Apagar perde tudo que está dentro. Remova pelo próprio programa (ex.: wsl --unregister)."),
            "dmp" | "mdmp" | "hdmp" => f(70, 0, "Despejo de memória (crash)", "broom", "Seguro: só serve para diagnosticar um travamento antigo."),
            "tmp" | "temp" | "etl" => f(70, 0, "Arquivo temporário", "broom", "Seguro na maioria dos casos."),
            "log" | "gz" if lname.ends_with(".log") || lname.ends_with(".log.gz") => f(70, 0, "Registro (log)", "broom", "Seguro: registro de atividade de algum programa."),
            "exe" | "msi" if in_dl => f(72, 0, "Instalador baixado", "download", "É um instalador: se precisar de novo, dá pra baixar outra vez."),
            "exe" | "dll" | "sys" | "pak" | "bundle" | "assets" | "vpk" | "ucas" | "utoc" => f(65, 2, "Parte de um programa/jogo", "app", "Apagar só este arquivo quebra o programa. Desinstale o programa inteiro."),
            "iso" | "img" => f(60, 1, "Imagem de disco (ISO)", "drive", "Geralmente dá pra baixar de novo. Confira se não é um backup seu."),
            "zip" | "7z" | "rar" | "tar" | "zst" | "tgz" if BACKUP_NAMES.contains(&parent_l.as_str()) => f(80, 1, "Backup (Minecraft/jogo)", "archive", "Backup de mundo. Mantenha pelo menos o mais recente."),
            "zip" | "7z" | "rar" | "tar" | "zst" | "tgz" => f(55, 1, "Arquivo compactado", "archive", "Veja se você já extraiu ou se ainda precisa dele."),
            "dat" if lname == "level.dat" => f(95, 2, "Save do Minecraft", "cube", "É o arquivo principal de um mundo. Não apague."),
            "sav" | "save" | "mca" => f(90, 2, "Save de jogo", "gamepad", "Progresso de jogo. Apagar = perder o save."),
            "bak" | "old" => f(50, 1, "Cópia de segurança", "archive", "Backup automático de algum programa; confira de onde é."),
            _ => {
                let c = category_of(&lname);
                if c <= 3 && !in_tmp {
                    f(85, 2, "Arquivo pessoal", "image", "Parece ser seu (vídeo, foto, áudio ou documento). Confira se tem cópia.")
                } else if lp.contains("\\.ollama\\models\\blobs") {
                    f(75, 1, "Modelo do Ollama", "app", "Remova com `ollama rm <modelo>` em vez de apagar o blob.")
                } else if in_tmp {
                    f(60, 0, "Arquivo de cache/temporário", "broom", "Seguro na maioria dos casos.")
                } else {
                    f(10, 1, "Arquivo", "file", "Não reconheci com certeza — dê uma olhada antes.")
                }
            }
        };
        findings.push(finding);
    }

    // --- Escolhe o tipo principal ---
    findings.sort_by(|a, b| b.prio.cmp(&a.prio));
    let main = findings.first();
    let max_risk = findings.iter().map(|f| f.risk).max().unwrap_or(1);
    match main {
        Some(f) => {
            r.kind = f.kind.into();
            r.icon = f.icon.into();
            r.verdict = f.verdict.clone();
            r.owner = f.owner.clone();
            r.recreatable = f.recreatable;
            // se o principal é recriável, um achado secundário (ex.: AppData) não deve assustar
            r.risk = if f.recreatable { f.risk } else { max_risk };
        }
        None => {
            r.kind = "Pasta".into();
            r.icon = "folder".into();
            r.verdict = "Não reconheci essa pasta com certeza — olhe o conteúdo antes de apagar.".into();
            r.risk = 1;
        }
    }
    for f in findings.iter().skip(1).take(2) {
        if !f.recreatable || r.recreatable {
            reasons.push(format!("Também parece: {}.", f.kind.to_lowercase()));
        }
    }
    r.risk = r.risk.max(extra_risk);

    // --- Datas ---
    let last = r.mtime.max(if access_reliable { r.atime } else { 0 });
    if last > 0 {
        let days = now().saturating_sub(last) / DAY;
        if days < 7 {
            reasons.insert(0, format!("Mexido {} — parece estar em uso.", human_age(last)));
            if !r.recreatable {
                r.risk = r.risk.max(1);
            }
        } else if days >= 365 {
            reasons.insert(0, format!("Sem uso {} ({}).", human_age(last), fmt_date(last)));
        } else {
            reasons.insert(0, format!("Último uso {} ({}).", human_age(last), fmt_date(last)));
        }
    }
    if !access_reliable {
        reasons.push("O Windows não registra 'último acesso' neste PC; a data usada é a de modificação.".into());
    }

    r.risk_label = ["Baixo risco", "Atenção", "Alto risco"][r.risk.min(2) as usize].into();
    r.reasons = reasons;
    r
}
