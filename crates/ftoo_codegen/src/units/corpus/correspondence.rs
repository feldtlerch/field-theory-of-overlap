//! Located source projection for one bounded corpus-slot comparison.

use crate::{documents::input, units::toml};
use ftoo_manifest::corpus::{
    AccountOwner, BlockKind, BlockStatus, EquationDraft, EquationNodeDraft, LocatedPiece,
    SlotBlock, SlotRun, SourceDraft, check_transfer, check_transfer_with_headings, import_source,
    import_source_with_headings, located_inline,
};
use ftoo_manifest::{ShapeKind, SourceAnchor};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, ops::Range, path::Path, process::Command};

#[cfg(test)]
const SOURCE: &str = "documents/paper/explainer/explainer.tex";
#[cfg(test)]
const SLOT: &str = "units/corpus/explainer-plain.toml";
#[cfg(test)]
const INTRO: &str = "units/statements/plain-intro.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assignment {
    schema: u32,
    form: String,
    parent: String,
    candidate: String,
    source: String,
    #[serde(rename = "source-blob")]
    source_blob: String,
    first: usize,
    last: usize,
    unit: String,
    blocks: Vec<SelectedBlock>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SelectedBlock {
    kind: String,
    first: usize,
    last: usize,
}

fn digest(bytes: &[u8]) -> String {
    crate::hex(&Sha256::digest(bytes))
}

pub(crate) fn paragraph_slot_id(
    document: &str,
    source: &str,
    source_blob: &str,
    start: usize,
    end: usize,
) -> String {
    let mut tuple = Vec::new();
    let start_bytes = (start as u64).to_be_bytes();
    let end_bytes = (end as u64).to_be_bytes();
    let parts: [&[u8]; 5] = [
        document.as_bytes(),
        source.as_bytes(),
        source_blob.as_bytes(),
        &start_bytes,
        &end_bytes,
    ];
    for part in parts {
        tuple.extend_from_slice(&(part.len() as u64).to_be_bytes());
        tuple.extend_from_slice(part);
    }
    format!("sec:corpus:{}", digest(&tuple))
}

fn check_paragraph_slot_identity(
    actual: &str,
    document: &str,
    source: &str,
    source_blob: &str,
    start: usize,
    end: usize,
) -> Result<(), String> {
    let expected = paragraph_slot_id(document, source, source_blob, start, end);
    if actual != expected {
        return Err("paragraph slot id differs from its captured source interval".into());
    }
    Ok(())
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "git {} refused: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout)
        .map(|value| value.trim_end().to_owned())
        .map_err(|error| error.to_string())
}

fn captured(root: &Path, revision: &str, path: &str) -> Result<(Vec<u8>, String), String> {
    let blob = git(root, &["rev-parse", &format!("{revision}:{path}")])?;
    let bytes = fs::read(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
    if blob_bytes(root, &blob)? != bytes {
        return Err(format!("{path}: captured input differs from {revision}"));
    }
    Ok((bytes, blob))
}

fn blob_bytes(root: &Path, blob: &str) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["cat-file", "blob", blob])
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!("git cat-file blob {blob} refused"));
    }
    Ok(output.stdout)
}

fn line_start(bytes: &[u8], line: usize) -> Result<usize, String> {
    if line == 0 {
        return Err("source line must be positive".into());
    }
    let mut at = 0;
    for _ in 1..line {
        let Some(offset) = bytes[at..].iter().position(|byte| *byte == b'\n') else {
            return Err(format!("source has no line {line}"));
        };
        at += offset + 1;
    }
    Ok(at)
}

fn selection(request: &Assignment, bytes: &[u8], before: bool) -> Result<(usize, usize), String> {
    let result_form = request.blocks.len() == 1
        && matches!(
            request.blocks[0].kind.as_str(),
            "theorem-container" | "statement-box" | "epistemology-box" | "list"
        )
        && request.blocks[0].first == request.first
        && request.blocks[0].last == request.last;
    if request.schema != 4
        || request.form != "coarse-slot"
        || request.first == 0
        || request.first > request.last
        || request.blocks.is_empty()
        || (!result_form && !matches!(request.blocks[0].kind.as_str(), "heading" | "paragraph"))
        || request.blocks[0].first != request.first
        || request
            .blocks
            .last()
            .is_none_or(|block| block.last != request.last)
        || (!result_form && !request.blocks.iter().any(|block| block.kind == "paragraph"))
        || request.blocks.iter().enumerate().any(|(index, block)| {
            block.first == 0
                || block.first > block.last
                || (index > 0
                    && (request.blocks[index - 1].last.checked_add(1) != Some(block.first)
                        || !matches!(
                            block.kind.as_str(),
                            "paragraph" | "existing-native-inclusion"
                        )))
        })
    {
        return Err("unsupported corpus-slot assignment".into());
    }
    let first = line_start(bytes, request.first)?;
    let end = if before {
        line_start(
            bytes,
            request.last.checked_add(1).ok_or("source line overflows")?,
        )
        .unwrap_or(bytes.len())
    } else {
        let after = line_start(
            bytes,
            request
                .first
                .checked_add(1)
                .ok_or("source line overflows")?,
        )
        .unwrap_or(bytes.len());
        let marker = format!("% generated: {}\n", request.unit);
        if bytes.get(first..after) != Some(marker.as_bytes()) {
            return Err("candidate marker differs from the selected slot".into());
        }
        if bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| *line == marker.trim_end().as_bytes())
            .count()
            != 1
        {
            return Err("candidate slot marker is not unique".into());
        }
        after
    };
    if end - first > 65_536 {
        return Err("selected source exceeds correspondence byte bound".into());
    }
    Ok((first, end))
}

fn span(anchor: &SourceAnchor) -> Result<(usize, usize), String> {
    match anchor {
        SourceAnchor::Bytes(start, end) => Ok((*start, *end)),
        _ => Err("native field has no byte span".into()),
    }
}

fn field<'a>(node: &'a toml::Node, name: &str) -> Result<&'a toml::Node, String> {
    node.fields
        .iter()
        .find(|(key, _, _)| key == name)
        .map(|(_, _, value)| value)
        .ok_or_else(|| format!("missing native field {name}"))
}

fn plain_field(node: &toml::Node, source: &str) -> Result<(usize, usize, String), String> {
    let value = toml::string(node).map_err(|error| error.to_string())?.value;
    let (start, end) = span(&node.site.anchor)?;
    let raw = source
        .get(start..end)
        .ok_or("native string range is invalid")?;
    if !raw.starts_with('"')
        || !raw.ends_with('"')
        || raw[1..raw.len() - 1].contains('\\')
        || raw[1..raw.len() - 1] != value
    {
        return Err("escaped or unsupported native string".into());
    }
    Ok((start + 1, end - 1, value))
}

fn origin(
    path: &str,
    blob: &str,
    bytes: &[u8],
    start: usize,
    end: usize,
    field: Option<&str>,
) -> Value {
    json!({"path":path,"blob":blob,"sha256":digest(bytes),"range":[start,end],"field":field})
}

fn control(kind: &str, start: usize, end: usize) -> Value {
    json!({"kind":kind,"range":[start,end]})
}

fn check_token_spelling(tokens: &[Value], source: &str) -> Result<(), String> {
    for token in tokens {
        let range = token["source_range"]
            .as_array()
            .ok_or("token range is absent")?;
        if range.len() != 2 {
            return Err("token range has wrong arity".into());
        }
        let start = usize::try_from(range[0].as_u64().ok_or("token start is invalid")?)
            .map_err(|error| error.to_string())?;
        let end = usize::try_from(range[1].as_u64().ok_or("token end is invalid")?)
            .map_err(|error| error.to_string())?;
        if source.get(start..end) != token["source_spelling"].as_str() {
            return Err("located token range does not reproduce its source spelling".into());
        }
    }
    Ok(())
}

pub(super) fn tokenize(
    pieces: &[LocatedPiece],
    source: &str,
) -> Result<(Vec<Value>, Vec<Value>), String> {
    let mut characters = Vec::new();
    let mut controls = Vec::new();
    let mut math_ordinal = 0;
    for piece in pieces {
        if let Some(kind) = piece.control {
            if kind == "unsupported-style" {
                return Err("unsupported inline style in correspondence".into());
            }
            if kind == "math" {
                let interior = source
                    .get(piece.start + 1..piece.end.saturating_sub(1))
                    .ok_or("math locator is outside its source")?;
                if source.get(piece.start..piece.start + 1) != Some("$")
                    || source.get(piece.end - 1..piece.end) != Some("$")
                    || interior.trim().is_empty()
                {
                    return Err("math locator differs from its source delimiter".into());
                }
                controls.push(json!({"kind":"math","range":[piece.start,piece.end],
                    "source":interior,"occurrence":math_ordinal}));
                math_ordinal += 1;
            } else {
                controls.push(control(kind, piece.start, piece.end));
            }
        }
        for ch in piece.semantic.chars() {
            characters.push((ch, piece.start, piece.end));
        }
    }
    let mut tokens = Vec::new();
    let mut index = 0;
    let mut separator: Option<(usize, usize)> = None;
    let mut previous_end = pieces.first().map_or(0, |piece| piece.start);
    while index < characters.len() {
        let (ch, start, end) = characters[index];
        if ch.is_ascii_whitespace() {
            separator = Some(separator.map_or((start, end), |(begin, _)| (begin, end)));
            index += 1;
            continue;
        }
        let begin = index;
        let kind = if ch.is_ascii_alphabetic() {
            index += 1;
            while index < characters.len()
                && (characters[index - 1].2 == characters[index].1
                    || (characters[index - 1].1 == characters[index].1
                        && characters[index - 1].2 == characters[index].2))
                && (characters[index].0.is_ascii_alphabetic()
                    || matches!(characters[index].0, '\'' | '’')
                        && characters
                            .get(index + 1)
                            .is_some_and(|next| next.0.is_ascii_alphabetic()))
            {
                index += 1;
            }
            "word"
        } else if ch.is_ascii_digit() {
            index += 1;
            while index < characters.len() && characters[index].0.is_ascii_digit() {
                index += 1;
            }
            "number"
        } else if ".,;:!?()/–—-“. ”‘’".contains(ch) {
            index += 1;
            "mark"
        } else {
            return Err(format!(
                "unsupported located character U+{:04X}",
                u32::from(ch)
            ));
        };
        let last = characters[index - 1].2;
        let spelling = source
            .get(start..last)
            .ok_or("located token is outside its source")?;
        let semantic: String = characters[begin..index]
            .iter()
            .map(|(value, _, _)| *value)
            .collect::<String>()
            .replace('\'', "’");
        tokens.push(json!({
            "kind":kind,"source_range":[start,last],"source_spelling":spelling,
            "semantic":semantic,"extracted":semantic,
            "separator_before":separator.is_some(),
            "separator_range":separator.map(|_| [previous_end,start]),"tag":null
        }));
        previous_end = last;
        separator = None;
    }
    if tokens.is_empty() && math_ordinal == 0 {
        return Err("selected child has no located tokens".into());
    }
    if tokens.len() > 16_384 {
        return Err("selected child exceeds correspondence token bound".into());
    }
    check_token_spelling(&tokens, source)?;
    Ok((tokens, controls))
}

fn plain_pieces(text: &str, base: usize) -> Vec<LocatedPiece> {
    text.char_indices()
        .map(|(at, ch)| LocatedPiece {
            start: base + at,
            end: base + at + ch.len_utf8(),
            semantic: ch.to_string(),
            control: None,
        })
        .collect()
}

fn native_pieces(
    text: &str,
    base: usize,
    virtues: &[(Range<usize>, &str)],
) -> Result<Vec<LocatedPiece>, String> {
    let mut pieces = Vec::new();
    let mut at = 0;
    let mut remaining = virtues.iter().peekable();
    while at < text.len() {
        if let Some((range, word)) = remaining.peek() {
            if range.start < at || range.end > text.len() {
                return Err("native virtue site differs from checked text".into());
            }
            if range.start == at {
                if text.get(range.clone()) != Some(format!("@virtue{{{word}}}").as_str()) {
                    return Err("native virtue site differs from checked text".into());
                }
                pieces.push(LocatedPiece {
                    start: base + range.start,
                    end: base + range.end,
                    semantic: (*word).to_owned(),
                    control: None,
                });
                at = range.end;
                remaining.next();
                continue;
            }
        }
        let ch = text[at..].chars().next().ok_or("native text ends early")?;
        pieces.push(LocatedPiece {
            start: base + at,
            end: base + at + ch.len_utf8(),
            semantic: ch.to_string(),
            control: None,
        });
        at += ch.len_utf8();
    }
    if remaining.next().is_some() {
        return Err("native virtue site differs from checked text".into());
    }
    Ok(pieces)
}

fn native_child(
    root: &Path,
    revision: &str,
    unit: &str,
    document: &str,
    language: &str,
    index: usize,
    before: bool,
) -> Result<Value, String> {
    let checked = crate::load_unit_files(root).map_err(|error| error.to_string())?;
    let owner = checked
        .units()
        .iter()
        .find(|entry| entry.label().as_str() == unit && entry.document() == document)
        .ok_or_else(|| format!("native child {unit} has no checked owner"))?;
    let checked_text = owner
        .texts()
        .get(language)
        .ok_or_else(|| format!("native child {unit} has no {language} text"))?;
    if !owner.math().is_empty() {
        return Err(format!(
            "native child {unit} is outside the plain paragraph profile"
        ));
    }
    let path = checked_text.site().file.as_str();
    let (bytes, blob) = captured(root, revision, path)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let tree = toml::parse(path, text).map_err(|error| error.to_string())?;
    toml::numeric(&tree, text).map_err(|error| error.to_string())?;
    let root_fields = toml::fixed(&tree, &["schema", "unit"]).map_err(|error| error.to_string())?;
    if toml::raw(root_fields[0], text) != "1" {
        return Err("native child schema changed".into());
    }
    let unit_fields = toml::fixed(root_fields[1], &["id", "document", "math", "texts"])
        .map_err(|error| error.to_string())?;
    let id = toml::string(unit_fields[0])
        .map_err(|error| error.to_string())?
        .value;
    if id != unit {
        return Err("native child identity changed".into());
    }
    let document = toml::string(unit_fields[1])
        .map_err(|error| error.to_string())?
        .value;
    if document != owner.document() {
        return Err("native child document changed".into());
    }
    if !toml::typed(unit_fields[2], ShapeKind::Table)
        .map_err(|error| error.to_string())?
        .fields
        .is_empty()
    {
        return Err("native child mathematics changed".into());
    }
    let native_text = field(unit_fields[3], language)?;
    let (start, end, value) = plain_field(native_text, text)?;
    if value != checked_text.text() {
        return Err("native child decoded text changed".into());
    }
    let base = if before { start } else { 0 };
    let virtues = checked_text
        .virtue_occurrences()
        .iter()
        .map(|occurrence| {
            Ok((
                occurrence
                    .site()
                    .decoded
                    .clone()
                    .ok_or("native virtue has no decoded site")?,
                occurrence.word(),
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let (tokens, controls) = tokenize(
        &native_pieces(&value, base, &virtues)?,
        if before { text } else { &value },
    )?;
    Ok(json!({"kind":"existing-native-inclusion","index":index,
        "origin":origin(path,&blob,&bytes,start,end,Some(format!("unit.texts.{language}").as_str())),
        "tokens":tokens,"controls":controls}))
}

fn source_accounting(source: &SourceDraft, start: usize, end: usize) -> Result<Vec<Value>, String> {
    let mut accounting = Vec::new();
    let mut cursor = start;
    for piece in source
        .accounting
        .iter()
        .filter(|piece| piece.start_byte >= start && piece.start_byte < end)
    {
        if piece.start_byte != cursor || piece.end_byte > end {
            return Err("selected source accounting has a gap or overlap".into());
        }
        let kind = match piece.owner {
            AccountOwner::Content(_) | AccountOwner::ExistingNative(_) => "block",
            AccountOwner::Event(index) => {
                if source.events[index].kind == "lexical-trivia" {
                    "separator"
                } else {
                    "event"
                }
            }
            AccountOwner::Refusal(_) => {
                return Err("selected source has a refused byte range".into());
            }
        };
        accounting.push(json!({"kind":kind,"range":[piece.start_byte,piece.end_byte]}));
        cursor = piece.end_byte;
    }
    if cursor != end {
        return Err("selected source accounting ends early".into());
    }
    Ok(accounting)
}

struct BeforeHeading {
    pieces: Vec<LocatedPiece>,
    controls: Vec<Value>,
    label_controls: Vec<Value>,
}

fn before_heading(
    source: &SourceDraft,
    request: &Assignment,
    text: &str,
    start: usize,
    end: usize,
) -> Result<BeforeHeading, String> {
    let prefix = "\\section{";
    if !text[start..end].starts_with(prefix) {
        return Err("heading syntax changed".into());
    }
    let title_start = start + prefix.len();
    let close = text[title_start..end]
        .find('}')
        .ok_or("heading close is missing")?
        + title_start;
    let pieces = located_inline(&request.source, text, title_start, close)?;
    let controls = vec![
        control("section-open", start, title_start),
        control("section-close", close, close + 1),
    ];
    let targets: Vec<_> = source
        .metadata_targets
        .iter()
        .filter(|target| target.site.start_byte >= start && target.site.end_byte <= end)
        .collect();
    let [target] = targets.as_slice() else {
        return Err("heading has no unique checked label".into());
    };
    let label_start = target.site.start_byte;
    let label = format!("\\label{{{}}}", request.unit);
    if target.exact_key != request.unit
        || target.selector != request.unit
        || target.source_command != "\\label"
        || text.get(label_start..target.site.end_byte) != Some(label.as_str())
    {
        return Err("heading label changed".into());
    }
    let label_controls = vec![
        control("label-open", label_start, label_start + 7),
        control(
            "label-value",
            label_start + 7,
            label_start + 7 + request.unit.len(),
        ),
        control(
            "label-close",
            label_start + 7 + request.unit.len(),
            target.site.end_byte,
        ),
    ];
    Ok(BeforeHeading {
        pieces,
        controls,
        label_controls,
    })
}

// Every nested locator retains the outer physical owner and an ordinal path.
fn equation_controls(draft: &EquationDraft, owner: &str) -> Vec<Value> {
    fn node_controls(node: &EquationNodeDraft, owner: &str, path: &str, out: &mut Vec<Value>) {
        match node {
            EquationNodeDraft::Math { site, .. } | EquationNodeDraft::RawMath { site, .. } => {
                out.push(json!({"kind":"math","source_owner":owner,"path":path,
                    "source_range":[site.start_byte,site.end_byte]}));
            }
            EquationNodeDraft::Punctuation { mark, site } => {
                out.push(
                    json!({"kind":"punctuation","mark":mark.to_string(),"source_owner":owner,
                    "path":path,"source_range":[site.start_byte,site.end_byte]}),
                );
            }
            EquationNodeDraft::Spacing { site, .. } => {
                out.push(json!({"kind":"spacing","source_owner":owner,"path":path,
                    "source_range":[site.start_byte,site.end_byte]}));
            }
            EquationNodeDraft::Sequence { children, .. } => {
                for (index, child) in children.iter().enumerate() {
                    node_controls(child, owner, &format!("{path}.children[{index}]"), out);
                }
            }
            EquationNodeDraft::Grid { rows, .. } => {
                for (row_index, row) in rows.iter().enumerate() {
                    for (cell_index, cell) in row.cells.iter().enumerate() {
                        node_controls(
                            cell,
                            owner,
                            &format!("{path}.rows[{row_index}].cells[{cell_index}]"),
                            out,
                        );
                    }
                }
            }
            EquationNodeDraft::Boxed { child, .. } => {
                node_controls(child, owner, &format!("{path}.child"), out);
            }
            EquationNodeDraft::EmptyAlignmentCell { .. } | EquationNodeDraft::Outer { .. } => {}
        }
    }
    let mut controls = Vec::new();
    for (row_index, row) in draft.rows.iter().enumerate() {
        for (cell_index, cell) in row.cells.iter().enumerate() {
            node_controls(
                cell,
                owner,
                &format!("rows[{row_index}].cells[{cell_index}]"),
                &mut controls,
            );
        }
    }
    controls
}

#[allow(clippy::too_many_lines)] // The selected source block keeps one projection path.
fn before_blocks(
    root: &Path,
    revision: &str,
    bytes: &[u8],
    blob: &str,
    request: &Assignment,
) -> Result<(Vec<Value>, Vec<Value>), String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    captured(root, revision, "generated/documents/inclusions.tsv")?;
    let inclusions = input::import_inclusions(root).map_err(|error| error.to_string())?;
    let markers = inclusions
        .iter()
        .filter(|row| row.source == request.source)
        .map(|row| (row.unit.clone(), row.role.clone()))
        .collect::<Vec<_>>();
    let source = import_source(&request.source, bytes, digest(bytes), &markers)
        .map_err(|error| error.to_string())?;
    let (selected_start, selected_end) = selection(request, bytes, true)?;
    let selected: Vec<_> = source
        .blocks
        .iter()
        .filter(|block| {
            block.site.start_byte >= selected_start && block.site.start_byte < selected_end
        })
        .collect();
    if selected.len() != request.blocks.len() {
        return Err("imported block count differs from assignment".into());
    }
    let mut blocks = Vec::new();
    for (index, (selected, draft)) in request.blocks.iter().zip(selected).enumerate() {
        if !(draft.status == BlockStatus::Decoded
            || draft.status == BlockStatus::ResolutionNeeded
                && matches!(
                    draft.fields,
                    ftoo_manifest::corpus::BlockFields::Equation { .. }
                ))
            || draft.site.start_line != selected.first
            || draft.site.end_line > selected.last
            || selected.kind
                != serde_json::to_value(&draft.kind)
                    .map_err(|error| error.to_string())?
                    .as_str()
                    .ok_or("imported block kind is not a string")?
        {
            return Err(format!(
                "source block {index} differs from its selected lines or kind"
            ));
        }
        if let BlockKind::ExistingNativeInclusion = draft.kind {
            let ftoo_manifest::corpus::BlockFields::NativeInclusion { unit, role, .. } =
                &draft.fields
            else {
                return Err(format!("source child {index} has no native marker"));
            };
            if role != "paragraph" {
                return Err(format!("source child {index} is not a paragraph use"));
            }
            blocks.push(native_child(
                root,
                revision,
                unit,
                if request.source.contains("/explainer/") {
                    "explainer-pilot"
                } else {
                    "paper-pilot"
                },
                "en",
                index,
                true,
            )?);
            continue;
        }
        if let ftoo_manifest::corpus::BlockFields::Equation { draft: equation } = &draft.fields {
            blocks.push(json!({"kind":selected.kind,"index":index,
                "origin":origin(&request.source,blob,bytes,draft.site.start_byte,draft.site.end_byte,None),
                "tokens":[],"controls":equation_controls(equation,&request.source)}));
            continue;
        }
        let start = match &draft.fields {
            ftoo_manifest::corpus::BlockFields::Paragraph { layout, .. } if !layout.is_empty() => {
                ftoo_manifest::corpus::prose_start(text, draft.site.start_byte, draft.site.end_byte)
            }
            _ => draft.site.start_byte,
        };
        let heading = index == 0 && selected.kind == "heading";
        let end = if heading {
            line_start(
                bytes,
                selected
                    .last
                    .checked_add(1)
                    .ok_or("source line overflows")?,
            )
            .unwrap_or(bytes.len())
        } else {
            draft.site.end_byte
        };
        let BeforeHeading {
            pieces,
            mut controls,
            label_controls,
        } = if heading {
            before_heading(&source, request, text, start, end)?
        } else {
            BeforeHeading {
                pieces: located_inline(&request.source, text, start, end)?,
                controls: Vec::new(),
                label_controls: Vec::new(),
            }
        };
        let (tokens, inline_controls) = tokenize(&pieces, text)?;
        controls.extend(inline_controls);
        controls.extend(label_controls);
        blocks.push(json!({"kind":selected.kind,"index":index,
            "origin":origin(&request.source,blob,bytes,start,end,None),
            "tokens":tokens,"controls":controls}));
    }
    Ok((
        blocks,
        source_accounting(&source, selected_start, selected_end)?,
    ))
}

fn native_text(node: &toml::Node, text: &str, buffer: &mut String) -> Result<(), String> {
    let kind = toml::string(field(node, "kind")?)
        .map_err(|error| error.to_string())?
        .value;
    match kind.as_str() {
        "paragraph-layout" => {}
        "text" => buffer.push_str(&plain_field(field(node, "decoded")?, text)?.2),
        "space" => {
            let value = toml::string(field(node, "space")?)
                .map_err(|error| error.to_string())?
                .value;
            if !matches!(
                value.as_str(),
                "control-space" | "en-space" | "quad" | "qquad"
            ) {
                return Err("unsupported native spacing".into());
            }
            buffer.push(' ');
        }
        "style" => {
            let children = field(node, "children")?;
            for child in &children.elements {
                native_text(child, text, buffer)?;
            }
        }
        "reference" => {
            field(node, "command")?;
            field(node, "key")?;
        }
        "gloss" | "quoted" => {
            let names: &[&str] = if kind == "gloss" {
                &["term", "explanation"]
            } else {
                &["children"]
            };
            for name in names {
                for child in &field(node, name)?.elements {
                    native_text(child, text, buffer)?;
                }
            }
        }
        "grade-word" | "register-name" | "virtue" => {
            buffer.push_str(&plain_field(field(node, "word")?, text)?.2);
        }
        "visible-handle" | "companion-reference" => {
            field(node, "key")?;
        }
        "bibliography-citation" => {
            field(node, "keys")?;
        }
        "math" => {
            plain_field(field(node, "source")?, text)?;
        }
        _ => return Err("unsupported native run".into()),
    }
    Ok(())
}

fn append_native_runs(runs: &[SlotRun], out: &mut String) {
    for run in runs {
        match run {
            SlotRun::Text(text) | SlotRun::Mention(text) => out.push_str(text),
            SlotRun::ControlSpace | SlotRun::EnSpace | SlotRun::Quad | SlotRun::QQuad => {
                out.push(' ');
            }
            SlotRun::PaperTag { key, .. } => out.push_str(key),
            SlotRun::Gloss { term, explanation } => {
                append_native_runs(term, out);
                append_native_runs(explanation, out);
            }
            SlotRun::Quoted { children } | SlotRun::Style { children, .. } => {
                append_native_runs(children, out);
            }
            SlotRun::GradeWord { word }
            | SlotRun::RegisterName { word }
            | SlotRun::Virtue { word, .. } => out.push_str(word),
            SlotRun::ParagraphLayout(_)
            | SlotRun::VisibleHandle { .. }
            | SlotRun::CompanionReference { .. }
            | SlotRun::BibliographyCitation { .. }
            | SlotRun::Math { .. }
            | SlotRun::InvisibleHandle { .. }
            | SlotRun::Reference { .. } => {}
        }
    }
}

pub(super) fn native_math_controls(
    runs: &[SlotRun],
    nodes: &[toml::Node],
    text: &str,
) -> Result<Vec<Value>, String> {
    if runs.len() != nodes.len() {
        return Err("native math locator count differs from checked runs".into());
    }
    let mut controls = Vec::new();
    for (index, (run, node)) in runs.iter().zip(nodes).enumerate() {
        let kind = toml::string(field(node, "kind")?)
            .map_err(|error| error.to_string())?
            .value;
        let arguments: &[(&str, &[SlotRun])] = match run {
            SlotRun::Gloss { term, explanation } => &[("term", term), ("explanation", explanation)],
            SlotRun::Quoted { children } => &[("children", children)],
            _ => &[],
        };
        for (argument, children) in arguments {
            for mut event in native_math_controls(children, &field(node, argument)?.elements, text)?
            {
                let child = event["run"].take();
                event["run"] = json!([index, argument, child]);
                event["occurrence"] = json!(controls.len());
                controls.push(event);
            }
        }
        if let SlotRun::Math { source } = run {
            if kind != "math" {
                return Err("native math locator is missing or reordered".into());
            }
            let (start, end, value) = plain_field(field(node, "source")?, text)?;
            if &value != source {
                return Err("native math locator source differs".into());
            }
            controls.push(json!({"kind":"math","range":[start,end],
                "source":source,"occurrence":controls.len(),"run":index}));
        } else if kind == "math" {
            return Err("native math locator is extra or reordered".into());
        }
    }
    Ok(controls)
}

fn after_blocks(
    root: &Path,
    revision: &str,
    request: &Assignment,
    parent_bytes: &[u8],
) -> Result<Vec<Value>, String> {
    captured(root, revision, "generated/documents/inclusions.tsv")?;
    let inclusions = input::import_inclusions(root).map_err(|error| error.to_string())?;
    let selected: Vec<_> = inclusions
        .iter()
        .filter(|row| {
            row.source == request.source && row.unit == request.unit && row.role == "corpus-slot"
        })
        .collect();
    if selected.len() != 1 || selected[0].line != request.first {
        return Err("candidate slot has no unique declared physical occurrence".into());
    }
    let units = crate::load_unit_files(root).map_err(|error| error.to_string())?;
    let (slots, _) =
        crate::documents::corpus::load(root, &units).map_err(|error| error.to_string())?;
    let checked = slots
        .get(&request.unit)
        .ok_or("candidate slot has no checked native owner")?;
    let document = if request.source.contains("/explainer/") {
        "explainer-pilot"
    } else {
        "paper-pilot"
    };
    if checked.document() != document || checked.language() != "en" {
        return Err("candidate slot document or language differs".into());
    }
    if !matches!(checked.blocks().first(), Some(SlotBlock::Heading { .. })) {
        let (start, end) = selection(request, parent_bytes, true)?;
        check_paragraph_slot_identity(
            checked.id(),
            if document == "paper-pilot" {
                "paper"
            } else {
                "explainer"
            },
            &request.source,
            &request.source_blob,
            start,
            end,
        )?;
    }
    let heading_units = super::heading_unit_ids(&slots, document);
    let mut child_markers = checked
        .native_uses()
        .into_iter()
        .filter(|(_, role, _)| *role != "refrain")
        .map(|(unit, role, _)| (unit.to_owned(), role.to_owned()))
        .collect::<Vec<_>>();
    child_markers.extend(
        inclusions
            .iter()
            .filter(|row| row.source == request.source && heading_units.contains(&row.unit))
            .map(|row| (row.unit.clone(), row.role.clone())),
    );
    child_markers.sort();
    child_markers.dedup();
    let inherited = import_source_with_headings(
        &request.source,
        parent_bytes,
        digest(parent_bytes),
        &child_markers,
        &heading_units,
    )
    .map_err(|error| error.to_string())?;
    check_transfer_with_headings(
        checked,
        &inherited,
        &request.source,
        parent_bytes,
        request.first,
        request.last,
        &heading_units,
    )
    .map_err(|error| format!("parent interval transfer refuses: {error}"))?;
    if checked.blocks().len() != request.blocks.len() {
        return Err("native slot identity or order changed".into());
    }
    after_block_values(root, revision, request, checked)
}

fn after_block_values(
    root: &Path,
    revision: &str,
    request: &Assignment,
    checked: &ftoo_manifest::corpus::CheckedSlot,
) -> Result<Vec<Value>, String> {
    let slot_path = checked.source();
    let (bytes, blob) = captured(root, revision, slot_path)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let tree = toml::parse(slot_path, text).map_err(|error| error.to_string())?;
    let nodes = &field(field(&tree, "unit")?, "blocks")?.elements;
    let mut blocks = Vec::new();
    for (index, (block, node)) in checked.blocks().iter().zip(nodes).enumerate() {
        if let SlotBlock::Equation { draft } = block {
            let (start, end) = span(&node.site.anchor)?;
            blocks.push(json!({"kind":request.blocks[index].kind,"index":index,
                "origin":origin(slot_path,&blob,&bytes,start,end,Some(format!("unit.blocks[{index}]").as_str())),
                "tokens":[],"controls":equation_controls(draft,&request.source)}));
            continue;
        }
        if let SlotBlock::Use { unit, role } = block {
            if role != "paragraph" {
                return Err(format!("native child {index} has a nonparagraph role"));
            }
            blocks.push(native_child(
                root,
                revision,
                unit,
                checked.document(),
                checked.language(),
                index,
                false,
            )?);
            continue;
        }
        let (runs, field_name) = match block {
            SlotBlock::Heading { title, .. } if index == 0 => (title, "title"),
            SlotBlock::Paragraph { runs } => (runs, "runs"),
            _ => return Err(format!("native block {index} changed kind")),
        };
        let run_node = field(node, field_name)?;
        let mut value = String::new();
        for child in &run_node.elements {
            native_text(child, text, &mut value)?;
        }
        let mut semantic = String::new();
        append_native_runs(runs, &mut semantic);
        if value != semantic {
            return Err(format!(
                "native block {index} locator differs from its parsed runs"
            ));
        }
        let (start, end) = span(&run_node.site.anchor)?;
        let math = native_math_controls(runs, &run_node.elements, text)?;
        let (tokens, mut controls) = if value.is_empty() && !math.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            tokenize(&plain_pieces(&value, 0), &value)?
        };
        controls.extend(math);
        blocks.push(json!({"kind":request.blocks[index].kind,"index":index,
            "origin":origin(slot_path,&blob,&bytes,start,end,Some(format!("unit.blocks[{index}].{field_name}").as_str())),
            "tokens":tokens,"controls":controls}));
    }
    Ok(blocks)
}

#[allow(clippy::too_many_lines)] // Each captured side has a distinct source owner.
fn result_blocks(
    root: &Path,
    revision: &str,
    request: &Assignment,
    parent_bytes: &[u8],
    parent_blob: &str,
    before: bool,
) -> Result<(Vec<Value>, Vec<Value>, Value), String> {
    use ftoo_manifest::corpus::{BlockFields, ResultHeader, ResultPartKind};
    let text = std::str::from_utf8(parent_bytes).map_err(|error| error.to_string())?;
    let inclusions = input::import_inclusions(root).map_err(|error| error.to_string())?;
    let markers = inclusions
        .iter()
        .filter(|row| row.source == request.source)
        .map(|row| (row.unit.clone(), row.role.clone()))
        .collect::<Vec<_>>();
    let source = import_source(
        &request.source,
        parent_bytes,
        digest(parent_bytes),
        &markers,
    )
    .map_err(|error| error.to_string())?;
    let (first, end) = selection(request, parent_bytes, true)?;
    let selected: Vec<_> = source
        .blocks
        .iter()
        .filter(|block| block.site.start_byte >= first && block.site.start_byte < end)
        .collect();
    let [draft] = selected.as_slice() else {
        return Err("selected result is not one imported outer block".into());
    };
    if !(draft.status == BlockStatus::Decoded
        || draft.status == BlockStatus::ResolutionNeeded
            && draft
                .children
                .iter()
                .flat_map(|child| std::iter::once(child).chain(&child.children))
                .any(|child| {
                    matches!(
                        child.fields,
                        BlockFields::Equation { .. }
                            | BlockFields::Granting { .. }
                            | BlockFields::NativeInclusion { .. }
                    )
                }))
        || serde_json::to_value(&draft.kind)
            .map_err(|error| error.to_string())?
            .as_str()
            != Some(request.blocks[0].kind.as_str())
        || draft.site.start_line != request.first
        || draft.site.end_line > request.last
    {
        return Err("selected result differs from its imported interval".into());
    }
    if let BlockFields::List { series } = &draft.fields {
        let items: Vec<_> = draft.children.iter().map(|item| {
            let BlockFields::ListItem { family, label, title } = &item.fields else {
                return Err("unresolved list item".to_owned());
            };
            Ok(json!({"family":family, "label":label, "title":title, "count":item.children.len()}))
        }).collect::<Result<_, String>>()?;
        return result_equation_blocks(
            root,
            revision,
            request,
            parent_bytes,
            parent_blob,
            before,
            &source,
            draft,
            json!({"kind":if *series { "series-list" } else { "itemize" }, "items":items}),
        );
    }
    let metadata = match &draft.fields {
        BlockFields::Statement {
            label,
            title,
            grade,
        } => Some(
            json!({"kind":"statement", "label":label, "title":title, "grade":grade.map(ftoo_manifest::corpus::ResultGradeCode::name)}),
        ),
        BlockFields::Epist {
            label,
            title,
            reference,
        } => Some(json!({"kind":"epist", "label":label, "title":title, "ref":reference})),
        _ => None,
    };
    if let Some(metadata) = metadata {
        return result_equation_blocks(
            root,
            revision,
            request,
            parent_bytes,
            parent_blob,
            before,
            &source,
            draft,
            metadata,
        );
    }
    let BlockFields::Result {
        result_kind,
        header,
        grade,
        effects,
        parts,
    } = &draft.fields
    else {
        return Err("selected result lacks a result header".into());
    };
    let gap = parts
        .iter()
        .any(|part| part.kind == ResultPartKind::GradeGap);
    let (key, title) = match header {
        ResultHeader::Registered { key, .. } => (Some(key), None),
        ResultHeader::Unbacked { key, title, .. } => (Some(key), Some(title)),
        ResultHeader::TitleOnly { title, .. } => (None, Some(title)),
    };
    if title.is_some()
        || draft.children.iter().any(|child| {
            matches!(
                child.fields,
                BlockFields::Equation { .. }
                    | BlockFields::Granting { .. }
                    | BlockFields::NativeInclusion { .. }
            )
        })
    {
        let mut metadata = json!({"kind":result_kind.name(),"key":key,
            "grade":grade.as_ref().map(|value| value.code.name()),"grade_gap":gap});
        if let Some(title) = title {
            metadata["title"] = json!(title);
        }
        return result_equation_blocks(
            root,
            revision,
            request,
            parent_bytes,
            parent_blob,
            before,
            &source,
            draft,
            metadata,
        );
    }
    let [child] = draft.children.as_slice() else {
        return Err("selected result requires one admitted plain child".into());
    };
    if child.kind != BlockKind::Paragraph || child.status != BlockStatus::Decoded {
        return Err("selected result child is not admitted plain prose".into());
    }
    if before {
        let metadata = json!({"kind":result_kind.name(),"key":key,
            "grade":grade.as_ref().map(|value| value.code.name()),"grade_gap":gap});
        let start =
            ftoo_manifest::corpus::prose_start(text, child.site.start_byte, child.site.end_byte);
        let stop = child.site.end_byte;
        let pieces = located_inline(&request.source, text, start, stop)?;
        let (tokens, controls) = tokenize(&pieces, text)?;
        let block = json!({"kind":"paragraph","index":0,
            "origin":origin(&request.source,parent_blob,parent_bytes,start,stop,None),
            "tokens":tokens,"controls":controls});
        return Ok((
            vec![block],
            source_accounting(&source, first, end)?,
            metadata,
        ));
    }
    let units = crate::load_unit_files(root).map_err(|error| error.to_string())?;
    let (slots, _) =
        crate::documents::corpus::load(root, &units).map_err(|error| error.to_string())?;
    let checked = slots
        .get(&request.unit)
        .ok_or("candidate result has no checked native owner")?;
    if checked.document() != "paper-pilot" || checked.language() != "en" {
        return Err("candidate result document or language differs".into());
    }
    check_transfer(
        checked,
        &source,
        &request.source,
        parent_bytes,
        request.first,
        request.last,
    )
    .map_err(|error| format!("parent result transfer refuses: {error}"))?;
    let [
        SlotBlock::Result {
            kind,
            header:
                ftoo_manifest::corpus::SlotResultHeader::Registered {
                    key: native_key, ..
                },
            grade: native_grade,
            grade_gap,
            effects: native_effects,
            children,
            ..
        },
    ] = checked.blocks()
    else {
        return Err("native result block differs".into());
    };
    if kind != result_kind
        || Some(native_key) != key
        || *native_grade != grade.as_ref().map(|value| value.code)
        || native_effects != effects
        || *grade_gap != gap
        || children.len() != 1
    {
        return Err("native result header or child count differs".into());
    }
    let metadata = json!({"kind":kind.name(),"key":native_key,
        "grade":native_grade.as_ref().map(|value| value.name()),"grade_gap":grade_gap});
    let slot_path = checked.source();
    let (bytes, blob) = captured(root, revision, slot_path)?;
    let native = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let tree = toml::parse(slot_path, native).map_err(|error| error.to_string())?;
    let [node] = field(field(&tree, "unit")?, "blocks")?.elements.as_slice() else {
        return Err("native result has more than one block".into());
    };
    let [child_node] = field(node, "children")?.elements.as_slice() else {
        return Err("native result has more than one child".into());
    };
    let run_node = field(child_node, "runs")?;
    let mut value = String::new();
    for run in &run_node.elements {
        native_text(run, native, &mut value)?;
    }
    let mut expected = String::new();
    let ftoo_manifest::corpus::ResultChild::Paragraph(runs) = &children[0] else {
        return Err("equation result child awaits checked correspondence".into());
    };
    append_native_runs(runs, &mut expected);
    if value != expected {
        return Err("native result child locator differs from checked runs".into());
    }
    let (start, stop) = span(&run_node.site.anchor)?;
    let math = native_math_controls(runs, &run_node.elements, native)?;
    let (tokens, mut controls) = if value.is_empty() && !math.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        tokenize(&plain_pieces(&value, 0), &value)?
    };
    controls.extend(math);
    let block = json!({"kind":"paragraph","index":0,
        "origin":origin(slot_path,&blob,&bytes,start,stop,Some("unit.blocks[0].children[0].runs")),
        "tokens":tokens,"controls":controls});
    let (marker_start, marker_end) = selection(
        request,
        &fs::read(root.join(&request.source)).map_err(|error| error.to_string())?,
        false,
    )?;
    Ok((
        vec![block],
        vec![json!({"kind":"block","range":[marker_start,marker_end]})],
        metadata,
    ))
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // Source and native children have separate byte owners.
fn result_equation_blocks(
    root: &Path,
    revision: &str,
    request: &Assignment,
    parent_bytes: &[u8],
    parent_blob: &str,
    before: bool,
    source: &SourceDraft,
    draft: &ftoo_manifest::corpus::BlockDraft,
    metadata: Value,
) -> Result<(Vec<Value>, Vec<Value>, Value), String> {
    use ftoo_manifest::corpus::{BlockFields, ResultChild};
    let mut source_children = Vec::new();
    let mut scopes = Vec::new();
    for (position, child) in draft.children.iter().enumerate() {
        if matches!(child.fields, BlockFields::ListItem { .. }) {
            source_children.extend(&child.children);
        } else if let BlockFields::Granting {
            constants,
            explanation,
        } = &child.fields
        {
            scopes.push(json!({"position":position, "constants":constants, "explanation":explanation, "count":child.children.len()}));
            source_children.extend(&child.children);
        } else {
            source_children.push(child);
        }
    }
    let mut metadata = metadata;
    if !scopes.is_empty() {
        metadata["grants"] = json!(scopes);
    }
    if source_children.len() != request.blocks.len() {
        return Err("selected result child count differs from assignment".into());
    }
    if before {
        let text = std::str::from_utf8(parent_bytes).map_err(|error| error.to_string())?;
        let mut blocks = Vec::new();
        for (index, child) in source_children.into_iter().enumerate() {
            let (tokens, controls) = match &child.fields {
                BlockFields::NativeInclusion { unit, role, .. }
                    if role == "paragraph" && child.status == BlockStatus::Decoded =>
                {
                    let document = if request.source.contains("/explainer/") {
                        "explainer-pilot"
                    } else {
                        "paper-pilot"
                    };
                    blocks.push(native_child(
                        root, revision, unit, document, "en", index, true,
                    )?);
                    continue;
                }
                BlockFields::Equation { draft: equation }
                    if child.status == BlockStatus::ResolutionNeeded =>
                {
                    (Vec::new(), equation_controls(equation, &request.source))
                }
                BlockFields::Paragraph { .. } if child.status == BlockStatus::Decoded => {
                    let pieces = located_inline(
                        &request.source,
                        text,
                        ftoo_manifest::corpus::prose_start(
                            text,
                            child.site.start_byte,
                            child.site.end_byte,
                        ),
                        child.site.end_byte,
                    )?;
                    tokenize(&pieces, text)?
                }
                _ => return Err(format!("source result child {index} is not admitted")),
            };
            blocks.push(json!({"kind":request.blocks[index].kind,"index":index,
                "origin":origin(&request.source,parent_blob,parent_bytes,child.site.start_byte,child.site.end_byte,None),
                "tokens":tokens,"controls":controls}));
        }
        let (first, end) = selection(request, parent_bytes, true)?;
        return Ok((blocks, source_accounting(source, first, end)?, metadata));
    }
    let units = crate::load_unit_files(root).map_err(|error| error.to_string())?;
    let (slots, _) =
        crate::documents::corpus::load(root, &units).map_err(|error| error.to_string())?;
    let checked = slots
        .get(&request.unit)
        .ok_or("candidate result has no checked native owner")?;
    check_transfer(
        checked,
        source,
        &request.source,
        parent_bytes,
        request.first,
        request.last,
    )
    .map_err(|error| format!("parent result transfer refuses: {error}"))?;
    let mut blocks = Vec::new();
    let slot_path = checked.source();
    let (bytes, blob) = captured(root, revision, slot_path)?;
    let native = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let tree = toml::parse(slot_path, native).map_err(|error| error.to_string())?;
    let [node] = field(field(&tree, "unit")?, "blocks")?.elements.as_slice() else {
        return Err("native result has more than one block".into());
    };
    let mut located = Vec::new();
    let mut item_prose = Vec::new();
    match checked.blocks() {
        [SlotBlock::SeriesList { items }] => {
            let nodes = &field(node, "items")?.elements;
            if nodes.len() != items.len() {
                return Err("series source item count".into());
            }
            for (index, (item, item_node)) in items.iter().zip(nodes).enumerate() {
                let body = &field(item_node, "children")?.elements;
                if item.children.len() != body.len() {
                    return Err("series source child count".into());
                }
                for (position, (child, leaf)) in item.children.iter().zip(body).enumerate() {
                    located.push((
                        child,
                        leaf,
                        format!("unit.blocks[0].items[{index}].children[{position}]"),
                    ));
                }
            }
        }
        [SlotBlock::Itemize { items }] => {
            let nodes = &field(node, "items")?.elements;
            if nodes.len() != items.len() {
                return Err("list source item count".into());
            }
            for (index, (item, item_node)) in items.iter().zip(nodes).enumerate() {
                let nested = item_node.fields.iter().any(|(key, _, _)| key == "children");
                let body = if nested {
                    &field(item_node, "children")?.elements[..]
                } else {
                    std::slice::from_ref(item_node)
                };
                if item.len() != body.len() {
                    return Err("list source child count".into());
                }
                for (position, (runs, leaf)) in item.iter().zip(body).enumerate() {
                    let mut path = format!("unit.blocks[0].items[{index}]");
                    if nested {
                        use std::fmt::Write as _;
                        write!(path, ".children[{position}]").expect("string write");
                    }
                    item_prose.push((ResultChild::Paragraph(runs.clone()), leaf, path));
                }
            }
            located.extend(
                item_prose
                    .iter()
                    .map(|(child, node, path)| (child, *node, path.clone())),
            );
        }
        [
            SlotBlock::Result { children, .. }
            | SlotBlock::Statement { children, .. }
            | SlotBlock::Epist { children, .. },
        ] => {
            let nodes = &field(node, "children")?.elements;
            if nodes.len() != children.len() {
                return Err("native result child locators differ".into());
            }
            for (position, (child, node)) in children.iter().zip(nodes).enumerate() {
                let path = format!("unit.blocks[0].children[{position}]");
                if let ResultChild::Block(inner) = child
                    && let SlotBlock::Granting {
                        children: nested, ..
                    } = inner.as_ref()
                {
                    let body = &field(node, "children")?.elements;
                    if body.len() != nested.len() {
                        return Err("native grant child locators differ".into());
                    }
                    for (ordinal, (item, item_node)) in nested.iter().zip(body).enumerate() {
                        located.push((item, item_node, format!("{path}.children[{ordinal}]")));
                    }
                } else {
                    located.push((child, node, path));
                }
            }
        }
        _ => return Err("native container differs".into()),
    }
    if located.len() != request.blocks.len() {
        return Err("native item ownership differs".into());
    }
    for (index, (child, node, path)) in located.into_iter().enumerate() {
        let (start, stop, tokens, controls, locator) = match child {
            ResultChild::Block(inner) => {
                let SlotBlock::Use { unit, .. } = inner.as_ref() else {
                    return Err("native inclusion locator differs".into());
                };
                blocks.push(native_child(
                    root,
                    revision,
                    unit,
                    checked.document(),
                    checked.language(),
                    index,
                    false,
                )?);
                continue;
            }
            ResultChild::Equation(equation) => {
                let (start, stop) = span(&node.site.anchor)?;
                (
                    start,
                    stop,
                    Vec::new(),
                    equation_controls(equation, &request.source),
                    path,
                )
            }
            ResultChild::Paragraph(runs) => {
                let run_node = field(node, "runs")?;
                let mut value = String::new();
                for run in &run_node.elements {
                    native_text(run, native, &mut value)?;
                }
                let mut expected = String::new();
                append_native_runs(runs, &mut expected);
                if value != expected {
                    return Err(format!("native result child {index} locator differs"));
                }
                let (start, stop) = span(&run_node.site.anchor)?;
                let (tokens, mut controls) = if value.is_empty() {
                    (Vec::new(), Vec::new())
                } else {
                    tokenize(&plain_pieces(&value, 0), &value)?
                };
                controls.extend(native_math_controls(runs, &run_node.elements, native)?);
                (start, stop, tokens, controls, format!("{path}.runs"))
            }
        };
        blocks.push(json!({"kind":request.blocks[index].kind,"index":index,
            "origin":origin(slot_path,&blob,&bytes,start,stop,Some(&locator)),
            "tokens":tokens,"controls":controls}));
    }
    let (marker_start, marker_end) = selection(request, parent_bytes, false)?;
    Ok((
        blocks,
        vec![json!({"kind":"block","range":[marker_start,marker_end]})],
        metadata,
    ))
}

/// Check that a selected native child retains the same authored bytes.
fn unchanged_native_children(root: &Path, request: &Assignment) -> Result<(), String> {
    let units = crate::load_unit_files(root).map_err(|error| error.to_string())?;
    let (slots, _) =
        crate::documents::corpus::load(root, &units).map_err(|error| error.to_string())?;
    let slot = slots
        .get(&request.unit)
        .ok_or("candidate slot has no checked owner")?;
    for (unit, role, _) in slot.native_uses() {
        if role != "refrain" {
            let owner = units
                .units()
                .iter()
                .find(|entry| entry.label().as_str() == unit && entry.document() == slot.document())
                .ok_or("native child has no checked owner")?;
            let path = &owner.texts()[slot.language()].site().file;
            let parent = git(root, &["rev-parse", &format!("{}:{path}", request.parent)])?;
            let candidate = git(
                root,
                &["rev-parse", &format!("{}:{path}", request.candidate)],
            )?;
            if parent != candidate {
                return Err(format!(
                    "native child {unit} source changed across transfer"
                ));
            }
        }
    }
    Ok(())
}

/// Export one captured side of a bounded ordered slot.
/// # Errors
/// Refuses changed source blobs, malformed assignments, unsupported syntax and ambiguous output paths.
#[allow(clippy::too_many_lines)] // Both admitted slot forms share one capture boundary.
pub fn export_correspondence(
    root: &Path,
    assignment: &Path,
    side: &str,
    output: &Path,
) -> Result<(), String> {
    if !matches!(side, "before" | "after") {
        return Err("correspondence side must be before or after".into());
    }
    let input = fs::read(assignment).map_err(|error| error.to_string())?;
    if input.len() > 1_048_576 {
        return Err("assignment exceeds byte bound".into());
    }
    let request: Assignment = serde_json::from_slice(&input).map_err(|error| error.to_string())?;
    let result_form = request.blocks.len() == 1
        && matches!(
            request.blocks[0].kind.as_str(),
            "theorem-container" | "statement-box" | "epistemology-box" | "list"
        );
    let source_list = fs::read_to_string(root.join("documents/paper-build/sources.tsv"))
        .map_err(|error| error.to_string())?;
    if !(request.source.starts_with("documents/paper/explainer/")
        || request.source.starts_with("documents/paper/parts/"))
        || !source_list.lines().any(|path| path == request.source)
    {
        return Err("assignment source is outside the declared body sources".into());
    }
    for revision in [&request.parent, &request.candidate] {
        if revision.len() != 40
            || !revision
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        {
            return Err("assignment revision is not a full lowercase commit id".into());
        }
    }
    let revision = if side == "before" {
        &request.parent
    } else {
        &request.candidate
    };
    if git(root, &["rev-parse", "HEAD"])? != *revision {
        return Err("captured checkout revision differs from assignment side".into());
    }
    let parent_blob = git(
        root,
        &[
            "rev-parse",
            &format!("{}:{}", request.parent, request.source),
        ],
    )?;
    if parent_blob != request.source_blob {
        return Err("parent source blob differs from assignment".into());
    }
    let (bytes, blob) = captured(root, revision, &request.source)?;
    let (first, end) = selection(&request, &bytes, side == "before")?;
    let (blocks, accounting, result_metadata) = if result_form {
        let parent_bytes = blob_bytes(root, &parent_blob)?;
        let (blocks, accounting, metadata) = result_blocks(
            root,
            revision,
            &request,
            &parent_bytes,
            &parent_blob,
            side == "before",
        )?;
        (blocks, accounting, Some(metadata))
    } else if side == "before" {
        let (blocks, accounting) = before_blocks(root, revision, &bytes, &blob, &request)?;
        (blocks, accounting, None)
    } else {
        unchanged_native_children(root, &request)?;
        let (blocks, accounting) = (
            after_blocks(root, revision, &request, &blob_bytes(root, &parent_blob)?)?,
            vec![json!({"kind":"block","range":[first,end]})],
        );
        (blocks, accounting, None)
    };
    let selection = json!({"source":request.source,"first":request.first,"last":request.last,"unit":request.unit});
    let mut result = json!({"schema":1,"side":side,"revision":revision,"selection":selection,
        "source-blob":blob,"source-sha256":digest(&bytes),
        "accounting":accounting,"blocks":blocks});
    if let Some(metadata) = result_metadata {
        result["result"] = metadata;
    }
    if fs::read(root.join(&request.source)).map_err(|error| error.to_string())? != bytes {
        return Err("source changed during correspondence export".into());
    }
    if side == "after" {
        let units = crate::load_unit_files(root).map_err(|error| error.to_string())?;
        let (slots, _) =
            crate::documents::corpus::load(root, &units).map_err(|error| error.to_string())?;
        let slot = slots
            .get(&request.unit)
            .ok_or("candidate slot has no checked owner")?;
        captured(root, revision, slot.source())?;
    }
    if fs::read(assignment).map_err(|error| error.to_string())? != input {
        return Err("assignment changed during correspondence export".into());
    }
    let output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| error.to_string())?
            .join(output)
    };
    let parent = output
        .parent()
        .ok_or("output has no parent")?
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let output = parent.join(output.file_name().ok_or("output has no name")?);
    if output.starts_with(root) || root.starts_with(&output) {
        return Err("output overlaps captured repository".into());
    }
    fs::create_dir(&output).map_err(|error| error.to_string())?;
    let mut encoded = serde_json::to_vec_pretty(&result).map_err(|error| error.to_string())?;
    encoded.push(b'\n');
    fs::write(output.join("correspondence.json"), encoded).map_err(|error| error.to_string())
}

/// Read one captured candidate selection for checked screen recovery.
/// # Errors
/// Refuses an unsupported request, changed candidate revision or missing source marker.
pub(crate) fn recovery_selection(
    root: &Path,
    assignment: &Path,
) -> Result<(String, usize, usize, String), String> {
    let input = fs::read(assignment).map_err(|error| error.to_string())?;
    if input.len() > 1_048_576 {
        return Err("assignment exceeds byte bound".into());
    }
    let request: Assignment = serde_json::from_slice(&input).map_err(|error| error.to_string())?;
    let source_list = fs::read_to_string(root.join("documents/paper-build/sources.tsv"))
        .map_err(|error| error.to_string())?;
    if !(request.source.starts_with("documents/paper/explainer/")
        || request.source.starts_with("documents/paper/parts/"))
        || !source_list.lines().any(|path| path == request.source)
    {
        return Err("assignment source is outside the declared body sources".into());
    }
    if git(root, &["rev-parse", "HEAD"])? != request.candidate {
        return Err("captured checkout revision differs from assignment candidate".into());
    }
    let bytes = fs::read(root.join(&request.source)).map_err(|error| error.to_string())?;
    selection(&request, &bytes, false)?;
    Ok((request.source, request.first, request.last, request.unit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equation_controls_keep_outer_owner_and_nested_ordinals() {
        let body = r"\begin{equation}\begin{pmatrix}a&b\\c&d\end{pmatrix}\end{equation}";
        let draft = ftoo_manifest::corpus::decode_equation("fixture.tex", body, 0, &mut |_| {
            Ok(ftoo_manifest::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap();
        let controls = equation_controls(&draft, "fixture.tex");
        assert_eq!(controls.len(), 4);
        assert!(
            controls
                .iter()
                .all(|row| row["source_owner"] == "fixture.tex")
        );
        assert!(
            controls
                .iter()
                .any(|row| row["path"] == "rows[0].cells[0].rows[1].cells[1]")
        );
    }
    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn child_prose_excludes_the_paragraph_instruction() {
        for prefix in [
            r"\noindent ",
            r"\PaperParagraph{lastline}",
            r"\handle*{P:density}\PaperParagraph{stretch=2em}",
        ] {
            let text = format!("{prefix}Child prose.");
            let start = ftoo_manifest::corpus::prose_start(&text, 0, text.len());
            assert_eq!(start, prefix.len());
            assert!(located_inline("fixture.tex", &text, start, text.len()).is_ok());
        }
    }

    #[test]
    fn paragraph_id_binds_source_blob_and_interval() {
        let expected = paragraph_slot_id("paper", "partA.tex", "parent-blob", 20, 40);
        assert!(
            check_paragraph_slot_identity(&expected, "paper", "partA.tex", "parent-blob", 20, 40)
                .is_ok()
        );
        for (document, source, blob, start, end) in [
            ("explainer", "partA.tex", "parent-blob", 20, 40),
            ("paper", "partB.tex", "parent-blob", 20, 40),
            ("paper", "partA.tex", "changed-blob", 20, 40),
            ("paper", "partA.tex", "parent-blob", 21, 40),
            ("paper", "partA.tex", "parent-blob", 20, 41),
        ] {
            assert_eq!(
                check_paragraph_slot_identity(&expected, document, source, blob, start, end),
                Err("paragraph slot id differs from its captured source interval".into())
            );
        }
    }

    #[test]
    fn native_virtue_words_keep_their_checked_source_spelling() {
        let source = "Hold @virtue{wonder} and @virtue{beauty}.";
        let wonder = source.find("@virtue{wonder}").unwrap();
        let beauty = source.find("@virtue{beauty}").unwrap();
        let sites = [
            (wonder..wonder + "@virtue{wonder}".len(), "wonder"),
            (beauty..beauty + "@virtue{beauty}".len(), "beauty"),
        ];
        let (tokens, controls) =
            tokenize(&native_pieces(source, 0, &sites).unwrap(), source).unwrap();
        assert_eq!(controls, Vec::<Value>::new());
        assert_eq!(tokens[1]["semantic"], "wonder");
        assert_eq!(tokens[1]["source_spelling"], "@virtue{wonder}");
        assert_eq!(tokens[3]["semantic"], "beauty");
        assert_eq!(tokens[3]["source_spelling"], "@virtue{beauty}");
        let changed = source.replace("wonder", "wisdom");
        let changed_sites = [
            (wonder..wonder + "@virtue{wisdom}".len(), "wisdom"),
            sites[1].clone(),
        ];
        let (changed_tokens, _) = tokenize(
            &native_pieces(&changed, 0, &changed_sites).unwrap(),
            &changed,
        )
        .unwrap();
        assert_ne!(tokens[1]["semantic"], changed_tokens[1]["semantic"]);
        let missing = source.replace("@virtue{wonder}", "wonder");
        let beauty = missing.find("@virtue{beauty}").unwrap();
        let missing_sites = [(beauty..beauty + "@virtue{beauty}".len(), "beauty")];
        let (missing_tokens, _) = tokenize(
            &native_pieces(&missing, 0, &missing_sites).unwrap(),
            &missing,
        )
        .unwrap();
        assert_ne!(
            tokens[1]["source_spelling"],
            missing_tokens[1]["source_spelling"]
        );
    }

    #[test]
    fn changed_or_missing_native_virtue_refuses_an_unchanged_child() {
        let root = repo();
        let path = root.join(INTRO);
        let original = fs::read_to_string(&path).unwrap();
        let with_virtue =
            original.replacen("This first section", "@virtue{wonder} first section", 1);
        assert_ne!(with_virtue, original);
        fs::write(&path, &with_virtue).unwrap();
        let parent = commit(&root);
        candidate_source(&root);
        let candidate = commit(&root);
        let request = assignment(&root, &parent, &candidate);
        let output = root.parent().unwrap().join(format!(
            "{}-virtue",
            root.file_name().unwrap().to_string_lossy()
        ));
        export_correspondence(&root, &request, "after", &output).unwrap();
        let export: Value =
            serde_json::from_slice(&fs::read(output.join("correspondence.json")).unwrap()).unwrap();
        assert!(
            export["blocks"][1]["tokens"]
                .as_array()
                .unwrap()
                .iter()
                .any(|token| token["source_spelling"] == "@virtue{wonder}"
                    && token["semantic"] == "wonder")
        );
        for changed in [
            with_virtue.replace("@virtue{wonder}", "@virtue{wisdom}"),
            with_virtue.replace("@virtue{wonder}", "wonder"),
        ] {
            fs::write(&path, changed).unwrap();
            let changed_candidate = commit(&root);
            let changed_request = assignment(&root, &parent, &changed_candidate);
            let error = export_correspondence(
                &root,
                &changed_request,
                "after",
                &root.parent().unwrap().join("unused-virtue-output"),
            )
            .unwrap_err();
            assert!(error.contains("source changed across transfer"), "{error}");
        }
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(output).unwrap();
    }

    fn repo() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "ftoo-correspondence-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(root.join("documents/paper/explainer")).unwrap();
        fs::create_dir_all(root.join("documents/paper/parts")).unwrap();
        fs::create_dir_all(root.join("documents/paper-build")).unwrap();
        fs::create_dir_all(root.join("units/statements")).unwrap();
        fs::create_dir_all(root.join("units/corpus")).unwrap();
        fs::create_dir_all(root.join("units/scopes")).unwrap();
        fs::create_dir_all(root.join("generated/documents")).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (from, to) in [
            ("units/fixtures/explainer-prefix-source.tex", SOURCE),
            (INTRO, INTRO),
            ("units/fixtures/explainer-plain.toml", SLOT),
            (
                "units/fixtures/explainer-prefix-scope.toml",
                "units/scopes/explainer.toml",
            ),
            ("units/documents.toml", "units/documents.toml"),
        ] {
            fs::copy(source.join(from), root.join(to)).unwrap();
        }
        fs::write(
            root.join("documents/paper/parts/coda.tex"),
            "% generated: sec:fixture:paper\n",
        )
        .unwrap();
        fs::write(
            root.join("documents/paper-build/sources.tsv"),
            format!("{SOURCE}\ndocuments/paper/parts/coda.tex\n"),
        )
        .unwrap();
        fs::write(root.join("units/scopes/coda.toml"),
            "schema = 1\n\n[scope]\ndocument = \"paper-pilot\"\nsource = \"documents/paper/parts/coda.tex\"\n\n[[scope.occurrences]]\nunit = \"sec:fixture:paper\"\nrole = \"paragraph\"\n").unwrap();
        fs::write(root.join("generated/documents/inclusions.tsv"),
            format!("{SOURCE}\tsec:reading:plain-intro\tgenerated/documents/explainer-pilot/sec-reading-plain-intro.tex\tparagraph\t47\n"),
        ).unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "Test"],
            vec!["config", "user.email", "test@example.invalid"],
            vec!["config", "commit.gpgsign", "false"],
        ] {
            let status = Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(args)
                .status()
                .unwrap();
            assert!(status.success());
        }
        root
    }

    fn commit(root: &Path) -> String {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(root)
                .args(["add", "."])
                .status()
                .unwrap()
                .success()
        );
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(root)
                .args(["commit", "-qm", "fixture"])
                .status()
                .unwrap()
                .success()
        );
        git(root, &["rev-parse", "HEAD"]).unwrap()
    }

    fn assignment(root: &Path, parent: &str, candidate: &str) -> PathBuf {
        let value = json!({
            "schema":4,"form":"coarse-slot","parent":parent,"candidate":candidate,
            "source":SOURCE,"source-blob":git(root,&["rev-parse",&format!("{parent}:{SOURCE}")]).unwrap(),
            "first":44,"last":98,"unit":"sec:explainer:plain",
            "blocks":[
                {"kind":"heading","first":44,"last":46},
                {"kind":"existing-native-inclusion","first":47,"last":48},
                {"kind":"paragraph","first":49,"last":55},
                {"kind":"paragraph","first":56,"last":68},
                {"kind":"paragraph","first":69,"last":84},
                {"kind":"paragraph","first":85,"last":98}
            ]
        });
        let path = root.join("assignment.json");
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        path
    }

    fn candidate_source(root: &Path) {
        let path = root.join(SOURCE);
        let bytes = fs::read(&path).unwrap();
        let start = line_start(&bytes, 44).unwrap();
        let end = line_start(&bytes, 99).unwrap();
        let mut result = bytes[..start].to_vec();
        result.extend_from_slice(b"% generated: sec:explainer:plain\n");
        result.extend_from_slice(&bytes[end..]);
        fs::write(path, result).unwrap();
        fs::write(root.join("generated/documents/inclusions.tsv"),
            format!("{SOURCE}\tsec:explainer:plain\tgenerated/documents/explainer-pilot/sec-explainer-plain.tex\tcorpus-slot\t44\n"),
        ).unwrap();
        let scope = root.join("units/scopes/explainer.toml");
        let original = fs::read_to_string(&scope).unwrap();
        fs::write(
            scope,
            original.replace(
                "unit = \"sec:reading:plain-intro\"\nrole = \"paragraph\"",
                "unit = \"sec:explainer:plain\"\nrole = \"corpus-slot\"",
            ),
        )
        .unwrap();
    }

    fn assert_before_locations(old: &Value, source: &str) {
        assert_eq!(old["schema"], 1);
        assert_eq!(old["blocks"].as_array().unwrap().len(), 6);
        let mut cursor = line_start(source.as_bytes(), 44).unwrap();
        for piece in old["accounting"].as_array().unwrap() {
            let range = piece["range"].as_array().unwrap();
            assert_eq!(range[0].as_u64().unwrap(), u64::try_from(cursor).unwrap());
            cursor = usize::try_from(range[1].as_u64().unwrap()).unwrap();
        }
        assert_eq!(cursor, line_start(source.as_bytes(), 99).unwrap());
        assert!(
            old["accounting"]
                .as_array()
                .unwrap()
                .iter()
                .any(|piece| piece["kind"] == "event")
        );
        for block in old["blocks"].as_array().unwrap() {
            if block["index"] == 1 {
                continue;
            }
            for token in block["tokens"].as_array().unwrap() {
                let range = token["source_range"].as_array().unwrap();
                let start = usize::try_from(range[0].as_u64().unwrap()).unwrap();
                let end = usize::try_from(range[1].as_u64().unwrap()).unwrap();
                assert_eq!(
                    &source[start..end],
                    token["source_spelling"].as_str().unwrap()
                );
            }
        }
        assert!(old.to_string().contains("en-space"));
        assert!(old.to_string().contains("\"source_spelling\":\"---\""));
        let start_word = old["blocks"][2]["tokens"]
            .as_array()
            .unwrap()
            .iter()
            .find(|token| token["semantic"] == "Start")
            .unwrap();
        assert_eq!(start_word["separator_before"], true);
        let separator = start_word["separator_range"].as_array().unwrap();
        let a = usize::try_from(separator[0].as_u64().unwrap()).unwrap();
        let b = usize::try_from(separator[1].as_u64().unwrap()).unwrap();
        assert_eq!(&source[a..b], "}\\enspace ");
        let mut wrong_range = old["blocks"][0]["tokens"].as_array().unwrap().clone();
        wrong_range[0]["source_range"][0] = json!(0);
        assert!(
            check_token_spelling(&wrong_range, source)
                .unwrap_err()
                .contains("does not reproduce")
        );
    }

    #[test]
    fn real_prefix_exports_both_captured_sides_and_refuses_changed_origins() {
        let root = repo();
        let parent = commit(&root);
        candidate_source(&root);
        let candidate = commit(&root);
        let request = assignment(&root, &parent, &candidate);
        let before_output = root.parent().unwrap().join(format!(
            "{}-before",
            root.file_name().unwrap().to_string_lossy()
        ));
        let after_output = root.parent().unwrap().join(format!(
            "{}-after",
            root.file_name().unwrap().to_string_lossy()
        ));
        assert!(
            export_correspondence(&root, &request, "before", &before_output)
                .unwrap_err()
                .contains("revision")
        );
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["checkout", "-q", &parent])
                .status()
                .unwrap()
                .success()
        );
        export_correspondence(&root, &request, "before", &before_output).unwrap();
        let old: Value =
            serde_json::from_slice(&fs::read(before_output.join("correspondence.json")).unwrap())
                .unwrap();
        let old_source = fs::read_to_string(root.join(SOURCE)).unwrap();
        assert_before_locations(&old, &old_source);
        let mut wrong_blob: Value = serde_json::from_slice(&fs::read(&request).unwrap()).unwrap();
        wrong_blob["source-blob"] = json!("0".repeat(40));
        let wrong_request = root.join("wrong-blob.json");
        fs::write(&wrong_request, serde_json::to_vec(&wrong_blob).unwrap()).unwrap();
        assert!(
            export_correspondence(&root, &wrong_request, "before", &root.join("bad-blob"))
                .unwrap_err()
                .contains("parent source blob differs")
        );
        fs::write(root.join(SOURCE), b"candidate text").unwrap();
        assert!(
            export_correspondence(&root, &request, "before", &root.join("bad-before"))
                .unwrap_err()
                .contains("captured input differs")
        );
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["checkout", "-q", "-f", &candidate])
                .status()
                .unwrap()
                .success()
        );
        export_correspondence(&root, &request, "after", &after_output).unwrap();
        let new: Value =
            serde_json::from_slice(&fs::read(after_output.join("correspondence.json")).unwrap())
                .unwrap();
        assert_eq!(new["blocks"].as_array().unwrap().len(), 6);
        assert_eq!(new["accounting"].as_array().unwrap().len(), 1);
        assert!(
            new["blocks"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|block| block["tokens"].as_array().unwrap())
                .any(|token| {
                    token["source_spelling"] == "—"
                        && token["source_range"][1].as_u64().unwrap()
                            - token["source_range"][0].as_u64().unwrap()
                            == 3
                })
        );
        let path = root.join(SLOT);
        let native = fs::read_to_string(&path).unwrap();
        fs::write(&path, native.replacen("Ties.", "Tie\\u0073.", 1)).unwrap();
        let escaped = commit(&root);
        let escaped_request = assignment(&root, &parent, &escaped);
        assert!(
            export_correspondence(&root, &escaped_request, "after", &root.join("bad-after"))
                .unwrap_err()
                .contains("escaped or unsupported native string")
        );
        fs::remove_dir_all(&root).unwrap();
        fs::remove_dir_all(before_output).unwrap();
        fs::remove_dir_all(after_output).unwrap();
    }

    #[test]
    fn after_export_refuses_an_unaccounted_parent_event() {
        let root = repo();
        let path = root.join(SOURCE);
        let source = fs::read_to_string(&path).unwrap();
        let changed = source.replacen(
            "\\label{sec:explainer:plain}",
            "\\label{sec:explainer:plain}\\vspace{1pt}",
            1,
        );
        assert_ne!(changed, source);
        fs::write(&path, changed).unwrap();
        let parent = commit(&root);
        candidate_source(&root);
        let candidate = commit(&root);
        let request = assignment(&root, &parent, &candidate);
        let output = root.parent().unwrap().join(format!(
            "{}-event",
            root.file_name().unwrap().to_string_lossy()
        ));
        let error = export_correspondence(&root, &request, "after", &output).unwrap_err();
        assert!(
            error.contains("parent interval transfer refuses: SourceEvent"),
            "{error}"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
