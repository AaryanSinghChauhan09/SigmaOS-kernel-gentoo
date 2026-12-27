# SigmaOS-kernel-gentoo

Gentoo kernel meta-component — emerge package plan, genkernel
modules, kernel command line. Gentoo member of the
`SigmaOS-kernel-<distro>` variant family.

- **Category:** Boot / Kernel
- **Language:** Rust
- **Provides:** kernel, gentoo-kernel-profile, genkernel-plan, kernel-cmdline

## What it does

- **`GENTOO_KERNEL_PACKAGES`** — ordered emerge set:
  `sys-kernel/gentoo-sources`, `sys-kernel/gentoo-kernel-bin`,
  `sys-kernel/linux-firmware`, `sys-kernel/genkernel`,
  `app-admin/sys-boot/grub:2`.
- **`GENKERNEL_MODULES`** — `modules="..."` entries for
  genkernel (storage/fs: ahci/ata/pata/sr_mod/cdrom/isofs/
  usb-storage/uas/nvme/mmc/virtio/loop/dm/overlay/btrfs/xfs/
  ext4/zstd).
- **`KernelParams`** — root spec + **`ro` default** +
  `DEFAULT_EXTRA` (`quiet splash`); `--no-defaults`/`--extra`
  overrides; whitespace rejected.
- **`install_plan`** — ordered `InstallStep`s: emerge →
  genkernel.conf write → `genkernel --install all` → grub-install +
  grub-mkconfig → bootloader cmdline.
- **`render_genkernel_conf`/`render_emerge_step`** — config/command
  text.

## CLI

```sh
sigmaos-kernel-gentoo params '/dev/sda3' --extra foo=bar
sigmaos-kernel-gentoo plan '/dev/sda3' --rw
sigmaos-kernel-gentoo modules|conf|packages|demo
```

## Honest limits

Plan/config *generation* only — does not run emerge, genkernel, or
bootloaders. Replaces the placeholder `State` machine with a real
tested implementation (siblings: `SigmaOS-kernel-ubuntu`,
`SigmaOS-kernel-debian`, `SigmaOS-kernel-fedora`,
`SigmaOS-kernel-arch`).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
