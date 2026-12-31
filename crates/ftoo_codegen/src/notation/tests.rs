#![allow(clippy::too_many_lines)]
use super::*;
use crate::support_bracket::mutation::FileMutation as _;
use ftoo_manifest::{Callee, ExprDraft, PrimitiveId};
use ftoo_manifest::{DefinitionId, NotationResource};
use std::{
    fmt::Write as _,
    fs,
    os::unix::{fs::symlink, process::ExitStatusExt},
    path::{Path, PathBuf},
    process::Output,
    sync::atomic::{AtomicUsize, Ordering},
};

fn exact_adapter(actual: NotationAdapterFault, expected: NotationAdapterFault) {
    let actual = NotationRenderError::Adapter(actual);
    let expected = NotationRenderError::Adapter(expected);
    assert_eq!(actual, expected);
    assert_eq!(actual.to_string(), format!("{expected:?}"));
}
fn exact_integrity(actual: SupportIntegrityFault, expected: SupportIntegrityFault) {
    exact_adapter(
        NotationAdapterFault::Integrity(actual),
        NotationAdapterFault::Integrity(expected),
    );
}
fn output(code: i32, stdout: &[u8], stderr: &[u8]) -> Output {
    Output {
        status: std::process::ExitStatus::from_raw(code),
        stdout: stdout.into(),
        stderr: stderr.into(),
    }
}
fn prepared() -> support::Support {
    let location = std::env::var_os("FTOO_NOTATION_SUPPORT").map(PathBuf::from);
    support::resolve(location.as_deref()).unwrap()
}

fn check_support_markers() {
    for source in [
        include_str!("tests.rs"),
        include_str!("../documents/plan.rs"),
        include_str!("../documents/equation.rs"),
        include_str!("../documents/tests/corpus.rs"),
        include_str!("../documents/tests/displays.rs"),
        include_str!("../documents/tests/html.rs"),
        include_str!("../documents/tests/reader.rs"),
    ] {
        for test in source.split("#[test]\n").skip(1) {
            let Some((_, function)) = test.split_once("fn ") else {
                continue;
            };
            // Match the item's indentation so inner scopes cannot end the scan.
            let indent = test.len() - test.trim_start_matches(' ').len();
            let mut body = function.lines().take_while(|line| {
                line.trim_start().len() + indent != line.len() || line.trim() != "}"
            });
            if body.any(|line| {
                line.contains("prepare_notation(")
                    || line.contains("with_preparation(")
                    || line.contains("prepared(")
                    || line.contains("prepare_diagnostic_notation(")
            }) {
                assert!(function.starts_with("support_required_"), "{function}");
            }
        }
    }
}

#[test]
fn support_required_diagnostic_candidate_uses_both_strict_consumers() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let source = r"\NewDocumentCommand{\Garg}{m}{\ensuremath{\dot{#1}}}";
    let keys = [ftoo_manifest::CandidateKey {
        command: "Garg".into(),
        signature: "m".into(),
        variant: "required".into(),
        source_path: "fixture.tex".into(),
        source_declaration: source.into(),
    }];
    let catalogue =
        ftoo_manifest::diagnostic_notation(&book, &[("fixture.tex", source)], &keys).unwrap();
    let candidate = catalogue
        .definitions()
        .iter()
        .find(|item| item.spec().id().token().starts_with("generated-"))
        .unwrap();
    let renderable = prepare_diagnostic_notation(&catalogue).unwrap();
    let expression = renderable
        .check_expression(ExprDraft::Call {
            callee: Callee::Definition(candidate.spec().id()),
            arguments: vec![ExprDraft::Literal { value: "z".into() }],
        })
        .unwrap();
    assert!(
        expression
            .render(RenderTarget::Macro)
            .unwrap()
            .source()
            .starts_with("\\FtooI")
    );
    assert!(
        expression
            .render(RenderTarget::Unicode)
            .unwrap()
            .source()
            .contains('z')
    );
}

#[test]
fn support_required_inherited_native_names_and_temporary_names_differ() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let source = r"\NewDocumentCommand{\Goptional}{o}{\ensuremath{N\IfValueT{#1}{\sb{#1}}}}";
    let keys = ["absent", "present-populated"].map(|variant| ftoo_manifest::CandidateKey {
        command: "Goptional".into(),
        signature: "o".into(),
        variant: variant.into(),
        source_path: "fixture.tex".into(),
        source_declaration: source.into(),
    });
    let catalogue =
        ftoo_manifest::diagnostic_notation(&book, &[("fixture.tex", source)], &keys).unwrap();
    let candidate = catalogue.definitions().iter().find(|item| matches!(item.spec().id(), DefinitionId::Generated(id) if id.variant() == "present-populated")).unwrap();
    let native = candidate.command();
    let temporary = candidate.spec().temporary_command();
    assert_eq!(native, r"\Goptional");
    assert_ne!(native, temporary);
    let renderable = prepare_diagnostic_notation(&catalogue).unwrap();
    let expression = renderable
        .check_expression(ExprDraft::Call {
            callee: Callee::Definition(candidate.spec().id()),
            arguments: vec![ExprDraft::Literal { value: "z".into() }],
        })
        .unwrap();
    let emitted = expression.render(RenderTarget::Macro).unwrap();
    assert!(emitted.source().starts_with(&temporary));
    assert!(!emitted.source().contains(native));
}

#[test]
fn support_required_math_text_display_spelling_and_layout() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let source = r"\underbrace{\dot{\sigma}}_{\text{change in overlap}}";
    let parsed = ftoo_manifest::parse_assembly_display_math(&catalogue, source).unwrap();
    let renderable = prepare_notation(&catalogue).unwrap();
    let inline_literal = renderable
        .check_expression(ExprDraft::Literal { value: "x".into() })
        .unwrap();
    assert!(
        !inline_literal
            .render(RenderTarget::Unicode)
            .unwrap()
            .is_display()
    );
    let expression = renderable
        .check_document_expression(parsed.into_draft())
        .unwrap();
    assert_eq!(
        expression
            .render_display(RenderTarget::Macro)
            .unwrap()
            .source(),
        source
    );
    let screen = expression.render_display(RenderTarget::Unicode).unwrap();
    assert!(screen.is_display());
    assert_eq!(
        screen.source(),
        r"\underbrace{\dot{σ}}_{\text{change in overlap}}"
    );
    let inline = katex::invoke(&renderable.support, Some(screen.source()))
        .unwrap()
        .unwrap();
    let display = katex::invoke_display(&renderable.support, screen.source())
        .unwrap()
        .unwrap();
    assert_ne!(inline, display);
    assert!(display.contains("katex-display"));
    assert!(!inline.contains("katex-display"));
    assert!(!returned_display_mode(
        "<span class=\"katex\"><annotation>class=\"katex-display\"</annotation></span>"
    ));
    let returned_mode = typeset_with_adapter(
        RenderTarget::Unicode,
        screen.source(),
        rendered_site(
            RenderOwner::Expression,
            "inline-for-display",
            screen.source(),
            vec![],
        ),
        || Ok(Ok(inline)),
    )
    .unwrap();
    assert!(
        !returned_mode,
        "the returned inline result cannot certify display mode"
    );
    let literal = |value: &str| ExprDraft::Literal {
        value: value.into(),
    };
    let bad = ExprDraft::Call {
        callee: Callee::Primitive(PrimitiveId::Equal),
        arguments: vec![
            ExprDraft::Call {
                callee: Callee::Primitive(PrimitiveId::Add),
                arguments: vec![literal("x"), literal("y")],
            },
            literal("z"),
        ],
    };
    let bad = renderable.check_document_expression(bad).unwrap();
    let err = bad.render_display(RenderTarget::Unicode).unwrap_err();
    assert!(
        matches!(err, NotationRenderError::Admission(ref e) if e.diagnostics().iter().any(|d| d.rule == RuleId::M053 && d.fault == NotationFault::DisplayShape))
    );
    let flow_source = r"\underbrace{\alignrate}_{\text{change in overlap}}\;=\;\underbrace{\willnet}_{\text{will, signed}}\;-\;\underbrace{\willdecay}_{\text{decay}}\;+\;\underbrace{\text{reward-fed growth}}_{\text{surplus}\times\text{witness density}}";
    let parsed = ftoo_manifest::parse_assembly_display_math(&catalogue, flow_source).unwrap();
    let flow = renderable
        .check_document_expression(parsed.into_draft())
        .unwrap();
    assert_eq!(
        flow.render_display(RenderTarget::Macro).unwrap().source(),
        flow_source.replace(r"\times", r"\times{}")
    );
    assert_eq!(
        flow.render_display(RenderTarget::Unicode).unwrap().source(),
        r"\underbrace{\dot{σ}}_{\text{change in overlap}}\;=\;\underbrace{{ω}_{\mathrm{net}}}_{\text{will, signed}}\;−\;\underbrace{γσ}_{\text{decay}}\;+\;\underbrace{\text{reward-fed growth}}_{\text{surplus}×\text{witness density}}"
    );
    let display_spelling = flow
        .render_display(RenderTarget::Unicode)
        .unwrap()
        .source()
        .replace(r"\;", r"\hspace{0.2778em}");
    assert!(
        renderable
            .check_markdown_display_source(&format!("{display_spelling}."))
            .unwrap()
    );
    let rejected = renderable
        .check_markdown_display_source(r"\unsupported{}.")
        .unwrap_err();
    assert!(matches!(
        rejected,
        NotationRenderError::Admission(ref errors)
            if errors.diagnostics().iter().any(|diagnostic| matches!(
                diagnostic.fault,
                NotationFault::KaTeXRejected { .. }
            ))
    ));
    let word = |value: &str| ExprDraft::Text {
        runs: vec![ftoo_manifest::TextRun {
            text: value.into(),
            source: 0..value.len(),
            decoded: 0..value.len(),
        }],
    };
    let product = renderable
        .check_document_expression(ExprDraft::Call {
            callee: Callee::Primitive(PrimitiveId::Times),
            arguments: vec![word("surplus"), literal("x")],
        })
        .unwrap();
    let product_source = product.render_display(RenderTarget::Macro).unwrap();
    assert_eq!(product_source.source(), r"\text{surplus}\times{}x");
    assert!(!product_source.source().contains(r"\timesx"));
    katex::invoke_display(&renderable.support, product_source.source())
        .unwrap()
        .unwrap();
    assert!(
        flow.render_display(RenderTarget::Macro)
            .unwrap()
            .is_display()
    );
}

#[test]
fn support_required_corpus_gradient_product_keeps_both_gradient_operands() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let paper = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../documents/paper/parts/partA.tex"
    ));
    let source = paper
        .lines()
        .find(|line| line.contains(r"\nabla_{\comovfield}\rewardfield"))
        .unwrap()
        .trim();
    let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, source).unwrap();
    let renderable = prepare_notation(&catalogue).unwrap();
    let expression = renderable
        .check_document_expression(parsed.draft().clone())
        .unwrap();
    let rendered = expression.render_display(RenderTarget::Macro).unwrap();
    assert_eq!(
        rendered.source(),
        r"{{\nabla{}}_{\comovfield}}\,{\rewardfield}\cdot{}{{\nabla{}}_{\comovfield}}\,{\accountability}\le{}0"
    );
    let screen = expression.render_display(RenderTarget::Unicode).unwrap();
    let typeset = katex::invoke_display(&renderable.support, screen.source())
        .unwrap()
        .unwrap();
    assert!(typeset.contains("katex-display"));
    assert!(typeset.contains("∇"));
    assert!(typeset.contains("≤"));
}

#[test]
fn support_required_greek_spellings_have_the_same_visible_mathml_token() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let prepared = prepare_notation(&catalogue).unwrap();
    for id in [
        PrimitiveId::CapitalOmega,
        PrimitiveId::CapitalXi,
        PrimitiveId::Chi,
        PrimitiveId::Eta,
        PrimitiveId::Lambda,
        PrimitiveId::Mu,
        PrimitiveId::Phi,
        PrimitiveId::Tau,
        PrimitiveId::Theta,
        PrimitiveId::VariantEpsilon,
        PrimitiveId::Zeta,
    ] {
        let operation = id.operation();
        let command = format!("{}{{}}", operation.host_tokens()[0]);
        let unicode = operation.unicode_scalar().unwrap();
        let visible = |source: &str| {
            let rendered = katex::invoke_mathml(&prepared.support, source)
                .unwrap()
                .unwrap();
            let before_annotation = rendered.split("<annotation").next().unwrap();
            let start = before_annotation.find("<mi").expect("one symbol token");
            let end = before_annotation[start..]
                .find("</mi>")
                .expect("closed symbol token")
                + start
                + 5;
            before_annotation[start..end].to_string()
        };
        assert_eq!(visible(&command), visible(unicode), "{id:?}");
    }
}

#[test]
fn support_required_single_symbol_specimens_cover_the_decoded_class() {
    use std::{collections::BTreeMap, fmt::Write as _};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let _prepared = prepare_notation(&catalogue).unwrap();
    let mut specimens = BTreeMap::<String, (String, Vec<DefinitionId>)>::new();
    for id in std::iter::once(DefinitionId::Comovfield).chain(
        ftoo_manifest::inherited_decoded_declarations()
            .into_iter()
            .map(|(id, _)| id),
    ) {
        let macro_body = render::pending_body(&catalogue, id.clone(), RenderTarget::Macro)
            .unwrap()
            .source;
        let screen_body = render::pending_body(&catalogue, id.clone(), RenderTarget::Unicode)
            .unwrap()
            .source;
        specimens
            .entry(screen_body)
            .or_insert_with(|| (macro_body, Vec::new()))
            .1
            .push(id);
    }
    assert_eq!(specimens.len(), 33);
    assert!(
        specimens
            .values()
            .any(|(_, names)| names.contains(&DefinitionId::Will))
    );
    let Ok(directory) = std::env::var("FTOO_CATALOGUE_GLYPH_DIR") else {
        return;
    };
    let directory = std::path::Path::new(&directory);
    std::fs::create_dir_all(directory).unwrap();
    let mut markdown = String::from(
        "# Inherited single-symbol mathematics\n\nEach paragraph gives the source names and their fully expanded mathematical glyph.\n\n",
    );
    let mut tex = String::from(
        "\\documentclass[11pt,a4paper]{article}\n\\usepackage{fontspec}\n\\usepackage{unicode-math}\n\\setmainfont{TeX Gyre Pagella}[Numbers=OldStyle]\n\\setmathfont{texgyrepagella-math.otf}\n\\begin{document}\nInherited single-symbol mathematics\\par\n",
    );
    for (screen, (macro_body, names)) in &specimens {
        let caption = names
            .iter()
            .map(ftoo_manifest::DefinitionId::token)
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(markdown, "{caption}: $`{screen}`$\n").unwrap();
        writeln!(tex, "\\texttt{{{caption}}}: \\({macro_body}\\)\\par").unwrap();
    }
    markdown.push_str("Paper context: a rate $`ω`$ opposing the reward gradient.\n\nLatin boundary: a $`S`$ b. Lowercase Greek boundary: a $`ω`$ b. Capital Greek boundary: a $`Ω`$ b.\n");
    tex.push_str("\\end{document}\n");
    std::fs::write(directory.join("math-catalogue-symbols.md"), markdown).unwrap();
    std::fs::write(directory.join("math-catalogue-symbols.tex"), tex).unwrap();
}

#[test]
fn support_required_inherited_sweep_status_and_mark_policy() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    assert_eq!(catalogue.definitions().len(), 285);
    let prepared = prepare_notation(&catalogue).unwrap();
    assert!(!prepared.declarations().contains(r"\comovfield"));
    assert!(!prepared.declarations().contains(r"\gensym"));
    let artifact: serde_json::Value = serde_json::from_slice(&prepared.status_artifact()).unwrap();
    let inherited = artifact["inherited"].as_array().unwrap();
    assert_eq!(inherited.len(), 278);
    for id in [
        DefinitionId::Comovfield,
        DefinitionId::Readout,
        DefinitionId::Willvirtue,
        DefinitionId::Gensym,
        DefinitionId::Alignrate,
        DefinitionId::Willnet,
        DefinitionId::Willdecay,
    ] {
        assert!(
            inherited
                .iter()
                .any(|entry| entry["definition"] == id.token()
                    && entry["tier"] == "pending"
                    && entry["reasons"].as_array().unwrap().len() == 1)
        );
        let expression = prepared
            .check_expression(ExprDraft::Call {
                callee: Callee::Definition(id.clone()),
                arguments: vec![],
            })
            .unwrap();
        assert_eq!(
            expression.render(RenderTarget::Macro).unwrap().source(),
            format!("\\{}{{}}", id.token())
        );
        assert!(
            !expression
                .render(RenderTarget::Unicode)
                .unwrap()
                .source()
                .contains("pending")
        );
        assert_eq!(
            expression
                .render(RenderTarget::Unicode)
                .unwrap()
                .pending_entries(),
            []
        );
    }
    let object = prepared
        .check_expression(ExprDraft::Call {
            callee: Callee::Definition(DefinitionId::CoefficientOne),
            arguments: vec![],
        })
        .unwrap();
    assert_eq!(
        object
            .render(RenderTarget::Unicode)
            .unwrap()
            .pending_entries()
            .len(),
        1
    );
    assert!(!render::should_mark(&[
        ftoo_manifest::PendingReason::InheritedUnbound {
            definition: DefinitionId::Readout
        }
    ]));
    assert!(render::should_mark(&[
        ftoo_manifest::PendingReason::InheritedUnbound {
            definition: DefinitionId::Readout
        },
        ftoo_manifest::PendingReason::BackingUnbound {
            object: ftoo_manifest::NodeId::LangevinCoefficientOne
        }
    ]));
    let inherited = ftoo_manifest::PendingReason::InheritedUnbound {
        definition: DefinitionId::Comovfield,
    };
    let other = ftoo_manifest::PendingReason::BackingUnbound {
        object: ftoo_manifest::NodeId::LangevinCoefficientOne,
    };
    let checked = ftoo_manifest::check_expression(
        &catalogue,
        ExprDraft::Call {
            callee: Callee::Definition(DefinitionId::CoefficientOne),
            arguments: vec![],
        },
    )
    .unwrap();
    let mixed = PendingEntry::fixture(
        DefinitionId::CoefficientOne,
        0,
        "c_1",
        vec![inherited.clone(), other.clone()],
        vec![],
    );
    let visible = pending_uses(&[mixed], checked.uses());
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].reasons(), &[inherited.clone(), other]);
    let inherited_only = PendingEntry::fixture(
        DefinitionId::CoefficientOne,
        0,
        "c_1",
        vec![inherited.clone()],
        vec![],
    );
    assert_eq!(
        pending_uses(&[inherited_only], checked.uses()),
        Vec::<PendingEntry>::new()
    );
    let mut prepared = prepared;
    prepared.pending.push(PendingEntry::fixture(
        DefinitionId::CoefficientOneValue,
        99,
        "c_1=1/3",
        vec![inherited.clone()],
        vec![],
    ));
    let artifact: serde_json::Value = serde_json::from_slice(&prepared.status_artifact()).unwrap();
    assert!(
        artifact["dependents"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| {
                entry["definition"] == DefinitionId::CoefficientOneValue.token()
                    && entry["reasons"][0] == inherited.to_string()
            })
    );
}

fn observed_identity(path: &Path) -> crate::SupportIdentity {
    use std::os::unix::fs::MetadataExt;
    let value = fs::symlink_metadata(path).unwrap();
    crate::SupportIdentity {
        device: value.dev(),
        inode: value.ino(),
        size: value.size(),
        mode: value.mode(),
        mtime_seconds: value.mtime(),
        mtime_nanoseconds: value.mtime_nsec(),
        ctime_seconds: value.ctime(),
        ctime_nanoseconds: value.ctime_nsec(),
    }
}

fn distinct_timestamp(path: &Path, probe: &Path) {
    let original = observed_identity(path);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        fs::write(probe, b"timestamp quantum").unwrap();
        let current = observed_identity(probe);
        if (current.ctime_seconds, current.ctime_nanoseconds)
            != (original.ctime_seconds, original.ctime_nanoseconds)
        {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "filesystem timestamp did not advance"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

#[test]
fn support_required_bracket_identity_mutations_poison_and_restore() {
    use sha2::{Digest, Sha256};
    let fixture = Fixture::new();
    let support = fixture.support();
    let adapter = support::repository().join("tools/notation/check.cjs");
    let path = support.root.join("packages/node_modules/katex/README.md");
    let bytes = fs::read(&path).unwrap();
    let mut changed = bytes.clone();
    changed[0] ^= 1;
    for mutation in ["identical", "mtime", "rename"] {
        let before = observed_identity(&path);
        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        distinct_timestamp(&path, &support.root.join("tmp/clock"));
        let mut captured = None;
        let mut repeated = None;
        let mut resumed = false;
        let result: std::result::Result<(), NotationAdapterFault> = support.scope(&adapter, || {
            let provisional = katex::batch(&support, &["x".into()], |_, _| {})?;
            assert_eq!(provisional, vec![Ok(())]); // Private raw evidence, never returned yet.
            match mutation {
                "identical" => {
                    crate::support_bracket::mutation::write(&path, &bytes).unwrap();
                    fs::File::options()
                        .write(true)
                        .open(&path)
                        .unwrap()
                        .set_support_times(fs::FileTimes::new().set_modified(modified))
                        .unwrap();
                }
                "mtime" => {
                    crate::support_bracket::mutation::write(&path, &changed).unwrap();
                    fs::File::options()
                        .write(true)
                        .open(&path)
                        .unwrap()
                        .set_support_times(fs::FileTimes::new().set_modified(modified))
                        .unwrap();
                }
                "rename" => {
                    let replacement = support.root.join("tmp/replacement");
                    crate::support_bracket::mutation::write(&replacement, &bytes).unwrap();
                    crate::support_bracket::mutation::rename(replacement, &path).unwrap();
                }
                _ => unreachable!(),
            }
            captured = Some(observed_identity(&path));
            let fault = support.observe().unwrap_err();
            repeated = Some(support.observe().unwrap_err());
            let attempt: std::result::Result<(), NotationAdapterFault> =
                support.scope(&adapter, || {
                    resumed = true;
                    Ok(())
                });
            assert_eq!(attempt, Err(fault));
            Ok(())
        });
        let actual = captured.unwrap();
        assert_ne!(before, actual);
        if mutation != "rename" {
            assert_eq!(before.size, actual.size);
            assert_ne!(
                (before.ctime_seconds, before.ctime_nanoseconds),
                (actual.ctime_seconds, actual.ctime_nanoseconds)
            );
            assert_eq!(
                (before.mtime_seconds, before.mtime_nanoseconds),
                (actual.mtime_seconds, actual.mtime_nanoseconds)
            );
        } else if mutation == "rename" {
            assert_ne!(before.inode, actual.inode);
        }
        let expected = NotationAdapterFault::SupportChanged {
            member: path.to_string_lossy().into_owned(),
            expected: before,
            actual: Some(actual),
        };
        exact_adapter(result.unwrap_err(), expected.clone());
        exact_adapter(repeated.unwrap(), expected);
        assert!(!resumed);
        if mutation == "mtime" {
            assert_eq!(
                support.closing_hash(),
                Some(Err(NotationAdapterFault::Integrity(
                    SupportIntegrityFault::DigestMismatch {
                        file: path.clone(),
                        expected: crate::hex(&Sha256::digest(&bytes)),
                        actual: crate::hex(&Sha256::digest(&changed)),
                    }
                )))
            );
        } else {
            assert_eq!(support.closing_hash(), Some(Ok(())));
        }
        crate::support_bracket::mutation::write(&path, &bytes).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(
            katex::batch(&support, &["x".into()], |_, _| {}).unwrap(),
            vec![Ok(())]
        );
    }
}

#[test]
fn support_required_bracket_failed_close_discards_results_and_memo() {
    use sha2::{Digest, Sha256};
    use std::{cell::Cell, rc::Rc};
    let fixture = Fixture::new();
    let support = fixture.support();
    // An admitted but distinct exact metadata key cannot hit another test's memo.
    let hidden = support
        .root
        .join("packages/node_modules/.package-lock.json");
    let mut hidden_bytes = fs::read(&hidden).unwrap();
    hidden_bytes.extend_from_slice(b"\n \t \t \t\n");
    crate::support_bracket::mutation::write(&hidden, hidden_bytes).unwrap();
    let path = support.root.join("packages/node_modules/katex/README.md");
    let bytes = fs::read(&path).unwrap();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let records = render::declarations(None, &catalogue).unwrap();
    let published = Rc::new(Cell::new(false));
    let publish = Rc::clone(&published);
    let result: Result<_> = support.scope(
        &support::repository().join("tools/notation/check.cjs"),
        || {
            let provisional = sweep::prepared(None, &catalogue, &support, &records, false)?;
            let submissions = support.submitted();
            assert!(submissions > 0);
            assert_eq!(
                sweep::prepared(None, &catalogue, &support, &records, false)?,
                provisional
            );
            assert_eq!(support.submitted(), submissions);
            support.after_close(move || publish.set(true));
            assert!(!published.get());
            crate::support_bracket::mutation::write(&path, b"changed after final request").unwrap();
            Ok(provisional)
        },
    );
    let expected = NotationAdapterFault::Integrity(SupportIntegrityFault::DigestMismatch {
        file: path.clone(),
        expected: crate::hex(&Sha256::digest(&bytes)),
        actual: crate::hex(&Sha256::digest(b"changed after final request")),
    });
    assert_eq!(support.closing_hash(), Some(Err(expected.clone())));
    let NotationRenderError::Adapter(error) = result.unwrap_err() else {
        panic!("adapter failure");
    };
    exact_adapter(error, expected);
    assert!(!published.get());
    crate::support_bracket::mutation::write(&path, &bytes).unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let before = support.submitted();
    sweep::prepared(None, &catalogue, &support, &records, false).unwrap();
    assert!(
        support.submitted() > before,
        "failed close published memo evidence"
    );
    let before = support.submitted();
    sweep::prepared(None, &catalogue, &support, &records, false).unwrap();
    assert_eq!(support.submitted(), before);
}

#[test]
fn support_required_telemetry_failures_preserve_values_and_original_errors() {
    let support = prepared();
    let script = r#"
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { realm, render } = require(process.argv[1]);
const mode = process.argv[2];
const counts = { stat: 0, open: 0, write: 0, close: 0 };
const chunks = [];
process.env.FTOO_GATE_TELEMETRY = '/measurement-fixture';
fs.statSync = () => {
  counts.stat++;
  if (mode === 'stat') throw new Error('stat failure');
  return { isDirectory: () => mode !== 'not-directory' };
};
fs.openSync = () => {
  counts.open++;
  if (mode === 'open') throw new Error('open failure');
  return 42;
};
const write = fs.writeSync;
fs.writeSync = (fd, bytes, at, length) => {
  if (fd !== 42) return write(fd, bytes, at, length);
  counts.write++;
  if (mode === 'write' || mode === 'close') throw new Error('write failure');
  if (mode === 'zero') return 0;
  const n = Math.min(length, 7);
  chunks.push(Buffer.from(bytes.subarray(at, at + n)));
  return n;
};
fs.closeSync = fd => {
  assert.equal(fd, 42);
  counts.close++;
  if (mode === 'close') throw new Error('close failure');
};
assert.throws(() => realm('throw new Error("original realm error")'),
  { message: 'original realm error' });
const katex = realm(`
class ParseError extends Error {}
module.exports = { ParseError, renderToString(source) {
  if (source === 'parse') throw new ParseError('original parse error');
  if (source === 'setup') throw new Error('original setup error');
  return 'original markup';
}};
`);
assert.deepEqual(render(katex, 'valid'), [0, 'original markup']);
assert.deepEqual(render(katex, 'parse'), [2, 'original parse error']);
assert.deepEqual(render(katex, 'setup'), [3, 'original setup error']);
assert.equal(counts.stat, 1);
assert.equal(counts.open, ['stat', 'not-directory'].includes(mode) ? 0 : 1);
if (mode === 'control') {
  assert.ok(counts.write > 5);
  assert.equal(counts.close, 0);
  const records = Buffer.concat(chunks).toString('utf8').trimEnd().split('\n').map(JSON.parse);
  assert.deepEqual(records.map(r => r.phase), [
    'notation.realm_evaluation', 'notation.realm_evaluation',
    'notation.expression_evaluation', 'notation.expression_evaluation',
    'notation.expression_evaluation']);
  for (const r of records) {
    assert.equal(r.pid, process.pid);
    assert.equal(r.members, 0);
    assert.equal(r.bytes, 0);
    assert.ok(Number.isSafeInteger(r.inclusive_ns) && r.inclusive_ns >= 0);
  }
} else {
  const attempted = ['write', 'zero', 'close'].includes(mode) ? 1 : 0;
  assert.equal(counts.write, attempted);
  assert.equal(counts.close, attempted);
  assert.deepEqual(chunks, []);
}
process.stdout.write('values and original errors preserved\n');
"#;
    let outputs = support
        .scope(
            &support::repository().join("tools/notation/check.cjs"),
            || {
                let mut outputs = vec![];
                for mode in ["stat", "not-directory", "open", "write", "zero", "close"] {
                    for mode in [mode, "control"] {
                        support.observe()?;
                        let _consumer = crate::support_bracket::consumer_started();
                        let output = std::process::Command::new(&support.runtime)
                            .arg("-e")
                            .arg(script)
                            .arg(support::repository().join("tools/notation/check.cjs"))
                            .arg(mode)
                            .env_remove("NODE_PATH")
                            .env_remove("NODE_OPTIONS")
                            .output()
                            .unwrap();
                        crate::telemetry::counter("notation.process_starts", 1);
                        support.observe()?;
                        outputs.push((mode, output));
                    }
                }
                Ok::<_, NotationAdapterFault>(outputs)
            },
        )
        .unwrap();
    for (mode, output) in outputs {
        assert_eq!(output.status.code(), Some(0), "{mode}: {output:?}");
        assert_eq!(output.stderr, b"", "{mode}");
        assert_eq!(output.stdout, b"values and original errors preserved\n");
    }
}

#[test]
fn support_required_scoped_session_matches_modes_and_reuses_identical_requests() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let prepared = prepare_notation(&catalogue).unwrap();
    let support = &prepared.support;
    let source = "x+1";
    let controls = [
        katex::invoke(support, Some(source)).unwrap(),
        katex::invoke_display(support, source).unwrap(),
        katex::invoke_mathml(support, source).unwrap(),
        katex::invoke_mathml_display(support, source).unwrap(),
    ];
    let before = support.submitted();
    prepared
        .with_support_scope(|| {
            for (mode, expected) in controls.iter().enumerate() {
                let actual = match mode {
                    0 => katex::invoke(support, Some(source)),
                    1 => katex::invoke_display(support, source),
                    2 => katex::invoke_mathml(support, source),
                    _ => katex::invoke_mathml_display(support, source),
                }?;
                assert_eq!(&actual, expected);
            }
            assert_eq!(katex::invoke(support, Some(source))?, controls[0]);
            assert_eq!(katex::invoke_mathml(support, source)?, controls[2]);
            assert!(katex::invoke(support, Some(r"\gdef\FixtureMacro{x}\FixtureMacro"))?.is_ok());
            assert!(katex::invoke(support, Some(r"\FixtureMacro"))?.is_err());
            Ok::<(), NotationAdapterFault>(())
        })
        .unwrap();
    assert_eq!(support.submitted() - before, 6);
}

#[test]
fn support_required_scoped_session_refuses_mid_scope_support_mutation() {
    let fixture = Fixture::new();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let mut prepared = prepare_notation(&catalogue).unwrap();
    prepared.support = std::rc::Rc::new(fixture.support());
    let path = prepared.support.entry.clone();
    let original = fs::read(&path).unwrap();
    let mut changed = original.clone();
    changed.push(b'\n');
    let result = prepared.with_support_scope(|| {
        let _ = katex::invoke(&prepared.support, Some("x"))?;
        crate::support_bracket::mutation::write(&path, &changed).unwrap();
        let refusal = katex::invoke(&prepared.support, Some("x"));
        crate::support_bracket::mutation::write(&path, &original).unwrap();
        assert!(matches!(
            refusal,
            Err(NotationAdapterFault::SupportChanged { .. })
        ));
        Ok::<(), NotationAdapterFault>(())
    });
    assert!(matches!(
        result,
        Err(NotationAdapterFault::SupportChanged { .. })
    ));
    prepared.support.check().unwrap();
}

#[test]
fn support_required_batch_matches_single_expression_markup_errors_and_isolation() {
    let support = prepared();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let records = render::declarations(None, &catalogue).unwrap();
    let declarations: String = records
        .iter()
        .filter(|record| !record.inherited)
        .map(|r| r.source.as_str())
        .collect();
    let mut sources: Vec<String> = vec![
        "x".into(),
        "{x".into(),
        "α".into(),
        "x^1^2".into(),
        "x".into(),
        r"\gdef\FixtureMacro{x}\FixtureMacro".into(),
        r"\FixtureMacro".into(),
        "x".into(),
        format!("\\newcommand{{\\FtooQCoefficientOne}}[0]{{x}}{declarations}"),
        format!("{declarations}\\FtooQCoefficientOne{{}}"),
    ];
    for record in &records {
        sources.push(record.source.clone());
    }
    let (controls, results, observed, restored) = support
        .scope(
            &support::repository().join("tools/notation/check.cjs"),
            || {
                retained_sweep_controls(&support);
                let controls = sources
                    .iter()
                    .map(|source| katex::invoke(&support, Some(source)))
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                let mut observed = vec![];
                let results = katex::batch(&support, &sources, |index, result| {
                    observed.push((index, result.clone()));
                })?;
                let restored = katex::batch(&support, &["x".into()], |_, _| {})?;
                Ok::<_, NotationAdapterFault>((controls, results, observed, restored))
            },
        )
        .unwrap();
    assert_eq!(
        observed,
        controls.iter().cloned().enumerate().collect::<Vec<_>>()
    );
    assert_eq!(
        results,
        controls
            .into_iter()
            .map(|result| result.map(|_| ()))
            .collect::<Vec<_>>()
    );
    assert_eq!(restored, vec![Ok(())]);

    let first = sweep::prepared(None, &catalogue, &support, &records, false).unwrap();
    let warm = sweep::prepared(None, &catalogue, &support, &records, false).unwrap();
    assert_eq!(first.0, declarations);
    assert_eq!(warm.0, declarations);
    {
        assert_eq!(warm.1.len(), first.1.len());
        for (actual, expected) in warm.1.iter().zip(&first.1) {
            assert_eq!(
                (
                    actual.owner(),
                    actual.case(),
                    actual.macro_source(),
                    actual.unicode_source()
                ),
                (
                    expected.owner(),
                    expected.case(),
                    expected.macro_source(),
                    expected.unicode_source()
                )
            );
        }
    }
}

#[test]
fn support_required_parse_error_constructor_belongs_to_the_request_realm() {
    let support = prepared();
    let script = r"
const fs = require('node:fs');
const { realm, render } = require(process.argv[1]);
const distribution = fs.readFileSync(process.argv[2], 'utf8');
const own = realm(distribution);
const foreign = realm(distribution);
for (const error of [new own.ParseError('fixture'), new foreign.ParseError('fixture'), new Error('fixture')]) {
  own.renderToString = () => { throw error; };
  process.stdout.write(JSON.stringify(render(own, 'x')) + '\n');
}
const source = 'globalThis.count = (globalThis.count || 0) + 1; module.exports = { renderToString: () => String(globalThis.count) };';
process.stdout.write(render(realm(source), 'x')[1] + render(realm(source), 'x')[1] + '\n');
process.stdout.write(String(render(realm(distribution), 'x')[0]) + '\n');
";
    let output = support
        .scope(
            &support::repository().join("tools/notation/check.cjs"),
            || {
                support.observe()?;
                let _consumer = crate::support_bracket::consumer_started();
                let output = std::process::Command::new(&support.runtime)
                    .arg("-e")
                    .arg(script)
                    .arg(support::repository().join("tools/notation/check.cjs"))
                    .arg(&support.entry)
                    .env_remove("NODE_PATH")
                    .env_remove("NODE_OPTIONS")
                    .output()
                    .unwrap();
                crate::telemetry::counter("notation.process_starts", 1);
                support.observe()?;
                Ok::<_, NotationAdapterFault>(output)
            },
        )
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, b"");
    assert_eq!(output.stdout, b"[2,\"KaTeX parse error: fixture\"]\n[3,\"KaTeX parse error: fixture\"]\n[3,\"fixture\"]\n11\n0\n");
}

#[test]
fn support_required_warm_sweep_still_checks_changed_and_restored_package_bytes() {
    use sha2::{Digest, Sha256};
    let fixture = Fixture::new();
    let support = fixture.support();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let records = render::declarations(None, &catalogue).unwrap();
    let original = sweep::prepared(None, &catalogue, &support, &records, false).unwrap();
    let path = support.entry.clone();
    let bytes = fs::read(&path).unwrap();
    let mut altered = bytes.clone();
    altered.push(b'\n');
    let expected = NotationAdapterFault::Integrity(SupportIntegrityFault::DigestMismatch {
        file: path.clone(),
        expected: crate::hex(&Sha256::digest(&bytes)),
        actual: crate::hex(&Sha256::digest(&altered)),
    });
    crate::support_bracket::mutation::write(&path, &altered).unwrap();
    assert_eq!(fs::read(&path).unwrap(), altered);
    let error = sweep::prepared(None, &catalogue, &support, &records, false).unwrap_err();
    assert_eq!(error, NotationRenderError::Adapter(expected.clone()));
    assert_eq!(
        error.to_string(),
        format!("{:?}", NotationRenderError::Adapter(expected))
    );
    crate::support_bracket::mutation::write(&path, &bytes).unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    support.check().unwrap();
    let restored = sweep::prepared(None, &catalogue, &support, &records, false).unwrap();
    assert_eq!(original, restored);
}

#[test]
fn support_required_batch_protocol_post_request_full_hash_refuses_mutation_and_rereads_restoration()
{
    use sha2::{Digest, Sha256};
    let fixture = Fixture::new();
    let support = fixture.support();
    let bytes = fs::read(&support.entry).unwrap();
    let mut changed = bytes.clone();
    changed.push(b'\n');
    let expected = NotationAdapterFault::Integrity(SupportIntegrityFault::DigestMismatch {
        file: support.entry.clone(),
        expected: crate::hex(&Sha256::digest(&bytes)),
        actual: crate::hex(&Sha256::digest(&changed)),
    });
    let before = observed_identity(&support.entry);
    let mut after = None;
    let result = katex::batch(&support, &["x".into(), "y".into()], |index, _| {
        assert_eq!(index, 0);
        crate::support_bracket::mutation::write(&support.entry, &changed).unwrap();
        assert_eq!(fs::read(&support.entry).unwrap(), changed);
        after = Some(observed_identity(&support.entry));
    });
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::SupportChanged {
            member: support.entry.to_string_lossy().into_owned(),
            expected: before,
            actual: after,
        },
    );
    assert_eq!(support.closing_hash(), Some(Err(expected)));
    crate::support_bracket::mutation::write(&support.entry, &bytes).unwrap();
    assert_eq!(fs::read(&support.entry).unwrap(), bytes);
    support.check().unwrap();
    assert_eq!(
        katex::batch(&support, &["x".into(), "y".into()], |_, _| {}).unwrap(),
        vec![Ok(()), Ok(())]
    );
}

#[test]
fn support_required_batch_chunks_preserve_global_order() {
    let fixture = Fixture::new();
    let support = fixture.support();
    let sources = vec!["x".to_owned(); katex::BATCH_LIMIT + 1];
    let mut seen = Vec::new();
    let outcomes = katex::batch_chunks(&support, &sources, |index, result| {
        assert!(result.is_ok());
        seen.push(index);
    })
    .unwrap();
    assert_eq!(seen, (0..sources.len()).collect::<Vec<_>>());
    assert_eq!(outcomes, vec![Ok(()); sources.len()]);
}

#[test]
fn support_required_batch_chunks_report_later_child_fault() {
    let fixture = Fixture::new();
    let support = fixture.support();
    let adapter = support.root.join("tmp/chunk-fault.cjs");
    crate::support_bracket::mutation::write(
        &adapter,
        r"const fs = require('node:fs');
fs.writeSync(1, '22.16.0\n0.19.1\n');
function read(n) {
  const b = Buffer.alloc(n); let at = 0;
  while (at < n) { const got = fs.readSync(0, b, at, n - at, null); if (!got) return null; at += got; }
  return b;
}
for (;;) {
  const head = read(12); if (!head) break;
  const body = read(head.readUInt32BE(8)); if (!body) break;
  if (body.toString() === 'fault') process.exit(9);
  const payload = Buffer.from('<math/>');
  const reply = Buffer.alloc(17); head.copy(reply, 0, 0, 8);
  reply[8] = 0; reply.writeBigUInt64BE(BigInt(payload.length), 9);
  fs.writeSync(1, reply); fs.writeSync(1, payload);
}",
    )
    .unwrap();
    let mut sources = vec!["x".to_owned(); katex::BATCH_LIMIT + 1];
    sources[katex::BATCH_LIMIT] = "fault".to_owned();
    let mut seen = Vec::new();
    let error = katex::batch_chunks_with_adapter(&support, &adapter, &sources, |index, _| {
        seen.push(index);
    })
    .unwrap_err();
    assert!(matches!(
        error,
        NotationAdapterFault::Protocol {
            reason: ProtocolReason::BatchFrame {
                index: 0,
                reason: BatchReason::UnexpectedEof
            },
            ..
        }
    ));
    assert_eq!(seen, (0..katex::BATCH_LIMIT).collect::<Vec<_>>());
    assert_eq!(
        fs::read_dir(support.root.join("tmp/brackets"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn support_required_batch_chunks_detect_callback_mutation() {
    let fixture = Fixture::new();
    let support = fixture.support();
    let adapter = support::repository().join("tools/notation/check.cjs");
    let bytes = fs::read(&support.entry).unwrap();
    let mut changed = bytes.clone();
    changed.push(b'\n');
    let error = katex::batch_chunks_with_adapter(&support, &adapter, &["x".to_owned()], |_, _| {
        crate::support_bracket::mutation::write(&support.entry, &changed).unwrap();
    })
    .unwrap_err();
    assert!(
        matches!(error, NotationAdapterFault::Integrity(SupportIntegrityFault::DigestMismatch { file, .. }) if file == support.entry)
    );
    crate::support_bracket::mutation::write(&support.entry, &bytes).unwrap();
    support.check().unwrap();
}

#[test]
fn support_required_batch_protocol_frames_keep_full_streams_and_restore_a_valid_control() {
    fn frame(index: u64, status: u8, payload: &[u8]) -> Vec<u8> {
        let mut bytes = index.to_be_bytes().to_vec();
        bytes.push(status);
        bytes.extend_from_slice(&(payload.len() as u64).to_be_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }
    fn script(stdout: &[u8], stderr: &[u8]) -> String {
        format!(
            "const fs = require('node:fs'); const timer = setInterval(() => {{}}, 1000); process.stdin.on('end', () => clearInterval(timer)); process.stdin.resume(); process.stderr.write(Buffer.from({})); const bytes = Buffer.from({}); let at = 0; while (at < bytes.length) {{ at += fs.writeSync(1, bytes, at, bytes.length - at); }} fs.closeSync(1);",
            serde_json::to_string(stderr).unwrap(),
            serde_json::to_string(stdout).unwrap()
        )
    }
    let fixture = Fixture::new();
    let support = fixture.support();
    let adapter = support.root.join("tmp/protocol.cjs");
    let handshake = b"22.16.0\n0.19.1\n";
    let mut valid = handshake.to_vec();
    valid.extend(frame(0, 0, b"<math>x</math>"));
    let mut cases = vec![];
    for count in 0..17 {
        let mut raw = handshake.to_vec();
        raw.extend_from_slice(&frame(0, 0, b"x")[..count]);
        cases.push((
            raw,
            ProtocolReason::BatchFrame {
                index: 0,
                reason: if count == 0 {
                    BatchReason::UnexpectedEof
                } else {
                    BatchReason::TruncatedHeader
                },
            },
        ));
    }
    for (bytes, reason) in [
        (
            frame(1, 0, b"<math/>"),
            ProtocolReason::BatchFrame {
                index: 0,
                reason: BatchReason::WrongIndex {
                    expected: 0,
                    actual: 1,
                },
            },
        ),
        (
            frame(0, 1, b""),
            ProtocolReason::BatchFrame {
                index: 0,
                reason: BatchReason::UnknownStatus { value: 1 },
            },
        ),
        (frame(0, 0, b""), ProtocolReason::EmptyOutput),
        (frame(0, 0, b"plain"), ProtocolReason::MissingMathml),
        (frame(0, 0, &[255]), ProtocolReason::InvalidUtf8),
        (
            frame(0, 0, "\u{feff}<math/>".as_bytes()),
            ProtocolReason::InvalidUtf8,
        ),
        (
            frame(0, 3, b"adapter failure"),
            ProtocolReason::SetupFailure,
        ),
        (
            frame(0, 0, b"123")[..18].to_vec(),
            ProtocolReason::BatchFrame {
                index: 0,
                reason: BatchReason::TruncatedPayload,
            },
        ),
    ] {
        let mut raw = handshake.to_vec();
        raw.extend(bytes);
        cases.push((raw, reason));
    }
    cases.push((
        b"22.16.0\nmalformed\n".to_vec(),
        ProtocolReason::InvalidVersionResponse,
    ));
    cases.push((
        b"22.16.0\n".to_vec(),
        ProtocolReason::InvalidVersionResponse,
    ));
    cases.push((
        [handshake.as_slice(), b"1.2.3\n", &frame(0, 0, b"<math/>")].concat(),
        ProtocolReason::InvalidVersionResponse,
    ));
    cases.push((
        [valid.as_slice(), &frame(0, 0, b"<math/>")].concat(),
        ProtocolReason::UnexpectedStatus,
    ));
    cases.push((
        [valid.as_slice(), &[0; 5]].concat(),
        ProtocolReason::BatchFrame {
            index: 1,
            reason: BatchReason::TruncatedHeader,
        },
    ));
    for (raw, reason) in cases {
        crate::support_bracket::mutation::write(
            &adapter,
            script(&raw, b"").replace("() => clearInterval(timer)", "() => {}"),
        )
        .unwrap();
        exact_adapter(
            katex::batch_with_adapter(&support, &adapter, &["x".into()], |_, _| {}).unwrap_err(),
            NotationAdapterFault::Protocol {
                status: None,
                stdout: raw,
                stderr: vec![],
                reason,
            },
        );
        let restored = script(&valid, b"");
        crate::support_bracket::mutation::write(&adapter, &restored).unwrap();
        assert_eq!(fs::read(&adapter).unwrap(), restored.as_bytes());
        assert_eq!(
            katex::batch_with_adapter(&support, &adapter, &["x".into()], |_, _| {}).unwrap(),
            vec![Ok(())]
        );
    }
    let stderr = vec![b'e'; 131_072];
    crate::support_bracket::mutation::write(&adapter, script(&valid, &stderr)).unwrap();
    exact_adapter(
        katex::batch_with_adapter(&support, &adapter, &["x".into()], |_, _| {}).unwrap_err(),
        NotationAdapterFault::Protocol {
            status: Some(0),
            stdout: valid.clone(),
            stderr,
            reason: ProtocolReason::UnexpectedStderr,
        },
    );
    let restored = script(&valid, b"");
    crate::support_bracket::mutation::write(&adapter, &restored).unwrap();
    assert_eq!(fs::read(&adapter).unwrap(), restored.as_bytes());
    assert_eq!(
        katex::batch_with_adapter(&support, &adapter, &["x".into()], |_, _| {}).unwrap(),
        vec![Ok(())]
    );
    let large = format!("<math>{}</math>", "x".repeat(1_048_576));
    let framed = [handshake.as_slice(), &frame(0, 0, large.as_bytes())].concat();
    crate::support_bracket::mutation::write(&adapter, script(&framed, b"")).unwrap();
    let mut observed = vec![];
    assert_eq!(
        katex::batch_with_adapter(&support, &adapter, &["x".into()], |index, result| {
            observed.push((index, result.clone()));
        })
        .unwrap(),
        vec![Ok(())]
    );
    assert_eq!(observed, vec![(0, Ok(large))]);
    crate::support_bracket::mutation::write(&adapter, &restored).unwrap();
    assert_eq!(fs::read(&adapter).unwrap(), restored.as_bytes());
    assert_eq!(
        katex::batch_with_adapter(&support, &adapter, &["x".into()], |_, _| {}).unwrap(),
        vec![Ok(())]
    );
    let before = script(&valid, b"")
        .replace("() => clearInterval(timer)", "() => {}")
        .into_bytes();
    let mut after = before.clone();
    after.push(b'\n');
    crate::support_bracket::mutation::write(&adapter, &before).unwrap();
    let before_identity = observed_identity(&adapter);
    let mut after_identity = None;
    let result = katex::batch_with_adapter(&support, &adapter, &["x".into()], |_, _| {
        crate::support_bracket::mutation::write(&adapter, &after).unwrap();
        assert_eq!(fs::read(&adapter).unwrap(), after);
        after_identity = Some(observed_identity(&adapter));
    });
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::SupportChanged {
            member: adapter.to_string_lossy().into_owned(),
            expected: before_identity,
            actual: after_identity,
        },
    );
    crate::support_bracket::mutation::write(&adapter, &restored).unwrap();
    assert_eq!(fs::read(&adapter).unwrap(), restored.as_bytes());
    assert_eq!(
        katex::batch_with_adapter(&support, &adapter, &["x".into()], |_, _| {}).unwrap(),
        vec![Ok(())]
    );
}

#[test]
#[allow(clippy::too_many_lines)] // Complete protocol limits and restoration share one bracket.
fn support_required_batch_protocol_request_boundaries_and_utf8_restore() {
    use std::io::{Read, Write};
    use std::process::{Child, ChildStdout, Command, Stdio};
    use std::result::Result;
    type Evidence = Vec<(Vec<u8>, Vec<u8>)>;
    fn start(
        support: &support::Support,
        entry: &Path,
        evidence: &mut Evidence,
    ) -> Result<(katex::ChildGuard, ChildStdout), NotationAdapterFault> {
        support.observe()?;
        let _consumer = crate::support_bracket::consumer_started();
        let mut child = katex::ChildGuard(
            Command::new(&support.runtime)
                .arg(support::repository().join("tools/notation/check.cjs"))
                .arg("--batch")
                .arg(entry)
                .env_remove("NODE_PATH")
                .env_remove("NODE_OPTIONS")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        crate::telemetry::counter("notation.process_starts", 1);
        crate::telemetry::counter("notation.version_probes", 1);
        let mut stdout = child.stdout.take().unwrap();
        let expected = b"22.16.0\n0.19.1\n";
        let mut handshake = vec![0; expected.len()];
        stdout.read_exact(&mut handshake).unwrap();
        evidence.push((handshake, expected.to_vec()));
        support.observe()?;
        Ok((child, stdout))
    }
    fn request(
        support: &support::Support,
        child: &mut Child,
        index: u64,
        bytes: &[u8],
    ) -> Result<(), NotationAdapterFault> {
        support.observe()?;
        crate::telemetry::counter("notation.logical_requests", 1);
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(&index.to_be_bytes()).unwrap();
        stdin
            .write_all(&u32::try_from(bytes.len()).unwrap().to_be_bytes())
            .unwrap();
        stdin.write_all(bytes).unwrap();
        stdin.flush().unwrap();
        crate::telemetry::counter("notation.submitted_requests", 1);
        Ok(())
    }
    fn response(
        support: &support::Support,
        evidence: &mut Evidence,
        stdout: &mut ChildStdout,
        index: u64,
        status: u8,
        expected: &[u8],
    ) -> Result<(), NotationAdapterFault> {
        let mut header = [0; 17];
        stdout.read_exact(&mut header).unwrap();
        let mut wanted = index.to_be_bytes().to_vec();
        wanted.push(status);
        wanted.extend_from_slice(&(expected.len() as u64).to_be_bytes());
        let length = usize::try_from(u64::from_be_bytes(header[9..].try_into().unwrap())).unwrap();
        let mut payload = vec![0; length];
        stdout.read_exact(&mut payload).unwrap();
        evidence.push((header.to_vec(), wanted));
        evidence.push((payload, expected.to_vec()));
        support.observe()?;
        Ok(())
    }
    fn end(
        support: &support::Support,
        evidence: &mut Evidence,
        statuses: &mut Vec<(Option<i32>, i32)>,
        mut child: katex::ChildGuard,
        mut stdout: ChildStdout,
        status: i32,
        stderr: &[u8],
    ) -> Result<(), NotationAdapterFault> {
        support.observe()?;
        drop(child.stdin.take());
        let mut rest = vec![];
        stdout.read_to_end(&mut rest).unwrap();
        let mut errors = vec![];
        child
            .stderr
            .take()
            .unwrap()
            .read_to_end(&mut errors)
            .unwrap();
        statuses.push((child.wait().unwrap().code(), status));
        evidence.push((errors, stderr.to_vec()));
        evidence.push((rest, vec![]));
        support.observe()?;
        Ok(())
    }
    let fixture = Fixture::new();
    let support = fixture.support();
    let entry = support.root.join("tmp/distribution.js");
    crate::support_bracket::mutation::write(&entry, "module.exports = { version: '0.19.1', ParseError: class extends Error {}, renderToString: () => { globalThis.seen = (globalThis.seen || 0) + 1; return '<math>' + globalThis.seen + '</math>'; } };").unwrap();
    let (evidence, statuses) = support
        .scope_with_inputs(
            &support::repository().join("tools/notation/check.cjs"),
            std::slice::from_ref(&entry),
            || {
                let mut evidence = vec![];
                let mut statuses = vec![];
                for excess in [true, false] {
                    let (mut child, mut stdout) = start(&support, &entry, &mut evidence)?;
                    for index in 0..4096_u64 {
                        let bytes = match index {
                            0 => vec![255],
                            1 => vec![239, 187, 191],
                            2 => vec![b'x'; 262_144],
                            _ => vec![b'x'],
                        };
                        request(&support, &mut child, index, &bytes)?;
                        match index {
                            0 => response(
                                &support,
                                &mut evidence,
                                &mut stdout,
                                index,
                                3,
                                b"The encoded data was not valid for encoding utf-8",
                            ),
                            1 => response(
                                &support,
                                &mut evidence,
                                &mut stdout,
                                index,
                                3,
                                b"input BOM",
                            ),
                            _ => response(
                                &support,
                                &mut evidence,
                                &mut stdout,
                                index,
                                0,
                                b"<math>1</math>",
                            ),
                        }?;
                    }
                    if excess {
                        support.observe()?;
                        let stdin = child.stdin.as_mut().unwrap();
                        stdin.write_all(&4096_u64.to_be_bytes()).unwrap();
                        stdin.write_all(&0_u32.to_be_bytes()).unwrap();
                        end(
                            &support,
                            &mut evidence,
                            &mut statuses,
                            child,
                            stdout,
                            3,
                            b"batch request limit exceeded: maximum 4096, actual 4097",
                        )?;
                    } else {
                        end(
                            &support,
                            &mut evidence,
                            &mut statuses,
                            child,
                            stdout,
                            0,
                            b"",
                        )?;
                    }
                }
                for (bytes, stderr) in [
                    (vec![0], b"partial batch frame".as_slice()),
                    (
                        [
                            0_u64.to_be_bytes().as_slice(),
                            2_u32.to_be_bytes().as_slice(),
                            b"x",
                        ]
                        .concat(),
                        b"partial batch frame".as_slice(),
                    ),
                    (
                        [
                            1_u64.to_be_bytes().as_slice(),
                            0_u32.to_be_bytes().as_slice(),
                        ]
                        .concat(),
                        b"batch request index mismatch".as_slice(),
                    ),
                    (
                        [
                            0_u64.to_be_bytes().as_slice(),
                            262_145_u32.to_be_bytes().as_slice(),
                        ]
                        .concat(),
                        b"expression input limit exceeded".as_slice(),
                    ),
                ] {
                    let (mut child, stdout) = start(&support, &entry, &mut evidence)?;
                    support.observe()?;
                    child.stdin.as_mut().unwrap().write_all(&bytes).unwrap();
                    end(
                        &support,
                        &mut evidence,
                        &mut statuses,
                        child,
                        stdout,
                        3,
                        stderr,
                    )?;
                    let (mut child, mut stdout) = start(&support, &entry, &mut evidence)?;
                    request(&support, &mut child, 0, b"x")?;
                    response(
                        &support,
                        &mut evidence,
                        &mut stdout,
                        0,
                        0,
                        b"<math>1</math>",
                    )?;
                    end(
                        &support,
                        &mut evidence,
                        &mut statuses,
                        child,
                        stdout,
                        0,
                        b"",
                    )?;
                }
                Ok::<_, NotationAdapterFault>((evidence, statuses))
            },
        )
        .unwrap();
    assert_eq!(statuses.len(), 10);
    assert_eq!(evidence.len(), 16_422);
    for (actual, expected) in evidence {
        assert_eq!(actual, expected);
    }
    for (actual, expected) in statuses {
        assert_eq!(actual, Some(expected));
    }
}
struct Fixture {
    root: PathBuf,
    _serial: std::sync::MutexGuard<'static, ()>,
}
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
        fn copy_tree(from: &Path, to: &Path) {
            fs::create_dir_all(to).unwrap();
            for entry in fs::read_dir(from).unwrap() {
                let entry = entry.unwrap();
                let destination = to.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copy_tree(&entry.path(), &destination);
                } else if entry.file_type().unwrap().is_file() {
                    fs::copy(entry.path(), destination).unwrap();
                }
            }
        }
        let serial = SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let original = prepared();
        fs::create_dir_all(original.root.join("tmp/brackets")).unwrap();
        let fixtures = original.root.join("tmp/fixtures");
        fs::create_dir_all(&fixtures).unwrap();
        original.check().unwrap();
        let root = fixtures.join(format!(
            "notation-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("tmp")).unwrap();
        copy_tree(&original.root.join("packages"), &root.join("packages"));
        fs::create_dir_all(root.join("runtime/bin")).unwrap();
        fs::copy(&original.runtime, root.join("runtime/bin/node")).unwrap();
        Self {
            root,
            _serial: serial,
        }
    }
    fn support(&self) -> support::Support {
        support::resolve(Some(&self.root)).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn support_configuration_and_protocol_are_exact() {
    for (value, reason) in [
        (None, SupportReason::Missing),
        (Some(PathBuf::from("relative")), SupportReason::Relative),
        (
            Some(support::repository()),
            SupportReason::RepositoryOverlap,
        ),
        (
            Some(support::repository().parent().unwrap().to_path_buf()),
            SupportReason::RepositoryOverlap,
        ),
    ] {
        exact_adapter(
            support::resolve(value.as_deref()).unwrap_err(),
            NotationAdapterFault::SupportConfiguration { value, reason },
        );
    }
    for (status, stdout, stderr, version, reason) in [
        (0, vec![255], vec![], false, ProtocolReason::InvalidUtf8),
        (
            0,
            "\u{feff}<math>".as_bytes().to_vec(),
            vec![],
            false,
            ProtocolReason::InvalidUtf8,
        ),
        (
            3 << 8,
            vec![],
            b"setup".to_vec(),
            false,
            ProtocolReason::SetupFailure,
        ),
        (9, vec![], vec![], false, ProtocolReason::UnexpectedStatus),
        (
            7 << 8,
            vec![],
            vec![],
            false,
            ProtocolReason::UnexpectedStatus,
        ),
        (
            0,
            b"<math>".to_vec(),
            b"warning".to_vec(),
            false,
            ProtocolReason::UnexpectedStderr,
        ),
        (0, vec![], vec![], false, ProtocolReason::EmptyOutput),
        (
            0,
            b"<html>".to_vec(),
            vec![],
            false,
            ProtocolReason::MissingMathml,
        ),
        (
            0,
            b"22.16.0\n0.19.1".to_vec(),
            vec![],
            true,
            ProtocolReason::InvalidVersionResponse,
        ),
        (
            0,
            b"22.16.0\n0.19.1\nextra\n".to_vec(),
            vec![],
            true,
            ProtocolReason::InvalidVersionResponse,
        ),
        (
            0,
            b"v22.16.0\n0.19.1\n".to_vec(),
            vec![],
            true,
            ProtocolReason::InvalidVersionResponse,
        ),
    ] {
        exact_adapter(
            katex::classify(output(status, &stdout, &stderr), version).unwrap_err(),
            NotationAdapterFault::Protocol {
                status: if status == 9 { None } else { Some(status >> 8) },
                stdout,
                stderr,
                reason,
            },
        );
    }
    for (bytes, component, expected, actual) in [
        (
            "22.15.0\n0.19.1\n",
            AdapterComponent::Runtime,
            "22.16.0",
            "22.15.0",
        ),
        (
            "22.16.0\n0.19.0\n",
            AdapterComponent::KaTeX,
            "0.19.1",
            "0.19.0",
        ),
    ] {
        exact_adapter(
            katex::classify(output(0, bytes.as_bytes(), &[]), true).unwrap_err(),
            NotationAdapterFault::VersionMismatch {
                component,
                expected: expected.into(),
                actual: actual.into(),
            },
        );
    }
    assert_eq!(
        katex::classify(output(0, b"22.16.0\n0.19.1\n", &[]), true).unwrap(),
        Ok("22.16.0\n0.19.1\n".into())
    );
    assert_eq!(
        katex::classify(output(512, b"complete parse error", &[]), false).unwrap(),
        Err("complete parse error".into())
    );
}

#[test]
fn strict_metadata_bytes_and_limits() {
    use SupportMetadataReason as R;
    let file = Path::new("metadata.json");
    for (bytes, path, reason) in [
        (
            vec![b' ', 255],
            "$",
            R::InvalidUtf8 {
                offset: 1,
                error_len: Some(1),
            },
        ),
        ("\u{feff}{}".as_bytes().to_vec(), "$", R::Bom),
        (
            br#"{"a":1,"\u0061":2}"#.to_vec(),
            "$",
            R::DuplicateKey { key: "a".into() },
        ),
        (
            br#"{"a":{"b":0,"b":1}}"#.to_vec(),
            "$.a",
            R::DuplicateKey { key: "b".into() },
        ),
        (
            br#"{"a":[1.0]}"#.to_vec(),
            "$.a[0]",
            R::NonInteger {
                token: "1.0".into(),
            },
        ),
        (
            b"1e2".to_vec(),
            "$",
            R::NonInteger {
                token: "1e2".into(),
            },
        ),
        (
            b"{".to_vec(),
            "$",
            R::Syntax {
                message: "EOF while parsing an object at line 1 column 1".into(),
                line: 1,
                column: 1,
            },
        ),
        (
            vec![b' '; 1_048_577],
            "$",
            R::SizeLimit {
                limit: 1_048_576,
                actual: 1_048_577,
            },
        ),
        (
            format!("{}0{}", "[".repeat(129), "]".repeat(129)).into_bytes(),
            "$",
            R::DepthLimit {
                limit: 128,
                actual: 129,
            },
        ),
    ] {
        exact_integrity(
            support::parse(file, &bytes).unwrap_err(),
            SupportIntegrityFault::Metadata {
                file: file.into(),
                path: path.into(),
                reason,
            },
        );
    }
    let mut boundary = vec![b' '; 1_048_575];
    boundary.push(b'0');
    assert_eq!(
        support::parse(file, &boundary).unwrap(),
        support::Value::Integer("0".into())
    );
    support::parse(
        file,
        format!("{}0{}", "[".repeat(128), "]".repeat(128)).as_bytes(),
    )
    .unwrap();
    assert_eq!(
        support::parse(file, br#"{"z":true,"a":[null,"x",-1]}"#).unwrap(),
        support::parse(file, br#"{ "a": [null, "x", -1], "z": true }"#).unwrap()
    );
}

#[test]
fn digest_schema_and_provenance_are_exact() {
    use SupportMetadataReason as R;
    let original: serde_json::Value = serde_json::from_slice(support::DIGESTS).unwrap();
    let file = PathBuf::from("tools/notation/support-digests.json");
    let mut fixtures = vec![];
    let mut v = original.clone();
    v["schema"] = 2.into();
    fixtures.push((
        v,
        "$.schema",
        R::InvalidValue {
            expected: "1".into(),
            actual: "2".into(),
        },
    ));
    let mut v = original.clone();
    v["schema"] = "1".into();
    fixtures.push((
        v,
        "$.schema",
        R::WrongType {
            expected: "integer".into(),
            actual: "string".into(),
        },
    ));
    let mut v = original.clone();
    v.as_object_mut().unwrap().remove("schema");
    fixtures.push((
        v,
        "$",
        R::MissingField {
            name: "schema".into(),
        },
    ));
    let mut v = original.clone();
    v["extra"] = true.into();
    fixtures.push((
        v,
        "$",
        R::UnknownField {
            name: "extra".into(),
        },
    ));
    let mut v = original.clone();
    v["packages"][0]["sha256"] = "ABC".into();
    fixtures.push((
        v,
        "$.packages[0].sha256",
        R::InvalidValue {
            expected: "64 lowercase hexadecimal characters".into(),
            actual: "ABC".into(),
        },
    ));
    for name in [
        "/absolute",
        "node_modules/katex/../escape",
        "node_modules/katex//empty",
        "node_modules/katex/./dot",
        "node_modules/katex/back\\slash",
        "node_modules/other/file",
    ] {
        let mut v = original.clone();
        v["packages"][0]["path"] = name.into();
        fixtures.push((
            v,
            "$.packages[0].path",
            R::InvalidValue {
                expected: "relative locked-package file path".into(),
                actual: name.into(),
            },
        ));
    }
    let mut v = original.clone();
    v["packages"][0]["extra"] = true.into();
    fixtures.push((
        v,
        "$.packages[0]",
        R::UnknownField {
            name: "extra".into(),
        },
    ));
    let mut v = original.clone();
    v["packages"][0].as_object_mut().unwrap().remove("sha256");
    fixtures.push((
        v,
        "$.packages[0]",
        R::MissingField {
            name: "sha256".into(),
        },
    ));
    let mut v = original.clone();
    v["packages"][1] = v["packages"][0].clone();
    fixtures.push((
        v,
        "$.packages[1]",
        R::DuplicateEntry {
            key: "node_modules/commander/LICENSE".into(),
        },
    ));
    let mut v = original.clone();
    let runtime = v["runtimes"][0].clone();
    v["runtimes"].as_array_mut().unwrap().push(runtime);
    fixtures.push((
        v,
        "$.runtimes[1]",
        R::DuplicateEntry {
            key: "linux-x64".into(),
        },
    ));
    let mut v = original.clone();
    v["runtimes"][0]["extra"] = true.into();
    fixtures.push((
        v,
        "$.runtimes[0]",
        R::UnknownField {
            name: "extra".into(),
        },
    ));
    let mut v = original.clone();
    v["runtimes"][0]
        .as_object_mut()
        .unwrap()
        .remove("executable-sha256");
    fixtures.push((
        v,
        "$.runtimes[0]",
        R::MissingField {
            name: "executable-sha256".into(),
        },
    ));
    for (value, path, reason) in fixtures {
        exact_integrity(
            support::inventory(&serde_json::to_vec(&value).unwrap()).unwrap_err(),
            SupportIntegrityFault::Metadata {
                file: file.clone(),
                path: path.into(),
                reason,
            },
        );
    }
    let inventory = support::inventory(support::DIGESTS).unwrap();
    assert_eq!(inventory.packages.len(), 237);
    assert_eq!(
        inventory.runtimes["linux-x64"],
        "8142d37c6f2f372ef040419e7a111a6baf17df89f8078d02447d6c639ae20c1d"
    );
    assert_eq!(
        original["runtimes"][0]["release-sha256"],
        "f4cb75bb036f0d0eddf6b79d9596df1aaab9ddccd6a20bf489be5abe9467e84e"
    );
    assert_eq!(
        original["runtimes"][0]["release-artifact"],
        "node-v22.16.0-linux-x64.tar.xz"
    );
}

#[test]
fn digest_path_byte_order_refuses_first_pair_and_restores() {
    let original: serde_json::Value = serde_json::from_slice(support::DIGESTS).unwrap();
    let admitted = support::inventory(support::DIGESTS).unwrap();
    for (from, to, previous, current) in [
        (
            135,
            137,
            "node_modules/katex/src/environments/cd.ts",
            "node_modules/katex/src/environments.ts",
        ),
        (
            149,
            196,
            "node_modules/katex/src/functions/verb.ts",
            "node_modules/katex/src/functions.ts",
        ),
    ] {
        let mut changed = original.clone();
        let records = changed["packages"].as_array_mut().unwrap();
        assert_eq!(records[from]["path"], current);
        let record = records.remove(from);
        records.insert(to, record);
        assert_eq!(records[to - 1]["path"], previous);
        exact_integrity(
            support::inventory(&serde_json::to_vec(&changed).unwrap()).unwrap_err(),
            SupportIntegrityFault::Metadata {
                file: PathBuf::from("tools/notation/support-digests.json"),
                path: format!("$.packages[{to}]"),
                reason: SupportMetadataReason::OutOfOrder {
                    previous: previous.into(),
                    current: current.into(),
                },
            },
        );
        let records = changed["packages"].as_array_mut().unwrap();
        let record = records.remove(to);
        records.insert(from, record);
        assert_eq!(changed, original);
        assert_eq!(
            support::inventory(&serde_json::to_vec(&changed).unwrap())
                .unwrap()
                .packages,
            admitted.packages
        );
    }
}

#[test]
fn support_required_every_invocation_rechecks_copies_hashes_and_postprocess_bytes() {
    let fixture = Fixture::new();
    let support = fixture.support();
    assert_eq!(
        katex::invoke(&support, None).unwrap(),
        Ok("22.16.0\n0.19.1\n".into())
    );
    assert!(
        katex::invoke(&support, Some("α"))
            .unwrap()
            .unwrap()
            .contains("<math")
    );
    for (name, copy, expected_bytes, length) in [
        (
            "package.json",
            SupportCopy::Manifest,
            support::MANIFEST,
            166,
        ),
        (
            "package-lock.json",
            SupportCopy::Lockfile,
            support::LOCK,
            1098,
        ),
    ] {
        let file = fixture.root.join("packages").join(name);
        let original = fs::read(&file).unwrap();
        assert_eq!(original, expected_bytes);
        assert_eq!(original.len(), length);
        let mut changed = original.clone();
        changed[0] ^= 1;
        crate::support_bracket::mutation::write(&file, &changed).unwrap();
        let actual = katex::invoke_with(&support, true, || {
            panic!("copy refusal must precede subprocess")
        });
        crate::support_bracket::mutation::write(&file, &original).unwrap();
        exact_adapter(
            actual.unwrap_err(),
            NotationAdapterFault::Integrity(SupportIntegrityFault::CopyMismatch {
                copy,
                external: file.clone(),
                committed: format!("tools/notation/{name}"),
                first_difference: 0,
                expected_length: length,
                actual_length: length,
            }),
        );
        support.check().unwrap();
        let mut changed = original.clone();
        changed.push(b' ');
        crate::support_bracket::mutation::write(&file, &changed).unwrap();
        let actual = support.check();
        crate::support_bracket::mutation::write(&file, &original).unwrap();
        exact_adapter(
            actual.unwrap_err(),
            NotationAdapterFault::Integrity(SupportIntegrityFault::CopyMismatch {
                copy,
                external: file,
                committed: format!("tools/notation/{name}"),
                first_difference: length,
                expected_length: length,
                actual_length: length + 1,
            }),
        );
        support.check().unwrap();
    }
    // These SHA-256 answers were measured independently with Python hashlib.
    for (name, expected, actual) in [
        (
            "packages/node_modules/katex/dist/katex.js",
            "8f4f4efac9e80863b0ef9946c004928ad3bd33bbbeabcc8531c605c82a1bb545",
            "093a5b28c31fecbc69b450d40a8be9479d1d9f14048a91c09037d57c887dafdd",
        ),
        (
            "packages/node_modules/katex/package.json",
            "b4f886cca569791ed1c44ccc02e40885163fe53d45251b00f0a5b584b925b9e6",
            "aeb7347a640f552fe64f37d084fd92035bb51131b0b3ab3d650fea5c24a4a1b4",
        ),
        (
            "packages/node_modules/commander/index.js",
            "732a09a62a766dabc012a5edc592c2f9866f1a2028763b9319e44ac0313e3225",
            "44df95a9dbd54acaa51c50267a512e5fc1c9f54ca04f06c7cb8a149628077ad5",
        ),
        (
            "runtime/bin/node",
            "8142d37c6f2f372ef040419e7a111a6baf17df89f8078d02447d6c639ae20c1d",
            "4cec40aecc844435f116dfd5f39bec2008d39ec854e19b010a728f2f33b9daa1",
        ),
    ] {
        let file = fixture.root.join(name);
        let original = fs::read(&file).unwrap();
        let mut changed = original.clone();
        changed[0] ^= 1;
        crate::support_bracket::mutation::write(&file, &changed).unwrap();
        let result = katex::invoke_with(&support, true, || {
            panic!("digest refusal must precede subprocess")
        });
        crate::support_bracket::mutation::write(&file, &original).unwrap();
        let fault = NotationAdapterFault::Integrity(SupportIntegrityFault::DigestMismatch {
            file: file.clone(),
            expected: expected.into(),
            actual: actual.into(),
        });
        exact_adapter(result.unwrap_err(), fault.clone());
        support.check().unwrap();
        // An earlier successful call is never a trust cache. A mutation after
        // precheck also suppresses an otherwise successful subprocess result.
        assert!(
            katex::invoke(&support, Some("β"))
                .unwrap()
                .unwrap()
                .contains("<math")
        );
        let before = observed_identity(&file);
        let mut after = None;
        let result = katex::invoke_with(&support, false, || {
            crate::support_bracket::mutation::write(&file, &changed).unwrap();
            after = Some(observed_identity(&file));
            Ok(output(0, b"<math>untrusted result</math>", &[]))
        });
        crate::support_bracket::mutation::write(&file, &original).unwrap();
        exact_adapter(
            result.unwrap_err(),
            NotationAdapterFault::SupportChanged {
                member: file.to_string_lossy().into_owned(),
                expected: before,
                actual: after,
            },
        );
        assert_eq!(support.closing_hash(), Some(Err(fault)));
        support.check().unwrap();
    }
    for operation in [AdapterOperation::WriteInput, AdapterOperation::WaitOutput] {
        let fault = NotationAdapterFault::Io {
            operation,
            kind: std::io::ErrorKind::BrokenPipe,
        };
        exact_adapter(
            katex::invoke_with(&support, false, || Err(fault.clone())).unwrap_err(),
            fault,
        );
        support.check().unwrap();
    }
    let fault = NotationAdapterFault::Unavailable {
        component: AdapterComponent::Runtime,
        kind: std::io::ErrorKind::NotFound,
    };
    exact_adapter(
        katex::invoke_with(&support, true, || Err(fault.clone())).unwrap_err(),
        fault,
    );
    assert!(
        katex::invoke(&support, Some("\\alpha{}"))
            .unwrap()
            .unwrap()
            .contains("<math")
    );
    exact_adapter(
        katex::invoke_with(&support, true, || Ok(output(0, b"22.15.0\n0.19.1\n", &[])))
            .unwrap_err(),
        NotationAdapterFault::VersionMismatch {
            component: AdapterComponent::Runtime,
            expected: "22.16.0".into(),
            actual: "22.15.0".into(),
        },
    );
    for (bytes, message) in [
        (
            vec![255],
            "The encoded data was not valid for encoding utf-8",
        ),
        (vec![239, 187, 191, b'x'], "input BOM"),
    ] {
        exact_adapter(
            katex::invoke_bytes(&support, &bytes).unwrap_err(),
            NotationAdapterFault::Protocol {
                status: Some(3),
                stdout: vec![],
                stderr: message.as_bytes().to_vec(),
                reason: ProtocolReason::SetupFailure,
            },
        );
        assert!(
            katex::invoke(&support, Some("x"))
                .unwrap()
                .unwrap()
                .contains("<math")
        );
    }
}

#[test]
fn support_required_installed_record_and_file_inventory_are_complete() {
    let fixture = Fixture::new();
    let support = fixture.support();
    let packages = fixture.root.join("packages");
    let hidden = packages.join("node_modules/.package-lock.json");
    let original = fs::read(&hidden).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&original).unwrap();
    let commander = r#"{"engines":{"node":">=22.12.0"},"integrity":"sha512-cgnQ88TRrWcC7pVq46RzJVRMktu3W2RcbnoidnfBsl1bmDCBwJS/udcIZpKoCrbAYYaCqsz1yZCVIgbIaU3ddQ==","license":"MIT","resolved":"https://registry.npmjs.org/commander/-/commander-15.1.0.tgz","version":"15.1.0"}"#;
    let mut changed = value.clone();
    changed["packages"]["node_modules/commander"]["version"] = "15.1.1".into();
    crate::support_bracket::mutation::write(&hidden, serde_json::to_vec(&changed).unwrap())
        .unwrap();
    let result = katex::invoke_with(&support, true, || {
        panic!("installed record must precede subprocess")
    });
    crate::support_bracket::mutation::write(&hidden, &original).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::InstalledTreeMismatch {
            file: hidden.clone(),
            missing: vec![],
            unexpected: vec![],
            changed: vec![InstalledPackageChange {
                package: "node_modules/commander".into(),
                expected: commander.into(),
                actual: commander.replace("\"version\":\"15.1.0\"", "\"version\":\"15.1.1\""),
            }],
        }),
    );
    support.check().unwrap();
    // Whitespace and object order are insignificant; only the root project is excluded.
    support::installed(&hidden, &serde_json::to_vec(&value).unwrap()).unwrap();
    let mut changed = value.clone();
    changed["packages"]
        .as_object_mut()
        .unwrap()
        .remove("node_modules/commander");
    changed["packages"]["extra"] = serde_json::json!({});
    changed["packages"][""] = serde_json::json!({});
    exact_integrity(
        support::installed(&hidden, &serde_json::to_vec(&changed).unwrap()).unwrap_err(),
        SupportIntegrityFault::InstalledTreeMismatch {
            file: hidden.clone(),
            missing: vec!["node_modules/commander".into()],
            unexpected: vec![String::new(), "extra".into()],
            changed: vec![],
        },
    );
    let mut changed = value.clone();
    changed["packages"]["node_modules/commander"]["version"] = 15.into();
    exact_integrity(
        support::installed(&hidden, &serde_json::to_vec(&changed).unwrap()).unwrap_err(),
        SupportIntegrityFault::InstalledTreeMismatch {
            file: hidden.clone(),
            missing: vec![],
            unexpected: vec![],
            changed: vec![InstalledPackageChange {
                package: "node_modules/commander".into(),
                expected: commander.into(),
                actual: commander.replace("\"version\":\"15.1.0\"", "\"version\":15"),
            }],
        },
    );
    let mut changed = value.clone();
    changed["unknown"] = true.into();
    exact_integrity(
        support::installed(&hidden, &serde_json::to_vec(&changed).unwrap()).unwrap_err(),
        SupportIntegrityFault::Metadata {
            file: hidden.clone(),
            path: "$".into(),
            reason: SupportMetadataReason::UnknownField {
                name: "unknown".into(),
            },
        },
    );
    crate::support_bracket::mutation::remove_file(&hidden).unwrap();
    let result = support.check();
    crate::support_bracket::mutation::write(&hidden, &original).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::SupportIo {
            file: hidden,
            operation: SupportIoOperation::Inspect,
            kind: std::io::ErrorKind::NotFound,
        }),
    );
    support.check().unwrap();
    let missing_name = "node_modules/commander/index.js";
    let missing = packages.join(missing_name);
    let original = fs::read(&missing).unwrap();
    let extra_name = "node_modules/commander/unexpected.js";
    let extra = packages.join(extra_name);
    crate::support_bracket::mutation::remove_file(&missing).unwrap();
    crate::support_bracket::mutation::write(&extra, b"extra").unwrap();
    let result = support.check();
    crate::support_bracket::mutation::write(&missing, &original).unwrap();
    crate::support_bracket::mutation::remove_file(&extra).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::FileInventoryMismatch {
            directory: packages.clone(),
            missing: vec![missing_name.into()],
            unexpected: vec![extra_name.into()],
        }),
    );
    support.check().unwrap();
    crate::support_bracket::mutation::remove_file(&missing).unwrap();
    let result = support.check();
    crate::support_bracket::mutation::write(&missing, &original).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::FileInventoryMismatch {
            directory: packages.clone(),
            missing: vec![missing_name.into()],
            unexpected: vec![],
        }),
    );
    support.check().unwrap();
    crate::support_bracket::mutation::write(&extra, b"extra").unwrap();
    let result = support.check();
    crate::support_bracket::mutation::remove_file(&extra).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::FileInventoryMismatch {
            directory: packages.clone(),
            missing: vec![],
            unexpected: vec![extra_name.into()],
        }),
    );
    support.check().unwrap();
    crate::support_bracket::mutation::symlink(&missing, &extra).unwrap();
    let result = support.check();
    crate::support_bracket::mutation::remove_file(&extra).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::UnexpectedSupportEntry {
            file: extra.clone(),
            kind: SupportEntryKind::Symlink,
        }),
    );
    support.check().unwrap();
    let socket_parent = fs::File::open(extra.parent().unwrap()).unwrap();
    let socket_alias = format!(
        "/proc/self/fd/{}/{}",
        std::os::fd::AsRawFd::as_raw_fd(&socket_parent),
        extra.file_name().unwrap().to_str().unwrap()
    );
    let socket = std::os::unix::net::UnixListener::bind(socket_alias).unwrap();
    let result = support.check();
    drop(socket);
    crate::support_bracket::mutation::remove_file(&extra).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::UnexpectedSupportEntry {
            file: extra,
            kind: SupportEntryKind::Other,
        }),
    );
    support.check().unwrap();
    for (os, architecture) in [("linux", "aarch64"), ("macos", "x86_64")] {
        exact_integrity(
            support
                .check_inventory(support::DIGESTS, os, architecture)
                .unwrap_err(),
            SupportIntegrityFault::UnsupportedPlatform {
                os: os.into(),
                architecture: architecture.into(),
            },
        );
        support.check().unwrap();
    }
    let entry = packages.join("node_modules/katex/dist/katex.js");
    let bytes = fs::read(&entry).unwrap();
    crate::support_bracket::mutation::remove_file(&entry).unwrap();
    let result = katex::invoke_with(&support, true, || {
        panic!("a missing entry cannot fall back to another package")
    });
    crate::support_bracket::mutation::write(&entry, bytes).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::FileInventoryMismatch {
            directory: packages.clone(),
            missing: vec!["node_modules/katex/dist/katex.js".into()],
            unexpected: vec![],
        }),
    );
    support.check().unwrap();
    let mut archive_as_binary: serde_json::Value =
        serde_json::from_slice(support::DIGESTS).unwrap();
    archive_as_binary["runtimes"][0]["executable-sha256"] =
        "f4cb75bb036f0d0eddf6b79d9596df1aaab9ddccd6a20bf489be5abe9467e84e".into();
    exact_integrity(
        support
            .check_inventory(
                &serde_json::to_vec(&archive_as_binary).unwrap(),
                "linux",
                "x86_64",
            )
            .unwrap_err(),
        SupportIntegrityFault::DigestMismatch {
            file: support.runtime.clone(),
            expected: "f4cb75bb036f0d0eddf6b79d9596df1aaab9ddccd6a20bf489be5abe9467e84e".into(),
            actual: "8142d37c6f2f372ef040419e7a111a6baf17df89f8078d02447d6c639ae20c1d".into(),
        },
    );
    support.check().unwrap();
    let known = fixture.root.join("known-answer");
    crate::support_bracket::mutation::write(&known, b"abc").unwrap();
    assert_eq!(
        support::hash(&known).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    crate::support_bracket::mutation::write(&known, b"").unwrap();
    assert_eq!(
        support::hash(&known).unwrap(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let absent = fixture.root.join("absent");
    exact_adapter(
        support::resolve(Some(&absent)).unwrap_err(),
        NotationAdapterFault::Integrity(SupportIntegrityFault::SupportIo {
            file: absent,
            operation: SupportIoOperation::Canonicalize,
            kind: std::io::ErrorKind::NotFound,
        }),
    );
    let runtime = fixture.root.join("runtime/bin/node");
    let saved = fixture.root.join("saved-node");
    crate::support_bracket::mutation::rename(&runtime, &saved).unwrap();
    let escaped = prepared().runtime.canonicalize().unwrap();
    crate::support_bracket::mutation::symlink(&escaped, &runtime).unwrap();
    let result = support::resolve(Some(&fixture.root));
    crate::support_bracket::mutation::remove_file(&runtime).unwrap();
    crate::support_bracket::mutation::rename(&saved, &runtime).unwrap();
    exact_adapter(
        result.unwrap_err(),
        NotationAdapterFault::SupportConfiguration {
            value: Some(fixture.root.clone()),
            reason: SupportReason::EscapingEntry {
                component: AdapterComponent::Runtime,
                resolved: escaped,
            },
        },
    );
    support.check().unwrap();
}

const ONE: &str = r"\underbrace{{c}_{1}}_{\text{pending}}";
const THREE: &str = r"\underbrace{{c}_{3}}_{\text{pending}}";
const ONE_REASON: &str = "retained formulation claim:langevin:coefficient-one-value; retained formulation def:langevin:coefficient-one; claim evidence claim:langevin:coefficient-one-value awaits audit-run-required";
fn literal(s: &str) -> ExprDraft {
    ExprDraft::Literal { value: s.into() }
}
fn primitive(id: PrimitiveId, arguments: Vec<ExprDraft>) -> ExprDraft {
    ExprDraft::Call {
        callee: Callee::Primitive(id),
        arguments,
    }
}
fn definition(id: DefinitionId, arguments: Vec<ExprDraft>) -> ExprDraft {
    ExprDraft::Call {
        callee: Callee::Definition(id),
        arguments,
    }
}
fn pending(body: &str) -> String {
    format!("\\underbrace{{{body}}}_{{\\text{{pending}}}}")
}
fn declaration_goldens() -> Vec<(DefinitionId, String)> {
    use DefinitionId::{
        CoefficientOne, CoefficientOneValue, CoefficientThree, CoefficientThreeValue, Dimension,
        FirstCoefficient, Product,
    };
    vec![
        (
            CoefficientOne,
            format!("\\newcommand{{\\FtooQCoefficientOne}}[0]{{{ONE}}}\n"),
        ),
        (
            CoefficientOneValue,
            format!(
                "\\newcommand{{\\FtooOCoefficientOneValue}}[0]{{{}}}\n",
                pending(r"\FtooQCoefficientOne{}=\frac{1}{3}")
            ),
        ),
        (
            CoefficientThree,
            format!("\\newcommand{{\\FtooQCoefficientThree}}[0]{{{THREE}}}\n"),
        ),
        (
            CoefficientThreeValue,
            format!(
                "\\newcommand{{\\FtooOCoefficientThreeValue}}[0]{{{}}}\n",
                pending(r"\FtooQCoefficientThree{}=-\frac{1}{45}")
            ),
        ),
        (
            Dimension,
            "\\newcommand{\\FtooNDimension}[1]{[{#1}]}\n".into(),
        ),
        (
            FirstCoefficient,
            format!(
                "\\newcommand{{\\FtooAFirstCoefficient}}[0]{{{}}}\n",
                pending(r"\FtooQCoefficientOne{}")
            ),
        ),
        (
            Product,
            "\\newcommand{\\FtooNProduct}[2]{{#1}\\cdot{}{#2}}\n".into(),
        ),
    ]
}

#[test]
fn declarations_claims_aliases_and_nested_grouping_goldens() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let records = render::declarations(None, &n).unwrap();
    assert_eq!(
        records
            .iter()
            .filter(|record| !record.inherited)
            .map(|r| (r.id.clone(), r.source.clone()))
            .collect::<Vec<_>>(),
        declaration_goldens()
    );
    for (expr, macro_bytes, expanded) in [
        (
            definition(DefinitionId::CoefficientOneValue, vec![]),
            r"\FtooOCoefficientOneValue{}",
            pending(&format!("{ONE}=\\frac{{1}}{{3}}")),
        ),
        (
            definition(DefinitionId::CoefficientThreeValue, vec![]),
            r"\FtooOCoefficientThreeValue{}",
            pending(&format!("{THREE}={{−\\frac{{1}}{{45}}}}")),
        ),
        (
            definition(DefinitionId::FirstCoefficient, vec![]),
            r"\FtooAFirstCoefficient{}",
            pending(ONE),
        ),
        (
            definition(
                DefinitionId::Product,
                vec![
                    definition(DefinitionId::Dimension, vec![literal("x")]),
                    definition(DefinitionId::Product, vec![literal("y"), literal("z")]),
                ],
            ),
            r"\FtooNProduct{\FtooNDimension{x}}{(\FtooNProduct{y}{z})}",
            "[x]⋅(y⋅z)".into(),
        ),
        (
            primitive(
                PrimitiveId::Superscript,
                vec![
                    primitive(PrimitiveId::Subscript, vec![literal("x"), literal("1")]),
                    primitive(PrimitiveId::Superscript, vec![literal("y"), literal("2")]),
                ],
            ),
            r"{{x}_{1}}^{{y}^{2}}",
            "{{x}_{1}}^{{y}^{2}}".into(),
        ),
        (
            definition(
                DefinitionId::Dimension,
                vec![primitive(
                    PrimitiveId::Add,
                    vec![literal("x"), literal("1")],
                )],
            ),
            r"\FtooNDimension{x+1}",
            "[x+1]".into(),
        ),
    ] {
        let checked = ftoo_manifest::check_expression(&n, expr).unwrap();
        for (target, expected) in [
            (RenderTarget::Macro, macro_bytes),
            (RenderTarget::Unicode, expanded.as_str()),
        ] {
            assert_eq!(
                render::expression(
                    None,
                    &n,
                    checked.draft(),
                    target,
                    RenderOwner::Expression,
                    "golden"
                )
                .unwrap()
                .source,
                expected
            );
        }
    }
}

fn exact_admission(
    actual: NotationRenderError,
    rule: RuleId,
    stage: NotationStage,
    site: NotationSite,
    fault: NotationFault,
) {
    let text = format!("{rule:?} {stage:?} at {site:?}: {fault:?}\n");
    let expected = NotationRenderError::Admission(
        NotationErrors::from_diagnostics(vec![NotationDiagnostic {
            rule,
            stage,
            site,
            fault,
        }])
        .unwrap(),
    );
    assert_eq!(actual.to_string(), text);
    let NotationRenderError::Admission(errors) = actual else {
        panic!("expected numbered admission refusal");
    };
    assert_eq!(NotationRenderError::Admission(errors), expected);
}
#[test]
fn sweep_inventory_mutations_are_exact_and_restore() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let original = render::declarations(None, &n).unwrap();
    let coefficient_position = original
        .iter()
        .position(|record| record.id == DefinitionId::CoefficientOne)
        .unwrap();
    let catalogue = NotationSite::Catalogue {
        file: "crates/ftoo_manifest/src/notation/catalogue.rs".into(),
    };
    let mut records = original.clone();
    records.retain(|r| r.id != DefinitionId::CoefficientThree);
    exact_admission(
        sweep::inventory(&n, &records).unwrap_err(),
        RuleId::M052,
        NotationStage::Names,
        catalogue.clone(),
        NotationFault::SweepInventory {
            missing: vec![DefinitionId::CoefficientThree],
            repeated: vec![],
        },
    );
    sweep::inventory(&n, &original).unwrap();
    for count in [2, 3] {
        let mut records = original.clone();
        for _ in 1..count {
            records.push(original[coefficient_position].clone());
        }
        exact_admission(
            sweep::inventory(&n, &records).unwrap_err(),
            RuleId::M052,
            NotationStage::Names,
            catalogue.clone(),
            NotationFault::SweepInventory {
                missing: vec![],
                repeated: vec![(DefinitionId::CoefficientOne, count)],
            },
        );
        sweep::inventory(&n, &original).unwrap();
    }
    let mut records = original.clone();
    records.retain(|r| r.id != DefinitionId::CoefficientThree);
    records.push(original[coefficient_position].clone());
    exact_admission(
        sweep::inventory(&n, &records).unwrap_err(),
        RuleId::M052,
        NotationStage::Names,
        catalogue,
        NotationFault::SweepInventory {
            missing: vec![DefinitionId::CoefficientThree],
            repeated: vec![(DefinitionId::CoefficientOne, 2)],
        },
    );
    sweep::inventory(&n, &original).unwrap();
    let site = NotationSite::Rendered {
        owner: RenderOwner::Definition(DefinitionId::CoefficientOne),
        case: "declaration".into(),
        bytes: {
            let start: usize = original
                .iter()
                .take(coefficient_position)
                .map(|record| record.source.len())
                .sum();
            start..start + declaration_goldens()[0].1.len()
        },
        origins: vec![NotationOrigin {
            definition: Some(DefinitionId::CoefficientOne),
            path: vec![],
        }],
    };
    let mut records = original.clone();
    records[coefficient_position].command = "\\Wrong".into();
    exact_admission(
        sweep::inventory(&n, &records).unwrap_err(),
        RuleId::M052,
        NotationStage::Names,
        site.clone(),
        NotationFault::SweepCommand {
            definition: DefinitionId::CoefficientOne,
            expected: "\\FtooQCoefficientOne".into(),
            actual: "\\Wrong".into(),
        },
    );
    sweep::inventory(&n, &original).unwrap();
    let mut records = original.clone();
    records[coefficient_position].arity = 1;
    exact_admission(
        sweep::inventory(&n, &records).unwrap_err(),
        RuleId::M052,
        NotationStage::Names,
        site,
        NotationFault::SweepSignature {
            definition: DefinitionId::CoefficientOne,
            expected: 0,
            actual: 1,
        },
    );
    sweep::inventory(&n, &original).unwrap();
}

#[test]
fn incomplete_and_output_boundaries_have_exact_sites() {
    let origin = NotationOrigin {
        definition: None,
        path: vec![],
    };
    for (source, remaining) in [
        (r"\FtooQCoefficientOne{}", r"\FtooQCoefficientOne"),
        ("#1", "#1"),
    ] {
        let candidate = render::Candidate {
            source: source.into(),
            origins: vec![origin.clone()],
            printer_group: vec![],
            printer_subtract: vec![],
        };
        exact_admission(
            render::complete(&candidate, RenderOwner::Expression, "mutation").unwrap_err(),
            RuleId::M051,
            NotationStage::Names,
            NotationSite::Rendered {
                owner: RenderOwner::Expression,
                case: "mutation".into(),
                bytes: 0..source.len(),
                origins: vec![origin.clone()],
            },
            NotationFault::IncompleteExpansion {
                remaining: remaining.into(),
                origin: origin.clone(),
            },
        );
    }
    let candidate = render::Candidate {
        source: "α".into(),
        origins: vec![origin.clone()],
        printer_group: vec![],
        printer_subtract: vec![],
    };
    render::complete(&candidate, RenderOwner::Expression, "mutation").unwrap();
    let escaped_number_sign = render::Candidate {
        source: r"\#".into(),
        origins: vec![origin.clone()],
        printer_group: vec![],
        printer_subtract: vec![],
    };
    render::complete(&escaped_number_sign, RenderOwner::Expression, "mutation").unwrap();
    let prefix = "0".repeat(262_143);
    let site = NotationSite::Rendered {
        owner: RenderOwner::Expression,
        case: "output".into(),
        bytes: 0..2,
        origins: vec![origin],
    };
    assert_eq!(
        render::combine(&prefix, "1", site.clone()).unwrap().len(),
        262_144
    );
    exact_admission(
        render::combine(&prefix, "12", site.clone()).unwrap_err(),
        RuleId::M051,
        NotationStage::Names,
        site.clone(),
        NotationFault::NotationLimit {
            resource: NotationResource::OutputBytes,
            limit: 262_144,
            actual: 262_145,
        },
    );
    assert_eq!(render::combine(&prefix, "1", site).unwrap().len(), 262_144);
    let origin = NotationOrigin {
        definition: None,
        path: vec![],
    };
    let mut candidate = render::Candidate {
        source: prefix.clone(),
        origins: vec![],
        printer_group: vec![],
        printer_subtract: vec![],
    };
    exact_admission(
        render::append(
            &mut candidate,
            "α",
            vec![origin.clone()],
            RenderOwner::Expression,
            "writer-limit",
        )
        .unwrap_err(),
        RuleId::M051,
        NotationStage::Names,
        NotationSite::Rendered {
            owner: RenderOwner::Expression,
            case: "writer-limit".into(),
            bytes: 262_143..262_145,
            origins: vec![origin.clone()],
        },
        NotationFault::NotationLimit {
            resource: NotationResource::OutputBytes,
            limit: 262_144,
            actual: 262_145,
        },
    );
    assert_eq!(candidate.source, prefix);
    candidate.source.pop();
    render::append(
        &mut candidate,
        "α",
        vec![origin],
        RenderOwner::Expression,
        "writer-limit",
    )
    .unwrap();
    assert_eq!(candidate.source.len(), 262_144);
}

// This oracle has no descriptor, declaration or writer reads. Its closed input
// inventory and exact strings deliberately duplicate the reviewed specification.
const PRIMITIVES: [(PrimitiveId, &str, usize); 195] = [
    (PrimitiveId::UprightActual, "upright-actual", 0),
    (PrimitiveId::UprightAnch, "upright-anch", 0),
    (PrimitiveId::UprightAuth, "upright-auth", 0),
    (PrimitiveId::UprightAuthor, "upright-author", 0),
    (PrimitiveId::UprightBio, "upright-bio", 0),
    (PrimitiveId::UprightBld, "upright-bld", 0),
    (PrimitiveId::UprightCap, "upright-cap", 0),
    (PrimitiveId::UprightCertificate, "upright-certificate", 0),
    (PrimitiveId::UprightCol, "upright-col", 0),
    (PrimitiveId::UprightCrit, "upright-crit", 0),
    (PrimitiveId::UprightDeep, "upright-deep", 0),
    (PrimitiveId::UprightDef, "upright-def", 0),
    (PrimitiveId::UprightDir, "upright-dir", 0),
    (PrimitiveId::UprightEff, "upright-eff", 0),
    (PrimitiveId::UprightEnemy, "upright-enemy", 0),
    (PrimitiveId::UprightEnl, "upright-enl", 0),
    (PrimitiveId::UprightEv, "upright-ev", 0),
    (PrimitiveId::UprightExp, "upright-exp", 0),
    (PrimitiveId::UprightFab, "upright-fab", 0),
    (PrimitiveId::UprightFact, "upright-fact", 0),
    (PrimitiveId::UprightFund, "upright-fund", 0),
    (PrimitiveId::UprightHon, "upright-hon", 0),
    (PrimitiveId::UprightId, "upright-id", 0),
    (PrimitiveId::UprightIm, "upright-im", 0),
    (PrimitiveId::UprightInfo, "upright-info", 0),
    (PrimitiveId::UprightInt, "upright-int", 0),
    (PrimitiveId::UprightLoop, "upright-loop", 0),
    (PrimitiveId::UprightMaint, "upright-maint", 0),
    (PrimitiveId::UprightNar, "upright-nar", 0),
    (PrimitiveId::UprightNull, "upright-null", 0),
    (PrimitiveId::UprightOp, "upright-op", 0),
    (PrimitiveId::UprightPool, "upright-pool", 0),
    (PrimitiveId::UprightRate, "upright-rate", 0),
    (PrimitiveId::UprightRdr, "upright-rdr", 0),
    (PrimitiveId::UprightRec, "upright-rec", 0),
    (PrimitiveId::UprightRelease, "upright-release", 0),
    (PrimitiveId::UprightRep, "upright-rep", 0),
    (PrimitiveId::UprightRes, "upright-res", 0),
    (PrimitiveId::UprightRight, "upright-right", 0),
    (PrimitiveId::UprightRot, "upright-rot", 0),
    (PrimitiveId::UprightSelf, "upright-self", 0),
    (PrimitiveId::UprightSev, "upright-sev", 0),
    (PrimitiveId::UprightSn, "upright-sn", 0),
    (PrimitiveId::UprightSpan, "upright-span", 0),
    (PrimitiveId::UprightStock, "upright-stock", 0),
    (PrimitiveId::UprightTremor, "upright-tremor", 0),
    (PrimitiveId::UprightVel, "upright-vel", 0),
    (PrimitiveId::UprightVer, "upright-ver", 0),
    (PrimitiveId::UprightWedge, "upright-wedge", 0),
    (PrimitiveId::OperatorUpperIm, "operator-upper-im", 0),
    (PrimitiveId::OperatorRealPart, "operator-real-part", 0),
    (PrimitiveId::OperatorVar, "operator-var", 0),
    (PrimitiveId::OperatorCol, "operator-col", 0),
    (PrimitiveId::OperatorColour, "operator-colour", 0),
    (PrimitiveId::OperatorLowerIm, "operator-lower-im", 0),
    (PrimitiveId::OperatorIntegrity, "operator-integrity", 0),
    (PrimitiveId::OperatorReport, "operator-report", 0),
    (PrimitiveId::OperatorSign, "operator-sign", 0),
    (PrimitiveId::OperatorStake, "operator-stake", 0),
    (PrimitiveId::OperatorSupp, "operator-supp", 0),
    (PrimitiveId::OperatorReach, "operator-reach", 0),
    (PrimitiveId::OperatorInfo, "operator-info", 0),
    (PrimitiveId::OperatorVerdict, "operator-verdict", 0),
    (PrimitiveId::OperatorDiag, "operator-diag", 0),
    (PrimitiveId::OperatorRank, "operator-rank", 0),
    (PrimitiveId::OperatorArgMax, "operator-arg-max", 0),
    (PrimitiveId::OperatorArgMin, "operator-arg-min", 0),
    (PrimitiveId::Bold, "bold", 1),
    (PrimitiveId::SansSerif, "sans-serif", 1),
    (PrimitiveId::Blackboard, "blackboard", 1),
    (PrimitiveId::Alpha, "alpha", 0),
    (PrimitiveId::Beta, "beta", 0),
    (PrimitiveId::Fraction, "fraction", 2),
    (PrimitiveId::Subscript, "subscript", 2),
    (PrimitiveId::Superscript, "superscript", 2),
    (PrimitiveId::Add, "add", 2),
    (PrimitiveId::Equal, "equal", 2),
    (PrimitiveId::Negate, "negate", 1),
    (PrimitiveId::Multiply, "multiply", 2),
    (PrimitiveId::Juxtapose, "juxtapose", 2),
    (PrimitiveId::Parentheses, "parentheses", 1),
    (PrimitiveId::Dimension, "dimension", 1),
    (PrimitiveId::Omega, "omega", 0),
    (PrimitiveId::Calligraphic, "calligraphic", 1),
    (PrimitiveId::UprightVir, "upright-vir", 0),
    (PrimitiveId::UprightS, "upright-s", 0),
    (PrimitiveId::Dot, "dot", 1),
    (PrimitiveId::Sigma, "sigma", 0),
    (PrimitiveId::Gamma, "gamma", 0),
    (PrimitiveId::Times, "times", 2),
    (PrimitiveId::Subtract, "subtract", 2),
    (PrimitiveId::TightJoin, "tight-join", 2),
    (PrimitiveId::Underbrace, "underbrace", 2),
    (PrimitiveId::UprightNet, "upright-net", 0),
    (PrimitiveId::CapitalOmega, "capital-omega", 0),
    (PrimitiveId::CapitalXi, "capital-xi", 0),
    (PrimitiveId::Chi, "chi", 0),
    (PrimitiveId::Eta, "eta", 0),
    (PrimitiveId::Lambda, "lambda", 0),
    (PrimitiveId::Mu, "mu", 0),
    (PrimitiveId::Phi, "phi", 0),
    (PrimitiveId::Tau, "tau", 0),
    (PrimitiveId::Theta, "theta", 0),
    (PrimitiveId::VariantEpsilon, "variant-epsilon", 0),
    (PrimitiveId::Zeta, "zeta", 0),
    (PrimitiveId::Nabla, "nabla", 0),
    (PrimitiveId::LessEqual, "less-equal", 2),
    (PrimitiveId::NumberSign, "number-sign", 0),
    (PrimitiveId::Nu, "nu", 0),
    (PrimitiveId::VariantRho, "variant-rho", 0),
    (PrimitiveId::UprightK, "upright-k", 0),
    (PrimitiveId::UprightLowerA, "upright-lower-a", 0),
    (PrimitiveId::Slash, "slash", 2),
    (PrimitiveId::PlusMark, "plus-mark", 0),
    (PrimitiveId::MinusMark, "minus-mark", 0),
    (PrimitiveId::PerpendicularMark, "perpendicular-mark", 0),
    (PrimitiveId::CenteredDotMark, "centered-dot-mark", 0),
    (PrimitiveId::ForAll, "for-all", 0),
    (PrimitiveId::Exists, "exists", 0),
    (PrimitiveId::CapitalDelta, "capital-delta", 0),
    (PrimitiveId::CapitalPhi, "capital-phi", 0),
    (PrimitiveId::CapitalPi, "capital-pi", 0),
    (PrimitiveId::CapitalSigma, "capital-sigma", 0),
    (PrimitiveId::Angle, "angle", 0),
    (PrimitiveId::Asterisk, "asterisk", 0),
    (PrimitiveId::Bullet, "bullet", 0),
    (PrimitiveId::Delta, "delta", 0),
    (PrimitiveId::Dots, "dots", 0),
    (PrimitiveId::Ell, "ell", 0),
    (PrimitiveId::Infinity, "infinity", 0),
    (PrimitiveId::Kappa, "kappa", 0),
    (PrimitiveId::Partial, "partial", 0),
    (PrimitiveId::Pi, "pi", 0),
    (PrimitiveId::Psi, "psi", 0),
    (PrimitiveId::Rho, "rho", 0),
    (PrimitiveId::Star, "star", 0),
    (PrimitiveId::VariantPi, "variant-pi", 0),
    (PrimitiveId::MediumBlackSquare, "medium-black-square", 0),
    (PrimitiveId::ArcTan, "arc-tan", 0),
    (PrimitiveId::Cos, "cos", 0),
    (PrimitiveId::Kernel, "kernel", 0),
    (PrimitiveId::Maximum, "maximum", 0),
    (PrimitiveId::Minimum, "minimum", 0),
    (PrimitiveId::Limit, "limit", 0),
    (PrimitiveId::Integral, "integral", 0),
    (PrimitiveId::Sin, "sin", 0),
    (PrimitiveId::Sum, "sum", 0),
    (PrimitiveId::BigDirectSum, "big-direct-sum", 0),
    (PrimitiveId::LongDoubleArrow, "long-double-arrow", 2),
    (PrimitiveId::LongImplies, "long-implies", 2),
    (PrimitiveId::Implies, "implies", 2),
    (PrimitiveId::Approximate, "approximate", 2),
    (PrimitiveId::Equivalent, "equivalent", 2),
    (PrimitiveId::GreaterEqual, "greater-equal", 2),
    (PrimitiveId::Less, "less", 2),
    (PrimitiveId::Greater, "greater", 2),
    (PrimitiveId::MuchGreater, "much-greater", 2),
    (PrimitiveId::Iff, "iff", 2),
    (PrimitiveId::Member, "member", 2),
    (PrimitiveId::LeftArrow, "left-arrow", 2),
    (PrimitiveId::DoubleArrow, "double-arrow", 2),
    (PrimitiveId::LessSimilar, "less-similar", 2),
    (PrimitiveId::MuchLess, "much-less", 2),
    (PrimitiveId::LongMapsTo, "long-maps-to", 2),
    (PrimitiveId::MapsTo, "maps-to", 2),
    (PrimitiveId::NotEqual, "not-equal", 2),
    (PrimitiveId::NotMember, "not-member", 2),
    (PrimitiveId::Parallel, "parallel", 2),
    (PrimitiveId::Perpendicular, "perpendicular", 2),
    (PrimitiveId::Proportional, "proportional", 2),
    (PrimitiveId::Similar, "similar", 2),
    (PrimitiveId::StrictSubset, "strict-subset", 2),
    (PrimitiveId::StrictSuperset, "strict-superset", 2),
    (PrimitiveId::RightArrow, "right-arrow", 2),
    (PrimitiveId::Wedge, "wedge", 2),
    (PrimitiveId::PlusMinus, "plus-minus", 2),
    (PrimitiveId::Root, "root", 2),
    (PrimitiveId::Comma, "comma", 2),
    (PrimitiveId::Bar, "bar", 1),
    (PrimitiveId::Hat, "hat", 1),
    (PrimitiveId::Overline, "overline", 1),
    (PrimitiveId::WideHat, "wide-hat", 1),
    (PrimitiveId::WideTilde, "wide-tilde", 1),
    (PrimitiveId::SquareRoot, "square-root", 1),
    (PrimitiveId::PlusMinusPrefix, "plus-minus-prefix", 1),
    (PrimitiveId::Braces, "braces", 1),
    (PrimitiveId::Absolute, "absolute", 1),
    (PrimitiveId::Norm, "norm", 1),
    (PrimitiveId::AngleBrackets, "angle-brackets", 1),
    (PrimitiveId::PrimeMark, "prime-mark", 0),
    (PrimitiveId::AsteriskMark, "asterisk-mark", 0),
    (PrimitiveId::ParallelMark, "parallel-mark", 0),
    (PrimitiveId::Restriction, "restriction", 2),
    (PrimitiveId::Condition, "condition", 2),
    (PrimitiveId::EmptyIndex, "empty-index", 0),
];
#[test]
fn support_required_scalar_grammar_scalar_spellings_pass_strict_adapter() {
    let fixture = Fixture::new();
    let support = fixture.support();
    let rows: Vec<_> = PRIMITIVES
        .into_iter()
        .filter_map(|(id, _, _)| id.operation().unicode_scalar().map(|scalar| (id, scalar)))
        .collect();
    let sources: Vec<_> = rows.iter().map(|(_, scalar)| (*scalar).into()).collect();
    let results = katex::batch(&support, &sources, |_, _| {}).unwrap();
    let refused: Vec<_> = rows
        .into_iter()
        .zip(results)
        .filter_map(|((id, scalar), result)| result.err().map(|reason| (id, scalar, reason)))
        .collect();
    assert!(refused.is_empty(), "{refused:?}");
}
#[test]
fn support_required_scalar_grammar_source_spellings_reparse_with_presentation() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let prepared = prepare_notation(&catalogue).unwrap();
    for source in [
        r"\frac12",
        r"\tfrac{1}{2}",
        r"\sqrt[3]{x}",
        r"\left(x\right)",
        r"\left\langle x\right\rangle",
        r"\Bigl\lVert x\Bigr\rVert",
        r"\langle x\rangle",
        r"\lVert x\rVert",
        r"a\!b",
        "x^23",
        "x_{+}",
        r"a\approx b",
        r"\mathrm{im}",
        r"\operatorname{im}",
        r"\operatorname*{arg\,max}",
        r"\mathbf{1}",
        r"\mathsf{T}",
        r"\mathcal{M}",
        r"\mathbb{R}",
    ] {
        let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, source)
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
        let checked = parsed.check_corpus().unwrap();
        let bound = prepared.bind_corpus(checked).unwrap();
        for target in [RenderTarget::Macro, RenderTarget::Unicode] {
            let rendered = bound
                .render_source(target)
                .unwrap_or_else(|error| panic!("{source}/{target:?}: {error:?}"));
            assert_ne!(rendered.source(), "");
        }
    }
}
const DEFINITIONS: [(DefinitionId, &str, usize); 47] = [
    (DefinitionId::CoefficientOne, "coefficient-one", 0),
    (DefinitionId::CoefficientThree, "coefficient-three", 0),
    (
        DefinitionId::CoefficientOneValue,
        "coefficient-one-value",
        0,
    ),
    (
        DefinitionId::CoefficientThreeValue,
        "coefficient-three-value",
        0,
    ),
    (DefinitionId::FirstCoefficient, "first-coefficient", 0),
    (DefinitionId::Dimension, "dimension", 1),
    (DefinitionId::Product, "product", 2),
    (DefinitionId::Comovfield, "comovfield", 0),
    (DefinitionId::Readout, "readout", 0),
    (DefinitionId::Willvirtue, "willvirtue", 0),
    (DefinitionId::Gensym, "gensym", 0),
    (DefinitionId::Alignrate, "alignrate", 0),
    (DefinitionId::Willnet, "willnet", 0),
    (DefinitionId::Willdecay, "willdecay", 0),
    (DefinitionId::Decayrate, "decayrate", 0),
    (DefinitionId::Moralvel, "moralvel", 0),
    (DefinitionId::Fielddrift, "fielddrift", 0),
    (DefinitionId::Leanbare, "leanbare", 0),
    (DefinitionId::Will, "will", 0),
    (DefinitionId::Bendfn, "bendfn", 0),
    (DefinitionId::Frameloading, "frameloading", 0),
    (DefinitionId::HingeAlpha, "hingeA", 0),
    (DefinitionId::Accountability, "accountability", 0),
    (DefinitionId::Idcov, "idcov", 0),
    (DefinitionId::Rewardfield, "rewardfield", 0),
    (DefinitionId::Heldweight, "heldweight", 0),
    (DefinitionId::Rewardpotential, "rewardpotential", 0),
    (DefinitionId::Attenuation, "attenuation", 0),
    (DefinitionId::Biforce, "biforce", 0),
    (DefinitionId::HingeBeta, "hingeB", 0),
    (DefinitionId::Horizon, "horizon", 0),
    (DefinitionId::Nonreprfrac, "nonreprfrac", 0),
    (DefinitionId::Edgeload, "edgeload", 0),
    (DefinitionId::Cyclicshift, "cyclicshift", 0),
    (DefinitionId::Rootofunity, "rootofunity", 0),
    (DefinitionId::Jacgrowth, "jacgrowth", 0),
    (DefinitionId::Jaccouple, "jaccouple", 0),
    (DefinitionId::Recoveryfact, "recoveryfact", 0),
    (DefinitionId::Reports, "reports", 0),
    (DefinitionId::Frameoffsets, "frameoffsets", 0),
    (DefinitionId::Residuals, "residuals", 0),
    (DefinitionId::Anchorprior, "anchorprior", 0),
    (DefinitionId::WoodburyJay, "woodburyJ", 0),
    (DefinitionId::Woodburyd, "woodburyd", 0),
    (DefinitionId::Colourgainfamily, "colourgainfamily", 0),
    (DefinitionId::Colourspan, "colourspan", 0),
    (DefinitionId::Colourcoordinate, "colourcoordinate", 0),
];
fn oracle(expr: &ExprDraft, unicode: bool) -> String {
    oracle_in(expr, unicode, None)
}
fn test_binding(id: PrimitiveId) -> u8 {
    use PrimitiveId::{
        Add, Equal, Juxtapose, LessEqual, Multiply, Negate, Subscript, Subtract, Superscript,
        TightJoin, Times,
    };
    match id {
        Equal
        | LessEqual
        | PrimitiveId::Approximate
        | PrimitiveId::Equivalent
        | PrimitiveId::GreaterEqual
        | PrimitiveId::Less
        | PrimitiveId::Greater
        | PrimitiveId::MuchGreater
        | PrimitiveId::Iff
        | PrimitiveId::Member
        | PrimitiveId::LeftArrow
        | PrimitiveId::DoubleArrow
        | PrimitiveId::LessSimilar
        | PrimitiveId::MuchLess
        | PrimitiveId::LongMapsTo
        | PrimitiveId::MapsTo
        | PrimitiveId::NotEqual
        | PrimitiveId::NotMember
        | PrimitiveId::Parallel
        | PrimitiveId::Perpendicular
        | PrimitiveId::Proportional
        | PrimitiveId::Similar
        | PrimitiveId::StrictSubset
        | PrimitiveId::StrictSuperset
        | PrimitiveId::RightArrow
        | PrimitiveId::LongDoubleArrow
        | PrimitiveId::LongImplies
        | PrimitiveId::Implies => 1,
        Add | Subtract | PrimitiveId::PlusMinus => 2,
        Multiply | Times | PrimitiveId::Slash | PrimitiveId::Wedge => 3,
        PrimitiveId::Comma | PrimitiveId::Condition => 0,
        TightJoin | Juxtapose => 4,
        Negate | PrimitiveId::PlusMinusPrefix => 5,
        Subscript | Superscript | PrimitiveId::Restriction => 6,
        _ => 7,
    }
}
fn oracle_in(expr: &ExprDraft, unicode: bool, parent: Option<(PrimitiveId, usize)>) -> String {
    let ExprDraft::Call { callee, arguments } = expr else {
        return match expr {
            ExprDraft::Literal { value } => value.clone(),
            _ => panic!("oracle consumes closed ground calls"),
        };
    };
    let a: Vec<_> = arguments
        .iter()
        .enumerate()
        .map(|(index, e)| {
            oracle_in(
                e,
                unicode,
                match callee {
                    Callee::Primitive(id) => Some((*id, index)),
                    Callee::Definition(_) => None,
                },
            )
        })
        .collect();
    let bare = match callee {
        Callee::Primitive(id) => match id {
            PrimitiveId::CapitalDelta => if unicode { "Δ" } else { r"\Delta{}" }.into(),
            PrimitiveId::CapitalPhi => if unicode { "Φ" } else { r"\Phi{}" }.into(),
            PrimitiveId::CapitalPi => if unicode { "Π" } else { r"\Pi{}" }.into(),
            PrimitiveId::CapitalSigma => if unicode { "Σ" } else { r"\Sigma{}" }.into(),
            PrimitiveId::Angle => if unicode { "∠" } else { r"\angle{}" }.into(),
            PrimitiveId::Asterisk => if unicode { "∗" } else { r"\ast{}" }.into(),
            PrimitiveId::Bullet => if unicode { "∙" } else { r"\bullet{}" }.into(),
            PrimitiveId::Delta => if unicode { "δ" } else { r"\delta{}" }.into(),
            PrimitiveId::Dots => if unicode { "…" } else { r"\dots{}" }.into(),
            PrimitiveId::Ell => if unicode { "ℓ" } else { r"\ell{}" }.into(),
            PrimitiveId::Infinity => if unicode { "∞" } else { r"\infty{}" }.into(),
            PrimitiveId::Kappa => if unicode { "κ" } else { r"\kappa{}" }.into(),
            PrimitiveId::Partial => if unicode { "∂" } else { r"\partial{}" }.into(),
            PrimitiveId::Pi => if unicode { "π" } else { r"\pi{}" }.into(),
            PrimitiveId::Psi => if unicode { "ψ" } else { r"\psi{}" }.into(),
            PrimitiveId::Rho => if unicode { "ρ" } else { r"\rho{}" }.into(),
            PrimitiveId::Star => r"\star{}".into(),
            PrimitiveId::VariantPi => if unicode { "ϖ" } else { r"\varpi{}" }.into(),
            PrimitiveId::MediumBlackSquare => r"\blacksquare{}".into(),
            PrimitiveId::ArcTan => r"\arctan{}".into(),
            PrimitiveId::Cos => r"\cos{}".into(),
            PrimitiveId::Kernel => r"\ker{}".into(),
            PrimitiveId::Maximum => r"\max{}".into(),
            PrimitiveId::Minimum => r"\min{}".into(),
            PrimitiveId::Limit => r"\lim{}".into(),
            PrimitiveId::Integral => r"\int{}".into(),
            PrimitiveId::Sin => r"\sin{}".into(),
            PrimitiveId::Sum => r"\sum{}".into(),
            PrimitiveId::BigDirectSum => r"\bigoplus{}".into(),
            PrimitiveId::LongDoubleArrow => format!(
                "{}{}{}",
                a[0],
                if unicode {
                    "⟺"
                } else {
                    r"\Longleftrightarrow{}"
                },
                a[1]
            ),
            PrimitiveId::LongImplies => format!(
                "{}{}{}",
                a[0],
                if unicode { "⟹" } else { r"\Longrightarrow{}" },
                a[1]
            ),
            PrimitiveId::Implies => format!(
                "{}{}{}",
                a[0],
                if unicode { "⇒" } else { r"\Rightarrow{}" },
                a[1]
            ),
            PrimitiveId::Approximate => {
                format!(
                    "{}{}{}",
                    a[0],
                    if unicode { "≈" } else { r"\approx{}" },
                    a[1]
                )
            }
            PrimitiveId::Equivalent => {
                format!(
                    "{}{}{}",
                    a[0],
                    if unicode { "≡" } else { r"\equiv{}" },
                    a[1]
                )
            }
            PrimitiveId::GreaterEqual => {
                format!("{}{}{}", a[0], if unicode { "≥" } else { r"\ge{}" }, a[1])
            }
            PrimitiveId::Less => format!("{}<{}", a[0], a[1]),
            PrimitiveId::Greater => format!("{}>{}", a[0], a[1]),
            PrimitiveId::MuchGreater => {
                format!("{}{}{}", a[0], if unicode { "≫" } else { r"\gg{}" }, a[1])
            }
            PrimitiveId::Iff => {
                format!("{}{}{}", a[0], if unicode { "⟺" } else { r"\iff{}" }, a[1])
            }
            PrimitiveId::Member => {
                format!("{}{}{}", a[0], if unicode { "∈" } else { r"\in{}" }, a[1])
            }
            PrimitiveId::LeftArrow => format!(
                "{}{}{}",
                a[0],
                if unicode { "←" } else { r"\leftarrow{}" },
                a[1]
            ),
            PrimitiveId::DoubleArrow => format!(
                "{}{}{}",
                a[0],
                if unicode { "↔" } else { r"\leftrightarrow{}" },
                a[1]
            ),
            PrimitiveId::LessSimilar => format!(
                "{}{}{}",
                a[0],
                if unicode { "≲" } else { r"\lesssim{}" },
                a[1]
            ),
            PrimitiveId::MuchLess => {
                format!("{}{}{}", a[0], if unicode { "≪" } else { r"\ll{}" }, a[1])
            }
            PrimitiveId::LongMapsTo => format!(
                "{}{}{}",
                a[0],
                if unicode { "⟼" } else { r"\longmapsto{}" },
                a[1]
            ),
            PrimitiveId::MapsTo => {
                format!(
                    "{}{}{}",
                    a[0],
                    if unicode { "↦" } else { r"\mapsto{}" },
                    a[1]
                )
            }
            PrimitiveId::NotEqual => {
                format!("{}{}{}", a[0], if unicode { "≠" } else { r"\ne{}" }, a[1])
            }
            PrimitiveId::NotMember => {
                format!(
                    "{}{}{}",
                    a[0],
                    if unicode { "∉" } else { r"\notin{}" },
                    a[1]
                )
            }
            PrimitiveId::Parallel => format!("{}\\parallel{{}}{}", a[0], a[1]),
            PrimitiveId::Perpendicular => format!("{}\\perp{{}}{}", a[0], a[1]),
            PrimitiveId::Proportional => {
                format!(
                    "{}{}{}",
                    a[0],
                    if unicode { "∝" } else { r"\propto{}" },
                    a[1]
                )
            }
            PrimitiveId::Similar => {
                format!("{}{}{}", a[0], if unicode { "∼" } else { r"\sim{}" }, a[1])
            }
            PrimitiveId::StrictSubset => format!(
                "{}{}{}",
                a[0],
                if unicode { "⊊" } else { r"\subsetneq{}" },
                a[1]
            ),
            PrimitiveId::StrictSuperset => format!(
                "{}{}{}",
                a[0],
                if unicode { "⊋" } else { r"\supsetneq{}" },
                a[1]
            ),
            PrimitiveId::RightArrow => {
                format!("{}{}{}", a[0], if unicode { "→" } else { r"\to{}" }, a[1])
            }
            PrimitiveId::Wedge => format!(
                "{}{}{}",
                a[0],
                if unicode { "∧" } else { r"\wedge{}" },
                a[1]
            ),
            PrimitiveId::PlusMinus => {
                format!("{}{}{}", a[0], if unicode { "±" } else { r"\pm{}" }, a[1])
            }
            PrimitiveId::Bar => format!("\\bar{{{}}}", a[0]),
            PrimitiveId::Hat => format!("\\hat{{{}}}", a[0]),
            PrimitiveId::Overline => format!("\\overline{{{}}}", a[0]),
            PrimitiveId::WideHat => format!("\\widehat{{{}}}", a[0]),
            PrimitiveId::WideTilde => format!("\\widetilde{{{}}}", a[0]),
            PrimitiveId::SquareRoot => format!("\\sqrt{{{}}}", a[0]),
            PrimitiveId::PlusMinusPrefix => format!("\\pm{{}}{}", a[0]),
            PrimitiveId::Braces => format!("{}{}{}", r"\{", a[0], r"\}"),
            PrimitiveId::Absolute => format!("{}{}{}", r"|", a[0], r"|"),
            PrimitiveId::Norm => format!("{}{}{}", r"\lVert ", a[0], r"\rVert{}"),
            PrimitiveId::AngleBrackets => format!("{}{}{}", r"\langle ", a[0], r"\rangle{}"),
            PrimitiveId::Root => format!("\\sqrt[{{{}}}]{{{}}}", a[0], a[1]),
            PrimitiveId::Comma => format!("{},{}", a[0], a[1]),
            PrimitiveId::Alpha => if unicode { "α" } else { r"\alpha{}" }.into(),
            PrimitiveId::Beta => if unicode { "β" } else { r"\beta{}" }.into(),
            PrimitiveId::Omega => if unicode { "ω" } else { r"\omega{}" }.into(),
            PrimitiveId::CapitalOmega => if unicode { "Ω" } else { r"\Omega{}" }.into(),
            PrimitiveId::CapitalXi => if unicode { "Ξ" } else { r"\Xi{}" }.into(),
            PrimitiveId::Chi => if unicode { "χ" } else { r"\chi{}" }.into(),
            PrimitiveId::Eta => if unicode { "η" } else { r"\eta{}" }.into(),
            PrimitiveId::Lambda => if unicode { "λ" } else { r"\lambda{}" }.into(),
            PrimitiveId::Mu => if unicode { "μ" } else { r"\mu{}" }.into(),
            PrimitiveId::Phi => if unicode { "ϕ" } else { r"\phi{}" }.into(),
            PrimitiveId::Tau => if unicode { "τ" } else { r"\tau{}" }.into(),
            PrimitiveId::Theta => if unicode { "θ" } else { r"\theta{}" }.into(),
            PrimitiveId::VariantEpsilon => if unicode { "ε" } else { r"\varepsilon{}" }.into(),
            PrimitiveId::Zeta => if unicode { "ζ" } else { r"\zeta{}" }.into(),
            PrimitiveId::Nabla => if unicode { "∇" } else { r"\nabla{}" }.into(),
            PrimitiveId::LessEqual => {
                format!("{}{}{}", a[0], if unicode { "≤" } else { r"\le{}" }, a[1])
            }
            PrimitiveId::UprightActual => r"\mathrm{actual}".into(),
            PrimitiveId::UprightAnch => r"\mathrm{anch}".into(),
            PrimitiveId::UprightAuth => r"\mathrm{auth}".into(),
            PrimitiveId::UprightAuthor => r"\mathrm{author}".into(),
            PrimitiveId::UprightBio => r"\mathrm{bio}".into(),
            PrimitiveId::UprightBld => r"\mathrm{bld}".into(),
            PrimitiveId::UprightCap => r"\mathrm{cap}".into(),
            PrimitiveId::UprightCertificate => r"\mathrm{certificate}".into(),
            PrimitiveId::UprightCol => r"\mathrm{col}".into(),
            PrimitiveId::UprightCrit => r"\mathrm{crit}".into(),
            PrimitiveId::UprightDeep => r"\mathrm{deep}".into(),
            PrimitiveId::UprightDef => r"\mathrm{def}".into(),
            PrimitiveId::UprightDir => r"\mathrm{dir}".into(),
            PrimitiveId::UprightEff => r"\mathrm{eff}".into(),
            PrimitiveId::UprightEnemy => r"\mathrm{enemy}".into(),
            PrimitiveId::UprightEnl => r"\mathrm{enl}".into(),
            PrimitiveId::UprightEv => r"\mathrm{ev}".into(),
            PrimitiveId::UprightExp => r"\mathrm{exp}".into(),
            PrimitiveId::UprightFab => r"\mathrm{fab}".into(),
            PrimitiveId::UprightFact => r"\mathrm{fact}".into(),
            PrimitiveId::UprightFund => r"\mathrm{fund}".into(),
            PrimitiveId::UprightHon => r"\mathrm{hon}".into(),
            PrimitiveId::UprightId => r"\mathrm{id}".into(),
            PrimitiveId::UprightIm => r"\mathrm{im}".into(),
            PrimitiveId::UprightInfo => r"\mathrm{info}".into(),
            PrimitiveId::UprightInt => r"\mathrm{int}".into(),
            PrimitiveId::UprightLoop => r"\mathrm{loop}".into(),
            PrimitiveId::UprightMaint => r"\mathrm{maint}".into(),
            PrimitiveId::UprightNar => r"\mathrm{nar}".into(),
            PrimitiveId::UprightNull => r"\mathrm{null}".into(),
            PrimitiveId::UprightOp => r"\mathrm{op}".into(),
            PrimitiveId::UprightPool => r"\mathrm{pool}".into(),
            PrimitiveId::UprightRate => r"\mathrm{rate}".into(),
            PrimitiveId::UprightRdr => r"\mathrm{rdr}".into(),
            PrimitiveId::UprightRec => r"\mathrm{rec}".into(),
            PrimitiveId::UprightRelease => r"\mathrm{release}".into(),
            PrimitiveId::UprightRep => r"\mathrm{rep}".into(),
            PrimitiveId::UprightRes => r"\mathrm{res}".into(),
            PrimitiveId::UprightRight => r"\mathrm{right}".into(),
            PrimitiveId::UprightRot => r"\mathrm{rot}".into(),
            PrimitiveId::UprightSelf => r"\mathrm{self}".into(),
            PrimitiveId::UprightSev => r"\mathrm{sev}".into(),
            PrimitiveId::UprightSn => r"\mathrm{sn}".into(),
            PrimitiveId::UprightSpan => r"\mathrm{span}".into(),
            PrimitiveId::UprightStock => r"\mathrm{stock}".into(),
            PrimitiveId::UprightTremor => r"\mathrm{tremor}".into(),
            PrimitiveId::UprightVel => r"\mathrm{vel}".into(),
            PrimitiveId::UprightVer => r"\mathrm{ver}".into(),
            PrimitiveId::UprightWedge => r"\mathrm{wedge}".into(),
            PrimitiveId::OperatorUpperIm => r"\operatorname{Im}".into(),
            PrimitiveId::OperatorRealPart => r"\operatorname{Re}".into(),
            PrimitiveId::OperatorVar => r"\operatorname{Var}".into(),
            PrimitiveId::OperatorCol => r"\operatorname{col}".into(),
            PrimitiveId::OperatorColour => r"\operatorname{colour}".into(),
            PrimitiveId::OperatorLowerIm => r"\operatorname{im}".into(),
            PrimitiveId::OperatorIntegrity => r"\operatorname{integrity}".into(),
            PrimitiveId::OperatorReport => r"\operatorname{report}".into(),
            PrimitiveId::OperatorSign => r"\operatorname{sign}".into(),
            PrimitiveId::OperatorStake => r"\operatorname{stake}".into(),
            PrimitiveId::OperatorSupp => r"\operatorname{supp}".into(),
            PrimitiveId::OperatorReach => r"\operatorname{reach}".into(),
            PrimitiveId::OperatorInfo => r"\operatorname{info}".into(),
            PrimitiveId::OperatorVerdict => r"\operatorname{verdict}".into(),
            PrimitiveId::OperatorDiag => r"\operatorname{diag}".into(),
            PrimitiveId::OperatorRank => r"\operatorname{rank}".into(),
            PrimitiveId::OperatorArgMax => r"\operatorname*{arg\,max}".into(),
            PrimitiveId::OperatorArgMin => r"\operatorname*{arg\,min}".into(),
            PrimitiveId::Bold => format!("\\mathbf{{{}}}", a[0]),
            PrimitiveId::SansSerif => format!("\\mathsf{{{}}}", a[0]),
            PrimitiveId::Blackboard => format!("\\mathbb{{{}}}", a[0]),
            PrimitiveId::Calligraphic => format!("{}{{{}}}", r"\mathcal", a[0]),
            PrimitiveId::UprightVir => r"\mathrm{vir}".into(),
            PrimitiveId::UprightS => r"\mathrm{S}".into(),
            PrimitiveId::UprightNet => r"\mathrm{net}".into(),
            PrimitiveId::Sigma => if unicode { "σ" } else { r"\sigma{}" }.into(),
            PrimitiveId::Gamma => if unicode { "γ" } else { r"\gamma{}" }.into(),
            PrimitiveId::Dot => format!("\\dot{{{}}}", a[0]),
            PrimitiveId::Underbrace => format!("\\underbrace{{{}}}_{{{}}}", a[0], a[1]),
            PrimitiveId::Times => format!(
                "{}{}{}",
                a[0],
                if unicode { "×" } else { r"\times{}" },
                a[1]
            ),
            PrimitiveId::Subtract => format!("{}{}{}", a[0], if unicode { "−" } else { "-" }, a[1]),
            PrimitiveId::TightJoin => format!("{}{}", a[0], a[1]),
            PrimitiveId::Fraction => format!("\\frac{{{}}}{{{}}}", a[0], a[1]),
            PrimitiveId::Subscript => format!("{{{}}}_{{{}}}", a[0], a[1]),
            PrimitiveId::Superscript => format!("{{{}}}^{{{}}}", a[0], a[1]),
            PrimitiveId::Add => {
                if let ExprDraft::Call {
                    callee: Callee::Primitive(PrimitiveId::Negate),
                    arguments: negated,
                } = &arguments[1]
                {
                    format!(
                        "{}{}{}",
                        a[0],
                        if unicode { "−" } else { "-" },
                        oracle_in(&negated[0], unicode, Some((PrimitiveId::Add, 1)))
                    )
                } else {
                    format!("{}+{}", a[0], a[1])
                }
            }
            PrimitiveId::Equal => format!("{}={}", a[0], a[1]),
            PrimitiveId::Negate => format!("{{{}{}}}", if unicode { "−" } else { "-" }, a[0]),
            PrimitiveId::Multiply => {
                format!("{}{}{}", a[0], if unicode { "⋅" } else { r"\cdot{}" }, a[1])
            }
            PrimitiveId::Juxtapose => format!("{{{}}}\\,{{{}}}", a[0], a[1]),
            PrimitiveId::Parentheses => format!("({})", a[0]),
            PrimitiveId::Dimension => format!("[{}]", a[0]),
            PrimitiveId::NumberSign => r"\#".into(),
            PrimitiveId::Nu => if unicode { "ν" } else { r"\nu{}" }.into(),
            PrimitiveId::VariantRho => if unicode { "ϱ" } else { r"\varrho{}" }.into(),
            PrimitiveId::ForAll => if unicode { "∀" } else { r"\forall{}" }.into(),
            PrimitiveId::PrimeMark => r"\prime{}".into(),
            PrimitiveId::AsteriskMark => r"\ast{}".into(),
            PrimitiveId::ParallelMark => r"\parallel{}".into(),
            PrimitiveId::EmptyIndex => r"\mathord{}".into(),
            PrimitiveId::Condition => format!("{}:{}", a[0], a[1]),
            PrimitiveId::Restriction => format!(r"{{{}}}\big|_{{{}}}", a[0], a[1]),
            PrimitiveId::Exists => if unicode { "∃" } else { r"\exists{}" }.into(),
            PrimitiveId::UprightK => r"\mathrm{K}".into(),
            PrimitiveId::UprightLowerA => r"\mathrm{a}".into(),
            PrimitiveId::Slash => format!("{}/{}", a[0], a[1]),
            PrimitiveId::PlusMark => "{+}".into(),
            PrimitiveId::MinusMark => (if unicode { "{−}" } else { "{-}" }).into(),
            PrimitiveId::PerpendicularMark => r"{\perp}".into(),
            PrimitiveId::CenteredDotMark => r"{\cdot}".into(),
        },
        Callee::Definition(id) if !unicode => {
            let command = match id {
                DefinitionId::CoefficientOne => r"\FtooQCoefficientOne",
                DefinitionId::CoefficientThree => r"\FtooQCoefficientThree",
                DefinitionId::CoefficientOneValue => r"\FtooOCoefficientOneValue",
                DefinitionId::CoefficientThreeValue => r"\FtooOCoefficientThreeValue",
                DefinitionId::FirstCoefficient => r"\FtooAFirstCoefficient",
                DefinitionId::Dimension => r"\FtooNDimension",
                DefinitionId::Product => r"\FtooNProduct",
                DefinitionId::Comovfield => r"\comovfield",
                DefinitionId::Readout => r"\readout",
                DefinitionId::Willvirtue => r"\willvirtue",
                DefinitionId::Gensym => r"\gensym",
                DefinitionId::Alignrate => r"\alignrate",
                DefinitionId::Willnet => r"\willnet",
                DefinitionId::Willdecay => r"\willdecay",
                id => return format!("\\{}{{}}", id.token()),
            };
            format!(
                "{command}{}",
                if a.is_empty() {
                    "{}".into()
                } else {
                    a.iter()
                        .enumerate()
                        .fold(String::new(), |mut out, (index, s)| {
                            let operand_binding = match &arguments[index] {
                                ExprDraft::Call {
                                    callee: Callee::Primitive(id),
                                    ..
                                } => test_binding(*id),
                                ExprDraft::Call {
                                    callee: Callee::Definition(DefinitionId::Product),
                                    ..
                                } => 3,
                                _ => 6,
                            };
                            if *id == DefinitionId::Product
                                && (operand_binding < 3 || (operand_binding == 3 && index != 0))
                            {
                                write!(out, "{{({s})}}").unwrap();
                            } else {
                                write!(out, "{{{s}}}").unwrap();
                            }
                            out
                        })
                }
            )
        }
        Callee::Definition(id) => match id {
            DefinitionId::Generated(_) => {
                unreachable!("authored-seed oracle contains no diagnostic entries")
            }
            DefinitionId::CoefficientOne => ONE.into(),
            DefinitionId::CoefficientThree => THREE.into(),
            DefinitionId::CoefficientOneValue => pending(&format!("{ONE}=\\frac{{1}}{{3}}")),
            DefinitionId::CoefficientThreeValue => {
                pending(&format!("{THREE}={{−\\frac{{1}}{{45}}}}"))
            }
            DefinitionId::FirstCoefficient => pending(ONE),
            DefinitionId::Dimension => format!("[{}]", a[0]),
            DefinitionId::Product => format!(
                "{}⋅{}",
                oracle_in(&arguments[0], unicode, Some((PrimitiveId::Multiply, 0))),
                oracle_in(&arguments[1], unicode, Some((PrimitiveId::Multiply, 1)))
            ),
            DefinitionId::Comovfield => "S".into(),
            DefinitionId::Readout => r"\mathcal{M}".into(),
            DefinitionId::Willvirtue => r"{ω}^{\mathrm{vir}}".into(),
            DefinitionId::Gensym => r"{A}_{\mathrm{S}}".into(),
            DefinitionId::Alignrate => r"\dot{σ}".into(),
            DefinitionId::Willnet => r"{ω}_{\mathrm{net}}".into(),
            DefinitionId::Willdecay => "γσ".into(),
            DefinitionId::Decayrate => "γ".into(),
            DefinitionId::Moralvel => "s".into(),
            DefinitionId::Fielddrift => "F".into(),
            DefinitionId::Leanbare => "σ".into(),
            DefinitionId::Will => "ω".into(),
            DefinitionId::Bendfn => "ϕ".into(),
            DefinitionId::Frameloading => "Z".into(),
            DefinitionId::HingeAlpha => "a".into(),
            DefinitionId::Accountability => "A".into(),
            DefinitionId::Idcov => "Ω".into(),
            DefinitionId::Rewardfield => "R".into(),
            DefinitionId::Heldweight => "λ".into(),
            DefinitionId::Rewardpotential => "D".into(),
            DefinitionId::Attenuation => "η".into(),
            DefinitionId::Biforce | DefinitionId::Jaccouple => "β".into(),
            DefinitionId::HingeBeta => "b".into(),
            DefinitionId::Horizon => "τ".into(),
            DefinitionId::Nonreprfrac => "V".into(),
            DefinitionId::Edgeload => "I".into(),
            DefinitionId::Cyclicshift => "P".into(),
            DefinitionId::Rootofunity => "ζ".into(),
            DefinitionId::Jacgrowth => "α".into(),
            DefinitionId::Recoveryfact => "μ".into(),
            DefinitionId::Reports => "x".into(),
            DefinitionId::Frameoffsets => "θ".into(),
            DefinitionId::Residuals => "ε".into(),
            DefinitionId::Anchorprior => "B".into(),
            DefinitionId::WoodburyJay => "J".into(),
            DefinitionId::Woodburyd => "d".into(),
            DefinitionId::Colourgainfamily => "g".into(),
            DefinitionId::Colourspan => "Ξ".into(),
            DefinitionId::Colourcoordinate => "χ".into(),
        },
    };
    let Some((parent_id, index)) = parent else {
        return bare;
    };
    let id = match callee {
        Callee::Primitive(id) => Some(*id),
        Callee::Definition(
            DefinitionId::CoefficientOneValue | DefinitionId::CoefficientThreeValue,
        ) => Some(PrimitiveId::Equal),
        Callee::Definition(DefinitionId::Product) => Some(PrimitiveId::Multiply),
        Callee::Definition(_) => None,
    };
    let Some(id) = id else { return bare };
    if test_binding(parent_id) >= 7
        || (matches!(parent_id, PrimitiveId::Subscript | PrimitiveId::Superscript) && index == 1)
    {
        return bare;
    }
    let group = test_binding(id) < test_binding(parent_id)
        || (test_binding(id) == test_binding(parent_id)
            && (index != 0 || test_binding(parent_id) == 1)
            && test_binding(parent_id) <= 4);
    if group {
        if matches!(parent_id, PrimitiveId::Juxtapose | PrimitiveId::TightJoin)
            && test_binding(id) == test_binding(parent_id)
        {
            format!("{{{bare}}}")
        } else {
            format!("({bare})")
        }
    } else {
        bare
    }
}

#[test]
fn complete_row_key_invocation_and_both_form_inventory() {
    use std::collections::BTreeMap;
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::retained_notation(&book).unwrap();
    let ground = |arity: usize| {
        ["x", "y"][..arity]
            .iter()
            .map(|s| literal(s))
            .collect::<Vec<_>>()
    };
    let mut expected = BTreeMap::new();
    for (id, token, arity) in DEFINITIONS {
        expected.insert(
            (token, "base".to_string()),
            definition(id.clone(), ground(arity)),
        );
        if arity > 0 {
            expected.insert(
                (token, "compound".into()),
                definition(
                    id.clone(),
                    ground(arity)
                        .into_iter()
                        .map(|e| primitive(PrimitiveId::Add, vec![e, literal("1")]))
                        .collect(),
                ),
            );
            for index in 0..arity {
                for (name, arg) in [
                    ("alpha", primitive(PrimitiveId::Alpha, vec![])),
                    ("pending", definition(DefinitionId::CoefficientOne, vec![])),
                    (
                        "nested-dimension",
                        definition(DefinitionId::Dimension, vec![literal("x")]),
                    ),
                    (
                        "nested-product",
                        definition(DefinitionId::Product, vec![literal("x"), literal("y")]),
                    ),
                ] {
                    let mut args = ground(arity);
                    args[index] = arg;
                    expected.insert(
                        (token, format!("slot-{index}-{name}")),
                        definition(id.clone(), args),
                    );
                }
            }
        }
    }
    // Owners distinguish the primitive dimension from its project constructor.
    let mut expected: BTreeMap<_, _> = expected
        .into_iter()
        .map(|((token, case), expr)| ((format!("definition:{token}"), case), expr))
        .collect();
    for (id, token, arity) in PRIMITIVES {
        expected.insert(
            (format!("primitive:{token}"), "base".into()),
            primitive(id, ground(arity)),
        );
        if id == PrimitiveId::Bold {
            expected.insert(
                (format!("primitive:{token}"), "digit-1".into()),
                primitive(id, vec![literal("1")]),
            );
        }
        if id.operation().font_role().is_some() {
            continue;
        }
        for index in 0..arity {
            for (inner, name, inner_arity) in PRIMITIVES {
                let mut args = ground(arity);
                args[index] = primitive(inner, ground(inner_arity));
                expected.insert(
                    (
                        format!("primitive:{token}"),
                        format!("argument-{index}-primitive-{name}"),
                    ),
                    primitive(id, args),
                );
            }
        }
    }
    let actual: BTreeMap<_, _> = sweep::cases(&n)
        .into_iter()
        .map(|(owner, case, expr)| {
            let name = match owner {
                RenderOwner::Definition(id) => format!("definition:{}", id.token()),
                RenderOwner::Primitive(id) => format!("primitive:{}", id.token()),
                RenderOwner::Expression => unreachable!(),
            };
            ((name, case), expr)
        })
        .collect();
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 20_732);
    for (owner, case, expr) in sweep::cases(&n) {
        let checked = ftoo_manifest::check_expression(&n, expr).unwrap();
        for target in [RenderTarget::Macro, RenderTarget::Unicode] {
            assert_eq!(
                render::expression(None, &n, checked.draft(), target, owner.clone(), &case)
                    .unwrap()
                    .source,
                oracle(checked.draft(), target == RenderTarget::Unicode),
                "{owner:?}/{case}/{target:?}"
            );
        }
    }
}

#[test]
fn nullary_boundaries_operators_and_nested_contexts() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::retained_notation(&book).unwrap();
    let mut operands = vec![
        primitive(PrimitiveId::Alpha, vec![]),
        primitive(PrimitiveId::Beta, vec![]),
    ];
    operands.extend(
        DEFINITIONS
            .into_iter()
            .filter(|(_, _, arity)| *arity == 0)
            .map(|(id, _, _)| definition(id, vec![])),
    );
    for operand in operands {
        for suffix in [
            literal("x"),
            literal("1"),
            primitive(PrimitiveId::Alpha, vec![]),
            primitive(PrimitiveId::Superscript, vec![literal("x"), literal("2")]),
            primitive(PrimitiveId::Fraction, vec![literal("1"), literal("3")]),
        ] {
            let expr = primitive(PrimitiveId::Juxtapose, vec![operand.clone(), suffix]);
            for target in [RenderTarget::Macro, RenderTarget::Unicode] {
                assert_eq!(
                    render::expression(
                        None,
                        &n,
                        &expr,
                        target,
                        RenderOwner::Expression,
                        "boundary"
                    )
                    .unwrap()
                    .source,
                    oracle(&expr, target == RenderTarget::Unicode)
                );
            }
        }
    }
    for id in [PrimitiveId::Add, PrimitiveId::Multiply, PrimitiveId::Equal] {
        for args in [
            vec![primitive(PrimitiveId::Alpha, vec![]), literal("x")],
            vec![literal("x"), primitive(PrimitiveId::Beta, vec![])],
        ] {
            let expr = primitive(id, args);
            for target in [RenderTarget::Macro, RenderTarget::Unicode] {
                assert_eq!(
                    render::expression(
                        None,
                        &n,
                        &expr,
                        target,
                        RenderOwner::Expression,
                        "operator"
                    )
                    .unwrap()
                    .source,
                    oracle(&expr, target == RenderTarget::Unicode)
                );
            }
        }
    }
    let chars: Vec<_> = r"\alpha{}#1".chars().collect();
    assert_eq!(chars, ['\\', 'a', 'l', 'p', 'h', 'a', '{', '}', '#', '1']);
}

#[test]
fn source_grouping_and_operator_spelling_are_bound_to_the_parsed_tree() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let cases = [
        ("g=0", "g=0"),
        (r"X=g\cdot f", r"X=g\cdot{}f"),
        ("-1", "-1"),
        ("a-b", "a-b"),
        ("a+-b", "a+-b"),
        ("-x^2", "-{x}^{2}"),
        ("(-x)^2", "{(-x)}^{2}"),
        ("a-(b-c)", "a-(b-c)"),
        ("a-{b-c}", "a-{b-c}"),
    ];
    for (source, wanted) in cases {
        let parsed = ftoo_manifest::parse_assembly_math(&n, source).unwrap();
        let actual = render::expression_with_print(
            None,
            &n,
            parsed.draft(),
            RenderTarget::Macro,
            RenderOwner::Expression,
            "source-grouping",
            Some(parsed.print()),
        )
        .unwrap();
        assert_eq!(actual.source, wanted, "{source}");
        let reparsed = ftoo_manifest::parse_assembly_math(&n, &actual.source).unwrap();
        assert_eq!(
            n.expanded_draft(parsed.draft()),
            n.expanded_draft(reparsed.draft()),
            "{source}"
        );
    }
    for source in [r"\frac{a+b}{c-d}", "x^{a+b}", "(g=0)"] {
        let parsed = ftoo_manifest::parse_assembly_math(&n, source).unwrap();
        let actual = render::expression_with_print(
            None,
            &n,
            parsed.draft(),
            RenderTarget::Macro,
            RenderOwner::Expression,
            "source-grouping",
            Some(parsed.print()),
        )
        .unwrap();
        let reparsed = ftoo_manifest::parse_assembly_math(&n, &actual.source).unwrap();
        assert_eq!(
            n.expanded_draft(parsed.draft()),
            n.expanded_draft(reparsed.draft()),
            "{source}"
        );
        if source == "(g=0)" {
            assert_eq!(actual.source, source);
        }
    }
    let grouped = ftoo_manifest::parse_assembly_math(&n, "a-{b-c}").unwrap();
    let refusal = render::expression_with_print(
        None,
        &n,
        grouped.draft(),
        RenderTarget::Macro,
        RenderOwner::Expression,
        "missing-group",
        Some(&[]),
    )
    .unwrap_err();
    assert!(format!("{refusal:?}").contains("missing source grouping"));
    let minus = ftoo_manifest::parse_assembly_math(&n, "a-b").unwrap();
    let altered = render::expression_with_print(
        None,
        &n,
        minus.draft(),
        RenderTarget::Macro,
        RenderOwner::Expression,
        "missing-minus",
        Some(&[]),
    )
    .unwrap();
    assert_ne!(altered.source, "a-b");
}

#[test]
fn source_free_children_use_parent_binding_and_operand_position() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let sum = primitive(PrimitiveId::Add, vec![literal("a"), literal("b")]);
    let product = primitive(PrimitiveId::Multiply, vec![sum, literal("c")]);
    let subtract = primitive(PrimitiveId::Subtract, vec![literal("b"), literal("c")]);
    let nested = primitive(PrimitiveId::Subtract, vec![literal("a"), subtract]);
    for (draft, wanted) in [(product, "(a+b)\\cdot{}c"), (nested, "a-(b-c)")] {
        let rendered = render::expression(
            None,
            &n,
            &draft,
            RenderTarget::Macro,
            RenderOwner::Expression,
            "binding",
        )
        .unwrap();
        assert_eq!(rendered.source, wanted);
        let reparsed = ftoo_manifest::parse_assembly_math(&n, &rendered.source).unwrap();
        assert_eq!(
            render::normalized_reparse(&rendered, reparsed.draft()),
            Some(draft.clone())
        );
        let mut without_print_record = rendered;
        without_print_record.printer_group.clear();
        assert_ne!(
            render::normalized_reparse(&without_print_record, reparsed.draft()),
            Some(draft)
        );
    }
    let inline_subtract = primitive(PrimitiveId::Subtract, vec![literal("a"), literal("b")]);
    let mut rendered = render::expression(
        None,
        &n,
        &inline_subtract,
        RenderTarget::Macro,
        RenderOwner::Expression,
        "binding",
    )
    .unwrap();
    assert_eq!(rendered.source, "a-b");
    assert_eq!(rendered.printer_subtract.len(), 1);
    assert_eq!(rendered.printer_subtract[0], Vec::<usize>::new());
    let reparsed = ftoo_manifest::parse_assembly_math(&n, &rendered.source).unwrap();
    assert_ne!(reparsed.draft(), &inline_subtract);
    assert_eq!(
        render::normalized_reparse(&rendered, reparsed.draft()),
        Some(inline_subtract.clone())
    );
    rendered.printer_subtract.clear();
    assert_ne!(
        render::normalized_reparse(&rendered, reparsed.draft()),
        Some(inline_subtract)
    );
}

#[test]
fn joined_gradient_and_nested_operators_reparse_structurally() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let gradient = primitive(
        PrimitiveId::Juxtapose,
        vec![primitive(PrimitiveId::Nabla, vec![]), literal("f")],
    );
    let multiply = primitive(PrimitiveId::Multiply, vec![literal("a"), literal("b")]);
    let joined = primitive(PrimitiveId::Juxtapose, vec![literal("a"), multiply.clone()]);
    let cases = [
        primitive(PrimitiveId::Multiply, vec![gradient.clone(), literal("c")]),
        joined,
        primitive(
            PrimitiveId::Negate,
            vec![primitive(PrimitiveId::Negate, vec![gradient.clone()])],
        ),
        primitive(
            PrimitiveId::Superscript,
            vec![gradient.clone(), literal("2")],
        ),
        primitive(
            PrimitiveId::Subtract,
            vec![
                primitive(PrimitiveId::Subtract, vec![literal("a"), literal("b")]),
                literal("c"),
            ],
        ),
        primitive(
            PrimitiveId::Subtract,
            vec![
                literal("a"),
                primitive(PrimitiveId::Subtract, vec![literal("b"), literal("c")]),
            ],
        ),
        primitive(PrimitiveId::Parentheses, vec![gradient]),
    ];
    for (index, draft) in cases.iter().enumerate() {
        for target in [RenderTarget::Macro, RenderTarget::Unicode] {
            let rendered = render::expression(
                None,
                &n,
                draft,
                target,
                RenderOwner::Expression,
                "joined-structure",
            )
            .unwrap();
            let parsed = ftoo_manifest::parse_assembly_math(&n, &rendered.source).unwrap();
            let normalized = render::normalized_reparse(&rendered, parsed.draft()).unwrap();
            assert!(
                n.same_expanded_draft(draft, &normalized),
                "{index} {target:?}: {}",
                rendered.source
            );
        }
    }
}

#[test]
fn support_required_source_spelling_reparses_both_emissions() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    super::with_preparation(None, &catalogue, |prepared| -> Result<()> {
        for source in [
            "g=0",
            r"X=g\cdot f",
            "-1",
            "a-b",
            "a+-b",
            r"\FtooNProduct{a}{b}",
            r"\FtooNProduct{(a+b)}{c}",
        ] {
            let parsed = ftoo_manifest::parse_assembly_math(&catalogue, source).unwrap();
            let print = parsed.print().to_vec();
            let expression = prepared.check_expression(parsed.into_draft())?;
            for target in [RenderTarget::Macro, RenderTarget::Unicode] {
                expression.render_source(target, &print)?;
            }
        }
        let changed = ftoo_manifest::parse_assembly_math(&catalogue, "a-b").unwrap();
        let error = binary_minus_preserved(&[], changed.print()).unwrap_err();
        let detail = format!("{error:?}");
        assert!(detail.contains("M053"), "{detail}");
        assert!(detail.contains("binary-minus intent"), "{detail}");
        let source = r"\FtooNProduct{a+b}{c}";
        let parsed = ftoo_manifest::parse_assembly_math(&catalogue, source).unwrap();
        let print = parsed.print().to_vec();
        let expression = prepared.check_expression(parsed.into_draft())?;
        for target in [RenderTarget::Macro, RenderTarget::Unicode] {
            let error = expression.render_source(target, &print).unwrap_err();
            let detail = format!("{error:?}");
            assert!(detail.contains("M051"), "{detail}");
            assert!(
                detail.contains("missing source grouping for operand"),
                "{detail}"
            );
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn support_required_corpus_carrier_reparses_with_bound_intent() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let checked = ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, "a\\le b")
        .unwrap()
        .check_corpus()
        .unwrap();
    let prepared = prepare_notation(&catalogue).unwrap();
    let carrier = prepared.bind_corpus(checked).unwrap();
    for target in [RenderTarget::Macro, RenderTarget::Unicode] {
        carrier.render_source(target).unwrap();
        carrier.render_display_source(target).unwrap();
    }
    let parsed = ftoo_manifest::parse_assembly_math(&catalogue, "a-{b-c}").unwrap();
    let expression = prepared.check_expression(parsed.into_draft()).unwrap();
    let missing = expression
        .render_source(RenderTarget::Macro, &[])
        .unwrap_err();
    assert!(format!("{missing:?}").contains("missing source grouping"));
    let inconsistent = expression
        .render_source(
            RenderTarget::Unicode,
            &[ftoo_manifest::MathPrintEvent {
                path: vec![99],
                kind: ftoo_manifest::MathPrintKind::InvisibleGroup,
                bytes: 0..0,
            }],
        )
        .unwrap_err();
    let detail = format!("{inconsistent:?}");
    assert!(
        detail.contains("M051") || detail.contains("M053"),
        "{detail}"
    );
}

#[test]
fn support_required_corpus_display_real_leaves() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let prepared = prepare_notation(&catalogue).unwrap();
    for source in [
        r"\readout",
        r"\operatorname{col}(x)",
        r"\operatorname{Var}(x)",
        r"\operatorname{Re}(x)",
        r"\operatorname{Im}(x)",
        r"\operatorname{sign}(x)",
        r"\operatorname{supp}(x)",
        r"x\sp{2}>y\sb{j}",
        r"x<y",
        r"\lim_{R_{\mathrm{cap}}\to\infty}\operatorname{integrity}(R_{\mathrm{cap}})=q.",
        r"\text{ is identified}",
        r"\text{defined where }",
        r"\text{unbias + independence; (net).}",
        "\\text{one --- two\n    three}",
        r"\text{plurality}",
        r"\text{converter}",
        r"\text{structure}",
        r"\text{goods}",
        r"\anchormetric",
        r"\text{flat public metric}",
        r"\text{persons}",
        r"\currency{i}{j}",
        r"\text{curved interpersonal currency}",
        r"\text{traits}",
        r"\text{none}",
        r"\text{non-normable profile}",
        r"\spanregressordesign\transpose\spanregressordesign = \countof",
        "1",
        r"\meancolourgain",
        r"\meansqcolourgain",
        r"\operatorname{Var}(\widehat{\recoveryfact}) = \spannoisevariance\,\frac{\meansqcolourgain}{\countof\,\varcolourgain}.",
    ] {
        let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, source)
            .unwrap_or_else(|fault| panic!("{source}: {fault:?}"));
        let checked = parsed
            .check_corpus()
            .unwrap_or_else(|fault| panic!("{source}: {fault:?}"));
        let carrier = prepared.bind_corpus(checked).unwrap();
        for target in [RenderTarget::Macro, RenderTarget::Unicode] {
            let rendered = carrier
                .render_display_source(target)
                .unwrap_or_else(|fault| panic!("{source}: {target:?}: {fault:?}"));
            if source.starts_with(r"\lim") || matches!(source, "x<y" | r"x\sp{2}>y\sb{j}") {
                let mathml = katex::invoke_mathml_display(&prepared.support, rendered.source())
                    .unwrap()
                    .unwrap();
                let expected = if source.starts_with(r"\lim") {
                    "<munder>"
                } else if source == "x<y" {
                    "&lt;"
                } else {
                    "&gt;"
                };
                assert!(mathml.contains(expected), "{mathml}");
            }
        }
    }
    for source in [
        r"x^2\sp{3}",
        r"x_i\sb{j}",
        r"x\sp2",
        r"x\sb j",
        r"\sb{i}",
        r"\sp{2}",
        "x>>y",
        "x<<y",
        "x>",
        "<y",
        r"\lim",
        r"\lim_{}",
        r"\operatorname{unknown}",
        r"\text{a--b}",
        r"\text{a----b}",
        r"\text{a  b}",
        r"\text{ }",
        r"\text{a\ftag*{x}}",
    ] {
        assert!(
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, source).is_err(),
            "{source}"
        );
    }
    for source in [r"\lim_{x}", r"\underbrace{x}_{\text{change}}"] {
        assert!(ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, source).is_err());
    }
    let inline =
        ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, r"\countof\,\varcolourgain")
            .unwrap()
            .check_corpus()
            .unwrap();
    let inline = prepared.bind_corpus(inline).unwrap();
    for target in [RenderTarget::Macro, RenderTarget::Unicode] {
        inline.render_source(target).unwrap();
    }
    assert!(ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, r"\readout").is_err());
    let internal = r"\FtooNProduct{x}{y}";
    assert!(ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, internal).is_err());
    assert!(ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, internal).is_err());
}

#[test]
fn declaration_substitution_reparses_grouped_macro_arguments() {
    fn slot_paths(
        node: &ftoo_manifest::ExprDraft,
        wanted: u8,
        path: Vec<usize>,
        found: &mut Vec<Vec<usize>>,
    ) {
        match node {
            ftoo_manifest::ExprDraft::Slot { index } if *index == wanted => found.push(path),
            ftoo_manifest::ExprDraft::Call { arguments, .. } => {
                for (index, child) in arguments.iter().enumerate() {
                    let mut child_path = path.clone();
                    child_path.push(index);
                    slot_paths(child, wanted, child_path, found);
                }
            }
            _ => {}
        }
    }
    fn expanded_paths(
        catalogue: &ftoo_manifest::CheckedNotation<'_, '_>,
        node: &ftoo_manifest::ExprDraft,
        path: &[usize],
    ) -> Vec<Vec<usize>> {
        let Some((&index, rest)) = path.split_first() else {
            return vec![vec![]];
        };
        let ftoo_manifest::ExprDraft::Call { callee, arguments } = node else {
            return vec![];
        };
        let Some(argument) = arguments.get(index) else {
            return vec![];
        };
        let suffixes = expanded_paths(catalogue, argument, rest);
        match callee {
            ftoo_manifest::Callee::Primitive(_) => suffixes
                .into_iter()
                .map(|suffix| {
                    let mut result = vec![index];
                    result.extend(suffix);
                    result
                })
                .collect(),
            ftoo_manifest::Callee::Definition(id) => {
                let template = catalogue.expanded_definition_template(id.clone()).unwrap();
                let mut positions = Vec::new();
                slot_paths(
                    &template,
                    u8::try_from(index).unwrap(),
                    vec![],
                    &mut positions,
                );
                positions
                    .into_iter()
                    .flat_map(|position| {
                        suffixes.iter().map(move |suffix| {
                            let mut result = position.clone();
                            result.extend(suffix.iter().copied());
                            result
                        })
                    })
                    .collect()
            }
        }
    }
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let declarations = render::declarations(None, &catalogue).unwrap();
    let committed = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../generated/notation.tex"
    ));
    let bodies: Vec<_> = declarations
        .iter()
        .filter(|record| record.arity > 0 && committed.contains(&record.source))
        .map(|record| {
            let (_, body) = record.source.split_once("]{").unwrap();
            (
                record.command.clone(),
                record.arity,
                body.trim_end().strip_suffix('}').unwrap().to_owned(),
            )
        })
        .collect();
    let expand = |source: &str| {
        let mut output = source.to_owned();
        for _ in 0..8 {
            let Some((offset, (command, arity, body))) = bodies
                .iter()
                .filter_map(|row| output.find(&row.0).map(|offset| (offset, row)))
                .min_by_key(|(offset, _)| *offset)
            else {
                return output;
            };
            let mut cursor = offset + command.len();
            let mut arguments = Vec::new();
            for _ in 0..*arity {
                assert_eq!(output.as_bytes()[cursor], b'{');
                let begin = cursor + 1;
                let mut depth = 1;
                cursor = begin;
                while depth > 0 {
                    match output.as_bytes()[cursor] {
                        b'{' => depth += 1,
                        b'}' => depth -= 1,
                        _ => {}
                    }
                    cursor += 1;
                }
                arguments.push(output[begin..cursor - 1].to_owned());
            }
            let mut substituted = body.clone();
            for (index, argument) in arguments.iter().enumerate() {
                substituted = substituted.replace(&format!("#{}", index + 1), argument);
            }
            output.replace_range(offset..cursor, &substituted);
        }
        panic!("bounded declaration expansion did not finish");
    };
    let cases = [
        definition(
            DefinitionId::Product,
            vec![
                primitive(PrimitiveId::Add, vec![literal("a"), literal("b")]),
                literal("c"),
            ],
        ),
        definition(
            DefinitionId::Product,
            vec![
                definition(DefinitionId::Dimension, vec![literal("x")]),
                definition(DefinitionId::Product, vec![literal("y"), literal("z")]),
            ],
        ),
    ];
    for (index, draft) in cases.iter().enumerate() {
        let macro_candidate = render::expression(
            None,
            &catalogue,
            draft,
            RenderTarget::Macro,
            RenderOwner::Expression,
            "declaration-substitution",
        )
        .unwrap();
        let expanded = expand(&macro_candidate.source);
        let reparsed = ftoo_manifest::parse_assembly_math(&catalogue, &expanded).unwrap();
        let mapped = render::Candidate {
            source: macro_candidate.source.clone(),
            origins: macro_candidate.origins.clone(),
            printer_group: macro_candidate
                .printer_group
                .iter()
                .flat_map(|path| expanded_paths(&catalogue, draft, path))
                .collect(),
            printer_subtract: macro_candidate.printer_subtract.clone(),
        };
        let normalized = render::normalized_reparse(&mapped, reparsed.draft()).unwrap();
        assert!(
            catalogue.same_expanded_draft(draft, &normalized),
            "{index}: {expanded}"
        );
        let unicode = render::expression(
            None,
            &catalogue,
            draft,
            RenderTarget::Unicode,
            RenderOwner::Expression,
            "declaration-substitution",
        )
        .unwrap()
        .source;
        let reparsed_unicode = render::expression(
            None,
            &catalogue,
            reparsed.draft(),
            RenderTarget::Unicode,
            RenderOwner::Expression,
            "declaration-substitution",
        )
        .unwrap()
        .source;
        assert_eq!(reparsed_unicode, unicode, "{index}: {expanded}");
    }
    let mut measured = 0;
    for (owner, case, draft) in sweep::cases(&catalogue) {
        if matches!(
            owner,
            RenderOwner::Definition(DefinitionId::Product | DefinitionId::Dimension)
        ) {
            let candidate =
                render::expression(None, &catalogue, &draft, RenderTarget::Macro, owner, &case)
                    .unwrap();
            let expanded = expand(&candidate.source);
            let reparsed = ftoo_manifest::parse_assembly_math(&catalogue, &expanded).unwrap();
            let normalized = render::normalized_reparse(&candidate, reparsed.draft()).unwrap();
            assert!(
                catalogue.same_expanded_draft(&draft, &normalized),
                "{expanded}"
            );
            measured += 1;
        }
    }
    assert!(measured > 1);
    let reordered_nested = primitive(
        PrimitiveId::Add,
        vec![
            ftoo_manifest::ExprDraft::Slot { index: 1 },
            primitive(
                PrimitiveId::Multiply,
                vec![
                    ftoo_manifest::ExprDraft::Slot { index: 0 },
                    ftoo_manifest::ExprDraft::Slot { index: 1 },
                ],
            ),
        ],
    );
    let mut first = Vec::new();
    let mut second = Vec::new();
    slot_paths(&reordered_nested, 0, vec![], &mut first);
    slot_paths(&reordered_nested, 1, vec![], &mut second);
    assert_eq!(first, vec![vec![1, 0]]);
    assert_eq!(second, vec![vec![0], vec![1, 1]]);
}

#[test]
fn substitution_repeats_formals_without_capturing_nested_arguments() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let body = primitive(
        PrimitiveId::Add,
        vec![ExprDraft::Slot { index: 0 }, ExprDraft::Slot { index: 0 }],
    );
    let args = vec![definition(
        DefinitionId::Product,
        vec![literal("x"), literal("y")],
    )];
    assert_eq!(
        render::fixture_body(&n, &body, &args).unwrap().source,
        "x⋅y+x⋅y"
    );
    let body = definition(
        DefinitionId::Product,
        vec![ExprDraft::Slot { index: 1 }, ExprDraft::Slot { index: 0 }],
    );
    let args = vec![
        definition(DefinitionId::Dimension, vec![literal("x")]),
        definition(DefinitionId::Product, vec![literal("y"), literal("z")]),
    ];
    assert_eq!(
        render::fixture_body(&n, &body, &args).unwrap().source,
        "y⋅z⋅[x]"
    );
}

#[test]
fn support_required_retained_quantity_examples_and_adversarial_atom_concatenation() {
    let mut draft = ftoo_manifest::seed_draft();
    for node in &mut draft.nodes {
        node.maturity = ftoo_manifest::Maturity::Retained;
    }
    let graph = ftoo_manifest::validate(draft).unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let records = render::declarations(None, &n).unwrap();
    for (id, source) in [
        (
            DefinitionId::CoefficientOne,
            "\\newcommand{\\FtooQCoefficientOne}[0]{{c}_{1}}\n",
        ),
        (
            DefinitionId::FirstCoefficient,
            "\\newcommand{\\FtooAFirstCoefficient}[0]{\\FtooQCoefficientOne{}}\n",
        ),
        (
            DefinitionId::Dimension,
            "\\newcommand{\\FtooNDimension}[1]{[{#1}]}\n",
        ),
        (
            DefinitionId::Product,
            "\\newcommand{\\FtooNProduct}[2]{{#1}\\cdot{}{#2}}\n",
        ),
    ] {
        assert_eq!(records.iter().find(|r| r.id == id).unwrap().source, source);
    }
    for (expr, macro_bytes, unicode) in [
        (
            definition(DefinitionId::CoefficientOne, vec![]),
            r"\FtooQCoefficientOne{}",
            "{c}_{1}",
        ),
        (
            definition(DefinitionId::FirstCoefficient, vec![]),
            r"\FtooAFirstCoefficient{}",
            "{c}_{1}",
        ),
        (
            definition(
                DefinitionId::Dimension,
                vec![definition(DefinitionId::CoefficientOne, vec![])],
            ),
            r"\FtooNDimension{\FtooQCoefficientOne{}}",
            "[{c}_{1}]",
        ),
        (
            definition(
                DefinitionId::Product,
                vec![primitive(PrimitiveId::Alpha, vec![]), literal("x")],
            ),
            r"\FtooNProduct{\alpha{}}{x}",
            "α⋅x",
        ),
        (
            primitive(
                PrimitiveId::Juxtapose,
                vec![primitive(PrimitiveId::Alpha, vec![]), literal("x")],
            ),
            r"{\alpha{}}\,{x}",
            r"{α}\,{x}",
        ),
        (
            primitive(
                PrimitiveId::Equal,
                vec![
                    definition(DefinitionId::CoefficientOne, vec![]),
                    primitive(PrimitiveId::Fraction, vec![literal("1"), literal("3")]),
                ],
            ),
            r"\FtooQCoefficientOne{}=\frac{1}{3}",
            r"{c}_{1}=\frac{1}{3}",
        ),
        (
            primitive(
                PrimitiveId::Subscript,
                vec![
                    primitive(PrimitiveId::Add, vec![literal("x"), literal("y")]),
                    literal("1"),
                ],
            ),
            "{(x+y)}_{1}",
            "{(x+y)}_{1}",
        ),
        (
            primitive(
                PrimitiveId::Negate,
                vec![primitive(
                    PrimitiveId::Fraction,
                    vec![literal("1"), literal("45")],
                )],
            ),
            r"{-\frac{1}{45}}",
            r"{−\frac{1}{45}}",
        ),
    ] {
        for (target, expected) in [
            (RenderTarget::Macro, macro_bytes),
            (RenderTarget::Unicode, unicode),
        ] {
            assert_eq!(
                render::expression(None, &n, &expr, target, RenderOwner::Expression, "example")
                    .unwrap()
                    .source,
                expected
            );
        }
    }
    let support = prepared();
    let seed = ftoo_manifest::seed().unwrap();
    let seed_book = ftoo_manifest::addressing(&seed).unwrap();
    let n = ftoo_manifest::retained_notation(&seed_book).unwrap();
    let declarations = render::declarations(None, &n)
        .unwrap()
        .iter()
        .map(|r| r.source.as_str())
        .collect::<String>();
    let mut atoms = vec![
        primitive(PrimitiveId::Alpha, vec![]),
        primitive(PrimitiveId::Beta, vec![]),
    ];
    atoms.extend(
        DEFINITIONS
            .into_iter()
            .filter(|(id, _, a)| {
                *a == 0
                    && n.definition(id.clone()).unwrap().spec().category()
                        != ftoo_manifest::DefinitionCategory::Inherited
            })
            .map(|(id, _, _)| definition(id, vec![])),
    );
    let results = support
        .scope(
            &support::repository().join("tools/notation/check.cjs"),
            || {
                let mut results = vec![];
                for target in [RenderTarget::Macro, RenderTarget::Unicode] {
                    let mut concatenations = vec![];
                    for atom in &atoms {
                        for suffix in ["x", "1", r"\beta{}", "^2", "{x}"] {
                            let actual = render::expression(
                                None,
                                &n,
                                atom,
                                target,
                                RenderOwner::Expression,
                                "atom",
                            )
                            .unwrap()
                            .source;
                            let joined = format!("{actual}{suffix}");
                            assert_eq!(
                                joined,
                                format!(
                                    "{}{suffix}",
                                    oracle(atom, target == RenderTarget::Unicode)
                                )
                            );
                            concatenations.push(format!("{{{joined}}}"));
                        }
                    }
                    let source = concatenations.join(r"\,");
                    let source = if target == RenderTarget::Macro {
                        format!("{declarations}{source}")
                    } else {
                        source
                    };
                    results.push(typeset(
                        &support,
                        target,
                        &source,
                        rendered_site(
                            RenderOwner::Expression,
                            "concatenated-atoms",
                            &source,
                            vec![],
                        ),
                    ));
                }
                Ok::<_, NotationAdapterFault>(results)
            },
        )
        .unwrap();
    assert_eq!(results.len(), 2);
    for result in results {
        result.unwrap();
    }
}

#[test]
fn pending_annotations_keep_compact_markers_in_both_targets() {
    use ftoo_manifest::{Awaiting, CapabilityId, ClaimAudit, Maturity, NodeId, NodePayload};
    for (awaits, text) in [
        (Awaiting::AuditBinding, "audit-binding"),
        (
            Awaiting::Capability(CapabilityId::ExactRationalLinearEquivalence),
            "capability exact-rational-linear-equivalence",
        ),
        (
            Awaiting::Capability(CapabilityId::SymbolicTrigonometry),
            "capability symbolic-trigonometry",
        ),
        (
            Awaiting::Capability(CapabilityId::TrigonometricIntegration),
            "capability trigonometric-integration",
        ),
    ] {
        let mut draft = ftoo_manifest::seed_draft();
        draft.coverage.slice.clear();
        draft.coverage.closed_world.audit = false;
        draft
            .budgets
            .retain(|b| b.producer.descriptor().claim != NodeId::LangevinCoefficientOneValue);
        for node in &mut draft.nodes {
            node.maturity = Maturity::Retained;
            if node.id == NodeId::LangevinCoefficientOneValue
                && let NodePayload::Claim { audit, .. } = &mut node.payload
            {
                *audit = ClaimAudit::Awaiting(awaits);
            }
        }
        let graph = ftoo_manifest::validate(draft).unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let n = ftoo_manifest::notation(&book).unwrap();
        let reason = format!("claim evidence claim:langevin:coefficient-one-value awaits {text}");
        let source = render::expression(
            None,
            &n,
            &definition(DefinitionId::CoefficientOneValue, vec![]),
            RenderTarget::Unicode,
            RenderOwner::Expression,
            "reason",
        )
        .unwrap()
        .source;
        assert_eq!(source, pending(r"{c}_{1}=\frac{1}{3}"));
        let declarations = render::declarations(None, &n).unwrap();
        assert_eq!(
            declarations
                .iter()
                .find(|d| d.id == DefinitionId::CoefficientOneValue)
                .unwrap()
                .source,
            format!(
                "\\newcommand{{\\FtooOCoefficientOneValue}}[0]{{{}}}\n",
                pending(r"\FtooQCoefficientOne{}=\frac{1}{3}")
            )
        );
        assert_eq!(
            n.definition(DefinitionId::CoefficientOneValue)
                .unwrap()
                .status()
                .unwrap()
                .reasons()[0]
                .to_string(),
            reason
        );
    }
}

#[test]
fn support_required_external_markdown_and_links_do_not_change_either_source_inventory() {
    use sha2::{Digest, Sha256};
    use std::process::Command;
    let fixture = Fixture::new();
    let root = support::repository();
    // The external Markdown walk shares the checkout fixture lock with native tests.
    let _guard = crate::labels::checkout_fixture_read_guard(&root).unwrap();
    let python = || {
        let result = Command::new("python3").arg("-I").arg("-c").arg("import pathlib,json; print(json.dumps([(p.as_posix(),p.read_text(encoding='utf-8')) for p in sorted(pathlib.Path('.').rglob('*.md'))]))").current_dir(&root).output().unwrap();
        assert_eq!(result.status.code(), Some(0));
        assert_eq!(result.stderr, b"");
        result.stdout
    };
    let before = crate::load_markdown_files(&root).unwrap();
    let py_before = python();
    let external = fixture.root.join("external.md");
    crate::support_bracket::mutation::write(&external, b"unrelated external prose\n").unwrap();
    symlink(&external, fixture.root.join("external-link.md")).unwrap();
    let after = crate::load_markdown_files(&root).unwrap();
    assert_eq!(after.sources(), before.sources());
    assert_eq!(python(), py_before);
    let expected: Vec<(String, String)> = before
        .sources()
        .iter()
        .map(|s| (s.file.clone(), String::from_utf8(s.bytes.clone()).unwrap()))
        .collect();
    assert_eq!(
        serde_json::from_slice::<Vec<(String, String)>>(&py_before).unwrap(),
        expected
    );
    let mut digest = Sha256::new();
    for source in before.sources() {
        digest.update(source.file.as_bytes());
        digest.update([0]);
        digest.update(Sha256::digest(&source.bytes));
    }
    eprintln!(
        "RUST_SOURCE_INVENTORY {} {}",
        before.sources().len(),
        crate::hex(&digest.finalize())
    );
}

#[test]
fn committed_adapter_and_ci_pins_are_fixed() {
    check_support_markers();
    assert_eq!(support::NODE_PIN.as_bytes(), b"22.16.0\n");
    let ci = include_str!("../../../../.github/workflows/ci.yml");
    assert!(ci.contains("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"));
    assert!(ci.contains("name: bounded smoke — support-dependent suites require the full battery"));
    assert!(ci.contains("test --workspace --locked -- --skip support_required"));
    assert!(ci.contains("unshare --user --map-user=$(id -u) --map-group=$(id -g) --net"));
    assert!(!ci.contains("--map-root-user"));
    let workflows = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    for entry in std::fs::read_dir(workflows).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() {
            continue;
        }
        let workflow = std::fs::read_to_string(&path).unwrap();
        for forbidden in [
            "FTOO_NOTATION_SUPPORT",
            "FTOO_ASSEMBLY_SUPPORT",
            "prepare-native.py",
            "npm ci",
        ] {
            assert!(
                !workflow.contains(forbidden),
                "{} contains {forbidden}",
                path.display()
            );
        }
    }
    let script = include_str!("../../../../tools/notation/check.cjs");
    assert!(script.contains("require(entry)"));
    assert!(script.contains("throwOnError: true, strict: 'error', trust: false"));
    assert!(script.contains("function options(mathml = false, display = false)"));
    assert!(script.contains("output: mathml ? 'mathml' : 'htmlAndMathml', displayMode: display, maxExpand: 1000, macros: {}"));
    assert!(script.contains("'--mathml-inline'"));
    assert!(script.contains("'--mathml-display'"));
}

#[test]
fn support_required_actual_grammar_refusals_and_host_collision_restore() {
    let support = prepared();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let records = render::declarations(None, &n).unwrap();
    let origin = NotationOrigin {
        definition: None,
        path: vec![],
    };
    let checks = support.scope(&support::repository().join("tools/notation/check.cjs"), || {
    let mut checks: Vec<Box<dyn FnOnce() + '_>> = vec![];
    for (source, message) in [
        (
            r"\NotDefined",
            "KaTeX parse error: Undefined control sequence: \\NotDefined at position 1: \\\u{332}N\u{332}o\u{332}t\u{332}D\u{332}e\u{332}f\u{332}i\u{332}n\u{332}e\u{332}d\u{332}",
        ),
        (
            "{x",
            "KaTeX parse error: Expected '}', got 'EOF' at end of input: {x",
        ),
        (
            "x^1^2",
            "KaTeX parse error: Double superscript at position 4: x^1^\u{332}2",
        ),
        (
            "☃",
            "KaTeX parse error: LaTeX-incompatible input and strict mode is set to 'error': Unrecognized Unicode character \"☃\" (9731) [unknownSymbol] at position 1: ☃\u{332}",
        ),
        (
            r"\alphax",
            "KaTeX parse error: Undefined control sequence: \\alphax at position 1: \\\u{332}a\u{332}l\u{332}p\u{332}h\u{332}a\u{332}x\u{332}",
        ),
    ] {
        let target = if source == r"\alphax" {
            RenderTarget::Macro
        } else {
            RenderTarget::Unicode
        };
        let alpha = primitive(PrimitiveId::Alpha, vec![]);
        let mut emitted =
            render::expression(None, &n, &alpha, target, RenderOwner::Expression, "grammar").unwrap();
        let restored = if target == RenderTarget::Macro {
            assert_eq!(emitted.source, r"\alpha{}");
            let adjacent = format!("{}x", emitted.source);
            assert_eq!(adjacent, r"\alpha{}x");
            assert_eq!(adjacent.replace("{}", ""), source);
            adjacent
        } else {
            assert_eq!(emitted.source, "α");
            "α".into()
        };
        emitted.source = source.into();
        let site = NotationSite::Rendered {
            owner: RenderOwner::Expression,
            case: "grammar".into(),
            bytes: 0..source.len(),
            origins: vec![origin.clone()],
        };
        assert_eq!(emitted.site(RenderOwner::Expression, "grammar"), site);
        let refused = typeset(&support, target, &emitted.source, site.clone());
        checks.push(Box::new(move || exact_admission(
            refused.unwrap_err(),
            RuleId::M051,
            NotationStage::Typesetting,
            site,
            NotationFault::KaTeXRejected {
                target,
                source: source.into(),
                message: message.into(),
            },
        )));
        emitted.source = restored;
        let restored = typeset(
            &support,
            target,
            &emitted.source,
            emitted.site(RenderOwner::Expression, "restored"),
        );
        checks.push(Box::new(move || { restored.unwrap(); }));
    }
    let context = r"\newcommand{\FtooQCoefficientOne}[0]{x}";
    let declaration_start = context.len()
        + records
            .iter()
            .take_while(|record| record.id != DefinitionId::CoefficientOne)
            .map(|record| record.source.len())
            .sum::<usize>();
    let collision = sweep::namespace(&support, &records, context);
    checks.push(Box::new(move || exact_admission(collision.unwrap_err(),
        RuleId::M050, NotationStage::Typesetting,
        NotationSite::Rendered { owner: RenderOwner::Definition(DefinitionId::CoefficientOne), case: "declaration".into(), bytes: declaration_start..declaration_start + declaration_goldens()[0].1.len(), origins: vec![NotationOrigin { definition: Some(DefinitionId::CoefficientOne), path: vec![] }] },
        NotationFault::HostCollision { command: r"\FtooQCoefficientOne".into(), message: r"KaTeX parse error: \newcommand{\FtooQCoefficientOne} attempting to redefine \FtooQCoefficientOne; use \renewcommand".into() })));
    let restored_namespace = sweep::namespace(&support, &records, "");
    checks.push(Box::new(move || { restored_namespace.unwrap(); }));
    let declaration = "\\newcommand{\\FtooQCoefficientOne}[0]{\\NotDefined}\n";
    let declared = katex::invoke(&support, Some(declaration));
    checks.push(Box::new(move || assert!(declared.unwrap().unwrap().contains("<math"))));
    let mut mutated = records.clone();
    let coefficient_position = mutated
        .iter()
        .position(|record| record.id == DefinitionId::CoefficientOne)
        .unwrap();
    mutated[coefficient_position].source = declaration.into();
    sweep::inventory(&n, &mutated).unwrap();
    let bundle = mutated
        .iter()
        .filter(|record| !record.inherited)
        .map(|r| r.source.as_str())
        .collect::<String>();
    let mut expected_declarations = declaration_goldens();
    expected_declarations[0].1 = declaration.into();
    let expected_bundle = expected_declarations
        .iter()
        .map(|(_, s)| s.as_str())
        .collect::<String>();
    assert_eq!(bundle, expected_bundle);
    let full = format!("{expected_bundle}\\FtooQCoefficientOne{{}}");
    let site = NotationSite::Rendered {
        owner: RenderOwner::Definition(DefinitionId::CoefficientOne),
        case: "base".into(),
        bytes: 0..full.len(),
        origins: vec![
            NotationOrigin {
                definition: None,
                path: vec![],
            },
            NotationOrigin {
                definition: Some(DefinitionId::CoefficientOne),
                path: vec![ftoo_manifest::NotationPathPart::Field("body".into())],
            },
            NotationOrigin {
                definition: Some(DefinitionId::CoefficientOne),
                path: vec![
                    ftoo_manifest::NotationPathPart::Field("body".into()),
                    ftoo_manifest::NotationPathPart::Field("arguments".into()),
                    ftoo_manifest::NotationPathPart::Argument(0),
                ],
            },
            NotationOrigin {
                definition: Some(DefinitionId::CoefficientOne),
                path: vec![
                    ftoo_manifest::NotationPathPart::Field("body".into()),
                    ftoo_manifest::NotationPathPart::Field("arguments".into()),
                    ftoo_manifest::NotationPathPart::Argument(1),
                ],
            },
        ],
    };
    let refused = sweep::row(&n, &support, &bundle, RenderOwner::Definition(DefinitionId::CoefficientOne), "base", definition(DefinitionId::CoefficientOne, vec![]));
    checks.push(Box::new(move || exact_admission(refused.unwrap_err(),
        RuleId::M051, NotationStage::Typesetting, site,
        NotationFault::KaTeXRejected { target: RenderTarget::Macro, source: full,
            message: "KaTeX parse error: Undefined control sequence: \\NotDefined at position 38: …ficientOne}[0]{\\\u{332}N\u{332}o\u{332}t\u{332}D\u{332}e\u{332}f\u{332}i\u{332}n\u{332}e\u{332}d\u{332}}\n\\newcommand{\\…".into() })));
    mutated[coefficient_position] = records[coefficient_position].clone();
    sweep::inventory(&n, &mutated).unwrap();
    let bundle = mutated
        .iter()
        .map(|r| r.source.as_str())
        .collect::<String>();
    let restored_row = sweep::row(
        &n,
        &support,
        &bundle,
        RenderOwner::Definition(DefinitionId::CoefficientOne),
        "base",
        definition(DefinitionId::CoefficientOne, vec![]),
    );
    checks.push(Box::new(move || {
        let restored_row = restored_row.unwrap();
        assert_eq!(restored_row.macro_source(), r"\FtooQCoefficientOne{}");
        assert_eq!(restored_row.unicode_source(), ONE);
    }));
    let restored = format!(
        "{}\\FtooQCoefficientOne{{}}\\alpha{{}}",
        declaration_goldens()[0].1
    );
    let restored = typeset(
        &support,
        RenderTarget::Macro,
        &restored,
        rendered_site(
            RenderOwner::Definition(DefinitionId::CoefficientOne),
            "restored",
            &restored,
            vec![],
        ),
    );
    checks.push(Box::new(move || { restored.unwrap(); }));
    Ok::<_, NotationAdapterFault>(checks)
    }).unwrap();
    assert_eq!(checks.len(), 16);
    for check in checks {
        check();
    }
}

#[test]
fn expanded_origins_retain_constructor_argument_and_definition_paths() {
    use ftoo_manifest::NotationPathPart::{Argument, Field};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    let expr = definition(
        DefinitionId::Dimension,
        vec![definition(DefinitionId::CoefficientOne, vec![])],
    );
    let expanded = render::expression(
        None,
        &n,
        &expr,
        RenderTarget::Unicode,
        RenderOwner::Expression,
        "origins",
    )
    .unwrap();
    assert_eq!(
        expanded.origins,
        [
            NotationOrigin {
                definition: None,
                path: vec![]
            },
            NotationOrigin {
                definition: Some(DefinitionId::Dimension),
                path: vec![Field("body".into())]
            },
            NotationOrigin {
                definition: Some(DefinitionId::Dimension),
                path: vec![Field("body".into()), Field("arguments".into()), Argument(0)]
            },
            NotationOrigin {
                definition: None,
                path: vec![Field("arguments".into()), Argument(0)]
            },
            NotationOrigin {
                definition: Some(DefinitionId::CoefficientOne),
                path: vec![Field("body".into())]
            },
            NotationOrigin {
                definition: Some(DefinitionId::CoefficientOne),
                path: vec![Field("body".into()), Field("arguments".into()), Argument(0)]
            },
            NotationOrigin {
                definition: Some(DefinitionId::CoefficientOne),
                path: vec![Field("body".into()), Field("arguments".into()), Argument(1)]
            },
        ]
    );
}

#[test]
fn primitive_goldens_are_independent() {
    use PrimitiveId::{
        Add, Alpha, Beta, Dimension, Equal, Fraction, Juxtapose, Multiply, Negate, Parentheses,
        Subscript, Superscript,
    };
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let n = ftoo_manifest::notation(&book).unwrap();
    for (id, args, macro_source, unicode) in [
        (Alpha, vec![], "\\alpha{}", "α"),
        (Beta, vec![], "\\beta{}", "β"),
        (Fraction, vec!["x", "y"], "\\frac{x}{y}", "\\frac{x}{y}"),
        (Subscript, vec!["x", "y"], "{x}_{y}", "{x}_{y}"),
        (Superscript, vec!["x", "y"], "{x}^{y}", "{x}^{y}"),
        (Add, vec!["x", "y"], "x+y", "x+y"),
        (Equal, vec!["x", "y"], "x=y", "x=y"),
        (Negate, vec!["x"], "{-x}", "{−x}"),
        (Multiply, vec!["x", "y"], "x\\cdot{}y", "x⋅y"),
        (Juxtapose, vec!["1", "2"], "{1}\\,{2}", "{1}\\,{2}"),
        (Parentheses, vec!["x"], "(x)", "(x)"),
        (Dimension, vec!["x"], "[x]", "[x]"),
    ] {
        let expr = ExprDraft::Call {
            callee: Callee::Primitive(id),
            arguments: args
                .iter()
                .map(|v| ExprDraft::Literal { value: (*v).into() })
                .collect(),
        };
        for (target, expected) in [
            (RenderTarget::Macro, macro_source),
            (RenderTarget::Unicode, unicode),
        ] {
            assert_eq!(
                render::expression(None, &n, &expr, target, RenderOwner::Expression, "golden")
                    .unwrap()
                    .source,
                expected
            );
        }
    }
}

#[test]
fn support_required_pending_entries_preserve_order_reasons_and_transitive_origins() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    super::with_preparation(None, &catalogue, |prepared| -> Result<()> {
        let expression = prepared.check_expression(primitive(
            PrimitiveId::Add,
            vec![
                definition(DefinitionId::CoefficientOneValue, vec![]),
                definition(DefinitionId::FirstCoefficient, vec![]),
            ],
        ))?;
        for target in [RenderTarget::Macro, RenderTarget::Unicode] {
            let rendered = expression.render(target)?;
            let entries = rendered.pending_entries();
            let expected: Vec<_> = catalogue
                .definitions()
                .iter()
                .map(|d| d.spec().id())
                .filter(|id| {
                    matches!(
                        id,
                        DefinitionId::CoefficientOne
                            | DefinitionId::FirstCoefficient
                            | DefinitionId::CoefficientOneValue
                    )
                })
                .collect();
            assert_eq!(
                entries
                    .iter()
                    .map(PendingEntry::definition)
                    .collect::<Vec<_>>(),
                expected
            );
            for entry in entries {
                let used = rendered
                    .uses()
                    .iter()
                    .find(|u| u.definition() == entry.definition())
                    .unwrap();
                assert_eq!(entry.origins(), used.origins());
                assert_ne!(entry.origins(), []);
                let reasons = entry
                    .reasons()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; ");
                let body = if entry.definition() == DefinitionId::CoefficientOneValue {
                    assert_eq!(reasons, ONE_REASON);
                    r"{c}_{1}=\frac{1}{3}"
                } else {
                    assert_eq!(reasons, "retained formulation def:langevin:coefficient-one");
                    r"{c}_{1}"
                };
                assert_eq!(entry.body(RenderTarget::Macro), body);
                assert_eq!(entry.body(RenderTarget::Unicode), body);
            }
        }
        Ok(())
    })
    .unwrap();
}

fn retained_sweep_controls(support: &support::Support) {
    for maturity in [
        ftoo_manifest::Maturity::Proposed,
        ftoo_manifest::Maturity::Retained,
    ] {
        let mut draft = ftoo_manifest::seed_draft();
        for node in &mut draft.nodes {
            node.maturity = maturity;
        }
        let graph = ftoo_manifest::validate(draft).unwrap();
        let bytes = ftoo_manifest::projection_bytes(&graph).unwrap();
        let production = ftoo_audit::retention::produce(bytes.clone()).unwrap();
        let accepted = ftoo_audit::retention::accept(bytes, production.bytes().to_vec()).unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let catalogue = ftoo_manifest::notation(&book).unwrap();
        let view = ftoo_audit::retention::RetainedNotation::new(&catalogue, &accepted).unwrap();
        let records = render::declarations(Some(&view), &catalogue).unwrap();
        let (declarations, rows, pending) =
            sweep::prepared(Some(&view), &catalogue, support, &records, false).unwrap();
        let restored = sweep::prepared(Some(&view), &catalogue, support, &records, false).unwrap();
        assert_eq!(restored, (declarations.clone(), rows, pending.clone()));
        if maturity == ftoo_manifest::Maturity::Proposed {
            assert_eq!(
                declarations,
                render::declarations(None, &catalogue)
                    .unwrap()
                    .iter()
                    .filter(|record| !record.inherited)
                    .map(|row| row.source.as_str())
                    .collect::<String>()
            );
            assert_eq!(pending.len(), 283);
        } else {
            assert_eq!(pending.len(), 278);
            let expression = ftoo_manifest::check_expression(
                &catalogue,
                ftoo_manifest::ExprDraft::Call {
                    callee: ftoo_manifest::Callee::Definition(
                        ftoo_manifest::DefinitionId::CoefficientOneValue,
                    ),
                    arguments: vec![],
                },
            )
            .unwrap();
            assert_eq!(
                render::expression(
                    Some(&view),
                    &catalogue,
                    expression.draft(),
                    RenderTarget::Unicode,
                    RenderOwner::Expression,
                    "retained"
                )
                .unwrap()
                .source,
                "{c}_{1}=\\frac{1}{3}"
            );
        }
    }
}
#[test]
fn support_required_unary_minus_mathml_prefix() {
    let support = prepared();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let notation = ftoo_manifest::notation(&book).unwrap();
    for (source, expected) in [
        ("-1", "{-1}"),
        ("(-1)", "({-1})"),
        ("x=-1", "x={-1}"),
        (r"c_3=-\frac{1}{45}", r"{c}_{3}={-\frac{1}{45}}"),
    ] {
        let parsed = ftoo_manifest::parse_assembly_math(&notation, source).unwrap();
        for target in [RenderTarget::Macro, RenderTarget::Unicode] {
            let actual = render::expression(
                None,
                &notation,
                parsed.draft(),
                target,
                RenderOwner::Expression,
                "prefix-minus",
            )
            .unwrap();
            let expected_for_target = if target == RenderTarget::Unicode {
                expected.replace('-', "−")
            } else {
                expected.to_owned()
            };
            assert_eq!(actual.source, expected_for_target, "{source}/{target:?}");
            let markup = katex::invoke_mathml(&support, &actual.source)
                .unwrap()
                .unwrap();
            assert!(markup.contains("<mrow><mo>−</mo>"), "{source}: {markup}");
        }
    }
    for source in [
        "-1",
        "{-1}",
        "(-1)",
        "({-1})",
        "x=-1",
        "x={-1}",
        r"c_3=-\frac{1}{45}",
        r"c_3={-\frac{1}{45}}",
        "a+(-b)",
        "a+({-b})",
        "−1",
    ] {
        let markup = katex::invoke_mathml(&support, source).unwrap().unwrap();
        println!("{source}: {markup}");
    }
}

#[test]
fn support_required_mathematical_minus_targets_and_consumers() {
    let support = prepared();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = prepare_notation(&catalogue).unwrap();
    for (source, native, expanded) in [
        ("-x", "-x", "−x"),
        ("a-b", "a-b", "a−b"),
        ("x_{-}", "{x}_{{-}}", "{x}_{{−}}"),
    ] {
        let parsed = ftoo_manifest::parse_assembly_math(&catalogue, source).unwrap();
        let print = parsed.print().to_vec();
        let checked = notation.check_expression(parsed.into_draft()).unwrap();
        for (target, expected) in [
            (RenderTarget::Macro, native),
            (RenderTarget::Unicode, expanded),
        ] {
            let rendered = checked.render_source(target, &print).unwrap();
            assert_eq!(rendered.source(), expected, "{source}/{target:?}");
            let reparsed =
                ftoo_manifest::parse_assembly_math(&catalogue, rendered.source()).unwrap();
            assert!(catalogue.same_expanded_draft(checked.expression.draft(), reparsed.draft()));
            katex::invoke(&support, Some(rendered.source()))
                .unwrap()
                .unwrap();
            katex::invoke_mathml(&support, rendered.source())
                .unwrap()
                .unwrap();
        }
    }
    let native = ftoo_manifest::parse_assembly_display_math(&catalogue, r"a\;-\;b").unwrap();
    let expanded = ftoo_manifest::parse_assembly_display_math(&catalogue, r"a\;−\;b").unwrap();
    assert!(catalogue.same_expanded_draft(native.draft(), expanded.draft()));
    katex::invoke_display(&support, r"a\;−\;b")
        .unwrap()
        .unwrap();
    katex::invoke_mathml_display(&support, r"a\;−\;b")
        .unwrap()
        .unwrap();
    assert!(ftoo_manifest::parse_assembly_display_math(&catalogue, r"a\;−b").is_err());
}

#[test]
fn support_required_html_math_strict_inline_mode() {
    let support = prepared();
    let source = r"({\underbrace{{c}_{1}}_{\text{pending}}}={\frac{1}{3}})";
    let rendered = katex::invoke_mathml(&support, source).unwrap().unwrap();
    assert!(rendered.starts_with("<span class=\"katex\"><math "));
    assert!(rendered.contains("<mtext>pending</mtext>"));
    assert!(!rendered.contains("<span class=\"katex-html\""));
    assert!(
        katex::invoke_mathml(&support, r"\UnknownHTMLMathCommand")
            .unwrap()
            .is_err()
    );
    let link = katex::invoke_mathml(&support, r"\href{https://example.com}{c}").unwrap();
    if let Ok(markup) = link {
        assert!(!markup.contains("<a "));
        assert!(!markup.contains("href="));
        assert!(markup.contains("<mstyle mathcolor=\"#cc0000\"><mtext>\\href</mtext></mstyle>"));
    }
}
