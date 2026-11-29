use ignore::overrides::{Override, OverrideBuilder};

use crate::AppError;

pub fn globs(include: &[String], exclude: &[String]) -> AppError<Override> {
    let mut builder = OverrideBuilder::new(".");
    for glob in include {
        let _: &mut OverrideBuilder = builder.add(glob)?;
    }
    for glob in exclude {
        let _: &mut OverrideBuilder = builder.add(&format!("!{glob}"))?;
    }
    Ok(builder.build()?)
}
