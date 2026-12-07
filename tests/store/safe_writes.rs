//! Files the store changes in place are never lost to a bad read: your settings file and repos.json that do not parse
//! are refused, not written over.
use crate::common;
use common::*;
use serde_json::json;
use sw::json::*;
use sw::store::settings::change::set_value;
use sw::store::settings::lookup::Scope;

#[test]
fn a_settings_file_that_does_not_parse_is_refused_and_kept_as_it_was() {
    let _w = world_with(Opts::default());
    let cfg = sw::store::settings::places::config_file();
    let broken = "{ \"board.agents\": 3, oops";
    std::fs::write(&cfg, broken).unwrap();
    let e = set_value("board.agents", &json!("2"), &Scope::you()).unwrap_err();
    assert!(e.msg.contains("not valid JSON"), "{}", e.msg);
    assert_eq!(read(&cfg), broken, "the hand-written file is kept as it was");
}

#[test]
fn a_repos_file_that_does_not_parse_is_refused_and_kept_as_it_was() {
    let w = world();
    let f = sw::store::files::data_dir().join("repos.json");
    std::fs::write(&f, "{ \"proj\": ").unwrap();
    let e = sw::store::repos::repo_of(&w.root).unwrap_err();
    assert!(e.msg.contains("not valid JSON"), "{}", e.msg);
    assert_eq!(read(&f), "{ \"proj\": ");
}

#[test]
fn the_inbox_never_sends_again_what_it_sent_when_a_line_is_half_written() {
    use sw::store::inbox::{pending_text, queue_text, take_text};
    let w = world();
    let id = w.add("Inbox");
    queue_text(&id, "one", Default::default()).unwrap(); queue_text(&id, "two", Default::default()).unwrap();
    assert_eq!(take_text(&id).unwrap().len(), 2);
    // Another hook's line, caught half written: it is not there yet, and what was taken stays taken.
    let f = sw::store::files::dir_of(&id).join("inbox.jsonl");
    let mut o = std::fs::OpenOptions::new().append(true).open(&f).unwrap();
    std::io::Write::write_all(&mut o, b"{\"text\":\"thr").unwrap();
    assert!(take_text(&id).unwrap().is_empty());
    assert!(pending_text(&id).is_empty());
    std::io::Write::write_all(&mut o, b"ee\"}\n").unwrap();
    let got: Vec<String> = take_text(&id).unwrap().iter().map(|v| v.t("text")).collect();
    assert_eq!(got, vec!["three"], "only the new line, once it is whole");
    assert!(take_text(&id).unwrap().is_empty());
}

#[test]
fn a_lost_task_counter_never_hands_out_a_number_already_taken() {
    let w = world();
    let a = sw::store::tasks::create(&w.root, "First", "", None).unwrap();
    let b = sw::store::tasks::create(&w.root, "Second", "", None).unwrap();
    std::fs::remove_file(sw::store::files::tasks_dir().join("proj").join("seq")).unwrap();
    let c = sw::store::tasks::create(&w.root, "Third", "", None).unwrap();
    assert_eq!(c.s("id"), "proj/3");
    std::fs::write(sw::store::files::tasks_dir().join("proj").join("seq"), "not a number").unwrap();
    assert_eq!(sw::store::tasks::create(&w.root, "Fourth", "", None).unwrap().s("id"), "proj/4");
    assert_eq!((task(a.s("id")).t("title"), task(b.s("id")).t("title")), ("First".to_string(), "Second".to_string()));
}
