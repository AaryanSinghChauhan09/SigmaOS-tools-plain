#![forbid(unsafe_code)]
//! SigmaOS-tools-plain — line-oriented text buffer CLI.
//!
//! Commands:
//!   view <file> [start] [end]     print numbered lines
//!   set <file> <line> <text>      replace a line
//!   ins <file> <line> <text>      insert before line
//!   del <file> <line>             delete a line
//!   stats <file>                  syntax + line/dirty info

use sigmaos_tools_plain::TextBuffer;
use std::io::Write;
use std::process::ExitCode;

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn load(path: &str) -> Result<TextBuffer, ExitCode> {
    TextBuffer::load(path).map_err(|e| {
        eprintln!("error: {path}: {e}");
        ExitCode::FAILURE
    })
}

fn save(buf: &TextBuffer) -> Result<(), ExitCode> {
    buf.save().map_err(|e| {
        eprintln!("save failed: {e}");
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: sigmaos-tools-plain view|set|ins|del|stats <file> ...");
        return ExitCode::from(2);
    }
    let cmd = args[0].as_str();
    let file = args[1].as_str();
    match cmd {
        "view" => {
            let buf = match load(file) {
                Ok(b) => b,
                Err(c) => return c,
            };
            let start: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
            let end: usize = args
                .get(3)
                .and_then(|s| s.parse().ok())
                .unwrap_or(usize::MAX);
            for (n, line) in buf.lines() {
                if n >= start && n <= end {
                    out(&format!("{n:>6}\t{line}"));
                }
            }
            ExitCode::SUCCESS
        }
        "set" | "ins" | "del" => {
            if args.len() < 3 {
                eprintln!("usage: sigmaos-tools-plain {cmd} <file> <line> [text]");
                return ExitCode::from(2);
            }
            let line: usize = match args[2].parse::<usize>() {
                Ok(n) if n >= 1 => n,
                _ => {
                    eprintln!("bad line number: {}", args[2]);
                    return ExitCode::from(2);
                }
            };
            let mut buf = match load(file) {
                Ok(b) => b,
                Err(c) => return c,
            };
            let idx = line - 1;
            let changed = match cmd {
                "set" => {
                    let text = args.get(3).cloned().unwrap_or_default();
                    buf.update_line(idx, &text)
                }
                "ins" => {
                    let text = args.get(3).cloned().unwrap_or_default();
                    buf.insert_line(idx, &text);
                    true
                }
                "del" => buf.delete_line(idx),
                _ => unreachable!(),
            };
            if !changed {
                eprintln!("line {line} out of range");
                return ExitCode::FAILURE;
            }
            if let Err(c) = save(&buf) {
                return c;
            }
            out(&format!("{cmd} line {line}"));
            ExitCode::SUCCESS
        }
        "stats" => {
            let buf = match load(file) {
                Ok(b) => b,
                Err(c) => return c,
            };
            out(&format!(
                "lines={} syntax={:?} dirty={} path={}",
                buf.line_count(),
                buf.detect_syntax(),
                buf.is_dirty(),
                buf.get_path()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            ));
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
