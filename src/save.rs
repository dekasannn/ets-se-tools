use regex::Regex;
use std::path::PathBuf;
use std::sync::LazyLock;

pub const SKILL_KEYS: [&str; 6] = ["adr", "long_dist", "heavy", "fragile", "urgent", "mechanical"];
pub const SKILL_NAMES: [&str; 6] = [
    "ADR (dangerous goods)",
    "Long distance",
    "High value cargo",
    "Fragile cargo",
    "Just-in-time delivery",
    "Eco-driving",
];

/// Bilan de « Débloquer la carte ».
#[derive(Debug, Default, PartialEq)]
pub struct MapUnlock {
    pub cities: usize,
    pub dealers: usize,
    pub agencies: usize,
}

/// Villes avec une concession (données du jeu ETS2 1.62+).
const DEALER_CITIES: &[&str] = &[
    "aberdeen",     "ajaccio",     "albacete",     "alesund",     "almeria",     "amsterdam",     "badajoz",
    "banja_luka",     "barcelona",     "bayonne",     "beograd",     "bergen",     "berlin",     "bern",
    "birmingham",     "bologna",     "bordeaux",     "borlange",     "bourges",     "brasov",     "bratislava",
    "bremen",     "brest",     "brussel",     "bucuresti",     "budapest",     "burgos",     "cagliari",
    "calais",     "cardiff",     "catania",     "cluj_napoca",     "constanta",     "cordoba",     "dortmund",
    "dresden",     "duisburg",     "edinburgh",     "felixstowe",     "firenze",     "frankfurt",     "galati",
    "gdansk",     "geneve",     "gijon",     "glasgow",     "goteborg",     "graz",     "grimsby",
    "hamburg",     "hannover",     "helsinki",     "iasi",     "ioannina",     "istanbul",     "joensuu",
    "kalamata",     "kaliningrad",     "kalmar",     "kaunas",     "klaipeda",     "kobenhavn",     "kokkola",
    "kragujevac",     "krakow",     "kuopio",     "lahti",     "lamia",     "leipzig",     "lemans",
    "leon",     "lille",     "lillehammer",     "limoges",     "linkoping",     "lisboa",     "ljubljana",
    "london",     "lulea",     "luxembourg",     "lyon",     "madrid",     "malaga",     "manchester",
    "maribor",     "marseille",     "milano",     "munchen",     "nantes",     "napoli",     "narvik",
    "newcastle",     "nurnberg",     "oslo",     "osnabruck",     "oulu",     "palermo",
    "paris",     "patras",     "petersburg",     "pitesti",     "plovdiv",     "plymouth",     "podgorica",
    "porto",     "prague",     "pristina",     "reykjavik",     "riga",     "rijeka",     "roma",
    "rostock",     "rotterdam",     "rovaniemi",     "salzburg",     "sassari",     "sevilla",     "skopje",
    "sofia",     "split",     "stockholm",     "strasbourg",     "stuttgart",     "szczecin",     "szeged",
    "tallinn",     "taranto",     "tartu",     "thessaloniki",     "tirana",     "torino",     "toulouse",
    "trondheim",
    "turku",     "tuzla",     "valladolid",     "verona",     "vilnius",     "warszawa",     "wien",
    "wroclaw",     "zagreb",     "zaragoza",     "zurich", 
];

/// Villes avec une agence de recrutement (données du jeu ETS2 1.62+).
const RECRUITMENT_CITIES: &[&str] = &[
    "aalborg",     "aarhus",     "aberdeen",     "ajaccio",     "antwerp",     "athens",     "beograd",
    "bergen",     "berlin",     "bern",     "bialystok",     "bilbao",     "birmingham",     "bodo",
    "bologna",     "bordeaux",     "bremen",     "brno",     "brussel",     "bucuresti",
    "budapest",     "cagliari",     "calais",     "catania",     "clermont",     "cluj_napoca",     "daugavpils",
    "debrecen",     "dortmund",     "dover",     "dresden",     "dusseldorf",     "edinburgh",     "gdansk",
    "geneve",     "glasgow",     "graz",     "groningen",     "hannover",     "helsingborg",     "helsinki",
    "iasi",     "innsbruck",     "istanbul",     "jonkoping",     "kalamata",     "kaliningrad",     "kassel",
    "kaunas",     "kiruna",     "klagenfurt",     "klaipeda",     "kobenhavn",     "koln",     "kosice",
    "kouvola",     "krakow",     "kuopio",     "lahti",     "larochelle",     "leipzig",     "leon",
    "liege",     "linz",     "lisboa",     "liverpool",     "ljubljana",     "lodz",     "london",
    "luxembourg",     "lyon",     "madrid",     "malaga",     "malmo",     "manchester",     "mannheim",
    "maribor",     "marseille",     "metz",     "milano",     "munchen",     "murcia",     "napoli",
    "newcastle",     "nurnberg",     "odense",     "oslo",     "ostrava",     "oulu",     "paris",
    "parnu",     "patras",     "pecs",     "pescara",     "plovdiv",     "plymouth",
    "pori",     "porto",     "poznan",     "prague",     "pskov",     "rennes",     "reykjavik",
    "riga",     "roma",     "rovaniemi",     "sarajevo",     "sheffield",     "skelleftea",     "skopje",
    "sofia",     "southampton",     "stavanger",     "stockholm",     "stuttgart",     "sundsvall",     "swansea",
    "szczecin",     "szeged",     "tallinn",     "taranto",     "thessaloniki",     "tirana",     "toulouse",
    "travemunde",     "tromso",     "trondheim",     "turku",     "valencia",     "venezia",     "vilnius",
    "warszawa",     "wien",     "zagreb",     "zaragoza",     "zurich", 
];

// XP requis pour passer d'un niveau au suivant (level_xp[] de def/economy_data_xp.sii).
const XP_STEPS: [i64; 30] = [
    200, 500, 700, 900, 1000, 1100, 1300, 1600, 1700, 2100, 2300, 2600, 2700, 2900, 3000, 3100, 3400,
    3700, 4000, 4300, 4600, 4700, 4900, 5200, 5700, 5900, 6000, 6200, 6600, 6800,
];

const fn build_xp() -> [i64; 151] {
    let mut xp = [0i64; 151];
    let mut l = 1;
    while l <= 150 {
        let step = if l <= 30 { (l - 1) as usize } else { 29 };
        xp[l] = xp[l - 1] + XP_STEPS[step];
        l += 1;
    }
    xp
}

// XP cumulé au début de chaque niveau (0 à 150).
const XP_TABLE: [i64; 151] = build_xp();

pub fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

pub fn encode_latin1(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| if (c as u32) <= 255 { c as u8 } else { b'?' })
        .collect()
}

#[derive(Clone)]
pub struct GarageInfo {
    pub id: String,
    pub status: u32,
    pub owned: bool,
    pub large: bool,
}

static MONEY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(money_account: )-?\d+").unwrap());
static NUM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-?\d+$").unwrap());
static XP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)(^economy : [^{}]*\{[^}]*?\sexperience_points: )-?\d+").unwrap()
});
static ECO_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^economy : [^{}]*\{[^}]*\}").unwrap());
static GARAGE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?ms)^garage : garage\.(\S+) \{.*?^\}").unwrap());
static STATUS_ANY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^ status: \d+").unwrap());
static STATUS_CAP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^ status: (\d+)").unwrap());
static SKILL_PARSE_RES: LazyLock<[Regex; 6]> = LazyLock::new(|| {
    SKILL_KEYS.map(|k| Regex::new(&format!(r"(?m)^ {}: (\d+)", k)).unwrap())
});
static SKILL_SET_RES: LazyLock<[Regex; 6]> = LazyLock::new(|| {
    SKILL_KEYS.map(|k| Regex::new(&format!(r"(?m)^( {}: )\d+", k)).unwrap())
});
const GARAGE_KINDS: [&str; 2] = ["vehicles", "drivers"];
static GARAGE_ITEM_RES: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    GARAGE_KINDS.map(|k| Regex::new(&format!(r"(?m)^ {}\[\d+\]: ([^\r\n]*)", k)).unwrap())
});
static GARAGE_LIST_RES: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    GARAGE_KINDS.map(|k| Regex::new(&format!(r"(?m)^ {}: \d+(\r?\n {}\[\d+\]: [^\r\n]*)*", k, k)).unwrap())
});

static CITY_GARAGE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^garage : garage\.([^\s{]+) \{").unwrap());
static CITY_COMPANY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^company : company\.volatile\.[^\s{]+?\.([^\s{]+) \{").unwrap()
});
static VISITED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^ visited_cities: \d+(\r?\n visited_cities\[\d+\]: [^\r\n]*)*").unwrap()
});
static VISITED_COUNT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^ visited_cities_count: \d+(\r?\n visited_cities_count\[\d+\]: [^\r\n]*)*",
    )
    .unwrap()
});
static LIST_ITEM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(\d+)\]: ([^\r\n]*)").unwrap());
static DEALERS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^ unlocked_dealers: \d+(\r?\n unlocked_dealers\[\d+\]: [^\r\n]*)*").unwrap()
});
static RECRUITS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?m)^ unlocked_recruitments: \d+(\r?\n unlocked_recruitments\[\d+\]: [^\r\n]*)*",
    )
    .unwrap()
});

/// Valeurs des entrées `[i]: valeur` d'une liste trouvée par regex.
fn list_items(block: &str) -> Vec<String> {
    LIST_ITEM_RE
        .captures_iter(block)
        .map(|c| c[2].to_string())
        .collect()
}

/// Réécrit une liste `champ: N` suivie de `champ[i]: valeur` avec des index séquentiels.
fn format_list(field: &str, items: &[String], nl: &str) -> String {
    let mut lines = Vec::with_capacity(items.len() + 1);
    lines.push(format!(" {}: {}", field, items.len()));
    for (i, t) in items.iter().enumerate() {
        lines.push(format!(" {}[{}]: {}", field, i, t));
    }
    lines.join(nl)
}

/// Ajoute à une liste déverrouillée (concessions, agences) les villes présentes qui en ont une.
fn merge_unlocked(
    block: &str,
    re: &Regex,
    field: &str,
    present: &[String],
    allowed: &[&str],
    nl: &str,
) -> Result<(String, usize), String> {
    let m = re
        .find(block)
        .ok_or_else(|| format!("List {} not found. Nothing was changed.", field))?;
    let mut list = list_items(m.as_str());
    let before = list.len();
    for t in present {
        if allowed.contains(&t.as_str()) && !list.iter().any(|x| x == t) {
            list.push(t.clone());
        }
    }
    let added = list.len() - before;
    if added == 0 {
        return Ok((block.to_string(), 0));
    }
    let rep = format_list(field, &list, nl);
    let out = re
        .replacen(block, 1, |_: &regex::Captures| rep.clone())
        .into_owned();
    Ok((out, added))
}

fn garage_status(block: &str) -> u32 {
    STATUS_CAP_RE
        .captures(block)
        .and_then(|c| c[1].parse().ok())
        .unwrap_or(0)
}

fn skill_missing(key: &str) -> String {
    format!("Skill {} not found. Nothing was changed.", key)
}

pub struct SaveState {
    pub path: PathBuf,
    pub text: String,
    pub money_ok: bool,
    pub money: i64,
    pub xp_ok: bool,
    pub xp: i64,
    pub level: i32,
    pub skills_ok: bool,
    pub skill_values: [i32; 6],
    /// Spare skill points (level minus the points spent in the 6 skills).
    pub points_left: i32,
    /// XP from before "Points left to spend" changed the level. The next
    /// skill save puts the level back to that value.
    xp_before_points: Option<i64>,
    pub garages: Vec<GarageInfo>,
}

impl SaveState {
    pub fn new(path: PathBuf, text: String) -> Self {
        SaveState {
            path,
            text,
            money_ok: false,
            money: 0,
            xp_ok: false,
            xp: 0,
            level: 0,
            skills_ok: false,
            skill_values: [0; 6],
            points_left: 0,
            xp_before_points: None,
            garages: Vec::new(),
        }
    }

    pub fn parse(&mut self) {
        let money_matches: Vec<_> = MONEY_RE.find_iter(&self.text).collect();
        self.money_ok = money_matches.len() == 1;
        self.money = 0;
        if self.money_ok {
            if let Some(m) = NUM_RE.find(money_matches[0].as_str()) {
                self.money = m.as_str().parse().unwrap_or(0);
            }
        }

        let xp_matches: Vec<_> = XP_RE.find_iter(&self.text).collect();
        self.xp_ok = xp_matches.len() == 1;
        self.xp = 0;
        self.level = 0;
        if self.xp_ok {
            let raw = NUM_RE
                .find(xp_matches[0].as_str())
                .map(|m| m.as_str())
                .unwrap_or("");
            match raw.parse::<i64>() {
                Ok(v) => {
                    self.xp = v;
                    let count = XP_TABLE.iter().filter(|&&x| x <= v).count() as i32;
                    self.level = (count - 1).clamp(0, 150);
                }
                Err(_) => self.xp_ok = false,
            }
        }

        self.skills_ok = false;
        self.skill_values = [0; 6];
        if let Some(eco) = ECO_RE.find(&self.text) {
            let block = eco.as_str();
            if SKILL_PARSE_RES.iter().all(|re| re.captures_iter(block).count() == 1) {
                self.skills_ok = true;
                for (i, re) in SKILL_PARSE_RES.iter().enumerate() {
                    let v: i32 = re
                        .captures(block)
                        .and_then(|c| c[1].parse().ok())
                        .unwrap_or(0);
                    self.skill_values[i] = if i == 0 {
                        (v as u32).count_ones().min(6) as i32
                    } else {
                        v.min(6)
                    };
                }
            }
        }

        // The game gives 1 point per level; spare points are the level
        // minus the total spent in the 6 skills.
        self.points_left = 0;
        if self.skills_ok && self.xp_ok {
            let spent: i32 = self.skill_values.iter().sum();
            self.points_left = (self.level - spent).max(0);
        }

        self.garages.clear();
        for g in GARAGE_RE.captures_iter(&self.text) {
            let full = g.get(0).unwrap().as_str();
            let status = garage_status(full);
            self.garages.push(GarageInfo {
                id: g[1].to_string(),
                status,
                owned: status != 0,
                large: status == 3,
            });
        }
    }

    pub fn set_money(&mut self, value: i64) -> Result<(), String> {
        if MONEY_RE.find_iter(&self.text).count() != 1 {
            return Err("money_account line not found or duplicated. Nothing was changed.".into());
        }
        self.text = MONEY_RE
            .replacen(&self.text, 1, |c: &regex::Captures| {
                format!("{}{}", &c[1], value)
            })
            .into_owned();
        self.parse();
        Ok(())
    }

    /// Opens the in-game Skills screen: the game keeps `screen.skills` in
    /// `economy.screen_access_list` until the career first levels up while
    /// driving. When the career has any XP or any skill, the entry is removed
    /// here (as the game does when it levels up) and the list is renumbered.
    fn unlock_skills_screen(&mut self) {
        let has_career = self.xp > 0 || self.skill_values.iter().any(|&v| v > 0);
        if !has_career {
            return;
        }
        let Some(m) = ECO_RE.find(&self.text) else {
            return;
        };
        let (s, e) = (m.start(), m.end());
        let block = self.text[s..e].to_string();
        let mut removed = 0usize;
        let mut rebuilt = String::new();
        for raw in block.split_inclusive('\n') {
            let content = raw.trim_end_matches('\n').trim_end_matches('\r');
            let ending = if raw.ends_with("\r\n") {
                "\r\n"
            } else if raw.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            if let Some(rest) = content.strip_prefix(" screen_access_list[") {
                if let Some(pos) = rest.find("]: ") {
                    if rest[pos + 3..].trim().trim_matches('"') == "screen.skills" {
                        removed += 1;
                        continue;
                    }
                }
            }
            rebuilt.push_str(content);
            rebuilt.push_str(ending);
        }
        if removed == 0 {
            return;
        }
        let mut idx = 0usize;
        let mut fixed = String::new();
        for raw in rebuilt.split_inclusive('\n') {
            let content = raw.trim_end_matches('\n').trim_end_matches('\r');
            let ending = if raw.ends_with("\r\n") {
                "\r\n"
            } else if raw.ends_with('\n') {
                "\n"
            } else {
                ""
            };
            if let Some(rest) = content.strip_prefix(" screen_access_list[") {
                if let Some(pos) = rest.find("]: ") {
                    fixed.push_str(&format!(
                        " screen_access_list[{}]: {}{}",
                        idx,
                        &rest[pos + 3..],
                        ending
                    ));
                    idx += 1;
                    continue;
                }
            }
            if let Some(rest) = content.strip_prefix(" screen_access_list: ") {
                if let Ok(n) = rest.trim().parse::<usize>() {
                    fixed.push_str(&format!(
                        " screen_access_list: {}{}",
                        n.saturating_sub(removed),
                        ending
                    ));
                    continue;
                }
            }
            fixed.push_str(content);
            fixed.push_str(ending);
        }
        self.text.replace_range(s..e, &fixed);
        self.parse();
    }

    pub fn set_level(&mut self, level: i32) -> Result<(), String> {
        if XP_RE.find_iter(&self.text).count() != 1 {
            return Err(
                "experience_points line not found or duplicated. Nothing was changed.".into(),
            );
        }
        let v = XP_TABLE[level.clamp(0, 150) as usize];
        self.text = XP_RE
            .replacen(&self.text, 1, |c: &regex::Captures| {
                format!("{}{}", &c[1], v)
            })
            .into_owned();
        self.parse();
        self.xp_before_points = None;
        self.unlock_skills_screen();
        Ok(())
    }

    /// Sets the spare skill points to spend: the level (so the XP) is
    /// adjusted so that level - points spent = `left`. At least 1 spare
    /// point unlocks the in-game Skills menu.
    pub fn set_points_left(&mut self, left: i32) -> Result<(), String> {
        if XP_RE.find_iter(&self.text).count() != 1 {
            return Err(
                "experience_points line not found or duplicated. Nothing was changed.".into(),
            );
        }
        if !self.skills_ok {
            return Err("Skills unreadable in this save. Nothing was changed.".into());
        }
        let spent: i32 = self.skill_values.iter().sum();
        let target = spent + left.max(0);
        if target > 150 {
            return Err(format!(
                "Too many points: {} max with these skills (level 150). Nothing was changed.",
                150 - spent
            ));
        }
        if target == self.level {
            return Ok(());
        }
        let xp_before = self.xp;
        let v = XP_TABLE[target as usize];
        self.text = XP_RE
            .replacen(&self.text, 1, |c: &regex::Captures| {
                format!("{}{}", &c[1], v)
            })
            .into_owned();
        self.parse();
        if self.xp != xp_before {
            self.xp_before_points = Some(xp_before);
        }
        self.unlock_skills_screen();
        Ok(())
    }

    pub fn set_skills(&mut self, levels: &[i32; 6]) -> Result<(), String> {
        let (start, end) = match ECO_RE.find(&self.text) {
            Some(m) => (m.start(), m.end()),
            None => return Err(skill_missing(SKILL_KEYS[0])),
        };
        let mut block = self.text[start..end].to_string();
        for (i, re) in SKILL_SET_RES.iter().enumerate() {
            if re.find_iter(&block).count() != 1 {
                return Err(skill_missing(SKILL_KEYS[i]));
            }
        }
        for (i, re) in SKILL_SET_RES.iter().enumerate() {
            let val = if i == 0 { (1 << levels[0]) - 1 } else { levels[i] };
            block = re
                .replacen(&block, 1, |c: &regex::Captures| {
                    format!("{}{}", &c[1], val)
                })
                .into_owned();
        }
        self.text.replace_range(start..end, &block);
        self.parse();
        // Saving skills puts the level back to what it was before
        // "Points left to spend" raised it; the Skills screen stays open.
        if let Some(old_xp) = self.xp_before_points.take() {
            if XP_RE.find_iter(&self.text).count() == 1 {
                self.text = XP_RE
                    .replacen(&self.text, 1, |c: &regex::Captures| {
                        format!("{}{}", &c[1], old_xp)
                    })
                    .into_owned();
                self.parse();
            }
        }
        self.unlock_skills_screen();
        Ok(())
    }

    /// Marque toutes les villes de la sauvegarde comme découvertes (carte révélée) et
    /// déverrouille les concessions et agences de recrutement des villes qui en ont une.
    pub fn unlock_map(&mut self) -> Result<MapUnlock, String> {
        let (start, end) = match ECO_RE.find(&self.text) {
            Some(m) => (m.start(), m.end()),
            None => return Err("economy block not found. Nothing was changed.".into()),
        };
        let block = &self.text[start..end];
        if VISITED_RE.find_iter(block).count() != 1
            || VISITED_COUNT_RE.find_iter(block).count() != 1
            || DEALERS_RE.find_iter(block).count() != 1
            || RECRUITS_RE.find_iter(block).count() != 1
        {
            return Err("Incomplete economy block. Nothing was changed.".into());
        }
        let nl = if block.contains("\r\n") { "\r\n" } else { "\n" };
        let mut cities = list_items(VISITED_RE.find(block).unwrap().as_str());
        let mut counts = list_items(VISITED_COUNT_RE.find(block).unwrap().as_str());
        // Chaque ville découverte a un compteur : un écart signale une sauvegarde abîmée.
        if cities.len() != counts.len() {
            return Err("Inconsistent economy block. Nothing was changed.".into());
        }
        let mut present: Vec<String> = Vec::new();
        for g in CITY_GARAGE_RE.captures_iter(&self.text) {
            present.push(g[1].to_string());
        }
        for c in CITY_COMPANY_RE.captures_iter(&self.text) {
            present.push(c[1].to_string());
        }
        present.extend(cities.iter().cloned());
        present.retain(|t| !t.is_empty() && !t.starts_with("x_"));
        present.sort();
        present.dedup();
        let mut added_cities = 0;
        for t in &present {
            match cities.iter().position(|c| c == t) {
                Some(i) => {
                    if counts[i] == "0" {
                        counts[i] = "1".into();
                        added_cities += 1;
                    }
                }
                None => {
                    cities.push(t.clone());
                    counts.push("1".into());
                    added_cities += 1;
                }
            }
        }
        let mut new_block = block.to_string();
        if added_cities > 0 {
            let vrep = format_list("visited_cities", &cities, nl);
            let crep = format_list("visited_cities_count", &counts, nl);
            new_block = VISITED_COUNT_RE
                .replacen(&new_block, 1, |_: &regex::Captures| crep.clone())
                .into_owned();
            new_block = VISITED_RE
                .replacen(&new_block, 1, |_: &regex::Captures| vrep.clone())
                .into_owned();
        }
        let (nb, added_dealers) = merge_unlocked(
            &new_block,
            &DEALERS_RE,
            "unlocked_dealers",
            &present,
            DEALER_CITIES,
            nl,
        )?;
        new_block = nb;
        let (nb, added_agencies) = merge_unlocked(
            &new_block,
            &RECRUITS_RE,
            "unlocked_recruitments",
            &present,
            RECRUITMENT_CITIES,
            nl,
        )?;
        new_block = nb;
        let res = MapUnlock {
            cities: added_cities,
            dealers: added_dealers,
            agencies: added_agencies,
        };
        if added_cities + added_dealers + added_agencies == 0 {
            return Ok(res);
        }
        self.text.replace_range(start..end, &new_block);
        self.parse();
        Ok(res)
    }

    pub fn enlarge_garages(&mut self, ids: &[String], all: bool) -> Result<usize, String> {
        self.resize_garages(3, 5, |id, st| {
            st != 0 && st != 3 && (all || ids.iter().any(|x| *x == id))
        })
    }

    /// Achète des garages non possédés : petit (statut 2, 3 places) ou grand (statut 3, 5 places).
    pub fn buy_garages(&mut self, ids: &[String], large: bool) -> Result<usize, String> {
        let (status, slots) = if large { (3, 5) } else { (2, 3) };
        self.resize_garages(status, slots, |id, st| {
            st == 0 && ids.iter().any(|x| *x == id)
        })
    }

    fn resize_garages(
        &mut self,
        status: u32,
        slots: usize,
        pick: impl Fn(&str, u32) -> bool,
    ) -> Result<usize, String> {
        if !GARAGE_RE.is_match(&self.text) {
            return Err("No garage found. Nothing was changed.".into());
        }
        let mut done = 0;
        let text = GARAGE_RE
            .replace_all(&self.text, |c: &regex::Captures| -> String {
                let id = c[1].to_string();
                let mut block = c[0].to_string();
                if !pick(&id, garage_status(&block)) {
                    return block;
                }
                let nl = if block.contains("\r\n") { "\r\n" } else { "\n" };
                for (i, kind) in GARAGE_KINDS.iter().enumerate() {
                    let mut items: Vec<String> = GARAGE_ITEM_RES[i]
                        .captures_iter(&block)
                        .map(|m| m[1].to_string())
                        .collect();
                    while items.len() < slots {
                        items.push("null".into());
                    }
                    items.truncate(slots);
                    let mut lines = vec![format!(" {}: {}", kind, items.len())];
                    for (k, it) in items.iter().enumerate() {
                        lines.push(format!(" {}[{}]: {}", kind, k, it));
                    }
                    let rep = lines.join(nl);
                    block = GARAGE_LIST_RES[i]
                        .replacen(&block, 1, |_m: &regex::Captures| rep.clone())
                        .into_owned();
                }
                done += 1;
                STATUS_ANY_RE
                    .replacen(&block, 1, format!(" status: {}", status))
                    .into_owned()
            })
            .into_owned();
        self.text = text;
        self.parse();
        Ok(done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVE: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n visited_cities: 1\r\n visited_cities[0]: berlin\r\n visited_cities_count: 1\r\n visited_cities_count[0]: 4\r\n unlocked_dealers: 0\r\n unlocked_recruitments: 1\r\n unlocked_recruitments[0]: lyon\r\n}\r\n\r\ngarage : garage.berlin {\r\n status: 0\r\n}\r\n\r\ngarage : garage.lyon {\r\n status: 0\r\n}\r\n\r\ncompany : company.volatile.acme.lyon {\r\n}\r\n\r\ncompany : company.volatile.x_choco.x_village {\r\n}\r\n}\r\n";

    #[test]
    fn unlock_map_visits_all_cities() {
        let mut st = SaveState::new(PathBuf::from("game.sii"), SAVE.to_string());
        let r = st.unlock_map().unwrap();
        assert_eq!((r.cities, r.dealers, r.agencies), (1, 2, 1));
        assert!(st.text.contains(
            " visited_cities: 2\r\n visited_cities[0]: berlin\r\n visited_cities[1]: lyon\r\n visited_cities_count: 2\r\n visited_cities_count[0]: 4\r\n visited_cities_count[1]: 1\r\n"
        ));
        assert!(st.text.contains(
            " unlocked_dealers: 2\r\n unlocked_dealers[0]: berlin\r\n unlocked_dealers[1]: lyon\r\n"
        ));
        assert!(st.text.contains(
            " unlocked_recruitments: 2\r\n unlocked_recruitments[0]: lyon\r\n unlocked_recruitments[1]: berlin\r\n"
        ));
        assert!(!st.text.contains(": x_village"));
        assert_eq!(st.unlock_map().unwrap(), MapUnlock::default());
    }

    #[test]
    fn unlock_map_refuses_incoherent_counts() {
        let bad = SAVE.replace(
            " visited_cities_count: 1\r\n visited_cities_count[0]: 4\r\n",
            " visited_cities_count: 0\r\n",
        );
        assert_ne!(bad, SAVE);
        let mut st = SaveState::new(PathBuf::from("game.sii"), bad.clone());
        let err = st.unlock_map().unwrap_err();
        assert!(err.contains("Inconsistent"));
        assert_eq!(st.text, bad);
    }

    #[test]
    fn set_points_left_raises_level() {
        let src = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n experience_points: 0\r\n adr: 3\r\n long_dist: 2\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n}\r\n}\r\n";
        let mut st = SaveState::new(PathBuf::from("game.sii"), src.to_string());
        st.parse();
        assert!(st.skills_ok && st.xp_ok);
        assert_eq!((st.level, st.points_left), (0, 0));
        st.set_points_left(2).unwrap();
        assert_eq!(st.xp, XP_TABLE[6]);
        assert_eq!((st.level, st.points_left), (6, 2));
        assert_eq!(st.skill_values, [2, 2, 0, 0, 0, 0]);
        let err = st.set_points_left(147).unwrap_err();
        assert!(err.contains("Too many points"));
        st.set_points_left(0).unwrap();
        assert_eq!((st.level, st.points_left), (4, 0));
        assert_eq!(st.xp, XP_TABLE[4]);
    }

    #[test]
    fn skills_screen_comes_off_screen_access_list() {
        let src = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n experience_points: 0\r\n adr: 63\r\n long_dist: 6\r\n heavy: 6\r\n fragile: 6\r\n urgent: 6\r\n mechanical: 6\r\n screen_access_list: 3\r\n screen_access_list[0]: \"screen.skills\"\r\n screen_access_list[1]: \"screen.bus.skills\"\r\n screen_access_list[2]: \"screen.bank\"\r\n}\r\n}\r\n";
        let mut st = SaveState::new(PathBuf::from("game.sii"), src.to_string());
        st.parse();
        assert!(st.text.contains("screen_access_list: 3\r\n"));
        st.set_points_left(1).unwrap();
        assert!(!st.text.contains("\"screen.skills\""));
        assert!(st.text.contains("screen_access_list: 2\r\n screen_access_list[0]: \"screen.bus.skills\"\r\n screen_access_list[1]: \"screen.bank\"\r\n"));
        // A save with no XP and no skill keeps the screen locked.
        let fresh = src.replace(" adr: 63\r\n long_dist: 6\r\n heavy: 6\r\n fragile: 6\r\n urgent: 6\r\n mechanical: 6\r\n", " adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n");
        let mut f = SaveState::new(PathBuf::from("game.sii"), fresh);
        f.parse();
        f.set_skills(&[0; 6]).unwrap();
        assert!(f.text.contains("\"screen.skills\""));
    }

    #[test]
    fn unlock_map_without_economy_changes_nothing() {
        let src = "SiiNunit\n{\n}\n";
        let mut st = SaveState::new(PathBuf::from("game.sii"), src.to_string());
        assert!(st.unlock_map().is_err());
        assert_eq!(st.text, src);
    }

    #[test]
    fn max_skills_keep_and_restore_level() {
        let skills_on = " adr: 63\r\n long_dist: 6\r\n heavy: 6\r\n fragile: 6\r\n urgent: 6\r\n mechanical: 6\r\n";
        let skills_off = " adr: 0\r\n long_dist: 0\r\n heavy: 0\r\n fragile: 0\r\n urgent: 0\r\n mechanical: 0\r\n";
        let all_max = [6, 6, 6, 6, 6, 6];
        // Level 30 with 6/6 everywhere, Skills screen still locked.
        let src = format!("SiiNunit\r\n{{\r\neconomy : _nameless.1 {{\r\n experience_points: {}\r\n{} screen_access_list: 2\r\n screen_access_list[0]: \"screen.skills\"\r\n screen_access_list[1]: \"screen.bank\"\r\n}}\r\n}}\r\n", XP_TABLE[30], skills_on);
        let mut st = SaveState::new(PathBuf::from("game.sii"), src);
        st.parse();
        assert_eq!((st.level, st.points_left), (30, 0));
        // "Points left to spend" raises the level...
        st.set_points_left(1).unwrap();
        assert_eq!((st.level, st.points_left), (37, 1));
        // ...then 6/6 saves puts the level back and opens the Skills screen.
        st.set_skills(&all_max).unwrap();
        assert_eq!(st.skill_values, all_max);
        assert_eq!((st.level, st.xp, st.points_left), (30, XP_TABLE[30], 0));
        assert!(!st.text.contains("\"screen.skills\""));
        // A later skill change keeps that level.
        st.set_skills(&[5, 6, 6, 6, 6, 6]).unwrap();
        assert_eq!((st.level, st.xp), (30, XP_TABLE[30]));
        // A save at level 10 with no skill keeps level 10 when skills go to 6/6.
        let src2 = format!("SiiNunit\r\n{{\r\neconomy : _nameless.1 {{\r\n experience_points: {}\r\n{} screen_access_list: 1\r\n screen_access_list[0]: \"screen.skills\"\r\n}}\r\n}}\r\n", XP_TABLE[10], skills_off);
        let mut st2 = SaveState::new(PathBuf::from("game.sii"), src2);
        st2.parse();
        st2.set_skills(&all_max).unwrap();
        assert_eq!(st2.skill_values, all_max);
        assert_eq!((st2.level, st2.xp, st2.points_left), (10, XP_TABLE[10], 0));
        assert!(!st2.text.contains("\"screen.skills\""));
    }
}
