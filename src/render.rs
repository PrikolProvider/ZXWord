use std::fmt::Write;

use figlet_rs::FIGfont;

use crate::config::Options;

pub struct WordView {
    pub lines: Vec<String>,
    pub width: usize,
    pub height: usize,
}

pub struct LetterView {
    pub letters: Vec<Vec<String>>,
    pub widths: Vec<usize>,
    pub height: usize,
    pub width: usize,
}

pub enum Art {
    Word(WordView),
    Letters(LetterView),
}

pub struct FontLibrary {
    pub entries: Vec<(String, FIGfont)>,
}

impl FontLibrary {
    pub fn load(cfg: &Options) -> FontLibrary {
        let mut entries: Vec<(String, FIGfont)> = vec![
            (
                "Standard".to_string(),
                FIGfont::from_content(include_str!("fonts/Standard.flf")).expect("Standard"),
            ),
            (
                "Slant".to_string(),
                FIGfont::from_content(include_str!("fonts/Slant.flf")).expect("Slant"),
            ),
            (
                "Doom".to_string(),
                FIGfont::from_content(include_str!("fonts/Doom.flf")).expect("Doom"),
            ),
            (
                "ANSI Shadow".to_string(),
                FIGfont::from_content(include_str!("fonts/ANSI_Shadow.flf")).expect("ANSI Shadow"),
            ),
        ];

        if let Ok(rd) = std::fs::read_dir(&cfg.fonts_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "flf") {
                    if let Ok(content) = std::fs::read_to_string(&p) {
                        if let Ok(f) = FIGfont::from_content(&content) {
                            let name = p
                                .file_stem()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            if !name.is_empty() {
                                entries.push((name, f));
                            }
                        }
                    }
                }
            }
        }

        FontLibrary { entries }
    }

    pub fn get(&self, name: &str) -> Option<&FIGfont> {
        self.entries
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, f)| f)
    }

    pub fn print_list(&self) {
        for (n, _) in &self.entries {
            println!("{n}");
        }
    }

    pub fn names(&self) -> Vec<String> {
        self.entries.iter().map(|(n, _)| n.clone()).collect()
    }
}

pub fn render_word(font: &FIGfont, word: &str) -> WordView {
    let as_is = font.convert(word);
    let upper = font.convert(&word.to_uppercase());
    let fig = match (&as_is, &upper) {
        (Some(a), Some(b)) => {
            if b.characters.len() > a.characters.len() {
                b
            } else {
                a
            }
        }
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => {
            return WordView {
                lines: vec![],
                width: 0,
                height: 0,
            };
        }
    };

    let mut s = String::new();
    let _ = write!(s, "{}", fig);

    let mut lines: Vec<String> = s.lines().map(|l| l.trim_end().to_string()).collect();
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let height = lines.len();
    WordView {
        lines,
        width,
        height,
    }
}

pub fn pick_font<'a>(
    lib: &'a FontLibrary,
    preferred: &str,
    word: &str,
    cols: usize,
    rows: usize,
) -> (String, &'a FIGfont) {
    let mut candidates: Vec<String> = vec![preferred.to_string()];
    for n in lib.names() {
        if !candidates.iter().any(|c| c.eq_ignore_ascii_case(&n)) {
            candidates.push(n);
        }
    }

    let mut best: Option<&'a FIGfont> = None;
    let mut best_w = usize::MAX;
    for name in candidates {
        if let Some(f) = lib.get(&name) {
            let v = render_word(f, word);
            if v.width == 0 {
                continue;
            }
            let fits = v.width + 2 <= cols && v.height <= rows;
            if fits {
                return (name, f);
            }
            if v.width < best_w {
                best_w = v.width;
                best = Some(f);
            }
        }
    }
    match best {
        Some(f) => ("Standard".to_string(), f),
        None => {
            let std_font = lib.get("Standard").expect("Standard bundled");
            ("Standard".to_string(), std_font)
        }
    }
}

pub fn render_letters(font: &FIGfont, word: &str) -> LetterView {
    let mut letters: Vec<Vec<String>> = Vec::new();
    let mut widths: Vec<usize> = Vec::new();
    for ch in word.chars() {
        let s = ch.to_string();
        let fig = font.convert(&s).or_else(|| font.convert(&s.to_uppercase()));
        if let Some(f) = fig {
            let mut out = String::new();
            let _ = write!(out, "{}", f);
            let mut lines: Vec<String> = out.lines().map(|l| l.trim_end().to_string()).collect();
            while lines.last().is_some_and(|l| l.is_empty()) {
                lines.pop();
            }
            if lines.is_empty() {
                continue;
            }
            let w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
            widths.push(w);
            letters.push(lines);
        }
    }
    if letters.is_empty() {
        return LetterView {
            letters,
            widths,
            height: 0,
            width: 0,
        };
    }
    let height = letters.iter().map(|l| l.len()).max().unwrap_or(0);
    let width = widths.iter().sum();
    LetterView {
        letters,
        widths,
        height,
        width,
    }
}

pub fn clip(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}