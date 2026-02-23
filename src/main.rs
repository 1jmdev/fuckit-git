use std::env;
use std::io::{self, Write};
use std::process::{exit, Command};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::style::{Color, Print, ResetColor, SetForegroundColor};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use crossterm::ExecutableCommand;

// Green = added/new, Orange = modified, Red = deleted
#[derive(Clone)]
enum ChangeKind {
    Added,
    Modified,
    Deleted,
}

impl ChangeKind {
    fn color(&self) -> Color {
        match self {
            ChangeKind::Added => Color::Green,
            ChangeKind::Modified => Color::Rgb {
                r: 255,
                g: 140,
                b: 0,
            },
            ChangeKind::Deleted => Color::Red,
        }
    }
}

fn parse_kind(c: char) -> Option<ChangeKind> {
    match c {
        'A' | '?' => Some(ChangeKind::Added),
        'M' | 'R' | 'C' | 'U' => Some(ChangeKind::Modified),
        'D' => Some(ChangeKind::Deleted),
        _ => None,
    }
}

struct FileEntry {
    name: String,
    kind: ChangeKind,
}

struct StatusGroups {
    staged: Vec<FileEntry>,
    not_staged: Vec<FileEntry>,
}

fn get_status() -> StatusGroups {
    let output = Command::new("git")
        .args(["status", "--short"])
        .output()
        .expect("failed to run git status");

    let mut staged: Vec<FileEntry> = vec![];
    let mut not_staged: Vec<FileEntry> = vec![];

    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if line.len() < 3 {
            continue;
        }
        let x = line.chars().nth(0).unwrap_or(' ');
        let y = line.chars().nth(1).unwrap_or(' ');
        let file = line[3..].to_string();

        // Untracked (??) goes into not staged as "added"
        if x == '?' && y == '?' {
            not_staged.push(FileEntry {
                name: file,
                kind: ChangeKind::Added,
            });
            continue;
        }

        if let Some(kind) = parse_kind(x) {
            staged.push(FileEntry {
                name: file.clone(),
                kind,
            });
        }
        if let Some(kind) = parse_kind(y) {
            not_staged.push(FileEntry { name: file, kind });
        }
    }

    StatusGroups { staged, not_staged }
}

fn run_git(args: &[&str]) -> (bool, String) {
    let output = Command::new("git")
        .args(args)
        .output()
        .expect("failed to run git");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (output.status.success(), format!("{}{}", stdout, stderr))
}

fn print_group(label: &str, files: &[FileEntry]) {
    if files.is_empty() {
        return;
    }
    let mut stdout = io::stdout();
    // Label in default/white
    stdout.execute(Print(format!("{}:\n", label))).unwrap();
    for f in files {
        stdout.execute(SetForegroundColor(f.kind.color())).unwrap();
        stdout.execute(Print(format!("  {}\n", f.name))).unwrap();
        stdout.execute(ResetColor).unwrap();
    }
}

fn confirm_prompt() -> bool {
    let mut stdout = io::stdout();
    stdout
        .execute(Print(
            "\nPush? [Enter/y to confirm, Ctrl+C/Esc to cancel]: ",
        ))
        .unwrap();
    stdout.flush().unwrap();

    enable_raw_mode().unwrap();
    let result = loop {
        if let Ok(Event::Key(KeyEvent {
            code, modifiers, ..
        })) = event::read()
        {
            match (code, modifiers) {
                (KeyCode::Enter, _) | (KeyCode::Char('y'), _) | (KeyCode::Char('Y'), _) => {
                    break true;
                }
                (KeyCode::Esc, _) => {
                    break false;
                }
                (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                    break false;
                }
                _ => {}
            }
        }
    };
    disable_raw_mode().unwrap();
    println!();
    result
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: fuckit \"Commit message\"");
        exit(1);
    }

    let commit_msg = args[1..].join(" ");

    let (in_repo, _) = run_git(&["rev-parse", "--is-inside-work-tree"]);
    if !in_repo {
        eprintln!("Not inside a git repository.");
        exit(1);
    }

    let status = get_status();

    if status.staged.is_empty() && status.not_staged.is_empty() {
        println!("Nothing to commit, working tree clean.");
        exit(0);
    }

    println!();
    print_group("staged", &status.staged);
    if !status.staged.is_empty() && !status.not_staged.is_empty() {
        println!();
    }
    print_group("not staged", &status.not_staged);

    if !confirm_prompt() {
        println!("Aborted.");
        exit(0);
    }

    let (ok, out) = run_git(&["add", "-A"]);
    if !ok {
        eprintln!("git add failed:\n{}", out);
        exit(1);
    }

    let (ok, out) = run_git(&["commit", "-m", &commit_msg]);
    if !ok {
        eprintln!("git commit failed:\n{}", out);
        exit(1);
    }

    let (ok, out) = run_git(&["push"]);
    if !ok {
        eprintln!("git push failed:\n{}", out);
        exit(1);
    }

    let mut stdout = io::stdout();
    stdout.execute(SetForegroundColor(Color::Green)).unwrap();
    stdout
        .execute(Print(format!("Done. Pushed: \"{}\"\n", commit_msg)))
        .unwrap();
    stdout.execute(ResetColor).unwrap();
}
