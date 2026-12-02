//! Derives an authored layout record's rectangles from its saved FigCraft
//! design and checks the committed record against them (#366).
//!
//! FigCraft owns the geometry: each part's page-space `absoluteBounds` comes
//! from FigCraft's own inspection (`node.get`), never from summed offsets, so
//! a rotated layer, or one inside a rotated frame, reports what FigCraft draws
//! (#366's transformed-frame comparison). A section's panel is
//! translated from its page place to the record's panel in the 16:9 frame, as
//! the record's `note` documents, and rounded to hundredths. Only the pilot's
//! record and sections are covered ([`EXECUTION`]).

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// The minimum `figcraft-cli` version whose `run` / `node.get` / `node.find`
/// interface this check requires. Routine newer releases are accepted as long
/// as the CLI contract and derived `absoluteBounds` still match; the detected
/// version string is printed with the check's result (#405).
pub const MIN_FIGCRAFT_VERSION: (u32, u32, u32) = (0, 18, 1);

/// Verifies `figcraft-cli --version` output is at least [`MIN_FIGCRAFT_VERSION`]
/// and returns the trimmed version string for reporting.
pub fn check_version(output: &str) -> Result<String> {
    let trimmed = output.trim();
    let parsed = (|| -> Option<((u32, u32, u32), bool)> {
        let rest = trimmed.strip_prefix("figcraft-cli ")?;
        if rest.is_empty() || rest.chars().any(char::is_whitespace) {
            return None;
        }
        let without_build = match rest.split_once('+') {
            Some((before, build)) if !build.is_empty() && !build.contains('+') => before,
            Some(_) => return None,
            None => rest,
        };
        let (core, has_prerelease) = match without_build.split_once('-') {
            Some((core, pre)) if !pre.is_empty() => (core, true),
            Some(_) => return None,
            None => (without_build, false),
        };
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(((major, minor, patch), has_prerelease))
    })();
    match parsed {
        Some((v, has_prerelease))
            if v > MIN_FIGCRAFT_VERSION || (v == MIN_FIGCRAFT_VERSION && !has_prerelease) =>
        {
            Ok(trimmed.to_owned())
        }
        _ => bail!(
            "this check requires figcraft-cli >= {}.{}.{}, but figcraft-cli reports '{trimmed}'",
            MIN_FIGCRAFT_VERSION.0,
            MIN_FIGCRAFT_VERSION.1,
            MIN_FIGCRAFT_VERSION.2,
        ),
    }
}

/// Runs a script of FigCraft commands on the saved design and returns each
/// step's result, in order.
pub trait FigCraft {
    fn run(&mut self, steps: &[Value]) -> Result<Vec<Value>>;
}

/// Which nodes of the design a record's sections come from.
pub struct Pilot {
    /// The record, relative to the checkout root.
    pub record: &'static str,
    /// The 16:9 frame whose top-left the record's coordinates start from.
    pub frame: u64,
    /// The panel in that frame where every section's panel is placed.
    pub panel: u64,
    /// Each section and the panel frame its rectangles are read from.
    pub sections: &'static [(&'static str, u64)],
}

/// `atlas-execution.layout.json`'s two ended panels, the frames 4093 ('EX-A
/// panel · Terror ended, …') and 4147 ('EX-A panel · passed, …'), placed at
/// the panel 2268 ('EX-A panel (AC-B panel place and size; …)') of the 16:9
/// frame 2266 ('EX-A Pinned step tag …').
pub const EXECUTION: Pilot = Pilot {
    record: "art/atlas/atlas-execution.layout.json",
    frame: 2266,
    panel: 2268,
    sections: &[("ended", 4093), ("passed", 4147)],
};

/// One named rectangle of a record section, as derived from the design.
#[derive(Debug)]
pub struct Part {
    pub section: String,
    pub group: String,
    pub name: String,
    /// As the record gives it.
    pub recorded: Bounds,
    /// In the record's coordinates, or why the design gives none.
    pub derived: Result<Bounds, String>,
}

impl Part {
    /// Why the design gives this rectangle no value, naming its section, group and name.
    pub fn unfound(&self) -> Option<String> {
        let why = self.derived.as_ref().err()?;
        Some(format!("{}: {why}", self.place()))
    }

    fn place(&self) -> String {
        format!("{}.{} '{}'", self.section, self.group, self.name)
    }
}

/// The record's rectangles as the design gives them.
#[derive(Debug)]
pub struct Derivation {
    /// The 16:9 frame's size, which the record's `frame` must give.
    pub frame: Option<[f64; 2]>,
    pub parts: Vec<Part>,
    /// Required nodes or sections that are absent, each naming what is missing.
    pub problems: Vec<String>,
}

impl Derivation {
    /// The derived rectangles as record sections: section, group, name.
    pub fn sections(&self) -> Value {
        let mut out = Map::new();
        for part in &self.parts {
            if let Ok(r) = part.derived {
                let section = out.entry(part.section.clone()).or_insert_with(|| json!({}));
                let group = section
                    .as_object_mut()
                    .expect("a section is an object")
                    .entry(part.group.clone())
                    .or_insert_with(|| json!({}));
                group[&part.name] = json!(r);
            }
        }
        Value::Object(out)
    }
}

/// The outcome of checking a record against its design.
#[derive(Debug)]
pub struct Report {
    /// How many rectangles were compared.
    pub rectangles: usize,
    /// How many of them are stale or have no value in the design: no node,
    /// several nodes with the name, or a node without `absoluteBounds`.
    pub mismatched: usize,
    /// Those rectangles' problems, each naming its section, group and
    /// rectangle, and any missing 16:9 frame, panel or section, or a record
    /// `frame` other than the 16:9 frame's size, each naming its node or section.
    pub problems: Vec<String>,
}

/// `[x, y, width, height]`.
pub type Bounds = [f64; 4];

fn bounds(node: &Value) -> Option<Bounds> {
    let b = &node["absoluteBounds"];
    Some([
        b["x"].as_f64()?,
        b["y"].as_f64()?,
        b["width"].as_f64()?,
        b["height"].as_f64()?,
    ])
}

fn hundredths(v: f64) -> i64 {
    (v * 100.).round() as i64
}

fn round(v: f64) -> f64 {
    hundredths(v) as f64 / 100.
}

fn get(id: u64) -> Value {
    json!({"command": "node.get", "params": {"id": id.to_string(), "fields": ["name", "absoluteBounds"]}})
}

/// The record's named rectangles in one section: group, name and value.
fn entries(section: &str, record: &Value) -> Result<Vec<(String, String, Bounds)>> {
    let mut out = Vec::new();
    let Some(groups) = record[section].as_object() else {
        return Ok(out);
    };
    for (group, names) in groups {
        let names = names
            .as_object()
            .with_context(|| format!("{section}.{group} is not an object of rectangles"))?;
        for (name, r) in names {
            let r: Vec<f64> = r
                .as_array()
                .and_then(|r| r.iter().map(Value::as_f64).collect())
                .filter(|r: &Vec<f64>| r.len() == 4)
                .with_context(|| {
                    format!("{section}.{group} {name} is not [x, y, width, height]")
                })?;
            out.push((group.clone(), name.clone(), [r[0], r[1], r[2], r[3]]));
        }
    }
    Ok(out)
}

/// Derives every rectangle the record's pilot sections name from the design.
pub fn derive(pilot: &Pilot, record: &Value, figcraft: &mut impl FigCraft) -> Result<Derivation> {
    let mut problems = Vec::new();
    let mut steps = vec![get(pilot.frame), get(pilot.panel)];
    steps.extend(pilot.sections.iter().map(|&(_, id)| get(id)));
    let found = figcraft.run(&steps)?;
    let frame = bounds(&found[0]);
    let panel = bounds(&found[1]);
    if frame.is_none() {
        problems.push(format!("the 16:9 frame (node {}) is missing", pilot.frame));
    }
    if panel.is_none() {
        problems.push(format!("the 16:9 panel (node {}) is missing", pilot.panel));
    }
    // Each section present in the design and the record, with its page place.
    let mut sections = Vec::new();
    for (&(section, id), node) in pilot.sections.iter().zip(&found[2..]) {
        if !record[section].is_object() {
            problems.push(format!("{section}: the record has no such section"));
        } else if let Some(place) = bounds(node) {
            sections.push((section, id, place, entries(section, record)?));
        } else {
            problems.push(format!("{section}: its panel frame (node {id}) is missing"));
        }
    }
    let (Some(frame), Some(panel)) = (frame, panel) else {
        return Ok(Derivation {
            frame: None,
            parts: Vec::new(),
            problems,
        });
    };

    // FigCraft finds names as case-insensitive substrings: collect every
    // candidate, then keep exact names.
    let finds: Vec<Value> = sections
        .iter()
        .flat_map(|(_, id, _, entries)| {
            entries.iter().map(move |(_, name, _)| {
                json!({"command": "node.find", "params": {"root": id.to_string(), "name": name, "limit": 10000}})
            })
        })
        .collect();
    let candidates = figcraft.run(&finds)?;
    let ids: Vec<Vec<u64>> = candidates
        .iter()
        .map(|c| {
            c["ids"]
                .as_array()
                .map(|ids| ids.iter().filter_map(Value::as_u64).collect())
                .unwrap_or_default()
        })
        .collect();
    let all: Vec<u64> = ids.iter().flatten().copied().collect();
    let nodes = figcraft.run(&all.iter().map(|&id| get(id)).collect::<Vec<_>>())?;
    let node = |id: u64| &nodes[all.iter().position(|&n| n == id).expect("fetched")];

    let mut parts = Vec::new();
    let mut ids = ids.into_iter();
    for (section, id, place, entries) in sections {
        let dx = panel[0] - frame[0] - place[0];
        let dy = panel[1] - frame[1] - place[1];
        for (group, name, recorded) in entries {
            let named: Vec<&Value> = ids
                .next()
                .expect("one find per entry")
                .into_iter()
                .map(node)
                .filter(|n| n["name"].as_str() == Some(name.as_str()))
                .collect();
            let derived = match named[..] {
                [] => Err(format!("missing: no node named '{name}' in node {id}")),
                [n] => bounds(n)
                    .map(|[x, y, w, h]| [round(x + dx), round(y + dy), round(w), round(h)])
                    .ok_or_else(|| format!("node {} has no absoluteBounds", n["id"])),
                _ => Err(format!(
                    "ambiguous: {} nodes named '{name}' in node {id}",
                    named.len()
                )),
            };
            parts.push(Part {
                section: section.to_owned(),
                group,
                name,
                recorded,
                derived,
            });
        }
    }
    Ok(Derivation {
        frame: Some([frame[2], frame[3]]),
        parts,
        problems,
    })
}

/// Checks the record's pilot sections against the design. The record and the
/// design are only read.
pub fn check(pilot: &Pilot, record: &Value, figcraft: &mut impl FigCraft) -> Result<Report> {
    let derivation = derive(pilot, record, figcraft)?;
    let mut problems = derivation.problems;
    if let Some([width, height]) = derivation.frame {
        let recorded: Vec<i64> = record["frame"]
            .as_array()
            .map(|f| f.iter().filter_map(Value::as_f64).map(hundredths).collect())
            .unwrap_or_default();
        if recorded != [hundredths(width), hundredths(height)] {
            problems.push(format!(
                "frame: the record gives {}, FigCraft's 16:9 frame (node {}) is [{width}, {height}]",
                record["frame"], pilot.frame
            ));
        }
    }
    let mut mismatched = 0;
    for part in &derivation.parts {
        let recorded = part.recorded;
        let problem = match part.derived {
            Err(_) => part.unfound(),
            Ok(derived) => (recorded.map(hundredths) != derived.map(hundredths)).then(|| {
                format!(
                    "{}: stale: the record gives {recorded:?}, FigCraft gives {derived:?}",
                    part.place()
                )
            }),
        };
        if let Some(problem) = problem {
            mismatched += 1;
            problems.push(problem);
        }
    }
    Ok(Report {
        rectangles: derivation.parts.len(),
        mismatched,
        problems,
    })
}

/// The installed `figcraft-cli`, inspecting one saved design read-only.
pub struct Cli {
    source: PathBuf,
    version: String,
}

impl Cli {
    /// Refuses a missing design, a nonzero `figcraft-cli --version` exit,
    /// malformed version output, or a version below [`MIN_FIGCRAFT_VERSION`].
    pub fn new(source: &Path) -> Result<Cli> {
        let source = source
            .canonicalize()
            .with_context(|| format!("cannot read the design {}", source.display()))?;
        let version = Command::new("figcraft-cli")
            .arg("--version")
            .output()
            .context("cannot run figcraft-cli; install it as docs/agents/art-tools.md says")?;
        if !version.status.success() {
            bail!(
                "figcraft-cli --version failed: {}",
                String::from_utf8_lossy(&version.stderr).trim()
            );
        }
        let version = check_version(&String::from_utf8_lossy(&version.stdout))?;
        Ok(Cli { source, version })
    }

    /// The `figcraft-cli --version` string detected when this client opened.
    pub fn version(&self) -> &str {
        &self.version
    }
}

impl FigCraft for Cli {
    fn run(&mut self, steps: &[Value]) -> Result<Vec<Value>> {
        if steps.is_empty() {
            return Ok(Vec::new());
        }
        let scratch = tempfile::tempdir()?;
        let script = scratch.path().join("inspect.json");
        std::fs::write(&script, serde_json::to_vec(steps)?)?;
        let design = self.source.parent().context("the design has no folder")?;
        // Read-only: both read roots, no write root and no `--out`. Built-in
        // fonts only, so text bounds do not depend on the machine's fonts.
        let output = Command::new("figcraft-cli")
            .arg("run")
            .arg("--no-system-fonts")
            .arg("--automation-read-root")
            .arg(design)
            .arg("--automation-read-root")
            .arg(scratch.path())
            .arg("--in")
            .arg(&self.source)
            .arg(&script)
            .output()
            .context("cannot run figcraft-cli")?;
        if !output.status.success() {
            bail!(
                "{} failed on {}: {}",
                self.version,
                self.source.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        let results: Vec<Value> = String::from_utf8(output.stdout)?
            .lines()
            .map(|line| {
                let step: Value = serde_json::from_str(line).with_context(|| {
                    format!("{} returned non-JSON step output: {line}", self.version)
                })?;
                if step["ok"] != true {
                    bail!("{} step failed: {line}", self.version);
                }
                Ok(step["result"].clone())
            })
            .collect::<Result<_>>()?;
        if results.len() != steps.len() {
            bail!(
                "{} answered {} of {} steps",
                self.version,
                results.len(),
                steps.len()
            );
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests;
