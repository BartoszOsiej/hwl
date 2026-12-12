//! Plan instalacji: partycje, btrfs z subwolumenami, pacstrap, bootloader, konto.

use crate::disk::partition_path;

pub const MNT: &str = "/mnt";

#[derive(Debug, Clone)]
pub enum Cmd {
    /// polecenie na żywym systemie
    Shell(String),
    /// polecenie w docelowym systemie (arch-chroot /mnt)
    Chroot(String),
}

#[derive(Debug, Clone)]
pub struct Step {
    pub desc: String,
    pub cmd: Cmd,
}

impl Step {
    fn shell(desc: &str, cmd: impl Into<String>) -> Self {
        Step {
            desc: desc.into(),
            cmd: Cmd::Shell(cmd.into()),
        }
    }
    fn chroot(desc: &str, cmd: impl Into<String>) -> Self {
        Step {
            desc: desc.into(),
            cmd: Cmd::Chroot(cmd.into()),
        }
    }
}

pub struct InstallConfig {
    pub disk: String,
    pub packages: Vec<String>,
    pub hostname: String,
    pub username: String,
    pub full_name: String,
    pub timezone: String,
    pub locale: String,
    pub line: String,
    pub line_version: String,
}

const FOAL: &str = include_str!("../data/foal.pkgs");

pub fn packages_for(line: &str) -> Vec<String> {
    let raw = match line {
        "gaming" => include_str!("../data/gaming.pkgs"),
        "office" => include_str!("../data/office.pkgs"),
        "cyber" => include_str!("../data/cyber.pkgs"),
        _ => FOAL,
    };
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(String::from)
        .collect()
}

pub fn build_steps(cfg: &InstallConfig) -> Vec<Step> {
    let disk = &cfg.disk;
    let esp = partition_path(disk, 1);
    let root = partition_path(disk, 2);
    let mut steps = Vec::new();

    // --- przygotowanie dysku ---
    steps.push(Step::shell(
        "Usuwanie starych tablic partycji i podpisów",
        format!("wipefs -af {disk}"),
    ));
    steps.push(Step::shell(
        "Czyszczenie tablicy GPT",
        format!("sgdisk --zap-all {disk}"),
    ));
    steps.push(Step::shell(
        "Tworzenie partycji: 512M EFI + reszta na btrfs",
        format!(
            "sgdisk -n 1:0:+512M -t 1:ef00 -c 1:HWL_ESP -n 2:0:0 -t 2:8304 -c 2:HWL_ROOT {disk}"
        ),
    ));
    steps.push(Step::shell(
        "Odświeżenie tablicy partycji w jądrze",
        format!("partprobe {disk}; udevadm settle"),
    ));

    // --- systemy plików ---
    steps.push(Step::shell(
        "Formatowanie partycji EFI (FAT32)",
        format!("mkfs.fat -F 32 -n HWL_ESP {esp}"),
    ));
    steps.push(Step::shell(
        "Formatowanie roota (btrfs)",
        format!("mkfs.btrfs -f -L HWL_ROOT {root}"),
    ));

    // --- subwolumeny ---
    steps.push(Step::shell(
        "Montowanie roota tymczasowo",
        format!("mount {root} {MNT}"),
    ));
    steps.push(Step::shell(
        "Tworzenie subwolumenów btrfs (@ @home @snapshots @log @cache)",
        format!(
            "for sv in @ @home @snapshots @log @cache; do btrfs subvolume create {MNT}/$sv; done"
        ),
    ));
    steps.push(Step::shell(
        "Odmontowanie po utworzeniu subwolumenów",
        format!("umount {MNT}"),
    ));
    steps.push(Step::shell(
        "Montowanie roota z kompresją zstd",
        format!("mount -o noatime,compress=zstd:3,ssd,space_cache=v2,subvol=@ {root} {MNT}"),
    ));
    steps.push(Step::shell(
        "Punkty montowania dla subwolumenów",
        format!("mkdir -p {MNT}/home {MNT}/.snapshots {MNT}/var/log {MNT}/var/cache {MNT}/boot"),
    ));
    for (sv, dir) in [
        ("@home", "home"),
        ("@snapshots", ".snapshots"),
        ("@log", "var/log"),
        ("@cache", "var/cache"),
    ] {
        steps.push(Step::shell(
            &format!("Montowanie subwolumentu {sv}"),
            format!("mount -o noatime,compress=zstd:3,subvol={sv} {root} {MNT}/{dir}"),
        ));
    }
    steps.push(Step::shell(
        "Montowanie partycji EFI w /boot",
        format!("mount {esp} {MNT}/boot"),
    ));

    // --- paczki ---
    steps.push(Step::shell(
        &format!(
            "Instalacja {} pakietów Arch (pacstrap, mirror oficjalny)",
            cfg.packages.len()
        ),
        format!("pacstrap -K {MNT} {}", cfg.packages.join(" ")),
    ));
    steps.push(Step::shell(
        "Generowanie /etc/fstab na podstawie UUID",
        format!("genfstab -U {MNT} >> {MNT}/etc/fstab"),
    ));

    // --- konfiguracja systemu ---
    steps.push(Step::chroot(
        &format!("Strefa czasowa: {}", cfg.timezone),
        format!(
            "ln -sf /usr/share/zoneinfo/{} /etc/localtime && hwclock --systohc",
            cfg.timezone
        ),
    ));
    steps.push(Step::shell(
        "Włączanie locale w /etc/locale.gen",
        format!(
            "sed -i 's/^#{}\\b/{}/' {MNT}/etc/locale.gen; grep -q '^{} ' {MNT}/etc/locale.gen || echo '{} UTF-8' >> {MNT}/etc/locale.gen",
            cfg.locale, cfg.locale, cfg.locale, cfg.locale
        ),
    ));
    steps.push(Step::chroot("Generowanie locale", "locale-gen"));
    steps.push(Step::shell(
        &format!("Nazwa hosta: {}", cfg.hostname),
        format!("echo '{}' > {MNT}/etc/hostname", cfg.hostname),
    ));
    steps.push(Step::shell(
        "Tożsamość HWL OS w /etc/os-release",
        format!(
            "sed -i 's|^PRETTY_NAME=.*|PRETTY_NAME=\"HWL OS {} ({})\"|' {MNT}/etc/os-release",
            cfg.line_version,
            cfg.line.to_uppercase()
        ),
    ));

    // --- bootloader (systemd-boot) ---
    steps.push(Step::chroot(
        "Instalacja systemd-boot na partycji EFI",
        // --no-variables: niektóre firmware blokują zapis zmiennych EFI z live systemu
        "bootctl --esp-path=/boot install || bootctl --esp-path=/boot install --no-variables",
    ));
    steps.push(Step::shell(
        "Konfiguracja loadera (domyślny wpis, timeout 3s)",
        format!(
            "printf 'default hwl.conf\\ntimeout 3\\nconsole-mode max\\neditor no\\n' > {MNT}/boot/loader/loader.conf"
        ),
    ));
    steps.push(Step::shell(
        "Wpis rozruchowy z jądrem LTS",
        format!(
            "printf 'title HWL OS ({line})\\nlinux /vmlinuz-linux-lts\\ninitrd /intel-ucode.img\\ninitrd /amd-ucode.img\\ninitrd /initramfs-linux-lts.img\\noptions root=PARTUUID=%s rw zswap.enabled=0 quiet splash\\n' \"$(blkid -s PARTUUID -o value {root})\" > {MNT}/boot/loader/entries/hwl.conf",
            line = cfg.line.to_uppercase()
        ),
    ));
    steps.push(Step::chroot(
        "Przebudowa initramfs (mkinitcpio -P)",
        "mkinitcpio -P",
    ));

    // --- konto ---
    steps.push(Step::chroot(
        &format!(
            "Tworzenie konta {} (kopia rice'a z /etc/skel)",
            cfg.username
        ),
        format!(
            "id -u {u} >/dev/null 2>&1 || useradd -m -G wheel -s /bin/bash -c '{f}' {u}",
            u = cfg.username,
            f = cfg.full_name
        ),
    ));
    steps.push(Step::chroot(
        "Ustawianie hasła użytkownika",
        format!("echo '{}:{}' | chpasswd", cfg.username, cfg.username),
    ));
    steps.push(Step::shell(
        "Nadanie sudo grupie wheel",
        format!(
            "sed -i 's/^# %wheel ALL=(ALL:ALL) ALL/%wheel ALL=(ALL:ALL) ALL/' {MNT}/etc/sudoers"
        ),
    ));
    steps.push(Step::chroot(
        "Włączanie usług: sieć, czas, menedżer logowania",
        "systemctl enable NetworkManager systemd-timesyncd fstrim.timer greetd",
    ));
    steps.push(Step::chroot(
        "Konfiguracja snappera na @snapshots",
        "snapper -c root create-config / && systemctl enable snapper-timeline.timer snapper-cleanup.timer",
    ));

    // --- porządki ---
    steps.push(Step::shell(
        "Odmontowanie systemu docelowego",
        format!("umount -R {MNT}"),
    ));
    steps.push(Step::shell("Synchronizacja zapisów", "sync"));

    steps
}
