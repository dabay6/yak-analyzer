//! Each step of the form both sides of an HTTP link are compared in (yak-graph spec LINK-2, TEST-3).

use super::{Path, Segment, form, hostless, joined, reaches};
use crate::facts::Value;
use crate::linking::sample::{constant, template};

/// A path of the segments given, each constant text in lower case or, where none, a parameter.
fn path(segments: &[Option<&str>]) -> Path {
    Path(
        segments
            .iter()
            .map(|segment| segment.map_or(Segment::Parameter, |text| Segment::Constant(text.to_owned())))
            .collect(),
    )
}

#[test]
fn drops_the_scheme_the_host_the_query_and_the_fragment() {
    assert_eq!(
        form(&constant("https://api.example.com:8080/Items/7?expand=all#top")),
        Some(path(&[Some("items"), Some("7")]))
    );
    assert_eq!(form(&constant("//cdn.example.com/items")), Some(path(&[Some("items")])));
    assert_eq!(form(&constant("https://api.example.com")), Some(path(&[])));
}

#[test]
fn splits_on_slashes_and_drops_empty_segments() {
    assert_eq!(form(&constant("/items//7/")), Some(path(&[Some("items"), Some("7")])));
    assert_eq!(form(&constant("items")), Some(path(&[Some("items")])));
    assert_eq!(form(&constant("")), Some(path(&[])));
}

#[test]
fn makes_a_segment_holding_a_placeholder_of_any_style_one_parameter() {
    for written in [
        "items/{0}",
        "items/{id}",
        "items/{id:int}",
        "items/:id",
        "items/{id}.json",
    ] {
        assert_eq!(
            form(&constant(written)),
            Some(path(&[Some("items"), None])),
            "{written}"
        );
    }
}

#[test]
fn compares_segments_without_regard_to_letter_case() {
    assert_eq!(form(&constant("/Items/Blue")), form(&constant("items/BLUE")));
    assert_eq!(
        form(&constant("/Items/Blue")),
        Some(path(&[Some("items"), Some("blue")]))
    );
}

#[test]
fn makes_a_segment_holding_a_templates_hole_one_parameter() {
    assert_eq!(
        form(&template(&[Some("items/"), None, Some("/parts")])),
        Some(path(&[Some("items"), None, Some("parts")]))
    );
    assert_eq!(
        form(&template(&[Some("items/item-"), None])),
        Some(path(&[Some("items"), None]))
    );
}

#[test]
fn drops_a_hole_before_the_first_slash_as_a_base_url() {
    assert_eq!(
        form(&template(&[None, Some("/items/"), None])),
        Some(path(&[Some("items"), None]))
    );
    assert_eq!(
        form(&template(&[Some("https://"), None, Some("/items")])),
        Some(path(&[Some("items")]))
    );
    assert_eq!(
        form(&template(&[Some("api"), None, Some("/items")])),
        Some(path(&[Some("items")]))
    );
}

#[test]
fn has_no_form_for_a_hole_no_slash_bounds_or_a_value_from_run_time() {
    assert_eq!(form(&template(&[None])), None);
    assert_eq!(form(&template(&[Some("items"), None])), None);
    assert_eq!(form(&Value::Unknown), None);
}

#[test]
fn joins_prefixes_and_a_template_outermost_first() {
    assert_eq!(
        joined([&constant("/v1"), &constant("items/"), &constant("{id}")]),
        Some(path(&[Some("v1"), Some("items"), None]))
    );
    assert_eq!(joined([&constant("/v1"), &Value::Unknown]), None);
}

#[test]
fn a_value_has_no_host_without_a_scheme_a_double_slash_or_a_hole_before_its_first_slash() {
    for written in [
        constant("/api/items"),
        constant("api/items"),
        template(&[Some("api/items/"), None]),
    ] {
        assert!(hostless(&written), "{written:?}");
    }

    for written in [
        constant("https://api.example.com/items"),
        constant("//api.example.com/items"),
        template(&[None, Some("/items")]),
        Value::Unknown,
    ] {
        assert!(!hostless(&written), "{written:?}");
    }
}

#[test]
fn makes_flasks_placeholders_one_parameter_and_a_path_placeholder_one_that_spans_segments() {
    for written in ["items/<id>", "items/<int:id>"] {
        assert_eq!(
            form(&constant(written)),
            Some(path(&[Some("items"), None])),
            "{written}"
        );
    }

    for written in ["files/<path:rest>", "files/{rest:path}"] {
        assert_eq!(
            form(&constant(written)),
            Some(Path(vec![Segment::Constant("files".to_owned()), Segment::Spanning])),
            "{written}"
        );
    }
}

#[test]
fn a_spanning_parameter_reaches_one_or_more_segments_of_a_calls_path() {
    let reached = |call: &str, route: &str| {
        reaches(
            &form(&constant(call)).unwrap_or_else(|| panic!("{call} has a form")),
            &form(&constant(route)).unwrap_or_else(|| panic!("{route} has a form")),
        )
    };

    assert!(reached("files/a", "files/<path:rest>"));
    assert!(reached("files/a/b", "files/{rest:path}"));
    assert!(!reached("files", "files/<path:rest>"));
    assert!(reached("files/a/b/raw", "files/<path:rest>/raw"));
    assert!(!reached("files/raw", "files/<path:rest>/raw"));
    assert!(reached("items/{0}", "items/<int:id>"));
    assert!(!reached("items/7/more", "items/<int:id>"));
}
