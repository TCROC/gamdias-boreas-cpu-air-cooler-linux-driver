// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2024 BOREAS Linux Project Contributors

use std::io;
use std::path::{
    Path, 
    PathBuf
};
use std::fs::{
    read_dir, 
    read_to_string
};

use crate::data::{
    CPU_TEM0, 
    CPU_TEM1, 
    CPU_FAN0
};

pub struct SensorReader {
    path: PathBuf,
}

impl SensorReader {
    pub fn cpu_temperature() -> Option<Self> {
        let hwmon = find_sensor_path(&CPU_TEM0).or_else(|| find_sensor_path(&CPU_TEM1))?;
        validate_path(hwmon, "temp1_input").map(|path| Self { path })
    }

    pub fn cpu_fan() -> Option<Self> {
        let hwmon = find_sensor_path(&CPU_FAN0)?;
        validate_path(hwmon, "fan1_input").map(|path| Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The raw reading: thousandths of a degree Celsius, or RPM.
    pub fn read(&self) -> io::Result<i32> {
        read_to_string(&self.path)?
            .trim()
            .parse()
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
    }
}

fn is_temp_input(filename: &str) -> bool {
    filename.starts_with("temp") && filename.ends_with("_input")
}

fn is_fan_input(filename: &str) -> bool {
    filename.starts_with("fan") && filename.ends_with("_input")
}

fn find_sensor_path(names: &[&str]) -> Option<PathBuf> {
    if let Ok(entries) = read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            let hwmon = entry.path();

            if !hwmon.is_dir() {
                continue;
            }

            let name_path = hwmon.join("name");

            let Ok(name) = read_to_string(&name_path) else {
                continue;
            };

            let name = name.trim().to_lowercase();

            if names
                .iter()
                .any(|sensor_name| name.contains(sensor_name))
            {
                return Some(hwmon);
            }
        }
    }
    None
}

fn validate_path(hwmon: PathBuf, sensor_input: &str) -> Option<PathBuf> {
    let path = hwmon.join(sensor_input);

    if path.exists() {
        let Ok(content) = read_to_string(&path) else {
            return None;
        };

        if let Ok(v) = content.trim().parse::<i32>() {
            if is_fan_input(sensor_input) {
                if v > 0 {
                    return Some(path);
                }
            } else if is_temp_input(sensor_input) {
                return Some(path);
            } else {
                return None;
            }
        }
    }

    None
}
