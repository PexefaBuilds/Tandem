//! Reopens Claude profiles that a Claude update closed. Windows closes every Claude window to swap
//! the app's files and restarts only the main instance, so profile windows would stay closed.
use crate::{engine, store};
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// How long after the windows close the new version may take to appear.
const WINDOW: Duration = Duration::from_secs(180);
const TICK: Duration = Duration::from_secs(10);

#[derive(Default)]
struct Watch {
    open: HashSet<String>,
    ver: Option<String>,
    /// Folders that closed together, when, and the version they ran.
    pending: Option<(Vec<String>, Instant, Option<String>)>,
}

impl Watch {
    /// One check. `open`: profile folders running now; `ver`: installed Claude version. Returns folders to reopen.
    fn tick(&mut self, open: HashSet<String>, ver: Option<String>, now: Instant) -> Vec<String> {
        // An update closes every Claude window at once; a single closed profile is the user's doing.
        if self.pending.is_none() && !self.open.is_empty() && open.is_empty() {
            self.pending = Some((self.open.iter().cloned().collect(), now, self.ver.clone()));
        }
        let mut out = vec![];
        if let Some((names, at, old)) = &self.pending {
            if now.duration_since(*at) > WINDOW {
                self.pending = None;
            } else if ver.is_some() && ver != *old {
                out = names.iter().filter(|n| !open.contains(*n)).cloned().collect();
                out.sort();
                self.pending = None;
            }
        }
        self.open = open;
        if ver.is_some() {
            self.ver = ver;
        }
        out
    }
}

pub fn start() {
    std::thread::spawn(|| {
        let app = engine::CLAUDE;
        let mut w = Watch::default();
        let mut refreshed = Instant::now();
        loop {
            std::thread::sleep(TICK);
            if !store::load_settings().reopen_after_update {
                w = Watch::default();
                continue;
            }
            // The cached exe path can outlive an update for a while; re-resolve at most every 30 s, only while waiting.
            if w.pending.is_some() && refreshed.elapsed() >= Duration::from_secs(30) {
                engine::forget_exe(&app);
                refreshed = Instant::now();
            }
            let dir = store::data_dir().join(app.profiles_dirname);
            let open = engine::running(&app, &dir).profiles.into_keys().collect();
            let ver = engine::find_exe(&app).map(|p| engine::app_version(&p));
            for folder in w.tick(open, ver, Instant::now()) {
                let _ = engine::launch(&app, &dir.join(folder));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(v: &[&str]) -> HashSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }
    fn v(s: &str) -> Option<String> {
        Some(s.into())
    }

    #[test]
    fn reopens_after_update() {
        let t = Instant::now();
        let mut w = Watch::default();
        assert!(w.tick(set(&["A", "B"]), v("1"), t).is_empty());
        // Update closes everything; the old version is still reported for a bit, then the package is gone.
        assert!(w.tick(set(&[]), v("1"), t + TICK).is_empty());
        assert!(w.tick(set(&[]), None, t + TICK * 2).is_empty());
        // The user reopened B by hand before the new version showed up.
        assert_eq!(w.tick(set(&["B"]), v("2"), t + TICK * 3), vec!["A".to_string()]);
        // Done: nothing more.
        assert!(w.tick(set(&["A", "B"]), v("2"), t + TICK * 4).is_empty());
    }

    #[test]
    fn ignores_manual_close_and_late_versions() {
        let t = Instant::now();
        let mut w = Watch::default();
        w.tick(set(&["A", "B"]), v("1"), t);
        // Closing one profile is never an update.
        assert!(w.tick(set(&["A"]), v("1"), t + TICK).is_empty());
        // Closing the rest without a version change, then an update much later: no reopen.
        assert!(w.tick(set(&[]), v("1"), t + TICK * 2).is_empty());
        assert!(w.tick(set(&[]), v("2"), t + TICK * 2 + WINDOW + TICK).is_empty());
    }
}
