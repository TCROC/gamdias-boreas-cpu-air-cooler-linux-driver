// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2024 BOREAS Linux Project Contributors

use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, Error, ErrorKind, Write};
use std::os::fd::FromRawFd;
use std::path::Path;
use std::process;

use crate::protocol::boreas_protocol::PACKET_SIZE;

/// First descriptor passed by systemd, see sd_listen_fds(3).
const SYSTEMD_FIRST_FD: i32 = 3;

/// An open connection to the display.
pub struct BoreasDevice {
    file: File,
}

impl BoreasDevice {
    /// Takes over the display that systemd opened for us (`OpenFile=` in the
    /// service file), so this process never needs permission to open it.
    pub fn from_systemd() -> io::Result<Self> {
        let var = |name: &str| env::var(name).ok();
        if !is_handover_for(process::id(), var("LISTEN_PID"), var("LISTEN_FDS")) {
            return Err(Error::new(
                ErrorKind::NotFound,
                "systemd did not hand over a display (to run by hand, use --device /dev/hidrawN)",
            ));
        }

        // SAFETY: systemd guarantees that descriptor 3 is open and ours when
        // LISTEN_PID is our PID and LISTEN_FDS is 1. Nothing else here uses it,
        // and this function is called once.
        let file = unsafe { File::from_raw_fd(SYSTEMD_FIRST_FD) };
        Ok(Self { file })
    }

    /// Opens the display directly, for running by hand.
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        Ok(Self { file })
    }

    pub fn send(&mut self, packet: &[u8; PACKET_SIZE]) -> io::Result<()> {
        // One write is one HID report, so it must not be split up.
        let written = self.file.write(packet)?;
        if written != packet.len() {
            return Err(Error::new(ErrorKind::WriteZero, "display took only part of a message"));
        }
        Ok(())
    }
}

fn is_handover_for(pid: u32, listen_pid: Option<String>, listen_fds: Option<String>) -> bool {
    listen_pid.and_then(|v| v.parse().ok()) == Some(pid) && listen_fds.as_deref() == Some("1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_one_descriptor_meant_for_this_process() {
        let s = |v: &str| Some(v.to_owned());
        assert!(is_handover_for(42, s("42"), s("1")));
        assert!(!is_handover_for(42, s("41"), s("1")));
        assert!(!is_handover_for(42, s("42"), s("2")));
        assert!(!is_handover_for(42, s("42"), s("0")));
        assert!(!is_handover_for(42, s("junk"), s("1")));
        assert!(!is_handover_for(42, None, None));
    }
}
