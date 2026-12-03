pub trait ClockPort: Send + Sync {
    fn now_utc(&self) -> String;
    fn monotonic_secs(&self) -> u64;
}