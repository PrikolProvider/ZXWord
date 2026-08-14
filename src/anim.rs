use crate::render::{clip, Art, WordView};

pub struct Line {
    pub y: usize,
    pub x: usize,
    pub text: String,
}

pub trait Anim {
    fn tick(&mut self, dt: f64, art: &Art, cols: usize, rows: usize) -> Vec<Line>;
}

pub fn make(name: &str) -> Box<dyn Anim> {
    match name.to_ascii_lowercase().as_str() {
        "wave" => Box::new(Wave { t: 0.0 }),
        "pulse" => Box::new(Pulse),
        "rainbow" => Box::new(Rainbow),
        "none" | "static" | "off" => Box::new(Static),
        _ => Box::new(Bounce::new()),
    }
}

fn center(view: &WordView, cols: usize, rows: usize) -> (i64, i64) {
    let cy = (rows.saturating_sub(view.height) / 2) as i64;
    let cx = (cols as i64 - view.width as i64) / 2;
    (cx, cy)
}

fn place(view: &WordView, cols: usize, rows: usize, (cx, cy): (i64, i64), xoff: i64) -> Vec<Line> {
    let cmax = cols.max(1) as i64;
    view.lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let y = (cy + i as i64).clamp(0, rows.saturating_sub(1) as i64) as usize;
            let x = (cx + xoff).clamp(0, cmax - 1) as usize;
            let text = clip(line, cols.saturating_sub(x));
            Line { y, x, text }
        })
        .collect()
}

// ---------- bounce: слово отскакивает от краёв, как логотип DVD ----------

pub struct Bounce {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    init: bool,
    seed: u64,
}

impl Bounce {
    pub fn new() -> Bounce {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(12345);
        Bounce {
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            init: false,
            seed,
        }
    }

    fn next_f64(&mut self) -> f64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed as f64 / u64::MAX as f64
    }
}

impl Anim for Bounce {
    fn tick(&mut self, dt: f64, art: &Art, cols: usize, rows: usize) -> Vec<Line> {
        let view = match art {
            Art::Word(w) => w,
            Art::Letters(_) => return vec![],
        };
        let w = view.width as f64;
        let h = view.height as f64;
        let cw = cols.max(1) as f64;
        let ch = rows.max(1) as f64;

        if !self.init {
            self.x = ((cw - w) / 2.0).max(0.0);
            self.y = ((ch - h) / 2.0).max(0.0);
            let ang = self.next_f64() * std::f64::consts::TAU;
            let speed = 40.0 + self.next_f64() * 60.0;
            self.vx = ang.cos() * speed;
            self.vy = ang.sin() * speed * 0.7;
            if self.vx.abs() < 8.0 {
                self.vx = self.vx.signum().max(1.0) * 8.0;
            }
            if self.vy.abs() < 8.0 {
                self.vy = self.vy.signum().max(1.0) * 8.0;
            }
            self.init = true;
        }

        self.x += self.vx * dt;
        self.y += self.vy * dt;

        if self.x <= 0.0 {
            self.x = 0.0;
            self.vx = self.vx.abs();
        }
        if self.x + w >= cw {
            self.x = (cw - w).max(0.0);
            self.vx = -self.vx.abs();
        }
        if self.y <= 0.0 {
            self.y = 0.0;
            self.vy = self.vy.abs();
        }
        if self.y + h >= ch {
            self.y = (ch - h).max(0.0);
            self.vy = -self.vy.abs();
        }

        let x0 = self.x.round() as i64;
        let y0 = self.y.round() as i64;
        let cmax = cols.max(1) as i64;

        view.lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let y = (y0 + i as i64).clamp(0, rows.saturating_sub(1) as i64) as usize;
                let x = x0.clamp(0, cmax - 1) as usize;
                let text = clip(line, cols.saturating_sub(x));
                Line { y, x, text }
            })
            .collect()
    }
}

// ---------- wave: буквы подпрыгивают по очереди, как синусоида ----------

pub struct Wave {
    t: f64,
}

impl Anim for Wave {
    fn tick(&mut self, dt: f64, art: &Art, cols: usize, rows: usize) -> Vec<Line> {
        let lv = match art {
            Art::Letters(l) => l,
            Art::Word(_) => return vec![],
        };
        self.t += dt;

        let cy = (rows.saturating_sub(lv.height) / 2) as i64;
        let cx = (cols as i64 - lv.width as i64) / 2;
        let cmax = cols.max(1) as i64;
        let amp = 2.0;

        let mut out = Vec::new();
        let mut x = cx;
        for (i, glyph) in lv.letters.iter().enumerate() {
            let yoff = (amp * (self.t * 3.0 + i as f64 * 0.9).sin()).round() as i64;
            for (r, line) in glyph.iter().enumerate() {
                let y = (cy + r as i64 + yoff).clamp(0, rows.saturating_sub(1) as i64) as usize;
                let xx = x.clamp(0, cmax - 1) as usize;
                let text = clip(line, cols.saturating_sub(xx));
                if !text.is_empty() {
                    out.push(Line { y, x: xx, text });
                }
            }
            x += lv.widths[i] as i64;
        }
        out
    }
}

// ---------- pulse: слово пульсирует на месте (яркость крутит main) ----------

pub struct Pulse;

impl Anim for Pulse {
    fn tick(&mut self, _dt: f64, art: &Art, cols: usize, rows: usize) -> Vec<Line> {
        let view = match art {
            Art::Word(w) => w,
            Art::Letters(_) => return vec![],
        };
        let c = center(view, cols, rows);
        place(view, cols, rows, c, 0)
    }
}

// ---------- rainbow: слово переливается на месте (цвет крутит main) ----------

pub struct Rainbow;

impl Anim for Rainbow {
    fn tick(&mut self, _dt: f64, art: &Art, cols: usize, rows: usize) -> Vec<Line> {
        let view = match art {
            Art::Word(w) => w,
            Art::Letters(_) => return vec![],
        };
        let c = center(view, cols, rows);
        place(view, cols, rows, c, 0)
    }
}

// ---------- none: просто по центру, без движения ----------

pub struct Static;

impl Anim for Static {
    fn tick(&mut self, _dt: f64, art: &Art, cols: usize, rows: usize) -> Vec<Line> {
        let view = match art {
            Art::Word(w) => w,
            Art::Letters(_) => return vec![],
        };
        let c = center(view, cols, rows);
        place(view, cols, rows, c, 0)
    }
}