//! Diagnostic whole-source import without admission to document generation.

use crate::documents::input;
use ftoo_manifest::corpus::{
    BlockStatus, CheckedSlot, CorpusDraft, SlotBlock, SourceDraft, admitted_intervals,
    ensure_unchanged, import_source_with_headings,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};
mod correspondence;
mod slot;
pub use correspondence::export_correspondence;
pub(crate) use correspondence::recovery_selection;
pub use slot::parse_slot;
#[cfg(test)]
mod tests;

fn digest(bytes: &[u8]) -> String {
    crate::hex(&Sha256::digest(bytes))
}

fn counted_heading<'a>(
    id: &'a str,
    owner: &str,
    blocks: &[SlotBlock],
    document: &str,
) -> Option<&'a str> {
    match blocks {
        [
            SlotBlock::Heading {
                level,
                star: false,
                label,
                ..
            },
        ] if matches!(level.as_str(), "section" | "subsection")
            && label == id
            && owner == document =>
        {
            Some(id)
        }
        _ => None,
    }
}

fn heading_unit_ids(slots: &BTreeMap<String, CheckedSlot>, document: &str) -> BTreeSet<String> {
    slots
        .values()
        .filter_map(|slot| {
            counted_heading(slot.id(), slot.document(), slot.blocks(), document).map(str::to_owned)
        })
        .collect()
}

fn git_blob(path: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .args(["hash-object", "--no-filters"])
        .arg(path)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "source blob hash refused: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8(output.stdout)
        .map_err(|error| error.to_string())?
        .trim()
        .to_owned())
}

#[allow(clippy::case_sensitive_file_extension_comparisons)] // The declared source list uses exact lowercase TeX names.
fn body_path(path: &str) -> bool {
    path == "documents/paper/explainer/explainer.tex"
        || (path.starts_with("documents/paper/parts/") && path.ends_with(".tex"))
}

fn serialize(path: &Path, value: &impl serde::Serialize) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

fn nested_count(block: &ftoo_manifest::corpus::BlockDraft) -> usize {
    block.children.len() + block.children.iter().map(nested_count).sum::<usize>()
}

fn containing_block(
    blocks: &[ftoo_manifest::corpus::BlockDraft],
    at: usize,
) -> Option<&ftoo_manifest::corpus::BlockDraft> {
    blocks.iter().find_map(|block| {
        if block.site.start_byte <= at && at < block.site.end_byte {
            containing_block(&block.children, at).or(Some(block))
        } else {
            None
        }
    })
}

#[derive(Default)]
struct FaultCounts {
    occurrences: usize,
    blocks: BTreeSet<(String, usize)>,
    solo: BTreeSet<(String, usize)>,
    examples: Vec<Value>,
}
type DiagnosticWordRows =
    BTreeMap<(String, String, String), (BTreeSet<usize>, BTreeSet<usize>, usize)>;

fn all_fault_rows(sources: &[SourceDraft], source_bytes: &BTreeMap<String, Vec<u8>>) -> Value {
    let mut rows: BTreeMap<String, FaultCounts> = BTreeMap::new();
    for source in sources {
        let text = String::from_utf8_lossy(&source_bytes[&source.path]);
        let mut by_block: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
        for refusal in &source.refusals {
            by_block
                .entry(refusal.outer_block_index)
                .or_default()
                .insert(&refusal.code);
        }
        for refusal in &source.refusals {
            let entry = rows.entry(refusal.code.clone()).or_default();
            entry.occurrences += 1;
            let identity = (source.path.clone(), refusal.outer_block_index);
            entry.blocks.insert(identity.clone());
            if by_block
                .get(&refusal.outer_block_index)
                .is_some_and(|codes| codes.len() == 1)
            {
                entry.solo.insert(identity);
            }
            if entry.examples.len() < 3 {
                let line = text
                    .lines()
                    .nth(refusal.site.start_line.saturating_sub(1))
                    .unwrap_or("");
                entry
                    .examples
                    .push(json!({"path":source.path,"line":refusal.site.start_line,"source":line}));
            }
        }
    }
    json!(rows.into_iter().map(|(kind, counts)| {
        (kind, json!({"occurrences":counts.occurrences,"blocks":counts.blocks.len(),"sole_kind_blocks":counts.solo.len(),"examples":counts.examples}))
    }).collect::<BTreeMap<_, _>>())
}

#[allow(clippy::too_many_lines)] // The diagnostic joins one source inventory to one declaration and formula report.
fn math_catalogue_probe(
    root: &Path,
    corpus: &CorpusDraft,
    units: &ftoo_manifest::LanguageCheckedUnits,
    inclusions: &[input::Inclusion],
) -> Result<Value, String> {
    let declared = [
        "documents/paper/data/ftoo_symbols.tex",
        "documents/paper/data/ftoo_symbols_historical.tex",
        "documents/paper/macros_overlap.tex",
        "documents/paper/ftoo_typed_tools.tex",
        "documents/paper/data/ftoo_registers.tex",
    ];
    let mut inputs = Vec::new();
    let mut digests = BTreeMap::new();
    for path in declared {
        let bytes = fs::read(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
        digests.insert(path, digest(&bytes));
        inputs.push((
            path,
            String::from_utf8(bytes).map_err(|error| format!("{path}: {error}"))?,
        ));
    }
    for path in [
        "documents/paper/main.tex",
        "documents/paper/main_explainer.tex.in",
        "documents/paper-build/sources.tsv",
        "tools/paper/prepare.py",
        "tools/paper/meson_adapter.py",
        "tools/notation/check.cjs",
        "tools/notation/package-lock.json",
        "tools/notation/support-digests.json",
        "tools/assembly/native-lock.toml",
        "Cargo.lock",
    ] {
        digests.insert(
            path,
            digest(&fs::read(root.join(path)).map_err(|error| format!("{path}: {error}"))?),
        );
    }
    for source in &corpus.sources {
        digests.insert(source.path.as_str(), source.digest.clone());
    }
    let borrowed: Vec<_> = inputs
        .iter()
        .map(|(path, source)| (*path, source.as_str()))
        .collect();
    let retained_sources_match =
        ftoo_manifest::INHERITED_SOURCE_FILES
            .iter()
            .all(|(name, expected)| {
                inputs
                    .iter()
                    .find(|(path, _)| path.ends_with(name))
                    .is_some_and(|(_, actual)| actual == expected)
            });
    let mut declarations = ftoo_manifest::DefinitionSpec::diagnostic_declarations(&borrowed)?;
    for row in declarations["declarations"]
        .as_array_mut()
        .ok_or("diagnostic declaration rows missing")?
    {
        let body_digest = row["body"].as_str().map(|body| digest(body.as_bytes()));
        row.as_object_mut()
            .ok_or("diagnostic declaration row invalid")?
            .remove("body");
        row["source_body_sha256"] = json!(body_digest);
    }
    let mut formula_inputs = Vec::new();
    let mut source_inline = 0usize;
    let mut source_display = 0usize;
    for source in &corpus.sources {
        for formula in &source.math {
            if formula.source.starts_with('$') {
                source_inline += 1;
            } else {
                source_display += 1;
            }
            formula_inputs.push((
                formula.site.path.clone(),
                formula.site.start_line,
                formula.source.clone(),
            ));
        }
    }
    let mut native_inline = 0usize;
    let mut native_display = 0usize;
    let mut native_display_positions = Vec::new();
    for unit in units.units() {
        if !inclusions
            .iter()
            .any(|row| row.unit == unit.label().as_str())
        {
            continue;
        }
        let Some(text) = unit.texts().get("en") else {
            continue;
        };
        for occurrence in text.occurrences() {
            let Some(math) = unit.math().get(occurrence.name()) else {
                continue;
            };
            if inclusions
                .iter()
                .any(|row| row.unit == unit.label().as_str() && row.role == "equation")
            {
                native_display += 1;
                native_display_positions.push(formula_inputs.len());
            } else {
                native_inline += 1;
            }
            let bytes = fs::read(root.join(&math.site.file))
                .map_err(|error| format!("{}: {error}", math.site.file))?;
            let line = match &math.site.anchor {
                ftoo_manifest::SourceAnchor::Bytes(start, _)
                | ftoo_manifest::SourceAnchor::Parent(start, _) => bytes
                    [..(*start).min(bytes.len())]
                    .split(|byte| *byte == b'\n')
                    .count(),
                _ => 0,
            };
            formula_inputs.push((math.site.file.clone(), line, math.value.clone()));
        }
    }
    let formulas: Vec<_> = formula_inputs
        .iter()
        .map(|(path, line, source)| (path.as_str(), *line, source.as_str()))
        .collect();
    let mut inspected = ftoo_manifest::DefinitionSpec::diagnostic_formulas(&formulas)?;
    let mut position = 0usize;
    for source in &corpus.sources {
        for formula in &source.math {
            let row = &mut inspected["formulas"][position];
            row["origin"] = json!("body-source");
            row["local_key"] = json!(formula.local_key);
            row["current_importer_parse"] = json!(formula.parse_status);
            row["source_bytes"] = json!([formula.site.start_byte, formula.site.end_byte]);
            if let Some(block) = containing_block(&source.blocks, formula.site.start_byte) {
                row["parent_context"] =
                    serde_json::to_value(&block.kind).map_err(|error| error.to_string())?;
                row["parent_block_index"] = json!(block.local_index);
            }
            position += 1;
        }
    }
    for row in inspected["formulas"]
        .as_array_mut()
        .ok_or("diagnostic formula rows missing")?
        .iter_mut()
        .skip(position)
    {
        row["origin"] = json!("included-native-unit");
        row["current_importer_parse"] = json!("not-applicable");
    }
    for position in native_display_positions {
        inspected["formulas"][position]["display"] = json!(true);
        inspected["formulas"][position]["body_export_status"] = json!("native-unit-body");
    }
    ftoo_manifest::DefinitionSpec::diagnostic_reachability(
        declarations["declarations"]
            .as_array_mut()
            .ok_or("diagnostic declaration rows missing")?,
        inspected["formulas"]
            .as_array_mut()
            .ok_or("diagnostic formula rows missing")?,
        &declared,
    );
    let (strict_checked, corpus_context_parsed) =
        diagnostic_existing_renderings(&mut inspected, &declarations, retained_sources_match)?;
    for formula in inspected["formulas"]
        .as_array_mut()
        .ok_or("diagnostic formula rows missing")?
    {
        formula["native_production_context"] = json!("unmeasured");
        formula["screen_profiles"] = json!("unmeasured");
    }
    let mut token_rows: BTreeMap<String, (usize, usize, usize, Vec<Value>)> = BTreeMap::new();
    let mut combinations: BTreeMap<String, usize> = BTreeMap::new();
    let mut argument_invocations: BTreeMap<String, usize> = BTreeMap::new();
    let mut invocation_signatures: BTreeMap<String, usize> = BTreeMap::new();
    let mut argument_declarations: BTreeMap<String, usize> = BTreeMap::new();
    for row in declarations["declarations"]
        .as_array()
        .ok_or("diagnostic declaration rows missing")?
    {
        if !row["effective"].as_bool().unwrap_or(false) {
            continue;
        }
        let signature = row["signature"].as_str().unwrap_or_default().trim();
        *argument_declarations
            .entry(signature.to_owned())
            .or_default() += 1;
    }
    for formula in inspected["formulas"]
        .as_array()
        .ok_or("diagnostic formula rows missing")?
    {
        for invocation in formula["argument_invocations"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if let Some(state) = invocation["state"].as_str() {
                *argument_invocations.entry(state.to_owned()).or_default() += 1;
            }
            if let Some(signature) = invocation["declaration_row"]
                .as_u64()
                .and_then(|index| usize::try_from(index).ok())
                .and_then(|index| declarations["declarations"].as_array()?.get(index))
                .and_then(|row| row["signature"].as_str())
            {
                *invocation_signatures
                    .entry(signature.trim().to_owned())
                    .or_default() += 1;
            }
        }
        let tokens: Vec<_> = formula["unresolved_command_classification"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if !tokens.is_empty() {
            *combinations.entry(tokens.join(" + ")).or_default() += 1;
        }
        for token in &tokens {
            let entry = token_rows.entry((*token).to_owned()).or_default();
            if formula["display"] == true {
                entry.1 += 1;
            } else {
                entry.0 += 1;
            }
            if tokens.len() == 1 {
                entry.2 += 1;
            }
            if entry.3.len() < 3 {
                entry
                    .3
                    .push(json!({"path":formula["path"],"line":formula["line"]}));
            }
        }
    }
    let token_summary: BTreeMap<_, _> = token_rows.into_iter().map(|(token, (inline, display, sole, examples))| {
        let direct_effective_declarations = declarations["declarations"].as_array().into_iter().flatten()
            .filter(|row| row["effective"] == true && row["dependencies"].as_array().is_some_and(|deps| deps.iter().any(|dependency| dependency.as_str() == Some(token.as_str()))))
            .count();
        (token, json!({"shape":"unclassified-command-token","direct_effective_declarations":direct_effective_declarations,"inline_occurrences":inline,"display_occurrences":display,"sole_unclassified_command":sole,"examples":examples}))
    }).collect();
    let mut word_rows: DiagnosticWordRows = BTreeMap::new();
    let declaration_rows = declarations["declarations"]
        .as_array()
        .ok_or("diagnostic declaration rows missing")?;
    for (index, row) in declaration_rows.iter().enumerate() {
        for word in row["words"].as_array().into_iter().flatten() {
            let key = (
                word["role"].as_str().unwrap_or_default().to_owned(),
                word["shape"].as_str().unwrap_or_default().to_owned(),
                word["decoded_spelling"]
                    .as_str()
                    .unwrap_or("unresolved")
                    .to_owned(),
            );
            let entry = word_rows.entry(key).or_default();
            entry.0.insert(index);
            entry.2 += 1;
        }
    }
    for (index, formula) in inspected["formulas"]
        .as_array()
        .ok_or("diagnostic formula rows missing")?
        .iter()
        .enumerate()
    {
        for word in formula["words"].as_array().into_iter().flatten() {
            let key = (
                word["role"].as_str().unwrap_or_default().to_owned(),
                word["shape"].as_str().unwrap_or_default().to_owned(),
                word["decoded_spelling"]
                    .as_str()
                    .unwrap_or("unresolved")
                    .to_owned(),
            );
            let entry = word_rows.entry(key).or_default();
            entry.1.insert(index);
            entry.2 += 1;
        }
        for row_index in formula["transitive_declaration_rows"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            for word in usize::try_from(row_index)
                .ok()
                .and_then(|index| declaration_rows.get(index))
                .and_then(|row| row["words"].as_array())
                .into_iter()
                .flatten()
            {
                let key = (
                    word["role"].as_str().unwrap_or_default().to_owned(),
                    word["shape"].as_str().unwrap_or_default().to_owned(),
                    word["decoded_spelling"]
                        .as_str()
                        .unwrap_or("unresolved")
                        .to_owned(),
                );
                word_rows.entry(key).or_default().1.insert(index);
            }
        }
    }
    let words: Vec<_> = word_rows.into_iter().map(|((role, shape, spelling), (declarations, formulas, tokens))| {
        json!({"role":role,"shape":shape,"decoded_spelling":spelling,"declaration_rows":declarations,"formula_occurrences_after_dependency":formulas.len(),"source_word_tokens":tokens})
    }).collect();
    let mut extra_reach = Vec::new();
    for (index, row) in declarations["declarations"]
        .as_array()
        .ok_or("diagnostic declaration rows missing")?
        .iter()
        .enumerate()
    {
        let path = row["path"].as_str().unwrap_or_default();
        if !row["reached"].as_bool().unwrap_or(false)
            || !(path.ends_with("macros_overlap.tex") || path.ends_with("ftoo_typed_tools.tex"))
        {
            continue;
        }
        let consumers: Vec<_> = inspected["formulas"]
            .as_array()
            .ok_or("diagnostic formula rows missing")?
            .iter()
            .filter(|formula| {
                formula["transitive_declaration_rows"]
                    .as_array()
                    .is_some_and(|rows| {
                        rows.iter()
                            .any(|entry| entry.as_u64() == Some(index as u64))
                    })
            })
            .map(|formula| json!({"path":formula["path"],"line":formula["line"]}))
            .collect();
        extra_reach.push(json!({"path":path,"line":row["line"],"command":row["command"],"checking_interfaces":row["checking_interfaces"],"occurrence_count":consumers.len(),"examples":consumers.into_iter().take(3).collect::<Vec<_>>()}));
    }
    let revision = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|error| error.to_string())?;
    let source_revision = revision
        .status
        .success()
        .then(|| String::from_utf8_lossy(&revision.stdout).trim().to_owned());
    Ok(json!({
        "schema":1,"source_revision":source_revision,
        "retained_sources_match":retained_sources_match,
        "input_sha256":digests,"declarations":declarations["declarations"],
        "declaration_family_counts":declarations["family_counts"],
        "formulas":inspected["formulas"],
        "source_inline":source_inline,"source_display":source_display,
        "native_inline_occurrences":native_inline,"native_display_occurrences":native_display,
        "existing_typed_vocabulary_parsed":inspected["existing_typed_vocabulary_parsed"],
        "strict_checked_existing_vocabulary":strict_checked,
        "current_corpus_context_parsed":corpus_context_parsed,
        "unclassified_command_rows":token_summary,"unclassified_command_combinations":combinations,
        "argument_declaration_signatures":argument_declarations,"argument_invocation_states":argument_invocations,"words":words,
        "argument_invocation_signatures":invocation_signatures,
        "extra_file_reachability":extra_reach,
        "would_pass_checked_mathematics":strict_checked,
        "unmeasured_checks_for_generated_candidates":["effective source pairing","catalogue-wide parameterized collisions","strict rendering of unresolved bodies","display body export"],
        "counting_boundary":"declared body source math plus checked English native math occurrences; no generated TeX rescan"
    }))
}

#[allow(clippy::too_many_lines)] // One retained catalogue serves both strict render targets for every eligible source body.
fn diagnostic_existing_renderings(
    inspected: &mut Value,
    declarations: &Value,
    retained_sources_match: bool,
) -> Result<(usize, usize), String> {
    let graph = ftoo_manifest::seed().map_err(|error| format!("diagnostic graph: {error:?}"))?;
    let book = ftoo_manifest::addressing(&graph)
        .map_err(|error| format!("diagnostic addressing: {error:?}"))?;
    let catalogue = ftoo_manifest::notation(&book)
        .map_err(|error| format!("diagnostic catalogue: {error:?}"))?;
    let rendering = if std::env::var_os("FTOO_NOTATION_SUPPORT").is_some() {
        Some(
            crate::prepare_notation(&catalogue)
                .map_err(|error| format!("diagnostic strict support: {error:?}"))?,
        )
    } else {
        None
    };
    let mut strict_checked = 0;
    let mut corpus_context_parsed = 0;
    let mut rendered_bodies: BTreeMap<String, (bool, bool, bool)> = BTreeMap::new();
    for row in inspected["formulas"]
        .as_array_mut()
        .ok_or("diagnostic formula rows missing")?
    {
        if row["display"] == true {
            continue;
        }
        let source = row["source"]
            .as_str()
            .ok_or("diagnostic formula source missing")?
            .to_owned();
        let body = source
            .strip_prefix('$')
            .and_then(|rest| rest.strip_suffix('$'))
            .unwrap_or(&source);
        let corpus = ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, body);
        row["current_corpus_context"] = json!(if corpus.is_ok() {
            "syntax-admitted"
        } else {
            "refused"
        });
        if corpus.is_ok() {
            corpus_context_parsed += 1;
        }
        if row["existing_typed_vocabulary"] != "parsed"
            || row["declaration_closure_incomplete"] == true
        {
            continue;
        }
        let checked_sources = row["transitive_declaration_rows"]
            .as_array()
            .is_none_or(|rows| {
                retained_sources_match
                    && rows.iter().all(|index| {
                        let Some(declaration) = index
                            .as_u64()
                            .and_then(|index| usize::try_from(index).ok())
                            .and_then(|index| {
                                declarations["declarations"]
                                    .as_array()
                                    .and_then(|rows| rows.get(index))
                            })
                        else {
                            return false;
                        };
                        let command = declaration["command"].as_str().unwrap_or_default();
                        catalogue.definitions().iter().any(|entry| {
                            entry.command().trim_start_matches('\\') == command
                                && matches!(
                                    entry.spec().kind(),
                                    ftoo_manifest::DefinitionKind::Inherited { .. }
                                )
                        })
                    })
            });
        if !checked_sources {
            continue;
        }
        let Some(rendering) = &rendering else {
            row["strict_expansion"] = json!("support-unavailable");
            continue;
        };
        if let Some(&(native, screen, complete)) = rendered_bodies.get(body) {
            row["typed_native_spelling"] = json!(if native { "passed" } else { "refused" });
            row["strict_screen_spelling"] = json!(if screen { "passed" } else { "refused" });
            row["strict_expansion"] = json!(if complete {
                "passed"
            } else {
                "refused-or-pending"
            });
            if complete {
                row["collision"] = json!("retained-catalogue-checked");
                row["would_pass_checked_mathematics"] = json!(true);
                strict_checked += 1;
            }
            continue;
        }
        let Ok(parsed) = ftoo_manifest::parse_assembly_math(&catalogue, body) else {
            continue;
        };
        let Ok(checked) = rendering.check_document_expression(parsed.into_draft()) else {
            row["strict_expansion"] = json!("semantic-refusal");
            continue;
        };
        let native = checked.render(ftoo_manifest::RenderTarget::Macro);
        let screen = checked.render(ftoo_manifest::RenderTarget::Unicode);
        let complete = native
            .as_ref()
            .is_ok_and(|result| result.pending_entries().is_empty())
            && screen
                .as_ref()
                .is_ok_and(|result| result.pending_entries().is_empty());
        rendered_bodies.insert(body.to_owned(), (native.is_ok(), screen.is_ok(), complete));
        row["typed_native_spelling"] = json!(if native.is_ok() { "passed" } else { "refused" });
        row["strict_screen_spelling"] = json!(if screen.is_ok() { "passed" } else { "refused" });
        row["strict_expansion"] = json!(if complete {
            "passed"
        } else {
            "refused-or-pending"
        });
        if complete {
            row["collision"] = json!("retained-catalogue-checked");
            row["would_pass_checked_mathematics"] = json!(true);
            strict_checked += 1;
        }
    }
    Ok((strict_checked, corpus_context_parsed))
}

fn residue(
    root: &Path,
    corpus: &CorpusDraft,
    source_bytes: &BTreeMap<String, Vec<u8>>,
    units: &ftoo_manifest::LanguageCheckedUnits,
    heading_units: &BTreeSet<String>,
) -> Result<Value, String> {
    let mut files = Vec::new();
    let mut kinds_total: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    let mut refusals_total: BTreeMap<String, (usize, Vec<Value>)> = BTreeMap::new();
    let mut decoded_total = 0usize;
    let mut unresolved_total = 0usize;
    let mut accounted_total = 0usize;
    for source in &corpus.sources {
        let blob = git_blob(&root.join(&source.path))?;
        let mut kinds: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
        let mut decoded = 0usize;
        let mut unresolved = 0usize;
        let mut native = 0usize;
        let mut nested = 0usize;
        for block in &source.blocks {
            let kind = serde_json::to_value(&block.kind)
                .expect("block kind serializes")
                .as_str()
                .expect("block kind string")
                .to_owned();
            let complete = block.status == BlockStatus::Decoded;
            let counts = kinds.entry(kind.clone()).or_default();
            let total = kinds_total.entry(kind).or_default();
            let lines = block.site.end_line.saturating_sub(block.site.start_line) + 1;
            counts.2 += lines;
            total.2 += lines;
            nested += nested_count(block);
            if matches!(
                block.kind,
                ftoo_manifest::corpus::BlockKind::ExistingNativeInclusion
            ) {
                native += 1;
                counts.0 += 1;
                total.0 += 1;
            } else if complete {
                decoded += 1;
                counts.0 += 1;
                total.0 += 1;
            } else {
                unresolved += 1;
                counts.1 += 1;
                total.1 += 1;
            }
        }
        let text = String::from_utf8_lossy(&source_bytes[&source.path]);
        let mut refusal_kinds: BTreeMap<String, usize> = BTreeMap::new();
        for refusal in source.refusals.iter().filter(|refusal| refusal.is_primary) {
            *refusal_kinds.entry(refusal.code.clone()).or_default() += 1;
            let entry = refusals_total.entry(refusal.code.clone()).or_default();
            entry.0 += 1;
            if entry.1.len() < 3 {
                let line = text
                    .lines()
                    .nth(refusal.site.start_line.saturating_sub(1))
                    .unwrap_or("");
                entry
                    .1
                    .push(json!({"path":source.path,"line":refusal.site.start_line,"source":line}));
            }
        }
        let accounted: usize = source
            .accounting
            .iter()
            .map(|piece| piece.end_byte - piece.start_byte)
            .sum();
        let intervals = source_intervals(
            source,
            &source_bytes[&source.path],
            units,
            heading_units,
            &blob,
        );
        accounted_total += accounted;
        decoded_total += decoded;
        unresolved_total += unresolved;
        let kind_rows: BTreeMap<_, _> = kinds.into_iter().map(|(kind, (fully_decoded, refused, source_line_incidence))|
            (kind, json!({"fully_decoded":fully_decoded,"refused":refused,"source_line_incidence":source_line_incidence}))).collect();
        files.push(json!({
            "path":source.path,"byte_length":source.byte_length,"accounted_bytes":accounted,
            "fully_decoded_outer":decoded,"remaining_outer":unresolved,"existing_native_inclusions":native,
            "nested_occurrences":nested,"unresolved_mathematics":source.math.len(),"kinds":kind_rows,
            "admitted_slot_intervals":intervals,
            "refusal_kinds":refusal_kinds,"first_fault_kinds":refusal_kinds.keys().collect::<Vec<_>>(),
            "all_faults":all_fault_rows(std::slice::from_ref(source), source_bytes)
        }));
    }
    let kind_rows: BTreeMap<_, _> = kinds_total.into_iter().map(|(kind, (fully_decoded, refused, source_line_incidence))|
        (kind, json!({"fully_decoded":fully_decoded,"refused":refused,"source_line_incidence":source_line_incidence}))).collect();
    Ok(json!({
        "schema":1,"source_list_digest":corpus.source_list_digest,"source_count":corpus.sources.len(),
        "fully_decoded_outer":decoded_total,"remaining_outer":unresolved_total,
        "kinds":kind_rows,"refusal_kinds":refusals_total,"all_faults":all_fault_rows(&corpus.sources, source_bytes),
        "accounted_bytes":accounted_total,"source_bytes":source_bytes.values().map(Vec::len).sum::<usize>(),
        "transfer_ready":false,"files":files
    }))
}

fn source_intervals(
    source: &SourceDraft,
    bytes: &[u8],
    units: &ftoo_manifest::LanguageCheckedUnits,
    heading_units: &BTreeSet<String>,
    blob: &str,
) -> Vec<ftoo_manifest::corpus::SlotInterval> {
    admitted_intervals(
        source,
        bytes,
        |unit, document, language| {
            units.units().iter().any(|entry| {
                entry.label().as_str() == unit
                    && entry.document() == document
                    && entry.texts().contains_key(language)
            })
        },
        heading_units,
        |source, start, end| {
            correspondence::paragraph_slot_id(&source.document, &source.path, blob, start, end)
        },
    )
}

/// Read the declared body files, validate source ownership and write diagnostic drafts.
/// # Errors
/// Refuses missing or changed inputs, invalid composition, accounting and unsafe output paths.
/// # Panics
/// Panics only if an internally constructed block kind fails its serde shape, which input bytes cannot arrange.
pub fn dry_run(root: &Path, output: &Path) -> Result<Value, String> {
    let root = root.canonicalize().map_err(|error| error.to_string())?;
    let output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| error.to_string())?
            .join(output)
    };
    if output.exists() {
        return Err("output directory already exists".into());
    }
    let parent = output
        .parent()
        .ok_or("output directory has no parent")?
        .canonicalize()
        .map_err(|error| error.to_string())?;
    let name = output.file_name().ok_or("output directory has no name")?;
    if name == "." || name == ".." {
        return Err("output directory has no usable name".into());
    }
    let output = parent.join(name);
    if output.starts_with(&root) || root.starts_with(&output) {
        return Err("output overlaps the source tree".into());
    }
    let source_list_path = root.join("documents/paper-build/sources.tsv");
    let source_list = fs::read(&source_list_path).map_err(|error| error.to_string())?;
    let list = std::str::from_utf8(&source_list).map_err(|error| error.to_string())?;
    let source_order: Vec<_> = list
        .lines()
        .filter(|path| body_path(path))
        .map(str::to_owned)
        .collect();
    if source_order.len() != 12 || source_order.iter().collect::<BTreeSet<_>>().len() != 12 {
        return Err("declared body corpus must contain twelve distinct sources".into());
    }
    let inclusions = input::import_inclusions(&root).map_err(|error| error.to_string())?;
    let units = crate::load_unit_files(&root).map_err(|error| error.to_string())?;
    let (slots, _) =
        crate::documents::corpus::load(&root, &units).map_err(|error| error.to_string())?;
    let paper_heading_units = heading_unit_ids(&slots, "paper-pilot");
    let explainer_heading_units = heading_unit_ids(&slots, "explainer-pilot");
    let heading_units: BTreeSet<String> = paper_heading_units
        .union(&explainer_heading_units)
        .cloned()
        .collect();
    let mut sources = Vec::new();
    let mut source_bytes = BTreeMap::new();
    for path in &source_order {
        let document = if path.starts_with("documents/paper/explainer/") {
            "explainer-pilot"
        } else {
            "paper-pilot"
        };
        let heading_units = heading_unit_ids(&slots, document);
        let bytes = fs::read(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
        let markers: Vec<_> = inclusions
            .iter()
            .filter(|row| &row.source == path)
            .map(|row| (row.unit.clone(), row.role.clone()))
            .collect();
        let draft: SourceDraft =
            import_source_with_headings(path, &bytes, digest(&bytes), &markers, &heading_units)
                .map_err(|error| error.to_string())?;
        source_bytes.insert(path.clone(), bytes);
        sources.push(draft);
    }
    if fs::read(&source_list_path).map_err(|error| error.to_string())? != source_list {
        return Err("declared source list changed during import".into());
    }
    for (path, bytes) in &source_bytes {
        let current = fs::read(root.join(path)).map_err(|error| error.to_string())?;
        ensure_unchanged(path, bytes, &current).map_err(|error| error.to_string())?;
    }
    let corpus = CorpusDraft {
        schema: 1,
        source_order,
        source_list_digest: digest(&source_list),
        sources,
        transfer_ready: false,
    };
    let mut report = residue(&root, &corpus, &source_bytes, &units, &heading_units)?;
    report["math_catalogue_probe"] = math_catalogue_probe(&root, &corpus, &units, &inclusions)?;
    fs::create_dir(&output).map_err(|error| error.to_string())?;
    serialize(&output.join("draft.json"), &corpus)?;
    serialize(&output.join("residue.json"), &report)?;
    Ok(report)
}
