use std::env;
use std::fs;
use std::process::Command;

fn main() {
    let info = [
        ("󰣇", "OS", os()),
        ("󰌢", "Host", host()),
        ("", "Kernel", read("/proc/sys/kernel/osrelease")),
        ("󰅐", "Uptime", uptime()),
        ("󰏖", "Packages", packages()),
        ("", "Shell", shell()),
        ("󰧨", "DE", var("XDG_CURRENT_DESKTOP")),
        ("", "WM", wm()),
        ("󰏘", "Theme", gtk("gtk-theme-name")),
        ("󰀻", "Icons", gtk("gtk-icon-theme-name")),
        ("", "Terminal", terminal()),
        ("", "CPU", cpu()),
        ("󰢮", "GPU", gpu()),
        ("󰍛", "Memory", memory("MemTotal", "MemAvailable")),
        ("󰓡", "Swap", memory("SwapTotal", "SwapFree")),
        ("󰋊", "Disk", disk()),
        ("󰁹", "Battery", battery()),
    ];

    let path = format!("{}/.config/swift/logo.txt", var("HOME"));
    let text = fs::read_to_string(path).unwrap_or_default();
    let logo: Vec<&str> = text.lines().collect();
    let width = logo.iter().map(|l| l.chars().count()).max().unwrap_or(0) + 3;

    let white = "\x1b[38;2;245;250;245m";
    let grey = "\x1b[38;2;175;185;180m";
    let lgreen = "\x1b[38;2;110;225;140m";
    let dgreen = "\x1b[38;2;50;145;80m";
    let shadow = "\x1b[38;2;22;75;40m";
    let reset = "\x1b[0m";

    let user = var("USER");
    let host_name = read("/etc/hostname");
    let line = "─".repeat(user.chars().count() + host_name.chars().count() + 1);

    let mut right = vec![
        format!("{white}{user}{lgreen}@{white}{host_name}{reset}"),
        format!("{grey}{line}{reset}"),
    ];
    for (icon, name, value) in info {
        if value != "unknown" && value != "no battery" {
            right.push(format!("{dgreen}{icon} {grey}{name:<10}{lgreen}{value}{reset}"));
        }
    }
    right.push(String::new());
    right.push(format!("{white}● {grey}● {lgreen}● {dgreen}● {shadow}●{reset}"));

    println!();
    let grid: Vec<Vec<char>> = logo.iter().map(|l| l.chars().collect()).collect();
    let get = |r: usize, c: usize| -> char {
        grid.get(r).and_then(|row| row.get(c)).copied().unwrap_or(' ')
    };
    let cols = width + 2;
    for i in 0..right.len().max(logo.len() + 1) {
        let text = right.get(i).map(String::as_str).unwrap_or("");
        let mut out = String::new();
        for j in 0..cols {
            let fg = get(i, j);
            let bg = if i >= 1 && j >= 2 { get(i - 1, j - 2) } else { ' ' };
            if fg != ' ' {
                let c = match fg {
                    '*' => white,
                    '+' => grey,
                    '=' => lgreen,
                    _ => dgreen,
                };
                out.push_str(&format!("{c}{fg}"));
            } else if bg != ' ' {
                out.push_str(&format!("{shadow}{bg}"));
            } else {
                out.push(' ');
            }
        }
        println!("  {out}{reset}{text}");
    }
    println!();
}

fn read(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text.trim().to_string(),
        Err(_) => String::from("unknown"),
    }
}

fn var(name: &str) -> String {
    env::var(name).unwrap_or(String::from("unknown"))
}

fn os() -> String {
    for line in read("/etc/os-release").lines() {
        if let Some(name) = line.strip_prefix("PRETTY_NAME=") {
            return name.replace('"', "");
        }
    }
    String::from("unknown")
}

fn host() -> String {
    let raw = read("/sys/class/dmi/id/product_name").replace('_', " ");
    let mut parts: Vec<&str> = Vec::new();
    for w in raw.split_whitespace() {
        if !parts.contains(&w) {
            parts.push(w);
        }
    }
    parts.join(" ")
}

fn uptime() -> String {
    let text = read("/proc/uptime");
    let first = text.split('.').next().unwrap_or("0");
    let secs: u64 = first.parse().unwrap_or(0);
    format!("{}d {}h {}m", secs / 86400, secs % 86400 / 3600, secs % 3600 / 60)
}

fn packages() -> String {
    match fs::read_dir("/var/lib/pacman/local") {
        Ok(dir) => {
            let count = dir.flatten().filter(|e| e.path().is_dir()).count();
            format!("{} (pacman)", count)
        }
        Err(_) => String::from("unknown"),
    }
}

fn shell() -> String {
    let full = var("SHELL");
    full.rsplit('/').next().unwrap_or("unknown").to_string()
}

fn wm() -> String {
    let known = [
        "Hyprland", "hyprland", "niri", "sway", "river", "labwc", "mango",
        "kwin_wayland", "kwin_x11", "gnome-shell", "xfwm4", "i3", "bspwm",
        "openbox", "awesome", "qtile", "dwm",
    ];
    if let Ok(dir) = fs::read_dir("/proc") {
        for entry in dir.flatten() {
            let name = read(&format!("{}/comm", entry.path().display()));
            if known.contains(&name.as_str()) {
                return name;
            }
        }
    }
    String::from("unknown")
}

fn gtk(key: &str) -> String {
    let path = format!("{}/.config/gtk-3.0/settings.ini", var("HOME"));
    for line in read(&path).lines() {
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == key {
                return v.trim().to_string();
            }
        }
    }
    String::from("unknown")
}

fn terminal() -> String {
    let skip = ["fish", "bash", "zsh", "sh", "cargo", "swift", "sudo", "su"];
    let mut pid = std::process::id().to_string();
    for _ in 0..10 {
        let status = read(&format!("/proc/{}/status", pid));
        let parent = status.lines().find_map(|l| l.strip_prefix("PPid:"));
        pid = match parent {
            Some(p) => p.trim().to_string(),
            None => break,
        };
        if pid == "0" || pid == "1" {
            break;
        }
        let name = read(&format!("/proc/{}/comm", pid));
        if !skip.contains(&name.as_str()) {
            return name;
        }
    }
    var("TERM")
}

fn cpu() -> String {
    for line in read("/proc/cpuinfo").lines() {
        if line.starts_with("model name") {
            if let Some((_, name)) = line.split_once(':') {
                return name
                    .replace("(R)", "")
                    .replace("(TM)", "")
                    .replace("CPU ", "")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }
    }
    String::from("unknown")
}

fn gpu() -> String {
    let output = match Command::new("lspci").output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => return String::from("install pciutils"),
    };
    let mut cards = Vec::new();
    for line in output.lines() {
        if line.contains("VGA") || line.contains("3D controller") {
            if let Some((_, name)) = line.split_once(": ") {
                let clean = if let (Some(a), Some(b)) = (name.find('['), name.rfind(']')) {
                    let brand = name.split_whitespace().next().unwrap_or("");
                    format!("{} {}", brand, &name[a + 1..b])
                } else {
                    name.split(" (rev").next().unwrap_or(name).to_string()
                };
                cards.push(clean);
            }
        }
    }
    if cards.is_empty() {
        return String::from("unknown");
    }
    cards.join(" | ")
}

fn memory(total_key: &str, free_key: &str) -> String {
    let text = read("/proc/meminfo");
    let get = |key: &str| -> f64 {
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix(key) {
                let number = rest.split_whitespace().nth(1).unwrap_or("0");
                return number.parse().unwrap_or(0.0);
            }
        }
        0.0
    };
    let total = get(total_key);
    if total == 0.0 {
        return String::from("unknown");
    }
    let used = total - get(free_key);
    let pct = (used / total * 100.0).round() as u64;
    let gib = 1024.0 * 1024.0;
    format!("{:.1} / {:.1} GiB ({}%)", used / gib, total / gib, pct)
}

fn disk() -> String {
    let output = match Command::new("df").args(["-B1", "/"]).output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => return String::from("unknown"),
    };
    if let Some(line) = output.lines().nth(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 5 {
            let total: f64 = cols[1].parse().unwrap_or(0.0);
            let used: f64 = cols[2].parse().unwrap_or(0.0);
            let gib = 1024.0 * 1024.0 * 1024.0;
            if total > 0.0 {
                return format!(
                    "{:.1} / {:.1} GiB ({}%)",
                    used / gib,
                    total / gib,
                    cols[4].trim_end_matches('%')
                );
            }
        }
    }
    String::from("unknown")
}

fn battery() -> String {
    for n in 0..3 {
        let cap_path = format!("/sys/class/power_supply/BAT{}/capacity", n);
        if let Ok(level) = fs::read_to_string(cap_path) {
            let status_path = format!("/sys/class/power_supply/BAT{}/status", n);
            let status = fs::read_to_string(status_path).unwrap_or_default();
            let st = status.trim();
            if st.is_empty() || st == "Unknown" {
                return format!("{}%", level.trim());
            }
            return format!("{}% ({})", level.trim(), st);
        }
    }
    String::from("no battery")
}
