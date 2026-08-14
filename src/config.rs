use std::path::{Path, PathBuf};

use serde::Deserialize;

pub const DEFAULT_CONFIG: &str = r##"# ZXWord config
# Location: ~/.config/zxword/config.toml

[general]
font = "slant"            # Standard | Slant | Doom | ANSI Shadow
                          # drop your own .flf fonts into ~/.config/zxword/fonts/
prompt = "Enter a word: "

[display]
color = "random"          # text color: hex (#00ff00) | "random" | "rainbow"
background = "none"       # terminal background: hex (#111111) or "none"
animation = "none"        # none | bounce | wave | pulse | rainbow
speed = 20                # frames per second
"##;

pub struct Cli {
    pub word: Option<String>,
    pub font: Option<String>,
    pub animation: Option<String>,
    pub color: Option<String>,
    pub background: Option<String>,
    pub speed: Option<u32>,
    pub config: Option<PathBuf>,
    pub list_fonts: bool,
    pub help: bool,
}

impl Cli {
    pub fn parse() -> Cli {
        let mut cli = Cli {
            word: None,
            font: None,
            animation: None,
            color: None,
            background: None,
            speed: None,
            config: None,
            list_fonts: false,
            help: false,
        };
        let args: Vec<String> = std::env::args().skip(1).collect();
        let mut i = 0;
        while i < args.len() {
            let mut a = args[i].as_str();
            let mut inline: Option<String> = None;
            if a.starts_with('-') {
                if let Some(eq) = a.find('=') {
                    inline = Some(a[eq + 1..].to_string());
                    a = &a[..eq];
                }
            }
            match a {
                "-h" | "--help" => cli.help = true,
                "--list-fonts" => cli.list_fonts = true,
                "--version" => {
                    println!("zxword {}", env!("CARGO_PKG_VERSION"));
                    std::process::exit(0);
                }
                "--font" => cli.font = value(&mut inline, &args, &mut i, "--font"),
                "--animation" => cli.animation = value(&mut inline, &args, &mut i, "--animation"),
                "--color" => cli.color = value(&mut inline, &args, &mut i, "--color"),
                "--background" => cli.background = value(&mut inline, &args, &mut i, "--background"),
                "--speed" => {
                    let v = value(&mut inline, &args, &mut i, "--speed");
                    cli.speed = v.and_then(|s| s.parse().ok());
                }
                "--config" => {
                    let v = value(&mut inline, &args, &mut i, "--config");
                    cli.config = v.map(PathBuf::from);
                }
                _ if a.starts_with('-') => eprintln!("zxword: unknown flag '{a}'"),
                _ => {
                    if cli.word.is_none() {
                        cli.word = Some(a.to_string());
                    } else {
                        eprintln!("zxword: extra argument '{a}'");
                    }
                }
            }
            i += 1;
        }
        cli
    }
}

fn value(inline: &mut Option<String>, args: &[String], i: &mut usize, key: &str) -> Option<String> {
    if let Some(v) = inline.take() {
        return Some(v);
    }
    *i += 1;
    let v = args.get(*i);
    if v.is_none() {
        eprintln!("zxword: missing value for {key}");
    }
    v.cloned()
}

#[derive(Deserialize, Default)]
struct FileConfig {
    #[serde(default)]
    general: General,
    #[serde(default)]
    display: Display,
}

#[derive(Deserialize, Default)]
struct General {
    font: Option<String>,
    prompt: Option<String>,
}

#[derive(Deserialize, Default)]
struct Display {
    color: Option<String>,
    background: Option<String>,
    animation: Option<String>,
    speed: Option<u32>,
}

pub struct Options {
    pub font: String,
    pub prompt: String,
    pub color: String,
    pub background: String,
    pub animation: String,
    pub speed: u32,
    pub fonts_dir: PathBuf,
}

pub fn load(cli: &Cli) -> Options {
    let dir = config_dir(cli.config.as_deref());
    let config_path = cli.config.clone().unwrap_or_else(|| dir.join("config.toml"));
    let _ = std::fs::create_dir_all(&dir);

    let mut font = String::from("slant");
    let mut prompt = String::from("Enter a word: ");
    let mut color = String::from("random");
    let mut background = String::from("none");
    let mut animation = String::from("none");
    let mut speed: u32 = 20;

    match std::fs::read_to_string(&config_path) {
        Ok(text) => match toml::from_str::<FileConfig>(&text) {
            Ok(cfg) => {
                if let Some(v) = cfg.general.font {
                    font = v;
                }
                if let Some(v) = cfg.general.prompt {
                    prompt = v;
                }
                if let Some(v) = cfg.display.color {
                    color = v;
                }
                if let Some(v) = cfg.display.background {
                    background = v;
                }
                if let Some(v) = cfg.display.animation {
                    animation = v;
                }
                if let Some(v) = cfg.display.speed {
                    speed = v;
                }
            }
            Err(_) => {
                eprintln!(
                    "zxword: config {} is broken, using defaults",
                    config_path.display()
                );
            }
        },
        Err(_) => {
            let _ = std::fs::write(&config_path, DEFAULT_CONFIG);
        }
    }

    if let Some(v) = &cli.font {
        font = v.clone();
    }
    if let Some(v) = &cli.color {
        color = v.clone();
    }
    if let Some(v) = &cli.background {
        background = v.clone();
    }
    if let Some(v) = &cli.animation {
        animation = v.clone();
    }
    if let Some(v) = cli.speed {
        speed = v;
    }

    let fonts_dir = dir.join("fonts");
    let _ = std::fs::create_dir_all(&fonts_dir);

    Options {
        font,
        prompt,
        color,
        background,
        animation,
        speed,
        fonts_dir,
    }
}

fn config_dir(cli_config: Option<&Path>) -> PathBuf {
    if let Some(p) = cli_config {
        return p.parent().map(|d| d.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("zxword")
}

pub fn print_help() {
    println!(
        "ZXWord {} - a fun terminal program for rices: a word blasted across the screen in big ASCII art

Usage:
  zxword                 interactive: type a word, press Enter, enjoy
  zxword \"HELLO\"        show a word right away
  zxword --list-fonts    list available fonts
  zxword -h, --help      this help

Flags (override ~/.config/zxword/config.toml):
  --font NAME           font (Standard | Slant | Doom | ANSI Shadow | yours in fonts/)
  --animation NAME      none | bounce | wave | pulse | rainbow
  --color VAL           text color: hex (#ff0000) | random | rainbow
  --background VAL      terminal background: hex (#111111) or none
  --speed N             frames per second
  --config PATH         path to your config

In animation: Esc - back to input, q or Ctrl+C - quit.

Tip: a bare # is a shell comment, so quote hex colors: --color '#ff0000'
or use the = form: --color=#ff0000.",
        env!("CARGO_PKG_VERSION")
    );
}