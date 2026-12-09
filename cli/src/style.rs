use std::fmt::Display;
use std::io::IsTerminal;
use std::sync::OnceLock;

use crate::mark::{MARK, Rgb};

#[derive(Clone, Copy, PartialEq)]
enum Depth {
    None,
    Ansi256,
    True,
}

fn depth_for(stream_is_tty: bool) -> Depth {
    let off = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
        || std::env::var("TERM").as_deref() == Ok("dumb")
        || crate::ask::agent().is_some();
    if off || !stream_is_tty {
        return Depth::None;
    }
    if std::env::var_os("FORCE_COLOR").is_some()
        || std::env::var("COLORTERM").is_ok_and(|v| v.contains("truecolor") || v.contains("24bit"))
        || std::env::var("TERM_PROGRAM").is_ok_and(|v| {
            matches!(
                v.as_str(),
                "iTerm.app" | "WezTerm" | "ghostty" | "vscode" | "rex"
            )
        })
    {
        Depth::True
    } else {
        Depth::Ansi256
    }
}

fn depth() -> Depth {
    static D: OnceLock<Depth> = OnceLock::new();
    *D.get_or_init(|| depth_for(std::io::stdout().is_terminal()))
}

fn err_depth() -> Depth {
    static D: OnceLock<Depth> = OnceLock::new();
    *D.get_or_init(|| depth_for(std::io::stderr().is_terminal()))
}

pub fn on() -> bool {
    depth() != Depth::None
}

const GREEN: Rgb = (47, 201, 118);
const RED: Rgb = (232, 84, 74);

fn cube(c: u8) -> u8 {
    if c < 48 {
        0
    } else if c < 115 {
        1
    } else {
        (c - 35) / 40
    }
}

fn code(d: Depth, layer: u8, (r, g, b): Rgb) -> String {
    match d {
        Depth::True => format!("{layer};2;{r};{g};{b}"),
        _ => format!("{layer};5;{}", 16 + 36 * cube(r) + 6 * cube(g) + cube(b)),
    }
}

fn paint(d: Depth, sgr: &str, s: impl Display) -> String {
    if d == Depth::None {
        s.to_string()
    } else {
        format!("\x1b[{sgr}m{s}\x1b[0m")
    }
}

pub fn bold(s: impl Display) -> String {
    paint(depth(), "1", s)
}

pub fn dim(s: impl Display) -> String {
    paint(depth(), "2", s)
}

pub fn green(s: impl Display) -> String {
    let d = depth();
    paint(d, &code(d, 38, GREEN), s)
}

pub fn done(s: impl Display) -> String {
    if on() {
        format!("{} {s}", green("✓"))
    } else {
        s.to_string()
    }
}

pub fn error_prefix() -> String {
    let d = err_depth();
    paint(d, &format!("1;{}", code(d, 38, RED)), "presto:")
}

pub fn mark_lines() -> Vec<String> {
    let d = depth();
    if d == Depth::None {
        return Vec::new();
    }
    MARK.iter()
        .map(|row| {
            let mut line = String::new();
            for &(top, bottom) in row.iter() {
                match (top, bottom) {
                    (None, None) => line.push(' '),
                    (Some(t), None) => line.push_str(&format!("\x1b[{}m▀\x1b[0m", code(d, 38, t))),
                    (None, Some(b)) => line.push_str(&format!("\x1b[{}m▄\x1b[0m", code(d, 38, b))),
                    (Some(t), Some(b)) => line.push_str(&format!(
                        "\x1b[{};{}m▀\x1b[0m",
                        code(d, 38, t),
                        code(d, 48, b)
                    )),
                }
            }
            line
        })
        .collect()
}

pub fn banner(lines: &[String]) {
    let art = mark_lines();
    if art.is_empty() {
        for l in lines {
            println!("{l}");
        }
        println!();
        return;
    }
    let start = art.len().saturating_sub(lines.len()) / 2;
    println!();
    for (i, a) in art.iter().enumerate() {
        let text = i.checked_sub(start).and_then(|j| lines.get(j));
        match text {
            Some(t) => println!("  {a}   {t}"),
            None => println!("  {a}"),
        }
    }
    println!();
}
