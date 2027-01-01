//! Checked coarse corpus slots and their document-specific emission.

use super::{
    diagnostics::{AssemblyFault, DocumentError, DocumentIoOperation},
    failure, input,
    registry::{CheckedPaperLookup, PaperLookupError},
};
use crate::UnitSource;
use ftoo_manifest::{
    AssemblySite, AssemblyStage, LanguageCheckedUnits, RuleId,
    corpus::{CheckedSlot, ResultChild, SlotBlock, admit_slot, admit_slot_with_equations},
};
use std::{collections::BTreeMap, path::Path};

type PaperBook = std::cell::OnceCell<Result<CheckedPaperLookup, PaperLookupError>>;

pub(super) fn load_slot(
    root: &Path,
    source: &UnitSource,
    has_child: impl Fn(&str, &str, &str) -> bool,
    lookup: &PaperBook,
) -> Result<CheckedSlot, DocumentError> {
    let draft = crate::parse_slot(source)
        .map_err(|errors| DocumentError::Units(crate::UnitLoadError::Admission(errors)))?;
    let contains_equations = draft
        .blocks
        .iter()
        .any(|block| !super::destinations::slot_displays(block).is_empty());
    if contains_equations {
        let graph = ftoo_manifest::seed().map_err(|error| {
            failure(
                RuleId::M055,
                AssemblyStage::Ownership,
                AssemblySite::Source(input::site(&source.file)),
                AssemblyFault::UnknownToken {
                    value: format!("{error:?}"),
                    expected: vec!["checked notation seed".into()],
                },
            )
        })?;
        let book = ftoo_manifest::addressing(&graph).map_err(|error| {
            failure(
                RuleId::M055,
                AssemblyStage::Ownership,
                AssemblySite::Source(input::site(&source.file)),
                AssemblyFault::UnknownToken {
                    value: format!("{error:?}"),
                    expected: vec!["checked notation address book".into()],
                },
            )
        })?;
        let catalogue = ftoo_manifest::notation(&book).map_err(|error| {
            failure(
                RuleId::M055,
                AssemblyStage::Ownership,
                AssemblySite::Source(input::site(&source.file)),
                AssemblyFault::UnknownToken {
                    value: format!("{error:?}"),
                    expected: vec!["checked notation catalogue".into()],
                },
            )
        })?;
        admit_slot_with_equations(draft, &source.file, has_child, &mut |leaf| {
            let book = if leaf.contains(r"\ftag") {
                let result = lookup.get_or_init(|| CheckedPaperLookup::check(root));
                Some(result.as_ref().map_err(ToString::to_string)?)
            } else {
                None
            };
            let checked = super::equation::screen_operand(leaf, book)?;
            let (pure, _) = super::equation::qualified_operand(&checked);
            let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, pure)
                .map_err(|(range, fault)| format!("{range:?}: {fault:?}"))?;
            let expression = parsed.draft().clone();
            parsed
                .check_corpus()
                .map_err(|fault| format!("{fault:?}"))?;
            Ok(expression)
        })
    } else {
        admit_slot(draft, &source.file, has_child)
    }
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
    })
}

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
    let lookup = std::cell::OnceCell::new();
    for source in &sources {
        let has_child = |unit: &str, document: &str, language: &str| {
            units.units().iter().any(|entry| {
                entry.label().as_str() == unit
                    && entry.document() == document
                    && entry.texts().contains_key(language)
            })
        };
        let checked = load_slot(root, source, has_child, &lookup)?;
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
            || slot.native_uses().iter().any(|(nested,_,_)| unit==*nested)
            || slot.blocks().iter().any(|child| {
                matches!(child, SlotBlock::Equation { draft } if draft.rows.iter().any(|row| row.label.as_ref().is_some_and(|label| label.key == unit)))
                    || matches!(child, SlotBlock::AppBlock { key, .. } | SlotBlock::Gateway { key, .. } if key == unit)
                    || matches!(child, SlotBlock::AppBlock { children, .. } | SlotBlock::Statement { children, .. } | SlotBlock::Result { children, .. } if children.iter().flat_map(ResultChild::leaves).any(|nested| matches!(nested, ResultChild::Equation(draft) if draft.rows.iter().any(|row| row.label.as_ref().is_some_and(|label| label.key == unit)))))
                    || matches!(child, SlotBlock::SeriesList { items } if items.iter().any(|item| item.key == unit || item.children.iter().any(|nested| matches!(nested, ResultChild::Equation(draft) if draft.rows.iter().any(|row| row.label.as_ref().is_some_and(|label| label.key == unit))))))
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
    let mut ordered = Vec::new();
    super::plan::flatten_runs(planned, &mut ordered);
    let mathematics: Vec<_> = ordered
        .into_iter()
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
            ftoo_manifest::corpus::SlotRun::ParagraphLayout(_) => {
                output.push_str(&run.paragraph_prefix().expect("admitted paragraph prefix"));
            }
            ftoo_manifest::corpus::SlotRun::ControlSpace => output.push_str("\\ "),
            ftoo_manifest::corpus::SlotRun::EnSpace => output.push_str("\\enspace "),
            ftoo_manifest::corpus::SlotRun::Quad => output.push_str("\\quad "),
            ftoo_manifest::corpus::SlotRun::QQuad => output.push_str("\\qquad "),
            ftoo_manifest::corpus::SlotRun::Mention(value) => {
                write!(output, "\\texttt{{{value}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::CompanionReference { command, star, key }
            | ftoo_manifest::corpus::SlotRun::PaperTag { command, star, key } => {
                write!(output, "{command}{}{{{key}}}", if *star { "*" } else { "" })
                    .expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::InvisibleHandle { key } => {
                write!(output, "\\handle*{{{key}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::Gloss { term, explanation } => {
                output.push_str("\\gloss{");
                paper_runs_inner(output, term, mathematics, at, source)?;
                output.push_str("}{");
                paper_runs_inner(output, explanation, mathematics, at, source)?;
                output.push('}');
            }
            ftoo_manifest::corpus::SlotRun::Quoted { children } => {
                output.push_str("\\quoted{");
                paper_runs_inner(output, children, mathematics, at, source)?;
                output.push('}');
            }
            ftoo_manifest::corpus::SlotRun::GradeWord { word } => {
                write!(output, "\\gradeword{{{word}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::RegisterName { word } => {
                write!(output, "\\registername{{{word}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::Virtue { word, companion } => {
                let prefix = if *companion { "paper" } else { "" };
                write!(output, "\\{prefix}virtue{{{word}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::VisibleHandle { key } => {
                write!(output, "\\handle{{{key}}}").expect("string write");
            }
            ftoo_manifest::corpus::SlotRun::BibliographyCitation { command, keys } => {
                write!(output, "{command}{{{}}}", keys.join(",")).expect("string write");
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

fn slot_break(left: &SlotBlock, right: &SlotBlock) -> bool {
    match (left, right) {
        (SlotBlock::Equation { draft }, _) => draft.layout.blank_after,
        (_, SlotBlock::Equation { draft }) => draft.layout.blank_before,
        _ => true,
    }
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
        if index > 0 && slot_break(&slot.blocks()[index - 1], child) {
            output.push('\n');
        }
        match child {
            ftoo_manifest::corpus::SlotBlock::Granting { .. } => {
                unreachable!("checked result child")
            }
            ftoo_manifest::corpus::SlotBlock::Table { .. } => {
                let Some(super::plan::PlainBlock::Table(grid)) = &block.plain else {
                    unreachable!("planned corpus table")
                };
                output.push_str(&super::latex::grid(grid));
                output.push('\n');
            }
            ftoo_manifest::corpus::SlotBlock::Equation { .. } => {
                let Some(super::plan::PlainBlock::Equation(eq)) = &block.plain else {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(slot.source())),
                        AssemblyFault::UnknownToken {
                            value: slot.id().into(),
                            expected: vec!["planned equation".into()],
                        },
                    ));
                };
                output.push_str(&super::equation::render_latex(eq));
                output.push('\n');
            }
            ftoo_manifest::corpus::SlotBlock::Refrain { quoted, .. } => {
                output.push_str(if *quoted {
                    "\\paperrefrain{}{"
                } else {
                    "\\refrain{}{"
                });
                super::latex::prose_inline(&mut output, &block.runs);
                output.push_str("}\n");
            }
            ftoo_manifest::corpus::SlotBlock::RefrainBody {
                companion, runs, ..
            } => {
                output.push_str(if *companion {
                    "\\paperrefrain{}{"
                } else {
                    "\\refrain{}{"
                });
                paper_runs(&mut output, runs, &block.runs, slot.source())?;
                output.push_str("}\n");
            }
            ftoo_manifest::corpus::SlotBlock::FormalNote { layout, runs } => {
                output.push_str(&super::plan::formal_opening(layout));
                paper_runs(&mut output, runs, &block.runs, slot.source())?;
                output.push_str("}\n");
            }
            entry @ (SlotBlock::SeriesList { .. }
            | SlotBlock::AppBlock { .. }
            | SlotBlock::Gateway { .. }) => {
                let items = super::plan::numbered_entries(entry);
                let Some(super::plan::PlainBlock::SeriesList { items: planned }) = &block.plain
                else {
                    return Err(refrain_fault(slot, slot.id(), "missing series plan"));
                };
                if items.len() != planned.len() {
                    return Err(refrain_fault(slot, slot.id(), "series item count"));
                }
                let list = matches!(entry, SlotBlock::SeriesList { .. });
                if list {
                    output.push_str("\\begin{serieslist}\n");
                }
                for ((kind, key, heading, children), term) in items.into_iter().zip(planned) {
                    if kind != term.kind
                        || term.key != key
                        || !matches!(heading, [ftoo_manifest::corpus::SlotRun::Text(title)] if title == &term.title)
                        || children.len() != term.children.len()
                    {
                        return Err(refrain_fault(slot, slot.id(), "series item owner"));
                    }
                    output.push_str(&term.opening());
                    for (index, (child, projected)) in
                        children.iter().zip(&term.children).enumerate()
                    {
                        if index > 0
                            && match (&children[index - 1], child) {
                                (ResultChild::Equation(eq), _) => eq.layout.blank_after,
                                (_, ResultChild::Equation(eq)) => eq.layout.blank_before,
                                _ => true,
                            }
                        {
                            output.push('\n');
                        }
                        output.push_str(term.indent());
                        match (child, projected) {
                            (
                                ResultChild::Paragraph(runs),
                                super::equation::ResultChildPlan::Paragraph(planned),
                            ) => paper_runs(&mut output, runs, planned, slot.source())?,
                            (
                                ResultChild::Equation(_),
                                super::equation::ResultChildPlan::Equation(eq),
                            ) => output.push_str(&super::equation::render_latex(eq)),
                            _ => return Err(refrain_fault(slot, slot.id(), "series item child")),
                        }
                        output.push('\n');
                    }
                }
                if list {
                    output.push_str("\\end{serieslist}\n");
                }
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
                for (paragraphs, planned) in items.iter().zip(planned_items) {
                    output.push_str("\\item ");
                    for (position, (runs, item_plan)) in paragraphs.iter().zip(planned).enumerate()
                    {
                        if position > 0 {
                            output.push_str("\n\n");
                        }
                        paper_runs(&mut output, runs, item_plan, slot.source())?;
                    }
                    output.push('\n');
                }
                output.push_str("\\end{itemize}\n");
            }
            SlotBlock::Result { children, .. }
            | SlotBlock::Statement { children, .. }
            | SlotBlock::Epist { children, .. } => {
                let key = match child {
                    SlotBlock::Result { header, .. } => header.key().unwrap_or_default(),
                    SlotBlock::Statement { label, .. } | SlotBlock::Epist { label, .. } => label,
                    _ => unreachable!("checked container"),
                };
                let Some(result) = &block.result else {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(slot.source())),
                        AssemblyFault::UnknownToken {
                            value: key.to_owned(),
                            expected: vec!["planned result".into()],
                        },
                    ));
                };
                let agrees = match child {
                    SlotBlock::Result {
                        kind,
                        grade,
                        grade_gap,
                        ..
                    } => {
                        result.kind == super::plan::ContainerKind::Result(*kind)
                            && result.grade == *grade
                            && result.grade_gap == *grade_gap
                    }
                    SlotBlock::Statement { grade, .. } => {
                        result.kind == super::plan::ContainerKind::Statement
                            && result.grade == *grade
                    }
                    SlotBlock::Epist { reference, .. } => {
                        matches!(&result.kind, super::plan::ContainerKind::Epist { reference: key, .. } if key == reference)
                    }
                    _ => false,
                };
                if !agrees
                    || result.key != key
                    || result.children.len()
                        != children
                            .iter()
                            .flat_map(ftoo_manifest::corpus::ResultChild::leaves)
                            .count()
                {
                    return Err(failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(input::site(slot.source())),
                        AssemblyFault::UnknownToken {
                            value: key.to_owned(),
                            expected: vec!["matching checked result fields".into()],
                        },
                    ));
                }
                output.push_str(&result.opening());
                if let Some(grade) = result.grade {
                    write!(output, "\\grade{{{}}}", grade.name()).expect("string write");
                }
                if result.grade_gap {
                    output.push_str("\\PaperGradeGap{-2pt}");
                }
                for effect in &result.effects {
                    output.push_str(effect);
                }
                output.push('\n');
                for (offset, ((position, child), planned)) in children
                    .iter()
                    .enumerate()
                    .flat_map(|(position, child)| child.leaves().map(move |leaf| (position, leaf)))
                    .zip(&result.children)
                    .enumerate()
                {
                    if result.paragraph_break(offset) {
                        output.push('\n');
                    }
                    if let Some(grant) = result
                        .grants
                        .iter()
                        .find(|grant| grant.range.start == offset)
                    {
                        writeln!(output, "  {}", grant.opening).expect("string write");
                    }
                    output.push_str("  ");
                    match (child, planned) {
                        (
                            ftoo_manifest::corpus::ResultChild::Block(inner),
                            super::equation::ResultChildPlan::Use { unit, site, runs },
                        ) if matches!(inner.as_ref(),SlotBlock::Use {unit:source,..} if source==unit)
                            && *site
                                == block.site.child("children").child(&position.to_string()) =>
                        {
                            super::latex::prose_inline(&mut output, runs);
                        }
                        (
                            ftoo_manifest::corpus::ResultChild::Paragraph(runs),
                            super::equation::ResultChildPlan::Paragraph(planned),
                        ) => paper_runs(&mut output, runs, planned, slot.source())?,
                        (
                            ftoo_manifest::corpus::ResultChild::Equation(_),
                            super::equation::ResultChildPlan::Equation(eq),
                        ) => output.push_str(&super::equation::render_latex(eq)),
                        _ => {
                            return Err(failure(
                                RuleId::M055,
                                AssemblyStage::Emission,
                                AssemblySite::Source(input::site(slot.source())),
                                AssemblyFault::UnknownToken {
                                    value: key.to_owned(),
                                    expected: vec!["matching result child".into()],
                                },
                            ));
                        }
                    }
                    output.push('\n');
                    if result
                        .grants
                        .iter()
                        .any(|grant| grant.range.end == offset + 1)
                    {
                        output.push_str("  \\end{granting}\n");
                    }
                }
                writeln!(output, "\\end{{{}}}", result.kind.name()).expect("string write");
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
        slot.blocks().last(),
        Some(
            ftoo_manifest::corpus::SlotBlock::Heading { .. }
                | ftoo_manifest::corpus::SlotBlock::Refrain { .. }
                | ftoo_manifest::corpus::SlotBlock::RefrainBody { .. }
                | ftoo_manifest::corpus::SlotBlock::FormalNote { .. }
                | ftoo_manifest::corpus::SlotBlock::SeriesList { .. }
                | ftoo_manifest::corpus::SlotBlock::Gateway { .. }
                | ftoo_manifest::corpus::SlotBlock::AppBlock { .. }
                | ftoo_manifest::corpus::SlotBlock::Itemize { .. }
                | ftoo_manifest::corpus::SlotBlock::Statement { .. }
                | ftoo_manifest::corpus::SlotBlock::Epist { .. }
                | ftoo_manifest::corpus::SlotBlock::Result { .. }
                | ftoo_manifest::corpus::SlotBlock::Table { .. }
                | ftoo_manifest::corpus::SlotBlock::Equation { .. }
        )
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
    fn print_edges_use_their_own_side_of_the_display() {
        let paragraph = SlotBlock::Paragraph {
            runs: vec![ftoo_manifest::corpus::SlotRun::Text("Words.".into())],
        };
        for before in ["\n", "\n\n"] {
            for after in ["\n", "\n\n"] {
                let body =
                    format!("Words.{before}\\begin{{equation}}x\\end{{equation}}{after}Words.");
                let draft = ftoo_manifest::corpus::decode_equation(
                    "fixture.tex",
                    &body,
                    body.find("\\begin").unwrap(),
                    &mut |_| Ok(ftoo_manifest::ExprDraft::Literal { value: "x".into() }),
                )
                .unwrap();
                let display = SlotBlock::Equation { draft };
                assert_eq!(slot_break(&paragraph, &display), before == "\n\n");
                assert_eq!(slot_break(&display, &paragraph), after == "\n\n");
            }
        }
    }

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
