//! Files the store changes in place are never lost to a bad read: your settings file and repos.json that do not parse
//! are refused, not written over.
use crate::common;
use common::*;
use serde_json::json;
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
