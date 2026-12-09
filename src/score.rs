//! The Slop Score: weighted findings per KLOC mapped onto 0-100.
//!
//! `score = 100 * (1 - e^(-density / K))`, `density = points / max(LOC, LOC_FLOOR) * 1000`.
//! K is calibrated so mature human-written repos (httpx, NestJS) land in the "low" band.

pub const LOC_FLOOR: usize = 300;
pub const K: f64 = 160.0;

pub fn score(points: u32, loc: usize) -> f64 {
    let kloc = loc.max(LOC_FLOOR) as f64 / 1000.0;
    let density = points as f64 / kloc;
    let s = 100.0 * (1.0 - (-density / K).exp());
    (s * 10.0).round() / 10.0
}

pub fn band(score: f64) -> &'static str {
    match score {
        s if s < 10.0 => "clean",
        s if s < 25.0 => "low",
        s if s < 50.0 => "moderate",
        s if s < 75.0 => "high",
        _ => "critical",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_findings_is_zero() {
        assert_eq!(score(0, 1000), 0.0);
    }

    #[test]
    fn small_files_use_the_floor() {
        assert_eq!(score(6, 10), score(6, LOC_FLOOR));
    }

    #[test]
    fn saturates_below_100() {
        let s = score(10_000, 100);
        assert!(s > 99.0 && s <= 100.0);
    }

    #[test]
    fn bands() {
        assert_eq!(band(0.0), "clean");
        assert_eq!(band(16.0), "low");
        assert_eq!(band(30.0), "moderate");
        assert_eq!(band(60.0), "high");
        assert_eq!(band(90.0), "critical");
    }
}
