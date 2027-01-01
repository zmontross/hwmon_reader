use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonHumidity {
    input: Option<u32>, // milli-percent or "pcm"
    enable: Option<bool>, // On/Off
}

impl HwmonHumidity {
    // TODO default
    // TODO set_enable
}

