//! Diagnostic mathematics measurement over captured corpus and retained notation owners.

use super::{digest, input};
use ftoo_manifest::CandidateKey;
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

/// Try each reached effective component, then check its union as one catalogue.
/// The result remains diagnostic data and cannot enter document production.
#[allow(clippy::too_many_lines)] // Keep component closure and its two consumer outcomes in one diagnostic result.
fn candidate_closure(
    captured: &[(&str, &str)],
    rows: &mut [Value],
    formulas: &mut [Value],
    display_rows: &mut [Value],
) -> Result<Value, String> {
    let graph = ftoo_manifest::seed().map_err(|error| format!("candidate graph: {error:?}"))?;
    let book = ftoo_manifest::addressing(&graph)
        .map_err(|error| format!("candidate addressing: {error:?}"))?;
    let retained = ftoo_manifest::notation(&book)
        .map_err(|error| format!("candidate retained catalogue: {error:?}"))?;
    let retained_commands: BTreeSet<_> = retained
        .definitions()
        .iter()
        .filter(|definition| {
            matches!(
                definition.spec().kind(),
                ftoo_manifest::DefinitionKind::Inherited { .. }
            )
        })
        .map(|definition| {
            definition
                .spec()
                .command()
                .trim_start_matches('\\')
                .to_owned()
        })
        .collect();
    let effective: BTreeMap<String, usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| row["effective"] == true)
        .filter_map(|(index, row)| {
            row["command"]
                .as_str()
                .map(|command| (command.to_owned(), index))
        })
        .collect();
    let mut accepted = BTreeSet::new();
    let mut outcomes = BTreeMap::new();
    for index in 0..rows.len() {
        if rows[index]["effective"] != true || rows[index]["reached"] != true {
            continue;
        }
        if rows[index]["command"]
            .as_str()
            .is_some_and(|command| retained_commands.contains(command))
        {
            continue;
        }
        let mut pending = vec![index];
        let mut component = BTreeSet::new();
        while let Some(at) = pending.pop() {
            if !component.insert(at) {
                continue;
            }
            for dependency in rows[at]["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                if let Some(next) = effective.get(dependency) {
                    pending.push(*next);
                }
            }
        }
        let keys = candidate_keys(captured, rows, &component, &retained_commands)?;
        let command = rows[index]["command"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        if keys.is_empty() {
            outcomes.insert(command, json!({"status":"refused","reason":"candidate signature has no finite variants","component_rows":component}));
            continue;
        }
        match ftoo_manifest::diagnostic_notation(&book, captured, &keys) {
            Ok(_) => {
                accepted.extend(component.iter().copied());
                outcomes.insert(
                    command,
                    json!({"status":"checked","component_rows":component}),
                );
            }
            Err(reason) => {
                outcomes.insert(
                    command,
                    json!({"status":"refused","reason":reason,"component_rows":component}),
                );
            }
        }
    }
    let union = candidate_keys(captured, rows, &accepted, &retained_commands)?;
    let union_result = ftoo_manifest::diagnostic_notation(&book, captured, &union);
    let (status, reason, formula_summary) = match union_result {
        Ok(checked) => {
            let mut summary = BTreeMap::new();
            if std::env::var_os("FTOO_NOTATION_SUPPORT").is_some() {
                let renderable = match crate::prepare_diagnostic_notation(&checked) {
                    Ok(renderable) => renderable,
                    Err(error) => {
                        return Ok(json!({"per_command":outcomes,
                        "closed_component_rows":accepted,"union_candidate_keys":union.len(),
                        "union_status":"checked","union_refusal":null,
                        "strict_consumer_refusal":format!("{error:?}"),"formula_summary":null}));
                    }
                };
                let definitions: Vec<_> = checked
                    .definitions()
                    .iter()
                    .map(|definition| definition.spec().clone())
                    .collect();
                let scoped = renderable.with_support_scope(|| {
                    for row in formulas.iter_mut().chain(display_rows.iter_mut()) {
                        let origin = if row.get("display_parent_index").is_some() {
                            "display-child"
                        } else {
                            "formula"
                        };
                        if row["display"] == true && origin == "formula" {
                            continue;
                        }
                        if row["display_child_count"]
                            .as_u64()
                            .is_some_and(|count| count > 0)
                        {
                            row["generated_candidate_result"] =
                                json!("nested-child-aggregation-unmeasured");
                            continue;
                        }
                        let has_generated = row["transitive_declaration_rows"]
                            .as_array()
                            .is_some_and(|dependencies| {
                                dependencies.iter().any(|value| {
                                    value
                                        .as_u64()
                                        .and_then(|index| usize::try_from(index).ok())
                                        .is_some_and(|index| accepted.contains(&index))
                                })
                            });
                        if !has_generated {
                            row["generated_candidate_result"] =
                                json!("retained-or-unresolved-only");
                            continue;
                        }
                        let dependencies_closed = row["transitive_declaration_rows"]
                            .as_array()
                            .is_some_and(|dependencies| {
                                dependencies.iter().all(|value| {
                                    value
                                        .as_u64()
                                        .and_then(|index| usize::try_from(index).ok())
                                        .is_some_and(|index| {
                                            accepted.contains(&index)
                                                || rows[index]["command"].as_str().is_some_and(
                                                    |command| retained_commands.contains(command),
                                                )
                                        })
                                })
                            });
                        if !dependencies_closed || row["dependency_cycle"] == true {
                            row["generated_candidate_result"] = json!("unresolved-component");
                            *summary.entry("unresolved-component").or_insert(0usize) += 1;
                            continue;
                        }
                        if row["contextual_requirements"]
                            .as_array()
                            .is_some_and(|items| !items.is_empty())
                            || row["unresolved_command_classification"]
                                .as_array()
                                .is_some_and(|items| !items.is_empty())
                        {
                            row["generated_candidate_result"] =
                                json!("unresolved-context-or-command");
                            *summary
                                .entry("unresolved-context-or-command")
                                .or_insert(0usize) += 1;
                            continue;
                        }
                        let source = row["source"].as_str().unwrap_or_default();
                        let body = source
                            .strip_prefix('$')
                            .and_then(|rest| rest.strip_suffix('$'))
                            .unwrap_or(source);
                        let parsed = ftoo_manifest::ParsedAssemblyMath::diagnostic_source(
                            checked.primitives(),
                            &definitions,
                            body,
                        );
                        let result = parsed
                            .map_err(|fault| format!("source parse: {fault:?}"))
                            .and_then(|parsed| {
                                renderable
                                    .check_document_expression(parsed.into_draft())
                                    .map_err(|fault| format!("checked expression: {fault:?}"))
                            })
                            .and_then(|expression| {
                                let native = expression
                                    .render(ftoo_manifest::RenderTarget::Macro)
                                    .map_err(|fault| format!("native: {fault:?}"))?;
                                let screen = expression
                                    .render(ftoo_manifest::RenderTarget::Unicode)
                                    .map_err(|fault| format!("strict screen: {fault:?}"))?;
                                if !native.pending_entries().is_empty()
                                    || !screen.pending_entries().is_empty()
                                {
                                    return Err("pending strict entries".into());
                                }
                                Ok(())
                            });
                        match result {
                            Ok(()) => {
                                row["generated_candidate_result"] = json!("passed-both-consumers");
                                *summary.entry("passed-both-consumers").or_insert(0usize) += 1;
                            }
                            Err(reason) => {
                                row["generated_candidate_result"] = json!("refused");
                                row["generated_candidate_refusal"] = json!(reason);
                                *summary.entry("refused").or_insert(0usize) += 1;
                            }
                        }
                    }
                    Ok::<(), Box<crate::notation::NotationAdapterFault>>(())
                });
                if let Err(error) = scoped {
                    return Ok(json!({"per_command":outcomes,
                        "closed_component_rows":accepted,"union_candidate_keys":union.len(),
                        "union_status":"checked","union_refusal":null,
                        "strict_consumer_refusal":format!("{error:?}"),"formula_summary":null}));
                }
            }
            ("checked", Value::Null, json!(summary))
        }
        Err(reason) => ("refused", json!(reason), Value::Null),
    };
    Ok(
        json!({"per_command":outcomes,"closed_component_rows":accepted,
        "union_candidate_keys":union.len(),"union_status":status,"union_refusal":reason,
        "formula_summary":formula_summary}),
    )
}

/// Probe keys are self-keyed from decoded headers; production needs an independently tracked inventory.
fn candidate_keys(
    captured: &[(&str, &str)],
    rows: &[Value],
    selected: &BTreeSet<usize>,
    retained: &BTreeSet<String>,
) -> Result<Vec<CandidateKey>, String> {
    let mut keys = Vec::new();
    for index in selected {
        let row = &rows[*index];
        if row["command"]
            .as_str()
            .is_some_and(|command| retained.contains(command))
        {
            continue;
        }
        let path = row["path"]
            .as_str()
            .ok_or("candidate source path missing")?;
        let source = captured
            .iter()
            .find(|(name, _)| *name == path)
            .ok_or_else(|| format!("candidate source missing: {path}"))?
            .1;
        let start = row["declaration_bytes"][0]
            .as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .ok_or("candidate start missing")?;
        let end = row["declaration_bytes"][1]
            .as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .ok_or("candidate end missing")?;
        let declaration = source
            .get(start..end)
            .ok_or("candidate source range invalid")?;
        for state in row["optional_states"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            keys.push(CandidateKey {
                command: row["command"]
                    .as_str()
                    .ok_or("candidate command missing")?
                    .to_owned(),
                signature: row["signature"]
                    .as_str()
                    .ok_or("candidate signature missing")?
                    .chars()
                    .filter(|scalar| !scalar.is_whitespace())
                    .collect(),
                variant: state.to_owned(),
                source_path: path.to_owned(),
                source_declaration: declaration.to_owned(),
            });
        }
    }
    Ok(keys)
}

fn append_display_row(
    parent_formula: usize,
    ordinal: usize,
    parent_row: Option<usize>,
    row: ftoo_manifest::corpus::DiagnosticDisplayRow,
    out: &mut Vec<(
        usize,
        usize,
        Option<usize>,
        ftoo_manifest::corpus::DiagnosticDisplayRow,
    )>,
) {
    let index = out.len();
    let children = row.children.clone();
    out.push((parent_formula, ordinal, parent_row, row));
    for (child_ordinal, child) in children.into_iter().enumerate() {
        append_display_row(parent_formula, child_ordinal, Some(index), child, out);
    }
}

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
    let mut display_sites = Vec::new();
    for (index, (_, _, source)) in formula_inputs.iter().enumerate() {
        if !source.trim_start().starts_with("\\begin{") {
            continue;
        }
        match ftoo_manifest::corpus::diagnostic_display_rows(source) {
            Ok(rows) => {
                inspected["formulas"][index]["body_export_status"] = json!("direct-display-rows");
                for (ordinal, row) in rows.into_iter().enumerate() {
                    append_display_row(index, ordinal, None, row, &mut display_sites);
                }
            }
            Err(error) => {
                inspected["formulas"][index]["display_export_refusal"] = json!(error);
            }
        }
    }
    let display_inputs: Vec<_> = display_sites
        .iter()
        .map(|(parent, _, _, row)| {
            let (path, line, source) = &formula_inputs[*parent];
            (
                path.clone(),
                line + source[..row.start_byte].matches('\n').count(),
                row.body.clone(),
            )
        })
        .collect();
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
    let _ = diagnostic_existing_renderings(
        &mut display_probes,
        &declarations,
        retained_sources_match,
        true,
    )?;
    for (row_index, (parent, ordinal, parent_row, row)) in display_sites.into_iter().enumerate() {
        let probe = &mut display_probes["formulas"][row_index];
        probe["display_parent_index"] = json!(parent);
        probe["display_row_ordinal"] = json!(ordinal);
        probe["display_parent_row"] = json!(parent_row);
        probe["display_child_count"] = json!(row.children.len());
        probe["source_bytes_relative_to_environment"] = json!([row.start_byte, row.end_byte]);
        probe["structural_tokens"] = json!(row.structural_tokens);
        probe["row_separator"] = json!(row.separator);
        probe["display_row_refusal"] = json!(row.refusal);
        probe["structural_admission"] = json!(if row.refusal.is_none() {
            "decoded"
        } else {
            "refused"
        });
        probe["leaf_grammar"] = probe["current_corpus_context"].clone();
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
    let candidate_result = candidate_closure(
        &borrowed,
        declarations["declarations"]
            .as_array_mut()
            .ok_or("diagnostic declaration rows missing")?,
        inspected["formulas"]
            .as_array_mut()
            .ok_or("diagnostic formula rows missing")?,
        display_probes["formulas"]
            .as_array_mut()
            .ok_or("diagnostic display rows missing")?,
    )?;
    let (strict_checked, corpus_context_parsed) = diagnostic_existing_renderings(
        &mut inspected,
        &declarations,
        retained_sources_match,
        false,
    )?;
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
        "generated_candidate_closure":candidate_result,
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
        "unmeasured_checks_for_generated_candidates":["finite optional-state lowering","live checking-interface effects","strict rendering of unresolved bodies","nested display child aggregation and structural event validation","complete parent and screen-profile admission"],
        "counting_boundary":"declared body source math plus checked English native math occurrences; no generated TeX rescan"
    }))
}

#[allow(clippy::too_many_lines)] // One retained catalogue serves both strict render targets for every eligible source body.
fn diagnostic_existing_renderings(
    inspected: &mut Value,
    declarations: &Value,
    retained_sources_match: bool,
    display_rows: bool,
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
    let mut run = || -> Result<(), String> {
        for row in inspected["formulas"]
            .as_array_mut()
            .ok_or("diagnostic formula rows missing")?
        {
            if !display_rows && row["display"] == true {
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
            let corpus = if display_rows || row["parent_context"] == "display" {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, body)
            } else {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, body)
            };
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
            let checked_sources =
                row["transitive_declaration_rows"]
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
            row["strict_screen_spelling"] =
                json!(if screen.is_ok() { "passed" } else { "refused" });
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
        Ok(())
    };
    if let Some(rendering) = &rendering {
        rendering
            .with_support_scope(|| Ok::<_, Box<crate::notation::NotationAdapterFault>>(run()))
            .map_err(|error| format!("diagnostic strict support: {error:?}"))??;
    } else {
        run()?;
    }
    Ok((strict_checked, corpus_context_parsed))
}

#[cfg(test)]
mod tests {
    use super::{candidate_closure, captured_load_order};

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

    #[test]
    fn diagnostic_candidate_union_checks_reached_components() {
        let source = "\\NewDocumentCommand{\\Gleaf}{}{\\ensuremath{x}}\n\\NewDocumentCommand{\\Guse}{}{\\ensuremath{\\Gleaf}}";
        let mut report =
            ftoo_manifest::DefinitionSpec::diagnostic_declarations(&[("fixture.tex", source)])
                .unwrap();
        let rows = report["declarations"].as_array_mut().unwrap();
        for row in rows.iter_mut() {
            row["effective"] = serde_json::json!(true);
            row["reached"] = serde_json::json!(true);
        }
        let measured =
            candidate_closure(&[("fixture.tex", source)], rows, &mut [], &mut []).unwrap();
        assert_eq!(measured["union_status"], "checked");
        assert_eq!(measured["union_candidate_keys"], 2, "{measured}");
        assert_eq!(measured["per_command"]["Gleaf"]["status"], "checked");
        assert_eq!(measured["per_command"]["Guse"]["status"], "checked");
    }

    #[test]
    fn support_required_diagnostic_probe_checks_actual_generated_use() {
        let source = "\\NewDocumentCommand{\\Gleaf}{}{\\ensuremath{x}}";
        let mut report =
            ftoo_manifest::DefinitionSpec::diagnostic_declarations(&[("fixture.tex", source)])
                .unwrap();
        let rows = report["declarations"].as_array_mut().unwrap();
        rows[0]["effective"] = serde_json::json!(true);
        rows[0]["reached"] = serde_json::json!(true);
        let mut formulas = [serde_json::json!({"source":"$\\Gleaf$","display":false,
            "transitive_declaration_rows":[0],"dependency_cycle":false,
            "contextual_requirements":[],"unresolved_command_classification":[]})];
        let measured =
            candidate_closure(&[("fixture.tex", source)], rows, &mut formulas, &mut []).unwrap();
        assert_eq!(measured["union_status"], "checked");
        assert_eq!(
            formulas[0]["generated_candidate_result"],
            "passed-both-consumers"
        );
    }
}
