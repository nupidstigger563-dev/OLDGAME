# OLDGAME — download

**Download page:** https://nupidstigger563-dev.github.io/OLDGAME/

**GitHub repo:** https://github.com/nupidstigger563-dev/OLDGAME

**Latest release:** https://github.com/nupidstigger563-dev/OLDGAME/releases/latest

Direct:
- Windows x64: https://github.com/nupidstigger563-dev/OLDGAME/releases/latest/download/OLDGAME-win64.zip
- Source (MIT): https://github.com/nupidstigger563-dev/OLDGAME/releases/latest/download/OLDGAME-source.zip

The win64 zip is built by GitHub Actions on a clean Windows runner, so you never need to compile locally.

## If Windows blocks it

The launcher clears the internet flag, but you can do it yourself:

```powershell
Get-ChildItem -Recurse -File | Unblock-File
```

or right-click the zip -> Properties -> Unblock before extracting.

## Build

```
git clone https://github.com/nupidstigger563-dev/OLDGAME.git
cd OLDGAME
cargo build --release
```

## Training version

Drop it in `C:\Users\Admin\Documents\Default Project\OLDGAME-TRAINING\`; it goes to the `training` branch:
https://github.com/nupidstigger563-dev/OLDGAME/tree/training
