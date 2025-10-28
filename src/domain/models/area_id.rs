use std::fmt::Display;

#[derive(Eq, Hash, PartialEq)]
pub struct AreaId(String);

impl AreaId {
    pub fn new(input: &str) -> Self {
        AreaId(input.to_string())
    }
}

impl From<&str> for AreaId {
    fn from(value: &str) -> Self {
        AreaId::new(value)
    }
}

impl Display for AreaId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
