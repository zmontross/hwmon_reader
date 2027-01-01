use std::num::ParseIntError;
use std::path::PathBuf;


#[derive(Debug)]
pub enum HwmonError {
    Io {
        path: PathBuf,
        source: std::io::Error
    },
    ParseIntError{
        path: PathBuf,
        raw_data: String,
        source: ParseIntError
    },
    InvalidBoolean{
        path: PathBuf,
        raw_data: String,
    },
    AttributeParseErrorI64{
        characteristic: String,
        value: String,
        source: ParseIntError
    },
    AttributeParseErrorBool{
        characteristic: String,
        value: String,
        // source: ParseBoolError  // TODO Cannot implement this as-is; no source-err to provide!
    },
    AttributeUnrecognized{
        characteristic: String,
        value: String
    }
}