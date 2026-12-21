//! Small seeded random generator (SplitMix64). Same algorithm as the Android app, so the same seed gives the same puzzle.
pub struct Rng { state: u64 }

/// Making random numbers.
impl Rng {
    /// Starts the generator. The same seed always gives the same numbers.
    pub fn new(seed: i64) -> Rng { Rng { state: seed as u64 } }

    /// The next big random number. Each call moves the state one step.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 until `until`.
    pub fn below(&mut self, until: i64) -> i64 { ((self.next_u64() >> 1) % until as u64) as i64 }
    /// A number from `from` until `until`.
    pub fn range(&mut self, from: i64, until: i64) -> i64 { from + self.below(until - from) }
    /// Randomly true or false.
    pub fn flip(&mut self) -> bool { (self.next_u64() >> 63) == 1 }

    /// Fisher-Yates from the end, same steps in every app.
    pub fn shuffled<T: Clone>(&mut self, list: &[T]) -> Vec<T> {
        let mut a = list.to_vec();
        for i in (1..a.len()).rev() {
            let j = self.below(i as i64 + 1) as usize;
            a.swap(i, j);
        }
        a
    }
}

/// A seed for things that need no repeatable result, taken from the clock.
#[cfg(not(target_arch = "wasm32"))]
pub fn clock_seed() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as i64).unwrap_or(1)
}

/// In the browser the program has no clock of its own: the page gives it the time (see `set_clock`).
#[cfg(target_arch = "wasm32")]
static CLOCK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1);

/// The page gives the current time in nanoseconds, to be used for new seeds.
#[cfg(target_arch = "wasm32")]
pub fn set_clock(nanos: i64) { CLOCK.store(nanos, std::sync::atomic::Ordering::Relaxed); START_NS.store(nanos, std::sync::atomic::Ordering::Relaxed); }

/// A new seed from the time given by the page. It changes at every call.
#[cfg(target_arch = "wasm32")]
pub fn clock_seed() -> i64 { CLOCK.fetch_add(0x9E37_79B9, std::sync::atomic::Ordering::Relaxed) }

/// Today as a number of days since 1 January 1970 (UTC). Used to open the special times of the year.
#[cfg(not(target_arch = "wasm32"))]
pub fn epoch_days() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| (d.as_secs() / 86_400) as i64) }

/// In the browser the page gives the time once, when the game starts.
#[cfg(target_arch = "wasm32")]
static START_NS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// Today as a number of days since 1 January 1970 (UTC), from the time given by the page.
#[cfg(target_arch = "wasm32")]
pub fn epoch_days() -> i64 { START_NS.load(std::sync::atomic::Ordering::Relaxed) / 86_400_000_000_000 }
