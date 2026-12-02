use super::*;
use serde_json::{Value, json};

/// A saved design as FigCraft's `node.get` and `node.find` report it: each
/// node's id, name, page-space `absoluteBounds` and the ids of its ancestors.
struct Fake(Vec<(u64, &'static str, [f64; 4], Vec<u64>)>);

impl FigCraft for Fake {
    fn run(&mut self, steps: &[Value]) -> anyhow::Result<Vec<Value>> {
        Ok(steps
            .iter()
            .map(|step| {
                let params = &step["params"];
                match step["command"].as_str().unwrap() {
                    "node.get" => {
                        let id: u64 = params["id"].as_str().unwrap().parse().unwrap();
                        self.0.iter().find(|n| n.0 == id).map_or(Value::Null, |n| {
                            let [x, y, width, height] = n.2;
                            json!({"id": n.0, "name": n.1,
                                "absoluteBounds": {"x": x, "y": y, "width": width, "height": height}})
                        })
                    }
                    "node.find" => {
                        let root: u64 = params["root"].as_str().unwrap().parse().unwrap();
                        let name = params["name"].as_str().unwrap().to_lowercase();
                        let ids: Vec<u64> = self
                            .0
                            .iter()
                            .filter(|n| n.3.contains(&root) && n.1.to_lowercase().contains(&name))
                            .map(|n| n.0)
                            .collect();
                        json!({"ids": ids, "total": ids.len()})
                    }
                    other => panic!("unexpected command {other}"),
                }
            })
            .collect())
    }
}

/// The pilot's frames at their places in `atlas-execution.figcraft`: the 16:9
/// frame (2266) at (0, 12000), its panel (2268) at (4686, 12756), and the
/// ended panel (4093) at (700, 20400) with two of its parts, nested as saved.
fn design() -> Fake {
    Fake(vec![
        (
            2266,
            "EX-A Pinned step tag",
            [0., 12000., 6144., 3456.],
            vec![],
        ),
        (
            2268,
            "EX-A panel",
            [4686., 12756., 1350., 1782.],
            vec![2266],
        ),
        (
            4093,
            "EX-A panel · Terror ended",
            [700., 20400., 1350., 1782.],
            vec![],
        ),
        (4095, "header", [764.8, 20459.4, 1220.4, 145.4], vec![4093]),
        (
            4096,
            "execution-heading",
            [845.8, 20459.4, 547., 71.],
            vec![4093, 4095],
        ),
        (
            4248,
            "results-label:done",
            [764.8, 20657.6, 90., 34.],
            vec![4093],
        ),
        (
            4147,
            "EX-A panel · passed",
            [2200., 20400., 1350., 1782.],
            vec![],
        ),
    ])
}

/// Committed values from `art/atlas/atlas-execution.layout.json`: the frame
/// translated by (4686 − 700, 756 − 20400).
fn record() -> Value {
    json!({
        "source": "atlas-execution.figcraft",
        "frame": [6144, 3456],
        "ended": {"text": {
            "execution-heading": [4831.8, 815.4, 547.0, 71.0],
            "results-label:done": [4750.8, 1013.6, 90.0, 34.0]
        }},
        "passed": {}
    })
}

#[test]
fn a_record_that_matches_its_design_passes_and_counts_its_rectangles() {
    let report = check(&EXECUTION, &record(), &mut design()).unwrap();
    assert_eq!(report.problems, Vec::<String>::new());
    assert_eq!(report.rectangles, 2);
}

#[test]
fn a_stale_rectangle_fails_naming_its_section_and_both_values() {
    let mut stale = record();
    stale["ended"]["text"]["results-label:done"] = json!([4750.8, 1013.6, 91.0, 34.0]);
    let report = check(&EXECUTION, &stale, &mut design()).unwrap();
    assert_eq!(
        report.problems,
        ["ended.text 'results-label:done': stale: the record gives \
          [4750.8, 1013.6, 91.0, 34.0], FigCraft gives [4750.8, 1013.6, 90.0, 34.0]"]
    );
    assert_eq!(report.mismatched, 1);
}

#[test]
fn a_missing_node_fails_naming_its_section_and_frame_and_the_rest_are_still_checked() {
    let mut design = design();
    design.0.retain(|n| n.1 != "results-label:done");
    let report = check(&EXECUTION, &record(), &mut design).unwrap();
    assert_eq!(
        report.problems,
        [
            "ended.text 'results-label:done': missing: no node named 'results-label:done' in node 4093"
        ]
    );
    assert_eq!(report.rectangles, 2);
    assert_eq!(report.mismatched, 1);
}

#[test]
fn a_missing_section_frame_fails_naming_the_section() {
    let mut design = design();
    design.0.retain(|n| n.0 != 4147);
    let report = check(&EXECUTION, &record(), &mut design).unwrap();
    assert_eq!(
        report.problems,
        ["passed: its panel frame (node 4147) is missing"]
    );
    assert_eq!(report.rectangles, 2);
    assert_eq!(report.mismatched, 0);
}

#[test]
fn a_record_frame_other_than_the_designs_fails() {
    let mut other = record();
    other["frame"] = json!([3840, 2160]);
    let report = check(&EXECUTION, &other, &mut design()).unwrap();
    assert_eq!(
        report.problems,
        ["frame: the record gives [3840,2160], FigCraft's 16:9 frame (node 2266) is [6144, 3456]"]
    );
    // The frame is not one of the rectangles.
    assert_eq!(report.mismatched, 0);
}

#[test]
fn derived_sections_give_the_records_rectangles() {
    let derivation = derive(&EXECUTION, &record(), &mut design()).unwrap();
    assert_eq!(
        derivation.sections(),
        json!({"ended": {"text": {
            "execution-heading": [4831.8, 815.4, 547.0, 71.0],
            "results-label:done": [4750.8, 1013.6, 90.0, 34.0]
        }}})
    );
}

#[test]
fn check_version_accepts_floor_and_newer_releases() {
    assert_eq!(
        check_version("figcraft-cli 0.18.1\n").unwrap(),
        "figcraft-cli 0.18.1"
    );
    assert_eq!(
        check_version("figcraft-cli 0.19.0\n").unwrap(),
        "figcraft-cli 0.19.0"
    );
    assert_eq!(
        check_version("figcraft-cli 1.0.0").unwrap(),
        "figcraft-cli 1.0.0"
    );
    assert_eq!(
        check_version("figcraft-cli 0.18.1+abc123").unwrap(),
        "figcraft-cli 0.18.1+abc123"
    );
    assert_eq!(
        check_version("figcraft-cli 0.19.0-dev+abc123").unwrap(),
        "figcraft-cli 0.19.0-dev+abc123"
    );
}

#[test]
fn check_version_refuses_older_or_malformed_strings() {
    for bad in [
        "figcraft-cli 0.18.0",
        "figcraft-cli 0.17.9",
        "figcraft-cli 0.18.1-alpha",
        "figcraft-cli 0.18.1-",
        "figcraft-cli 0.18.1+",
        "figcraft-cli 0.18.1+a+b",
        "figcraft-cli 0.18.1 junk",
        "figcraft-cli 0.18",
        "figcraft-cli 0.18.1.0",
        "other-cli 0.19.0",
        "",
    ] {
        let err = check_version(bad).unwrap_err().to_string();
        assert!(
            err.contains("figcraft-cli >= 0.18.1"),
            "unexpected error for {bad:?}: {err}"
        );
    }
}
