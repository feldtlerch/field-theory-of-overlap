//! Strict native input for a bounded ordered corpus slot.

use crate::{UnitSource, units::toml};
use ftoo_manifest::{
    MathSpacingIntent, RuleId, ShapeKind, UnitDiagnostic, UnitErrors, UnitFault, UnitSite,
    UnitStage,
    corpus::{
        AnnotationRun, ArrayColumns, CheckingScope, DisplayChecking, EquationDraft, EquationKind,
        EquationLabel, EquationNodeDraft, EquationRowDraft, EquationTagCells, GridKind,
        NumberingEvent, NumberingKind, ResultChild, ResultGradeCode, ResultKind, RowGap,
        SeriesFamily, SeriesItem, Site, SlotBlock, SlotDraft, SlotPaperMint, SlotResultHeader,
        SlotRun, SlotStyle, Suppression,
    },
};
use toml::Node;
#[cfg(test)]
mod tests;

fn field<'a>(node: &'a Node, name: &str) -> Result<&'a Node, Box<UnitDiagnostic>> {
    node.fields
        .iter()
        .find(|(key, _, _)| key == name)
        .map(|(_, _, value)| value)
        .ok_or_else(|| {
            Box::new(UnitDiagnostic {
                rule: RuleId::M004,
                stage: UnitStage::Shape,
                unit: None,
                language: None,
                site: node.site.child(name),
                fault: UnitFault::MissingField { name: name.into() },
            })
        })
}

fn token(site: UnitSite, value: String, expected: &[&str]) -> Box<UnitDiagnostic> {
    Box::new(UnitDiagnostic {
        rule: RuleId::M004,
        stage: UnitStage::Shape,
        unit: None,
        language: None,
        site,
        fault: UnitFault::UnknownToken {
            value,
            expected: expected.iter().map(|value| (*value).into()).collect(),
        },
    })
}

fn string(node: &Node) -> Result<String, Box<UnitDiagnostic>> {
    Ok(toml::string(node)?.value)
}

fn boolean(node: &Node, text: &str) -> Result<bool, Box<UnitDiagnostic>> {
    toml::typed(node, ShapeKind::Boolean)?;
    Ok(toml::raw(node, text) == "true")
}

fn integer(node: &Node, text: &str) -> Result<usize, Box<UnitDiagnostic>> {
    toml::typed(node, ShapeKind::Integer)?;
    toml::raw(node, text).parse().map_err(|_| {
        token(
            node.site.clone(),
            toml::raw(node, text).into(),
            &["nonnegative integer"],
        )
    })
}

fn site(node: &Node, text: &str) -> Result<Site, Box<UnitDiagnostic>> {
    display_range(node, text, false)
}

fn display_range(node: &Node, text: &str, allow_empty: bool) -> Result<Site, Box<UnitDiagnostic>> {
    let fields = toml::fixed(
        node,
        &["path", "start-byte", "end-byte", "start-line", "end-line"],
    )?;
    let site = Site {
        path: string(fields[0])?,
        start_byte: integer(fields[1], text)?,
        end_byte: integer(fields[2], text)?,
        start_line: integer(fields[3], text)?,
        end_line: integer(fields[4], text)?,
    };
    if site.path.is_empty()
        || site.start_byte > site.end_byte
        || (site.start_byte == site.end_byte && !allow_empty)
        || site.start_line == 0
        || site.start_line > site.end_line
    {
        return Err(token(
            node.site.clone(),
            "site".into(),
            &["ordered source range"],
        ));
    }
    Ok(site)
}

fn optional<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    node.fields
        .iter()
        .find(|(key, _, _)| key == name)
        .map(|(_, _, value)| value)
}

fn equation_label(node: &Node, text: &str) -> Result<EquationLabel, Box<UnitDiagnostic>> {
    let fields = toml::fixed(node, &["key", "owner-row", "site"])?;
    let key = string(fields[0])?;
    if key.is_empty() {
        return Err(token(fields[0].site.clone(), key, &["source key"]));
    }
    Ok(EquationLabel {
        key,
        owner_row: integer(fields[1], text)?,
        site: site(fields[2], text)?,
    })
}

fn equation_tag(node: &Node, text: &str) -> Result<EquationTagCells, Box<UnitDiagnostic>> {
    let fields = toml::fixed(node, &["star", "key", "annotation", "site"])?;
    let annotation = toml::typed(fields[2], ShapeKind::Array)?
        .elements
        .iter()
        .map(|run| {
            let kind = string(field(run, "kind")?)?;
            let pair = toml::fixed(run, &["kind", "source"])?;
            let value = string(pair[1])?;
            match kind.as_str() {
                "prose" => Ok(AnnotationRun::Prose(value)),
                "command" if AnnotationRun::valid_command(&value) => {
                    Ok(AnnotationRun::Command(value))
                }
                "line-break" if value.is_empty() => Ok(AnnotationRun::LineBreak),
                "math" => Ok(AnnotationRun::RawMath(value)),
                _ => Err(token(
                    pair[0].site.clone(),
                    kind,
                    &["prose", "command", "line-break", "math"],
                )),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(EquationTagCells {
        star: boolean(fields[0], text)?,
        key: string(fields[1])?,
        annotation,
        site: site(fields[3], text)?,
    })
}

fn equation_row(node: &Node, text: &str) -> Result<EquationRowDraft, Box<UnitDiagnostic>> {
    let mut keys = vec!["cells", "site", "gap", "suppression"];
    for key in ["label", "tag"] {
        if optional(node, key).is_some() {
            keys.push(key);
        }
    }
    toml::fixed(node, &keys)?;
    let gap_node = field(node, "gap")?;
    let gap_value = string(gap_node)?;
    let gap = match gap_value.as_str() {
        "none" => RowGap::None,
        "4pt" => RowGap::FourPt,
        _ => return Err(token(gap_node.site.clone(), gap_value, &["none", "4pt"])),
    };
    let suppression_node = field(node, "suppression")?;
    let suppression_value = string(suppression_node)?;
    let suppression = match suppression_value.as_str() {
        "none" => Suppression::None,
        "notag" => Suppression::Notag,
        "nonumber" => Suppression::Nonumber,
        _ => {
            return Err(token(
                suppression_node.site.clone(),
                suppression_value,
                &["none", "notag", "nonumber"],
            ));
        }
    };
    let label = optional(node, "label")
        .map(|value| equation_label(value, text))
        .transpose()?;
    if label.is_some() && suppression != Suppression::None {
        return Err(token(
            node.site.clone(),
            "suppressed label".into(),
            &["numbered row"],
        ));
    }
    let cells_node = field(node, "cells")?;
    let cells_array = toml::typed(cells_node, ShapeKind::Array)?;
    if cells_array.elements.len() > 16 {
        return Err(token(
            cells_node.site.clone(),
            "excess equation cells".into(),
            &["at most 16"],
        ));
    }
    let cells = cells_array
        .elements
        .iter()
        .map(|cell| equation_node(cell, text))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(EquationRowDraft {
        cells,
        site: site(field(node, "site")?, text)?,
        gap,
        suppression,
        label,
        tag: optional(node, "tag")
            .map(|value| equation_tag(value, text))
            .transpose()?,
    })
}

#[allow(clippy::too_many_lines)] // Fixed-field variants share source-site validation.
fn equation_node(node: &Node, text: &str) -> Result<EquationNodeDraft, Box<UnitDiagnostic>> {
    let kind_node = field(node, "kind")?;
    let kind = string(kind_node)?;
    match kind.as_str() {
        "math" => {
            let fields = toml::fixed(node, &["kind", "source", "site"])?;
            let source = string(fields[1])?;
            if source.is_empty() || source.contains('&') || source.contains(r"\\") {
                return Err(token(
                    fields[1].site.clone(),
                    source,
                    &["one math leaf without alignment separators"],
                ));
            }
            Ok(EquationNodeDraft::RawMath {
                source,
                site: site(fields[2], text)?,
            })
        }
        "empty" => {
            let fields = toml::fixed(node, &["kind", "site"])?;
            Ok(EquationNodeDraft::EmptyAlignmentCell {
                site: display_range(fields[1], text, true)?,
            })
        }
        "punctuation" => {
            let fields = toml::fixed(node, &["kind", "mark", "site"])?;
            let mark = string(fields[1])?;
            let mut marks = mark.chars();
            let (Some(mark), None) = (marks.next(), marks.next()) else {
                return Err(token(fields[1].site.clone(), mark, &["one display mark"]));
            };
            Ok(EquationNodeDraft::Punctuation {
                mark,
                site: site(fields[2], text)?,
            })
        }
        "spacing" => {
            let fields = toml::fixed(node, &["kind", "space", "site"])?;
            let value = string(fields[1])?;
            let intent = match value.as_str() {
                " " => MathSpacingIntent::Ordinary,
                "\\qquad" => MathSpacingIntent::DoubleQuad,
                "\\quad" => MathSpacingIntent::Quad,
                "\\," => MathSpacingIntent::Thin,
                "\\;" => MathSpacingIntent::Thick,
                "\\!" => MathSpacingIntent::NegativeThin,
                "\\:" => MathSpacingIntent::Medium,
                "\\ " => MathSpacingIntent::ExplicitSpace,
                _ => {
                    return Err(token(
                        fields[1].site.clone(),
                        value,
                        &[" ", "\\qquad", "\\quad", "\\,", "\\;", "\\!", "\\:", "\\ "],
                    ));
                }
            };
            Ok(EquationNodeDraft::Spacing {
                intent,
                site: site(fields[2], text)?,
            })
        }
        "sequence" => {
            let fields = toml::fixed(node, &["kind", "children", "site"])?;
            let children_array = toml::typed(fields[1], ShapeKind::Array)?;
            if children_array.elements.len() > 8192 {
                return Err(token(
                    fields[1].site.clone(),
                    "excess equation nodes".into(),
                    &["at most 8192"],
                ));
            }
            let children = children_array
                .elements
                .iter()
                .map(|child| equation_node(child, text))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(EquationNodeDraft::Sequence {
                children,
                site: site(fields[2], text)?,
            })
        }
        "boxed" => {
            let fields = toml::fixed(node, &["kind", "child", "site"])?;
            Ok(EquationNodeDraft::Boxed {
                child: Box::new(equation_node(fields[1], text)?),
                site: site(fields[2], text)?,
            })
        }
        "grid" => {
            let fields = toml::fixed(
                node,
                &[
                    "kind",
                    "grid-kind",
                    "rows",
                    "columns",
                    "rules-after",
                    "site",
                ],
            )?;
            let name = string(fields[1])?;
            let kind = match name.as_str() {
                "gathered" => GridKind::Gathered,
                "split" => GridKind::Split,
                "cases" => GridKind::Cases,
                "pmatrix" => GridKind::Pmatrix,
                "smallmatrix" => GridKind::Smallmatrix,
                "array" => GridKind::Array,
                _ => {
                    return Err(token(
                        fields[1].site.clone(),
                        name,
                        &[
                            "gathered",
                            "split",
                            "cases",
                            "pmatrix",
                            "smallmatrix",
                            "array",
                        ],
                    ));
                }
            };
            let spec = string(fields[3])?;
            let columns = ArrayColumns::parse(&spec).map_err(|_| {
                token(
                    fields[3].site.clone(),
                    spec,
                    &["l/c/r and single | boundaries"],
                )
            })?;
            let rows_array = toml::typed(fields[2], ShapeKind::Array)?;
            if rows_array.elements.len() > 64 {
                return Err(token(
                    fields[2].site.clone(),
                    "excess equation rows".into(),
                    &["at most 64"],
                ));
            }
            Ok(EquationNodeDraft::Grid {
                kind,
                rows: rows_array
                    .elements
                    .iter()
                    .map(|row| equation_row(row, text))
                    .collect::<Result<Vec<_>, _>>()?,
                columns: columns.columns().to_vec(),
                separators: columns.separators().to_vec(),
                rules_after: toml::typed(fields[4], ShapeKind::Array)?
                    .elements
                    .iter()
                    .map(|rule| boolean(rule, text))
                    .collect::<Result<Vec<_>, _>>()?,
                site: site(fields[5], text)?,
            })
        }
        _ => Err(token(
            kind_node.site.clone(),
            kind,
            &[
                "math",
                "empty",
                "punctuation",
                "spacing",
                "sequence",
                "boxed",
                "grid",
            ],
        )),
    }
}

fn display_layout(
    entry: Option<&&Node>,
    text: &str,
    kind: EquationKind,
    starred: bool,
) -> Result<ftoo_manifest::corpus::DisplayLayout, Box<UnitDiagnostic>> {
    let mut layout = ftoo_manifest::corpus::DisplayLayout::default();
    if let Some(entry) = entry {
        let values = toml::fixed(entry, &["prefix", "blank-before", "blank-after"])?;
        layout.prefix = string(values[0])?;
        layout.blank_before = boolean(values[1], text)?;
        layout.blank_after = boolean(values[2], text)?;
        if !layout.matches(kind, starred) {
            return Err(token(
                entry.site.clone(),
                layout.prefix,
                &["matching display layout"],
            ));
        }
    }
    Ok(layout)
}

fn equation(node: &Node, text: &str) -> Result<EquationDraft, Box<UnitDiagnostic>> {
    let mut keys = vec![
        "kind",
        "equation-kind",
        "star",
        "rows",
        "numbering",
        "checking",
        "site",
    ];
    if optional(node, "layout").is_some() {
        keys.push("layout");
    }
    let fields = toml::fixed(node, &keys)?;
    let kind_name = string(fields[1])?;
    let kind = match kind_name.as_str() {
        "equation" => EquationKind::Equation,
        "align" => EquationKind::Align,
        _ => {
            return Err(token(
                fields[1].site.clone(),
                kind_name,
                &["equation", "align"],
            ));
        }
    };
    let numbering = toml::typed(fields[4], ShapeKind::Array)?
        .elements
        .iter()
        .map(|event| {
            let parts = toml::fixed(event, &["row", "kind", "site"])?;
            let name = string(parts[1])?;
            let kind = match name.as_str() {
                "automatic" => NumberingKind::Automatic,
                "starred" => NumberingKind::Starred,
                "notag" => NumberingKind::Notag,
                "nonumber" => NumberingKind::Nonumber,
                _ => {
                    return Err(token(
                        parts[1].site.clone(),
                        name,
                        &["automatic", "starred", "notag", "nonumber"],
                    ));
                }
            };
            Ok(NumberingEvent {
                row: integer(parts[0], text)?,
                kind,
                site: site(parts[2], text)?,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let checking = toml::typed(fields[5], ShapeKind::Array)?
        .elements
        .iter()
        .map(|entry| {
            let parts = toml::fixed(entry, &["class", "scope", "row", "site"])?;
            let class = string(parts[0])?;
            if class != "dynamics" {
                return Err(token(parts[0].site.clone(), class, &["dynamics"]));
            }
            let name = string(parts[1])?;
            let scope = match name.as_str() {
                "container" => CheckingScope::Container,
                "row" => CheckingScope::Row(integer(parts[2], text)?),
                _ => return Err(token(parts[1].site.clone(), name, &["container", "row"])),
            };
            Ok(DisplayChecking {
                class,
                scope,
                site: site(parts[3], text)?,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let rows_array = toml::typed(fields[3], ShapeKind::Array)?;
    if rows_array.elements.len() > 64 {
        return Err(token(
            fields[3].site.clone(),
            "excess equation rows".into(),
            &["at most 64"],
        ));
    }
    let starred = boolean(fields[2], text)?;
    let layout = display_layout(fields.get(7), text, kind, starred)?;
    Ok(EquationDraft {
        layout,
        kind,
        starred,
        rows: rows_array
            .elements
            .iter()
            .map(|row| equation_row(row, text))
            .collect::<Result<Vec<_>, _>>()?,
        numbering,
        checking,
        site: site(fields[6], text)?,
    })
}

fn runs(node: &Node, text: &str) -> Result<Vec<SlotRun>, Box<UnitDiagnostic>> {
    toml::typed(node, ShapeKind::Array)?
        .elements
        .iter()
        .map(|node| run(node, text))
        .collect()
}

fn run(node: &Node, text: &str) -> Result<SlotRun, Box<UnitDiagnostic>> {
    toml::typed(node, ShapeKind::Table)?;
    let discriminator = field(node, "kind")?;
    let kind = string(discriminator)?;
    match kind.as_str() {
        "text" => {
            let fields = toml::fixed(node, &["kind", "decoded"])?;
            Ok(SlotRun::Text(string(fields[1])?))
        }
        "mention" => {
            let fields = toml::fixed(node, &["kind", "text"])?;
            Ok(SlotRun::Mention(string(fields[1])?))
        }
        "math" => {
            let fields = toml::fixed(node, &["kind", "source"])?;
            Ok(SlotRun::Math {
                source: string(fields[1])?,
            })
        }
        "paragraph-layout" => {
            let fields = toml::fixed(node, &["kind", "intent"])?;
            Ok(SlotRun::ParagraphLayout(string(fields[1])?))
        }
        "space" => {
            let fields = toml::fixed(node, &["kind", "space"])?;
            let value = string(fields[1])?;
            match value.as_str() {
                "control-space" => Ok(SlotRun::ControlSpace),
                "en-space" => Ok(SlotRun::EnSpace),
                "quad" => Ok(SlotRun::Quad),
                "qquad" => Ok(SlotRun::QQuad),
                _ => Err(token(
                    fields[1].site.clone(),
                    value,
                    &["control-space", "en-space", "quad", "qquad"],
                )),
            }
        }
        "style" => {
            let fields = toml::fixed(node, &["kind", "style", "children"])?;
            let value = string(fields[1])?;
            let kind = match value.as_str() {
                "strong" => SlotStyle::Strong,
                "emphasis" => SlotStyle::Emphasis,
                _ => {
                    return Err(token(
                        fields[1].site.clone(),
                        value,
                        &["strong", "emphasis"],
                    ));
                }
            };
            Ok(SlotRun::Style {
                kind,
                children: runs(fields[2], text)?,
            })
        }
        "paper-tag" => {
            let fields = toml::fixed(node, &["kind", "command", "star", "key"])?;
            Ok(SlotRun::PaperTag {
                command: string(fields[1])?,
                star: boolean(fields[2], text)?,
                key: string(fields[3])?,
            })
        }
        "invisible-handle" => {
            let fields = toml::fixed(node, &["kind", "key"])?;
            Ok(SlotRun::InvisibleHandle {
                key: string(fields[1])?,
            })
        }
        "reference" => {
            let fields = toml::fixed(node, &["kind", "command", "key"])?;
            Ok(SlotRun::Reference {
                command: string(fields[1])?,
                key: string(fields[2])?,
            })
        }
        _ => semantic_run(node, text, &kind),
    }
}

fn semantic_run(node: &Node, text: &str, kind: &str) -> Result<SlotRun, Box<UnitDiagnostic>> {
    match kind {
        "gloss" => {
            let fields = toml::fixed(node, &["kind", "term", "explanation"])?;
            Ok(SlotRun::Gloss {
                term: runs(fields[1], text)?,
                explanation: runs(fields[2], text)?,
            })
        }
        "quoted" => {
            let fields = toml::fixed(node, &["kind", "children"])?;
            Ok(SlotRun::Quoted {
                children: runs(fields[1], text)?,
            })
        }
        "grade-word" | "register-name" => {
            let fields = toml::fixed(node, &["kind", "word"])?;
            let word = string(fields[1])?;
            Ok(if kind == "grade-word" {
                SlotRun::GradeWord { word }
            } else {
                SlotRun::RegisterName { word }
            })
        }
        "visible-handle" => {
            let fields = toml::fixed(node, &["kind", "key"])?;
            Ok(SlotRun::VisibleHandle {
                key: string(fields[1])?,
            })
        }
        "virtue" => {
            let fields = toml::fixed(node, &["kind", "word", "companion"])?;
            Ok(SlotRun::Virtue {
                word: string(fields[1])?,
                companion: boolean(fields[2], text)?,
            })
        }
        "bibliography-citation" => {
            let fields = toml::fixed(node, &["kind", "command", "keys"])?;
            let keys = toml::typed(fields[2], ShapeKind::Array)?
                .elements
                .iter()
                .map(string)
                .collect::<Result<_, _>>()?;
            Ok(SlotRun::BibliographyCitation {
                command: string(fields[1])?,
                keys,
            })
        }
        "companion-reference" => {
            let fields = toml::fixed(node, &["kind", "command", "star", "key"])?;
            Ok(SlotRun::CompanionReference {
                command: string(fields[1])?,
                star: boolean(fields[2], text)?,
                key: string(fields[3])?,
            })
        }
        _ => Err(token(
            field(node, "kind")?.site.clone(),
            kind.into(),
            &[
                "text",
                "mention",
                "space",
                "style",
                "paper-tag",
                "invisible-handle",
                "visible-handle",
                "grade-word",
                "register-name",
                "virtue",
                "bibliography-citation",
                "gloss",
                "quoted",
                "companion-reference",
                "reference",
            ],
        )),
    }
}

fn optional_grade(node: &Node) -> Result<Option<ResultGradeCode>, Box<UnitDiagnostic>> {
    node.fields
        .iter()
        .find(|(name, _, _)| name == "grade")
        .map(|(_, _, value)| {
            let name = string(value)?;
            ResultGradeCode::from_name(&name).ok_or_else(|| {
                token(
                    value.site.clone(),
                    name,
                    &["nec", "cont-anch", "feas", "cont-comm", "cont"],
                )
            })
        })
        .transpose()
}

fn container_children(
    node: &Node,
    text: &str,
    result: bool,
) -> Result<Vec<ResultChild>, Box<UnitDiagnostic>> {
    toml::typed(field(node, "children")?, ShapeKind::Array)?
        .elements
        .iter()
        .map(|child| {
            let kind = string(field(child, "kind")?)?;
            if !(matches!(kind.as_str(), "paragraph" | "equation" | "use")
                || result && kind == "granting")
            {
                return Err(token(
                    child.site.clone(),
                    kind,
                    &["paragraph", "equation", "use"],
                ));
            }
            match block(child, text)? {
                inclusion @ (SlotBlock::Use { .. } | SlotBlock::Granting { .. }) => {
                    Ok(ResultChild::Block(Box::new(inclusion)))
                }
                SlotBlock::Paragraph { runs } => Ok(ResultChild::Paragraph(runs)),
                SlotBlock::Equation { draft } => Ok(ResultChild::Equation(draft)),
                _ => Err(token(
                    child.site.clone(),
                    "result child".into(),
                    &["paragraph", "equation", "use"],
                )),
            }
        })
        .collect::<Result<Vec<_>, _>>()
}

#[allow(clippy::too_many_lines)] // One parser keeps every closed corpus child kind on the same source node.
fn block(node: &Node, text: &str) -> Result<SlotBlock, Box<UnitDiagnostic>> {
    toml::typed(node, ShapeKind::Table)?;
    let discriminator = field(node, "kind")?;
    let kind = string(discriminator)?;
    match kind.as_str() {
        "gateway" => {
            let fields = toml::fixed(node, &["kind", "key", "title"])?;
            Ok(SlotBlock::Gateway {
                key: string(fields[1])?,
                title: runs(fields[2], text)?,
            })
        }
        "app-block" => {
            toml::fixed(node, &["kind", "key", "title", "children"])?;
            Ok(SlotBlock::AppBlock {
                key: string(field(node, "key")?)?,
                title: runs(field(node, "title")?, text)?,
                children: container_children(node, text, false)?,
            })
        }
        "statement" => {
            let mut keys = vec!["kind", "label", "title", "children"];
            if node.fields.iter().any(|(key, _, _)| key == "grade") {
                keys.push("grade");
            }
            toml::fixed(node, &keys)?;
            Ok(SlotBlock::Statement {
                label: string(field(node, "label")?)?,
                title: runs(field(node, "title")?, text)?,
                grade: optional_grade(node)?,
                children: container_children(node, text, false)?,
            })
        }
        "epist" => {
            let fields = toml::fixed(node, &["kind", "label", "title", "ref", "children"])?;
            Ok(SlotBlock::Epist {
                label: string(fields[1])?,
                title: runs(fields[2], text)?,
                reference: string(fields[3])?,
                children: container_children(node, text, false)?,
            })
        }
        "refrain" => {
            let fields = toml::fixed(node, &["kind", "quoted", "unit"])?;
            Ok(SlotBlock::Refrain {
                quoted: boolean(fields[1], text)?,
                unit: string(fields[2])?,
            })
        }
        "refrain-body" => {
            let fields = toml::fixed(node, &["kind", "companion", "label", "runs"])?;
            Ok(SlotBlock::RefrainBody {
                companion: boolean(fields[1], text)?,
                label: string(fields[2])?,
                runs: runs(fields[3], text)?,
            })
        }
        "formal-note" => {
            let fields = toml::fixed(node, &["kind", "layout", "runs"])?;
            let layout = toml::typed(fields[1], ShapeKind::Array)?
                .elements
                .iter()
                .map(string)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(SlotBlock::FormalNote {
                layout,
                runs: runs(fields[2], text)?,
            })
        }
        "itemize" => {
            let fields = toml::fixed(node, &["kind", "items"])?;
            let items = toml::typed(fields[1], ShapeKind::Array)?
                .elements
                .iter()
                .map(|item| {
                    toml::typed(item, ShapeKind::Table)?;
                    if item.fields.iter().any(|(key, _, _)| key == "runs") {
                        return runs(toml::fixed(item, &["runs"])?[0], text)
                            .map(|paragraph| vec![paragraph]);
                    }
                    let data = toml::fixed(item, &["children"])?;
                    toml::typed(data[0], ShapeKind::Array)?
                        .elements
                        .iter()
                        .map(|child| {
                            let fields = toml::fixed(child, &["kind", "runs"])?;
                            let name = string(fields[0])?;
                            if name != "paragraph" {
                                return Err(token(fields[0].site.clone(), name, &["paragraph"]));
                            }
                            runs(fields[1], text)
                        })
                        .collect()
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(SlotBlock::Itemize { items })
        }
        "series-list" => {
            let fields = toml::fixed(node, &["kind", "items"])?;
            let items = toml::typed(fields[1], ShapeKind::Array)?
                .elements
                .iter()
                .map(|item| {
                    let fields = toml::fixed(item, &["family", "key", "title", "children"])?;
                    let name = string(fields[0])?;
                    let family = SeriesFamily::from_name(&name).ok_or_else(|| {
                        token(
                            fields[0].site.clone(),
                            name,
                            &["bitem", "ritem", "titem", "witem"],
                        )
                    })?;
                    Ok(SeriesItem {
                        family,
                        key: string(fields[1])?,
                        title: runs(fields[2], text)?,
                        children: container_children(item, text, false)?,
                    })
                })
                .collect::<Result<Vec<_>, Box<UnitDiagnostic>>>()?;
            Ok(SlotBlock::SeriesList { items })
        }
        "heading" => {
            let fields = toml::fixed(node, &["kind", "level", "star", "title", "label"])?;
            let level = string(fields[1])?;
            if !matches!(level.as_str(), "section" | "subsection" | "part" | "coda") {
                return Err(token(
                    fields[1].site.clone(),
                    level,
                    &["section", "subsection", "part", "coda"],
                ));
            }
            Ok(SlotBlock::Heading {
                level,
                star: boolean(fields[2], text)?,
                title: runs(fields[3], text)?,
                label: string(fields[4])?,
            })
        }
        "paragraph" => {
            let fields = toml::fixed(node, &["kind", "runs"])?;
            Ok(SlotBlock::Paragraph {
                runs: runs(fields[1], text)?,
            })
        }
        "table" | "structured-table" => {
            let (fields, header) = if kind == "structured-table" {
                let fields = toml::fixed(node, &["kind", "columns", "rows", "header"])?;
                let header = toml::typed(fields[3], ShapeKind::Array)?
                    .elements
                    .iter()
                    .map(string)
                    .collect::<Result<Vec<_>, Box<UnitDiagnostic>>>()?;
                if header.is_empty() {
                    return Err(token(
                        fields[3].site.clone(),
                        "[]".into(),
                        &["nonempty header"],
                    ));
                }
                (fields, header)
            } else {
                (toml::fixed(node, &["kind", "columns", "rows"])?, Vec::new())
            };
            let rows = toml::typed(fields[2], ShapeKind::Array)?
                .elements
                .iter()
                .map(|row| {
                    toml::typed(row, ShapeKind::Array)?
                        .elements
                        .iter()
                        .map(string)
                        .collect()
                })
                .collect::<Result<Vec<_>, Box<UnitDiagnostic>>>()?;
            Ok(SlotBlock::Table {
                header,
                columns: string(fields[1])?,
                rows,
            })
        }
        "equation" => Ok(SlotBlock::Equation {
            draft: equation(node, text)?,
        }),
        "use" => {
            let fields = toml::fixed(node, &["kind", "unit", "role"])?;
            Ok(SlotBlock::Use {
                unit: string(fields[1])?,
                role: string(fields[2])?,
            })
        }
        "granting" => {
            let fields = toml::fixed(node, &["kind", "explanation", "constants", "children"])?;
            let explanation = if toml::typed(fields[1], ShapeKind::Array)?
                .elements
                .is_empty()
            {
                Vec::new()
            } else {
                runs(fields[1], text)?
            };
            let constants = toml::typed(fields[2], ShapeKind::Array)?
                .elements
                .iter()
                .map(string)
                .collect::<Result<Vec<_>, _>>()?;
            let children = toml::typed(fields[3], ShapeKind::Array)?
                .elements
                .iter()
                .map(|child| {
                    let name = string(field(child, "kind")?)?;
                    match name.as_str() {
                        "paragraph" => {
                            let data = toml::fixed(child, &["kind", "runs"])?;
                            Ok(ResultChild::Paragraph(runs(data[1], text)?))
                        }
                        "equation" => Ok(ResultChild::Equation(equation(child, text)?)),
                        _ => Err(token(child.site.clone(), name, &["paragraph", "equation"])),
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(SlotBlock::Granting {
                explanation,
                constants,
                children,
            })
        }
        "result" | "result-unbacked" | "result-title-only" => {
            let mut keys = vec!["kind", "result-kind", "children"];
            if kind == "result" {
                keys.push("target");
            } else {
                keys.push("title");
            }
            if kind != "result-title-only" {
                keys.push("key");
            }

            if node.fields.iter().any(|(name, _, _)| name == "grade") {
                keys.push("grade");
            }
            if node.fields.iter().any(|(name, _, _)| name == "grade-gap") {
                keys.push("grade-gap");
            }
            let mut effects = Vec::new();
            if node.fields.iter().any(|(name, _, _)| name == "effects") {
                keys.push("effects");
                effects = toml::typed(field(node, "effects")?, ShapeKind::Array)?
                    .elements
                    .iter()
                    .map(string)
                    .collect::<Result<Vec<_>, _>>()?;
            }
            toml::fixed(node, &keys)?;
            let kind_node = field(node, "result-kind")?;
            let kind_name = string(kind_node)?;
            let result_kind = ResultKind::from_name(&kind_name).ok_or_else(|| {
                token(
                    kind_node.site.clone(),
                    kind_name,
                    &["insight", "remark", "definition"],
                )
            })?;
            let grade = optional_grade(node)?;
            let grade_gap = node
                .fields
                .iter()
                .find(|(name, _, _)| name == "grade-gap")
                .map(|(_, _, value)| boolean(value, text))
                .transpose()?
                .unwrap_or(false);
            let children = container_children(node, text, true)?;
            Ok(SlotBlock::Result {
                kind: result_kind,
                header: match kind.as_str() {
                    "result" => SlotResultHeader::Registered {
                        target: string(field(node, "target")?)?,
                        key: string(field(node, "key")?)?,
                    },
                    "result-unbacked" => SlotResultHeader::Unbacked {
                        title: string(field(node, "title")?)?,
                        key: string(field(node, "key")?)?,
                    },
                    _ => SlotResultHeader::TitleOnly {
                        title: string(field(node, "title")?)?,
                    },
                },
                grade,
                grade_gap,
                effects,
                children,
            })
        }
        _ => Err(token(
            discriminator.site.clone(),
            kind,
            &[
                "heading",
                "paragraph",
                "use",
                "result",
                "equation",
                "refrain",
                "itemize",
            ],
        )),
    }
}

fn equation_sites(node: &Node) -> Result<Vec<(String, UnitSite)>, Box<UnitDiagnostic>> {
    let rows = toml::typed(field(node, "rows")?, ShapeKind::Array)?;
    let mut sites = Vec::new();
    for row in &rows.elements {
        for name in ["label", "tag"] {
            if let Some((_, _, target)) = row.fields.iter().find(|(key, _, _)| key == name) {
                let key = field(target, "key")?;
                sites.push((string(key)?, key.site.clone()));
            }
        }
    }
    Ok(sites)
}

#[allow(clippy::too_many_lines)] // One source-order pass binds the slot header, runs and mint declarations.
fn parse(source: &UnitSource) -> Result<SlotDraft, Box<UnitDiagnostic>> {
    let text = toml::encoding(source)?;
    let tree = toml::parse(&source.file, text)?;
    toml::numeric(&tree, text)?;
    let root = toml::fixed(&tree, &["schema", "unit"])?;
    toml::typed(root[0], ShapeKind::Integer)?;
    if toml::raw(root[0], text) != "1" {
        return Err(Box::new(UnitDiagnostic {
            rule: RuleId::M003,
            stage: UnitStage::Shape,
            unit: None,
            language: None,
            site: root[0].site.clone(),
            fault: UnitFault::SchemaValue {
                expected: "1".into(),
                actual: toml::raw(root[0], text).into(),
            },
        }));
    }
    let mut keys = vec!["id", "document", "composition", "language", "blocks"];
    if root[1]
        .fields
        .iter()
        .any(|(key, _, _)| key == "documentary-targets")
    {
        keys.push("documentary-targets");
    }
    let fields = toml::fixed(root[1], &keys)?;
    let blocks = toml::typed(fields[4], ShapeKind::Array)?
        .elements
        .iter()
        .map(|node| block(node, text))
        .collect::<Result<Vec<_>, _>>()?;
    let header = match blocks.as_slice() {
        [
            SlotBlock::Result {
                header: SlotResultHeader::Registered { target, key },
                ..
            },
        ] => Some((target, key, "target")),
        [SlotBlock::Gateway { key, .. } | SlotBlock::AppBlock { key, .. }] => {
            Some((key, key, "key"))
        }
        [SlotBlock::Statement { label, .. }]
            if !label.is_empty() && string(fields[1])? == "explainer-pilot" =>
        {
            Some((label, label, "label"))
        }
        [SlotBlock::Statement { label, .. } | SlotBlock::Epist { label, .. }]
            if !label.is_empty() && string(fields[1])? == "paper-pilot" =>
        {
            Some((label, label, "label"))
        }
        _ => None,
    };
    let paper_mint = if let Some((target, key, placement)) = header {
        let targets = field(root[1], "documentary-targets")?;
        toml::typed(targets, ShapeKind::Table)?;
        let declared = field(targets, target)?;
        let declared_key = string(declared)?;
        if declared_key != *key {
            return Err(token(declared.site.clone(), declared_key, &[key]));
        }
        let result_node = &toml::typed(fields[4], ShapeKind::Array)?.elements[0];
        Some(SlotPaperMint {
            selector: target.clone(),
            key: key.clone(),
            declaration: declared.site.clone(),
            placement: field(result_node, placement)?.site.clone(),
        })
    } else {
        None
    };
    let mut handle_sites = Vec::new();
    let mut outer_equation_sites = Vec::new();
    for (block, node) in blocks
        .iter()
        .zip(&toml::typed(fields[4], ShapeKind::Array)?.elements)
    {
        match block {
            SlotBlock::Equation { .. } => outer_equation_sites.extend(equation_sites(node)?),
            SlotBlock::SeriesList { items } => {
                let sources = toml::typed(field(node, "items")?, ShapeKind::Array)?;
                for (item, item_node) in items.iter().zip(&sources.elements) {
                    handle_sites.push((&item.key, field(item_node, "key")?.site.clone()));
                    for child in
                        &toml::typed(field(item_node, "children")?, ShapeKind::Array)?.elements
                    {
                        if string(field(child, "kind")?)? == "equation" {
                            outer_equation_sites.extend(equation_sites(child)?);
                        }
                    }
                }
            }
            SlotBlock::AppBlock { .. } | SlotBlock::Statement { .. } | SlotBlock::Result { .. } => {
                let children = toml::typed(field(node, "children")?, ShapeKind::Array)?;
                for (index, child) in children.elements.iter().enumerate() {
                    if string(field(child, "kind")?)? == "granting" {
                        for inner in
                            &toml::typed(field(child, "children")?, ShapeKind::Array)?.elements
                        {
                            if string(field(inner, "kind")?)? == "equation" {
                                outer_equation_sites.extend(equation_sites(inner)?);
                            }
                        }
                    } else if string(field(child, "kind")?)? == "equation" {
                        outer_equation_sites.extend(equation_sites(child)?);
                    } else if let SlotBlock::Result { children: body, .. } = block
                        && let ResultChild::Paragraph(runs) = &body[index]
                    {
                        let run_nodes =
                            &toml::typed(field(child, "runs")?, ShapeKind::Array)?.elements;
                        for (run, run_node) in runs.iter().zip(run_nodes) {
                            if let SlotRun::VisibleHandle { key } = run {
                                handle_sites.push((key, field(run_node, "key")?.site.clone()));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        if let SlotBlock::Paragraph { runs } = block {
            let run_nodes = &toml::typed(field(node, "runs")?, ShapeKind::Array)?.elements;
            for (run, run_node) in runs.iter().zip(run_nodes) {
                if let SlotRun::InvisibleHandle { key } | SlotRun::VisibleHandle { key } = run {
                    handle_sites.push((key, field(run_node, "key")?.site.clone()));
                }
            }
        }
    }
    let mut handle_mints = Vec::new();
    let mut equation_mints = Vec::new();
    let has_handle_sites = !handle_sites.is_empty();
    if keys.contains(&"documentary-targets") {
        let targets = field(root[1], "documentary-targets")?;
        toml::typed(targets, ShapeKind::Table)?;
        for (key, placement) in handle_sites {
            let declaration = field(targets, key)?;
            if string(declaration)? != *key {
                return Err(token(
                    declaration.site.clone(),
                    key.clone(),
                    &["matching key"],
                ));
            }
            handle_mints.push(SlotPaperMint {
                selector: key.clone(),
                key: key.clone(),
                declaration: declaration.site.clone(),
                placement,
            });
        }
        for (key, placement) in outer_equation_sites {
            if let Some((_, _, declaration)) =
                targets.fields.iter().find(|(name, _, _)| name == &key)
            {
                if string(declaration)? != key {
                    return Err(token(declaration.site.clone(), key, &["matching key"]));
                }
                equation_mints.push(SlotPaperMint {
                    selector: key.clone(),
                    key,
                    declaration: declaration.site.clone(),
                    placement,
                });
            }
        }
        if targets.fields.len()
            != handle_mints.len() + equation_mints.len() + usize::from(paper_mint.is_some())
        {
            return Err(token(
                targets.site.clone(),
                "documentary-targets".into(),
                &["no unplaced targets"],
            ));
        }
    } else if has_handle_sites {
        return Err(token(
            root[1].site.clone(),
            "documentary-targets".into(),
            &["one declaration per handle"],
        ));
    }
    Ok(SlotDraft {
        schema: 1,
        id: string(fields[0])?,
        document: string(fields[1])?,
        composition: string(fields[2])?,
        language: string(fields[3])?,
        paper_mint,
        handle_mints,
        equation_mints,
        blocks,
    })
}

/// Parse one native corpus slot with exclusive fields and closed block and run kinds.
/// # Errors
/// Refuses invalid UTF-8, TOML, schema, field shape, block kind, style or spacing kind.
/// # Panics
/// The nonempty diagnostic conversion cannot fail because parse supplies one diagnostic.
pub fn parse_slot(source: &UnitSource) -> Result<SlotDraft, UnitErrors> {
    parse(source)
        .map_err(|error| UnitErrors::from_diagnostics(vec![*error]).expect("one diagnostic"))
}
