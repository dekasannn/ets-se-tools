//! Détection automatique des dossiers Euro Truck Simulator 2 (Linux/Bazzite et Windows).
//!
//! Linux : version native (XDG), puis ETS2 sous Proton/Steam (compatdata 227300 : Steam
//! natif, Flatpak, Snap, bibliothèques déclarées dans libraryfolders.vdf, disques montés
//! et sous-dossiers de ~), puis préfixes Wine/Lutris/Bottles, puis ~/Documents.
//! Windows : Documents de l'utilisateur (et OneDrive/Documents).

use std::path::{Path, PathBuf};

const GAME_DIR: &str = "Euro Truck Simulator 2";

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn push_unique(v: &mut Vec<PathBuf>, p: PathBuf) {
    if p.is_dir() && !v.iter().any(|x| x == &p) {
        v.push(p);
    }
}

/// Dossiers « Euro Truck Simulator 2 » des documents Windows (« Documents » et
/// « My Documents ») de chaque utilisateur d'un préfixe Wine/Proton.
#[cfg(not(windows))]
fn push_prefix_docs(v: &mut Vec<PathBuf>, prefix: &Path) {
    let users = prefix.join("drive_c/users");
    let Ok(rd) = std::fs::read_dir(&users) else {
        return;
    };
    for u in rd.flatten() {
        for docs in ["Documents", "My Documents"] {
            push_unique(v, u.path().join(docs).join(GAME_DIR));
        }
    }
}

/// Dossier Steam (racine ou bibliothèque) : préfixe Proton de l'app 227300 et
/// sauvegardes Steam Cloud (userdata/<id>/227300/remote).
#[cfg(not(windows))]
fn push_steam(v: &mut Vec<PathBuf>, steam: &Path) {
    let apps = steam.join("steamapps");
    push_prefix_docs(v, &apps.join("compatdata/227300/pfx"));
    if let Ok(rd) = std::fs::read_dir(steam.join("userdata")) {
        for u in rd.flatten() {
            push_unique(v, u.path().join("227300/remote"));
        }
    }
}

/// Chaînes entre guillemets d'une ligne de fichier VDF Steam.
#[cfg(not(windows))]
fn vdf_quoted(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut inside = false;
    let mut esc = false;
    for c in line.chars() {
        if !inside {
            if c == '"' {
                inside = true;
                cur.clear();
            }
        } else if esc {
            cur.push(c);
            esc = false;
        } else if c == '\\' {
            esc = true;
        } else if c == '"' {
            out.push(std::mem::take(&mut cur));
            inside = false;
        } else {
            cur.push(c);
        }
    }
    out
}

/// Bibliothèques Steam déclarées dans libraryfolders.vdf : lignes `"path" "<chemin>"`
/// (Steam récent) ou `"<n>" "<chemin>"` (ancien format).
#[cfg(not(windows))]
fn steam_libraries(root: &Path) -> Vec<PathBuf> {
    let mut libs: Vec<PathBuf> = Vec::new();
    for rel in ["steamapps/libraryfolders.vdf", "config/libraryfolders.vdf"] {
        let Ok(txt) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        for line in txt.lines() {
            let q = vdf_quoted(line);
            let Some(path) = (match q.as_slice() {
                [k, p]
                    if k.eq_ignore_ascii_case("path")
                        || k.chars().all(|c| c.is_ascii_digit()) =>
                {
                    Some(p)
                }
                _ => None,
            }) else {
                continue;
            };
            let p = PathBuf::from(path);
            if p.is_dir() && !libs.contains(&p) {
                libs.push(p);
            }
        }
    }
    libs
}

/// Cherche un dossier `steamapps/compatdata/227300` sous `dir` (profondeur limitée,
/// sans suivre les liens symboliques ni les dossiers cachés).
#[cfg(not(windows))]
fn scan_compatdata(v: &mut Vec<PathBuf>, dir: &Path, depth: u8) {
    if !dir.is_dir() {
        return;
    }
    let apps = dir.join("steamapps");
    if apps.join("compatdata/227300").is_dir() {
        push_prefix_docs(v, &apps.join("compatdata/227300/pfx"));
    }
    if depth == 0 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        if e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            scan_compatdata(v, &e.path(), depth - 1);
        }
    }
}

/// Tous les dossiers « Euro Truck Simulator 2 » trouvés (contenant profiles/ ou config.cfg).
pub fn game_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    let Some(h) = home() else { return v };

    // Windows : Documents de l'utilisateur
    #[cfg(windows)]
    {
        for d in [
            h.join("Documents").join(GAME_DIR),
            h.join("OneDrive").join("Documents").join(GAME_DIR),
        ] {
            push_unique(&mut v, d);
        }
    }

    // Analyse des dossiers Linux/Proton uniquement hors Windows : sur Windows, seuls
    // Documents et OneDrive sont vérifiés (pas de parcours du profil au démarrage).
    #[cfg(not(windows))]
    {
    // 1) Version Linux native : $XDG_DATA_HOME/Euro Truck Simulator 2
    if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
        push_unique(&mut v, PathBuf::from(x).join(GAME_DIR));
    }
    push_unique(&mut v, h.join(".local/share").join(GAME_DIR));

    // 2) ETS2 sous Proton (app Steam 227300) : racines Steam connues (natif, Flatpak,
    //    Snap) et bibliothèques listées dans libraryfolders.vdf.
    let steam_roots = [
        h.join(".steam/steam"),
        h.join(".steam/root"),
        h.join(".local/share/Steam"),
        h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        h.join(".var/app/com.valvesoftware.Steam/.steam/steam"),
        h.join("snap/steam/common/.local/share/Steam"),
        h.join("Steam"),
    ];
    for root in steam_roots {
        if !root.is_dir() {
            continue;
        }
        push_steam(&mut v, &root);
        for lib in steam_libraries(&root) {
            push_steam(&mut v, &lib);
        }
    }

    // 3) Bibliothèques Steam hors racines connues : ~/SteamLibrary, disques montés
    //    (/run/media/<utilisateur>/…, /media/…, /mnt/…, /var/mnt/…) et sous-dossiers de ~.
    for extra in [
        h.join("SteamLibrary"),
        h.join("Steam"),
        PathBuf::from("/mnt/SteamLibrary"),
    ] {
        push_steam(&mut v, &extra);
    }
    if let Some(user) = h.file_name() {
        for base in ["/run/media", "/media"] {
            scan_compatdata(&mut v, &Path::new(base).join(user), 3);
        }
    }
    for base in ["/mnt", "/var/mnt", "/run/media", "/media"] {
        scan_compatdata(&mut v, Path::new(base), 3);
    }
    scan_compatdata(&mut v, &h, 3);

    // 4) Préfixes Wine / Lutris / Bottles classiques
    push_prefix_docs(&mut v, &h.join(".wine"));
    for prefix_root in [
        h.join("Games"),
        h.join(".local/share/lutris"),
        h.join(".local/share/bottles"),
    ] {
        if let Ok(rd) = std::fs::read_dir(&prefix_root) {
            for e in rd.flatten() {
                push_prefix_docs(&mut v, &e.path());
                if let Ok(rd2) = std::fs::read_dir(e.path()) {
                    for e2 in rd2.flatten() {
                        push_prefix_docs(&mut v, &e2.path());
                    }
                }
            }
        }
    }

    // 5) Dossier Documents classique
    push_unique(&mut v, h.join("Documents").join(GAME_DIR));
    }

    // Ne garder que les dossiers utiles (profiles/ ou config.cfg présents), sans doublon :
    // plusieurs chemins (liens symboliques) peuvent mener au même dossier physique.
    let mut seen: Vec<PathBuf> = Vec::new();
    v.retain(|d| {
        if !(d.join("profiles").is_dir() || d.join("config.cfg").is_file()) {
            return false;
        }
        let key = std::fs::canonicalize(d).unwrap_or_else(|_| d.clone());
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
    v
}

/// Dossier contenant config.cfg (le premier trouvé).
pub fn config_dir() -> Option<PathBuf> {
    game_dirs().into_iter().find(|d| d.join("config.cfg").is_file())
}

#[cfg(target_os = "linux")]
pub fn game_running() -> bool {
    // ETS2 (Linux natif ou Proton) apparaît comme « eurotrucks2 » dans /proc/<pid>/comm.
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for e in rd.flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if !name.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(comm) = std::fs::read_to_string(e.path().join("comm")) {
                if comm.to_lowercase().contains("eurotrucks2") {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(target_os = "windows")]
pub fn game_running() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq eurotrucks2.exe", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .to_lowercase()
                .contains("eurotrucks2")
        })
        .unwrap_or(false)
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn game_running() -> bool {
    false
}

/// Ouvre un dossier dans le gestionnaire de fichiers.
#[cfg(target_os = "windows")]
pub fn open_folder(dir: &Path) -> bool {
    std::process::Command::new("explorer").arg(dir).spawn().is_ok()
}

/// Ouvre un dossier dans le gestionnaire de fichiers (xdg-open).
#[cfg(not(target_os = "windows"))]
pub fn open_folder(dir: &Path) -> bool {
    std::process::Command::new("xdg-open")
        .arg(dir)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}
