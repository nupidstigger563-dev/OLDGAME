# OLDGAME — download

Full package (game + source + readme):
https://files.catbox.moe/9nteos.zip
sha256 `ac733823ca9b9b98b00ff018726c8120ebd8fecf4337bdd2b0e308daabc134e3` (54.1 MB)

Game only (Windows x64, portable):
https://files.catbox.moe/fvgn81.zip
sha256 `a367edbe7b6d95c76e8d6f80499e517996647c89f65e0ae7fa2c6e6ff5b63612` (39.3 MB)

Source only (MIT, full Rust project):
https://files.catbox.moe/s2i39r.zip
sha256 `181a621bb6d743731a5f4361396d12c53f05c3c701b314513f80da51daad13c2` (14.8 MB)

## Run

1. Extract the archive.
2. Open `OLDGAME/` and launch `PLAY OLDGAME.bat` (or `OLDGAME.exe`).
3. The game ships portable software OpenGL beside the exe, so it runs even with no GPU drivers.

## Remake it

The `SOURCE/` folder is the entire MIT-licensed project: `Cargo.toml`, all `.rs` modules,
asset pipeline, README. Install Rust, then:

```
cd SOURCE
cargo build --release
```

Output: `target/release/OLDGAME.exe`. Copy `assets/` next to it (or run from `SOURCE/`).

If you need the source in a git repo:

```
cd SOURCE
git init
git add .
git commit -m "OLDGAME"
```

## Notes

- Windows x64. Single player. No engine dependency, no external runtime.
- Local copies also exist in the workspace: `OLDGAME\OLDGAME-win64.zip`, `OLDGAME\OLDGAME-source.zip`.

Temporary mirror of the full package (expires in about an hour):
https://tmpfiles.org/dl/wuAC2WNp5tT6/oldgame-all.zip

