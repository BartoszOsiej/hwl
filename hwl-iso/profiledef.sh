#!/usr/bin/env bash
# HWL OS — profil archiso (netinstall ISO)
# shellcheck disable=SC2034

iso_name="hwl-os"
iso_label="HWL_OS_$(date +%Y%m)"
iso_publisher="Hartwell Labs <https://hartwell-labs.pl>"
iso_application="HWL OS 0.1.0 — instalator netinstall"
iso_version="0.1.0"
install_dir="hwl"
buildmodes=('iso')
bootmodes=('bios.syslinux'
           'uefi.systemd-boot')
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '15' '-b' '1M')
# Tylko pliki z airootfs. Pliki z paczek (np. /usr/bin/hwl-installer) tu nie wchodzą —
# mkarchiso przerywa wtedy z błędem "Outside of valid path".
file_permissions=(
  ["/etc/shadow"]="0:0:400"
  ["/etc/gshadow"]="0:0:400"
  ["/root"]="0:0:750"
)
