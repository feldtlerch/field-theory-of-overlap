//! Checked coarse corpus slots and their document-specific emission.

use super::{
    diagnostics::{AssemblyFault, DocumentError, DocumentIoOperation},
    failure, input,
};
use crate::UnitSource;
use ftoo_manifest::{
    AssemblySite, AssemblyStage, LanguageCheckedUnits, RuleId,
    corpus::{CheckedSlot, admit_slot},
};
use std::{collections::BTreeMap, path::Path};

pub(crate) fn load(
    root: &Path,
    units: &LanguageCheckedUnits,
) -> Result<(BTreeMap<String, CheckedSlot>, Vec<UnitSource>), DocumentError> {
    let directory = "units/corpus";
    if !root.join(directory).try_exists().map_err(|error| {
        input::io_error(DocumentIoOperation::Inspect, &root.join(directory), &error)
    })? {
        return Ok((BTreeMap::new(), Vec::new()));
    }
    let paths = input::discover(root, directory, false)?;
    let sources = input::sources(root, &paths)?;
    let mut slots = BTreeMap::new();
    for source in &sources {
        let draft = crate::parse_slot(source)
            .map_err(|errors| DocumentError::Units(crate::UnitLoadError::Admission(errors)))?;
        let checked = admit_slot(draft, &source.file, |unit, document, language| {
            units.units().iter().any(|entry| {
                entry.label().as_str() == unit
                    && entry.document() == document
                    && entry.texts().contains_key(language)
            })
        })
        .map_err(|fault| {
            failure(
                RuleId::M055,
                AssemblyStage::Ownership,
                AssemblySite::Source(input::site(&source.file)),
                AssemblyFault::UnknownToken {
                    value: format!("{fault:?}"),
                    expected: vec!["checked corpus slot".into()],
                },
            )
        })?;
        let id = checked.id().to_owned();
        if slots.insert(id.clone(), checked).is_some() {
            return Err(failure(
                RuleId::M055,
                AssemblyStage::Ownership,
                AssemblySite::Source(input::site(&source.file)),
                AssemblyFault::UnknownToken {
                    value: id,
                    expected: vec!["unique corpus slot identity".into()],
                },
            ));
        }
    }
    for slot in slots.values() {
        if let [ftoo_manifest::corpus::SlotBlock::Refrain { unit, quoted }] = slot.blocks() {
            if *quoted {
                return Err(refrain_fault(slot, unit, "paper refrain without quotation"));
            }
            let Some(native) = units
                .units()
                .iter()
                .find(|entry| entry.label().as_str() == unit)
            else {
                return Err(refrain_fault(slot, unit, "checked native refrain unit"));
            };
            let Some(text) = native.texts().get(slot.language()) else {
                return Err(refrain_fault(slot, unit, "native refrain language"));
            };
            if native.document() != "paper-pilot"
                || !native.math().is_empty()
                || !native.documentary_targets().is_empty()
                || !text.occurrences().is_empty()
                || !text.tag_occurrences().is_empty()
                || !text.handle_occurrences().is_empty()
                || !text.reference_occurrences().is_empty()
                || !text.virtue_occurrences().is_empty()
                || !text.bibliography_citations().is_empty()
                || text.text().contains('@')
            {
                return Err(refrain_fault(slot, unit, "plain native refrain text"));
            }
            let owners = slots
                .values()
                .filter(|candidate| {
                    matches!(candidate.blocks(), [ftoo_manifest::corpus::SlotBlock::Refrain { unit: other, quoted: false }] if other == unit)
                        && candidate.document() == "paper-pilot"
                })
                .count();
            if owners != 1 || (!quoted && slot.document() != "paper-pilot") {
                return Err(refrain_fault(slot, unit, "one paper refrain owner"));
            }
        }
    }
    Ok((slots, sources))
}

fn refrain_fault(slot: &CheckedSlot, unit: &str, reason: &str) -> DocumentError {
    failure(
        RuleId::M055,
        AssemblyStage::Ownership,
        AssemblySite::Source(input::site(slot.source())),
        AssemblyFault::UnknownToken {
            value: unit.into(),
            expected: vec![reason.into()],
        },
    )
}

pub(super) fn physical_owner<'a>(
    unit: &'a str,
    document: &str,
    slots: &'a BTreeMap<String, CheckedSlot>,
) -> &'a str {
    for (id, slot) in slots {
        if slot.document() == document && (unit == id
            || unit.starts_with(&format!("{id}::paragraph:"))
            || slot.blocks().iter().any(|child| {
                matches!(child, ftoo_manifest::corpus::SlotBlock::Use { unit: nested, .. } if unit == nested)
                    || matches!(child, ftoo_manifest::corpus::SlotBlock::Refrain { unit: nested, .. } if unit == nested)
            })
        ) {
            return id;
        }
    }
    unit
}

fn paper_text(value: &str) -> String {
    super::latex::prose_text(value)
        .replace('—', "---")
        .replace('“', "``")
        .replace('”', "''")
        .replace('’', "'")
}

fn paper_runs(
    output: &mut String,
    runs: &[ftoo_manifest::corpus::SlotRun],
    planned: &[super::plan::Inline],
    source: &str,
) -> Result<(), DocumentError> {
    let mathematics: Vec<_> = planned
        .iter()
        .filter_map(|run| match run {
            super::plan::Inline::Math { latex, .. } => Some(latex.as_str()),
            _ => None,
        })
        .collect();
    let mut at = 0;
    paper_runs_inner(output, runs, &mathematics, &mut at, source)?;
    if at != mathematics.len() {
        return Err(failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(input::site(source)),
            AssemblyFault::UnknownToken {
                value: "extra planned corpus mathematics".into(),
                expected: vec!["one planned expression per source math run".into()],
            },
        ));
    }
    Ok(())
}

fn paper_runs_inner(
    output: &mut String,
    runs: &[ftoo_manifest::corpus::SlotRun],
    mathematics: &[&str],
    at: &mut usize,
    source: &str,
) -> Result<(), DocumentError> {
    use std::fmt::Write as _;
    for run in runs {
        match run {
            ftoo_manifest::corpus::SlotRun::Math { .. } => {
                let Some(latex) = mathematics.get(*at) else {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(source)),
                        AssemblyFault::UnknownToken {
                            value: "corpus mathematics".into(),
                            expected: vec!["matching planned checked expression".into()],
                        },
                    ));
                };
                write!(output, "${latex}$").expect("string write");
                *at += 1;
            }
            ftoo_manifest::corpus::SlotRun::Text(value) => output.push_str(&paper_text(value)),
            ftoo_manifest::corpus::SlotRun::EnSpace => output.push_str("\\enspace "),
            ftoo_manifest::corpus::SlotRun::Mention(value) => {
                write!(output, "\\texttt{{{value}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::PaperTag { command, star, key } => {
                write!(output, "{command}{}{{{key}}}", if *star { "*" } else { "" })
                    .expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::InvisibleHandle { key } => {
                write!(output, "\\handle*{{{key}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::Reference { command, key } => {
                write!(output, "{command}{{{key}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::Style { kind, children } => {
                let command = match kind {
                    ftoo_manifest::corpus::SlotStyle::Strong => "textbf",
                    ftoo_manifest::corpus::SlotStyle::Emphasis => "emph",
                };
                write!(output, "\\{command}{{").expect("string write");
                paper_runs_inner(output, children, mathematics, at, source)?;
                output.push('}');
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Each admitted child keeps its checked plan fields at the emission site.
pub(super) fn fragment(
    slot: &CheckedSlot,
    blocks: &[super::plan::Block],
) -> Result<String, DocumentError> {
    use std::fmt::Write as _;
    if blocks.len() != slot.blocks().len() {
        return Err(failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(input::site(slot.source())),
            AssemblyFault::UnknownToken {
                value: blocks.len().to_string(),
                expected: vec![format!("{} ordered slot children", slot.blocks().len())],
            },
        ));
    }
    let mut output = String::new();
    for (index, (child, block)) in slot.blocks().iter().zip(blocks).enumerate() {
        if index > 0 {
            output.push('\n');
        }
        match child {
            ftoo_manifest::corpus::SlotBlock::Refrain { quoted, .. } => {
                output.push_str(if *quoted {
                    "\\paperrefrain{}{"
                } else {
                    "\\refrain{}{"
                });
                super::latex::prose_inline(&mut output, &block.runs);
                output.push_str("}\n");
            }
            ftoo_manifest::corpus::SlotBlock::Itemize { items } => {
                output.push_str("\\begin{itemize}[leftmargin=*]\n");
                let Some(super::plan::PlainBlock::Itemize {
                    items: planned_items,
                }) = &block.plain
                else {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(slot.source())),
                        AssemblyFault::UnknownToken {
                            value: "itemize plan".into(),
                            expected: vec!["checked item runs".into()],
                        },
                    ));
                };
                for (runs, planned) in items.iter().zip(planned_items) {
                    output.push_str("\\item ");
                    paper_runs(&mut output, runs, planned, slot.source())?;
                    output.push('\n');
                }
                output.push_str("\\end{itemize}\n");
            }
            ftoo_manifest::corpus::SlotBlock::Result {
                kind,
                key,
                grade,
                grade_gap,
                children,
                ..
            } => {
                let Some(result) = &block.result else {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(slot.source())),
                        AssemblyFault::UnknownToken {
                            value: key.clone(),
                            expected: vec!["planned result".into()],
                        },
                    ));
                };
                if result.kind != *kind
                    || result.key != *key
                    || result.grade != *grade
                    || result.grade_gap != *grade_gap
                    || result.children.len() != children.len()
                {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(slot.source())),
                        AssemblyFault::UnknownToken {
                            value: key.clone(),
                            expected: vec!["matching checked result fields".into()],
                        },
                    ));
                }
                write!(output, "\\begin{{{}}}[\\hdr{{{key}}}]", kind.name()).expect("string write");
                if let Some(grade) = grade {
                    write!(output, "\\grade{{{}}}", grade.name()).expect("string write");
                }
                if *grade_gap {
                    output.push_str("\\PaperGradeGap{-2pt}");
                }
                output.push('\n');
                for (runs, planned) in children.iter().zip(&result.children) {
                    output.push_str("  ");
                    paper_runs(&mut output, runs, planned, slot.source())?;
                    output.push('\n');
                }
                writeln!(output, "\\end{{{}}}", kind.name()).expect("string write");
                return Ok(output);
            }
            ftoo_manifest::corpus::SlotBlock::Heading {
                level,
                star,
                title,
                label,
            } => {
                write!(output, "\\{level}{}{{", if *star { "*" } else { "" })
                    .expect("string write");
                paper_runs(&mut output, title, &block.runs, slot.source())?;
                writeln!(output, "}}").expect("string write");
                if !label.is_empty() {
                    writeln!(output, "\\label{{{label}}}").expect("string write");
                }
            }
            ftoo_manifest::corpus::SlotBlock::Use { unit, .. } => {
                if block.unit != *unit {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(slot.source())),
                        AssemblyFault::UnknownToken {
                            value: block.unit.clone(),
                            expected: vec![unit.clone()],
                        },
                    ));
                }
                if let Some(econ) = &block.econ {
                    output.push_str(&super::econ_fragment_line(block, econ, true)?);
                } else {
                    output.push_str(&super::paragraph_fragment_line(block)?);
                }
            }
            ftoo_manifest::corpus::SlotBlock::Paragraph { runs } => {
                paper_runs(&mut output, runs, &block.runs, slot.source())?;
                output.push('\n');
            }
        }
    }
    if !matches!(
        slot.blocks(),
        [ftoo_manifest::corpus::SlotBlock::Heading { .. }
            | ftoo_manifest::corpus::SlotBlock::Refrain { .. }
            | ftoo_manifest::corpus::SlotBlock::Itemize { .. }]
    ) {
        output.push_str("\\par\n");
    }
    Ok(output)
}

#[cfg(test)]
mod plain_block_tests {
    use super::*;
    use std::fs;

    #[test]
    fn quotation_waits_for_a_checked_owner_link() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let units = crate::load_unit_files(&root).unwrap();
        let temp = std::env::temp_dir().join(format!("ftoo-plain-block-{}", std::process::id()));
        let directory = temp.join("units/corpus");
        fs::create_dir_all(&directory).unwrap();
        let paper = "schema = 1\n[unit]\nid = \"block:refrain:example\"\ndocument = \"paper-pilot\"\ncomposition = \"corpus-slot\"\nlanguage = \"en\"\n[[unit.blocks]]\nkind = \"refrain\"\nquoted = false\nunit = \"sec:refrain:health-floor\"\n";
        let quote = "schema = 1\n[unit]\nid = \"block:quote:example\"\ndocument = \"explainer-pilot\"\ncomposition = \"corpus-slot\"\nlanguage = \"en\"\n[[unit.blocks]]\nkind = \"refrain\"\nquoted = true\nunit = \"sec:refrain:health-floor\"\n";
        fs::write(directory.join("paper.toml"), paper).unwrap();
        assert!(load(&temp, &units).is_ok());
        fs::write(directory.join("quote.toml"), quote).unwrap();
        assert!(
            format!("{:?}", load(&temp, &units).unwrap_err())
                .contains("paper refrain without quotation")
        );
        fs::remove_dir_all(&temp).unwrap();
    }
}
