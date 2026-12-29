// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2024 BOREAS Linux Project Contributors

mod alarm;
mod data;
mod device;
mod protocol;
mod sensor;

use std::{
    env,
    error::Error,
    path::PathBuf,
    process::ExitCode,
    thread,
    time::{Duration, Instant},
};

use crate::alarm::Alarm;
use crate::device::BoreasDevice;
use crate::protocol::boreas_protocol::{
    build_blank_packet, build_fan_packet, build_init_packet, build_temperature_packet,
    celsius_to_fahrenheit,
};
use crate::sensor::SensorReader;

const UPDATE_INTERVAL: Duration = Duration::from_millis(500);
const ALARM_DELAY: Duration = Duration::from_secs(3);

const HELP: &str = "\
Shows the CPU temperature on a GAMDIAS BOREAS / Rosewill RWGCM2-51D cooler.

Usage: boreas [OPTIONS]

  --fahrenheit     Show °F instead of °C
  --fan            Show the CPU fan speed instead of the temperature
  --alarm CELSIUS  Blink after 3 seconds at or above this temperature
  --device PATH    Open this display, instead of the one systemd hands over
  --test           Show a few fixed values, then exit
  -h, --help       Show this help";

#[derive(Debug, Default, PartialEq)]
struct Options {
    fahrenheit: bool,
    fan: bool,
    alarm: Option<f64>,
    device: Option<PathBuf>,
    test: bool,
    help: bool,
}

impl Options {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--fahrenheit" => options.fahrenheit = true,
                "--fan" => options.fan = true,
                "--alarm" => {
                    let text = value()?;
                    let celsius = text.parse().ok().filter(|c| (1.0..=150.0).contains(c));
                    options.alarm =
                        Some(celsius.ok_or(format!("--alarm: '{text}' is not from 1 to 150"))?);
                }
                "--device" => options.device = Some(value()?.into()),
                "--test" => options.test = true,
                "-h" | "--help" => options.help = true,
                _ => return Err(format!("unknown option '{arg}' (see --help)")),
            }
        }
        if options.fan && (options.fahrenheit || options.alarm.is_some()) {
            return Err("--fan cannot be combined with --fahrenheit or --alarm".to_owned());
        }
        Ok(options)
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("boreas: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let options = Options::parse(env::args().skip(1))?;
    if options.help {
        println!("{HELP}");
        return Ok(());
    }

    let mut device = match &options.device {
        Some(path) => BoreasDevice::open(path)
            .map_err(|err| format!("cannot open {}: {err}", path.display()))?,
        None => BoreasDevice::from_systemd()?,
    };
    device.send(&build_init_packet())?;

    if options.test {
        return run_test(&mut device);
    }

    let result = run_display(&mut device, &options);
    // Only a failure gets here. Do not leave an outdated reading on show.
    let _ = device.send(&build_blank_packet());
    result
}

/// Updates the display until something fails or the process is stopped. There
/// is no reconnecting here: systemd starts the service again when needed.
fn run_display(device: &mut BoreasDevice, options: &Options) -> Result<(), Box<dyn Error>> {
    let sensor = if options.fan {
        SensorReader::cpu_fan().ok_or("no running CPU fan sensor found")?
    } else {
        SensorReader::cpu_temperature().ok_or("no CPU temperature sensor found")?
    };
    println!("Showing {}", sensor.path().display());

    let mut alarm = Alarm::new(options.alarm, ALARM_DELAY);
    loop {
        let reading = sensor.read()?;
        let packet = if options.fan {
            build_fan_packet(reading, false)
        } else {
            let celsius = f64::from(reading) / 1000.0;
            let blink = alarm.update(celsius, Instant::now());
            temperature_packet(celsius, options.fahrenheit, blink)
        };
        device.send(&packet)?;
        thread::sleep(UPDATE_INTERVAL);
    }
}

fn temperature_packet(celsius: f64, fahrenheit: bool, blink: bool) -> [u8; 64] {
    let shown = if fahrenheit { celsius_to_fahrenheit(celsius) } else { celsius };
    build_temperature_packet(shown, !fahrenheit, blink)
}

fn run_test(device: &mut BoreasDevice) -> Result<(), Box<dyn Error>> {
    let steps = [
        ("42.5 °C", temperature_packet(42.5, false, false)),
        ("98.6 °F", temperature_packet(37.0, true, false)),
        ("100.0 °C, blinking", temperature_packet(100.0, false, true)),
        ("1234 RPM", build_fan_packet(1234, false)),
        ("blank", build_blank_packet()),
    ];
    for (name, packet) in steps {
        println!("Now showing: {name}");
        device.send(&packet)?;
        thread::sleep(Duration::from_secs(3));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Options, String> {
        Options::parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn reads_options() {
        assert_eq!(parse(""), Ok(Options::default()));
        let options = parse("--fahrenheit --alarm 95 --device /dev/hidraw2").unwrap();
        assert!(options.fahrenheit);
        assert_eq!(options.alarm, Some(95.0));
        assert_eq!(options.device, Some("/dev/hidraw2".into()));
    }

    #[test]
    fn rejects_mistakes() {
        for line in ["--alarm", "--alarm hot", "--alarm NaN", "--alarm 950", "--bogus",
                     "--fan --alarm 95"] {
            assert!(parse(line).is_err(), "{line}");
        }
    }
}
