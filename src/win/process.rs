//! Mirrors `getListProcess()`: enumerate running processes, optionally
//! filtered by pid, exact/substring process name, or a token found in the
//! command line.

use crate::types::ProcessInfo;
use sysinfo::{ProcessesToUpdate, System};

pub fn list_processes(filter: Option<&[String]>) -> Vec<ProcessInfo> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut out = Vec::new();
    for (pid, proc_) in sys.processes() {
        let name = proc_.name().to_string_lossy().to_string();
        let cmdline: Vec<String> = proc_
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy().to_string())
            .collect();

        let matches = match filter {
            None => true,
            Some(tokens) => tokens.iter().any(|f| {
                if let Ok(fp) = f.parse::<u32>() {
                    fp == pid.as_u32()
                } else {
                    let fl = f.to_lowercase();
                    name.to_lowercase() == fl
                        || name.to_lowercase().contains(&fl)
                        || cmdline.iter().any(|c| c.to_lowercase() == fl)
                }
            }),
        };

        if matches {
            out.push(ProcessInfo {
                pid: pid.as_u32(),
                name,
                cmdline,
            });
        }
    }
    out
}
