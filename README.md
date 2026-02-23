# fuckit

A dead-simple CLI tool that stages everything, commits with your message, and pushes — after a quick confirmation.

## Usage

```sh
fuckit "Your commit message"
```

It will:
1. Show all changed files (`git status --short`)
2. Ask you to confirm
3. `git add -A` → `git commit -m "..."` → `git push`

**Confirm:** `Enter` or `y`  
**Cancel:** `Ctrl+C` or `Esc`

## Install

```sh
git clone https://github.com/1jmdev/fuckit-git.git
cd fuckit-git
cargo install --path .
```

Requires [Rust](https://rustup.rs/) and `git` in your PATH.

## License

MIT
