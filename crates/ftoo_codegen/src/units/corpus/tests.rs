use super::*;
use ftoo_manifest::corpus::{ResultKind, SlotRun, import_source, located_inline};

#[test]
fn real_equation_structures_admit_checked_display_leaves() {
    use ftoo_manifest::corpus::{EquationContainer, EquationNodeDraft, GridKind};
    fn grid(node: &EquationNodeDraft, kind: GridKind) -> Option<(usize, usize, usize)> {
        match node {
            EquationNodeDraft::Grid {
                kind: found,
                rows,
                columns,
                rules_after,
                ..
            } if *found == kind => Some((
                rows.len(),
                columns.len(),
                rules_after.iter().filter(|rule| **rule).count(),
            )),
            EquationNodeDraft::Sequence { children, .. } => {
                children.iter().find_map(|child| grid(child, kind))
            }
            EquationNodeDraft::Boxed { child, .. } => grid(child, kind),
            _ => None,
        }
    }
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../documents/paper/parts");
    for (file, label) in [
        ("front.tex", "eq:gen:trich"),
        ("partD.tex", "eq:pr:span-proof"),
    ] {
        let source = std::fs::read_to_string(root.join(file)).unwrap();
        let at = source.find(&format!("\\label{{{label}}}")).unwrap();
        let begin = source[..at].rfind("\\begin{equation}").unwrap();
        let draft = ftoo_manifest::corpus::decode_equation(file, &source, begin, &mut |leaf| {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                .map(|parsed| parsed.draft().clone())
                .map_err(|(range, fault)| format!("{file}:{label}:{range:?}: {fault:?}"))
        })
        .unwrap_or_else(|fault| panic!("{file}:{label}: {fault:?}"));
        assert_eq!(draft.rows.len(), 1);
        let expected = if file == "front.tex" {
            GridKind::Array
        } else {
            GridKind::Pmatrix
        };
        let shape = draft.rows[0]
            .cells
            .iter()
            .find_map(|cell| grid(cell, expected))
            .unwrap();
        assert_eq!(
            shape,
            if file == "front.tex" {
                (4, 3, 1)
            } else {
                (2, 2, 0)
            }
        );
        EquationContainer::admit_with_parser(draft, &mut |_| Err("already parsed".into())).unwrap();
    }
}

#[test]
fn real_equation_structure_and_leaf_grammar_have_distinct_results() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../documents/paper/parts");
    for (file, label, expected_line) in [
        ("partB.tex", "eq:dyn:stand", 881),
        ("partD.tex", "eq:pr:span", 67),
        ("appendices.tex", "eq:recov:component", 254),
    ] {
        let source = std::fs::read_to_string(root.join(file)).unwrap();
        let at = source.find(&format!("\\label{{{label}}}")).unwrap();
        let begin = source[..at].rfind("\\begin{equation}").unwrap();
        let structural = ftoo_manifest::corpus::decode_equation(file, &source, begin, &mut |_| {
            Ok(ftoo_manifest::ExprDraft::Literal { value: "x".into() })
        });
        assert!(structural.is_ok(), "{file}:{label}: {structural:?}");
        let failure = ftoo_manifest::corpus::decode_equation(file, &source, begin, &mut |leaf| {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                .map(|parsed| parsed.draft().clone())
                .map_err(|(range, fault)| format!("{range:?}: {fault:?}"))
        })
        .unwrap_err();
        assert_eq!(failure.0.path, file);
        assert!(failure.0.start_line >= expected_line);
        assert_ne!(failure.1, "");
    }
}

#[test]
fn synthetic_nested_equations_use_checked_corpus_display_leaves() {
    use ftoo_manifest::corpus::{BlockFields, EquationContainer};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    for body in [
        r"\begin{equation}\begin{split}x&y\\&z\end{split}\end{equation}",
        r"\begin{equation}\boxed{\begin{cases}x&y\\[4pt]z&w\end{cases}}\qquad x\end{equation}",
        r"\begin{equation}\boxed{\begin{gathered}x\\y\end{gathered}}\end{equation}",
        r"\begin{align}x&y\notag\\z&w\eqtag*{eq:z}{plain $x$ note}\DisplayClass{dynamics}\end{align}",
        r"\begin{align}x&y\nonumber\\z&w\eqtag{eq:z}{plain $x$ note}\end{align}",
        r"\begin{align}{\DisplayClass{dynamics}x}&y\end{align}",
    ] {
        let source = import_source("fixture.tex", body.as_bytes(), "fixture".into(), &[]).unwrap();
        let BlockFields::Equation { draft } = &source.blocks[0].fields else {
            panic!("equation draft")
        };
        let admitted = EquationContainer::admit_with_parser(draft.clone(), &mut |leaf| {
            let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                .map_err(|(range, fault)| format!("{range:?}: {fault:?}"))?;
            let expression = parsed.draft().clone();
            parsed
                .check_corpus()
                .map_err(|fault| format!("{fault:?}"))?;
            Ok(expression)
        });
        assert!(admitted.is_ok(), "{body}: {admitted:?}");
    }
    let bad_gap = r"\begin{equation}\boxed{\begin{cases}x&y\\[5pt]z&w\end{cases}}\end{equation}";
    let source = import_source("fixture.tex", bad_gap.as_bytes(), "fixture".into(), &[]).unwrap();
    assert!(!matches!(
        source.blocks[0].fields,
        BlockFields::Equation { .. }
    ));
}

#[test]
fn real_span_proof_transfer_refuses_matrix_label_and_export_mutations() {
    use ftoo_manifest::corpus::{
        BlockFields, EquationNodeDraft, GridKind, SlotBlock, SlotDraft, admit_slot_with_equations,
        check_transfer,
    };
    let path = "documents/paper/parts/partD.tex";
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bytes = std::fs::read(root.join(path)).unwrap();
    let source = import_source(path, &bytes, "fixture".into(), &[]).unwrap();
    let block = source
        .blocks
        .iter()
        .find(|block| {
            matches!(&block.fields, BlockFields::Equation { draft }
            if draft.rows[0].label.as_ref().is_some_and(|label| label.key == "eq:pr:span-proof"))
        })
        .unwrap();
    let BlockFields::Equation { draft: equation } = &block.fields else {
        unreachable!()
    };
    let slot = SlotDraft {
        schema: 1,
        id: format!("sec:corpus:{}", "a".repeat(64)),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Equation {
            draft: equation.clone(),
        }],
    };
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let mut parse = |leaf: &str| {
        let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
            .map_err(|(range, fault)| format!("{range:?}: {fault:?}"))?;
        let expression = parsed.draft().clone();
        parsed
            .check_corpus()
            .map_err(|fault| format!("{fault:?}"))?;
        Ok(expression)
    };
    let checked =
        admit_slot_with_equations(slot.clone(), path, |_, _, _| false, &mut parse).unwrap();
    let first = block.site.start_line;
    let last = block.site.end_line;
    assert_eq!(
        check_transfer(&checked, &source, path, &bytes, first, last),
        Ok(())
    );
    let mut duplicate = source.clone();
    let target = duplicate
        .metadata_targets
        .iter()
        .find(|target| target.exact_key == "eq:pr:span-proof")
        .unwrap()
        .clone();
    duplicate.metadata_targets.push(target);
    assert!(check_transfer(&checked, &duplicate, path, &bytes, first, last).is_err());
    let mut shifted = slot.clone();
    let SlotBlock::Equation { draft } = &mut shifted.blocks[0] else {
        unreachable!()
    };
    draft.rows[0].label.as_mut().unwrap().site.start_byte += 1;
    let checked = admit_slot_with_equations(shifted, path, |_, _, _| false, &mut parse).unwrap();
    assert!(check_transfer(&checked, &source, path, &bytes, first, last).is_err());
    let mut changed = slot;
    let SlotBlock::Equation { draft } = &mut changed.blocks[0] else {
        unreachable!()
    };
    let EquationNodeDraft::Sequence { children, .. } = &mut draft.rows[0].cells[0] else {
        panic!("ordered span proof")
    };
    let EquationNodeDraft::Grid {
        kind: GridKind::Pmatrix,
        rows,
        ..
    } = children
        .iter_mut()
        .find(|child| {
            matches!(
                child,
                EquationNodeDraft::Grid {
                    kind: GridKind::Pmatrix,
                    ..
                }
            )
        })
        .unwrap()
    else {
        unreachable!()
    };
    rows[0].cells.swap(0, 1);
    let checked = admit_slot_with_equations(changed, path, |_, _, _| false, &mut parse).unwrap();
    assert!(check_transfer(&checked, &source, path, &bytes, first, last).is_err());
}

#[test]
fn math_locators_bind_ordered_source_and_native_run_sites() {
    let source = "A $x+1$ and $y-2$ end.";
    let pieces = located_inline("fixture.tex", source, 0, source.len()).unwrap();
    let (_, controls) = correspondence::tokenize(&pieces, source).unwrap();
    let selected: Vec<_> = controls
        .iter()
        .filter(|row| row["kind"] == "math")
        .collect();
    assert_eq!(selected.len(), 2);
    assert_eq!(selected[0]["source"], "x+1");
    assert_eq!(selected[1]["source"], "y-2");
    assert_eq!(selected[0]["occurrence"], 0);
    assert_eq!(selected[1]["occurrence"], 1);

    let native = "runs = [{ kind = \"text\", decoded = \"A \" }, { kind = \"math\", source = \"x+1\" }, { kind = \"text\", decoded = \" and \" }, { kind = \"math\", source = \"y-2\" }, { kind = \"text\", decoded = \" end.\" }]";
    let tree = crate::units::toml::parse("fixture.toml", native).unwrap();
    let nodes = &tree
        .fields
        .iter()
        .find(|(key, _, _)| key == "runs")
        .unwrap()
        .2
        .elements;
    let runs = vec![
        SlotRun::Text("A ".into()),
        SlotRun::Math {
            source: "x+1".into(),
        },
        SlotRun::Text(" and ".into()),
        SlotRun::Math {
            source: "y-2".into(),
        },
        SlotRun::Text(" end.".into()),
    ];
    let mapped = correspondence::native_math_controls(&runs, nodes, native).unwrap();
    assert_eq!(mapped.len(), 2);
    assert_eq!(mapped[0]["run"], 1);
    assert_eq!(mapped[1]["run"], 3);
    assert_eq!(mapped[0]["source"], selected[0]["source"]);
    assert_eq!(mapped[1]["source"], selected[1]["source"]);

    let mut missing = runs.clone();
    missing.remove(3);
    assert!(correspondence::native_math_controls(&missing, nodes, native).is_err());
    let mut extra = runs.clone();
    extra.push(SlotRun::Math { source: "z".into() });
    assert!(correspondence::native_math_controls(&extra, nodes, native).is_err());
    let mut changed = runs.clone();
    changed[1] = SlotRun::Math { source: "z".into() };
    assert!(correspondence::native_math_controls(&changed, nodes, native).is_err());
    let mut reordered = runs;
    reordered.swap(1, 3);
    assert!(correspondence::native_math_controls(&reordered, nodes, native).is_err());
}

#[test]
fn heading_marker_owners_exclude_other_slot_kinds_and_documents() {
    let id = "sec:fixture:heading";
    let mut heading = SlotBlock::Heading {
        level: "section".into(),
        star: false,
        title: vec![],
        label: id.into(),
    };
    assert_eq!(
        counted_heading(id, "paper-pilot", &[heading.clone()], "paper-pilot"),
        Some(id)
    );
    assert_eq!(
        counted_heading(id, "explainer-pilot", &[heading.clone()], "paper-pilot"),
        None
    );
    if let SlotBlock::Heading { star, .. } = &mut heading {
        *star = true;
    }
    assert_eq!(
        counted_heading(id, "paper-pilot", &[heading.clone()], "paper-pilot"),
        None
    );
    for excluded in ["part", "coda", "appendix"] {
        let changed = SlotBlock::Heading {
            level: excluded.into(),
            star: false,
            title: vec![],
            label: id.into(),
        };
        assert_eq!(
            counted_heading(id, "paper-pilot", &[changed], "paper-pilot"),
            None
        );
    }
    for block in [
        SlotBlock::Paragraph { runs: vec![] },
        SlotBlock::Result {
            kind: ResultKind::Remark,
            header: ftoo_manifest::corpus::SlotResultHeader::Registered {
                target: String::new(),
                key: String::new(),
            },
            grade: None,
            grade_gap: false,
            children: vec![],
        },
    ] {
        assert_eq!(
            counted_heading(id, "paper-pilot", &[block], "paper-pilot"),
            None
        );
    }
}

fn output(name: &str) -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("ftoo-import-{name}-{}-{nonce}", std::process::id()))
}

fn composition_copy() -> std::path::PathBuf {
    let original = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let copied = output("composition");
    let list = "documents/paper-build/sources.tsv";
    let mut files = vec!["units/documents.toml".to_owned(), list.to_owned()];
    files.extend(
        [
            "documents/paper/data/ftoo_symbols.tex",
            "documents/paper/data/ftoo_symbols_historical.tex",
            "documents/paper/macros_overlap.tex",
            "documents/paper/ftoo_typed_tools.tex",
            "documents/paper/data/ftoo_registers.tex",
            "documents/paper/main.tex",
            "documents/paper/main_explainer.tex.in",
            "tools/paper/prepare.py",
            "tools/paper/meson_adapter.py",
            "tools/notation/check.cjs",
            "tools/notation/package-lock.json",
            "tools/notation/support-digests.json",
            "tools/assembly/native-lock.toml",
            "Cargo.lock",
        ]
        .into_iter()
        .map(str::to_owned),
    );
    let source_list = fs::read_to_string(original.join(list)).unwrap();
    files.extend(
        source_list
            .lines()
            .filter(|path| body_path(path))
            .map(str::to_owned),
    );
    for entry in fs::read_dir(original.join("units/scopes")).unwrap() {
        let entry = entry.unwrap();
        files.push(format!(
            "units/scopes/{}",
            entry.file_name().to_string_lossy()
        ));
    }
    for entry in fs::read_dir(original.join("units/statements")).unwrap() {
        let entry = entry.unwrap();
        files.push(format!(
            "units/statements/{}",
            entry.file_name().to_string_lossy()
        ));
    }
    for file in files {
        let target = copied.join(&file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(original.join(&file), target).unwrap();
    }
    copied
}

#[test]
fn declared_corpus_is_accounted_and_repeatable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let first = output("first");
    let second = output("second");
    let a = dry_run(&root, &first).unwrap();
    let b = dry_run(&root, &second).unwrap();
    assert_eq!(a, b);
    assert_eq!(a["source_count"], 12);
    assert_eq!(a["accounted_bytes"], a["source_bytes"]);
    assert_eq!(a["transfer_ready"], false);
    let draft: Value =
        serde_json::from_slice(&fs::read(first.join("draft.json")).unwrap()).unwrap();
    let source_math = draft["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| source["math"].as_array().unwrap().len())
        .sum::<usize>();
    assert_eq!(
        a["math_catalogue_probe"]["source_inline"].as_u64().unwrap()
            + a["math_catalogue_probe"]["source_display"]
                .as_u64()
                .unwrap(),
        source_math as u64
    );
    assert!(
        a["math_catalogue_probe"]["existing_typed_vocabulary_parsed"]
            .as_u64()
            .unwrap()
            > 0
    );
    let included: BTreeSet<_> = input::import_inclusions(&root)
        .unwrap()
        .into_iter()
        .map(|row| row.unit)
        .collect();
    let checked = crate::load_unit_files(&root).unwrap();
    let native_occurrences = checked
        .units()
        .iter()
        .filter(|unit| included.contains(unit.label().as_str()))
        .filter_map(|unit| unit.texts().get("en"))
        .map(|text| text.occurrences().len())
        .sum::<usize>();
    assert_eq!(
        a["math_catalogue_probe"]["native_inline_occurrences"]
            .as_u64()
            .unwrap()
            + a["math_catalogue_probe"]["native_display_occurrences"]
                .as_u64()
                .unwrap(),
        native_occurrences as u64
    );
    if std::env::var_os("FTOO_NOTATION_SUPPORT").is_some() {
        assert!(
            a["math_catalogue_probe"]["strict_checked_existing_vocabulary"]
                .as_u64()
                .unwrap()
                > 0
        );
    }
    for name in ["insight", "remark", "definition"] {
        let code = format!("unsupported environment {name}");
        assert!(a["all_faults"].get(code.as_str()).is_none());
    }
    let declared_native = fs::read_to_string(root.join("generated/documents/inclusions.tsv"))
        .unwrap()
        .lines()
        .map(|row| row.split_once('\t').unwrap().0)
        .filter(|source| body_path(source))
        .map(|_| 1_u64)
        .sum::<u64>();
    assert_eq!(
        a["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["existing_native_inclusions"].as_u64().unwrap())
            .sum::<u64>(),
        declared_native
    );
    assert_eq!(
        fs::read(first.join("draft.json")).unwrap(),
        fs::read(second.join("draft.json")).unwrap()
    );
    fs::remove_dir_all(first).unwrap();
    fs::remove_dir_all(second).unwrap();
}

#[test]
fn all_fault_rows_count_occurrences_blocks_and_solo_clears() {
    let path = "documents/paper/parts/example.tex";
    let source = "A \\unknown{x}, $x$, and \\unknown{y}.\n\nOnly \\unadmittedskip.\n";
    let draft = import_source(path, source.as_bytes(), "digest".into(), &[]).unwrap();
    let bytes = BTreeMap::from([(path.to_owned(), source.as_bytes().to_vec())]);
    let rows = all_fault_rows(&[draft], &bytes);
    assert_eq!(rows["unsupported command \\unknown"]["occurrences"], 2);
    assert_eq!(rows["unsupported command \\unknown"]["blocks"], 1);
    assert_eq!(rows["unsupported command \\unknown"]["sole_kind_blocks"], 0);
    assert_eq!(rows["unresolved mathematics"]["occurrences"], 1);
    assert_eq!(
        rows["unsupported command \\unadmittedskip"]["sole_kind_blocks"],
        1
    );
    let display_source = "\\begin{equation}x\\end{equation}\n";
    let display = import_source(path, display_source.as_bytes(), "digest".into(), &[]).unwrap();
    assert_eq!(display.math.len(), 1);
    let display_bytes = BTreeMap::from([(path.to_owned(), display_source.as_bytes().to_vec())]);
    let display_rows = all_fault_rows(&[display], &display_bytes);
    assert_eq!(display_rows.as_object().unwrap().len(), 0);
    let unsupported = "\\begin{gather}x\\end{gather}\n";
    let unsupported_draft =
        import_source(path, unsupported.as_bytes(), "digest".into(), &[]).unwrap();
    let unsupported_bytes = BTreeMap::from([(path.to_owned(), unsupported.as_bytes().to_vec())]);
    let unsupported_rows = all_fault_rows(&[unsupported_draft], &unsupported_bytes);
    assert_eq!(
        unsupported_rows["unsupported environment gather"]["sole_kind_blocks"],
        1
    );
    let nested_source = "\\begin{theorem}\nA.\n\\begin{equation}x\\end{equation}\n\\end{theorem}\n";
    let nested = import_source(path, nested_source.as_bytes(), "digest".into(), &[]).unwrap();
    let nested_bytes = BTreeMap::from([(path.to_owned(), nested_source.as_bytes().to_vec())]);
    let nested_rows = all_fault_rows(&[nested], &nested_bytes);
    assert_eq!(nested_rows["unresolved mathematics"]["blocks"], 1);
    assert!(
        nested_rows
            .get("unsupported environment equation")
            .is_none()
    );
}

#[test]
fn live_result_child_faults_enter_the_all_faults_table() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut drafts = Vec::new();
    let mut bytes = BTreeMap::new();
    for part in ["front.tex", "partB.tex"] {
        let path = format!("documents/paper/parts/{part}");
        let source = fs::read(root.join(&path)).unwrap();
        drafts.push(import_source(&path, &source, "digest".into(), &[]).unwrap());
        bytes.insert(path, source);
    }
    let front = &drafts[0];
    let goods = front
        .blocks
        .iter()
        .find(|block| block.site.start_line == 80)
        .unwrap();
    assert!(
        !front
            .refusals
            .iter()
            .any(|fault| fault.outer_block_index == goods.local_index)
    );
    assert!(
        front
            .refusals
            .iter()
            .any(|fault| fault.code == "unresolved mathematics")
    );
    for (part, key, code) in [
        (
            "partB.tex",
            "dyn:polar",
            "unsupported command \\DisplayClass",
        ),
        ("partB.tex", "dyn:jac", "unsupported command \\DisplayClass"),
    ] {
        let draft = drafts
            .iter()
            .find(|draft| draft.path.ends_with(part))
            .unwrap();
        let text = std::str::from_utf8(&bytes[&draft.path]).unwrap();
        let opener = format!("\\hdr{{{key}}}");
        let line = 1 + text[..text.find(&opener).unwrap()].matches('\n').count();
        let block = draft
            .blocks
            .iter()
            .find(|block| block.site.start_line == line)
            .unwrap();
        assert!(
            draft
                .refusals
                .iter()
                .any(|fault| fault.outer_block_index == block.local_index
                    && fault.code == code
                    && !fault.is_primary)
        );
        let mut one = draft.clone();
        one.refusals
            .retain(|fault| fault.outer_block_index == block.local_index);
        let single = all_fault_rows(&[one], &bytes);
        assert_eq!(single[code]["blocks"], 1);
    }
    let rows = all_fault_rows(&drafts, &bytes);
    assert!(rows["unresolved mathematics"]["blocks"].as_u64().unwrap() > 0);
    assert!(
        rows["unsupported command \\DisplayClass"]["blocks"]
            .as_u64()
            .unwrap()
            >= 2
    );
    for name in ["insight", "remark", "definition"] {
        let code = format!("unsupported environment {name}");
        assert!(rows.get(code.as_str()).is_none());
    }
}

#[test]
fn output_inside_a_source_directory_refuses_before_writing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = root.join("generated/import-dry-run-test");
    assert!(
        dry_run(&root, &output)
            .unwrap_err()
            .contains("output overlaps the source tree")
    );
    assert!(!output.exists());
}

#[test]
fn duplicate_and_missing_composition_declarations_are_not_native_inclusions() {
    let copied = composition_copy();
    fs::copy(
        copied.join("units/scopes/front.toml"),
        copied.join("units/scopes/front-copy.toml"),
    )
    .unwrap();
    let fault = input::import_inclusions(&copied).unwrap_err().to_string();
    assert!(fault.contains("duplicate source"), "{fault}");
    fs::remove_file(copied.join("units/scopes/front-copy.toml")).unwrap();
    fs::remove_file(copied.join("units/scopes/front.toml")).unwrap();
    let out = output("missing-composition");
    let report = dry_run(&copied, &out).unwrap();
    let marker_count = fs::read_to_string(copied.join("documents/paper/parts/front.tex"))
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("% generated: "))
        .count();
    assert!(marker_count > 1);
    assert_eq!(
        report["refusal_kinds"]["unowned generated marker"][0],
        marker_count
    );
    fs::remove_dir_all(out).unwrap();
    fs::remove_dir_all(copied).unwrap();
}
