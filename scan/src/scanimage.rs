// SPDX-FileCopyrightText: 2026 techoraye and contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! SANE's scanimage: what it says, what to ask it, and running it. It runs
//! with the C locale so what it says can be read.

use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Output, Stdio};

use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};

use crate::words::{Text, i18nc};

/// Looked up in PATH.
pub const PROGRAM: &str = "scanimage";
/// What `start` failing is told as, see `friendly_error`.
pub const MISSING: &str = "no scanner: scanimage is missing";

#[derive(Debug, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub label: String,
}

/// The colour words and resolutions a scanner takes; empty while unknown.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub modes: Vec<String>,
    pub resolutions: Vec<i32>,
}

/// "device `test:0' is a Noname frontend-tester virtual device"
pub fn parse_devices(output: &str) -> Vec<Device> {
    output
        .lines()
        .filter_map(|line| {
            let (id, label) = line
                .trim()
                .strip_prefix("device `")?
                .split_once("' is a ")?;
            (!id.is_empty() && !id.contains('\'') && !label.is_empty()).then(|| Device {
                id: id.into(),
                label: label.trim().into(),
            })
        })
        .collect()
}

/// The values of "    --name A|B|C [B]" in the scanner's help.
fn option_values<'a>(help: &'a str, name: &str) -> Option<&'a str> {
    help.lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix(name)?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let values = rest.trim_start().split([' ', '\t', '[']).next()?;
        (!values.is_empty()).then_some(values)
    })
}

pub fn parse_capabilities(help: &str) -> Capabilities {
    let modes = option_values(help, "--mode")
        .map(|values| {
            values
                .split('|')
                .filter(|v| !v.is_empty())
                .map(Into::into)
                .collect()
        })
        .unwrap_or_default();

    // "--resolution 75..1200dpi (in steps of 1) [75]" or "--resolution 100|200|300dpi [200]"
    let spec = option_values(help, "--resolution")
        .unwrap_or_default()
        .replace("dpi", "");
    let number = |text: &str| text.parse::<i32>().unwrap_or(0);
    let mut resolutions = Vec::new();
    if let Some((low, high)) = spec.split_once("..") {
        let (low, high) = (number(low), number(high));
        if low > 0 && high >= low {
            // a range is a free choice: the usual steps inside it, and its ends
            resolutions.push(low);
            resolutions.extend(
                [75, 100, 150, 200, 300, 400, 600, 1200]
                    .into_iter()
                    .filter(|dpi| low < *dpi && *dpi < high),
            );
            if high != low {
                resolutions.push(high);
            }
        }
    } else {
        resolutions.extend(spec.split('|').map(number).filter(|dpi| *dpi > 0));
    }
    resolutions.sort_unstable();
    Capabilities { modes, resolutions }
}

impl Capabilities {
    /// The scanner's own word for colour or gray, when it has one.
    pub fn mode(&self, color: bool) -> Option<&str> {
        let wanted: &[&str] = if color {
            &["color"]
        } else {
            &["gray", "grey", "grayscale"]
        };
        self.modes
            .iter()
            .map(String::as_str)
            .find(|mode| wanted.contains(&mode.to_lowercase().as_str()))
    }

    /// The nearest resolution the scanner takes, when it says any.
    pub fn resolution(&self, wanted: i32) -> Option<i32> {
        self.resolutions
            .iter()
            .copied()
            .min_by_key(|dpi| (dpi - wanted).abs())
    }

    /// Unknown options: offer it, the scanner will say if it cannot.
    pub fn can_gray(&self) -> bool {
        self.modes.is_empty() || self.mode(false).is_some()
    }
}

pub fn scan_arguments(device: &str, resolution: Option<i32>, mode: Option<&str>) -> Vec<String> {
    let mut arguments = vec!["-d".into(), device.into()];
    if let Some(dpi) = resolution {
        arguments.extend(["--resolution".into(), dpi.to_string()]);
    }
    if let Some(mode) = mode {
        arguments.extend(["--mode".into(), mode.into()]);
    }
    arguments.push("--format=png".into());
    arguments
}

pub fn friendly_error(output: &str) -> Text {
    let text = output.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| text.contains(word));
    if says(&["device busy"]) {
        i18nc("@info", "The scanner is busy. Try again in a moment.")
    } else if says(&["out of documents", "feeder"]) {
        i18nc("@info", "Put a page in the scanner, then try again.")
    } else if says(&["cancelled", "canceled"]) {
        i18nc("@info", "The scan was canceled.")
    } else if says(&["invalid argument"]) {
        i18nc(
            "@info",
            "The scanner didn't accept those settings. Try another resolution.",
        )
    } else if says(&[
        "i/o error",
        "error during device i/o",
        "no such file",
        "unable to open",
    ]) {
        i18nc(
            "@info",
            "The scanner stopped answering. Check that it is on and connected.",
        )
    } else if says(&["no scanner"]) {
        i18nc("@info", "No scanner found.")
    } else {
        i18nc("@info", "The scan didn't work.")
    }
}

/// Ends the scan it belongs to, and never a later program with its number.
pub struct Stop(OwnedFd);

impl Stop {
    pub fn stop(&self) {
        // fails only when the scan is over already
        _ = pidfd_send_signal(&self.0, Signal::TERM);
    }
}

pub fn start(program: &str, arguments: &[String]) -> io::Result<(Child, Stop)> {
    let mut child = Command::new(program)
        .args(arguments)
        .env("LC_ALL", "C")
        .env("LANGUAGE", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    match pidfd_open(Pid::from_child(&child), PidfdFlags::empty()) {
        Ok(handle) => Ok((child, Stop(handle))),
        Err(error) => {
            _ = child.kill();
            _ = child.wait();
            Err(error.into())
        }
    }
}

/// What it printed, or nothing when it could not run.
pub fn ask(program: &str, arguments: &[String]) -> String {
    start(program, arguments)
        .and_then(|(child, _)| child.wait_with_output())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default()
}

/// The picture a finished scan printed, or what to tell the person and
/// whether that is an error: ending the scan is not.
pub fn picture(output: Output, stopped: bool) -> Result<Vec<u8>, (Text, bool)> {
    if output.status.success() {
        Ok(output.stdout)
    } else if stopped || output.status.signal().is_some() {
        Err((i18nc("@info", "The scan was canceled."), false))
    } else {
        Err((
            friendly_error(&String::from_utf8_lossy(&output.stderr)),
            true,
        ))
    }
}

/// The value of `--device NAME` or `--device=NAME`; anything else is not ours.
pub fn device_argument(arguments: &[String]) -> Result<Option<&str>, &str> {
    let mut device = None;
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        device = match argument.strip_prefix("--device") {
            Some("") => Some(rest.next().ok_or(argument.as_str())?.as_str()),
            Some(value) if value.starts_with('=') => Some(&value[1..]),
            _ => return Err(argument),
        };
    }
    Ok(device)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).into()).collect()
    }

    /// A stand-in scanimage, kept as long as the folder is.
    fn stand_in(script: &str) -> (tempfile::TempDir, String) {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("scanimage");
        std::fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let program = program.to_str().unwrap().into();
        (folder, program)
    }

    #[test]
    fn reads_the_devices() {
        let found = parse_devices(
            "device `test:0' is a Noname frontend-tester virtual device\n\
             some warning\n\
             device `escl:http://10.0.0.2:80' is a EPSON ET-2850 flatbed scanner\n",
        );
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].id, "test:0");
        assert_eq!(found[1].id, "escl:http://10.0.0.2:80");
        assert_eq!(found[1].label, "EPSON ET-2850 flatbed scanner");
        assert!(parse_devices("\nNo scanners were identified.\n").is_empty());
    }

    #[test]
    fn reads_the_capabilities() {
        let list = parse_capabilities(
            "  --mode Lineart|Gray|Color [Gray]\n  --resolution 300|100|200dpi [200]\n",
        );
        assert_eq!(list.modes, ["Lineart", "Gray", "Color"]);
        assert_eq!(list.resolutions, [100, 200, 300]);
        let range = parse_capabilities(
            "    --resolution 50..1200dpi (in steps of 1) [75]\n    --mode-extra x\n",
        );
        assert_eq!(
            range.resolutions,
            [50, 75, 100, 150, 200, 300, 400, 600, 1200]
        );
        assert!(range.modes.is_empty());
        assert_eq!(
            parse_capabilities("  --resolution 1..oops\n"),
            Capabilities::default()
        );
    }

    #[test]
    fn picks_what_the_scanner_takes() {
        let scanner = Capabilities {
            modes: strings(&["Gray", "Color"]),
            resolutions: vec![100, 200, 300],
        };
        assert_eq!(scanner.mode(true), Some("Color"));
        assert_eq!(scanner.mode(false), Some("Gray"));
        assert_eq!(scanner.resolution(75), Some(100));
        assert_eq!(scanner.resolution(250), Some(200));
        assert_eq!(scanner.resolution(600), Some(300));
        assert_eq!(Capabilities::default().resolution(300), None);
        assert!(Capabilities::default().can_gray());
        assert!(
            !Capabilities {
                modes: strings(&["Color"]),
                ..Default::default()
            }
            .can_gray()
        );
        assert_eq!(
            scan_arguments("test:0", Some(150), Some("Color")),
            [
                "-d",
                "test:0",
                "--resolution",
                "150",
                "--mode",
                "Color",
                "--format=png"
            ]
        );
        assert_eq!(
            scan_arguments("test:0", None, None),
            ["-d", "test:0", "--format=png"]
        );
    }

    #[test]
    fn errors_are_said_in_plain_words() {
        for (output, words) in [
            ("scanimage: open of device x failed: Device busy", "busy"),
            (
                "scanimage: sane_start: Document feeder out of documents",
                "Put a page",
            ),
            ("scanimage: sane_read: Operation was cancelled", "canceled"),
            (
                "scanimage: open of device x failed: Invalid argument",
                "settings",
            ),
            (
                "scanimage: sane_read: Error during device I/O",
                "stopped answering",
            ),
            (MISSING, "No scanner"),
            ("who knows", "didn't work"),
        ] {
            assert!(friendly_error(output).text.contains(words), "{output}");
        }
    }

    #[test]
    fn runs_the_scan() {
        let (folder, program) = stand_in(r#"echo "$LC_ALL $@" > "${0%/*}/asked"; printf picture"#);
        let arguments = scan_arguments("test:0", Some(150), Some("Color"));
        let output = start(&program, &arguments)
            .unwrap()
            .0
            .wait_with_output()
            .unwrap();
        assert_eq!(picture(output, false).unwrap(), b"picture");
        let asked = std::fs::read_to_string(folder.path().join("asked")).unwrap();
        assert_eq!(
            asked,
            "C -d test:0 --resolution 150 --mode Color --format=png\n"
        );
    }

    #[test]
    fn a_failed_scan_says_why() {
        let (_folder, program) = stand_in("echo 'Device busy' >&2; exit 1");
        let output = start(&program, &[]).unwrap().0.wait_with_output().unwrap();
        let (text, is_error) = picture(output, false).unwrap_err();
        assert!(text.text.contains("busy") && is_error);
        assert!(start("/nowhere/scanimage", &[]).is_err());
    }

    #[test]
    fn stopping_is_not_an_error() {
        // scanimage itself catches the signal and ends with an exit code
        for script in [
            "exec sleep 30",
            "trap 'kill $!; exit 2' TERM; sleep 30 >/dev/null 2>&1 & echo; wait",
        ] {
            let (_folder, program) = stand_in(script);
            let (child, stop) = start(&program, &[]).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(300));
            stop.stop();
            let (text, is_error) = picture(child.wait_with_output().unwrap(), true).unwrap_err();
            assert!(text.text.contains("canceled") && !is_error);
        }
    }

    #[test]
    fn reads_the_device_argument() {
        assert_eq!(device_argument(&[]), Ok(None));
        assert_eq!(
            device_argument(&strings(&["--device", "a:1"])),
            Ok(Some("a:1"))
        );
        assert_eq!(
            device_argument(&strings(&["--device=a:1"])),
            Ok(Some("a:1"))
        );
        assert_eq!(device_argument(&strings(&["--device"])), Err("--device"));
        assert_eq!(device_argument(&strings(&["--devices"])), Err("--devices"));
    }
}
