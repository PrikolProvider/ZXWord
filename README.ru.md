[**English**](README.md) · **Русский**

<div align="center">

# ZXWord!

**Простая терминальная программа для ричеров** — введи слово и смотри, как оно
разлетается по экрану огромными ASCII-буквами. Без настроек, без зависимостей, сплошной вайб.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)
![Terminal](https://img.shields.io/badge/Terminal-truecolor-green.svg)

![demo](screenshots/demo.gif)

</div>

---

## Что это?

ZXWord — крошечная программа на Rust, которая превращает твой текст в большие
ASCII-буквы и показывает его прямо в терминале. Идеально для райса терминала,
скриншотов или просто чтобы понтоваться.

> ZXWord — часть экосистемы **ZXCraft**, и мы ищем новых участников!
> Заходи к нам в Discord: https://discord.gg/NnTP5yYbFP

## Скриншоты

![autumn](screenshots/autumn.png)
![linuh](screenshots/linuh.png)
![rmrf](screenshots/rmrf.png)

---

## Требования

- **Linux** (любой дистрибутив) или другой Unix с настоящим терминалом
- Терминал с поддержкой **truecolor**: kitty, alacritty, konsole, gnome-terminal,
  tmux 3+ и другие (проверить: `echo $COLORTERM` → должно быть `truecolor`)
- **Rust 1.70+** — нужен только для сборки/установки программы

## Как установить

**Шаг 1 — Установи Rust** (если ещё нет):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Потом переоткрой терминал (или выполни `source ~/.cargo/env`) и проверь, что всё работает:

```bash
cargo --version
```

**Шаг 2 — Установи ZXWord:**

```bash
cargo install --git https://github.com/PrikkolProvider/zxword
```

Всё — команда `zxword` теперь доступна в PATH.

**Нет Rust? Скачай готовый бинарь** со страницы [Releases](../../releases/latest):

```bash
wget https://github.com/PrikkolProvider/zxword/releases/latest/download/zxword-x86_64-linux.tar.gz
tar -xzf zxword-x86_64-linux.tar.gz
./zxword                    # нужен только Linux-терминал с truecolor
```

Всё, что нужно — терминал с поддержкой truecolor, Rust не нужен.

## Как запускать

Самый простой способ — просто запусти и введи слово:

```bash
zxword
```

Или покажи слово сразу:

```bash
zxword "HELLO"
```

Поиграйся с флагами:

```bash
zxword --font doom --animation wave --color rainbow "ZXCRAFT"
zxword --animation pulse --color "#ff00ff" --background "#111111" --speed 30 "hello"
```

Посмотреть, какие есть шрифты:

```bash
zxword --list-fonts
```

Во время анимации:
- `Esc` — обратно к вводу слова
- `q` или `Ctrl+C` — выход

## Цвета и знак `#` (обязательно прочитай!)

Hex-цвета начинаются с `#` — но в твоём шелле слово, начинающееся с `#`, — это
**комментарий**. Поэтому такое тихо ничего не делает:

```bash
zxword --color #ff0000 "HELLO"   # ✘ шелл съедает "#ff0000" — значение не передаётся
```

Используй **кавычки** или **форму с `=`**:

```bash
zxword --color "#ff0000" "HELLO"    # ✓
zxword --color=#ff0000 "HELLO"      # ✓
```

То же самое с фоном:

```bash
zxword --background "#111111" "HELLO"   # ✓
zxword --background=#111111 "HELLO"     # ✓
```

Краткая шпаргалка:
- `random` — новый случайный цвет при каждом запуске
- `rainbow` — цвета переливаются вдоль слова
- `#RRGGBB` — любой hex-цвет (обязательно в кавычках или через `=`!)

## Что можно менять

| Что | Флаг | В конфиге | Варианты |
|------|----------|------------|---------|
| Цвет текста | `--color` | `color` | `#00ff00`, `random`, `rainbow` |
| Цвет фона | `--background` | `background` | `#111111`, `none` |
| Шрифт | `--font` | `font` | `Standard`, `Slant`, `Doom`, `ANSI Shadow`, свой `.flf` |
| Анимация | `--animation` | `animation` | `none`, `bounce`, `wave`, `pulse`, `rainbow` |
| Скорость | `--speed` | `speed` | кадров в секунду |
| Текст приглашения | — | `prompt` | любой текст |

Конфиг `~/.config/zxword/config.toml` создаётся автоматически при первом запуске.

## Анимации

| Имя | Что делает |
|------|--------------|
| `none` | слово просто стоит по центру |
| `bounce` | отскакивает от краёв терминала, как логотип DVD |
| `wave` | буквы подпрыгивают по очереди, как синусоида |
| `pulse` | слово «дышит» — пульсирует яркость |
| `rainbow` | цвета переливаются вдоль слова, как радужный градиент |

## Лицензия

MIT — делай что хочешь, просто упомяни экосистему ZXCraft.