use super::containers::validate_result_parts;
use super::import::{COMMANDS, Production, production};
use super::*;

#[test]
fn authored_numbering_projection_keeps_strict_conversion_refusals() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../documents/paper/parts");
    let graph = crate::seed().unwrap();
    let book = crate::addressing(&graph).unwrap();
    let catalogue = crate::notation(&book).unwrap();
    for (file, key, environment) in [
        ("partC.tex", "eq:normative:lived-return", "align"),
        ("partG.tex", "eq:T:audited", "equation"),
    ] {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        let projected = decode_authored_equation_numbering(file, &text, 0, text.len()).unwrap();
        assert!(projected.iter().flat_map(|draft| &draft.rows).any(|row| {
            row.label.as_ref().is_some_and(|label| label.key == key)
                || row.tag.as_ref().is_some_and(|tag| tag.key == key)
        }));
        let at = text.find(key).unwrap();
        let begin = text[..at]
            .rfind(&format!("\\begin{{{environment}}}"))
            .unwrap();
        assert!(
            decode_equation(file, &text, begin, &mut |leaf| {
                crate::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                    .map(|parsed| parsed.draft().clone())
                    .map_err(|(range, fault)| format!("{range:?}: {fault:?}"))
            })
            .is_err(),
            "{file}:{key}"
        );
    }
}

#[test]
fn equation_draft_requires_callback_admission() {
    let path = "documents/paper/parts/front.tex";
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../")
            .join(path),
    )
    .unwrap();
    let label_at = source.find("\\label{eq:gen:trich}").unwrap();
    let begin = source[..label_at].rfind("\\begin{equation}").unwrap();
    let equation = super::import::decode_equation_source(path, &source, begin).unwrap();
    let slot = SlotDraft {
        schema: 1,
        id: format!("sec:corpus:{}", "a".repeat(64)),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Equation { draft: equation }],
    };
    assert!(admit_slot(slot.clone(), path, |_, _, _| false).is_err());
    let checked = admit_slot_with_equations(slot, path, |_, _, _| false, &mut |_| {
        Ok(crate::ExprDraft::Literal { value: "x".into() })
    })
    .unwrap();
    assert_eq!(checked.equations().len(), 1);
    assert_eq!(checked.equations()[0].0, vec![0]);
}

#[test]
fn equation_transfer_keeps_its_source_owner_and_rejects_mutation() {
    let path = "documents/paper/parts/equation-fixture.tex";
    let bytes = b"\\begin{equation}x=1\\end{equation}\n";
    let source = import_source(path, bytes, "fixture".into(), &[]).unwrap();
    let equation =
        super::import::decode_equation_source(path, std::str::from_utf8(bytes).unwrap(), 0)
            .unwrap();
    let slot = SlotDraft {
        schema: 1,
        id: format!("sec:corpus:{}", "a".repeat(64)),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Equation { draft: equation }],
    };
    let checked = admit_slot_with_equations(slot.clone(), path, |_, _, _| false, &mut |_| {
        Ok(crate::ExprDraft::Literal { value: "x".into() })
    })
    .unwrap();
    assert_eq!(check_transfer(&checked, &source, path, bytes, 1, 1), Ok(()));
    let mut changed = slot;
    let SlotBlock::Equation { draft } = &mut changed.blocks[0] else {
        unreachable!()
    };
    draft.rows[0]
        .cells
        .push(EquationNodeDraft::EmptyAlignmentCell {
            site: draft.site.clone(),
        });
    assert!(
        admit_slot_with_equations(changed, path, |_, _, _| false, &mut |_| {
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
        .is_err()
    );
}

#[test]
fn dyn_stand_table_sibling_keeps_theorem_refused() {
    let path = "documents/paper/parts/partB.tex";
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../")
            .join(path),
    )
    .unwrap();
    let header = source.find("\\hdr{dyn:stand}").unwrap();
    let begin = source[..header].rfind("\\begin{theorem}").unwrap();
    let end = source[header..].find("\\end{theorem}").unwrap() + header + "\\end{theorem}".len();
    let imported =
        import_source(path, &source.as_bytes()[begin..end], "fixture".into(), &[]).unwrap();
    let parent = &imported.blocks[0];
    assert_eq!(parent.status, BlockStatus::Unresolved);
    assert!(
        parent
            .children
            .iter()
            .any(|child| child.kind == BlockKind::Table)
    );
    assert!(
        !parent
            .children
            .iter()
            .any(|child| matches!(child.fields, BlockFields::Equation { .. }))
    );
}

#[test]
fn gen_trich_definition_owns_one_pending_equation_child() {
    let path = "documents/paper/parts/front.tex";
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../")
            .join(path),
    )
    .unwrap();
    let header = source.find("\\hdr{gen:trich}").unwrap();
    let begin = source[..header].rfind("\\begin{definition}").unwrap();
    let end =
        source[header..].find("\\end{definition}").unwrap() + header + "\\end{definition}".len();
    let imported =
        import_source(path, &source.as_bytes()[begin..end], "fixture".into(), &[]).unwrap();
    let parent = &imported.blocks[0];
    assert_eq!(parent.status, BlockStatus::ResolutionNeeded);
    assert!(matches!(parent.fields, BlockFields::Result { .. }));
    assert_eq!(parent.children.len(), 1);
    assert!(matches!(
        parent.children[0].fields,
        BlockFields::Equation { .. }
    ));
    assert_eq!(parent.children[0].status, BlockStatus::ResolutionNeeded);
}

#[test]
fn inline_math_draft_retains_source_and_rolls_back_on_suffix_failure() {
    let source = draft("Before $x+1$ after.\n");
    let [formula] = source.math.as_slice() else {
        panic!("one formula draft")
    };
    assert_eq!(formula.source, "x+1");
    assert_eq!(formula.site.start_byte, 8);
    assert_eq!(formula.site.end_byte, 11);
    assert!(
        matches!(&source.blocks[0].fields, BlockFields::Paragraph { runs, .. }
        if runs.iter().any(|run| matches!(run, Run::Math { local_key } if local_key == &formula.local_key)))
    );

    let refused = draft("Before $x+1$ \\unknown{tail}.\n");
    assert!(refused.math.iter().all(|row| row.parse_status != "draft"));
    assert!(
        draft("Before $$x$$ after.\n")
            .math
            .iter()
            .all(|row| row.parse_status != "draft")
    );
    assert!(
        draft("Before $ $ after.\n")
            .math
            .iter()
            .all(|row| row.parse_status != "draft")
    );
    assert!(
        draft("Before $x after.\n")
            .math
            .iter()
            .all(|row| row.parse_status != "draft")
    );
}

#[test]
fn plain_block_admission_refuses_wrong_context_and_children() {
    let refrain = SlotDraft {
        schema: 1,
        id: "block:refrain:fixture".into(),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Refrain {
            quoted: false,
            unit: "sec:refrain:plain-fixture".into(),
        }],
    };
    let admitted = |draft| admit_slot(draft, "units/corpus/fixture.toml", |_, _, _| true);
    assert!(admitted(refrain.clone()).is_ok());
    assert_eq!(
        admit_slot(refrain.clone(), "units/corpus/fixture.toml", |_, _, _| {
            false
        }),
        Err(SlotFault::ChildOwner)
    );
    let mut wrong_quote = refrain.clone();
    wrong_quote.blocks = vec![SlotBlock::Refrain {
        quoted: true,
        unit: "sec:refrain:plain-fixture".into(),
    }];
    assert_eq!(
        admitted(wrong_quote),
        Err(SlotFault::ChildOrder { index: 0 })
    );
    let mut wrong_document = refrain.clone();
    wrong_document.document = "explainer-pilot".into();
    assert_eq!(
        admitted(wrong_document),
        Err(SlotFault::ChildOrder { index: 0 })
    );
    let mut mixed = refrain;
    mixed.blocks.push(SlotBlock::Paragraph {
        runs: vec![SlotRun::Text("extra body".into())],
    });
    assert!(admitted(mixed).is_err());
    let mut list = SlotDraft {
        schema: 1,
        id: "block:itemize:fixture".into(),
        document: "explainer-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Itemize {
            items: vec![vec![SlotRun::Text("plain item".into())]],
        }],
    };
    assert!(admitted(list.clone()).is_ok());
    list.document = "paper-pilot".into();
    assert_eq!(admitted(list), Err(SlotFault::ChildOrder { index: 0 }));
    let mut empty = SlotDraft {
        schema: 1,
        id: "block:itemize:empty".into(),
        document: "explainer-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Itemize { items: vec![] }],
    };
    assert_eq!(
        admitted(empty.clone()),
        Err(SlotFault::ChildOrder { index: 0 })
    );
    empty.blocks = vec![SlotBlock::Itemize {
        items: vec![vec![SlotRun::PaperTag {
            command: "\\ftag".into(),
            key: "x:tag".into(),
            star: false,
        }]],
    }];
    assert_eq!(admitted(empty), Err(SlotFault::UnsupportedRun { index: 0 }));
}

fn draft(text: &str) -> SourceDraft {
    import_source(
        "documents/paper/parts/front.tex",
        text.as_bytes(),
        "digest".into(),
        &[],
    )
    .unwrap()
}

#[test]
fn corpus_reference_runs_keep_command_key_and_order() {
    let source = "\\subsection{References}\n\\label{subsec:references}\n\\secgrade{nec}%\nSee \\see{subsec:still:deontic} and \\zcref{app:self-limit}.\n\n";
    let imported = draft(source);
    let paragraph = imported
        .blocks
        .iter()
        .find(|block| block.kind == BlockKind::Paragraph)
        .unwrap();
    assert_eq!(paragraph.status, BlockStatus::Decoded);
    let make = |command: &str| SlotDraft {
        schema: 1,
        id: format!("sec:corpus:{}", "a".repeat(64)),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Paragraph {
            runs: vec![
                SlotRun::Text("See ".into()),
                SlotRun::Reference {
                    command: "\\see".into(),
                    key: "subsec:still:deontic".into(),
                },
                SlotRun::Text(" and ".into()),
                SlotRun::Reference {
                    command: command.into(),
                    key: "app:self-limit".into(),
                },
                SlotRun::Text(".".into()),
            ],
        }],
    };
    let owner = "units/corpus/reference.toml";
    let checked = admit_slot(make("\\zcref"), owner, |_, _, _| false).unwrap();
    assert_eq!(
        check_transfer(
            &checked,
            &imported,
            "documents/paper/parts/front.tex",
            source.as_bytes(),
            4,
            5
        ),
        Ok(())
    );
    assert_eq!(
        admit_slot(make("\\cref"), owner, |_, _, _| false),
        Err(SlotFault::UnsupportedRun { index: 0 })
    );
    let changed = source.replace("\\zcref{app:self-limit}", "\\zcref{app:other}");
    let imported_changed = draft(&changed);
    assert_ne!(
        check_transfer(
            &checked,
            &imported_changed,
            "documents/paper/parts/front.tex",
            changed.as_bytes(),
            4,
            5
        ),
        Ok(())
    );
    assert_eq!(
        draft("See \\papertitlecref{sec:generators}.\n\n").refusals,
        []
    );
}

#[test]
fn semantic_runs_preserve_two_gloss_slots_and_quoted_scope() {
    let source = draft("\\gloss{term}{meaning} and \\quoted{$x$}.\n");
    let BlockFields::Paragraph { runs, .. } = &source.blocks[0].fields else {
        panic!("expected paragraph")
    };
    assert!(matches!(&runs[0], Run::Gloss { term, explanation }
        if matches!(term.as_slice(), [Run::Text { decoded, .. }] if decoded == "term")
        && matches!(explanation.as_slice(), [Run::Text { decoded, .. }] if decoded == "meaning")));
    assert!(
        matches!(&runs[2], Run::Quoted { children } if matches!(children.as_slice(), [Run::Math { .. }]))
    );
    for source in [
        "\\gloss{only}",
        "\\gloss{}{x}",
        "\\quoted{}",
        "\\quoted*{x}",
    ] {
        assert_ne!(draft(source).refusals, []);
    }
}

#[test]
fn invisible_handle_mints_join_only_empty_line_ends_and_keep_order() {
    let path = "documents/paper/parts/front.tex";
    let owner = "units/corpus/handles.toml";
    let source = "\\subsection{Test}\n\\label{subsec:test}\n\\secgrade{nec}%\n\\handle*{P:sig}\\handle*{P:dens}%\nThe body follows.\n\n";
    let imported = draft(source);
    let paragraph = imported
        .blocks
        .iter()
        .find(|block| block.kind == BlockKind::Paragraph)
        .unwrap();
    assert_eq!(paragraph.status, BlockStatus::Decoded);
    let site = crate::UnitSite {
        file: owner.into(),
        path: Vec::new(),
        anchor: crate::SourceAnchor::Unavailable,
        decoded: None,
        occurrence: None,
    };
    let mint = |key: &str| SlotPaperMint {
        selector: key.into(),
        key: key.into(),
        declaration: site.clone(),
        placement: site.clone(),
    };
    let make = |keys: Vec<&str>| SlotDraft {
        schema: 1,
        id: format!("sec:corpus:{}", "a".repeat(64)),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: keys.iter().map(|key| mint(key)).collect(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Paragraph {
            runs: vec![
                SlotRun::InvisibleHandle {
                    key: "P:sig".into(),
                },
                SlotRun::InvisibleHandle {
                    key: "P:dens".into(),
                },
                SlotRun::Text("The body follows.".into()),
            ],
        }],
    };
    let checked = admit_slot(make(vec!["P:sig", "P:dens"]), owner, |_, _, _| false).unwrap();
    assert_eq!(
        check_transfer(
            &checked,
            &imported,
            path,
            source.as_bytes(),
            paragraph.site.start_line,
            paragraph.site.end_line
        ),
        Ok(())
    );
    assert_eq!(
        admit_slot(make(vec!["P:dens", "P:sig"]), owner, |_, _, _| false),
        Err(SlotFault::SourceMint)
    );
    assert_eq!(
        admit_slot(make(vec!["P:sig"]), owner, |_, _, _| false),
        Err(SlotFault::SourceMint)
    );
    let mut mention_before_handle = make(vec!["P:sig"]);
    mention_before_handle.blocks = vec![SlotBlock::Paragraph {
        runs: vec![
            SlotRun::Mention("x".into()),
            SlotRun::InvisibleHandle {
                key: "P:sig".into(),
            },
            SlotRun::Text("The body follows.".into()),
        ],
    }];
    assert_eq!(
        admit_slot(mention_before_handle, owner, |_, _, _| false),
        Err(SlotFault::UnsupportedRun { index: 0 })
    );
    for changed in [
        source.replace("%\nThe body", "% note\nThe body"),
        source.replace("}%\nThe body", "} %\nThe body"),
        source.replace("%\nThe body", "%\n  The body"),
    ] {
        let refused = draft(&changed);
        assert!(
            refused
                .refusals
                .iter()
                .any(|row| row.code == "comment in content")
        );
    }
}

#[test]
fn paragraph_tail_requires_a_captured_source_boundary() {
    let identity = format!("sec:corpus:{}", "a".repeat(64));
    let body = "Recovery of a quantity from observation depends on where the quantity is spent, and\nexactly one configuration has no spend route at all.\n";
    let make_slot = || {
        admit_slot(SlotDraft {
        schema: 1,
        id: identity.clone(),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Paragraph { runs: vec![SlotRun::Text(
            "Recovery of a quantity from observation depends on where the quantity is spent, and exactly one configuration has no spend route at all.".into()
        )] }],
    }, "units/corpus/readability.toml", |_, _, _| false).unwrap()
    };
    let source = format!(
        "\\subsection{{Readability}}\n\\label{{subsec:readability}}\n\\secgrade{{nec}}%\n{body}\n\\begin{{table}}\n\\end{{table}}\n"
    );
    let imported = draft(&source);
    let slot = make_slot();
    assert!(check_transfer(&slot, &imported, &imported.path, source.as_bytes(), 4, 5).is_ok());
    assert_eq!(
        imported
            .paragraph_boundaries
            .iter()
            .find(|row| row.block_index == 1)
            .unwrap()
            .left,
        ParagraphEdge::HeadingTail
    );
    for (changed, first, last, fault) in [
        (
            source.replace("all.\n\n\\begin", "all.\n\\begin"),
            4,
            5,
            SlotFault::SourceBlock { index: 0 },
        ),
        (
            source.replace("\\secgrade{nec}%\n", "\\secgrade{nec}%\n\\par\n"),
            5,
            6,
            SlotFault::SourceBlock { index: 0 },
        ),
        (
            source.replace("and\nexactly", "and\n% split\nexactly"),
            4,
            4,
            SlotFault::SourceBlock { index: 0 },
        ),
        (
            source.replace("and\nexactly", "and\n% split\nexactly"),
            6,
            6,
            SlotFault::SourceBlock { index: 0 },
        ),
    ] {
        let candidate = draft(&changed);
        assert_eq!(
            check_transfer(
                &slot,
                &candidate,
                &candidate.path,
                changed.as_bytes(),
                first,
                last
            ),
            Err(fault)
        );
    }
    let after_table = format!("\\begin{{table}}\n\\end{{table}}\n{body}\n");
    let imported = draft(&after_table);
    assert_eq!(
        check_transfer(
            &slot,
            &imported,
            &imported.path,
            after_table.as_bytes(),
            3,
            4
        ),
        Err(SlotFault::SourceBlock { index: 0 })
    );
}

#[test]
fn a_paper_heading_requires_the_isolated_checked_form() {
    let paragraph = SlotBlock::Paragraph {
        runs: vec![SlotRun::Text("A sentence.".into())],
    };
    let heading = SlotBlock::Heading {
        level: "section".into(),
        star: false,
        title: vec![SlotRun::Text("A heading".into())],
        label: "sec:paper:heading".into(),
    };
    let slot = SlotDraft {
        schema: 1,
        id: "sec:paper:heading".into(),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![heading, paragraph],
    };
    assert_eq!(
        admit_slot(
            slot.clone(),
            "units/corpus/paper-heading.toml",
            |_, _, _| false
        ),
        Err(SlotFault::ChildOrder { index: 0 })
    );
    let mut isolated = slot;
    isolated.blocks.pop();
    assert!(
        admit_slot(
            isolated.clone(),
            "units/corpus/paper-heading.toml",
            |_, _, _| false
        )
        .is_ok()
    );
    let mut wrong_level = isolated.clone();
    if let SlotBlock::Heading { level, .. } = &mut wrong_level.blocks[0] {
        *level = "chapter".into();
    }
    assert_eq!(
        admit_slot(wrong_level, "units/corpus/paper-heading.toml", |_, _, _| {
            false
        }),
        Err(SlotFault::ChildOrder { index: 0 })
    );
    let mut missing_label = isolated.clone();
    if let SlotBlock::Heading { label, .. } = &mut missing_label.blocks[0] {
        label.clear();
    }
    assert_eq!(
        admit_slot(
            missing_label,
            "units/corpus/paper-heading.toml",
            |_, _, _| false
        ),
        Err(SlotFault::ChildOrder { index: 0 })
    );
    let mut unsupported_title = isolated;
    if let SlotBlock::Heading { title, .. } = &mut unsupported_title.blocks[0] {
        title.push(SlotRun::EnSpace);
    }
    assert_eq!(
        admit_slot(
            unsupported_title,
            "units/corpus/paper-heading.toml",
            |_, _, _| false
        ),
        Err(SlotFault::ChildOrder { index: 0 })
    );
}

#[test]
fn an_explainer_heading_with_paragraphs_requires_a_section_id() {
    let mut slot = SlotDraft {
        schema: 1,
        id: "topic:other:heading".into(),
        document: "explainer-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![
            SlotBlock::Heading {
                level: "section".into(),
                star: false,
                title: vec![SlotRun::Text("A heading".into())],
                label: "topic:other:heading".into(),
            },
            SlotBlock::Paragraph {
                runs: vec![SlotRun::Text("A sentence.".into())],
            },
        ],
    };
    assert_eq!(
        admit_slot(slot.clone(), "units/corpus/heading.toml", |_, _, _| false),
        Err(SlotFault::Identity)
    );
    slot.id = "sec:topic:heading".into();
    if let SlotBlock::Heading { label, .. } = &mut slot.blocks[0] {
        *label = slot.id.clone();
    }
    assert!(admit_slot(slot, "units/corpus/heading.toml", |_, _, _| false).is_ok());
}

#[test]
fn paragraph_slot_id_requires_lowercase_hex_digest() {
    let base = SlotDraft {
        schema: 1,
        id: format!("sec:corpus:{}", "a".repeat(64)),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Paragraph {
            runs: vec![SlotRun::Text("A sentence.".into())],
        }],
    };
    assert!(admit_slot(base.clone(), "units/corpus/id.toml", |_, _, _| false).is_ok());
    for id in [
        format!("sec:corpus:{}", "a".repeat(63)),
        format!("sec:corpus:{}Z", "a".repeat(63)),
        format!("sec:corpus:{}A", "a".repeat(63)),
    ] {
        let mut changed = base.clone();
        changed.id = id;
        assert_eq!(
            admit_slot(changed, "units/corpus/id.toml", |_, _, _| false),
            Err(SlotFault::Identity)
        );
    }
}

#[test]
fn selecting_both_pieces_of_a_comment_split_paragraph_refuses() {
    let source = "\\subsection{Readability}\n\\label{subsec:readability}\n\\secgrade{nec}%\nRecovery of a quantity from observation depends on where the quantity is spent, and\n% split\nexactly one configuration has no spend route at all.\n\n";
    let imported = draft(source);
    let slot = admit_slot(
        SlotDraft {
            schema: 1,
            id: format!("sec:corpus:{}", "a".repeat(64)),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![
                SlotBlock::Paragraph {
                    runs: vec![SlotRun::Text("Recovery of a quantity from observation depends on where the quantity is spent, and".into())],
                },
                SlotBlock::Paragraph {
                    runs: vec![SlotRun::Text("exactly one configuration has no spend route at all.".into())],
                },
            ],
        },
        "units/corpus/split.toml",
        |_, _, _| false,
    )
    .unwrap();
    assert_eq!(
        check_transfer(&slot, &imported, &imported.path, source.as_bytes(), 4, 6),
        Err(SlotFault::SourceBlock { index: 0 })
    );
}

#[test]
fn registered_results_decode_real_plain_children() {
    for (part, key, kind, grade) in [
        (
            "partA.tex",
            "f:pool",
            ResultKind::Insight,
            ResultGradeCode::ContAnch,
        ),
        (
            "partC.tex",
            "nrm:modest",
            ResultKind::Definition,
            ResultGradeCode::Nec,
        ),
    ] {
        let path = format!("documents/paper/parts/{part}");
        let source = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../units/fixtures")
                .join(format!(
                    "result-{}-source.tex",
                    if key == "f:pool" { "pool" } else { "modest" }
                )),
        )
        .unwrap();
        let imported = import_source(&path, source.as_bytes(), "digest".into(), &[]).unwrap();
        let opener = format!("\\begin{{{}}}[\\hdr{{{key}}}]", kind.name());
        let expected_line = 1 + source[..source.find(&opener).unwrap()]
            .matches('\n')
            .count();
        let result = imported
            .blocks
            .iter()
            .find(|block| block.site.start_line == expected_line)
            .unwrap();
        assert_eq!(result.kind, BlockKind::TheoremContainer);
        assert_eq!(result.status, BlockStatus::Decoded);
        let BlockFields::Result {
            result_kind: actual,
            header,
            grade: actual_grade,
            parts,
        } = &result.fields
        else {
            panic!("result fields")
        };
        assert_eq!(actual, &kind);
        assert!(matches!(header, ResultHeader::Registered { key: actual, .. } if actual == key));
        assert_eq!(actual_grade.as_ref().unwrap().code, grade);
        let body = &source[result.site.start_byte..result.site.end_byte];
        let body_start = body.find('\n').unwrap() + 1;
        let body_end = body.rfind("\\end{").unwrap();
        let expected_children = body[body_start..body_end]
            .split("\n\n")
            .filter(|paragraph| !paragraph.trim().is_empty())
            .count();
        assert_eq!(result.children.len(), expected_children);
        assert_eq!(result.children[0].status, BlockStatus::Decoded);
        if key == "nrm:modest" {
            assert!(
                parts
                    .iter()
                    .any(|part| part.kind == ResultPartKind::GradeGap
                        && &source[part.site.start_byte..part.site.end_byte]
                            == "\\PaperGradeGap{-2pt}")
            );
        }
        assert!(
            !imported
                .refusals
                .iter()
                .any(|fault| fault.outer_block_index == result.local_index)
        );
    }
}

#[test]
fn result_draft_preserves_key_grade_and_ordered_children() {
    let source = "\\begin{remark}[\\hdr{f:pool}]\nFirst.\n\nSecond.\n\\end{remark}\n";
    let original = draft(source);
    let result = &original.blocks[0];
    assert_eq!(result.status, BlockStatus::Decoded);
    assert_eq!(result.children.len(), 2);
    assert!(matches!(
        &result.fields,
        BlockFields::Result { grade: None, .. }
    ));
    let changed_key = draft(&source.replace("f:pool", "f:poor"));
    let BlockFields::Result {
        header: ResultHeader::Registered { key, .. },
        ..
    } = &changed_key.blocks[0].fields
    else {
        panic!("changed key")
    };
    assert_eq!(key, "f:poor");
    let changed_grade = draft(&source.replace("]\n", "]\\grade{nec}\n"));
    let BlockFields::Result {
        grade: Some(grade), ..
    } = &changed_grade.blocks[0].fields
    else {
        panic!("added grade")
    };
    assert_eq!(grade.code, ResultGradeCode::Nec);
    let mut missing_child = result.children.clone();
    missing_child.pop();
    assert_eq!(
        validate_result_parts(&result.fields, &missing_child, &result.site, source),
        Err("missing result child")
    );
    let mut reordered = result.children.clone();
    reordered.swap(0, 1);
    assert_eq!(
        validate_result_parts(&result.fields, &reordered, &result.site, source),
        Err("reordered result child")
    );
    let mut unaccounted = result.fields.clone();
    if let BlockFields::Result { parts, .. } = &mut unaccounted {
        parts[0].site.end_byte -= 1;
    }
    assert_eq!(
        validate_result_parts(&unaccounted, &result.children, &result.site, source),
        Err("unaccounted result byte")
    );
    let mut wrong_child = result.children.clone();
    wrong_child[0].status = BlockStatus::Unresolved;
    assert_eq!(
        validate_result_parts(&result.fields, &wrong_child, &result.site, source),
        Err("unsupported result child")
    );
    let mut wrong_part = result.fields.clone();
    if let BlockFields::Result { parts, .. } = &mut wrong_part {
        parts[1].kind = ResultPartKind::Closing;
    }
    assert_eq!(
        validate_result_parts(&wrong_part, &result.children, &result.site, source),
        Err("result boundary order")
    );
    let mut wrong_trivia = result.fields.clone();
    if let BlockFields::Result { parts, .. } = &mut wrong_trivia {
        let child = parts
            .iter_mut()
            .find(|part| part.kind == ResultPartKind::Child)
            .unwrap();
        child.kind = ResultPartKind::Trivia;
    }
    assert_eq!(
        validate_result_parts(&wrong_trivia, &result.children, &result.site, source),
        Err("unaccounted result byte")
    );
    let graded_source =
        "\\begin{insight}[\\hdr{x}]\\grade{nec}\\PaperGradeGap{-2pt}\nText.\n\\end{insight}\n";
    let graded = draft(graded_source);
    let mut wrong_grade = graded.blocks[0].fields.clone();
    if let BlockFields::Result {
        grade: Some(grade), ..
    } = &mut wrong_grade
    {
        grade.code = ResultGradeCode::Feas;
    }
    assert_eq!(
        validate_result_parts(
            &wrong_grade,
            &graded.blocks[0].children,
            &graded.blocks[0].site,
            graded_source
        ),
        Err("result grade mismatch")
    );
}

#[test]
fn result_header_and_grade_gap_mutations_refuse() {
    let source = "\\begin{remark}[\\hdr{f:pool}]\nText.\n\\end{remark}\n";
    let result = draft(source);
    let mut wrong_header = result.blocks[0].fields.clone();
    if let BlockFields::Result {
        header: ResultHeader::Registered { key, .. },
        ..
    } = &mut wrong_header
    {
        *key = "f:poor".into();
    }
    assert_eq!(
        validate_result_parts(
            &wrong_header,
            &result.blocks[0].children,
            &result.blocks[0].site,
            source
        ),
        Err("result header mismatch")
    );
    let graded_source =
        "\\begin{insight}[\\hdr{x}]\\grade{nec}\\PaperGradeGap{-2pt}\nText.\n\\end{insight}\n";
    let graded = draft(graded_source);
    let changed_gap = graded_source.replace("\\PaperGradeGap{-2pt}", "\\PaperGradeGap{-3pt}");
    assert_eq!(
        validate_result_parts(
            &graded.blocks[0].fields,
            &graded.blocks[0].children,
            &graded.blocks[0].site,
            &changed_gap
        ),
        Err("result grade-gap mismatch")
    );
}

#[test]
fn result_header_and_child_faults_remain_located() {
    let stray_header = draft("\\hdr{f:pool}\n");
    assert_eq!(stray_header.refusals[0].code, "unsupported command \\hdr");
    let wrong_header = draft("\\begin{insight}[Other]A.\n\\end{insight}\n");
    assert_eq!(wrong_header.refusals[0].code, "unsupported result header");
    let wrong_child = draft("\\begin{insight}[\\hdr{f:pool}]\nA $x$.\n\\end{insight}\n");
    assert_eq!(wrong_child.refusals, Vec::<Refusal>::new());
    assert_eq!(wrong_child.math.len(), 1);
    assert_eq!(wrong_child.math[0].source, "x");
    assert_eq!(wrong_child.math[0].site.start_line, 2);
    let unaccounted =
        draft("\\begin{remark}[\\hdr{x}]\nFirst.\n\\label{y}\nSecond.\n\\end{remark}\n");
    assert_eq!(unaccounted.refusals[0].code, "unaccounted result byte");
    assert_eq!(unaccounted.refusals[0].site.start_line, 3);
    let non_ascii_gap =
        draft("\\begin{remark}[\\hdr{x}]\nFirst.\n\u{a0}\nSecond.\n\\end{remark}\n");
    assert_eq!(non_ascii_gap.refusals[0].code, "unaccounted result byte");
    let bad_grade = draft("\\begin{insight}[\\hdr{x}]\\grade{bad}\nText.\n\\end{insight}\n");
    assert_eq!(bad_grade.refusals[0].code, "unsupported result grade");
    let no_grade =
        draft("\\begin{definition}[\\hdr{x}]\\PaperGradeGap{-2pt}\nText.\n\\end{definition}\n");
    assert_eq!(no_grade.refusals[0].code, "unsupported result layout");
    let long_grade = draft("\\begin{insight}[\\hdr{x}]\\gradeword{nec}\nText.\n\\end{insight}\n");
    assert!(
        long_grade
            .refusals
            .iter()
            .all(|row| row.code != "unsupported result grade")
    );
    assert!(long_grade.blocks[0].children.iter().any(|child| matches!(&child.fields, BlockFields::Paragraph { runs, .. } if runs.iter().any(|run| matches!(run, Run::GradeWord { .. })))));
    let long_header = draft("\\begin{insight}[\\hdrunbacked{x}{y}]\nText.\n\\end{insight}\n");
    assert_eq!(long_header.refusals[0].code, "unsupported result header");
}

#[test]
fn live_unadmitted_header_forms_and_child_targets_are_retained() {
    for (part, form) in [
        ("partA.tex", "\\hdrtitleonly"),
        ("partA.tex", "\\hdrunbacked"),
        ("partE.tex", "\\hdrunbacked"),
    ] {
        let path = format!("documents/paper/parts/{part}");
        let source = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../")
                .join(&path),
        )
        .unwrap();
        let expected_line = 1 + source[..source.find(form).unwrap()].matches('\n').count();
        let imported = import_source(&path, source.as_bytes(), "digest".into(), &[]).unwrap();
        assert!(imported.refusals.iter().any(|fault| fault.is_primary
            && fault.code == "unsupported result header"
            && fault.site.start_line == expected_line));
    }
    let path = "documents/paper/parts/partB.tex";
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../")
            .join(path),
    )
    .unwrap();
    let imported = import_source(path, source.as_bytes(), "digest".into(), &[]).unwrap();
    let result = imported.blocks.iter().find(|block| {
        matches!(&block.fields, BlockFields::Result { header: ResultHeader::Registered { key, .. }, .. } if key == "src:nd")
    }).unwrap();
    let keys: Vec<_> = imported
        .metadata_targets
        .iter()
        .filter(|target| {
            target.site.start_byte >= result.site.start_byte
                && target.site.end_byte <= result.site.end_byte
        })
        .map(|target| target.exact_key.as_str())
        .collect();
    assert_eq!(keys, ["epist:duhem", "op:recess"]);
}

#[test]
fn paragraph_keeps_escaped_punctuation_and_inline_structure() {
    let source = "\\label{sec:test}\n\\PaperParagraph{stretch=2em}A 20\\% share, \\emph{strong words}, and \\ftag{test:key}.\n";
    let result = draft(source);
    assert_eq!(result.byte_length, source.len());
    assert!(
        result
            .events
            .iter()
            .any(|event| event.source.starts_with("\\label"))
    );
    assert!(
        result
            .events
            .iter()
            .any(|event| event.source.starts_with("\\PaperParagraph"))
    );
    let paragraph = result
        .blocks
        .iter()
        .find(|block| block.kind == BlockKind::Paragraph)
        .unwrap();
    assert_eq!(result.blocks.len(), 1);
    let BlockFields::Paragraph { runs, .. } = &paragraph.fields else {
        panic!("paragraph fields")
    };
    assert!(matches!(
        runs.as_slice(),
        [
            Run::Text { decoded: first, .. },
            Run::Style { style, runs: children },
            Run::Text { decoded: middle, .. },
            Run::Tag { key, .. },
            Run::Text { decoded: last, .. },
        ] if first == "A 20% share, "
            && style == "emph"
            && matches!(children.as_slice(), [Run::Text { decoded, .. }] if decoded == "strong words")
            && middle == ", and "
            && key == "test:key"
            && last == ".\n"
    ));
    assert_eq!(paragraph.site.start_byte, source.find("A 20").unwrap());
    assert_eq!(paragraph.site.end_byte, source.len());
    assert_eq!(result.metadata_targets.len(), 2);
    assert_eq!(result.metadata_targets[0].source_command, "\\label");
    assert_eq!(result.metadata_targets[0].exact_key, "sec:test");
    assert_eq!(result.metadata_targets[0].site.start_byte, 0);
    assert_eq!(
        result.metadata_targets[0].site.end_byte,
        "\\label{sec:test}".len()
    );
    assert_eq!(result.metadata_targets[1].source_command, "\\ftag");
    assert_eq!(result.metadata_targets[1].exact_key, "test:key");
    assert_eq!(
        result.metadata_targets[1].site.start_byte,
        source.find("\\ftag").unwrap()
    );
    assert_eq!(result.metadata_targets[1].occurrence, 1);
    assert_eq!(result.refusals.len(), 0);
}

#[test]
fn en_space_is_a_named_intent_and_following_words_remain_content() {
    let first = draft("\\textbf{Ties.}\\enspace Next word.\n");
    let changed = draft("\\textbf{Ties.}\\enspace Other word.\n");
    let BlockFields::Paragraph { runs, .. } = &first.blocks[0].fields else {
        panic!("paragraph fields")
    };
    assert!(
        matches!(runs.as_slice(), [Run::Style { .. }, Run::Text { decoded, spacing_intent }, Run::Text { decoded: following, .. }]
        if decoded == " " && spacing_intent == "en-space" && following == "Next word.\n")
    );
    assert_ne!(first.blocks[0].fields, changed.blocks[0].fields);
    let spaced = draft("Words \\quad and \\qquad follow.\n");
    assert_eq!(spaced.refusals, []);
    let BlockFields::Paragraph { runs, .. } = &spaced.blocks[0].fields else {
        panic!("paragraph fields")
    };
    assert!(matches!(&runs[1], Run::Text { spacing_intent, .. } if spacing_intent == "quad"));
    assert!(matches!(&runs[3], Run::Text { spacing_intent, .. } if spacing_intent == "qquad"));
    let nested = draft("\\emph{word \\quad} remains.\n");
    assert_eq!(nested.blocks[0].status, BlockStatus::Unresolved);
    let line_end = draft("\\textbf{Ties.}\\enspace\nNext word.\n");
    let BlockFields::Paragraph { runs, .. } = &line_end.blocks[0].fields else {
        panic!("paragraph fields")
    };
    assert!(
        matches!(runs.as_slice(), [Run::Style { .. }, Run::Text { decoded, spacing_intent }, Run::Text { decoded: following, .. }]
        if decoded == " " && spacing_intent == "en-space" && following == "Next word.\n")
    );
}

#[test]
fn one_command_table_distinguishes_exact_names() {
    assert_eq!(production("\\enspace"), Some(Production::Spacing));
    assert_eq!(production("\\gradeword"), Some(Production::Mention));
    assert_eq!(production("\\gradewordx"), None);
    assert_eq!(production("\\parencite"), Some(Production::Citation));
    let names: std::collections::BTreeSet<_> = COMMANDS.iter().map(|(name, _)| name).collect();
    assert_eq!(names.len(), COMMANDS.len());
    let prefix =
        draft("\\PaperDisplayParagraphX{equation}{lastline}\\begin{equation}x\\end{equation}\n");
    assert_eq!(
        prefix.refusals[0].code,
        "unsupported command \\PaperDisplayParagraphX"
    );
}

#[test]
fn malformed_hook_argument_refuses_instead_of_absorbing_content() {
    let source = "\\spend{open \\unknown\nNext.\n";
    let result = draft(source);
    assert_eq!(result.refusals[0].code, "unbalanced argument of \\spend");
    assert!(
        result
            .refusals
            .iter()
            .any(|fault| fault.code == "unsupported command \\unknown")
    );
    assert_eq!(result.accounting.last().unwrap().end_byte, source.len());
}

#[test]
fn comment_braces_do_not_close_a_hook_argument() {
    let source = "\\grade{nec% } ignored\nplus}\n";
    let result = draft(source);
    assert_eq!(result.events[0].source, "\\grade{nec% } ignored\nplus}");
}

#[test]
fn refused_block_keeps_each_located_fault() {
    let result = draft("A \\unknown{x}, $x$, and \\unknown{y}.\n");
    assert_eq!(result.blocks.len(), 1);
    assert_eq!(result.refusals.len(), 3);
    assert_eq!(
        result
            .refusals
            .iter()
            .filter(|fault| fault.is_primary)
            .count(),
        1
    );
    assert_eq!(
        result
            .refusals
            .iter()
            .filter(|fault| fault.code == "unsupported command \\unknown")
            .count(),
        2
    );
    assert_eq!(
        result
            .refusals
            .iter()
            .filter(|fault| fault.code == "unresolved mathematics")
            .count(),
        1
    );
    assert!(
        result
            .refusals
            .iter()
            .all(|fault| fault.outer_block_index == 0)
    );
    let comment = draft("A \\emph{first% } ignored\nsecond}.\n");
    assert!(
        comment
            .refusals
            .iter()
            .any(|fault| fault.code == "comment in content")
    );
    let display = draft("\\begin{equation}x\\end{equation}\n");
    assert_eq!(display.refusals, Vec::new());
    assert_eq!(display.blocks[0].status, BlockStatus::ResolutionNeeded);
    assert!(matches!(
        display.blocks[0].fields,
        BlockFields::Equation { .. }
    ));
}

#[test]
fn container_children_begin_after_header_and_group_paragraph_lines() {
    let source =
        "\\begin{remark}[A title]First line\ncontinues.\n\nSecond paragraph.\n\\end{remark}\n";
    let result = draft(source);
    assert_eq!(result.blocks[0].children.len(), 2);
    assert_eq!(
        result.blocks[0].children[0].site.start_byte,
        source.find("First line").unwrap()
    );
    assert_eq!(result.blocks[0].children[0].site.end_line, 2);
    assert_eq!(result.blocks[0].children[1].site.start_line, 4);
    assert_eq!(result.blocks[0].status, BlockStatus::Unresolved);
    let hooked = draft("\\begin{remark}[T]\\grade{nec}\nProse.\n\\end{remark}\n");
    assert_eq!(hooked.blocks[0].children.len(), 1);
    assert_eq!(hooked.blocks[0].children[0].status, BlockStatus::Decoded);
    assert_eq!(hooked.blocks[0].children[0].site.start_line, 2);
    let display = draft(
        "\\begin{remark}[T]\\PaperDisplayParagraph{equation}{lastline}\\begin{equation}\nx\n\\end{equation}\nAfter.\n\\end{remark}\n",
    );
    assert_eq!(display.blocks[0].children[0].kind, BlockKind::Display);
    assert_eq!(display.blocks[0].children[1].kind, BlockKind::Paragraph);
}

#[test]
fn handle_target_is_located_and_refused_runs_propose_nothing() {
    let source = "A \\handle*{act:one} follows.\n";
    let result = draft(source);
    assert_eq!(result.metadata_targets.len(), 1);
    assert_eq!(result.metadata_targets[0].source_command, "\\handle*");
    assert_eq!(result.metadata_targets[0].exact_key, "act:one");
    assert_eq!(result.metadata_targets[0].site.start_byte, 2);
    assert_eq!(
        result.metadata_targets[0].site.end_byte,
        2 + "\\handle*{act:one}".len()
    );
    let refused = draft("A \\handle*{act:one} and \\unknown{word}.\n");
    assert_eq!(refused.metadata_targets.len(), 0);
    assert_eq!(refused.refusals[0].reason, "unsupported command \\unknown");
    let heading = draft("\\section*{A \\handle{act:one}}\n");
    assert_eq!(heading.metadata_targets.len(), 1);
    assert_eq!(
        heading.metadata_targets[0].site.start_byte,
        "\\section*{A ".len()
    );
}

#[test]
fn balanced_container_is_located_residue() {
    let source =
        "\\begin{remark}\n\\begin{equation}x=1\\end{equation}\nThen continues.\n\\end{remark}\n";
    let result = draft(source);
    assert_eq!(result.blocks.len(), 1);
    assert_eq!(result.blocks[0].kind, BlockKind::TheoremContainer);
    assert_eq!(result.refusals[0].reason, "unsupported result header");
    assert_eq!(result.blocks[0].children.len(), 2);
    assert_eq!(result.blocks[0].children[0].kind, BlockKind::Display);
    assert!(matches!(
        result.blocks[0].children[1].fields,
        BlockFields::Paragraph {
            continuation: true,
            ..
        }
    ));
    assert_eq!(result.accounting[0].end_byte, source.len());
}

#[test]
fn braced_table_cell_keeps_its_column() {
    let source = "\\begin{tabular}{cc}\na & {b & c} \\\\\n\\end{tabular}\n";
    let result = draft(source);
    let BlockFields::Table { rows, .. } = &result.blocks[0].fields else {
        panic!("table fields")
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].len(), 2);
    assert_eq!(rows[0][1].text, "b & c");
}

#[test]
fn paragraph_hooks_join_following_lines_and_prefix_commands_do_not_split() {
    let joined = draft("\\PaperParagraph{stretch=2em}The first line\ncontinues here.\n");
    assert_eq!(joined.blocks.len(), 1);
    assert_eq!(joined.refusals.len(), 0);
    assert_eq!(joined.blocks[0].site.end_line, 2);
    let prefix = draft("The first line\n\\gradeword{nec} appears here\nand continues.\n");
    assert_eq!(prefix.blocks.len(), 1);
    assert_eq!(prefix.refusals, []);
    assert!(
        matches!(&prefix.blocks[0].fields, BlockFields::Paragraph { runs, .. }
        if runs.iter().any(|run| matches!(run, Run::GradeWord { word } if word == "nec")))
    );
    assert_eq!(prefix.blocks[0].site.end_line, 3);
    let citation = draft("The first line\n\\parencite{a:key} continues here.\n");
    assert_eq!(citation.blocks.len(), 1);
    assert_eq!(citation.refusals.len(), 0);
}

#[test]
fn simple_texttt_mention_is_located_and_other_bodies_refuse() {
    let source = "A \\texttt{nec} subsection.\n";
    let result = draft(source);
    assert_eq!(result.refusals.len(), 0);
    let BlockFields::Paragraph { runs, .. } = &result.blocks[0].fields else {
        panic!("paragraph fields")
    };
    assert!(
        matches!(runs.as_slice(), [Run::Text { .. }, Run::Mention { text }, Run::Text { .. }] if text == "nec")
    );
    assert_eq!(result.accounting[0].end_byte, source.len());
    for body in ["", "two words", "\\alpha", "a{b}"] {
        let result = draft(&format!("A \\texttt{{{body}}} subsection.\n"));
        assert!(
            result
                .refusals
                .iter()
                .any(|fault| fault.reason == "unsupported mention body")
        );
    }
}

#[test]
fn display_continuation_and_heading_star_are_retained() {
    let result = draft("\\begin{equation}x=1\\end{equation}\nAfterwards.\n");
    assert!(matches!(
        result.blocks[1].fields,
        BlockFields::Paragraph {
            continuation: true,
            ..
        }
    ));
    let heading = draft("\\part*{Unnumbered}\n");
    assert!(matches!(
        heading.blocks[0].fields,
        BlockFields::Heading { star: true, .. }
    ));
}

#[test]
fn environment_names_and_trailing_table_bytes_refuse() {
    for (name, kind) in [
        ("econ", BlockKind::EconomicsBox),
        ("epist", BlockKind::EpistemologyBox),
        ("definition", BlockKind::TheoremContainer),
        ("postulate", BlockKind::TheoremContainer),
        ("insight", BlockKind::TheoremContainer),
    ] {
        let source = format!("\\begin{{{name}}}A\\end{{{name}}}\n");
        let result = draft(&source);
        assert_eq!(result.blocks[0].kind, kind);
        assert_eq!(
            result.refusals[0].code,
            if matches!(name, "definition" | "insight") {
                "unsupported result header".to_owned()
            } else {
                format!("unsupported environment {name}")
            }
        );
    }
    let table = draft("\\begin{tabular}{c}a\\\\\\end{tabular}trailing\n");
    assert_eq!(table.refusals[0].code, "unsupported environment tabular");
}

#[test]
fn unadmitted_virtue_runs_and_unicode_command_names_refuse() {
    for command in ["\\willvirtue{love}", "\\gensym{love}", "\\é{word}"] {
        let result = draft(&format!("A {command}.\n"));
        assert_eq!(result.refusals.len(), 1);
        assert!(result.refusals[0].code.starts_with("unsupported command"));
    }
}

#[test]
fn accounting_mutations_refuse_their_own_fault() {
    let source = "Café.\n\nMore.\n";
    let original = draft(source);
    let mut hole = original.clone();
    hole.accounting[0].start_byte = 1;
    assert!(matches!(
        validate_accounting(&hole, source.as_bytes()),
        Err(ImportFault::Accounting { reason: "hole", .. })
    ));
    let mut overlap = original.clone();
    overlap.accounting[1].start_byte = 0;
    assert!(matches!(
        validate_accounting(&overlap, source.as_bytes()),
        Err(ImportFault::Accounting {
            reason: "overlap",
            ..
        })
    ));
    let mut split = original.clone();
    split.accounting[0].end_byte = 4;
    split.accounting[1].start_byte = 4;
    assert!(matches!(
        validate_accounting(&split, source.as_bytes()),
        Err(ImportFault::Accounting {
            reason: "unicode boundary",
            ..
        })
    ));
    let mut owner = original;
    owner.accounting[0].owner = AccountOwner::Content(100);
    assert!(matches!(
        validate_accounting(&owner, source.as_bytes()),
        Err(ImportFault::Accounting {
            reason: "missing owner",
            ..
        })
    ));
}

#[test]
fn unsupported_command_and_broken_environment_are_not_decoded() {
    let command = draft("A \\unknown{value} word.\n");
    assert_eq!(command.refusals[0].reason, "unsupported command \\unknown");
    assert_eq!(command.refusals[0].site.start_byte, 2);
    assert_eq!(command.refusals[0].site.end_byte, 2 + "\\unknown".len());
    let option = draft("A \\emph[unknown]{value} word.\n");
    assert_eq!(
        option.refusals[0].reason,
        "unsupported optional argument of \\emph"
    );
    assert_eq!(option.refusals[0].site.start_byte, 2);
    assert_eq!(option.refusals[0].site.end_byte, 2 + "\\emph[".len());
    let broken = draft("\\begin{remark}\nunfinished\n");
    assert_eq!(broken.refusals[0].reason, "unbalanced environment");
    assert_eq!(
        broken.accounting.last().unwrap().end_byte,
        broken.byte_length
    );
}

#[test]
fn known_marker_is_not_copied_as_prose() {
    let source = "% generated: sec:test:body\n";
    let result = import_source(
        "documents/paper/parts/front.tex",
        source.as_bytes(),
        "digest".into(),
        &[("sec:test:body".into(), "paragraph".into())],
    )
    .unwrap();
    assert_eq!(result.blocks[0].kind, BlockKind::ExistingNativeInclusion);
    assert!(matches!(
        result.accounting[0].owner,
        AccountOwner::ExistingNative(0)
    ));
    let unowned = draft(source);
    assert_eq!(unowned.refusals[0].reason, "unowned generated marker");
    assert_eq!(unowned.refusals.len(), 1);
    assert!(matches!(
        unowned.accounting[0].owner,
        AccountOwner::Refusal(0)
    ));
    for altered in [
        "  % generated: sec:test:body\n",
        "% generated: sec:test:body\r\n",
        "\\label{sec:other}% generated: sec:test:body\n",
    ] {
        let result = import_source(
            "documents/paper/parts/front.tex",
            altered.as_bytes(),
            "digest".into(),
            &[("sec:test:body".into(), "paragraph".into())],
        )
        .unwrap();
        assert_eq!(result.refusals[0].code, "unowned generated marker");
    }
}

#[test]
fn changed_captured_input_refuses() {
    assert!(matches!(
        ensure_unchanged("source.tex", b"same", b"sane"),
        Err(ImportFault::InputChanged { .. })
    ));
}

#[test]
fn accounting_refusal_owner_must_name_the_first_fault() {
    let source = "A \\unknown{x}, $x$.\n";
    let mut result = draft(source);
    assert_eq!(result.refusals.len(), 2);
    assert!(result.refusals[0].is_primary);
    assert!(!result.refusals[1].is_primary);
    result.accounting[0].owner = AccountOwner::Refusal(1);
    assert!(matches!(
        validate_accounting(&result, source.as_bytes()),
        Err(ImportFault::Accounting {
            reason: "secondary refusal owner",
            ..
        })
    ));
}

#[test]
fn crossing_group_is_located_residue_and_a_broken_group_claims_the_suffix() {
    let crossing = draft("A \\emph{one\n\n two}.\nAfter.\n");
    assert_eq!(
        crossing.refusals[0].reason,
        "argument crosses block boundary"
    );
    assert!(
        crossing
            .blocks
            .iter()
            .any(|block| block.status == BlockStatus::Decoded)
    );
    let broken = draft("A \\emph{one\n\nStill inside.\n");
    assert_eq!(broken.refusals[0].reason, "unbalanced argument of \\emph");
    assert_eq!(
        broken.accounting.last().unwrap().end_byte,
        broken.byte_length
    );
}

#[test]
fn located_inline_keeps_contributing_bytes_and_named_spacing() {
    let source = "A \\textbf{Ties.}\\enspace  Now --- “here”.\n";
    let pieces = located_inline("source.tex", source, 0, source.len()).unwrap();
    for piece in &pieces {
        assert!(source.get(piece.start..piece.end).is_some());
    }
    let dash = pieces
        .iter()
        .find(|piece| piece.semantic == "—" && &source[piece.start..piece.end] == "---")
        .unwrap();
    assert_eq!(dash.end - dash.start, 3);
    let quote = pieces.iter().find(|piece| piece.semantic == "“").unwrap();
    assert_eq!(&source[quote.start..quote.end], "“");
    assert_eq!(quote.end - quote.start, "“".len());
    let spacing = pieces
        .iter()
        .find(|piece| piece.control == Some("en-space"))
        .unwrap();
    assert_eq!(&source[spacing.start..spacing.end], "\\enspace");
    assert!(
        pieces
            .iter()
            .any(|piece| piece.control == Some("strong-open"))
    );
    assert!(
        pieces
            .iter()
            .any(|piece| piece.control == Some("strong-close"))
    );
}

#[test]
fn prose_apostrophe_has_one_located_typographic_contribution() {
    let source = "That is the theory's claim.\n";
    let imported = draft(source);
    let BlockFields::Paragraph { runs, .. } = &imported.blocks[0].fields else {
        panic!("paragraph fields")
    };
    assert!(matches!(runs.as_slice(), [Run::Text { decoded, .. }]
        if decoded.trim_end() == "That is the theory’s claim."));
    let pieces = located_inline("source.tex", source, 0, source.len()).unwrap();
    let apostrophe = pieces.iter().find(|piece| piece.semantic == "’").unwrap();
    assert_eq!(&source[apostrophe.start..apostrophe.end], "'");
    assert_eq!(apostrophe.end - apostrophe.start, 1);
}
#[test]
fn diagnostic_display_rows_keep_order_sites_and_structural_events() {
    let source = "\\begin{align}\na&=b \\label{eq:first}\\\\\nc&=d \\notag\n\\end{align}";
    let rows = super::diagnostic_display_rows(source).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].body.trim(), "a=b");
    assert_eq!(rows[1].body.trim(), "c=d");
    assert_eq!(rows[0].structural_tokens, ["&", "\\label{eq:first}"]);
    assert_eq!(rows[1].structural_tokens, ["&", "\\notag"]);
    assert!(source[rows[0].start_byte..rows[0].end_byte].contains("\\label"));
    assert!(rows[0].end_byte < rows[1].start_byte);
    let changed = source.replace("c&=d", "d&=c");
    let changed_rows = super::diagnostic_display_rows(&changed).unwrap();
    assert_ne!(changed_rows[1].body, rows[1].body);
    let swapped = source
        .replace("a&=b", "c&=d")
        .replace("c&=d \\notag", "a&=b \\notag");
    let swapped_rows = super::diagnostic_display_rows(&swapped).unwrap();
    assert_ne!(swapped_rows[0].body, rows[0].body);
    let omitted = source.replace("c&=d \\notag", "");
    assert_eq!(super::diagnostic_display_rows(&omitted).unwrap().len(), 1);
}

#[test]
fn diagnostic_display_rows_export_nested_children_and_refuse_unclosed_boundaries() {
    assert!(super::diagnostic_display_rows("\\begin{align}a&=b").is_err());
    let source = "\\begin{equation}x+\\begin{cases}a&b\\\\c&d\\end{cases}\\end{equation}";
    let rows = super::diagnostic_display_rows(source).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].children.len(), 2);
    assert_eq!(rows[0].children[0].body, "ab");
    assert_eq!(rows[0].children[1].body, "cd");
    assert_eq!(
        &source[rows[0].children[0].start_byte..rows[0].children[0].end_byte],
        "a&b"
    );
    let reordered = source.replace("a&b\\\\c&d", "c&d\\\\a&b");
    let changed = super::diagnostic_display_rows(&reordered).unwrap();
    assert_ne!(rows[0].children[0].body, changed[0].children[0].body);
    let missing = source.replace("c&d", "");
    let missing_rows = super::diagnostic_display_rows(&missing).unwrap();
    assert_eq!(missing_rows[0].children.len(), 1);
    let unclosed = source.replace("\\end{cases}", "");
    assert!(super::diagnostic_display_rows(&unclosed).is_err());
}

#[test]
fn diagnostic_display_rows_keep_tag_annotations_out_of_math_body() {
    let source = "\\begin{align}x&=y &:& \\eqtag*{eq:test}{some text}\\end{align}";
    let rows = super::diagnostic_display_rows(source).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].body.trim(), "x=y :");
    assert_eq!(rows[0].structural_tokens[2], "&");
    assert_eq!(rows[0].structural_tokens[3], "\\eqtag*{eq:test}{some text}");
    assert!(rows[0].refusal.is_none());
}

#[test]
fn diagnostic_display_rows_record_optional_spacing_after_separator() {
    let source = "\\begin{align}a&=b\\\\[3pt]c&=d\\end{align}";
    let rows = super::diagnostic_display_rows(source).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].separator.as_deref(), Some("\\\\[3pt]"));
    assert_eq!(rows[1].body, "c=d");
    let broken = source.replace("[3pt]", "[3pt");
    assert_eq!(
        super::diagnostic_display_rows(&broken).unwrap_err(),
        "display row spacing option unclosed"
    );
}
