use crate::domain::{area::Area, models::InputError};

pub struct Square {
    width: f64,
}

impl Square {
    pub fn try_new(width: f64) -> Result<Self, InputError> {
        if width.is_sign_negative() {
            Err(InputError::NegativeValue)
        } else {
            Ok(Self { width })
        }
    }
}

impl Area for Square {
    fn area(&self) -> f64 {
        self.width * self.width
    }
}
