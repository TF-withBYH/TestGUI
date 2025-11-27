use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub fn test_util_function() {
    println!("This is a test utility function.");
}

pub fn util_get_time_ms() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards");
    now.as_millis() as u64
}

pub fn util_get_time_now() -> Instant {
    Instant::now()
}
