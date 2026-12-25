use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::process::Command;

/// Собранная системная информация.
#[derive(Debug, Clone, Default)]
pub struct SystemInfo {
    pub distro_id: String,
    pub distro_name: String,
    pub distro_version: String,
    pub host: String,
    pub kernel: String,
    pub uptime: String,
    pub packages: Option<(usize, String)>,
    pub shell: String,
    pub de_wm: String,
    pub mem_used_mib: u64,
    pub mem_total_mib: u64,
}

/// Собрать информацию о текущей системе.
pub fn detect() -> SystemInfo {
    let mut info = SystemInfo::default();
    let os_release = read_os_release();

    let id_from_release = os_release.get("ID").cloned().unwrap_or_default();
    let id_like = os_release.get("ID_LIKE").cloned().unwrap_or_default();
    let file_id = guess_id_from_release_files();

    info.distro_id = if !id_from_release.is_empty() {
        id_from_release
    } else if !id_like.is_empty() {
        normalize_id_like(&id_like)
    } else if !file_id.is_empty() {
        file_id
    } else {
        "unknown".into()
    };

    info.distro_name = os_release
        .get("PRETTY_NAME")
        .cloned()
        .unwrap_or_else(|| os_release.get("NAME").cloned().unwrap_or_default());
    info.distro_version = os_release.get("VERSION_ID").cloned().unwrap_or_default();

    info.host = read_host().unwrap_or_else(|_| "Unknown Host".into());
    info.kernel = read_kernel().unwrap_or_else(|_| "unknown".into());
    info.uptime = read_uptime().unwrap_or_else(|_| "0s".into());
    info.shell = read_shell();
    info.de_wm = read_de_wm();
    info.packages = count_packages();

    let (used, total) = read_memory();
    info.mem_used_mib = used;
    info.mem_total_mib = total;

    info
}

/// Распарсить содержимое /etc/os-release в map ключ -> значение.
pub fn parse_os_release(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = unquote_os_release_value(value.trim());
            if !key.is_empty() {
                map.insert(key.to_string(), value);
            }
        }
    }
    map
}

fn read_os_release() -> HashMap<String, String> {
    parse_os_release(&fs::read_to_string("/etc/os-release").unwrap_or_default())
}

fn unquote_os_release_value(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        value[1..value.len() - 1].to_string()
    } else {
        value.to_string()
    }
}

fn normalize_id_like(s: &str) -> String {
    let first = s.split_whitespace().next().unwrap_or(s);
    let known = [
        ("debian", "debian"),
        ("ubuntu", "ubuntu"),
        ("linuxmint", "mint"),
        ("mint", "mint"),
        ("arch", "arch"),
        ("fedora", "fedora"),
        ("rhel", "centos"),
        ("centos", "centos"),
        ("opensuse", "opensuse"),
        ("suse", "opensuse"),
        ("gentoo", "gentoo"),
        ("alpine", "alpine"),
        ("astra", "astra"),
        ("altlinux", "altlinux"),
        ("elementary", "elementary"),
        ("deepin", "deepin"),
        ("manjaro", "manjaro"),
        ("endeavouros", "endeavour"),
        ("pop", "popos"),
        ("zorin", "zorin"),
        ("kali", "kali"),
        ("raspbian", "raspbian"),
        ("slackware", "slackware"),
        ("rocky", "rocky"),
        ("alma", "almalinux"),
    ];
    known
        .iter()
        .find(|(k, _)| *k == first)
        .map(|(_, v)| v.to_string())
        .unwrap_or_else(|| first.to_string())
}

fn guess_id_from_release_files() -> String {
    let probes: &[(&str, &str)] = &[
        ("/etc/arch-release", "arch"),
        ("/etc/debian_version", "debian"),
        ("/etc/fedora-release", "fedora"),
        ("/etc/centos-release", "centos"),
        ("/etc/redhat-release", "centos"),
        ("/etc/alpine-release", "alpine"),
        ("/etc/gentoo-release", "gentoo"),
        ("/etc/Slackware", "slackware"),
        ("/etc/SUSE-release", "opensuse"),
        ("/etc/SuSE-release", "opensuse"),
        ("/etc/mandrake-release", "mandriva"),
        ("/etc/eos-release", "endeavour"),
        ("/etc/pop-os/pop-os.release", "popos"),
        ("/etc/astra_version", "astra"),
        ("/etc/altlinux-release", "altlinux"),
        ("/etc/rosa-release", "rosa"),
        ("/etc/redos-release", "redos"),
        ("/etc/elementaryos-release", "elementary"),
        ("/etc/deepin-release", "deepin"),
        ("/etc/manjaro-release", "manjaro"),
        ("/etc/endeavouros-release", "endeavour"),
        ("/etc/zorin-os-release", "zorin"),
        ("/etc/kali-version", "kali"),
        ("/etc/raspberrypi-release", "raspbian"),
        ("/etc/rocky-release", "rocky"),
        ("/etc/almalinux-release", "almalinux"),
        ("/etc/osbuilder", "osnova"),
        ("/etc/puppyversion", "puppy"),
    ];
    for (path, id) in probes {
        if Path::new(path).exists() {
            return id.to_string();
        }
    }
    String::new()
}

fn read_host() -> std::io::Result<String> {
    let content = fs::read_to_string("/sys/class/dmi/id/product_name")?;
    Ok(content.trim().to_string())
}

fn read_kernel() -> std::io::Result<String> {
    if let Ok(output) = Command::new("uname").arg("-r").output() {
        if output.status.success() {
            let release = String::from_utf8_lossy(&output.stdout);
            let trimmed = release.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_string());
            }
        }
    }
    fs::read_to_string("/proc/sys/kernel/osrelease").map(|s| s.trim().to_string())
}

fn read_uptime() -> std::io::Result<String> {
    let content = fs::read_to_string("/proc/uptime")?;
    let seconds: f64 = content
        .split_whitespace()
        .next()
        .unwrap_or("0")
        .parse()
        .unwrap_or(0.0);
    Ok(format_uptime(seconds))
}

/// Форматировать uptime (секунды) в человекочитаемую строку.
pub fn format_uptime(mut seconds: f64) -> String {
    if seconds.is_nan() || seconds < 0.0 {
        seconds = 0.0;
    }
    let total = seconds as u64;
    let days = total / 86400;
    let hours = (total % 86400) / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{}d", days));
    }
    if days > 0 || hours > 0 {
        parts.push(format!("{}h", hours));
    }
    if days > 0 || hours > 0 || minutes > 0 {
        parts.push(format!("{}m", minutes));
    }
    parts.push(format!("{}s", secs));
    parts.join(" ")
}

fn read_shell() -> String {
    if let Ok(shell) = std::env::var("SHELL") {
        if !shell.is_empty() {
            return Path::new(&shell)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
        }
    }
    if let Ok(user) = std::env::var("USER") {
        if let Ok(content) = fs::read_to_string("/etc/passwd") {
            for line in content.lines() {
                if line.starts_with(&format!("{}:", user)) {
                    let parts: Vec<&str> = line.split(':').collect();
                    if let Some(shell) = parts.get(6) {
                        return Path::new(shell)
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned();
                    }
                }
            }
        }
    }
    "unknown".into()
}

fn read_de_wm() -> String {
    for var in ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION", "CURRENT_DESKTOP"] {
        if let Ok(value) = std::env::var(var) {
            if !value.is_empty() {
                return value.split(':').next().unwrap_or(&value).to_string();
            }
        }
    }
    "Unknown".into()
}

/// Подсчитать количество установленных пакетов (по возможности).
pub fn count_packages() -> Option<(usize, String)> {
    let tries: &[(&str, &[&str])] = &[
        ("pacman", &["-Qq"]),
        ("dpkg-query", &["-l"]),
        ("rpm", &["-qa"]),
        ("apk", &["info"]),
        ("xbps-query", &["-l"]),
    ];

    for (command, arguments) in tries {
        let Ok(output) = Command::new(command).args(*arguments).output() else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let count: usize = match *command {
            "dpkg-query" => stdout.lines().filter(|line| line.starts_with("ii ")).count(),
            _ => stdout.lines().filter(|line| !line.trim().is_empty()).count(),
        };
        if count > 0 {
            return Some((count, command.to_string()));
        }
    }
    None
}

/// Распарсить /proc/meminfo: вернуть (MemTotal kB, MemAvailable kB).
pub fn parse_meminfo(content: &str) -> Option<(u64, u64)> {
    let mut total_kib: Option<u64> = None;
    let mut available_kib: Option<u64> = None;
    for line in content.lines() {
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value: u64 = value
                .trim()
                .split_whitespace()
                .next()
                .unwrap_or("0")
                .parse()
                .unwrap_or(0);
            match key {
                "MemTotal" => total_kib = Some(value),
                "MemAvailable" => available_kib = Some(value),
                _ => {}
            }
        }
    }
    match (total_kib, available_kib) {
        (Some(total), Some(available)) => Some((total, available)),
        _ => None,
    }
}

fn read_memory() -> (u64, u64) {
    let content = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let (total_kib, available_kib) = parse_meminfo(&content).unwrap_or((0, 0));
    let total_mib = total_kib / 1024;
    let used_mib = total_kib.saturating_sub(available_kib) / 1024;
    (used_mib, total_mib)
}

/// Отформатировать использование памяти: "использовано / всего".
pub fn format_memory(used_mib: u64, total_mib: u64) -> String {
    if total_mib == 0 {
        return "unknown".into();
    }
    let (divisor, unit) = if total_mib >= 1024 {
        (1024.0, "GiB")
    } else {
        (1.0, "MiB")
    };
    format!(
        "{:.1} / {:.1} {}",
        used_mib as f64 / divisor,
        total_mib as f64 / divisor,
        unit
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_os_release_works() {
        let content = r#"NAME="Debian GNU/Linux"
VERSION_ID="12"
PRETTY_NAME="Debian GNU/Linux 12 (bookworm)"
ID=debian
ID_LIKE="debian"
"#;
        let map = parse_os_release(content);
        assert_eq!(map.get("ID"), Some(&"debian".to_string()));
        assert_eq!(
            map.get("PRETTY_NAME"),
            Some(&"Debian GNU/Linux 12 (bookworm)".to_string())
        );
        assert_eq!(map.get("VERSION_ID"), Some(&"12".to_string()));
    }

    #[test]
    fn unquote_os_release_value_works() {
        assert_eq!(unquote_os_release_value(r#"fedora"#), "fedora");
        assert_eq!(unquote_os_release_value("plain"), "plain");
    }

    #[test]
    fn normalize_id_like_works() {
        assert_eq!(normalize_id_like("debian"), "debian");
        assert_eq!(normalize_id_like("arch"), "arch");
        assert_eq!(normalize_id_like("rhel fedora"), "centos");
        assert_eq!(normalize_id_like("linuxmint"), "mint");
        assert_eq!(normalize_id_like("astra"), "astra");
        assert_eq!(normalize_id_like("altlinux"), "altlinux");
        assert_eq!(normalize_id_like("manjaro"), "manjaro");
        assert_eq!(normalize_id_like("zorin"), "zorin");
        assert_eq!(normalize_id_like("kali"), "kali");
        assert_eq!(normalize_id_like("rocky"), "rocky");
        assert_eq!(normalize_id_like("something-weird"), "something-weird");
    }

    #[test]
    fn format_uptime_cases() {
        assert_eq!(format_uptime(0.0), "0s");
        assert_eq!(format_uptime(61.0), "1m 1s");
        assert_eq!(format_uptime(3661.0), "1h 1m 1s");
        assert_eq!(format_uptime(90061.0), "1d 1h 1m 1s");
        assert_eq!(format_uptime(-5.0), "0s");
    }

    #[test]
    fn parse_meminfo_works() {
        let content = "MemTotal:       8123456 kB\nMemAvailable:   4096000 kB\nSwapTotal:      2097148 kB\n";
        let (total, available) = parse_meminfo(content).expect("meminfo parsed");
        assert_eq!(total, 8123456);
        assert_eq!(available, 4096000);
    }

    #[test]
    fn format_memory_gib_and_mib() {
        let gib = format_memory(3935, 7933);
        assert!(gib.contains("GiB"));
        assert!(gib.contains("3.8"));

        let mib = format_memory(256, 512);
        assert!(mib.contains("MiB"));
        assert!(mib.contains("256.0 / 512.0"));
    }
}
