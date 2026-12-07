//! The name a host page stores the document under, and the title bar following it.

use serde_json::json;
use vectorcraft_engine::Session;

use crate::VectorcraftApp;

fn app() -> VectorcraftApp {
    let mut app = crate::testing::windowed(VectorcraftApp::new(Session::new(), Default::default()));
    app.run("file.new", json!({"width": 200, "height": 200})).unwrap();
    app
}

/// A Save As in the host renames the file there (and a library de-duplicates it): the title
/// bar shows the file's name, so it has to follow.
#[test]
fn a_host_name_replaces_the_old_one_in_the_title_bar() {
    let mut app = app();
    app.session.doc_mut().unwrap().path = Some("a.pcraft".into());
    assert_eq!(app.session.doc().unwrap().title(), "a.pcraft");

    app.apply_host_name("b.pcraft");

    assert_eq!(app.session.doc().unwrap().title(), "b.pcraft", "the title bar names the file the host stored");

    app.apply_host_name("");
    assert_eq!(app.session.doc().unwrap().title(), "b.pcraft", "a host that says nothing renames nothing");
}
