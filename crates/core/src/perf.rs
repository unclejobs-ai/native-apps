//! Perf helpers every app's `tests/perf.rs` reuses: stats, RSS, cold start
//! in a fresh process, and the PERF.md table.

use std::{
    io::{BufRead, BufReader},
    process::{Command, Stdio},
    time::Instant,
};

/// Summary of a sample of milliseconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub n: usize,
    pub p50: f64,
    pub p95: f64,
    pub max: f64,
}

/// Nearest-rank percentile (0 for an empty sample).
pub fn percentile(samples: &[f64], pct: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut v = samples.to_vec();
    v.sort_by(f64::total_cmp);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "rank of a small sample"
    )]
    let rank = ((pct / 100.0) * (v.len() as f64 - 1.0)).round() as usize;
    v[rank.min(v.len() - 1)]
}

pub fn stats(samples: &[f64]) -> Stats {
    Stats {
        n: samples.len(),
        p50: percentile(samples, 50.0),
        p95: percentile(samples, 95.0),
        max: samples.iter().copied().fold(0.0, f64::max),
    }
}

/// Median of runs.
pub fn median(runs: &[f64]) -> f64 {
    percentile(runs, 50.0)
}

/// Resident memory of `pid` in KiB, via `ps`.
pub fn rss_kib(pid: u32) -> Option<u64> {
    let out = Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    String::from_utf8(out.stdout).ok()?.trim().parse().ok()
}

/// Resident memory of this process in KiB.
pub fn own_rss_kib() -> Option<u64> {
    rss_kib(std::process::id())
}

/// Milliseconds since `start`.
pub fn ms_since(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

/// Spawn this test binary again with `role` in `NATIVE_PERF_CHILD` and time
/// spawn → the child's `READY` line. Returns (ms, the line's payload).
///
/// # Errors
/// A message when the child cannot start or exits without `READY`.
pub fn cold_start(role: &str) -> Result<(f64, String), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut child = Command::new(exe)
        .env("NATIVE_PERF_CHILD", role)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let stdout = child.stdout.take().ok_or("no stdout")?;
    for line in BufReader::new(stdout).lines() {
        let line = line.map_err(|e| e.to_string())?;
        if let Some(rest) = line.strip_prefix("READY ") {
            let ms = ms_since(start);
            let _waited = child.wait();
            return Ok((ms, rest.to_owned()));
        }
    }
    let _waited = child.wait();
    Err(format!("child {role} exited without READY"))
}

/// One PERF.md row.
#[derive(Debug, Clone)]
pub struct Row {
    pub measure: String,
    pub budget: String,
    pub result: String,
    pub pass: Option<bool>,
}

/// Render rows as a Markdown table.
pub fn table(rows: &[Row]) -> String {
    let mut out =
        String::from("| Measure | Budget | Result (median of 3) | Verdict |\n|---|---|---|---|\n");
    for r in rows {
        let verdict = match r.pass {
            Some(true) => "PASS",
            Some(false) => "FAIL",
            None => "recorded",
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            r.measure, r.budget, r.result, verdict
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_use_nearest_rank() {
        let s = [1.0, 2.0, 3.0, 4.0, 10.0];
        assert_eq!(percentile(&s, 50.0), 3.0);
        assert_eq!(percentile(&s, 100.0), 10.0);
        assert_eq!(percentile(&[], 95.0), 0.0);
        assert_eq!(stats(&s).max, 10.0);
    }

    #[test]
    fn reads_own_rss() {
        assert!(own_rss_kib().unwrap_or(0) > 0);
    }
}
