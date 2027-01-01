//! The fonts of the computer, asked for only when a mail has characters that the standard fonts lack.

use mail_layout::pdf_pages::{Family, Font, FontSource, Style};
use std::cell::OnceCell;
use std::path::{Path, PathBuf};

/// Fonts that are not named below are tried too, if they are not larger than this.
const LARGEST_OTHER: u64 = 5 << 20;
const MOST_OTHERS: usize = 60;
const MOST_FILES: usize = 20_000;

const SANS: [&[&str]; 4] = [
    &["arial", "liberationsans-regular", "dejavusans", "notosans-regular", "segoeui", "freesans"],
    &[
        "arial bold",
        "arialbd",
        "liberationsans-bold",
        "dejavusans-bold",
        "notosans-bold",
        "segoeuib",
    ],
    &[
        "arial italic",
        "ariali",
        "liberationsans-italic",
        "dejavusans-oblique",
        "notosans-italic",
        "segoeuii",
    ],
    &[
        "arial bold italic",
        "arialbi",
        "liberationsans-bolditalic",
        "dejavusans-boldoblique",
        "notosans-bolditalic",
    ],
];
const SERIF: [&[&str]; 4] = [
    &["times new roman", "times", "liberationserif-regular", "dejavuserif", "notoserif-regular"],
    &[
        "times new roman bold",
        "timesbd",
        "liberationserif-bold",
        "dejavuserif-bold",
        "notoserif-bold",
    ],
    &[
        "times new roman italic",
        "timesi",
        "liberationserif-italic",
        "dejavuserif-italic",
        "notoserif-italic",
    ],
    &[
        "times new roman bold italic",
        "timesbi",
        "liberationserif-bolditalic",
        "dejavuserif-bolditalic",
    ],
];
const MONO: [&[&str]; 4] = [
    &["courier new", "cour", "liberationmono-regular", "dejavusansmono", "notosansmono-regular"],
    &[
        "courier new bold",
        "courbd",
        "liberationmono-bold",
        "dejavusansmono-bold",
        "notosansmono-bold",
    ],
    &["courier new italic", "couri", "liberationmono-italic", "dejavusansmono-oblique"],
    &[
        "courier new bold italic",
        "courbi",
        "liberationmono-bolditalic",
        "dejavusansmono-boldoblique",
    ],
];
const ARABIC: &[&str] =
    &["geezapro", "notosansarabic-regular", "notonaskharabic-regular", "tahoma"];
const HEBREW: &[&str] = &["arialhb", "notosanshebrew-regular", "tahoma"];
const HAN: &[&str] = &[
    "hiragino sans gb",
    "notosanscjk-regular",
    "notosanscjksc-regular",
    "notosanscjkjp-regular",
    "sourcehansanssc-regular",
    "msyh",
    "yugothm",
    "yugothr",
    "msgothic",
    "simsun",
    "wqy-microhei",
    "wqy-zenhei",
    "droidsansfallbackfull",
    "droidsansfallback",
    "ipag",
    "vl-gothic-regular",
    "arial unicode",
];
const HANGUL: &[&str] = &[
    "applesdgothicneo",
    "malgun",
    "nanumgothic",
    "notosanscjk-regular",
    "notosanscjkkr-regular",
    "notosanskr-regular",
    "arial unicode",
];
const THAI: &[&str] = &["thonburi", "leelawui", "notosansthai-regular", "tahoma", "garuda"];
const EMOJI: &[&str] = &[
    "apple color emoji",
    "notocoloremoji",
    "seguiemj",
    "notoemoji-regular",
    "apple symbols",
    "seguisym",
    "symbola",
];

fn of_style(tables: &[&'static [&'static str]; 4], style: Style) -> Vec<&'static str> {
    let own = usize::from(style.bold) + 2 * usize::from(style.italic);
    tables[own].iter().chain(tables[0]).copied().collect()
}

/// File names without their ending, the best first.
fn names(c: char, style: Style) -> Vec<&'static str> {
    let general = match style.family {
        Family::Sans => of_style(&SANS, style),
        Family::Serif => of_style(&SERIF, style),
        Family::Mono => of_style(&MONO, style),
    };
    let special = match c {
        '\u{590}'..='\u{5ff}' | '\u{fb1d}'..='\u{fb4f}' => HEBREW,
        '\u{600}'..='\u{8ff}' | '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}' => ARABIC,
        '\u{e00}'..='\u{e7f}' => THAI,
        '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}' | '\u{ac00}'..='\u{d7a3}' => HANGUL,
        '\u{2e80}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{ffef}'
        | '\u{20000}'..='\u{3ffff}' => HAN,
        '\u{2190}'..='\u{2bff}' | '\u{1f000}'..='\u{1faff}' => EMOJI,
        _ => &[],
    };
    // Letters with a style look best in a font of that style; signs and pictures come from fonts of their own.
    if special.is_empty()
        || matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}')
    {
        general.into_iter().chain(special.iter().copied()).collect()
    } else {
        special.iter().copied().chain(general).collect()
    }
}

/// Font files, found when the first character needs one.
pub struct SystemFonts {
    given: Option<Vec<PathBuf>>,
    files: OnceCell<Vec<(String, PathBuf)>>,
}

impl SystemFonts {
    /// The fonts of the system.
    pub fn find() -> Self {
        SystemFonts { given: None, files: OnceCell::new() }
    }

    /// Only these files, in this order.
    pub fn only(files: Vec<String>) -> Self {
        SystemFonts {
            given: Some(files.into_iter().map(PathBuf::from).collect()),
            files: OnceCell::new(),
        }
    }

    fn files(&self) -> &[(String, PathBuf)] {
        self.files.get_or_init(|| {
            if let Some(given) = &self.given {
                return given.iter().map(|path| (String::new(), path.clone())).collect();
            }
            let mut files = Vec::new();
            folders().iter().for_each(|folder| collect(folder, 0, &mut files));
            files.sort();
            files.dedup_by(|a, b| a.0 == b.0);
            files
        })
    }
}

impl FontSource for SystemFonts {
    fn candidates(&self, c: char, style: Style) -> Vec<u32> {
        let files = self.files();
        if self.given.is_some() {
            return (0..files.len() as u32).collect();
        }
        let find = |name: &str| files.binary_search_by(|(other, _)| other.as_str().cmp(name)).ok();
        let mut found: Vec<u32> =
            names(c, style).into_iter().filter_map(find).map(|at| at as u32).collect();
        let small = |path: &Path| path.metadata().is_ok_and(|data| data.len() <= LARGEST_OTHER);
        let others = files
            .iter()
            .enumerate()
            .filter(|(at, (_, path))| !found.contains(&(*at as u32)) && small(path));
        let others: Vec<u32> = others.map(|(at, _)| at as u32).take(MOST_OTHERS).collect();
        found.extend(others);
        found
    }

    fn load(&self, number: u32) -> Option<Font> {
        let (_, path) = self.files().get(number as usize)?;
        let fonts = Font::read_all(std::fs::read(path).ok()?);
        let plain = fonts.iter().position(|font| !font.is_bold() && !font.is_italic()).unwrap_or(0);
        fonts.into_iter().nth(plain)
    }
}

fn folders() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let windows = std::env::var_os("WINDIR").map(|folder| PathBuf::from(folder).join("Fonts"));
    let local = std::env::var_os("LOCALAPPDATA")
        .map(|folder| PathBuf::from(folder).join("Microsoft/Windows/Fonts"));
    let of_home = [".fonts", ".local/share/fonts", "Library/Fonts"];
    let system =
        ["/usr/share/fonts", "/usr/local/share/fonts", "/System/Library/Fonts", "/Library/Fonts"];
    let of_home = of_home.iter().filter_map(|folder| home.as_ref().map(|home| home.join(folder)));
    system.iter().map(PathBuf::from).chain(of_home).chain(windows).chain(local).collect()
}

fn collect(folder: &Path, depth: u8, files: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for path in entries.flatten().map(|entry| entry.path()) {
        if files.len() >= MOST_FILES {
            return;
        }
        let ending = path
            .extension()
            .and_then(|ending| ending.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if matches!(ending.as_str(), "ttf" | "otf" | "ttc" | "otc") {
            let name = path
                .file_stem()
                .map(|name| name.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            files.push((name, path));
        } else if ending.is_empty() && depth < 5 && path.is_dir() {
            collect(&path, depth + 1, files);
        }
    }
}
