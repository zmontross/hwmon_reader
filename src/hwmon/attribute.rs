use super::error::HwmonError;
use std::path::PathBuf;

#[derive(Debug, Default)]
pub enum AccessFlags {
    #[default]
    Unknown,
    RO,
    WO,
    RW
}

#[derive(Debug, Default)]
pub struct AttributeFile {
    atype: String,
    number: Option<usize>,
    item: Option<String>,
    generic_template: String,
    path: PathBuf
}

impl AttributeFile {
    pub fn from_filename(filename: &str) -> Result<Self, HwmonError> {
        let path = PathBuf::from(filename);
        Self::from_path(path)
    }

    pub fn from_path(path: PathBuf) -> Result<Self, HwmonError> {

        let mut attribute = AttributeFile {
            ..Self::default()
        };

        let filename: &str = path.file_name().unwrap().to_str().unwrap();  // TODO cleaner way? Should we process these errors?

        // Ensures unsplittable items, e.g. "pwm7", parse properly.
        let (prefix, item) = match filename.split_once('_') {
            Some((prefix, item)) => (prefix, Some(item)),
            None => (filename, None)
        };
        attribute.item = item.map(str::to_owned);

        let has_index_number = prefix.find(|c: char| c.is_ascii_digit());
        match has_index_number {
            Some(index) => {
                let (atype, number) = prefix.split_at(index);

                attribute.atype = atype.to_owned();
                attribute.number = Some(number.parse::<usize>()
                    .map_err(
                        |error| 
                        HwmonError::ParseIntError {
                                    path: path.to_owned(),
                                    raw_data: number.to_owned(),
                                    source: error
                                }
                    )?);
            },
            None => {
                // Covers cases like "samples" or "temp_samples" or something unknown/unclassified.
                attribute.atype = filename.to_owned();
                attribute.number = None;
            }
        }

        attribute.generic_template = match (&attribute.number, &attribute.item) {
            (Some(_), Some(item)) => {
                format!("{}Y_{}", attribute.atype, item)
            },
            (Some(_), None) => {
                format!("{}Y", attribute.atype)
            },
            _ => filename.to_owned()
        };

        attribute.path = path;

        Ok(attribute)

    }
}
