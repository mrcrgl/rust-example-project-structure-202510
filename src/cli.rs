use std::collections::HashMap;

use crate::{
    cli::error::PosixError,
    domain::{
        area::Area,
        models::{AreaId, Circle, Rect},
    },
};

mod error;
mod init;

pub fn run() -> Result<(), PosixError> {
    init::init();

    let mut ma: HashMap<AreaId, Box<dyn Area>> = HashMap::new();

    ma.insert(AreaId::new("Köln"), Box::new(Circle::try_new(5.5)?));
    ma.insert("Düsseldorf".into(), Box::new(Rect::try_new(1.2, -5.4)?));

    for (key, item) in ma {
        println!("{key} is {}", item.area());
    }

    Ok(())
}
