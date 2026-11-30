use super::check::problems;
use super::shot::{load, parse, Purpose};
use super::step::{step, Frame, Step};
use super::SHOTS_DIR;
use std::path::Path;

#[test]
fn every_shot_of_the_repository_is_sound() {
    let shots = load(Path::new(SHOTS_DIR)).expect("the shot lists parse");
    assert!(shots.len() >= 40, "{} runnable shots", shots.len());
    let found = problems(&shots);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

fn shots(text: &str) -> Vec<super::shot::Shot> {
    parse(text).expect("parses")
}

#[test]
fn prose_entries_are_skipped_and_defaults_fill_in() {
    let list = shots(
        r#"[ { "id": "old", "steps": ["Click here"] },
             { "id": "new", "subject": "The window", "actions": [ { "do": "nav", "tab": "tasks" }, { "do": "snapshot", "id": "new" } ] } ]"#,
    );
    assert_eq!(list.len(), 1);
    assert_eq!((list[0].fixture(), list[0].window(), list[0].purpose), ("demo", (1440.0, 900.0), Purpose::Docs));
    assert_eq!(list[0].pictures(), ["new"]);
    assert!(problems(&list).is_empty());
}

#[test]
fn unsound_shots_are_named() {
    let list = shots(
        r#"[ { "id": "a", "subject": "x", "actions": [ { "do": "nav", "tab": "nowhere" }, { "do": "dance" }, { "do": "click", "target": "no-such-thing" },
                 { "do": "click", "text": "xyzzy plugh" }, { "do": "key", "keys": "enter", "tempo": 1 }, { "do": "snapshot", "of": "change", "id": "a" },
                 { "do": "snapshot" }, { "do": "snapshot", "id": "e", "of": "element" }, { "do": "reveal", "post": "demo_p99" } ] },
             { "id": "a", "subject": "", "fixture": "nothing", "actions": [ { "do": "snapshot", "id": "a" } ] } ]"#,
    );
    let found = problems(&list).join("\n");
    for expected in ["no tab `nowhere`", "no verb `dance`", "`no-such-thing` is not a known id", "`xyzzy plugh` is written nowhere", "no parameter `tempo`", "needs an earlier `mark`", "a snapshot needs an `id`", "needs a target", "no post `demo_p99`", "another shot has this id", "what must it show", "no fixture `nothing`", "taken twice"] {
        assert!(found.contains(expected), "{expected} in:\n{found}");
    }
}

#[test]
fn waits_and_pictures_read_their_parameters() {
    let list = shots(
        r#"[ { "id": "s", "subject": "x", "actions": [ { "do": "wait" }, { "do": "wait", "ms": 40 }, { "do": "wait", "target": "title-bar", "state": "gone" }, { "do": "mark" },
               { "do": "snapshot", "id": "r", "of": "region", "region": [1, 2, 3, 4], "crop": [0, 0, 5, 0] }, { "do": "snapshot", "id": "e", "of": "element", "target": "title-bar", "padding": 8 } ] } ]"#,
    );
    let steps: Vec<Step> = list[0].actions.iter().map(|action| step(action).expect("a step")).collect();
    assert!(matches!(&steps[0], Step::Call(spec, _) if spec.name == "wait.idle"));
    assert!(matches!(steps[1], Step::Pause(40)));
    assert!(matches!(&steps[2], Step::Call(spec, _) if spec.name == "wait.element"));
    assert!(matches!(steps[3], Step::Mark));
    assert!(matches!(&steps[4], Step::Picture(picture) if picture.frame == Frame::Region([1.0, 2.0, 3.0, 4.0]) && picture.crop == [0.0, 0.0, 5.0, 0.0]));
    assert!(matches!(&steps[5], Step::Picture(picture) if matches!(picture.frame, Frame::Element(_)) && picture.padding == 8.0));
}

#[test]
fn an_import_names_sample_files_and_typed_text_may_name_their_folder() {
    let list = shots(
        r#"[ { "id": "i", "subject": "x", "ai": true, "actions": [ { "do": "import", "paths": ["no-such-sample.md"] },
               { "do": "type", "text": "{files}/picture.png" }, { "do": "snapshot", "id": "i" } ] },
             { "id": "plain", "subject": "x", "actions": [ { "do": "snapshot", "id": "p" } ] } ]"#,
    );
    assert!(list[0].ai && !list[1].ai);
    assert!(problems(&list).join("\n").contains("no sample file no-such-sample.md"));
    let (Step::Call(spec, imported), Step::Call(_, typed)) = (step(&list[0].actions[0]).expect("a step"), step(&list[0].actions[1]).expect("a step")) else { panic!("two calls") };
    assert_eq!(spec.name, "files.import");
    let (mut imported, mut typed) = (imported.0, typed.0);
    super::files::resolve(spec.name, &mut imported);
    super::files::resolve("input.type", &mut typed);
    let path = imported["paths"][0].as_str().expect("a path");
    assert!(std::path::Path::new(path).is_absolute() && path.ends_with("no-such-sample.md"), "{path}");
    let text = typed["text"].as_str().expect("text");
    assert!(text.ends_with("/docs/capture/files/picture.png") && !text.contains('{') && !text.contains('\\'), "{text}");
}
