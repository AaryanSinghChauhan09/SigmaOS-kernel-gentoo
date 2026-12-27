//! Gentoo kernel meta-component profile.
//!
//! Models the Gentoo-side kernel bring-up: emerge package selection
//! (`sys-kernel/gentoo-sources`, `linux-firmware`, bootloader), the
//! genkernel `modules` setting, kernel command-line construction
//! (`ro` default, Gentoo-style `quiet splash`), and an ordered
//! install plan. Mechanism layer only — emits plans/commands, does
//! not run emerge or genkernel.

use serde::{Deserialize, Serialize};

/// Portage atoms the Gentoo kernel profile installs (ordered).
/// `gentoo-sources` is the reference source tree; `linux-firmware`
/// covers microcode blobs; `grub` is the bootloader.
pub const GENTOO_KERNEL_PACKAGES: &[&str] = &[
    "sys-kernel/gentoo-sources",
    "sys-kernel/gentoo-kernel-bin",
    "sys-kernel/linux-firmware",
    "sys-kernel/genkernel",
    "app-admin/sys-boot/grub:2",
];

/// Kernel modules force-included by genkernel via
/// `/etc/genkernel.conf` `modules="..."` (storage + fs essentials;
/// genkernel's autodetect covers the rest on real hardware).
pub const GENKERNEL_MODULES: &[&str] = &[
    "ahci",
    "ata_piix",
    "ata_generic",
    "pata_*",
    "sata_*",
    "sr_mod",
    "cdrom",
    "isofs",
    "usb-storage",
    "uas",
    "nvme",
    "mmc_block",
    "virtio_blk",
    "virtio_pci",
    "virtio_scsi",
    "loop",
    "dm-mod",
    "dm-snapshot",
    "overlay",
    "btrfs",
    "xfs",
    "ext4",
    "zstd",
];

/// Default Gentoo kernel cmdline extras.
pub const DEFAULT_EXTRA: &[&str] = &["quiet", "splash"];

/// Kernel command-line parameters for a Gentoo install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KernelParams {
    /// Root device spec (`/dev/sda2`, `UUID=...`, `PARTUUID=...`).
    pub root: String,
    /// Read-only root (`rw` is the exception).
    pub rw: bool,
    /// Extra parameters appended verbatim.
    pub extra: Vec<String>,
}

impl KernelParams {
    /// Build the cmdline string.
    pub fn cmdline(&self) -> String {
        let mut parts = vec![format!("root={}", self.root)];
        parts.push(if self.rw {
            "rw".to_string()
        } else {
            "ro".to_string()
        });
        parts.extend(self.extra.iter().cloned());
        parts.join(" ")
    }
}

/// Ordered install-plan step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum InstallStep {
    /// `emerge --ask --verbose <atoms...>`
    Emerge {
        /// Portage atoms to install.
        atoms: Vec<String>,
    },
    /// Write genkernel `modules=` setting.
    WriteGenkernelConf {
        /// Modules force-included by genkernel.
        modules: Vec<String>,
    },
    /// `genkernel --install all` (or per-kernel `genkernel <name>`).
    GenkernelBuild,
    /// `grub-install` + `grub-mkconfig`.
    GrubInstall,
    /// Bootloader entry cmdline hint.
    BootloaderEntry {
        /// Kernel command line for the boot entry.
        cmdline: String,
    },
}

/// Errors from profile validation.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProfileError {
    /// Root spec is empty.
    #[error("root device spec is empty")]
    EmptyRoot,
    /// Root spec contains whitespace.
    #[error("root device spec contains whitespace: {0}")]
    BadRoot(String),
    /// An extra cmdline param contains whitespace.
    #[error("extra param contains whitespace: {0}")]
    BadExtra(String),
}

/// Validate and build kernel params. Defaults to `ro`.
pub fn kernel_params(
    root: &str,
    rw: bool,
    extra: Vec<String>,
) -> Result<KernelParams, ProfileError> {
    if root.trim().is_empty() {
        return Err(ProfileError::EmptyRoot);
    }
    if root.chars().any(char::is_whitespace) {
        return Err(ProfileError::BadRoot(root.to_string()));
    }
    for e in &extra {
        if e.chars().any(char::is_whitespace) {
            return Err(ProfileError::BadExtra(e.clone()));
        }
    }
    Ok(KernelParams {
        root: root.to_string(),
        rw,
        extra,
    })
}

/// Build the ordered install plan.
pub fn install_plan(params: &KernelParams, modules: &[String]) -> Vec<InstallStep> {
    vec![
        InstallStep::Emerge {
            atoms: GENTOO_KERNEL_PACKAGES
                .iter()
                .map(|s| s.to_string())
                .collect(),
        },
        InstallStep::WriteGenkernelConf {
            modules: modules.to_vec(),
        },
        InstallStep::GenkernelBuild,
        InstallStep::GrubInstall,
        InstallStep::BootloaderEntry {
            cmdline: params.cmdline(),
        },
    ]
}

/// Render the genkernel.conf `modules=` fragment.
pub fn render_genkernel_conf(modules: &[String]) -> String {
    format!(
        "# SigmaOS Gentoo kernel profile — generated\n\
         # genkernel.conf fragment\n\
         modules=\"{}\"\n",
        modules.join(" ")
    )
}

/// Render the emerge command for a step.
pub fn render_emerge_step(atoms: &[String]) -> String {
    format!("emerge --ask --verbose {}", atoms.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cmdline_ro_default() {
        let p = kernel_params(
            "/dev/sda3",
            false,
            DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
        )
        .unwrap();
        assert_eq!(p.cmdline(), "root=/dev/sda3 ro quiet splash");
    }

    #[test]
    fn param_validation() {
        assert!(matches!(
            kernel_params("", false, vec![]),
            Err(ProfileError::EmptyRoot)
        ));
        assert!(matches!(
            kernel_params("bad root", false, vec![]),
            Err(ProfileError::BadRoot(_))
        ));
        assert!(matches!(
            kernel_params("x", false, vec!["bad param".into()]),
            Err(ProfileError::BadExtra(_))
        ));
    }

    #[test]
    fn install_plan_order() {
        let p = kernel_params(
            "/dev/sda3",
            false,
            DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
        )
        .unwrap();
        let plan = install_plan(&p, &["btrfs".into()]);
        assert_eq!(plan.len(), 5);
        assert!(matches!(plan[0], InstallStep::Emerge { .. }));
        assert!(matches!(plan[4], InstallStep::BootloaderEntry { .. }));
        if let InstallStep::BootloaderEntry { cmdline } = &plan[4] {
            assert_eq!(cmdline, "root=/dev/sda3 ro quiet splash");
        }
    }

    #[test]
    fn genkernel_conf_renders() {
        let conf = render_genkernel_conf(&["btrfs".into(), "xfs".into()]);
        assert!(conf.contains("modules=\"btrfs xfs\""));
    }

    #[test]
    fn modules_cover_storage_fs() {
        for m in ["ahci", "nvme", "btrfs", "xfs", "ext4", "loop", "overlay"] {
            assert!(GENKERNEL_MODULES.contains(&m), "missing {m}");
        }
    }

    #[test]
    fn packages_include_sources_firmware_genkernel() {
        for p in [
            "sys-kernel/gentoo-sources",
            "sys-kernel/linux-firmware",
            "sys-kernel/genkernel",
            "app-admin/sys-boot/grub:2",
        ] {
            assert!(GENTOO_KERNEL_PACKAGES.contains(&p), "missing {p}");
        }
    }
}
