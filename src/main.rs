#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bsii;
mod paths;
mod save;
mod scsc;

use eframe::egui::{self, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, Vec2, ViewportCommand};
use regex::Regex;
use save::{decode_latin1, encode_latin1, SaveState};
use std::path::{Path, PathBuf};

use std::time::SystemTime;

// ---------------------------------------------------------------------------
// Thème (identique à l'application ETS-SE Tools)
// ---------------------------------------------------------------------------
const BG: Color32 = Color32::from_rgb(11, 12, 22); // #0B0C16
const CHROME: Color32 = Color32::from_rgb(16, 17, 29); // #10111D
const LINE: Color32 = Color32::from_rgb(42, 45, 64); // #2A2D40
const CARD: Color32 = Color32::from_rgb(20, 22, 34); // #141622
const CARD_HOVER: Color32 = Color32::from_rgb(27, 29, 48);
const CARD_BORDER: Color32 = Color32::from_rgb(42, 45, 64); // #2A2D40
const BANNER_BG: Color32 = Color32::from_rgb(39, 34, 68); // #272244
const ACCENT: Color32 = Color32::from_rgb(193, 180, 255); // #C1B4FF
const ACCENT_HOVER: Color32 = Color32::from_rgb(208, 198, 255);
const ACCENT_SOFT: Color32 = Color32::from_rgb(43, 39, 68); // #2B2744
const ACCENT_BORDER: Color32 = Color32::from_rgb(84, 75, 125); // #544B7D
const TEXT: Color32 = Color32::from_rgb(247, 247, 255); // #F7F7FF
const TEXT_DIM: Color32 = Color32::from_rgb(176, 179, 201); // #B0B3C9
const TEXT_MUTED: Color32 = Color32::from_rgb(127, 128, 151); // #7F8097
const INPUT_BG: Color32 = Color32::from_rgb(14, 16, 29); // #0E101D
const INPUT_BORDER: Color32 = Color32::from_rgb(55, 57, 79); // #37394F
const BTN_BG: Color32 = Color32::from_rgb(36, 39, 59); // #24273B
const BTN_HOVER: Color32 = Color32::from_rgb(46, 49, 74);
const BTN_DIM: Color32 = Color32::from_rgb(98, 93, 134); // #625D86
const ROW_BG: Color32 = Color32::from_rgb(26, 29, 48);
const OK_GREEN: Color32 = Color32::from_rgb(109, 211, 160); // #6DD3A0
const ERR_RED: Color32 = Color32::from_rgb(255, 120, 120);
const DARK_ON_ACCENT: Color32 = Color32::from_rgb(22, 17, 43); // #16112B

const TITLE_H: f32 = 71.0;
const SIDEBAR_W: f32 = 278.0;
const STATUS_H: f32 = 44.0;
const CONTENT_X: f32 = 304.0;
const CONTENT_R: f32 = 27.0;
const ITEM_X: f32 = 19.0;
const ITEM_W: f32 = 223.0;
const ITEM_H: f32 = 62.0;
const ITEM_PITCH: f32 = 70.0;
const LIST_TOP: f32 = 146.0;
const MAX_MONEY: i64 = 2_000_000_000;
const BANNER_TOP: f32 = 98.0;
const BANNER_H: f32 = 169.0;
const CARD_TOP: f32 = 286.0;
const CARD_H: f32 = 218.0;
const FILE_TOP: f32 = 523.0;
const ROW_PITCH: f32 = 38.7;

// ---------------------------------------------------------------------------
// Icônes (assets partagés avec la version Windows)
// ---------------------------------------------------------------------------
const LOGO_RAW: &[u8] = include_bytes!("../assets/logo.raw");
const HERO_RAW: &[u8] = include_bytes!("../assets/icons/hero.raw");

const FLOPPY_MASK: &[u8] = include_bytes!("../assets/icons/floppy.raw");
const LOCK_MASK: &[u8] = include_bytes!("../assets/icons/lock.raw");
const REFRESH_MASK: &[u8] = include_bytes!("../assets/icons/refresh.raw");
const TAB_MASK: [&[u8]; 4] = [
    include_bytes!("../assets/icons/tab0.raw"),
    include_bytes!("../assets/icons/tab1.raw"),
    include_bytes!("../assets/icons/tab2.raw"),
    include_bytes!("../assets/icons/tab3.raw"),
];
const ICON_RGBA: &[u8] = include_bytes!("../assets/icon.rgba");
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn prop(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

fn app_icon() -> std::sync::Arc<egui::IconData> {
    std::sync::Arc::new(egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    })
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "ns".to_owned(),
        FontData::from_static(include_bytes!("../assets/Inter-Regular.ttf")).into(),
    );
    fonts.font_data.insert(
        "nsb".to_owned(),
        FontData::from_static(include_bytes!("../assets/Inter-Bold.ttf")).into(),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "ns".to_owned());
    fonts
        .families
        .insert(FontFamily::Name("bold".into()), vec!["nsb".to_owned()]);
    ctx.set_fonts(fonts);
}

fn uv() -> Rect {
    Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0))
}

fn tex_bgra(ctx: &egui::Context, name: &str, raw: &[u8], w: usize, h: usize) -> TextureHandle {
    let mut px = Vec::with_capacity(w * h * 4);
    for c in raw.chunks_exact(4) {
        px.extend_from_slice(&[c[2], c[1], c[0], c[3]]);
    }
    let img = egui::ColorImage::from_rgba_premultiplied([w, h], &px);
    ctx.load_texture(name.to_string(), img, egui::TextureOptions::LINEAR)
}

fn tex_mask(
    ctx: &egui::Context,
    name: &str,
    raw: &[u8],
    w: usize,
    h: usize,
    color: Color32,
) -> TextureHandle {
    let (r, g, b) = (color.r() as u32, color.g() as u32, color.b() as u32);
    let mut px = Vec::with_capacity(w * h * 4);
    for &a in raw.iter().take(w * h) {
        let a = a as u32;
        px.push((r * a / 255) as u8);
        px.push((g * a / 255) as u8);
        px.push((b * a / 255) as u8);
        px.push(a as u8);
    }
    let img = egui::ColorImage::from_rgba_premultiplied([w, h], &px);
    ctx.load_texture(name.to_string(), img, egui::TextureOptions::LINEAR)
}

struct Tex {
    logo: TextureHandle,
    hero: TextureHandle,
    floppy: [TextureHandle; 2],
    lock: [TextureHandle; 2],
    refresh: [TextureHandle; 2],
    tabs: [[TextureHandle; 3]; 4],
}

impl Tex {
    fn new(ctx: &egui::Context) -> Self {
        let logo = tex_bgra(ctx, "logo", LOGO_RAW, 392, 120);
        let hero = tex_bgra(ctx, "hero", HERO_RAW, 400, 162);
        let floppy = [
            tex_mask(ctx, "fln", FLOPPY_MASK, 16, 16, TEXT_DIM),
            tex_mask(ctx, "fls", FLOPPY_MASK, 16, 16, ACCENT),
        ];
        let lock = [
            tex_mask(ctx, "lkn", LOCK_MASK, 16, 18, TEXT_MUTED),
            tex_mask(ctx, "lks", LOCK_MASK, 16, 18, ACCENT_HOVER),
        ];
        let refresh = [
            tex_mask(ctx, "rfn", REFRESH_MASK, 20, 20, TEXT_DIM),
            tex_mask(ctx, "rfa", REFRESH_MASK, 20, 20, ACCENT_HOVER),
        ];
        let tabs = [
            [
                tex_mask(ctx, "tb0n", TAB_MASK[0], 20, 20, TEXT_DIM),
                tex_mask(ctx, "tb0h", TAB_MASK[0], 20, 20, TEXT),
                tex_mask(ctx, "tb0a", TAB_MASK[0], 20, 20, ACCENT),
            ],
            [
                tex_mask(ctx, "tb1n", TAB_MASK[1], 20, 20, TEXT_DIM),
                tex_mask(ctx, "tb1h", TAB_MASK[1], 20, 20, TEXT),
                tex_mask(ctx, "tb1a", TAB_MASK[1], 20, 20, ACCENT),
            ],
            [
                tex_mask(ctx, "tb2n", TAB_MASK[2], 20, 20, TEXT_DIM),
                tex_mask(ctx, "tb2h", TAB_MASK[2], 20, 20, TEXT),
                tex_mask(ctx, "tb2a", TAB_MASK[2], 20, 20, ACCENT),
            ],
            [
                tex_mask(ctx, "tb3n", TAB_MASK[3], 20, 20, TEXT_DIM),
                tex_mask(ctx, "tb3h", TAB_MASK[3], 20, 20, TEXT),
                tex_mask(ctx, "tb3a", TAB_MASK[3], 20, 20, ACCENT),
            ],
        ];
        Tex {
            logo,
            hero,
            floppy,
            lock,
            refresh,
            tabs,
        }
    }
}

// ---------------------------------------------------------------------------
// Formatage / utilitaires
// ---------------------------------------------------------------------------
#[cfg(unix)]
fn local_parts(t: SystemTime) -> (i32, u32, u32, u32, u32, u32) {
    let secs = t
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    unsafe {
        let tt = secs as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&tt, &mut tm);
        (
            tm.tm_year + 1900,
            (tm.tm_mon + 1) as u32,
            tm.tm_mday as u32,
            tm.tm_hour as u32,
            tm.tm_min as u32,
            tm.tm_sec as u32,
        )
    }
}

#[cfg(windows)]
fn local_parts(t: SystemTime) -> (i32, u32, u32, u32, u32, u32) {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[repr(C)]
    struct SystemTimeW {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        ms: u16,
    }
    extern "system" {
        fn FileTimeToLocalFileTime(ft: *const FileTime, out: *mut FileTime) -> i32;
        fn FileTimeToSystemTime(ft: *const FileTime, st: *mut SystemTimeW) -> i32;
    }
    // 100 ns écoulées entre 1601-01-01 et 1970-01-01.
    const EPOCH_DIFF: u64 = 116_444_736_000_000_000;
    let secs = t
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let ticks = secs.saturating_mul(10_000_000).saturating_add(EPOCH_DIFF);
    let ft = FileTime {
        low: ticks as u32,
        high: (ticks >> 32) as u32,
    };
    let mut lft = ft;
    let mut st = SystemTimeW {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        ms: 0,
    };
    unsafe {
        if FileTimeToLocalFileTime(&ft, &mut lft) == 0 || FileTimeToSystemTime(&lft, &mut st) == 0 {
            return (1970, 1, 1, 0, 0, 0);
        }
    }
    (
        st.year as i32,
        st.month as u32,
        st.day as u32,
        st.hour as u32,
        st.minute as u32,
        st.second as u32,
    )
}

#[cfg(not(any(unix, windows)))]
fn local_parts(t: SystemTime) -> (i32, u32, u32, u32, u32, u32) {
    // Repli UTC (plateformes non prises en charge).
    let secs = t
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (
        y as i32,
        m as u32,
        d as u32,
        (rem / 3600) as u32,
        ((rem % 3600) / 60) as u32,
        (rem % 60) as u32,
    )
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn fmt_num(v: i64) -> String {
    let neg = v < 0;
    let s = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if neg {
        format!("-{}", out)
    } else {
        out
    }
}

fn fmt_date(t: SystemTime) -> String {
    let (y, m, d, _, _, _) = local_parts(t);
    format!("{} {}, {}", MONTHS[(m.clamp(1, 12) - 1) as usize], d, y)
}

fn fmt_hm(t: SystemTime) -> String {
    let (_, _, _, hh, mm, _) = local_parts(t);
    format!("{:02}:{:02}", hh, mm)
}

fn fmt_dt(t: SystemTime) -> String {
    let (y, m, d, hh, mm, _) = local_parts(t);
    format!("{:04}-{:02}-{:02}  {:02}:{:02}", y, m, d, hh, mm)
}

fn fmt_size_kb(len: u64) -> String {
    format!("{:.1} KB", len as f64 / 1024.0)
}

fn now_stamp() -> String {
    let (y, m, d, hh, mm, ss) = local_parts(SystemTime::now());
    format!("{:04}{:02}{:02}_{:02}{:02}{:02}", y, m, d, hh, mm, ss)
}

fn file_name_of(p: &Path) -> String {
    p.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default()
}

fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if !p.exists() {
        return p;
    }
    for i in 1..1000 {
        let q = dir.join(format!("{}-{}", i, name));
        if !q.exists() {
            return q;
        }
    }
    p
}

/// Copie de secours `<fichier>.<tag>_AAAAMMJJ_HHMMSS` à côté du fichier.
fn backup_file(path: &Path) -> Result<PathBuf, String> {
    let dir = path.parent().ok_or_else(|| "invalid path".to_string())?;
    let name = file_name_of(path);
    let bk = unique_path(dir, &format!("{}.{}_{}", name, "backup", now_stamp()));
    std::fs::copy(path, &bk).map_err(|e| e.to_string())?;
    Ok(bk)
}

/// Écrit `data` dans `path` après copie de secours.
/// Passe par un fichier temporaire puis un renommage : en cas d'échec, la sauvegarde
/// d'origine reste intacte.
fn commit_data(path: &Path, data: &[u8], tag: &str) -> Result<PathBuf, String> {
    let dir = path.parent().ok_or_else(|| "invalid path".to_string())?;
    let name = file_name_of(path);
    let bk = unique_path(dir, &format!("{}.{}_{}", name, tag, now_stamp()));
    std::fs::copy(path, &bk).map_err(|e| e.to_string())?;
    let tmp = unique_path(dir, &format!("{}.tmp", name));
    if let Err(e) = std::fs::write(&tmp, data) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.to_string());
    }
    Ok(bk)
}

fn sanitize_digits(s: &mut String, prev: &mut String, max_len: usize, max: i64) {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    let trimmed = digits.trim_start_matches('0');
    let cleaned = if trimmed.is_empty() {
        if digits.is_empty() {
            String::new()
        } else {
            "0".to_string()
        }
    } else {
        trimmed.to_string()
    };
    let ok = cleaned.len() <= max_len
        && cleaned
            .parse::<i64>()
            .map(|v| v <= max)
            .unwrap_or(true);
    if ok {
        *prev = cleaned.clone();
        *s = cleaned;
    } else {
        *s = prev.clone();
    }
}

// ---------------------------------------------------------------------------
// Découverte des sauvegardes
// ---------------------------------------------------------------------------
#[derive(Clone)]
struct Entry {
    path: PathBuf,
    profile: String,
    display: String,
    last_write: SystemTime,
    encrypted: bool,
    named: bool,
    len: u64,
}


/// Insère un espace fin après « _ » devant « j » pour que la queue du j ne touche pas le tiret bas.
fn spaced_underscore(s: &str) -> String {
    if !s.contains("_j") && !s.contains("_J") {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 8);
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        out.push(c);
        if c == '_' && matches!(it.peek(), Some('j' | 'J')) {
            out.push('\u{2009}');
        }
    }
    out
}

fn save_timestamp(sp: &Path) -> Option<SystemTime> {
    let raw = std::fs::read(sp.join("info.sii")).ok()?;
    let plain = if raw.starts_with(b"ScsC") {
        scsc::decrypt_scsc(&raw).ok()?
    } else {
        raw
    };
    let text = decode_latin1(&plain);
    for line in text.lines() {
        if let Some(rest) = line.trim_start().strip_prefix("file_time:") {
            let v: u64 = rest.trim().parse().ok()?;
            if (946_684_800..=4_102_444_800).contains(&v) {
                return Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(v));
            }
        }
    }
    None
}

/// Nom donné à la sauvegarde dans le jeu (champ `name:` de info.sii).
/// Renvoie None si le champ est vide ou absent (autosaves).
fn save_name(sp: &Path) -> Option<String> {
    let raw = std::fs::read(sp.join("info.sii")).ok()?;
    let plain = if raw.starts_with(b"ScsC") {
        scsc::decrypt_scsc(&raw).ok()?
    } else {
        raw
    };
    let text = String::from_utf8_lossy(&plain);
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("name:") {
            let v = rest.trim();
            let name = if let Some(inner) = v
                .strip_prefix('"')
                .and_then(|x| x.strip_suffix('"'))
            {
                let mut out = String::with_capacity(inner.len());
                let mut it = inner.chars();
                while let Some(c) = it.next() {
                    if c == '\\' {
                        match it.next() {
                            Some('"') => out.push('"'),
                            Some('\\') => out.push('\\'),
                            Some('n') => out.push('\n'),
                            Some('t') => out.push('\t'),
                            Some(o) => out.push(o),
                            None => out.push('\\'),
                        }
                    } else {
                        out.push(c);
                    }
                }
                out
            } else {
                v.to_string()
            };
            let name = name.trim().to_string();
            return if name.is_empty() { None } else { Some(name) };
        }
    }
    None
}

/// Dossier d'autosave du jeu (autosave, autosave_drive_3, autosave_job_1,
/// multiplayer_backup, quicksave...). Ces sauvegardes vont toujours en bas.
fn is_auto_leaf(leaf: &str) -> bool {
    let l = leaf.to_ascii_lowercase();
    l.starts_with("autosave")
        || l.starts_with("multiplayer")
        || l.starts_with("quicksave")
        || l.starts_with("quick_save")
        || l.starts_with("recovery")
}

fn find_saves(dirs: &[PathBuf]) -> Vec<Entry> {
    let mut out = Vec::new();
    // Un même fichier peut être vu par plusieurs chemins (liens symboliques) : une seule entrée.
    let mut seen: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        let profiles = dir.join("profiles");
        let Ok(rd) = std::fs::read_dir(&profiles) else {
            continue;
        };
        for prof in rd.flatten() {
            let ppath = prof.path();
            if !ppath.is_dir() {
                continue;
            }
            let pname = prof.file_name().to_string_lossy().to_string();
            let Ok(srd) = std::fs::read_dir(ppath.join("save")) else {
                continue;
            };
            for sv in srd.flatten() {
                let sp = sv.path();
                let gs = sp.join("game.sii");
                if !sp.is_dir() || !gs.is_file() {
                    continue;
                }
                let key = std::fs::canonicalize(&gs).unwrap_or_else(|_| gs.clone());
                if seen.contains(&key) {
                    continue;
                }
                seen.push(key);
                let Ok(md) = std::fs::metadata(&gs) else {
                    continue;
                };
                let encrypted = std::fs::read(&gs)
                    .map(|b| !b.starts_with(b"SiiNunit"))
                    .unwrap_or(false);
                let leaf = sv.file_name().to_string_lossy().to_string();
                let saved_at = save_timestamp(&sp)
                    .or_else(|| {
                        std::fs::metadata(sp.join("info.sii"))
                            .and_then(|m| m.modified())
                            .ok()
                    })
                    .unwrap_or_else(|| md.modified().unwrap_or(SystemTime::UNIX_EPOCH));
                let named = save_name(&sp);
                let auto = is_auto_leaf(&leaf);
                out.push(Entry {
                    path: gs,
                    display: named
                        .clone()
                        .unwrap_or_else(|| spaced_underscore(&leaf)),
                    profile: pname.clone(),
                    last_write: saved_at,
                    encrypted,
                    named: named.is_some() && !auto,
                    len: md.len(),
                });
            }
        }
    }
    // Les sauvegardes nommées par le joueur d'abord, puis les autosaves ; les plus récentes en tête.
    out.sort_by(|a, b| {
        b.named
            .cmp(&a.named)
            .then_with(|| b.last_write.cmp(&a.last_write))
    });
    out
}

// ---------------------------------------------------------------------------
// Application
// ---------------------------------------------------------------------------
#[derive(Clone, Copy)]
enum Act {
    Tab(usize),
    Scan,
    Select(usize),
    ApplyMoney,
    ApplyLevel,
    UnlockMap,
    SkillBar(usize, usize),
    SaveSkills,
    ApplyPoints,
    GarageRow(usize),
    GarageAll,
    BuyGarages,
    BuyAllGarages,
    GarageSize(bool),
    Enlarge,
    ToggleDev,
    ToggleConsole,
    SaveConfig,
    OpenFolder,
}

struct App {
    tex: Tex,
    w: f32,
    h: f32,
    tab: usize,
    entries: Vec<Entry>,
    current: Option<usize>,
    state: Option<SaveState>,
    list_top: usize,
    list_accum: f32,
    gar_scroll: usize,
    gar_accum: f32,
    status: String,
    status_err: bool,
    hdr_title: String,
    hdr_sub: String,
    money_input: String,
    money_prev: String,
    level_input: String,
    level_prev: String,
    bars: [i32; 6],
    points_input: String,
    points_prev: String,
    gar_checks: Vec<bool>,
    gar_buy_large: bool,
    tg_dev: bool,
    tg_console: bool,
    cfg_dir: Option<PathBuf>,
    dirs: Vec<PathBuf>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let tex = Tex::new(&cc.egui_ctx);
        let mut app = App {
            tex,
            w: 1140.0,
            h: 752.0,
            tab: 0,
            entries: Vec::new(),
            current: None,
            state: None,
            list_top: 0,
            list_accum: 0.0,
            gar_scroll: 0,
            gar_accum: 0.0,
            status: String::new(),
            status_err: false,
            hdr_title: String::new(),
            hdr_sub: String::new(),
            money_input: String::new(),
            money_prev: String::new(),
            level_input: String::new(),
            level_prev: String::new(),
            bars: [0; 6],
            points_input: String::new(),
            points_prev: String::new(),
            gar_checks: Vec::new(),
            gar_buy_large: false,
            tg_dev: false,
            tg_console: false,
            cfg_dir: None,
            dirs: Vec::new(),
        };
        app.scan();
        app
    }

    // --- Logique métier -----------------------------------------------------

    fn scan(&mut self) {
        self.dirs = paths::game_dirs();
        self.entries = find_saves(&self.dirs);
        self.list_top = 0;
        self.list_accum = 0.0;
        self.current = None;
        self.state = None;
        self.load_config();
        if self.entries.is_empty() {
            self.hdr_title = "No save".to_string();
            self.hdr_sub = "Launch ETS2 once, then click Refresh.".to_string();
            self.status = if self.dirs.is_empty() {
                "Euro Truck Simulator 2 folder not found. Play ETS2 once, then click Refresh.".to_string()
            } else {
                let first = self.dirs[0].display();
                if self.dirs.len() > 1 {
                    let more = self.dirs.len() - 1;
                    format!(
                        "No saves found in {} (+{} other folder{}).",
                        first,
                        more,
                        if more > 1 { "s" } else { "" }
                    )
                } else {
                    format!("No saves found in {}.", first)
                }
            };
            self.status_err = true;
        } else {
            self.select(0);
            if !self.status_err {
                self.status = format!(
                    "{} save{} found. {}",
                    self.entries.len(),
                    if self.entries.len() > 1 { "s" } else { "" },
                    self.status
                );
            }
        }
    }

    fn select(&mut self, i: usize) {
        self.current = Some(i);
        self.list_accum = 0.0;
        self.load_current();
    }

    fn fail(&mut self, msg: String) {
        self.status = msg;
        self.status_err = true;
    }

    fn load_current(&mut self) {
        let Some(i) = self.current else { return };
        let Some(e) = self.entries.get(i).cloned() else {
            return;
        };
        let path = e.path.clone();
        self.state = None;
        self.hdr_title = e.display.clone();
        self.hdr_sub = format!(
            "Profile {}  ·  {}  ·  {}",
            spaced_underscore(&e.profile),
            fmt_date(e.last_write),
            fmt_hm(e.last_write)
        );
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(err) => {
                self.fail(format!("Cannot read file: {}", err));
                return;
            }
        };
        let mut note: Option<String> = None;
        // Contenu texte à réécrire dans game.sii (déchiffré ou converti depuis le binaire).
        let mut rewritten: Option<(Vec<u8>, &'static str, &'static str)> = None;
        let text: String = if bytes.starts_with(b"SiiNunit") {
            decode_latin1(&bytes)
        } else if bytes.starts_with(b"ScsC") || bytes.starts_with(b"BSII") {
            let from_scsc = bytes.starts_with(b"ScsC");
            let plain: Vec<u8> = if from_scsc {
                match scsc::decrypt_scsc(&bytes) {
                    Ok(p) => p,
                    Err(err) => {
                        self.fail(err);
                        return;
                    }
                }
            } else {
                bytes.clone()
            };
            let tag = if from_scsc { "decrypted" } else { "binary" };
            let label = if from_scsc {
                "Save decrypted"
            } else {
                "Binary save converted"
            };
            if plain.starts_with(b"SiiNunit") {
                rewritten = Some((plain.clone(), tag, label));
                decode_latin1(&plain)
            } else if plain.starts_with(b"BSII") {
                // Le jeu relit game.sii en texte SiiNunit : on l'écrit tel quel.
                match bsii::to_text(&plain) {
                    Ok(converted) => {
                        rewritten = Some((converted.clone(), tag, label));
                        decode_latin1(&converted)
                    }
                    Err(err) => {
                        self.fail(format!("Unreadable binary save: {}", err));
                        return;
                    }
                }
            } else {
                self.fail("Save file not recognized.".into());
                return;
            }
        } else {
            self.fail("Save file not recognized.".into());
            return;
        };
        if let Some((new_bytes, tag, label)) = rewritten {
            let dir = path.parent().map(|p| p.to_path_buf());
            let name = file_name_of(&path);
            let bk = dir
                .as_ref()
                .map(|d| unique_path(d, &format!("{}.{}_{}", name, tag, now_stamp())));
            let res = match (&bk, &dir) {
                (Some(bk), Some(_)) => std::fs::copy(&path, bk)
                    .and_then(|_| std::fs::write(&path, &new_bytes))
                    .map(|_| bk.clone())
                    .map_err(|er| er.to_string()),
                _ => Err("invalid path".to_string()),
            };
            match res {
                Ok(bk) => {
                    note = Some(format!("{} · backup copy: {}", label, file_name_of(&bk)));
                    if let Some(ent) = self.entries.get_mut(i) {
                        ent.encrypted = false;
                        ent.len = new_bytes.len() as u64;
                    }
                }
                Err(err) => {
                    self.fail(format!("Write failed: {}", err));
                    return;
                }
            }
        }
        let mut st = SaveState::new(path, text);
        st.parse();
        self.snapshot_from(&st);
        self.state = Some(st);
        self.status = note.unwrap_or_else(|| "Save loaded.".to_string());
        self.status_err = false;
    }

    fn snapshot_from(&mut self, st: &SaveState) {
        self.money_input = st.money.to_string();
        self.money_prev = self.money_input.clone();
        self.level_input = st.level.to_string();
        self.level_prev = self.level_input.clone();
        self.bars = st.skill_values;
        self.points_input = st.points_left.to_string();
        self.points_prev = self.points_input.clone();
        self.gar_checks = vec![false; st.garages.len()];
        self.gar_scroll = 0;
        self.gar_accum = 0.0;
    }

    fn refresh_inputs(&mut self) {
        let snap = self.state.as_ref().map(|st| {
            (
                st.money,
                st.level,
                st.skill_values,
                st.garages.len(),
                st.points_left,
            )
        });
        if let Some((m, l, b, gn, pl)) = snap {
            self.money_input = m.to_string();
            self.money_prev = self.money_input.clone();
            self.level_input = l.to_string();
            self.level_prev = self.level_input.clone();
            self.bars = b;
            self.points_input = pl.to_string();
            self.points_prev = self.points_input.clone();
            if self.gar_checks.len() != gn {
                self.gar_checks = vec![false; gn];
            }
        }
    }

    fn commit(&mut self, ok_msg: &str) {
        let Some(path) = self.state.as_ref().map(|st| st.path.clone()) else {
            return;
        };
        let Some(st) = self.state.as_ref() else {
            return;
        };
        // Toujours du texte SiiNunit : le jeu relit ce format directement.
        let payload = encode_latin1(&st.text);
        let bk = commit_data(&path, &payload, "backup");
        match bk {
            Ok(bk) => {
                self.status = format!("{} · backup copy: {}", ok_msg, file_name_of(&bk));
                self.status_err = false;
                let len = payload.len() as u64;
                if let Some(i) = self.current {
                    if let Some(e) = self.entries.get_mut(i) {
                        e.encrypted = false;
                        e.len = len;
                    }
                }
                self.refresh_inputs();
            }
            Err(err) => {
                self.fail(format!("Write failed: {}", err));
            }
        }
    }

    fn guard_running(&mut self) -> bool {
        if paths::game_running() {
            self.fail(
                "Close Euro Truck Simulator 2 before you change the save.".to_string(),
            );
            return false;
        }
        true
    }

    fn apply_money(&mut self) {
        if !self.guard_running() {
            return;
        }
        let v: i64 = match self.money_input.parse() {
            Ok(v) if (0..=MAX_MONEY).contains(&v) => v,
            _ => {
                self.fail("Invalid amount (0 to 2,000,000,000).".to_string());
                return;
            }
        };
        let res = match self.state.as_mut() {
            Some(st) => st.set_money(v),
            None => return,
        };
        if let Err(err) = res {
            self.fail(err);
            return;
        }
        self.commit(&format!("Money saved: €{}", fmt_num(v)));
    }

    fn apply_level(&mut self) {
        if !self.guard_running() {
            return;
        }
        let v: i32 = match self.level_input.parse() {
            Ok(v) if (0..=150).contains(&v) => v,
            _ => {
                self.fail("Invalid level (0 to 150).".to_string());
                return;
            }
        };
        let res = match self.state.as_mut() {
            Some(st) => st.set_level(v),
            None => return,
        };
        if let Err(err) = res {
            self.fail(err);
            return;
        }
        self.commit(&format!("Level saved: {} / 150", v));
    }

    fn apply_unlock_map(&mut self) {
        if !self.guard_running() {
            return;
        }
        let res = match self.state.as_mut() {
            Some(st) => st.unlock_map(),
            None => return,
        };
        match res {
            Ok(r) if r.cities + r.dealers + r.agencies > 0 => {
                let msg = format!(
                    "Map unlocked: {} {}, {} {}, {} {}",
                    r.cities,
                    if r.cities == 1 { "city" } else { "cities" },
                    r.dealers,
                    if r.dealers == 1 { "dealer" } else { "dealers" },
                    r.agencies,
                    if r.agencies == 1 { "agency" } else { "agencies" },
                );
                self.commit(&msg);
            }
            Ok(_) => {
                self.status = "The whole map is already unlocked.".to_string();
                self.status_err = false;
            }
            Err(err) => self.fail(err),
        }
    }

    fn apply_skills(&mut self) {
        if !self.guard_running() {
            return;
        }
        let bars = self.bars;
        let res = match self.state.as_mut() {
            Some(st) => st.set_skills(&bars),
            None => return,
        };
        if let Err(err) = res {
            self.fail(err);
            return;
        }
        self.commit("Skills saved");
    }

    fn apply_points(&mut self) {
        if !self.guard_running() {
            return;
        }
        let v: i32 = match self.points_input.trim().parse() {
            Ok(v) if (0..=150).contains(&v) => v,
            _ => {
                self.fail("Invalid number of points (0 to 150).".to_string());
                return;
            }
        };
        let res = match self.state.as_mut() {
            Some(st) => st.set_points_left(v),
            None => return,
        };
        if let Err(err) = res {
            self.fail(err);
            return;
        }
        self.commit(&format!("Left skill points saved: {}", v));
    }

    fn apply_buy(&mut self) {
        if !self.guard_running() {
            return;
        }
        let mut ids: Vec<String> = Vec::new();
        if let Some(st) = self.state.as_ref() {
            for (i, g) in st.garages.iter().enumerate() {
                if !g.owned && self.gar_checks.get(i).copied().unwrap_or(false) {
                    ids.push(g.id.clone());
                }
            }
        }
        if ids.is_empty() {
            self.fail("Select at least one garage to buy.".to_string());
            return;
        }
        self.buy_ids(ids);
    }

    fn apply_buy_all(&mut self) {
        if !self.guard_running() {
            return;
        }
        let ids: Vec<String> = self
            .state
            .as_ref()
            .map(|st| {
                st.garages
                    .iter()
                    .filter(|g| !g.owned)
                    .map(|g| g.id.clone())
                    .collect()
            })
            .unwrap_or_default();
        if ids.is_empty() {
            self.status = "You already own all garages.".to_string();
            self.status_err = false;
            return;
        }
        self.buy_ids(ids);
    }

    fn buy_ids(&mut self, ids: Vec<String>) {
        let large = self.gar_buy_large;
        let res = match self.state.as_mut() {
            Some(st) => st.buy_garages(&ids, large),
            None => return,
        };
        match res {
            Ok(n) if n > 0 => {
                let msg = format!(
                    "{} garage{} bought ({})",
                    n,
                    if n > 1 { "s" } else { "" },
                    if large { "large · 5 slots" } else { "small · 3 slots" }
                );
                self.gar_checks.iter_mut().for_each(|c| *c = false);
                self.commit(&msg);
            }
            Ok(_) => {
                self.status = "No garage to buy.".to_string();
                self.status_err = false;
            }
            Err(err) => self.fail(err),
        }
    }

    fn apply_garages(&mut self) {
        if !self.guard_running() {
            return;
        }
        let mut ids: Vec<String> = Vec::new();
        if let Some(st) = self.state.as_ref() {
            for (i, g) in st.garages.iter().enumerate() {
                if g.owned && !g.large && self.gar_checks.get(i).copied().unwrap_or(false) {
                    ids.push(g.id.clone());
                }
            }
        }
        if ids.is_empty() {
            self.fail("Select at least one garage to enlarge.".to_string());
            return;
        }
        let res = match self.state.as_mut() {
            Some(st) => st.enlarge_garages(&ids, false),
            None => return,
        };
        match res {
            Ok(n) if n > 0 => self.commit(&format!(
                "{} garage{} enlarged",
                n,
                if n > 1 { "s" } else { "" }
            )),
            Ok(_) => {
                self.status = "No garage to enlarge.".to_string();
                self.status_err = false;
            }
            Err(err) => self.fail(err),
        }
    }

    fn load_config(&mut self) {
        self.cfg_dir = paths::config_dir();
        self.tg_dev = false;
        self.tg_console = false;
        let Some(dir) = self.cfg_dir.clone() else {
            return;
        };
        let Ok(bytes) = std::fs::read(dir.join("config.cfg")) else {
            return;
        };
        let text = decode_latin1(&bytes);
        for (key, dst) in [("g_developer", 0), ("g_console", 1)] {
            let re = Regex::new(&format!(r#"(?m)^\s*uset\s+{}\s+"([^"]*)""#, key)).unwrap();
            if let Some(c) = re.captures(&text) {
                let on = &c[1] == "1";
                if dst == 0 {
                    self.tg_dev = on;
                } else {
                    self.tg_console = on;
                }
            }
        }
    }

    fn apply_config(&mut self) {
        let Some(dir) = self.cfg_dir.clone() else {
            self.fail("config.cfg not found (run ETS2 at least once).".to_string());
            return;
        };
        if !self.guard_running() {
            return;
        }
        let p = dir.join("config.cfg");
        let Ok(bytes) = std::fs::read(&p) else {
            self.fail("Cannot read config.cfg.".to_string());
            return;
        };
        let mut text = decode_latin1(&bytes);
        let mut changed = 0;
        for (key, on) in [("g_developer", self.tg_dev), ("g_console", self.tg_console)] {
            let val = if on { "1" } else { "0" };
            let re =
                Regex::new(&format!(r#"(?m)^(\s*uset\s+{}\s+")[^"]*(")"#, key)).unwrap();
            if re.is_match(&text) {
                if let Some(c) = re.captures(&text) {
                    if &c[1] != val {
                        changed += 1;
                    }
                }
                text = re
                    .replacen(&text, 1, format!("${{1}}{}${{2}}", val))
                    .into_owned();
            } else {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&format!("uset {} \"{}\"\n", key, val));
                changed += 1;
            }
        }
        if changed == 0 {
            self.status = "No changes to save.".to_string();
            self.status_err = false;
            return;
        }
        let res = backup_file(&p).and_then(|bk| {
            std::fs::write(&p, encode_latin1(&text))
                .map(|_| bk)
                .map_err(|e| e.to_string())
        });
        match res {
            Ok(bk) => {
                self.status = format!(
                    "Settings saved · backup copy: {}",
                    file_name_of(&bk)
                );
                self.status_err = false;
            }
            Err(err) => self.fail(format!("Write failed: {}", err)),
        }
    }

    fn list_bottom(&self) -> f32 {
        self.h - STATUS_H - 22.0 - 42.0 - 10.0
    }

    fn list_scroll_by(&mut self, d: i32) {
        let max_top = self.entries.len().saturating_sub(self.visible_slots());
        self.list_top = (self.list_top as i32 + d).clamp(0, max_top as i32) as usize;
    }

    fn visible_slots(&self) -> usize {
        let usable = self.list_bottom() - LIST_TOP;
        (((usable + (ITEM_PITCH - ITEM_H)) / ITEM_PITCH).floor()).max(1.0) as usize
    }

    fn apply_action(&mut self, a: Act) {
        match a {
            Act::Tab(i) => {
                self.tab = i;
                self.gar_accum = 0.0;
            }
            Act::Scan => self.scan(),
            Act::Select(i) => self.select(i),
            Act::ApplyMoney => self.apply_money(),
            Act::ApplyLevel => self.apply_level(),
            Act::UnlockMap => self.apply_unlock_map(),
            Act::SkillBar(i, j) => {
                let j = j as i32;
                self.bars[i] = if self.bars[i] == j + 1 { j } else { j + 1 };
                // Each click saves the skills at once and opens the Skills
                // screen in the game; the level stays as it was.
                self.apply_skills();
            }
            Act::SaveSkills => self.apply_skills(),
            Act::ApplyPoints => self.apply_points(),
            Act::GarageRow(i) => {
                let ok = self
                    .state
                    .as_ref()
                    .and_then(|s| s.garages.get(i))
                    .map_or(false, |g| !g.large);
                if ok {
                    if let Some(c) = self.gar_checks.get_mut(i) {
                        *c = !*c;
                    }
                }
            }
            Act::GarageAll => {
                let eligible: Vec<usize> = self
                    .state
                    .as_ref()
                    .map(|s| {
                        s.garages
                            .iter()
                            .enumerate()
                            .filter(|(_, g)| !g.large)
                            .map(|(i, _)| i)
                            .collect()
                    })
                    .unwrap_or_default();
                let all_on = !eligible.is_empty()
                    && eligible
                        .iter()
                        .all(|&i| self.gar_checks.get(i).copied().unwrap_or(false));
                for i in eligible {
                    if let Some(c) = self.gar_checks.get_mut(i) {
                        *c = !all_on;
                    }
                }
            }
            Act::BuyGarages => self.apply_buy(),
            Act::BuyAllGarages => self.apply_buy_all(),
            Act::GarageSize(large) => self.gar_buy_large = large,
            Act::Enlarge => self.apply_garages(),
            Act::ToggleDev => self.tg_dev = !self.tg_dev,
            Act::ToggleConsole => self.tg_console = !self.tg_console,
            Act::SaveConfig => self.apply_config(),
            Act::OpenFolder => {
                let dir = self
                    .dirs
                    .first()
                    .cloned()
                    .or_else(paths::config_dir)
                    .or_else(|| std::env::var_os("HOME").map(PathBuf::from));
                if let Some(d) = dir {
                    if paths::open_folder(&d) {
                        self.status = format!("Folder opened: {}", d.display());
                        self.status_err = false;
                    } else {
                        self.fail("Cannot open the file manager.".to_string());
                    }
                }
            }
        }
    }

    // --- Utilitaires de dessin ----------------------------------------------

    fn text_w(p: &Painter, text: &str, size: f32, is_bold: bool) -> f32 {
        let font = if is_bold { bold(size) } else { prop(size) };
        p.layout_no_wrap(text.to_string(), font, Color32::WHITE)
            .size()
            .x
    }

    fn fit(p: &Painter, text: &str, size: f32, is_bold: bool, maxw: f32) -> String {
        if Self::text_w(p, text, size, is_bold) <= maxw {
            return text.to_string();
        }
        let mut s = text.to_string();
        loop {
            s.pop();
            while s.ends_with(' ') {
                s.pop();
            }
            let t = format!("{}…", s);
            if s.is_empty() || Self::text_w(p, &t, size, is_bold) <= maxw {
                return t;
            }
        }
    }

    fn hov(ui: &egui::Ui, r: Rect) -> bool {
        ui.ctx()
            .pointer_hover_pos()
            .map_or(false, |q| r.contains(q))
    }

    fn wheel_delta(ui: &egui::Ui, area: Rect) -> f32 {
        match ui.ctx().pointer_hover_pos() {
            Some(q) if !area.contains(q) => 0.0,
            _ => ui.input(|i| i.raw_scroll_delta.y),
        }
    }

    fn hit(ui: &egui::Ui, r: Rect) -> bool {
        ui.interact(
            r,
            egui::Id::new((
                "etssetools-hit",
                r.min.x.to_bits(),
                r.min.y.to_bits(),
                r.width().to_bits(),
                r.height().to_bits(),
            )),
            egui::Sense::click(),
        )
        .clicked()
    }

    fn paint_bg(p: &Painter, o: Pos2, w: f32, h: f32) {
        p.rect_filled(Rect::from_min_size(o, Vec2::new(w, h)), 0.0, BG);
    }

    // --- Dessin -------------------------------------------------------------

    fn draw(&mut self, ui: &mut egui::Ui) {
        let full = ui.available_rect_before_wrap();
        let o = full.min;
        self.w = full.width();
        self.h = full.height();
        let p = ui.painter().clone();
        let bgp = p.with_clip_rect(full);
        Self::paint_bg(&bgp, o, self.w, self.h);
        let mut act: Option<Act> = None;
        self.draw_title(ui, &p, o, &mut act);
        self.draw_sidebar(ui, &p, o, &mut act);
        let clip = Rect::from_min_max(
            o + Vec2::new(SIDEBAR_W, TITLE_H),
            o + Vec2::new(self.w, self.h - STATUS_H),
        );
        let cp = p.with_clip_rect(clip);
        self.draw_banner(&cp, o, CONTENT_X, self.w - CONTENT_R - CONTENT_X);
        match self.tab {
            0 => self.draw_profil(ui, &cp, o, &mut act),
            1 => self.draw_skills(ui, &cp, o, &mut act),
            2 => self.draw_garages(ui, &cp, o, &mut act),
            _ => self.draw_settings(ui, &cp, o, &mut act),
        }
        self.draw_status(&p, o);
        self.draw_help_tip(ui, &p, o);
        if let Some(a) = act {
            self.apply_action(a);
        }
    }

    fn draw_title(&self, ui: &egui::Ui, p: &Painter, o: Pos2, act: &mut Option<Act>) {
        let w = self.w;
        p.rect_filled(Rect::from_min_size(o, Vec2::new(w, TITLE_H)), 0.0, CHROME);
        p.line_segment(
            [o + Vec2::new(0.0, TITLE_H), o + Vec2::new(w, TITLE_H)],
            Stroke::new(1.0_f32, LINE),
        );
        // Barre de titre déplaçable (double-clic : agrandir/réduire)
        let drag = Rect::from_min_max(o, o + Vec2::new(w - 150.0, TITLE_H));
        let resp = ui.interact(
            drag,
            egui::Id::new("etssetools-titlebar"),
            egui::Sense::click_and_drag(),
        );
        if resp.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if resp.double_clicked() {
            let max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!max));
        }        // Logo
        p.image(
            self.tex.logo.id(),
            Rect::from_min_size(o + Vec2::new(22.0, 5.5), Vec2::new(196.0, 60.0)),
            uv(),
            Color32::WHITE,
        );
        // Version de l'application
        let vlabel = format!("v{}", APP_VERSION);
        let vw = Self::text_w(p, &vlabel, 11.5, true) + 18.0;
        let vr = Rect::from_min_size(o + Vec2::new(226.0, 25.5), Vec2::new(vw, 20.0));
        p.rect_filled(vr, 10.0, BTN_BG);
        p.text(
            vr.center(),
            Align2::CENTER_CENTER,
            &vlabel,
            bold(11.5),
            TEXT_DIM,
        );
        // Onglets
        let labels = ["Profile", "Skills", "Garages", "Settings"];
        let mut widths = [0.0f32; 4];
        let mut total = 0.0f32;
        for i in 0..4 {
            widths[i] = 12.0 + 21.0 + 8.0 + Self::text_w(p, labels[i], 14.0, true) + 15.0;
            total += widths[i] + if i < 3 { 4.0 } else { 0.0 };
        }
        let mut tx = ((w - total) / 2.0 + 65.0).max(160.0);
        let ty = 14.0;
        for i in 0..4 {
            let tr = Rect::from_min_size(o + Vec2::new(tx, ty), Vec2::new(widths[i], 46.0));
            let active = self.tab == i;
            let hover = !active && Self::hov(ui, tr);
            if active {
                p.rect_filled(tr, 12.0, ACCENT_SOFT);
                p.rect_stroke(tr, 12.0, Stroke::new(1.0_f32, ACCENT));
            } else if hover {
                p.rect_filled(tr, 12.0, CARD_HOVER);
            }
            let tint = if active {
                ACCENT
            } else if hover {
                TEXT
            } else {
                TEXT_DIM
            };
            let ti = if active { 2 } else if hover { 1 } else { 0 };
            p.image(
                self.tex.tabs[i][ti].id(),
                Rect::from_min_size(tr.min + Vec2::new(12.0, 12.5), Vec2::new(21.0, 21.0)),
                uv(),
                Color32::WHITE,
            );
            let font = if active { bold(14.0) } else { prop(14.0) };
            p.text(
                tr.min + Vec2::new(41.0, 23.0),
                Align2::LEFT_CENTER,
                labels[i],
                font,
                tint,
            );
            if !active && Self::hit(ui, tr) {
                *act = Some(Act::Tab(i));
            }
            tx += widths[i] + 4.0;
        }

        // Bouton d'aide « i » à droite de Paramètres
        let ich = self.info_center(p, o);
        let ih = Self::hov(ui, Self::info_zone(ich));
        let icol = if ih { ACCENT } else { TEXT_DIM };
        p.circle_stroke(ich, 9.5, Stroke::new(1.5_f32, icol));
        // « i » dessiné au centre exact du cercle
        p.circle_filled(Pos2::new(ich.x, ich.y - 4.1), 1.25, icol);
        p.line_segment(
            [Pos2::new(ich.x, ich.y - 1.1), Pos2::new(ich.x, ich.y + 4.3)],
            Stroke::new(1.9_f32, icol),
        );

        // Boutons de fenêtre
        let controls: [(usize, f32); 3] = [
            (0, w - 116.0),
            (1, w - 80.0),
            (2, w - 44.0),
        ];
        for (kind, x) in controls {
            let br = Rect::from_min_size(o + Vec2::new(x, 15.0), Vec2::new(36.0, 40.0));
            let bh = Self::hov(ui, br);
            if bh {
                let bg = if kind == 2 {
                    Color32::from_rgb(190, 64, 74)
                } else {
                    CARD_HOVER
                };
                p.rect_filled(br, 8.0, bg);
            }
            let col = if bh && kind == 2 { TEXT } else { TEXT_DIM };
            let c = br.center();
            let st = Stroke::new(1.6_f32, col);
            match kind {
                0 => {
                    p.line_segment(
                        [Pos2::new(c.x - 6.0, c.y), Pos2::new(c.x + 6.0, c.y)],
                        st,
                    );
                }
                1 => {
                    let sq = Rect::from_center_size(c, Vec2::new(11.0, 11.0));
                    p.rect_stroke(sq, 1.0, st);
                }
                _ => {
                    let d = 5.5;
                    p.line_segment(
                        [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                        st,
                    );
                    p.line_segment(
                        [Pos2::new(c.x - d, c.y + d), Pos2::new(c.x + d, c.y - d)],
                        st,
                    );
                }
            }
            if Self::hit(ui, br) {
                match kind {
                    0 => ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true)),
                    1 => {
                        let max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
                        ui.ctx()
                            .send_viewport_cmd(ViewportCommand::Maximized(!max));
                    }
                    _ => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
                }
            }
        }
    }

    /// Centre du bouton d'aide « i », juste à droite de l'onglet Paramètres.
    fn info_center(&self, p: &Painter, o: Pos2) -> Pos2 {
        let labels = ["Profile", "Skills", "Garages", "Settings"];
        let mut total = 0.0f32;
        for i in 0..4 {
            total += 12.0 + 21.0 + 8.0 + Self::text_w(p, labels[i], 14.0, true) + 15.0;
            if i < 3 {
                total += 4.0;
            }
        }
        let tx = ((self.w - total) / 2.0 + 65.0).max(160.0) + total;
        Pos2::new(o.x + tx + 16.0, o.y + 14.0 + 23.0)
    }

    fn info_zone(c: Pos2) -> Rect {
        Rect::from_center_size(c, Vec2::new(28.0, 28.0))
    }

    /// Bulle d'aide affichée au survol du « i » ; se ferme dès que la souris sort.
    fn draw_help_tip(&self, ui: &egui::Ui, p: &Painter, o: Pos2) {
        let ich = self.info_center(p, o);
        if !Self::hov(ui, Self::info_zone(ich)) {
            return;
        }
        let title = "How to use ETS-SE Tools";
        let lines = [
            "1. Start ETS2, complete your first job, then close the game.",
            "2. Keep the game closed while you use ETS-SE Tools.",
            "3. Open ETS-SE Tools and pick your save in the list on the left.",
            "4. Change your profile, your skills or your garages.",
            "5. Click the save button, then start ETS2 again: the changed save loads as a normal save.",
            "A backup copy is created automatically before each change.",
        ];
        let wrap = 410.0f32;
        let tg = p.layout(title.to_string(), bold(14.5), TEXT, wrap);
        let mut gals = Vec::new();
        let mut cw = tg.size().x;
        for l in lines {
            let g = p.layout(l.to_string(), prop(12.5), TEXT_DIM, wrap);
            cw = cw.max(g.size().x);
            gals.push(g);
        }
        let pad = 16.0;
        let th = tg.size().y;
        let mut body_h = 0.0;
        for g in &gals {
            body_h += g.size().y + 6.0;
        }
        let w = cw + pad * 2.0;
        let h = pad + th + 10.0 + body_h - 6.0 + pad;
        let x = (ich.x - w / 2.0)
            .max(o.x + 8.0)
            .min(o.x + self.w - w - 8.0);
        let y = ich.y + 26.0;
        let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
        p.rect_filled(rect, 12.0, CARD);
        p.rect_stroke(rect, 12.0, Stroke::new(1.0_f32, ACCENT_BORDER));
        p.galley(Pos2::new(x + pad, y + pad), tg, TEXT);
        let mut cy = y + pad + th + 10.0;
        for g in gals {
            let gh = g.size().y;
            p.galley(Pos2::new(x + pad, cy), g, TEXT_DIM);
            cy += gh + 6.0;
        }
    }

    fn draw_sidebar(&mut self, ui: &egui::Ui, p: &Painter, o: Pos2, act: &mut Option<Act>) {
        let y_end = self.h - STATUS_H;
        let r = Rect::from_min_max(
            o + Vec2::new(0.0, TITLE_H),
            o + Vec2::new(SIDEBAR_W, y_end),
        );
        let sp = p.with_clip_rect(r);
        sp.rect_filled(r, 0.0, CHROME);
        sp.line_segment(
            [r.right_top() - Vec2::new(1.0, 0.0), r.right_bottom() - Vec2::new(1.0, 0.0)],
            Stroke::new(1.0_f32, LINE),
        );
        sp.text(
            o + Vec2::new(24.0, 97.0),
            Align2::LEFT_TOP,
            "Saves",
            bold(17.5),
            TEXT,
        );
        // Actualiser
        let rb = Rect::from_min_size(o + Vec2::new(225.0, 95.0), Vec2::new(32.0, 32.0));
        let rh = Self::hov(ui, rb);
        sp.rect_filled(rb, 9.0, if rh { ACCENT_SOFT } else { BTN_BG });
        sp.image(
            self.tex.refresh[rh as usize].id(),
            Rect::from_min_size(rb.min + Vec2::new(7.0, 7.0), Vec2::new(18.0, 18.0)),
            uv(),
            if rh { Color32::WHITE } else { Color32::from_white_alpha(200) },
        );
        if Self::hit(ui, rb) {
            *act = Some(Act::Scan);
        }
        // Liste
        let list_bottom = self.list_bottom();
        let area = Rect::from_min_max(
            o + Vec2::new(ITEM_X, LIST_TOP),
            o + Vec2::new(258.0, list_bottom),
        );
        {
            let d = Self::wheel_delta(ui, area);
            if d != 0.0 {
                self.list_accum += d;
                while self.list_accum <= -40.0 {
                    self.list_accum += 40.0;
                    self.list_scroll_by(1);
                }
                while self.list_accum >= 40.0 {
                    self.list_accum -= 40.0;
                    self.list_scroll_by(-1);
                }
            }
        }
        let ep = p.with_clip_rect(area.expand(2.0));
        for (i, e) in self.entries.iter().enumerate().skip(self.list_top) {
            let y = LIST_TOP + (i - self.list_top) as f32 * ITEM_PITCH;
            if y >= list_bottom {
                break;
            }
            let cr = Rect::from_min_size(o + Vec2::new(ITEM_X, y), Vec2::new(ITEM_W, ITEM_H));
            let sel = self.current == Some(i);
            let hovc = !sel && Self::hov(ui, cr);
            if sel {
                ep.rect_filled(cr, 12.0, Color32::from_rgb(39, 36, 62)); // #27243E
                ep.rect_stroke(cr, 12.0, Stroke::new(1.0_f32, ACCENT_BORDER));
            } else if hovc {
                ep.rect_filled(cr, 12.0, CARD);
            }
            let icon = if e.encrypted {
                &self.tex.lock
            } else {
                &self.tex.floppy
            };
            let ii = if sel { 1 } else { 0 };
            ep.image(
                icon[ii].id(),
                Rect::from_min_size(cr.min + Vec2::new(19.0, 23.0), Vec2::new(16.0, 16.0)),
                uv(),
                if sel || hovc {
                    Color32::WHITE
                } else {
                    Color32::from_white_alpha(215)
                },
            );
            let name = Self::fit(&ep, &e.display, 14.0, true, 158.0);
            ep.text(
                cr.min + Vec2::new(45.0, 17.0),
                Align2::LEFT_CENTER,
                name,
                bold(14.0),
                if sel { ACCENT } else { TEXT },
            );
            let date = format!("{}  ·  {}", fmt_date(e.last_write), fmt_hm(e.last_write));
            ep.text(
                cr.min + Vec2::new(45.0, 41.0),
                Align2::LEFT_CENTER,
                date,
                prop(12.0),
                if sel {
                    Color32::from_rgb(160, 163, 189)
                } else {
                    TEXT_MUTED
                },
            );
            if !sel && Self::hit(ui, cr) {
                *act = Some(Act::Select(i));
            }
        }
        if self.entries.is_empty() {
            ep.text(
                o + Vec2::new(24.0, LIST_TOP + 8.0),
                Align2::LEFT_TOP,
                "No saves found.",
                prop(13.5),
                TEXT_DIM,
            );
            ep.text(
                o + Vec2::new(24.0, LIST_TOP + 32.0),
                Align2::LEFT_TOP,
                "Launch ETS2 once, then Refresh.",
                prop(12.0),
                TEXT_MUTED,
            );
        }
        // Ouvrir un fichier
        let ob = Rect::from_min_size(
            o + Vec2::new(21.0, self.h - STATUS_H - 22.0 - 42.0),
            Vec2::new(240.0, 42.0),
        );
        let oh = Self::hov(ui, ob);
        sp.rect_filled(ob, 10.0, if oh { BTN_HOVER } else { BTN_BG });
        let label = "Open folder";
        let lw = Self::text_w(&sp, label, 13.5, true);
        let icon_w = 16.0;
        let gap = 10.0;
        let sx = ob.center().x - (icon_w + gap + lw) / 2.0;
        sp.image(
            self.tex.floppy[1].id(),
            Rect::from_min_size(Pos2::new(sx, ob.center().y - 8.0), Vec2::new(16.0, 16.0)),
            uv(),
            if oh { ACCENT_HOVER } else { ACCENT },
        );
        sp.text(
            Pos2::new(sx + icon_w + gap, ob.center().y),
            Align2::LEFT_CENTER,
            label,
            bold(13.5),
            TEXT,
        );
        if Self::hit(ui, ob) {
            *act = Some(Act::OpenFolder);
        }
    }

    fn draw_status(&self, p: &Painter, o: Pos2) {
        let y = self.h - STATUS_H;
        let r = Rect::from_min_size(o + Vec2::new(0.0, y), Vec2::new(self.w, STATUS_H));
        p.rect_filled(r, 0.0, CHROME);
        p.line_segment(
            [
                o + Vec2::new(SIDEBAR_W, y),
                o + Vec2::new(self.w, y),
            ],
            Stroke::new(1.0_f32, LINE),
        );
        let col = if self.status_err { ERR_RED } else { OK_GREEN };
        p.circle_filled(o + Vec2::new(26.0, y + 22.0), 4.0, col);
        let sp = p.with_clip_rect(Rect::from_min_max(
            o + Vec2::new(0.0, y),
            o + Vec2::new(self.w - 24.0, self.h),
        ));
        sp.text(
            o + Vec2::new(38.0, y + 22.0),
            Align2::LEFT_CENTER,
            &self.status,
            prop(13.0),
            Color32::from_rgb(176, 179, 201),
        );
    }

    // --- Onglet Profil ------------------------------------------------------

    fn draw_profil(&mut self, ui: &mut egui::Ui, p: &Painter, o: Pos2, act: &mut Option<Act>) {
        let x0 = CONTENT_X;
        let x1 = self.w - CONTENT_R;
        let cw = x1 - x0;
        // Cartes Solde / Niveau
        let gap = 15.0;
        let cardw = (cw - gap) / 2.0;
        self.draw_amount_card(
            ui,
            p,
            Rect::from_min_size(o + Vec2::new(x0, CARD_TOP), Vec2::new(cardw, CARD_H)),
            0,
            act,
        );
        self.draw_amount_card(
            ui,
            p,
            Rect::from_min_size(o + Vec2::new(x0 + cardw + gap, CARD_TOP), Vec2::new(cardw, CARD_H)),
            1,
            act,
        );
        // Carte Fichier de sauvegarde
        let fy = FILE_TOP;
        let fh = (self.h - STATUS_H - 22.0 - fy).max(120.0);
        let fr = Rect::from_min_size(o + Vec2::new(x0, fy), Vec2::new(cw, fh));
        p.rect_filled(fr, 16.0, CARD);
        p.rect_stroke(fr, 16.0, Stroke::new(1.0_f32, CARD_BORDER));
        icon_file(p, Pos2::new(fr.min.x + 36.0, fr.min.y + 44.0), 18.0, ACCENT);
        p.text(
            Pos2::new(fr.min.x + 54.0, fr.min.y + 44.0),
            Align2::LEFT_CENTER,
            "Save file",
            bold(17.0),
            TEXT,
        );
        if self.state.is_some() {
            let bw = 186.0;
            let btn = Rect::from_min_size(
                Pos2::new(x1 - 22.0 - bw, fr.min.y + 24.0),
                Vec2::new(bw, 38.0),
            );
            let bh = Self::hov(ui, btn);
            p.rect_filled(btn, 10.0, if bh { ACCENT_HOVER } else { ACCENT });
            p.text(
                btn.center(),
                Align2::CENTER_CENTER,
                "Unlock map",
                bold(13.5),
                DARK_ON_ACCENT,
            );
            if Self::hit(ui, btn) {
                *act = Some(Act::UnlockMap);
            }
        }
        if let Some(st) = &self.state {
            let rel = {
                let comps: Vec<String> = st
                    .path
                    .components()
                    .rev()
                    .take(2)
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect();
                spaced_underscore(&comps.into_iter().rev().collect::<Vec<_>>().join("\\"))
            };
            let md = std::fs::metadata(&st.path).ok();
            let size = md.as_ref().map(|m| m.len()).unwrap_or(0);
            let mtime = md.and_then(|m| m.modified().ok()).unwrap_or(SystemTime::UNIX_EPOCH);
            let col2 = x0 + cw * 0.50;
            let col3 = x0 + cw * 0.80;
            let row1 = fr.min.y + 88.0;
            let row2 = fr.min.y + 111.0;
            let cols: [(&str, String, f32, f32); 3] = [
                ("Location", rel, x0 + 26.0, col2 - 24.0),
                ("Last modified", fmt_dt(mtime), col2, col3 - 24.0),
                ("Size", fmt_size_kb(size), col3, x1 - 22.0 - col3),
            ];
            for (label, val, lx, maxw) in cols.iter() {
                p.text(
                    Pos2::new(*lx, row1),
                    Align2::LEFT_CENTER,
                    *label,
                    prop(12.5),
                    TEXT_MUTED,
                );
                let txt = Self::fit(p, val, 14.0, false, maxw.max(60.0));
                p.text(
                    Pos2::new(*lx, row2),
                    Align2::LEFT_CENTER,
                    txt,
                    prop(14.0),
                    TEXT,
                );
            }
        } else {
            p.text(
                Pos2::new(fr.min.x + 26.0, fr.min.y + 88.0),
                Align2::LEFT_CENTER,
                "No save selected.",
                prop(14.0),
                TEXT_MUTED,
            );
        }
    }

    fn draw_banner(&self, p: &Painter, o: Pos2, x0: f32, cw: f32) {
        let br = Rect::from_min_size(o + Vec2::new(x0, BANNER_TOP), Vec2::new(cw, BANNER_H));
        let bp = p.with_clip_rect(br);
        let rad = 14.0_f32;
        bp.rect_filled(br, rad, BANNER_BG);
        // Image à droite (cadrage « cover », ancrée à droite), coins arrondis
        let iw = (cw * 0.58).max(300.0);
        let ih = BANNER_H;
        let src_w = 400.0_f32;
        let src_h = 162.0_f32;
        let scale = (iw / src_w).max(ih / src_h);
        let dw = src_w * scale;
        let dh = src_h * scale;
        let img_full = Rect::from_min_size(
            Pos2::new(br.max.x - dw, br.center().y - dh / 2.0),
            Vec2::new(dw, dh),
        );
        // Partie visible de l'image, rognée aux bords du bandeau
        let vis = img_full.intersect(br);
        if vis.is_positive() {
            let u0 = (vis.min.x - img_full.min.x) / dw;
            let v0 = (vis.min.y - img_full.min.y) / dh;
            let u1 = (vis.max.x - img_full.min.x) / dw;
            let v1 = (vis.max.y - img_full.min.y) / dh;
            bp.add(Shape::Rect(egui::epaint::RectShape {
                rect: vis,
                rounding: egui::Rounding::same(rad),
                fill: Color32::WHITE,
                stroke: Stroke::NONE,
                blur_width: 0.0,
                fill_texture_id: self.tex.hero.id(),
                uv: Rect::from_min_max(Pos2::new(u0, v0), Pos2::new(u1, v1)),
            }));
        }
        // Dégradé vers la gauche : couleur du bandeau opaque -> transparent
        let grad_x0 = (br.max.x - iw).max(br.min.x);
        let grad_x1 = br.max.x - iw * 0.42;
        let right_col =
            Color32::from_rgba_unmultiplied(BANNER_BG.r(), BANNER_BG.g(), BANNER_BG.b(), 0);
        let mut mesh = egui::Mesh::default();
        for (x, col) in [(grad_x0, BANNER_BG), (grad_x1, right_col)] {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: Pos2::new(x, br.min.y),
                uv: egui::epaint::WHITE_UV,
                color: col,
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: Pos2::new(x, br.max.y),
                uv: egui::epaint::WHITE_UV,
                color: col,
            });
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 2, 1, 3]);
        bp.add(Shape::mesh(mesh));
        // Contenu texte
        icon_truck(&bp, Pos2::new(br.min.x + 31.0, br.min.y + 38.0), ACCENT);
        bp.text(
            Pos2::new(br.min.x + 53.0, br.min.y + 44.0),
            Align2::LEFT_CENTER,
            "EURO TRUCK SIMULATOR 2",
            bold(11.5),
            Color32::from_rgb(185, 178, 255),
        );
        let maxw = (cw * 0.47).max(160.0);
        let title = if self.hdr_title.is_empty() {
            "No save".to_string()
        } else {
            Self::fit(&bp, &self.hdr_title, 31.0, true, maxw)
        };
        bp.text(
            Pos2::new(br.min.x + 29.0, br.min.y + 86.0),
            Align2::LEFT_CENTER,
            title,
            bold(31.0),
            TEXT,
        );
        let sub = if self.hdr_sub.is_empty() {
            "Select a save on the left.".to_string()
        } else {
            Self::fit(&bp, &self.hdr_sub, 13.5, false, maxw)
        };
        bp.text(
            Pos2::new(br.min.x + 31.0, br.min.y + 122.0),
            Align2::LEFT_CENTER,
            sub,
            prop(13.5),
            Color32::from_rgb(169, 172, 200),
        );
    }

    fn draw_amount_card(
        &mut self,
        ui: &mut egui::Ui,
        p: &Painter,
        r: Rect,
        kind: u8,
        act: &mut Option<Act>,
    ) {
        p.rect_filled(r, 16.0, CARD);
        p.rect_stroke(r, 16.0, Stroke::new(1.0_f32, CARD_BORDER));
        let (ok, label, big, note, suffix) = if kind == 0 {
            let s = self.state.as_ref();
            let ok = s.map_or(false, |s| s.money_ok);
            let v = s.map_or(0, |s| s.money);
            (
                ok,
                "Balance",
                format!("€{}", fmt_num(v)),
                "Limit: €2,000,000,000".to_string(),
                "€",
            )
        } else {
            let s = self.state.as_ref();
            let ok = s.map_or(false, |s| s.xp_ok);
            let l = s.map_or(0, |s| s.level);
            let xp = s.map_or(0, |s| s.xp);
            (
                ok,
                "Level",
                format!("{}", l),
                format!("{} XP", fmt_num(xp)),
                "/ 150",
            )
        };
        // Pastille + icône
        let badge = Rect::from_min_size(r.min + Vec2::new(23.0, 19.0), Vec2::new(32.0, 32.0));
        p.rect_filled(badge, 9.0, ACCENT_SOFT);
        if kind == 0 {
            icon_card(p, badge.center(), 18.0, ACCENT);
        } else {
            icon_star(p, badge.center(), 18.0, ACCENT);
        }
        p.text(
            Pos2::new(r.min.x + 65.0, r.min.y + 35.0),
            Align2::LEFT_CENTER,
            label,
            bold(17.0),
            TEXT,
        );
        p.text(
            Pos2::new(r.min.x + 26.0, r.min.y + 95.0),
            Align2::LEFT_CENTER,
            &big,
            bold(30.0),
            TEXT,
        );
        p.text(
            Pos2::new(r.min.x + 26.0, r.min.y + 125.0),
            Align2::LEFT_CENTER,
            &note,
            prop(12.5),
            Color32::from_rgb(138, 141, 166),
        );
        let iy = r.min.y + 159.0;
        if !ok {
            let ir = Rect::from_min_size(
                Pos2::new(r.min.x + 23.0, iy),
                Vec2::new(r.width() - 46.0, 40.0),
            );
            p.rect_filled(ir, 10.0, INPUT_BG);
            p.rect_stroke(ir, 10.0, Stroke::new(1.0_f32, INPUT_BORDER));
            p.text(
                ir.center(),
                Align2::CENTER_CENTER,
                "Value not found in this save.",
                prop(12.5),
                TEXT_MUTED,
            );
            return;
        }
        let btn_w = 98.0;
        let input_w = (r.width() - 46.0 - 11.0 - btn_w).max(60.0);
        let ir = Rect::from_min_size(Pos2::new(r.min.x + 23.0, iy), Vec2::new(input_w, 40.0));
        p.rect_filled(ir, 10.0, INPUT_BG);
        p.rect_stroke(ir, 10.0, Stroke::new(1.0_f32, INPUT_BORDER));
        let inner = Rect::from_min_size(ir.min + Vec2::new(15.0, 8.0), Vec2::new(input_w - 58.0, 24.0));
        let changed = if kind == 0 {
            ui.put(
                inner,
                egui::TextEdit::singleline(&mut self.money_input)
                    .frame(false)
                    .font(prop(14.5))
                    .text_color(TEXT),
            )
            .changed()
        } else {
            ui.put(
                inner,
                egui::TextEdit::singleline(&mut self.level_input)
                    .frame(false)
                    .font(prop(14.5))
                    .text_color(TEXT),
            )
            .changed()
        };
        if changed {
            if kind == 0 {
                sanitize_digits(&mut self.money_input, &mut self.money_prev, 10, MAX_MONEY);
            } else {
                sanitize_digits(&mut self.level_input, &mut self.level_prev, 3, 150);
            }
        }
        p.text(
            Pos2::new(ir.max.x - 16.0, ir.center().y),
            Align2::RIGHT_CENTER,
            suffix,
            prop(13.5),
            Color32::from_rgb(156, 159, 180),
        );
        let btn = Rect::from_min_size(
            Pos2::new(r.max.x - 23.0 - btn_w, iy),
            Vec2::new(btn_w, 40.0),
        );
        let bh = Self::hov(ui, btn);
        p.rect_filled(btn, 10.0, if bh { ACCENT_HOVER } else { ACCENT });
        p.text(
            btn.center(),
            Align2::CENTER_CENTER,
                            "Apply",
            bold(13.5),
            DARK_ON_ACCENT,
        );
        if Self::hit(ui, btn) {
            *act = Some(if kind == 0 {
                Act::ApplyMoney
            } else {
                Act::ApplyLevel
            });
        }
    }

    // --- Onglet Compétences -------------------------------------------------

    fn draw_skills(&mut self, ui: &mut egui::Ui, p: &Painter, o: Pos2, act: &mut Option<Act>) {
        let x0 = CONTENT_X;
        let x1 = self.w - CONTENT_R;
        let cw = x1 - x0;
        let r = Rect::from_min_size(
            o + Vec2::new(x0, CARD_TOP),
            Vec2::new(cw, (self.h - STATUS_H - 22.0 - CARD_TOP).max(240.0)),
        );
        p.rect_filled(r, 16.0, CARD);
        p.rect_stroke(r, 16.0, Stroke::new(1.0_f32, CARD_BORDER));
        p.text(
            Pos2::new(r.min.x + 22.0, r.min.y + 33.0),
            Align2::LEFT_CENTER,
            "Driver skills",
            bold(17.5),
            TEXT,
        );
        let has_state = self.state.is_some();
        let skills_ok = self.state.as_ref().map_or(false, |s| s.skills_ok);
        let sub = if !has_state {
            "No save selected."
        } else if !skills_ok {
            "Skills unreadable in this save."
        } else {
            "Click a segment to set the level. Click it again to lower it. Spare points unlock the in-game Skills menu."
        };
        p.text(
            Pos2::new(r.min.x + 22.0, r.min.y + 57.0),
            Align2::LEFT_CENTER,
            sub,
            prop(12.5),
            if has_state && !skills_ok {
                ERR_RED
            } else {
                TEXT_MUTED
            },
        );
        let seg_w = 70.0;
        let seg_gap = 6.0;
        let seg_x0 = x0 + 276.0;
        let count_x = x1 - 22.0;
        for i in 0..6 {
            let cy = r.min.y + 95.0 + i as f32 * ROW_PITCH;
            if cy + 16.0 > r.max.y - 52.0 {
                break;
            }
            skill_icon(
                p,
                i,
                Pos2::new(r.min.x + 38.0, cy),
                16.0,
                if skills_ok || !has_state { ACCENT } else { TEXT_MUTED },
            );
            p.text(
                Pos2::new(r.min.x + 56.0, cy),
                Align2::LEFT_CENTER,
                save::SKILL_NAMES[i],
                prop(14.5),
                if skills_ok { TEXT } else { TEXT_MUTED },
            );
            for j in 0..6 {
                let cr = Rect::from_min_size(
                    Pos2::new(seg_x0 + j as f32 * (seg_w + seg_gap), cy - 10.0),
                    Vec2::new(seg_w, 20.0),
                );
                let on = j < self.bars[i] as usize;
                if on {
                    p.rect_filled(cr, 10.0, if skills_ok { ACCENT } else { ACCENT_SOFT });
                } else {
                    p.rect_filled(cr, 10.0, LINE);
                }
                if skills_ok {
                    if !on && Self::hov(ui, cr) {
                        p.rect_stroke(cr, 10.0, Stroke::new(1.0_f32, ACCENT_BORDER));
                    }
                    if Self::hit(ui, cr) {
                        *act = Some(Act::SkillBar(i, j));
                    }
                }
            }
            p.text(
                Pos2::new(count_x, cy),
                Align2::RIGHT_CENTER,
                &format!("{} / 6", self.bars[i]),
                prop(13.0),
                if skills_ok { TEXT_DIM } else { TEXT_MUTED },
            );
        }
        // Spare skill points to spend (unlocks the in-game Skills menu)
        let row_y = r.max.y - 18.0 - 40.0;
        let p_ok = has_state && skills_ok;
        let lbl_x = r.min.x + 23.0;
        p.text(
            Pos2::new(lbl_x, row_y + 20.0),
            Align2::LEFT_CENTER,
            "Points left to spend",
            prop(14.0),
            if p_ok { TEXT } else { TEXT_MUTED },
        );
        let pir = Rect::from_min_size(Pos2::new(lbl_x + 168.0, row_y), Vec2::new(70.0, 40.0));
        p.rect_filled(pir, 10.0, INPUT_BG);
        p.rect_stroke(pir, 10.0, Stroke::new(1.0_f32, INPUT_BORDER));
        if p_ok {
            let inner = Rect::from_min_size(pir.min + Vec2::new(14.0, 8.0), Vec2::new(42.0, 24.0));
            let changed = ui
                .put(
                    inner,
                    egui::TextEdit::singleline(&mut self.points_input)
                        .frame(false)
                        .font(prop(14.5))
                        .text_color(TEXT),
                )
                .changed();
            if changed {
                sanitize_digits(&mut self.points_input, &mut self.points_prev, 3, 150);
            }
        } else {
            p.text(pir.center(), Align2::CENTER_CENTER, "-", prop(14.5), TEXT_MUTED);
        }
        let pb = Rect::from_min_size(Pos2::new(pir.max.x + 10.0, row_y), Vec2::new(96.0, 40.0));
        let pbh = p_ok && Self::hov(ui, pb);
        p.rect_filled(
            pb,
            10.0,
            if !p_ok {
                BTN_DIM
            } else if pbh {
                ACCENT_HOVER
            } else {
                ACCENT
            },
        );
        p.text(
            pb.center(),
            Align2::CENTER_CENTER,
            "Save points",
            bold(13.5),
            if p_ok {
                DARK_ON_ACCENT
            } else {
                Color32::from_rgb(37, 35, 58)
            },
        );
        if p_ok && Self::hit(ui, pb) {
            *act = Some(Act::ApplyPoints);
        }
        let cur_left = self.state.as_ref().map_or(0, |s| s.points_left);
        p.text(
            Pos2::new(pb.max.x + 14.0, row_y + 20.0),
            Align2::LEFT_CENTER,
            &format!("Currently {} left", cur_left),
            prop(12.5),
            TEXT_MUTED,
        );
        // Bouton enregistrer
        let bw = 226.0;
        let btn = Rect::from_min_size(
            Pos2::new(x1 - 22.0 - bw, r.max.y - 18.0 - 40.0),
            Vec2::new(bw, 40.0),
        );
        let enabled = skills_ok;
        let bh = enabled && Self::hov(ui, btn);
        p.rect_filled(
            btn,
            10.0,
            if !enabled {
                BTN_DIM
            } else if bh {
                ACCENT_HOVER
            } else {
                ACCENT
            },
        );
        p.text(
            btn.center(),
            Align2::CENTER_CENTER,
            "Save skills",
            bold(13.5),
            if enabled {
                DARK_ON_ACCENT
            } else {
                Color32::from_rgb(37, 35, 58)
            },
        );
        if enabled && Self::hit(ui, btn) {
            *act = Some(Act::SaveSkills);
        }
    }

    // --- Onglet Garages -----------------------------------------------------

    fn draw_garages(&mut self, ui: &egui::Ui, p: &Painter, o: Pos2, act: &mut Option<Act>) {
        let x0 = CONTENT_X;
        let x1 = self.w - CONTENT_R;
        let cw = x1 - x0;
        let r = Rect::from_min_size(
            o + Vec2::new(x0, CARD_TOP),
            Vec2::new(cw, (self.h - STATUS_H - 22.0 - CARD_TOP).max(240.0)),
        );
        p.rect_filled(r, 16.0, CARD);
        p.rect_stroke(r, 16.0, Stroke::new(1.0_f32, CARD_BORDER));
        let (total, owned) = match &self.state {
            Some(s) => (
                s.garages.len(),
                s.garages.iter().filter(|g| g.owned).count(),
            ),
            None => (0, 0),
        };
        p.text(
            Pos2::new(r.min.x + 22.0, r.min.y + 33.0),
            Align2::LEFT_CENTER,
            &format!("Owned garages  ·  {} / {}", owned, total),
            bold(17.5),
            TEXT,
        );
        p.text(
            Pos2::new(r.min.x + 22.0, r.min.y + 57.0),
            Align2::LEFT_CENTER,
            "Select garages to buy or enlarge. Small garage: 3 slots, large garage: 5.",
            prop(12.5),
            TEXT_MUTED,
        );
        let eligible: Vec<usize> = self
            .state
            .as_ref()
            .map(|s| {
                s.garages
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| !g.large)
                    .map(|(i, _)| i)
                    .collect()
            })
            .unwrap_or_default();
        // Zone de liste

        let by = r.max.y - 18.0 - 40.0;
        let by1 = by - 48.0;
        let ty0 = r.min.y + 82.0;
        let ty1 = by1 - 14.0;
        let list_x0 = r.min.x + 26.0;
        let area = Rect::from_min_max(
            Pos2::new(list_x0 - 6.0, ty0),
            Pos2::new(x1 - 46.0, ty1),
        );
        let visible = (((ty1 - ty0) / ROW_PITCH).floor() as usize).max(1);
        let max_scroll = total.saturating_sub(visible);
        {
            let d = Self::wheel_delta(ui, area);
            if d != 0.0 {
                self.gar_accum += d;
                while self.gar_accum <= -40.0 {
                    self.gar_accum += 40.0;
                    self.gar_scroll = (self.gar_scroll + 1).min(max_scroll);
                }
                while self.gar_accum >= 40.0 {
                    self.gar_accum -= 40.0;
                    self.gar_scroll = self.gar_scroll.saturating_sub(1);
                }
            }
        }
        self.gar_scroll = self.gar_scroll.min(max_scroll);
        if total == 0 {
            p.text(
                Pos2::new(list_x0, ty0 + 10.0),
                Align2::LEFT_TOP,
                if self.state.is_some() {
                    "No garages in this save."
                } else {
                    "No save selected."
                },
                prop(13.5),
                TEXT_MUTED,
            );
        }
        let rowp = p.with_clip_rect(Rect::from_min_max(Pos2::new(x0, ty0), Pos2::new(x1, ty1)));
        for vis in 0..visible {
            let gi = self.gar_scroll + vis;
            let Some(st) = self.state.as_ref() else { break };
            let Some(g) = st.garages.get(gi) else { break };
            let owned_g = g.owned;
            let large_g = g.large;
            let g_status = g.status;
            let id = g.id.clone();
            let ry = ty0 + vis as f32 * ROW_PITCH + ROW_PITCH / 2.0;
            let row = Rect::from_min_size(
                Pos2::new(list_x0 - 6.0, ry - ROW_PITCH / 2.0),
                Vec2::new(x1 - 46.0 - (list_x0 - 6.0), ROW_PITCH),
            );
            if Self::hov(ui, row) && !large_g {
                rowp.rect_filled(row.shrink2(Vec2::new(0.0, 1.0)), 8.0, ROW_BG);
            }
            let cb = Rect::from_center_size(Pos2::new(list_x0 + 9.0, ry), Vec2::new(18.0, 18.0));
            let can = !large_g;
            let checked = can && self.gar_checks.get(gi).copied().unwrap_or(false);
            if checked {
                rowp.rect_filled(cb, 5.0, ACCENT);
                check_mark(&rowp, cb);
            } else {
                let bcol = if can {
                    if Self::hov(ui, cb) {
                        ACCENT_BORDER
                    } else if owned_g {
                        INPUT_BORDER
                    } else {
                        Color32::from_rgb(58, 61, 86)
                    }
                } else {
                    Color32::from_rgb(44, 47, 68)
                };
                rowp.rect_stroke(cb, 5.0, Stroke::new(1.5_f32, bcol));
            }
            let mut chars = id.chars();
            let disp: String = match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => id.clone(),
            };
            rowp.text(
                Pos2::new(list_x0 + 32.0, ry),
                Align2::LEFT_CENTER,
                &disp,
                prop(14.5),
                if owned_g { TEXT } else { TEXT_MUTED },
            );
            let (stxt, scol) = if !owned_g {
                ("Not owned", TEXT_MUTED)
            } else if large_g {
                ("Large · 5 slots", OK_GREEN)
            } else {
                match g_status {
                    2 => ("Small · 3 slots", TEXT_DIM),
                    6 | 1 => ("Mini · 1 slot", TEXT_DIM),
                    _ => ("Owned", TEXT_DIM),
                }
            };
            rowp.text(
                Pos2::new(x1 - 88.0, ry),
                Align2::RIGHT_CENTER,
                stxt,
                prop(13.0),
                scol,
            );
            if !large_g && Self::hit(ui, row) {
                *act = Some(Act::GarageRow(gi));
            }
        }
        // Boutons bas
        let sel_enlarge = eligible
            .iter()
            .filter(|&&i| {
                self.state
                    .as_ref()
                    .and_then(|s| s.garages.get(i))
                    .map_or(false, |g| g.owned)
                    && self.gar_checks.get(i).copied().unwrap_or(false)
            })
            .count();
        let sel_buy = self
            .state
            .as_ref()
            .map(|s| {
                s.garages
                    .iter()
                    .enumerate()
                    .filter(|(i, g)| {
                        !g.owned && self.gar_checks.get(*i).copied().unwrap_or(false)
                    })
                    .count()
            })
            .unwrap_or(0);
        let all_btn = Rect::from_min_size(Pos2::new(list_x0, by1), Vec2::new(112.0, 40.0));
        let ah = !eligible.is_empty() && Self::hov(ui, all_btn);
        p.rect_filled(all_btn, 10.0, if ah { BTN_HOVER } else { BTN_BG });
        p.text(
            all_btn.center(),
            Align2::CENTER_CENTER,
            "Select all",
            bold(13.5),
            if eligible.is_empty() {
                TEXT_MUTED
            } else if ah {
                TEXT
            } else {
                TEXT_DIM
            },
        );
        if !eligible.is_empty() && Self::hit(ui, all_btn) {
            *act = Some(Act::GarageAll);
        }
        // Acheter tous les garages non possédés, dans la taille choisie
        let unowned_n = self
            .state
            .as_ref()
            .map(|s| s.garages.iter().filter(|g| !g.owned).count())
            .unwrap_or(0);
        let allbuy_btn = Rect::from_min_size(Pos2::new(list_x0, by), Vec2::new(150.0, 40.0));
        let ab_on = unowned_n > 0;
        let ab_h = ab_on && Self::hov(ui, allbuy_btn);
        p.rect_filled(
            allbuy_btn,
            10.0,
            if !ab_on {
                BTN_DIM
            } else if ab_h {
                BTN_HOVER
            } else {
                BTN_BG
            },
        );
        p.text(
            allbuy_btn.center(),
            Align2::CENTER_CENTER,
            &format!("Buy all ({})", unowned_n),
            bold(13.5),
            if !ab_on {
                TEXT_MUTED
            } else if ab_h {
                TEXT
            } else {
                TEXT_DIM
            },
        );
        if ab_on && Self::hit(ui, allbuy_btn) {
            *act = Some(Act::BuyAllGarages);
        }
        let bw = 171.0;
        let btn = Rect::from_min_size(Pos2::new(x1 - 22.0 - bw, by), Vec2::new(bw, 40.0));
        let enabled = sel_enlarge > 0;
        let bh = enabled && Self::hov(ui, btn);
        p.rect_filled(
            btn,
            10.0,
            if !enabled {
                BTN_DIM
            } else if bh {
                ACCENT_HOVER
            } else {
                ACCENT
            },
        );
        p.text(
            btn.center(),
            Align2::CENTER_CENTER,
            "Enlarge selected",
            bold(13.5),
            if enabled {
                DARK_ON_ACCENT
            } else {
                Color32::from_rgb(37, 35, 58)
            },
        );
        if enabled && Self::hit(ui, btn) {
            *act = Some(Act::Enlarge);
        }
        // Acheter la sélection (petit ou grand garage)
        let buy_w = 166.0;
        let buy_btn = Rect::from_min_size(
            Pos2::new(btn.min.x - 10.0 - buy_w, by),
            Vec2::new(buy_w, 40.0),
        );
        let buy_on = sel_buy > 0;
        let buy_h = buy_on && Self::hov(ui, buy_btn);
        p.rect_filled(
            buy_btn,
            10.0,
            if !buy_on {
                BTN_DIM
            } else if buy_h {
                ACCENT_HOVER
            } else {
                ACCENT
            },
        );
        p.text(
            buy_btn.center(),
            Align2::CENTER_CENTER,
            "Buy selected",
            bold(13.5),
            if buy_on {
                DARK_ON_ACCENT
            } else {
                Color32::from_rgb(37, 35, 58)
            },
        );
        if buy_on && Self::hit(ui, buy_btn) {
            *act = Some(Act::BuyGarages);
        }
        // Taille des garages achetés : petit (3 places) ou grand (5 places)
        let seg_w = 100.0;
        let seg_gap = 4.0;
        let seg_x = x1 - 22.0 - (seg_w * 2.0 + seg_gap);
        p.text(
            Pos2::new(seg_x - 9.0, by1 + 20.0),
            Align2::RIGHT_CENTER,
            "Buying:",
            prop(12.5),
            TEXT_MUTED,
        );
        for (i, (label, is_large)) in [("Small · 3", false), ("Large · 5", true)]
            .iter()
            .enumerate()
        {
            let sr = Rect::from_min_size(
                Pos2::new(seg_x + i as f32 * (seg_w + seg_gap), by1),
                Vec2::new(seg_w, 40.0),
            );
            let on = self.gar_buy_large == *is_large;
            let sh = !on && Self::hov(ui, sr);
            if on {
                p.rect_filled(sr, 10.0, ACCENT_SOFT);
                p.rect_stroke(sr, 10.0, Stroke::new(1.0_f32, ACCENT));
            } else {
                p.rect_filled(sr, 10.0, if sh { BTN_HOVER } else { BTN_BG });
            }
            p.text(
                sr.center(),
                Align2::CENTER_CENTER,
                *label,
                if on { bold(13.0) } else { prop(13.0) },
                if on { ACCENT } else if sh { TEXT } else { TEXT_DIM },
            );
            if !on && Self::hit(ui, sr) {
                *act = Some(Act::GarageSize(*is_large));
            }
        }
    }

    // --- Onglet Paramètres --------------------------------------------------

    fn draw_settings(&mut self, ui: &egui::Ui, p: &Painter, o: Pos2, act: &mut Option<Act>) {
        let x0 = CONTENT_X;
        let x1 = self.w - CONTENT_R;
        let cw = x1 - x0;
        let r = Rect::from_min_size(
            o + Vec2::new(x0, CARD_TOP),
            Vec2::new(cw, (self.h - STATUS_H - 22.0 - CARD_TOP).max(240.0)),
        );
        p.rect_filled(r, 16.0, CARD);
        p.rect_stroke(r, 16.0, Stroke::new(1.0_f32, CARD_BORDER));
        p.text(
            Pos2::new(r.min.x + 22.0, r.min.y + 33.0),
            Align2::LEFT_CENTER,
            "Game settings",
            bold(17.5),
            TEXT,
        );
        p.text(
            Pos2::new(r.min.x + 22.0, r.min.y + 57.0),
            Align2::LEFT_CENTER,
            "Close ETS2 before you save changes to config.cfg.",
            prop(12.5),
            TEXT_MUTED,
        );
        p.text(
            Pos2::new(x1 - 22.0, r.min.y + 33.0),
            Align2::RIGHT_CENTER,
            format!("ETS-SE Tools v{}", APP_VERSION),
            prop(12.5),
            TEXT_MUTED,
        );
        if self.cfg_dir.is_none() {
            p.text(
                Pos2::new(r.min.x + 26.0, r.min.y + 100.0),
                Align2::LEFT_CENTER,
                "config.cfg not found (run ETS2 at least once, then Refresh).",
                prop(13.5),
                TEXT_DIM,
            );
            return;
        }
        let rows: [(&str, &str, bool, Act); 2] = [
            ("Developer mode", "g_developer", self.tg_dev, Act::ToggleDev),
            (
                "Developer console",
                "g_console",
                self.tg_console,
                Act::ToggleConsole,
            ),
        ];
        for (i, (label, key, on, a)) in rows.iter().enumerate() {
            let cy = r.min.y + 104.0 + i as f32 * 65.0;

            p.text(
                Pos2::new(r.min.x + 26.0, cy - 11.0),
                Align2::LEFT_CENTER,
                *label,
                bold(14.5),
                TEXT,
            );
            p.text(
                Pos2::new(r.min.x + 26.0, cy + 11.0),
                Align2::LEFT_CENTER,
                *key,
                prop(12.5),
                TEXT_MUTED,
            );
            let sw = Rect::from_min_size(
                Pos2::new(x1 - 22.0 - 48.0, cy - 13.0),
                Vec2::new(48.0, 26.0),
            );
            let kr = sw.expand(6.0);
            let kh = Self::hov(ui, kr);
            p.rect_filled(
                sw,
                13.0,
                if *on {
                    if kh { ACCENT_HOVER } else { ACCENT }
                } else {
                    LINE
                },
            );
            let knob_x = if *on { sw.max.x - 13.0 } else { sw.min.x + 13.0 };
            p.circle_filled(
                Pos2::new(knob_x, sw.center().y),
                9.0,
                if *on { DARK_ON_ACCENT } else { TEXT_DIM },
            );
            if Self::hit(ui, kr) {
                *act = Some(*a);
            }
            if i == 0 {
                p.line_segment(
                    [
                        Pos2::new(r.min.x + 26.0, r.min.y + 134.0),
                        Pos2::new(x1 - 22.0, r.min.y + 134.0),
                    ],
                    Stroke::new(1.0_f32, CARD_BORDER),
                );
            }
        }
        // Comment utiliser ETS-SE Tools
        let iy = r.min.y + 204.0;
        p.text(
            Pos2::new(r.min.x + 26.0, iy),
            Align2::LEFT_CENTER,
            "How to use ETS-SE Tools",
            bold(14.5),
            TEXT,
        );
        let tips = [
            "1. Complete your first job in ETS2, then close the game.",
            "2. Keep the game closed, open ETS-SE Tools and pick your save in the list.",
            "3. Change your profile, your skills or your garages, then start ETS2 again.",
        ];
        for (i, t) in tips.iter().enumerate() {
            p.text(
                Pos2::new(r.min.x + 26.0, iy + 24.0 + i as f32 * 22.0),
                Align2::LEFT_CENTER,
                *t,
                prop(12.5),
                TEXT_DIM,
            );
        }
        let bw = 212.0;
        let btn = Rect::from_min_size(
            Pos2::new(x1 - 22.0 - bw, r.max.y - 18.0 - 40.0),
            Vec2::new(bw, 40.0),
        );
        let bh = Self::hov(ui, btn);
        p.rect_filled(btn, 10.0, if bh { ACCENT_HOVER } else { ACCENT });
        p.text(
            btn.center(),
            Align2::CENTER_CENTER,
            "Save settings",
            bold(13.5),
            DARK_ON_ACCENT,
        );
        if Self::hit(ui, btn) {
            *act = Some(Act::SaveConfig);
        }
    }
}


// ---------------------------------------------------------------------------
// Icônes vectorielles (tracées au pinceau, 1:1 avec la maquette ETS-SE Tools)
// ---------------------------------------------------------------------------
fn icon_card(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let r = Rect::from_center_size(c, Vec2::new(s * 0.94, s * 0.74));
    let st = Stroke::new(1.6_f32, col);
    p.rect_stroke(r, 2.5, st);
    let y = r.min.y + r.height() * 0.36;
    p.line_segment([Pos2::new(r.min.x, y), Pos2::new(r.max.x, y)], st);
    let y2 = r.max.y - r.height() * 0.22;
    p.line_segment(
        [
            Pos2::new(r.min.x + r.width() * 0.16, y2),
            Pos2::new(r.min.x + r.width() * 0.42, y2),
        ],
        st,
    );
}

fn icon_star(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let ro = s * 0.52;
    let ri = s * 0.23;
    let mut pts = [Pos2::ZERO; 10];
    for (k, pt) in pts.iter_mut().enumerate() {
        let ang = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
        let rad = if k % 2 == 0 { ro } else { ri };
        *pt = Pos2::new(c.x + rad * ang.cos(), c.y + rad * ang.sin());
    }
    for k in 0..10 {
        let a = pts[k];
        let b = pts[(k + 1) % 10];
        p.add(Shape::convex_polygon(vec![c, a, b], col, Stroke::NONE));
    }
}

fn icon_file(p: &Painter, c: Pos2, s: f32, col: Color32) {
    let r = Rect::from_center_size(c, Vec2::new(s * 0.70, s * 0.86));
    let st = Stroke::new(1.6_f32, col);
    p.rect_stroke(r, 2.0, st);
    let fold = s * 0.22;
    p.line_segment(
        [
            Pos2::new(r.max.x - fold, r.min.y),
            Pos2::new(r.max.x - fold, r.min.y + fold),
        ],
        st,
    );
    p.line_segment(
        [
            Pos2::new(r.max.x - fold, r.min.y + fold),
            Pos2::new(r.max.x, r.min.y + fold),
        ],
        st,
    );
    p.line_segment(
        [
            Pos2::new(r.min.x + r.width() * 0.24, r.center().y + s * 0.08),
            Pos2::new(r.max.x - r.width() * 0.24, r.center().y + s * 0.08),
        ],
        st,
    );
}

fn icon_truck(p: &Painter, pos: Pos2, col: Color32) {
    // Remorque + cabine + roues (16 x 14)
    p.rect_filled(Rect::from_min_size(pos + Vec2::new(0.0, 1.0), Vec2::new(9.5, 7.5)), 1.5, col);
    p.rect_filled(Rect::from_min_size(pos + Vec2::new(10.5, 3.0), Vec2::new(4.5, 5.5)), 1.2, col);
    p.circle_filled(pos + Vec2::new(3.0, 11.0), 1.9, col);
    p.circle_filled(pos + Vec2::new(8.5, 11.0), 1.9, col);
    p.circle_filled(pos + Vec2::new(12.5, 11.0), 1.9, col);
}


fn skill_icon(p: &Painter, i: usize, c: Pos2, s: f32, col: Color32) {
    let st = Stroke::new(1.5_f32, col);
    match i {
        0 => {
            // ADR : cercle + point d'exclamation
            p.circle_stroke(c, s * 0.46, st);
            p.line_segment([Pos2::new(c.x, c.y - s * 0.24), Pos2::new(c.x, c.y + s * 0.06)], st);
            p.circle_filled(Pos2::new(c.x, c.y + s * 0.22), 1.2, col);
        }
        1 => {
            // Longue distance : carte dépliée
            let r = Rect::from_center_size(c, Vec2::new(s * 0.92, s * 0.70));
            p.rect_stroke(r, 2.0, st);
            p.line_segment(
                [Pos2::new(r.min.x + r.width() * 0.36, r.min.y), Pos2::new(r.min.x + r.width() * 0.36, r.max.y)],
                st,
            );
            p.line_segment(
                [Pos2::new(r.max.x - r.width() * 0.36, r.min.y), Pos2::new(r.max.x - r.width() * 0.36, r.max.y)],
                st,
            );
        }
        2 => {
            // Cargaison de haute valeur : poids
            let a = Pos2::new(c.x - s * 0.36, c.y - s * 0.12);
            let b = Pos2::new(c.x + s * 0.36, c.y - s * 0.12);
            let d = Pos2::new(c.x + s * 0.44, c.y + s * 0.30);
            let e = Pos2::new(c.x - s * 0.44, c.y + s * 0.30);
            p.add(Shape::convex_polygon(vec![a, b, d, e], Color32::TRANSPARENT, st));
            p.line_segment([Pos2::new(c.x - s * 0.14, c.y - s * 0.12), Pos2::new(c.x - s * 0.14, c.y - s * 0.28)], st);
            p.line_segment([Pos2::new(c.x + s * 0.14, c.y - s * 0.12), Pos2::new(c.x + s * 0.14, c.y - s * 0.28)], st);
            p.line_segment([Pos2::new(c.x - s * 0.14, c.y - s * 0.28), Pos2::new(c.x + s * 0.14, c.y - s * 0.28)], st);
        }
        3 => {
            // Cargaison fragile : colis
            let r = Rect::from_center_size(c, Vec2::new(s * 0.76, s * 0.74));
            p.rect_stroke(r, 2.0, st);
            p.line_segment(
                [Pos2::new(r.min.x, r.min.y + r.height() * 0.28), Pos2::new(r.max.x, r.min.y + r.height() * 0.28)],
                st,
            );
            p.line_segment(
                [Pos2::new(r.center().x, r.min.y), Pos2::new(r.center().x, r.min.y + r.height() * 0.28)],
                st,
            );
        }
        4 => {
            // Livraison juste à temps : horloge
            p.circle_stroke(c, s * 0.46, st);
            p.line_segment([c, Pos2::new(c.x, c.y - s * 0.26)], st);
            p.line_segment([c, Pos2::new(c.x + s * 0.20, c.y + s * 0.08)], st);
        }
        _ => {
            // Éco-conduite : feuille
            let amp = s * 0.26;
            let mut pts = Vec::new();
            for k in 0..=10 {
                let t = k as f32 / 10.0;
                let p0 = Pos2::new(c.x - s * 0.34 + s * 0.68 * t, c.y + s * 0.34 - s * 0.68 * t);
                let o = (std::f32::consts::PI * t).sin() * amp;
                pts.push(Pos2::new(p0.x - o, p0.y - o));
            }
            for k in (0..=10).rev() {
                let t = k as f32 / 10.0;
                let p0 = Pos2::new(c.x - s * 0.34 + s * 0.68 * t, c.y + s * 0.34 - s * 0.68 * t);
                let o = (std::f32::consts::PI * t).sin() * amp;
                pts.push(Pos2::new(p0.x + o * 0.55, p0.y + o * 0.55));
            }
            p.add(Shape::line(pts, st));
            p.line_segment([Pos2::new(c.x - s * 0.34, c.y + s * 0.34), Pos2::new(c.x + s * 0.14, c.y - s * 0.14)], st);
        }
    }
}

fn check_mark(p: &Painter, cb: Rect) {
    let c = DARK_ON_ACCENT;
    let a = cb.min + Vec2::new(4.0, 9.0);
    let b = cb.min + Vec2::new(8.0, 13.0);
    let d = cb.min + Vec2::new(14.0, 5.0);
    p.line_segment([a, b], Stroke::new(2.0_f32, c));
    p.line_segment([b, d], Stroke::new(2.0_f32, c));
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(BG))
            .show(ctx, |ui| {
                self.draw(ui);
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1140.0, 752.0])
            .with_min_inner_size([1000.0, 720.0])
            .with_decorations(false)
            .with_icon(app_icon())
            .with_title(format!("ETS-SE Tools {}", APP_VERSION))
            .with_app_id("etssetools"),
        ..Default::default()
    };
    eframe::run_native(
        "ETS-SE Tools",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
