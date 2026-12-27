// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-kernel-gentoo — Gentoo kernel meta-component CLI.
//!
//! Commands:
//!   params <root> [--rw] [--extra K=V]... print kernel cmdline (ro default)
//!   plan <root> [--rw] [--extra K=V]...   print ordered install plan
//!   modules | conf | packages | demo

use sigmaos_kernel_gentoo_lib::profile::{self, InstallStep, KernelParams, DEFAULT_EXTRA};
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-kernel-gentoo params|plan <root> [--rw] [--extra K=V]... | modules|conf|packages|demo";

fn parse_args(args: &[String]) -> Result<(String, bool, Vec<String>), String> {
    let root = args.first().ok_or("missing root device spec")?.clone();
    let mut rw = false; // Gentoo defaults to ro
    let mut extra: Vec<String> = DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--rw" => rw = true,
            "--ro" => rw = false,
            "--no-defaults" => extra.clear(),
            "--extra" => {
                let v = args.get(i + 1).ok_or("--extra needs K=V")?;
                extra.push(v.clone());
                i += 1;
            }
            other => return Err(format!("unknown arg: {other}")),
        }
        i += 1;
    }
    Ok((root, rw, extra))
}

fn params_from(args: &[String]) -> Result<KernelParams, String> {
    let (root, rw, extra) = parse_args(args)?;
    profile::kernel_params(&root, rw, extra).map_err(|e| e.to_string())
}

fn modules_vec() -> Vec<String> {
    profile::GENKERNEL_MODULES
        .iter()
        .map(|s| s.to_string())
        .collect()
}

fn print_plan(p: &KernelParams) {
    for step in profile::install_plan(p, &modules_vec()) {
        match step {
            InstallStep::Emerge { atoms } => {
                println!("{}", profile::render_emerge_step(&atoms));
            }
            InstallStep::WriteGenkernelConf { .. } => {
                println!("# write /etc/genkernel.conf:");
                print!("{}", profile::render_genkernel_conf(&modules_vec()));
            }
            InstallStep::GenkernelBuild => {
                println!("genkernel --install all   # or: genkernel <kernel-name>")
            }
            InstallStep::GrubInstall => {
                println!("grub-install /dev/<disk> && grub-mkconfig -o /boot/grub/grub.cfg")
            }
            InstallStep::BootloaderEntry { cmdline } => {
                println!("# bootloader entry cmdline: {cmdline}");
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match cmd {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "params" => match params_from(&args[1..]) {
            Ok(p) => {
                println!("{}", p.cmdline());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("sigmaos-kernel-gentoo: {e}");
                ExitCode::FAILURE
            }
        },
        "plan" => match params_from(&args[1..]) {
            Ok(p) => {
                print_plan(&p);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("sigmaos-kernel-gentoo: {e}");
                ExitCode::FAILURE
            }
        },
        "modules" => {
            println!("{}", profile::GENKERNEL_MODULES.join(" "));
            ExitCode::SUCCESS
        }
        "conf" => {
            print!("{}", profile::render_genkernel_conf(&modules_vec()));
            ExitCode::SUCCESS
        }
        "packages" => {
            println!("{}", profile::GENTOO_KERNEL_PACKAGES.join(" "));
            ExitCode::SUCCESS
        }
        "demo" => {
            let p = profile::kernel_params(
                "/dev/sda3",
                false,
                DEFAULT_EXTRA.iter().map(|s| s.to_string()).collect(),
            )
            .expect("valid demo params");
            println!("cmdline: {}", p.cmdline());
            print_plan(&p);
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-kernel-gentoo: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
