//! Diagnostic mathematics measurement over captured corpus and retained notation owners.

use super::{digest, input};
use ftoo_manifest::corpus::{BlockDraft, CorpusDraft};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};

fn containing_chain(blocks: &[BlockDraft], at: usize) -> Vec<&BlockDraft> {
    let Some(block) = blocks
        .iter()
        .find(|block| block.site.start_byte <= at && at < block.site.end_byte)
    else {
        return Vec::new();
    };
    let mut chain = vec![block];
    chain.extend(containing_chain(&block.children, at));
    chain
}

type DiagnosticWordRows =
    BTreeMap<(String, String, String), (BTreeSet<usize>, BTreeSet<usize>, usize)>;

fn captured_load_order(main: &str) -> Result<Vec<Value>, String> {
    let inputs = [
        ("data/ftoo_symbols.tex", "local-expl3"),
        ("data/ftoo_symbols_historical.tex", "local-expl3"),
        ("macros_overlap.tex", "expl3-loader"),
        ("ftoo_typed_tools.tex", "expl3-loader"),
        ("data/ftoo_registers.tex", "expl3-loader"),
    ];
    let mut positions = Vec::new();
    let mut previous = 0;
    for (path, regime) in inputs {
        let needle = format!("\\input{{{path}}}");
        let at = main
            .find(&needle)
            .ok_or_else(|| format!("load missing: {path}"))?;
        if at < previous || main[at + needle.len()..].contains(&needle) {
            return Err(format!("load order or occurrence ambiguous: {path}"));
        }
        previous = at + needle.len();
        if regime == "expl3-loader" {
            let on = main[..at].rfind("\\ExplSyntaxOn");
            let off = main[..at].rfind("\\ExplSyntaxOff");
            if on.is_none() || off > on {
                return Err(format!("load regime not proved: {path}"));
            }
        }
        positions.push(json!({"path":path,"byte_offset":at,"regime":regime}));
    }
    let after_last = main[previous..].find("\\ExplSyntaxOff");
    if after_last.is_none() {
        return Err("expl3 loader regime has no closing marker".into());
    }
    Ok(positions)
}

#[allow(clippy::too_many_lines)] // The diagnostic joins one source inventory to one declaration and formula report.
pub(super) fn math_catalogue_probe(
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
    let main_text = fs::read_to_string(root.join("documents/paper/main.tex"))
        .map_err(|error| format!("documents/paper/main.tex: {error}"))?;
    let load_order = captured_load_order(&main_text)?;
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
    let mut display_inputs = Vec::new();
    let mut display_sites = Vec::new();
    for (index, (path, line, source)) in formula_inputs.iter().enumerate() {
        if !source.trim_start().starts_with("\\begin{") {
            continue;
        }
        match ftoo_manifest::corpus::diagnostic_display_rows(source) {
            Ok(rows) => {
                inspected["formulas"][index]["body_export_status"] = json!("direct-display-rows");
                for (ordinal, row) in rows.into_iter().enumerate() {
                    let row_line = line + source[..row.start_byte].matches('\n').count();
                    display_inputs.push((path.clone(), row_line, row.body.clone()));
                    display_sites.push((index, ordinal, row));
                }
            }
            Err(error) => {
                inspected["formulas"][index]["display_export_refusal"] = json!(error);
            }
        }
    }
    let borrowed_rows: Vec<_> = display_inputs
        .iter()
        .map(|(path, line, body)| (path.as_str(), *line, body.as_str()))
        .collect();
    let mut display_probes = ftoo_manifest::DefinitionSpec::diagnostic_formulas(&borrowed_rows)?;
    ftoo_manifest::DefinitionSpec::diagnostic_reachability(
        declarations["declarations"]
            .as_array_mut()
            .ok_or("diagnostic declaration rows missing")?,
        display_probes["formulas"]
            .as_array_mut()
            .ok_or("diagnostic display rows missing")?,
        &declared,
    );
    let _ =
        diagnostic_existing_renderings(&mut display_probes, &declarations, retained_sources_match)?;
    for (row_index, (parent, ordinal, row)) in display_sites.into_iter().enumerate() {
        let probe = &mut display_probes["formulas"][row_index];
        probe["display_parent_index"] = json!(parent);
        probe["display_row_ordinal"] = json!(ordinal);
        probe["source_bytes_relative_to_environment"] = json!([row.start_byte, row.end_byte]);
        probe["structural_tokens"] = json!(row.structural_tokens);
        probe["row_separator"] = json!(row.separator);
        probe["display_row_refusal"] = json!(row.refusal);
        probe["strict_expression_only"] = probe["would_pass_checked_mathematics"].clone();
        probe["would_pass_checked_mathematics"] = json!(false);
    }
    let mut position = 0usize;
    for source in &corpus.sources {
        for formula in &source.math {
            let row = &mut inspected["formulas"][position];
            row["origin"] = json!("body-source");
            row["local_key"] = json!(formula.local_key);
            row["current_importer_parse"] = json!(formula.parse_status);
            row["source_bytes"] = json!([formula.site.start_byte, formula.site.end_byte]);
            let chain = containing_chain(&source.blocks, formula.site.start_byte);
            if let Some(block) = chain.last() {
                row["parent_context"] =
                    serde_json::to_value(&block.kind).map_err(|error| error.to_string())?;
                row["parent_block_index"] = json!(block.local_index);
            }
            row["parent_chain"] = json!(chain.iter().map(|block| json!({
                "kind":block.kind,"local_index":block.local_index,
                "source_bytes":[block.site.start_byte,block.site.end_byte],
                "status":block.status,"children":block.children.iter().map(|child| child.local_index).collect::<Vec<_>>(),
                "events":block.events,
                "other_import_refusals":source.refusals.iter().filter(|fault| {
                    block.site.start_byte <= fault.site.start_byte
                        && fault.site.end_byte <= block.site.end_byte
                        && fault.code != "unresolved mathematics"
                }).map(|fault| json!({"code":fault.code,"reason":fault.reason,"source_bytes":[fault.site.start_byte,fault.site.end_byte]})).collect::<Vec<_>>()
            })).collect::<Vec<_>>());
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
    for row in display_probes["formulas"]
        .as_array_mut()
        .ok_or("diagnostic display rows missing")?
    {
        let Some(parent) = row["display_parent_index"]
            .as_u64()
            .and_then(|index| usize::try_from(index).ok())
        else {
            continue;
        };
        let Some(start) = inspected["formulas"][parent]["source_bytes"][0].as_u64() else {
            continue;
        };
        let Some(relative_start) = row["source_bytes_relative_to_environment"][0].as_u64() else {
            continue;
        };
        let Some(relative_end) = row["source_bytes_relative_to_environment"][1].as_u64() else {
            continue;
        };
        row["source_bytes"] = json!([start + relative_start, start + relative_end]);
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
        "display_rows":display_probes["formulas"],
        "display_row_count":display_inputs.len(),
        "captured_declaration_load":load_order,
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
        "unmeasured_checks_for_generated_candidates":["effective source pairing","catalogue-wide parameterized collisions","strict rendering of unresolved bodies","nested display child export and row event validation"],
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

#[cfg(test)]
mod tests {
    use super::captured_load_order;

    const LOAD: &str = "\\input{data/ftoo_symbols.tex}\n\\input{data/ftoo_symbols_historical.tex}\n\\ExplSyntaxOn\n\\input{macros_overlap.tex}\n\\input{ftoo_typed_tools.tex}\n\\input{data/ftoo_registers.tex}\n\\ExplSyntaxOff";

    #[test]
    fn diagnostic_load_refuses_wrong_order_and_wrong_regime() {
        assert_eq!(captured_load_order(LOAD).unwrap().len(), 5);
        let wrong_order = LOAD.replace(
            "\\input{macros_overlap.tex}\n\\input{ftoo_typed_tools.tex}",
            "\\input{ftoo_typed_tools.tex}\n\\input{macros_overlap.tex}",
        );
        assert!(
            captured_load_order(&wrong_order)
                .unwrap_err()
                .contains("load order")
        );
        let wrong_regime = LOAD.replace("\\ExplSyntaxOn\n", "");
        assert!(
            captured_load_order(&wrong_regime)
                .unwrap_err()
                .contains("load regime")
        );
    }
}
