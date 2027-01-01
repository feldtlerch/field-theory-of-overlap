//! Table pages for the checked document targets and retained observation profiles.
use super::{Cell, FixedViews, NativeEconRow, load, paths};
use crate::documents::plan::DocumentPlan;
use ftoo_manifest::corpus::{CheckedSlot, SlotBlock};
use ftoo_manifest::{StructuredTable, TableCell, TableColumn, TableRows};
use std::collections::BTreeMap;
use std::path::Path;

#[cfg(test)]
std::thread_local! {
    pub(in crate::documents) static ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(in crate::documents) fn checked_views(
    root: &Path,
    plans: &[DocumentPlan],
    slots: &BTreeMap<String, CheckedSlot>,
) -> FixedViews {
    let paper = plans
        .iter()
        .find(|plan| plan.document == "paper-pilot" && plan.language == "en")
        .unwrap();
    let mut native = Vec::new();
    let mut citations = Vec::new();
    for block in &paper.blocks {
        let Some(econ) = &block.econ else {
            continue;
        };
        let mut owners = slots.values().filter(|slot| {
            matches!(slot.blocks(), [SlotBlock::Use { unit, role }] if unit == &block.unit && role == "econ")
        });
        let origin = owners.next().map_or(block.unit.as_str(), CheckedSlot::id);
        assert!(owners.next().is_none());
        citations.push((
            origin,
            econ,
            econ.citations
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        ));
    }
    for (origin, econ, cites) in &citations {
        native.push(NativeEconRow {
            origin,
            departure: &econ.departure,
            tag: &econ.target,
            onref: &econ.reference,
            cites,
            stopsat: &econ.stops_at,
        });
    }
    let inputs = paths()
        .map(|path| {
            std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
        })
        .collect::<Vec<_>>();
    let files = inputs.iter().map(String::as_str).collect::<Vec<_>>();
    let views = load(&files, &native).unwrap();
    #[cfg(test)]
    if ACTIVE.get() {
        legacy::check_layouts(&views);
        let _ = candidates(&views);
    }
    views
}

fn row<T>(cells: Vec<T>) -> Vec<TableCell<T>> {
    cells
        .into_iter()
        .enumerate()
        .map(|(column, content)| TableCell {
            alignment: None,
            column,
            column_span: 1,
            row_span: 1,
            content,
        })
        .collect()
}

/// The retained literal observations use the original 086 projection.
#[cfg(test)]
pub(in crate::documents) mod legacy {
    use super::*;
    fn plain(cell: &Cell) -> String {
        let normalized = cell.raw.replace(r"\textperiodcentered\ ", "· ");
        let source = normalized.trim();
        let text = source
            .strip_prefix(r"\textbf{")
            .and_then(|body| body.strip_suffix('}'))
            .unwrap_or(source);
        if !ftoo_manifest::reader_label_literals(text).is_empty() {
            return "Example".into();
        }
        assert!(
            !text.contains(['\\', '{', '}', '|', '$', '<', '>', '&']),
            "{text}"
        );
        text.replace("---", "—")
            .replace("--", "–")
            .replace('~', " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    // Preserve runs that must be resolved together in one physical cell.
    // Geometry is checked before any target tries to admit the inline content.
    pub(super) fn check_layouts(views: &FixedViews) {
        let check = |header: &[Cell], rows: Vec<Vec<Vec<&Cell>>>| {
            let grid = StructuredTable::new(
                vec![TableColumn::Left; header.len()],
                TableRows {
                    header: vec![row(header.iter().map(|cell| vec![cell]).collect())],
                    body: rows.into_iter().map(row).collect(),
                    footer: Vec::new(),
                },
            )
            .unwrap();
            grid.rows().body.len()
        };
        let ledger = views
            .ledger
            .rows
            .iter()
            .map(|r| {
                vec![
                    vec![&r.key],
                    vec![&r.status],
                    vec![&r.dimension],
                    vec![&r.trades],
                    vec![&r.site],
                ]
            })
            .collect();
        assert_eq!(check(&views.ledger.header, ledger), 13);
        let evidence = views
            .evidence
            .rows
            .iter()
            .map(|r| {
                vec![
                    vec![&r.key],
                    vec![&r.back_edge.0, &r.back_edge.1],
                    vec![&r.warrants],
                    vec![&r.reading],
                ]
            })
            .collect();
        assert_eq!(check(&views.evidence.header, evidence), 6);
        let branches = views
            .branches
            .rows
            .iter()
            .map(|record| record.iter().map(|cell| vec![cell]).collect())
            .collect();
        assert_eq!(check(&views.branches.header, branches), 5);
        for table in [&views.rulings, &views.equivalences] {
            assert_eq!(table.rows.len(), 0);
            assert_eq!(check(&table.header, vec![]), 0);
        }
        let concordance = views
            .concordance
            .rows
            .iter()
            .map(|r| {
                let mut last = r.cites.iter().collect::<Vec<_>>();
                last.push(&r.stopsat);
                vec![vec![&r.departure], vec![&r.tag], last]
            })
            .collect();
        assert_eq!(check(&views.concordance.header, concordance), 34);
        let index = views
            .index
            .groups
            .iter()
            .flat_map(|group| &group.rows)
            .map(|[tag, referent, kind]| {
                // One synthetic destination exercises both links independently of pagination.
                vec![vec![tag], vec![referent], vec![kind], vec![tag]]
            })
            .collect();
        assert_eq!(check(&views.index.header, index), 329);
    }

    use crate::documents::display::Content::{Group, Link, Strong, Text};
    use crate::documents::display::{Content, Grid};

    fn fixed(key: &str, caption: &str, header: &[Cell], rows: Vec<Vec<Content>>) -> Grid {
        let labels = header.iter().map(|cell| Text(plain(cell))).collect();
        Grid::new(key, caption, &"l".repeat(header.len()), labels, rows).expect("checked geometry")
    }

    fn index_grid(views: &FixedViews) -> Grid {
        let mut rows = Vec::new();
        // Exactly one synthetic locator exercises both link positions without a page inventory.
        let sample_key = plain(&views.index.groups[0].rows[0][0]);
        for group in &views.index.groups {
            rows.push(vec![
                Strong(format!("{}:", plain(&group.name))),
                Strong(format!("{} bound tags", group.rows.len())),
                Text(String::new()),
                Text(String::new()),
            ]);
            for [tag, referent, kind] in &group.rows {
                let key = plain(tag);
                let (label, location) = (key == sample_key).then_some(("Example", 1)).map_or_else(
                    || (Text(key.clone()), Text("No sample destination".into())),
                    |target| {
                        let href = format!("../../../generated/paper/paper.pdf#page={}", target.1);
                        (
                            Link(key.clone(), href.clone()),
                            Link(target.0.to_owned(), href),
                        )
                    },
                );
                rows.push(vec![
                    label,
                    Text(plain(referent)),
                    Text(plain(kind)),
                    location,
                ]);
            }
        }
        assert_eq!(rows.len(), 358);
        fixed(
            "visible-index",
            "Sample index geometry",
            &views.index.header,
            rows,
        )
    }

    fn sample_grids(views: &FixedViews) -> Vec<Grid> {
        let mut grids = Vec::new();
        let sample = |cell: &Cell, specimen: &str| {
            let value = cell.raw.trim();
            if !ftoo_manifest::reader_label_literals(value).is_empty()
                || value.contains(['\\', '$', '{', '}', '&', '<', '>', '|'])
            {
                Text(specimen.into())
            } else {
                Text(plain(cell))
            }
        };
        let ledger = views
            .ledger
            .rows
            .iter()
            .map(|r| {
                vec![
                    sample(&r.key, "c:lam"),
                    sample(&r.status, "held"),
                    sample(&r.dimension, "Length per time"),
                    sample(&r.trades, "the held weighting"),
                    sample(&r.site, "never posted"),
                ]
            })
            .collect();
        grids.push(fixed(
            "ledger",
            "Constants ledger (sample cells)",
            &views.ledger.header,
            ledger,
        ));
        let evidence = views
            .evidence
            .rows
            .iter()
            .map(|r| {
                vec![
                    sample(&r.key, "c:lam"),
                    Text("Evidence source → checked claim".into()),
                    sample(&r.warrants, "Applicability under the stated condition"),
                    sample(&r.reading, "A change in the reading at the same site."),
                ]
            })
            .collect();
        grids.push(fixed(
            "evidence",
            "Evidence (sample cells)",
            &views.evidence.header,
            evidence,
        ));
        let branches = views
            .branches
            .rows
            .iter()
            .map(|record| {
                record
                    .iter()
                    .zip(["Transition site", "Holds", "Breaks", "Requires a bound"])
                    .map(|(cell, value)| sample(cell, value))
                    .collect()
            })
            .collect();
        grids.push(fixed(
            "branches",
            "Branch ledger (sample cells)",
            &views.branches.header,
            branches,
        ));
        let concordance = views
            .concordance
            .rows
            .iter()
            .map(|r| {
                vec![
                    Text(format!("d:{}", plain(&r.departure))),
                    sample(&r.tag, "e:pow"),
                    Text(format!(
                        "{} · {}",
                        r.cites.iter().map(plain).collect::<Vec<_>>().join(", "),
                        sample(&r.stopsat, "Only the checked comparison").value()
                    )),
                ]
            })
            .collect();
        grids.push(fixed(
            "concordance",
            "Concordance E (sample cells)",
            &views.concordance.header,
            concordance,
        ));
        grids
    }

    pub(in crate::documents::fixed_views) fn candidates(views: &FixedViews) -> (String, String) {
        let mut grids = Vec::new();
        for table in [&views.rulings, &views.equivalences] {
            assert_eq!(table.rows.len(), 0);
            let id = table.key.replace(':', "-");
            grids.push(fixed(&id, &plain(&table.caption), &table.header, vec![]));
        }
        grids.push(index_grid(views));
        grids.extend(sample_grids(views));
        let heads = ["Rule", "Reading", "Condition"]
            .map(|v| Text(v.into()))
            .to_vec();
        grids.push(
            crate::documents::display::Grid::new(
                "table-1",
                "Two readings",
                "lll",
                heads,
                vec![
                    vec![Group("Bounds shared by both readings".into())],
                    vec![
                        Strong("First".into()),
                        Text(
                            "The first reading keeps the long expression in the cell with its context."
                                .into(),
                        ),
                        Text("Checked".into()),
                    ],
                    vec![
                        Text("Second".into()),
                        Link(
                            "See the visible-label index".into(),
                            "#visible-index".into(),
                        ),
                        Text("Only after the check".into()),
                    ],
                ],
            )
            .unwrap(),
        );
        let mut html = String::from(
            "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Tables</title><style>section{overflow:auto}th,td{text-align:left;vertical-align:top;padding:.5em}caption{text-align:left;font-weight:bold}</style><body>\n",
        );
        let mut forge = Vec::new();
        let mut anchors = std::collections::BTreeSet::new();
        for table in &grids {
            assert!(anchors.insert(&table.key));
            let tex = crate::documents::latex::grid(table);
            if let Some(fragment) = crate::documents::markdown::grid(table) {
                assert_eq!(
                    crate::documents::markdown::recover_grid(table, &fragment).as_ref(),
                    Some(&tex)
                );
                forge.push(fragment);
            } else {
                assert!(table.ordered().flatten().any(|cell| cell.column_span > 1));
            }
            assert_eq!(
                crate::documents::latex::recover_grid(table, &tex),
                Some(tex)
            );
            let node = crate::documents::html::grid(table);
            let mut source = String::new();
            crate::documents::html::serialize(&node, &mut source);
            let recovered =
                crate::documents::html_recovery::library_fragment(&source).expect("parsed grid");
            assert!(crate::documents::html_recovery::recover_grid(
                &recovered, table
            ));
            html.push_str(&source);
            html.push('\n');
        }
        html.push_str("</body></html>\n");
        (html, format!("{}\n", forge.join("\n\n")))
    }

    std::thread_local! {
        pub(in crate::documents) static STAGE_A: std::cell::Cell<Option<FixedViews>> = const { std::cell::Cell::new(None) };
    }
}
#[cfg(test)]
pub(super) use legacy::candidates;
#[cfg(test)]
pub(in crate::documents) fn project_tables(write_files: bool) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let views = legacy::STAGE_A.take().expect("checked document views");
    screens::project(&root, &views, write_files, "086a");
}

/// The fixed projections join authored tables in physical source order.
pub(in crate::documents) mod screens {
    use super::{Cell, FixedViews, Path, StructuredTable, TableColumn, TableRows, row};
    use crate::documents::destinations::table_fragment as fragment;
    use crate::documents::fixed_views::{Syntax, group, uncomment};
    use crate::documents::plan::TableWitness as Witness;
    use std::collections::BTreeMap;
    use std::fmt::Write as _;

    type Rows = Vec<Vec<String>>;

    fn witness(title: String, key: String, header: Vec<String>, body: Rows) -> Witness {
        let width = header.len().max(body.first().map_or(0, Vec::len));
        let body = body
            .into_iter()
            .map(|cells| {
                let mut cells = row(cells);
                if cells.len() == 1 && cells[0].content.starts_with("\\itshape ") {
                    assert_eq!(width, 2);
                    cells[0].column_span = 2;
                }
                cells
            })
            .collect();
        let grid = StructuredTable::new(
            vec![TableColumn::Left; width],
            TableRows {
                header: if header.is_empty() {
                    vec![]
                } else {
                    vec![row(header)]
                },
                body,
                footer: vec![],
            },
        )
        .unwrap_or_else(|e| panic!("{key}: {e:?}"));
        Witness { title, key, grid }
    }

    fn argument<'a>(input: &mut &'a str) -> &'a str {
        group(input).unwrap_or_else(|e| panic!("{e:?} in {input}"))
    }

    fn strip_rules(mut input: &str) -> &str {
        loop {
            input = input.trim();
            if let Some(tail) = input.strip_prefix("\\addlinespace") {
                input = if tail.starts_with('[') {
                    tail.split_once(']').unwrap().1
                } else {
                    tail
                };
            } else if let Some(tail) = input.strip_prefix("\\specialrule{0.25pt}{0pt}{0pt}") {
                input = tail;
            } else {
                return input;
            }
        }
    }

    fn source_row(input: &str) -> Vec<String> {
        if let Some(mut span) = input.strip_prefix("\\multicolumn") {
            assert_eq!(argument(&mut span), "2");
            assert!(argument(&mut span).contains("\\Centering"));
            let body = argument(&mut span);
            assert!(span.trim().is_empty() && body.starts_with("\\itshape "));
            return vec![body.into()];
        }
        let mut fields = Vec::new();
        let mut depth = 0usize;
        let mut start = 0;
        let mut math = false;
        let mut escaped = false;
        for (at, token) in input.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            match token {
                '\\' => escaped = true,
                '{' => depth += 1,
                '}' => depth = depth.checked_sub(1).unwrap(),
                '$' => math = !math,
                '&' if depth == 0 && !math => {
                    fields.push(input[start..at].trim().into());
                    start = at + 1;
                }
                _ => {}
            }
        }
        assert!(!escaped && !math && depth == 0, "{input}");
        fields.push(input[start..].trim().into());
        fields
    }

    fn direct(path: &Path) -> Vec<Witness> {
        let input = uncomment(&std::fs::read_to_string(path).unwrap());
        let mut grids = Vec::new();
        let mut remaining = input.as_str();
        while let Some(at) = remaining
            .find("\\begin{tabular")
            .into_iter()
            .chain(remaining.find("\\begin{xltabular}"))
            .min()
        {
            let (before, table) = remaining.split_at(at);
            let mut tail = table.strip_prefix("\\begin").unwrap();
            let kind = argument(&mut tail);
            if kind != "tabular" {
                assert!(matches!(kind, "tabularx" | "xltabular"));
                argument(&mut tail);
            }
            let columns = argument(&mut tail);
            let (source, after) = tail.split_once(&format!("\\end{{{kind}}}")).unwrap();
            remaining = after;
            let mut title = String::new();
            let mut key = String::new();
            if let Some((_, mut caption)) = before
                .rsplit_once("\\captiontag")
                .filter(|(_, s)| !s.contains("\\end{table}"))
            {
                title = argument(&mut caption).into();
                key = argument(&mut caption).into();
            } else if let Some((_, mut caption)) = before
                .rsplit_once("\\caption{")
                .map(|(prefix, _)| (prefix, &before[prefix.len() + 8..]))
                .or_else(|| {
                    source
                        .split_once("\\caption")
                        .filter(|(_, s)| s.starts_with('{'))
                })
            {
                title = argument(&mut caption).into();
                key = argument(&mut caption.trim_start().strip_prefix("\\label").unwrap()).into();
            }
            let mut body = source.split_once("\\toprule").unwrap().1;
            let mut header = vec![];
            if let Some((head, rest)) = body.split_once("\\midrule") {
                header = source_row(head.trim().strip_suffix("\\\\").unwrap().trim());
                body = rest;
            } else {
                assert_eq!(columns, "ll");
            }
            if kind == "xltabular" {
                if let Some((_, next)) = body.split_once("\\endfirsthead") {
                    let repeat =
                        super::super::headers(next, Syntax::Ordinary, header.len()).unwrap();
                    assert_eq!(values(&repeat), header);
                    body = next;
                }
                body = body.split_once("\\endhead").unwrap().1;
                body = body
                    .trim()
                    .strip_prefix("\\bottomrule")
                    .unwrap()
                    .trim()
                    .strip_prefix("\\endlastfoot")
                    .or_else(|| body.split_once("\\endfoot").map(|p| p.1))
                    .unwrap();
            } else {
                let (data, end) = body.split_once("\\bottomrule").unwrap();
                assert_eq!(end.trim(), "");
                body = data;
            }
            let mut rows = vec![];
            for line in body.split_terminator("\\\\") {
                let line = strip_rules(line);
                if !line.is_empty() {
                    rows.push(source_row(line));
                }
            }
            if key.is_empty() {
                key = format!(
                    "{}-{}",
                    path.file_stem().unwrap().to_str().unwrap(),
                    grids.len() + 1
                );
            }
            grids.push(witness(title, key, header, rows));
        }
        grids
    }

    fn value(cell: &Cell) -> String {
        match cell.syntax {
            Syntax::Ordinary => cell.raw.clone(),
            Syntax::Expl3 => cell.raw.replace('~', " "),
        }
    }

    fn values(cells: &[Cell]) -> Vec<String> {
        cells.iter().map(value).collect()
    }

    fn fixed(views: &FixedViews, locations: &BTreeMap<String, String>) -> Vec<Witness> {
        let mut result = vec![];
        let mut add = |title: &Cell, key: &str, header: &[Cell], rows| {
            result.push(witness(value(title), key.into(), values(header), rows));
        };
        let concordance = &views.concordance;
        add(
            &concordance.caption,
            concordance.key,
            &concordance.header,
            concordance
                .rows
                .iter()
                .map(|r| {
                    let cites = values(&r.cites).join(", ");
                    vec![
                        format!("d:{}", value(&r.departure)),
                        value(&r.tag),
                        format!("{cites} · {}", value(&r.stopsat)),
                    ]
                })
                .collect(),
        );
        let ledger = &views.ledger;
        add(
            &ledger.caption,
            ledger.key,
            &ledger.header,
            ledger
                .rows
                .iter()
                .map(|r| {
                    vec![
                        value(&r.key),
                        value(&r.status),
                        dimension(&value(&r.dimension)),
                        value(&r.trades),
                        value(&r.site),
                    ]
                })
                .collect(),
        );
        let rulings = &views.rulings;
        add(&rulings.caption, rulings.key, &rulings.header, vec![]);
        let branches = &views.branches;
        add(
            &branches.caption,
            branches.key,
            &branches.header,
            branches.rows.iter().map(|r| values(r)).collect(),
        );
        let equivalences = &views.equivalences;
        add(
            &equivalences.caption,
            equivalences.key,
            &equivalences.header,
            vec![],
        );
        let evidence = &views.evidence;
        add(
            &evidence.caption,
            evidence.key,
            &evidence.header,
            evidence
                .rows
                .iter()
                .map(|r| {
                    vec![
                        value(&r.key),
                        format!(
                            "{} $\\multimap$ {}",
                            value(&r.back_edge.0),
                            value(&r.back_edge.1)
                        ),
                        value(&r.warrants),
                        value(&r.reading),
                    ]
                })
                .collect(),
        );
        result.push(index_witness(views, locations));
        result
    }

    fn index_witness(views: &FixedViews, locations: &BTreeMap<String, String>) -> Witness {
        let mut rows = vec![];
        for register in &views.index.groups {
            rows.push(vec![
                format!("\\textbf{{{}:}}", value(&register.name)),
                format!("\\textbf{{{} bound tags}}", register.rows.len()),
                String::new(),
                String::new(),
            ]);
            for [key, title, kind] in &register.rows {
                let tag = value(key);
                let locator = locations
                    .get(&tag)
                    .unwrap_or_else(|| panic!("missing evidence {tag}"));
                let (label, site) = if locator == "notwritten" {
                    (tag, "\\emph{not written}".into())
                } else {
                    (format!("\\ftag*{{{tag}}}"), format!("\\zcref{{{tag}}}"))
                };
                rows.push(vec![label, value(title), value(kind), site]);
            }
        }
        witness(
            "The visible-label index".into(),
            "visible-index".into(),
            values(&views.index.header),
            rows,
        )
    }

    fn locations(root: &Path, views: &FixedViews) -> BTreeMap<String, String> {
        let keys = views
            .index
            .groups
            .iter()
            .flat_map(|group| &group.rows)
            .map(|r| value(&r[0]))
            .collect::<Vec<_>>()
            .join("\n");
        let output = std::process::Command::new("python3")
            .current_dir(root.join("tools/paper"))
            .args([
                "-B",
                "-c",
                r"from table_evidence import index_locations, Pdf, Path
import sys
pages = Pdf(Path('../../generated/paper/paper.pdf')).raw_layout_pages()
for key, site in index_locations(pages, set(sys.argv[1].splitlines())).items():
    print(key, site)",
            ])
            .arg(keys)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|line| {
                let (key, site) = line.split_once(' ').unwrap();
                (key.to_owned(), site.to_owned())
            })
            .collect()
    }

    fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#39;")
    }

    fn dimension(mut source: &str) -> String {
        source = source.trim();
        if source.is_empty() {
            return "$[1]$".into();
        }
        if source == "\\DimTyped" {
            return "$[\\,\\text{typed map}\\,]$".into();
        }
        let mut factors = Vec::new();
        while !source.is_empty() {
            let tail = source.strip_prefix('\\').unwrap();
            let n = tail.bytes().take_while(u8::is_ascii_alphabetic).count();
            let command = &tail[..n];
            source = tail[n..].trim_start();
            let (rank, key, mut symbol) = match command {
                "Wpub" => (0, "", "W_{\\bullet}".to_owned()),
                "Wnode" | "Wgood" => {
                    let key = argument(&mut source);
                    let rank = if command == "Wnode" { 1 } else { 2 };
                    (rank, key, format!("W_{{{key}}}"))
                }
                "Time" => (3, "", "T".into()),
                "Cnt" => (4, "", "\\#".into()),
                _ => panic!("unknown dimension {command}"),
            };
            source = source.trim_start();
            if let Some(after) = source.strip_prefix('[') {
                let (power, rest) = after.split_once(']').unwrap();
                let power = power.trim();
                power.parse::<i32>().unwrap();
                if power != "1" {
                    write!(symbol, "^{{{power}}}").unwrap();
                }
                source = rest.trim_start();
            }
            factors.push((rank, key, symbol));
        }
        factors.sort_by_key(|r| (r.0, r.1));
        let product = factors
            .into_iter()
            .map(|r| r.2)
            .collect::<Vec<_>>()
            .join("\\,");
        format!("$[\\,{product}\\,]$")
    }

    struct Projection<'a> {
        notation: &'a crate::RenderableNotation<'a, 'a, 'a>,
        locations: &'a BTreeMap<String, String>,
        routes: BTreeMap<String, String>,
        html: bool,
        rich: bool,
    }

    impl Projection<'_> {
        // Only isolated cell fragments reach this path. The checked sweep
        // supplies expanded templates, while the strict adapter checks the result.
        fn expand_cell(&self, mut source: &str) -> String {
            let mut out = String::new();
            while let Some((literal, rest)) = source.split_once('\\') {
                out.push_str(literal);
                let n = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
                if n == 0 {
                    let token = rest.chars().next().unwrap();
                    write!(out, "\\{token}").unwrap();
                    source = &rest[token.len_utf8()..];
                    continue;
                }
                let command = &rest[..n];
                source = &rest[n..];
                match command {
                    "sb" => out.push('_'),
                    "sp" => out.push('^'),
                    "normG" => {
                        let body = self.expand_cell(argument(&mut source));
                        let metric = self.expand_cell("\\anchormetric");
                        write!(out, "\\left\\lVert {body}\\right\\rVert_{{{metric}}}").unwrap();
                    }
                    _ => {
                        let name = format!("\\{command}");
                        let catalogue = self.notation.catalogue();
                        let Some(entry) = catalogue
                            .definitions()
                            .iter()
                            .find(|d| d.spec().command() == name)
                        else {
                            out.push_str(&name);
                            continue;
                        };
                        let spec = entry.spec();
                        let owner = ftoo_manifest::RenderOwner::Definition(spec.id());
                        let row = self
                            .notation
                            .sweep_rows()
                            .iter()
                            .find(|row| row.owner() == owner && row.case() == "base")
                            .unwrap();
                        let template = row.unicode_source();
                        let body = match spec.signature().arity {
                            0 => template.to_owned(),
                            1 => {
                                let arg = self.expand_cell(argument(&mut source));
                                let sample = row.macro_source().strip_prefix(&name).unwrap();
                                let mut sample = sample;
                                let variable = argument(&mut sample);
                                assert_eq!(sample, "");
                                template.replace(variable, &arg)
                            }
                            _ => panic!("unsupported table command {command}"),
                        };
                        write!(out, "{{{body}}}").unwrap();
                    }
                }
            }
            out.push_str(source);
            out
        }

        fn checked_formula(&self, source: &str) -> Option<String> {
            let parsed =
                ftoo_manifest::ParsedAssemblyMath::parse_corpus(self.notation.catalogue(), source);
            parsed.ok().and_then(|parsed| {
                let checked = parsed.check_corpus().unwrap();
                let bound = self.notation.bind_corpus(checked).unwrap();
                let rendered = bound
                    .render_source(ftoo_manifest::RenderTarget::Unicode)
                    .ok()?;
                Some(rendered.source().to_owned())
            })
        }

        fn math(&self, source: &str) -> String {
            let formula = self
                .checked_formula(source)
                .unwrap_or_else(|| self.expand_cell(source))
                .replace("\\|", "\\Vert ");
            assert!(!formula.contains(['|', '\n']), "{formula}");
            if self.html {
                return self.notation.mathml_inline(&formula).unwrap().unwrap();
            }
            let safe = crate::documents::plan::forge_inline_math(&formula);
            format!("$`{safe}`$")
        }

        fn link(&self, key: &str, reference: bool) -> String {
            if self.rich && reference && (key.starts_with("tbl:") || key.starts_with("xtbl:")) {
                assert!(
                    self.locations.contains_key(key),
                    "missing table number {key}"
                );
                assert!(self.routes[key].starts_with('#'), "foreign table {key}");
            }
            let label = if reference {
                self.locations.get(key).map_or(key, String::as_str)
            } else {
                key
            };
            let text = escape(label);
            if let Some(route) = self.routes.get(key) {
                format!("<a href=\"{route}\">{text}</a>")
            } else {
                text
            }
        }

        fn runs(&self, source: &str) -> String {
            let folded = source.split_whitespace().collect::<Vec<_>>().join(" ");
            let mut input = folded.as_str();
            let mut out = String::new();
            while !input.is_empty() {
                if let Some(rest) = input.strip_prefix('$') {
                    let (formula, next) = rest.split_once('$').unwrap();
                    out.push_str(&self.math(formula));
                    input = next;
                    continue;
                }
                let Some(tail) = input.strip_prefix('\\') else {
                    let end = input.find(['\\', '$']).unwrap_or(input.len());
                    let prose = input[..end]
                        .replace("---", "—")
                        .replace("--", "–")
                        .replace('~', " ");
                    out.push_str(&escape(&prose));
                    input = &input[end..];
                    continue;
                };
                let n = tail.bytes().take_while(u8::is_ascii_alphabetic).count();
                let command = &tail[..n];
                input = &tail[n..];
                if command.is_empty() {
                    let c = input.chars().next().unwrap();
                    input = &input[c.len_utf8()..];
                    out.push_str(&escape(&c.to_string()));
                    continue;
                }
                match command {
                    "normalfont" | "ttfamily" | "raggedright" | "allowbreak" => {}
                    "hyphenpenalty" => {
                        let digits = input.strip_prefix('=').unwrap();
                        let end = digits.bytes().take_while(u8::is_ascii_digit).count();
                        assert!(end > 0);
                        input = &digits[end..];
                    }
                    "string" => {
                        let tail = input.strip_prefix('\\').unwrap_or(input);
                        let length = tail.bytes().take_while(u8::is_ascii_alphabetic).count();
                        let end = input.len() - tail.len()
                            + length.max(tail.chars().next().unwrap().len_utf8());
                        write!(out, "<code>{}</code>", escape(&input[..end])).unwrap();
                        input = &input[end..];
                    }
                    "quad" => out.push(' '),
                    "textperiodcentered" => out.push('·'),
                    "itshape" | "bfseries" => {
                        let tag = if command == "itshape" { "em" } else { "strong" };
                        write!(out, "<{tag}>{}</{tag}>", self.runs(input)).unwrap();
                        break;
                    }
                    "textbf" | "emph" | "quoted" | "textit" | "texttt" | "gradeword" => {
                        let tag = match command {
                            "textbf" => "strong",
                            "quoted" => "q",
                            "texttt" => "code",
                            _ => "em",
                        };
                        write!(out, "<{tag}>{}</{tag}>", self.runs(argument(&mut input))).unwrap();
                    }
                    "ftag" | "tagdef" | "ftaglist" | "virtuelist" | "ftagfam" | "zcref" | "see" => {
                        input = input.strip_prefix('*').unwrap_or(input);
                        if command == "see" {
                            out.push_str("→ ");
                        }
                        let members = argument(&mut input)
                            .split(',')
                            .map(|key| {
                                let key = key.trim();
                                if command == "virtuelist" {
                                    self.link(&format!("v:{key}"), false)
                                } else if command == "ftagfam" {
                                    escape(key)
                                } else {
                                    self.link(key, matches!(command, "zcref" | "see"))
                                }
                            })
                            .collect::<Vec<_>>();
                        out.push_str(&members.join(", "));
                    }
                    "gatescalerow" | "appblockrow" => {
                        let key = argument(&mut input);
                        let id = self.routes[key].strip_prefix('#').unwrap();
                        write!(out, "<a id=\"{id}\"></a>{}", self.locations[key]).unwrap();
                    }
                    _ => {
                        let mut formula = format!("\\{command}");
                        while input.starts_with('{') {
                            write!(formula, "{{{}}}", argument(&mut input)).unwrap();
                        }
                        out.push_str(&self.math(&formula));
                    }
                }
            }
            assert!(self.html || !out.contains(['|', '\n']), "{source}");
            out
        }
    }

    fn render(table: &Witness, target: &Projection<'_>) -> String {
        let grid = table.grid.rows();
        let id = fragment(&table.key);
        if target.rich {
            let runs = |text: &str| target.runs(text);
            return if target.html {
                crate::documents::html::candidate_grid(table, &id, runs)
            } else {
                crate::documents::markdown::candidate_grid(table, &id, runs)
            };
        }
        let caption = target.runs(&table.title);
        let mut out = String::new();
        if target.html {
            write!(out, "<section id=\"{id}\"><table>").unwrap();
            if !caption.is_empty() {
                write!(out, "<caption>{caption}</caption>").unwrap();
            }
        } else {
            writeln!(out, "<a id=\"{id}\"></a>{caption}\n").unwrap();
            if grid.header.is_empty() {
                let width = grid.body[0].len();
                writeln!(out, "|{}", "  |".repeat(width)).unwrap();
                writeln!(out, "|{}", " --- |".repeat(width)).unwrap();
            }
        }
        for (group, records) in [("thead", &grid.header), ("tbody", &grid.body)] {
            if records.is_empty() {
                continue;
            }
            if target.html {
                write!(out, "<{group}>").unwrap();
            }
            for record in records {
                out.push_str(if target.html { "<tr>" } else { "|" });
                for cell in record {
                    let content = target.runs(&cell.content);
                    if target.html {
                        let (tag, attrs) = if cell.column_span == 2 {
                            ("th", " colspan=\"2\"")
                        } else if group == "thead" {
                            ("th", " scope=\"col\"")
                        } else if cell.column == 0 && cell.content.starts_with("\\textbf") {
                            ("th", " scope=\"row\"")
                        } else {
                            ("td", "")
                        };
                        write!(out, "<{tag}{attrs}>{content}</{tag}>").unwrap();
                    } else {
                        write!(out, " {content} |").unwrap();
                        if cell.column_span == 2 {
                            out.push_str("  |");
                        }
                    }
                }
                if target.html {
                    out.push_str("</tr>");
                } else {
                    out.push('\n');
                    if group == "thead" {
                        writeln!(out, "|{}", " --- |".repeat(record.len())).unwrap();
                    }
                }
            }
            if target.html {
                write!(out, "</{group}>").unwrap();
            }
        }
        if target.html {
            out.push_str("</table></section>");
        }
        out
    }

    #[allow(clippy::too_many_lines)] // Consume both observation envelopes against one ordered witness.
    fn recover(table: &Witness, output: &str, target: &Projection<'_>) -> bool {
        let grid = table.grid.rows();
        let data = grid.header.iter().chain(&grid.body);
        let id = fragment(&table.key);
        let expected_runs = |source: &str| {
            let raw = target.runs(source);
            if !target.rich || !target.html {
                return raw;
            }
            // The DOM serializer expands empty MathML elements and normalizes entities.
            let span = format!("<span>{raw}</span>");
            let node = crate::documents::html_recovery::library_fragment(&span).unwrap();
            let mut canonical = String::new();
            crate::documents::html::serialize(&node, &mut canonical);
            canonical[6..canonical.len() - 7].to_owned()
        };
        let caption = expected_runs(&table.title);
        if target.html {
            let focus = if target.rich {
                " class=\"table-scroll\" tabindex=\"0\" aria-label=\"Scrollable table\""
            } else {
                ""
            };
            let Some(mut tail) =
                output.strip_prefix(&format!("<section id=\"{id}\"{focus}><table>"))
            else {
                return false;
            };
            if !caption.is_empty() {
                let Some(rest) = tail.strip_prefix(&format!("<caption>{caption}</caption>")) else {
                    return false;
                };
                tail = rest;
            }
            for (head, records) in [(true, &grid.header), (false, &grid.body)] {
                if records.is_empty() {
                    continue;
                }
                let Some(rest) = tail.strip_prefix(if head { "<thead>" } else { "<tbody>" }) else {
                    return false;
                };
                tail = rest;
                for expected in records {
                    let Some(rest) = tail.strip_prefix("<tr>") else {
                        return false;
                    };
                    tail = rest;
                    for cell in expected {
                        let (open, close) = match (head, cell.column_span) {
                            (true, 1) => ("<th scope=\"col\">", "</th>"),
                            (false, 2) => ("<th colspan=\"2\">", "</th>"),
                            (false, 1)
                                if cell.column == 0 && cell.content.starts_with("\\textbf") =>
                            {
                                ("<th scope=\"row\">", "</th>")
                            }
                            (false, 1) => ("<td>", "</td>"),
                            _ => return false,
                        };
                        let Some(after) = tail
                            .strip_prefix(open)
                            .and_then(|s| s.strip_prefix(&expected_runs(&cell.content)))
                            .and_then(|s| s.strip_prefix(close))
                        else {
                            return false;
                        };
                        tail = after;
                    }
                    let Some(rest) = tail.strip_prefix("</tr>") else {
                        return false;
                    };
                    tail = rest;
                }
                let Some(rest) = tail.strip_prefix(if head { "</thead>" } else { "</tbody>" })
                else {
                    return false;
                };
                tail = rest;
            }
            return tail == "</table></section>";
        }
        let Some(body) = output.strip_prefix(&format!("<a id=\"{id}\"></a>{caption}\n\n")) else {
            return false;
        };
        let mut lines = body.lines();
        if grid.header.is_empty() {
            let width = grid.body[0].len();
            if lines.next() != Some(format!("|{}", "  |".repeat(width)).as_str())
                || lines.next() != Some(format!("|{}", " --- |".repeat(width)).as_str())
            {
                return false;
            }
        }
        for (i, expected) in data.enumerate() {
            let Some(line) = lines
                .next()
                .and_then(|line| line.strip_prefix('|'))
                .and_then(|line| line.strip_suffix('|'))
            else {
                return false;
            };
            let mut cells = line.split('|');
            for cell in expected {
                if cells.next().map(str::trim) != Some(target.runs(&cell.content).trim()) {
                    return false;
                }
                if cell.column_span == 2 && cells.next() != Some("  ") {
                    return false;
                }
            }
            if cells.next().is_some() {
                return false;
            }
            if i == 0
                && !grid.header.is_empty()
                && lines.next() != Some(&format!("|{}", " --- |".repeat(expected.len())))
            {
                return false;
            }
        }
        lines.next().is_none()
    }

    const PAGE_LIMIT: usize = 28;

    fn cost(text: &str) -> usize {
        text.matches("$`").count()
    }

    #[test]
    fn markdown_table_page_boundary() {
        let math = "$`x`$".repeat(PAGE_LIMIT);
        let pages = markdown_files(&[math]);
        assert_eq!(pages.len(), 2);
        for (_, page) in pages {
            assert_eq!(cost(&page), 28);
        }
    }

    #[test]
    #[should_panic(expected = "29 expressions")]
    fn markdown_table_overflow_refuses() {
        markdown_files(&["$`x`$".repeat(29)]);
    }

    #[test]
    fn support_required_089_mutation_recovery() {
        let graph = ftoo_manifest::seed().unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let catalogue = ftoo_manifest::notation(&book).unwrap();
        let notation = crate::notation::prepare_notation(&catalogue).unwrap();
        let sites = BTreeMap::from([("xtbl:L".into(), "Table 1".into())]);
        let table = witness(
            "Caption".into(),
            "xtbl:L".into(),
            vec!["Name".into(), "Owner".into()],
            vec![vec!["Opening".into(), r"\zcref{xtbl:L}".into()]],
        );
        for html in [true, false] {
            let target = Projection {
                notation: &notation,
                locations: &sites,
                routes: BTreeMap::from([("xtbl:L".into(), "#table-xtbl-L".into())]),
                html,
                rich: true,
            };
            let block = render(&table, &target);
            assert!(recover(&table, &block, &target));
            assert!(block.contains("href=\""));
            let broken = if target.html {
                block.replacen("<tr>", "<tr><td></td>", 1)
            } else {
                block.replacen(" |", " | shifted |", 1)
            };
            assert!(!recover(&table, &broken, &target));
            let forged = block.replacen("id=\"", "id=\"other-", 1);
            assert!(!recover(&table, &forged, &target));
            if block.contains("href=\"") {
                let misdirected = block.replacen("href=\"", "href=\"elsewhere-", 1);
                assert!(!recover(&table, &misdirected, &target));
            }
        }
    }

    #[test]
    #[should_panic(expected = "row and repeated header exceed 28 expressions")]
    fn markdown_table_oversized_row_refuses() {
        let math = "$`x`$";
        let header = format!("| {math} |\n| --- |\n");
        let line = math.repeat(PAGE_LIMIT);
        check_row_budget("overflow", &header, &line);
    }

    fn check_row_budget(key: &str, header: &str, line: &str) {
        assert!(
            cost(header) + cost(line) <= PAGE_LIMIT,
            "{key}: row and repeated header exceed {PAGE_LIMIT} expressions"
        );
    }

    fn pages(tables: &[Witness], target: &Projection<'_>, context: &str) -> Vec<String> {
        let mut pages = Vec::new();
        let mut page = if target.html {
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Tables</title><style>body{font:1.1rem/1.5 Georgia,serif;max-width:70rem;margin:auto;padding:1rem}section{overflow:auto;margin:2em 0}table{border-collapse:collapse;width:100%}td,th{padding:.5em;vertical-align:top;text-align:left;min-width:6em}tr{border-bottom:1px solid #bbb}th[colspan]{text-align:center}caption{font-weight:bold;text-align:left}a{color:#174a76}</style></head><body>\n".to_string()
        } else {
            String::new()
        };
        if target.rich && target.html {
            let style = crate::documents::html::TABLE_LAYOUT_CSS;
            page = page.replace("</style>", &format!("{style}</style>"));
        }
        for table in tables {
            let block = render(table, target);
            if target.rich && target.html {
                let parsed = crate::documents::html_recovery::library_fragment(&block);
                assert!(parsed.is_some(), "{}", table.key);
            }
            assert!(recover(table, &block, target), "{}", table.key);
            if target.html {
                writeln!(page, "{block}").unwrap();
                continue;
            }
            if cost(&block) + cost(&page) > PAGE_LIMIT && !page.is_empty() {
                pages.push(std::mem::take(&mut page));
            }
            let (title, grid) = block.split_once("\n\n").unwrap();
            let mut rows = grid.lines();
            let header = format!("{}\n{}\n", rows.next().unwrap(), rows.next().unwrap());
            writeln!(page, "<!-- table {} -->", table.key).unwrap();
            writeln!(page, "{title}\n").unwrap();
            page.push_str(&header);
            for line in rows {
                check_row_budget(&table.key, &header, line);
                if cost(&page) + cost(line) > PAGE_LIMIT {
                    pages.push(std::mem::take(&mut page));
                    writeln!(page, "<!-- table {} continued -->", table.key).unwrap();
                    page.push_str(&header);
                }
                writeln!(page, "{line}").unwrap();
            }
            page.push('\n');
        }
        for paragraph in context
            .split("\n\n")
            .filter(|s| s.contains("\\zcref{xtbl:L}"))
        {
            let context = target.runs(paragraph);
            if !target.html && cost(&page) + cost(&context) > PAGE_LIMIT {
                pages.push(std::mem::take(&mut page));
            }
            writeln!(page, "{context}\n").unwrap();
        }
        if target.html {
            page.push_str("</body></html>\n");
        }
        pages.push(page);
        pages
    }

    fn paper_tables(
        root: &Path,
        views: &FixedViews,
        locations: &BTreeMap<String, String>,
    ) -> Vec<Witness> {
        let mut paper = Vec::new();
        for path in super::super::PARTS {
            paper.extend(direct(&root.join(path)));
        }
        let appendix = root.join(super::super::APPENDIX);
        let source = uncomment(&std::fs::read_to_string(&appendix).unwrap());
        let mut authored = direct(&appendix).into_iter();
        let mut generated = fixed(views, locations).into_iter();
        for line in source.lines().map(str::trim) {
            if line.starts_with("\\begin{tabular") || line.starts_with("\\begin{xltabular}") {
                paper.push(authored.next().unwrap());
            } else if line.starts_with("\\Generate") {
                paper.push(generated.next().unwrap());
            }
        }
        assert!(authored.next().is_none());
        paper.push(generated.next().unwrap());
        assert!(generated.next().is_none());
        paper
    }

    #[cfg(test)]
    pub(in crate::documents) fn freeze(
        folder: &Path,
        files: Vec<(String, String)>,
        write_files: bool,
    ) {
        for (file, bytes) in files {
            let path = folder.join(file);
            if write_files {
                std::fs::create_dir_all(folder).unwrap();
                std::fs::write(&path, bytes).unwrap();
            } else {
                assert_eq!(
                    std::fs::read_to_string(&path).unwrap(),
                    bytes,
                    "{}",
                    path.display()
                );
            }
        }
    }

    fn markdown_files(pages: &[String]) -> Vec<(String, String)> {
        let mut owners = BTreeMap::new();
        for (i, page) in pages.iter().enumerate() {
            for tail in page.split("<a id=\"").skip(1) {
                let (id, _) = tail.split_once('"').unwrap();
                assert!(owners.insert(id, i).is_none(), "{id}");
            }
        }
        let mut files = vec![];
        for (i, page) in pages.iter().enumerate() {
            for suffix in ["md", "annotated.md"] {
                let mut out = String::new();
                for line in page.lines() {
                    if suffix == "md" && line.starts_with("<!-- table ") {
                        continue;
                    }
                    let mut rest = line;
                    while let Some((before, after)) = rest.split_once("href=\"#") {
                        let (key, tail) = after.split_once('"').unwrap();
                        let owner = owners[key];
                        write!(out, "{before}href=\"").unwrap();
                        if owner != i {
                            write!(out, "en-{:02}.{suffix}", owner + 1).unwrap();
                        }
                        write!(out, "#{key}\"").unwrap();
                        rest = tail;
                    }
                    writeln!(out, "{rest}").unwrap();
                }
                let body = format!("{}\n", out.trim_end());
                let count = cost(&body);
                assert!(count <= PAGE_LIMIT, "{count} expressions");
                assert!(!body.contains("<table") && !body.contains("\\operatorname"));
                assert!(!body.contains("\\\\#"));
                assert!(!body.replace("$`", "").replace("`$", "").contains('$'));
                files.push((format!("en-{:02}.{suffix}", i + 1), body));
            }
        }
        files
    }

    #[cfg(test)]
    pub(in crate::documents::fixed_views) fn project(
        root: &Path,
        views: &FixedViews,
        write_files: bool,
        revision: &str,
    ) {
        for (name, files) in emit(root, views, revision) {
            let folder = root
                .join("registry/markdown-inline-styles/candidates")
                .join(revision)
                .join(name);
            freeze(&folder, files, write_files);
        }
    }

    #[allow(clippy::too_many_lines)] // Resolve all document-local routes before projection.
    pub(in crate::documents) fn emit(
        root: &Path,
        views: &FixedViews,
        revision: &str,
    ) -> BTreeMap<String, Vec<(String, String)>> {
        let mut output = BTreeMap::new();
        let dir = root.join("documents/paper");
        let explainer = dir.join("explainer/explainer.tex");
        let explanation = std::fs::read_to_string(&explainer).unwrap();
        let locations = locations(root, views);
        let paper = paper_tables(root, views, &locations);
        let short = direct(&explainer);
        assert_eq!((short.len(), paper.len()), (3, 43));
        if revision == "089a" {
            crate::documents::plan::check_table_witnesses(&paper);
        }

        let graph = ftoo_manifest::seed().unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let catalogue = ftoo_manifest::notation(&book).unwrap();
        let notation = crate::notation::prepare_notation(&catalogue).unwrap();
        let lookup = crate::documents::registry::CheckedPaperLookup::check(root).unwrap();
        notation
            .with_support_scope(|| {
                for (name, tables, context) in [
                    ("explainer-pilot", &short, explanation.as_str()),
                    ("paper-pilot", &paper, ""),
                ] {
                    let mut sites = locations.clone();
                    let mut routes = BTreeMap::new();
                    if context.is_empty() {
                        for (key, destination) in &lookup.paired {
                            assert!(sites.get(key).is_none_or(|text| text != "notwritten"));
                            routes.insert(
                                key.clone(),
                                format!(
                                    "../../../../../generated/paper/paper.pdf#page={}",
                                    destination.page
                                ),
                            );
                        }
                    }
                    if revision == "089a" {
                        crate::documents::destinations::table_sites(
                            tables
                                .iter()
                                .map(|table| (table.key.as_str(), table.title.as_str())),
                            &lookup.paired,
                            &mut sites,
                            &mut routes,
                            !context.is_empty(),
                        );
                    }
                    let mut counter = 0;
                    for table in tables {
                        if revision == "086a" {
                            let local = format!("#{}", fragment(&table.key));
                            let previous = routes.insert(table.key.clone(), local);
                            assert!(!previous.is_some_and(|route| route.starts_with('#')));
                            if !table.title.is_empty() {
                                counter += 1;
                                sites.insert(table.key.clone(), format!("Table {counter}"));
                            }
                        }
                        for (i, record) in table.grid.rows().body.iter().enumerate() {
                            let first = &record[0].content;
                            if first.starts_with("\\gatescalerow")
                                || first.starts_with("\\appblockrow")
                            {
                                let mut args = &first[first.find('{').unwrap()..];
                                let key = argument(&mut args);
                                routes.insert(key.into(), format!("#{}", fragment(key)));
                                let number =
                                    if revision == "089a" && first.starts_with("\\appblockrow") {
                                        let table_number =
                                            sites[&table.key].strip_prefix("Table ").unwrap();
                                        let section = table_number.split_once('.').unwrap().0;
                                        format!("{section}.{}", i + 1)
                                    } else {
                                        (i + 1).to_string()
                                    };
                                sites.insert(key.into(), number);
                            }
                        }
                    }
                    let mut target = Projection {
                        notation: &notation,
                        locations: &sites,
                        routes,
                        html: true,
                        rich: revision == "089a",
                    };
                    let html = pages(tables, &target, context).pop().unwrap();
                    assert!(!html.contains("\\("));
                    let mut files = vec![("en.html".to_owned(), html)];
                    target.html = false;
                    files.extend(markdown_files(&pages(tables, &target, context)));
                    assert!(
                        files
                            .iter()
                            .all(|(_, file)| !file.contains("[math pending"))
                    );
                    assert!(output.insert(name.to_owned(), files).is_none());
                }
                Ok::<(), crate::notation::NotationAdapterFault>(())
            })
            .unwrap();
        output
    }
}
