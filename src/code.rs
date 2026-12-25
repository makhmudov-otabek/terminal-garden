//! Turns your commits into sunlight for the garden. Repositories are only read.

use std::{
    collections::{BTreeMap, HashSet},
    io,
    path::Path,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use chrono::{DateTime, Days, Local, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::config::{Config, expand_home};

/// Commits beyond this many in one day give nothing extra.
const DAILY_LIMIT: u32 = 6;
/// How far back to look for commits.
const WINDOW_DAYS: u64 = 30;
const CHECK_EVERY: Duration = Duration::from_secs(60);

/// Your commits per local day.
type CommitDays = BTreeMap<NaiveDate, u32>;

/// What one look at the repositories found.
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub days: CommitDays,
    pub problems: Vec<String>,
}

/// The coding history the garden remembers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CodeLog {
    /// Commits made before this day count for streaks but give no sunlight, so a
    /// new garden doesn't bloom at once from old work.
    rewards_from: Option<NaiveDate>,
    /// The most commits ever seen for each day.
    days: CommitDays,
}

impl CodeLog {
    /// Adds a report and returns how many commits earned sunlight. Counting by day
    /// means that rebasing or amending old commits can't earn it twice.
    pub fn record(&mut self, found: &CommitDays, today: NaiveDate) -> u32 {
        let rewards_from = *self.rewards_from.get_or_insert(today);
        let mut earned = 0;
        for (&day, &count) in found.range(..=today) {
            let known = self.days.entry(day).or_default();
            if day >= rewards_from {
                earned += count
                    .min(DAILY_LIMIT)
                    .saturating_sub((*known).min(DAILY_LIMIT));
            }
            *known = count.max(*known);
        }
        earned
    }

    /// Days in a row with a commit. A streak isn't lost until a whole day has
    /// passed without one, so today may still be missing.
    pub fn current_streak(&self, today: NaiveDate) -> u32 {
        let mut day = today;
        if !self.days.contains_key(&day) {
            day = day.pred_opt().unwrap_or(day);
        }
        let mut streak = 0;
        while self.days.contains_key(&day) {
            streak += 1;
            let Some(before) = day.pred_opt() else { break };
            day = before;
        }
        streak
    }

    pub fn longest_streak(&self) -> u32 {
        let (mut longest, mut current) = (0, 0);
        let mut last: Option<NaiveDate> = None;
        for &day in self.days.keys() {
            let follows = last.and_then(|last| last.succ_opt()) == Some(day);
            current = if follows { current + 1 } else { 1 };
            longest = longest.max(current);
            last = Some(day);
        }
        longest
    }
}

/// Checks the repositories now and then once a minute, without holding up the
/// garden. The thread ends when the receiver is gone.
pub fn watch(config: Config) -> Receiver<Report> {
    let (sender, receiver) = mpsc::channel();
    if !config.repos.is_empty() {
        thread::spawn(move || {
            while sender
                .send(scan(&config, Local::now().date_naive()))
                .is_ok()
            {
                thread::sleep(CHECK_EVERY);
            }
        });
    }
    receiver
}

fn scan(config: &Config, today: NaiveDate) -> Report {
    let mut report = Report::default();
    // The same commit can be in several clones.
    let mut seen = HashSet::new();
    let oldest = today - Days::new(WINDOW_DAYS);
    for repo in &config.repos {
        match read_repo(&expand_home(repo), &config.emails) {
            Ok(commits) => {
                for (hash, day) in commits {
                    if (oldest..=today).contains(&day) && seen.insert(hash) {
                        *report.days.entry(day).or_default() += 1;
                    }
                }
            }
            Err(problem) => report
                .problems
                .push(format!("Can't read {}: {problem}", short_name(repo))),
        }
    }
    report
}

/// The last part of a path, which is enough to recognize a repository by.
fn short_name(repo: &Path) -> String {
    let name = repo.file_name().unwrap_or(repo.as_os_str());
    name.to_string_lossy().into_owned()
}

/// The hash and local day of each recent commit written by one of `emails`, or by
/// the repository's own user if none are given.
fn read_repo(repo: &Path, emails: &[String]) -> Result<Vec<(String, NaiveDate)>, String> {
    if !repo.is_dir() {
        return Err("no such folder".to_string());
    }
    // Asking for something harmless first gives a clear error for a bad folder.
    git(repo, &["rev-parse", "--git-dir"])?;
    let own;
    let emails = if emails.is_empty() {
        own = git(repo, &["config", "user.email"])
            .map_err(|_| "git has no user.email here, add emails to the settings".to_string())?;
        &[own.trim().to_string()]
    } else {
        emails
    };

    let since = format!("--since={}.days", WINDOW_DAYS + 1);
    let log = git(
        repo,
        &[
            "log",
            "--branches",
            "--no-merges",
            "--no-show-signature",
            "--format=%H %at %ae",
            &since,
        ],
    )?;
    let commits = log.lines().filter_map(|line| {
        let mut parts = line.splitn(3, ' ');
        let (hash, time, email) = (parts.next()?, parts.next()?, parts.next()?);
        let time = DateTime::from_timestamp(time.parse().ok()?, 0)?;
        emails
            .iter()
            .any(|own| own.eq_ignore_ascii_case(email))
            .then(|| (hash.to_string(), time.with_timezone(&Local).date_naive()))
    });
    Ok(commits.collect())
}

fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::null())
        .output()
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => "git is not installed".to_string(),
            _ => error.to_string(),
        })?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let message = String::from_utf8_lossy(&output.stderr);
    let first = message.lines().next().unwrap_or("git failed");
    Err(first.trim_start_matches("fatal: ").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TestFolder;
    use chrono::TimeZone;
    use std::fs;

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 5, n).unwrap()
    }

    fn found(days: &[(u32, u32)]) -> CommitDays {
        days.iter().map(|&(n, count)| (day(n), count)).collect()
    }

    #[test]
    fn each_commit_gives_sunlight_once_up_to_the_daily_limit() {
        let mut log = CodeLog::default();
        assert_eq!(log.record(&found(&[(10, 2)]), day(10)), 2);
        assert_eq!(log.record(&found(&[(10, 2)]), day(10)), 0);
        assert_eq!(log.record(&found(&[(10, 5)]), day(10)), 3);
        assert_eq!(log.record(&found(&[(10, 50)]), day(10)), 1);
        assert_eq!(log.record(&found(&[(10, 60)]), day(10)), 0);
        // Commits that disappear and come back don't count again.
        assert_eq!(log.record(&found(&[]), day(10)), 0);
        assert_eq!(log.record(&found(&[(10, 6)]), day(10)), 0);
        // Days missed while the garden was closed are made up for.
        assert_eq!(log.record(&found(&[(11, 1), (12, 9)]), day(13)), 7);
    }

    #[test]
    fn old_work_counts_for_streaks_but_gives_no_sunlight() {
        let mut log = CodeLog::default();
        let earned = log.record(&found(&[(7, 9), (8, 9), (9, 9), (10, 1)]), day(10));
        assert_eq!((earned, log.current_streak(day(10))), (1, 4));
    }

    #[test]
    fn streaks_survive_until_a_whole_day_is_missed() {
        let mut log = CodeLog::default();
        assert_eq!((log.current_streak(day(9)), log.longest_streak()), (0, 0));
        log.record(
            &found(&[(1, 1), (2, 1), (3, 1), (4, 1), (8, 1), (9, 1)]),
            day(9),
        );
        assert_eq!(log.current_streak(day(9)), 2);
        assert_eq!(log.current_streak(day(10)), 2);
        assert_eq!(log.current_streak(day(11)), 0);
        assert_eq!(log.longest_streak(), 4);
    }

    #[test]
    fn commits_from_the_future_are_ignored() {
        let mut log = CodeLog::default();
        assert_eq!(log.record(&found(&[(20, 3)]), day(10)), 0);
        assert_eq!(log.longest_streak(), 0);
    }

    /// A repository with its own settings, untouched by the real ones.
    fn new_repo(path: &Path) {
        fs::create_dir_all(path).unwrap();
        git(path, &["init", "-q"]).unwrap();
        git(path, &["config", "user.name", "Me"]).unwrap();
        git(path, &["config", "user.email", "me@example.com"]).unwrap();
        git(path, &["config", "commit.gpgsign", "false"]).unwrap();
        git(path, &["config", "core.hooksPath", "no-hooks"]).unwrap();
    }

    fn commit(path: &Path, email: &str, day: NaiveDate) {
        let noon = Local.from_local_datetime(&day.and_hms_opt(12, 0, 0).unwrap());
        let date = format!("{} +0000", noon.unwrap().timestamp());
        let status = Command::new("git")
            .arg("-C")
            .arg(path)
            .args(["commit", "-q", "--allow-empty", "-m", "work"])
            .env("GIT_AUTHOR_EMAIL", email)
            .env("GIT_AUTHOR_DATE", &date)
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn reads_only_your_recent_commits_and_counts_clones_once() {
        let folder = TestFolder::new("repos");
        let (repo, clone) = (folder.0.join("repo"), folder.0.join("clone"));
        let today = Local::now().date_naive();
        let yesterday = today - Days::new(1);
        new_repo(&repo);
        commit(&repo, "me@example.com", today - Days::new(90));
        commit(&repo, "ME@example.com", yesterday);
        commit(&repo, "me@example.com", today);
        commit(&repo, "me@example.com", today);
        commit(&repo, "someone@example.com", today);
        let url = repo.to_str().unwrap();
        git(&folder.0, &["clone", "-q", url, "clone"]).unwrap();
        git(&clone, &["config", "user.email", "me@example.com"]).unwrap();

        let mut config = Config {
            repos: vec![repo, clone],
            emails: vec![],
        };
        let report = scan(&config, today);
        assert_eq!(report.problems, Vec::<String>::new());
        assert_eq!(report.days, CommitDays::from([(yesterday, 1), (today, 2)]));

        config.emails = vec!["someone@example.com".to_string()];
        assert_eq!(scan(&config, today).days, CommitDays::from([(today, 1)]));
    }

    #[test]
    fn a_bad_repository_does_not_stop_the_others() {
        let folder = TestFolder::new("bad-repos");
        let (empty, plain) = (folder.0.join("empty"), folder.0.join("plain"));
        new_repo(&empty);
        fs::create_dir_all(&plain).unwrap();
        // Keep git from finding a repository above the test folder.
        fs::write(plain.join(".git"), "not a repository").unwrap();
        let good = folder.0.join("good");
        new_repo(&good);
        let today = Local::now().date_naive();
        commit(&good, "me@example.com", today);

        let config = Config {
            repos: vec![folder.0.join("missing"), plain, empty, good],
            emails: vec![],
        };
        let report = scan(&config, today);
        assert_eq!(report.problems.len(), 2, "{:?}", report.problems);
        assert!(report.problems[0].contains("no such folder"));
        assert_eq!(report.days, CommitDays::from([(today, 1)]));
    }
}
