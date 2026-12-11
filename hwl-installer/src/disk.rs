//! Wykrywanie dysków przez `lsblk -J` (JSON), bez zależności od libblockdev.

use serde::{Deserialize, Deserializer};

/// `lsblk -b` podaje rozmiar jako liczbę, a bez `-b` jako tekst — przyjmujemy oba.
fn de_size<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Size {
        Num(u64),
        Text(String),
        Null,
    }
    Ok(match Option::<Size>::deserialize(d)? {
        Some(Size::Num(n)) => Some(n.to_string()),
        Some(Size::Text(s)) => Some(s),
        _ => None,
    })
}

#[derive(Debug, Deserialize)]
pub struct Lsblk {
    pub blockdevices: Vec<Device>,
}

#[derive(Debug, Deserialize)]
pub struct Device {
    pub name: String,
    #[serde(default, deserialize_with = "de_size")]
    pub size: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub tran: Option<String>,
    #[serde(default)]
    pub rm: Option<bool>,
    #[serde(default)]
    pub mountpoint: Option<String>,
    #[serde(default)]
    pub children: Option<Vec<Device>>,
}

#[derive(Debug, Clone)]
pub struct Disk {
    pub path: String,
    pub size: String,
    pub model: String,
    pub tran: String,
    pub removable: bool,
}

impl Disk {
    pub fn label(&self) -> String {
        let kind = if self.removable { "USB" } else { &self.tran };
        format!(
            "{:<14} {:>8}  {:<7}  {}",
            self.path,
            self.size,
            kind.to_uppercase(),
            self.model
        )
    }
}

/// Lista dysków nadających się na instalację (bez pętli, bez ramdysków, bez zamontowanego roota).
pub fn detect() -> Result<Vec<Disk>, String> {
    let out = std::process::Command::new("lsblk")
        .args(["-J", "-b", "-o", "NAME,SIZE,TYPE,MODEL,TRAN,RM,MOUNTPOINT"])
        .output()
        .map_err(|e| format!("nie mogę uruchomić lsblk: {e}"))?;

    if !out.status.success() {
        return Err("lsblk zwrócił błąd".into());
    }

    let parsed: Lsblk =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("nie rozumiem lsblk -J: {e}"))?;

    let protected = protected_disks();

    let mut disks = Vec::new();
    for dev in parsed.blockdevices {
        // dysk, na którym stoi aktualnie uruchomiony system (także przez LVM/dm), jest wykluczony
        if protected.contains(&dev.name) {
            continue;
        }
        if dev.kind.as_deref() != Some("disk") {
            continue;
        }
        // pomiń urządzenia pętlowe i z raid
        if dev.name.starts_with("loop")
            || dev.name.starts_with("zram")
            || dev.name.starts_with("md")
        {
            continue;
        }

        // dysk z partycją systemową (/boot, /home) też jest wykluczony
        let hosts_boot = dev.children.as_deref().unwrap_or(&[]).iter().any(|c| {
            matches!(
                c.mountpoint.as_deref(),
                Some("/") | Some("/boot") | Some("/home")
            )
        });
        if hosts_boot {
            continue;
        }

        disks.push(Disk {
            path: format!("/dev/{}", dev.name),
            size: human_size(dev.size.as_deref().unwrap_or("0")),
            model: dev.model.unwrap_or_else(|| "—".into()).trim().to_string(),
            tran: dev.tran.unwrap_or_else(|| "?".into()),
            removable: dev.rm.unwrap_or(false),
        });
    }

    Ok(disks)
}

/// Nazwy dysków, na których leży zamontowany root (łańcuch rodziców z lsblk -s).
fn protected_disks() -> Vec<String> {
    let mut out = Vec::new();

    // urządzenie źródłowe dla "/" z /proc/mounts
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let root_src = mounts.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let src = it.next()?;
        let target = it.next()?;
        if target == "/" {
            Some(src.to_string())
        } else {
            None
        }
    });

    if let Some(src) = root_src {
        if let Ok(o) = std::process::Command::new("lsblk")
            .args(["-s", "-n", "-o", "NAME", &src])
            .output()
        {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                let name = line
                    .trim()
                    .trim_start_matches(['└', '├', '─', '│', ' '])
                    .to_string();
                if !name.is_empty() {
                    out.push(name);
                }
            }
        }
    }

    // dodatkowo: każdy dysk z dzieckiem zamontowanym jako /boot lub /home
    out
}

fn human_size(bytes: &str) -> String {
    let b: u64 = bytes.parse().unwrap_or(0);
    const G: u64 = 1_000_000_000;
    const M: u64 = 1_000_000;
    if b >= G {
        format!("{:.1} GB", b as f64 / G as f64)
    } else {
        format!("{:.0} MB", b as f64 / M as f64)
    }
}

/// Nazwa partycji zależna od typu dysku: /dev/sda -> sda1, /dev/nvme0n1 -> nvme0n1p1.
pub fn partition_path(disk: &str, index: u32) -> String {
    let ends_with_digit = disk
        .chars()
        .last()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false);
    if ends_with_digit {
        format!("{disk}p{index}")
    } else {
        format!("{disk}{index}")
    }
}
