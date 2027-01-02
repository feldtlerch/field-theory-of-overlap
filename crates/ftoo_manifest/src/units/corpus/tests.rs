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

fn stored_relation(end_byte: usize) -> Result<EquationContainer, (Site, String)> {
    let path = "relation.tex";
    let paper = r"\begin{equation}=x+y\end{equation}";
    let mut draft = super::import::decode_equation_source(path, paper, 0).unwrap();
    draft.rows[0].cells[0] = EquationNodeDraft::RawMath {
        source: "=x+y".into(),
        site: Site {
            start_byte: 10,
            end_byte,
            ..draft.site.clone()
        },
    };
    EquationContainer::prepare_display(draft, None, &mut |leaf| {
        if leaf.starts_with('=') {
            return Err("expected a mathematical operand".into());
        }
        assert_eq!(leaf, "x+y");
        Ok(crate::ExprDraft::Literal { value: "x".into() })
    })
}

#[test]
fn stored_sequence_refuses_wrong_byte_count_before_parsing() {
    let mut draft = stored_relation(14).unwrap().display_draft();
    let EquationNodeDraft::Sequence { children, .. } = &mut draft.rows[0].cells[0] else {
        panic!("expected separate relation and operand");
    };
    let EquationNodeDraft::Math { source, site, .. } = &children[1] else {
        panic!("expected a checked operand");
    };
    let mut wrong = site.clone();
    wrong.end_byte += 1;
    children[1] = EquationNodeDraft::RawMath {
        source: source.clone(),
        site: wrong.clone(),
    };
    let fault = EquationContainer::prepare_display(draft, None, &mut |_| {
        panic!("the range must be checked before parsing")
    })
    .unwrap_err();
    assert_eq!(fault, (wrong, "stored operand length mismatch".into()));
}

#[test]
fn stored_relation_refuses_wrong_byte_count_at_the_leaf() {
    let (site, reason) = stored_relation(15).unwrap_err();
    assert_eq!(site.path, "relation.tex");
    assert_eq!(site.start_byte..site.end_byte, 10..15);
    assert_eq!(reason, "stored operand length mismatch");
}

#[test]
fn stored_relation_keeps_its_leading_mark() {
    let draft = stored_relation(14).unwrap().display_draft();
    let EquationNodeDraft::Sequence { children, .. } = &draft.rows[0].cells[0] else {
        panic!("expected separate relation and operand");
    };
    assert!(matches!(
        children.as_slice(),
        [
            EquationNodeDraft::Punctuation { mark: '=', .. },
            EquationNodeDraft::Math { source, .. }
        ] if source == "x+y"
    ));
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
            items: vec![vec![vec![SlotRun::Text("plain item".into())]]],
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
        items: vec![vec![vec![SlotRun::PaperTag {
            command: "\\ftag".into(),
            key: "x:tag".into(),
            star: false,
        }]]],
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
fn blank_statement_has_no_footer() {
    let source = "\\begin{statement}{}{Love and wisdom}\nTwo virtues.\n\\end{statement}\n";
    let blank = draft(source);
    let block = &blank.blocks[0];
    assert!(
        matches!(&block.fields, BlockFields::Statement { label, grade: None, .. } if label.is_empty())
    );
    assert_eq!(block.children.len(), 1);
    assert_eq!(
        block.children[0].site.start_byte,
        source.find("Two virtues").unwrap()
    );
    let graded = draft(&source.replace(
        "{}{Love and wisdom}",
        "{art:directive}{The directive}\\grade{cont-anch}",
    ));
    assert!(
        matches!(&graded.blocks[0].fields, BlockFields::Statement { label, grade: Some(ResultGradeCode::ContAnch), .. } if label == "art:directive")
    );
}

#[test]
fn epist_has_no_departure() {
    let source = "\\begin{epist}[label=epist:duhem, title={Underdetermination},\n  ref=op:recess]\nEvidence.\n\\end{epist}\n";
    let imported = draft(source);
    let block = &imported.blocks[0];
    assert!(
        matches!(&block.fields, BlockFields::Epist { reference, .. } if reference == "op:recess")
    );
    assert_eq!(
        block.children[0].site.start_byte,
        source.find("Evidence").unwrap()
    );
    for bad in [
        "",
        "op:recess, departs=wall",
        "op:recess, cites=x",
        "op:recess, stopsat=y",
    ] {
        let invalid = draft(&source.replace("op:recess", bad));
        assert!(matches!(
            invalid.blocks[0].fields,
            BlockFields::Unresolved { .. }
        ));
        assert_ne!(invalid.refusals, []);
    }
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
            ..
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
fn closing_layout_requires_the_economics_boundary() {
    for name in ["widow", "broken-line"] {
        let body = format!("Body.\n\\PaperBoxEnding{{{name}}}");
        let at = super::import::box_ending(&body, "econ", 0, body.len());
        assert_eq!(at, Some(6));
        assert_eq!(
            super::import::box_ending(&body, "epist", 0, body.len()),
            None
        );
        let displaced = format!("{body} ");
        assert_eq!(
            super::import::box_ending(&displaced, "econ", 0, displaced.len()),
            None
        );
    }
    let invalid = "Body.\n\\PaperBoxEnding{bad}";
    assert!(super::import::box_ending(invalid, "econ", 0, invalid.len()).is_none());
}

#[test]
fn print_controls_preserve_positions_and_handle_line_joins() {
    let source =
        "\\handle*{gate:G1}%\n\\handle*{gate:G2}\\handle*{gate:G3}%\n\\handle*{gate:G4}%\n";
    let imported = draft(source);
    assert!(matches!(
        &imported.blocks[0].fields,
        BlockFields::Paragraph { runs, .. } if runs.len() == 4
    ));
    let invalid = draft(&source.replace("%\n", "% words\n"));
    assert!(matches!(invalid.refusals.as_slice(), [_, ..]));
    let prefix = "\\PaperNeedLines{5}";
    let heading = draft(&format!("{prefix}\\subsection{{The two rewards}}\n"));
    assert!(heading.events.iter().any(|entry| entry.source == prefix));
    let changed = draft("\\PaperNeedLines{6}\\subsection{The two rewards}\n");
    assert!(matches!(changed.refusals.as_slice(), [_, ..]));
}

#[test]
fn print_instructions_refuse_changed_arguments() {
    for instruction in [
        "\\PaperAlignSep{2pt}",
        "\\PaperAlignSep{3pt}",
        "\\PaperAlignSep{9pt}",
        "\\PaperDisplayParagraph{align}{stretch=2em,wholewords}",
        "\\PaperDisplayParagraph{equation}{lastline}",
        "\\PaperDisplayParagraph{equation}{stretch=2em}",
    ] {
        assert!(super::import::admitted_display_layout(instruction));
        let changed = instruction.replace('}', ",bad}");
        assert!(!super::import::admitted_display_layout(&changed));
        let displaced = format!("{instruction}x");
        assert!(!super::import::admitted_display_layout(&displaced));
    }
}

#[test]
fn container_prefix_is_owned_by_its_first_child() {
    let source =
        "\\begin{remark}[\\hdr{f:pool}]\\PaperParagraph{stretch=2em}\n  Body.\n\\end{remark}\n";
    let imported = draft(source);
    assert!(imported.refusals.is_empty(), "{:?}", imported.refusals);
    let child = &imported.blocks[0].children[0];
    assert!(matches!(
        &child.fields,
        BlockFields::Paragraph { layout, .. } if layout == &["stretch=2em"]
    ));
    let invalid = draft(&source.replace("2em", "9em"));
    assert!(matches!(invalid.refusals.as_slice(), [_, ..]));
}

#[test]
fn scope_evidence_survives_independent_display_refusals() {
    let mut definitions = 0;
    let mut quantities = 0;
    for name in ["partA.tex", "partB.tex"] {
        let path = format!("documents/paper/parts/{name}");
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(&path),
        )
        .unwrap();
        let body = import_source(&path, &bytes, "fixture".into(), &[]).unwrap();
        for block in body.blocks {
            if let BlockFields::Result { effects, .. } = block.fields {
                for effect in effects {
                    if effect.starts_with("\\defines{") {
                        definitions += 1;
                        quantities += effect.split(',').count();
                    }
                }
            }
        }
    }
    assert_eq!((definitions, quantities), (11, 19));
}

#[test]
fn result_scope_keeps_source_order_and_rejects_malformed_effects() {
    let source = concat!(
        "\\begin{theorem}[\\hdrunbacked{Two constants, not one}{dyn:response}]",
        "\\grade{cont-anch}\\DisplayClass{dynamics}%\n",
        "\\defines{\\respderived}%\n",
        "  Body.\n",
        "\\end{theorem}\n",
    );
    let original = draft(source);
    let BlockFields::Result { effects, .. } = &original.blocks[0].fields else {
        panic!("missing scoped result")
    };
    assert_eq!(
        effects.iter().map(String::as_str).collect::<Vec<_>>(),
        ["\\DisplayClass{dynamics}", "\\defines{\\respderived}"]
    );
    for changed in [
        source.replace("dynamics", "other"),
        source.replace("respderived", "missing"),
        source.replace("\\respderived", "\\respderived,\\respderived"),
        source.replace("%\n", "%unread\n"),
    ] {
        assert!(!draft(&changed).refusals.is_empty(), "{changed}");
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
    let long_header = draft("\\begin{insight}[\\hdrunbacked{x}{}]\nText.\n\\end{insight}\n");
    assert_eq!(long_header.refusals[0].code, "unsupported result header");
}

#[test]
fn live_header_forms_and_child_targets_are_retained() {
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
        let block = imported
            .blocks
            .iter()
            .find(|block| block.site.start_line == expected_line)
            .unwrap();
        if let BlockFields::Result { header, .. } = &block.fields {
            assert!(matches!((form,header),
                ("\\hdrtitleonly", ResultHeader::TitleOnly {title,..}) |
                ("\\hdrunbacked", ResultHeader::Unbacked {title,..}) if !title.trim().is_empty()));
        } else {
            assert!(imported.refusals.iter().any(|fault| fault.is_primary
                && fault.outer_block_index == block.local_index
                && fault.code != "unsupported result header"));
        }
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
    let paragraph = result
        .blocks
        .iter()
        .find(|block| block.kind == BlockKind::Paragraph)
        .unwrap();
    assert_eq!(result.blocks.len(), 1);
    let BlockFields::Paragraph { runs, layout, .. } = &paragraph.fields else {
        panic!("paragraph fields")
    };
    assert_eq!(layout, &["stretch=2em"]);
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
    assert_eq!(
        paragraph.site.start_byte,
        source.find("\\PaperParagraph").unwrap()
    );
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
fn paragraph_intent_is_distinct_from_prose_and_rejects_reordering() {
    for intent in [
        "lastline",
        "stretch=2em",
        "stretch=2em,wholewords",
        "stretch=4em,rightskip=0pt plus 1em",
    ] {
        let source = draft(&format!("\\PaperParagraph{{{intent}}}Words.\n"));
        assert!(matches!(
            &source.blocks[0].fields,
            BlockFields::Paragraph { layout, .. } if layout.as_slice() == [intent]
        ));
    }
    let plain = draft("\\noindent Words.\n");
    assert!(matches!(
        &plain.blocks[0].fields,
        BlockFields::Paragraph { layout, .. } if layout.as_slice() == ["noindent"]
    ));
    for changed in ["wholewords,stretch=2em", "lastline,lastline", "spread=5em"] {
        let bad = draft(&format!("\\PaperParagraph{{{changed}}}Words.\n"));
        assert!(!bad.blocks.iter().any(|block| matches!(
            &block.fields,
            BlockFields::Paragraph { layout, .. } if !layout.is_empty()
        )));
    }
}

#[test]
fn control_space_retains_one_source_boundary() {
    let source = draft("Compare vs.\\ next.\n");
    let BlockFields::Paragraph { runs, .. } = &source.blocks[0].fields else {
        panic!("paragraph fields");
    };
    assert!(matches!(
        runs.as_slice(),
        [Run::Text { .. }, Run::Text { decoded, spacing_intent }, Run::Text { decoded: tail, .. }]
        if decoded == " " && spacing_intent == "control-space" && tail == "next.\n"
    ));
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
fn structured_table_rules_bind_the_first_row_once() {
    let source = r"\begin{tabular}{lr}
\toprule
Name & Status \\
\midrule
\multicolumn{2}{l}{First} \\
A & B \\
\bottomrule
\end{tabular}
";
    let result = draft(source);
    let BlockFields::Table { rows, .. } = &result.blocks[0].fields else {
        panic!("missing table")
    };
    assert_eq!(rows.len(), 3);
    assert!(rows[0].iter().all(|cell| cell.header));
    assert_eq!(rows[1][0].column_span, 2);
    assert_eq!(rows[1][0].text, "First");
    for broken in [
        source.replace(r"\midrule", ""),
        source.replace(r"\midrule", r"\midrule\midrule"),
        source.replace(r"\bottomrule", ""),
        source.replace("First", "First} & Extra{"),
        source.replace(r"\toprule", r"\topruleName"),
        source.replace(r"\midrule", r"\midruleName"),
        source.replace(r"\bottomrule", r"\bottomruleName"),
        source.replace(r"A & B \\", "A & B"),
    ] {
        assert!(!matches!(
            draft(&broken).blocks[0].fields,
            BlockFields::Table { .. }
        ));
    }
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
            if super::ResultKind::from_name(name).is_some() {
                "unsupported result header".to_owned()
            } else if name == "epist" {
                "unsupported box header".into()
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

#[test]
fn nested_use_requires_one_physical_owner_and_an_exact_marker() {
    let path = "documents/paper/parts/partA.tex";
    let unit = "sec:reading:near";
    let text=b"\\begin{insight}[\\hdrtitleonly{Reading}]\n% generated: sec:reading:near\n\\end{insight}\n";
    let markers = vec![(unit.into(), "paragraph".into())];
    let inherited = import_source(path, text, "fixture".into(), &markers).unwrap();
    let inclusion = ResultChild::Block(Box::new(SlotBlock::Use {
        unit: unit.into(),
        role: "paragraph".into(),
    }));
    let mut slot = SlotDraft {
        schema: 1,
        id: "result:reading:near".into(),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Result {
            kind: ResultKind::Insight,
            header: SlotResultHeader::TitleOnly {
                title: "Reading".into(),
            },
            grade: None,
            grade_gap: false,
            effects: Vec::new(),
            children: vec![inclusion.clone()],
        }],
    };
    let checked = admit_slot(slot.clone(), path, |owner, _, _| owner == unit).unwrap();
    assert_eq!(checked.native_uses(), [(unit, "paragraph", false)]);
    assert_eq!(
        check_transfer(&checked, &inherited, path, text, 1, 3),
        Ok(())
    );
    let missing = import_source(path, text, "fixture".into(), &[]).unwrap();
    assert!(check_transfer(&checked, &missing, path, text, 1, 3).is_err());
    assert_eq!(
        admit_slot(slot.clone(), path, |_, _, _| false),
        Err(SlotFault::ChildOwner)
    );
    let SlotBlock::Result { children, .. } = &mut slot.blocks[0] else {
        unreachable!()
    };
    children.push(inclusion);
    assert_eq!(
        admit_slot(slot, path, |_, _, _| true),
        Err(SlotFault::ChildOrder { index: 1 })
    );
}
fn container_fixture(part: &str, environment: &str, key: &str) -> (String, BlockDraft) {
    let path = format!("documents/paper/parts/{part}.tex");
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(&path),
    )
    .unwrap();
    let at = source.find(key).unwrap();
    let begin = source[..at]
        .rfind(&format!("\\begin{{{environment}}}"))
        .unwrap();
    let end = super::import::environment_end(&source, begin).unwrap().0;
    let text = source[begin..end].to_owned();
    let unit = import_source(&path, text.as_bytes(), "fixture".into(), &[]).unwrap();
    (text, unit.blocks.into_iter().next().unwrap())
}

#[test]
fn series_equations_keep_item_sites_and_counter_family() {
    let path = "documents/paper/parts/partG.tex";
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap();
    let mut families = std::collections::BTreeMap::new();
    let mut owned = Vec::new();
    for (open, _) in source.match_indices("\\begin{serieslist}") {
        let end = super::import::environment_end(&source, open).unwrap().0;
        let document = draft(&source[open..end]);
        let list = &document.blocks[0];
        assert!(
            matches!(list.fields, BlockFields::List { series: true }),
            "{open}: {:?}",
            document.refusals
        );
        for item in &list.children {
            let BlockFields::ListItem { family, label, .. } = &item.fields else {
                panic!("missing item")
            };
            let kind = SeriesFamily::from_name(family).unwrap();
            assert!(kind.owns(label));
            *families.entry(kind).or_insert(0) += 1;
            let position = |at| source[..open + at].lines().count();
            if position(item.site.start_byte) == 77 {
                let first = &item.children[0];
                assert!(
                    matches!(&first.fields, BlockFields::Paragraph { layout, .. } if !layout.is_empty())
                );
                assert!(
                    document.events[first.events[0]]
                        .source
                        .starts_with("\\PaperParagraph{")
                );
            }
            for child in &item.children {
                if child.kind == BlockKind::Display {
                    assert!(
                        matches!(&child.fields, BlockFields::Equation { draft } if draft.site.start_byte == child.site.start_byte)
                    );
                    owned.push((
                        position(item.site.start_byte),
                        position(child.site.start_byte),
                    ));
                }
            }
        }
    }
    assert_eq!(families.into_values().collect::<Vec<_>>(), [4, 3, 4, 4]);
    assert_eq!(owned, [(89, 92), (100, 101), (115, 122)]);
}

#[test]
fn unsupported_series_hook_refuses_the_item() {
    let source = "\\begin{serieslist}\n  \\bitem{B:first}{First}\\PaperParagraph{unknown} Body.\n\\end{serieslist}\n";
    let parsed = draft(source);
    assert_eq!(
        parsed.refusals[0].site.start_byte,
        source.find("\\PaperParagraph").unwrap()
    );
}

#[test]
fn appendix_refusals_keep_the_command_and_child_site() {
    let empty = draft("\\appblock{app:unit}{Heading}\n\\begin{table}\n\\end{table}\n");
    assert_eq!(empty.refusals[0].reason, "empty appendix body");
    let faulty = draft("\\appblock{app:unit}{Heading}First.\n\nSecond\\,word.\n");
    assert_eq!(faulty.refusals[0].site.start_line, 3);
    assert_eq!(faulty.refusals[0].reason, "unsupported result child");
}

#[test]
fn gateway_stops_at_title_and_appendix_owns_only_its_body() {
    let gateway = "\\gateway{part:g}{The anchor}\nFollowing sibling.\n";
    let decoded = draft(gateway);
    let block = &decoded.blocks[0];
    assert!(matches!(&block.fields, BlockFields::Gateway { key, .. } if key == "part:g"));
    assert_eq!(&gateway[block.site.end_byte..], "\nFollowing sibling.\n");
    let appendix = "\\appblock{app:unit}{A lead.}First.\n\nSecond.\n\\medskip\n";
    let decoded = draft(appendix);
    let block = &decoded.blocks[0];
    assert!(matches!(&block.fields, BlockFields::AppBlock { key, .. } if key == "app:unit"));
    assert_eq!(block.children.len(), 2);
    assert_eq!(&appendix[block.site.end_byte..], "\\medskip\n");
    let display = "\\appblock{app:unit}{A lead.}\n\\begin{equation}x\\end{equation}\n";
    let decoded = draft(display);
    assert_eq!(decoded.blocks[0].children[0].kind, BlockKind::Display);
}

#[test]
fn container_display_targets_precede_later_paragraph_tags() {
    let source = "\\appblock{app:unit}{A lead.}\n\\begin{align}x&=y &:& \\eqtag{eq:test}{some text}\\end{align}\nFollowing \\ftag{pr:agg}.\n";
    let list = "\\begin{serieslist}\n  \\bitem{B:first}{First}\n  \\begin{align}x&=y &:& \\eqtag{eq:test}{some text}\\end{align}\n  Following \\ftag{pr:agg}.\n\\end{serieslist}\n";
    for body in [source, list] {
        let imported = draft(body);
        let commands: Vec<_> = imported
            .metadata_targets
            .iter()
            .map(|target| target.source_command.as_str())
            .collect();
        assert!(commands.ends_with(&["\\eqtag", "\\ftag"]), "{commands:?}");
    }
}

#[test]
fn paragraph_layout_transfers_only_with_the_matching_prefix() {
    let source = "\n\\PaperParagraph{stretch=2em}One breath.\n\n";
    let decoded = draft(source);
    let slot = SlotDraft {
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
                SlotRun::ParagraphLayout("stretch=2em".into()),
                SlotRun::Text("One breath.".into()),
            ],
        }],
    };

    let checked = admit_slot(slot, "units/corpus/layout.toml", |_, _, _| false).unwrap();
    check_transfer(&checked, &decoded, &decoded.path, source.as_bytes(), 2, 2).unwrap();
    let changed = source.replace("stretch=2em", "lastline");
    let wrong = draft(&changed);
    assert!(check_transfer(&checked, &wrong, &wrong.path, changed.as_bytes(), 2, 2).is_err());
}

#[test]
fn companion_statement_admission_requires_a_registered_label_and_mint() {
    let owner = "units/corpus/statement.toml";
    let site = crate::UnitSite {
        file: owner.into(),
        path: Vec::new(),
        anchor: crate::SourceAnchor::Unavailable,
        decoded: None,
        occurrence: None,
    };
    let make = |label: &str| SlotDraft {
        schema: 1,
        id: "block:statement:fixture".into(),
        document: "explainer-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: Some(SlotPaperMint {
            selector: label.into(),
            key: label.into(),
            declaration: site.clone(),
            placement: site.clone(),
        }),
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Statement {
            label: label.into(),
            title: vec![SlotRun::Text("One breath".into())],
            grade: None,
            children: vec![ResultChild::Paragraph(vec![SlotRun::Text("Words.".into())])],
        }],
    };
    for key in [
        "xstmt:plain",
        "xstmt:comovement",
        "xstmt:converter",
        "xstmt:fact",
        "xstmt:fidelity",
        "xstmt:sweep",
        "xstmt:verdict",
        "xstmt:place",
    ] {
        let mut slot = make(key);
        admit_slot(slot.clone(), owner, |_, _, _| false).unwrap();
        slot.paper_mint = None;
        assert_eq!(
            admit_slot(slot, owner, |_, _, _| false),
            Err(SlotFault::SourceMint)
        );
    }
    assert_eq!(
        admit_slot(make("xstmt:unknown"), owner, |_, _, _| false),
        Err(SlotFault::SourceMint)
    );
}

#[test]
fn formal_note_transfer_keeps_layout_and_text() {
    let source = "\\formalfoot{\\PaperParagraph{stretch=2em,wholewords}One breath.}\n";
    let decoded = draft(source);
    let note = SlotDraft {
        schema: 1,
        id: "block:formal:fixture".into(),
        document: "explainer-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::FormalNote {
            layout: vec!["stretch=2em".into(), "wholewords".into()],
            runs: vec![SlotRun::Text("One breath.".into())],
        }],
    };
    for value in [
        "lastline",
        "stretch=4em",
        "rightskip=0pt plus 1em",
        "wholewords",
        "wholewords,stretch=2em",
    ] {
        let wrong = draft(&source.replace("stretch=2em,wholewords", value));
        assert_ne!(wrong.refusals, []);
        let mut proposed = note.clone();
        let [SlotBlock::FormalNote { layout, .. }] = proposed.blocks.as_mut_slice() else {
            unreachable!()
        };
        *layout = value.split(',').map(str::to_owned).collect();
        assert!(admit_slot(proposed, "units/corpus/fixture.toml", |_, _, _| false).is_err());
    }
    for (companion, label) in [(true, "mint"), (false, "")] {
        let mut proposed = note.clone();
        proposed.blocks = vec![SlotBlock::RefrainBody {
            companion,
            label: label.into(),
            runs: vec![SlotRun::Text("One breath.".into())],
        }];
        assert!(admit_slot(proposed, "units/corpus/fixture.toml", |_, _, _| false).is_err());
    }
    let mut unstarred = note.clone();
    let [SlotBlock::FormalNote { runs, .. }] = unstarred.blocks.as_mut_slice() else {
        unreachable!()
    };
    runs.push(SlotRun::CompanionReference {
        command: r"\papertitlecref".into(),
        star: false,
        key: "sec:generators".into(),
    });
    runs.push(SlotRun::Text(".".into()));
    assert_eq!(
        admit_slot(unstarred, "units/corpus/fixture.toml", |_, _, _| true),
        Err(SlotFault::UnsupportedRun { index: 1 })
    );
    let checked = admit_slot(note, "units/corpus/fixture.toml", |_, _, _| false).unwrap();
    check_transfer(&checked, &decoded, &decoded.path, source.as_bytes(), 1, 1).unwrap();
    for changed in [source.replace("2em", "4em"), source.replace("One", "Two")] {
        let wrong = draft(&changed);
        assert!(check_transfer(&checked, &wrong, &wrong.path, changed.as_bytes(), 1, 1).is_err());
    }
}

#[test]
fn series_comment_line_keeps_one_paragraph() {
    let source = "\\begin{serieslist}\n  \\bitem{B:first}{First} Shared.\n  % detail\n  More.\n\\end{serieslist}\n";
    let parsed = draft(source);
    assert_eq!(parsed.refusals, []);
    assert_eq!(parsed.blocks[0].children[0].children.len(), 1);
    let split = draft(&source.replace("% detail", ""));
    assert_eq!(split.blocks[0].children[0].children.len(), 2);
}

#[test]
fn equal_prose_has_distinct_series_item_ownership() {
    let source = "\\begin{serieslist}\n  \\bitem{B:first}{First} Shared.\n  \\ritem{R:second}{Second} Shared.\n\\end{serieslist}\n";
    let parsed = draft(source);
    let list = &parsed.blocks[0];
    assert_eq!(list.children.len(), 2);
    let first = &list.children[0].children[0];
    let second = &list.children[1].children[0];
    assert_eq!(first.fields, second.fields);
    assert_ne!(first.site, second.site);
    assert_eq!(
        list.children[0].site.end_byte,
        list.children[1].site.start_byte
    );
    for command in ["\\xitem", "\\titem", "\\item"] {
        let altered = draft(&source.replace("\\ritem", command));
        assert_ne!(altered.refusals, []);
    }
}

#[test]
fn explainer_itemize_keeps_all_three_boundaries() {
    let path = "units/fixtures/inline-087-explainer-source.tex";
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap();
    let start = source.find("\\begin{itemize}").unwrap();
    let end = super::import::environment_end(&source, start).unwrap().0;
    let imported = draft(&source[start..end]);
    let list = &imported.blocks[0];
    assert!(matches!(list.fields, BlockFields::List { series: false }));
    assert_eq!(
        list.children
            .iter()
            .map(|item| item.site.start_line)
            .collect::<Vec<_>>(),
        [2, 7, 9]
    );
    assert!(list.children.iter().all(|item| item.children.len() == 1));
}

#[test]
fn statement_equations_belong_to_their_own_box() {
    let source = "\\begin{statement}{}{A relation}\nBefore.\n\\begin{equation}\nx=y\\label{eq:local}\n\\end{equation}\nAfter.\n\\end{statement}\n";
    let imported = draft(source);
    let owner = &imported.blocks[0];
    assert_eq!(display_keys(source, owner), ["eq:local"]);
    assert_eq!(owner.children.len(), 3);
    assert_eq!(
        owner.children[1].site.start_byte,
        source.find("\\begin{equation}").unwrap()
    );
    assert_eq!(imported.blocks.len(), 1);
}

#[test]
fn statement_headers_keep_authored_labels_and_counter_hooks() {
    for (part, environment, order) in [
        ("partC", "statement", 1),
        ("partF", "statement", 0),
        ("partG", "statement", 1),
        ("appendices", "statement", 0),
        ("partA", "statement", 0),
        ("partG", "statement", 0),
        ("partF", "epist", 0),
    ] {
        let path = format!("documents/paper/parts/{part}.tex");
        let body = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(&path),
        )
        .unwrap();
        let marker = format!("\\begin{{{environment}}}");
        let (start, _) = body.match_indices(&marker).nth(order).unwrap();
        let end = super::import::environment_end(&body, start).unwrap().0;
        let block = draft(&body[start..end]).blocks.remove(0);
        match (part, order, block.fields) {
            ("partA", _, BlockFields::Statement { label, .. }) => assert_eq!(label, "mod:facets"),
            ("partG", 0, BlockFields::Statement { grade, .. }) => {
                assert_eq!(grade, Some(ResultGradeCode::ContAnch));
            }
            ("partF", _, BlockFields::Epist { reference, .. }) => {
                assert_eq!(reference, "op:recess");
            }
            (
                _,
                _,
                BlockFields::Statement {
                    label, grade: None, ..
                },
            ) => assert_eq!(label, ""),
            (_, _, fields) => panic!("unexpected header for {part}: {fields:?}"),
        }
    }
}

fn display_keys(text: &str, owner: &BlockDraft) -> Vec<String> {
    owner
        .children
        .iter()
        .filter(|child| child.kind == BlockKind::Display)
        .flat_map(|child| {
            let BlockFields::Equation { draft } = &child.fields else {
                panic!("missing nested equation at {:?}", child.site)
            };
            assert_eq!(draft.site.start_byte, child.site.start_byte);
            assert!(draft.site.end_byte <= child.site.end_byte);
            let source = decode_authored_equation_numbering(
                &child.site.path,
                text,
                child.site.start_byte,
                child.site.end_byte,
            )
            .unwrap();
            assert_eq!(source.len(), 1);
            assert_eq!(source[0].numbering, draft.numbering);
            draft.rows.clone()
        })
        .filter_map(|row| row.label.map(|label| label.key))
        .collect()
}

#[test]
fn granting_scope_owns_two_alignment_labels() {
    let (text, result) = container_fixture("partC", "definition", "eq:op:vmoral");
    let grant = result
        .children
        .iter()
        .find(|child| child.kind == BlockKind::Granting)
        .unwrap();
    assert_eq!(
        display_keys(&text, grant),
        ["eq:op:vmoral", "eq:op:vmoralself"]
    );
    assert_eq!(display_keys(&text, &result), Vec::<String>::new());
    assert!(result.children.last().unwrap().site.start_byte >= grant.site.end_byte);
}

#[test]
fn granting_seals_a_supported_two_row_alignment_at_its_child_site() {
    let path = "documents/paper/parts/partC.tex";
    let text = r"\begin{insight}[\hdrtitleonly{Scope}]
  \begin{granting}{c:Gstar}
  \begin{align}
    x &= y \\
    z &= w
  \end{align}
  \end{granting}
\end{insight}
";
    let source = import_source(path, text.as_bytes(), "fixture".into(), &[]).unwrap();
    assert_eq!(source.math.len(), 4);
    let grant = &source.blocks[0].children[0];
    let BlockFields::Equation { draft } = &grant.children[0].fields else {
        panic!("missing grant equation");
    };
    assert_eq!(draft.rows.len(), 2);
    let mut slot = SlotDraft {
        schema: 1,
        id: "result:grant:scope".into(),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: None,
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Result {
            kind: ResultKind::Insight,
            header: SlotResultHeader::TitleOnly {
                title: "Scope".into(),
            },
            grade: None,
            grade_gap: false,
            effects: Vec::new(),
            children: vec![ResultChild::Block(Box::new(SlotBlock::Granting {
                constants: vec!["c:Gstar".into()],
                explanation: Vec::new(),
                children: vec![ResultChild::Equation(draft.clone())],
            }))],
        }],
    };
    let checked = admit_slot_with_equations(slot.clone(), path, |_, _, _| false, &mut |_| {
        Ok(crate::ExprDraft::Literal { value: "x".into() })
    })
    .unwrap();
    assert_eq!(checked.equations()[0].0, [0, 0, 0]);
    assert_eq!(checked.native_uses().len(), 0);
    assert_eq!(
        check_transfer(&checked, &source, path, text.as_bytes(), 1, 8),
        Ok(())
    );
    let moved = text
        .replace(r"  \end{granting}", "")
        .replace(r"  \begin{align}", "  \\end{granting}\n  \\begin{align}");
    let altered = import_source(path, moved.as_bytes(), "fixture".into(), &[]).unwrap();
    assert!(check_transfer(&checked, &altered, path, moved.as_bytes(), 1, 8).is_err());
    let change_grant = |draft: &mut SlotDraft, keys: Vec<String>| {
        let SlotBlock::Result { children, .. } = &mut draft.blocks[0] else {
            unreachable!()
        };
        let ResultChild::Block(inner) = &mut children[0] else {
            unreachable!()
        };
        let SlotBlock::Granting {
            constants,
            children: equations,
            ..
        } = inner.as_mut()
        else {
            unreachable!()
        };
        *constants = keys;
        let ResultChild::Equation(grid) = &mut equations[0] else {
            unreachable!()
        };
        let leaf = &mut grid.rows[1].cells[1];
        let EquationNodeDraft::RawMath { source, site } = leaf else {
            unreachable!()
        };
        *source = r"\proptoconst{c:nu} \nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}+\sum_j\foldchangeterm{i}{j}\right)".into();
        site.end_byte = site.start_byte + source.len();
    };
    let checked_grant = |draft| {
        admit_slot_with_equations(draft, path, |_, _, _| false, &mut |_| {
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
    };
    change_grant(&mut slot, vec!["c:Gstar".into()]);
    assert!(checked_grant(slot.clone()).is_err());
    change_grant(&mut slot, vec!["c:nu".into()]);
    assert!(checked_grant(slot.clone()).is_ok());
    change_grant(&mut slot, vec!["c:Gstar".into(), "c:Gstar".into()]);
    assert!(matches!(
        admit_slot(slot, path, |_, _, _| false),
        Err(SlotFault::GrantKey { .. })
    ));
}

#[test]
fn live_display_owners_retain_instructions_and_the_following_break() {
    fn visit(block: &BlockDraft, seen: &mut Vec<usize>) {
        if let BlockFields::Equation { draft } = &block.fields
            && !draft.layout.prefix.is_empty()
        {
            assert!(draft.layout.matches(draft.kind, draft.starred));
            seen.push(block.site.start_line);
        }
        for child in &block.children {
            visit(child, seen);
        }
    }
    for (name, mut expected) in [
        ("A", vec![]),
        ("B", vec![30, 558, 665]),
        ("D", vec![20, 140, 174]),
        ("F", vec![287]),
    ] {
        let file = format!("documents/paper/parts/part{name}.tex");
        let text = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(&file),
        )
        .unwrap();
        let source = import_source(&file, &text, "fixture".into(), &[]).unwrap();
        let mut seen = vec![];
        for block in &source.blocks {
            visit(block, &mut seen);
        }
        let body = std::str::from_utf8(&text).unwrap();
        let a_line = if name == "A" {
            let label = body.find("\\label{eq:w:signed}").unwrap();
            let begin = body[..label].rfind("\\PaperAlignSep{2pt}").unwrap();
            let line = body[..begin].lines().count();
            expected.push(line);
            Some(line)
        } else {
            None
        };
        for line in expected {
            let at = body
                .split_inclusive('\n')
                .take(line - 1)
                .map(str::len)
                .sum::<usize>();
            let begin = at + body[at..].find("\\begin{").unwrap();
            let closed = super::import::environment_end(body, begin).unwrap().0;
            let layout = super::import::display_layout(body, begin, closed);
            assert_eq!(layout.prefix, body[at..begin].trim_start(), "{name}:{line}");
            assert!(layout.prefix.starts_with('\\'));
            // These two alignments independently refuse a reference in tag prose.
            if !matches!((name, line), ("B", 30)) && Some(line) != a_line {
                assert!(seen.contains(&line), "{name}:{line} {seen:?}");
            }
        }
        if name == "D" {
            let start = body.find("\\label{eq:pr:span-proof}").unwrap();
            let begin = body[..start].rfind("\\begin{equation}").unwrap();
            let closed = super::import::environment_end(body, begin).unwrap().0;
            let layout = super::import::display_layout(body, begin, closed);
            assert!(!layout.blank_before && layout.blank_after);
        }
    }
}
