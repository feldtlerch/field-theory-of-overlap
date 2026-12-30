//! Decoded single-symbol inherited declarations.
use super::{
    Callee, CandidateKey, DefinitionId, DefinitionKind, DefinitionSpec, ExprDraft,
    GeneratedDefinitionId, PrimitiveSpec, Signature,
};
use crate::assembly::ParsedAssemblyMath;
use crate::assembly::parse_catalogue_body;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// Shared checking projection for grant admission and native support (ADR 082).
/// Only the ledger reads the trades and site fields. It owns the generated anchor.
#[must_use]
pub fn native_register_sections(registers: &str) -> Option<(String, &str)> {
    const POST: &str = r"\PostConstant[generate]{c:nu}{ \Wnode{i}[-1] \Time[-1] }";
    if registers != crate::INHERITED_SOURCE_FILES[2].1 || registers.matches("{c:nu}").count() != 1 {
        return None;
    }
    let (declarations, _) = registers.split_once("\\PostEvidence")?;
    let (prefix, omitted) = declarations.split_once(POST)?;
    let (_, suffix) = omitted.split_once(r"\DeclareMetricPair{Gstar}")?;
    Some((format!("{prefix}{POST}{{}}{{}}\n\n"), suffix))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedSourceEvidence {
    pub path: String,
    pub bytes: Range<usize>,
    pub body: String,
    pub signature: String,
    pub variant: String,
    pub checking_interfaces: Vec<String>,
    pub invocation_shape: InvocationShape,
}

type CandidateSpecs = (
    Vec<DefinitionSpec>,
    Vec<DefinitionId>,
    BTreeMap<DefinitionId, GeneratedSourceEvidence>,
);

// Compare checking order separately from the visible expression. Generic calls
// still have no catalogue entry: only the bounded corpus profiles own these effects.
fn compared_scopes(typed: &str, macros: &str) -> bool {
    let interfaces = [
        r"\cs_new_protected:Npn \__ftoo_const:nnnnnn #1#2#3#4#5#6
  {
    \prop_if_in:NnT \g__ftoo_const_status_prop {#1}
      { \msg_error:nnn { ftoo } { const-redeclared } {#1} }
    \clist_if_in:nnF { existing , generate } {#6}
      { \msg_error:nnn { ftoo } { bad-anchor } {#1} }
    \prop_gput:Nnn \g__ftoo_const_status_prop {#1} {#2}
    \prop_gput:Nnn \g__ftoo_const_dim_prop    {#1} {#3}
    \prop_gput:Nnn \g__ftoo_const_trades_prop {#1} {#4}
    \prop_gput:Nnn \g__ftoo_const_site_prop   {#1} {#5}
    \prop_gput:Nnn \g__ftoo_const_anchor_prop {#1} {#6}
    \seq_gput_right:Nn \g__ftoo_const_order_seq {#1}
  }

\NewDocumentCommand{\PostConstant}{O{existing} m m m m}
  { \__ftoo_const:nnnnnn {#2} {posted} {#3} {#4} {#5} {#1} }",
        r"\cs_new_protected:Npn \ftoo_spend:nn #1#2
  { \__ftoo_spend_aux:en { \tl_to_str:n {#1} } {#2} }
\cs_new_protected:Npn \__ftoo_spend_aux:nn #1#2
  {
    \bool_if:NF \l__ftoo_quote_bool
      {
        \clist_if_in:NnF \l__ftoo_define_mask_clist {#1}
          {
            \clist_if_in:NnTF \l__ftoo_grant_mask_clist {#1}
              { \seq_gput_right:Nn \g__ftoo_grantlog_seq {#1} }
              { \seq_gput_right:Nn \g__ftoo_spendlog_seq {#1} }
          }
      }
  }
\cs_generate_variant:Nn \__ftoo_spend_aux:nn { en }",
        r"\NewDocumentCommand{\quoted}{m}
  {
    \group_begin:
    \bool_set_true:N \l__ftoo_quote_bool
    \bool_if:NTF \g__ftoo_showquotes_bool
      {
        \mode_if_math:TF
          { \text{ \colorbox{black!8}{ $ #1 $ } } }
          { \colorbox{black!8}{#1} }
      }
      { #1 }
    \group_end:
  }",
        r"\NewDocumentEnvironment{granting}{ O{} m }
  {
    \clist_map_inline:nn {#2}
      { \prop_if_in:NeF \g__ftoo_const_status_prop { \tl_to_str:n {##1} }
          { \msg_error:nnn {ftoo}{unknown-spend}{##1} } }
    \clist_map_inline:nn {#2}
      { \clist_put_right:Ne \l__ftoo_grant_mask_clist { \tl_to_str:n {##1} } }
    \textnormal{(granting~ \clist_map_inline:nn {#2} { \ftoo_tagfont_ref:n {##1}~ }
      \tl_if_blank:nF {#1} { ---~#1~ } )}
  }
  { }",
        r"\NewDocumentCommand{\proptoconst}{m}
  {
    \prop_get:NnNTF \g__ftoo_const_status_prop {#1} \l__ftoo_scratch_tl
      {
        \str_case:VnF \l__ftoo_scratch_tl
          {
            {posted} { \ensuremath{ \mathrel{\propto}\sb{ \text{\tiny\ftoo_tagfont:n{#1}} } } }
            {held}   { \ensuremath{ \mathrel{\propto}\sb{ \text{\tiny\ftoo_tagfont_ref:n{#1}} } } }
            {open}   { \ensuremath{ \mathrel{\propto}\sb{ \text{\tiny\ftoo_tagfont_ref:n{#1}}\sp{?} } } }
          }
          { \msg_error:nnn { ftoo } { corrupt-status } {#1} }
        \ftoo_spend:nn {#1} { proptoconst }
      }
      { \msg_error:nnn { ftoo } { unposted-loan } {#1} }
  }",
    ];
    let mut tail = typed;
    for interface in interfaces {
        if !super::catalogue::source_matches(typed, interface) {
            return false;
        }
        let Some((_, rest)) = tail.split_once(interface) else {
            return false;
        };
        tail = rest;
    }
    super::catalogue::source_matches(
        macros,
        r"\cs_new_protected:Npn \ftoo_tagfont:n     #1 { \text{\small\textsc{#1}} }
\cs_new_protected:Npn \ftoo_tagfont_ref:n #1 { \text{\small\textsc{\textit{#1}}} }",
    )
}

const TYPED_REDECLARATIONS: &str = "\\cs_undefine:N \\normGvec\n\\cs_undefine:N \\normGcov\n\\cs_undefine:N \\ipGvec\n\\cs_undefine:N \\ipGcov\n\\cs_undefine:N \\pairing";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OptionalState {
    Absent,
    Default,
    PresentPopulated,
    PresentEmpty,
}

impl OptionalState {
    fn token(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::Default => "default",
            Self::PresentPopulated => "present-populated",
            Self::PresentEmpty => "present-empty",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OptionalPolicy {
    NoDefault,
    EllDefault,
}

impl OptionalPolicy {
    fn from_signature(signature: &str) -> Option<Self> {
        match signature {
            "o" => Some(Self::NoDefault),
            "O{\\ell}" => Some(Self::EllDefault),
            _ => None,
        }
    }
    fn admitted(self) -> [OptionalState; 2] {
        match self {
            Self::NoDefault => [OptionalState::Absent, OptionalState::PresentPopulated],
            Self::EllDefault => [OptionalState::Default, OptionalState::PresentPopulated],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InvocationShape {
    Ordinary,
    PostfixReceiver,
}

/// Decode all selected keys from captured effective declarations before checking bodies.
/// The expected list is supplied separately from the decoded rows; an omitted row refuses.
#[allow(clippy::too_many_lines)] // Source pairing, optional states and shared body parsing form one closed admission.
pub(super) fn candidate_specs(
    captured: &[(&str, &str)],
    expected: &[CandidateKey],
    primitives: &[PrimitiveSpec],
) -> Result<CandidateSpecs, String> {
    let production_paths = [
        "data/ftoo_symbols.tex",
        "data/ftoo_symbols_historical.tex",
        "macros_overlap.tex",
        "ftoo_typed_tools.tex",
        "data/ftoo_registers.tex",
    ];
    if captured
        .iter()
        .any(|(path, _)| production_paths.contains(path))
    {
        if captured.iter().map(|(path, _)| *path).collect::<Vec<_>>() != production_paths {
            return Err("generated source load order changed".into());
        }
        let typed = captured[3].1;
        for name in ["proptoconst", "quoted", "PostConstant"] {
            for &(path, source) in captured {
                let count = super::catalogue::declaration_positions(source, name).len();
                if count != usize::from(path == "ftoo_typed_tools.tex") {
                    return Err(format!("changed checking declaration for {name} in {path}"));
                }
            }
        }
        for &(path, source) in captured {
            let clean = super::catalogue::uncommented(source);
            let environments = clean
                .split("DocumentEnvironment")
                .skip(1)
                .filter(|tail| tail.trim_start().starts_with("{granting}"))
                .count();
            if environments != usize::from(path == production_paths[3]) {
                return Err(format!("changed granting declaration in {path}"));
            }
            // The generated variant has no declaration of its own.
            let variant = "__ftoo_spend_aux:en";
            if !super::catalogue::declaration_positions(source, variant).is_empty() {
                return Err(format!("changed checking helper {variant} in {path}"));
            }
            for (name, owner) in [
                ("ftoo_spend:nn", production_paths[3]),
                ("__ftoo_spend_aux:nn", production_paths[3]),
                ("__ftoo_const:nnnnnn", production_paths[3]),
                ("ftoo_tagfont:n", production_paths[2]),
                ("ftoo_tagfont_ref:n", production_paths[2]),
            ] {
                let declarations = clean
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .windows(2)
                    .filter(|pair| {
                        pair[0] == r"\cs_new_protected:Npn"
                            && pair[1].strip_prefix('\\') == Some(name)
                    })
                    .count();
                if declarations != usize::from(path == owner)
                    || !super::catalogue::declaration_positions(source, name).is_empty()
                {
                    return Err(format!("changed checking helper {name} in {path}"));
                }
            }
        }
        if !compared_scopes(typed, captured[2].1) {
            return Err("constant or quote checking interface changed".into());
        }
        let Some(at) = typed.find(TYPED_REDECLARATIONS) else {
            return Err("typed redeclarations changed".into());
        };
        let replacements = ["normGvec", "normGcov", "ipGvec", "ipGcov", "pairing"];
        let mut tail = &typed[at + TYPED_REDECLARATIONS.len()..];
        let ordered = replacements.iter().all(|name| {
            let needle = format!("\\NewDocumentCommand{{\\{name}}}");
            if let Some(position) = tail.find(&needle) {
                tail = &tail[position + needle.len()..];
                true
            } else {
                false
            }
        });
        if typed.matches("\\cs_undefine:N").count() != 5 || !ordered {
            return Err("typed redeclarations changed".into());
        }
    }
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
    let frozen_keys = production_keys();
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
                        if row["family"] == "declare-quantity" {
                            text.parse::<usize>()
                                .ok()
                                .filter(|arity| *arity <= 4)
                                .is_some_and(|arity| "m".repeat(arity) == key.signature)
                        } else {
                            text.chars()
                                .filter(|ch| !ch.is_whitespace())
                                .collect::<String>()
                                == key.signature
                        }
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
        if !states.iter().any(|state| {
            state.as_str() == Some(key.variant.as_str())
                || (key.signature.is_empty()
                    && key.variant == "required"
                    && state.as_str() == Some("none"))
        }) {
            return Err(format!(
                "optional variant unresolved: {} / {}",
                key.command, key.variant
            ));
        }
        let source_states: BTreeSet<_> = states.iter().filter_map(Value::as_str).collect();
        let expected_states: BTreeSet<_> = expected
            .iter()
            .filter(|other| other.command == key.command)
            .map(|other| {
                if other.signature.is_empty() && other.variant == "none" {
                    "required"
                } else {
                    other.variant.as_str()
                }
            })
            .collect();
        let normalized_source_states: BTreeSet<_> = source_states
            .iter()
            .map(|state| {
                if key.signature.is_empty() && *state == "none" {
                    "required"
                } else {
                    *state
                }
            })
            .collect();
        let admitted_states: BTreeSet<_> = OptionalPolicy::from_signature(&key.signature)
            .map_or_else(
                || normalized_source_states.clone(),
                |policy| {
                    policy
                        .admitted()
                        .into_iter()
                        .map(OptionalState::token)
                        .collect()
                },
            );
        let accounted_states: BTreeSet<_> = OptionalPolicy::from_signature(&key.signature)
            .map_or_else(
                || admitted_states.clone(),
                |_| {
                    admitted_states
                        .union(&BTreeSet::from([OptionalState::PresentEmpty.token()]))
                        .copied()
                        .collect()
                },
            );
        if normalized_source_states != accounted_states || admitted_states != expected_states {
            return Err(format!(
                "missing or extra optional variant: {}",
                key.command
            ));
        }
        let recognized_optional_test = OptionalPolicy::from_signature(&key.signature)
            == Some(OptionalPolicy::NoDefault)
            && row["checking_interfaces"].as_array().is_some_and(|items| {
                !items.is_empty() && items.iter().all(|item| item["command"] == "\\IfValueT")
            });
        let recognized_checked_prefix = row["body"]
            .as_str()
            .is_some_and(|body| compared_checked_visual(&key.command, body).is_some());
        let recognized_quantity = row["family"] == "declare-quantity"
            && frozen_keys.iter().any(|frozen| {
                frozen.command == key.command
                    && frozen.signature == key.signature
                    && frozen.source_path == key.source_path
                    && frozen.source_declaration == key.source_declaration
            });
        if row["checking_interfaces"].as_array().is_some_and(|items| {
            !items.is_empty() && !recognized_optional_test && !recognized_checked_prefix
        }) {
            return Err(format!("checking interface unresolved: {}", key.command));
        }
        if let Some(fault) = row["refusals"].as_array().and_then(|items| {
            items.iter().find_map(|item| {
                let text = item.as_str()?;
                (text != "unresolved-typed-body"
                    && text != "optional-state variants unresolved"
                    && !(recognized_optional_test
                        && text == "checking or conditional edge unresolved")
                    && !(recognized_checked_prefix
                        && text == "checking or conditional edge unresolved")
                    && !(recognized_quantity && text == "quantity checking semantics unresolved"))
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
        let (mut visual, mut arity) =
            lower_optional_visual(visual, &key.signature, &key.variant, signature.0)?;
        if row["family"] == "declare-math-operator" {
            visual = if row["starred"] == true {
                format!("\\operatorname*{{{visual}}}")
            } else {
                format!("\\operatorname{{{visual}}}")
            };
        }
        let invocation_shape = if key.command == "transpose" {
            if !key.signature.is_empty() || visual != "\\sp{\\mathsf{T}}" {
                return Err("transpose source modifier changed".into());
            }
            visual = format!("#1{visual}");
            arity = 1;
            InvocationShape::PostfixReceiver
        } else {
            InvocationShape::Ordinary
        };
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
                invocation_shape,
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
    for id in &ids {
        let arity = definitions
            .iter()
            .find(|definition| definition.id == *id)
            .ok_or("generated definition missing")?
            .signature
            .arity;
        let slots: Vec<_> = (0..arity).map(|index| ExprDraft::Slot { index }).collect();
        let call = ExprDraft::Call {
            callee: Callee::Definition(id.clone()),
            arguments: slots.clone(),
        };
        if let Some(expanded) =
            super::catalogue::fully_expanded(&call, &definitions, &slots, &mut 128)
            && !fonts_are_single_atoms(&expanded)
        {
            return Err(format!(
                "font argument after substitution refused: {}",
                id.token()
            ));
        }
    }
    if captured.iter().any(|(path, bytes)| {
        *path == production_paths[4] && native_register_sections(bytes).is_none()
    }) {
        return Err("constant projection changed".into());
    }
    Ok((definitions, ids.into_iter().collect(), evidence))
}

fn fonts_are_single_atoms(expr: &ExprDraft) -> bool {
    let mut pending = vec![expr];
    while let Some(node) = pending.pop() {
        if let ExprDraft::Call { callee, arguments } = node {
            if matches!(callee, Callee::Primitive(id) if id.operation().font_role().is_some())
                && !matches!(&arguments[0], ExprDraft::Literal { value } if value.len() == 1 && value.as_bytes()[0].is_ascii_alphanumeric())
                && !matches!(&arguments[0], ExprDraft::Slot { .. })
            {
                return false;
            }
            pending.extend(arguments);
        }
    }
    true
}

pub(super) fn lower_optional_visual(
    visual: &str,
    signature: &str,
    variant: &str,
    arity: u8,
) -> Result<(String, u8), String> {
    let Some(policy) = OptionalPolicy::from_signature(signature) else {
        return (variant == "required" || (signature.is_empty() && variant == "none"))
            .then(|| (visual.into(), arity))
            .ok_or_else(|| format!("required variant unresolved: {signature} / {variant}"));
    };
    if variant == OptionalState::PresentEmpty.token() {
        return Err("present-empty optional argument refuses".into());
    }
    if !policy
        .admitted()
        .iter()
        .any(|state| state.token() == variant)
    {
        return Err(format!(
            "optional variant unresolved: {signature} / {variant}"
        ));
    }
    match policy {
        OptionalPolicy::NoDefault => {
            let marker = "\\IfValueT";
            let at = visual.find(marker).ok_or("optional conditional missing")?;
            let (formal, after_formal) =
                group(visual, at + marker.len()).ok_or("optional formal test missing")?;
            if &visual[formal] != "#1" {
                return Err("optional formal test changed".into());
            }
            let (branch, after_branch) =
                group(visual, after_formal).ok_or("optional branch missing")?;
            if visual[after_branch..].contains(marker) || visual[..at].contains("#1") {
                return Err("optional conditional shape changed".into());
            }
            let retained = if variant == OptionalState::PresentPopulated.token() {
                &visual[branch]
            } else {
                ""
            };
            Ok((
                format!("{}{}{}", &visual[..at], retained, &visual[after_branch..]),
                u8::from(variant == OptionalState::PresentPopulated.token()),
            ))
        }
        OptionalPolicy::EllDefault => {
            if !visual.contains("#1") || visual.contains("\\IfValueT") {
                return Err("optional default body changed".into());
            }
            if variant == OptionalState::Default.token() {
                Ok((visual.replace("#1", "\\ell"), 0))
            } else {
                Ok((visual.into(), 1))
            }
        }
    }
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

fn compared_checked_visual(command: &str, body: &str) -> Option<String> {
    let checks: &[(&str, &[&str])] = match command {
        "normGvec" => &[
            ("\\__ftoo_var_assert:nn", &["#1", "vector"]),
            ("\\__ftoo_metric_spend:n", &["normGvec"]),
        ],
        "normGcov" => &[
            ("\\__ftoo_var_assert:nn", &["#1", "covector"]),
            ("\\__ftoo_metric_spend:n", &["normGcov"]),
        ],
        "ipGvec" => &[
            ("\\__ftoo_var_assert:nn", &["#1", "vector"]),
            ("\\__ftoo_var_assert:nn", &["#2", "vector"]),
            ("\\__ftoo_metric_spend:n", &["ipGvec"]),
        ],
        "ipGcov" => &[
            ("\\__ftoo_var_assert:nn", &["#1", "covector"]),
            ("\\__ftoo_var_assert:nn", &["#2", "covector"]),
            ("\\__ftoo_metric_spend:n", &["ipGcov"]),
        ],
        "pairing" => &[
            ("\\__ftoo_var_assert:nn", &["#1", "covector"]),
            ("\\__ftoo_var_assert:nn", &["#2", "vector"]),
        ],
        "applyop" => &[
            ("\\__ftoo_var_assert:nn", &["#1", "operator"]),
            ("\\__ftoo_var_assert:nn", &["#2", "vector"]),
        ],
        "applycovop" => &[
            ("\\__ftoo_var_assert:nn", &["#1", "covector"]),
            ("\\__ftoo_var_assert:nn", &["#2", "operator"]),
        ],
        _ => return None,
    };
    let mut at = 0;
    for (name, arguments) in checks {
        at += body[at..].len() - body[at..].trim_start().len();
        if !body[at..].starts_with(name) {
            return None;
        }
        at += name.len();
        for expected in *arguments {
            let (argument, after) = group(body, at)?;
            if body[argument].trim() != *expected {
                return None;
            }
            at = after;
        }
    }
    at += body[at..].len() - body[at..].trim_start().len();
    if command == "applyop" || command == "applycovop" {
        return (body[at..].trim() == "#1\\,#2").then(|| "#1\\,#2".into());
    }
    if !body[at..].starts_with("\\ensuremath") {
        return None;
    }
    let (visual, after) = group(body, at + "\\ensuremath".len())?;
    body[after..]
        .trim()
        .is_empty()
        .then(|| body[visual].trim().into())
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
                        wrapped
                            .or_else(|| compared_checked_visual(&command_name, &body))
                            .or_else(|| {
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
                        "declare-math-operator" => Some((0, vec!["required"])),
                        _ => None,
                    };
                    let typed = visual.as_deref().and_then(|visual| {
                        if family == "declare-math-operator" {
                            let expected = match command_name.as_str() {
                                "reach" => Some(("reach", false)),
                                "colour" => Some(("colour", false)),
                                "info" => Some(("info", false)),
                                "verdict" => Some(("verdict", false)),
                                "report" => Some(("report", false)),
                                "diag" => Some(("diag", false)),
                                "rank" => Some(("rank", false)),
                                "col" => Some(("col", false)),
                                "imageop" => Some(("im", false)),
                                "argmax" => Some(("arg\\,max", true)),
                                "argmin" => Some(("arg\\,min", true)),
                                _ => None,
                            };
                            expected.and_then(|(word, limits)| {
                                (visual == word && starred == limits).then(|| {
                                    let source = if starred {
                                        format!("\\operatorname*{{{word}}}")
                                    } else {
                                        format!("\\operatorname{{{word}}}")
                                    };
                                    parse_catalogue_body(&primitives, &definitions, &source)
                                        .map_err(Box::new)
                                })
                            })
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
                    if family == "declare-math-operator"
                        && typed_result != "parsed-existing-vocabulary"
                    {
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
#[allow(clippy::too_many_lines)]
pub(super) fn production_keys() -> Vec<CandidateKey> {
    vec![
        CandidateKey { command: "edgeto".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\edgeto }\n  { m m }\n  {\n    #1\\!\\to\\!#2\n  }".into() },
        CandidateKey { command: "currencyto".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\currencyto }\n  { m m }\n  {\n    \\ensuremath{#1\\!\\leftarrow\\!#2}\n  }".into() },
        CandidateKey { command: "pairindex".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\pairindex }\n  { m m }\n  {\n    #1#2\n  }".into() },
        CandidateKey { command: "tripleindex".into(), signature: "mmm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\tripleindex }\n  { m m m }\n  {\n    \\ensuremath{#1#2#3}\n  }".into() },
        CandidateKey { command: "positivepart".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\positivepart }\n  { m }\n  {\n    \\ensuremath{\\left(#1\\right)\\sb{+}}\n  }".into() },
        CandidateKey { command: "transpose".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\transpose }\n  {  }\n  {\n    \\ensuremath{\\sp{\\mathsf{T}}}\n  }".into() },
        CandidateKey { command: "standingalignment".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\standingalignment }\n  { m m }\n  {\n    \\ensuremath{\\sigma\\sb{\\edgeto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "comov".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\comov }\n  { m m }\n  {\n    \\ensuremath{S\\sb{\\edgeto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "caringcovector".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\caringcovector }\n  { m m }\n  {\n    \\ensuremath{\\mathbf{m}\\sb{\\pairindex{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "ip".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\ip }\n  { m m }\n  {\n    \\ensuremath{\\langle #1 , #2 \\rangle}\n  }".into() },
        CandidateKey { command: "willright".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willright }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{right}}}\n  }".into() },
        CandidateKey { command: "willrotate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willrotate }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{rot}}}\n  }".into() },
        CandidateKey { command: "willdeepen".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willdeepen }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{deep}}}\n  }".into() },
        CandidateKey { command: "nuconv".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\nuconv }\n  { m }\n  {\n    \\ensuremath{\\nu\\sb{#1}}\n  }".into() },
        CandidateKey { command: "framepull".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\framepull }\n  {  }\n  {\n    \\ensuremath{\\dot{\\sigma}\\sp{\\mathrm{fund}}}\n  }".into() },
        CandidateKey { command: "goodunit".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\goodunit }\n  { m }\n  {\n    \\ensuremath{W\\sb{#1}}\n  }".into() },
        CandidateKey { command: "nodewelfareunit".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\nodewelfareunit }\n  { m }\n  {\n    \\ensuremath{W\\sb{#1}}\n  }".into() },
        CandidateKey { command: "publicwelfareunit".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\publicwelfareunit }\n  {  }\n  {\n    \\ensuremath{W\\sb{\\bullet}}\n  }".into() },
        CandidateKey { command: "countunit".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countunit }\n  {  }\n  {\n    \\ensuremath{\\#}\n  }".into() },
        CandidateKey { command: "timeunit".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\timeunit }\n  {  }\n  {\n    \\ensuremath{T}\n  }".into() },
        CandidateKey { command: "dimratio".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimratio }\n  {  }\n  {\n    \\ensuremath{[1]}\n  }".into() },
        CandidateKey { command: "dimtime".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimtime }\n  {  }\n  {\n    \\ensuremath{[\\timeunit]}\n  }".into() },
        CandidateKey { command: "dimrate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimrate }\n  {  }\n  {\n    \\ensuremath{[\\timeunit\\sp{-1}]}\n  }".into() },
        CandidateKey { command: "dimcount".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimcount }\n  {  }\n  {\n    \\ensuremath{[\\countunit]}\n  }".into() },
        CandidateKey { command: "dimcountinverse".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimcountinverse }\n  {  }\n  {\n    \\ensuremath{[\\countunit\\sp{-1}]}\n  }".into() },
        CandidateKey { command: "dimcountrate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimcountrate }\n  {  }\n  {\n    \\ensuremath{[\\countunit\\,\\timeunit\\sp{-1}]}\n  }".into() },
        CandidateKey { command: "dimspace".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimspace }\n  {  }\n  {\n    \\ensuremath{\\symbb{D}}\n  }".into() },
        CandidateKey { command: "dimwelfare".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimwelfare }\n  {  }\n  {\n    \\ensuremath{[\\publicwelfareunit]}\n  }".into() },
        CandidateKey { command: "dimgood".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimgood }\n  { m }\n  {\n    \\ensuremath{[\\goodunit{#1}]}\n  }".into() },
        CandidateKey { command: "dimgoodratio".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimgoodratio }\n  { m m }\n  {\n    \\ensuremath{[\\,\\goodunit{#1}/\\goodunit{#2}\\,]}\n  }".into() },
        CandidateKey { command: "dimnodewelfare".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimnodewelfare }\n  { m }\n  {\n    \\ensuremath{[\\nodewelfareunit{#1}]}\n  }".into() },
        CandidateKey { command: "dimnodewelfareratio".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimnodewelfareratio }\n  { m m }\n  {\n    \\ensuremath{[\\,\\nodewelfareunit{#1}/\\nodewelfareunit{#2}\\,]}\n  }".into() },
        CandidateKey { command: "dimnodewelfaresq".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimnodewelfaresq }\n  { m }\n  {\n    \\ensuremath{[\\,\\nodewelfareunit{#1}\\sp{2}\\,]}\n  }".into() },
        CandidateKey { command: "dimnodepergood".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimnodepergood }\n  { m m }\n  {\n    \\ensuremath{[\\,\\nodewelfareunit{#1}/\\goodunit{#2}\\,]}\n  }".into() },
        CandidateKey { command: "dimnodeperpublic".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimnodeperpublic }\n  { m }\n  {\n    \\ensuremath{[\\,\\nodewelfareunit{#1}/\\publicwelfareunit\\,]}\n  }".into() },
        CandidateKey { command: "dimpublicpercount".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimpublicpercount }\n  {  }\n  {\n    \\ensuremath{[\\,\\publicwelfareunit/\\countunit\\,]}\n  }".into() },
        CandidateKey { command: "dimpublicwelfaresq".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimpublicwelfaresq }\n  {  }\n  {\n    \\ensuremath{[\\,\\publicwelfareunit\\sp{2}\\,]}\n  }".into() },
        CandidateKey { command: "dimpublicwelfareinvsq".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimpublicwelfareinvsq }\n  {  }\n  {\n    \\ensuremath{[\\,\\publicwelfareunit\\sp{-2}\\,]}\n  }".into() },
        CandidateKey { command: "dimpublicwelfarerate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimpublicwelfarerate }\n  {  }\n  {\n    \\ensuremath{[\\,\\publicwelfareunit\\,\\timeunit\\sp{-1}\\,]}\n  }".into() },
        CandidateKey { command: "dimhingeA".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dimhingeA }\n  {  }\n  {\n    \\ensuremath{[\\,\\publicwelfareunit\\sp{-1}\\timeunit\\sp{-1}\\,]}\n  }".into() },
        CandidateKey { command: "countgrade".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countgrade }\n  {  }\n  {\n    \\ensuremath{[1]\\sb{1}}\n  }".into() },
        CandidateKey { command: "intensivegrade".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\intensivegrade }\n  {  }\n  {\n    \\ensuremath{[1]\\sb{0}}\n  }".into() },
        CandidateKey { command: "alignrateactual".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignrateactual }\n  {  }\n  {\n    \\ensuremath{\\dot{\\sigma}\\sp{\\mathrm{actual}}}\n  }".into() },
        CandidateKey { command: "alignrateself".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignrateself }\n  {  }\n  {\n    \\ensuremath{\\dot{\\sigma}\\sp{\\mathrm{self}}}\n  }".into() },
        CandidateKey { command: "normof".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\normof }\n  { m }\n  {\n    \\ensuremath{\\left\\lVert #1 \\right\\rVert}\n  }".into() },
        CandidateKey { command: "normG".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\normG }\n  { m }\n  {\n    \\ensuremath{\\left\\lVert #1 \\right\\rVert\\sb{\\anchormetric}}\n  }".into() },
        CandidateKey { command: "opnormG".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\opnormG }\n  { m }\n  {\n    \\ensuremath{\\left\\lVert #1 \\right\\rVert\\sb{\\mathrm{op},\\anchormetric}}\n  }".into() },
        CandidateKey { command: "stake".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\stake }\n  {  }\n  {\n    \\ensuremath{\\operatorname{stake}}\n  }".into() },
        CandidateKey { command: "willresid".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willresid }\n  { o }\n  {\n    \\ensuremath{\\hat{\\omega}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "willresid".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willresid }\n  { o }\n  {\n    \\ensuremath{\\hat{\\omega}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "projone".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\projone }\n  {  }\n  {\n    \\ensuremath{\\Pi\\sb{\\mathbf{1}}}\n  }".into() },
        CandidateKey { command: "projim".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\projim }\n  {  }\n  {\n    \\ensuremath{\\Pi\\sb{\\operatorname{im}}}\n  }".into() },
        CandidateKey { command: "projker".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\projker }\n  {  }\n  {\n    \\ensuremath{\\Pi\\sb{\\ker}}\n  }".into() },
        CandidateKey { command: "pinv".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\pinv }\n  { m }\n  {\n    \\ensuremath{\\left(#1\\right)\\sp{+}}\n  }".into() },
        CandidateKey { command: "colourspanof".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\colourspanof }\n  { m }\n  {\n    \\ensuremath{\\Xi(#1)}\n  }".into() },
        CandidateKey { command: "onesvector".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\onesvector }\n  {  }\n  {\n    \\ensuremath{\\mathbf{1}}\n  }".into() },
        CandidateKey { command: "outcomespace".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\outcomespace }\n  {  }\n  {\n    \\ensuremath{\\symcal{W}}\n  }".into() },
        CandidateKey { command: "dualspace".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\dualspace }\n  {  }\n  {\n    \\ensuremath{\\outcomespace\\sp{\\ast}}\n  }".into() },
        CandidateKey { command: "falsereadout".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\falsereadout }\n  {  }\n  {\n    \\ensuremath{\\widetilde{\\readout}}\n  }".into() },
        CandidateKey { command: "outcomevector".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\outcomevector }\n  { m }\n  {\n    \\ensuremath{\\mathbf{u}\\sb{#1}}\n  }".into() },
        CandidateKey { command: "outcomechange".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\outcomechange }\n  { m }\n  {\n    \\ensuremath{\\Delta\\mathbf{u}\\sb{#1}}\n  }".into() },
        CandidateKey { command: "selfweight".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\selfweight }\n  { m }\n  {\n    \\ensuremath{\\lambda\\sb{#1}}\n  }".into() },
        CandidateKey { command: "coupling".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\coupling }\n  { m m }\n  {\n    \\ensuremath{\\kappa\\sb{\\pairindex{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "anchormetric".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchormetric }\n  {  }\n  {\n    \\ensuremath{G\\sb{\\star}}\n  }".into() },
        CandidateKey { command: "holding".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\holding }\n  { m m }\n  {\n    \\ensuremath{h\\sb{\\pairindex{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "holdingdef".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\holdingdef }\n  { m m }\n  {\n    \\ensuremath{\\frac{\\positivepart{\\ipGcov{\\caringcovector{#1}{#2}}{\\feelingcovector{#2}}}}{\\normGcov{\\feelingcovector{#2}}\\,\\belongingradiusof{#1}}}\n  }".into() },
        CandidateKey { command: "holdingcosform".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\holdingcosform }\n  { m m }\n  {\n    \\ensuremath{\\alignment{#1}{#2}\\sp{+}\\,\\frac{\\coupling{#1}{#2}}{\\belongingradiusof{#1}}}\n  }".into() },
        CandidateKey { command: "belongingradiusof".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\belongingradiusof }\n  { m }\n  {\n    \\ensuremath{\\kappa\\sb{0,#1}}\n  }".into() },
        CandidateKey { command: "currency".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\currency }\n  { m m }\n  {\n    \\ensuremath{e\\sb{\\currencyto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "parconverter".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\parconverter }\n  { m m }\n  {\n    \\ensuremath{\\mathbf{1}\\sb{\\currencyto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "holonomy".into(), signature: "mmm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\holonomy }\n  { m m m }\n  {\n    \\ensuremath{H\\sb{\\tripleindex{#1}{#2}{#3}}}\n  }".into() },
        CandidateKey { command: "extself".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\extself }\n  { m }\n  {\n    \\ensuremath{u\\sb{#1}\\sp{\\mathrm{self}}}\n  }".into() },
        CandidateKey { command: "foldterm".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\foldterm }\n  { m m }\n  {\n    \\ensuremath{\\holding{#1}{#2}\\,\\currency{#1}{#2}\\,\\privatewelfare{#2}}\n  }".into() },
        CandidateKey { command: "foldchangeterm".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\foldchangeterm }\n  { m m }\n  {\n    \\ensuremath{\\holding{#1}{#2}\\,\\currency{#1}{#2}\\,\\selfweight{#2}\\transpose\\outcomechange{#2}}\n  }".into() },
        CandidateKey { command: "effdensity".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\effdensity }\n  { o }\n  {\n    \\ensuremath{\\delta\\sp{\\mathrm{eff}}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "effdensity".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\effdensity }\n  { o }\n  {\n    \\ensuremath{\\delta\\sp{\\mathrm{eff}}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "countanch".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countanch }\n  {  }\n  {\n    \\ensuremath{N\\sb{\\mathrm{anch}}}\n  }".into() },
        CandidateKey { command: "countauth".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countauth }\n  {  }\n  {\n    \\ensuremath{N\\sb{\\mathrm{auth}}}\n  }".into() },
        CandidateKey { command: "countpool".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countpool }\n  {  }\n  {\n    \\ensuremath{N\\sb{\\mathrm{pool}}}\n  }".into() },
        CandidateKey { command: "willrec".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willrec }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{rec}}}\n  }".into() },
        CandidateKey { command: "willanti".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willanti }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{-}}\n  }".into() },
        CandidateKey { command: "willsever".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willsever }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{sev}}}\n  }".into() },
        CandidateKey { command: "willeff".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willeff }\n  {  }\n  {\n    \\ensuremath{\\omega\\sb{\\mathrm{eff}}}\n  }".into() },
        CandidateKey { command: "alignfixed".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignfixed }\n  {  }\n  {\n    \\ensuremath{\\sigma\\sp{\\star}}\n  }".into() },
        CandidateKey { command: "Abessel".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\Abessel }\n  {  }\n  {\n    \\ensuremath{A\\sb{n}}\n  }".into() },
        CandidateKey { command: "surplus".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\surplus }\n  {  }\n  {\n    \\ensuremath{\\Delta W}\n  }".into() },
        CandidateKey { command: "sharedgoods".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\sharedgoods }\n  {  }\n  {\n    \\ensuremath{\\outcomespace}\n  }".into() },
        CandidateKey { command: "outcomechangebare".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\outcomechangebare }\n  {  }\n  {\n    \\ensuremath{\\Delta\\mathbf{u}}\n  }".into() },
        CandidateKey { command: "privatewelfare".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\privatewelfare }\n  { m }\n  {\n    \\ensuremath{\\selfweight{#1}\\transpose\\outcomevector{#1}}\n  }".into() },
        CandidateKey { command: "ownwelfarechange".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\ownwelfarechange }\n  { m }\n  {\n    \\ensuremath{\\Delta w\\sb{#1}}\n  }".into() },
        CandidateKey { command: "ownwelfarechangedef".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\ownwelfarechangedef }\n  { m }\n  {\n    \\ensuremath{\\selfweight{#1}\\transpose\\outcomechange{#1}}\n  }".into() },
        CandidateKey { command: "comovcomp".into(), signature: "mmmm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\comovcomp }\n  { m m m m }\n  {\n    \\ensuremath{S\\sp{#3#4}\\sb{\\edgeto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "alignment".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignment }\n  { m m }\n  {\n    \\ensuremath{\\sigma\\sb{\\edgeto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "lean".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\lean }\n  { m m }\n  {\n    \\ensuremath{\\alignment{#1}{#2}}\n  }".into() },
        CandidateKey { command: "alignmentbare".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignmentbare }\n  {  }\n  {\n    \\ensuremath{\\leanbare}\n  }".into() },
        CandidateKey { command: "alignrateof".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignrateof }\n  { m }\n  {\n    \\ensuremath{\\dot{\\sigma}\\sb{#1}}\n  }".into() },
        CandidateKey { command: "alignfact".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignfact }\n  {  }\n  {\n    \\ensuremath{\\sigma\\sp{\\mathrm{fact}}}\n  }".into() },
        CandidateKey { command: "alignint".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignint }\n  {  }\n  {\n    \\ensuremath{\\sigma\\sp{\\mathrm{int}}}\n  }".into() },
        CandidateKey { command: "alignanch".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignanch }\n  {  }\n  {\n    \\ensuremath{\\sigma\\sp{\\mathrm{anch}}}\n  }".into() },
        CandidateKey { command: "alignfactof".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignfactof }\n  { m m }\n  {\n    \\ensuremath{\\sigma\\sp{\\mathrm{fact}}\\sb{\\edgeto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "alignintof".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignintof }\n  { m m }\n  {\n    \\ensuremath{\\sigma\\sp{\\mathrm{int}}\\sb{\\edgeto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "alignanchof".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignanchof }\n  { m m }\n  {\n    \\ensuremath{\\sigma\\sp{\\mathrm{anch}}\\sb{\\edgeto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "aligndefect".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\aligndefect }\n  { m }\n  {\n    \\ensuremath{\\sigma\\sb{#1,\\mathrm{def}}}\n  }".into() },
        CandidateKey { command: "alignall".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignall }\n  { m }\n  {\n    \\ensuremath{\\sigma\\sb{\\edgeto{#1}{\\cdot}}}\n  }".into() },
        CandidateKey { command: "alignpair".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\alignpair }\n  { m m }\n  {\n    \\ensuremath{\\sigma\\sb{\\pairindex{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "assignweight".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\assignweight }\n  { m m }\n  {\n    \\ensuremath{w\\sb{\\pairindex{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "caringdef".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\caringdef }\n  { m m }\n  {\n    \\ensuremath{\\selfweight{#1}\\transpose\\comov{#1}{#2}}\n  }".into() },
        CandidateKey { command: "feelingcovector".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\feelingcovector }\n  { m }\n  {\n    \\ensuremath{\\selfweight{#1}}\n  }".into() },
        CandidateKey { command: "livedreturn".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\livedreturn }\n  { m m }\n  {\n    \\ensuremath{r\\sb{\\currencyto{#1}{#2}}}\n  }".into() },
        CandidateKey { command: "livedreturndef".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\livedreturndef }\n  { m m }\n  {\n    \\ensuremath{\\ip{\\caringcovector{#1}{#2}}{\\outcomechange{#2}}}\n  }".into() },
        CandidateKey { command: "accountablestake".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\accountablestake }\n  { m m }\n  {\n    \\ensuremath{\\normG{\\comov{#1}{#2}\\,\\outcomechange{#2}}}\n  }".into() },
        CandidateKey { command: "accountablestakeof".into(), signature: "mmm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\accountablestakeof }\n  { m m m }\n  {\n    \\ensuremath{\\normG{\\comov{#1}{#2}\\,#3}}\n  }".into() },
        CandidateKey { command: "enemysurplus".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\enemysurplus }\n  {  }\n  {\n    \\ensuremath{\\rho\\sb{\\mathrm{enemy}}}\n  }".into() },
        CandidateKey { command: "selfsurplus".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\selfsurplus }\n  {  }\n  {\n    \\ensuremath{\\surplus\\sb{\\mathrm{self}}}\n  }".into() },
        CandidateKey { command: "refperturbation".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\refperturbation }\n  {  }\n  {\n    \\ensuremath{\\bar{\\mathbf{u}}}\n  }".into() },
        CandidateKey { command: "countreader".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countreader }\n  {  }\n  {\n    \\ensuremath{N\\sb{\\mathrm{rdr}}}\n  }".into() },
        CandidateKey { command: "countof".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countof }\n  { o }\n  {\n    \\ensuremath{N\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "countof".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countof }\n  { o }\n  {\n    \\ensuremath{N\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "countanchrate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countanchrate }\n  {  }\n  {\n    \\ensuremath{\\dot{N}\\sb{\\mathrm{anch}}}\n  }".into() },
        CandidateKey { command: "countauthrate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\countauthrate }\n  {  }\n  {\n    \\ensuremath{\\dot{N}\\sb{\\mathrm{auth}}}\n  }".into() },
        CandidateKey { command: "willexpand".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willexpand }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{exp}}}\n  }".into() },
        CandidateKey { command: "willenlarge".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willenlarge }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{enl}}}\n  }".into() },
        CandidateKey { command: "willrestrain".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\willrestrain }\n  {  }\n  {\n    \\ensuremath{\\omega\\sp{\\mathrm{res}}}\n  }".into() },
        CandidateKey { command: "ambientcoupling".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\ambientcoupling }\n  {  }\n  {\n    \\ensuremath{\\kappa\\sb{\\infty}}\n  }".into() },
        CandidateKey { command: "suscept".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\suscept }\n  {  }\n  {\n    \\ensuremath{\\chi\\sb{\\omega}}\n  }".into() },
        CandidateKey { command: "eigval".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\eigval }\n  { o }\n  {\n    \\ensuremath{\\lambda\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "eigval".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\eigval }\n  { o }\n  {\n    \\ensuremath{\\lambda\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "Wstar".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\Wstar }\n  {  }\n  {\n    \\ensuremath{W\\sp{\\star}}\n  }".into() },
        CandidateKey { command: "welfarescale".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\welfarescale }\n  {  }\n  {\n    \\ensuremath{W\\sb{0}}\n  }".into() },
        CandidateKey { command: "biographylength".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\biographylength }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\mathrm{bio}}}\n  }".into() },
        CandidateKey { command: "fundinggap".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\fundinggap }\n  {  }\n  {\n    \\ensuremath{G\\sb{\\mathrm{fund}}}\n  }".into() },
        CandidateKey { command: "reprboundary".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\reprboundary }\n  {  }\n  {\n    \\ensuremath{\\symcal{B}\\sb{\\mathrm{rep}}}\n  }".into() },
        CandidateKey { command: "verdictstack".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\verdictstack }\n  { m }\n  {\n    \\ensuremath{\\mathbf{v}(#1)}\n  }".into() },
        CandidateKey { command: "standing".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\standing }\n  { m }\n  {\n    \\ensuremath{\\verdictstack{#1}}\n  }".into() },
        CandidateKey { command: "readerverdict".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\readerverdict }\n  { m m }\n  {\n    \\ensuremath{v\\sb{#1}(#2)}\n  }".into() },
        CandidateKey { command: "meanverdict".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\meanverdict }\n  { m }\n  {\n    \\ensuremath{\\bar{v}(#1)}\n  }".into() },
        CandidateKey { command: "orthverdict".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\orthverdict }\n  { m }\n  {\n    \\ensuremath{\\mathbf{v}\\sp{\\perp}(#1)}\n  }".into() },
        CandidateKey { command: "profile".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\profile }\n  {  }\n  {\n    \\ensuremath{\\mathbf{P}}\n  }".into() },
        CandidateKey { command: "traitsigma".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\traitsigma }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\sigma}}\n  }".into() },
        CandidateKey { command: "traitdensity".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\traitdensity }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\delta}}\n  }".into() },
        CandidateKey { command: "traitwill".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\traitwill }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\omega}}\n  }".into() },
        CandidateKey { command: "traitdirection".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\traitdirection }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\mathrm{dir}}}\n  }".into() },
        CandidateKey { command: "traitnarration".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\traitnarration }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\mathrm{nar}}}\n  }".into() },
        CandidateKey { command: "traitbuilding".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\traitbuilding }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\mathrm{bld}}}\n  }".into() },
        CandidateKey { command: "traitrestraint".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\traitrestraint }\n  {  }\n  {\n    \\ensuremath{T\\sb{\\mathrm{res}}}\n  }".into() },
        CandidateKey { command: "recoveryfactof".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\recoveryfactof }\n  { m }\n  {\n    \\ensuremath{\\mu\\sb{#1}}\n  }".into() },
        CandidateKey { command: "incidence".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\incidence }\n  {  }\n  {\n    \\ensuremath{\\mathsf{A}}\n  }".into() },
        CandidateKey { command: "reconstruct".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\reconstruct }\n  { m m }\n  {\n    \\ensuremath{\\widehat{\\Delta u}\\sb{#1}\\sp{(#2)}}\n  }".into() },
        CandidateKey { command: "frameloadingint".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\frameloadingint }\n  {  }\n  {\n    \\ensuremath{Z\\sb{\\mathrm{int}}}\n  }".into() },
        CandidateKey { command: "frameoffsetof".into(), signature: "O{\\ell}".into(), variant: "default".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\frameoffsetof }\n  { O{\\ell} }\n  {\n    \\ensuremath{\\theta\\sb{#1}}\n  }".into() },
        CandidateKey { command: "frameoffsetof".into(), signature: "O{\\ell}".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\frameoffsetof }\n  { O{\\ell} }\n  {\n    \\ensuremath{\\theta\\sb{#1}}\n  }".into() },
        CandidateKey { command: "groupoffset".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\groupoffset }\n  { m m }\n  {\n    \\ensuremath{\\theta\\sb{#1,#2}}\n  }".into() },
        CandidateKey { command: "reportcov".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\reportcov }\n  {  }\n  {\n    \\ensuremath{\\widetilde{\\Sigma}}\n  }".into() },
        CandidateKey { command: "idvariance".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\idvariance }\n  {  }\n  {\n    \\ensuremath{\\sigma\\sb{\\mathrm{id}}\\sp{2}}\n  }".into() },
        CandidateKey { command: "anchorvariance".into(), signature: "O{\\ell}".into(), variant: "default".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchorvariance }\n  { O{\\ell} }\n  {\n    \\ensuremath{b\\sb{#1}\\sp{2}}\n  }".into() },
        CandidateKey { command: "anchorvariance".into(), signature: "O{\\ell}".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchorvariance }\n  { O{\\ell} }\n  {\n    \\ensuremath{b\\sb{#1}\\sp{2}}\n  }".into() },
        CandidateKey { command: "precision".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\precision }\n  { o }\n  {\n    \\ensuremath{\\symcal{I}\\IfValueT{#1}{(#1)}}\n  }".into() },
        CandidateKey { command: "precision".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\precision }\n  { o }\n  {\n    \\ensuremath{\\symcal{I}\\IfValueT{#1}{(#1)}}\n  }".into() },
        CandidateKey { command: "precisionof".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\precisionof }\n  { m }\n  {\n    \\ensuremath{\\symcal{I}(#1)}\n  }".into() },
        CandidateKey { command: "framegram".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\framegram }\n  {  }\n  {\n    \\ensuremath{\\mathsf{G}}\n  }".into() },
        CandidateKey { command: "witnessgram".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\witnessgram }\n  {  }\n  {\n    \\ensuremath{K}\n  }".into() },
        CandidateKey { command: "coeffvec".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\coeffvec }\n  {  }\n  {\n    \\ensuremath{\\mathbf{a}}\n  }".into() },
        CandidateKey { command: "cleanreads".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\cleanreads }\n  { o }\n  {\n    \\ensuremath{\\symcal{D}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "cleanreads".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\cleanreads }\n  { o }\n  {\n    \\ensuremath{\\symcal{D}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "infopool".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\infopool }\n  { o }\n  {\n    \\ensuremath{N\\sb{\\mathrm{info}\\IfValueT{#1}{,#1}}}\n  }".into() },
        CandidateKey { command: "infopool".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\infopool }\n  { o }\n  {\n    \\ensuremath{N\\sb{\\mathrm{info}\\IfValueT{#1}{,#1}}}\n  }".into() },
        CandidateKey { command: "effectivereads".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\effectivereads }\n  { o }\n  {\n    \\ensuremath{N\\sp{\\mathrm{eff}}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "effectivereads".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\effectivereads }\n  { o }\n  {\n    \\ensuremath{N\\sp{\\mathrm{eff}}\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "inverseinfopool".into(), signature: "o".into(), variant: "absent".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\inverseinfopool }\n  { o }\n  {\n    \\ensuremath{\\varrho\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "inverseinfopool".into(), signature: "o".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\inverseinfopool }\n  { o }\n  {\n    \\ensuremath{\\varrho\\IfValueT{#1}{\\sb{#1}}}\n  }".into() },
        CandidateKey { command: "anchorprecision".into(), signature: "O{\\ell}".into(), variant: "default".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchorprecision }\n  { O{\\ell} }\n  {\n    \\ensuremath{p\\sb{#1}}\n  }".into() },
        CandidateKey { command: "anchorprecision".into(), signature: "O{\\ell}".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchorprecision }\n  { O{\\ell} }\n  {\n    \\ensuremath{p\\sb{#1}}\n  }".into() },
        CandidateKey { command: "anchorflux".into(), signature: "O{\\ell}".into(), variant: "default".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchorflux }\n  { O{\\ell} }\n  {\n    \\ensuremath{\\Phi\\sb{#1}\\sp{\\mathrm{anch}}}\n  }".into() },
        CandidateKey { command: "anchorflux".into(), signature: "O{\\ell}".into(), variant: "present-populated".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchorflux }\n  { O{\\ell} }\n  {\n    \\ensuremath{\\Phi\\sb{#1}\\sp{\\mathrm{anch}}}\n  }".into() },
        CandidateKey { command: "anchorlapse".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\anchorlapse }\n  {  }\n  {\n    \\ensuremath{\\gamma\\sb{\\mathrm{anch}}}\n  }".into() },
        CandidateKey { command: "audiencediversity".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\audiencediversity }\n  {  }\n  {\n    \\ensuremath{\\widehat{L}}\n  }".into() },
        CandidateKey { command: "ncomponents".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\ncomponents }\n  {  }\n  {\n    \\ensuremath{\\mathsf{c}}\n  }".into() },
        CandidateKey { command: "equiinterest".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\equiinterest }\n  {  }\n  {\n    \\ensuremath{c}\n  }".into() },
        CandidateKey { command: "witnessreport".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\witnessreport }\n  { m }\n  {\n    \\ensuremath{\\operatorname{report}\\sb{#1}}\n  }".into() },
        CandidateKey { command: "witnesscolour".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\witnesscolour }\n  { m }\n  {\n    \\ensuremath{\\operatorname{colour}\\sb{#1}}\n  }".into() },
        CandidateKey { command: "colourestimate".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\colourestimate }\n  { m m }\n  {\n    \\ensuremath{\\widehat{\\operatorname{colour}}\\sb{#1}\\sp{(#2)}}\n  }".into() },
        CandidateKey { command: "witnessstake".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\witnessstake }\n  { m }\n  {\n    \\ensuremath{\\stake\\sb{#1}}\n  }".into() },
        CandidateKey { command: "colourreport".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\colourreport }\n  { m }\n  {\n    \\ensuremath{\\operatorname{report}\\sb{#1}}\n  }".into() },
        CandidateKey { command: "colourgain".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\colourgain }\n  { m }\n  {\n    \\ensuremath{g\\sb{#1}}\n  }".into() },
        CandidateKey { command: "meancolourgain".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\meancolourgain }\n  {  }\n  {\n    \\ensuremath{\\bar{g}}\n  }".into() },
        CandidateKey { command: "meansqcolourgain".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\meansqcolourgain }\n  {  }\n  {\n    \\ensuremath{\\overline{g\\sp{2}}}\n  }".into() },
        CandidateKey { command: "varcolourgain".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\varcolourgain }\n  {  }\n  {\n    \\ensuremath{\\operatorname{Var}(g)}\n  }".into() },
        CandidateKey { command: "colouramplitude".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\colouramplitude }\n  {  }\n  {\n    \\ensuremath{C\\sb{\\mathrm{col}}}\n  }".into() },
        CandidateKey { command: "spanregressordesign".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\spanregressordesign }\n  {  }\n  {\n    \\ensuremath{X\\sb{\\mathrm{span}}}\n  }".into() },
        CandidateKey { command: "spannoise".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\spannoise }\n  { m }\n  {\n    \\ensuremath{\\varepsilon\\sb{#1}}\n  }".into() },
        CandidateKey { command: "spannoisevariance".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\spannoisevariance }\n  {  }\n  {\n    \\ensuremath{\\sigma\\sb{\\varepsilon}\\sp{2}}\n  }".into() },
        CandidateKey { command: "spandensity".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\spandensity }\n  {  }\n  {\n    \\ensuremath{\\delta\\sp{\\mathrm{eff}}\\sb{\\mathrm{span}}}\n  }".into() },
        CandidateKey { command: "verificationcost".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\verificationcost }\n  {  }\n  {\n    \\ensuremath{c\\sb{\\mathrm{ver}}}\n  }".into() },
        CandidateKey { command: "burncost".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\burncost }\n  {  }\n  {\n    \\ensuremath{B\\sb{0}}\n  }".into() },
        CandidateKey { command: "honestburnrate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\honestburnrate }\n  {  }\n  {\n    \\ensuremath{\\dot{B}\\sb{\\mathrm{hon}}}\n  }".into() },
        CandidateKey { command: "fabricationburnrate".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\fabricationburnrate }\n  {  }\n  {\n    \\ensuremath{\\dot{B}\\sb{\\mathrm{fab}}}\n  }".into() },
        CandidateKey { command: "moralvelocity".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\moralvelocity }\n  {  }\n  {\n    \\ensuremath{M\\sp{\\mathrm{vel}}}\n  }".into() },
        CandidateKey { command: "moralnull".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_symbols_historical.tex".into(), source_declaration: "\\NewDocumentCommand\n  { \\moralnull }\n  {  }\n  {\n    \\ensuremath{M\\sp{\\mathrm{null}}}\n  }".into() },
        CandidateKey { command: "reach".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\reach}{reach}".into() },
        CandidateKey { command: "colour".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\colour}{colour}".into() },
        CandidateKey { command: "info".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\info}{info}".into() },
        CandidateKey { command: "verdict".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\verdict}{verdict}".into() },
        CandidateKey { command: "report".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\report}{report}".into() },
        CandidateKey { command: "diag".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\diag}{diag}".into() },
        CandidateKey { command: "rank".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\rank}{rank}".into() },
        CandidateKey { command: "col".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\col}{col}".into() },
        CandidateKey { command: "imageop".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator{\\imageop}{im}".into() },
        CandidateKey { command: "argmax".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator*{\\argmax}{arg\\,max}".into() },
        CandidateKey { command: "argmin".into(), signature: String::new(), variant: "required".into(), source_path: "macros_overlap.tex".into(), source_declaration: "\\DeclareMathOperator*{\\argmin}{arg\\,min}".into() },
        CandidateKey { command: "normGvec".into(), signature: "m".into(), variant: "required".into(), source_path: "ftoo_typed_tools.tex".into(), source_declaration: "\\NewDocumentCommand{\\normGvec}{m}\n  {\n    \\__ftoo_var_assert:nn {#1} {vector}\n    \\__ftoo_metric_spend:n {normGvec}\n    \\ensuremath{ \\left\\lVert #1 \\right\\rVert \\sb{ G\\sb{\\star} } }\n  }".into() },
        CandidateKey { command: "normGcov".into(), signature: "m".into(), variant: "required".into(), source_path: "ftoo_typed_tools.tex".into(), source_declaration: "\\NewDocumentCommand{\\normGcov}{m}\n  {\n    \\__ftoo_var_assert:nn {#1} {covector}\n    \\__ftoo_metric_spend:n {normGcov}\n    \\ensuremath{ \\left\\lVert #1 \\right\\rVert \\sb{ G\\sb{\\star}\\sp{-1} } }\n  }".into() },
        CandidateKey { command: "ipGvec".into(), signature: "mm".into(), variant: "required".into(), source_path: "ftoo_typed_tools.tex".into(), source_declaration: "\\NewDocumentCommand{\\ipGvec}{m m}\n  {\n    \\__ftoo_var_assert:nn {#1} {vector}\n    \\__ftoo_var_assert:nn {#2} {vector}\n    \\__ftoo_metric_spend:n {ipGvec}\n    \\ensuremath{ \\langle #1 , #2 \\rangle \\sb{ G\\sb{\\star} } }\n  }".into() },
        CandidateKey { command: "ipGcov".into(), signature: "mm".into(), variant: "required".into(), source_path: "ftoo_typed_tools.tex".into(), source_declaration: "\\NewDocumentCommand{\\ipGcov}{m m}\n  {\n    \\__ftoo_var_assert:nn {#1} {covector}\n    \\__ftoo_var_assert:nn {#2} {covector}\n    \\__ftoo_metric_spend:n {ipGcov}\n    \\ensuremath{ \\langle #1 , #2 \\rangle \\sb{ G\\sb{\\star}\\sp{-1} } }\n  }".into() },
        CandidateKey { command: "pairing".into(), signature: "mm".into(), variant: "required".into(), source_path: "ftoo_typed_tools.tex".into(), source_declaration: "\\NewDocumentCommand{\\pairing}{m m}\n  {\n    \\__ftoo_var_assert:nn {#1} {covector}\n    \\__ftoo_var_assert:nn {#2} {vector}\n    \\ensuremath{ \\langle #1 , #2 \\rangle }\n  }".into() },
        CandidateKey { command: "applyop".into(), signature: "mm".into(), variant: "required".into(), source_path: "ftoo_typed_tools.tex".into(), source_declaration: "\\NewDocumentCommand{\\applyop}{m m}\n  {\n    \\__ftoo_var_assert:nn {#1} {operator}\n    \\__ftoo_var_assert:nn {#2} {vector}\n    #1\\,#2\n  }".into() },
        CandidateKey { command: "applycovop".into(), signature: "mm".into(), variant: "required".into(), source_path: "ftoo_typed_tools.tex".into(), source_declaration: "\\NewDocumentCommand{\\applycovop}{m m}\n  {\n    \\__ftoo_var_assert:nn {#1} {covector}\n    \\__ftoo_var_assert:nn {#2} {operator}\n    #1\\,#2\n  }".into() },
        CandidateKey { command: "alignstand".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\alignstand}{2}{ dim={\\One}, variance=scalar, spends={c:Gstar}, dynamics-forbidden-under={scalar} }\n  { \\sigma\\sb{\\edgeto{#1}{#2}} }".into() },
        CandidateKey { command: "alignevent".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\alignevent}{2}{ dim={\\One}, variance=scalar, spends={c:Gstar} }\n  { \\sigma\\sp{\\mathrm{ev}}\\sb{\\edgeto{#1}{#2}} }".into() },
        CandidateKey { command: "felttotal".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\felttotal}{2}{ dim={\\Wnode{@1}}, variance=scalar, spends={} }\n  { r\\sb{\\currencyto{#1}{#2}} }".into() },
        CandidateKey { command: "feltstake".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\feltstake}{2}{ dim={\\Wnode{@1}}, variance=scalar, spends={} }\n  { \\lvert r\\sb{\\currencyto{#1}{#2}} \\rvert }".into() },
        CandidateKey { command: "capgate".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\capgate}{2}{ dim={\\One}, variance=scalar, spends={c:Gstar} }\n  { \\lVert \\comov{#1}{#2} \\rVert\\sb{\\mathrm{op},G\\sb{\\star}} }".into() },
        CandidateKey { command: "realizedstake".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\realizedstake}{2}{ dim={\\Wpub}, variance=scalar, spends={c:Gstar} }\n  { \\lVert \\applyop{\\comov{#1}{#2}}{\\outcomechange{#2}} \\rVert\\sb{G\\sb{\\star}} }".into() },
        CandidateKey { command: "feltsign".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\feltsign}{2}{ dim={\\One}, variance=scalar, spends={} }\n  { \\operatorname{sign} r\\sb{\\currencyto{#1}{#2}} }".into() },
        CandidateKey { command: "holdingtyped".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\holdingtyped}{2}{ dim={\\One}, variance=scalar, spends={c:Gstar,c:kappa0} }\n  { h\\sb{\\pairindex{#1}{#2}} }".into() },
        CandidateKey { command: "logaxis".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\logaxis}{1}{ dim={\\Wpub \\Wgood{@1}[-1]}, variance=covector, spends={c:q} }\n  { \\mathbf q\\sb{#1} }".into() },
        CandidateKey { command: "settlement".into(), signature: "m".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\settlement}{1}{ dim={\\Wpub}, variance=scalar, spends={c:q} }\n  { \\mathbf q\\transpose \\outcomechange{#1} }".into() },
        CandidateKey { command: "genskew".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\genskew}{0}{ dim={\\Time[-1]}, variance=operator, spends={} }\n  { A\\sb{\\mathrm K} }".into() },
        CandidateKey { command: "noisediff".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\noisediff}{0}{ dim={\\Time[-1]}, variance=scalar, spends={} }\n  { D }".into() },
        CandidateKey { command: "spiralpitch".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\spiralpitch}{0}{ dim={\\One}, variance=scalar, spends={} }\n  { \\varpi }".into() },
        CandidateKey { command: "boundaryfactor".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\boundaryfactor}{0}{ dim={\\One}, variance=scalar, spends={} }\n  { \\phi\\sb{\\partial} }".into() },
        CandidateKey { command: "bendslope".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\bendslope}{0}{ dim={\\One}, variance=scalar, spends={} }\n  { m\\sb{\\phi} }".into() },
        CandidateKey { command: "loopcurrent".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\loopcurrent}{0}{ dim={\\Time[-1]}, variance=scalar, spends={c:Gstar}, branches={stochastic} }\n  { \\symcal{J}\\sb{\\mathrm{loop}} }".into() },
        CandidateKey { command: "decayderived".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\decayderived}{0}{ dim={\\Time[-1]}, variance=scalar, spends={}, branches={stochastic} }\n  { \\noisediff\\,(n-1) }".into() },
        CandidateKey { command: "respderived".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\respderived}{0}{ dim={\\Time[-1]}, variance=scalar, spends={}, branches={stochastic} }\n  { \\noisediff\\,n }".into() },
        CandidateKey { command: "atrophy".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\atrophy}{0}{ dim={\\Time[-1]}, variance=scalar, spends={}, branches={stochastic} }\n  { \\mu\\sb{\\kappa} }".into() },
        CandidateKey { command: "ambientD".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\ambientD}{0}{ dim={\\Time[-1]}, variance=scalar, spends={}, branches={stochastic} }\n  { D\\sb{\\mathrm a} }".into() },
        CandidateKey { command: "willvec".into(), signature: String::new(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\willvec}{0}{ dim={\\Time[-1]}, variance=vector, spends={}, branches={stochastic} }\n  { \\mathbf c }".into() },
        CandidateKey { command: "edgeprice".into(), signature: "mm".into(), variant: "required".into(), source_path: "data/ftoo_registers.tex".into(), source_declaration: "\\DeclareQuantity{\\edgeprice}{2}{ dim={\\Wnode{@1}}, variance=scalar, spends={c:exch,c:kappa0,c:lam} }\n  { \\pi\\sb{\\pairindex{#1}{#2}} }".into() },
    ]
}
