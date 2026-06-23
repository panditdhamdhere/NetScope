# Deployment Guide

NetScope is a **desktop application** (Tauri). It does not run as a traditional web app — users download and install it on their machine. "Going live" means publishing installable binaries via **GitHub Releases**.

---

## Step 1 — Push to GitHub

### 1. Create a repository on GitHub

1. Go to [github.com/new](https://github.com/new)
2. Name it `NetScope` (or any name you prefer)
3. Leave it **empty** (no README, no .gitignore)
4. Click **Create repository**

### 2. Initialize git and push

```bash
cd /Users/panditdhamdhere/Desktop/NetScope

git init
git add .
git commit -m "Initial release: NetScope v0.1.0

Real-time network connection visualizer built with Rust, Tauri v2,
and React Flow. Includes CI/CD, WebSocket API, and threat detection."

git branch -M main
git remote add origin https://github.com/YOUR_USERNAME/NetScope.git
git push -u origin main
```

Replace `YOUR_USERNAME` with your GitHub username.

---

## Step 2 — Production build (local)

Build an installable app on your Mac:

```bash
npm install
npm run tauri build
```

Output locations:

| Platform | Output |
|----------|--------|
| macOS | `src-tauri/target/release/bundle/macos/NetScope.app` |
| macOS installer | `src-tauri/target/release/bundle/dmg/NetScope_0.1.0_aarch64.dmg` |

Double-click the `.dmg` to install. Share the `.dmg` file directly, or use GitHub Releases (Step 3).

---

## Step 3 — Automated releases (recommended)

Every git tag starting with `v` triggers a GitHub Action that builds for **macOS, Linux, and Windows** and uploads installers to GitHub Releases.

```bash
# Bump version in package.json, src-tauri/Cargo.toml, and tauri.conf.json first
git add .
git commit -m "chore: bump version to v0.1.0"
git push

git tag v0.1.0
git push origin v0.1.0
```

Within ~15–30 minutes, go to **GitHub → Releases** and you'll see downloadable assets:

- `NetScope_*_aarch64.dmg` — macOS Apple Silicon
- `NetScope_*_x64.dmg` — macOS Intel
- `.deb` / `.AppImage` — Linux
- `.msi` / `.exe` — Windows

That release page **is your live distribution channel**.

---

## Step 4 — Enable GitHub Actions

After pushing, verify CI is green:

1. Open your repo on GitHub
2. Go to **Actions** tab
3. You should see the **CI** workflow run on push to `main`
4. After tagging `v0.1.0`, the **Release** workflow builds installers

If Actions are disabled, enable them under **Settings → Actions → General**.

---

## Step 5 — Share with users

Add this to your GitHub README or website:

```markdown
## Download

Get the latest release for your platform:
https://github.com/YOUR_USERNAME/NetScope/releases/latest
```

Users download, install, and run — no server hosting required.

---

## Development vs production

| Command | Use case |
|---------|----------|
| `npm run dev` | Frontend only — **no network data** |
| `npm run tauri dev` | Full app with live monitoring |
| `npm run tauri build` | Production installer |

---

## Optional: macOS code signing & notarization

For public distribution outside GitHub, Apple requires signing and notarization. Set these GitHub Secrets for signed releases:

| Secret | Description |
|--------|-------------|
| `APPLE_CERTIFICATE` | Base64-encoded `.p12` certificate |
| `APPLE_CERTIFICATE_PASSWORD` | Certificate password |
| `APPLE_SIGNING_IDENTITY` | e.g. `Developer ID Application: Your Name` |
| `APPLE_ID` | Apple ID email |
| `APPLE_PASSWORD` | App-specific password |
| `APPLE_TEAM_ID` | Team ID from developer.apple.com |

See [Tauri macOS code signing docs](https://v2.tauri.app/distribute/sign/macos/).

For personal / open-source use, unsigned builds from GitHub Releases work — users may need to right-click → Open on first launch.

---

## Optional: auto-updater

Tauri supports in-app updates. To enable later:

1. Set `"createUpdaterArtifacts": true` in `tauri.conf.json`
2. Add `tauri-plugin-updater`
3. Host update manifests on GitHub Releases

See [Tauri updater docs](https://v2.tauri.app/plugin/updater/).

---

## Version checklist

When releasing a new version:

1. Update `version` in `package.json`
2. Update `version` in `src-tauri/Cargo.toml`
3. Update `version` in `src-tauri/tauri.conf.json`
4. Add entry to `CHANGELOG.md`
5. Commit, tag (`v0.2.0`), push tag

---

## WebSocket API in production

The WebSocket server (`ws://127.0.0.1:9876/ws`) runs locally inside the app — it is not exposed to the internet. External tools on the same machine can subscribe to live graph updates.

---

## Troubleshooting

| Issue | Fix |
|-------|-----|
| CI fails on Linux | Check Actions log; webkit/gtk deps are installed in workflow |
| Release workflow doesn't run | Ensure tag matches `v*` pattern (e.g. `v0.1.0`) |
| macOS "app is damaged" | Sign the app, or users use Right-click → Open |
| Empty graph | Run via `npm run tauri dev`, not browser-only `npm run dev` |
