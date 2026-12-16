//! Brings the values from the collector to the cards.
//!
//! A thread takes a sample every second. `Monitor` holds the newest one and the histories for
//! the charts as signals, so the cards that read them are redrawn on their own.

use std::thread;
use std::time::{Duration, Instant};

use dioxus::prelude::*;
use tokio::sync::watch;

use crate::metrics::{Collector, Snapshot};
use crate::widgets::{HISTORY_LENGTH, History};

const PERIOD: Duration = Duration::from_secs(1);

/// The newest sample, `None` before the first one. A slow window skips samples instead of
/// falling behind.
pub type Samples = watch::Receiver<Option<Snapshot>>;

/// Starts sampling on a thread of its own: reading the sources can take some 100 ms, and the
/// WMI connection may not change threads. The thread ends when nobody listens anymore.
pub fn start_sampler() -> Samples {
    let (sender, samples) = watch::channel(None);
    thread::Builder::new()
        .name("sampler".to_string())
        .spawn(move || {
            let mut collector = Collector::new();
            let mut tick = Instant::now();
            while sender.send(Some(collector.sample())).is_ok() {
                tick = next_tick(tick, Instant::now());
                thread::sleep(tick.saturating_duration_since(Instant::now()));
            }
        })
        .expect("cannot start the sampler thread");
    samples
}

/// The time of the next sample. Ticks keep their rhythm instead of drifting by the duration of
/// each sample. After a long sample or standby, missed ticks are left out, and so is one less
/// than half a period away: loads over such a short time would be noise.
fn next_tick(tick: Instant, now: Instant) -> Instant {
    let mut next = tick + PERIOD;
    if next < now + PERIOD / 2 {
        let late = now.saturating_duration_since(tick).as_secs_f64() / PERIOD.as_secs_f64();
        next = tick + PERIOD * (late.round() as u32 + 1);
    }
    next
}

/// Everything the cards show. A bundle of signals: copies show the same values.
#[derive(Clone, Copy)]
pub struct Monitor {
    /// `None` before the first sample.
    pub snapshot: Signal<Option<Snapshot>>,
    /// Loads and the used part of the RAM as fractions.
    pub cpu: Signal<History>,
    pub ram: Signal<History>,
    /// The first GPU.
    pub gpu: Signal<History>,
    /// All volumes and all adapters together, in bytes per second.
    pub disk_read: Signal<History>,
    pub disk_write: Signal<History>,
    pub net_down: Signal<History>,
    pub net_up: Signal<History>,
}

impl Monitor {
    /// Must be called inside a component, which then owns the signals.
    pub fn new() -> Self {
        Self {
            snapshot: Signal::new(None),
            cpu: Signal::new(History::new()),
            ram: Signal::new(History::new()),
            gpu: Signal::new(History::new()),
            disk_read: Signal::new(History::new()),
            disk_write: Signal::new(History::new()),
            net_down: Signal::new(History::new()),
            net_up: Signal::new(History::new()),
        }
    }

    /// Takes over every sample as it arrives.
    pub async fn follow(mut self, mut samples: Samples) {
        while samples.changed().await.is_ok() {
            let newest = samples.borrow_and_update().clone();
            if let Some(snapshot) = newest {
                self.add(snapshot);
            }
        }
        // The sampler thread has crashed. No values are better than old ones that look current.
        self.snapshot.set(None);
    }

    fn add(mut self, snapshot: Snapshot) {
        // The loads and rates of an incomplete sample are 0, but not measured
        if snapshot.complete {
            if let Some(cpu) = &snapshot.cpu {
                push(&mut self.cpu.write(), cpu.total);
            }
            if let Some(memory) = &snapshot.memory {
                let used = memory.used as f64 / memory.total as f64;
                push(&mut self.ram.write(), used);
            }
            if let Some(load) = snapshot.gpus.first().and_then(|gpu| gpu.load) {
                push(&mut self.gpu.write(), load);
            }
            let (volumes, adapters) = (&snapshot.volumes, &snapshot.adapters);
            let read = volumes.iter().map(|volume| volume.read_per_s).sum();
            let write = volumes.iter().map(|volume| volume.write_per_s).sum();
            let down = adapters.iter().map(|adapter| adapter.down_per_s).sum();
            let up = adapters.iter().map(|adapter| adapter.up_per_s).sum();
            push(&mut self.disk_read.write(), read);
            push(&mut self.disk_write.write(), write);
            push(&mut self.net_down.write(), down);
            push(&mut self.net_up.write(), up);
        }
        self.snapshot.set(Some(snapshot));
    }
}

/// Adds the newest value; the oldest drops out when the history is full.
fn push(history: &mut History, value: f64) {
    if history.len() == HISTORY_LENGTH {
        history.pop_front();
    }
    history.push_back(value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_history_drops_the_oldest_value() {
        let mut history = History::new();
        for value in 0..HISTORY_LENGTH {
            push(&mut history, value as f64);
        }
        assert_eq!(history.len(), HISTORY_LENGTH);
        assert_eq!(history.front(), Some(&0.0));

        push(&mut history, 500.0);
        assert_eq!(history.len(), HISTORY_LENGTH);
        assert_eq!(history.front(), Some(&1.0));
        assert_eq!(history.back(), Some(&500.0));
    }

    /// The next tick after `tick = 0`, in milliseconds, for a sample that ended at `now`.
    fn next_after(now: u64) -> u128 {
        let start = Instant::now();
        let next = next_tick(start, start + Duration::from_millis(now));
        (next - start).as_millis()
    }

    #[test]
    fn ticks_do_not_drift() {
        assert_eq!(next_after(0), 1000);
        assert_eq!(next_after(12), 1000);
        assert_eq!(next_after(250), 1000);
    }

    #[test]
    fn missed_ticks_are_left_out() {
        assert_eq!(next_after(5200), 6000);
        // 6000 would be too close
        assert_eq!(next_after(5900), 7000);
        // A night in standby
        assert_eq!(next_after(36_000_100), 36_001_000);
    }
}
