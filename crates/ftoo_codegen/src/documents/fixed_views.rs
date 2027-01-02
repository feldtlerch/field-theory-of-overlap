//! Fixed projections for the document planner. Cells retain source spelling pending
//! checked inline admission (including dimensions, math, citations and tag runs).
//! Restrict extraction to reviewed bytes: a balanced group alone admits no prose.
//! Hashes cover declarations and support. Body files are decoded at economics sites.
#![cfg_attr(not(test), allow(dead_code))]

use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

type Context = &'static str;
type Checked<T> = Result<T, Refusal>;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    Located(Context, Box<Self>),
    ChangedPin(Context),
    Parse(Context),
    CountMismatch(Context),
    DuplicateKey(String),
    MissingRow(Context),
    InvalidJoin(String),
    InvalidOrder(Context),
    UnexpectedToken(Context),
}
use Refusal::{
    ChangedPin, CountMismatch, DuplicateKey, InvalidJoin, InvalidOrder, Located, MissingRow, Parse,
    UnexpectedToken,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Syntax {
    Expl3,
    Ordinary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cell {
    pub raw: String,
    pub syntax: Syntax,
}

fn ordinary(raw: &str) -> Cell {
    Cell {
        raw: raw.to_owned(),
        syntax: Syntax::Ordinary,
    }
}
fn expl(raw: &str) -> Cell {
    Cell {
        raw: raw.to_owned(),
        syntax: Syntax::Expl3,
    }
}

const PARTS: &[Context] = &[
    "documents/paper/parts/front.tex",
    "documents/paper/parts/partA.tex",
    "documents/paper/parts/partB.tex",
    "documents/paper/parts/gateways.tex",
    "documents/paper/parts/partC.tex",
    "documents/paper/parts/partD.tex",
    "documents/paper/parts/partE.tex",
    "documents/paper/parts/partF.tex",
    "documents/paper/parts/partG.tex",
    "documents/paper/parts/coda.tex",
];
const APPENDIX: Context = "documents/paper/parts/appendices.tex";
const PART_START: usize = 5;
const PART_END: usize = PART_START + PARTS.len();

const INPUTS: &[(Context, Context)] = &[
    (
        "documents/paper/data/ftoo_registers.tex",
        "79d0204a478905020e7d76dc5021b29e5d9b0575daba44f477b5db63be926360",
    ),
    (
        "documents/paper/data/ftoo_index.tex",
        "f140c6545b660535f0abb3c31b27c96d4a61fb8b662a5c29b8ac7e2e08146f73",
    ),
    (
        "documents/paper/data/ftoo_manifest.tex",
        "89df3a0db1d91b38b3b9bef4020c8987c7d882372ab8189f39320a2848fff378",
    ),
    (
        "documents/paper/ftoo_typed_tools.tex",
        "3d1ddc89bd5565b61ce44d926d2961290789bdbea7e056732e4a54a3e0102a57",
    ),
    (
        "documents/paper/econ_membrane.tex",
        "121ff6fab50cc019885e3325a10b58d670b1394ec23134941f2ff88bb28b3aa4",
    ),
    (
        "documents/paper-build/sources.tsv",
        "e3fa37f59b91c9d640737b309e7dcbd72e532fd29d998f6841b0ef117ea111fd",
    ),
    (
        "documents/paper-build/compat.tex",
        "c04b14fc4cf89dd6f3844a0f4b1674698128dc147348fab31ccc3d79cdd33823",
    ),
    (
        "documents/paper-build/reader-hooks.tex",
        "4ca1933463ce9b907b88d2158250f2addb33c9ad1888b0c706d9588e46cdf385",
    ),
];

#[derive(Debug)]
pub(crate) struct Table<T> {
    pub key: Context,
    pub caption: Cell,
    pub header: Vec<Cell>,
    pub rows: Vec<T>,
}

#[derive(Debug)]
pub(crate) struct Constant {
    pub key: Cell,
    pub status: Cell,
    pub dimension: Cell,
    pub trades: Cell,
    pub site: Cell,
    pub generate_anchor: bool,
}

#[derive(Debug)]
pub(crate) struct Evidence {
    pub key: Cell,
    pub back_edge: (Cell, Cell),
    pub warrants: Cell,
    pub reading: Cell,
}

#[derive(Debug)]
pub(crate) struct Contribution {
    pub departure: Cell,
    pub tag: Cell,
    pub onref: Cell,
    pub cites: Vec<Cell>,
    pub stopsat: Cell,
    pub origin: String,
    pub anchor: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Register {
    pub name: Cell,
    pub rows: Vec<[Cell; 3]>,
}

pub(crate) type RegisterLedgerView = Table<Constant>;
pub(crate) type EvidenceTableView = Table<Evidence>;
pub(crate) type BranchTableView = Table<[Cell; 4]>;
pub(crate) type EmptyRulingsView = Table<[Cell; 3]>;
pub(crate) type EmptyEquivalencesView = Table<[Cell; 3]>;
pub(crate) type ConcordanceView = Table<Contribution>;

#[derive(Debug)]
pub(crate) struct NamespaceIndexView {
    pub introduction: Cell,
    pub absent: Cell,
    pub header: Vec<Cell>,
    pub groups: Vec<Register>,
}

#[derive(Debug)]
pub(crate) struct FixedViews {
    pub ledger: RegisterLedgerView,
    pub evidence: EvidenceTableView,
    pub branches: BranchTableView,
    pub rulings: EmptyRulingsView,
    pub equivalences: EmptyEquivalencesView,
    pub concordance: ConcordanceView,
    pub index: NamespaceIndexView,
    pub chosen_branch: Cell,
    pub skipped: Vec<[Cell; 2]>,
    pub skip_note: Cell,
}

/// Supply every planned economics inclusion once with its physical slot id.
/// The source marker binds the slot, while the checked plan owns the tag.
pub(crate) struct NativeEconRow<'a> {
    pub origin: &'a str,
    pub departure: &'a str,
    pub tag: &'a str,
    pub onref: &'a str,
    pub cites: &'a [&'a str],
    pub stopsat: &'a str,
}

fn uncomment(input: &str) -> String {
    let mut clean = String::new();
    for line in input.split_inclusive('\n') {
        let mut escaped = false;
        for token in line.chars() {
            if token == '%' && !escaped {
                break;
            }
            clean.push(token);
            escaped = token == '\\' && !escaped;
        }
    }
    clean
}

fn finish(rest: &str, item: Context) -> Checked<()> {
    if rest.trim().is_empty() {
        Ok(())
    } else {
        Err(UnexpectedToken(item))
    }
}

fn group<'a>(input: &mut &'a str) -> Checked<&'a str> {
    let body = input
        .trim_start()
        .strip_prefix('{')
        .ok_or(Parse("missing argument"))?;
    let mut depth = 1_usize;
    for (offset, token) in body.char_indices() {
        match token {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => continue,
        }
        if depth == 0 {
            *input = &body[offset + 1..];
            return nonempty(body[..offset].trim());
        }
    }
    Err(Parse("unterminated argument"))
}

fn nonempty(value: &str) -> Checked<&str> {
    if value.is_empty() {
        return Err(Parse("empty field"));
    }
    Ok(value)
}

fn between<'a>(input: &'a str, start: &str, end: &str) -> Checked<&'a str> {
    let (_, tail) = input.split_once(start).ok_or(Parse("missing start"))?;
    let (value, _) = tail.split_once(end).ok_or(Parse("missing end"))?;
    nonempty(value.trim())
}

fn repeated_headers(input: &str, syntax: Syntax, width: usize) -> Checked<Vec<Cell>> {
    let (prefix, rest) = input.split_once("\\toprule").ok_or(Parse("first rule"))?;
    if prefix.contains("\\midrule") {
        return Err(Parse("early header rule"));
    }
    let (first, rest) = rest.split_once("\\midrule").ok_or(Parse("header rule"))?;
    let Some(rest) = rest
        .trim_start()
        .strip_prefix("\\endfirsthead")
        .and_then(|s| s.trim_start().strip_prefix("\\toprule"))
    else {
        return Err(Parse("repeated head opening"));
    };
    let (repeat, rest) = rest.split_once("\\midrule").ok_or(Parse("repeat rule"))?;
    if repeat.trim() != first.trim() {
        return Err(Parse("changed repeated head"));
    }
    if !rest
        .trim_start()
        .strip_prefix("\\endhead")
        .and_then(|s| s.trim_start().strip_prefix("\\bottomrule"))
        .is_some_and(|s| s.trim_start().starts_with("\\endfoot"))
    {
        return Err(Parse("table footer"));
    }
    headers(input, syntax, width)
}

fn headers(input: &str, syntax: Syntax, width: usize) -> Checked<Vec<Cell>> {
    let cells: Vec<_> = between(input, "\\toprule", "\\midrule")?
        .trim()
        .strip_suffix("\\\\")
        .ok_or(Parse("header terminator"))?
        .split('&')
        .map(|s| Cell {
            raw: s.trim().to_owned(),
            syntax,
        })
        .collect();
    if cells.len() != width || cells.iter().any(|cell| cell.raw.is_empty()) {
        return Err(CountMismatch("header columns"));
    }
    Ok(cells)
}

fn table<T>(definition: &str, key: Context, rows: Vec<T>, width: usize) -> Checked<Table<T>> {
    let syntax = if key == "tbl:log:concordance" {
        Syntax::Ordinary
    } else {
        Syntax::Expl3
    };
    let body = definition.split_once("\\caption").ok_or(MissingRow(key))?.1;
    let (mut body, _) = body.split_once("\\end{xltabular}").ok_or(Parse(key))?;
    if body.contains("\\caption") {
        return Err(DuplicateKey(key.into()));
    }
    let raw = group(&mut body)?
        .split_once("\\ftootagsep")
        .ok_or(Parse(key))?
        .0
        .trim()
        .to_owned();
    Ok(Table {
        key,
        caption: Cell { raw, syntax },
        header: repeated_headers(body, syntax, width)?,
        rows,
    })
}

fn property<'a>(manifest: &'a str, name: &str, key: &str) -> Checked<&'a str> {
    let prefix = format!("\\prop_gput:Nnn \\g_ftoo_evidence_{name}_prop {{ {key} }} ");
    let mut entries = manifest
        .lines()
        .filter_map(|line| line.strip_prefix(&prefix));
    let mut first = entries.next().ok_or_else(|| InvalidJoin(key.to_owned()))?;
    if entries.any(|entry| entry != first) {
        return Err(InvalidJoin(key.to_owned()));
    }
    let value = group(&mut first)?;
    finish(first, "evidence binding")?;
    Ok(value)
}

#[derive(Default)]
struct Declarations {
    constants: Vec<Constant>,
    evidence: Vec<Evidence>,
    branches: Vec<[Cell; 4]>,
    chosen: Option<Cell>,
    skipped: Vec<[Cell; 2]>,
}

fn inventory(actual: usize, expected: usize, item: Context) -> Checked<()> {
    match actual.cmp(&expected) {
        std::cmp::Ordering::Less => Err(MissingRow(item)),
        std::cmp::Ordering::Greater => Err(CountMismatch(item)),
        std::cmp::Ordering::Equal => Ok(()),
    }
}

fn evidence_row(manifest: &str, key: &str, reading: &str) -> Checked<Evidence> {
    let source = property(manifest, "source", key)?;
    let target = property(manifest, "target", key)?;
    if !source.starts_with("sem:")
        || !target.starts_with("sem:claim:")
        || source == target
        || !manifest.contains(&format!(
            "\\g_ftoo_all_edges_seq {{ {{ {target} }} {{ warranted-by }} {{ {source} }} }}"
        ))
    {
        return Err(InvalidJoin(key.into()));
    }

    Ok(Evidence {
        key: expl(key),
        back_edge: (expl(source), expl(target)),
        warrants: expl(property(manifest, "force", key)?),
        reading: expl(reading),
    })
}

fn check_declarations(clean: &str) -> Checked<()> {
    if clean.contains("alias-of") || clean.contains("\\PostRuling") {
        return Err(UnexpectedToken("empty tables"));
    }
    if clean.lines().any(|line| {
        line.len() != line.trim_start().len()
            && [
                "\\PostConstant",
                "\\HoldConstant",
                "\\PostEvidence",
                "\\PostBranchBreakage",
            ]
            .iter()
            .any(|cmd| line.trim_start().starts_with(cmd))
    }) {
        return Err(UnexpectedToken("register indentation"));
    }
    Ok(())
}

fn record_skipped(args: &mut &str, out: &mut Declarations) -> Checked<()> {
    let name = group(args)?;
    group(args)?;
    let options = group(args)?;
    group(args)?;
    if let Some((_, mut list)) = options.split_once("branches=") {
        let branches = group(&mut list)?;
        let selected = out.chosen.as_ref().ok_or(MissingRow("branch"))?;
        if !branches.split(',').any(|b| b.trim() == selected.raw) {
            out.skipped.push([expl(name), expl(branches)]);
        }
    }
    Ok(())
}

fn registers(input: &str, manifest: &str) -> Checked<Declarations> {
    let mut out = Declarations::default();
    let mut keys = BTreeSet::new();
    let clean = uncomment(input);
    check_declarations(&clean)?;
    let mut rest = clean.trim_start_matches('\n');
    while !rest.trim().is_empty() {
        let command_line = rest
            .strip_prefix('\\')
            .ok_or(UnexpectedToken("register indentation"))?;
        let (declaration, next) = command_line
            .split_once("\n\\")
            .map_or((command_line, ""), |(value, _)| {
                (value, &command_line[value.len() + 1..])
            });
        rest = next;
        let (command, mut args) = declaration.split_at(
            declaration
                .find(['{', '[', '\n'])
                .ok_or(Parse("register arguments"))?,
        );
        match command {
            "PostConstant" | "HoldConstant" => {
                let generate_anchor = args.starts_with("[generate]");
                args = args.strip_prefix("[generate]").unwrap_or(args);
                let key = group(&mut args)?;
                if !keys.insert(key) {
                    return Err(DuplicateKey(key.into()));
                }
                out.constants.push(Constant {
                    key: expl(key),
                    status: expl(if command == "PostConstant" {
                        "posted"
                    } else {
                        "held"
                    }),
                    dimension: expl(group(&mut args)?),
                    trades: expl(group(&mut args)?),
                    site: expl(group(&mut args)?),
                    generate_anchor,
                });
            }
            "PostEvidence" => {
                let key = group(&mut args)?;
                if !keys.insert(key) {
                    return Err(DuplicateKey(key.into()));
                }
                out.evidence
                    .push(evidence_row(manifest, key, group(&mut args)?)?);
            }
            "PostBranchBreakage" => out.branches.push([
                expl(group(&mut args)?),
                expl(group(&mut args)?),
                expl(group(&mut args)?),
                expl(group(&mut args)?),
            ]),
            "FtooBranch" => {
                let chosen = group(&mut args)?;
                if !matches!(chosen, "stochastic" | "geometric" | "scalar")
                    || out.chosen.replace(expl(chosen)).is_some()
                {
                    return Err(Parse("chosen branch"));
                }
            }
            "DeclareQuantity" => {
                record_skipped(&mut args, &mut out)?;
            }
            "DeclareMetricPair" => {
                group(&mut args)?;
            }
            "RegisterVariance" => {
                group(&mut args)?;
                group(&mut args)?;
            }
            _ => return Err(UnexpectedToken("register declaration")),
        }
        finish(args, "register arguments")?;
    }
    inventory(out.constants.len(), 13, "constants")?;
    inventory(
        out.constants
            .iter()
            .filter(|row| row.status.raw == "posted")
            .count(),
        12,
        "posted",
    )?;
    inventory(out.evidence.len(), 6, "evidence")?;
    inventory(out.branches.len(), 5, "branches")?;
    out.constants.sort_by(|a, b| {
        (a.status.raw == "held", &a.key.raw).cmp(&(b.status.raw == "held", &b.key.raw))
    });
    Ok(out)
}

fn spacing(tail: &str, context: Context) -> Checked<()> {
    if tail
        .lines()
        .map(str::trim)
        .all(|line| matches!(line, "" | "\\addlinespace" | "\\addlinespace[2pt]"))
    {
        Ok(())
    } else {
        Err(UnexpectedToken(context))
    }
}

fn index(input: &str) -> Checked<NamespaceIndexView> {
    let mut groups = Vec::new();
    let mut keys = BTreeSet::new();
    let mut prior = "";
    let absent = between(input, "\\textit{\\small ", "}")?;
    if absent != "not~written" || !input.contains("\\textit{not written}") {
        return Err(Parse("index absence"));
    }
    let body = input
        .trim_end()
        .strip_suffix("\\endgroup")
        .and_then(|tail| tail.trim_end().strip_suffix("\\end{xltabular}"))
        .ok_or(UnexpectedToken("index closing"))?;
    let (_, entries) = body.split_once("\\endfoot").ok_or(Parse("index footer"))?;
    let (prefix, _) = entries
        .split_once("\\ftooindexregister{")
        .ok_or(Parse("index groups"))?;
    spacing(prefix, "index prefix")?;
    for mut section in entries.split("\\ftooindexregister{").skip(1) {
        let name;
        (name, section) = section.split_once('}').ok_or(Parse("register name"))?;
        let count = group(&mut section)?
            .parse::<usize>()
            .map_err(|_| Parse("register size"))?;
        let mut rows = Vec::new();
        let mut records = section.split("\\ftooindexrow");
        spacing(records.next().unwrap_or(""), "index header")?;
        for mut row in records {
            let key = group(&mut row)?;
            if !keys.insert(key) {
                return Err(DuplicateKey(key.into()));
            }
            if key.split_once(':').map(|pair| pair.0) != Some(name) {
                return Err(InvalidJoin(key.into()));
            }
            if key <= prior {
                return Err(InvalidOrder("index"));
            }
            prior = key;
            rows.push([
                ordinary(key),
                ordinary(group(&mut row)?),
                ordinary(group(&mut row)?),
            ]);
            spacing(row, "index row")?;
        }
        inventory(rows.len(), count, "index rows")?;
        groups.push(Register {
            name: ordinary(name),
            rows,
        });
    }
    inventory(groups.len(), 29, "index groups")?;
    inventory(keys.len(), 329, "index rows")?;
    Ok(NamespaceIndexView {
        groups,
        header: repeated_headers(input, Syntax::Ordinary, 4)?,
        introduction: ordinary(between(input, "\\noindent", "\\begingroup")?),
        absent: expl(absent),
    })
}
fn option_field<'a>(options: &mut &'a str, name: &str) -> Checked<&'a str> {
    let mut rest = options
        .trim_start()
        .strip_prefix(name)
        .ok_or(Parse("missing economics field"))?;
    let value = if rest.starts_with('{') {
        group(&mut rest)?
    } else {
        let (value, tail) = rest.split_once(',').ok_or(Parse("missing separator"))?;
        *options = tail;
        return nonempty(value.trim());
    };
    *options = rest.strip_prefix(',').unwrap_or(rest);
    Ok(value)
}

fn contribution(mut options: &str, path: Context) -> Checked<Contribution> {
    let tag = option_field(&mut options, "label=")?;
    option_field(&mut options, "title=")?;
    let onref = option_field(&mut options, "ref=")?;
    let cites = option_field(&mut options, "cites=")?
        .split(',')
        .map(str::trim)
        .map(nonempty)
        .map(|key| key.map(ordinary))
        .collect::<Checked<Vec<_>>>()?;
    let departure = option_field(&mut options, "departs=")?;
    let stopsat = option_field(&mut options, "stopsat=")?;
    if !options.trim().is_empty() {
        return Err(UnexpectedToken("economics options"));
    }

    Ok(Contribution {
        departure: ordinary(departure),
        tag: ordinary(tag),
        onref: ordinary(onref),
        cites,
        stopsat: ordinary(stopsat),
        anchor: None,
        origin: path.into(),
    })
}

fn native_row(row: &NativeEconRow<'_>) -> Checked<Contribution> {
    if row.cites.is_empty() {
        return Err(MissingRow("native citations"));
    }
    Ok(Contribution {
        tag: ordinary(nonempty(row.tag)?),
        departure: ordinary(nonempty(row.departure)?),
        onref: ordinary(nonempty(row.onref)?),
        cites: row
            .cites
            .iter()
            .map(|key| nonempty(key).map(ordinary))
            .collect::<Checked<_>>()?,
        stopsat: ordinary(nonempty(row.stopsat)?),
        origin: row.origin.into(),
        anchor: None,
    })
}

fn decode_part(
    path: Context,
    part: &str,
    native: &[NativeEconRow<'_>],
    origins: &mut BTreeSet<String>,
    rows: &mut Vec<Contribution>,
) -> Checked<()> {
    let mut options = String::new();
    for line in part.lines() {
        if let Some(id) = line.strip_prefix("% generated: ")
            && let Some(row) = native.iter().find(|row| row.origin == id)
        {
            if !origins.insert(id.into()) {
                return Err(DuplicateKey(id.into()));
            }
            rows.push(native_row(row)?);
            continue;
        }
        let clean = uncomment(line);
        let text = if options.is_empty() {
            let Some((_, tail)) = clean.split_once("\\begin{econ}[") else {
                continue;
            };
            tail
        } else {
            clean.as_str()
        };
        if let Some((fields, tail)) = text.split_once(']') {
            finish(tail, "economics arguments")?;
            options.push_str(fields);
            rows.push(contribution(&options, path)?);
            options.clear();
        } else {
            options.push_str(text);
            if clean.len() == line.len() {
                options.push('\n');
            }
        }
    }
    finish(&options, "economics options")?;
    Ok(())
}

fn concordance(
    sources: &[&str],
    native: &[NativeEconRow<'_>],
    namespace: &NamespaceIndexView,
) -> Checked<Vec<Contribution>> {
    let appendix = uncomment(sources[PART_END + 3]);
    if appendix.contains("\\begin{econ}") {
        return Err(located(APPENDIX, UnexpectedToken("appendix economics")));
    }
    let mut rows = Vec::new();
    let mut origins = BTreeSet::new();
    let mut tags = BTreeSet::new();
    let mut departures = BTreeSet::new();
    for (&path, part) in PARTS.iter().zip(&sources[PART_START..PART_END]) {
        if !sources[PART_END].lines().any(|line| line == path) {
            return Err(located(INPUTS[5].0, MissingRow(path)));
        }
        let start = rows.len();
        decode_part(path, part, native, &mut origins, &mut rows)
            .map_err(|error| located(path, error))?;
        let local = &rows[start..];
        let wanted = match path {
            "documents/paper/parts/partA.tex" => 9,
            "documents/paper/parts/partB.tex" => 7,
            "documents/paper/parts/partC.tex" => 4,
            "documents/paper/parts/partD.tex" => 5,
            "documents/paper/parts/front.tex"
            | "documents/paper/parts/partE.tex"
            | "documents/paper/parts/coda.tex" => 1,
            _ => 2,
        };
        inventory(local.len(), wanted, "economics").map_err(|error| located(path, error))?;
        for entry in local {
            let tag = &entry.tag.raw;
            if !tags.insert(tag.clone()) {
                return Err(located(path, DuplicateKey(tag.clone())));
            }
            let departure = format!("d:{}", entry.departure.raw);
            for key in [tag, &departure] {
                if !namespace
                    .groups
                    .iter()
                    .flat_map(|group| &group.rows)
                    .any(|record| &record[0].raw == key)
                {
                    return Err(located(path, InvalidJoin(key.clone())));
                }
            }
            departures.insert(departure);
        }
    }
    inventory(origins.len(), native.len(), "native origins")?;
    inventory(rows.len(), 34, "economics")?;
    for (register, actual) in [("d", departures), ("e", tags)] {
        let expected = namespace
            .groups
            .iter()
            .find(|g| g.name.raw == register)
            .ok_or(MissingRow("economics register"))?
            .rows
            .iter()
            .map(|row| row[0].raw.clone())
            .collect::<BTreeSet<_>>();
        if let Some(bad) = actual.symmetric_difference(&expected).next() {
            return Err(InvalidJoin(bad.clone()));
        }
    }
    rows.sort_by(|a, b| a.departure.raw.cmp(&b.departure.raw));
    let mut previous = None;
    for row in &mut rows {
        if previous != Some(&row.departure.raw) {
            row.anchor = Some(format!("d:{}", row.departure.raw));
            previous = Some(&row.departure.raw);
        }
    }
    Ok(rows)
}

pub(crate) fn paths() -> impl Iterator<Item = Context> {
    INPUTS[..PART_START]
        .iter()
        .map(|entry| entry.0)
        .chain(PARTS.iter().copied())
        .chain(INPUTS[PART_START..].iter().map(|entry| entry.0))
        .chain(std::iter::once(APPENDIX))
}

fn verify_pins(sources: &[&str]) -> Checked<()> {
    inventory(sources.len(), paths().count(), "files")?;
    let pinned = sources[..PART_START]
        .iter()
        .chain(&sources[PART_END..PART_END + 3]);
    for ((path, digest), input) in INPUTS.iter().zip(pinned) {
        if crate::hex(&Sha256::digest(input.as_bytes())) != *digest {
            return Err(ChangedPin(path));
        }
    }
    Ok(())
}

fn located(path: Context, fault: Refusal) -> Refusal {
    match fault {
        Located(..) => fault,
        _ => Located(path, Box::new(fault)),
    }
}

pub(crate) fn load(sources: &[&str], native: &[NativeEconRow<'_>]) -> Checked<FixedViews> {
    verify_pins(sources)?;
    parse_views(sources, native)
}

fn parse_views(sources: &[&str], native: &[NativeEconRow<'_>]) -> Checked<FixedViews> {
    decode_views(sources, native).map_err(|error| located(INPUTS[3].0, error))
}

fn decode_views(sources: &[&str], native: &[NativeEconRow<'_>]) -> Checked<FixedViews> {
    inventory(sources.len(), paths().count(), "files")?;
    let declarations = registers(sources[0], sources[2]).map_err(|error| {
        let path = if matches!(error, InvalidJoin(_)) {
            INPUTS[2].0
        } else {
            INPUTS[0].0
        };
        Located(path, Box::new(error))
    })?;
    let clean = uncomment(sources[1]);
    let index = index(&clean).map_err(|error| Located(INPUTS[1].0, Box::new(error)))?;
    let tools = uncomment(sources[3]);
    let membrane = uncomment(sources[4]);
    let definition = |name: &str| {
        tools
            .split_once(name)
            .map(|p| p.1)
            .ok_or(Parse("table generator"))
    };
    let skip_note = between(
        &tools,
        "\\seq_if_empty:NF \\g__ftoo_branchskip_seq",
        "\\par\n      }",
    )
    .map_err(|_| MissingRow("branch note"))?;
    if !skip_note.contains("Chosen~branch:") || !skip_note.contains("g__ftoo_branchskip_seq") {
        return Err(MissingRow("branch note"));
    }
    Ok(FixedViews {
        chosen_branch: declarations.chosen.ok_or(MissingRow("branch"))?,
        skipped: declarations.skipped,
        skip_note: expl(skip_note),
        ledger: table(
            definition("\\GenerateLedger")?,
            "tbl:ledger",
            declarations.constants,
            5,
        )?,
        evidence: table(
            definition("\\GenerateEvidence")?,
            "tbl:ev",
            declarations.evidence,
            4,
        )?,
        branches: table(
            definition("\\GenerateBranchLedger")?,
            "tbl:branches",
            declarations.branches,
            4,
        )?,
        rulings: table(definition("\\GenerateRulings")?, "tbl:rulings", vec![], 3)?,
        equivalences: table(
            definition("\\GenerateEquivalences")?,
            "tbl:equivalences",
            vec![],
            3,
        )?,
        concordance: table(
            membrane
                .split_once("\\GenerateConcordanceE")
                .ok_or_else(|| located(INPUTS[4].0, Parse("concordance generator")))?
                .1,
            "tbl:log:concordance",
            concordance(sources, native, &index).map_err(|error| located(INPUTS[4].0, error))?,
            3,
        )
        .map_err(|error| located(INPUTS[4].0, error))?,
        index,
    })
}

#[path = "table_probes.rs"]
pub(super) mod tables;

#[cfg(test)]
mod tests {
    use super::*;
    const POW: &str = "sec:corpus:8e206f3c5ca5e0d21c881780b70ae365ed3611cc177ade3c5c643f65c09ac9e1";
    const CAPABILITY: &str = "sec:coda:flourishing-pole";
    fn sources() -> Vec<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        paths()
            .map(|file| match file {
                "documents/paper/parts/partA.tex" => "units/fixtures/inline-087-partA-source.tex",
                other => other,
            })
            .map(|file| std::fs::read_to_string(root.join(file)).unwrap())
            .collect()
    }
    fn slices(files: &[String]) -> Vec<&str> {
        files.iter().map(String::as_str).collect()
    }

    #[test]
    fn support_required_089_legacy_projection() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let views = load(&slices(&sources()), &native()).unwrap();
        super::tables::screens::project(&root, &views, false, "086a");
    }

    fn native() -> [NativeEconRow<'static>; 2] {
        [
            NativeEconRow {
                origin: POW,
                departure: "flatten",
                tag: "e:pow",
                onref: "pr:span",
                cites: &["a:signaling"],
                stopsat: "one scalar credibility where the field splits burned stake, colour-span, and alignment",
            },
            NativeEconRow {
                origin: CAPABILITY,
                departure: "annex",
                tag: "e:capability",
                onref: "op:vmoral",
                cites: &["a:sencapability"],
                stopsat: "capability is wellbeing as freedom-to-achieve, a state; virtue-as-enlargement is the rate that moves it, the information welfarism discards",
            },
        ]
    }
    #[test]
    fn grid_targets_equal_labels_keep_their_destinations() {
        use crate::documents::{
            display::{
                Content::{Link, Text},
                Grid,
            },
            html, html_recovery, markdown,
        };
        let grid = Grid::new(
            "table-5",
            "A ledger",
            "ll",
            vec![Text(String::new()), Text("Site".into())],
            vec![
                vec![Link("same".into(), "#first".into()), Text("a".into())],
                vec![Link("same".into(), "#later".into()), Text("b".into())],
            ],
        )
        .unwrap();
        let mut html_source = String::new();
        html::serialize(&html::grid(&grid), &mut html_source);
        let md = markdown::grid(&grid).unwrap();
        for (i, source) in [html_source, md].iter().enumerate() {
            let accepts = |input: &str| {
                if i == 0 {
                    html_recovery::library_fragment(input)
                        .is_some_and(|node| html_recovery::recover_grid(&node, &grid))
                } else {
                    markdown::recover_grid(&grid, input).is_some()
                }
            };
            assert!(accepts(source));
            if i == 1 {
                for changed in [
                    source.replace("[same]", "[s&#097;me]"),
                    source.replace("[same]", "[sa|me]"),
                    source.replace("[same]", "[**same**]"),
                    source.replace("|  |", "| <!-- id --> |"),
                ] {
                    assert_ne!(&changed, source);
                    assert!(!accepts(&changed));
                }
            }
            let swapped = source
                .replace("#first", "#tmp")
                .replace("#later", "#first")
                .replace("#tmp", "#later");
            assert!(!accepts(&swapped));
            assert!(!accepts(&source.replace("#first", "#later")));
        }
    }

    #[test]
    fn grid_targets_mutations() {
        use crate::documents::{
            display::{
                Content::{Group, Text},
                Grid,
            },
            html, html_recovery, latex, markdown,
        };
        let heads = || vec![Text("A".into()), Text("B".into())];
        let make = |rows| Grid::new("table-3", "Checked readings", "ll", heads(), rows);
        let grid = make(vec![vec![Group("Kind".into())], heads(), heads()]).unwrap();
        assert!(markdown::grid(&grid).is_none());
        let padded = "<a id=\"table-3\"></a>\n\n**Checked readings**\n\n| A | B |\n| --- | --- |\n| **Kind** |  |\n| A | B |\n| A | B |";
        assert!(markdown::recover_grid(&grid, padded).is_none());
        let rectangle = make(vec![heads(), heads()]).unwrap();
        let md = markdown::grid(&rectangle).unwrap();
        let tex = latex::grid(&grid);
        let mut html_source = String::new();
        html::serialize(&html::grid(&grid), &mut html_source);
        assert!(markdown::recover_grid(&rectangle, &md).is_some());
        assert!(latex::recover_grid(&grid, &tex).is_some());
        for mutation in [
            md.replace("Checked readings", "Table 4"),
            md.replace("table-3", "table-4"),
            md.replace("| A | B |", "| B | A |"),
            md.replace(" --- ", " :--- "),
            md.replace("| A | B |", "| A | B | extra |"),
            format!("{md}\n| A | B |"),
            md.lines()
                .take(md.lines().count() - 1)
                .collect::<Vec<_>>()
                .join("\n"),
        ] {
            assert!(markdown::recover_grid(&rectangle, &mutation).is_none());
        }
        for mutation in [
            tex.replace("A & B", "B & A"),
            tex.replace("multicolumn{2}", "multicolumn{1}"),
            tex.replace("Checked readings", "Table 5"),
            tex.replace(r"\end{tabular}", r"\end{tabular}\end{table}"),
        ] {
            assert!(latex::recover_grid(&grid, &mutation).is_none());
        }
        for mutation in [
            html_source.replace("colspan=\"2\"", "colspan=\"1\""),
            html_source.replace("scope=\"col\"", "scope=\"row\""),
            html_source.replace("<tr>", "<tr data-row=\"0\">"),
            html_source.replace("table-3", "table-4"),
            html_source.replace("Checked readings", "Table 4"),
            html_source.replace("</tbody>", "<tr></tr></tbody>"),
        ] {
            assert_ne!(html_source, mutation);
            assert!(!html_recovery::recover_grid(
                &html_recovery::library_fragment(&mutation).unwrap(),
                &grid
            ));
        }
        assert!(make(vec![vec![Text("a|b".into()), Text("Cell".into())]]).is_none());
        assert!(make(vec![vec![Text(r"\alpha".into()), Text("Cell".into())]]).is_none());
        assert!(make(vec![vec![Group("span".into()), Text("Cell".into())]]).is_none());
        assert!(Grid::new("", "", "ll", vec![], vec![heads()]).is_some());
    }

    #[test]
    fn grid_targets_closed_profiles() {
        use crate::documents::{
            display::{Content::Text, Grid},
            latex,
        };
        let heads = || vec![Text("A".into()), Text("B".into())];
        assert!(Grid::new("table-1", "Table 1. Readings", "ll", heads(), vec![]).is_none());
        for value in ["a--b", "a---b", "a|b", r"a\vert b"] {
            assert!(
                Grid::new(
                    "sample",
                    "Readings",
                    "ll",
                    heads(),
                    vec![vec![Text(value.into()), Text("B".into())]]
                )
                .is_none()
            );
        }
        let grid = Grid::body(
            "ll",
            &[
                vec!["A".into(), "B".into()],
                vec!["50% done".into(), "D".into()],
            ],
        );
        let tex = latex::grid(&grid);
        assert!(latex::recover_grid(&grid, &tex).is_some());
        assert!(latex::recover_grid(&grid, &tex.replace(r"\%", "%")).is_none());
        assert!(grid.screen_admitted());
        assert!(!grid.forge_admitted());
    }

    #[test]
    fn grid_targets_disjoint_groups() {
        use crate::documents::{
            display::{
                Content::{Group, Text},
                Grid,
            },
            html, html_recovery,
        };
        let heads = || vec![Text("A".into()), Text("B".into())];
        let make = |caption: &str| {
            Grid::new(
                "table-1",
                caption,
                "ll",
                heads(),
                vec![
                    vec![Group("First".into())],
                    heads(),
                    vec![Group("Second".into())],
                    heads(),
                ],
            )
            .unwrap()
        };
        let grid = make("Readings");
        let mut source = String::new();
        html::serialize(&html::grid(&grid), &mut source);
        let accepts = |input: &str| {
            html_recovery::library_fragment(input)
                .is_some_and(|node| html_recovery::recover_grid(&node, &grid))
        };
        assert!(accepts(&source));
        for mutation in [
            source.replace("</tbody><tbody>", ""),
            source.replace("scope=\"rowgroup\"", "scope=\"col\""),
            source.replace("First", "Second"),
            source.replace("<tbody>", "<tbody><tr></tr>"),
        ] {
            assert_ne!(source, mutation);
            assert!(!accepts(&mutation));
        }
        assert_eq!(source.matches("<tbody>").count(), 2);
        assert!(source.contains("</tbody><tbody><tr><th colspan="));
        let leaked = make("sem:claim:occupancy");
        assert!(!leaked.screen_admitted());
    }

    #[test]
    fn grid_targets_registers() {
        let views = load(&slices(&sources()), &native()).unwrap();
        assert!(!crate::documents::plan::observing_fixture());
        let (html, md) = super::tables::candidates(&views);
        assert_eq!(html.matches("<table>").count(), 8);
        assert!(md.ends_with("|\n"));
        assert_eq!(html.matches("#page=").count(), 2);
    }

    #[test]
    fn fixed_inventory() {
        assert_eq!(paths().collect::<BTreeSet<_>>().len(), paths().count());
        let views = load(&slices(&sources()), &native()).unwrap();
        assert_eq!(views.ledger.header.len(), 5);
        assert_eq!(views.evidence.header.len(), 4);
        assert_eq!(views.concordance.header.len(), 3);
        assert_eq!(views.rulings.header.len(), 3);
        assert_eq!(views.equivalences.header.len(), 3);
        assert!(
            views
                .branches
                .rows
                .iter()
                .all(|row| row.len() == views.branches.header.len())
        );
        assert!(
            views
                .index
                .groups
                .iter()
                .flat_map(|group| &group.rows)
                .all(|row| row.len() + 1 == views.index.header.len())
        );
    }

    #[test]
    fn register_cells() {
        let views = load(&slices(&sources()), &native()).unwrap();
        assert_eq!(views.ledger.key, "tbl:ledger");
        assert_eq!(views.ledger.rows.len(), 13);
        let held = &views.ledger.rows[12];
        assert!(held.generate_anchor);
        assert!(held.dimension.raw.contains("\\Wnode"));
        assert_eq!(held.trades.raw, "the~held~weighting");
        assert_eq!(held.site.raw, "never~posted");
        assert!(
            views.ledger.rows[..12]
                .iter()
                .all(|row| row.status.raw == "posted")
        );
        assert_eq!(views.ledger.rows[12].key.raw, "c:lam");
        assert_eq!(views.evidence.rows.len(), 6);
        let edge = &views.evidence.rows[0];
        assert_eq!(edge.key.raw, "ev:decay-occ");
        assert_eq!(
            (edge.back_edge.0.raw.as_str(), edge.back_edge.1.raw.as_str()),
            ("sem:parameter:free-mean-decay-rate", "sem:claim:occupancy")
        );
        assert!(edge.warrants.raw.contains("APPLICABILITY"));
        assert!(edge.reading.raw.contains("wobble"));
        assert_eq!(views.branches.rows.len(), 5);
        assert!(views.branches.rows[0][0].raw.starts_with("eq:J:occ"));
        assert_eq!(views.rulings.rows.len(), 0);
        assert!(views.rulings.caption.raw.contains("not~smuggled"));
        assert_eq!(views.equivalences.rows.len(), 0);
        assert!(
            views
                .rulings
                .header
                .iter()
                .any(|cell| cell.raw.contains("ruling"))
        );
        assert!(
            views
                .equivalences
                .header
                .iter()
                .any(|cell| cell.raw.contains("claimant"))
        );
        assert!(views.index.introduction.raw.contains("329 tags"));
        assert_eq!(views.index.groups[0].name.raw, "J");
        assert_eq!(views.index.groups.len(), 29);
        assert_eq!(
            views
                .index
                .groups
                .iter()
                .map(|g| g.rows.len())
                .sum::<usize>(),
            329
        );
        assert_eq!(views.index.groups[0].rows[0][0].raw, "J:broker");
        assert!(
            views
                .index
                .header
                .iter()
                .any(|cell| cell.raw.contains("referent"))
        );
        assert_eq!(views.index.absent.raw, "not~written");
        assert!(views.concordance.caption.raw.contains("departure-spine"));

        assert_eq!(
            views.ledger.caption,
            expl("The~constants~ledger,~generated~from~the~registry")
        );
        assert_eq!(
            views.rulings.caption,
            expl(
                "The~rulings~register:~decisions~the~checker~forced,~shown,~
        not~smuggled"
            )
        );
        assert_eq!(
            views.evidence.caption,
            expl(
                "The~evidential~register:~every~back-edge~the~document~leans~on.~
        The~back-edge~and~warrant~force~are~GENERATED~from~the~recorded~
        evidence~links;~the~key~is~authored~and~roster-reconciled~against~
        them;~the~reading~is~authored"
            )
        );
    }

    #[test]
    fn protected_site_and_native_groups() {
        let views = load(&slices(&sources()), &native()).unwrap();
        let nu = views
            .ledger
            .rows
            .iter()
            .find(|row| row.key.raw == "c:nu")
            .unwrap();
        assert_eq!(
            nu.site,
            expl(
                "op:vmoral~---~⚠the~DIMENSION~is~typed~and~posted;~what~stays~open~is~the~
    CALIBRATION,~which~is~a~different~axis~and~is~recorded~separately.~
    Scheduled:~settled~by~measurement,~or~never"
            )
        );
        assert_eq!(views.evidence.rows[0].reading.syntax, Syntax::Expl3);
        assert_eq!(views.branches.rows[0][0].syntax, Syntax::Expl3);
        assert_eq!(
            views.branches.caption,
            expl(
                "The~branch-breakage~ledger:~sites~that~survive~only~under~
        some~branches"
            )
        );
        assert_eq!(
            views.equivalences.caption,
            expl("Posted~identity~claims~(alias-of~with~token-distinct~bodies)")
        );
        assert_eq!(views.chosen_branch.raw, "stochastic");
        assert!(views.skip_note.raw.contains("Chosen~branch"));
        assert_eq!(views.skipped.len(), 0);
        assert_eq!(views.concordance.caption.syntax, Syntax::Ordinary);
        let rows = views.concordance.rows;
        assert_eq!(rows.len(), 34);
        assert_eq!(rows.iter().filter(|row| row.anchor.is_some()).count(), 6);
        assert!(
            rows.windows(2)
                .all(|pair| pair[0].departure.raw <= pair[1].departure.raw)
        );
        let pow = rows.iter().find(|row| row.tag.raw == "e:pow").unwrap();
        assert_eq!(pow.origin, POW);
        assert_eq!(pow.onref.raw, "pr:span");
        assert_eq!(pow.cites[0].raw, "a:signaling");
        assert!(pow.stopsat.raw.contains("colour-span"));
        assert!(rows.iter().any(|row| row.tag.raw == "e:capability"));
    }

    #[test]
    fn pins_are_independent() {
        let mut files = sources();
        verify_pins(&slices(&files)).unwrap();
        files[16].push(' ');
        assert_eq!(verify_pins(&slices(&files)), Err(ChangedPin(INPUTS[6].0)));
    }

    fn refuses(number: usize, change: impl FnOnce(&str) -> String, expected: Refusal) {
        let mut files = sources();
        let mutated = change(&files[number]);
        assert_ne!(mutated, files[number]);
        files[number] = mutated;
        let path = paths().nth(number).unwrap();
        assert_eq!(
            parse_views(&slices(&files), &native()).unwrap_err(),
            Located(path, Box::new(expected))
        );
    }

    #[test]
    fn generator_head_and_rule_mutations() {
        for (from, to, fault) in [
            (r"\bottomrule", "", Parse("table footer")),
            (r"\endhead", r"\endhead \midrule", Parse("table footer")),
            (
                r"\endfirsthead",
                r"\endfirsthead \toprule",
                Parse("changed repeated head"),
            ),
            (
                r"\textbf{key}",
                r"\textbf{other}",
                Parse("changed repeated head"),
            ),
            (
                r"\caption{",
                r"\caption{Again}\caption{",
                DuplicateKey("tbl:ledger".into()),
            ),
        ] {
            refuses(3, |s| s.replacen(from, to, 1), fault);
        }
    }

    #[test]
    fn unrelated_prose_does_not_change_registers() {
        let mut files = sources();
        for part in &mut files[PART_START..PART_END] {
            part.push_str("\nUnrelated text outside the economics boxes.\n");
        }
        let views = load(&slices(&files), &native()).unwrap();
        assert_eq!(views.concordance.rows.len(), 34);
    }

    #[test]
    fn declaration_refusals() {
        for (number, old, new, error) in [
            (0, "c:exch", "c:Gstar", DuplicateKey("c:Gstar".into())),
            (
                0,
                "\\PostConstant",
                "  \\PostConstant",
                UnexpectedToken("register indentation"),
            ),
            (
                0,
                "{ J:anchor }",
                "{ J:anchor }{extra}",
                UnexpectedToken("register arguments"),
            ),
            (0, "PostConstant", "HoldConstant", MissingRow("posted")),
            (
                0,
                "variance=scalar",
                "alias-of=other",
                UnexpectedToken("empty tables"),
            ),
            (
                0,
                "PostBranchBreakage",
                "PostRuling",
                UnexpectedToken("empty tables"),
            ),
            (0, "\\FtooBranch{stochastic}", "", MissingRow("branch")),
            (1, "not~written", "unknown", Parse("index absence")),
            (
                1,
                "J:forensics",
                "J:broker",
                DuplicateKey("J:broker".into()),
            ),
            (
                0,
                "PostConstant",
                "Unknown",
                UnexpectedToken("register declaration"),
            ),
            (
                0,
                "{ J:anchor }",
                "{ J:anchor }% {ignored}\n{extra}",
                UnexpectedToken("register arguments"),
            ),
            (3, "Chosen~branch:", "", MissingRow("branch note")),
            (
                5,
                "\\begin{econ}",
                "%\\begin{econ}",
                MissingRow("economics"),
            ),
            (
                5,
                "label=e:input",
                "label=e:unknown",
                InvalidJoin("e:unknown".into()),
            ),
        ] {
            refuses(number, |s| s.replacen(old, new, 1), error);
        }
    }

    #[test]
    fn evidence_join_and_index_tails() {
        refuses(
            1,
            |s| s.replacen("\\endfoot", "\\endfoot\nraw & row & kind & where \\\\", 1),
            UnexpectedToken("index prefix"),
        );
        refuses(
            2,
            |s| {
                let from = "\\g_ftoo_evidence_target_prop { ev:decay-occ } { sem:claim:occupancy }";
                let at = s.rfind(from).unwrap();
                assert_ne!(s.find(from), Some(at));
                let mut changed = s.to_owned();
                changed.replace_range(
                    at..at + from.len(),
                    "\\g_ftoo_evidence_target_prop { ev:decay-occ } { sem:claim:will-is-a-rate }",
                );
                changed
            },
            InvalidJoin("ev:decay-occ".into()),
        );
        refuses(
            2,
            |s| {
                let from = "\\g_ftoo_evidence_target_prop { ev:decay-occ } { sem:claim:occupancy }";
                assert_eq!(s.matches(from).count(), 2);
                s.replace(
                    from,
                    "\\g_ftoo_evidence_target_prop { ev:decay-occ } { sem:claim:will-is-a-rate }",
                )
            },
            InvalidJoin("ev:decay-occ".into()),
        );
        refuses(
            1,
            |s| s.replacen("{J}{9}", "{J}{9}{extra}", 1),
            UnexpectedToken("index header"),
        );
        for (extra, err) in [
            ("{extra}", UnexpectedToken("index row")),
            (
                "\nraw & row & kind & where \\\\",
                UnexpectedToken("index row"),
            ),
            (
                "\n  \\ftooindexrow{J:brokers}{extra}{claim}",
                CountMismatch("index rows"),
            ),
        ] {
            refuses(
                1,
                |s| {
                    let row = s.lines().find(|line| line.contains("{J:broker}")).unwrap();
                    s.replace(row, &format!("{row}{extra}"))
                },
                err,
            );
        }
    }

    #[test]
    fn register_and_index_inventory() {
        for (start, end, what) in [
            (
                "\\PostConstant{c:Gstar}",
                "\\PostConstant{c:exch}",
                "constants",
            ),
            (
                "\\PostEvidence{ev:decay-occ}",
                "\\PostEvidence{ev:knee-rate}",
                "evidence",
            ),
            ("\\PostBranchBreakage", "\n\\PostBranchBreakage", "branches"),
        ] {
            refuses(
                0,
                |s| {
                    let a = s.find(start).unwrap();
                    let b = a + s[a..].find(end).unwrap();
                    format!("{}{}", &s[..a], &s[b..])
                },
                MissingRow(what),
            );
        }
        for name in ["J", "w"] {
            refuses(
                1,
                |s| {
                    let a = s.find(&format!("\\ftooindexregister{{{name}}}")).unwrap();
                    let tail = &s[a + 1..];
                    let end = tail
                        .find("\\ftooindexregister")
                        .or_else(|| tail.find("\\end{xltabular}"))
                        .unwrap();
                    format!("{}{}", &s[..a], &tail[end..])
                },
                MissingRow("index groups"),
            );
        }
        refuses(
            1,
            |s| {
                let line = s.lines().find(|line| line.contains("{J:broker}")).unwrap();
                s.replace(line, "")
            },
            MissingRow("index rows"),
        );
        refuses(
            1,
            |s| {
                let mut lines = s.lines().collect::<Vec<_>>();
                let n = lines
                    .iter()
                    .position(|line| line.contains("{J:broker}"))
                    .unwrap();
                lines.swap(n, n + 1);
                lines.join("\n")
            },
            InvalidOrder("index"),
        );
    }

    #[test]
    fn extra_arguments() {
        for item in [
            "\\PostEvidence{ev:knee-rate}",
            "\\PostBranchBreakage\n  { eq:dyn:flow",
        ] {
            refuses(
                0,
                |s| s.replacen(item, &format!("{{extra}}\n{item}"), 1),
                UnexpectedToken("register arguments"),
            );
        }
        refuses(
            5,
            |s| {
                let (before, tail) = s.split_once("\\begin{econ}[").unwrap();
                format!(
                    "{before}\\begin{{econ}}[{}",
                    tail.replacen(']', "]{extra}", 1)
                )
            },
            UnexpectedToken("economics arguments"),
        );
    }
    #[test]
    fn branch_selection_and_comments() {
        let mut files = sources();
        files[0] = files[0].replacen("stochastic", "geometric", 1);
        files[0].push_str("\n% \\PostRuling{ignored}{x}{y}\n");
        let views = parse_views(&slices(&files), &native()).unwrap();
        assert_eq!(views.chosen_branch.raw, "geometric");
        assert_eq!(views.skipped.len(), 6);
        assert_eq!(views.skipped[0][0].raw, "\\loopcurrent");
        assert_eq!(views.skipped[0][1].raw, "stochastic");
    }
    #[test]
    fn moving_one_native_marker_between_parts_refuses() {
        let mut files = sources();
        let marker = format!("% generated: {POW}");
        assert!(files[10].contains(&marker));
        files[10] = files[10].replace(&marker, "");
        files[PART_START + 1].push('\n');
        files[PART_START + 1].push_str(&marker);
        assert!(parse_views(&slices(&files), &native()).is_err());
    }

    #[test]
    fn appendix_scope_and_native_origins() {
        let mut files = sources();
        let appendix = files.last_mut().unwrap();
        appendix.push_str("\n% \\begin{econ}[ignored]\nTransferred prose.");
        let mut rows = native();
        files[10] = files[10].replace(POW, "sec:replacement");
        rows[0].origin = "sec:replacement";
        let views = parse_views(&slices(&files), &rows).unwrap();
        assert!(
            views
                .concordance
                .rows
                .iter()
                .any(|row| row.origin == "sec:replacement")
        );
        refuses(
            PART_END + 3,
            |s| format!("{s}\n\\begin{{econ}}[label=e:extra]"),
            UnexpectedToken("appendix economics"),
        );
    }

    #[test]
    fn native_joins() {
        let files = sources();
        let mut rows = native();
        rows[1].tag = "e:pow";
        assert_eq!(
            parse_views(&slices(&files), &rows).unwrap_err(),
            Located(PARTS[9], Box::new(DuplicateKey("e:pow".into())))
        );
        rows[1].tag = "e:capability";
        rows[0].departure = "aaa";
        assert_eq!(
            parse_views(&slices(&files), &rows).unwrap_err(),
            Located(PARTS[5], Box::new(InvalidJoin("d:aaa".into())))
        );
        assert_eq!(
            parse_views(&slices(&files), &native()[..1]).unwrap_err(),
            Located(PARTS[9], Box::new(MissingRow("economics")))
        );
    }
}
