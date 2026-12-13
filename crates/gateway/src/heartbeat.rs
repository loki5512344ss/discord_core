use tokio::time::{Duration, Instant};

pub(crate) struct Heartbeat {
    pub interval: Duration,
    pub next: Instant,
    pub awaiting_ack: bool,
}
impl Heartbeat {
    pub fn new(milliseconds: u64) -> Option<Self> {
        if milliseconds == 0 || milliseconds > 86_400_000 {
            return None;
        }
        let interval = Duration::from_millis(milliseconds);
        Some(Self {
            interval,
            next: Instant::now() + interval / 2,
            awaiting_ack: false,
        })
    }
    pub fn sent(&mut self) {
        self.awaiting_ack = true;
        self.next = Instant::now() + self.interval;
    }
}
