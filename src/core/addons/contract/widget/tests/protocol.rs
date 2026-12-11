//! Request/response tagging, ported from the upstream contract tests.

use super::support::sample_state;
use crate::core::addons::contract::widget::*;

fn request_tag(request: &Request) -> &'static str {
    match request {
        Request::Manifest => "manifest",
        Request::Render { .. } => "render",
        Request::Shutdown => "shutdown",
    }
}

fn response_tag(response: &Response) -> &'static str {
    match response {
        Response::Manifest { .. } => "manifest",
        Response::Draw { .. } => "draw",
        Response::Log { .. } => "log",
    }
}

#[test]
fn request_and_response_are_tagged() {
    let req = serde_json::to_string(&Request::Manifest).unwrap();
    assert_eq!(req, r#"{"type":"manifest"}"#);
    let req = serde_json::to_string(&Request::Render {
        state: Box::new(sample_state()),
    })
    .unwrap();
    assert!(req.starts_with(r#"{"type":"render","state":"#));

    let res: Response = serde_json::from_str(
        r#"{"type":"draw","ops":[{"op":"sparkline","rect":{"width":4,"height":1},"data":[1.0,2.0]}]}"#,
    )
    .unwrap();
    match res {
        Response::Draw { ops } => assert_eq!(ops.len(), 1),
        _ => panic!("wrong response"),
    }
}

#[test]
fn every_request_and_response_variant_has_its_tag() {
    let requests = [
        Request::Manifest,
        Request::Render {
            state: Box::new(sample_state()),
        },
        Request::Shutdown,
    ];
    for request in &requests {
        let value = serde_json::to_value(request).unwrap();
        assert_eq!(value["type"], request_tag(request));
    }
    let responses = [
        Response::Manifest {
            manifest: Manifest::default(),
        },
        Response::Draw { ops: vec![] },
        Response::Log {
            message: "hi".into(),
        },
    ];
    for response in &responses {
        let value = serde_json::to_value(response).unwrap();
        assert_eq!(value["type"], response_tag(response));
    }
}
