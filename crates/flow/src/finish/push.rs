//! The board's push of a task's branch: the lease it pushes under, so that commits someone else put on the branch at
//! origin are never overwritten, and whether the task's pull request is still open to push to.
use crate::flow::git::{gh, pr_number};
use crate::json::*;
use crate::store::repos::git_out;
use crate::store::tasks::Task;
use std::path::Path;

/// `--force-with-lease=<branch>:<commit>`: what origin must still hold for the push to go through. Where it stood when
/// last fetched, when the work holds all of it (nothing there is lost); otherwise the commit the board itself pushed
/// last (`prHead`: an agent that rebuilt the branch overwrites only that); with neither, the branch must not exist.
pub fn lease(tp: &Path, t: &Task) -> String {
    let b = t.s("branch");
    let seen = git_out(tp, &["rev-parse", "--verify", "-q", &format!("refs/remotes/origin/{b}")]).unwrap_or_default();
    let expect = if !seen.is_empty() && git_out(tp, &["merge-base", "--is-ancestor", &seen, "HEAD"]).is_ok() { seen } else { t.t("prHead") };
    format!("--force-with-lease={b}:{expect}")
}
/// What git says when the lease refused the push, made plain.
pub fn refused(said: &str, b: &str) -> Option<String> {
    said.contains("stale info").then(|| format!("{said}\n\nThe branch at origin has commits the board did not push (someone else's): nothing was overwritten. Bring them into the task's worktree (git pull origin {b}), then finish again."))
}
/// The task's pull request was merged or closed (here, or as GitHub says now): new work needs a new one. Not known
/// (gh could not be asked) is still open.
pub fn pr_over(t: &Task, tp: &Path) -> bool {
    if !t.b("pr") { return false; }
    if t.b("prMerged") { return true; }
    let r = gh(&["pr", "view", &pr_number(t.s("pr")), "--json", "state"], tp, 60000);
    let state = if r.status == 0 { serde_json::from_str::<Value>(&r.stdout).map(|v| v.t("state")).unwrap_or_default() } else { String::new() };
    state == "MERGED" || state == "CLOSED"
}
/// What a pull request that is over leaves on the task, forgotten so that a new one is opened.
pub const PR_FIELDS: [&str; 8] = ["pr", "prMerged", "prState", "prSeen", "prFeedbackSeen", "prFailure", "prChecksSeen", "closesOnPr"];
