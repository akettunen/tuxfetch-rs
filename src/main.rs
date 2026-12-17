// COPYRIGHT (C) akettunen

use std::{
    fs::File,
    io::{Read, Write},
};

// colours
const ORANGE: &str = "\x1b[1;38;2;255;165;0m";
const BLACK: &str = "\x1b[1;38;2;35;35;35m";
const YELLOW: &str = "\x1b[1;38;2;255;190;0m";
const WHITE: &str = "\x1b[1;38;2;255;255;255m";
const GREY: &str = "\x1b[1;38;2;128;128;128m";
const RESET: &str = "\x1b[0m";

// logo ascii
const LOGO: [&str; 7] = [
    r"    .--.      ",
    r"   |o_o |     ",
    r"   |:_/ |     ",
    r"  //   \ \    ",
    r" (|     | )   ",
    r"/'\_   _/`\   ",
    r"\___)=(___/   ",
];

fn read<'a>(path: &str, buf: &'a mut [u8]) -> &'a str {
    let n = File::open(path).and_then(|mut f| f.read(buf)).unwrap_or(0);

    match std::str::from_utf8(&buf[..n]) {
        Ok(s) => s,
        Err(e) => std::str::from_utf8(&buf[..e.valid_up_to()]).unwrap_or(""),
    }
}

fn field<'a>(s: &'a str, key: &str) -> &'a str {
    s.lines().find_map(|l| l.strip_prefix(key)).unwrap_or("")
}

// get cpu
fn pci_id(card: u8, name: &str) -> String {
    let mut b = [0u8; 16];

    read(&format!("/sys/class/drm/card{card}/device/{name}"), &mut b)
        .trim()
        .trim_start_matches("0x")
        .to_lowercase()
}

// get gpu
fn gpu() -> String {
    let Some((vendor, device)) = (0..4u8)
        .map(|c| (pci_id(c, "vendor"), pci_id(c, "device")))
        .find(|(v, d)| !v.is_empty() && !d.is_empty())
    else {
        return "unknown".into();
    };

    let db = std::fs::read_to_string("/usr/share/hwdata/pci.ids")
        .or_else(|_| std::fs::read_to_string("/usr/share/misc/pci.ids"))
        .unwrap_or_default();

    let mut vendor_name = "";
    let mut device_name = "";
    let mut in_vendor = false;

    for l in db.lines() {
        if l.is_empty() || l.starts_with('#') {
            continue;
        }

        if let Some(rest) = l.strip_prefix('\t') {
            if in_vendor && !rest.starts_with('\t') {
                if let Some(name) = rest.strip_prefix(device.as_str()) {
                    device_name = name.trim();
                    break;
                }
            }
        } else if in_vendor {
            break;
        } else if let Some(name) = l.strip_prefix(vendor.as_str()) {
            vendor_name = name.trim();
            in_vendor = true;
        }
    }

    if device_name.is_empty() {
        return format!("{vendor}:{device}");
    }

    let model = match (device_name.find('['), device_name.rfind(']')) {
        (Some(a), Some(b)) if a < b => &device_name[a + 1..b],
        _ => device_name,
    };

    let brand = vendor_name.split_whitespace().next().unwrap_or("");

    format!("{brand} {model}").trim().to_string()
}

// get memory
fn memory() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;

    let line = meminfo.lines().find(|l| l.starts_with("MemTotal:"))?;

    line.split_whitespace()
        .nth(1)?
        .parse::<u64>()
        .ok()
}

// get uptime
fn uptime() -> Option<u64> {
    let uptime = std::fs::read_to_string("/proc/uptime").ok()?;

    uptime.split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()
        .map(|s| s as u64)
}

// show uptime as days, hours and minutes
fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;

    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}


// coloured logo
fn clogo() -> [String; 7] {
    [
        format!("{BLACK}    .--.      {RESET}"),
        format!("{BLACK}   |{WHITE}o_o{BLACK} |     {RESET}"),
        format!("{BLACK}   |{ORANGE}:_/{BLACK} |     {RESET}"),
        format!("{BLACK}  //   \\ \\    {RESET}"),
        format!("{BLACK} (|     | )   {RESET}"),
        format!("{BLACK}/'\\_   _/`\\   {RESET}"),
        format!("{YELLOW}\\___){BLACK}={YELLOW}(___/{BLACK}  {RESET}"),
    ]
}

// print all the info
fn main() {
    let (mut b1, mut b2, mut b4) = ([0u8; 1024], [0u8; 128], [0u8; 4096]);

    // get os
    let osr = read("/etc/os-release", &mut b1);
    let os = field(osr, "NAME=").trim_matches('"');

    // get kernel
    let kernel = read("/proc/sys/kernel/osrelease", &mut b2).trim_end();

    // get user and host
    let whoami = std::env::var("USER").unwrap_or_else(|_| "unknown".into());
    // get hostname
    let hostname = std::fs::read_to_string("/etc/hostname")
        .unwrap_or_else(|_| "unknown".into())
        .trim()
        .to_string();

    let user_host = format!("{whoami}@{hostname}");

    // uptime
    let uptime = uptime()
    .map(format_uptime)
    .unwrap_or_else(|| "unknown".into());

    // get cpu
    let cpuinfo = read("/proc/cpuinfo", &mut b4);

    // cpu name
    let cpu = field(cpuinfo, "model name")
        .trim_start_matches(|c| c == ' ' || c == '\t' || c == ':')
        .trim();

    // get gpu
    let gpu = gpu();

    // get memory
    let memory = memory()
        .map(|kb| format!("{:.2} GiB", kb as f64 / 1024.0 / 1024.0))
        .unwrap_or_else(|| "unknown".into());

    // all the info stored
    let info: [(&str, &str); 6] = [
        ("os", os),
        ("kernel", kernel),
        ("cpu", cpu),
        ("gpu", &gpu),
        ("uptime", &uptime),
        (" memory", &memory),
    ];

    // coloured logo and its position
    let logo = clogo();
    let mut out = String::with_capacity(1024);

    for i in 0..LOGO.len().max(info.len() + 1) {
        out.push_str(logo.get(i).map(String::as_str).unwrap_or("              "));
         
        // print all the info with colours
        if i == 0 {
            out.push_str(ORANGE);
            out.push_str(&user_host);
            out.push_str(RESET);
        } else if let Some((k, v)) = info.get(i - 1) {
            out.push_str(GREY);
            out.push_str(k);
            out.push_str(RESET);
            out.push_str(": ");
            out.push_str(v);
        }

        out.push('\n');
    }

    let _ = std::io::stdout().write_all(out.as_bytes());
}
