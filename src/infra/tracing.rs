use std::io;

use crate::Log;

impl Log {
    pub(crate) fn error(line: &str) {
        tracing::error!("{line}");
    }

    pub fn init() {
        let _: Option<()> = tracing_subscriber::fmt()
            .with_writer(io::stderr)
            .without_time()
            .with_target(false)
            .with_level(false)
            .try_init()
            .ok();
    }
}
