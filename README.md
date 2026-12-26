<div align="center">

# ⚡ SWIFT

**A fast, lightweight, zero-dependency Linux system fetch tool written in Rust.**

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black)
![Zero Dependencies](https://img.shields.io/badge/Dependencies-0-2ea44f?style=for-the-badge)

</div>

---

## ✨ Features

| Feature | Details |
| :--- | :--- |
| 🎨 **5-Tone Shaded Logo** | Smooth multi-shade ASCII rendering with an offset drop shadow |
| 🖼️ **Custom ASCII Art** | Loads any plain-text logo from `~/.config/swift/logo.txt` |
| 🧹 **Clean Hardware Names** | Automatically trims noisy CPU, GPU, and Host strings |
| 📊 **Full System Stats** | OS, Kernel, Uptime, Pacman packages, Shell, DE/WM, GTK Theme/Icons, Terminal, Memory, Swap, Root Disk, and Battery status |
| 🔤 **Nerd Font Icons** | Minimal icon labels for fast scanning |
| 🚀 **Zero Crates** | Pure Rust standard library — instant compiles, tiny binary |

---

## 📋 Requirements

- **Rust & Cargo**
- **`pciutils`** (for GPU detection via `lspci`)
- **A Nerd Font** configured in your terminal (e.g., *JetBrainsMono Nerd Font*)

---

## 📦 Installation

```bash
git clone https://github.com/al-sharif515/SWIFT.git
cd SWIFT
cargo install --path .
```

Make sure `~/.cargo/bin` is in your `PATH`, then run:

```bash
swift
```

---

## 🖼️ Logo Setup

`swift` reads its ASCII art from `~/.config/swift/logo.txt`. Paste any plain-text ASCII art there, or generate one using `fastfetch`:

```bash
mkdir -p ~/.config/swift
fastfetch -l cachyos -s break --pipe false | sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' > ~/.config/swift/logo.txt
```

---

## ⚡ Auto-run on Terminal Start

**Fish** (`~/.config/fish/config.fish`):
```fish
if status is-interactive
    swift
end
```

**Bash / Zsh** (`~/.bashrc` or `~/.zshrc`):
```bash
swift
```

---

## 🤝 Contributors

- **[@al-sharif515](https://github.com/al-sharif515)** — Creator & Maintainer
- **Gemini** — AI Contributor (5-tone logo shading, hardware cleanup, Disk/Battery stats, Nerd Font icons, README)
- **Claude** — AI Contributor (Initial Rust architecture & core fetch logic)
