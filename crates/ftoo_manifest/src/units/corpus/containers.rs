//! Closed draft decoding for the first registered result containers.

use super::import::{braced, command_at, container_children, decode_equation_source, site};
use super::{
    BlockDraft, BlockFields, BlockKind, BlockStatus, ResultGrade, ResultGradeCode, ResultHeader,
    ResultKind, ResultPart, ResultPartKind, Site, TargetDraft,
};

pub(super) type DecodeFault = (usize, usize, String);

fn fault(at: usize, end: usize, reason: &str) -> DecodeFault {
    (at, end, reason.into())
}

fn part(path: &str, text: &str, start: usize, end: usize, kind: ResultPartKind) -> ResultPart {
    ResultPart {
        kind,
        site: site(path, text, start, end),
    }
}

fn argument<'a>(text: &'a str, at: usize, command: &str) -> Option<(&'a str, usize)> {
    text.get(at..)?.starts_with('\\').then_some(())?;
    let (actual, end) = command_at(text, at);
    (actual == command).then_some(())?;
    braced(text, end)
}

fn is_command(text: &str, at: usize, command: &str) -> bool {
    text.get(at..).is_some_and(|rest| rest.starts_with('\\')) && command_at(text, at).0 == command
}

fn ascii_space(text: &str) -> bool {
    text.bytes()
        .all(|byte| matches!(byte, b' ' | b'\t' | b'\r' | b'\n'))
}

impl ResultHeader {
    /// Read a result header independently of whether the body is convertible.
    #[must_use]
    pub fn from_opening(path: &str, text: &str, start: usize) -> Option<Self> {
        let rest = text.get(start..)?.strip_prefix("\\begin{")?;
        let (kind, _) = rest.split_once("}[")?;
        ResultKind::from_name(kind)?;
        let at = start + "\\begin{}[".len() + kind.len();
        let (header, end) = decode_header(path, text, at)?;
        (text.as_bytes().get(end) == Some(&b']')).then_some(header)
    }
}

fn decode_header(path: &str, text: &str, at: usize) -> Option<(ResultHeader, usize)> {
    let checked_key = |key: &str| {
        !key.is_empty()
            && key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_'))
    };
    if let Some((key, end)) = argument(text, at, "\\hdr") {
        return checked_key(key).then(|| {
            (
                ResultHeader::Registered {
                    key: key.into(),
                    site: site(path, text, at, end),
                },
                end,
            )
        });
    }
    for command in ["\\hdrunbacked", "\\hdrtitleonly"] {
        let Some((title, after)) = argument(text, at, command) else {
            continue;
        };
        if title.trim().is_empty()
            || title.contains(['\\', '$', '{', '}', '%', '#', '&', '^', '_', '~'])
        {
            return None;
        }
        if command == "\\hdrtitleonly" {
            return Some((
                ResultHeader::TitleOnly {
                    title: title.into(),
                    site: site(path, text, at, after),
                },
                after,
            ));
        }
        let (key, end) = braced(text, after)?;
        return checked_key(key).then(|| {
            (
                ResultHeader::Unbacked {
                    title: title.into(),
                    key: key.into(),
                    site: site(path, text, at, end),
                },
                end,
            )
        });
    }
    None
}

/// Decode the header and its effects before assigning body sites.
#[allow(clippy::too_many_lines)] // Header, grade, child, and byte boundaries have separate refusals.
pub(super) fn decode_result(
    path: &str,
    text: &str,
    start: usize,
    closed: usize,
    end: usize,
    kind: ResultKind,
    markers: &[(String, String)],
) -> Result<(BlockFields, Vec<BlockDraft>, Vec<TargetDraft>), DecodeFault> {
    let name = kind.name();
    let opening = format!("\\begin{{{name}}}");
    let closing = format!("\\end{{{name}}}");
    let header_at = start + opening.len();
    if !text[start..closed].starts_with(&opening)
        || !text[closed - closing.len()..closed].starts_with(&closing)
    {
        return Err(fault(start, closed, "unsupported result boundary"));
    }
    if text.as_bytes().get(header_at) != Some(&b'[') {
        return Err(fault(header_at, header_at, "unsupported result header"));
    }
    let key_at = header_at + 1;
    let Some((header, key_end)) = decode_header(path, text, key_at) else {
        return Err(fault(key_at, key_at + 1, "unsupported result header"));
    };
    if text.as_bytes().get(key_end) != Some(&b']') {
        return Err(fault(key_at, key_end, "unsupported result header"));
    }
    let mut cursor = key_end + 1;
    let mut parts = vec![part(path, text, start, cursor, ResultPartKind::Opening)];

    let grade = if is_command(text, cursor, "\\grade") {
        let grade_at = cursor;
        let Some((code, grade_end)) = argument(text, cursor, "\\grade") else {
            return Err(fault(
                cursor,
                cursor + "\\grade".len(),
                "unsupported result grade",
            ));
        };
        let Some(code) = ResultGradeCode::from_name(code) else {
            return Err(fault(grade_at, grade_end, "unsupported result grade"));
        };
        cursor = grade_end;
        parts.push(part(path, text, grade_at, cursor, ResultPartKind::Grade));
        Some(ResultGrade {
            code,
            site: site(path, text, grade_at, cursor),
        })
    } else {
        None
    };

    if is_command(text, cursor, "\\PaperGradeGap") {
        let gap_at = cursor;
        let Some((value, gap_end)) = argument(text, cursor, "\\PaperGradeGap") else {
            return Err(fault(
                cursor,
                cursor + "\\PaperGradeGap".len(),
                "unsupported result layout",
            ));
        };
        if grade.is_none() || value != "-2pt" {
            return Err(fault(gap_at, gap_end, "unsupported result layout"));
        }
        cursor = gap_end;
        parts.push(part(path, text, gap_at, cursor, ResultPartKind::GradeGap));
    }

    let (mut children, targets) = container_children(path, text, start, end, markers);
    if children.is_empty() {
        return Err(fault(cursor, closed, "unsupported result child"));
    }
    for child in &mut children {
        if child.kind == BlockKind::Granting {
            for inner in &mut child.children {
                if inner.kind == BlockKind::Display {
                    let draft = decode_equation_source(path, text, inner.site.start_byte)
                        .map_err(|(site, reason)| fault(site.start_byte, site.end_byte, &reason))?;
                    inner.fields = BlockFields::Equation { draft };
                    inner.status = BlockStatus::ResolutionNeeded;
                }
            }
        }
        decode_child(path, text, child)?;
        let at = child.site.start_byte;
        if at < cursor {
            return Err(fault(at, cursor, "overlapping result child"));
        }
        if at > cursor {
            if !ascii_space(&text[cursor..at]) {
                return Err(fault(cursor, at, "unaccounted result byte"));
            }
            parts.push(part(path, text, cursor, at, ResultPartKind::Trivia));
        }
        parts.push(part(
            path,
            text,
            at,
            child.site.end_byte,
            ResultPartKind::Child,
        ));
        cursor = child.site.end_byte;
    }
    let close_at = closed - closing.len();
    if cursor > close_at {
        return Err(fault(close_at, cursor, "overlapping result child"));
    }
    if cursor < close_at {
        if !ascii_space(&text[cursor..close_at]) {
            return Err(fault(cursor, close_at, "unaccounted result byte"));
        }
        parts.push(part(path, text, cursor, close_at, ResultPartKind::Trivia));
    }
    if !ascii_space(&text[closed..end]) {
        return Err(fault(closed, end, "unsupported result suffix"));
    }
    parts.push(part(path, text, close_at, end, ResultPartKind::Closing));
    let fields = BlockFields::Result {
        result_kind: kind,
        header,
        grade,
        parts,
    };
    validate_result_parts(&fields, &children, &site(path, text, start, end), text)
        .map_err(|reason| fault(start, end, reason))?;
    Ok((fields, children, targets))
}

pub(super) fn decode_box(
    path: &str,
    text: &str,
    start: usize,
    closed: usize,
    end: usize,
    name: &str,
    markers: &[(String, String)],
) -> Result<(BlockFields, Vec<BlockDraft>, Vec<TargetDraft>), DecodeFault> {
    let open = start + "\\begin{}".len() + name.len();
    let (fields, _, mut targets) = super::import::box_header(path, text, name, open)
        .ok_or_else(|| fault(start, closed, "unsupported box header"))?;
    let (mut children, body_targets) = container_children(path, text, start, end, markers);
    if children.is_empty() {
        return Err(fault(start, closed, "missing box body"));
    }
    for child in &mut children {
        if child.kind == BlockKind::Granting
            || (name == "epist" && child.kind == BlockKind::Display)
        {
            return Err(fault(
                child.site.start_byte,
                child.site.end_byte,
                "unsupported box child",
            ));
        }
        decode_child(path, text, child)?;
    }
    targets.extend(body_targets);
    Ok((fields, children, targets))
}

pub(super) fn decode_child(
    path: &str,
    text: &str,
    child: &mut BlockDraft,
) -> Result<(), DecodeFault> {
    if child.kind == BlockKind::Display
        && ["equation", "equation*", "align", "align*"]
            .iter()
            .any(|name| text[child.site.start_byte..].starts_with(&format!("\\begin{{{name}}}")))
    {
        let draft = decode_equation_source(path, text, child.site.start_byte)
            .map_err(|(site, reason)| fault(site.start_byte, site.end_byte, &reason))?;
        child.fields = BlockFields::Equation { draft };
        child.status = BlockStatus::ResolutionNeeded;
    }
    if let Some(inner) = child
        .children
        .iter()
        .find(|inner| !checked_result_child(inner, text))
    {
        return Err(fault(
            inner.site.start_byte,
            inner.site.end_byte,
            "unsupported granting child",
        ));
    }
    if !checked_result_child(child, text) {
        return Err(fault(
            child.site.start_byte,
            child.site.end_byte,
            "unsupported result child",
        ));
    }
    Ok(())
}

fn checked_result_child(child: &BlockDraft, text: &str) -> bool {
    match (&child.kind, &child.status, &child.fields) {
        (BlockKind::Paragraph, BlockStatus::Decoded, BlockFields::Paragraph { layout, .. }) => {
            layout.is_empty()
                || matches!(layout.as_slice(), [option] if matches!(
                    option.as_str(),
                    "lastline" | "stretch=2em" | "stretch=2em,wholewords" | "noindent"
                ))
        }
        (BlockKind::Display, BlockStatus::ResolutionNeeded, BlockFields::Equation { .. }) => true,
        (
            BlockKind::ExistingNativeInclusion,
            BlockStatus::Decoded,
            BlockFields::NativeInclusion { unit, role, marker },
        ) => {
            role == "paragraph"
                && marker == &format!("% generated: {unit}")
                && text
                    .get(child.site.start_byte..child.site.end_byte)
                    .and_then(|line| line.strip_suffix('\n'))
                    == Some(marker.as_str())
        }
        (BlockKind::Granting, BlockStatus::Unresolved, BlockFields::Granting { .. }) => {
            !child.children.is_empty()
                && child.children.iter().all(|inner| {
                    matches!(inner.kind, BlockKind::Paragraph | BlockKind::Display)
                        && checked_result_child(inner, text)
                })
        }
        _ => false,
    }
}

/// Check the draft's complete, ordered source partition and child references.
#[allow(clippy::too_many_lines)] // Each part kind has its own independent source check.
pub(super) fn validate_result_parts(
    fields: &BlockFields,
    children: &[BlockDraft],
    outer: &Site,
    text: &str,
) -> Result<(), &'static str> {
    let BlockFields::Result {
        result_kind,
        header,
        grade,
        parts,
    } = fields
    else {
        return Err("missing result fields");
    };
    if !matches!(
        parts.first(),
        Some(ResultPart {
            kind: ResultPartKind::Opening,
            ..
        })
    ) || !matches!(
        parts.last(),
        Some(ResultPart {
            kind: ResultPartKind::Closing,
            ..
        })
    ) {
        return Err("result boundary order");
    }
    let opener = format!("\\begin{{{}}}[", result_kind.name());
    let Some((actual, after)) = decode_header(&outer.path, text, outer.start_byte + opener.len())
    else {
        return Err("result header mismatch");
    };
    if !text
        .get(outer.start_byte..)
        .is_some_and(|source| source.starts_with(&opener))
        || actual != *header
        || text.as_bytes().get(after) != Some(&b']')
    {
        return Err("result header mismatch");
    }
    if parts[0].site.end_byte != after + 1 {
        return Err("unaccounted result byte");
    }
    let mut cursor = outer.start_byte;
    let mut child_index = 0;
    let mut grade_parts = 0;
    for (index, entry) in parts.iter().enumerate() {
        if entry.site.path != outer.path
            || entry.site.start_byte != cursor
            || entry.site.end_byte <= cursor
        {
            return Err("unaccounted result byte");
        }
        let source = text
            .get(entry.site.start_byte..entry.site.end_byte)
            .ok_or("result range")?;
        match entry.kind {
            ResultPartKind::Opening if index != 0 => {
                return Err("result boundary order");
            }
            ResultPartKind::Closing
                if index + 1 != parts.len()
                    || !source.starts_with(&format!("\\end{{{}}}", result_kind.name()))
                    || !ascii_space(
                        &source[format!("\\end{{{}}}", result_kind.name()).len()..],
                    ) =>
            {
                return Err("result boundary order");
            }
            ResultPartKind::Trivia if !ascii_space(source) => {
                return Err("unaccounted result byte");
            }
            ResultPartKind::Grade => {
                let Some(value) = grade else {
                    return Err("result grade mismatch");
                };
                if entry.site != value.site || source != format!("\\grade{{{}}}", value.code.name())
                {
                    return Err("result grade mismatch");
                }
                grade_parts += 1;
            }
            ResultPartKind::GradeGap if grade_parts != 1 || source != "\\PaperGradeGap{-2pt}" => {
                return Err("result grade-gap mismatch");
            }
            _ => {}
        }
        if entry.kind == ResultPartKind::Child {
            let Some(child) = children.get(child_index) else {
                return Err("missing result child");
            };
            if entry.site != child.site || child.local_index != child_index {
                return Err("reordered result child");
            }
            if !checked_result_child(child, text) {
                return Err("unsupported result child");
            }
            child_index += 1;
        }
        cursor = entry.site.end_byte;
    }
    if cursor != outer.end_byte {
        return Err("unaccounted result byte");
    }
    if child_index != children.len() {
        return Err("missing result child");
    }
    if grade_parts != usize::from(grade.is_some()) {
        return Err("result grade mismatch");
    }
    Ok(())
}

/// The first native tabular subset keeps the source's physical column order.
/// Inline commands, math and formatting operators need independent admission.
pub(crate) fn table_grid(
    columns: &str,
    rows: &[Vec<String>],
) -> Option<crate::StructuredTable<String>> {
    if rows.len() < 2 || !columns.bytes().all(|c| matches!(c, b'l' | b'r' | b'c')) {
        return None;
    }
    let columns = columns
        .chars()
        .map(|column| crate::TableColumn::parse(&column.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let mut body = Vec::new();
    for row in rows {
        let mut cells = Vec::new();
        for (column, text) in row.iter().enumerate() {
            if text.contains("--")
                || text.trim() != text
                || text.is_empty()
                || text.contains("  ")
                || !text
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b" ,.:!?".contains(&b))
            {
                return None;
            }
            cells.push(crate::TableCell {
                alignment: None,
                column,
                column_span: 1,
                row_span: 1,
                content: text.clone(),
            });
        }
        body.push(cells);
    }
    crate::StructuredTable::new(
        columns,
        crate::TableRows {
            header: Vec::new(),
            body,
            footer: Vec::new(),
        },
    )
    .ok()
}

#[test]
fn grid_targets_import_refuses_unsafe_or_unbalanced_rows() {
    let source = vec![vec!["left".to_string(), "right".to_string()]; 2];
    assert!(table_grid("lr", &source).is_some());
    assert!(table_grid("l", &source).is_none());
    for cell in [
        "a--b",
        "a---b",
        "",
        "a|b",
        "$x$",
        "a & b",
        r"\end{tabular}",
        "a\nb",
    ] {
        let mut rows = source.clone();
        rows[1][1] = cell.to_string();
        assert!(table_grid("lr", &rows).is_none());
    }
}
