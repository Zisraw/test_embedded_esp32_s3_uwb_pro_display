use esp_hal::time::{Duration, Instant};

pub fn wait(duration: u64) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(duration) {}
}