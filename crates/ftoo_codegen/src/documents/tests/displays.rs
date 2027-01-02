use super::*;
use ftoo_manifest::corpus::{
    AnnotationRun, ArrayColumn, CheckingScope, EquationDraft, EquationNodeDraft, EquationRowDraft,
    RowGap, Site,
};
use ftoo_manifest::{
    DisplayKind, PathPart, ShapeKind, UnitDiagnostic, UnitErrors, UnitFault, UnitStage,
};

#[test]
fn support_required_checked_align_screen_numbers_only_unsuppressed_outer_rows()
-> Result<(), Box<dyn std::error::Error>> {
    use ftoo_manifest::corpus::{EquationContainer, decode_equation};
    let graph = ftoo_manifest::seed()?;
    let book = ftoo_manifest::addressing(&graph)?;
    let catalogue = ftoo_manifest::notation(&book)?;
    crate::notation::with_preparation(None, &catalogue, |notation| -> Result<(), DocumentError> {
        let cases = [
            (
                r"\begin{align}x&y\notag\\[4pt]a&b\label{eq:fixture:align}\end{align}",
                vec![("eq:fixture:align", "3.1")],
            ),
            (
                r"\begin{align}x&y\label{eq:fixture:first}\\a&b\notag\\c&d\nonumber\end{align}",
                vec![("eq:fixture:first", "3.1")],
            ),
            (
                r"\begin{align}x&y\label{eq:fixture:first}\\a&b\notag\\c&d\label{eq:fixture:last}\end{align}",
                vec![("eq:fixture:first", "3.1"), ("eq:fixture:last", "3.2")],
            ),
        ];
        for (paper, pairs) in cases {
            let draft = decode_equation("align-fixture.tex", paper, 0, &mut |leaf| {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                    .map(|parsed| parsed.draft().clone())
                    .map_err(|error| format!("{error:?}"))
            })
            .unwrap();
            let checked = EquationContainer::admit(draft).unwrap();
            let numbers = pairs
                .into_iter()
                .map(|(key, number)| (key.to_owned(), number.to_owned()))
                .collect();
            let sources = BTreeMap::from([("align-fixture.tex".into(), paper.as_bytes().to_vec())]);
            let planned = super::super::equation::plan_equation(
                super::super::equation::DisplayParent::TopLevel,
                &checked,
                notation,
                None,
                &numbers,
                &sources,
                None,
                &input::site("units/corpus/align-fixture.toml"),
            )
            .unwrap();
            let observed = numbers.contains_key("eq:fixture:align");
            if !observed {
                assert_eq!(planned.rows.len(), 3);
                assert!(planned.rows[1].number.is_none());
                assert!(planned.rows[1].fragment.is_none());
            }
            let markdown = super::super::equation::render_markdown(&planned);
            let (annotated, spans) =
                super::super::equation::render_markdown_with_unit(&planned, Some("unit:fixture"));
            assert_eq!(spans.len(), 0);
            for key in numbers.keys() {
                assert!(annotated.contains(&format!("<!-- equation unit:fixture {key} -->")));
            }
            assert_eq!(
                super::super::markdown::erase_annotations(&annotated).unwrap(),
                markdown
            );
            assert!(
                super::super::equation::recover_annotated_markdown(
                    &annotated,
                    &planned,
                    "unit:fixture"
                )
                .is_some()
            );
            assert!(
                super::super::equation::recover_annotated_markdown(
                    &annotated.replacen("unit:fixture", "unit:wrong", 1),
                    &planned,
                    "unit:fixture"
                )
                .is_none()
            );
            let site = input::site("units/corpus/align-fixture.toml");
            let heading = plan::Block {
                pending_names: BTreeMap::new(),
                displays: BTreeMap::new(),
                unit: "sec:fixture:heading".into(),
                depth: Some(1),
                quotation: false,
                paragraph: false,
                equation: false,
                econ: None,
                result: None,
                plain: None,
                site: site.clone(),
                runs: vec![plan::Inline::Text("Fixture".into())],
            };
            let equation = plan::Block {
                pending_names: BTreeMap::new(),
                displays: BTreeMap::new(),
                unit: "unit:fixture".into(),
                depth: None,
                quotation: false,
                paragraph: false,
                equation: false,
                econ: None,
                result: None,
                plain: Some(plan::PlainBlock::Equation(Box::new(planned.clone()))),
                site: site.clone(),
                runs: Vec::new(),
            };
            let gap = |position| plan::ScreenGap {
                position,
                message: match position {
                    super::super::diagnostics::GapPosition::Before => {
                        "Not yet converted: earlier material is omitted from this excerpt."
                    }
                    super::super::diagnostics::GapPosition::After => {
                        "Not yet converted: later material is omitted from this excerpt."
                    }
                    super::super::diagnostics::GapPosition::Between => {
                        unreachable!("fixture gap position")
                    }
                }
                .into(),
                site: site.clone(),
                boundaries: Vec::new(),
            };
            let document = plan::DocumentPlan {
                document: "paper-pilot".into(),
                language: "en".into(),
                coverage: plan::Coverage::fixture("Coverage.", "Slice."),
                blocks: vec![heading, equation],
                screen: Some(plan::ScreenPlan {
                    gaps: vec![
                        gap(super::super::diagnostics::GapPosition::Before),
                        gap(super::super::diagnostics::GapPosition::After),
                    ],
                    refrains: Vec::new(),
                    index: Vec::new(),
                    html_gaps: BTreeMap::new(),
                    end_matter: Vec::new(),
                }),
            };
            if observed {
                assert!(super::super::markdown::emit(&document, &[]).is_ok());
                continue;
            }
            assert!(super::super::markdown::emit(&document, &[]).is_err());
            let (labels, reader) = super::super::markdown::render_roles(&document)?;
            assert!(labels.contains("<!-- equation unit:fixture eq:fixture:first -->"));
            assert!(!reader.contains("<!-- equation "));
            assert!(!reader.contains("eq:fixture:first"));
            assert_eq!(
                super::super::markdown::erase_annotations(&labels),
                Ok(reader)
            );
            assert_eq!(
                plan::check_emission(&document, &labels, DocumentTarget::Markdown),
                Ok(())
            );
            assert!(
                plan::check_emission(
                    &document,
                    &labels.replacen("<!-- equation unit:fixture", "<!-- equation unit:wrong", 1),
                    DocumentTarget::Markdown,
                )
                .is_err()
            );
            for (before, after) in [
                (
                    "equation-row unit:fixture align 0 none none",
                    "equation-row unit:fixture equation 0 none none",
                ),
                (
                    "equation-row unit:fixture align 0 none none",
                    "equation-row unit:fixture align 9 none none",
                ),
                (
                    "equation-row unit:fixture align 0 none none",
                    "equation-row unit:fixture align 0 4pt none",
                ),
                (" notag -->", " nonumber -->"),
            ] {
                if labels.contains(before) {
                    assert!(
                        plan::check_emission(
                            &document,
                            &labels.replacen(before, after, 1),
                            DocumentTarget::Markdown
                        )
                        .is_err()
                    );
                }
            }
            assert_eq!(markdown.matches("(3.1)").count(), 1);
            assert_eq!(markdown.matches("id=\"equation-").count(), numbers.len());
            assert!(super::super::equation::recover_markdown(&markdown, &planned).is_some());
            assert!(
                super::super::equation::recover_annotated_markdown(
                    &annotated.replace(" notag -->", " none -->"),
                    &planned,
                    "unit:fixture"
                )
                .is_none()
            );
            for changed in [
                markdown.replace("(3.1)", "(3.9)"),
                markdown.replacen("id=\"equation-", "id=\"wrong-", 1),
            ] {
                assert!(super::super::equation::recover_markdown(&changed, &planned).is_none());
            }
        }
        let tagged = r"\begin{align}x&y\eqtag{eq:fixture:tag}{reader $x$}\\a&b\eqtag*{eq:fixture:star}{plain $y$}\end{align}";
        let draft = decode_equation("tag-fixture.tex", tagged, 0, &mut |leaf| {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                .map(|parsed| parsed.draft().clone())
                .map_err(|error| format!("{error:?}"))
        })
        .unwrap();
        let checked = EquationContainer::admit(draft).unwrap();
        let numbers = BTreeMap::from([
            ("eq:fixture:tag".into(), "3.3".into()),
            ("eq:fixture:star".into(), "3.4".into()),
        ]);
        let sources = BTreeMap::from([("tag-fixture.tex".into(), tagged.as_bytes().to_vec())]);
        let plan = super::super::equation::plan_equation(
            super::super::equation::DisplayParent::TopLevel,
            &checked,
            notation,
            None,
            &numbers,
            &sources,
            None,
            &input::site("units/corpus/tag-fixture.toml"),
        )
        .unwrap();
        assert_eq!(plan.rows.len(), 2);
        assert!(!plan.rows[0].tag.as_ref().unwrap().star);
        assert!(plan.rows[1].tag.as_ref().unwrap().star);
        let markdown = super::super::equation::render_markdown(&plan);
        let (annotated, spans) =
            super::super::equation::render_markdown_with_unit(&plan, Some("unit:fixture"));
        assert_eq!(spans.len(), 2);
        assert_eq!(&annotated[spans[0].0.clone()], "eq:fixture:tag");
        assert!(markdown.contains("(reader $`x`$)"));
        assert!(markdown.contains("plain $`y`$"));
        assert!(!markdown.contains("(plain $`y`$)"));
        assert_eq!(markdown.matches("id=\"equation-").count(), 2);
        assert!(super::super::equation::recover_markdown(&markdown, &plan).is_some());
        assert!(
            super::super::equation::recover_markdown(
                &markdown.replace("reader $`x`$", "reader $`z`$"),
                &plan
            )
            .is_none()
        );
        for (paper, number) in [
            (r"\begin{equation*}x\end{equation*}", None),
            (r"\begin{equation}x\end{equation}", Some("4.1")),
        ] {
            let draft = decode_equation("unlabeled-fixture.tex", paper, 0, &mut |leaf| {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                    .map(|parsed| parsed.draft().clone())
                    .map_err(|error| format!("{error:?}"))
            })
            .unwrap();
            let checked = EquationContainer::admit(draft).unwrap();
            let row_numbers = number.map(|value| {
                BTreeMap::from([(("unlabeled-fixture.tex".into(), 0, 0), value.into())])
            });
            let planned = super::super::equation::plan_equation(
                super::super::equation::DisplayParent::TopLevel,
                &checked,
                notation,
                None,
                &BTreeMap::new(),
                &BTreeMap::new(),
                row_numbers.as_ref(),
                &input::site("units/corpus/unlabeled-fixture.toml"),
            )
            .unwrap();
            let markdown = super::super::equation::render_markdown(&planned);
            assert_eq!(markdown.matches("id=\"equation-").count(), 0);
            assert_eq!(planned.rows[0].number.as_deref(), number);
            assert!(super::super::equation::recover_markdown(&markdown, &planned).is_some());
        }
        for paper in [
            r"\begin{align}x&y\notag\label{eq:fixture:bad}\end{align}",
            r"\begin{align}x&y\label{eq:fixture:dup}\label{eq:fixture:dup}\end{align}",
        ] {
            let decoded = decode_equation("invalid-align.tex", paper, 0, &mut |leaf| {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                    .map(|parsed| parsed.draft().clone())
                    .map_err(|error| format!("{error:?}"))
            });
            assert!(decoded.is_err() || EquationContainer::admit(decoded.unwrap()).is_err());
        }
        Ok(())
    })?;
    Ok(())
}

const SKELETON: &str = "schema=1\n[skeleton]\ndocument='main'\nsections=[{heading='sec:fixture:heading',children=[]}]\n";
const DISPLAY: &str = "schema=1\n[display]\nunit='sec:fixture:caption'\nkind='figure'\n[display.bodies.markdown]\nen='> A'\n[display.bodies.latex]\nen='\\begin{picture}(1,1)\\put(0,0){A}\\end{picture}'\n";
fn source(file: &str, text: &str) -> crate::UnitSource {
    crate::UnitSource {
        file: file.into(),
        bytes: text.as_bytes().into(),
    }
}
fn sources(
    text: &str,
) -> Result<
    (
        Vec<ftoo_manifest::SkeletonDraft>,
        Vec<ftoo_manifest::DisplayDraft>,
    ),
    DocumentError,
> {
    input::assembly_sources(
        &[source("units/skeletons/main.toml", SKELETON)],
        &[source("units/displays/a.toml", text)],
    )
}
fn boundary(site: UnitSite, rule: RuleId, stage: UnitStage, fault: UnitFault) -> DocumentError {
    DocumentError::Boundary(
        UnitErrors::from_diagnostics(vec![UnitDiagnostic {
            rule,
            stage,
            unit: None,
            language: None,
            site,
            fault,
        }])
        .unwrap(),
    )
}
fn location(path: &[&str], anchor: SourceAnchor) -> UnitSite {
    UnitSite {
        file: "units/displays/a.toml".into(),
        path: path.iter().map(|p| PathPart::Key((*p).into())).collect(),
        anchor,
        decoded: None,
        occurrence: None,
    }
}
#[test]
fn picture_integer_faults_retain_raw_literal_and_decoded_body_locations() {
    let original = sources(DISPLAY).unwrap().1;
    for token in ["00", "01", "-0", "-01", "+1", "", "-", "١"] {
        let text = DISPLAY.replace("picture}(1,1)", &format!("picture}}({token},1)"));
        let drafts = sources(&text).unwrap().1;
        let body = &drafts[0].bodies[&DocumentTarget::Latex].languages["en"];
        let begin = text.find("en='\\begin{picture}").unwrap() + 3;
        let end = begin + body.value.len() + 2;
        let mut expected_site = location(
            &["display", "bodies", "latex", "en"],
            SourceAnchor::Bytes(begin, end),
        );
        expected_site.decoded = Some(16..16 + token.len());
        let fault = ftoo_manifest::AssemblyInputFault::DisplaySyntax {
            kind: DisplayKind::Figure,
            reason: ftoo_manifest::DisplaySyntaxReason::InvalidInteger,
            token: token.into(),
            expected: vec!["minimal decimal integer".into()],
        };
        let actual =
            ftoo_manifest::parse_display_body(DisplayKind::Figure, DocumentTarget::Latex, body)
                .unwrap_err();
        assert_eq!(*actual, (expected_site, fault.clone()));
        assert_eq!(actual.1.to_string(), format!("{fault:?}"));
        let restored = sources(DISPLAY).unwrap().1;
        assert_eq!(restored, original);
        assert!(
            ftoo_manifest::parse_display_body(
                DisplayKind::Figure,
                DocumentTarget::Latex,
                &restored[0].bodies[&DocumentTarget::Latex].languages["en"]
            )
            .is_ok()
        );
    }
}

#[test]
fn companion_schema_tokens_and_quoted_key_spelling_are_exact() {
    let original = sources(DISPLAY).unwrap();
    for token in ["0", "2", "+1", "0x1", "0o1", "0b1", "1_0"] {
        let text = DISPLAY.replacen("schema=1", &format!("schema={token}"), 1);
        let expected = boundary(
            location(&["schema"], SourceAnchor::Bytes(7, 7 + token.len())),
            RuleId::M003,
            UnitStage::Shape,
            UnitFault::SchemaValue {
                expected: "1".into(),
                actual: token.into(),
            },
        );
        let actual = sources(&text).unwrap_err();
        assert_eq!(actual, expected);
        assert_eq!(actual.to_string(), expected.to_string());
        assert_eq!(sources(DISPLAY).unwrap().1, original.1);
    }
    for (token, kind) in [
        ("'1'", ShapeKind::String),
        ("true", ShapeKind::Boolean),
        ("[]", ShapeKind::Array),
        ("{}", ShapeKind::Table),
    ] {
        let text = DISPLAY.replacen("schema=1", &format!("schema={token}"), 1);
        let expected = boundary(
            location(&["schema"], SourceAnchor::Bytes(7, 7 + token.len())),
            RuleId::M004,
            UnitStage::Shape,
            UnitFault::WrongType {
                expected: ShapeKind::Integer,
                actual: kind,
            },
        );
        assert_eq!(sources(&text).unwrap_err(), expected);
        assert_eq!(sources(DISPLAY).unwrap().1, original.1);
    }
    let quoted = sources(&DISPLAY.replacen("schema=1", "\"schema\"=1", 1)).unwrap();
    assert_eq!(quoted.1[0].unit.value, original.1[0].unit.value);
    assert_eq!(quoted.1[0].kind, DisplayKind::Figure);
}
#[test]
fn companion_source_phases_suppress_later_skeleton_and_display_faults() {
    for (bytes, fault, anchor) in [
        (vec![255], UnitFault::InvalidUtf8, SourceAnchor::Bytes(0, 1)),
        (
            vec![239, 187, 191],
            UnitFault::Bom,
            SourceAnchor::Bytes(0, 3),
        ),
    ] {
        let actual = input::assembly_sources(
            &[source("units/skeletons/main.toml", "schema=1\nextra=0")],
            &[crate::UnitSource {
                file: "units/displays/a.toml".into(),
                bytes,
            }],
        )
        .unwrap_err();
        assert_eq!(
            actual,
            boundary(
                location(&[], anchor),
                RuleId::M001,
                UnitStage::Encoding,
                fault
            )
        );
        assert_eq!(
            sources(DISPLAY).unwrap().1[0].unit.value,
            "sec:fixture:caption"
        );
    }
    let text = "schema=1\nschema=1\n";
    let expected = boundary(
        location(&[], SourceAnchor::Bytes(9, 15)),
        RuleId::M002,
        UnitStage::Syntax,
        UnitFault::TomlSyntax {
            message: "duplicate key".into(),
        },
    );
    assert_eq!(sources(text).unwrap_err(), expected);
    for token in ["1.0", "1e0", "+inf", "-inf", "nan"] {
        let text = format!("schema=1\nextra=[{token}]\n");
        let mut site = location(&["extra"], SourceAnchor::Bytes(16, 16 + token.len()));
        site.path.push(PathPart::Index(0));
        let expected = boundary(
            site,
            RuleId::M003,
            UnitStage::Numeric,
            UnitFault::NonIntegerNumber {
                token: token.into(),
            },
        );
        assert_eq!(sources(&text).unwrap_err(), expected);
    }
}
#[test]
fn companion_shapes_are_closed_at_every_fixed_object() {
    for (text, path, name, expected) in [
        (
            "schema=1\nextra=0\n",
            vec![],
            "extra",
            vec!["schema", "display"],
        ),
        (
            "schema=1\n[display]\nextra=0\n",
            vec!["display"],
            "extra",
            vec!["unit", "kind", "bodies"],
        ),
        (
            "schema=1\n[display]\nunit='sec:fixture:caption'\nkind='table'\n[display.bodies]\nhtml={}\n",
            vec!["display", "bodies"],
            "html",
            vec!["markdown", "latex"],
        ),
    ] {
        let offset = text.find(&format!("{name}=")).unwrap();
        let mut path = path;
        path.push(name);
        let expected = boundary(
            location(&path, SourceAnchor::Bytes(offset, offset + name.len())),
            RuleId::M004,
            UnitStage::Shape,
            UnitFault::UnknownField {
                name: name.into(),
                expected: expected.into_iter().map(str::to_owned).collect(),
            },
        );
        let actual = sources(text).unwrap_err();
        assert_eq!(actual, expected);
        assert_eq!(actual.to_string(), expected.to_string());
        assert_eq!(sources(DISPLAY).unwrap().1.len(), 1);
    }
    for (before, after, path, expected_kind) in [
        (
            "unit='sec:fixture:caption'",
            "unit=1",
            vec!["display", "unit"],
            ShapeKind::String,
        ),
        (
            "kind='figure'",
            "kind=1",
            vec!["display", "kind"],
            ShapeKind::String,
        ),
        (
            "en='> A'",
            "en=1",
            vec!["display", "bodies", "markdown", "en"],
            ShapeKind::String,
        ),
    ] {
        let text = DISPLAY.replace(before, after);
        let offset = text.find(after).unwrap() + after.len() - 1;
        let expected = boundary(
            location(&path, SourceAnchor::Bytes(offset, offset + 1)),
            RuleId::M004,
            UnitStage::Shape,
            UnitFault::WrongType {
                expected: expected_kind,
                actual: ShapeKind::Integer,
            },
        );
        assert_eq!(sources(&text).unwrap_err(), expected);
        assert_eq!(sources(DISPLAY).unwrap().1.len(), 1);
    }
    let text = DISPLAY.replace("kind='figure'", "kind='image'");
    let start = text.find("'image'").unwrap();
    let mut site = location(&["display", "kind"], SourceAnchor::Bytes(start, start + 7));
    site.decoded = Some(0..5);
    assert_eq!(
        sources(&text).unwrap_err(),
        failure(
            RuleId::M004,
            AssemblyStage::Shape,
            AssemblySite::Source(site),
            AssemblyFault::UnknownToken {
                value: "image".into(),
                expected: vec!["table".into(), "figure".into()]
            }
        )
    );
}

#[test]
fn companion_missing_and_wrong_typed_objects_keep_exact_parent_and_value_sites() {
    for (text, path, name) in [
        ("schema=1\n", vec![], "display"),
        ("display={}\n", vec![], "schema"),
        ("schema=1\ndisplay={}\n", vec!["display"], "unit"),
        (
            "schema=1\ndisplay={unit='sec:fixture:caption'}\n",
            vec!["display"],
            "kind",
        ),
        (
            "schema=1\ndisplay={unit='sec:fixture:caption',kind='figure'}\n",
            vec!["display"],
            "bodies",
        ),
        (
            "schema=1\ndisplay={unit='sec:fixture:caption',kind='figure',bodies={}}\n",
            vec!["display", "bodies"],
            "markdown",
        ),
        (
            "schema=1\ndisplay={unit='sec:fixture:caption',kind='figure',bodies={markdown={}}}\n",
            vec!["display", "bodies"],
            "latex",
        ),
    ] {
        let anchor = path.last().map_or(SourceAnchor::WholeFile, |name| {
            SourceAnchor::Parent(
                text.find(&format!("{name}=")).unwrap() + name.len() + 1,
                text.len() - path.len(),
            )
        });
        let expected = boundary(
            location(&path, anchor),
            RuleId::M004,
            UnitStage::Shape,
            UnitFault::MissingField { name: name.into() },
        );
        let actual = sources(text).unwrap_err();
        assert_eq!(actual, expected);
        assert_eq!(actual.to_string(), expected.to_string());
        assert_eq!(sources(DISPLAY).unwrap().1.len(), 1);
    }
    for (text, path, marker) in [
        ("schema=1\ndisplay=2\n", vec!["display"], "display="),
        (
            "schema=1\ndisplay={unit='sec:fixture:caption',kind='figure',bodies=2}\n",
            vec!["display", "bodies"],
            "bodies=",
        ),
        (
            "schema=1\ndisplay={unit='sec:fixture:caption',kind='figure',bodies={markdown=2,latex={}}}\n",
            vec!["display", "bodies", "markdown"],
            "markdown=",
        ),
        (
            "schema=1\ndisplay={unit='sec:fixture:caption',kind='figure',bodies={markdown={},latex=2}}\n",
            vec!["display", "bodies", "latex"],
            "latex=",
        ),
    ] {
        let start = text.find(marker).unwrap() + marker.len();
        let expected = boundary(
            location(&path, SourceAnchor::Bytes(start, start + 1)),
            RuleId::M004,
            UnitStage::Shape,
            UnitFault::WrongType {
                expected: ShapeKind::Table,
                actual: ShapeKind::Integer,
            },
        );
        assert_eq!(sources(text).unwrap_err(), expected);
        assert_eq!(sources(DISPLAY).unwrap().1.len(), 1);
    }
}
#[test]
fn companion_global_shapes_collect_one_per_source_and_numeric_faults_precede_all_shapes() {
    let errors = input::assembly_sources(
        &[source("units/skeletons/main.toml", "schema=1\n")],
        &[source("units/displays/a.toml", "schema=1\n")],
    )
    .unwrap_err();
    let expected = DocumentError::Boundary(
        UnitErrors::from_diagnostics(vec![
            UnitDiagnostic {
                rule: RuleId::M004,
                stage: UnitStage::Shape,
                unit: None,
                language: None,
                site: location(&[], SourceAnchor::WholeFile),
                fault: UnitFault::MissingField {
                    name: "display".into(),
                },
            },
            UnitDiagnostic {
                rule: RuleId::M004,
                stage: UnitStage::Shape,
                unit: None,
                language: None,
                site: UnitSite {
                    anchor: SourceAnchor::WholeFile,
                    ..input::site("units/skeletons/main.toml")
                },
                fault: UnitFault::MissingField {
                    name: "skeleton".into(),
                },
            },
        ])
        .unwrap(),
    );
    assert_eq!(errors, expected);
    assert_eq!(errors.to_string(), expected.to_string());
    let invalid = source("units/displays/a.toml", "schema=1\nextra=[1.0]\n");
    let mut site = location(&["extra"], SourceAnchor::Bytes(16, 19));
    site.path.push(PathPart::Index(0));
    assert_eq!(
        input::assembly_sources(
            &[source("units/skeletons/main.toml", "schema=1\n")],
            &[invalid]
        )
        .unwrap_err(),
        boundary(
            site,
            RuleId::M003,
            UnitStage::Numeric,
            UnitFault::NonIntegerNumber {
                token: "1.0".into()
            }
        )
    );
}
#[test]
fn companion_actual_file_mutations_restore_and_reread_the_same_inventory() {
    let directory = Directory::new();
    fs::create_dir_all(directory.0.join("units/displays")).unwrap();
    let path = directory.0.join("units/displays/a.toml");
    fs::write(&path, DISPLAY).unwrap();
    let read = || {
        let files = input::discover(&directory.0, "units/displays", true).unwrap();
        let sources = input::sources(&directory.0, &files).unwrap();
        input::assembly_sources(&[source("units/skeletons/main.toml", SKELETON)], &sources)
    };
    let original = fs::read(&path).unwrap();
    let baseline = read().unwrap();
    for token in ["+1", "0x1", "2"] {
        let changed = DISPLAY.replacen("schema=1", &format!("schema={token}"), 1);
        fs::write(&path, &changed).unwrap();
        let expected = boundary(
            location(&["schema"], SourceAnchor::Bytes(7, 7 + token.len())),
            RuleId::M003,
            UnitStage::Shape,
            UnitFault::SchemaValue {
                expected: "1".into(),
                actual: token.into(),
            },
        );
        assert_eq!(read().unwrap_err(), expected);
        assert_eq!(fs::read(&path).unwrap(), changed.as_bytes());
        fs::write(&path, &original).unwrap();
        assert_eq!(read().unwrap().1, baseline.1);
        assert_eq!(fs::read(&path).unwrap(), original);
    }
}

#[test]
fn companion_source_inventory_and_byte_bounds_have_complete_controls() {
    let skeleton = source("units/skeletons/main.toml", SKELETON);
    for name in [
        "",
        "../escape.toml",
        "units/displays/a\\b.toml",
        "units/displays/a\0.toml",
    ] {
        assert_eq!(
            input::assembly_sources(std::slice::from_ref(&skeleton), &[source(name, DISPLAY)])
                .unwrap_err(),
            DocumentError::Input(DocumentInputFault::InvalidSourceName { value: name.into() })
        );
    }
    let display = source("units/displays/a.toml", DISPLAY);
    assert_eq!(
        input::assembly_sources(std::slice::from_ref(&skeleton), &[display.clone(), display])
            .unwrap_err(),
        DocumentError::Input(DocumentInputFault::DuplicateSource {
            file: "units/displays/a.toml".into(),
            positions: vec![1, 2]
        })
    );
    let mut bytes = DISPLAY.to_owned();
    bytes.push('#');
    bytes.push_str(&"x".repeat(1_048_576 - bytes.len()));
    assert_eq!(
        sources(&bytes).unwrap().1[0].unit.value,
        "sec:fixture:caption"
    );
    bytes.push('x');
    let site = AssemblySite::Source(input::site("units/displays/a.toml"));
    let fault = AssemblyFault::Limit {
        resource: ftoo_manifest::AssemblyResource::SourceBytes,
        limit: 1_048_576,
        actual: 1_048_577,
    };
    let actual = sources(&bytes).unwrap_err();
    assert_eq!(
        actual,
        failure(
            RuleId::M058,
            AssemblyStage::Source,
            site.clone(),
            fault.clone()
        )
    );
    assert_eq!(
        actual.to_string(),
        format!(
            "M058 Source document=None unit=None language=None target=None at {site:?}: {fault:?}\n"
        )
    );
    let restored = sources(DISPLAY).unwrap();
    assert_eq!(restored.1[0].unit.value, "sec:fixture:caption");
}

#[cfg(unix)]
#[test]
fn companion_discovery_refuses_entries_and_restores_absent_and_empty_controls() {
    use std::os::unix::fs::symlink;
    let directory = Directory::new();
    let folder = directory.0.join("units/displays");
    assert_eq!(
        input::discover(&directory.0, "units/displays", true),
        Ok(vec![])
    );
    fs::create_dir_all(&folder).unwrap();
    assert_eq!(
        input::discover(&directory.0, "units/displays", true),
        Ok(vec![])
    );
    let path = folder.join("a.toml");
    fs::write(&path, DISPLAY).unwrap();
    let read = || {
        let files = input::discover(&directory.0, "units/displays", true)?;
        input::sources(&directory.0, &files)
    };
    let baseline = vec![source("units/displays/a.toml", DISPLAY)];
    assert_eq!(read(), Ok(baseline.clone()));
    for kind in [
        DocumentEntryKind::Symlink,
        DocumentEntryKind::Directory,
        DocumentEntryKind::NonTomlFile,
    ] {
        fs::remove_file(&path).unwrap();
        let bad_path = if kind == DocumentEntryKind::NonTomlFile {
            folder.join("a.txt")
        } else {
            path.clone()
        };
        match kind {
            DocumentEntryKind::Symlink => symlink("missing", &bad_path).unwrap(),
            DocumentEntryKind::Directory => fs::create_dir(&bad_path).unwrap(),
            _ => fs::write(&bad_path, DISPLAY).unwrap(),
        }
        let fault = DocumentError::Input(DocumentInputFault::UnexpectedEntry {
            path: bad_path.clone(),
            kind,
        });
        let actual = read().unwrap_err();
        assert_eq!(actual, fault);
        assert_eq!(
            actual.to_string(),
            format!("Input(UnexpectedEntry {{ path: {bad_path:?}, kind: {kind:?} }})")
        );
        if kind == DocumentEntryKind::Directory {
            fs::remove_dir(&bad_path).unwrap();
        } else {
            fs::remove_file(&bad_path).unwrap();
        }
        fs::write(&path, DISPLAY).unwrap();
        assert_eq!(read(), Ok(baseline.clone()));
        assert_eq!(fs::read(&path).unwrap(), DISPLAY.as_bytes());
    }
    fs::remove_file(&path).unwrap();
    fs::remove_dir(&folder).unwrap();
    assert_eq!(read(), Ok(vec![]));
}

#[test]
fn display_owner_does_not_relax_closed_statement_schema_or_unused_math() {
    let declaration = source(
        "units/documents.toml",
        "schema=1\n[documents.main]\nrequired-languages=['en']\n",
    );
    let text = "schema=1\n[unit]\nid='sec:fixture:caption'\ndocument='main'\nmath={value='x'}\n[unit.texts]\nen='Caption.'\n";
    let value_at = text.find("value=").unwrap();
    let mut site = input::site("units/statements/caption.toml");
    site.path = vec![
        PathPart::Key("unit".into()),
        PathPart::Key("math".into()),
        PathPart::Key("value".into()),
    ];
    site.anchor = SourceAnchor::Bytes(value_at, value_at + 5);
    let expected = crate::UnitLoadError::Admission(
        UnitErrors::from_diagnostics(vec![UnitDiagnostic {
            rule: RuleId::M041,
            stage: UnitStage::Content,
            unit: Some("sec:fixture:caption".into()),
            language: None,
            site,
            fault: UnitFault::UnusedMath {
                name: "value".into(),
            },
        }])
        .unwrap(),
    );
    let companion = DISPLAY.replace("> A", "> @math{value}");
    assert_eq!(sources(&companion).unwrap().1.len(), 1);
    let actual = crate::load_unit_sources(
        declaration.clone(),
        vec![source("units/statements/caption.toml", text)],
    )
    .unwrap_err();
    assert_eq!(actual, expected);
    assert_eq!(actual.to_string(), expected.to_string());
    let valid = text.replace("Caption.", "Caption @math{value}.");
    let baseline = crate::load_unit_sources(
        declaration.clone(),
        vec![source("units/statements/caption.toml", &valid)],
    )
    .unwrap();
    let changed = valid.replacen("math={value='x'}", "display={}\nmath={value='x'}", 1);
    let at = changed.find("display=").unwrap();
    let expected = crate::UnitLoadError::Admission(
        UnitErrors::from_diagnostics(vec![UnitDiagnostic {
            rule: RuleId::M004,
            stage: UnitStage::Shape,
            unit: Some("sec:fixture:caption".into()),
            language: None,
            site: UnitSite {
                file: "units/statements/caption.toml".into(),
                path: vec![
                    PathPart::Key("unit".into()),
                    PathPart::Key("display".into()),
                ],
                anchor: SourceAnchor::Bytes(at, at + 7),
                decoded: None,
                occurrence: None,
            },
            fault: UnitFault::UnknownField {
                name: "display".into(),
                expected: vec![
                    "id".into(),
                    "document".into(),
                    "math".into(),
                    "texts".into(),
                ],
            },
        }])
        .unwrap(),
    );
    assert_eq!(
        crate::load_unit_sources(
            declaration.clone(),
            vec![source("units/statements/caption.toml", &changed)]
        )
        .unwrap_err(),
        expected
    );
    assert_eq!(
        crate::load_unit_sources(
            declaration,
            vec![source("units/statements/caption.toml", &valid)]
        )
        .unwrap(),
        baseline
    );
}

fn fixture_plan(kind: DisplayKind, markdown: &str, latex: &str) -> plan::DocumentPlan {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let mut bodies = BTreeMap::new();
    for (target, text) in [
        (DocumentTarget::Markdown, markdown),
        (DocumentTarget::Latex, latex),
    ] {
        let source = ftoo_manifest::LocatedString {
            value: text.into(),
            site: location(
                &[
                    "display",
                    "bodies",
                    if target == DocumentTarget::Markdown {
                        "markdown"
                    } else {
                        "latex"
                    },
                    "en",
                ],
                SourceAnchor::Unavailable,
            ),
        };
        let parsed = ftoo_manifest::parse_display_body(kind, target, &source).unwrap();
        let mut regions = Vec::new();
        for region in parsed.regions() {
            let text = &region.source().value;
            let mut replacements = Vec::new();
            for tag in region.tags() {
                let site = region.site(tag.site());
                let token = format!(
                    "u1-d{}-en-o{}",
                    if target == DocumentTarget::Markdown {
                        "markdown"
                    } else {
                        "latex"
                    },
                    site.occurrence.unwrap()
                );
                replacements.push((
                    tag.site().decoded.clone().unwrap(),
                    plan::Inline::Tag {
                        handle: tag.input().into(),
                        label: book.resolve(tag.input()).unwrap().label().into(),
                        token,
                        site,
                    },
                ));
            }
            for math in region.math() {
                replacements.push((
                    math.site().decoded.clone().unwrap(),
                    plan::Inline::Math {
                        definition_site: super::super::input::site("fixture-math.toml"),
                        key: math.name().into(),
                        markdown: r"\underbrace{{c}_{1}}_{\text{pending}}".into(),
                        latex: r"\FtooQCoefficientOne{}".into(),
                        pending: vec![],
                        site: region.site(math.site()),
                    },
                ));
            }
            for (value, site, citation) in region.spans() {
                replacements.push((
                    site.decoded.clone().unwrap(),
                    if citation {
                        plan::Inline::Citation {
                            identity: synthetic_citation_identity(
                                &value,
                                "sec:fixture:caption",
                                "dec:weld",
                                "u1-c0",
                            ),
                            text: value,
                            site: region.site(&site),
                        }
                    } else {
                        plan::Inline::Mention {
                            text: value,
                            site: region.site(&site),
                        }
                    },
                ));
            }
            replacements.sort_by_key(|(range, _)| range.start);
            let mut runs = Vec::new();
            let mut at = 0;
            for (range, run) in replacements {
                if at < range.start {
                    runs.push(plan::Inline::Text(text[at..range.start].into()));
                }
                runs.push(run);
                at = range.end;
            }
            if at < text.len() {
                runs.push(plan::Inline::Text(text[at..].into()));
            }
            if let Some(plan::Inline::Text(text)) = runs.first_mut() {
                *text = text.trim_start().into();
            }
            if let Some(plan::Inline::Text(text)) = runs.last_mut() {
                *text = text.trim_end().into();
            }
            regions.push(plan::Block {
                pending_names: BTreeMap::new(),
                unit: "sec:fixture:caption".into(),
                depth: None,
                quotation: false,
                paragraph: false,
                equation: false,
                econ: None,
                result: None,
                plain: None,
                site: region.site(&region.source().site),
                runs,
                displays: BTreeMap::new(),
            });
        }
        bodies.insert(
            target,
            plan::DisplayBody {
                source: source.value,
                layout: parsed.layout().clone(),
                regions,
                site: source.site,
            },
        );
    }
    plan::DocumentPlan {
        document: "main".into(),
        language: "en".into(),
        coverage: plan::Coverage::fixture("Coverage.", "Slice."),
        screen: None,
        blocks: vec![plan::Block {
            pending_names: BTreeMap::new(),
            unit: "sec:fixture:caption".into(),
            depth: None,
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: input::site("units/statements/caption.toml"),
            runs: vec![plan::Inline::Text("Registered claims.".into())],
            displays: bodies,
        }],
    }
}
const TABLE_MD: &str = "| Coefficient | Claim |\n| :--- | ---: |\n| @tag{c:1} | @tag{v:1} |";
const TABLE_TEX: &str =
    r"\begin{tabular}{lr} Coefficient & Claim \\ \hline @tag{c:1} & @tag{v:1} \\ \end{tabular}";
const FIGURE_MD: &str = "> @tag{c:1} → @tag{c:3}";
const FIGURE_TEX: &str = r"\begin{picture}(120,20)\put(0,10){@tag{c:1}}\put(35,10){\vector(1,0){40}}\put(90,10){@tag{c:3}}\end{picture}";

fn expected_records(kind: DisplayKind, target: DocumentTarget) -> Vec<EmissionRecord> {
    let text = match (kind, target) {
        (DisplayKind::Table, DocumentTarget::Markdown) => TABLE_MD,
        (DisplayKind::Table, DocumentTarget::Latex) => TABLE_TEX,
        (DisplayKind::Figure, DocumentTarget::Markdown) => FIGURE_MD,
        (DisplayKind::Figure, DocumentTarget::Latex) => FIGURE_TEX,
    };
    let source_site = location(
        &[
            "display",
            "bodies",
            if target == DocumentTarget::Markdown {
                "markdown"
            } else {
                "latex"
            },
            "en",
        ],
        SourceAnchor::Unavailable,
    );
    let record = |kind, value: &str, site: UnitSite| EmissionRecord {
        kind,
        unit: "sec:fixture:caption".into(),
        language: "en".into(),
        target,
        occurrence: site.occurrence,
        value: value.into(),
        site,
    };
    let mut records = vec![
        record(
            EmissionKind::Caption,
            "Registered claims.",
            input::site("units/statements/caption.toml"),
        ),
        record(EmissionKind::Body, text, source_site.clone()),
    ];
    for (index, handle, label) in [
        (0, "c:1", "def:langevin:coefficient-one"),
        (
            1,
            if kind == DisplayKind::Table {
                "v:1"
            } else {
                "c:3"
            },
            if kind == DisplayKind::Table {
                "claim:langevin:coefficient-one-value"
            } else {
                "def:langevin:coefficient-three"
            },
        ),
    ] {
        let mut site = source_site.clone();
        site.path.push(PathPart::Key("regions".into()));
        if kind == DisplayKind::Table {
            site.path.extend([
                PathPart::Index(if target == DocumentTarget::Markdown {
                    2
                } else {
                    1
                }),
                PathPart::Index(index),
            ]);
        } else {
            site.path
                .push(PathPart::Index(if target == DocumentTarget::Markdown {
                    0
                } else {
                    index * 2
                }));
        }
        let start = text.find(&format!("@tag{{{handle}}}")).unwrap();
        site.decoded = Some(start..start + 9);
        site.occurrence = Some(index);
        records.push(record(EmissionKind::Tag, label, site));
    }
    records
}

#[test]
fn display_emission_omission_repetition_and_change_have_complete_inventories() {
    for (kind, md, tex) in [
        (DisplayKind::Table, TABLE_MD, TABLE_TEX),
        (DisplayKind::Figure, FIGURE_MD, FIGURE_TEX),
    ] {
        let plan = fixture_plan(kind, md, tex);
        for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
            let expected = expected_records(kind, target);
            assert_eq!(plan.records(target), expected);
            let origins: Vec<_> = expected
                .iter()
                .map(|record| SourceOrigin {
                    unit: Some(record.unit.clone()),
                    language: Some(record.language.clone()),
                    target: Some(target),
                    site: record.site.clone(),
                })
                .collect();
            assert_eq!(plan.origins(target), origins);
            let source = if target == DocumentTarget::Markdown {
                markdown::render(&plan)
            } else {
                latex::render(&plan)
            };
            let body = display::render(&plan.blocks[0].displays[&target], target);
            let beginning = source.find(&body).unwrap();
            let missing = if target == DocumentTarget::Markdown {
                source[..beginning - 1].to_owned()
            } else {
                source.replace(&format!("{body}\n"), "")
            };
            let repeated = source.replacen(&body, &format!("{body}\n{body}"), 1);
            let changed = source.replacen(
                "label def:langevin:coefficient-one",
                "label def:langevin:coefficient-three",
                1,
            );
            let mut changed_body = expected[1].clone();
            changed_body.value = body.trim_end_matches('\n').replacen(
                "label def:langevin:coefficient-one",
                "label def:langevin:coefficient-three",
                1,
            );
            let mut changed_tag = expected[2].clone();
            changed_tag.value = "def:langevin:coefficient-three".into();
            let cases = [
                (
                    missing,
                    AssemblyFault::EmissionMismatch {
                        missing: expected[1..].to_vec(),
                        unexpected: vec![],
                        changed: vec![],
                    },
                ),
                (
                    repeated,
                    AssemblyFault::EmissionMismatch {
                        missing: vec![],
                        unexpected: expected[1..].to_vec(),
                        changed: vec![],
                    },
                ),
                (
                    changed,
                    AssemblyFault::EmissionMismatch {
                        missing: vec![],
                        unexpected: vec![],
                        changed: vec![
                            EmissionChange {
                                expected: expected[1].clone(),
                                actual: changed_body,
                            },
                            EmissionChange {
                                expected: expected[2].clone(),
                                actual: changed_tag,
                            },
                        ],
                    },
                ),
            ];
            for (changed, fault) in cases {
                let marker = if target == DocumentTarget::Markdown {
                    "<!-- unit "
                } else {
                    "% unit "
                };
                let start = changed.find(marker).unwrap();
                let site = AssemblySite::Generated {
                    path: format!(
                        "generated/documents/main/en.{}",
                        if target == DocumentTarget::Markdown {
                            "labels.md"
                        } else {
                            "tex"
                        }
                    ),
                    bytes: start..changed.len(),
                    origins: origins.clone(),
                };
                let expected = failure(
                    RuleId::M055,
                    AssemblyStage::Emission,
                    site.clone(),
                    fault.clone(),
                );
                let actual = plan::check_emission(&plan, &changed, target).unwrap_err();
                assert_eq!(actual, expected);
                assert_eq!(
                    actual.to_string(),
                    format!(
                        "M055 Emission document=None unit=None language=None target=None at {site:?}: {fault:?}\n"
                    )
                );
                assert_eq!(plan::check_emission(&plan, &source, target), Ok(()));
            }
        }
    }
}
#[test]
fn display_writers_have_independent_full_document_goldens_and_neutral_harvests() {
    for (kind, md, tex, md_body, tex_body) in [
        (
            DisplayKind::Table,
            TABLE_MD,
            TABLE_TEX,
            "| Coefficient | Claim |\n| :--- | ---: |\n| c:1<!-- label def:langevin:coefficient-one --> | v:1<!-- label claim:langevin:coefficient-one-value --> |\n",
            "\\begin{center}\n\\begin{tabular}{lr}\nCoefficient & Claim \\\\\n\\hline\n\\FtdocTag{c:1}{u1-dlatex-en-o0}% label def:langevin:coefficient-one\n & \\FtdocTag{v:1}{u1-dlatex-en-o1}% label claim:langevin:coefficient-one-value\n \\\\\n\\end{tabular}\n\\end{center}\n",
        ),
        (
            DisplayKind::Figure,
            FIGURE_MD,
            FIGURE_TEX,
            "> c:1<!-- label def:langevin:coefficient-one --> → c:3<!-- label def:langevin:coefficient-three -->\n",
            "\\begingroup\\setlength{\\unitlength}{1pt}\n\\begin{picture}(120,20)\n\\put(0,10){\\FtdocTag{c:1}{u1-dlatex-en-o0}% label def:langevin:coefficient-one\n}\n\\put(35,10){\\vector(1,0){40}}\n\\put(90,10){\\FtdocTag{c:3}{u1-dlatex-en-o1}% label def:langevin:coefficient-three\n}\n\\end{picture}\n\\endgroup\n",
        ),
    ] {
        let plan = fixture_plan(kind, md, tex);
        let expected_md = format!(
            "<!-- generated document main language en -->\nCoverage.<br>\nSlice.\n\n<!-- unit sec:fixture:caption document main language en -->\nRegistered claims.\n\n{md_body}"
        );
        let expected_tex = format!(
            "{}\\FtdocContext{{main}}{{en}}\n\\begin{{document}}\nCoverage.\n\nSlice.\n\n% unit sec:fixture:caption document main language en\nRegistered claims.\n\n{tex_body}\n\\end{{document}}\n",
            latex::PREAMBLE
        );
        assert_eq!(markdown::render(&plan), expected_md);
        assert_eq!(latex::render(&plan), expected_tex);
        for (target, source) in [
            (DocumentTarget::Markdown, expected_md.as_str()),
            (DocumentTarget::Latex, expected_tex.as_str()),
        ] {
            assert_eq!(plan::check_emission(&plan, source, target), Ok(()));
        }
        let harvest = ftoo_manifest::check_markdown_sources(vec![ftoo_manifest::MarkdownSource {
            file: "generated/documents/main/en.labels.md".into(),
            bytes: expected_md.into_bytes(),
        }])
        .unwrap();
        assert_eq!(harvest.mints(), []);
        assert_eq!(harvest.citations(), []);
    }
}
pub(super) fn support_required_real_table_and_picture_consume_pending_math_and_literal_spans(
    support: &NativeSupport,
    lock: &native_support::Lock,
    checks: &mut Vec<CaseEvidence>,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let graph = ftoo_manifest::seed()?;
    let book = reader_fixture_book(&graph);
    let notation = fs::read_to_string(root.join("generated/notation.tex"))?;
    for (index, (kind, md, tex)) in [
        (
            DisplayKind::Table,
            "| Value |\n| --- |\n| @math{value} `dec:weld:equal-address-sets` |",
            r"\begin{tabular}{l} Value \\ @math{value} `dec:weld:equal-address-sets` \\ \end{tabular}",
        ),
        (
            DisplayKind::Figure,
            "> @math{value} @tag{c:1}",
            r"\begin{picture}(120,20)\put(0,10){@math{value} @tag{c:1}}\put(35,0){\line(1,0){40}}\end{picture}",
        ),
        (DisplayKind::Figure, FIGURE_MD, FIGURE_TEX),
    ].into_iter().enumerate() {
        let mut plan = fixture_plan(kind, md, tex);
        if kind == DisplayKind::Figure {
            relation_caption(&mut plan);
        }
        let address = runtime::render(&book, std::slice::from_ref(&plan))?;
        let source = latex::render(&plan);
        assert_eq!(
            plan::check_emission(&plan, &source, DocumentTarget::Latex),
            Ok(())
        );
        checks.push(CaseEvidence::new(format!("display/{index}"), native::consume_plan(support, lock, &source, &notation, &address, &plan), Ok(())));
        assert_eq!(
            runtime::check(&book, std::slice::from_ref(&plan), &address),
            Ok(())
        );
    }
    Ok(())
}

fn relation_caption(plan: &mut plan::DocumentPlan) {
    let block = &mut plan.blocks[0];
    block.unit = "sec:coefficients:relation".into();
    block.runs = vec![
        plan::Inline::Text("Relation ".into()),
        plan::Inline::Math {
            definition_site: super::super::input::site("fixture-math.toml"),
            key: "value".into(),
            markdown: r"({\underbrace{{c}_{1}}_{\text{pending}}}={\frac{1}{3}})".into(),
            latex: r"({\FtooQCoefficientOne{}}={\frac{1}{3}})".into(),
            pending: vec![],
            site: input::site("units/statements/relation.toml"),
        },
        plan::Inline::Text("; see ".into()),
        plan::Inline::Citation {
            identity: synthetic_citation_identity(
                "dec:weld:equal-address-sets",
                "sec:coefficients:relation",
                "dec:weld",
                "u1-c0",
            ),
            text: "dec:weld:equal-address-sets".into(),
            site: input::site("units/statements/relation.toml"),
        },
        plan::Inline::Text(".".into()),
    ];
    for body in block.displays.values_mut() {
        for region in &mut body.regions {
            region.unit.clone_from(&block.unit);
        }
    }
}

#[test]
fn complete_figure_caption_pending_math_and_citation_match_literal_blocks() {
    let mut plan = fixture_plan(DisplayKind::Figure, FIGURE_MD, FIGURE_TEX);
    relation_caption(&mut plan);
    let markdown = concat!(
        "<!-- generated document main language en -->\nCoverage.<br>\nSlice.\n\n",
        "<!-- unit sec:coefficients:relation document main language en -->\n",
        r"Relation $`({\underbrace{{c}_{1}}_{\text{pending}}}={\frac{1}{3}})`$; see dec:weld<!-- cite dec:weld:equal-address-sets -->.",
        "\n\n> c:1<!-- label def:langevin:coefficient-one --> → c:3<!-- label def:langevin:coefficient-three -->\n",
    );
    let latex = format!(
        "{}{}",
        latex::PREAMBLE,
        r"\FtdocContext{main}{en}
\begin{document}
Coverage.

Slice.

% unit sec:coefficients:relation document main language en
Relation \(({\FtooQCoefficientOne{}}={\frac{1}{3}})\); see \FtdocTag{dec:weld}{u1-c0}% cite dec:weld:equal-address-sets
.

\begingroup\setlength{\unitlength}{1pt}
\begin{picture}(120,20)
\put(0,10){\FtdocTag{c:1}{u1-dlatex-en-o0}% label def:langevin:coefficient-one
}
\put(35,10){\vector(1,0){40}}
\put(90,10){\FtdocTag{c:3}{u1-dlatex-en-o1}% label def:langevin:coefficient-three
}
\end{picture}
\endgroup

\end{document}
"
    );
    assert_eq!(markdown::render(&plan), markdown);
    assert_eq!(latex::render(&plan), latex);
    assert_eq!(
        plan::check_emission(&plan, markdown, DocumentTarget::Markdown),
        Ok(())
    );
    assert_eq!(
        plan::check_emission(&plan, &latex, DocumentTarget::Latex),
        Ok(())
    );
}

#[test]
fn support_required_display_candidates() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::prepare_notation(&catalogue).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sources = BTreeMap::new();
    let list = "documents/paper-build/sources.tsv";
    for file in [
        "documents/paper/main.tex",
        "documents/paper/macros_overlap.tex",
        list,
    ] {
        sources.insert(file.to_owned(), std::fs::read(root.join(file)).unwrap());
    }
    for file in std::fs::read_to_string(root.join(list))
        .unwrap()
        .lines()
        .filter(|file| file.starts_with("documents/paper/parts/"))
    {
        sources.insert(file.to_owned(), std::fs::read(root.join(file)).unwrap());
    }
    let raw = sources.clone();
    super::super::destinations::expand_heading_markers(&root, &mut sources);
    let numbers =
        super::super::destinations::equation_row_numbers(&sources, &BTreeMap::new()).unwrap();
    let lookup = super::super::registry::CheckedPaperLookup::check(&root).unwrap();
    notation
        .with_support_scope(|| {
            render_display_candidates(true, &root, &sources, &numbers, &lookup, &notation)?;
            let declaration = crate::UnitSource {
                file: "units/documents.toml".into(),
                bytes: super::super::input::read(&root, "units/documents.toml").unwrap(),
            };
            let statements = super::super::input::sources(
                &root,
                &super::super::input::discover(&root, "units/statements", false).unwrap(),
            )
            .unwrap();
            let corpus = crate::load_unit_sources(declaration, statements).unwrap();
            let (slots, _) = super::super::corpus::load(&root, &corpus).unwrap();
            let raw_numbers =
                super::super::destinations::equation_row_numbers(&raw, &slots).unwrap();
            render_display_candidates(false, &root, &raw, &raw_numbers, &lookup, &notation)
        })
        .unwrap();
}

// Exercise the stored grammar independently of the source importer. Expression trees
// are deliberately omitted so every operand must earn its admission again.
fn display_site(site: &Site) -> String {
    format!(
        "{{path={:?},start-byte={},end-byte={},start-line={},end-line={}}}",
        site.path, site.start_byte, site.end_byte, site.start_line, site.end_line
    )
}

fn node_text(node: &EquationNodeDraft) -> String {
    use ftoo_manifest::corpus::EquationNodeDraft as Node;
    let (fields, site) = match node {
        Node::Math { source, site, .. } | Node::RawMath { source, site } => {
            (format!("kind='math',source={source:?}"), site)
        }
        Node::EmptyAlignmentCell { site } => ("kind='empty'".into(), site),
        Node::Punctuation { mark, site } => (format!("kind='punctuation',mark='{mark}'"), site),
        Node::Spacing { intent, site } => {
            let space = super::super::equation::spacing(*intent);
            (format!("kind='spacing',space={space:?}"), site)
        }
        Node::Sequence { children, site } => {
            let cells = children.iter().map(node_text).collect::<Vec<_>>().join(",");
            (format!("kind='sequence',children=[{cells}]"), site)
        }
        Node::Boxed { child, site } => (format!("kind='boxed',child={}", node_text(child)), site),
        Node::Grid {
            kind,
            rows,
            columns,
            separators,
            rules_after,
            site,
        } => {
            let mut spec = String::new();
            for (index, column) in columns.iter().enumerate() {
                if separators[index] {
                    spec.push('|');
                }
                spec.push(match column {
                    ArrayColumn::Left => 'l',
                    ArrayColumn::Center => 'c',
                    ArrayColumn::Right => 'r',
                });
            }
            if separators.last() == Some(&true) {
                spec.push('|');
            }
            let name = super::super::equation::environment(*kind);
            let rows = rows_text(rows);
            let fields = format!(
                "kind='grid',grid-kind='{name}',rows=[{rows}],columns='{spec}',rules-after={rules_after:?}"
            );
            (fields, site)
        }
        Node::Outer { .. } => panic!("nested outer display"),
    };
    format!("{{{fields},site={}}}", display_site(site))
}

fn annotation_text(run: &AnnotationRun) -> String {
    let (kind, value) = match run {
        AnnotationRun::Prose(text) => ("prose", text.as_str()),
        AnnotationRun::Command(text) => ("command", text.as_str()),
        AnnotationRun::LineBreak => ("line-break", ""),
        AnnotationRun::Math { source, .. } | AnnotationRun::RawMath(source) => {
            ("math", source.as_str())
        }
    };
    format!("{{kind='{kind}',source={value:?}}}")
}

fn row_text(row: &EquationRowDraft) -> String {
    use std::fmt::Write as _;
    let cells = row
        .cells
        .iter()
        .map(node_text)
        .collect::<Vec<_>>()
        .join(",");
    let site = display_site(&row.site);
    let gap = match row.gap {
        RowGap::None => "none",
        RowGap::FourPt => "4pt",
    };
    let skip = match row.suppression {
        ftoo_manifest::corpus::Suppression::None => "none",
        ftoo_manifest::corpus::Suppression::Notag => "notag",
        ftoo_manifest::corpus::Suppression::Nonumber => "nonumber",
    };
    let mut fields = format!("cells=[{cells}],site={site},gap='{gap}',suppression='{skip}'");
    if let Some(label) = &row.label {
        let path = display_site(&label.site);
        let key = &label.key;
        let owner = label.owner_row;
        let label = format!("key='{key}',owner-row={owner},site={path}");
        write!(fields, ",label={{{label}}}").unwrap();
    }
    if let Some(tag) = &row.tag {
        let children = tag
            .annotation
            .iter()
            .map(annotation_text)
            .collect::<Vec<_>>();
        let runs = children.join(",");
        let key = &tag.key;
        let star = tag.star;
        let path = display_site(&tag.site);
        let tag = format!("star={star},key='{key}',annotation=[{runs}],site={path}");
        write!(fields, ",tag={{{tag}}}").unwrap();
    }
    format!("{{{fields}}}")
}

fn rows_text(rows: &[EquationRowDraft]) -> String {
    rows.iter().map(row_text).collect::<Vec<_>>().join(",")
}

fn display_unit(draft: &EquationDraft, grant: bool) -> String {
    use std::fmt::Write as _;
    let mut events = Vec::new();
    for event in &draft.numbering {
        let kind = match event.kind {
            ftoo_manifest::corpus::NumberingKind::Automatic => "automatic",
            ftoo_manifest::corpus::NumberingKind::Starred => "starred",
            ftoo_manifest::corpus::NumberingKind::Notag => "notag",
            ftoo_manifest::corpus::NumberingKind::Nonumber => "nonumber",
        };
        let site = display_site(&event.site);
        let row = event.row;
        events.push(format!("{{row={row},kind='{kind}',site={site}}}"));
    }
    let mut checks = Vec::new();
    for check in &draft.checking {
        let (scope, row) = match &check.scope {
            CheckingScope::Container => ("container", 0),
            CheckingScope::Row(index) => ("row", *index),
        };
        let site = display_site(&check.site);
        let class = &check.class;
        checks.push(format!(
            "{{class='{class}',scope='{scope}',row={row},site={site}}}"
        ));
    }
    let kind = match draft.kind {
        ftoo_manifest::corpus::EquationKind::Align => "align",
        ftoo_manifest::corpus::EquationKind::Equation => "equation",
    };
    let layout = &draft.layout;
    let block = format!(
        "{{kind='equation',equation-kind='{kind}',star={},rows=[{}],numbering=[{}],checking=[{}],site={},layout={{prefix={:?},blank-before={},blank-after={}}}}}",
        draft.starred,
        rows_text(&draft.rows),
        events.join(","),
        checks.join(","),
        display_site(&draft.site),
        layout.prefix,
        layout.blank_before,
        layout.blank_after
    );
    let (id, blocks) = if grant {
        let body = format!(
            r#"{{kind="result-title-only",result-kind="remark",title="Fixture",children=[{{kind="granting",explanation=[],constants=["c:nu"],children=[{block}]}}]}}"#
        );
        (String::from("result:fixture:scope"), body)
    } else {
        (format!("sec:corpus:{}", "a".repeat(64)), block)
    };
    let mut unit = String::from("schema=1\n[unit]\n");
    writeln!(unit, "id='{id}'").unwrap();
    unit.push_str("document='paper-pilot'\ncomposition='corpus-slot'\nlanguage='en'\n");
    writeln!(unit, "blocks=[{blocks}]").unwrap();
    unit
}

fn reader_contains(node: &super::super::html::Node, expected: &str) -> bool {
    use super::super::html::Node;
    match node {
        Node::Text(text) => text.contains(expected),
        Node::Element { name, children, .. } => {
            name != "annotation"
                && children
                    .iter()
                    .any(|child| reader_contains(child, expected))
        }
    }
}

fn render_display_candidates(
    retain: bool,
    root: &std::path::Path,
    sources: &BTreeMap<String, Vec<u8>>,
    numbers: &super::super::destinations::EquationRowNumbers,
    lookup: &super::super::registry::CheckedPaperLookup,
    notation: &crate::RenderableNotation<'_, '_, '_>,
) -> Result<(), crate::NotationAdapterFault> {
    use super::super::{equation, html, html_recovery};
    use sha2::Digest as _;
    let mut result_count = 0;
    let mut tagged_count = 0;
    let mut dash_sites = Vec::new();
    let mut leading = 0;
    let mut specials = 0;
    let root_book = std::cell::OnceCell::new();
    let mut kinds = std::collections::BTreeSet::new();
    let mut count = 0;
    let mut tagged = 0;
    let mut available = 0;
    let mut pages = vec![(String::new(), String::new(), 0_usize)];
    let mut html = String::from(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>Display observations</title><body>\n",
    );
    html.push_str("<style>");
    html.push_str(super::super::html::EQUATION_LAYOUT_CSS);
    html.push_str(super::super::html::DISPLAY_CANDIDATE_CSS);
    html.push_str("</style>\n");
    for file in [
        "front",
        "partA",
        "partB",
        "partC",
        "partD",
        "partE",
        "partF",
        "partG",
        "gateways",
        "coda",
        "appendices",
    ] {
        let path = format!("documents/paper/parts/{file}.tex");
        let mut fixture;
        let frozen_numbers;
        let (sources, numbers) = if file == "partA" {
            let frozen = root.join("units/fixtures/inline-087-partA-source.tex");
            fixture = sources.clone();
            fixture.insert(path.clone(), std::fs::read(frozen).unwrap());
            if retain {
                super::super::destinations::expand_heading_markers(root, &mut fixture);
            }
            let mut slots = BTreeMap::new();
            if !retain {
                let declaration = crate::UnitSource {
                    file: "units/documents.toml".into(),
                    bytes: super::super::input::read(root, "units/documents.toml").unwrap(),
                };
                let statements = super::super::input::sources(
                    root,
                    &super::super::input::discover(root, "units/statements", false).unwrap(),
                )
                .unwrap();
                let corpus = crate::load_unit_sources(declaration, statements).unwrap();
                (slots, _) = super::super::corpus::load(root, &corpus).unwrap();
            }
            frozen_numbers =
                super::super::destinations::equation_row_numbers(&fixture, &slots).unwrap();
            (&fixture, &frozen_numbers)
        } else {
            (sources, numbers)
        };
        let text = std::str::from_utf8(&sources[&path]).unwrap();
        let source = ftoo_manifest::corpus::import_source(
            &path,
            text.as_bytes(),
            crate::hex(&sha2::Sha256::digest(text.as_bytes())),
            &[],
        )
        .unwrap();
        let inventory =
            ftoo_manifest::corpus::decode_authored_equation_numbering(&path, text, 0, text.len())
                .unwrap();
        for entry in inventory {
            let at = entry.site.start_byte;
            let line = entry.site.start_line;
            let mut parent =
                display_parent(&source.blocks, at, equation::DisplayParent::TopLevel, text);
            // The paragraph hook can own the opening bytes in the import.
            if parent == equation::DisplayParent::TopLevel
                && text[..at]
                    .trim_end()
                    .ends_with(r"\PaperDisplayParagraph{equation}{lastline}")
                && text[..at].rsplit_once(r"\begin{").is_some_and(|(_, tail)| {
                    tail.starts_with("remark}") && !tail.contains(r"\end{remark}")
                })
            {
                parent = equation::DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Remark);
            }

            if let equation::DisplayParent::Result(kind) = parent {
                result_count += 1;
                kinds.insert(kind.name());
            }
            tagged_count += usize::from(entry.rows.iter().any(|row| row.tag.is_some()));

            count += 1;
            let unit = format!("display:{file}:{line}");
            let checked = ftoo_manifest::corpus::EquationContainer::from_display_source(
                &path,
                text,
                at,
                &mut |leaf| equation::parse_display_leaf(leaf, parent, notation, lookup),
            )
            .unwrap_or_else(|error| panic!("{unit}: {error:?}"));
            let original = checked.display_draft();
            // The retained observation uses expanded heading markers. Use the authored
            // bytes for unit storage so every leaf owns its exact original offset.
            let checked = if retain {
                checked
            } else {
                let granting = parent == equation::DisplayParent::Granting;
                let stored = display_unit(&original, granting);
                let load = |value: &str| {
                    let input = self::source("units/corpus/display.toml", value);
                    super::super::corpus::load_slot(root, &input, |_, _, _| false, &root_book)
                };
                let slot = load(&stored).unwrap_or_else(|error| panic!("{unit}: {error:?}"));
                let [(_, stored_display)] = slot.equations() else {
                    panic!("{unit}: one checked display expected");
                };
                assert_eq!(stored_display.display_draft(), original, "{unit}");
                let damaged = stored.replacen("equation-kind=", "equation-kind=0,invalid=", 1);
                assert!(load(&damaged).is_err(), "{unit}");
                if stored.contains("mark='='") {
                    assert!(load(&stored.replacen("mark='='", "mark='?'", 1)).is_err());
                }
                if stored.contains("0.85") && stored.contains("parbox") {
                    assert!(load(&stored.replace("0.85", "0.91")).is_err());
                }
                if granting {
                    assert!(load(&display_unit(&original, false)).is_err());
                }
                stored_display.clone()
            };
            let result = equation::plan_equation(
                parent,
                &checked,
                notation,
                Some(lookup),
                &BTreeMap::new(),
                sources,
                Some(numbers),
                &super::super::input::site(&path),
            );
            let planned = result.unwrap_or_else(|reason| panic!("{unit}: {reason}"));

            assert!(
                equation::markdown_admitted(&planned, parent),
                "{unit} raw={} {parent:?} {}",
                !retain,
                equation::render_markdown_with_unit(&planned, Some(&unit)).0
            );
            assert!(equation::html_admitted(&planned, parent), "{unit}");
            let other = if parent == equation::DisplayParent::TopLevel {
                equation::DisplayParent::Series
            } else {
                equation::DisplayParent::TopLevel
            };
            assert!(!equation::markdown_admitted(&planned, other), "{unit}");
            let mut shifted = planned.clone();
            shifted.site.start_line += 1;
            assert!(equation::observed_display(&shifted, parent));
            assert!(!equation::html_admitted(&planned, other));
            let mut damaged = planned.clone();
            if let Some(row) = damaged.rows.iter_mut().find(|row| row.number.is_some()) {
                row.number = Some("999.999".into());
                assert!(!equation::markdown_admitted(&damaged, parent));
                assert!(!equation::html_admitted(&damaged, parent));
            }
            let mut leaves = Vec::new();
            for run in planned.inline_runs() {
                let plan::Inline::Math { markdown, .. } = run else {
                    unreachable!()
                };
                let raw = notation.mathml_inline(markdown)?.unwrap();
                let fragment = html_recovery::library_fragment(&raw).unwrap();
                let node = html_recovery::equation_math_fragment(&fragment, markdown).unwrap();
                leaves.push(html::MathRun {
                    block: count,
                    run: leaves.len(),
                    source: markdown.clone(),
                    node,
                });
            }
            let mut prepared = leaves.iter();
            let tree = equation::render_html(&planned, &mut prepared).unwrap();
            assert!(prepared.next().is_none());
            let mut page = String::new();
            html::serialize(&tree, &mut page);
            let clean = equation::render_markdown(&planned);
            let body = &text[at..original.site.end_byte];
            leading += usize::from(body.split('&').skip(1).any(|cell| {
                let start = cell.trim_start();
                start.starts_with('=')
                    || start.starts_with(":=")
                    || start.starts_with(r"\Rightarrow")
            }));
            specials += usize::from(
                [r"\parbox", r"\textbf", r"\ftag"]
                    .iter()
                    .any(|command| body.contains(command)),
            );
            if let Some((before, _)) = body.split_once("---") {
                if !retain {
                    let position = at + before.len();
                    dash_sites.push((file, text[..position].lines().count()));
                }
                let (printed, spelling) = match file {
                    "partA" => ("---", "&#45;&#45;&#45;"),
                    "partG" | "gateways" => ("—", "---"),
                    _ => panic!("{unit}: unreviewed display dash"),
                };
                assert!(reader_contains(&tree, printed), "{unit}");
                assert!(clean.contains(spelling), "{unit}");
            }
            let math = clean.split("$$").nth(1).unwrap();
            assert!(
                !math.contains(r"\operatorname"),
                "{unit}: unsupported display operator"
            );
            assert!(
                !math.replace(r"\\#", "").contains(r"\#"),
                "{unit}: bare display escape"
            );
            assert!(equation::recover_markdown(&clean, &planned).is_some());
            assert!(
                notation
                    .check_markdown_display_source(&math.replace(r"\\#", r"\#"))
                    .unwrap(),
                "{unit}: adapter refused {math}"
            );
            assert!(html_recovery::recover_candidate_display(
                &page, &planned, &leaves
            ));
            assert!(!html_recovery::recover_candidate_display(
                &page.replacen("equation-row", "row", 1),
                &planned,
                &leaves
            ));
            let annotated = equation::render_markdown_with_unit(&planned, Some(&unit)).0;
            assert_eq!(
                super::super::markdown::erase_annotations(&annotated).unwrap(),
                clean
            );
            assert!(equation::recover_annotated_markdown(&annotated, &planned, &unit).is_some());
            assert!(equation::recover_markdown(&clean.replace("$$", "$"), &planned).is_none());
            assert!(
                equation::recover_annotated_markdown(
                    &annotated.replace("equation-row", "row"),
                    &planned,
                    &unit
                )
                .is_none()
            );
            for mutation in 0..4 {
                let mut trial = planned.clone();
                let draft = &mut trial;
                match mutation {
                    0 => {
                        let Some(row) = draft.rows.iter_mut().find(|row| row.number.is_some())
                        else {
                            continue;
                        };
                        row.number = Some("999.999".into());
                    }
                    1 => {
                        let Some(label) = draft.rows.iter_mut().find(|row| row.label.is_some())
                        else {
                            continue;
                        };
                        label.label.as_mut().unwrap().key.push_str(":wrong");
                        label.fragment = Some("equation-wrong".into());
                    }
                    2 => {
                        let Some(tag) = draft.rows.iter_mut().find_map(|row| row.tag.as_mut())
                        else {
                            continue;
                        };
                        tag.annotation
                            .push(equation::EquationAnnotationPlan::Prose(" altered".into()));
                    }
                    _ => {
                        if draft.rows.len() < 2 {
                            continue;
                        }
                        let gap = &mut draft.rows[0].gap;
                        *gap = if *gap == ftoo_manifest::corpus::RowGap::None {
                            ftoo_manifest::corpus::RowGap::FourPt
                        } else {
                            ftoo_manifest::corpus::RowGap::None
                        };
                    }
                }
                let mutated = equation::render_markdown_with_unit(draft, Some(&unit)).0;
                assert_ne!(mutated, annotated, "{unit} mutation {mutation}");
                assert!(equation::recover_annotated_markdown(&mutated, &planned, &unit).is_none());
                assert!(
                    !html_recovery::recover_candidate_display(&page, draft, &leaves),
                    "{unit} mutation {mutation}"
                );
            }
            if parent == equation::DisplayParent::Granting {
                full_grant(&planned);
                let mut changed = planned.clone();
                changed.rows.swap(0, 1);
                assert!(!equation::observed_display(&changed, parent));
                assert!(!html_recovery::recover_candidate_display(
                    &page, &changed, &leaves
                ));
            }
            if parent == equation::DisplayParent::Appendix {
                let changed = clean.replace("defined where", "always");
                assert_ne!(changed, clean);
                assert!(equation::recover_markdown(&changed, &planned).is_none());
            }
            // Preserve cell ownership as well as the surrounding row.
            let changed_page = page.replacen("equation-cell", "missing-cell", 1);
            assert!(!html_recovery::recover_candidate_display(
                &changed_page,
                &planned,
                &leaves
            ));
            assert!(equation::recover_latex(&equation::render_latex(&planned), &planned).is_some());
            available += 1;
            tagged += usize::from(planned.rows.iter().any(|row| row.tag.is_some()));

            let weight = 1 + clean.matches("$`").count();
            if pages.last().unwrap().2 + weight > 28 {
                pages.push((String::new(), String::new(), 0));
            }
            let (plain, marked, used) = pages.last_mut().unwrap();
            *used += weight;
            for (output, block) in [(&mut html, page), (plain, clean), (marked, annotated)] {
                output.push_str(&block);
                output.push_str("\n\n");
            }
        }
    }
    assert_eq!((available, tagged), (count, tagged_count));
    assert_eq!((count, tagged_count), (141, 17));
    assert_eq!((leading, specials), (21, 11));
    assert_eq!((result_count, kinds.len()), (114, 8));
    html.pop();
    html.push_str("</body></html>\n");
    if !retain {
        assert_eq!(
            dash_sites,
            [("partA", 665), ("partG", 103), ("gateways", 16)]
        );
        return Ok(());
    }
    let directory = root.join("registry/markdown-inline-styles/candidates/088a/paper-pilot");
    let mut files = vec![("en.html".to_owned(), html)];
    assert_eq!(
        pages.iter().map(|page| page.2).collect::<Vec<_>>(),
        [28, 28, 28, 28, 28, 19]
    );
    for (index, (mut plain, mut marked, used)) in pages.into_iter().enumerate() {
        let page = index + 1;
        for body in [&mut plain, &mut marked] {
            body.pop();
            assert_eq!(
                body.matches("$$").count() / 2 + body.matches("$`").count(),
                used
            );
        }
        assert!(used <= 28);
        assert_eq!(
            super::super::markdown::erase_annotations(&marked).unwrap(),
            plain
        );
        files.push((format!("en-{page:02}.md"), plain));
        files.push((format!("en-{page:02}.annotated.md"), marked));
    }
    for (name, bytes) in files {
        let file = directory.join(name);
        if std::env::var_os("FTOO_WRITE_088A_CANDIDATES").is_some() {
            std::fs::create_dir_all(&directory).unwrap();
            std::fs::write(&file, &bytes).unwrap();
        }
        assert_eq!(std::fs::read_to_string(file).unwrap(), bytes);
    }
    Ok(())
}

fn display_parent(
    blocks: &[ftoo_manifest::corpus::BlockDraft],
    at: usize,
    parent: super::super::equation::DisplayParent,
    text: &str,
) -> super::super::equation::DisplayParent {
    use super::super::equation::DisplayParent;
    use ftoo_manifest::corpus::BlockFields;
    let Some(block) = blocks
        .iter()
        .find(|block| (block.site.start_byte..block.site.end_byte).contains(&at))
    else {
        return parent;
    };
    let nested = match &block.fields {
        BlockFields::Result { result_kind, .. } => DisplayParent::Result(*result_kind),
        BlockFields::Granting { .. } => DisplayParent::Granting,
        BlockFields::AppBlock { .. } => DisplayParent::Appendix,
        BlockFields::ListItem { .. } => DisplayParent::Series,
        BlockFields::Unresolved { .. } => {
            let body = &text[block.site.start_byte..block.site.end_byte];
            body.trim_start()
                .strip_prefix(r"\begin{")
                .and_then(|begin| begin.split_once('}'))
                .and_then(|(name, _)| ftoo_manifest::corpus::ResultKind::from_name(name))
                .map_or(parent, DisplayParent::Result)
        }
        _ => parent,
    };
    display_parent(&block.children, at, nested, text)
}

fn full_grant(display: &super::super::equation::EquationPlan) {
    use super::super::equation::ResultChildPlan;
    use super::super::plan::{ContainerKind, GrantSpan, Inline, ResultPlan};
    let norm = r"{\lVert {\mathbf{m}}_{{i}\,{j}}\rVert{}}_{{{G}_{\star{}}}^{−1}}";
    let prose = || Inline::Text(" ".into());
    let math = |body: &str| Inline::Math {
        definition_site: super::super::input::site("fixture"),
        key: "fixture".into(),
        markdown: body.into(),
        latex: body.into(),
        pending: vec![],
        site: super::super::input::site("fixture"),
    };
    let tail = vec![
        prose(),
        math(norm),
        prose(),
        math(&format!("{norm}>0")),
        prose(),
        math(norm),
        prose(),
    ];
    let mut result = ResultPlan {
                    grants: vec![GrantSpan { range: 1..2, constants: "c:nu".into(), explanation: "the baseline converter is the ledger’s one open debt: the registry posts its dimension, and what stays open is its calibration".into(), opening: r"\begin{granting}{c:nu}".into() }],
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
                        ResultChildPlan::Equation(display.clone()),
                        ResultChildPlan::Paragraph(tail),
                    ],
                    fragment: "result-synthetic".into(),
                };
    assert!(result.admitted_grants());
    result.children.pop();
    assert!(!result.admitted_grants());
}

#[test]
fn support_required_native_display_survives_slot_replacement()
-> Result<(), Box<dyn std::error::Error>> {
    super::corpus::prefix_planning(true)
}
