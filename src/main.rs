//! sigmaos-zfs-progs — SigmaOS low-level ZFS command wrapper.
//!
//! Passthrough to `zfs`/`zpool` restricted to a known command allowlist,
//! plus a few convenience summaries.

use sigmaos_zfs_progs::{
    is_snapshot_ref, passthrough_allowed, valid_dataset_name, valid_pool_name,
};
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const USAGE: &str = "sigmaos-zfs-progs — SigmaOS ZFS low-level wrapper

Usage: sigmaos-zfs-progs <command> [args...]

Commands:
  zfs <cmd> [args...]    Run an allowlisted `zfs` subcommand
  zpool <cmd> [args...]  Run an allowlisted `zpool` subcommand
  status                 Show pool status (zpool status)
  scrub                  Start a pool scrub (zpool scrub <pool>)
  datasets               List datasets (zfs list)
  snapshots <dataset>    List snapshots of a dataset

Names are validated before dispatch; unknown subcommands are rejected.";

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn need_prog(prog: &str) -> PathBuf {
    match which(prog) {
        Some(p) => p,
        None => {
            eprintln!(
                "[zfs-progs] {prog} is not installed\nInstall with: sudo pacman -S zfs-utils"
            );
            exit(1);
        }
    }
}

fn run(prog: &PathBuf, args: &[String]) -> i32 {
    match Command::new(prog).args(args).status() {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("[zfs-progs] failed to run {}: {e}", prog.display());
            1
        }
    }
}

/// Validate dataset/snapshot positional args for commands that take them.
fn check_names(args: &[String]) {
    for a in args {
        let ok = if a.contains('@') {
            is_snapshot_ref(a)
        } else if a.contains('/') {
            valid_dataset_name(a)
        } else {
            // bare names are allowed (e.g. pool names, property names)
            true
        };
        if !ok {
            eprintln!("[zfs-progs] invalid dataset/snapshot name: {a}");
            exit(2);
        }
    }
}

fn passthrough(kind: &str) -> i32 {
    let args: Vec<String> = env::args().skip(2).collect();
    let Some(cmd) = args.first() else {
        eprintln!("[zfs-progs] missing {kind} subcommand\n{USAGE}");
        return 2;
    };
    if !passthrough_allowed(kind, cmd) {
        eprintln!("[zfs-progs] unknown or disallowed {kind} subcommand: {cmd}");
        eprintln!("Allowed: see --help");
        return 2;
    }
    check_names(&args[1..]);
    let prog = need_prog(if kind == "zfs" { "zfs" } else { "zpool" });
    run(&prog, &args)
}

fn main() {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        println!("{USAGE}");
        return;
    };
    match cmd.as_str() {
        "--help" | "-h" | "help" => println!("{USAGE}"),
        "zfs" => exit(passthrough("zfs")),
        "zpool" => exit(passthrough("zpool")),
        "status" => exit(run(&need_prog("zpool"), &["status".into()])),
        "scrub" => {
            let pool = env::args().nth(2).unwrap_or_default();
            if !valid_pool_name(&pool) {
                eprintln!("[zfs-progs] usage: sigmaos-zfs-progs scrub <pool>");
                exit(2);
            }
            exit(run(&need_prog("zpool"), &["scrub".into(), pool]));
        }
        "datasets" => exit(run(&need_prog("zfs"), &["list".into()])),
        "snapshots" => {
            let ds = env::args().nth(2).unwrap_or_default();
            if !valid_dataset_name(&ds) {
                eprintln!("[zfs-progs] usage: sigmaos-zfs-progs snapshots <dataset>");
                exit(2);
            }
            exit(run(
                &need_prog("zfs"),
                &[
                    "list".into(),
                    "-t".into(),
                    "snapshot".into(),
                    "-r".into(),
                    ds,
                ],
            ));
        }
        other => {
            eprintln!("[zfs-progs] unknown command: {other}\n{USAGE}");
            exit(2);
        }
    }
}
