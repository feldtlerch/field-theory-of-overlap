//! Exercise target geometry without admitting new inline syntax.
use super::{Cell, FixedViews, NativeEconRow, load, paths};
use crate::documents::plan::DocumentPlan;
use ftoo_manifest::corpus::{CheckedSlot, SlotBlock};
use ftoo_manifest::{StructuredTable, TableCell, TableColumn, TableRows};
use std::collections::BTreeMap;
use std::path::Path;

std::thread_local! {
    pub(in crate::documents) static ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(in crate::documents) fn observe(
    root: &Path,
    plans: &[DocumentPlan],
    slots: &BTreeMap<String, CheckedSlot>,
) {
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
    check_layouts(&views);
    let _ = candidates(&views);
}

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

// Preserve runs that must be resolved together in one physical cell.
// Geometry is checked before any target tries to admit the inline content.
fn check_layouts(views: &FixedViews) {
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

pub(super) fn candidates(views: &FixedViews) -> (String, String) {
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
        let fragment = crate::documents::markdown::grid(table);
        let tex = crate::documents::latex::grid(table);
        assert_eq!(
            crate::documents::markdown::recover_grid(table, &fragment),
            Some(tex.clone())
        );
        assert_eq!(
            crate::documents::latex::recover_grid(table, &tex),
            Some(tex)
        );
        forge.push(fragment);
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
