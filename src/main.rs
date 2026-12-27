use std::{collections::HashSet, env, fs, time::{SystemTime, UNIX_EPOCH}};
fn main() {
    let mut seen = HashSet::new();
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    println!("--- a/locks @ {}Z\n+++ b/locks @ {}Z", ts, ts);
    for p in env::args().skip(1) {
        if let Ok(bytes) = fs::read(&p) {
            let h = bytes.iter().fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(*b as u64));
            if seen.insert(h) { println!(" {}", p); } else { println!("-{}", p); }
        }
    }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
