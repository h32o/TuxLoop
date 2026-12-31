//! Application version generated at compile time by `build.rs`.

pub const VERSION: &str = concat!("v", env!("TUXLOOP_BUILD_DATE"), " prototype");
