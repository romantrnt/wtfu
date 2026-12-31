use anyhow::{Result, ensure};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode::*, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Color, Print, ResetColor, SetBackgroundColor as Bg, SetForegroundColor as Fg},
    terminal::*,
};
use std::io::{IsTerminal, Write, stdout};
use std::time::Duration;

// Digital grid and glyphs ported from Brett Robinson's peaclock.
// See docs/peaclock-LICENSE.
const GLYPHS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2; 5],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 1],
];
fn grid(m: u64) -> [[bool; 17]; 5] {
    let mut rows = [[false; 17]; 5];
    for (x, n) in [
        (0, m / 600),
        (4, m / 60 % 10),
        (10, m % 60 / 10),
        (14, m % 10),
    ] {
        for (y, r) in rows.iter_mut().enumerate() {
            r[8] = y % 2 == 1;
            for j in 0..3 {
                r[x + j] = GLYPHS[n as usize][y] & (4 >> j) != 0;
            }
        }
    }
    rows
}
pub struct Screen;
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(stdout(), ResetColor, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}
pub fn open() -> Result<Screen> {
    ensure!(
        stdout().is_terminal() && std::io::stdin().is_terminal(),
        "open a terminal or use --headless"
    );
    enable_raw_mode()?;
    let s = Screen;
    execute!(
        stdout(),
        EnterAlternateScreen,
        Hide,
        Bg(Color::Black),
        Clear(ClearType::All)
    )?;
    Ok(s)
}
pub fn key(wait: Duration) -> Result<Option<event::KeyCode>> {
    if event::poll(wait)?
        && let Event::Key(k) = event::read()?
        && k.kind != KeyEventKind::Release
    {
        return Ok(Some(
            if k.code == Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                Esc
            } else {
                k.code
            },
        ));
    }
    Ok(None)
}
pub fn setup(mut agent: bool) -> Result<Option<(Vec<String>, bool)>> {
    let mut t = [1u8, 0, 0, 0];
    let mut i = 0;
    let mut times: Vec<String> = vec![];
    loop {
        let (w, h) = size()?;
        let x = w.saturating_sub(32) / 2;
        let y = h.saturating_sub(7) / 2;
        let mut out = stdout();
        let value = format!("{}{}:{}{}", t[0], t[1], t[2], t[3]);
        queue!(
            out,
            Clear(ClearType::All),
            MoveTo(x, y),
            Print(format!("WTFU   /   local time   {:02}/20", times.len() + 1)),
            MoveTo(x, y + 2)
        )?;
        for (j, d) in t.iter().enumerate() {
            if j == 2 {
                queue!(out, Print(":"))?;
            }
            if j == i {
                queue!(out, Bg(Color::White), Fg(Color::Black))?;
            }
            queue!(out, Print(d), ResetColor, Bg(Color::Black))?;
        }
        queue!(
            out,
            Print(if agent {
                "    [a] agent on"
            } else {
                "    [a] agent off"
            }),
            MoveTo(x, y + 4),
            Print("Enter arm   + add   Esc quit"),
            MoveTo(x, y + 5),
            Print("Del undo    arrows / 0-9 set"),
            MoveTo(x, y + 3),
            Print(format!(
                "{:>width$}",
                "^",
                width = i + 1 + usize::from(i >= 2)
            ))
        )?;
        if h >= 16 && w >= 32 && !times.is_empty() {
            for (r, chunk) in times.chunks(5).enumerate() {
                queue!(out, MoveTo(x, y + 7 + r as u16), Print(chunk.join(" ")))?;
            }
        }
        out.flush()?;
        match key(Duration::from_secs(30))? {
            Some(Esc | Char('q')) => return Ok(None),
            Some(Enter) => {
                times.push(value);
                return Ok(Some((times, agent)));
            }
            Some(Char('+')) if times.len() < 19 => {
                times.push(value);
                i = 0;
            }
            Some(Delete) => {
                times.pop();
            }
            Some(Char('a')) => agent = !agent,
            Some(Left | Backspace) => i = (i + 3) % 4,
            Some(Right) => i = (i + 1) % 4,
            Some(c) => {
                let max = match i {
                    0 => 2,
                    1 if t[0] == 2 => 3,
                    2 => 5,
                    _ => 9,
                };
                let n = match c {
                    Up => (t[i] + 1) % (max + 1),
                    Down => (t[i] + max) % (max + 1),
                    Char(d) if d.is_ascii_digit() => d as u8 - b'0',
                    _ => continue,
                };
                if n <= max {
                    t[i] = n;
                    if t[0] == 2 {
                        t[1] = t[1].min(3)
                    }
                    if matches!(c, Char(_)) {
                        i = (i + 1) % 4;
                    }
                }
            }
            _ => (),
        }
    }
}
fn layout(w: u16, h: u16, n: u16) -> (u16, u16, u16) {
    let cols = (1..=n)
        .max_by_key(|&c| {
            let (a, b) = (w / c, h / n.div_ceil(c));
            (a.min(b.saturating_mul(34) / 6), a.min(b.saturating_mul(5)))
        })
        .unwrap();
    (cols, w / cols, h / n.div_ceil(cols))
}
pub fn draw(
    minutes: &[u64],
    (width, height): (u16, u16),
    phase: f32,
    focus: Option<usize>,
) -> Result<()> {
    let mono = std::env::var_os("NO_COLOR").is_some_and(|s| !s.is_empty());
    let mut out = Vec::new();
    queue!(out, crossterm::terminal::BeginSynchronizedUpdate)?;
    queue!(out, Bg(Color::Black), Clear(ClearType::All))?;
    let (cols, w, h) = layout(width, height, minutes.len() as u16);
    let date = chrono::Local::now();
    for (i, &m) in minutes.iter().enumerate() {
        let x = i as u16 % cols * w;
        let y = i as u16 / cols * h;
        let ring = m == 0;
        let level = if ring {
            (217. + 36. * phase.cos()) as u8
        } else {
            246
        };
        let ink = if m <= 60 {
            if !matches!(
                std::env::var("COLORTERM").as_deref(),
                Ok("truecolor" | "24bit")
            ) {
                Color::AnsiValue(if level < 200 { 160 } else { 196 })
            } else {
                Color::Rgb {
                    r: level,
                    g: 49,
                    b: 49,
                }
            }
        } else {
            Color::White
        };
        let footer = ring && h >= 3 && w >= 8;
        let area = h - if footer {
            if h >= 8 { 2 } else { 1 }
        } else {
            0
        };
        let gap = u16::from(minutes.len() > 1);
        let unit = ((w.saturating_sub(gap) as f32 / 34.).min(area.saturating_sub(gap) as f32 / 5.))
            .floor()
            .min(128.);
        let zoom = if ring && unit >= 2. {
            0.91 + 0.058 * phase.cos() + 0.032 * (2. * phase).cos()
        } else {
            1.
        };
        let sx = if unit < 1. && w >= 17 + gap && area >= 5 + gap {
            1.
        } else {
            2. * unit * zoom
        };
        let sy = unit.max(1.) * zoom;
        if sx < 1. || area < 5 {
            if w >= 5 && area > 0 {
                queue!(
                    out,
                    MoveTo(x + (w - 5) / 2, y + area / 2),
                    Fg(ink),
                    Print(format!("{:02}:{:02}", m / 60, m % 60))
                )?;
            }
        } else {
            let left = x + (w - (17. * sx).round() as u16) / 2;
            let top = y + (area - (5. * sy).round() as u16) / 2;
            queue!(out, Bg(ink))?;
            for (r, row) in grid(m).iter().enumerate() {
                let y1 = top + (r as f32 * sy).round() as u16;
                let y2 = top + ((r + 1) as f32 * sy).round() as u16;
                for (c, on) in row.iter().enumerate() {
                    if !on {
                        continue;
                    }
                    let x1 = left + (c as f32 * sx).round() as u16;
                    let x2 = left + ((c + 1) as f32 * sx).round() as u16;
                    for yy in y1..y2 {
                        queue!(
                            out,
                            MoveTo(x1, yy),
                            Print((if mono { "█" } else { " " }).repeat((x2 - x1) as usize))
                        )?;
                    }
                }
            }
        }
        queue!(out, Bg(Color::Black), Fg(Color::White))?;
        if footer {
            let label = date
                .format(if w >= 20 { "%a %b %d  %T" } else { "%T" })
                .to_string();
            queue!(
                out,
                MoveTo(x + (w - label.len() as u16) / 2, y + h - 1),
                Print(label)
            )?;
        }
        if focus == Some(i) && h > 0 && w > 0 {
            queue!(out, MoveTo(x, y), Print(">"))?;
        }
    }
    queue!(out, crossterm::terminal::EndSynchronizedUpdate)?;
    stdout().write_all(&out)?;
    stdout().flush()?;
    Ok(())
}
#[test]
fn tiles_fit() {
    for n in 1..=20 {
        let (c, w, h) = layout(80, 24, n);
        assert!(c * w <= 80 && h * n.div_ceil(c) <= 24 && w >= 5 && h >= 1);
    }
}
#[test]
fn peaclock_one_hour() {
    let r = grid(60);
    assert_eq!(
        r[0],
        [
            true, true, true, false, false, true, false, false, false, false, true, true, true,
            false, true, true, true
        ]
    );
    assert!(r[1][8] && r[3][8] && !r[2][8]);
}
