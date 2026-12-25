use crate::memes::DistroMeme;
use crate::sysinfo::{format_memory, SystemInfo};
use colored::Colorize;
use unicode_width::UnicodeWidthStr;

pub fn render(
    info: &SystemInfo,
    meme: &DistroMeme,
    no_roast: bool,
    use_color: bool,
    width: Option<usize>,
) -> String {
    let width = width.unwrap_or_else(terminal_width).max(24);

    let os_value = if no_roast {
        info.distro_name.clone()
    } else {
        format!("{} ({})", meme.name, info.distro_id)
    };
    let os_colored = if no_roast {
        os_value.white().to_string()
    } else {
        meme.name.red().bold().to_string() + &format!(" ({})", info.distro_id).white().to_string()
    };

    let mut lines: Vec<String> = Vec::new();
    lines.push(format!("{} {}", "OS:".cyan().bold(), os_colored));
    lines.push(format!("{} {}", "Host:".cyan().bold(), info.host.white()));
    lines.push(format!("{} {}", "Kernel:".cyan().bold(), info.kernel.white()));
    lines.push(format!("{} {}", "Uptime:".cyan().bold(), info.uptime.white()));
    if let Some((count, manager)) = &info.packages {
        lines.push(format!(
            "{} {} ({})",
            "Packages:".cyan().bold(),
            count.to_string().white(),
            manager.white()
        ));
    }
    lines.push(format!("{} {}", "Shell:".cyan().bold(), info.shell.white()));
    lines.push(format!("{} {}", "WM/DE:".cyan().bold(), info.de_wm.white()));
    lines.push(format!(
        "{} {}",
        "Memory:".cyan().bold(),
        format_memory(info.mem_used_mib, info.mem_total_mib).white()
    ));
    if !no_roast {
        lines.push(format!(
            "{} {}",
            "сатира:".yellow().bold(),
            meme.roast.yellow().italic()
        ));
    }

    let ascii_lines: Vec<&str> = meme.ascii.split('\n').collect();
    let ascii_width = ascii_lines
        .iter()
        .map(|line| visible_width(line))
        .max()
        .unwrap_or(0);
    let info_max_width = lines.iter().map(|line| visible_width(line)).max().unwrap_or(0);

    let gap = 2usize;
    let side_by_side = ascii_width.saturating_add(gap).saturating_add(info_max_width) <= width;

    let mut out = String::new();
    if side_by_side {
        let line_count = ascii_lines.len().max(lines.len());
        for index in 0..line_count {
            let ascii_line = ascii_lines.get(index).unwrap_or(&"");
            out.push_str(ascii_line);
            let pad = ascii_width.saturating_sub(visible_width(ascii_line));
            out.push_str(&" ".repeat(pad));
            out.push_str(&" ".repeat(gap));
            if let Some(info_line) = lines.get(index) {
                out.push_str(info_line);
            }
            out.push('\n');
        }
    } else {
        for line in &ascii_lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
        for line in &lines {
            out.push_str(line);
            out.push('\n');
        }
    }

    if !use_color {
        out = strip_ansi(&out);
    }
    out
}

pub fn to_json(info: &SystemInfo, meme: &DistroMeme, no_roast: bool) -> String {
    let os_value = if no_roast {
        &info.distro_name
    } else {
        &meme.name
    };
    let roast = if no_roast { "" } else { &meme.roast };
    let packages = match &info.packages {
        Some((count, manager)) => format!(
            "{{ \"count\": {}, \"manager\": {} }}",
            count,
            json_str(manager)
        ),
        None => "null".to_string(),
    };

    format!(
        "{{\n  \"distro\": {},\n  \"distro_name\": {},\n  \"distro_version\": {},\n  \"meme_name\": {},\n  \"roast\": {},\n  \"host\": {},\n  \"kernel\": {},\n  \"uptime\": {},\n  \"packages\": {},\n  \"shell\": {},\n  \"wm_de\": {},\n  \"memory_used_mib\": {},\n  \"memory_total_mib\": {}\n}}",
        json_str(&info.distro_id),
        json_str(&info.distro_name),
        json_str(&info.distro_version),
        json_str(os_value),
        json_str(roast),
        json_str(&info.host),
        json_str(&info.kernel),
        json_str(&info.uptime),
        packages,
        json_str(&info.shell),
        json_str(&info.de_wm),
        info.mem_used_mib,
        info.mem_total_mib,
    )
}

fn json_str(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn visible_width(text: &str) -> usize {
    UnicodeWidthStr::width(strip_ansi(text).as_str())
}

/// Убрать ANSI-последовательности из строки.
fn strip_ansi(text: &str) -> String {
    let mut out = String::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut last = 0;
    while i < bytes.len() {
        if bytes[i] == b'\x1b' && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            out.push_str(&text[last..i]);
            i += 2;
            while i < bytes.len() && !bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            last = i;
        } else {
            i += 1;
        }
    }
    out.push_str(&text[last..]);
    out
}

pub fn terminal_width() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(80)
}
