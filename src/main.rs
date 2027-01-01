use std::path::{Path, PathBuf};

mod hwmon;
use hwmon::chip::HwmonChip;
use hwmon::attribute::AttributeFile;

// TODO "enable"-type should be bool or something.
// TODO "partial" flag to indicate attribute was unreadable
// TODO Alarms... "Section 5.10 Alarms: Each channel or limit may have an associated alarm file, containing a boolean value. 1 means than an alarm condition exists, 0 means no alarm."
// TODO Intrusion Detection
// TODO Average Sample configuration



fn main() -> Result<(), String> {
    let hwmon_path = Path::new("/sys/class/hwmon");

    //
    // Does the hwmon directory exist? Is it readable?
    //
    let entries = match std::fs::read_dir(hwmon_path) {
        Ok(entries) => entries,
        Err(error) => {
            return Err(format!(
                "Cannot enumerate '{}': {}",
                hwmon_path.display(),
                error
            ));
        }
    };

    let mut paths: Vec<PathBuf>  = Vec::new();

    //
    // Gather every path within the hwmon directory.
    //
    for entry in entries {
        match entry {
            Ok(dir_entry) => paths.push(dir_entry.path()),
            Err(error) => eprintln!("Cannot enumerate directory entry: {}", error)
        }
    }

    println!("\n\nTest: Single HwmonChip struct with all local voltage attributes for that chip");
    let hwmon0_path= PathBuf::from("/sys/class/hwmon/hwmon0");
    let chip: HwmonChip = HwmonChip::from_sysfs(&hwmon0_path).unwrap();
    // dbg!(&chip);


    let junk_filenames = &[
        "in7_rated_min",
        "pwm19",
        "vrm",
        "update_interval_us",
        "cpu3_vid"
        ];

    for junk in junk_filenames {
        let af = AttributeFile::from_filename(junk).unwrap();
        // println!("{} -> {}", af.atype, af.generic_template);
        dbg!(af);
    }

    Ok(())
}