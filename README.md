**English** · [**Русский**](README.ru.md)

<div align="center">

# ZXWord!

**A simple terminal program for ricers** — type a word and watch it blast across the
screen in big ASCII art. Zero config, zero dependencies, all vibes.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)
![Terminal](https://img.shields.io/badge/Terminal-truecolor-green.svg)

![demo](screenshots/demo.gif)

</div>

---

## What is it?

ZXWord is a tiny program written in Rust that turns your text into big ASCII art and
shows it right inside the terminal — perfect for ricing, screenshots, or showing off.

> ZXWord is a part of the **ZXCraft** ecosystem, and we're looking for new members!
> Join our Discord server: https://discord.gg/NnTP5yYbFP

## Screenshots

![autumn](screenshots/autumn.png)
![linuh](screenshots/linuh.png)
![rmrf](screenshots/rmrf.png)

---

## Requirements

- **Linux** (any distro) or another Unix with a real terminal
- A terminal with **truecolor** support: kitty, alacritty, konsole, gnome-terminal,
  tmux 3+ and friends (check with `echo $COLORTERM` → should be `truecolor`)
- **Rust 1.70+** — only needed to build/install the program

## How to install it

**Step 1 — Install Rust** (if you don't have it yet):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then reopen your terminal (or run `source ~/.cargo/env`) and check it works:

```bash
cargo --version
```

**Step 2 — Install ZXWord:**

```bash
cargo install --git https://github.com/PrikkolProvider/zxword
```

That's it — the `zxword` command is now on your PATH.

**No Rust? Grab a prebuilt binary** from the [Releases page](../../releases/latest):

```bash
wget https://github.com/PrikkolProvider/zxword/releases/latest/download/zxword-x86_64-linux.tar.gz
tar -xzf zxword-x86_64-linux.tar.gz
./zxword                    # just a Linux terminal with truecolor needed
```

All you need is a terminal with truecolor support — no Rust required.

## How to run it

The easiest way — just run it and type a word:

```bash
zxword
```

Or show a word right away:

```bash
zxword "HELLO"
```

Play with flags:

```bash
zxword --font doom --animation wave --color rainbow "ZXCRAFT"
zxword --animation pulse --color "#ff00ff" --background "#111111" --speed 30 "hello"
```

See what fonts you have:

```bash
zxword --list-fonts
```

Inside the animation:
- `Esc` — back to the input prompt
- `q` or `Ctrl+C` — quit

## Colors and the `#` sign (read this!)

Hex colors start with `#` — but in your shell, a word starting with `#` is a
**comment**. So this quietly does nothing:

```bash
zxword --color #ff0000 "HELLO"   # ✘ the shell eats "#ff0000" — no value passed
```

Use **quotes** or the **`=` form**:

```bash
zxword --color "#ff0000" "HELLO"    # ✓
zxword --color=#ff0000 "HELLO"      # ✓
```

Same for the background:

```bash
zxword --background "#111111" "HELLO"   # ✓
zxword --background=#111111 "HELLO"     # ✓
```

Quick reference:
- `random` — a fresh random color every launch
- `rainbow` — colors flow along the word
- `#RRGGBB` — any hex color (quote it or use `=`!)

## What you can change

| What | Via flag | Via config | Options |
|------|----------|------------|---------|
| Text color | `--color` | `color` | `#00ff00`, `random`, `rainbow` |
| Background color | `--background` | `background` | `#111111`, `none` |
| Font | `--font` | `font` | `Standard`, `Slant`, `Doom`, `ANSI Shadow`, custom `.flf` |
| Animation | `--animation` | `animation` | `none`, `bounce`, `wave`, `pulse`, `rainbow` |
| Speed | `--speed` | `speed` | frames per second |
| Input prompt | — | `prompt` | any text |

The config file `~/.config/zxword/config.toml` is created automatically on the first run.

## Animations

| Name | What it does |
|------|--------------|
| `none` | the word just sits in the center |
| `bounce` | bounces off the edges of the terminal, like the DVD logo |
| `wave` | letters bounce one by one, like a sine wave |
| `pulse` | the word "breathes" — brightness pulses |
| `rainbow` | colors flow along the word as a rainbow gradient |

## License

MIT — do whatever you want, just credit the ZXCraft ecosystem.