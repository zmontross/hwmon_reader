use super::error::HwmonError;

#[derive(Debug, Default)]
pub struct HwmonEnergy {
    input: Option<u32>, // microJoule
    enable: Option<bool>, // On/Off
}

impl HwmonEnergy {
    // TODO default
    // TODO set_enable
}
