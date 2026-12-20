//! Decoded single-symbol inherited declarations.
use super::{
    CandidateKey, DefinitionId, DefinitionKind, DefinitionSpec, ExprDraft, GeneratedDefinitionId,
    PrimitiveSpec, Signature,
};
use crate::assembly::ParsedAssemblyMath;
use crate::assembly::parse_catalogue_body;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedSourceEvidence {
    pub path: String,
    pub bytes: Range<usize>,
    pub body: String,
    pub signature: String,
    pub variant: String,
    pub checking_interfaces: Vec<String>,
}

type CandidateSpecs = (
    Vec<DefinitionSpec>,
    Vec<DefinitionId>,
    BTreeMap<DefinitionId, GeneratedSourceEvidence>,
);

/// Decode all selected keys from captured effective declarations before checking bodies.
/// The expected list is supplied separately from the decoded rows; an omitted row refuses.
#[allow(clippy::too_many_lines)] // Source pairing, optional states and shared body parsing form one closed admission.
pub(super) fn candidate_specs(
    captured: &[(&str, &str)],
    expected: &[CandidateKey],
    primitives: &[PrimitiveSpec],
) -> Result<CandidateSpecs, String> {
    let mut report = DefinitionSpec::diagnostic_declarations(captured)?;
    let rows = report["declarations"]
        .as_array_mut()
        .ok_or("declaration report missing rows")?;
    let source_order: Vec<_> = captured.iter().map(|(path, _)| *path).collect();
    DefinitionSpec::diagnostic_reachability(rows, &mut [], &source_order);
    let mut definitions = super::catalogue::try_catalogue()
        .map_err(|error| format!("retained catalogue refused: {error:?}"))?;
    let retained_commands: BTreeSet<String> =
        definitions.iter().map(DefinitionSpec::command).collect();
    let mut selected = Vec::new();
    let mut ids = BTreeSet::new();
    let mut evidence = BTreeMap::new();
    for key in expected {
        let normalized: String = key
            .signature
            .chars()
            .filter(|ch| !ch.is_whitespace())
            .collect();
        if normalized != key.signature || key.command.is_empty() || key.command.starts_with('\\') {
            return Err(format!("noncanonical candidate key: {key:?}"));
        }
        let id = DefinitionId::Generated(
            GeneratedDefinitionId::new(&key.command, &key.signature, &key.variant)
                .ok_or_else(|| format!("candidate key too large: {}", key.command))?,
        );
        if !ids.insert(id.clone()) {
            return Err(format!("duplicate expected candidate key: {key:?}"));
        }
        if retained_commands.contains(&format!("\\{}", key.command)) {
            return Err(format!(
                "candidate reuses retained command: {}",
                key.command
            ));
        }
        let matches: Vec<_> = rows
            .iter()
            .filter(|row| {
                row["effective"] == true
                    && row["command"].as_str() == Some(key.command.as_str())
                    && row["signature"].as_str().is_some_and(|text| {
                        text.chars()
                            .filter(|ch| !ch.is_whitespace())
                            .collect::<String>()
                            == key.signature
                    })
            })
            .collect();
        if matches.len() != 1 {
            return Err(format!(
                "candidate source pairing is not unique: {} ({} sites)",
                key.command,
                matches.len()
            ));
        }
        let row = matches[0];
        let source_bytes = row["declaration_bytes"]
            .as_array()
            .ok_or_else(|| format!("source range missing: {}", key.command))?;
        let start = source_bytes
            .first()
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| format!("source start missing: {}", key.command))?;
        let end = source_bytes
            .get(1)
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| format!("source end missing: {}", key.command))?;
        let path = row["path"].as_str().ok_or("source path missing")?;
        let source = captured
            .iter()
            .find(|(captured_path, _)| *captured_path == path)
            .ok_or_else(|| format!("captured source missing: {path}"))?
            .1;
        if start >= end || source.get(start..end).is_none() {
            return Err(format!("source range invalid: {}", key.command));
        }
        if key.source_path != path || key.source_declaration != source[start..end] {
            return Err(format!("effective source pairing changed: {}", key.command));
        }
        let states = row["optional_states"]
            .as_array()
            .ok_or_else(|| format!("signature unresolved: {}", key.command))?;
        if !states
            .iter()
            .any(|state| state.as_str() == Some(key.variant.as_str()))
        {
            return Err(format!(
                "optional variant unresolved: {} / {}",
                key.command, key.variant
            ));
        }
        let source_states: BTreeSet<_> = states.iter().filter_map(Value::as_str).collect();
        let expected_states: BTreeSet<_> = expected
            .iter()
            .filter(|other| other.command == key.command)
            .map(|other| other.variant.as_str())
            .collect();
        if source_states != expected_states {
            return Err(format!(
                "missing or extra optional variant: {}",
                key.command
            ));
        }
        if row["checking_interfaces"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
        {
            return Err(format!("checking interface unresolved: {}", key.command));
        }
        if let Some(fault) = row["refusals"].as_array().and_then(|items| {
            items.iter().find_map(|item| {
                let text = item.as_str()?;
                (text != "unresolved-typed-body" && text != "optional-state variants unresolved")
                    .then_some(text)
            })
        }) {
            return Err(format!(
                "candidate source refused: {}: {fault}",
                key.command
            ));
        }
        let signature = diagnostic_signature(&key.signature)
            .ok_or_else(|| format!("signature unresolved: {}", key.command))?;
        let visual = row["visual"]
            .as_str()
            .ok_or_else(|| format!("visual body unresolved: {}", key.command))?;
        let (visual, arity) =
            lower_optional_visual(visual, &key.signature, &key.variant, signature.0)?;
        evidence.insert(
            id.clone(),
            GeneratedSourceEvidence {
                path: path.into(),
                bytes: start..end,
                body: row["body"].as_str().ok_or("source body missing")?.into(),
                signature: key.signature.clone(),
                variant: key.variant.clone(),
                checking_interfaces: row["checking_interfaces"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|site| site["command"].as_str().map(str::to_owned))
                    .collect(),
            },
        );
        let DefinitionId::Generated(generated) = &id else {
            unreachable!()
        };
        definitions.push(DefinitionSpec {
            id: id.clone(),
            token: Cow::Owned(generated.token().into()),
            stem: Cow::Owned(generated.stem().into()),
            signature: Signature { arity },
            kind: DefinitionKind::Inherited {
                body: ExprDraft::Literal { value: "x".into() },
            },
        });
        selected.push((definitions.len() - 1, visual));
    }
    for (index, visual) in selected {
        for id in &ids {
            let DefinitionId::Generated(generated) = id else {
                continue;
            };
            if ids.iter().filter(|other| matches!(other, DefinitionId::Generated(other) if other.command() == generated.command())).count() > 1
                && visual.contains(&format!("\\{}", generated.command())) {
                return Err(format!("optional dependency resolver is ambiguous: {}", generated.command()));
            }
        }
        let arity = definitions[index].signature.arity;
        let parsed =
            ParsedAssemblyMath::diagnostic_template(primitives, &definitions, &visual, arity)
                .map_err(|fault| {
                    format!(
                        "candidate body refused: {}: {fault:?}",
                        definitions[index].id.token()
                    )
                })?;
        definitions[index].kind = DefinitionKind::Inherited {
            body: parsed.into_draft(),
        };
    }
    Ok((definitions, ids.into_iter().collect(), evidence))
}

fn lower_optional_visual(
    visual: &str,
    signature: &str,
    variant: &str,
    arity: u8,
) -> Result<(String, u8), String> {
    if signature != "o" {
        if signature.starts_with("O{") {
            return Err(format!(
                "optional default decoding unresolved: {signature} / {variant}"
            ));
        }
        return Ok((visual.into(), arity));
    }
    Err(format!(
        "optional-state lowering to checked trees unresolved: {signature} / {variant}"
    ))
}

#[derive(Clone, Copy)]
pub(super) enum SourceFile {
    Symbols,
    Historical,
}
pub(super) const SYMBOLS: [(DefinitionId, &str, SourceFile); 33] = [
    (DefinitionId::Decayrate, "Decayrate", SourceFile::Symbols),
    (DefinitionId::Moralvel, "Moralvel", SourceFile::Symbols),
    (DefinitionId::Fielddrift, "Fielddrift", SourceFile::Symbols),
    (DefinitionId::Leanbare, "Leanbare", SourceFile::Historical),
    (DefinitionId::Will, "Will", SourceFile::Historical),
    (DefinitionId::Bendfn, "Bendfn", SourceFile::Historical),
    (
        DefinitionId::Frameloading,
        "Frameloading",
        SourceFile::Historical,
    ),
    (
        DefinitionId::HingeAlpha,
        "HingeAlpha",
        SourceFile::Historical,
    ),
    (
        DefinitionId::Accountability,
        "Accountability",
        SourceFile::Historical,
    ),
    (DefinitionId::Idcov, "Idcov", SourceFile::Historical),
    (
        DefinitionId::Rewardfield,
        "Rewardfield",
        SourceFile::Historical,
    ),
    (
        DefinitionId::Heldweight,
        "Heldweight",
        SourceFile::Historical,
    ),
    (
        DefinitionId::Rewardpotential,
        "Rewardpotential",
        SourceFile::Historical,
    ),
    (
        DefinitionId::Attenuation,
        "Attenuation",
        SourceFile::Historical,
    ),
    (DefinitionId::Biforce, "Biforce", SourceFile::Historical),
    (DefinitionId::HingeBeta, "HingeBeta", SourceFile::Historical),
    (DefinitionId::Horizon, "Horizon", SourceFile::Historical),
    (
        DefinitionId::Nonreprfrac,
        "Nonreprfrac",
        SourceFile::Historical,
    ),
    (DefinitionId::Edgeload, "Edgeload", SourceFile::Historical),
    (
        DefinitionId::Cyclicshift,
        "Cyclicshift",
        SourceFile::Historical,
    ),
    (
        DefinitionId::Rootofunity,
        "Rootofunity",
        SourceFile::Historical,
    ),
    (DefinitionId::Jacgrowth, "Jacgrowth", SourceFile::Historical),
    (DefinitionId::Jaccouple, "Jaccouple", SourceFile::Historical),
    (
        DefinitionId::Recoveryfact,
        "Recoveryfact",
        SourceFile::Historical,
    ),
    (DefinitionId::Reports, "Reports", SourceFile::Historical),
    (
        DefinitionId::Frameoffsets,
        "Frameoffsets",
        SourceFile::Historical,
    ),
    (DefinitionId::Residuals, "Residuals", SourceFile::Historical),
    (
        DefinitionId::Anchorprior,
        "Anchorprior",
        SourceFile::Historical,
    ),
    (
        DefinitionId::WoodburyJay,
        "WoodburyJay",
        SourceFile::Historical,
    ),
    (DefinitionId::Woodburyd, "Woodburyd", SourceFile::Historical),
    (
        DefinitionId::Colourgainfamily,
        "Colourgainfamily",
        SourceFile::Historical,
    ),
    (
        DefinitionId::Colourspan,
        "Colourspan",
        SourceFile::Historical,
    ),
    (
        DefinitionId::Colourcoordinate,
        "Colourcoordinate",
        SourceFile::Historical,
    ),
];

#[derive(Debug, Eq, PartialEq)]
pub(super) enum DecodeFault {
    Missing,
    Duplicate,
    Wrapper,
    Signature,
    Body,
}

fn mask_comments(source: &str) -> String {
    let mut bytes = source.as_bytes().to_vec();
    let mut comment = false;
    let mut preceding_slashes = 0;
    for byte in &mut bytes {
        if comment {
            if *byte == b'\n' {
                comment = false;
            } else {
                *byte = b' ';
            }
        } else if *byte == b'%' && preceding_slashes % 2 == 0 {
            *byte = b' ';
            comment = true;
        }
        if *byte == b'\\' {
            preceding_slashes += 1;
        } else {
            preceding_slashes = 0;
        }
    }
    String::from_utf8(bytes).expect("comment masking preserves UTF-8")
}

fn diagnostic_signature(signature: &str) -> Option<(u8, Vec<&'static str>)> {
    let compact: String = signature
        .chars()
        .filter(|scalar| !scalar.is_whitespace())
        .collect();
    if compact.is_empty() {
        return Some((0, vec!["none"]));
    }
    if compact.len() <= 4 && compact.bytes().all(|byte| byte == b'm') {
        return Some((u8::try_from(compact.len()).ok()?, vec!["required"]));
    }
    match compact.as_str() {
        "o" => Some((1, vec!["absent", "present-empty", "present-populated"])),
        "O{\\ell}" => Some((1, vec!["default", "present-empty", "present-populated"])),
        _ => None,
    }
}

fn diagnostic_tooling_calls(command: &str) -> &'static [(&'static str, usize)] {
    const METRIC_ONE: &[(&str, usize)] = &[
        ("\\__ftoo_var_assert:nn", 1),
        ("\\__ftoo_metric_spend:n", 1),
    ];
    const METRIC_TWO: &[(&str, usize)] = &[
        ("\\__ftoo_var_assert:nn", 2),
        ("\\__ftoo_metric_spend:n", 1),
    ];
    const VARIANCE_TWO: &[(&str, usize)] = &[("\\__ftoo_var_assert:nn", 2)];
    const QUOTED: &[(&str, usize)] = &[("\\bool_set_true:N", 1)];
    match command {
        "normGvec" | "normGcov" => METRIC_ONE,
        "ipGvec" | "ipGcov" => METRIC_TWO,
        "pairing" | "applyop" | "applycovop" => VARIANCE_TWO,
        "quoted" => QUOTED,
        _ => &[],
    }
}

fn diagnostic_used_slots(body: &ExprDraft) -> BTreeSet<u8> {
    let mut used = BTreeSet::new();
    let mut pending = vec![body];
    while let Some(node) = pending.pop() {
        match node {
            ExprDraft::Slot { index } => {
                used.insert(*index);
            }
            ExprDraft::Call { arguments, .. } => pending.extend(arguments),
            ExprDraft::Literal { .. } | ExprDraft::Text { .. } => {}
        }
    }
    used
}

fn diagnostic_key_fields(source: &str) -> Vec<&str> {
    let mut fields = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (at, scalar) in source.char_indices() {
        match scalar {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                fields.push(source[start..at].trim());
                start = at + 1;
            }
            _ => {}
        }
    }
    fields.push(source[start..].trim());
    fields
}

fn diagnostic_words(source: &str) -> Vec<Value> {
    let Ok(tokens) = ParsedAssemblyMath::diagnostic_tokens(source) else {
        return Vec::new();
    };
    let mut words = Vec::new();
    for (token, range) in tokens {
        let role = token.trim_start_matches('\\');
        if !matches!(
            role,
            "text" | "mathrm" | "operatorname" | "mathsf" | "symcal" | "mathbf" | "mathcal"
        ) {
            continue;
        }
        let after = if role == "text" {
            range.start + "\\text".len()
        } else {
            range.end
        };
        let Some((body, _)) = group(source, after) else {
            continue;
        };
        let spelling = source[body].trim();
        let shape = if spelling.contains('#') {
            "parameterized-word"
        } else if spelling.contains('\\') {
            "nested-math"
        } else if spelling.chars().all(|scalar| scalar.is_ascii_alphabetic()) {
            "literal-single-word"
        } else if spelling
            .chars()
            .all(|scalar| scalar.is_ascii_alphabetic() || scalar == ' ')
        {
            "explicit-space-sequence"
        } else {
            "punctuation-or-other"
        };
        words.push(json!({"role":role,"shape":shape,"decoded_spelling":if matches!(shape,"literal-single-word" | "explicit-space-sequence") {Some(spelling)} else {None},"source_range":[range.start,range.end]}));
    }
    words
}

pub(super) fn group(source: &str, at: usize) -> Option<(std::ops::Range<usize>, usize)> {
    let bytes = source.as_bytes();
    let mut start = at;
    while bytes.get(start).is_some_and(u8::is_ascii_whitespace) {
        start += 1;
    }
    if bytes.get(start) != Some(&b'{') {
        return None;
    }
    let mut depth = 1usize;
    let mut slash = false;
    for (index, byte) in bytes.iter().enumerate().skip(start + 1) {
        if slash {
            slash = false;
            continue;
        }
        match byte {
            b'\\' => slash = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((start + 1..index, index + 1));
                }
            }
            _ => {}
        }
    }
    None
}

pub(super) fn declaration_range(source: &str, name: &str) -> Option<std::ops::Range<usize>> {
    let masked = mask_comments(source);
    for (at, _) in masked.match_indices("\\NewDocumentCommand") {
        let after_command = at + "\\NewDocumentCommand".len();
        let Some((target, after_target)) = group(&masked, after_command) else {
            continue;
        };
        if masked[target].trim() != format!("\\{name}") {
            continue;
        }
        let end = group(&masked, after_target)
            .and_then(|(_, after_signature)| group(&masked, after_signature))
            .map_or(after_command, |(_, after_body)| after_body);
        return Some(at..end);
    }
    None
}

/// Return the retained declaration and a body parsed by the document grammar.
pub(super) fn decode(
    source: &str,
    name: &str,
    primitives: &[PrimitiveSpec],
    definitions: &[DefinitionSpec],
) -> Result<(String, ExprDraft), DecodeFault> {
    let masked = mask_comments(source);
    let mut found = None;
    for (at, _) in masked.match_indices("\\NewDocumentCommand") {
        let mut cursor = at + "\\NewDocumentCommand".len();
        let Some((target, next)) = group(&masked, cursor) else {
            continue;
        };
        if masked[target].trim() != format!("\\{name}") {
            continue;
        }
        if found.is_some() {
            return Err(DecodeFault::Duplicate);
        }
        cursor = next;
        let (signature, next) = group(&masked, cursor).ok_or(DecodeFault::Wrapper)?;
        if !masked[signature].trim().is_empty() {
            return Err(DecodeFault::Signature);
        }
        cursor = next;
        let (wrapper, end) = group(&masked, cursor).ok_or(DecodeFault::Wrapper)?;
        let content = masked[wrapper.clone()].trim();
        let prefix = "\\ensuremath";
        if !content.starts_with(prefix) {
            return Err(DecodeFault::Wrapper);
        }
        let body_at = wrapper.start
            + masked[wrapper.clone()]
                .find(prefix)
                .ok_or(DecodeFault::Wrapper)?
            + prefix.len();
        let (body, body_end) = group(&masked, body_at).ok_or(DecodeFault::Wrapper)?;
        if !masked[body_end..wrapper.end].trim().is_empty() {
            return Err(DecodeFault::Wrapper);
        }
        let parsed = parse_catalogue_body(primitives, definitions, masked[body].trim())
            .map_err(|_| DecodeFault::Body)?;
        let admitted = match parsed.draft() {
            ExprDraft::Literal { value } => {
                value.len() == 1 && value.as_bytes()[0].is_ascii_alphabetic()
            }
            ExprDraft::Call {
                callee: super::Callee::Primitive(id),
                arguments,
            } => arguments.is_empty() && id.operation().is_symbol(),
            _ => false,
        };
        if !admitted {
            return Err(DecodeFault::Body);
        }
        let declaration_end = if masked.as_bytes().get(end) == Some(&b'\n') {
            end + 1
        } else {
            end
        };
        found = Some((source[at..declaration_end].to_string(), parsed.into_draft()));
    }
    found.ok_or(DecodeFault::Missing)
}

type DecodedSpecs = (Vec<DefinitionSpec>, Vec<(DefinitionId, String)>);
pub(super) fn specs(
    source_symbols: &str,
    source_historical: &str,
    primitives: &[PrimitiveSpec],
    existing: &[DefinitionSpec],
) -> Result<DecodedSpecs, (DefinitionId, DecodeFault)> {
    let mut definitions = existing.to_vec();
    let mut declarations = Vec::new();
    for (id, stem, file) in &SYMBOLS {
        let source = match file {
            SourceFile::Symbols => source_symbols,
            SourceFile::Historical => source_historical,
        };
        let (declaration, body) = decode(source, id.token(), primitives, &definitions)
            .map_err(|fault| (id.clone(), fault))?;
        definitions.push(DefinitionSpec {
            id: id.clone(),
            token: id.token().to_owned().into(),
            stem: (*stem).into(),
            signature: Signature { arity: 0 },
            kind: DefinitionKind::Inherited { body },
        });
        declarations.push((id.clone(), declaration));
    }
    Ok((definitions, declarations))
}

// Diagnostic rows retain the original body because the caller owns the source-byte digest.
// They never enter the checked catalogue.
impl DefinitionSpec {
    #[allow(clippy::too_many_lines)] // One closure walk keeps effective sites, edges and occurrence faults together.
    /// Relate diagnostic declaration rows to actual formula tokens in captured load order.
    pub fn diagnostic_reachability(
        rows: &mut [Value],
        formulas: &mut [Value],
        source_order: &[&str],
    ) {
        fn reaches_cycle(
            index: usize,
            rows: &[Value],
            effective: &BTreeMap<&str, usize>,
            active: &mut BTreeSet<usize>,
            finished: &mut BTreeSet<usize>,
        ) -> bool {
            if active.contains(&index) {
                return true;
            }
            if finished.contains(&index) {
                return false;
            }
            active.insert(index);
            let cyclic = rows[index]["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter_map(|name| effective.get(name).copied())
                .any(|dependency| reaches_cycle(dependency, rows, effective, active, finished));
            active.remove(&index);
            finished.insert(index);
            cyclic
        }
        let descriptors: Vec<_> = rows
            .iter()
            .map(|row| {
                (
                    row["path"].as_str().unwrap_or_default().to_owned(),
                    row["line"].as_u64().unwrap_or(0),
                    row["command"].as_str().unwrap_or_default().to_owned(),
                    row["dependencies"]
                        .as_array()
                        .map_or_else(Vec::new, |deps| {
                            deps.iter()
                                .filter_map(Value::as_str)
                                .map(str::to_owned)
                                .collect()
                        }),
                )
            })
            .collect();
        let mut ordered: Vec<_> = (0..rows.len()).collect();
        ordered.sort_by_key(|index| {
            (
                source_order
                    .iter()
                    .position(|path| *path == descriptors[*index].0)
                    .unwrap_or(usize::MAX),
                descriptors[*index].1,
            )
        });
        let mut effective = BTreeMap::new();
        for index in ordered {
            let command = &descriptors[index].2;
            if !command.is_empty() {
                effective.insert(command.as_str(), index);
            }
        }
        for (index, row) in rows.iter_mut().enumerate() {
            let command = descriptors[index].2.as_str();
            let site = effective.get(command).copied();
            row["effective"] = json!(site == Some(index));
            row["effective_site"] = site.map_or(
                Value::Null,
                |site| json!({"path":descriptors[site].0,"line":descriptors[site].1}),
            );
            let candidates: Vec<_> = row["optional_states"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|state| format!("diagnostic/{command}/{state}"))
                .collect();
            row["candidate_keys"] = json!(if site == Some(index) {
                candidates
            } else {
                Vec::new()
            });
            row["reached"] = json!(false);
        }
        let primitives = super::primitives::catalogue();
        let mut known_operations: BTreeSet<String> = primitives
            .iter()
            .flat_map(|primitive| primitive.operation().host_tokens().iter().copied())
            .map(|token| token.trim_start_matches('\\').to_owned())
            .collect();
        if let Ok(definitions) = super::catalogue::try_catalogue() {
            known_operations.extend(
                definitions
                    .iter()
                    .map(|definition| definition.command().trim_start_matches('\\').to_owned()),
            );
        }
        known_operations.extend(
            [
                ";",
                "[",
                "]",
                "{",
                "}",
                "text",
                "underbrace",
                "le",
                "quad",
                "qquad",
                "ensuremath",
                "sb",
                "sp",
            ]
            .map(str::to_owned),
        );
        let mut reached = BTreeSet::new();
        for formula in formulas.iter_mut() {
            let source = formula["source"].as_str().unwrap_or_default();
            let body = source
                .strip_prefix('$')
                .and_then(|rest| rest.strip_suffix('$'))
                .unwrap_or(source);
            let mut invocations = Vec::new();
            let mut invocation_refusals = Vec::new();
            if let Ok(tokens) = ParsedAssemblyMath::diagnostic_tokens(body) {
                for (at, (token, range)) in tokens.iter().enumerate() {
                    let Some(name) = token.strip_prefix('\\') else {
                        continue;
                    };
                    let Some(&index) = effective.get(name) else {
                        continue;
                    };
                    let signature = rows[index]["signature"].as_str().unwrap_or_default();
                    let compact: String = signature
                        .chars()
                        .filter(|scalar| !scalar.is_whitespace())
                        .collect();
                    let state = if matches!(compact.as_str(), "o" | "O{\\ell}") {
                        if tokens.get(at + 1).is_some_and(|(token, _)| token == "[") {
                            if tokens.get(at + 2).is_some_and(|(token, _)| token == "]") {
                                "present-empty"
                            } else if tokens.iter().skip(at + 2).any(|(token, _)| token == "]") {
                                "present-populated"
                            } else {
                                "unclosed-optional"
                            }
                        } else if compact == "o" {
                            "absent"
                        } else {
                            "default"
                        }
                    } else {
                        "required-or-empty"
                    };
                    invocations.push(json!({"command":name,"state":state,"declaration_row":index}));
                    if signature
                        .chars()
                        .all(|scalar| scalar == 'm' || scalar.is_whitespace())
                    {
                        let mut cursor = range.end;
                        for _ in signature.chars().filter(|scalar| *scalar == 'm') {
                            if let Some((_, end)) = group(body, cursor) {
                                cursor = end;
                            } else {
                                invocation_refusals.push(json!({"command":name,"body_range":[range.start,range.end],"reason":"required argument missing"}));
                                break;
                            }
                        }
                    }
                }
            }
            formula["argument_invocations"] = json!(invocations);
            formula["invocation_refusals"] = json!(invocation_refusals);
            let mut pending: Vec<String> =
                formula["root_commands"]
                    .as_array()
                    .map_or_else(Vec::new, |commands| {
                        commands
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    });
            let mut seen = BTreeSet::new();
            let mut declarations = BTreeSet::new();
            let mut unresolved = BTreeSet::new();
            let mut contextual = BTreeSet::new();
            while let Some(command) = pending.pop() {
                if !seen.insert(command.clone()) {
                    continue;
                }
                if matches!(
                    command.as_str(),
                    "begin"
                        | "end"
                        | "label"
                        | "eqtag"
                        | "tag"
                        | "ftag"
                        | "handle"
                        | "ptg"
                        | "ftoolabel"
                        | "tagdef"
                        | "captiontag"
                        | "see"
                        | "DisplayClass"
                ) {
                    contextual.insert(command);
                } else if let Some(&index) = effective.get(command.as_str()) {
                    declarations.insert(index);
                    reached.insert(index);
                    pending.extend(descriptors[index].3.iter().cloned());
                } else if !known_operations.contains(&command) {
                    unresolved.insert(command);
                }
            }
            let blocked = declarations.iter().any(|index| {
                rows[*index]["typed_parse"] != "parsed-existing-vocabulary"
                    || rows[*index]["collision_verdict"] != "clear-against-existing-canonicals"
                    || rows[*index]["refusals"]
                        .as_array()
                        .is_some_and(|faults| !faults.is_empty())
            });
            let dependency_cycle = declarations.iter().any(|index| {
                reaches_cycle(
                    *index,
                    rows,
                    &effective,
                    &mut BTreeSet::new(),
                    &mut BTreeSet::new(),
                )
            });
            formula["transitive_declaration_rows"] = json!(declarations);
            formula["unresolved_command_classification"] = json!(unresolved);
            formula["contextual_requirements"] = json!(contextual);
            formula["declaration_closure_incomplete"] = json!(
                blocked
                    || dependency_cycle
                    || !invocation_refusals.is_empty()
                    || !unresolved.is_empty()
                    || !contextual.is_empty()
                    || formula["display"] == true
            );
            formula["dependency_cycle"] = json!(dependency_cycle);
        }
        for index in reached {
            rows[index]["reached"] = json!(true);
        }
    }
    /// Inspect inherited declarations without admitting their bodies to the catalogue.
    /// # Errors
    /// Refuses when the retained seed catalogue cannot be constructed.
    #[allow(clippy::too_many_lines)] // One declaration row keeps source shape, grammar and collision evidence together.
    pub fn diagnostic_declarations(inputs: &[(&str, &str)]) -> Result<Value, String> {
        let primitives = super::primitives::catalogue();
        let definitions = super::catalogue::try_catalogue()
            .map_err(|error| format!("retained catalogue refused: {error:?}"))?;
        let mut rows = Vec::new();
        for &(path, source) in inputs {
            let masked = mask_comments(source);
            for (family, command) in [
                ("new-document-command", "\\NewDocumentCommand"),
                ("renew-document-command", "\\RenewDocumentCommand"),
                ("declare-document-command", "\\DeclareDocumentCommand"),
                ("provide-document-command", "\\ProvideDocumentCommand"),
                ("declare-quantity", "\\DeclareQuantity"),
                ("declare-math-operator", "\\DeclareMathOperator"),
            ] {
                for (at, _) in masked.match_indices(command) {
                    let mut cursor = at + command.len();
                    let starred = family == "declare-math-operator"
                        && masked[cursor..].trim_start().starts_with('*');
                    if starred {
                        cursor = masked[cursor..]
                            .find('*')
                            .map_or(cursor, |offset| cursor + offset + 1);
                    }
                    let Some((target, next)) = group(&masked, cursor) else {
                        rows.push(json!({"path":path,"line":source[..at].bytes().filter(|byte| *byte == b'\n').count()+1,"family":family,"refusal":"target group missing"}));
                        continue;
                    };
                    let command_name = masked[target].trim().trim_start_matches('\\').to_owned();
                    let mut cursor = next;
                    let mut fields = Vec::new();
                    let mut field_ranges = Vec::new();
                    let field_count = match family {
                        "declare-quantity" => 3,
                        "declare-math-operator" => 1,
                        _ => 2,
                    };
                    for _ in 0..field_count {
                        let Some((field, next)) = group(&masked, cursor) else {
                            break;
                        };
                        fields.push(masked[field.clone()].trim().to_owned());
                        field_ranges.push(field);
                        cursor = next;
                    }
                    let line = source[..at].bytes().filter(|byte| *byte == b'\n').count() + 1;
                    let signature = if family == "declare-math-operator" {
                        String::new()
                    } else {
                        fields.first().cloned().unwrap_or_default()
                    };
                    let body = fields.last().cloned().unwrap_or_default();
                    let source_body = field_ranges
                        .last()
                        .map(|range| source[range.clone()].to_owned());
                    let checking_interfaces: Vec<_> = [
                        "\\__ftoo_metric_spend:n", "\\__ftoo_var_assert:nn", "\\mode_if_math:TF",
                        "\\IfValueT", "\\IfBooleanTF", "\\quoted", "\\reach",
                        "\\bool_set_true:N",
                    ].into_iter().flat_map(|name| {
                        let start = field_ranges.last().map_or(0, |range| range.start);
                        source_body.as_deref().into_iter().flat_map(move |body| body.match_indices(name).map(move |(offset, _)| {
                            json!({"command":name,"line":source[..start+offset].bytes().filter(|byte| *byte == b'\n').count()+1})
                        }))
                    }).collect();
                    let positions = super::catalogue::declaration_positions(source, &command_name);
                    let effective = positions.last().copied() == Some(at);
                    let regime = if path.ends_with("ftoo_symbols.tex")
                        || path.ends_with("ftoo_symbols_historical.tex")
                    {
                        let prefix = &masked[..at];
                        if prefix.rfind("\\ExplSyntaxOn") > prefix.rfind("\\ExplSyntaxOff") {
                            "expl3"
                        } else {
                            "ordinary"
                        }
                    } else if [
                        "macros_overlap.tex",
                        "ftoo_typed_tools.tex",
                        "ftoo_registers.tex",
                    ]
                    .iter()
                    .any(|name| path.ends_with(name))
                    {
                        "expl3-loader"
                    } else {
                        "ordinary"
                    };
                    let token_result = ParsedAssemblyMath::diagnostic_tokens_in_regime(
                        &body,
                        regime != "ordinary",
                    );
                    let dependencies: BTreeSet<_> = token_result.as_ref().map_or_else(
                        |_| BTreeSet::new(),
                        |tokens| {
                            tokens
                                .iter()
                                .filter_map(|(token, _)| {
                                    token.strip_prefix('\\').map(str::to_owned)
                                })
                                .collect()
                        },
                    );
                    let command_sites: Vec<_> = token_result.as_ref().map_or_else(
                        |_| Vec::new(),
                        |tokens| tokens.iter().filter(|(token, _)| token.starts_with('\\')).map(|(token, range)| json!({"command":token,"body_range":[range.start,range.end]})).collect(),
                    );
                    let visual = if family.ends_with("document-command") {
                        let wrapped = body.strip_prefix("\\ensuremath").and_then(|rest| {
                            group(rest, 0).and_then(|(range, end)| {
                                rest[end..]
                                    .trim()
                                    .is_empty()
                                    .then(|| rest[range].trim().to_owned())
                            })
                        });
                        wrapped.or_else(|| {
                            matches!(command_name.as_str(), "edgeto" | "pairindex")
                                .then(|| body.clone())
                        })
                    } else if matches!(family, "declare-quantity" | "declare-math-operator") {
                        Some(body.clone())
                    } else {
                        None
                    };
                    let signature_shape = match family {
                        "new-document-command"
                        | "renew-document-command"
                        | "declare-document-command"
                        | "provide-document-command" => diagnostic_signature(&signature),
                        "declare-quantity" => signature
                            .parse::<u8>()
                            .ok()
                            .filter(|arity| *arity <= 4)
                            .map(|arity| (arity, vec!["required"])),
                        _ => None,
                    };
                    let typed = visual.as_deref().and_then(|visual| {
                        if family == "declare-math-operator" {
                            Some(
                                parse_catalogue_body(&primitives, &definitions, visual)
                                    .map_err(Box::new),
                            )
                        } else {
                            signature_shape.as_ref().map(|(arity, _)| {
                                ParsedAssemblyMath::diagnostic_template(
                                    &primitives,
                                    &definitions,
                                    visual,
                                    *arity,
                                )
                                .map_err(Box::new)
                            })
                        }
                    });
                    let used_slots = typed
                        .as_ref()
                        .and_then(|result| result.as_ref().ok())
                        .map(|parsed| diagnostic_used_slots(parsed.draft()));
                    let typed_result = match &typed {
                        Some(Ok(_)) => "parsed-existing-vocabulary",
                        Some(Err(_)) => "unresolved-typed-body",
                        None => "unresolved-wrapper-or-signature",
                    };
                    let typed_fault = typed.as_ref().and_then(|result| result.as_ref().err())
                        .map(|failure| json!({"body_range":[failure.0.start,failure.0.end],"reason":format!("{:?}",failure.1)}));
                    let collision =
                        typed
                            .as_ref()
                            .and_then(|result| result.as_ref().ok())
                            .map(|parsed| {
                                let arity = signature_shape.as_ref().map_or_else(
                                    || {
                                        if family == "declare-quantity" {
                                            signature.parse::<u8>().unwrap_or(0)
                                        } else {
                                            0
                                        }
                                    },
                                    |(arity, _)| *arity,
                                );
                                super::catalogue::diagnostic_collisions(
                                    parsed.draft(),
                                    arity,
                                    &definitions,
                                )
                            });
                    let (collision_verdict, collision_witnesses) = match collision {
                        Some(Ok(witnesses)) if witnesses.is_empty() => ("clear-against-existing-canonicals", Vec::new()),
                        Some(Ok(witnesses)) => ("conflict", witnesses.into_iter().map(|(id, bindings)| {
                            json!({"canonical":id.token(),"bindings":bindings.into_iter().map(|(index, tree)| json!({"slot":index,"tree":format!("{tree:?}")})).collect::<Vec<_>>()})
                        }).collect()),
                        _ => ("unresolved", Vec::new()),
                    };
                    let mut refusals = Vec::new();
                    if fields.len() != field_count {
                        refusals.push("declaration fields missing");
                    }
                    if token_result.is_err() {
                        refusals.push("shared lexer refused body");
                    }
                    if typed_result != "parsed-existing-vocabulary" {
                        refusals.push(typed_result);
                    }
                    if family.ends_with("document-command") && signature_shape.is_none() {
                        refusals.push("signature shape unresolved");
                    }
                    if signature_shape
                        .as_ref()
                        .is_some_and(|(_, states)| states.len() > 1)
                    {
                        refusals.push("optional-state variants unresolved");
                    }
                    if regime == "ordinary" && body.contains("\\__") {
                        refusals.push("command spelling requires expl3 token regime");
                    }
                    if family == "declare-quantity" {
                        refusals.push("quantity checking semantics unresolved");
                        let mut keys = BTreeSet::new();
                        for field in fields
                            .get(1)
                            .into_iter()
                            .flat_map(|value| diagnostic_key_fields(value))
                        {
                            let key = field.split_once('=').map_or(field, |(key, _)| key.trim());
                            if !matches!(
                                key,
                                "dim"
                                    | "variance"
                                    | "spends"
                                    | "alias-of"
                                    | "alias-why"
                                    | "branches"
                                    | "forbidden-under"
                                    | "dynamics-forbidden-under"
                            ) {
                                refusals.push("unknown quantity key");
                            }
                            if !keys.insert(key) {
                                refusals.push("duplicate quantity key");
                            }
                        }
                    }
                    if family == "declare-math-operator" {
                        refusals.push("operator word role unresolved");
                        if starred {
                            refusals.push("operator limits behavior unresolved");
                        }
                    }
                    let tooling_requirements = if path.ends_with("ftoo_typed_tools.tex") {
                        diagnostic_tooling_calls(&command_name)
                    } else {
                        &[]
                    };
                    let missing_tooling_calls: Vec<_> = tooling_requirements
                        .iter()
                        .filter_map(|(required, count)| {
                            let actual = token_result
                                .as_ref()
                                .ok()?
                                .iter()
                                .filter(|(token, _)| token.as_str() == *required)
                                .count();
                            (actual < *count).then(
                                || json!({"command":required,"required":count,"observed":actual}),
                            )
                        })
                        .collect();
                    if !missing_tooling_calls.is_empty() {
                        refusals.push("required checking call missing");
                    }
                    if let (Some((arity, _)), Some(used)) = (&signature_shape, &used_slots)
                        && (0..*arity).any(|index| !used.contains(&index))
                    {
                        refusals.push("unused formal parameter");
                    }
                    if !checking_interfaces.is_empty() {
                        refusals.push("checking or conditional edge unresolved");
                    }
                    let fault_inventory_complete = token_result.is_ok()
                        && typed_result == "parsed-existing-vocabulary"
                        && refusals.is_empty();
                    rows.push(json!({
                        "path":path,"line":line,"family":family,"command":command_name,
                        "signature":signature,"starred":starred,"token_regime":regime,
                        "optional_states":signature_shape.as_ref().map(|(_, states)| states),
                        "formal_slots_used":used_slots,
                        "effective":effective,"shadow_sites":positions.len(),
                        "body":source_body,"visual":visual,"declaration_bytes":[at,cursor],"dependencies":dependencies,
                        "command_sites":command_sites,
                        "checking_interfaces":checking_interfaces,
                        "tooling_required_calls":tooling_requirements,
                        "tooling_missing_calls":missing_tooling_calls,
                        "words":diagnostic_words(&body),
                        "typed_parse":typed_result,"collision_verdict":collision_verdict,
                        "typed_fault":typed_fault,
                        "collision_witnesses":collision_witnesses,"refusals":refusals,
                        "fault_inventory_complete":fault_inventory_complete
                    }));
                }
            }
        }
        let mut counts = BTreeMap::new();
        for row in &rows {
            let family = row["family"].as_str().unwrap_or("unknown");
            *counts.entry(family.to_owned()).or_insert(0usize) += 1;
        }
        Ok(json!({"declarations":rows,"family_counts":counts}))
    }

    /// Inspect authored formula bodies without changing expression admission.
    /// # Errors
    /// Refuses when the retained seed catalogue cannot be constructed.
    pub fn diagnostic_formulas(formulas: &[(&str, usize, &str)]) -> Result<Value, String> {
        let primitives = super::primitives::catalogue();
        let definitions = super::catalogue::try_catalogue()
            .map_err(|error| format!("retained catalogue refused: {error:?}"))?;
        let mut rows = Vec::with_capacity(formulas.len());
        let mut parsed = 0usize;
        for &(path, line, source) in formulas {
            let display = source.starts_with("\\begin{") || source.starts_with("\\[");
            let body = source
                .strip_prefix('$')
                .and_then(|rest| rest.strip_suffix('$'))
                .unwrap_or(source);
            let tokens = ParsedAssemblyMath::diagnostic_tokens(body);
            let roots: BTreeSet<_> = tokens.as_ref().map_or_else(
                |_| BTreeSet::new(),
                |tokens| {
                    tokens
                        .iter()
                        .filter_map(|(token, _)| token.strip_prefix('\\').map(str::to_owned))
                        .collect()
                },
            );
            let command_sites: Vec<_> = tokens.as_ref().map_or_else(
                |_| Vec::new(),
                |tokens| tokens.iter().filter(|(token, _)| token.starts_with('\\')).map(|(token, range)| json!({"command":token,"body_range":[range.start,range.end]})).collect(),
            );
            let typed = (!display).then(|| {
                ParsedAssemblyMath::diagnostic_source(&primitives, &definitions, body)
                    .map_err(Box::new)
            });
            if typed.as_ref().is_some_and(Result::is_ok) {
                parsed += 1;
            }
            rows.push(json!({
                "path":path,"line":line,"source":source,"display":display,
                "root_commands":roots,"command_sites":command_sites,"shared_lexer":if tokens.is_ok() {"parsed"} else {"refused"},
                "words":diagnostic_words(body),
                "existing_typed_vocabulary":if typed.as_ref().is_some_and(Result::is_ok) {"parsed"} else {"unresolved"},
                "typed_fault":typed.as_ref().and_then(|result| result.as_ref().err()).map(|failure| json!({"body_range":[failure.0.start,failure.0.end],"reason":format!("{:?}",failure.1)})),
                "body_export_status":if display {"unavailable-display-container"} else {"inline-body"},
                "diagnostic_script_aliases":if body.contains("\\sb") || body.contains("\\sp") {"sb-sp-to-existing-scripts"} else {"none"},
                "fault_inventory_complete":tokens.is_ok() && typed.as_ref().is_some_and(Result::is_ok),
                "collision":"unmeasured","strict_expansion":"unmeasured",
                "would_pass_checked_mathematics":false
            }));
        }
        Ok(json!({"formulas":rows,"existing_typed_vocabulary_parsed":parsed}))
    }
}
