use super::containers::{decode_box, decode_result};
use super::equation::{
    AnnotationRun, ArrayColumns, CheckingScope, DisplayChecking, EquationDraft, EquationKind,
    EquationLabel, EquationNodeDraft, EquationRowDraft, EquationTagCells, GridKind, NumberingEvent,
    NumberingKind, RowGap, Suppression,
};
use super::{
    AccountOwner, AccountPiece, BlockDraft, BlockFields, BlockKind, BlockStatus, EventDraft,
    ImportFault, MathDraft, ParagraphBoundary, ParagraphEdge, Refusal, ResultKind, Run, Site,
    SourceDraft, TableCell, TargetDraft,
};
use std::collections::BTreeSet;

pub type EquationDecodeFault = (Site, String);
type EquationLeafParser<'a> = dyn FnMut(&str) -> Result<Option<crate::ExprDraft>, String> + 'a;

pub(super) fn equation_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_'))
}

fn equation_targets(text: &str, draft: &EquationDraft) -> Vec<TargetDraft> {
    let mut targets = Vec::new();
    for row in &draft.rows {
        if let Some(label) = &row.label {
            let command =
                if text[label.site.start_byte..label.site.end_byte].starts_with("\\ftoolabel") {
                    "\\ftoolabel"
                } else {
                    "\\label"
                };
            targets.push(TargetDraft {
                selector: label.key.clone(),
                exact_key: label.key.clone(),
                source_command: command.into(),
                site: label.site.clone(),
                occurrence: 0,
            });
        }
        if let Some(tag) = &row.tag {
            targets.push(TargetDraft {
                selector: tag.key.clone(),
                exact_key: tag.key.clone(),
                source_command: if tag.star { "\\eqtag*" } else { "\\eqtag" }.into(),
                site: tag.site.clone(),
                occurrence: 0,
            });
        }
    }
    targets.sort_by_key(|target| target.site.start_byte);
    targets
}

impl AnnotationRun {
    /// The closed commands shared by authored tags and native annotation slots.
    #[must_use]
    pub fn valid_command(source: &str) -> bool {
        if matches!(source, r"$\times$" | "$=$") {
            return true;
        }
        let Some((name, _)) = source.split_once('{') else {
            return false;
        };
        let Some((value, end)) = braced(source, name.len()) else {
            return false;
        };
        end == source.len()
            && match name {
                r"\emph" => {
                    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphabetic())
                }
                r"\ftag*" => equation_key(value),
                r"\gradeword" => value == "cont-anch",
                _ => false,
            }
    }
}

fn equation_annotation(
    note: &str,
    parse_math: &mut EquationLeafParser<'_>,
) -> Result<Vec<AnnotationRun>, String> {
    if let Some(boxes) = note
        .strip_prefix(r"\vtop{")
        .and_then(|tail| tail.strip_suffix('}'))
    {
        let (first, next) = braced(boxes, r"\hbox".len()).ok_or("missing first tag line")?;
        let second_box = boxes[next..].trim_start();
        let (second, end) = braced(second_box, r"\hbox".len()).ok_or("missing second tag line")?;
        if !boxes.starts_with(r"\hbox{")
            || !second_box.starts_with(r"\hbox{")
            || end != second_box.len()
            || first.contains(r"\vtop")
            || second.contains(r"\vtop")
        {
            return Err("unsupported stacked tag".into());
        }
        let mut lines = equation_annotation(first, parse_math)?;
        lines.push(AnnotationRun::LineBreak);
        lines.extend(equation_annotation(
            second.strip_prefix(r"\ ").unwrap_or(second),
            parse_math,
        )?);
        return Ok(lines);
    }
    let mut runs = Vec::new();
    let mut rest = note;
    while !rest.is_empty() {
        let open = rest.find(['$', '\\']).unwrap_or(rest.len());
        if open > 0 {
            if rest[..open].contains(['{', '}']) {
                return Err("unbound annotation group".into());
            }
            runs.push(AnnotationRun::Prose(rest[..open].into()));
            rest = &rest[open..];
            continue;
        }
        if rest.starts_with('\\') {
            let at = rest.find('{').ok_or("missing eqtag argument")?;
            let (_, end) = braced(rest, at).ok_or("unclosed eqtag argument")?;
            let command = &rest[..end];
            if !AnnotationRun::valid_command(command) {
                return Err("unsupported eqtag prose command".into());
            }
            runs.push(AnnotationRun::Command(command.into()));
            rest = &rest[end..];
            continue;
        }
        let tail = &rest[open + 1..];
        let close = tail.find('$').ok_or("eqtag math unclosed")?;
        if tail[..close].trim().is_empty() {
            return Err("empty eqtag math".into());
        }
        let source = tail[..close].trim();
        // A relation named in prose has no operands. Keep its exact
        // spelling separate from the checked expression grammar.
        if matches!(source, r"\times" | "=") {
            runs.push(AnnotationRun::Command(format!("${source}$")));
            rest = &tail[close + 1..];
            continue;
        }
        runs.push(match parse_math(source)? {
            Some(expression) => AnnotationRun::Math {
                source: source.into(),
                expression,
            },
            None => AnnotationRun::RawMath(source.into()),
        });
        rest = &tail[close + 1..];
    }
    if runs.is_empty() {
        return Err("empty eqtag annotation".into());
    }
    Ok(runs)
}

fn equation_fault(
    path: &str,
    text: &str,
    start: usize,
    end: usize,
    reason: &str,
) -> EquationDecodeFault {
    (site(path, text, start, end), reason.into())
}

/// Decode equation structure using the existing corpus-math parser supplied by the caller.
/// The callback must parse a complete mathematical leaf and return its notation draft.
/// # Errors
/// Returns a located refusal for unbalanced or unsupported structure or a rejected leaf.
pub fn decode_equation(
    path: &str,
    text: &str,
    start: usize,
    parse_math: &mut impl FnMut(&str) -> Result<crate::ExprDraft, String>,
) -> Result<EquationDraft, EquationDecodeFault> {
    decode_equation_inner(
        path,
        text,
        start,
        &mut |source| parse_math(source).map(Some),
        true,
    )
}

/// Project source-order numbering events without admitting unconverted equation bodies.
/// # Errors
/// Refuses unbalanced environments, unsupported outer displays, or ambiguous row metadata.
#[allow(clippy::too_many_lines)] // One walker owns the balanced outer and row scopes.
pub fn decode_authored_equation_numbering(
    path: &str,
    text: &str,
    start: usize,
    end: usize,
) -> Result<Vec<EquationDraft>, EquationDecodeFault> {
    if start > end
        || end > text.len()
        || !text.is_char_boundary(start)
        || !text.is_char_boundary(end)
    {
        return Err(equation_fault(
            path,
            text,
            start.min(text.len()),
            end.min(text.len()),
            "invalid numbering range",
        ));
    }
    let mut output = Vec::new();
    let mut walker = Walker::new(text, start);
    while let Some((at, next, token)) = walker.next() {
        if at >= end {
            break;
        }
        if let Lexeme::Command("\\begin") = token {
            let (name, _) = braced(text, next)
                .ok_or_else(|| equation_fault(path, text, at, next, "environment name unclosed"))?;
            if matches!(
                name,
                "gather"
                    | "gather*"
                    | "multline"
                    | "multline*"
                    | "flalign"
                    | "flalign*"
                    | "eqnarray"
                    | "eqnarray*"
            ) {
                return Err(equation_fault(
                    path,
                    text,
                    at,
                    next,
                    "unsupported outer numbered environment",
                ));
            }
            if matches!(name, "equation" | "equation*" | "align" | "align*") {
                let (_, body_start, close_at, closed) = equation_environment(path, text, at)?;
                if closed > end {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        closed,
                        "equation crosses numbering range",
                    ));
                }
                let kind = if name.starts_with("equation") {
                    EquationKind::Equation
                } else {
                    EquationKind::Align
                };
                let starred = name.ends_with('*');
                let splits = equation_split(path, text, body_start, close_at, true)?;
                if kind == EquationKind::Equation && splits.len() != 1 {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        closed,
                        "outer equation has multiple rows",
                    ));
                }
                let mut rows = Vec::new();
                let mut numbering = Vec::new();
                for (ordinal, (from, to, gap)) in splits.into_iter().enumerate() {
                    let mut label = None;
                    let mut tag = None;
                    let mut suppression = Suppression::None;
                    let mut row_walker = Walker::new(text, from);
                    while let Some((position, after_command, token)) = row_walker.next() {
                        if position >= to {
                            break;
                        }
                        match token {
                            Lexeme::Command("\\begin") => {
                                let (nested, inner_start, inner_end, after) =
                                    equation_environment(path, text, position)?;
                                if after > to {
                                    return Err(equation_fault(
                                        path,
                                        text,
                                        position,
                                        after,
                                        "nested grid crosses row",
                                    ));
                                }
                                if matches!(
                                    nested.as_str(),
                                    "equation" | "equation*" | "align" | "align*"
                                ) {
                                    return Err(equation_fault(
                                        path,
                                        text,
                                        position,
                                        after,
                                        "nested numbered outer environment",
                                    ));
                                }
                                if !matches!(
                                    nested.as_str(),
                                    "gathered"
                                        | "split"
                                        | "cases"
                                        | "pmatrix"
                                        | "smallmatrix"
                                        | "array"
                                ) {
                                    return Err(equation_fault(
                                        path,
                                        text,
                                        position,
                                        after,
                                        "unsupported inner grid",
                                    ));
                                }
                                let mut inner = Walker::new(text, inner_start);
                                while let Some((inner_at, inner_next, inner_token)) = inner.next() {
                                    if inner_at >= inner_end {
                                        break;
                                    }
                                    if matches!(
                                        inner_token,
                                        Lexeme::Command(
                                            "\\label"
                                                | "\\ftoolabel"
                                                | "\\notag"
                                                | "\\nonumber"
                                                | "\\eqtag"
                                                | "\\tag"
                                        )
                                    ) {
                                        return Err(equation_fault(
                                            path,
                                            text,
                                            inner_at,
                                            inner_next,
                                            "numbering command inside inner grid",
                                        ));
                                    }
                                }
                                row_walker.cursor = after;
                            }
                            Lexeme::Command("\\label" | "\\ftoolabel") => {
                                let (key, after) =
                                    braced(text, after_command).ok_or_else(|| {
                                        equation_fault(
                                            path,
                                            text,
                                            position,
                                            after_command,
                                            "equation label unclosed",
                                        )
                                    })?;
                                if !equation_key(key) || label.is_some() {
                                    return Err(equation_fault(
                                        path,
                                        text,
                                        position,
                                        after,
                                        "duplicate or invalid equation label",
                                    ));
                                }
                                label = Some(EquationLabel {
                                    key: key.into(),
                                    owner_row: ordinal,
                                    site: site(path, text, position, after),
                                });
                                row_walker.cursor = after;
                            }
                            Lexeme::Command("\\notag" | "\\nonumber") => {
                                if suppression != Suppression::None {
                                    return Err(equation_fault(
                                        path,
                                        text,
                                        position,
                                        after_command,
                                        "contradictory suppression",
                                    ));
                                }
                                suppression = if text[position..after_command] == *"\\notag" {
                                    Suppression::Notag
                                } else {
                                    Suppression::Nonumber
                                };
                            }
                            Lexeme::Command("\\eqtag") => {
                                let star = text
                                    .get(after_command..)
                                    .is_some_and(|tail| tail.starts_with('*'));
                                let arg = after_command + usize::from(star);
                                let (key, after_key) = braced(text, arg).ok_or_else(|| {
                                    equation_fault(path, text, position, arg, "eqtag key missing")
                                })?;
                                let (_, after_note) = braced(text, after_key).ok_or_else(|| {
                                    equation_fault(
                                        path,
                                        text,
                                        after_key,
                                        after_key,
                                        "eqtag annotation missing",
                                    )
                                })?;
                                if after_note > to || !equation_key(key) || tag.is_some() {
                                    return Err(equation_fault(
                                        path,
                                        text,
                                        position,
                                        after_note,
                                        "duplicate or invalid eqtag",
                                    ));
                                }
                                tag = Some(EquationTagCells {
                                    star,
                                    key: key.into(),
                                    annotation: Vec::new(),
                                    site: site(path, text, position, after_note),
                                });
                                row_walker.cursor = after_note;
                            }
                            Lexeme::Command("\\tag") => {
                                return Err(equation_fault(
                                    path,
                                    text,
                                    position,
                                    after_command,
                                    "general tag unsupported",
                                ));
                            }
                            _ => {}
                        }
                    }
                    let number_kind = if starred {
                        NumberingKind::Starred
                    } else {
                        match suppression {
                            Suppression::None => NumberingKind::Automatic,
                            Suppression::Notag => NumberingKind::Notag,
                            Suppression::Nonumber => NumberingKind::Nonumber,
                        }
                    };
                    numbering.push(NumberingEvent {
                        row: ordinal,
                        kind: number_kind,
                        site: site(path, text, from, to),
                    });
                    rows.push(EquationRowDraft {
                        cells: vec![EquationNodeDraft::EmptyAlignmentCell {
                            site: site(path, text, from, to),
                        }],
                        site: site(path, text, from, to),
                        gap,
                        suppression,
                        label,
                        tag,
                    });
                }
                output.push(EquationDraft {
                    layout: super::DisplayLayout::default(),
                    kind,
                    starred,
                    rows,
                    numbering,
                    site: site(path, text, at, closed),
                    checking: Vec::new(),
                });
                walker.cursor = closed;
            }
        }
    }
    Ok(output)
}

/// Retain exact source leaves for later checked-notation admission.
/// # Errors
/// Returns a located structural refusal.
pub(super) fn decode_equation_source(
    path: &str,
    text: &str,
    start: usize,
) -> Result<EquationDraft, EquationDecodeFault> {
    decode_equation_inner(path, text, start, &mut |_| Ok(None), false)
}

fn decode_equation_inner(
    path: &str,
    text: &str,
    start: usize,
    parse_math: &mut EquationLeafParser<'_>,
    checked: bool,
) -> Result<EquationDraft, EquationDecodeFault> {
    let (name, body_start, body_end, closed) = equation_environment(path, text, start)?;
    let (kind, starred) = match name.as_str() {
        "equation" => (EquationKind::Equation, false),
        "equation*" => (EquationKind::Equation, true),
        "align" => (EquationKind::Align, false),
        "align*" => (EquationKind::Align, true),
        _ => {
            return Err(equation_fault(
                path,
                text,
                start,
                body_start,
                "unsupported outer equation",
            ));
        }
    };
    let parts = equation_split(path, text, body_start, body_end, true)?;
    let mut rows = Vec::new();
    let mut checking = Vec::new();
    for (row_index, (row_start, row_end, gap)) in parts.into_iter().enumerate() {
        let row = equation_row(
            path,
            text,
            row_start,
            row_end,
            gap,
            row_index,
            None,
            parse_math,
            &mut checking,
        )?;
        rows.push(row);
    }
    let numbering = rows
        .iter()
        .enumerate()
        .map(|(row, row_draft)| NumberingEvent {
            row,
            kind: if starred {
                NumberingKind::Starred
            } else {
                match row_draft.suppression {
                    Suppression::None => NumberingKind::Automatic,
                    Suppression::Notag => NumberingKind::Notag,
                    Suppression::Nonumber => NumberingKind::Nonumber,
                }
            },
            site: row_draft.site.clone(),
        })
        .collect();
    let layout = display_layout(text, start, closed);
    let draft = EquationDraft {
        layout,
        kind,
        starred,
        rows,
        numbering,
        site: site(path, text, start, closed),
        checking,
    };
    if checked {
        super::equation::EquationContainer::admit(draft.clone()).map_err(|fault| {
            equation_fault(path, text, start, closed, &format!("equation {fault:?}"))
        })?;
    }
    Ok(draft)
}

fn equation_environment(
    path: &str,
    text: &str,
    start: usize,
) -> Result<(String, usize, usize, usize), EquationDecodeFault> {
    if command_at(text, start).0 != "\\begin" {
        return Err(equation_fault(
            path,
            text,
            start,
            start.saturating_add(1),
            "equation opening missing",
        ));
    }
    let (_, command_end) = command_at(text, start);
    let (name, mut body_start) = braced(text, command_end)
        .ok_or_else(|| equation_fault(path, text, start, command_end, "equation name unclosed"))?;
    let name = name.to_owned();
    if name == "array" {
        let (spec, after) = braced(text, body_start).ok_or_else(|| {
            equation_fault(
                path,
                text,
                body_start,
                body_start,
                "array specification unclosed",
            )
        })?;
        ArrayColumns::parse(spec).map_err(|_| {
            equation_fault(
                path,
                text,
                body_start,
                after,
                "unsupported array specification",
            )
        })?;
        body_start = after;
    }
    let (closed, matched) = environment_end(text, start).ok_or_else(|| {
        equation_fault(
            path,
            text,
            start,
            text.len(),
            "equation environment unclosed",
        )
    })?;
    if matched != name {
        return Err(equation_fault(
            path,
            text,
            start,
            closed,
            "equation environment mismatch",
        ));
    }
    let close_at = closed - format!("\\end{{{name}}}").len();
    Ok((name, body_start, close_at, closed))
}

/// Split at the current environment depth. Each tuple carries the gap after that row.
fn equation_split(
    path: &str,
    text: &str,
    start: usize,
    end: usize,
    rows: bool,
) -> Result<Vec<(usize, usize, RowGap)>, EquationDecodeFault> {
    let mut walker = Walker::new(text, start);
    let mut depth = 0usize;
    let mut from = start;
    let mut parts = Vec::new();
    while let Some((at, next, token)) = walker.next() {
        if at >= end {
            break;
        }
        match token {
            Lexeme::Open => depth += 1,
            Lexeme::Close => {
                depth = depth.checked_sub(1).ok_or_else(|| {
                    equation_fault(path, text, at, next, "unbalanced equation group")
                })?;
            }
            Lexeme::Command("\\begin") if depth == 0 => {
                let (_, _, _, closed) = equation_environment(path, text, at)?;
                if closed > end {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        closed,
                        "nested equation crosses row",
                    ));
                }
                walker.cursor = closed;
            }
            Lexeme::Command("\\eqtag") if depth == 0 => {
                let arg =
                    next + usize::from(text.get(next..).is_some_and(|tail| tail.starts_with('*')));
                let (_, after_key) = braced(text, arg)
                    .ok_or_else(|| equation_fault(path, text, at, next, "eqtag key missing"))?;
                let (_, after_note) = braced(text, after_key).ok_or_else(|| {
                    equation_fault(path, text, at, after_key, "eqtag annotation missing")
                })?;
                walker.cursor = after_note;
            }
            Lexeme::Command("\\\\") if rows && depth == 0 => {
                let (gap, after) = if text.get(next..).is_some_and(|tail| tail.starts_with('[')) {
                    let close = text[next..end]
                        .find(']')
                        .ok_or_else(|| equation_fault(path, text, next, end, "row gap unclosed"))?;
                    let after = next + close + 1;
                    let gap = RowGap::parse(Some(&text[next + 1..after - 1])).ok_or_else(|| {
                        equation_fault(path, text, next, after, "unsupported row gap")
                    })?;
                    (gap, after)
                } else {
                    (RowGap::None, next)
                };
                parts.push((from, at, gap));
                from = after;
                walker.cursor = after;
            }
            Lexeme::Ampersand if !rows && depth == 0 => {
                parts.push((from, at, RowGap::None));
                from = next;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err(equation_fault(
            path,
            text,
            start,
            end,
            "unbalanced equation group",
        ));
    }
    if !text[from..end].trim().is_empty() || parts.is_empty() {
        parts.push((from, end, RowGap::None));
    }
    Ok(parts)
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // Each located row component is decoded in source order.
fn equation_row(
    path: &str,
    text: &str,
    start: usize,
    end: usize,
    gap: RowGap,
    row_index: usize,
    grid: Option<GridKind>,
    parse_math: &mut EquationLeafParser<'_>,
    checking: &mut Vec<DisplayChecking>,
) -> Result<EquationRowDraft, EquationDecodeFault> {
    let cells = equation_split(path, text, start, end, false)?;
    let mut result = Vec::new();
    let mut label = None;
    let mut tag = None;
    let mut suppression = Suppression::None;
    for (cell_start, cell_end, _) in cells {
        let mut walker = Walker::new(text, cell_start);
        let mut cursor = cell_start;
        let mut children = Vec::new();
        let mut checking_group_close = None;
        while let Some((at, next, token)) = walker.next() {
            if at >= cell_end {
                break;
            }
            match token {
                Lexeme::Open
                    if checking_group_close.is_none()
                        && text[next..cell_end]
                            .trim_start()
                            .starts_with("\\DisplayClass{") =>
                {
                    let (_, after) = braced(text, at).ok_or_else(|| {
                        equation_fault(path, text, at, next, "DisplayClass group unclosed")
                    })?;
                    if after > cell_end {
                        return Err(equation_fault(
                            path,
                            text,
                            at,
                            after,
                            "DisplayClass group crosses cell",
                        ));
                    }
                    checking_group_close = Some(after - 1);
                    cursor = next;
                }
                Lexeme::Close if checking_group_close == Some(at) => {
                    equation_leaf(path, text, cursor, at, parse_math, &mut children)?;
                    checking_group_close = None;
                    cursor = next;
                }
                Lexeme::Command("\\begin") => {
                    equation_leaf(path, text, cursor, at, parse_math, &mut children)?;
                    let node = equation_nested(path, text, at, parse_math, checking)?;
                    let (_, _, _, closed) = equation_environment(path, text, at)?;
                    children.push(node);
                    cursor = closed;
                    walker.cursor = closed;
                }
                Lexeme::Command("\\boxed") => {
                    equation_leaf(path, text, cursor, at, parse_math, &mut children)?;
                    let (inner, after) = braced(text, next).ok_or_else(|| {
                        equation_fault(path, text, at, next, "boxed argument unclosed")
                    })?;
                    let inner_start = next + 1;
                    let mut boxed_children = equation_nodes(
                        path,
                        text,
                        inner_start,
                        inner_start + inner.len(),
                        parse_math,
                        checking,
                    )?;
                    if boxed_children.is_empty() {
                        return Err(equation_fault(
                            path,
                            text,
                            at,
                            after,
                            "empty boxed expression",
                        ));
                    }
                    let child = if boxed_children.len() == 1 {
                        boxed_children.remove(0)
                    } else {
                        EquationNodeDraft::Sequence {
                            children: boxed_children,
                            site: site(path, text, inner_start, after - 1),
                        }
                    };
                    children.push(EquationNodeDraft::Boxed {
                        child: Box::new(child),
                        site: site(path, text, at, after),
                    });
                    cursor = after;
                    walker.cursor = after;
                }
                Lexeme::Command("\\label" | "\\ftoolabel") if grid.is_none() => {
                    equation_leaf(path, text, cursor, at, parse_math, &mut children)?;
                    let (key, after) = braced(text, next).ok_or_else(|| {
                        equation_fault(path, text, at, next, "equation label unclosed")
                    })?;
                    if !equation_key(key)
                        || label
                            .replace(EquationLabel {
                                key: key.into(),
                                owner_row: row_index,
                                site: site(path, text, at, after),
                            })
                            .is_some()
                    {
                        return Err(equation_fault(
                            path,
                            text,
                            at,
                            after,
                            "duplicate or invalid equation label",
                        ));
                    }
                    cursor = after;
                    walker.cursor = after;
                }
                Lexeme::Command("\\notag" | "\\nonumber") if grid.is_none() => {
                    equation_leaf(path, text, cursor, at, parse_math, &mut children)?;
                    if suppression != Suppression::None {
                        return Err(equation_fault(
                            path,
                            text,
                            at,
                            next,
                            "duplicate suppression",
                        ));
                    }
                    suppression = if text[at..next] == *"\\notag" {
                        Suppression::Notag
                    } else {
                        Suppression::Nonumber
                    };
                    cursor = next;
                }
                Lexeme::Command("\\eqtag") if grid.is_none() => {
                    equation_leaf(path, text, cursor, at, parse_math, &mut children)?;
                    let star = text.get(next..).is_some_and(|tail| tail.starts_with('*'));
                    let arg = next + usize::from(star);
                    let (key, after_key) = braced(text, arg)
                        .ok_or_else(|| equation_fault(path, text, at, arg, "eqtag key missing"))?;
                    let (note, after_note) = braced(text, after_key).ok_or_else(|| {
                        equation_fault(path, text, after_key, after_key, "eqtag annotation missing")
                    })?;
                    if tag.is_some() || !equation_key(key) {
                        return Err(equation_fault(
                            path,
                            text,
                            at,
                            after_note,
                            "duplicate or invalid eqtag key",
                        ));
                    }
                    let annotation = equation_annotation(note, parse_math)
                        .map_err(|reason| equation_fault(path, text, at, after_note, &reason))?;
                    tag = Some(EquationTagCells {
                        star,
                        key: key.into(),
                        annotation,
                        site: site(path, text, at, after_note),
                    });
                    cursor = after_note;
                    walker.cursor = after_note;
                }
                Lexeme::Command("\\DisplayClass") => {
                    if grid.is_some() {
                        return Err(equation_fault(
                            path,
                            text,
                            at,
                            next,
                            "nested DisplayClass unsupported",
                        ));
                    }
                    equation_leaf(path, text, cursor, at, parse_math, &mut children)?;
                    let (class, after) = braced(text, next).ok_or_else(|| {
                        equation_fault(path, text, at, next, "DisplayClass argument missing")
                    })?;
                    if class != "dynamics" {
                        return Err(equation_fault(
                            path,
                            text,
                            at,
                            after,
                            "unknown DisplayClass",
                        ));
                    }
                    checking.push(DisplayChecking {
                        class: class.into(),
                        scope: CheckingScope::Row(row_index),
                        site: site(path, text, at, after),
                    });
                    cursor = after;
                    walker.cursor = after;
                }
                Lexeme::Command("\\tag") => {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        next,
                        "general tag unsupported",
                    ));
                }
                Lexeme::Command("\\hline") => {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        next,
                        "hline outside array boundary",
                    ));
                }
                Lexeme::Command(
                    "\\label" | "\\ftoolabel" | "\\notag" | "\\nonumber" | "\\eqtag",
                ) if grid.is_some() => {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        next,
                        "nested equation metadata unsupported",
                    ));
                }
                _ => {}
            }
        }
        equation_leaf(path, text, cursor, cell_end, parse_math, &mut children)?;
        result.push(if children.is_empty() {
            EquationNodeDraft::EmptyAlignmentCell {
                site: site(path, text, cell_start, cell_end),
            }
        } else if children.len() == 1 {
            children.remove(0)
        } else {
            EquationNodeDraft::Sequence {
                children,
                site: site(path, text, cell_start, cell_end),
            }
        });
    }
    Ok(EquationRowDraft {
        cells: result,
        site: site(path, text, start, end),
        gap,
        suppression,
        label,
        tag,
    })
}

fn equation_leaf(
    path: &str,
    text: &str,
    start: usize,
    end: usize,
    parse_math: &mut EquationLeafParser<'_>,
    out: &mut Vec<EquationNodeDraft>,
) -> Result<(), EquationDecodeFault> {
    let raw = &text[start..end];
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let offset = raw.find(trimmed).unwrap_or(0);
    let mut from = start + offset;
    let to = from + trimmed.len();
    if out.last().is_some_and(|node| {
        matches!(
            node,
            EquationNodeDraft::Grid { .. } | EquationNodeDraft::Boxed { .. }
        )
    }) {
        loop {
            from += text[from..to].len() - text[from..to].trim_start().len();
            if from == to {
                return Ok(());
            }
            let rest = &text[from..to];
            if let Some(mark) = rest
                .chars()
                .next()
                .filter(|mark| matches!(mark, ',' | ';' | '.'))
            {
                out.push(EquationNodeDraft::Punctuation {
                    mark,
                    site: site(path, text, from, from + 1),
                });
                from += 1;
                continue;
            }
            let spacing = [
                (r"\qquad", crate::MathSpacingIntent::DoubleQuad),
                (r"\quad", crate::MathSpacingIntent::Quad),
                (r"\,", crate::MathSpacingIntent::Thin),
                (r"\;", crate::MathSpacingIntent::Thick),
                (r"\!", crate::MathSpacingIntent::NegativeThin),
                (r"\:", crate::MathSpacingIntent::Medium),
                (r"\ ", crate::MathSpacingIntent::ExplicitSpace),
            ];
            if let Some((token, intent)) = spacing
                .into_iter()
                .find(|(token, _)| rest.starts_with(token))
            {
                out.push(EquationNodeDraft::Spacing {
                    intent,
                    site: site(path, text, from, from + token.len()),
                });
                from += token.len();
                continue;
            }
            break;
        }
    }
    let expression = parse_math(&text[from..to])
        .map_err(|reason| equation_fault(path, text, from, to, &reason))?;
    out.push(match expression {
        Some(expression) => EquationNodeDraft::Math {
            source: text[from..to].into(),
            expression,
            site: site(path, text, from, to),
        },
        None => EquationNodeDraft::RawMath {
            source: text[from..to].into(),
            site: site(path, text, from, to),
        },
    });
    Ok(())
}

fn equation_nodes(
    path: &str,
    text: &str,
    start: usize,
    end: usize,
    parse_math: &mut EquationLeafParser<'_>,
    checking: &mut Vec<DisplayChecking>,
) -> Result<Vec<EquationNodeDraft>, EquationDecodeFault> {
    let mut nodes = Vec::new();
    let mut walker = Walker::new(text, start);
    let mut cursor = start;
    while let Some((at, next, token)) = walker.next() {
        if at >= end {
            break;
        }
        match token {
            Lexeme::Command("\\begin") => {
                equation_leaf(path, text, cursor, at, parse_math, &mut nodes)?;
                let (_, _, _, closed) = equation_environment(path, text, at)?;
                if closed > end {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        closed,
                        "nested environment crosses group",
                    ));
                }
                nodes.push(equation_nested(path, text, at, parse_math, checking)?);
                cursor = closed;
                walker.cursor = closed;
            }
            Lexeme::Command("\\boxed") => {
                equation_leaf(path, text, cursor, at, parse_math, &mut nodes)?;
                let (inner, after) = braced(text, next).ok_or_else(|| {
                    equation_fault(path, text, at, next, "boxed argument unclosed")
                })?;
                if after > end {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        after,
                        "boxed argument crosses group",
                    ));
                }
                let inner_start = next + 1;
                let mut children = equation_nodes(
                    path,
                    text,
                    inner_start,
                    inner_start + inner.len(),
                    parse_math,
                    checking,
                )?;
                if children.is_empty() {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        after,
                        "empty boxed expression",
                    ));
                }
                let child = if children.len() == 1 {
                    children.remove(0)
                } else {
                    EquationNodeDraft::Sequence {
                        children,
                        site: site(path, text, inner_start, after - 1),
                    }
                };
                nodes.push(EquationNodeDraft::Boxed {
                    child: Box::new(child),
                    site: site(path, text, at, after),
                });
                cursor = after;
                walker.cursor = after;
            }
            Lexeme::Command("\\tag") => {
                return Err(equation_fault(
                    path,
                    text,
                    at,
                    next,
                    "general tag unsupported",
                ));
            }
            _ => {}
        }
    }
    equation_leaf(path, text, cursor, end, parse_math, &mut nodes)?;
    Ok(nodes)
}

fn equation_nested(
    path: &str,
    text: &str,
    start: usize,
    parse_math: &mut EquationLeafParser<'_>,
    checking: &mut Vec<DisplayChecking>,
) -> Result<EquationNodeDraft, EquationDecodeFault> {
    let (name, body_start, body_end, closed) = equation_environment(path, text, start)?;
    let kind = match name.as_str() {
        "gathered" => GridKind::Gathered,
        "split" => GridKind::Split,
        "cases" => GridKind::Cases,
        "pmatrix" => GridKind::Pmatrix,
        "smallmatrix" => GridKind::Smallmatrix,
        "array" => GridKind::Array,
        _ => {
            return Err(equation_fault(
                path,
                text,
                start,
                body_start,
                "nested numbered or unsupported environment",
            ));
        }
    };
    let (columns, separators) = if kind == GridKind::Array {
        let (_, after_name) = braced(text, start + "\\begin".len())
            .ok_or_else(|| equation_fault(path, text, start, body_start, "array opening"))?;
        let (spec, _) = braced(text, after_name).ok_or_else(|| {
            equation_fault(path, text, after_name, body_start, "array specification")
        })?;
        let parsed = ArrayColumns::parse(spec).map_err(|_| {
            equation_fault(
                path,
                text,
                after_name,
                body_start,
                "unsupported array specification",
            )
        })?;
        (parsed.columns().to_vec(), parsed.separators().to_vec())
    } else {
        let count = if kind == GridKind::Gathered { 1 } else { 2 };
        (
            vec![super::equation::ArrayColumn::Center; count],
            vec![false; count + 1],
        )
    };
    let mut rows = Vec::new();
    let mut rules_after = Vec::new();
    for (index, (mut from, to, gap)) in equation_split(path, text, body_start, body_end, true)?
        .into_iter()
        .enumerate()
    {
        let leading = text[from..to].len() - text[from..to].trim_start().len();
        let mut walker = Walker::new(text, from + leading);
        while let Some((at, next, token)) = walker.next() {
            if at >= to {
                break;
            }
            if text[from..at].trim().is_empty() && token == Lexeme::Command("\\hline") {
                if kind != GridKind::Array || index == 0 || rules_after[index - 1] {
                    return Err(equation_fault(
                        path,
                        text,
                        at,
                        next,
                        "hline outside array boundary",
                    ));
                }
                rules_after[index - 1] = true;
                from = next;
                walker.cursor = next;
            } else {
                break;
            }
        }
        rows.push(equation_row(
            path,
            text,
            from,
            to,
            gap,
            index,
            Some(kind),
            parse_math,
            checking,
        )?);
        rules_after.push(false);
    }
    Ok(EquationNodeDraft::Grid {
        kind,
        rows,
        columns,
        separators,
        rules_after,
        site: site(path, text, start, closed),
    })
}

#[cfg(test)]
mod equation_decoder_tests {
    use super::*;

    fn decode(source: &str) -> Result<EquationDraft, EquationDecodeFault> {
        decode_equation("fixture.tex", source, 0, &mut |leaf| {
            if leaf.is_empty() {
                return Err("empty expression".into());
            }
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
    }

    #[test]
    fn nested_rows_and_cells_do_not_split_outer() {
        let source =
            "\\begin{equation}a\\begin{split}x&=y\\\\ &=z\\end{split}b\\label{eq:x}\\end{equation}";
        let draft = decode(source).unwrap();
        assert_eq!(draft.rows.len(), 1);
        assert_eq!(draft.rows[0].cells.len(), 1);
        assert_eq!(
            draft.rows[0].label.as_ref().map(|label| label.key.as_str()),
            Some("eq:x")
        );
        let EquationNodeDraft::Sequence { children, .. } = &draft.rows[0].cells[0] else {
            panic!("ordered sequence")
        };
        assert_eq!(children.len(), 3);
        let EquationNodeDraft::Grid { kind, rows, .. } = &children[1] else {
            panic!("nested grid")
        };
        assert_eq!(*kind, GridKind::Split);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].cells.len(), 2);
        assert!(matches!(
            rows[1].cells[0],
            EquationNodeDraft::EmptyAlignmentCell { .. }
        ));
    }

    #[test]
    fn array_box_and_gap_keep_original_sites() {
        let source =
            "\\begin{equation}\\boxed{a\\begin{cases}x&y\\\\[4pt]z&w\\end{cases}b}\\end{equation}";
        let draft = decode(source).unwrap();
        assert_eq!(draft.rows[0].site.start_byte, "\\begin{equation}".len());
        let EquationNodeDraft::Boxed { child, .. } = &draft.rows[0].cells[0] else {
            panic!("box")
        };
        let EquationNodeDraft::Sequence { children, .. } = child.as_ref() else {
            panic!("box sequence")
        };
        let EquationNodeDraft::Grid { rows, .. } = &children[1] else {
            panic!("cases")
        };
        assert_eq!(rows[0].gap, RowGap::FourPt);
        let array = "\\begin{equation}\\begin{array}{c|c|c}a&b&c\\\\\\hline d&e&f\\end{array}\\end{equation}";
        let draft = decode(array).unwrap();
        let EquationNodeDraft::Grid {
            rules_after,
            separators,
            ..
        } = &draft.rows[0].cells[0]
        else {
            panic!("array")
        };
        assert_eq!(rules_after, &[true, false]);
        assert_eq!(separators, &[false, true, true, false]);
    }

    #[test]
    fn suppression_tag_and_class_are_structural() {
        let draft = decode("\\begin{align}x&y\\notag\\\\z&=w\\eqtag*{eq:z}{plain $x$ note}\\DisplayClass{dynamics}\\end{align}").unwrap();
        assert_eq!(draft.rows.len(), 2);
        assert_eq!(draft.rows[0].suppression, Suppression::Notag);
        assert_eq!(draft.numbering[0].kind, NumberingKind::Notag);
        assert!(
            draft.rows[1]
                .tag
                .as_ref()
                .is_some_and(|tag| tag.star && tag.annotation.len() == 3)
        );
        assert_eq!(draft.checking[0].class, "dynamics");
        let draft = decode("\\begin{align}x\\nonumber\\end{align}").unwrap();
        assert_eq!(draft.rows[0].suppression, Suppression::Nonumber);
        let draft = decode("\\begin{equation}x\\eqtag{eq:x}{left & right}\\end{equation}").unwrap();
        assert_eq!(draft.rows[0].cells.len(), 1);
        assert_eq!(
            draft.rows[0].tag.as_ref().map(|tag| tag.key.as_str()),
            Some("eq:x")
        );
        let grouped =
            decode("\\begin{align}{\\DisplayClass{dynamics}x}&y\\\\z&w\\end{align}").unwrap();
        assert_eq!(grouped.checking.len(), 1);
        assert_eq!(grouped.checking[0].scope, CheckingScope::Row(0));
        assert!(grouped.checking[0].site.end_byte < grouped.rows[1].site.start_byte);
    }

    #[test]
    fn equation_annotation_covers_authored_tagged_alignments() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../documents/paper/parts");
        let mut totals = [0_usize; 4];
        for entry in std::fs::read_dir(root).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "tex") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for entry in decode_authored_equation_numbering("paper", &text, 0, text.len()).unwrap()
            {
                if !entry.rows.iter().any(|row| row.tag.is_some()) {
                    continue;
                }
                let display =
                    decode_equation_source("paper", &text, entry.site.start_byte).unwrap();
                totals[0] += 1;
                for tag in display.rows.iter().filter_map(|row| row.tag.as_ref()) {
                    totals[1] += 1;
                    totals[2] += usize::from(tag.star);
                    totals[3] += tag
                        .annotation
                        .iter()
                        .filter(|part| matches!(part, AnnotationRun::LineBreak))
                        .count();
                }
            }
        }
        assert_eq!(totals, [17, 41, 1, 2]);
    }

    #[test]
    fn equation_annotation_preserves_bounded_commands_and_order() {
        let mut raw = |_: &str| Ok(None);
        let runs = equation_annotation(
            r"\vtop{\hbox{\emph{only} \ftag*{x:y},}
            \hbox{\ $x$, \gradeword{cont-anch}}}",
            &mut raw,
        )
        .unwrap();
        assert!(matches!(
            runs.as_slice(),
            [
                AnnotationRun::Command(_),
                AnnotationRun::Prose(_),
                AnnotationRun::Command(_),
                AnnotationRun::Prose(_),
                AnnotationRun::LineBreak,
                AnnotationRun::RawMath(_),
                AnnotationRun::Prose(_),
                AnnotationRun::Command(_)
            ]
        ));
        for note in [
            r"\emph{}",
            r"\ftag{x:y}",
            r"\ftag*{}",
            r"\gradeword{other}",
            r"\vtop{\hbox{one}}",
            r"\vtop{\hbox{a}\hbox{b}\hbox{c}}",
            r"\other{x}",
        ] {
            assert!(equation_annotation(note, &mut raw).is_err(), "{note}");
        }
    }

    #[test]
    fn located_refusals_cover_closed_forms() {
        for source in [
            "\\begin{equation}x",
            "\\begin{equation}\\begin{array}{@{x}c}x\\end{array}\\end{equation}",
            "\\begin{equation}\\begin{array}{!{x}c}x\\end{array}\\end{equation}",
            "\\begin{equation}\\begin{array}{*{2}{c}}x\\end{array}\\end{equation}",
            "\\begin{equation}\\begin{array}{p{2cm}}x\\end{array}\\end{equation}",
            "\\begin{equation}x\\\\[5pt]y\\end{equation}",
            "\\begin{equation}x\\tag{a}\\end{equation}",
            "\\begin{equation}x\\tag*{a}\\end{equation}",
            "\\begin{equation}\\DisplayClass{other}x\\end{equation}",
            "\\begin{equation}x\\eqtag{a}\\end{equation}",
            "\\begin{equation}x\\eqtag{a}{\\vtop{bad}}\\end{equation}",
        ] {
            let (site, _) = decode(source).unwrap_err();
            assert_eq!(site.path, "fixture.tex");
            assert!(site.end_byte >= site.start_byte, "{source}");
        }
    }

    #[test]
    fn six_named_source_sites_keep_structural_ownership() {
        // The literal callback checks structure only; checked leaf macros belong to S3/S4.
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../documents/paper/parts");
        for (file, label) in [
            ("front.tex", "eq:gen:trich"),
            ("partB.tex", "eq:dyn:stand"),
            ("partD.tex", "eq:pr:span"),
            ("partD.tex", "eq:pr:span-proof"),
            ("appendices.tex", "eq:recov:component"),
        ] {
            let source = std::fs::read_to_string(root.join(file)).unwrap();
            let label_at = source.find(&format!("\\label{{{label}}}")).unwrap();
            let start = source[..label_at].rfind("\\begin{equation}").unwrap();
            let draft = decode_equation(file, &source, start, &mut |_| {
                Ok(crate::ExprDraft::Literal { value: "x".into() })
            })
            .unwrap();
            assert_eq!(draft.rows.len(), 1, "{file}:{label}");
            assert_eq!(
                draft.rows[0].label.as_ref().map(|value| value.key.as_str()),
                Some(label)
            );
        }
        let source = std::fs::read_to_string(root.join("partB.tex")).unwrap();
        let theorem = source.find("\\hdr{dyn:stand}").unwrap();
        let table = source[theorem..].find("\\begin{tabularx}").unwrap() + theorem;
        assert!(table > source.find("\\label{eq:dyn:stand}").unwrap());
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Production {
    Begin,
    End,
    Heading,
    Header,
    Appendix,
    Wrapper,
    Layout,
    Checking,
    Label,
    ParagraphHook,
    Event,
    Style,
    Mention,
    Tag,
    Handle,
    Reference,
    Citation,
    Spacing,
    Escape,
    Opaque,
}

pub(super) const COMMANDS: &[(&str, Production)] = &[
    ("\\begin", Production::Begin),
    ("\\end", Production::End),
    ("\\part", Production::Heading),
    ("\\chapter", Production::Heading),
    ("\\section", Production::Heading),
    ("\\subsection", Production::Heading),
    ("\\subsubsection", Production::Heading),
    ("\\coda", Production::Heading),
    ("\\appendix", Production::Appendix),
    ("\\documentclass", Production::Wrapper),
    ("\\PaperParagraph", Production::Layout),
    ("\\PaperDisplayParagraph", Production::Layout),
    ("\\PaperAlignSep", Production::Layout),
    ("\\PaperBoxEnding", Production::Layout),
    ("\\PaperNeedLines", Production::Layout),
    ("\\secgrade", Production::Checking),
    ("\\grade", Production::Checking),
    ("\\hdr", Production::Header),
    ("\\PaperGradeGap", Production::Layout),
    ("\\spend", Production::Checking),
    ("\\grant", Production::Checking),
    ("\\DeclareQuantity", Production::Checking),
    ("\\label", Production::Label),
    ("\\noindent", Production::ParagraphHook),
    ("\\vspace", Production::Event),
    ("\\par", Production::Event),
    ("\\tableofcontents", Production::Event),
    ("\\printbibliography", Production::Event),
    ("\\ftooindex", Production::Event),
    ("\\clearpage", Production::Event),
    ("\\newpage", Production::Event),
    ("\\pagebreak", Production::Event),
    ("\\nopagebreak", Production::Event),
    ("\\medskip", Production::Event),
    ("\\bigskip", Production::Event),
    ("\\smallskip", Production::Event),
    ("\\begingroup", Production::Event),
    ("\\endgroup", Production::Event),
    ("\\nobreak", Production::Event),
    ("\\emph", Production::Style),
    ("\\textbf", Production::Style),
    ("\\textit", Production::Style),
    ("\\textsc", Production::Style),
    ("\\texttt", Production::Mention),
    ("\\ftag", Production::Tag),
    ("\\ptag", Production::Tag),
    ("\\handle", Production::Handle),
    ("\\ref", Production::Reference),
    ("\\cref", Production::Reference),
    ("\\see", Production::Reference),
    ("\\zcref", Production::Reference),
    ("\\ptg", Production::Reference),
    ("\\parencite", Production::Citation),
    ("\\textcite", Production::Citation),
    ("\\gloss", Production::Style),
    ("\\quoted", Production::Style),
    ("\\gradeword", Production::Mention),
    ("\\registername", Production::Mention),
    ("\\virtue", Production::Mention),
    ("\\papervirtue", Production::Mention),
    ("\\papercref", Production::Reference),
    ("\\papertitlecref", Production::Reference),
    ("\\psee", Production::Reference),
    ("\\ ", Production::Spacing),
    ("\\enspace", Production::Spacing),
    ("\\quad", Production::Spacing),
    ("\\qquad", Production::Spacing),
    ("\\verb", Production::Opaque),
    ("\\%", Production::Escape),
    ("\\#", Production::Escape),
    ("\\&", Production::Escape),
    ("\\_", Production::Escape),
];

pub(super) fn production(name: &str) -> Option<Production> {
    COMMANDS
        .iter()
        .find_map(|(entry, kind)| (*entry == name).then_some(*kind))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Lexeme<'a> {
    Command(&'a str),
    Comment,
    Open,
    Close,
    Dollar,
    Ampersand,
    Other(char),
}

struct Walker<'a> {
    text: &'a str,
    cursor: usize,
}

fn empty_line_join(source: &str, start: usize, end: usize, limit: usize) -> bool {
    if start == 0 || source.as_bytes()[start - 1].is_ascii_whitespace() {
        return false;
    }
    if end == limit && matches!(source.get(start..end), Some("%" | "%\n" | "%\r\n")) {
        let line = source[..start].rsplit('\n').next().unwrap_or_default();
        return !line.is_empty() && after_handles(line, 0, line.len()) == line.len();
    }
    matches!(source.get(start..end), Some("%\n" | "%\r\n"))
        && end < limit
        && !source.as_bytes()[end].is_ascii_whitespace()
}

impl<'a> Walker<'a> {
    fn new(text: &'a str, cursor: usize) -> Self {
        Self { text, cursor }
    }

    fn next(&mut self) -> Option<(usize, usize, Lexeme<'a>)> {
        let start = self.cursor;
        let ch = self.text.get(start..)?.chars().next()?;
        let (end, token) = match ch {
            '%' => {
                let end = self.text[start..]
                    .find('\n')
                    .map_or(self.text.len(), |offset| start + offset + 1);
                (end, Lexeme::Comment)
            }
            '\\' => {
                let mut end = start + 1;
                if self
                    .text
                    .as_bytes()
                    .get(end)
                    .is_some_and(u8::is_ascii_alphabetic)
                {
                    while self
                        .text
                        .as_bytes()
                        .get(end)
                        .is_some_and(u8::is_ascii_alphabetic)
                    {
                        end += 1;
                    }
                } else if let Some(next) = self.text[end..].chars().next() {
                    end += next.len_utf8();
                }
                (end, Lexeme::Command(&self.text[start..end]))
            }
            '{' => (start + 1, Lexeme::Open),
            '}' => (start + 1, Lexeme::Close),
            '$' => (start + 1, Lexeme::Dollar),
            '&' => (start + 1, Lexeme::Ampersand),
            other => (start + other.len_utf8(), Lexeme::Other(other)),
        };
        self.cursor = end;
        Some((start, end, token))
    }
}

pub(super) fn site(path: &str, text: &str, start: usize, end: usize) -> Site {
    let last_line = if end > 0 && text.as_bytes()[end - 1] == b'\n' {
        &text[..end - 1]
    } else {
        &text[..end]
    };
    Site {
        path: path.into(),
        start_byte: start,
        end_byte: end,
        start_line: 1 + text[..start].matches('\n').count(),
        end_line: 1 + last_line.matches('\n').count(),
    }
}

pub(super) fn braced(text: &str, start: usize) -> Option<(&str, usize)> {
    let mut walker = Walker::new(text, start);
    if !matches!(walker.next(), Some((_, _, Lexeme::Open))) {
        return None;
    }
    let mut depth = 0usize;
    while let Some((at, end, token)) = walker.next() {
        match token {
            Lexeme::Open => depth += 1,
            Lexeme::Close if depth == 0 => return Some((&text[start + 1..at], end)),
            Lexeme::Close => depth -= 1,
            _ => {}
        }
    }
    None
}

pub(super) fn command_at(text: &str, start: usize) -> (&str, usize) {
    let mut walker = Walker::new(text, start);
    let (_, end, Lexeme::Command(command)) =
        walker.next().expect("command starts at a source boundary")
    else {
        unreachable!("caller checked a command at a source boundary")
    };
    (command, end)
}

type InlineResult = Result<(Vec<Run>, Vec<TargetDraft>), (usize, usize, String)>;

/// One source contribution produced by the inline command walker.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocatedPiece {
    pub start: usize,
    pub end: usize,
    pub semantic: String,
    pub control: Option<&'static str>,
}

/// Decode an inline source slice and return its located contributions.
/// # Errors
/// Refuses the same unsupported inline syntax as the diagnostic importer.
pub fn located_inline(
    path: &str,
    whole: &str,
    start: usize,
    end: usize,
) -> Result<Vec<LocatedPiece>, String> {
    let source = whole
        .get(start..end)
        .ok_or_else(|| "inline range is not a source boundary".to_owned())?;
    let mut pieces = Vec::new();
    inline_with_locations(path, whole, source, start, &mut pieces)
        .map_err(|(at, _, reason)| format!("{path}:{at}: {reason}"))?;
    Ok(pieces)
}

fn decoded_text(source: &str) -> String {
    source
        .replace("---", "—")
        .replace("--", "–")
        .replace("``", "“")
        .replace("''", "”")
        .replace('\'', "’")
}

#[allow(clippy::too_many_lines)] // Closed inline cases retain each source boundary and refusal.
fn inline(path: &str, whole: &str, source: &str, base: usize) -> InlineResult {
    inline_with_locations(path, whole, source, base, &mut Vec::new())
}

#[allow(clippy::too_many_lines)] // The located projection follows the closed inline grammar.
fn inline_with_locations(
    path: &str,
    whole: &str,
    source: &str,
    base: usize,
    pieces: &mut Vec<LocatedPiece>,
) -> InlineResult {
    let mut runs = Vec::new();
    let mut targets = Vec::new();
    let mut plain = String::new();
    let mut walker = Walker::new(source, 0);
    while let Some((cursor, end, token)) = walker.next() {
        let command = match token {
            Lexeme::Comment if empty_line_join(source, cursor, end, source.len()) => continue,
            Lexeme::Comment
                if source[..cursor]
                    .rsplit_once('\n')
                    .is_some_and(|(_, indent)| indent.trim().is_empty())
                    && !source[cursor..end].starts_with("% generated:") =>
            {
                continue;
            }
            Lexeme::Comment => {
                return Err((
                    base + cursor,
                    base + cursor + 1,
                    "comment in content".into(),
                ));
            }
            Lexeme::Dollar => {
                if source.as_bytes().get(end) == Some(&b'$') {
                    return Err((
                        base + cursor,
                        base + end + 1,
                        "display delimiter in inline content".into(),
                    ));
                }
                let mut closing = None;
                while let Some((at, close, next)) = walker.next() {
                    if next == Lexeme::Dollar {
                        closing = Some((at, close));
                        break;
                    }
                }
                let Some((at, close)) = closing else {
                    return Err((
                        base + cursor,
                        base + source.len(),
                        "unclosed mathematics".into(),
                    ));
                };
                let interior = &source[end..at];
                if interior.trim().is_empty() || interior.contains('$') {
                    return Err((
                        base + cursor,
                        base + close,
                        "empty or nested mathematics".into(),
                    ));
                }
                if !plain.is_empty() {
                    runs.push(Run::Text {
                        decoded: decoded_text(&std::mem::take(&mut plain)),
                        spacing_intent: "source".into(),
                    });
                }
                runs.push(Run::Math {
                    local_key: format!("math-{}-{}", base + end, base + at),
                });
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + close,
                    semantic: String::new(),
                    control: Some("math"),
                });
                continue;
            }
            Lexeme::Open | Lexeme::Close => {
                return Err((base + cursor, base + end, "unresolved grouping".into()));
            }
            Lexeme::Other(ch) => {
                let (width, semantic) = if source[cursor..].starts_with("---") {
                    (3, "—".to_owned())
                } else if source[cursor..].starts_with("--") {
                    (2, "–".to_owned())
                } else if source[cursor..].starts_with("``") {
                    (2, "“".to_owned())
                } else if source[cursor..].starts_with("''") {
                    (2, "”".to_owned())
                } else if ch == '\'' {
                    (1, "’".to_owned())
                } else {
                    (ch.len_utf8(), ch.to_string())
                };
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + cursor + width,
                    semantic,
                    control: None,
                });
                if width > ch.len_utf8() {
                    walker.cursor = cursor + width;
                    plain.push_str(&source[cursor..walker.cursor]);
                    continue;
                }
                plain.push(ch);
                continue;
            }
            Lexeme::Ampersand => {
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + end,
                    semantic: "&".into(),
                    control: None,
                });
                plain.push('&');
                continue;
            }
            Lexeme::Command(command) => command,
        };
        let literal = match command {
            r"\{" => Some('{'),
            r"\}" => Some('}'),
            r"\,"
                if source[end..].starts_with(r"$\dimwelfare$")
                    || source[end..].starts_with(r"$\dimrate$") =>
            {
                Some('\u{2009}')
            }
            r#"\""# if plain.ends_with("Holmstr") && source[end..].starts_with("om") => {
                walker.cursor = end + 1;
                Some('ö')
            }
            _ => None,
        };
        if let Some(value) = literal {
            pieces.push(LocatedPiece {
                start: base + cursor,
                end: base + walker.cursor,
                semantic: value.to_string(),
                control: None,
            });
            plain.push(value);
            continue;
        }
        let Some(kind) = production(command) else {
            return Err((
                base + cursor,
                base + end,
                format!("unsupported command {command}"),
            ));
        };
        if kind == Production::Escape {
            let escaped = command.chars().nth(1).expect("escaped command");
            pieces.push(LocatedPiece {
                start: base + cursor,
                end: base + end,
                semantic: escaped.to_string(),
                control: None,
            });
            plain.push(escaped);
            continue;
        }
        if kind == Production::Spacing {
            let intent = match command {
                "\\ " => "control-space",
                "\\quad" => "quad",
                "\\qquad" => "qquad",
                _ => "en-space",
            };
            pieces.push(LocatedPiece {
                start: base + cursor,
                end: base + end,
                semantic: " ".into(),
                control: Some(intent),
            });
            if !plain.is_empty() {
                runs.push(Run::Text {
                    decoded: decoded_text(&std::mem::take(&mut plain)),
                    spacing_intent: "source".into(),
                });
            }
            runs.push(Run::Text {
                decoded: " ".into(),
                spacing_intent: intent.into(),
            });
            if command == "\\ " {
                continue;
            }
            while matches!(source.as_bytes().get(walker.cursor), Some(b' ' | b'\t')) {
                walker.cursor += 1;
            }
            let line_end_consumed = if source[walker.cursor..].starts_with("\r\n") {
                walker.cursor += 2;
                true
            } else if source.as_bytes().get(walker.cursor) == Some(&b'\n') {
                walker.cursor += 1;
                true
            } else {
                false
            };
            if line_end_consumed {
                while matches!(source.as_bytes().get(walker.cursor), Some(b' ' | b'\t')) {
                    walker.cursor += 1;
                }
            }
            if walker.cursor > end {
                pieces.push(LocatedPiece {
                    start: base + end,
                    end: base + walker.cursor,
                    semantic: " ".into(),
                    control: None,
                });
            }
            continue;
        }
        let mention = command == r"\verb" && source[end..].starts_with(r"|\RegisterVariance|");
        if !mention
            && !matches!(
                kind,
                Production::Style
                    | Production::Mention
                    | Production::Tag
                    | Production::Handle
                    | Production::Reference
                    | Production::Citation
            )
        {
            return Err((
                base + cursor,
                base + end,
                format!("unsupported command {command}"),
            ));
        }
        if !plain.is_empty() {
            let decoded = decoded_text(&std::mem::take(&mut plain));
            runs.push(Run::Text {
                decoded,
                spacing_intent: "source".into(),
            });
        }
        if mention {
            let text = r"\RegisterVariance";
            walker.cursor = end + text.len() + 2;
            pieces.push(LocatedPiece {
                start: base + cursor,
                end: base + walker.cursor,
                semantic: text.into(),
                control: Some("mention"),
            });
            runs.push(Run::Mention { text: text.into() });
            continue;
        }
        let star = source.as_bytes().get(end) == Some(&b'*');
        let argument_start = end + usize::from(star);
        if source.as_bytes().get(argument_start) == Some(&b'[') {
            return Err((
                base + cursor,
                base + argument_start + 1,
                format!("unsupported optional argument of {command}"),
            ));
        }
        if source.as_bytes().get(argument_start) != Some(&b'{') {
            return Err((
                base + cursor,
                base + argument_start.min(source.len()),
                format!("missing argument of {command}"),
            ));
        }
        let Some((argument, next)) = braced(source, argument_start) else {
            return Err((
                base + cursor,
                base + source.len(),
                format!("unbalanced argument of {command}"),
            ));
        };
        if star
            && !matches!(
                command,
                "\\ftag" | "\\ptg" | "\\handle" | "\\papercref" | "\\papertitlecref"
            )
        {
            return Err((
                base + cursor,
                base + end + 1,
                format!("unexpected star on {command}"),
            ));
        }
        let run = match kind {
            Production::Style if matches!(command, "\\gloss" | "\\quoted") => {
                let gloss = command == "\\gloss";
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + argument_start + 1,
                    semantic: String::new(),
                    control: Some(if gloss { "gloss-open" } else { "quoted-open" }),
                });
                let (children, nested) = inline_with_locations(
                    path,
                    whole,
                    argument,
                    base + argument_start + 1,
                    pieces,
                )?;
                targets.extend(nested);
                if children.is_empty() {
                    return Err((base + cursor, base + next, "empty semantic argument".into()));
                }
                if gloss {
                    let Some((body, after)) = braced(source, next) else {
                        return Err((
                            base + cursor,
                            base + next,
                            "missing gloss explanation".into(),
                        ));
                    };
                    pieces.push(LocatedPiece {
                        start: base + next - 1,
                        end: base + next + 1,
                        semantic: String::new(),
                        control: Some("gloss-separator"),
                    });
                    let (explanation, nested) =
                        inline_with_locations(path, whole, body, base + next + 1, pieces)?;
                    if explanation.is_empty() {
                        return Err((base + next, base + after, "empty gloss explanation".into()));
                    }
                    targets.extend(nested);
                    pieces.push(LocatedPiece {
                        start: base + after - 1,
                        end: base + after,
                        semantic: String::new(),
                        control: Some("gloss-close"),
                    });
                    runs.push(Run::Gloss {
                        term: children,
                        explanation,
                    });
                    walker.cursor = after;
                    continue;
                }
                pieces.push(LocatedPiece {
                    start: base + next - 1,
                    end: base + next,
                    semantic: String::new(),
                    control: Some("quoted-close"),
                });
                Run::Quoted { children }
            }
            Production::Mention
                if matches!(
                    command,
                    "\\gradeword" | "\\registername" | "\\virtue" | "\\papervirtue"
                ) =>
            {
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + next,
                    semantic: argument.into(),
                    control: Some(match command {
                        "\\gradeword" => "grade-word",
                        "\\registername" => "register-name",
                        "\\virtue" => "virtue",
                        _ => "paper-virtue",
                    }),
                });
                match command {
                    "\\gradeword" => Run::GradeWord {
                        word: argument.into(),
                    },
                    "\\registername" => Run::RegisterName {
                        word: argument.into(),
                    },
                    _ => Run::Virtue {
                        command: command.into(),
                        word: argument.into(),
                    },
                }
            }
            Production::Style => {
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + argument_start + 1,
                    semantic: String::new(),
                    control: Some(if command == "\\textbf" {
                        "strong-open"
                    } else if command == "\\emph" {
                        "emphasis-open"
                    } else {
                        "unsupported-style"
                    }),
                });
                let (children, nested) = inline_with_locations(
                    path,
                    whole,
                    argument,
                    base + argument_start + 1,
                    pieces,
                )?;
                if children.iter().any(|run| matches!(run, Run::Text { spacing_intent, .. } if matches!(spacing_intent.as_str(), "quad" | "qquad"))) {
                    return Err((base + cursor, base + next, "styled spacing".into()));
                }
                if children.iter().any(|run| matches!(run, Run::Math { .. }))
                    && !matches!(
                        (command, argument),
                        (r"\emph", "$i$'s") | (r"\textbf", r"held $\heldweight$ at rest")
                    )
                {
                    return Err((base + cursor, base + next, "styled mathematics".into()));
                }
                pieces.push(LocatedPiece {
                    start: base + next - 1,
                    end: base + next,
                    semantic: String::new(),
                    control: Some(if command == "\\textbf" {
                        "strong-close"
                    } else if command == "\\emph" {
                        "emphasis-close"
                    } else {
                        "unsupported-style"
                    }),
                });
                targets.extend(nested);
                Run::Style {
                    style: command[1..].into(),
                    runs: children,
                }
            }
            Production::Mention => {
                if argument.is_empty()
                    || !argument
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
                {
                    return Err((
                        base + argument_start + 1,
                        base + next - 1,
                        "unsupported mention body".into(),
                    ));
                }
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + next,
                    semantic: argument.into(),
                    control: Some("mention"),
                });
                Run::Mention {
                    text: argument.into(),
                }
            }
            Production::Tag => {
                pieces.push(LocatedPiece {
                    start: base + cursor,
                    end: base + next,
                    semantic: argument.into(),
                    control: Some("paper-tag"),
                });
                targets.push(TargetDraft {
                    selector: argument.into(),
                    exact_key: argument.into(),
                    source_command: format!("{command}{}", if star { "*" } else { "" }),
                    site: site(path, whole, base + cursor, base + next),
                    occurrence: 0,
                });
                Run::Tag {
                    command: command.into(),
                    star,
                    key: argument.into(),
                }
            }
            Production::Handle => {
                targets.push(TargetDraft {
                    selector: argument.into(),
                    exact_key: argument.into(),
                    source_command: format!("{command}{}", if star { "*" } else { "" }),
                    site: site(path, whole, base + cursor, base + next),
                    occurrence: 0,
                });
                Run::Handle {
                    star,
                    selector: argument.into(),
                }
            }
            Production::Reference => Run::Reference {
                command: command.into(),
                star,
                key: argument.into(),
            },
            Production::Citation => Run::Citation {
                command: command.into(),
                ordered_keys: argument
                    .split(',')
                    .map(str::trim)
                    .map(str::to_owned)
                    .collect(),
            },
            _ => unreachable!("closed command set was checked"),
        };
        runs.push(run);
        walker.cursor = next;
    }
    if !plain.is_empty() {
        let decoded = decoded_text(&plain);
        runs.push(Run::Text {
            decoded,
            spacing_intent: "source".into(),
        });
    }
    Ok((runs, targets))
}

pub(super) fn environment_end(text: &str, start: usize) -> Option<(usize, String)> {
    let mut stack: Vec<String> = Vec::new();
    let mut walker = Walker::new(text, start);
    while let Some((_, end, token)) = walker.next() {
        if let Lexeme::Command(command) = token
            && matches!(
                production(command),
                Some(Production::Begin | Production::End)
            )
        {
            let (name, next) = braced(text, end)?;
            if production(command) == Some(Production::Begin) {
                stack.push(name.into());
            } else if stack.pop().as_deref() != Some(name) {
                return None;
            }
            if stack.is_empty() {
                return Some((next, name.into()));
            }
            walker.cursor = next;
        }
    }
    None
}

/// One located row of an inherited display, without admitting its mathematics.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct DiagnosticDisplayRow {
    pub source: String,
    pub body: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub structural_tokens: Vec<String>,
    pub separator: Option<String>,
    pub refusal: Option<String>,
    pub children: Vec<DiagnosticDisplayRow>,
}

/// Export direct display rows through the importer's token boundaries.
/// # Errors
/// Refuses an unclosed or unsupported outer environment, or an unbalanced row.
pub fn diagnostic_display_rows(source: &str) -> Result<Vec<DiagnosticDisplayRow>, String> {
    display_rows(source, false)
}

fn display_rows(source: &str, nested: bool) -> Result<Vec<DiagnosticDisplayRow>, String> {
    let trimmed = source.trim_start();
    let offset = source.len() - trimmed.len();
    let Some(after_begin) = trimmed.strip_prefix("\\begin") else {
        return Err("display opening missing".into());
    };
    let Some((name, after_name)) = braced(after_begin, 0) else {
        return Err("display name missing".into());
    };
    if !(matches!(
        name,
        "equation" | "equation*" | "align" | "align*" | "gather"
    ) || nested && matches!(name, "array" | "gathered" | "split" | "cases" | "pmatrix"))
    {
        return Err(format!("unsupported display environment {name}"));
    }
    let (closed, matched) = environment_end(source, offset).ok_or("display closing missing")?;
    if matched != name || !source[closed..].trim().is_empty() {
        return Err("display boundary mismatch".into());
    }
    let closing = format!("\\end{{{name}}}");
    let body_end = closed
        .checked_sub(closing.len())
        .ok_or("display closing missing")?;
    if !source[body_end..closed].starts_with(&closing) {
        return Err("display closing spelling unsupported".into());
    }
    let mut body_start = offset + "\\begin".len() + after_name;
    let array_columns = if name == "array" {
        let (_, after_columns) =
            braced(source, body_start).ok_or("nested array column form missing")?;
        let columns = source[body_start..after_columns].to_owned();
        body_start = after_columns;
        Some(columns)
    } else {
        None
    };
    let mut walker = Walker::new(source, body_start);
    let mut rows = Vec::new();
    let mut start = body_start;
    let mut depth = 0usize;
    while let Some((at, end, token)) = walker.next() {
        if at >= body_end {
            break;
        }
        match token {
            Lexeme::Open => depth += 1,
            Lexeme::Close => depth = depth.checked_sub(1).ok_or("unbalanced display row")?,
            Lexeme::Command("\\begin") => {
                let (child, next) = braced(source, end).ok_or("nested display name missing")?;
                let (child_end, _) =
                    environment_end(source, at).ok_or("nested display unclosed")?;
                if child_end > body_end {
                    return Err("nested display crosses outer boundary".into());
                }
                let _ = child;
                walker.cursor = child_end.max(next);
            }
            Lexeme::Command("\\\\") if depth == 0 => {
                let next = if source[end..body_end].starts_with('[') {
                    let close = source[end..body_end]
                        .find(']')
                        .ok_or("display row spacing option unclosed")?;
                    end + close + 1
                } else {
                    end
                };
                let mut row = diagnostic_display_row(source, start, at);
                row.separator = Some(source[at..next].into());
                rows.push(row);
                start = next;
                walker.cursor = next;
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err("unbalanced display row".into());
    }
    if !source[start..body_end].trim().is_empty() || rows.is_empty() {
        rows.push(diagnostic_display_row(source, start, body_end));
    }
    if let Some(columns) = array_columns {
        rows[0].structural_tokens.insert(0, columns);
    }
    Ok(rows)
}

fn diagnostic_display_row(source: &str, start: usize, end: usize) -> DiagnosticDisplayRow {
    let mut walker = Walker::new(source, start);
    let mut body = String::new();
    let mut structural_tokens = Vec::new();
    let mut refusal = None;
    let mut children = Vec::new();
    let mut cursor = start;
    while let Some((at, next, token)) = walker.next() {
        if at >= end {
            break;
        }
        match token {
            Lexeme::Command(command @ ("\\label" | "\\eqtag" | "\\tag")) => {
                let argument_at = if command == "\\eqtag" && source[next..].starts_with('*') {
                    next + 1
                } else {
                    next
                };
                let after = braced(source, argument_at).and_then(|(_, first_end)| {
                    if command == "\\eqtag" {
                        braced(source, first_end).map(|(_, second_end)| second_end)
                    } else {
                        Some(first_end)
                    }
                });
                if let Some(after) = after.filter(|after| *after <= end) {
                    body.push_str(&source[cursor..at]);
                    structural_tokens.push(source[at..after].into());
                    cursor = after;
                    walker.cursor = after;
                } else {
                    refusal = Some("structural argument unclosed".into());
                }
            }
            Lexeme::Command(command @ ("\\notag" | "\\nonumber")) => {
                body.push_str(&source[cursor..at]);
                structural_tokens.push(command.into());
                cursor = next;
            }
            Lexeme::Command("\\begin") => {
                if let Some((closed, _)) = environment_end(source, at) {
                    if closed > end {
                        refusal = Some("nested display crosses row boundary".into());
                        continue;
                    }
                    match display_rows(&source[at..closed], true) {
                        Ok(mut nested_rows) => {
                            for child in &mut nested_rows {
                                shift_display_row(child, at);
                            }
                            body.push_str(&source[cursor..at]);
                            let open_end = braced(source, next).map_or(next, |(_, end)| end);
                            structural_tokens.push(source[at..open_end].into());
                            let closing = nested_rows.first().and_then(|_| {
                                let tail = &source[at..closed];
                                tail.rfind("\\end{").map(|offset| &tail[offset..])
                            });
                            if let Some(closing) = closing {
                                structural_tokens.push(closing.into());
                            }
                            children.extend(nested_rows);
                            cursor = closed;
                        }
                        Err(reason) => {
                            refusal = Some(format!("nested display child export: {reason}"));
                        }
                    }
                    walker.cursor = closed;
                } else {
                    refusal = Some("nested display unclosed".into());
                }
            }
            Lexeme::Command("\\end") => refusal = Some("unmatched nested display end".into()),
            Lexeme::Ampersand => {
                body.push_str(&source[cursor..at]);
                structural_tokens.push("&".into());
                cursor = next;
            }
            _ => {}
        }
    }
    body.push_str(&source[cursor..end]);
    DiagnosticDisplayRow {
        source: source[start..end].into(),
        body,
        start_byte: start,
        end_byte: end,
        structural_tokens,
        separator: None,
        refusal,
        children,
    }
}

fn shift_display_row(row: &mut DiagnosticDisplayRow, offset: usize) {
    row.start_byte += offset;
    row.end_byte += offset;
    for child in &mut row.children {
        shift_display_row(child, offset);
    }
}

fn environment_kind(name: &str) -> BlockKind {
    match name {
        "equation" | "equation*" | "align" | "align*" | "gather" => BlockKind::Display,
        "itemize" | "serieslist" | "enumerate" | "description" => BlockKind::List,
        "tabular" | "tabularx" | "longtable" | "table" => BlockKind::Table,
        "theorem" | "lemma" | "proposition" | "proof" | "remark" | "corollary" | "definition"
        | "postulate" | "insight" => BlockKind::TheoremContainer,
        "econ" => BlockKind::EconomicsBox,
        "epist" => BlockKind::EpistemologyBox,
        "granting" => BlockKind::Granting,
        "statement" | "statementbox" => BlockKind::StatementBox,
        "quote" | "quotation" => BlockKind::Quotation,
        "abstract" => BlockKind::Abstract,
        _ => BlockKind::Refusal,
    }
}

fn table_entry(value: &str, can_span: bool) -> (&str, usize) {
    if can_span
        && let Some(label) = value
            .strip_prefix(r"\multicolumn{2}{l}{")
            .and_then(|v| v.strip_suffix('}'))
        && !label.contains(['{', '}', '&'])
    {
        return (label, 2);
    }
    (value, 1)
}

fn table_fields(text: &str, start: usize, closed: usize) -> Option<BlockFields> {
    let header = "\\begin{tabular}";
    let begin = start + header.len();
    let (columns, body_start) = braced(text, begin)?;
    let ending = "\\end{tabular}";
    let body_end = closed.checked_sub(ending.len())?;
    if body_end < body_start || !text[body_end..closed].starts_with(ending) {
        return None;
    }
    let body = &text[body_start..body_end];
    table_rows(columns, body)
}

fn table_rules(body: &str) -> Option<(bool, &str)> {
    let ruled = body.trim_start().starts_with("\\toprule");
    let body = if ruled {
        let inner = body
            .trim()
            .strip_prefix("\\toprule")?
            .strip_suffix("\\bottomrule")?;
        if inner.starts_with(|c: char| c.is_ascii_alphabetic() || c == '@') {
            return None;
        }
        inner
    } else {
        body
    };
    Some((ruled, body))
}

fn table_rows(columns: &str, body: &str) -> Option<BlockFields> {
    let (ruled, body) = table_rules(body)?;
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut depth = 0usize;
    let mut has_head = false;
    let mut walker = Walker::new(body, 0);
    while let Some((_, _, token)) = walker.next() {
        match token {
            Lexeme::Open => {
                depth += 1;
                if cell.trim_start().starts_with("\\multicolumn") {
                    cell.push('{');
                }
            }
            Lexeme::Close => {
                depth = depth.checked_sub(1)?;
                if cell.trim_start().starts_with("\\multicolumn") {
                    cell.push('}');
                }
            }
            Lexeme::Command("\\\\") if depth == 0 => {
                let can_span = has_head && columns.len() == 2 && row.is_empty();
                let (entry, width) = table_entry(cell.trim(), can_span);
                if width == 1 && entry.starts_with("\\multicolumn") {
                    return None;
                }
                row.push(TableCell {
                    text: entry.into(),
                    row_span: 1,
                    column_span: width,
                    header: false,
                });
                rows.push(std::mem::take(&mut row));
                cell.clear();
            }
            Lexeme::Command("\\midrule")
                if ruled
                    && !has_head
                    && rows.len() == 1
                    && row.is_empty()
                    && cell.trim().is_empty() =>
            {
                for field in &mut rows[0] {
                    field.header = true;
                }
                has_head = true;
            }
            Lexeme::Command("\\multicolumn")
                if has_head && row.is_empty() && cell.trim().is_empty() =>
            {
                cell.push_str("\\multicolumn");
            }
            Lexeme::Command(_) | Lexeme::Comment | Lexeme::Dollar => return None,
            Lexeme::Ampersand if depth == 0 => {
                if cell.trim_start().starts_with("\\multicolumn") {
                    return None;
                }
                row.push(TableCell {
                    text: cell.trim().into(),
                    row_span: 1,
                    column_span: 1,
                    header: false,
                });
                cell.clear();
            }
            Lexeme::Ampersand => cell.push('&'),
            Lexeme::Other(ch) => cell.push(ch),
        }
    }
    if depth != 0 || (ruled && (!cell.trim().is_empty() || !row.is_empty())) {
        return None;
    }
    if !cell.trim().is_empty() || !row.is_empty() {
        row.push(TableCell {
            text: cell.trim().into(),
            row_span: 1,
            column_span: 1,
            header: false,
        });
        rows.push(row);
    }
    if rows.is_empty() || ruled != has_head {
        return None;
    }
    if !checked_geometry(columns, &rows) {
        return None;
    }
    Some(BlockFields::Table {
        columns: columns.into(),
        rows,
        caption: None,
    })
}

fn checked_geometry(columns: &str, rows: &[Vec<TableCell>]) -> bool {
    let columns_checked = columns
        .chars()
        .map(|column| crate::TableColumn::parse(&column.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .ok();
    let Some(columns_checked) = columns_checked else {
        return false;
    };
    let grid = crate::TableRows {
        body: rows
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .map(|(column, cell)| crate::TableCell {
                        column,
                        column_span: cell.column_span,
                        row_span: cell.row_span,
                        alignment: None,
                        content: cell.text.as_str(),
                    })
                    .collect()
            })
            .collect(),
        ..Default::default()
    };
    crate::StructuredTable::new(columns_checked, grid).is_ok()
}

fn result_effect_end(text: &str, at: usize, limit: usize) -> Option<usize> {
    if !text[at..limit].starts_with('\\') {
        return None;
    }
    let (name, end) = command_at(text, at);
    let next = match name {
        "\\defines" | "\\DisplayClass" => braced(text, end)?.1,
        "\\PaperHeadingBreak" => end,
        _ => return None,
    };
    (next <= limit).then_some(next)
}

fn child_hook_end(text: &str, start: usize, line_end: usize) -> Option<usize> {
    if !text[start..line_end].starts_with('\\') {
        return None;
    }
    let (command, command_end) = command_at(text, start);
    let kind = production(command)?;
    if !matches!(
        kind,
        Production::Checking
            | Production::Label
            | Production::ParagraphHook
            | Production::Layout
            | Production::Event
    ) {
        return None;
    }
    let mut end = if text.as_bytes().get(command_end) == Some(&b'{') {
        braced(text, command_end)?.1
    } else if matches!(
        kind,
        Production::Checking | Production::Label | Production::Layout
    ) {
        return None;
    } else {
        command_end
    };
    if command == "\\PaperDisplayParagraph" {
        end = braced(text, end)?.1;
    }
    (end <= line_end).then_some(end)
}

fn native_fields(
    text: &str,
    start: usize,
    end: usize,
    markers: &[(String, String)],
) -> Option<BlockFields> {
    if start != 0 && text.as_bytes().get(start - 1) != Some(&b'\n') {
        return None;
    }
    let marker = text[start..end].trim_end_matches('\n');
    let key = marker.strip_prefix("% generated: ")?;
    let (unit, role) = markers.iter().find(|(unit, _)| unit == key)?;
    Some(BlockFields::NativeInclusion {
        marker: marker.into(),
        unit: unit.clone(),
        role: role.clone(),
    })
}

pub(super) fn box_header(
    path: &str,
    text: &str,
    name: &str,
    open: usize,
) -> Option<(BlockFields, usize, Vec<TargetDraft>)> {
    let (label, title_at) = match name {
        "statement" => braced(text, open)?,
        "epist" => {
            let options = text[open..].strip_prefix("[label=")?;
            let (label, rest) = options.split_once(", title=")?;
            (label, text.len() - rest.len())
        }
        _ => return None,
    };
    if !(equation_key(label) || name == "statement" && label.is_empty()) {
        return None;
    }
    let (heading, after) = braced(text, title_at)?;
    if heading.trim().is_empty() {
        return None;
    }
    let (title, targets) = inline(path, text, heading, title_at + 1).ok()?;
    let label = label.to_owned();
    let (fields, end) = if name == "statement" {
        let (grade, end) = if text[after..].starts_with("\\grade{") {
            let (value, end) = braced(text, after + "\\grade".len())?;
            (Some(super::ResultGradeCode::from_name(value)?), end)
        } else {
            (None, after)
        };
        (
            BlockFields::Statement {
                label,
                title,
                grade,
            },
            end,
        )
    } else {
        let rest = text[after..]
            .strip_prefix(',')?
            .trim_start()
            .strip_prefix("ref=")?;
        let (reference, tail) = rest.split_once(']')?;
        if !equation_key(reference) {
            return None;
        }
        let fields = BlockFields::Epist {
            label,
            title,
            reference: reference.into(),
        };
        (fields, text.len() - tail.len())
    };
    text[end..]
        .starts_with('\n')
        .then_some((fields, end, targets))
}

fn list_markers(text: &str, start: usize, end: usize) -> Option<Vec<(usize, usize, &str)>> {
    let mut walker = Walker::new(&text[..end], start);
    let mut markers = Vec::new();
    let mut depth = 0_usize;
    while let Some((at, after, token)) = walker.next() {
        match token {
            Lexeme::Open => depth += 1,
            Lexeme::Close => depth = depth.checked_sub(1)?,
            Lexeme::Command(name) if depth == 0 => {
                if name == "\\begin" {
                    let (next, child) = environment_end(text, at)?;
                    if next > end
                        || !matches!(
                            child.as_str(),
                            "equation" | "equation*" | "align" | "align*"
                        )
                    {
                        return None;
                    }
                    walker.cursor = next;
                } else if name.ends_with("item") {
                    markers.push((at, after, name));
                }
            }
            _ => {}
        }
    }
    (depth == 0).then_some(markers)
}

fn decode_list(
    path: &str,
    text: &str,
    begin: usize,
    closed: usize,
    name: &str,
    markers: &[(String, String)],
) -> Result<(BlockFields, Vec<BlockDraft>, Vec<TargetDraft>), super::containers::DecodeFault> {
    let series = name == "serieslist";
    let header = if series {
        "\\begin{serieslist}"
    } else {
        "\\begin{itemize}[leftmargin=*]"
    };
    let fault = || (begin, closed, "unsupported list or item boundary".into());
    let open = begin + header.len();
    let end = closed - name.len() - "\\end{}".len();
    let source = text.get(begin..end).ok_or_else(fault)?;
    if !source.starts_with(header) {
        return Err(fault());
    }
    let starts = list_markers(text, open, end).ok_or_else(fault)?;
    if starts.is_empty() || !text[open..starts[0].0].trim().is_empty() {
        return Err(fault());
    }
    let mut items = Vec::new();
    let mut targets = Vec::new();
    for (index, &(at, after, command)) in starts.iter().enumerate() {
        let stop = starts.get(index + 1).map_or(end, |next| next.0);
        let (family, label, title, body) = if series {
            let family = command.strip_prefix('\\').ok_or_else(fault)?;
            let (label, heading) = braced(text, after).ok_or_else(fault)?;
            let (title, offset) = braced(text, heading).ok_or_else(fault)?;
            if !super::SeriesFamily::from_name(family).is_some_and(|kind| kind.owns(label))
                || title.trim().is_empty()
                || offset >= stop
            {
                return Err(fault());
            }
            targets.push(TargetDraft {
                selector: label.into(),
                exact_key: label.into(),
                source_command: command.into(),
                site: site(path, text, after + 1, heading - 1),
                occurrence: 0,
            });
            let (runs, sites) = inline(path, text, title, heading + 1)?;
            targets.extend(sites);
            (family, label, runs, offset)
        } else if command == "\\item" && text[after..stop].starts_with(char::is_whitespace) {
            ("item", "", Vec::new(), after)
        } else {
            return Err(fault());
        };
        let (mut children, sites) = list_body(path, text, name, body, stop, markers);
        targets.extend(sites);
        if children.is_empty() {
            return Err(fault());
        }
        for child in &mut children {
            if child.status == BlockStatus::Unresolved && child.kind == BlockKind::Paragraph {
                return Err((
                    child.site.start_byte,
                    child.site.end_byte,
                    "unsupported list hook or paragraph".into(),
                ));
            }
            if child.kind != BlockKind::Paragraph && !(series && child.kind == BlockKind::Display) {
                return Err(fault());
            }
            super::containers::decode_child(path, text, child)?;
        }
        items.push(BlockDraft {
            local_index: index,
            site: site(path, text, at, stop),
            kind: BlockKind::List,
            fields: BlockFields::ListItem {
                family: family.into(),
                label: label.into(),
                title,
            },
            children,
            events: Vec::new(),
            status: BlockStatus::Decoded,
        });
    }
    Ok((BlockFields::List { series }, items, targets))
}

fn appendix_end(text: &str, body: usize) -> usize {
    let mut at = body;
    while at < text.len() {
        let line = text[at..]
            .split_inclusive('\n')
            .next()
            .expect("nonempty appendix tail");
        let trimmed = line.trim_start();
        if let Some(offset) = trimmed.find("\\begin{")
            && (trimmed[offset..].starts_with("\\begin{equation")
                || trimmed[offset..].starts_with("\\begin{align"))
            && (offset == 0 || matching_display_layout(&trimmed[..offset], &trimmed[offset..]))
        {
            let start = at + line.len() - trimmed.len() + offset;
            let Some((closed, _)) = environment_end(text, start) else {
                break;
            };
            at = closed;
            continue;
        }
        if trimmed.starts_with('\\')
            && !trimmed.starts_with("\\PaperParagraph{")
            && (boundary_line(trimmed)
                || trimmed.starts_with("\\appblock")
                || trimmed.starts_with("\\gateway")
                || trimmed.starts_with("\\medskip")
                || trimmed.starts_with("\\begin{"))
        {
            break;
        }
        at += line.len();
    }
    at
}

fn command_fields(
    path: &str,
    text: &str,
    start: usize,
) -> Option<(BlockKind, BlockFields, usize, Vec<TargetDraft>)> {
    let (name, after) = command_at(text, start);
    let (first, next) = braced(text, after)?;
    if name == "\\formalfoot" {
        let mut layout = Vec::new();
        let mut body = first;
        if first.starts_with("\\PaperParagraph{") {
            let (intent, after_intent) = braced(first, "\\PaperParagraph".len())?;
            if !matches!(intent, "stretch=2em" | "stretch=2em,wholewords") {
                return None;
            }
            layout = intent.split(',').map(str::to_owned).collect();
            body = &first[after_intent..];
        }
        let (runs, targets) = inline(path, text, body, next - 1 - body.len()).ok()?;
        return (!runs.is_empty()).then_some((
            BlockKind::FormalNote,
            BlockFields::FormalNote { layout, runs },
            next,
            targets,
        ));
    }
    let (body, end) = braced(text, next)?;
    let (runs, targets) = inline(path, text, body, next + 1).ok()?;
    if runs.is_empty() {
        return None;
    }
    match name {
        "\\gateway" if equation_key(first) => Some((
            BlockKind::Heading,
            BlockFields::Gateway {
                key: first.into(),
                title: runs,
            },
            end,
            targets,
        )),
        "\\appblock" if equation_key(first) => Some((
            BlockKind::AppendixEvent,
            BlockFields::AppBlock {
                key: first.into(),
                title: runs,
            },
            end,
            targets,
        )),
        "\\refrain" | "\\paperrefrain" if first.is_empty() => Some((
            BlockKind::Refrain,
            BlockFields::RefrainBody {
                companion: name == "\\paperrefrain",
                label: first.to_owned(),
                runs,
            },
            end,
            targets,
        )),
        _ => None,
    }
}

fn environment_fields(path: &str, text: &str, at: usize) -> Option<BlockFields> {
    let (_, after) = command_at(text, at);
    let (name, open) = braced(text, after)?;
    match name {
        "granting" => {
            let (explanation, key_at) = if let Some(source) = text[open..].strip_prefix('[') {
                let (body, _) = source.split_once(']')?;
                (
                    inline(path, text, body, open + 1).ok()?.0,
                    open + 2 + body.len(),
                )
            } else {
                (Vec::new(), open)
            };
            let (keys, _) = braced(text, key_at)?;
            let constants: Vec<_> = keys.split(',').map(|key| key.trim().to_owned()).collect();
            if constants.iter().any(|key| !equation_key(key))
                || constants.iter().collect::<BTreeSet<_>>().len() != constants.len()
            {
                return None;
            }
            Some(BlockFields::Granting {
                explanation,
                constants,
            })
        }
        _ => None,
    }
}

pub(super) fn box_ending(
    text: &str,
    environment: &str,
    start: usize,
    close: usize,
) -> Option<usize> {
    if environment != "econ" {
        return None;
    }
    let body = text.get(start..close)?;
    let line = body.rsplit_once('\n')?.1;
    matches!(
        line,
        "\\PaperBoxEnding{widow}" | "\\PaperBoxEnding{broken-line}"
    )
    .then_some(close - line.len())
}

fn record_child_layout(
    path: &str,
    text: &str,
    children: &mut [BlockDraft],
    events: &mut Vec<EventDraft>,
) {
    for child in children {
        if let BlockFields::Paragraph { layout, .. } = &child.fields
            && !layout.is_empty()
        {
            let start = child.site.start_byte;
            let end = child_hook_end(text, start, child.site.end_byte).expect("decoded layout");
            child.events.push(events.len());
            events.push(EventDraft {
                kind: "layout-instruction".into(),
                site: site(path, text, start, end),
                source: text[start..end].into(),
            });
        }
        record_child_layout(path, text, &mut child.children, events);
    }
}

pub(super) fn container_children(
    path: &str,
    text: &str,
    start: usize,
    end: usize,
    markers: &[(String, String)],
) -> (Vec<BlockDraft>, Vec<TargetDraft>) {
    let (command, command_end) = command_at(text, start);
    if production(command) != Some(Production::Begin) {
        return (Vec::new(), Vec::new());
    }
    let Some((environment, mut body_start)) = braced(text, command_end) else {
        return (Vec::new(), Vec::new());
    };
    if matches!(environment, "statement" | "epist") {
        let Some((_, after, _)) = box_header(path, text, environment, body_start) else {
            return (Vec::new(), Vec::new());
        };
        body_start = after;
    } else if text.as_bytes().get(body_start) == Some(&b'[') {
        let mut walker = Walker::new(text, body_start + 1);
        let mut depth = 0usize;
        let mut found = None;
        while let Some((_, next, token)) = walker.next() {
            match token {
                Lexeme::Open => depth += 1,
                Lexeme::Close => depth = depth.saturating_sub(1),
                Lexeme::Other(']') if depth == 0 => {
                    found = Some(next);
                    break;
                }
                _ => {}
            }
        }
        let Some(next) = found else {
            return (Vec::new(), Vec::new());
        };
        body_start = next;
    }
    if environment == "granting" {
        let Some((_, after)) = braced(text, body_start) else {
            return (Vec::new(), Vec::new());
        };
        body_start = after;
    }
    let Some(close_line) = text[body_start..end]
        .rfind("\\end{")
        .map(|offset| body_start + offset)
    else {
        return (Vec::new(), Vec::new());
    };
    let last = box_ending(text, environment, body_start, close_line).unwrap_or(close_line);
    list_body(path, text, environment, body_start, last, markers)
}

#[allow(clippy::collapsible_if, clippy::too_many_lines)] // Each nested boundary has a distinct failure condition.
pub(super) fn list_body(
    path: &str,
    text: &str,
    environment: &str,
    body_start: usize,
    close_line: usize,
    markers: &[(String, String)],
) -> (Vec<BlockDraft>, Vec<TargetDraft>) {
    let mut children = Vec::new();
    let mut targets = Vec::new();
    let mut cursor = body_start;
    let mut after_display = false;
    while cursor < close_line {
        let line_end = text[cursor..close_line]
            .find('\n')
            .map_or(close_line, |offset| cursor + offset + 1);
        if text[cursor..line_end].trim().is_empty() {
            after_display = false;
            cursor = line_end;
            continue;
        }
        let indent = text[cursor..line_end].len() - text[cursor..line_end].trim_start().len();
        let mut begin = cursor + indent;
        // A result has an independent byte partition. Its decoder validates
        // opening effects and rejects every nontrivia byte between child sites.
        if ResultKind::from_name(environment).is_some() {
            while let Some(next) = result_effect_end(text, begin, line_end)
                .or_else(|| child_hook_end(text, begin, line_end))
            {
                if admitted_display_layout(&text[begin..next])
                    || text[begin..next].starts_with("\\PaperParagraph")
                    || &text[begin..next] == "\\noindent"
                {
                    break;
                }
                begin = next;
                while matches!(text.as_bytes().get(begin), Some(b' ' | b'\t')) {
                    begin += 1;
                }
            }
        }
        if ResultKind::from_name(environment).is_some()
            && matches!(text[begin..line_end].trim(), "" | "%")
        {
            cursor = line_end;
            continue;
        }
        let hook_start = begin;
        let mut layout = Vec::new();
        if let Some(next) = child_hook_end(text, begin, line_end)
            && !admitted_display_layout(&text[begin..next])
        {
            let hook = &text[begin..next];
            if hook == "\\noindent" {
                layout.push("noindent".into());
            } else if let Some(option) = hook
                .strip_prefix("\\PaperParagraph{")
                .and_then(|value| value.strip_suffix('}'))
                && admitted_layout(option)
            {
                layout.push(option.to_owned());
            }
            if !layout.is_empty() {
                begin = prose_start(text, hook_start, line_end);
                if text[begin..line_end].starts_with("\\handle*{") {
                    layout.clear();
                }
            }
            if layout.is_empty()
                || (text[begin..line_end].trim().is_empty() && line_end == close_line)
                || text[begin..line_end].starts_with('%')
                || text[begin..line_end].starts_with("\\begin{")
                || child_hook_end(text, begin, line_end).is_some()
            {
                children.push(BlockDraft {
                    local_index: children.len(),
                    site: site(path, text, hook_start, next),
                    kind: BlockKind::Paragraph,
                    fields: BlockFields::Unresolved {
                        production: hook.into(),
                    },
                    children: Vec::new(),
                    events: Vec::new(),
                    status: BlockStatus::Unresolved,
                });
                return (children, targets);
            }
        }
        if let Some(fields) = native_fields(text, cursor, line_end, markers) {
            children.push(BlockDraft {
                local_index: children.len(),
                site: site(path, text, cursor, line_end),
                kind: BlockKind::ExistingNativeInclusion,
                fields,
                children: Vec::new(),
                events: Vec::new(),
                status: BlockStatus::Decoded,
            });
            cursor = line_end;
            after_display = false;
            continue;
        }
        if text[begin..line_end].starts_with("% generated:") {
            return (Vec::new(), Vec::new());
        }
        if layout.is_empty()
            && (text[begin..line_end].trim().is_empty() || text[begin..line_end].starts_with('%'))
        {
            after_display = false;
            cursor = line_end;
            continue;
        }
        if let Some(offset) = text[begin..line_end].find("\\begin{")
            && offset > 0
            && matching_display_layout(&text[begin..begin + offset], &text[begin + offset..])
        {
            begin += offset;
        }
        if text[begin..line_end].starts_with("\\begin{") {
            if let Some((closed, name)) = environment_end(text, begin) {
                if closed <= close_line {
                    let child_end = text[closed..close_line]
                        .find('\n')
                        .map_or(close_line, |offset| closed + offset + 1);
                    if !text[closed..child_end].trim().is_empty() {
                        return (Vec::new(), Vec::new());
                    }
                    let nested = if name == "granting" && environment != "granting" {
                        container_children(path, text, begin, child_end, markers).0
                    } else {
                        Vec::new()
                    };
                    children.push(BlockDraft {
                        local_index: children.len(),
                        site: site(path, text, begin, child_end),
                        kind: environment_kind(&name),
                        fields: environment_fields(path, text, begin).unwrap_or_else(|| {
                            BlockFields::Unresolved {
                                production: name.clone(),
                            }
                        }),
                        children: nested,
                        events: Vec::new(),
                        status: BlockStatus::Unresolved,
                    });
                    after_display = matches!(environment_kind(&name), BlockKind::Display);
                    cursor = child_end;
                    continue;
                }
            }
        }
        let mut paragraph_end = line_end;
        if !layout.is_empty()
            || !boundary_line(&text[cursor..line_end])
            || opening_hook(&text[cursor..line_end])
        {
            while paragraph_end < close_line {
                let next_end = text[paragraph_end..close_line]
                    .find('\n')
                    .map_or(close_line, |offset| paragraph_end + offset + 1);
                let next = text[paragraph_end..next_end].trim_start();
                if next.starts_with("\\PaperAlignSep")
                    || next.starts_with("\\PaperDisplayParagraph")
                {
                    break;
                }
                if next.starts_with('%') && !next.starts_with("% generated:") {
                    paragraph_end = next_end;
                    continue;
                }
                if boundary_line(&text[paragraph_end..next_end])
                    || text[paragraph_end..next_end]
                        .trim_start()
                        .starts_with("\\begin{")
                {
                    break;
                }
                paragraph_end = next_end;
            }
        }
        if !layout.is_empty() {
            begin = prose_start(text, hook_start, paragraph_end);
        }
        let fragment = text[begin..paragraph_end].trim_end();
        let fields = match inline(path, text, fragment, begin) {
            Ok((runs, child_targets)) => {
                targets.extend(child_targets);
                BlockFields::Paragraph {
                    continuation: after_display,
                    layout,
                    runs,
                }
            }
            Err(_) => BlockFields::Unresolved {
                production: "paragraph".into(),
            },
        };
        let status = if matches!(fields, BlockFields::Unresolved { .. }) {
            BlockStatus::Unresolved
        } else {
            BlockStatus::Decoded
        };
        children.push(BlockDraft {
            local_index: children.len(),
            site: site(path, text, hook_start, paragraph_end),
            kind: BlockKind::Paragraph,
            fields,
            children: Vec::new(),
            events: Vec::new(),
            status,
        });
        after_display = false;
        cursor = paragraph_end;
    }
    (children, targets)
}

fn heading(text: &str) -> Option<(&str, bool, &str, usize)> {
    if !text.starts_with('\\') {
        return None;
    }
    let (command, end) = command_at(text, 0);
    if matches!(
        production(command),
        Some(Production::Heading | Production::Appendix)
    ) {
        let star = text.as_bytes().get(end) == Some(&b'*');
        let start = end + usize::from(star);
        if let Some((title, end)) = braced(text, start) {
            return Some((command, star, title, end));
        }
    }
    None
}

fn boundary_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.trim().is_empty()
        || trimmed.starts_with('%')
        || (trimmed.starts_with('\\')
            && matches!(
                production(command_at(trimmed, 0).0),
                Some(
                    Production::Begin
                        | Production::End
                        | Production::Heading
                        | Production::Appendix
                        | Production::Wrapper
                        | Production::Layout
                        | Production::Checking
                        | Production::Label
                        | Production::ParagraphHook
                        | Production::Event
                )
            ))
}

fn opening_hook(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with('\\')
        && matches!(
            production(command_at(trimmed, 0).0),
            Some(
                Production::Layout
                    | Production::Checking
                    | Production::Label
                    | Production::ParagraphHook
            )
        )
}

fn previous_line(text: &str, end: usize) -> Option<(usize, &str)> {
    if end == 0 {
        return None;
    }
    let prior_end = end - usize::from(text.as_bytes().get(end - 1) == Some(&b'\n'));
    let start = text[..prior_end].rfind('\n').map_or(0, |index| index + 1);
    Some((start, &text[start..prior_end]))
}

fn paragraph_edges(
    text: &str,
    start: usize,
    end: usize,
    heading_units: &BTreeSet<String>,
) -> (ParagraphEdge, ParagraphEdge) {
    let line_start = text[..start].rfind('\n').map_or(0, |index| index + 1);
    let mut cursor = line_start;
    while let Some((at, line)) = previous_line(text, cursor) {
        if !line.trim_start().starts_with('%') || line.trim_start().starts_with("% generated:") {
            break;
        }
        cursor = at;
    }
    let left = if let Some((_, line)) = previous_line(text, cursor) {
        if line.trim().is_empty() {
            ParagraphEdge::Blank
        } else {
            let mut prefix_cursor = cursor;
            if let Some((at, line)) = previous_line(text, prefix_cursor)
                && matches!(
                    line.trim(),
                    "\\secgrade{nec}%"
                        | "\\secgrade{feas}%"
                        | "\\secgrade{cont}%"
                        | "\\secgrade{cont-anch}%"
                )
            {
                prefix_cursor = at;
            }
            let label_seen = if let Some((at, line)) = previous_line(text, prefix_cursor)
                && line.trim().starts_with("\\label{")
                && line.trim().ends_with('}')
            {
                prefix_cursor = at;
                true
            } else {
                false
            };
            if let Some((_, line)) = previous_line(text, prefix_cursor)
                && (line.trim().starts_with("\\section{")
                    || line.trim().starts_with("\\subsection{"))
                && line.trim().ends_with('}')
                && label_seen
                && start == line_start
            {
                ParagraphEdge::HeadingTail
            } else if !label_seen
                && start == line_start
                && previous_line(text, prefix_cursor).is_some_and(|(_, line)| {
                    line.strip_prefix("% generated: ")
                        .is_some_and(|unit| heading_units.contains(unit))
                })
            {
                ParagraphEdge::NativeHeadingTail
            } else {
                ParagraphEdge::Unproved
            }
        }
    } else {
        ParagraphEdge::Unproved
    };
    let mut next = end;
    while next < text.len() {
        let line_end = text[next..]
            .find('\n')
            .map_or(text.len(), |offset| next + offset + 1);
        let line = text[next..line_end].trim();
        if line.starts_with('%') && !line.starts_with("% generated:") {
            next = line_end;
            continue;
        }
        let right = if line.is_empty() {
            ParagraphEdge::Blank
        } else if (line.starts_with("\\section{") || line.starts_with("\\subsection{"))
            && line.ends_with('}')
        {
            ParagraphEdge::Heading
        } else {
            ParagraphEdge::Unproved
        };
        return (left, right);
    }
    (left, ParagraphEdge::Unproved)
}

#[cfg(test)]
#[test]
fn native_markers_do_not_supply_paragraph_boundaries() {
    let after = "Earlier prose.\n\n% generated: sec:reading:earlier\nCurrent prose.\n\n";
    let start = after.find("Current prose.").unwrap();
    let end = start + "Current prose.\n".len();
    assert_eq!(
        paragraph_edges(after, start, end, &BTreeSet::new()).0,
        ParagraphEdge::Unproved
    );
    let before = "\nCurrent prose.\n% generated: sec:reading:later\n\nLater prose.\n";
    let start = before.find("Current prose.").unwrap();
    let end = start + "Current prose.\n".len();
    assert_eq!(
        paragraph_edges(before, start, end, &BTreeSet::new()).1,
        ParagraphEdge::Unproved
    );
}

#[cfg(test)]
#[test]
fn checked_heading_marker_and_grade_can_precede_a_tail() {
    let text = "% generated: subsec:checked\n\\secgrade{nec}%\nCurrent prose.\n\n";
    let start = text.find("Current prose.").unwrap();
    let end = start + "Current prose.\n".len();
    assert_eq!(
        paragraph_edges(text, start, end, &BTreeSet::new()).0,
        ParagraphEdge::Unproved
    );
    let headings = BTreeSet::from(["subsec:checked".to_owned()]);
    assert_eq!(
        paragraph_edges(text, start, end, &headings).0,
        ParagraphEdge::NativeHeadingTail
    );
    for intervening in [
        "\\secgrade{unknown}%",
        "\\secgrade{nec}",
        "\\secgrade{cont-unknown}%",
        "\\label{subsec:other}",
    ] {
        let changed = format!("% generated: subsec:checked\n{intervening}\nCurrent prose.\n\n");
        let start = changed.find("Current prose.").unwrap();
        let end = start + "Current prose.\n".len();
        assert_eq!(
            paragraph_edges(&changed, start, end, &headings).0,
            ParagraphEdge::Unproved,
            "{intervening}"
        );
    }
}

pub(super) fn admitted_layout(value: &str) -> bool {
    matches!(
        value,
        "lastline"
            | "stretch=2em"
            | "stretch=2em,wholewords"
            | "stretch=4em,rightskip=0pt plus 1em"
    )
}

fn after_handles(text: &str, start: usize, end: usize) -> usize {
    if text.get(start..end).is_none() {
        return start;
    }
    let mut at = start;
    while text[at..end].starts_with("\\handle*{")
        && let Some((_, next)) = braced(text, at + "\\handle*".len())
        && next <= end
    {
        at = next;
    }
    at
}

/// Return the start of checked prose following a paragraph instruction.
#[must_use]
pub fn prose_start(text: &str, start: usize, end: usize) -> usize {
    if text.get(start..end).is_none() {
        return start;
    }
    let at = after_handles(text, start, end);
    child_hook_end(text, at, end).map_or(start, |after| {
        let body = &text[after..end];
        end - body.strip_prefix("%\n").unwrap_or(body).trim_start().len()
    })
}

pub(super) fn display_layout(text: &str, start: usize, closed: usize) -> super::DisplayLayout {
    let line = &text[..start];
    let (previous, prefix) = line.rsplit_once('\n').unwrap_or(("", line));
    let tail = text[closed..]
        .split_once('\n')
        .map_or("", |(_, suffix)| suffix);
    super::DisplayLayout {
        prefix: if matching_display_layout(prefix, &text[start..]) {
            prefix.trim_start().to_owned()
        } else {
            String::new()
        },
        blank_before: !previous.is_empty()
            && previous
                .rsplit('\n')
                .next()
                .is_some_and(|s| s.trim().is_empty()),
        blank_after: !tail.is_empty() && tail.lines().next().is_some_and(|s| s.trim().is_empty()),
    }
}

pub(super) fn matching_display_layout(prefix: &str, display: &str) -> bool {
    if !admitted_display_layout(prefix) {
        return false;
    }
    let kind = if prefix.trim().starts_with("\\PaperAlignSep") {
        "align"
    } else {
        let Some((kind, _)) = braced(prefix.trim(), "\\PaperDisplayParagraph".len()) else {
            return false;
        };
        kind
    };
    display.starts_with(&format!("\\begin{{{kind}}}"))
}

pub(super) fn admitted_display_layout(value: &str) -> bool {
    let trimmed = value.trim();
    if !trimmed.starts_with('\\') {
        return false;
    }
    let (command, command_end) = command_at(trimmed, 0);
    if command == "\\PaperAlignSep" {
        return matches!(
            trimmed,
            "\\PaperAlignSep{2pt}" | "\\PaperAlignSep{3pt}" | "\\PaperAlignSep{9pt}"
        );
    }
    if command != "\\PaperDisplayParagraph" {
        return false;
    }
    let rest = &trimmed[command_end..];
    let Some((kind, after_kind)) = braced(rest, 0) else {
        return false;
    };
    let Some((options, after_options)) = braced(rest, after_kind) else {
        return false;
    };
    matches!(
        (kind, options),
        ("equation", "lastline" | "stretch=2em") | ("align", "stretch=2em,wholewords")
    ) && rest[after_options..].trim().is_empty()
}

struct Importer<'a> {
    path: &'a str,
    text: &'a str,
    markers: &'a [(String, String)],
    heading_units: &'a BTreeSet<String>,
    draft: SourceDraft,
    advance: Option<usize>,
    pending_display: bool,
}
impl Importer<'_> {
    fn math_fault(&mut self, start: usize, end: usize) {
        if self
            .draft
            .math
            .iter()
            .any(|item| item.site.start_byte == start)
        {
            return;
        }
        let index = self.draft.math.len();
        self.draft.math.push(MathDraft {
            local_key: format!("unresolved-{index}"),
            source: self.text[start..end].into(),
            site: site(self.path, self.text, start, end),
            parse_status: "unresolved".into(),
            dependencies: Vec::new(),
            refusals: vec!["unresolved mathematics".into()],
        });
    }

    fn targets(&mut self, targets: Vec<TargetDraft>) {
        for mut target in targets {
            target.occurrence = self.draft.metadata_targets.len();
            self.draft.metadata_targets.push(target);
        }
    }
    fn event(&mut self, start: usize, end: usize, kind: &str) {
        let index = self.draft.events.len();
        self.draft.events.push(EventDraft {
            kind: kind.into(),
            site: site(self.path, self.text, start, end),
            source: self.text[start..end].into(),
        });
        self.draft.accounting.push(AccountPiece {
            start_byte: start,
            end_byte: end,
            owner: AccountOwner::Event(index),
        });
    }
    fn block(
        &mut self,
        start: usize,
        end: usize,
        kind: BlockKind,
        fields: BlockFields,
        native: bool,
    ) {
        let index = self.draft.blocks.len();
        let paragraph = matches!(fields, BlockFields::Paragraph { .. });
        self.draft.blocks.push(BlockDraft {
            local_index: index,
            site: site(self.path, self.text, start, end),
            kind,
            fields,
            children: Vec::new(),
            events: Vec::new(),
            status: BlockStatus::Decoded,
        });
        let owner = if native {
            AccountOwner::ExistingNative(index)
        } else {
            AccountOwner::Content(index)
        };
        self.draft.accounting.push(AccountPiece {
            start_byte: start,
            end_byte: end,
            owner,
        });
        if paragraph {
            let (left, right) = paragraph_edges(self.text, start, end, self.heading_units);
            // The interval owns the prefix, but only its prose supplies boundary tokens.
            let prose = match &self.draft.blocks[index].fields {
                BlockFields::Paragraph { layout, .. } if !layout.is_empty() => {
                    prose_start(self.text, start, end)
                }
                _ => start,
            };
            let semantic = located_inline(self.path, self.text, prose, end).map_or_else(
                |_| String::new(),
                |pieces| {
                    pieces
                        .into_iter()
                        .map(|piece| piece.semantic)
                        .collect::<String>()
                },
            );
            let mut tokens = semantic.split_whitespace();
            let first_token = tokens.next().map(str::to_owned);
            let last_token = semantic.split_whitespace().last().map(str::to_owned);
            self.draft.paragraph_boundaries.push(ParagraphBoundary {
                block_index: index,
                left,
                right,
                first_token,
                last_token,
            });
        }
    }
    #[allow(clippy::too_many_arguments)] // Accounted range and fault range are independent.
    fn refuse(
        &mut self,
        start: usize,
        end: usize,
        fault_start: usize,
        fault_end: usize,
        kind: &BlockKind,
        command: &str,
        reason: &str,
    ) {
        let mut end = end;
        let mut fault_end = fault_end;
        let mut reason = reason.to_owned();
        if reason.starts_with("unbalanced argument") {
            let open = self.text[fault_start..]
                .find('{')
                .map(|offset| fault_start + offset);
            if let Some((_, closed)) = open.and_then(|open| braced(self.text, open)) {
                fault_end = closed;
                if closed > end {
                    end = self.text[closed..]
                        .find('\n')
                        .map_or(self.text.len(), |offset| closed + offset + 1);
                    reason = "argument crosses block boundary".into();
                }
            } else {
                end = self.text.len();
                fault_end = end;
            }
            self.advance = Some(end);
        }
        if reason == "unresolved mathematics" {
            self.math_fault(fault_start, fault_end);
        }
        let index = self.draft.refusals.len();
        let block_index = self.draft.blocks.len();
        self.draft.refusals.push(Refusal {
            outer_block_index: block_index,
            is_primary: true,
            code: reason.clone(),
            site: site(self.path, self.text, fault_start, fault_end),
            block_kind: kind.clone(),
            command_or_environment: command.into(),
            reason,
        });
        let children = if matches!(
            kind,
            BlockKind::TheoremContainer
                | BlockKind::StatementBox
                | BlockKind::EconomicsBox
                | BlockKind::EpistemologyBox
        ) {
            container_children(self.path, self.text, start, end, self.markers).0
        } else {
            Vec::new()
        };
        // Keep a located header for diagnostics even when a body leaf is unresolved.
        // Transfer also requires the decoded status of the entire container.
        let fields = if matches!(kind, BlockKind::StatementBox | BlockKind::EpistemologyBox) {
            let (_, after) = command_at(self.text, start);
            braced(self.text, after)
                .and_then(|(name, open)| box_header(self.path, self.text, name, open))
                .map(|(fields, _, _)| fields)
        } else if *kind == BlockKind::TheoremContainer {
            super::containers::refused_opening(self.path, self.text, start, end, &children)
        } else {
            None
        };
        self.draft.blocks.push(BlockDraft {
            local_index: block_index,
            site: site(self.path, self.text, start, end),
            kind: kind.clone(),
            fields: fields.unwrap_or_else(|| BlockFields::Unresolved {
                production: command.into(),
            }),
            children,
            events: Vec::new(),
            status: BlockStatus::Unresolved,
        });
        self.draft.accounting.push(AccountPiece {
            start_byte: start,
            end_byte: end,
            owner: AccountOwner::Refusal(index),
        });
        self.scan_faults(start, end, block_index, kind);
    }

    #[allow(clippy::too_many_lines, clippy::collapsible_if)] // One pass preserves source order across lexical fault kinds.
    fn scan_faults(&mut self, start: usize, end: usize, block_index: usize, kind: &BlockKind) {
        let text = self.text;
        let content = match &self.draft.blocks[block_index].fields {
            BlockFields::Result { parts, .. } => {
                parts.last().map_or(start, |part| part.site.end_byte)
            }
            _ => start,
        };
        let mut walker = Walker::new(&text[..end], content);
        while let Some((at, next, token)) = walker.next() {
            let fault = match token {
                Lexeme::Comment
                    if at == start
                        && *kind == BlockKind::ExistingNativeInclusion
                        && text[start..end].starts_with("% generated: ") =>
                {
                    None
                }
                Lexeme::Comment if empty_line_join(self.text, at, next, end) => None,
                Lexeme::Comment => {
                    Some((at, at + 1, "comment in content".to_owned(), "%".to_owned()))
                }
                Lexeme::Dollar => {
                    let mut closed = end;
                    while let Some((_, last, item)) = walker.next() {
                        if item == Lexeme::Dollar {
                            closed = last;
                            break;
                        }
                    }
                    Some((
                        at,
                        closed,
                        "unresolved mathematics".to_owned(),
                        "$".to_owned(),
                    ))
                }
                Lexeme::Command(command) => match production(command) {
                    Some(Production::Begin | Production::End) => {
                        if let Some((name, after)) = braced(self.text, next) {
                            walker.cursor = after;
                            if command == "\\begin"
                                && matches!(
                                    name,
                                    "equation"
                                        | "equation*"
                                        | "align"
                                        | "align*"
                                        | "gather"
                                        | "gathered"
                                        | "split"
                                        | "array"
                                        | "cases"
                                        | "pmatrix"
                                )
                            {
                                if let Some((closed, _)) = environment_end(self.text, at) {
                                    if closed <= end {
                                        let code = "unresolved mathematics";
                                        self.math_fault(at, closed);
                                        if at != start
                                            && !self.draft.refusals.iter().any(|item| {
                                                item.outer_block_index == block_index
                                                    && item.site.start_byte == at
                                                    && item.code == code
                                            })
                                        {
                                            self.draft.refusals.push(Refusal {
                                                outer_block_index: block_index,
                                                is_primary: false,
                                                code: code.into(),
                                                site: site(self.path, self.text, at, closed),
                                                block_kind: kind.clone(),
                                                command_or_environment: name.into(),
                                                reason: code.into(),
                                            });
                                        }
                                        walker.cursor = closed;
                                    }
                                }
                            }
                            (command == "\\begin" && at != start).then(|| {
                                (
                                    at,
                                    after,
                                    format!("unsupported environment {name}"),
                                    name.to_owned(),
                                )
                            })
                        } else {
                            Some((
                                at,
                                next,
                                "unbalanced environment".to_owned(),
                                command.to_owned(),
                            ))
                        }
                    }
                    Some(
                        Production::Style
                        | Production::Tag
                        | Production::Handle
                        | Production::Reference
                        | Production::Citation,
                    ) => {
                        let argument_start =
                            next + usize::from(self.text.as_bytes().get(next) == Some(&b'*'));
                        if self.text.as_bytes().get(argument_start) == Some(&b'[') {
                            Some((
                                at,
                                argument_start + 1,
                                format!("unsupported optional argument of {command}"),
                                command.to_owned(),
                            ))
                        } else if self.text.as_bytes().get(argument_start) != Some(&b'{') {
                            Some((
                                at,
                                argument_start.min(end),
                                format!("missing argument of {command}"),
                                command.to_owned(),
                            ))
                        } else {
                            None
                        }
                    }
                    Some(Production::Opaque) => {
                        if let Some(delimiter) = self.text[next..end].chars().next()
                            && let Some(offset) =
                                self.text[next + delimiter.len_utf8()..end].find(delimiter)
                        {
                            walker.cursor =
                                next + delimiter.len_utf8() + offset + delimiter.len_utf8();
                        }
                        Some((
                            at,
                            next,
                            format!("unsupported command {command}"),
                            command.to_owned(),
                        ))
                    }
                    Some(_) => None,
                    None => Some((
                        at,
                        next,
                        format!("unsupported command {command}"),
                        command.to_owned(),
                    )),
                },
                _ => None,
            };
            let Some((fault_start, fault_end, code, command)) = fault else {
                continue;
            };
            if code == "unresolved mathematics" {
                self.math_fault(fault_start, fault_end);
            }
            if self.draft.refusals.iter().any(|item| {
                item.outer_block_index == block_index
                    && item.site.start_byte == fault_start
                    && (item.code == code || !item.is_primary)
            }) {
                continue;
            }
            self.draft.refusals.push(Refusal {
                outer_block_index: block_index,
                is_primary: false,
                code: code.clone(),
                site: site(self.path, self.text, fault_start, fault_end),
                block_kind: kind.clone(),
                command_or_environment: command,
                reason: code,
            });
        }
    }
    #[allow(clippy::too_many_lines, clippy::collapsible_if)] // One located source line has closed lexical cases.
    fn line(&mut self, start: usize, end: usize) {
        let raw = &self.text[start..end];
        let trimmed = raw.trim_start();
        let prefix = raw.len() - trimmed.len();
        if prefix > 0 {
            self.event(start, start + prefix, "lexical-trivia");
        }
        let body_start = start + prefix;
        if body_start == end {
            return;
        }
        let body = &self.text[body_start..end];
        if body.starts_with('%') {
            let first_end = body
                .find('\n')
                .map_or(end, |offset| body_start + offset + 1);
            if prefix == 0
                && let Some(fields) = native_fields(self.text, body_start, first_end, self.markers)
            {
                self.block(
                    body_start,
                    first_end,
                    BlockKind::ExistingNativeInclusion,
                    fields,
                    true,
                );
            } else if body.starts_with("% generated: ") {
                self.refuse(
                    body_start,
                    first_end,
                    body_start,
                    first_end,
                    &BlockKind::ExistingNativeInclusion,
                    "% generated:",
                    "unowned generated marker",
                );
            } else {
                self.event(body_start, first_end, "lexical-trivia");
            }
            if first_end < end {
                self.line(first_end, end);
            }
            return;
        }
        if (body.starts_with('\\')
            && production(command_at(body, 0).0) == Some(Production::Wrapper))
            || body.starts_with("\\end{document}")
        {
            self.event(body_start, end, "document-wrapper");
            return;
        }
        let instruction = after_handles(self.text, body_start, end);
        if let Some(after) = child_hook_end(self.text, instruction, end) {
            let prefix = &self.text[instruction..after];
            let intent = if prefix == "\\noindent" {
                Some("noindent")
            } else {
                prefix
                    .strip_prefix("\\PaperParagraph{")
                    .and_then(|value| value.strip_suffix('}'))
                    .filter(|value| admitted_layout(value))
            };
            let prose = self.text[after..end]
                .strip_prefix("%\n")
                .unwrap_or(&self.text[after..end])
                .trim_start_matches([' ', '\t']);
            if let Some(intent) = intent
                && !prose.trim().is_empty()
                && !(instruction == body_start && prose.starts_with("\\handle*"))
                && !prose.starts_with(['%', '{'])
                && child_hook_end(prose, 0, prose.len()).is_none()
                && let Ok((mut runs, mut targets)) = inline(
                    self.path,
                    self.text,
                    &self.text[body_start..instruction],
                    body_start,
                )
                && let Ok((tail, references)) =
                    inline(self.path, self.text, prose, end - prose.len())
            {
                runs.extend(tail);
                targets.extend(references);
                self.targets(targets);
                let continuation = std::mem::take(&mut self.pending_display);
                self.block(
                    body_start,
                    end,
                    BlockKind::Paragraph,
                    BlockFields::Paragraph {
                        continuation,
                        layout: vec![intent.to_owned()],
                        runs,
                    },
                    false,
                );
                return;
            }
        }
        if instruction == body_start
            && (body.starts_with("\\PaperParagraph{") || body.starts_with("\\noindent"))
            && self.text[prose_start(self.text, body_start, end)..end].starts_with("\\handle*{")
        {
            self.refuse(
                body_start,
                end,
                body_start,
                end,
                &BlockKind::Paragraph,
                body,
                "invalid paragraph layout order",
            );
            return;
        }
        if body.starts_with('\\') && command_at(body, 0).0 == "\\PaperParagraph" {
            let rest = &body["\\PaperParagraph".len()..];
            if let Some((options, end_option)) = braced(rest, 0) {
                if admitted_layout(options) {
                    let consumed = "\\PaperParagraph".len() + end_option;
                    self.event(body_start, body_start + consumed, "layout-instruction");
                    if body_start + consumed < end {
                        self.line(body_start + consumed, end);
                    }
                    return;
                }
            }
            self.refuse(
                body_start,
                end,
                body_start,
                end,
                &BlockKind::Paragraph,
                "\\PaperParagraph",
                "unsupported layout option",
            );
            return;
        }
        if let Some((level, star, title, consumed)) = heading(body) {
            if body[consumed..].trim().is_empty() {
                self.pending_display = false;
                let title_start = body_start + consumed - title.len() - 1;
                match inline(self.path, self.text, title, title_start) {
                    Ok((runs, targets)) => {
                        self.targets(targets);
                        self.block(
                            body_start,
                            end,
                            BlockKind::Heading,
                            BlockFields::Heading {
                                level: level.into(),
                                star,
                                title: runs,
                                label_selector: None,
                            },
                            false,
                        );
                    }
                    Err((a, b, reason)) => {
                        self.refuse(body_start, end, a, b, &BlockKind::Heading, level, &reason);
                    }
                }
                return;
            }
        }
        if body.starts_with('\\') && production(command_at(body, 0).0) == Some(Production::Begin) {
            self.refuse(
                body_start,
                end,
                body_start,
                end,
                &BlockKind::Refusal,
                "\\begin",
                "unbalanced environment",
            );
            return;
        }
        if body.starts_with('\\') {
            let (command, command_end) = command_at(body, 0);
            if production(command) == Some(Production::Label) {
                if let Some((key, consumed)) = braced(body, command_end) {
                    self.targets(vec![TargetDraft {
                        selector: key.into(),
                        exact_key: key.into(),
                        source_command: command.into(),
                        site: site(self.path, self.text, body_start, body_start + consumed),
                        occurrence: 0,
                    }]);
                    self.event(body_start, body_start + consumed, "label-event");
                    if body_start + consumed < end {
                        self.line(body_start + consumed, end);
                    }
                } else {
                    self.refuse(
                        body_start,
                        end,
                        body_start,
                        end,
                        &BlockKind::Refusal,
                        command,
                        "malformed label",
                    );
                }
                return;
            }
            if matches!(
                production(command),
                Some(
                    Production::Checking
                        | Production::Event
                        | Production::ParagraphHook
                        | Production::Appendix
                )
            ) {
                let consumed = if body.as_bytes().get(command_end) == Some(&b'{') {
                    let Some((_, next)) = braced(body, command_end) else {
                        self.refuse(
                            body_start,
                            end,
                            body_start,
                            end,
                            &BlockKind::Refusal,
                            command,
                            &format!("unbalanced argument of {command}"),
                        );
                        return;
                    };
                    next
                } else {
                    command_end
                };
                self.event(
                    body_start,
                    body_start + consumed,
                    if command == "\\appendix" {
                        "appendix-event"
                    } else if production(command) == Some(Production::Checking) {
                        "checking-effect"
                    } else {
                        "source-event"
                    },
                );
                if body_start + consumed < end {
                    self.line(body_start + consumed, end);
                }
                return;
            }
        }
        match inline(self.path, self.text, body, body_start) {
            Ok((runs, targets)) => {
                self.targets(targets);
                let continuation = std::mem::take(&mut self.pending_display);
                self.block(
                    body_start,
                    end,
                    BlockKind::Paragraph,
                    BlockFields::Paragraph {
                        continuation,
                        layout: Vec::new(),
                        runs,
                    },
                    false,
                );
            }
            Err((a, b, reason)) => {
                self.pending_display = false;
                self.refuse(
                    body_start,
                    end,
                    a,
                    b,
                    &BlockKind::Paragraph,
                    &body[a - body_start..b - body_start],
                    &reason,
                );
            }
        }
    }
}

#[allow(clippy::too_many_lines)] // Nested equation cells and inline sites share a single source-order inventory.
fn collected_math(path: &str, text: &str, blocks: &[BlockDraft]) -> Vec<MathDraft> {
    fn equation_node(node: &EquationNodeDraft, output: &mut Vec<MathDraft>) {
        match node {
            EquationNodeDraft::RawMath { source, site } => output.push(MathDraft {
                local_key: format!("math-{}-{}", site.start_byte, site.end_byte),
                source: source.clone(),
                site: site.clone(),
                parse_status: "draft".into(),
                dependencies: Vec::new(),
                refusals: Vec::new(),
            }),
            EquationNodeDraft::Sequence { children, .. } => {
                for child in children {
                    equation_node(child, output);
                }
            }
            EquationNodeDraft::Boxed { child, .. } => equation_node(child, output),
            EquationNodeDraft::Grid { rows, .. } => {
                for row in rows {
                    for cell in &row.cells {
                        equation_node(cell, output);
                    }
                }
            }
            _ => {}
        }
    }
    fn equation(draft: &EquationDraft, output: &mut Vec<MathDraft>) {
        for row in &draft.rows {
            for cell in &row.cells {
                equation_node(cell, output);
            }
            if let Some(tag) = &row.tag {
                for run in &tag.annotation {
                    if let AnnotationRun::RawMath(source) = run {
                        output.push(MathDraft {
                            local_key: format!(
                                "math-tag-{}-{}",
                                tag.site.start_byte, tag.site.end_byte
                            ),
                            source: source.clone(),
                            site: tag.site.clone(),
                            parse_status: "draft".into(),
                            dependencies: Vec::new(),
                            refusals: Vec::new(),
                        });
                    }
                }
            }
        }
    }
    fn runs(path: &str, text: &str, source: &[Run], output: &mut Vec<MathDraft>) {
        for run in source {
            match run {
                Run::Math { local_key } => {
                    let Some((start, end)) = local_key
                        .strip_prefix("math-")
                        .and_then(|value| value.split_once('-'))
                        .and_then(|(start, end)| Some((start.parse().ok()?, end.parse().ok()?)))
                    else {
                        continue;
                    };
                    if let Some(source) = text.get(start..end) {
                        output.push(MathDraft {
                            local_key: local_key.clone(),
                            source: source.into(),
                            site: site(path, text, start, end),
                            parse_status: "draft".into(),
                            dependencies: Vec::new(),
                            refusals: Vec::new(),
                        });
                    }
                }
                Run::Gloss { term, explanation } => {
                    runs(path, text, term, output);
                    runs(path, text, explanation, output);
                }
                Run::Style { runs: children, .. } | Run::Quoted { children } => {
                    runs(path, text, children, output);
                }
                _ => {}
            }
        }
    }
    fn visit_blocks(path: &str, text: &str, source: &[BlockDraft], output: &mut Vec<MathDraft>) {
        for block in source {
            match &block.fields {
                BlockFields::Granting {
                    explanation: inline,
                    ..
                }
                | BlockFields::Paragraph { runs: inline, .. } => runs(path, text, inline, output),
                BlockFields::Statement { title, .. }
                | BlockFields::ListItem { title, .. }
                | BlockFields::Epist { title, .. }
                | BlockFields::Heading { title, .. } => runs(path, text, title, output),
                BlockFields::Equation { draft } => equation(draft, output),
                _ => {}
            }
            visit_blocks(path, text, &block.children, output);
        }
    }
    let mut output = Vec::new();
    visit_blocks(path, text, blocks, &mut output);
    output.sort_by_key(|draft| draft.site.start_byte);
    output
}

/// Decode bounded forms and account for all supplied bytes without admitting them.
/// # Errors
/// Refuses invalid UTF-8 or an invalid independent accounting partition.
/// # Panics
/// Panics only if a line loses an opener already found in it or a block just inserted cannot be accessed; supplied bytes cannot arrange either condition.
#[allow(clippy::too_many_lines, clippy::single_match_else)] // The source-order pass closes each block before accounting it.
pub fn import_source(
    path: &str,
    bytes: &[u8],
    digest: String,
    markers: &[(String, String)],
) -> Result<SourceDraft, ImportFault> {
    import_source_with_headings(path, bytes, digest, markers, &BTreeSet::new())
}

/// Decode source bytes with checked heading-unit identities available to paragraph edges.
/// # Errors
/// Refuses invalid UTF-8 or an invalid independent accounting partition.
/// # Panics
/// Panics only if a line loses an opener already found in it or a block just inserted cannot be accessed; supplied bytes cannot arrange either condition.
#[allow(clippy::too_many_lines, clippy::single_match_else)] // One located source line has closed lexical cases.
pub fn import_source_with_headings(
    path: &str,
    bytes: &[u8],
    digest: String,
    markers: &[(String, String)],
    heading_units: &BTreeSet<String>,
) -> Result<SourceDraft, ImportFault> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| ImportFault::Encoding { path: path.into() })?;
    let mut importer = Importer {
        path,
        text,
        markers,
        heading_units,
        draft: SourceDraft {
            path: path.into(),
            digest,
            document: if path.contains("/explainer/") {
                "explainer"
            } else {
                "paper"
            }
            .into(),
            language: "en".into(),
            proposed_unit_id: None,
            metadata_targets: Vec::new(),
            math: Vec::new(),
            blocks: Vec::new(),
            events: Vec::new(),
            accounting: Vec::new(),
            paragraph_boundaries: Vec::new(),
            refusals: Vec::new(),
            byte_length: bytes.len(),
        },
        advance: None,
        pending_display: false,
    };
    let mut cursor = 0usize;
    while cursor < text.len() {
        let line_end = text[cursor..]
            .find('\n')
            .map_or(text.len(), |offset| cursor + offset + 1);
        let line = &text[cursor..line_end];
        let trimmed = line.trim_start();
        if trimmed.trim().is_empty() {
            importer.pending_display = false;
        }
        if matches!(
            trimmed.trim_end(),
            "\\setcounter{subsection}{-1}%" | "\\begingroup\\hypersetup{hidelinks}%"
        ) {
            importer.event(cursor, line_end, "document-wrapper");
            cursor = line_end;
            continue;
        }
        if matches!(
            trimmed.split_once('{').map(|pair| pair.0),
            Some("\\formalfoot" | "\\refrain" | "\\paperrefrain" | "\\appblock" | "\\gateway")
        ) {
            let at = cursor + line.len() - trimmed.len();
            let (command, mut after) = command_at(text, at);
            let kind = match command {
                "\\formalfoot" => BlockKind::FormalNote,
                "\\appblock" => BlockKind::AppendixEvent,
                "\\gateway" => BlockKind::Heading,
                _ => BlockKind::Refrain,
            };
            let count = if kind == BlockKind::FormalNote { 1 } else { 2 };
            for _ in 0..count {
                let Some((_, next)) = braced(text, after) else {
                    break;
                };
                after = next;
            }
            if cursor < at {
                importer.event(cursor, at, "lexical-trivia");
            }
            let end = text[after..]
                .find('\n')
                .map_or(text.len(), |offset| after + offset + 1);
            let end = if kind == BlockKind::AppendixEvent {
                appendix_end(text, after).max(end)
            } else {
                end
            };
            if let Some((kind, fields, closed, targets)) = command_fields(path, text, at)
                && closed == after
                && (matches!(
                    fields,
                    BlockFields::AppBlock { .. } | BlockFields::Gateway { .. }
                ) || text[closed..end].trim().is_empty())
            {
                importer.targets(targets);
                if kind == BlockKind::AppendixEvent {
                    let stop = end;
                    let (mut children, references) =
                        list_body(path, text, "appblock", closed, stop, markers);
                    let mut display = false;
                    let fault = children.iter_mut().find_map(|child| {
                        if !matches!(child.kind, BlockKind::Paragraph | BlockKind::Display) {
                            return Some((
                                child.site.start_byte,
                                child.site.end_byte,
                                format!("unsupported appendix child {:?}", child.kind),
                            ));
                        }
                        super::containers::decode_child(path, text, child).err()
                    });
                    if children.is_empty() {
                        importer.refuse(at, stop, at, after, &kind, command, "empty appendix body");
                    } else if let Some((start, end, reason)) = fault {
                        importer.refuse(at, stop, start, end, &kind, command, &reason);
                    } else {
                        let mut combined = references;
                        for child in &children {
                            if let BlockFields::Equation { draft } = &child.fields {
                                combined.extend(equation_targets(text, draft));
                                display = true;
                            }
                        }
                        combined.sort_by_key(|target| target.site.start_byte);
                        importer.targets(combined);
                        importer.block(at, stop, kind, fields, false);
                        let block = importer.draft.blocks.last_mut().expect("inserted appendix");
                        block.children = children;
                        if display {
                            block.status = BlockStatus::ResolutionNeeded;
                        }
                    }
                    cursor = stop;
                    continue;
                }
                importer.block(at, closed, kind.clone(), fields, false);
                cursor = closed;
                if end > closed && text[closed..end].trim().is_empty() {
                    importer.event(closed, end, "lexical-trivia");
                    cursor = end;
                }
                continue;
            }
            importer.refuse(
                at,
                end,
                at,
                after,
                &kind,
                command,
                "unsupported container arguments",
            );
            cursor = end;
        } else if trimmed.starts_with("\\PaperNeedLines{5}\\subsection{") {
            let at = cursor + line.find("\\subsection{").expect("checked heading");
            importer.event(cursor, at, "layout-instruction");
            cursor = at;
        } else if trimmed.starts_with("\\begin{document}") {
            importer.event(cursor, line_end, "document-wrapper");
            cursor = line_end;
        } else if trimmed.starts_with('\\')
            && matches!(
                command_at(trimmed, 0).0,
                "\\PaperDisplayParagraph" | "\\PaperAlignSep"
            )
            && trimmed.contains("\\begin{")
        {
            let begin = cursor + line.find("\\begin{").expect("checked line contains begin");
            let prefix = text[cursor..begin].trim();
            if matching_display_layout(prefix, &text[begin..]) {
                importer.event(cursor, begin, "layout-instruction");
                cursor = begin;
                continue;
            }
            importer.refuse(
                cursor,
                begin,
                cursor,
                begin,
                &BlockKind::Display,
                "\\PaperDisplayParagraph",
                "unsupported layout option",
            );
            if let Some((closed, name)) = environment_end(text, begin) {
                let end = text[closed..]
                    .find('\n')
                    .map_or(text.len(), |offset| closed + offset + 1);
                importer.refuse(
                    begin,
                    end,
                    begin,
                    closed,
                    &environment_kind(&name),
                    &name,
                    &format!("unsupported environment {name}"),
                );
                importer.pending_display = matches!(environment_kind(&name), BlockKind::Display);
                cursor = end;
            } else {
                importer.refuse(
                    begin,
                    text.len(),
                    begin,
                    text.len(),
                    &BlockKind::Refusal,
                    "\\begin",
                    "unbalanced environment",
                );
                cursor = text.len();
            }
        } else if trimmed.starts_with("\\begin{") {
            let begin = cursor + line.len() - trimmed.len();
            if begin > cursor {
                importer.event(cursor, begin, "lexical-trivia");
            }
            match environment_end(text, begin) {
                Some((closed, name)) => {
                    let end = text[closed..]
                        .find('\n')
                        .map_or(text.len(), |offset| closed + offset + 1);
                    if name == "tabular" {
                        if text[closed..end].trim().is_empty()
                            && let Some(fields) = table_fields(text, begin, closed)
                        {
                            importer.block(begin, end, BlockKind::Table, fields, false);
                        } else {
                            importer.refuse(
                                begin,
                                end,
                                begin,
                                closed,
                                &BlockKind::Table,
                                &name,
                                &format!("unsupported environment {name}"),
                            );
                        }
                    } else if matches!(name.as_str(), "equation" | "equation*" | "align" | "align*")
                    {
                        match decode_equation_source(path, text, begin) {
                            Ok(draft) if text[closed..end].trim().is_empty() => {
                                importer.targets(equation_targets(text, &draft));
                                importer.block(
                                    begin,
                                    end,
                                    BlockKind::Display,
                                    BlockFields::Equation { draft },
                                    false,
                                );
                                if let Some(block) = importer.draft.blocks.last_mut() {
                                    block.status = BlockStatus::ResolutionNeeded;
                                }
                            }
                            Ok(_) => importer.refuse(
                                begin,
                                end,
                                closed,
                                end,
                                &BlockKind::Display,
                                &name,
                                "unsupported equation suffix",
                            ),
                            Err((fault, reason)) => importer.refuse(
                                begin,
                                end,
                                fault.start_byte,
                                fault.end_byte,
                                &BlockKind::Display,
                                &name,
                                &reason,
                            ),
                        }
                    } else if ResultKind::from_name(&name).is_some()
                        || matches!(
                            name.as_str(),
                            "statement" | "epist" | "serieslist" | "itemize"
                        )
                    {
                        let decoded = if let Some(kind) = ResultKind::from_name(&name) {
                            decode_result(path, text, begin, closed, end, kind, markers)
                        } else if matches!(name.as_str(), "serieslist" | "itemize") {
                            decode_list(path, text, begin, closed, &name, markers)
                        } else {
                            decode_box(path, text, begin, closed, end, &name, markers)
                        };
                        match decoded {
                            Ok((fields, children, targets)) => {
                                let has_equation = children
                                    .iter()
                                    .flat_map(|child| std::iter::once(child).chain(&child.children))
                                    .any(|child| {
                                        matches!(child.fields, BlockFields::Equation { .. })
                                    });
                                let mut combined = targets;
                                for child in children
                                    .iter()
                                    .flat_map(|child| std::iter::once(child).chain(&child.children))
                                {
                                    if let BlockFields::Equation { draft } = &child.fields {
                                        combined.extend(equation_targets(text, draft));
                                    }
                                }
                                combined.sort_by_key(|target| target.site.start_byte);
                                importer.targets(combined);
                                importer.block(begin, end, environment_kind(&name), fields, false);
                                let block = importer
                                    .draft
                                    .blocks
                                    .last_mut()
                                    .expect("block just inserted");
                                block.children = children;
                                record_child_layout(
                                    path,
                                    text,
                                    &mut block.children,
                                    &mut importer.draft.events,
                                );
                                if has_equation {
                                    block.status = BlockStatus::ResolutionNeeded;
                                }
                            }
                            Err((fault_start, fault_end, reason)) => importer.refuse(
                                begin,
                                end,
                                fault_start,
                                fault_end,
                                &environment_kind(&name),
                                &name,
                                &reason,
                            ),
                        }
                    } else {
                        importer.refuse(
                            begin,
                            end,
                            begin,
                            closed,
                            &environment_kind(&name),
                            &name,
                            &format!("unsupported environment {name}"),
                        );
                    }
                    importer.pending_display =
                        matches!(environment_kind(&name), BlockKind::Display);
                    cursor = end;
                }
                None => {
                    importer.refuse(
                        begin,
                        text.len(),
                        begin,
                        text.len(),
                        &BlockKind::Refusal,
                        "\\begin",
                        "unbalanced environment",
                    );
                    cursor = text.len();
                }
            }
        } else {
            let mut end = line_end;
            if !boundary_line(line) || opening_hook(line) {
                while end < text.len() {
                    let next_end = text[end..]
                        .find('\n')
                        .map_or(text.len(), |offset| end + offset + 1);
                    if boundary_line(&text[end..next_end]) {
                        break;
                    }
                    end = next_end;
                }
            }
            importer.line(cursor, end);
            cursor = importer.advance.take().unwrap_or(end);
        }
    }
    importer
        .draft
        .math
        .extend(collected_math(path, text, &importer.draft.blocks));
    importer
        .draft
        .math
        .sort_by_key(|draft| draft.site.start_byte);
    validate_accounting(&importer.draft, bytes)?;
    Ok(importer.draft)
}

/// Verify the byte partition independently of the importer that produced it.
/// # Errors
/// Refuses holes, overlaps, split UTF-8 boundaries and unknown owners.
pub fn validate_accounting(draft: &SourceDraft, bytes: &[u8]) -> Result<(), ImportFault> {
    let text = std::str::from_utf8(bytes).map_err(|_| ImportFault::Encoding {
        path: draft.path.clone(),
    })?;
    let mut cursor = 0usize;
    for piece in &draft.accounting {
        let reason = if piece.start_byte > cursor {
            Some("hole")
        } else if piece.start_byte < cursor {
            Some("overlap")
        } else if piece.end_byte <= piece.start_byte || piece.end_byte > bytes.len() {
            Some("range")
        } else if !text.is_char_boundary(piece.start_byte) || !text.is_char_boundary(piece.end_byte)
        {
            Some("unicode boundary")
        } else {
            match piece.owner {
                AccountOwner::Content(index) | AccountOwner::ExistingNative(index)
                    if index >= draft.blocks.len() =>
                {
                    Some("missing owner")
                }
                AccountOwner::Event(index) if index >= draft.events.len() => Some("missing owner"),
                AccountOwner::Refusal(index) if index >= draft.refusals.len() => {
                    Some("missing owner")
                }
                AccountOwner::Refusal(index) if !draft.refusals[index].is_primary => {
                    Some("secondary refusal owner")
                }
                _ => None,
            }
        };
        if let Some(reason) = reason {
            return Err(ImportFault::Accounting {
                path: draft.path.clone(),
                at: cursor,
                reason,
            });
        }
        cursor = piece.end_byte;
    }
    if cursor != bytes.len() {
        return Err(ImportFault::Accounting {
            path: draft.path.clone(),
            at: cursor,
            reason: "hole",
        });
    }
    Ok(())
}

/// Confirm that the bytes used for a diagnostic draft are still the bytes at its consumer.
/// # Errors
/// Refuses any changed byte, including a changed or missing suffix.
pub fn ensure_unchanged(path: &str, captured: &[u8], current: &[u8]) -> Result<(), ImportFault> {
    if captured == current {
        Ok(())
    } else {
        Err(ImportFault::InputChanged { path: path.into() })
    }
}
