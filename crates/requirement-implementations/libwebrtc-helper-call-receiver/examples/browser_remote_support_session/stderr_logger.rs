use log::{Level, LevelFilter, Log, Metadata, Record};

/// Writes libwebrtc's warnings and errors, such as an audio device that did
/// not open, to the standard error.
struct StderrLogger;

impl Log for StderrLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Warn
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            eprintln!("{} {}: {}", record.level(), record.target(), record.args());
        }
    }

    fn flush(&self) {}
}

pub fn install() {
    // Nothing else installs a logger in this process.
    let _ = log::set_logger(&StderrLogger);
    log::set_max_level(LevelFilter::Warn);
}
