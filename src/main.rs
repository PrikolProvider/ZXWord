mod anim;
mod colors;
mod config;
mod render;

use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute};

use anim::Anim;
use colors::{parse_hex, Rgb};
use config::{print_help, Cli};

enum Action {
    Input,
    Quit,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();
    if cli.help {
        print_help();
        return Ok(());
    }

    let cfg = config::load(&cli);
    let lib = render::FontLibrary::load(&cfg);

    if cli.list_fonts {
        lib.print_list();
        return Ok(());
    }

    if let Some(word) = &cli.word {
        if word.is_empty() {
            return Ok(());
        }
        if !io::stdout().is_terminal() {
            print_static(word, &cfg, &lib)?;
            return Ok(());
        }
        match run_display(word, &cfg, &lib)? {
            Action::Quit => {}
            Action::Input => {}
        }
        return Ok(());
    }

    loop {
        print!("{}", cfg.prompt);
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            break;
        }
        let word = line.trim().to_string();
        if word.is_empty() {
            continue;
        }
        match run_display(&word, &cfg, &lib)? {
            Action::Quit => break,
            Action::Input => {}
        }
    }
    Ok(())
}

fn print_static(word: &str, cfg: &config::Options, lib: &render::FontLibrary) -> io::Result<()> {
    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    let (_name, font) = render::pick_font(lib, &cfg.font, word, cols as usize, rows as usize);
    let view = render::render_word(font, word);
    if view.width == 0 {
        eprintln!("zxword: nothing to show");
        return Ok(());
    }
    let color = color_mode(&cfg.color);
    let mut out = String::new();
    for line in &view.lines {
        let mut colored = String::new();
        for (i, ch) in line.chars().enumerate() {
            colored.push_str(&colors::fg(color_at(&color, i, 0.0, false, false)));
            colored.push(ch);
        }
        colored.push_str(colors::reset());
        out.push_str(&colored);
        out.push('\n');
    }
    print!("{out}");
    io::stdout().flush()
}

enum ColorMode {
    Solid(Rgb),
    Rainbow,
}

fn color_mode(s: &str) -> ColorMode {
    let t = s.trim();
    if t.eq_ignore_ascii_case("rainbow") {
        ColorMode::Rainbow
    } else if t.eq_ignore_ascii_case("random") {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let hue = (seed as u32 % 360) as f32;
        ColorMode::Solid(colors::hsl_to_rgb(hue, 0.85, 0.6))
    } else {
        ColorMode::Solid(parse_hex(t).unwrap_or(Rgb(255, 255, 255)))
    }
}

fn bg_escape(cfg_bg: &str) -> String {
    let t = cfg_bg.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("none") {
        return String::new();
    }
    match parse_hex(t) {
        Some(Rgb(r, g, b)) => format!("\x1b[48;2;{r};{g};{b}m"),
        None => String::new(),
    }
}

fn color_at(mode: &ColorMode, x: usize, t: f64, is_pulse: bool, is_rainbow_anim: bool) -> Rgb {
    match mode {
        ColorMode::Rainbow => {
            let hue = (x as f32 * 6.0 + t as f32 * 70.0) % 360.0;
            if is_pulse {
                let l = 0.35 + 0.15 * (t as f32 * 2.0).sin();
                colors::hsl_to_rgb(hue, 0.9, l)
            } else {
                colors::hsl_to_rgb(hue, 0.95, 0.5)
            }
        }
        ColorMode::Solid(base) => {
            if is_pulse {
                let k = 0.35 + 0.65 * (0.5 + 0.5 * (t as f32 * 2.0).sin());
                colors::scale(*base, k)
            } else if is_rainbow_anim {
                // анимация rainbow с фиксированным цветом — лёгкая переливка яркости
                let k = 0.75 + 0.25 * (t as f32 * 2.0).sin();
                colors::scale(*base, k)
            } else {
                *base
            }
        }
    }
}

fn run_display(word: &str, cfg: &config::Options, lib: &render::FontLibrary) -> io::Result<Action> {
    terminal::enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen, cursor::Hide)?;

    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    let (_name, font) = render::pick_font(lib, &cfg.font, word, cols as usize, rows as usize);
    let is_wave = cfg.animation.eq_ignore_ascii_case("wave");
    let art = if is_wave {
        render::Art::Letters(render::render_letters(font, word))
    } else {
        render::Art::Word(render::render_word(font, word))
    };
    let view_w = match &art {
        render::Art::Word(v) => v.width,
        render::Art::Letters(v) => v.width,
    };
    if view_w == 0 {
        execute!(io::stdout(), cursor::Show, LeaveAlternateScreen)?;
        terminal::disable_raw_mode()?;
        return Ok(Action::Input);
    }
    let is_pulse = cfg.animation.eq_ignore_ascii_case("pulse");
    let is_rainbow_anim = cfg.animation.eq_ignore_ascii_case("rainbow");
    let is_none = matches!(
        cfg.animation.to_ascii_lowercase().as_str(),
        "none" | "static" | "off"
    );
    let color = color_mode(&cfg.color);
    let bg = bg_escape(&cfg.background);

    let mut anim: Box<dyn Anim> = anim::make(&cfg.animation);
    let mut t = 0.0f64;
    let mut last = Instant::now();
    let frame_delay = Duration::from_millis((1000u32 / cfg.speed.max(1)).max(16) as u64);

    let result = 'run: loop {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f64();
        last = now;
        t += dt;

        while event::poll(Duration::ZERO)? {
            match event::read()? {
                Event::Key(KeyEvent {
                    code: KeyCode::Esc,
                    ..
                }) => break 'run Action::Input,
                Event::Key(KeyEvent {
                    code: KeyCode::Char('q'),
                    ..
                }) => break 'run Action::Quit,
                Event::Key(KeyEvent {
                    code: KeyCode::Char('c'),
                    modifiers: KeyModifiers::CONTROL,
                    ..
                }) => break 'run Action::Quit,
                _ => {}
            }
        }

        let (cols, rows) = terminal::size().unwrap_or((80, 24));
        let frame = anim.tick(dt, &art, cols as usize, rows as usize);

        let mut out = String::new();
        out.push_str(&bg);
        out.push_str("\x1b[2J\x1b[H");
        let ct = if is_none { 0.0 } else { t };
        for line in &frame {
            out.push_str(&format!("\x1b[{};{}H", line.y + 1, line.x + 1));
            for (i, ch) in line.text.chars().enumerate() {
                out.push_str(&colors::fg(color_at(&color, line.x + i, ct, is_pulse, is_rainbow_anim)));
                out.push(ch);
            }
        }
        out.push_str(colors::reset());
        {
            let mut stdout = io::stdout();
            stdout.write_all(out.as_bytes())?;
            stdout.flush()?;
        }

        std::thread::sleep(frame_delay);
    };

    execute!(io::stdout(), cursor::Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    Ok(result)
}