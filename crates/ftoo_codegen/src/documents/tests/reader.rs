use super::*;
use ftoo_manifest::{NodeId, ReaderIdentityPosition};
use std::{fs, path::Path};

#[test]
fn bibliography_reader_end_matter_refuses_reordered_entry_shapes() {
    let source = include_str!("../../../../../documents/paper/references.bib");
    let site = super::super::input::site("references.bib");
    let entries = ["foil:duhem", "a:sybil"]
        .into_iter()
        .map(|key| super::super::bibliography::resolve(source, key, &site).unwrap())
        .collect::<Vec<_>>();
    let rows = entries
        .iter()
        .map(|entry| {
            format!(
                "<a id=\"{}\"></a>{}<!-- bibentry {} -->",
                entry.anchor,
                super::super::bibliography::screen_markdown(entry),
                entry.key,
            )
        })
        .collect::<Vec<_>>();
    let rendered = format!("{}\n", rows.join("\n\n"));
    assert!(super::super::bibliography::recover_screen(
        &rendered, &entries
    ));
    let reversed = format!(
        "{}\n",
        rows.into_iter().rev().collect::<Vec<_>>().join("\n\n")
    );
    assert!(!super::super::bibliography::recover_screen(
        &reversed, &entries
    ));
}

fn with_reference(document: &str, file: &str, label: &str) -> DocumentPlan {
    let site = super::super::input::site(file);
    DocumentPlan {
        document: document.into(),
        language: "en".into(),
        coverage: Coverage::fixture(document, "fixture"),
        blocks: vec![Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: "sec:fixture".into(),
            depth: None,
            quotation: false,
            paragraph: true,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: site.clone(),
            runs: vec![Inline::See {
                label: label.into(),
                source_command: None,
                locator: String::new(),
                owner: String::new(),
                language: String::new(),
                fragment: String::new(),
                site,
            }],
        }],
        screen: None,
    }
}

fn appendix_outline_inputs() -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([
        ("documents/paper/main.tex".into(), b"\\setcounter{section}{-1}\n\\begin{document}\n\\subfile{parts/appendices}\n\\end{document}\n".to_vec()),
        ("documents/paper-build/sources.tsv".into(), b"documents/paper/parts/appendices.tex\n".to_vec()),
        ("documents/paper/parts/appendices.tex".into(), b"\\begin{document}\n\\appendix\n\\section{First}\n\\label{app:first}\n\\end{document}\n".to_vec()),
    ])
}

#[test]
fn corpus_reference_to_unchecked_target_kind_refuses_at_its_site() {
    let mut plan = with_reference("paper-pilot", "corpus-reference.toml", "tbl:one");
    if let Inline::See { source_command, .. } = &mut plan.blocks[0].runs[0] {
        *source_command = Some(r"\zcref".into());
    }
    let selected = BTreeMap::from([(
        "paper-pilot".into(),
        vec![ftoo_manifest::DocumentOutput::Markdown],
    )]);
    let mints = BTreeMap::from([(
        "tbl:one".into(),
        ftoo_manifest::MintOrigin {
            kind: ftoo_manifest::MintKind::PaperTex,
            site: ftoo_manifest::LabelSite::PaperMintFile {
                file: "documents/paper/parts/appendices.tex".into(),
            },
        },
    )]);
    let mut inputs = appendix_outline_inputs();
    inputs.insert(
        "documents/paper/parts/appendices.tex".into(),
        b"\\begin{document}\n\\appendix\n\\section{First}\n\\label{app:first}\n\\label{tbl:one}\n\\end{document}\n".to_vec(),
    );
    let fault = resolve_see(
        &[plan],
        &selected,
        &inputs,
        &mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("reference fault")
    };
    let diagnostic = &errors.diagnostics()[0];
    assert!(
        matches!(&diagnostic.site, AssemblySite::Source(site) if site.file == "corpus-reference.toml")
    );
    assert!(
        matches!(&diagnostic.fault, AssemblyFault::ReferenceDestination { label, reason }
        if label == "tbl:one" && reason == "target kind has no checked printed reference")
    );
    let mut equation = with_reference("paper-pilot", "corpus-equation.toml", "eq:one");
    if let Inline::See { source_command, .. } = &mut equation.blocks[0].runs[0] {
        *source_command = Some(r"\zcref".into());
    }
    let equation_mints = BTreeMap::from([(
        "eq:one".into(),
        ftoo_manifest::MintOrigin {
            kind: ftoo_manifest::MintKind::PaperTex,
            site: ftoo_manifest::LabelSite::PaperMintFile {
                file: "documents/paper/parts/appendices.tex".into(),
            },
        },
    )]);
    inputs.insert(
        "documents/paper/parts/appendices.tex".into(),
        b"\\begin{document}\n\\appendix\n\\section{First}\n\\label{app:first}\n\\label{eq:one}\n\\end{document}\n".to_vec(),
    );
    let fault = resolve_see(
        &[equation],
        &selected,
        &inputs,
        &equation_mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("equation reference refusal")
    };
    let diagnostic = &errors.diagnostics()[0];
    assert!(
        matches!(&diagnostic.site, AssemblySite::Source(site) if site.file == "corpus-equation.toml")
    );
    assert!(
        matches!(&diagnostic.fault, AssemblyFault::ReferenceDestination { label, reason }
        if label == "eq:one" && reason == "target kind has no checked printed reference")
    );
}

#[test]
fn checked_equation_reference_requires_zcref_and_a_screen_anchor() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut inputs = captured_outline_inputs(&root);
    let file = "documents/paper/parts/appendices.tex";
    let source = String::from_utf8(inputs.get(file).unwrap().clone()).unwrap();
    let source = source.replacen(
        r"\end{document}",
        "\\begin{equation}x\\label{eq:one}\\end{equation}\n\\end{document}",
        1,
    );
    inputs.insert(file.into(), source.into_bytes());
    let mints = BTreeMap::from([(
        "eq:one".into(),
        ftoo_manifest::MintOrigin {
            kind: ftoo_manifest::MintKind::PaperTex,
            site: ftoo_manifest::LabelSite::PaperMintFile { file: file.into() },
        },
    )]);
    let selected = BTreeMap::from([(
        "paper-pilot".into(),
        vec![ftoo_manifest::DocumentOutput::Markdown],
    )]);
    inputs.insert(
        "documents/paper/macros_overlap.tex".into(),
        super::super::inherited_support::compared_macros()
            .as_bytes()
            .to_vec(),
    );
    let mut plan = with_reference("paper-pilot", "equation-reference.toml", "eq:one");
    let fault = resolve_see(
        std::slice::from_ref(&plan),
        &selected,
        &inputs,
        &mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    assert!(format!("{fault:?}").contains("equation reference requires zcref"));

    if let Inline::See { source_command, .. } = &mut plan.blocks[0].runs[0] {
        *source_command = Some(r"\zcref".into());
    }
    let fault = resolve_see(
        std::slice::from_ref(&plan),
        &selected,
        &inputs,
        &mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    assert!(format!("{fault:?}").contains("MissingBody"));

    let target = super::super::destinations::target_from_inputs_with_slots(
        "eq:one",
        &mints,
        &inputs,
        &BTreeMap::new(),
    )
    .unwrap();
    let fragment = super::super::destinations::fragment(&target).unwrap();
    let anchors = BTreeSet::from([("paper-pilot".into(), "en".into(), fragment.clone())]);
    let (links, unavailable) = resolve_see(
        std::slice::from_ref(&plan),
        &selected,
        &inputs,
        &mints,
        &BTreeMap::new(),
        &anchors,
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap();
    assert_eq!(links["en"]["eq:one"].3, fragment);
    assert!(links["en"]["eq:one"].0.starts_with("Eq. "));
    assert_eq!(unavailable["en"].len(), 0);

    inputs.remove("documents/paper/macros_overlap.tex");
    let fault = resolve_see(
        &[plan],
        &selected,
        &inputs,
        &mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    assert!(format!("{fault:?}").contains("MissingSource"));
    assert!(format!("{fault:?}").contains("macros_overlap.tex"));
}

fn captured_outline_inputs(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let list = fs::read_to_string(root.join("documents/paper-build/sources.tsv")).unwrap();
    let mut inputs: BTreeMap<_, _> = list
        .lines()
        .filter(|path| {
            *path == "documents/paper/main.tex" || path.starts_with("documents/paper/parts/")
        })
        .map(|path| (path.into(), fs::read(root.join(path)).unwrap()))
        .chain(std::iter::once((
            "documents/paper-build/sources.tsv".into(),
            list.as_bytes().to_vec(),
        )))
        .collect();
    super::super::destinations::expand_heading_markers(root, &mut inputs);
    inputs
}

#[test]
fn reference_fault_uses_the_first_matching_reference_site_and_document() {
    let plans = [
        with_reference("explainer-pilot", "explainer.toml", "app:first"),
        with_reference("paper-pilot", "paper.toml", "app:missing"),
    ];
    let selected = BTreeMap::from([
        (
            "explainer-pilot".into(),
            vec![ftoo_manifest::DocumentOutput::Markdown],
        ),
        (
            "paper-pilot".into(),
            vec![ftoo_manifest::DocumentOutput::Markdown],
        ),
    ]);
    let mints = BTreeMap::from([(
        "app:first".into(),
        ftoo_manifest::MintOrigin {
            kind: ftoo_manifest::MintKind::PaperTex,
            site: ftoo_manifest::LabelSite::PaperMintFile {
                file: "documents/paper/parts/appendices.tex".into(),
            },
        },
    )]);
    let inputs = appendix_outline_inputs();
    let fault = resolve_see(
        &plans,
        &selected,
        &inputs,
        &mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("reference fault")
    };
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(diagnostic.document.as_deref(), Some("paper-pilot"));
    assert!(matches!(&diagnostic.site, AssemblySite::Source(site) if site.file == "paper.toml"));
    assert!(
        matches!(&diagnostic.fault, AssemblyFault::ReferenceDestination { label, .. } if label == "app:missing")
    );

    let plans = [
        with_reference("explainer-pilot", "first.toml", "app:first"),
        with_reference("paper-pilot", "second.toml", "app:first"),
    ];
    let fault = resolve_see(
        &plans,
        &selected,
        &BTreeMap::new(),
        &mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("reference fault")
    };
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(diagnostic.document.as_deref(), Some("explainer-pilot"));
    assert!(matches!(&diagnostic.site, AssemblySite::Source(site) if site.file == "first.toml"));
    assert!(
        matches!(&diagnostic.fault, AssemblyFault::ReferenceDestination { label, .. } if label == "app:first")
    );
    let plan = &plans[0];
    let site = &plan.blocks[0].site;
    assert!(valid_see_href("paper-pilot", "en", "method-self-limit"));
    assert!(!valid_see_href("paper-pilot", "en", "bad/fragment"));
    assert!(public_href(plan, site, "paper-pilot", "en", "method-self-limit").is_err());
    assert!(public_href(plan, site, "paper-pilot", "en", "sec-cwhich--way").is_ok());
    assert!(public_href(plan, site, "paper-pilot", "en", "bad/fragment").is_err());
}

#[test]
fn virtue_key_cannot_enter_the_heading_reference_form() {
    let plans = [with_reference("paper-pilot", "reference.toml", "v:wonder")];
    let selected = BTreeMap::from([(
        "paper-pilot".into(),
        vec![ftoo_manifest::DocumentOutput::Markdown],
    )]);
    let fault = resolve_see(
        &plans,
        &selected,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("typed reference fault")
    };
    let diagnostic = &errors.diagnostics()[0];
    assert!(
        matches!(&diagnostic.fault, AssemblyFault::ReferenceDestination { label, reason }
        if label == "v:wonder" && reason == "virtue requires its typed occurrence")
    );
    assert!(
        matches!(&diagnostic.site, AssemblySite::Source(site) if site.file == "reference.toml")
    );
}

#[test]
fn virtue_occurrence_requires_a_screen_document() {
    let mut plan = with_reference("paper-pilot", "virtue.toml", "v:wonder");
    plan.blocks[0].runs[0] = Inline::Virtue {
        word: "wonder".into(),
        companion: false,
        first_use: false,
        key: String::new(),
        semantic: String::new(),
        owner: String::new(),
        language: String::new(),
        fragment: String::new(),
        site: super::super::input::site("virtue.toml"),
    };
    let selected = BTreeMap::from([(
        "paper-pilot".into(),
        vec![ftoo_manifest::DocumentOutput::Latex],
    )]);
    let fault = resolve_see(
        &[plan],
        &selected,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("virtue screen fault")
    };
    assert!(matches!(&errors.diagnostics()[0].fault,
        AssemblyFault::ReferenceDestination { label, reason }
        if label == "v:wonder" && reason == "virtue requires a screen document"));
}

#[test]
fn virtue_occurrence_refuses_an_unsupported_reading_at_its_site() {
    let site = super::super::input::site("virtue-reading.toml");
    let mut plan = with_reference("other-reading", "virtue-reading.toml", "v:wonder");
    plan.blocks[0].runs[0] = Inline::Virtue {
        word: "wonder".into(),
        companion: false,
        first_use: false,
        key: String::new(),
        semantic: String::new(),
        owner: String::new(),
        language: String::new(),
        fragment: String::new(),
        site: site.clone(),
    };
    let evidence = ftoo_manifest::PaperEvidenceSite {
        file: "paper-tags.tsv".into(),
        line: 1,
    };
    let virtues = BTreeMap::from([(
        "wonder".into(),
        super::super::registry::VirtueBinding {
            word: "wonder".into(),
            key: "v:wonder".into(),
            target: "sem:weld:wonder".into(),
            class_site: evidence.clone(),
            slug_site: evidence,
        },
    )]);
    let selected = BTreeMap::from([(
        "other-reading".into(),
        vec![ftoo_manifest::DocumentOutput::Markdown],
    )]);
    let fault = resolve_see(
        &[plan],
        &selected,
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeSet::new(),
        &virtues,
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("virtue reading fault")
    };
    assert!(matches!(&errors.diagnostics()[0].fault,
        AssemblyFault::ReferenceDestination { label, reason }
        if label == "v:wonder" && reason == "unsupported virtue reading"));
    assert!(matches!(&errors.diagnostics()[0].site,
        AssemblySite::Source(actual) if actual == &site));
}

#[test]
fn computed_index_entry_requires_an_owning_screen() {
    let plans = [with_reference(
        "explainer-pilot",
        "explainer.toml",
        "app:first",
    )];
    let selected = BTreeMap::from([(
        "explainer-pilot".into(),
        vec![ftoo_manifest::DocumentOutput::Markdown],
    )]);
    let mints = BTreeMap::from([(
        "app:first".into(),
        ftoo_manifest::MintOrigin {
            kind: ftoo_manifest::MintKind::PaperTex,
            site: ftoo_manifest::LabelSite::PaperMintFile {
                file: "documents/paper/parts/appendices.tex".into(),
            },
        },
    )]);
    let inputs = appendix_outline_inputs();
    let fault = resolve_see(
        &plans,
        &selected,
        &inputs,
        &mints,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("unplaced index entry must refuse")
    };
    assert!(
        matches!(&errors.diagnostics()[0].fault, AssemblyFault::ReferenceDestination { label, reason } if label == "app:first" && reason.contains("no owning screen"))
    );
}

#[test]
fn see_recovery_refuses_changed_target_and_number() {
    let site = super::super::input::site("units/statements/fixture.toml");
    let run = Inline::See {
        label: "app:self-limit".into(),
        source_command: None,
        locator: "appendix G".into(),
        owner: "paper-pilot".into(),
        language: "en".into(),
        fragment: "method-self-limit".into(),
        site,
    };
    let expected = expected_run(&run, DocumentTarget::Markdown, false).unwrap();
    let recover = |source: &str| -> Recovered {
        recover_markdown(source, std::iter::empty())
            .unwrap()
            .remove(0)
    };
    let valid = "<a href=\"../paper-pilot/en.md#method-self-limit\">→ appendix G</a><!-- see app:self-limit -->";
    assert_eq!(recover(valid), expected);
    assert_ne!(
        recover(&valid.replace("app:self-limit", "app:cosine")),
        expected
    );
    assert_ne!(
        recover(&valid.replace("appendix G", "appendix H")),
        expected
    );
    assert_ne!(
        recover(&valid.replace("method-self-limit", "method-other")),
        expected
    );
    assert_eq!(
        recover_tex("\\see{app:self-limit}", true, TexLine::NewLine).unwrap(),
        vec![expected_run(&run, DocumentTarget::Latex, true).unwrap()]
    );
    let mut corpus = run.clone();
    let Inline::See { source_command, .. } = &mut corpus else {
        unreachable!()
    };
    *source_command = Some("\\zcref".into());
    let bare = "<a href=\"../paper-pilot/en.md#method-self-limit\">appendix G</a><!-- zcref app:self-limit -->";
    assert_eq!(
        recover(bare),
        expected_run(&corpus, DocumentTarget::Markdown, false).unwrap()
    );
    assert_ne!(
        recover(valid),
        expected_run(&corpus, DocumentTarget::Markdown, false).unwrap()
    );
    assert_eq!(
        recover_tex("\\zcref{app:self-limit}", true, TexLine::NewLine).unwrap(),
        vec![expected_run(&corpus, DocumentTarget::Latex, true).unwrap()]
    );
}

#[test]
#[allow(clippy::too_many_lines)] // The same reference is checked before and after its source moves into a slot.
fn regular_heading_see_uses_real_master_outline_and_unit_scanner() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declaration = crate::UnitSource {
        file: "units/documents.toml".into(),
        bytes: fs::read(root.join("units/documents.toml")).unwrap(),
    };
    let fragment = root.join("generated/documents/paper-pilot/sec-corpus-69ddd185eb426c5029ab91d1116a0d72d395918e69c68f1703a93b3ffc8eb87b.tex");
    let text = if fragment.exists() {
        fs::read_to_string(fragment)
            .unwrap()
            .lines()
            .find(|line| line.contains("\\see{subsec:coda:tenses}"))
            .unwrap()
            .to_owned()
    } else {
        let source = fs::read_to_string(root.join("documents/paper/parts/partB.tex")).unwrap();
        let paragraph_lines: Vec<_> = source.lines().collect();
        let reference_line = paragraph_lines
            .iter()
            .position(|line| line.contains("\\see{subsec:coda:tenses}"))
            .unwrap();
        paragraph_lines[reference_line - 2..=reference_line].join(" ")
    };
    assert!(text.contains("\\see{subsec:coda:tenses}"));
    let unit = crate::UnitSource {
        file: "units/statements/heading-see-fixture.toml".into(),
        bytes: format!("schema = 1\n[unit]\nid = 'sec:fixture:heading-see'\ndocument = 'paper-pilot'\nmath = {{}}\n[unit.texts]\nen = \"{}\"\n", text.replace("\\see{subsec:coda:tenses}", "@see{subsec:coda:tenses}")).into_bytes(),
    };
    let corpus = crate::load_unit_sources(declaration, vec![unit]).unwrap();
    let reference = corpus.units()[0].texts()["en"]
        .reference_occurrences()
        .first()
        .unwrap();
    assert_eq!(reference.label(), "subsec:coda:tenses");
    let markdown = crate::load_markdown_files(&root).unwrap();
    let joint = ftoo_manifest::collect_joint_mints(&corpus, &markdown).unwrap();
    let mint_rows = super::super::registry::paper_mint_rows(
        &fs::read(root.join("documents/paper-build/label-mints.tsv")).unwrap(),
    )
    .unwrap();
    let integrated = joint.with_paper_mints(mint_rows).unwrap();
    let mut plan = with_reference(
        "paper-pilot",
        "units/statements/heading-see-fixture.toml",
        reference.label(),
    );
    let selected = BTreeMap::from([(
        "paper-pilot".into(),
        vec![
            ftoo_manifest::DocumentOutput::Markdown,
            ftoo_manifest::DocumentOutput::Fragment,
        ],
    )]);
    let inputs = captured_outline_inputs(&root);
    let (links, indexes) = resolve_see(
        std::slice::from_ref(&plan),
        &selected,
        &inputs,
        integrated.mints(),
        &BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap();
    let entry = &indexes["en"][0];
    assert_eq!(
        (&entry.fragment[..], &entry.title[..], &entry.locator[..]),
        ("the-three-tenses", "The three tenses", "§22.1")
    );
    bind_see(&mut plan.blocks[0].runs, &links["en"], &BTreeMap::new()).unwrap();
    let mut emitted = String::new();
    super::super::markdown::inline(&mut emitted, &plan.blocks[0].runs);
    assert_eq!(
        emitted,
        "<a href=\"../paper-pilot/en.md#the-three-tenses\">→ §22.1</a><!-- see subsec:coda:tenses -->"
    );
    assert_eq!(
        recover_markdown(&emitted, std::iter::empty()).unwrap(),
        vec![expected_run(&plan.blocks[0].runs[0], DocumentTarget::Markdown, false).unwrap()]
    );
    for changed in [
        emitted.replace("§22.1", "§22.2"),
        emitted.replace("the-three-tenses", "wrong"),
        emitted.replace("paper-pilot", "explainer-pilot"),
    ] {
        assert_ne!(
            recover_markdown(&changed, std::iter::empty()).unwrap(),
            vec![expected_run(&plan.blocks[0].runs[0], DocumentTarget::Markdown, false).unwrap()]
        );
    }
    let mut index_plan = excerpt_plan();
    let screen = index_plan.screen.as_mut().unwrap();
    screen.index.push(entry.clone());
    screen
        .end_matter
        .push(ScreenEndMatter::Unavailable(vec![entry.clone()]));
    let index_rendered = super::super::markdown::render(&index_plan);
    assert!(check_emission(&index_plan, &index_rendered, DocumentTarget::Markdown).is_ok());
    assert!(
        check_emission(
            &index_plan,
            &index_rendered.replace("The three tenses", "Changed title"),
            DocumentTarget::Markdown
        )
        .is_err()
    );
}

#[test]
fn see_recovery_stops_at_its_own_link_after_another_insertion() {
    let body = "tag<!-- label dec:fixture --> and <a href=\"../paper-pilot/en.md#method-self-limit\">→ appendix G</a><!-- see app:self-limit -->";
    let recovered = recover_markdown(body, std::iter::once("tag")).unwrap();
    assert!(matches!(&recovered[0], Recovered::Tag { label, .. } if label == "dec:fixture"));
    assert!(
        matches!(&recovered[2], Recovered::See { label: Some(label), locator: Some(locator), .. } if label == "app:self-limit" && locator == "appendix G")
    );
    let malformed = body.replace("</a><!-- see", " and <a href=\"other\">bad</a><!-- see");
    assert!(recover_markdown(&malformed, std::iter::once("tag")).is_none());
}

#[test]
fn virtue_recovery_retains_link_word_and_command_mode() {
    let markdown = "<a href=\"../paper-pilot/en.md#virtue-wonder\"><strong><em>wonder</em></strong></a><!-- virtue v:wonder -->";
    let expected = || Recovered::Virtue {
        word: "wonder".into(),
        key: Some("v:wonder".into()),
        href: Some("../paper-pilot/en.md#virtue-wonder".into()),
        companion: None,
    };
    assert_eq!(
        recover_markdown(markdown, std::iter::empty()),
        Some(vec![expected()])
    );
    for changed in [
        markdown.replace("virtue-wonder", "virtue-other"),
        markdown.replace("<strong><em>", "<em><strong>"),
        markdown.replace("wonder</em>", "other</em>"),
    ] {
        assert_ne!(
            recover_markdown(&changed, std::iter::empty()),
            Some(vec![expected()])
        );
    }
    assert_eq!(
        recover_tex(r"\papervirtue{wonder}", true, TexLine::NewLine),
        Some(vec![Recovered::Virtue {
            word: "wonder".into(),
            key: None,
            href: None,
            companion: Some(true),
        }])
    );
    assert_ne!(
        recover_tex(r"\virtue{wonder}", true, TexLine::NewLine),
        Some(vec![Recovered::Virtue {
            word: "wonder".into(),
            key: None,
            href: None,
            companion: Some(true),
        }])
    );
}

#[test]
fn see_binding_refuses_an_empty_locator_or_destination() {
    let site = super::super::input::site("reference.toml");
    let make_run = || Inline::See {
        label: "app:self-limit".into(),
        source_command: None,
        locator: String::new(),
        owner: String::new(),
        language: String::new(),
        fragment: String::new(),
        site: site.clone(),
    };
    for value in [
        None,
        Some((
            String::new(),
            "paper-pilot".into(),
            "en".into(),
            "method-self-limit".into(),
        )),
        Some((
            "appendix G".into(),
            "paper-pilot".into(),
            "en".into(),
            String::new(),
        )),
    ] {
        let mut runs = [make_run()];
        let links = value.map_or_else(BTreeMap::new, |value| {
            BTreeMap::from([("app:self-limit".into(), value)])
        });
        assert_eq!(
            bind_see(&mut runs, &links, &BTreeMap::new()),
            Err(("app:self-limit".into(), site.clone()))
        );
    }
}

#[test]
fn virtue_binding_refuses_an_unknown_word_at_its_site() {
    let site = super::super::input::site("explainer-virtue.toml");
    let mut runs = [Inline::Virtue {
        word: "unknown".into(),
        companion: true,
        first_use: false,
        key: String::new(),
        semantic: String::new(),
        owner: String::new(),
        language: String::new(),
        fragment: String::new(),
        site: site.clone(),
    }];
    assert_eq!(
        bind_see(&mut runs, &BTreeMap::new(), &BTreeMap::new()),
        Err(("v:unknown".into(), site))
    );
}

#[test]
fn see_label_range_is_protected_from_reader_literal_detection() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declaration = crate::UnitSource {
        file: "units/documents.toml".into(),
        bytes: super::super::input::read(&root, "units/documents.toml").unwrap(),
    };
    let mut statements = super::super::input::sources(
        &root,
        &super::super::input::discover(&root, "units/statements", false).unwrap(),
    )
    .unwrap();
    let source = statements
        .iter_mut()
        .find(|source| source.file.ends_with("coda-audit-bottoms.toml"))
        .unwrap();
    source.bytes = String::from_utf8(source.bytes.clone())
        .unwrap()
        .replace("app:self-limit", "app:self:limit")
        .into_bytes();
    let corpus = crate::load_unit_sources(declaration, statements).unwrap();
    let unit = corpus
        .units()
        .iter()
        .find(|unit| unit.label().as_str() == "sec:coda:audit-bottoms")
        .unwrap();
    let text = &unit.texts()["en"];
    let protected = insertion_protection(text);
    let label = ftoo_manifest::reader_label_literals(text.text())
        .into_iter()
        .find(|range| &text.text()[range.clone()] == "app:self:limit")
        .unwrap();
    assert!(
        protected
            .iter()
            .any(|range| range.start <= label.start && label.end <= range.end)
    );
}

#[test]
fn index_entry_after_target_becomes_available_refuses_emission() {
    let plan = excerpt_plan();
    let mut rendered = super::super::markdown::render(&plan);
    rendered.push_str("\n## References to unavailable content\n\n<a id=\"method-self-limit\"></a>appendix G — The method’s self-limit. Not yet available in this rendering.\n");
    assert!(check_emission(&plan, &rendered, DocumentTarget::Markdown).is_err());
}

#[test]
fn excerpt_gap_uses_checked_source_lines() {
    let first = super::super::input::Inclusion {
        source: "documents/paper/parts/fixture.tex".into(),
        unit: "first".into(),
        fragment: "first.tex".into(),
        role: "paragraph".into(),
        line: 1,
    };
    let second = super::super::input::Inclusion {
        line: 3,
        ..first.clone()
    };
    let path = first.source.clone();
    let mut inputs = BTreeMap::from([(
        path.clone(),
        b"% generated: first\n \r\n% generated: second\n".to_vec(),
    )]);
    assert!(!source_material_between(&first, &second, &inputs));
    inputs.insert(
        path,
        b"% generated: first\nAuthored text.\n% generated: second\n".to_vec(),
    );
    assert!(source_material_between(&first, &second, &inputs));
    let second_source = super::super::input::Inclusion {
        source: "documents/paper/parts/another.tex".into(),
        ..second
    };
    assert!(source_material_between(&first, &second_source, &inputs));
}

fn inherited_inputs(root: &Path) -> BTreeMap<String, Vec<u8>> {
    super::super::inherited_support::COMPARED_PATHS
        .into_iter()
        .chain([
            super::super::inherited_support::TYPED_PATH,
            super::super::inherited_support::MACROS_PATH,
            "documents/paper-build/compat.tex",
        ])
        .map(|path| (path.into(), fs::read(root.join(path)).unwrap()))
        .collect()
}

#[test]
fn support_required_changed_typed_source_has_located_document_error()
-> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let support = super::super::NativeSupport::from_environment(&root)
        .map_err(|error| format!("{error:?}"))?;
    let graph = ftoo_manifest::seed()?;
    let book = ftoo_manifest::addressing(&graph)?;
    let catalogue = ftoo_manifest::notation(&book)?;
    let mut inputs = inherited_inputs(&root);
    let intact = crate::notation::with_preparation(None, &catalogue, |notation| {
        super::super::render_artifacts(
            &root,
            &support,
            &book,
            &BTreeMap::new(),
            &[],
            notation,
            &inputs,
            &[],
        )
    });
    assert!(intact.is_ok());
    let path = super::super::inherited_support::TYPED_PATH;
    inputs.get_mut(path).unwrap().push(b' ');
    let actual = crate::notation::with_preparation(None, &catalogue, |notation| {
        super::super::render_artifacts(
            &root,
            &support,
            &book,
            &BTreeMap::new(),
            &[],
            notation,
            &inputs,
            &[],
        )
    });
    assert_eq!(
        actual,
        Err(super::super::failure(
            RuleId::M056,
            AssemblyStage::Source,
            AssemblySite::Inventory { path: path.into() },
            AssemblyFault::InheritedSupport {
                reason: "ChangedSource(\"ftoo_typed_tools.tex\")".into(),
            },
        ))
    );
    Ok(())
}

fn math_run(body: &str, site: &UnitSite) -> Inline {
    Inline::Math {
        definition_site: super::super::input::site("units/definitions/fixture.toml"),
        key: "fixture".into(),
        markdown: body.into(),
        latex: body.into(),
        pending: vec![],
        site: site.clone(),
    }
}

#[test]
fn observed_markdown_contexts_use_exact_sources() {
    let site = super::super::input::site("units/statements/fixture.toml");
    let block = |depth, runs| Block {
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        unit: "sec:fixture:math".into(),
        depth,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: site.clone(),
        runs,
    };
    let mut plan = DocumentPlan {
        document: "fixture".into(),
        language: "en".into(),
        coverage: Coverage::fixture("Coverage.", "Slice."),
        screen: None,
        blocks: vec![block(None, vec![math_run("g=0", &site)])],
    };
    super::super::markdown::check_math_admission(&plan).unwrap();
    for source in [r"\mathbf{x}", r"\mathcal{B}", r"\mathbb{R}", r"\mathsf{x}"] {
        plan.blocks[0].runs = vec![math_run(source, &site)];
        assert!(super::super::markdown::check_math_admission(&plan).is_err());
    }
    plan.blocks[0].runs = vec![math_run("g=0", &site)];
    plan.blocks[0].depth = Some(4);
    super::super::markdown::check_math_admission(&plan).unwrap();
    plan.blocks[0].runs = vec![math_run(r"a\vert b", &site)];
    assert!(super::super::markdown::check_math_admission(&plan).is_err());
    plan.blocks[0].depth = None;
    assert!(super::super::markdown::check_math_admission(&plan).is_err());
    plan.blocks[0].runs = vec![Inline::Text("Table.".into())];
    plan.blocks[0].displays.insert(
        DocumentTarget::Markdown,
        DisplayBody {
            source: "| Header |\n| --- |\n| @math{fixture} |".into(),
            layout: ftoo_manifest::DisplayLayout::Table {
                columns: vec!["---".into()],
                rows: vec![vec![0], vec![1]],
                rules: vec![],
            },
            regions: vec![
                block(None, vec![Inline::Text("Header".into())]),
                block(None, vec![math_run(r"a\vert b", &site)]),
            ],
            site: site.clone(),
        },
    );
    super::super::markdown::check_math_admission(&plan).unwrap();
    plan.blocks[0]
        .displays
        .get_mut(&DocumentTarget::Markdown)
        .unwrap()
        .regions[1]
        .runs = vec![math_run("a|b", &site)];
    assert!(super::super::markdown::check_math_admission(&plan).is_err());
}

#[test]
#[allow(clippy::too_many_lines)] // One probe checks the complete transport matrix.
fn support_required_adr068_forge_candidate_probe() {
    use super::super::equation::{DisplayParent, markdown_admitted};
    use ftoo_manifest::corpus::{EquationContainer, decode_equation};
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    let site = super::super::input::site("units/statements/fixture.toml");
    let inline = |source: &str| {
        let mut output = String::new();
        super::super::markdown::inline(&mut output, &[math_run(source, &site)]);
        output
    };
    let bare = inline("g=0");
    let unary = inline("{−x}");
    let bar = inline(r"a\vert b");
    assert_eq!(bare, "$`g=0`$");
    assert_eq!(unary, "$`{−x}`$");
    assert_eq!(bar, r"$`a\vert b`$");
    let mut probe = String::from("# ADR 068 Forge mathematics candidates\n\n");
    probe.push_str("<a href=\"#equation-eq-forge-array\">Eq. 2.3</a>\n\n");
    writeln!(probe, "Prose before {bare}, prose after; {unary} follows.").unwrap();
    writeln!(probe, "\nLine edge {}", inline("a−b")).unwrap();
    writeln!(
        probe,
        "\n- List item: {} with adjacent prose.",
        inline("{−x}")
    )
    .unwrap();
    writeln!(probe, "\n#### Heading {} and text", inline("g=0")).unwrap();
    writeln!(
        probe,
        "\n{} <!-- label eq:fixture:forge -->",
        inline("x^{−1}")
    )
    .unwrap();
    probe.push_str("\n## Minus and glyph controls\n\n");
    for (name, source) in [
        ("ASCII grouped control", "{-x}"),
        ("Unicode grouped candidate", "{−x}"),
        ("Atom", "−x"),
        ("Fraction", r"{−\frac{1}{2}}"),
        ("Binary", "a−b"),
        ("Adjacent", "{−{−x}}"),
        ("Subtract negative", "a−{−b}"),
        ("Script", "x^{−1}"),
        ("Omega", "ω"),
        ("Phi", "ϕ"),
        ("Sigma", "σ"),
        ("Bold", r"\mathbf{x}"),
        ("Script face", r"\mathcal{B}"),
        ("Blackboard", r"\mathbb{R}"),
        ("Sans", r"\mathsf{x}"),
    ] {
        writeln!(probe, "{name}: {}", inline(source)).unwrap();
    }
    let flow = r"\underbrace{\dot{σ}}_{\text{change in overlap}}\;=\;\underbrace{{ω}_{\mathrm{net}}}_{\text{will, signed}}\;−\;\underbrace{γσ}_{\text{decay}}\;+\;\underbrace{\text{reward-fed growth}}_{\text{surplus}×\text{witness density}}.";
    let flow = super::super::plan::markdown_display_spelling(flow);
    assert!(flow.contains(r"\hspace{0.2778em}−\hspace{0.2778em}"));
    writeln!(probe, "\n$$\n{flow}\n$$").unwrap();
    let braces = super::super::plan::markdown_display_spelling(r"\{a\,b\}");
    assert_eq!(braces, r"\lbrace a\hspace{0.1667em}b\rbrace ");
    writeln!(probe, "\n$$\n{braces}\n$$").unwrap();
    writeln!(probe, "\n| Context | Emitted math |\n| --- | --- |\n| Pipe-safe cell | {bar} |\n| Unary cell | {} |\n| Binary cell | {} |", inline("{−x}"), inline("a−b")).unwrap();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    crate::notation::with_preparation(None, &catalogue, |notation| {
        for source in [r"a\;b", r"a\,b", r"a\:b", r"a\!b", r"a\ b", r"\{a\}"] {
            let lowered = super::super::plan::markdown_display_spelling(source);
            assert!(notation.mathml_display(&lowered).unwrap().is_ok(), "{lowered}");
        }
        probe.push_str("\n## Checked equation transport\n\n");
        for (key, source) in [
            ("eq:forge:boxed", r"\begin{equation}\boxed{x}\label{eq:forge:boxed}\end{equation}"),
            ("eq:forge:align", r"\begin{align}x&y\notag\\[4pt]a&b\label{eq:forge:align}\end{align}"),
            ("eq:forge:cases", r"\begin{equation}\begin{cases}a&b\\c&d\end{cases}\label{eq:forge:cases}\end{equation}"),
            ("eq:forge:pmatrix", r"\begin{equation}\begin{pmatrix}a&b\\c&d\end{pmatrix}\label{eq:forge:pmatrix}\end{equation}"),
            ("eq:forge:array", r"\begin{equation}\begin{array}{c|c|c}a&b&c\\\hline d&e&f\end{array}\label{eq:forge:array}\end{equation}"),
        ] {
            let path = "synthetic.tex";
            let draft = decode_equation(path, source, 0, &mut |leaf| {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                    .map(|parsed| parsed.draft().clone())
                    .map_err(|error| format!("{error:?}"))
            }).unwrap();
            let checked = EquationContainer::admit(draft).unwrap();
            let numbers = BTreeMap::from([(key.to_owned(), "2.3".to_owned())]);
            let sources = BTreeMap::from([(path.to_owned(), source.as_bytes().to_vec())]);
            let planned = super::super::equation::plan_equation(super::super::equation::DisplayParent::TopLevel,
                &checked, notation, None, &numbers, &sources, None, &site,
            ).unwrap();
            assert!(markdown_admitted(&planned, DisplayParent::TopLevel), "{key}");
            assert!(!markdown_admitted(&planned, DisplayParent::Granting), "{key}");
            assert!(!markdown_admitted(&planned, DisplayParent::Series), "{key}");
            assert_eq!(markdown_admitted(&planned, DisplayParent::Appendix), key == "eq:forge:boxed", "{key}");
            if key == "eq:forge:align" {
                use super::super::equation::ResultChildPlan;
                use super::super::plan::{ContainerKind, GrantSpan, ResultPlan};
                let mut alignment = planned.clone();
                alignment.rows[1].fragment = None;
                let mut result = ResultPlan {
                    grants: vec![GrantSpan { range: 1..2, constants: "c:Gstar".into(), explanation: String::new(), opening: r"\begin{granting}{c:Gstar}".into() }],
                    registered: true,
                    kind: ContainerKind::Result(ftoo_manifest::corpus::ResultKind::Definition),
                    key: "synthetic".into(),
                    title: "Synthetic".into(),
                    number: "1.1".into(),
                    grade: None,
                    grade_gap: false,
                    effects: Vec::new(),
                    children: vec![
                        ResultChildPlan::Paragraph(vec![Inline::Text("Before.".into())]),
                        ResultChildPlan::Equation(alignment),
                        ResultChildPlan::Paragraph(vec![Inline::Text("After.".into())]),
                    ],
                    fragment: "result-synthetic".into(),
                };
                assert!(result.admitted_grants());
                result.children.pop();
                assert!(!result.admitted_grants());
            }
            if key == "eq:forge:boxed" {
                let mut disallowed = planned.clone();
                disallowed.rows[0].cells[0] = super::super::equation::EquationNodePlan::Math {
                    run: Box::new(math_run(r"\operatorname{x}", &site)),
                    site: planned.rows[0].site.clone(),
                };
                let block = Block {
                    pending_names: BTreeMap::new(), displays: BTreeMap::new(),
                    unit: "unit:fixture".into(), depth: None, quotation: false,
                    paragraph: false, equation: false, econ: None, result: None,
                    plain: Some(super::super::plan::PlainBlock::Equation(Box::new(disallowed))),
                    site: site.clone(), runs: Vec::new(),
                };
                let document = DocumentPlan {
                    document: "fixture".into(), language: "en".into(),
                    coverage: Coverage::fixture("Coverage.", "Slice."),
                    screen: None, blocks: vec![block],
                };
                assert!(super::super::markdown::check_math_admission(&document).is_err());
            }
            let markdown = super::super::equation::render_markdown(&planned);
            if key == "eq:forge:array" {
                assert!(markdown.contains(r"\hline d"));
                assert!(!markdown.contains(r"\hlined"));
            }
            assert!(super::super::equation::recover_markdown(&markdown, &planned).is_some());
            writeln!(probe, "### {key}\n\n{markdown}").unwrap();
            let fragment = planned.rows.iter().find_map(|row| row.fragment.as_deref()).unwrap();
            writeln!(probe, "\n<a href=\"#{fragment}\">Eq. 2.3</a>\n").unwrap();
        }
        Ok::<(), super::super::diagnostics::DocumentError>(())
    }).unwrap();
    assert!(!probe.contains("data-"));
    for (index, block) in probe.split("$$").enumerate() {
        if index % 2 == 1 {
            assert!(!block.contains(r"\[4pt]"));
            for (at, _) in block.match_indices(r"\\") {
                assert_eq!(block.as_bytes().get(at + 2), Some(&b'\n'));
            }
        }
    }
    let mut in_math = false;
    let lines: Vec<_> = probe.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        if *line == "$$" {
            if in_math {
                assert!(lines.get(index + 1).is_none_or(|next| next.is_empty()));
            }
            in_math = !in_math;
        }
    }
    assert!(!in_math);
    for fragment in probe.split("<a id=\"equation-").skip(1) {
        assert!(!fragment.split_once("\"></a>").unwrap().0.contains(' '));
    }
    assert_eq!(
        Sha256::digest(probe.as_bytes()).as_slice(),
        &[
            113, 216, 239, 42, 69, 17, 65, 72, 59, 209, 73, 0, 174, 83, 86, 170, 235, 154, 6, 91,
            75, 235, 117, 238, 246, 145, 136, 57, 211, 254, 168, 201
        ]
    );
}

#[test]
#[allow(clippy::too_many_lines)] // One fixture checks every admitted writer context and its refusals.
fn markdown_math_context_envelopes() {
    use super::super::diagnostics::MarkdownMathReason;
    let site = super::super::input::site("units/statements/fixture.toml");
    let block = |unit: &str, depth, runs| Block {
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        unit: unit.into(),
        depth,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: site.clone(),
        runs,
    };
    let mut plan = DocumentPlan {
        document: "fixture".into(),
        language: "en".into(),
        coverage: Coverage::fixture("Coverage.", "Slice."),
        screen: None,
        blocks: vec![
            block(
                "sec:fixture:prose",
                None,
                vec![
                    Inline::Text("Value ".into()),
                    math_run("{x}_{1}", &site),
                    Inline::Text(".".into()),
                ],
            ),
            block(
                "sec:fixture:heading",
                Some(4),
                vec![Inline::Text("Value ".into()), math_run("{y}_{2}", &site)],
            ),
            block(
                "sec:fixture:table",
                None,
                vec![Inline::Text("Table.".into())],
            ),
            block(
                "sec:fixture:pending",
                None,
                vec![Inline::Math {
                    definition_site: super::super::input::site("units/definitions/fixture.toml"),
                    key: "pending".into(),
                    markdown: "p".into(),
                    latex: "p".into(),
                    pending: vec![crate::PendingEntry::fixture(
                        ftoo_manifest::DefinitionId::FirstCoefficient,
                        0,
                        "{p}_{4}",
                        vec![ftoo_manifest::PendingReason::FormulationProposed {
                            object: NodeId::LangevinCoefficientOneValue,
                        }],
                        vec![],
                    )],
                    site: site.clone(),
                }],
            ),
        ],
    };
    plan.blocks[3].pending_names.insert(
        (
            DocumentTarget::Markdown,
            ftoo_manifest::DefinitionId::FirstCoefficient,
        ),
        vec![super::super::PendingReaderName {
            reason: 0,
            role: ftoo_manifest::ReasonRole::Subject,
            object: NodeId::LangevinCoefficientOneValue,
            handle: "v:1".into(),
            label: "claim:langevin:coefficient-one-value".into(),
            token: "u3-p0-r0".into(),
        }],
    );
    plan.blocks[2].displays.insert(
        DocumentTarget::Markdown,
        DisplayBody {
            source: "| Header |\n| --- |\n| @math{fixture} |".into(),
            layout: ftoo_manifest::DisplayLayout::Table {
                columns: vec!["---".into()],
                rows: vec![vec![0], vec![1]],
                rules: vec![],
            },
            regions: vec![
                block(
                    "sec:fixture:table",
                    None,
                    vec![Inline::Text("Header".into())],
                ),
                block("sec:fixture:table", None, vec![math_run("{z}_{3}", &site)]),
            ],
            site: site.clone(),
        },
    );
    super::super::markdown::check_math_admission(&plan).unwrap();
    let (annotated, reader) = super::super::markdown::emit(&plan, &[]).unwrap();
    assert_eq!(
        reader,
        super::super::markdown::erase_annotations(&annotated).unwrap()
    );
    let mut prose = String::new();
    super::super::markdown::inline(&mut prose, &plan.blocks[0].runs);
    assert_eq!(prose, "Value $`{x}_{1}`$.");
    let mut heading = String::new();
    super::super::markdown::inline(&mut heading, &plan.blocks[1].runs);
    assert_eq!(heading, "Value $`{y}_{2}`$");
    assert!(annotated.contains("| Header |\n| --- |\n| $`{z}_{3}`$ |"));
    for expected in [
        "$`{x}_{1}`$",
        "$`{y}_{2}`$",
        "$`{z}_{3}`$",
        "Pending notation: $`{p}_{4}`$",
    ] {
        assert!(annotated.contains(expected));
        assert!(reader.contains(expected));
    }
    let assert_fault = |fault: DocumentError, context: &str, reason: MarkdownMathReason| {
        let DocumentError::Assembly(errors) = fault else {
            panic!("math refusal")
        };
        let diagnostic = &errors.diagnostics()[0];
        assert_eq!(
            (diagnostic.rule, diagnostic.stage),
            (RuleId::M055, AssemblyStage::Emission)
        );
        assert_eq!(diagnostic.site, AssemblySite::Source(site.clone()));
        assert_eq!(
            diagnostic.fault,
            AssemblyFault::UnsupportedMarkdownMath {
                context: context.into(),
                reason,
                key: "fixture".into(),
                definition_site: super::super::input::site("units/definitions/fixture.toml"),
            }
        );
    };
    let original = plan.blocks[0].runs.clone();
    for (runs, context, reason) in [
        (
            vec![Inline::Text("Value ".into()), math_run("x|y", &site)],
            "ordinary prose",
            MarkdownMathReason::ForbiddenBodyCharacter {
                character: '|',
                offset: 1,
            },
        ),
        (
            vec![Inline::Text("Value ".into()), math_run("x`y", &site)],
            "ordinary prose",
            MarkdownMathReason::ForbiddenBodyCharacter {
                character: '`',
                offset: 1,
            },
        ),
        (
            vec![
                Inline::Tag {
                    handle: "v:1".into(),
                    label: "def:fixture:one".into(),
                    token: "u0-t0".into(),
                    site: site.clone(),
                },
                Inline::Text(String::new()),
                math_run("x", &site),
            ],
            "ordinary prose",
            MarkdownMathReason::DirectTagOrCitationAdjacency,
        ),
    ] {
        plan.blocks[0].runs = runs;
        assert_fault(
            super::super::markdown::emit(&plan, &[]).unwrap_err(),
            context,
            reason,
        );
    }
    plan.blocks[0].runs = vec![
        Inline::Tag {
            handle: "v:1".into(),
            label: "def:fixture:one".into(),
            token: "u0-t0".into(),
            site: site.clone(),
        },
        Inline::Text(" ".into()),
        math_run("x", &site),
    ];
    super::super::markdown::check_math_admission(&plan).unwrap();
    plan.blocks[0].runs = vec![
        Inline::Citation {
            identity: super::super::CitationIdentity {
                label: "dec:fixture:source".into(),
                resolved: None,
                handle: "record".into(),
                token: "u0-c0".into(),
                position: ftoo_manifest::ReaderIdentityPosition::Citation {
                    unit: "sec:fixture:prose".into(),
                    span: 0,
                    target: None,
                },
                mint: None,
            },
            text: "record".into(),
            site: site.clone(),
        },
        Inline::Text(String::new()),
        math_run("x", &site),
    ];
    assert_fault(
        super::super::markdown::check_math_admission(&plan).unwrap_err(),
        "ordinary prose",
        MarkdownMathReason::DirectTagOrCitationAdjacency,
    );
    plan.blocks[0].runs.insert(1, Inline::Text(" ".into()));
    super::super::markdown::check_math_admission(&plan).unwrap();
    plan.blocks[0].runs = vec![
        math_run("a", &site),
        Inline::Text(String::new()),
        math_run("b", &site),
    ];
    assert_fault(
        super::super::markdown::check_math_admission(&plan).unwrap_err(),
        "ordinary prose",
        MarkdownMathReason::DirectMathAdjacency,
    );
    plan.blocks[0].runs = vec![
        Inline::Mention {
            text: "code".into(),
            site: site.clone(),
        },
        Inline::Text(String::new()),
        math_run("b", &site),
    ];
    assert_fault(
        super::super::markdown::check_math_admission(&plan).unwrap_err(),
        "ordinary prose",
        MarkdownMathReason::DirectCodeMentionAdjacency,
    );
    plan.blocks[0].runs = original;
    plan.blocks[1].depth = Some(2);
    assert_fault(
        super::super::markdown::check_math_admission(&plan).unwrap_err(),
        "unobserved heading",
        MarkdownMathReason::UnobservedContext,
    );
    plan.blocks[1].depth = Some(4);
    plan.blocks[2]
        .displays
        .get_mut(&DocumentTarget::Markdown)
        .unwrap()
        .source = "| @math{fixture} |\n| --- |\n| Header |".into();
    plan.blocks[2]
        .displays
        .get_mut(&DocumentTarget::Markdown)
        .unwrap()
        .layout = ftoo_manifest::DisplayLayout::Table {
        columns: vec!["---".into()],
        rows: vec![vec![1], vec![0]],
        rules: vec![],
    };
    assert_fault(
        super::super::markdown::check_math_admission(&plan).unwrap_err(),
        "table header cell",
        MarkdownMathReason::UnobservedContext,
    );
    plan.blocks[2]
        .displays
        .get_mut(&DocumentTarget::Markdown)
        .unwrap()
        .layout = ftoo_manifest::DisplayLayout::Quote {
        rows: vec![Some(0)],
    };
    assert_fault(
        super::super::markdown::check_math_admission(&plan).unwrap_err(),
        "blockquote",
        MarkdownMathReason::UnobservedContext,
    );
    let mut screen = excerpt_plan();
    screen.blocks[1].runs = vec![math_run("x", &site)];
    assert_fault(
        super::super::markdown::check_math_admission(&screen).unwrap_err(),
        "refrain HTML block",
        MarkdownMathReason::UnobservedContext,
    );
}

#[test]
#[allow(clippy::too_many_lines)] // Recovery damage cases share one checked plan and rendering.
fn markdown_math_recovery_rejects_envelope_and_body_damage() {
    let site = super::super::input::site("units/statements/fixture.toml");
    let math_site = super::super::input::site("units/statements/math-use.toml");
    let mut plan = DocumentPlan {
        document: "fixture".into(),
        language: "en".into(),
        coverage: Coverage::fixture("Coverage.", "Slice."),
        screen: None,
        blocks: vec![Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: "sec:fixture:math".into(),
            depth: None,
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: site.clone(),
            runs: vec![
                Inline::Text("Value ".into()),
                math_run("{x}_{1}", &math_site),
                Inline::Text(".".into()),
            ],
        }],
    };
    plan.blocks.push(Block {
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        unit: "sec:fixture:following".into(),
        depth: None,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: site.clone(),
        runs: vec![Inline::Text("Following.".into())],
    });
    let source = super::super::markdown::render(&plan);
    assert_eq!(
        check_emission(&plan, &source, DocumentTarget::Markdown),
        Ok(())
    );
    assert!(super::recover_markdown("$x$", std::iter::empty::<&str>()).is_none());
    for replacement in ["${x}_{1}$", "$`{x}_{1}$", "$`{x}{1}`$", "$x$"] {
        let changed = source.replacen("$`{x}_{1}`$", replacement, 1);
        assert_ne!(changed, source);
        let fault = check_emission(&plan, &changed, DocumentTarget::Markdown).unwrap_err();
        let DocumentError::Assembly(errors) = fault else {
            panic!("recovery refusal")
        };
        let diagnostic = &errors.diagnostics()[0];
        assert_eq!(
            (diagnostic.rule, diagnostic.stage),
            (RuleId::M055, AssemblyStage::Emission)
        );
        let start = changed.find("<!-- unit sec:fixture:math").unwrap();
        let end = changed.find("<!-- unit sec:fixture:following").unwrap();
        assert!(
            matches!(&diagnostic.site, AssemblySite::Generated { path, bytes, .. } if path == "generated/documents/fixture/en.labels.md" && *bytes == (start..end))
        );
        let AssemblyFault::EmissionMismatch {
            missing, changed, ..
        } = &diagnostic.fault
        else {
            panic!("whole-block mismatch")
        };
        assert!(
            missing.iter().any(|record| record.site == math_site)
                || changed.iter().any(|pair| pair.expected.site == math_site)
        );
    }
    let first_site = math_site.child("runs").child("1");
    let second_site = math_site.child("runs").child("3");
    let mut first = math_run("{x}_{1}", &first_site);
    let mut second = math_run("{x}_{1}", &second_site);
    if let Inline::Math { key, .. } = &mut first {
        *key = "first".into();
    }
    if let Inline::Math { key, .. } = &mut second {
        *key = "second".into();
    }
    plan.blocks[0].runs = vec![
        Inline::Text("First ".into()),
        first,
        Inline::Text(" then ".into()),
        second,
        Inline::Text(" follows.".into()),
    ];
    let repeated = super::super::markdown::render(&plan);
    assert_eq!(
        check_emission(&plan, &repeated, DocumentTarget::Markdown),
        Ok(())
    );
    for changed in [
        repeated.replacen("$`{x}_{1}`$", "", 1),
        repeated.replacen(" follows.", " moves.", 1),
        repeated.replacen(" then ", " and ", 1),
    ] {
        assert_ne!(changed, repeated);
        assert!(check_emission(&plan, &changed, DocumentTarget::Markdown).is_err());
    }
}

#[test]
fn reader_diagnostics_sort_families_before_owners_and_indices() {
    use ftoo_manifest::{AddressTarget, DefinitionId, ReaderIdentityReason};
    use std::fmt::Write;
    let diagnostic = |position, unit: Option<&str>| AssemblyDiagnostic {
        rule: RuleId::M055,
        stage: AssemblyStage::Emission,
        document: Some("main".into()),
        unit: unit.map(String::from),
        language: Some("en".into()),
        target: None,
        site: AssemblySite::ReaderIdentity {
            position,
            origins: vec![],
        },
        fault: AssemblyFault::ReaderIdentity {
            target: AddressTarget::Theory(NodeId::LangevinCoefficientOne),
            reason: ReaderIdentityReason::MissingTag,
            candidates: vec![],
        },
    };
    let coverage = diagnostic(
        ReaderIdentityPosition::Coverage {
            index: 0,
            object: NodeId::LangevinCoefficientOne,
        },
        None,
    );
    let pending = diagnostic(
        ReaderIdentityPosition::Pending {
            unit: "sec:z:pending".into(),
            definition: DefinitionId::FirstCoefficient,
            reason: 0,
        },
        Some("sec:z:pending"),
    );
    let first = diagnostic(
        ReaderIdentityPosition::Citation {
            unit: "sec:a:citation".into(),
            span: 0,
            target: None,
        },
        Some("sec:a:citation"),
    );
    let second = diagnostic(
        ReaderIdentityPosition::Citation {
            unit: "sec:a:citation".into(),
            span: 1,
            target: None,
        },
        Some("sec:a:citation"),
    );
    let mut no_live = first.clone();
    if let AssemblyFault::ReaderIdentity { reason, .. } = &mut no_live.fault {
        *reason = ReaderIdentityReason::NoLiveTag;
    }
    let mut documentary = first.clone();
    if let AssemblyFault::ReaderIdentity { target, .. } = &mut documentary.fault {
        *target = AddressTarget::Documentary("dec:fixture:source".into());
    }
    let expected = vec![
        coverage.clone(),
        pending.clone(),
        first.clone(),
        no_live.clone(),
        documentary.clone(),
        second.clone(),
    ];
    let actual = AssemblyErrors::from_diagnostics(vec![
        second,
        documentary,
        no_live,
        first,
        pending,
        coverage,
    ])
    .unwrap();
    assert_eq!(actual.diagnostics(), expected);
    let mut display = String::new();
    for diagnostic in expected {
        writeln!(display, "{diagnostic}").unwrap();
    }
    assert_eq!(actual.to_string(), display);
}

fn plan(book: &ftoo_manifest::AddressBook<'_>) -> DocumentPlan {
    DocumentPlan {
        document: "fixture".into(),
        language: "en".into(),
        coverage: Coverage::build(book, "Coverage.", "fixture", "en").unwrap(),
        screen: None,
        blocks: vec![Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: "sec:fixture:reader".into(),
            depth: None,
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: super::super::input::site("fixture.toml"),
            runs: vec![Inline::Text("Body.".into())],
        }],
    }
}
fn render(plan: &DocumentPlan, target: DocumentTarget) -> String {
    if target == DocumentTarget::Latex {
        super::super::latex::render(plan)
    } else {
        super::super::markdown::render(plan)
    }
}

#[test]
#[allow(clippy::too_many_lines)] // Child kinds share one ordered emission and mutation control.
fn result_child_and_list_item_emissions_keep_their_source_sites() {
    let mut plan = excerpt_plan();
    let site = super::super::input::site("units/corpus/fixture.toml")
        .child("unit")
        .child("blocks")
        .child("0");
    let tag_site = site.child("children").child("0").child("runs").child("1");
    let tag = Inline::DocumentaryPaperTag {
        value: ftoo_manifest::DocumentaryPaperTagValue {
            key: "g:knock".into(),
            spelling: "g:knock".into(),
            target: "g:knock".into(),
            lookup_site: ftoo_manifest::PaperEvidenceSite {
                file: "documents/paper-build/reader-tags.toml".into(),
                line: 1,
            },
            declaring_owner: "documents/paper/parts/partA.tex".into(),
            confirmation: "dec:reader:confirmed-tags".into(),
        },
        source_command: "\\ftag".into(),
        star: false,
        site: tag_site.clone(),
    };
    let mut result = Block {
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        unit: "result:fixture".into(),
        depth: None,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site,
        runs: Vec::new(),
    };
    result.result = Some(super::super::plan::ResultPlan {
        grants: Vec::new(),
        registered: true,
        kind: super::super::plan::ContainerKind::Result(ftoo_manifest::corpus::ResultKind::Remark),
        key: "r:fixture".into(),
        title: "A remark".into(),
        number: "2.1".into(),
        grade: None,
        grade_gap: false,
        effects: Vec::new(),
        children: vec![super::super::equation::ResultChildPlan::Paragraph(vec![
            Inline::Text("See ".into()),
            tag,
        ])],
        fragment: "result-r-fixture".into(),
    });
    plan.blocks[1] = result;
    let records = plan.records(DocumentTarget::Markdown);
    assert!(records.iter().any(|record| matches!(&record.kind,
        EmissionKind::DocumentaryTag { key } if key == "g:knock")
        && record.site == tag_site));
    for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
        let output = render(&plan, target);
        assert_eq!(check_emission(&plan, &output, target), Ok(()));
        let changed = output.replacen("g:knock", "g:wrong", 1);
        let error = check_emission(&plan, &changed, target).unwrap_err();
        let DocumentError::Assembly(diagnostics) = &error else {
            panic!("located child emission refusal");
        };
        assert!(matches!(
            &diagnostics.diagnostics()[0].site,
            AssemblySite::Generated { origins, .. }
                if origins.iter().any(|origin| origin.site == tag_site)
        ));
        assert!(format!("{error:?}").contains("EmissionMismatch"));
        let removed = output.replacen("g:knock", "", 1);
        let error = check_emission(&plan, &removed, target).unwrap_err();
        let DocumentError::Assembly(diagnostics) = &error else {
            panic!("located removed-child emission refusal");
        };
        assert!(matches!(
            &diagnostics.diagnostics()[0].site,
            AssemblySite::Generated { origins, .. }
                if origins.iter().any(|origin| origin.site == tag_site)
        ));
        assert!(format!("{error:?}").contains("EmissionMismatch"));
    }
    let mut list_plan = excerpt_plan();
    let mut list = Block {
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        unit: "block:fixture:list".into(),
        depth: None,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: super::super::input::site("units/corpus/list.toml"),
        runs: Vec::new(),
    };
    let mention_site = list.site.child("items").child("0").child("runs").child("1");
    list.plain = Some(super::super::plan::PlainBlock::Itemize {
        items: vec![
            vec![
                vec![
                    Inline::Text("A ".into()),
                    Inline::Mention {
                        text: "code".into(),
                        site: mention_site.clone(),
                    },
                ],
                vec![Inline::Text("Same.".into())],
            ],
            vec![vec![Inline::Text("Same.".into())]],
        ],
    });
    list_plan.blocks[1] = list;
    assert!(
        list_plan
            .records(DocumentTarget::Markdown)
            .iter()
            .any(|record| record.kind == EmissionKind::Mention && record.site == mention_site)
    );
    for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
        let output = render(&list_plan, target);
        assert_eq!(check_emission(&list_plan, &output, target), Ok(()));
        let owner_change = if target == DocumentTarget::Markdown {
            assert!(output.contains("\n\n  Same.\n- Same."));
            output.replacen("\n\n  Same.\n- Same.", "\n- Same.\n\n  Same.", 1)
        } else {
            output.replacen("\n\nSame.\n\\item Same.", "\n\\item Same.\n\nSame.", 1)
        };
        assert_ne!(owner_change, output);
        assert!(check_emission(&list_plan, &owner_change, target).is_err());
        let changed = output.replacen("code", "wrong", 1);
        let error = check_emission(&list_plan, &changed, target).unwrap_err();
        let DocumentError::Assembly(diagnostics) = &error else {
            panic!("located list-item emission refusal");
        };
        assert!(matches!(
            &diagnostics.diagnostics()[0].site,
            AssemblySite::Generated { origins, .. }
                if origins.iter().any(|origin| origin.site == mention_site)
        ));
        let removed = output.replacen("code", "", 1);
        let error = check_emission(&list_plan, &removed, target).unwrap_err();
        assert!(format!("{error:?}").contains("EmissionMismatch"));
    }
}

#[test]
fn artifact_limit_measures_emitted_bytes() {
    let limit = 16_777_216;
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let mut exact = plan(&book);
    exact.blocks[0].runs = vec![Inline::Text("Body 'é.".into())];
    let baseline = super::super::markdown::render_roles(&exact).unwrap();
    exact
        .coverage
        .declaration
        .push_str(&"a".repeat(limit - baseline.0.len()));
    let (annotated, reader) = super::super::markdown::emit(&exact, &[]).unwrap();
    assert_eq!(annotated.len(), limit);
    for rendered in [&annotated, &reader] {
        assert!(rendered.contains("&#39;é"));
        assert!(
            rendered
                .as_bytes()
                .windows(2)
                .any(|pair| pair == "é".as_bytes())
        );
    }

    exact.coverage.declaration.push('a');
    let actual = super::super::markdown::emit(&exact, &[]).unwrap_err();
    assert_eq!(
        actual,
        super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/fixture/en.labels.md".into(),
                bytes: limit..limit + 1,
                origins: exact.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::Limit {
                resource: ftoo_manifest::AssemblyResource::DocumentBytes,
                limit,
                actual: limit + 1,
            },
        )
    );

    // The annotated role is checked first, so its larger envelope prevents a reader-only boundary in emit.
    let mut reader_exact = plan(&book);
    reader_exact.blocks[0].runs = vec![Inline::Text("Body 'é.".into())];
    let baseline = super::super::markdown::render_roles(&reader_exact).unwrap();
    reader_exact
        .coverage
        .declaration
        .push_str(&"a".repeat(limit - baseline.1.len()));
    let (_, reader) = super::super::markdown::render_roles(&reader_exact).unwrap();
    let path = "generated/documents/fixture/en.md";
    let origins = reader_exact.origins(DocumentTarget::Markdown);
    assert_eq!(reader.len(), limit);
    assert!(reader.contains("&#39;é"));
    assert_eq!(
        super::super::check_rendered_bytes(path, reader.as_bytes(), &origins),
        Ok(())
    );
    let mut one_over = reader;
    one_over.push('a');
    assert_eq!(
        super::super::check_rendered_bytes(path, one_over.as_bytes(), &origins),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: path.into(),
                bytes: limit..limit + 1,
                origins,
            },
            AssemblyFault::Limit {
                resource: ftoo_manifest::AssemblyResource::DocumentBytes,
                limit,
                actual: limit + 1,
            },
        ))
    );
}

#[test]
fn support_required_artifact_limit_measures_emitted_bytes() -> Result<(), Box<dyn std::error::Error>>
{
    let limit = 16_777_216;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let support = super::super::NativeSupport::from_environment(&root)
        .map_err(|error| format!("{error:?}"))?;
    let graph = ftoo_manifest::seed()?;
    let book = ftoo_manifest::addressing(&graph)?;
    let catalogue = ftoo_manifest::notation(&book)?;
    let inputs = inherited_inputs(&root);
    let mut selected_plan = plan(&book);
    selected_plan.coverage.declaration = "a".repeat(limit + 1);
    let selected = BTreeMap::from([(
        "fixture".into(),
        vec![ftoo_manifest::DocumentOutput::Fragment],
    )]);
    let artifacts = crate::notation::with_preparation(None, &catalogue, |notation| {
        super::super::render_artifacts(
            &root,
            &support,
            &book,
            &selected,
            std::slice::from_ref(&selected_plan),
            notation,
            &inputs,
            &[],
        )
    })?;
    assert!(artifacts.iter().any(|artifact| {
        artifact.path() == "generated/documents/fixture/sec-fixture-reader.tex"
    }));

    let mut oversize_plan = plan(&book);
    let baseline = super::super::latex::render(&oversize_plan);
    let body_len = limit + 1
        - (baseline.len() - super::super::latex::prose_text("Body.").len())
        - super::super::latex::prose_text("é#").len();
    let mut body = String::from("é#");
    body.push_str(&"a".repeat(body_len));
    oversize_plan.blocks[0].runs = vec![Inline::Text(body)];
    let rendered = super::super::latex::render(&oversize_plan);
    assert_eq!(rendered.len(), limit + 1);
    assert!(rendered.contains("é\\#"));
    let origins = oversize_plan.origins(DocumentTarget::Latex);
    let selected = BTreeMap::from([("fixture".into(), vec![ftoo_manifest::DocumentOutput::Latex])]);
    let actual = crate::notation::with_preparation(None, &catalogue, |notation| {
        super::super::render_artifacts(
            &root,
            &support,
            &book,
            &selected,
            std::slice::from_ref(&oversize_plan),
            notation,
            &inputs,
            &[],
        )
    })
    .expect_err("the rendered artifact exceeds the document limit");
    assert_eq!(
        actual,
        super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/fixture/en.tex".into(),
                bytes: limit..limit + 1,
                origins,
            },
            AssemblyFault::Limit {
                resource: ftoo_manifest::AssemblyResource::DocumentBytes,
                limit,
                actual: limit + 1,
            },
        )
    );
    Ok(())
}

fn excerpt_plan() -> DocumentPlan {
    let site = super::super::input::site("units/skeletons/paper-pilot.toml");
    let block = |unit: &str, text: &str, depth| Block {
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        unit: unit.into(),
        depth,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: site.clone(),
        runs: vec![Inline::Text(text.into())],
    };
    let mut coverage = Coverage::fixture("Coverage.", "Slice.");
    coverage.audit = vec![vec![Inline::Text("Audit scope: bounded.".into())]];
    let mut plan = DocumentPlan {
        document: "paper-pilot".into(),
        language: "en".into(),
        coverage,
        blocks: vec![
            block("sec:pilot:paper-excerpt", "Paper excerpt", Some(1)),
            block("sec:say:direction", "Direction text.", None),
            block("sec:coda:record-limit", "Closing text.", None),
        ],
        screen: None,
    };
    let gaps = [
        GapPosition::Before,
        GapPosition::Between,
        GapPosition::After,
    ]
    .into_iter()
    .map(|position| screen_gap(&plan, &site, position).unwrap())
    .collect();
    let refrains = [
        ("sec:say:direction", "sec:which-way"),
        ("sec:coda:record-limit", "sec:record-limit"),
    ]
    .into_iter()
    .map(|(bound_label, handle)| ScreenRefrain {
        handle: handle.into(),
        bound_label: bound_label.into(),
        fragment: public_fragment(&plan, &site, handle).unwrap(),
        quotation: None,
        site: site.clone(),
        binding_site: None,
    })
    .collect();
    plan.screen = Some(ScreenPlan {
        gaps,
        refrains,
        index: Vec::new(),
        html_gaps: std::collections::BTreeMap::new(),
        end_matter: vec![],
    });
    plan
}

#[test]
fn unknown_plain_result_link_refuses_at_reader_href() {
    let plan = excerpt_plan();
    let reader = "<a href=\"../paper-pilot/en.md#result-other\">Prop. 7.6</a>";
    let error = super::super::markdown::check_reader(&plan, reader, &[]).unwrap_err();
    let DocumentError::Assembly(errors) = error else {
        panic!("reader link refusal")
    };
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(diagnostic.rule, RuleId::M055);
    assert!(
        matches!(&diagnostic.site, AssemblySite::Generated { path, .. }
        if path == "generated/documents/paper-pilot/en.md")
    );
    assert!(
        matches!(&diagnostic.fault, AssemblyFault::ReferenceDestination { reason, .. }
        if reason == "reader reference link differs from checked destination")
    );
    assert!(matches!(
        &diagnostic.fault,
        AssemblyFault::ReferenceDestination { label, .. }
            if label == "../paper-pilot/en.md#result-other"
    ));
}

#[test]
fn paper_tag_reader_span() {
    use ftoo_manifest::{PaperEvidenceSite, PaperTagValue};
    let mut plan = excerpt_plan();
    let site = super::super::input::site("units/statements/fixture.toml");
    let evidence = PaperEvidenceSite {
        file: "documents/paper-build/paper-tags.tsv".into(),
        line: 1,
    };
    plan.blocks.insert(
        1,
        Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: "sec:fixture:paper-tag".into(),
            depth: None,
            quotation: false,
            paragraph: true,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: site.clone(),
            runs: vec![
                Inline::Text("A ".into()),
                Inline::PaperTag {
                    value: PaperTagValue {
                        key: "src:nd".into(),
                        spelling: "src:nd".into(),
                        target: "node".into(),
                        target_kind: "node".into(),
                        lookup_site: evidence.clone(),
                        alias_site: None,
                        declaration_sites: vec![evidence],
                    },
                    mint: None,
                    source_command: None,
                    star: false,
                    site: site.clone(),
                },
                Inline::Text(" span.".into()),
            ],
        },
    );
    let gap = screen_gap(&plan, &site, GapPosition::Between).unwrap();
    plan.screen.as_mut().unwrap().gaps.insert(1, gap);
    let (_, reader) = super::super::markdown::render_roles(&plan).unwrap();
    let known = ["src:nd"];
    assert_eq!(
        super::super::markdown::check_reader(&plan, &reader, &known),
        Ok(())
    );
    for extra in [
        "src:nd",
        "# src:nd",
        "&#115;rc:nd",
        "<a id=\"src:nd\">",
        "<a href=\"#src:nd\">",
    ] {
        let changed = format!("{reader}{extra}");
        let start = changed.len() - extra.len();
        let bytes = if extra.starts_with("&#") {
            start..changed.len()
        } else {
            let key_start = changed.rfind("src:nd").unwrap();
            key_start..key_start + "src:nd".len()
        };
        let expected = super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/paper-pilot/en.md".into(),
                bytes: bytes.clone(),
                origins: plan.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::ReaderLabelLiteral {
                value: "src:nd".into(),
                bytes,
            },
        );
        let actual = super::super::markdown::check_reader(&plan, &changed, &known).unwrap_err();
        assert_eq!(actual, expected);
    }
    let (annotated, _) = super::super::markdown::render_roles(&plan).unwrap();
    for replacement in ["<!-- label other -->", ""] {
        let changed = annotated.replacen("<!-- label node -->", replacement, 1);
        assert_ne!(changed, annotated);
        let error = check_emission(&plan, &changed, DocumentTarget::Markdown).unwrap_err();
        let DocumentError::Assembly(errors) = error else {
            panic!("expected recovery refusal");
        };
        assert_eq!(errors.diagnostics().len(), 1);
        let diagnostic = &errors.diagnostics()[0];
        assert_eq!(diagnostic.rule, RuleId::M055);
        assert_eq!(diagnostic.stage, AssemblyStage::Emission);
        assert!(matches!(
            diagnostic.fault,
            AssemblyFault::EmissionMismatch { .. }
        ));
    }
}

fn quoted_excerpt_plan() -> DocumentPlan {
    let mut plan = excerpt_plan();
    plan.document = "explainer-pilot".into();
    plan.blocks[0].unit = "sec:pilot:explainer-excerpt".into();
    for (block, refrain) in plan
        .blocks
        .iter_mut()
        .skip(1)
        .zip(plan.screen.as_mut().unwrap().refrains.iter_mut())
    {
        block.quotation = true;
        let owner_document = "paper-pilot".to_owned();
        let language = "en".to_owned();
        let fragment = refrain.fragment.clone();
        refrain.quotation = Some(ScreenQuotation {
            owner_document: owner_document.clone(),
            language: language.clone(),
            reader_path: format!("generated/documents/{owner_document}/{language}.md"),
            href: format!("../{owner_document}/{language}.md#{fragment}"),
            fragment,
            owner_site: refrain.site.clone(),
        });
    }
    plan
}

#[test]
fn excerpt_fragments_are_invertible_and_screen_refusals_are_located() {
    let plan = excerpt_plan();
    let site = super::super::input::site("units/skeletons/paper-pilot.toml");
    for (handle, fragment) in [
        ("sec:which-way", "sec-cwhich--way"),
        ("B:belief", "-ub-cbelief"),
        ("b:belief", "b-cbelief"),
        ("gate:G1", "gate-c-ug1"),
        ("sec:-c-u", "sec-c--c--u"),
    ] {
        assert_eq!(public_fragment(&plan, &site, handle), Ok(fragment.into()));
        assert_eq!(inverse_fragment(fragment), Some(handle.into()));
    }
    for fragment in ["-", "-u", "-u1", "-x", "SEC-cname"] {
        assert_eq!(inverse_fragment(fragment), None);
    }
    let fault = public_fragment(&plan, &site, "bad_name").unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("screen refusal");
    };
    assert_eq!(errors.diagnostics().len(), 1);
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(diagnostic.rule, RuleId::M055);
    assert_eq!(diagnostic.stage, AssemblyStage::Emission);
    assert_eq!(diagnostic.document.as_deref(), Some("paper-pilot"));
    assert_eq!(diagnostic.language.as_deref(), Some("en"));
    assert_eq!(diagnostic.target, Some(DocumentTarget::Markdown));
    assert_eq!(diagnostic.site, AssemblySite::Source(site.clone()));
    assert_eq!(
        diagnostic.fault,
        AssemblyFault::UnsupportedPublicHandle {
            handle: "bad_name".into(),
            character: '_',
            offset: 3,
        }
    );

    let mut incomplete = excerpt_plan();
    incomplete.blocks.truncate(1);
    let fault = check_excerpt_shape(&incomplete, &site).unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("screen refusal");
    };
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(diagnostic.site, AssemblySite::Source(site));
    assert_eq!(
        diagnostic.fault,
        AssemblyFault::ExcerptShape {
            document: "paper-pilot".into(),
            positions: 1,
        }
    );

    let mut duplicate = excerpt_plan();
    let first = duplicate.screen.as_ref().unwrap().refrains[0]
        .fragment
        .clone();
    duplicate.screen.as_mut().unwrap().refrains[1].fragment = first.clone();
    let fault = check_public_anchors(&duplicate).unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("duplicate anchor refusal");
    };
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(diagnostic.rule, RuleId::M055);
    assert_eq!(
        diagnostic.site,
        AssemblySite::Source(duplicate.screen.as_ref().unwrap().refrains[1].site.clone())
    );
    assert_eq!(
        diagnostic.fault,
        AssemblyFault::DuplicatePublicAnchor { fragment: first }
    );
}

#[test]
#[allow(clippy::too_many_lines)] // One checked corpus supplies both the selected and fragment-only controls.
fn screen_planning_derives_gaps_and_requires_language_templates() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let projection = fs::read(root.join("generated/manifest.json")).unwrap();
    let loaded = ftoo_manifest::load_projection(&projection).unwrap();
    let book = loaded.addressing().unwrap();
    let declaration = crate::UnitSource {
        file: "units/documents.toml".into(),
        bytes: super::super::input::read(&root, "units/documents.toml").unwrap(),
    };
    let statements = super::super::input::sources(
        &root,
        &super::super::input::discover(&root, "units/statements", false).unwrap(),
    )
    .unwrap();
    let corpus = crate::load_unit_sources(declaration, statements.clone()).unwrap();
    let markdown = crate::load_markdown_files(&root).unwrap();
    let joint = ftoo_manifest::collect_joint_mints(&corpus, &markdown).unwrap();
    let registry_joint = joint
        .clone()
        .with_paper_mints(
            super::super::registry::paper_mint_rows(
                &super::super::input::read(&root, super::super::registry::PAPER_MINTS).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    let book = book
        .with_documentary(
            &registry_joint,
            super::super::registry::load(&super::super::registry::read(&root).unwrap()).unwrap(),
        )
        .unwrap();
    let sources = super::super::input::sources(
        &root,
        &super::super::input::discover(&root, "units/skeletons", false).unwrap(),
    )
    .unwrap();
    let (drafts, _) = super::super::input::assembly_sources(&sources, &[]).unwrap();
    let declaration = crate::UnitSource {
        file: "units/documents.toml".into(),
        bytes: super::super::input::read(&root, "units/documents.toml").unwrap(),
    };
    let scopes = super::super::input::sources(
        &root,
        &super::super::input::discover(&root, "units/scopes", false).unwrap(),
    )
    .unwrap();
    let inclusions =
        super::super::input::composition(&root, &declaration, &scopes, &drafts).unwrap();
    let inputs: BTreeMap<_, _> = inclusions
        .iter()
        .map(|inclusion| {
            (
                inclusion.source.clone(),
                super::super::input::read(&root, &inclusion.source).unwrap(),
            )
        })
        .collect();
    let (metadata, owners) = super::super::metadata(&statements);
    let document_sites = super::super::document_sites(&corpus);
    let (slots, _) = super::super::corpus::load(&root, &corpus).unwrap();
    let skeletons = ftoo_manifest::check_skeletons_with_slots(
        &corpus,
        &drafts,
        &metadata,
        &owners,
        &document_sites,
        &slots,
    )
    .unwrap();
    let selected = BTreeMap::from([(
        "paper-pilot".into(),
        vec![
            ftoo_manifest::DocumentOutput::Fragment,
            ftoo_manifest::DocumentOutput::Markdown,
        ],
    )]);
    let mut english = excerpt_plan();
    english.screen = None;
    plan_screens(
        std::slice::from_mut(&mut english),
        &selected,
        &book,
        &skeletons,
        &document_sites,
        &inclusions,
        &inputs,
        &BTreeMap::new(),
        None,
    )
    .unwrap();
    assert_eq!(
        english
            .screen
            .as_ref()
            .unwrap()
            .gaps
            .iter()
            .map(|gap| gap.position)
            .collect::<Vec<_>>(),
        [
            GapPosition::Before,
            GapPosition::Between,
            GapPosition::After
        ]
    );
    let mut french = excerpt_plan();
    french.screen = None;
    french.language = "fr".into();
    let fault = plan_screens(
        std::slice::from_mut(&mut french),
        &selected,
        &book,
        &skeletons,
        &document_sites,
        &inclusions,
        &inputs,
        &BTreeMap::new(),
        None,
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("screen refusal");
    };
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(
        diagnostic.site,
        AssemblySite::Source(document_sites["paper-pilot"].clone())
    );
    assert_eq!(diagnostic.language.as_deref(), Some("fr"));
    assert_eq!(
        diagnostic.fault,
        AssemblyFault::MissingScreenTemplates {
            language: "fr".into()
        }
    );
    let fragment_only = BTreeMap::from([(
        "paper-pilot".into(),
        vec![ftoo_manifest::DocumentOutput::Fragment],
    )]);
    plan_screens(
        std::slice::from_mut(&mut french),
        &fragment_only,
        &book,
        &skeletons,
        &document_sites,
        &inclusions,
        &inputs,
        &BTreeMap::new(),
        None,
    )
    .unwrap();
    assert!(french.screen.is_none());

    let quoted = || {
        let mut plan = excerpt_plan();
        plan.document = "explainer-pilot".into();
        plan.blocks[0].unit = "sec:pilot:explainer-excerpt".into();
        for block in plan.blocks.iter_mut().skip(1) {
            block.quotation = true;
        }
        plan.screen = None;
        plan
    };
    let selected_missing = BTreeMap::from([
        (
            "paper-pilot".into(),
            vec![ftoo_manifest::DocumentOutput::Fragment],
        ),
        (
            "explainer-pilot".into(),
            vec![
                ftoo_manifest::DocumentOutput::Fragment,
                ftoo_manifest::DocumentOutput::Markdown,
            ],
        ),
    ]);
    let mut missing_plans = [excerpt_plan(), quoted()];
    missing_plans[0].screen = None;
    let fault = plan_screens(
        &mut missing_plans,
        &selected_missing,
        &book,
        &skeletons,
        &document_sites,
        &inclusions,
        &inputs,
        &BTreeMap::new(),
        None,
    )
    .unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("missing owner target refusal");
    };
    let diagnostic = &errors.diagnostics()[0];
    assert_eq!(diagnostic.rule, RuleId::M055);
    assert_eq!(diagnostic.document.as_deref(), Some("explainer-pilot"));
    assert_eq!(diagnostic.language.as_deref(), Some("en"));
    assert_eq!(diagnostic.target, Some(DocumentTarget::Markdown));
    assert_eq!(
        diagnostic.site,
        AssemblySite::Source(skeletons.documents()["explainer-pilot"][1].site().clone())
    );
    assert_eq!(
        diagnostic.fault,
        AssemblyFault::MissingMarkdownOwnerTarget {
            owner: "paper-pilot".into(),
            language: "en".into(),
            unit: "sec:say:direction".into(),
            owner_site: document_sites["paper-pilot"].clone(),
        }
    );

    let selected_both = BTreeMap::from([
        (
            "paper-pilot".into(),
            vec![
                ftoo_manifest::DocumentOutput::Fragment,
                ftoo_manifest::DocumentOutput::Markdown,
            ],
        ),
        (
            "explainer-pilot".into(),
            vec![
                ftoo_manifest::DocumentOutput::Fragment,
                ftoo_manifest::DocumentOutput::Markdown,
            ],
        ),
    ]);
    let mut plans = [excerpt_plan(), quoted()];
    plans[0].screen = None;
    plan_screens(
        &mut plans,
        &selected_both,
        &book,
        &skeletons,
        &document_sites,
        &inclusions,
        &inputs,
        &BTreeMap::new(),
        None,
    )
    .unwrap();
    let screen = plans[1].screen.as_ref().unwrap();
    assert_eq!(screen.refrains.len(), 2);
    assert!(
        screen
            .refrains
            .iter()
            .all(|refrain| refrain.quotation.is_some())
    );
    assert_eq!(
        screen.refrains[0].quotation.as_ref().unwrap().href,
        "../paper-pilot/en.md#sec-cwhich--way"
    );
    assert_eq!(
        screen.refrains[1].quotation.as_ref().unwrap().href,
        "../paper-pilot/en.md#sec-crecord--limit"
    );
}

#[test]
#[allow(clippy::too_many_lines)] // One quotation example pins link recovery against its owned destinations.
fn quoted_excerpt_recovers_links_and_owner_anchors() {
    let quoted = quoted_excerpt_plan();
    let owned = excerpt_plan();
    let known = ["sec:say:direction", "sec:coda:record-limit"];
    let (annotated, reader) = super::super::markdown::emit(&quoted, &known).unwrap();
    assert_eq!(
        check_emission(&quoted, &annotated, DocumentTarget::Markdown),
        Ok(())
    );
    assert_eq!(
        super::super::markdown::erase_annotations(&annotated),
        Ok(reader.clone())
    );
    let leaked_href = reader.replacen("#sec-cwhich--way", "#sec-csay-cdirection", 1);
    let start = leaked_href.find("sec-csay-cdirection").unwrap();
    let range = start..start + "sec-csay-cdirection".len();
    assert_eq!(
        super::super::markdown::check_reader(&quoted, &leaked_href, &known),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/explainer-pilot/en.md".into(),
                bytes: range.clone(),
                origins: quoted.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::ReaderLabelLiteral {
                value: "sec:say:direction".into(),
                bytes: range,
            },
        ))
    );
    let (owner_annotated, _) = super::super::markdown::emit(&owned, &known).unwrap();
    assert_eq!(
        check_emission(&owned, &owner_annotated, DocumentTarget::Markdown),
        Ok(())
    );

    for (old, new) in [
        (
            "../paper-pilot/en.md#sec-cwhich--way",
            "../other-pilot/en.md#sec-cwhich--way",
        ),
        (
            "../paper-pilot/en.md#sec-cwhich--way",
            "../paper-pilot/en.md#sec-cother",
        ),
    ] {
        let changed_source = annotated.replacen(old, new, 1);
        let fault = check_emission(&quoted, &changed_source, DocumentTarget::Markdown).unwrap_err();
        let DocumentError::Assembly(errors) = fault else {
            panic!("quotation recovery refusal");
        };
        let diagnostic = &errors.diagnostics()[0];
        assert_eq!(diagnostic.rule, RuleId::M055);
        let AssemblySite::Generated { path, bytes, .. } = &diagnostic.site else {
            panic!("quotation artifact site");
        };
        assert_eq!(path, "generated/documents/explainer-pilot/en.labels.md");
        let start = changed_source.find("<!-- unit sec:say:direction").unwrap();
        let end = start + changed_source[start..].find("\n\n").unwrap();
        assert_eq!(*bytes, start..end);
        let AssemblyFault::EmissionMismatch {
            missing,
            unexpected,
            changed,
        } = &diagnostic.fault
        else {
            panic!("quotation record refusal");
        };
        assert_eq!(changed.as_slice(), []);
        assert_eq!(missing.len(), 1);
        assert_eq!(unexpected.len(), 1);
        assert!(
            matches!(&missing[0].kind, EmissionKind::QuotationLink { owner_document, fragment, .. } if owner_document == "paper-pilot" && fragment == "sec-cwhich--way")
        );
        assert_eq!(missing[0].value, old);
        assert!(
            matches!(&unexpected[0].kind, EmissionKind::QuotationLink { owner_document, fragment, .. } if owner_document == "other-pilot" && fragment == "sec-cwhich--way" || owner_document == "paper-pilot" && fragment == "sec-cother")
        );
        assert_eq!(unexpected[0].value, new);
    }
    for (old, new, fault_kind) in [
        (
            "../paper-pilot/en.md#sec-cwhich--way",
            "../paper-pilot/en.labels.md#sec-cwhich--way",
            "invalid",
        ),
        (
            "../paper-pilot/en.md#sec-cwhich--way",
            "../paper-pilot/en.pdf#sec-cwhich--way",
            "invalid",
        ),
        (
            "../paper-pilot/en.md#sec-cwhich--way",
            "../other-pilot/en.md#sec-cwhich--way",
            "destination",
        ),
        (
            "../paper-pilot/en.md#sec-cwhich--way",
            "../paper-pilot/en.md#sec-cother",
            "handle",
        ),
    ] {
        let changed_reader = reader.replacen(old, new, 1);
        let fault =
            super::super::markdown::check_reader(&quoted, &changed_reader, &known).unwrap_err();
        let DocumentError::Assembly(errors) = fault else {
            panic!("reader link refusal");
        };
        let diagnostic = &errors.diagnostics()[0];
        let AssemblySite::Generated { path, bytes, .. } = &diagnostic.site else {
            panic!("reader artifact site");
        };
        assert_eq!(path, "generated/documents/explainer-pilot/en.md");
        let expected_range = if fault_kind == "handle" {
            let start = changed_reader.find(new).unwrap() + new.len() + 2;
            start..start + "sec:which&#45;way".len()
        } else {
            changed_reader.find(new).unwrap()..changed_reader.find(new).unwrap() + new.len()
        };
        assert_eq!(*bytes, expected_range);
        assert!(match (&diagnostic.fault, fault_kind) {
            (AssemblyFault::InvalidQuotationHref { href }, "invalid") => href == new,
            (AssemblyFault::QuotationDestinationMismatch { href, expected }, "destination") =>
                href == new && expected == old,
            (AssemblyFault::QuotationHandleMismatch { fragment, .. }, "handle") =>
                fragment == "sec-cother",
            _ => false,
        });
    }

    let anchor = "<a id=\"sec-cwhich--way\"></a>";
    let absent = owner_annotated.replacen(anchor, "", 1);
    let duplicate = owner_annotated.replacen(anchor, &format!("{anchor}{anchor}"), 1);
    for (source, missing_anchor) in [(&absent, true), (&duplicate, false)] {
        let fault = check_emission(&owned, source, DocumentTarget::Markdown).unwrap_err();
        let DocumentError::Assembly(errors) = fault else {
            panic!("owner anchor refusal");
        };
        let diagnostic = &errors.diagnostics()[0];
        let AssemblySite::Generated { path, .. } = &diagnostic.site else {
            panic!("owner artifact site");
        };
        assert_eq!(path, "generated/documents/paper-pilot/en.labels.md");
        let AssemblyFault::EmissionMismatch {
            missing,
            unexpected,
            changed,
        } = &diagnostic.fault
        else {
            panic!("anchor inventory refusal");
        };
        assert_eq!(changed.as_slice(), []);
        let records = if missing_anchor { missing } else { unexpected };
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0].kind,
            EmissionKind::PublicAnchor {
                fragment: "sec-cwhich--way".into()
            }
        );
        assert_eq!(records[0].value, "sec-cwhich--way");
    }
}

#[test]
fn mixed_quotation_and_owned_anchor_use_the_owned_handle() {
    let mut plan = quoted_excerpt_plan();
    plan.blocks[2].quotation = false;
    plan.screen.as_mut().unwrap().refrains[1].quotation = None;
    let known = ["sec:say:direction", "sec:coda:record-limit"];
    let (_, reader) = super::super::markdown::emit(&plan, &known).unwrap();
    assert_eq!(
        super::super::markdown::check_reader(&plan, &reader, &known),
        Ok(())
    );
    let wrong = reader.replacen("id=\"sec-crecord--limit\"", "id=\"sec-cwhich--way\"", 1);
    let start = wrong.find("id=\"sec-cwhich--way\"").unwrap() + "id=\"".len();
    let range = start..start + "sec-cwhich--way".len();
    assert_eq!(
        super::super::markdown::check_reader(&plan, &wrong, &known),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/explainer-pilot/en.md".into(),
                bytes: range,
                origins: plan.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::PublicAnchorMismatch {
                fragment: "sec-cwhich--way".into(),
                handle: "sec:which-way".into(),
                expected: "sec:record-limit".into(),
            },
        ))
    );
}

#[test]
#[allow(clippy::too_many_lines)] // One screen example pins roles, omissions and their recovery faults.
fn excerpt_roles_recover_gaps_and_refuse_an_encoded_label_anchor() {
    let plan = excerpt_plan();
    let known = ["sec:say:direction", "sec:coda:record-limit"];
    let mut typography = excerpt_plan();
    typography.blocks[2].runs = vec![Inline::Text("The hand’s turn.".into())];
    let (typographic, _) = super::super::markdown::emit(&typography, &known).unwrap();
    for spelling in ["'", "&#39;"] {
        let altered = typographic.replacen("hand’s", &format!("hand{spelling}"), 1);
        let fault = check_emission(&typography, &altered, DocumentTarget::Markdown).unwrap_err();
        let DocumentError::Assembly(errors) = fault else {
            panic!("screen recovery refusal");
        };
        let diagnostic = &errors.diagnostics()[0];
        let AssemblySite::Generated { path, bytes, .. } = &diagnostic.site else {
            panic!("annotated screen site");
        };
        assert_eq!(path, "generated/documents/paper-pilot/en.labels.md");
        let start = altered.find("<!-- unit sec:coda:record-limit").unwrap();
        let end = start + altered[start..].find("\n\n").unwrap();
        assert_eq!(*bytes, start..end);
        let AssemblyFault::EmissionMismatch {
            missing,
            unexpected,
            changed,
        } = &diagnostic.fault
        else {
            panic!("screen text mismatch");
        };
        assert_eq!(missing.as_slice(), []);
        assert_eq!(unexpected.as_slice(), []);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].expected.kind, EmissionKind::Paragraph);
        assert_eq!(changed[0].expected.value, "The hand’s turn.");
        assert_eq!(changed[0].actual.value, "The hand' turn.");
    }
    let (annotated, reader) = super::super::markdown::emit(&plan, &known).unwrap();
    assert_eq!(
        super::super::markdown::erase_annotations(&annotated),
        Ok(reader.clone())
    );
    assert_eq!(
        check_emission(&plan, &annotated, DocumentTarget::Markdown),
        Ok(())
    );
    let envelope_fault = |source: &str| {
        super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/paper-pilot/en.labels.md".into(),
                bytes: source.len()..source.len(),
                origins: plan.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::EmissionMismatch {
                missing: plan.records(DocumentTarget::Markdown),
                unexpected: vec![],
                changed: vec![],
            },
        )
    };
    let wrong_header = annotated
        .replacen(
            "<!-- generated document paper-pilot language en -->\n",
            "",
            1,
        )
        .replacen("Audit scope: bounded.", "Audit scope: unbounded.", 1);
    assert_eq!(
        check_emission(&plan, &wrong_header, DocumentTarget::Markdown),
        Err(envelope_fault(&wrong_header))
    );
    for wrong_ending in [
        annotated.strip_suffix('\n').unwrap().to_owned(),
        format!("{annotated}\n"),
    ] {
        assert_eq!(
            check_emission(&plan, &wrong_ending, DocumentTarget::Markdown),
            Err(envelope_fault(&wrong_ending))
        );
    }
    let mut leaked = excerpt_plan();
    let site = leaked.screen.as_ref().unwrap().refrains[0].site.clone();
    let fragment = public_fragment(&leaked, &site, "sec:say:direction").unwrap();
    leaked.screen.as_mut().unwrap().refrains[0].fragment = fragment.clone();
    let (_, leaked_reader) = super::super::markdown::render_roles(&leaked).unwrap();
    let start = leaked_reader.find(&fragment).unwrap();
    let end = start + fragment.len();
    assert_eq!(
        super::super::markdown::emit(&leaked, &known),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/paper-pilot/en.md".into(),
                bytes: start..end,
                origins: leaked.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::ReaderLabelLiteral {
                value: "sec:say:direction".into(),
                bytes: start..end,
            }
        ))
    );

    let mut mismatched = excerpt_plan();
    mismatched.screen.as_mut().unwrap().refrains[0].fragment = "sec-cother".into();
    let (_, mismatch_reader) = super::super::markdown::render_roles(&mismatched).unwrap();
    let start = mismatch_reader.find("sec-cother").unwrap();
    let end = start + "sec-cother".len();
    assert_eq!(
        super::super::markdown::emit(&mismatched, &known),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/paper-pilot/en.md".into(),
                bytes: start..end,
                origins: mismatched.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::PublicAnchorMismatch {
                fragment: "sec-cother".into(),
                handle: "sec:other".into(),
                expected: "sec:which-way".into(),
            },
        ))
    );
    let noncanonical = reader.replacen("sec-cwhich--way", "sec-cWhich--way", 1);
    let start = noncanonical.find("sec-cWhich--way").unwrap();
    let end = start + "sec-cWhich--way".len();
    assert_eq!(
        super::super::markdown::check_reader(&plan, &noncanonical, &known),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/paper-pilot/en.md".into(),
                bytes: start..end,
                origins: plan.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::InvalidPublicAnchor {
                fragment: "sec-cWhich--way".into()
            },
        ))
    );
    let unterminated = reader.replacen("id=\"sec-cwhich--way\"", "id=\"sec-cwhich--way", 1);
    let start = unterminated.find("id=\"sec-cwhich--way").unwrap() + "id=\"".len();
    let end = start + "sec-cwhich--way".len();
    assert_eq!(
        super::super::markdown::check_reader(&plan, &unterminated, &known),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/paper-pilot/en.md".into(),
                bytes: start..end,
                origins: plan.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::UnterminatedPublicAnchor {
                fragment: "sec-cwhich--way".into()
            },
        ))
    );

    let missing_gap = annotated.replacen(
        "Not yet converted: intervening material is omitted from this excerpt.\n\n",
        "",
        1,
    );
    let fault = check_emission(&plan, &missing_gap, DocumentTarget::Markdown).unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("gap refusal");
    };
    let diagnostic = &errors.diagnostics()[0];
    let AssemblySite::Generated { path, bytes, .. } = &diagnostic.site else {
        panic!("generated gap site");
    };
    assert_eq!(path, "generated/documents/paper-pilot/en.labels.md");
    assert!(bytes.start <= missing_gap.find("<!-- unit sec:coda:record-limit").unwrap());
    let AssemblyFault::EmissionMismatch {
        missing,
        unexpected,
        changed,
    } = &diagnostic.fault
    else {
        panic!("gap inventory refusal");
    };
    let expected_gap = plan
        .records(DocumentTarget::Markdown)
        .into_iter()
        .find(|record| {
            record.kind
                == EmissionKind::Gap {
                    index: 1,
                    position: GapPosition::Between,
                }
        })
        .unwrap();
    assert_eq!(missing, &[expected_gap]);
    assert_eq!(unexpected.as_slice(), []);
    assert_eq!(changed.as_slice(), []);

    let changed_coverage =
        annotated.replacen("Audit scope: bounded.", "Audit scope: unbounded.", 1);
    let fault = check_emission(&plan, &changed_coverage, DocumentTarget::Markdown).unwrap_err();
    let DocumentError::Assembly(errors) = fault else {
        panic!("coverage refusal");
    };
    assert_eq!(errors.diagnostics()[0].rule, RuleId::M055);
    let AssemblyFault::EmissionMismatch {
        missing,
        unexpected,
        changed,
    } = &errors.diagnostics()[0].fault
    else {
        panic!("coverage mismatch");
    };
    assert_eq!(missing.as_slice(), []);
    assert_eq!(unexpected.as_slice(), []);
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].expected.kind, EmissionKind::CoverageSlice);
    assert_eq!(changed[0].expected.value, "Audit scope: bounded.");
    assert_eq!(changed[0].actual.value, "Audit scope: unbounded.");
    let AssemblySite::Generated { path, bytes, .. } = &errors.diagnostics()[0].site else {
        panic!("generated coverage site");
    };
    assert_eq!(path, "generated/documents/paper-pilot/en.labels.md");
    assert!(bytes.contains(&changed_coverage.find("Audit scope: unbounded.").unwrap()));
}

#[test]
fn markdown_roles_erase_annotations_and_refuse_decoded_reader_labels() {
    let result_link = "<a href=\"../paper-pilot/en.md#result-maint-ident\">Prop. 7.6</a><!-- zcref maint:ident -->";
    assert_eq!(
        super::super::markdown::erase_annotations(result_link),
        Ok("<a href=\"../paper-pilot/en.md#result-maint-ident\">Prop. 7.6</a>".into())
    );
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let base = plan(&book);
    let known = ["def:langevin:coefficient-one"];
    let (annotated, reader) = super::super::markdown::emit(&base, &known).unwrap();
    assert_eq!(
        super::super::markdown::erase_annotations(&annotated),
        Ok(reader.clone())
    );
    assert!(reader.starts_with("Coverage.<br>\n"));
    assert!(!reader.contains("<!--"));
    let mut invalid = plan(&book);
    invalid.coverage.declaration = "Coverage. <!-- unknown -->".into();
    let annotated = super::super::markdown::render(&invalid);
    let at = annotated.find("<!-- unknown -->").unwrap();
    assert_eq!(
        super::super::markdown::emit(&invalid, &known),
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/fixture/en.labels.md".into(),
                bytes: at..at + 1,
                origins: invalid.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::MarkdownRoleMismatch { offset: at }
        ))
    );

    let assert_leak = |leaked: &DocumentPlan, spelling: &str, value: &str| {
        let (_, reader) = super::super::markdown::render_roles(leaked).unwrap();
        let start = reader.find(spelling).unwrap();
        let end = start + spelling.len();
        assert_eq!(
            super::super::markdown::emit(leaked, &known),
            Err(super::super::failure(
                RuleId::M055,
                AssemblyStage::Emission,
                AssemblySite::Generated {
                    path: "generated/documents/fixture/en.md".into(),
                    bytes: start..end,
                    origins: leaked.origins(DocumentTarget::Markdown),
                },
                AssemblyFault::ReaderLabelLiteral {
                    value: value.into(),
                    bytes: start..end,
                }
            ))
        );
    };
    let mut leaked = plan(&book);
    leaked.blocks[0].runs = vec![Inline::Text("Body sec:fixture:leak-name.".into())];
    assert_leak(
        &leaked,
        "sec:fixture:leak&#45;name",
        "sec:fixture:leak-name",
    );

    let mut colon = plan(&book);
    colon.coverage.declaration = "Coverage. def:langevin:coefficient-one:".into();
    assert_leak(
        &colon,
        "def:langevin:coefficient-one",
        "def:langevin:coefficient-one",
    );

    let mut underscore = plan(&book);
    underscore.blocks[0].runs = vec![Inline::Text("Body _def:langevin:coefficient-one_.".into())];
    assert_leak(
        &underscore,
        "def:langevin:coefficient&#45;one",
        "def:langevin:coefficient-one",
    );
}

#[test]
fn support_required_markdown_emission_refuses_a_known_label_beside_a_colon()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::NativeSupport;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let support = NativeSupport::from_environment(&root).map_err(|error| format!("{error:?}"))?;
    let graph = ftoo_manifest::seed()?;
    let book = ftoo_manifest::addressing(&graph)?;
    let catalogue = ftoo_manifest::notation(&book)?;
    let inputs = inherited_inputs(&root);
    let mut leaked = plan(&book);
    leaked.coverage.declaration = "Coverage. def:langevin:coefficient-one:".into();
    let selected = BTreeMap::from([(
        "fixture".into(),
        vec![ftoo_manifest::DocumentOutput::Markdown],
    )]);
    let known = ["def:langevin:coefficient-one"];
    let (_, reader) = super::super::markdown::render_roles(&leaked)?;
    let start = reader.find(known[0]).unwrap();
    let end = start + known[0].len();
    let actual = crate::notation::with_preparation(None, &catalogue, |notation| {
        super::super::render_artifacts(
            &root,
            &support,
            &book,
            &selected,
            std::slice::from_ref(&leaked),
            notation,
            &inputs,
            &known,
        )
    });
    assert_eq!(
        actual,
        Err(super::super::failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Generated {
                path: "generated/documents/fixture/en.md".into(),
                bytes: start..end,
                origins: leaked.origins(DocumentTarget::Markdown),
            },
            AssemblyFault::ReaderLabelLiteral {
                value: known[0].into(),
                bytes: start..end,
            }
        ))
    );
    Ok(())
}

fn identity(target: DocumentTarget, index: usize, object: NodeId, handle: &str) -> EmissionRecord {
    EmissionRecord {
        kind: EmissionKind::ReaderIdentity {
            position: Some(ReaderIdentityPosition::Coverage { index, object }),
            object: Some(object),
            handle: handle.into(),
            token: format!("g-slice-{index}"),
        },
        unit: String::new(),
        language: "en".into(),
        target,
        occurrence: None,
        value: object.semantic_name().into(),
        site: coverage_site(Some(index)),
    }
}
#[test]
#[allow(clippy::too_many_lines)] // Keep complete byte and mutation oracles together.
fn reader_coverage_seed_empty_bytes_and_complete_mutation_faults() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let plan = plan(&book);
    let path = std::env::temp_dir().join(format!("reader-coverage-{}.txt", std::process::id()));
    for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
        let source = render(&plan, target);
        let slice = if target == DocumentTarget::Latex {
            "Declared slice: \\FtdocTag{v:1}{g-slice-0}% label claim:langevin:coefficient-one-value\n, \\FtdocTag{v:3}{g-slice-1}% label claim:langevin:coefficient-three-value\n."
        } else {
            "Declared slice: v:1<!-- label claim:langevin:coefficient-one-value -->, v:3<!-- label claim:langevin:coefficient-three-value -->."
        };
        let complete = if target == DocumentTarget::Latex {
            format!(
                "{}Coverage.\n\n{slice}\n\n% unit sec:fixture:reader document fixture language en\nBody.\n\n\\end{{document}}\n",
                coverage_prefix(&plan, target)
            )
        } else {
            format!(
                "<!-- generated document fixture language en -->\nCoverage.<br>\n{slice}\n\n<!-- unit sec:fixture:reader document fixture language en -->\nBody.\n"
            )
        };
        assert_eq!(source, complete);
        assert_eq!(check_emission(&plan, &source, target), Ok(()));
        let expected = identity(target, 0, NodeId::LangevinCoefficientOneValue, "v:1");
        // A changed bound-label comment is not repaired from the handle.
        let mut actual = expected.clone();
        actual.value = "claim:langevin:coefficient-three-value".into();
        if let EmissionKind::ReaderIdentity { object, .. } = &mut actual.kind {
            *object = Some(NodeId::LangevinCoefficientThreeValue);
        }
        let mut cases = vec![(
            source.replacen(
                "claim:langevin:coefficient-one-value",
                "claim:langevin:coefficient-three-value",
                1,
            ),
            actual,
        )];
        if target == DocumentTarget::Latex {
            let mut actual = expected.clone();
            if let EmissionKind::ReaderIdentity { token, .. } = &mut actual.kind {
                *token = "g-slice-9".into();
            }
            cases.push((source.replacen("g-slice-0", "g-slice-9", 1), actual));
        }
        for (mutated, actual) in cases {
            std::fs::write(&path, &mutated).unwrap();
            let reread = std::fs::read_to_string(&path).unwrap();
            let start = coverage_prefix(&plan, target).len();
            let end = reread.find("\n\n").unwrap();
            let end = if target == DocumentTarget::Latex {
                reread[end + 2..].find("\n\n").unwrap() + end + 2
            } else {
                end
            };
            let fault = emission_failure(
                &plan,
                target,
                start..end,
                AssemblyFault::EmissionMismatch {
                    missing: vec![expected.clone()],
                    unexpected: vec![actual],
                    changed: vec![],
                },
            );
            let actual = check_emission(&plan, &reread, target).unwrap_err();
            assert_eq!(actual, fault);
            assert_eq!(actual.to_string(), fault.to_string());
            std::fs::write(&path, &source).unwrap();
            let restored = std::fs::read_to_string(&path).unwrap();
            assert_eq!(restored, source);
            assert_eq!(check_emission(&plan, &restored, target), Ok(()));
        }
    }
    std::fs::remove_file(path).unwrap();
    let mut draft = ftoo_manifest::seed_draft();
    draft.coverage.slice.clear();
    let graph = ftoo_manifest::validate(draft).unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let plan = self::plan(&book);
    assert_eq!(
        render(&plan, DocumentTarget::Markdown),
        "<!-- generated document fixture language en -->\nCoverage.<br>\nDeclared slice: &#40;empty&#41;.\n\n<!-- unit sec:fixture:reader document fixture language en -->\nBody.\n"
    );
    assert_eq!(
        render(&plan, DocumentTarget::Latex),
        format!(
            "{}\\FtdocContext{{fixture}}{{en}}\n\\begin{{document}}\nCoverage.\n\nDeclared slice: (empty).\n\n% unit sec:fixture:reader document fixture language en\nBody.\n\n\\end{{document}}\n",
            super::super::latex::PREAMBLE
        )
    );
    for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
        assert_eq!(
            check_emission(&plan, &render(&plan, target), target),
            Ok(())
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)] // Complete ordered mutation and restoration evidence stays together.
fn reader_coverage_order_multiplicity_and_handle_faults_are_complete() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let plan = plan(&book);
    let path = std::env::temp_dir().join(format!("reader-order-{}.txt", std::process::id()));
    for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
        let source = render(&plan, target);
        let first = identity(target, 0, NodeId::LangevinCoefficientOneValue, "v:1");
        let second = identity(target, 1, NodeId::LangevinCoefficientThreeValue, "v:3");
        let first_bytes = if target == DocumentTarget::Latex {
            "\\FtdocTag{v:1}{g-slice-0}% label claim:langevin:coefficient-one-value\n"
        } else {
            "v:1<!-- label claim:langevin:coefficient-one-value -->"
        };
        let second_bytes = if target == DocumentTarget::Latex {
            "\\FtdocTag{v:3}{g-slice-1}% label claim:langevin:coefficient-three-value\n"
        } else {
            "v:3<!-- label claim:langevin:coefficient-three-value -->"
        };
        let expected_slice = EmissionRecord {
            kind: EmissionKind::CoverageSlice,
            unit: String::new(),
            language: "en".into(),
            target,
            occurrence: None,
            value: "Declared slice: @tag{v:1}, @tag{v:3}.".into(),
            site: coverage_site(None),
        };
        for case in 0..4 {
            let mut one = first.clone();
            let mut two = second.clone();
            let (new_slice, fragment, missing, unexpected) = match case {
                0 => {
                    if let EmissionKind::ReaderIdentity { handle, .. } = &mut one.kind {
                        *handle = "v:3".into();
                    }
                    (
                        "Declared slice: @tag{v:3}, @tag{v:3}.",
                        format!("{}, {second_bytes}", first_bytes.replacen("v:1", "v:3", 1)),
                        vec![first.clone()],
                        vec![one],
                    )
                }
                1 => {
                    if let EmissionKind::ReaderIdentity {
                        position, token, ..
                    } = &mut two.kind
                    {
                        *position = Some(ReaderIdentityPosition::Coverage {
                            index: 0,
                            object: NodeId::LangevinCoefficientOneValue,
                        });
                        if target == DocumentTarget::Markdown {
                            *token = "g-slice-0".into();
                        }
                    }
                    two.site = coverage_site(Some(0));
                    (
                        "Declared slice: @tag{v:3}.",
                        second_bytes.into(),
                        vec![first.clone(), second.clone()],
                        vec![two],
                    )
                }
                2 => {
                    if let EmissionKind::ReaderIdentity {
                        position, token, ..
                    } = &mut one.kind
                    {
                        *position = Some(ReaderIdentityPosition::Coverage {
                            index: 1,
                            object: NodeId::LangevinCoefficientThreeValue,
                        });
                        if target == DocumentTarget::Markdown {
                            *token = "g-slice-1".into();
                        }
                    }
                    one.site = coverage_site(Some(1));
                    if let EmissionKind::ReaderIdentity {
                        position, token, ..
                    } = &mut two.kind
                    {
                        *position = None;
                        if target == DocumentTarget::Markdown {
                            *token = "g-slice-2".into();
                        }
                    }
                    two.site = coverage_site(Some(2));
                    (
                        "Declared slice: @tag{v:1}, @tag{v:1}, @tag{v:3}.",
                        format!("{first_bytes}, {first_bytes}, {second_bytes}"),
                        vec![second.clone()],
                        vec![one, two],
                    )
                }
                _ => {
                    if let EmissionKind::ReaderIdentity {
                        position, token, ..
                    } = &mut one.kind
                    {
                        *position = Some(ReaderIdentityPosition::Coverage {
                            index: 1,
                            object: NodeId::LangevinCoefficientThreeValue,
                        });
                        if target == DocumentTarget::Markdown {
                            *token = "g-slice-1".into();
                        }
                    }
                    one.site = coverage_site(Some(1));
                    if let EmissionKind::ReaderIdentity {
                        position, token, ..
                    } = &mut two.kind
                    {
                        *position = Some(ReaderIdentityPosition::Coverage {
                            index: 0,
                            object: NodeId::LangevinCoefficientOneValue,
                        });
                        if target == DocumentTarget::Markdown {
                            *token = "g-slice-0".into();
                        }
                    }
                    two.site = coverage_site(Some(0));
                    (
                        "Declared slice: @tag{v:3}, @tag{v:1}.",
                        format!("{second_bytes}, {first_bytes}"),
                        vec![first.clone(), second.clone()],
                        vec![two, one],
                    )
                }
            };
            let mutated = source.replace(&format!("{first_bytes}, {second_bytes}"), &fragment);
            std::fs::write(&path, &mutated).unwrap();
            let reread = std::fs::read_to_string(&path).unwrap();
            let start = coverage_prefix(&plan, target).len();
            let end = reread.find("\n\n").unwrap();
            let end = if target == DocumentTarget::Latex {
                reread[end + 2..].find("\n\n").unwrap() + end + 2
            } else {
                end
            };
            let mut actual_slice = expected_slice.clone();
            actual_slice.value = new_slice.into();
            let expected = emission_failure(
                &plan,
                target,
                start..end,
                AssemblyFault::EmissionMismatch {
                    missing,
                    unexpected,
                    changed: vec![super::super::diagnostics::EmissionChange {
                        expected: expected_slice.clone(),
                        actual: actual_slice,
                    }],
                },
            );
            let actual = check_emission(&plan, &reread, target).unwrap_err();
            assert_eq!(actual, expected, "case {case}");
            assert_eq!(actual.to_string(), expected.to_string());
            std::fs::write(&path, &source).unwrap();
            assert_eq!(
                check_emission(&plan, &std::fs::read_to_string(&path).unwrap(), target),
                Ok(())
            );
        }
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn reader_fault_mapping_retains_context_candidates_and_projection_origin() {
    for reason in [
        ftoo_manifest::ReaderIdentityReason::MissingTag,
        ftoo_manifest::ReaderIdentityReason::NoLiveTag,
        ftoo_manifest::ReaderIdentityReason::AmbiguousLiveTags,
    ] {
        let candidates = if reason == ftoo_manifest::ReaderIdentityReason::MissingTag {
            vec![]
        } else {
            vec![ftoo_manifest::ReaderTagCandidate {
                handle: "v:1".into(),
                outcome: Err(ftoo_manifest::TagResolutionFault::OutOfSliceTag {
                    input: "v:1".into(),
                    tag: ftoo_manifest::TagId::LangevinCoefficientOneValue,
                    target: NodeId::LangevinCoefficientOneValue,
                    cause: ftoo_manifest::OutOfSliceCause::ClaimNotSelected,
                }),
            }]
        };
        let origins = vec![SourceOrigin {
            unit: None,
            language: Some("en".into()),
            target: None,
            site: coverage_site(Some(0)),
        }];
        let position = ReaderIdentityPosition::Coverage {
            index: 0,
            object: NodeId::LangevinCoefficientOneValue,
        };
        let expected = DocumentError::Assembly(
            AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
                rule: RuleId::M055,
                stage: AssemblyStage::Emission,
                document: Some("fixture".into()),
                unit: None,
                language: Some("en".into()),
                target: None,
                site: AssemblySite::ReaderIdentity {
                    position: position.clone(),
                    origins: origins.clone(),
                },
                fault: AssemblyFault::ReaderIdentity {
                    target: ftoo_manifest::AddressTarget::Theory(
                        NodeId::LangevinCoefficientOneValue,
                    ),
                    reason,
                    candidates: candidates.clone(),
                },
            }])
            .unwrap(),
        );
        let actual = reader_failure(
            ftoo_manifest::ReaderIdentityFault {
                target: ftoo_manifest::AddressTarget::Theory(NodeId::LangevinCoefficientOneValue),
                reason,
                candidates,
            },
            "fixture",
            "en",
            None,
            None,
            position,
            origins,
        );
        assert_eq!(actual, expected);
        assert_eq!(actual.to_string(), expected.to_string());
    }
}

#[test]
#[allow(clippy::too_many_lines)] // One bracket carries coverage and both pending-object controls.
fn support_required_reader_coverage_runtime_has_empty_unit_and_exact_origin()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::{NativeSupport, native, native_support, runtime};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let support = NativeSupport::from_environment(&root).map_err(|error| format!("{error:?}"))?;
    super::super::tests::inherited_native_fixture(&support, &root);
    let lock = native_support::lock(&root).map_err(|error| format!("{error:?}"))?;
    let graph = ftoo_manifest::seed()?;
    let book = ftoo_manifest::addressing(&graph)?;
    let plan = plan(&book);
    let addressing = runtime::render(&book, std::slice::from_ref(&plan))?;
    let source = render(&plan, DocumentTarget::Latex);
    let mutated = source.replacen("{v:1}{g-slice-0}", "{c:01}{g-slice-0}", 1);
    let file = std::env::temp_dir().join(format!("reader-native-{}.tex", std::process::id()));
    *support.evidence.borrow_mut() = Some(vec![]);
    let results = support.scope(&lock, || -> Result<_, DocumentError> {
        let good = native::consume_plan(&support, &lock, &source, "", &addressing, &plan);
        std::fs::write(&file, &mutated).unwrap();
        let reread = std::fs::read_to_string(&file).unwrap();
        let bad = native::consume_plan(&support, &lock, &reread, "", &addressing, &plan);
        std::fs::write(&file, &source).unwrap();
        let restored = std::fs::read_to_string(&file).unwrap();
        assert_eq!(restored, source);
        let restored = native::consume_plan(&support, &lock, &restored, "", &addressing, &plan);
        let pending = pending_runtime_control(&support, &lock)?;
        let retained = retained_premise_native_controls(&support, &lock)?;
        Ok(([good, bad, restored], pending, retained))
    })?;
    assert_eq!(support.closing_hash(), Some(Ok(())));
    std::fs::remove_file(file)?;
    let begin = mutated.find(r"\FtdocTag{c:01}{g-slice-0}").unwrap();
    let expected = DocumentError::Assembly(
        AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
            rule: RuleId::M055,
            stage: AssemblyStage::Native,
            document: Some("fixture".into()),
            unit: None,
            language: Some("en".into()),
            target: Some(DocumentTarget::Latex),
            site: AssemblySite::Generated {
                path: "generated/documents/fixture/en.tex".into(),
                bytes: begin..begin + r"\FtdocTag{c:01}{g-slice-0}".len(),
                origins: vec![SourceOrigin {
                    unit: None,
                    language: Some("en".into()),
                    target: Some(DocumentTarget::Latex),
                    site: coverage_site(Some(0)),
                }],
            },
            fault: AssemblyFault::RuntimeTagRejected {
                input: "c:01".into(),
                site_token: "g-slice-0".into(),
                message: "tag \"c:01\": unknown".into(),
            },
        }])
        .unwrap(),
    );
    let (results, (pending_results, pending_expected), retained_results) = results;
    for (actual, expected, display) in retained_results {
        assert_eq!(actual, expected);
        if let Err(error) = actual {
            assert_eq!(error.to_string(), display);
        }
    }
    assert_eq!(
        pending_results,
        [Ok(()), Err(pending_expected.clone()), Ok(())]
    );
    assert_eq!(
        pending_results[1].as_ref().unwrap_err().to_string(),
        pending_expected.to_string()
    );
    assert_eq!(results, [Ok(()), Err(expected.clone()), Ok(())]);
    assert_eq!(
        results[1].as_ref().unwrap_err().to_string(),
        expected.to_string()
    );
    let evidence = support.evidence.borrow_mut().take().unwrap();
    assert_eq!(evidence.len(), 15);
    let pending = &evidence[4];
    assert_eq!(pending.status, Some(1));
    assert_eq!(
        pending.stdout,
        include_str!("../../../tests/fixtures/native/reader-pending.stdout")
            .replace("@SCRATCH@", pending.scratch.to_str().unwrap())
            .as_bytes()
    );
    assert_eq!(
        pending.stderr,
        include_bytes!("../../../tests/fixtures/native/reader-pending.stderr")
    );
    assert_eq!(
        pending.log,
        include_bytes!("../../../tests/fixtures/native/reader-pending.log")
    );
    let evidence = &evidence[1];
    assert_eq!(evidence.status, Some(1));
    let stdout = include_str!("../../../tests/fixtures/native/reader-coverage.stdout")
        .replace("@SCRATCH@", evidence.scratch.to_str().unwrap());
    assert_eq!(evidence.stdout, stdout.as_bytes());
    assert_eq!(
        evidence.stderr,
        include_bytes!("../../../tests/fixtures/native/reader-coverage.stderr")
    );
    assert_eq!(
        evidence.log,
        include_bytes!("../../../tests/fixtures/native/reader-coverage.log")
    );
    Ok(())
}

fn pending_runtime_control(
    support: &super::super::NativeSupport,
    lock: &super::super::native_support::Lock,
) -> Result<([Result<(), DocumentError>; 3], DocumentError), DocumentError> {
    use super::super::{native, runtime};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let mut plan = self::plan(&book);
    let definition_site = super::super::input::site("units/math.toml");
    let use_site = super::super::input::site("units/use.toml");
    plan.blocks[0].runs = vec![Inline::Math {
        definition_site: definition_site.clone(),
        site: use_site.clone(),
        key: "value".into(),
        markdown: "x".into(),
        latex: "x".into(),
        pending: vec![crate::PendingEntry::fixture(
            ftoo_manifest::DefinitionId::CoefficientOne,
            0,
            "x",
            vec![ftoo_manifest::PendingReason::FormulationProposed {
                object: NodeId::LangevinCoefficientOne,
            }],
            vec![],
        )],
    }];
    plan.blocks[0].map_pending(&book, 0, "fixture", "en")?;
    let addressing = runtime::render(&book, std::slice::from_ref(&plan))?;
    let source = render(&plan, DocumentTarget::Latex);
    let bad = source.replace("{c:1}{u0-p0-r0}", "{c:01}{u0-p0-r0}");
    let begin = bad.find(r"\FtdocTag{c:01}{u0-p0-r0}").unwrap();
    let expected = DocumentError::Assembly(
        AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
            rule: RuleId::M055,
            stage: AssemblyStage::Native,
            document: Some("fixture".into()),
            unit: Some("sec:fixture:reader".into()),
            language: Some("en".into()),
            target: Some(DocumentTarget::Latex),
            site: AssemblySite::Generated {
                path: "generated/documents/fixture/en.tex".into(),
                bytes: begin..begin + r"\FtdocTag{c:01}{u0-p0-r0}".len(),
                origins: vec![definition_site, use_site]
                    .into_iter()
                    .map(|site| SourceOrigin {
                        unit: Some("sec:fixture:reader".into()),
                        language: Some("en".into()),
                        target: None,
                        site,
                    })
                    .collect(),
            },
            fault: AssemblyFault::RuntimeTagRejected {
                input: "c:01".into(),
                site_token: "u0-p0-r0".into(),
                message: "tag \"c:01\": unknown".into(),
            },
        }])
        .unwrap(),
    );
    let path = std::env::temp_dir().join(format!("pending-runtime-{}.tex", std::process::id()));
    let good = native::consume_plan(support, lock, &source, "", &addressing, &plan);
    std::fs::write(&path, &bad).unwrap();
    let bad = native::consume_plan(
        support,
        lock,
        &std::fs::read_to_string(&path).unwrap(),
        "",
        &addressing,
        &plan,
    );
    std::fs::write(&path, &source).unwrap();
    let reread = std::fs::read_to_string(&path).unwrap();
    assert_eq!(reread, source);
    let restored = native::consume_plan(support, lock, &reread, "", &addressing, &plan);
    std::fs::remove_file(path).unwrap();
    Ok(([good, bad, restored], expected))
}

#[test]
#[allow(clippy::too_many_lines)] // All reason templates retain complete literal target expectations together.
fn reader_pending_templates_keep_all_blockers_and_actual_targets() {
    use ftoo_manifest::{Awaiting, Blocker, CapabilityId, DefinitionId, PendingReason};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let object = NodeId::LangevinCoefficientOneValue;
    let mut cases = vec![
        (
            PendingReason::BackingUnbound { object },
            "backing object ",
            " is unbound",
        ),
        (
            PendingReason::FormulationProposed { object },
            "retained formulation ",
            "",
        ),
    ];
    for (blocker, after) in [
        (Blocker::AuditRunRequired, " awaits audit-run-required"),
        (
            Blocker::Awaiting(Awaiting::AuditBinding),
            " awaits audit-binding",
        ),
        (
            Blocker::Awaiting(Awaiting::Capability(
                CapabilityId::ExactRationalLinearEquivalence,
            )),
            " awaits capability exact-rational-linear-equivalence",
        ),
        (
            Blocker::Awaiting(Awaiting::Capability(
                CapabilityId::FormalTruncatedPowerSeries,
            )),
            " awaits capability formal-truncated-power-series",
        ),
        (
            Blocker::Awaiting(Awaiting::Capability(CapabilityId::SymbolicTrigonometry)),
            " awaits capability symbolic-trigonometry",
        ),
        (
            Blocker::Awaiting(Awaiting::Capability(CapabilityId::TrigonometricIntegration)),
            " awaits capability trigonometric-integration",
        ),
    ] {
        cases.push((
            PendingReason::ClaimDeferred { object, blocker },
            "claim evidence ",
            after,
        ));
    }
    for (reason, before, after) in cases {
        let mut plan = plan(&book);
        let block = &mut plan.blocks[0];
        block.runs = vec![Inline::Math {
            definition_site: super::super::input::site("math.toml"),
            key: "value".into(),
            markdown: "x".into(),
            latex: "x".into(),
            pending: vec![crate::PendingEntry::fixture(
                DefinitionId::CoefficientOne,
                0,
                "x",
                vec![reason.clone()],
                vec![],
            )],
            site: block.site.clone(),
        }];
        block.map_pending(&book, 7, "fixture", "en").unwrap();
        for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
            let expected = if target == DocumentTarget::Latex {
                format!(
                    "Pending notation: \\(x\\): {before}\\FtdocTag{{v:1}}{{u7-p0-r0}}% label claim:langevin:coefficient-one-value\n{}{}.\n\n",
                    if after.is_empty() { "" } else { r"\space{}" },
                    after.strip_prefix(' ').unwrap_or(after)
                )
            } else {
                format!(
                    "Pending notation: $`x`$: {before}v:1<!-- label claim:langevin:coefficient-one-value -->{}.\n\n",
                    after.replace('-', "&#45;")
                )
            };
            assert_eq!(
                super::super::pending::paragraph(&plan.blocks[0], "en", target),
                expected
            );
            assert_eq!(
                check_emission(&plan, &render(&plan, target), target),
                Ok(())
            );
            let entries = pending_records(&plan, &plan.blocks[0], target);
            let EmissionKind::PendingExplanation(entry) = &entries[0].kind else {
                panic!("complete entry")
            };
            assert_eq!(entry.reasons, vec![reason.clone()]);
            assert_eq!(
                entry.names,
                vec![super::super::PendingReaderName {
                    reason: 0,
                    role: ftoo_manifest::ReasonRole::Subject,
                    object,
                    handle: "v:1".into(),
                    label: "claim:langevin:coefficient-one-value".into(),
                    token: "u7-p0-r0".into()
                }]
            );
        }
    }
}

#[test]
#[allow(clippy::too_many_lines)] // Pin every origin in the complete diagnostic family.
fn reader_pending_collects_unavailable_objects_with_real_mixed_origins() {
    use ftoo_manifest::{
        DefinitionId, OutOfSliceCause, ReaderIdentityReason, ReaderTagCandidate, TagId,
        TagResolutionFault,
    };
    for empty in [false, true] {
        let mut draft = ftoo_manifest::seed_draft();
        draft.coverage.slice = if empty {
            vec![]
        } else {
            vec![NodeId::LangevinCoefficientOneValue]
        };
        let graph = ftoo_manifest::validate(draft).unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        for target in [
            None,
            Some(DocumentTarget::Latex),
            Some(DocumentTarget::Markdown),
        ] {
            let definition_site = super::super::input::site("definition.toml");
            let uses = [
                super::super::input::site("first-use.toml"),
                super::super::input::site("second-use.toml"),
            ];
            let reasons = vec![
                ftoo_manifest::PendingReason::FormulationProposed {
                    object: NodeId::LangevinCoefficientThreeValue,
                },
                ftoo_manifest::PendingReason::FormulationProposed {
                    object: NodeId::LangevinCoefficientOneValue,
                },
            ];
            let runs: Vec<_> = uses
                .iter()
                .map(|site| Inline::Math {
                    definition_site: definition_site.clone(),
                    site: site.clone(),
                    key: "value".into(),
                    markdown: "x".into(),
                    latex: "x".into(),
                    pending: vec![crate::PendingEntry::fixture(
                        DefinitionId::FirstCoefficient,
                        0,
                        "x",
                        reasons.clone(),
                        vec![],
                    )],
                })
                .collect();
            let mut block = Block {
                pending_names: BTreeMap::new(),
                displays: BTreeMap::new(),
                unit: "sec:fixture:pending".into(),
                depth: None,
                quotation: false,
                paragraph: false,
                equation: false,
                econ: None,
                result: None,
                plain: None,
                site: definition_site.clone(),
                runs: vec![],
            };
            if let Some(target) = target {
                block.displays.insert(
                    target,
                    DisplayBody {
                        source: "@math{value}".into(),
                        layout: ftoo_manifest::DisplayLayout::Quote {
                            rows: vec![Some(0)],
                        },
                        site: definition_site.clone(),
                        regions: vec![Block {
                            pending_names: BTreeMap::new(),
                            displays: BTreeMap::new(),
                            unit: block.unit.clone(),
                            depth: None,
                            quotation: false,
                            paragraph: false,
                            equation: false,
                            econ: None,
                            result: None,
                            plain: None,
                            site: definition_site.clone(),
                            runs,
                        }],
                    },
                );
            } else {
                block.runs = runs;
            }
            let origins: Vec<_> = uses
                .iter()
                .flat_map(|site| {
                    [
                        SourceOrigin {
                            unit: Some(block.unit.clone()),
                            language: Some("en".into()),
                            target: None,
                            site: definition_site.clone(),
                        },
                        SourceOrigin {
                            unit: Some(block.unit.clone()),
                            language: Some("en".into()),
                            target,
                            site: site.clone(),
                        },
                    ]
                })
                .collect();
            let mut diagnostics = vec![];
            for (reason, object, handle, tag) in [
                (
                    0,
                    NodeId::LangevinCoefficientThreeValue,
                    "v:3",
                    TagId::LangevinCoefficientThreeValue,
                ),
                (
                    1,
                    NodeId::LangevinCoefficientOneValue,
                    "v:1",
                    TagId::LangevinCoefficientOneValue,
                ),
            ] {
                if !empty && reason == 1 {
                    continue;
                }
                diagnostics.push(AssemblyDiagnostic {
                    rule: RuleId::M055,
                    stage: AssemblyStage::Emission,
                    document: Some("fixture".into()),
                    unit: Some(block.unit.clone()),
                    language: Some("en".into()),
                    target,
                    site: AssemblySite::ReaderIdentity {
                        position: ReaderIdentityPosition::Pending {
                            unit: block.unit.clone(),
                            definition: DefinitionId::FirstCoefficient,
                            reason,
                        },
                        origins: origins.clone(),
                    },
                    fault: AssemblyFault::ReaderIdentity {
                        target: ftoo_manifest::AddressTarget::Theory(object),
                        reason: ReaderIdentityReason::NoLiveTag,
                        candidates: vec![ReaderTagCandidate {
                            handle: handle.into(),
                            outcome: Err(TagResolutionFault::OutOfSliceTag {
                                input: handle.into(),
                                tag,
                                target: object,
                                cause: OutOfSliceCause::ClaimNotSelected,
                            }),
                        }],
                    },
                });
            }
            if empty && target.is_none() {
                let ordered: Vec<_> = diagnostics
                    .iter()
                    .flat_map(|diagnostic| {
                        [DocumentTarget::Markdown, DocumentTarget::Latex].map(|target| {
                            let mut diagnostic = diagnostic.clone();
                            diagnostic.target = Some(target);
                            diagnostic
                        })
                    })
                    .collect();
                let reversed = ordered.iter().rev().cloned().collect();
                assert_eq!(
                    AssemblyErrors::from_diagnostics(reversed)
                        .unwrap()
                        .diagnostics(),
                    ordered
                );
            }
            let expected =
                DocumentError::Assembly(AssemblyErrors::from_diagnostics(diagnostics).unwrap());
            let actual = block.map_pending(&book, 0, "fixture", "en").unwrap_err();
            assert_eq!(actual, expected);
            assert_eq!(actual.to_string(), expected.to_string());
            assert_eq!(block.pending_names, BTreeMap::new());
            let restored = ftoo_manifest::seed().unwrap();
            let restored = ftoo_manifest::addressing(&restored).unwrap();
            assert_eq!(block.map_pending(&restored, 0, "fixture", "en"), Ok(()));
        }
    }
}

#[test]
fn reader_pending_shared_selection_retains_both_target_bodies_and_definition_sites() {
    use ftoo_manifest::DefinitionId;
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let mut plan = plan(&book);
    let run = |name: &str| Inline::Math {
        definition_site: super::super::input::site("definition.toml"),
        key: "value".into(),
        markdown: "x".into(),
        latex: "x".into(),
        pending: vec![crate::PendingEntry::fixture(
            DefinitionId::CoefficientOne,
            0,
            "x",
            vec![ftoo_manifest::PendingReason::BackingUnbound {
                object: NodeId::LangevinCoefficientOne,
            }],
            vec![],
        )],
        site: super::super::input::site(name),
    };
    let block = &mut plan.blocks[0];
    block.runs = vec![run("statement.toml")];
    for (target, name) in [
        (DocumentTarget::Markdown, "markdown.toml"),
        (DocumentTarget::Latex, "latex.toml"),
    ] {
        block.displays.insert(
            target,
            DisplayBody {
                source: String::new(),
                layout: ftoo_manifest::DisplayLayout::Quote {
                    rows: vec![Some(0)],
                },
                regions: vec![Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: block.unit.clone(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: None,
                    site: super::super::input::site(name),
                    runs: vec![run(name)],
                }],
                site: super::super::input::site(name),
            },
        );
    }
    let origin = |target, file| SourceOrigin {
        unit: Some("sec:fixture:reader".into()),
        language: Some("en".into()),
        target,
        site: super::super::input::site(file),
    };
    let shared = vec![
        origin(None, "definition.toml"),
        origin(None, "statement.toml"),
        origin(None, "definition.toml"),
        origin(Some(DocumentTarget::Markdown), "markdown.toml"),
        origin(None, "definition.toml"),
        origin(Some(DocumentTarget::Latex), "latex.toml"),
    ];
    assert_eq!(
        block.pending_origins(&DefinitionId::CoefficientOne, "en", None),
        shared
    );
    assert_eq!(
        block.pending_origins(
            &DefinitionId::CoefficientOne,
            "en",
            Some(DocumentTarget::Latex)
        ),
        vec![
            origin(None, "definition.toml"),
            origin(None, "statement.toml"),
            origin(None, "definition.toml"),
            origin(Some(DocumentTarget::Latex), "latex.toml")
        ]
    );
}

#[test]
fn markdown_handles_are_local_to_the_recovered_region() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let mut plan = self::plan(&book);
    let site = plan.blocks[0].site.clone();
    plan.blocks[0].runs = vec![
        Inline::Text("prefix".into()),
        Inline::Tag {
            handle: "v:1".into(),
            label: "claim:langevin:coefficient-one-value".into(),
            token: "u0-t0".into(),
            site,
        },
    ];
    plan.blocks[0].pending_names.insert(
        (
            DocumentTarget::Markdown,
            ftoo_manifest::DefinitionId::CoefficientOne,
        ),
        vec![super::super::PendingReaderName {
            reason: 0,
            role: ftoo_manifest::ReasonRole::Subject,
            object: NodeId::LangevinCoefficientOneValue,
            handle: "prefixv:1".into(),
            label: "claim:langevin:coefficient-one-value".into(),
            token: "u0-p0-r0".into(),
        }],
    );
    let source = render(&plan, DocumentTarget::Markdown);
    assert_eq!(
        check_emission(&plan, &source, DocumentTarget::Markdown),
        Ok(())
    );
}

#[test]
fn paper_mint_handle_recovers_its_position_key_and_selector() {
    use ftoo_manifest::{PaperEvidenceSite, PaperTagValue};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let mut plan = self::plan(&book);
    let site = plan.blocks[0].site.clone();
    let evidence = PaperEvidenceSite {
        file: "documents/paper-build/paper-tags.tsv".into(),
        line: 1,
    };
    let handle = |key: &str, selector: &str| Inline::PaperTag {
        value: PaperTagValue {
            key: key.into(),
            spelling: key.into(),
            target: key.into(),
            target_kind: "documentary".into(),
            lookup_site: evidence.clone(),
            alias_site: None,
            declaration_sites: vec![evidence.clone()],
        },
        mint: Some(selector.into()),
        source_command: None,
        star: false,
        site: site.clone(),
    };
    plan.blocks[0].runs = vec![
        handle("bd:rep", "representation"),
        Inline::Text(" and ".into()),
        handle("bd:fab", "fabrication"),
    ];
    for target in [DocumentTarget::Latex, DocumentTarget::Markdown] {
        let output = render(&plan, target);
        assert_eq!(check_emission(&plan, &output, target), Ok(()));
        let changed = match target {
            DocumentTarget::Latex => output.replacen(r"\handle{bd:rep}", r"\handle{bd:fab}", 1),
            DocumentTarget::Markdown => output.replacen(
                "<!-- handle representation bd:rep -->",
                "<!-- handle fabrication bd:rep -->",
                1,
            ),
        };
        assert_ne!(changed, output);
        assert!(check_emission(&plan, &changed, target).is_err());
        let missing = match target {
            DocumentTarget::Latex => output.replacen(r"\handle{bd:rep}", "", 1),
            DocumentTarget::Markdown => {
                output.replacen("bd:rep<!-- handle representation bd:rep -->", "", 1)
            }
        };
        assert_ne!(missing, output);
        assert!(check_emission(&plan, &missing, target).is_err());
        let first = match target {
            DocumentTarget::Latex => r"\handle{bd:rep}",
            DocumentTarget::Markdown => "bd:rep<!-- handle representation bd:rep -->",
        };
        let second = match target {
            DocumentTarget::Latex => r"\handle{bd:fab}",
            DocumentTarget::Markdown => "bd:fab<!-- handle fabrication bd:fab -->",
        };
        let swapped = output
            .replacen(first, "SWAP_HANDLE", 1)
            .replacen(second, first, 1)
            .replacen("SWAP_HANDLE", second, 1);
        assert_ne!(swapped, output);
        assert!(check_emission(&plan, &swapped, target).is_err());
    }
}

fn premise_plan(book: &ftoo_manifest::AddressBook<'_>) -> DocumentPlan {
    let mut plan = plan(book);
    let block = &mut plan.blocks[0];
    block.runs = vec![Inline::Math {
        definition_site: block.site.clone(),
        site: block.site.clone(),
        key: "value".into(),
        markdown: "x".into(),
        latex: "x".into(),
        pending: vec![crate::PendingEntry::fixture(
            ftoo_manifest::DefinitionId::CoefficientThreeValue,
            0,
            "x",
            vec![ftoo_manifest::PendingReason::ClaimAuditDeferred {
                object: NodeId::LangevinCoefficientThreeValue,
                reason: ftoo_manifest::DeferredReason::Premise {
                    claim: NodeId::LangevinCoefficientOneValue,
                    evidence: ftoo_manifest::VerdictClass::Undecided,
                },
            }],
            vec![],
        )],
    }];
    block.map_pending(book, 0, "fixture", "en").unwrap();
    plan
}

#[test]
fn retained_premise_selectors_refuse_each_missing_object_and_restore() {
    use NodeId::{LangevinCoefficientOneValue as One, LangevinCoefficientThreeValue as Three};
    use ftoo_manifest::{
        AddressTarget, DeferredReason, DefinitionId, OutOfSliceCause, PendingReason,
        ReaderIdentityReason, ReaderTagCandidate, TagId, TagResolutionFault, VerdictClass,
    };
    let graph = ftoo_manifest::seed().unwrap();
    let full = ftoo_manifest::addressing(&graph).unwrap();
    let mut draft = ftoo_manifest::seed_draft();
    draft.coverage.slice = vec![One];
    let partial = ftoo_manifest::validate(draft).unwrap();
    let partial = ftoo_manifest::addressing(&partial).unwrap();
    for (subject, premise) in [(Three, One), (One, Three)] {
        let mut plan = premise_plan(&full);
        let block = &mut plan.blocks[0];
        let Inline::Math { pending, .. } = &mut block.runs[0] else {
            panic!("math")
        };
        *pending = vec![crate::PendingEntry::fixture(
            DefinitionId::CoefficientThreeValue,
            0,
            "x",
            vec![PendingReason::ClaimAuditDeferred {
                object: subject,
                reason: DeferredReason::Premise {
                    claim: premise,
                    evidence: VerdictClass::Undecided,
                },
            }],
            vec![],
        )];
        block.pending_names.clear();
        let site = AssemblySite::ReaderIdentity {
            position: ReaderIdentityPosition::Pending {
                unit: block.unit.clone(),
                definition: DefinitionId::CoefficientThreeValue,
                reason: 0,
            },
            origins: vec![
                SourceOrigin {
                    unit: Some(block.unit.clone()),
                    language: Some("en".into()),
                    target: None,
                    site: block.site.clone()
                };
                2
            ],
        };
        let fault = AssemblyFault::ReaderIdentity {
            target: AddressTarget::Theory(Three),
            reason: ReaderIdentityReason::NoLiveTag,
            candidates: vec![ReaderTagCandidate {
                handle: "v:3".into(),
                outcome: Err(TagResolutionFault::OutOfSliceTag {
                    input: "v:3".into(),
                    tag: TagId::LangevinCoefficientThreeValue,
                    target: Three,
                    cause: OutOfSliceCause::ClaimNotSelected,
                }),
            }],
        };
        let expected = DocumentError::Assembly(
            AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
                rule: RuleId::M055,
                stage: AssemblyStage::Emission,
                document: Some("fixture".into()),
                unit: Some(block.unit.clone()),
                language: Some("en".into()),
                target: None,
                site: site.clone(),
                fault: fault.clone(),
            }])
            .unwrap(),
        );
        let actual = block.map_pending(&partial, 0, "fixture", "en").unwrap_err();
        assert_eq!(actual, expected);
        assert_eq!(
            actual.to_string(),
            format!(
                "M055 Emission document=Some(\"fixture\") unit=Some(\"sec:fixture:reader\") language=Some(\"en\") target=None at {site:?}: {fault:?}\n"
            )
        );
        assert_eq!(block.map_pending(&full, 0, "fixture", "en"), Ok(()));
        for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
            assert_eq!(
                check_emission(&plan, &render(&plan, target), target),
                Ok(())
            );
        }
    }
}

#[test]
fn retained_premise_reason_has_two_independent_names_and_exact_fragments() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let plan = premise_plan(&book);
    for (target, expected) in [
        (
            DocumentTarget::Markdown,
            "Pending notation: $`x`$: claim evidence v:3<!-- label claim:langevin:coefficient-three-value --> awaits premise v:1<!-- label claim:langevin:coefficient-one-value --> with evidence undecided.\n\n",
        ),
        (
            DocumentTarget::Latex,
            "Pending notation: \\(x\\): claim evidence \\FtdocTag{v:3}{u0-p0-r0}% label claim:langevin:coefficient-three-value\n\\space{}awaits premise \\FtdocTag{v:1}{u0-p0-r0-premise}% label claim:langevin:coefficient-one-value\n\\space{}with evidence undecided.\n\n",
        ),
    ] {
        assert_eq!(
            super::super::pending::paragraph(&plan.blocks[0], "en", target),
            expected
        );
        let records = pending_records(&plan, &plan.blocks[0], target);
        let EmissionKind::PendingExplanation(entry) = &records[0].kind else {
            panic!("pending explanation");
        };
        assert_eq!(
            entry.names,
            vec![
                super::super::PendingReaderName {
                    reason: 0,
                    role: ftoo_manifest::ReasonRole::Subject,
                    object: NodeId::LangevinCoefficientThreeValue,
                    handle: "v:3".into(),
                    label: "claim:langevin:coefficient-three-value".into(),
                    token: "u0-p0-r0".into()
                },
                super::super::PendingReaderName {
                    reason: 0,
                    role: ftoo_manifest::ReasonRole::Premise,
                    object: NodeId::LangevinCoefficientOneValue,
                    handle: "v:1".into(),
                    label: "claim:langevin:coefficient-one-value".into(),
                    token: "u0-p0-r0-premise".into()
                },
            ]
        );
        let source = render(&plan, target);
        assert_eq!(check_emission(&plan, &source, target), Ok(()));
    }
}

type RetainedNativeCase = (Result<(), DocumentError>, Result<(), DocumentError>, String);

#[allow(clippy::too_many_lines)] // One bracket table preserves all subject, premise and audit origins.
fn retained_premise_native_controls(
    support: &super::super::NativeSupport,
    lock: &super::super::native_support::Lock,
) -> Result<Vec<RetainedNativeCase>, DocumentError> {
    use super::super::{native, runtime};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let verdict = ftoo_audit::Verdict::Deferred(ftoo_manifest::DeferredReason::Premise {
        claim: NodeId::LangevinCoefficientOneValue,
        evidence: ftoo_manifest::VerdictClass::Undecided,
    });
    let directory = super::super::tests::Directory::new();
    let path = directory.0.join("premise.tex");
    let mut results = vec![];
    for (plan, handle, token) in [
        (premise_plan(&book), "v:3", "u0-p0-r0"),
        (premise_plan(&book), "v:1", "u0-p0-r0-premise"),
        (
            super::retained_tests::outcome_plan(&book, &verdict),
            "v:1",
            "g-audit-0-premise",
        ),
    ] {
        let addressing = runtime::render(&book, std::slice::from_ref(&plan))?;
        let source = render(&plan, DocumentTarget::Latex);
        let unit = plan.blocks.first().map(|block| block.unit.clone());
        std::fs::write(&path, &source).unwrap();
        let reread = std::fs::read_to_string(&path).unwrap();
        assert_eq!(reread, source);
        results.push((
            native::consume_plan(support, lock, &reread, "", &addressing, &plan),
            Ok(()),
            String::new(),
        ));
        let bad = source.replace(
            &format!("{{{handle}}}{{{token}}}"),
            &format!("{{c:01}}{{{token}}}"),
        );
        std::fs::write(&path, &bad).unwrap();
        let reread = std::fs::read_to_string(&path).unwrap();
        assert_eq!(reread, bad);
        let invocation = format!("\\FtdocTag{{c:01}}{{{token}}}");
        let begin = bad.find(&invocation).unwrap();
        let site = AssemblySite::Generated {
            path: "generated/documents/fixture/en.tex".into(),
            bytes: begin..begin + invocation.len(),
            origins: if let Some(block) = plan.blocks.first() {
                vec![
                    SourceOrigin {
                        unit: unit.clone(),
                        language: Some("en".into()),
                        target: None,
                        site: block.site.clone()
                    };
                    2
                ]
            } else {
                vec![SourceOrigin {
                    unit: None,
                    language: Some("en".into()),
                    target: Some(DocumentTarget::Latex),
                    site: UnitSite {
                        file: "generated/audit-report.json".into(),
                        path: vec![
                            ftoo_manifest::PathPart::Key("outcomes".into()),
                            ftoo_manifest::PathPart::Index(1),
                        ],
                        anchor: ftoo_manifest::SourceAnchor::Unavailable,
                        decoded: None,
                        occurrence: None,
                    },
                }]
            },
        };
        let fault = AssemblyFault::RuntimeTagRejected {
            input: "c:01".into(),
            site_token: token.into(),
            message: "tag \"c:01\": unknown".into(),
        };
        let display = format!(
            "M055 Native document=Some(\"fixture\") unit={unit:?} language=Some(\"en\") target=Some(Latex) at {site:?}: {fault:?}\n"
        );
        let expected = DocumentError::Assembly(
            AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
                rule: RuleId::M055,
                stage: AssemblyStage::Native,
                document: Some("fixture".into()),
                unit: unit.clone(),
                language: Some("en".into()),
                target: Some(DocumentTarget::Latex),
                site,
                fault,
            }])
            .unwrap(),
        );
        results.push((
            native::consume_plan(support, lock, &reread, "", &addressing, &plan),
            Err(expected),
            display,
        ));
        std::fs::write(&path, &source).unwrap();
        let reread = std::fs::read_to_string(&path).unwrap();
        assert_eq!(reread, source);
        results.push((
            native::consume_plan(support, lock, &reread, "", &addressing, &plan),
            Ok(()),
            String::new(),
        ));
    }
    Ok(results)
}
