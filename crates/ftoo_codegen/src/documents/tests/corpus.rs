use super::*;
use sha2::Digest as _;

fn copy_tree(source: &Path, target: &Path) -> std::io::Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let destination = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &destination)?;
        } else {
            fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

fn prefix_fixture() -> Result<NativeFixture, Box<dyn std::error::Error>> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture = native_fixture();
    let root = &fixture.directory.0;
    for directory in [
        "crates",
        "docs",
        "documents",
        "generated",
        "licenses",
        "registry",
        "tools",
        "units",
    ] {
        copy_tree(&source.join(directory), &root.join(directory))?;
    }
    for file in ["Cargo.lock", "Cargo.toml", "README.md"] {
        fs::copy(source.join(file), root.join(file))?;
    }
    let path = root.join("documents/paper/explainer/explainer.tex");
    fs::copy(
        source.join("units/fixtures/explainer-prefix-source.tex"),
        &path,
    )?;
    let original = fs::read_to_string(&path)?;
    let lines: Vec<_> = original.split_inclusive('\n').collect();
    assert!(lines[43].starts_with(r"\section{The Whole Idea, in Plain Words}"));
    assert_eq!(lines[97], "\n");
    fs::write(
        &path,
        format!(
            "{}% generated: sec:explainer:plain\n{}",
            lines[..43].concat(),
            lines[98..].concat()
        ),
    )?;
    let path = root.join("units/scopes/explainer.toml");
    fs::copy(
        source.join("units/fixtures/explainer-prefix-scope.toml"),
        &path,
    )?;
    let original = fs::read_to_string(&path)?;
    let old = "unit = \"sec:reading:plain-intro\"\nrole = \"paragraph\"";
    assert_eq!(original.matches(old).count(), 1);
    fs::write(
        &path,
        original.replace(
            old,
            "unit = \"sec:explainer:plain\"\nrole = \"corpus-slot\"",
        ),
    )?;
    for entry in fs::read_dir(root.join("units/corpus"))? {
        let entry = entry?;
        if fs::read_to_string(entry.path())?.contains("document = \"explainer-pilot\"") {
            fs::remove_file(entry.path())?;
        }
    }
    fs::copy(
        source.join("units/fixtures/explainer-plain.toml"),
        root.join("units/corpus/explainer-plain.toml"),
    )?;
    fs::copy(
        source.join("units/corpus/paper-readability.toml"),
        root.join("units/corpus/paper-readability.toml"),
    )?;
    Ok(fixture)
}

#[test]
fn support_required_078_slot_forms_reach_all_writers_and_recovery()
-> Result<(), Box<dyn std::error::Error>> {
    use std::fmt::Write as _;
    const CHILD: &str = "FTOO_SEMANTIC_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let result = std::process::Command::new(std::env::current_exe()?)
            .args([
                "support_required_078_slot_forms_reach_all_writers_and_recovery",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()?;
        assert!(
            result.status.success()
                && String::from_utf8_lossy(&result.stdout).contains("1 passed;"),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        return Ok(());
    }
    let fixture = prefix_fixture()?;
    let root = &fixture.directory.0;
    let support = NativeSupport::from_environment(root).map_err(|error| format!("{error:?}"))?;
    let path = root.join("units/corpus/explainer-plain.toml");
    let mut source = fs::read_to_string(&path)?;
    source.push_str(r#"
[[unit.blocks]]
kind = "paragraph"
runs = [
 { kind = "text", decoded = "Read " },
 { kind = "gloss", term = [{kind = "text", decoded = "term"}], explanation = [{kind = "text", decoded = "meaning"}] },
 { kind = "space", space = "quad" },
 { kind = "grade-word", word = "nec" },
 { kind = "space", space = "qquad" },
 { kind = "register-name", word = "[econ]" },
 { kind = "text", decoded = " and " },
 { kind = "virtue", word = "wonder", companion = true },
 { kind = "text", decoded = "." }
]
"#);
    let mut tags = Vec::new();
    let mut expected = Vec::new();
    for (command, star, key) in [
        ("psee", false, "app:self-limit"),
        ("papertitlecref", true, "app:self-limit"),
        // Companion locator evidence is heading-only. Result keys below belong to tag runs.
        ("papercref", false, "sec:generators"),
        ("papercref", true, "app:self-limit"),
        ("papertitlecref", false, "sec:generators"),
        ("papertitlecref", true, "sec:generators"),
        ("ptg", true, "pr:agg"),
        ("ptg", false, "pr:agg"),
        ("ptg", false, "pr:agg"),
    ] {
        let kind = if command == "ptg" {
            let index = source.matches("[[unit.blocks]]").count();
            let located = tags.len() == 1;
            tags.push(format!(r#"{{"unit":"sec:explainer:plain::paragraph:{index}","key":"{key}","star":{star},"located":{located}}}"#));
            "paper-tag"
        } else {
            "companion-reference"
        };
        writeln!(
            source,
            r#"
[[unit.blocks]]
kind = "paragraph"
runs = [{{ kind = "text", decoded = "Read " }}, {{ kind = "{kind}", command = '\{command}', star = {star}, key = "{key}" }}, {{ kind = "text", decoded = "." }}]"#
        )?;
        expected.push(format!(
            "\\{command}{}{{{key}}}",
            if star { "*" } else { "" }
        ));
    }
    fs::write(&path, source)?;
    let prints = root.join("tools/paper/fixtures/companion-print.json");
    fs::write(
        prints,
        format!(
            r#"{{"capture":[],"tags":[{}],"virtues":[]}}"#,
            tags.join(",")
        ),
    )?;
    let paper = root.join("units/corpus/paragraph-c4261be9cf21e3180e134bed.toml");
    let paragraph = fs::read_to_string(&paper)?.replacen(
        r#"kind = "invisible-handle", key = "nrm:wise""#,
        r#"kind = "visible-handle", key = "nrm:wise" }, { kind = "text", decoded = ". ""#,
        1,
    );
    let mut paragraph = paragraph.trim_end().strip_suffix(']').unwrap().to_string();
    paragraph.push_str(r#", {kind = "text", decoded = " Read "}, {kind = "bibliography-citation", command = '\parencite', keys = ["a:lemons","a:signaling"]}, {kind = "text", decoded = " alongside "}, {kind = "bibliography-citation", command = '\textcite', keys = ["a:screening"]}, {kind = "text", decoded = "."}]
"#);
    fs::write(&paper, paragraph)?;
    let admitted = fs::read_to_string(&path)?;
    for refused in [
        r#"{kind = "quoted", children = [{kind = "math", source = "g=0"}]}"#,
        r#"{kind = "gloss", term = [{kind = "text", decoded = "term"}], explanation = [{kind = "math", source = "g=0"}]}"#,
        r#"{kind = "gloss", term = [{kind = "text", decoded = "term"}], explanation = [{kind = "text", decoded = "an "}, {kind = "style", style = "emphasis", children = [{kind = "text", decoded = "x"}]}, {kind = "text", decoded = " y"}]}"#,
    ] {
        let changed =
            format!("{admitted}\n[[unit.blocks]]\nkind = \"paragraph\"\nruns = [{refused}]\n");
        fs::write(&path, changed)?;
        assert!(generate_documents(root, &support).is_err(), "{refused}");
    }
    fs::write(&path, admitted)?;
    let prepared = generate_documents(root, &support)?;
    for suffix in [
        "en.labels.md",
        "en.md",
        "en.html",
        "sec-corpus-c4261be9cf21e3180e134bed7a5cd7cec046d707fad49d7156f6575391ea5efa.tex",
    ] {
        let path = format!("generated/documents/paper-pilot/{suffix}");
        let bytes = prepared
            .artifacts()
            .iter()
            .find(|item| item.path() == path)
            .unwrap()
            .bytes();
        let text = std::str::from_utf8(bytes)?;
        if Path::new(suffix)
            .extension()
            .is_some_and(|ext| ext == "tex")
        {
            for command in [
                r"\handle*{nrm:good}\handle{nrm:wise}",
                r"\parencite{a:lemons,a:signaling}",
                r"\textcite{a:screening}",
            ] {
                assert!(text.contains(command), "{command}");
            }
        } else {
            for word in ["Akerlof", "Spence", "Stiglitz"] {
                assert!(text.contains(word), "{suffix}: {word}");
            }
        }
    }
    let bytes = |suffix: &str| {
        prepared
            .artifacts()
            .iter()
            .find(|artifact| {
                artifact.path() == format!("generated/documents/explainer-pilot/{suffix}")
            })
            .unwrap()
            .bytes()
    };
    let tex = std::str::from_utf8(bytes("sec-explainer-plain.tex"))?;
    for command in expected.iter().map(String::as_str).chain([
        r"\gloss{term}{meaning}",
        r"\gradeword{nec}",
        r"\registername{[econ]}",
        r"\papervirtue{wonder}",
        r"\quad",
        r"\qquad",
    ]) {
        assert!(tex.contains(command), "{command}");
    }
    for suffix in ["en.labels.md", "en.md", "en.html"] {
        let text = std::str::from_utf8(bytes(suffix))?;
        for term in [
            "meaning",
            "econ",
            "wonder",
            "generators",
            "method’s self-limit",
        ] {
            assert!(text.contains(term), "{suffix}: {term}");
        }
    }
    Ok(())
}

#[test]
fn support_required_corpus_slot_renders_and_recovers_the_real_prefix()
-> Result<(), Box<dyn std::error::Error>> {
    const CHILD: &str = "FTOO_CORPUS_SLOT_CHILD";
    if std::env::var_os(CHILD).is_none() {
        // A child holds the exclusive fixture lock, so its holder shares no
        // process cache with the sibling tests that wait on that lock.
        let output = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "documents::tests::corpus::support_required_corpus_slot_renders_and_recovers_the_real_prefix",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("test result: ok. 1 passed;"),
            "child status: {:?}\n{}{}",
            output.status,
            stdout,
            String::from_utf8_lossy(&output.stderr)
        );
        return Ok(());
    }
    let fixture = prefix_fixture()?;
    let root = &fixture.directory.0;
    let support = NativeSupport::from_environment(root).map_err(|error| format!("{error:?}"))?;
    let prepared = generate_documents(root, &support)?;
    if root.join("units/corpus/paper-pragg.toml").exists() {
        let tag_id = "sec:corpus:a8219d682b98d1675980ef717c8b7a1be2bb95470417e78568ca882123262a12";
        let tag_fragment = prepared
            .artifacts()
            .iter()
            .find(|artifact| {
                artifact.path()
                    == format!(
                        "generated/documents/paper-pilot/{}.tex",
                        tag_id.replace(':', "-")
                    )
            })
            .unwrap();
        let tag_tex = std::str::from_utf8(tag_fragment.bytes())?;
        assert_eq!(tag_tex.matches(r"\ftag{pr:agg}").count(), 2);
        assert_eq!(tag_tex.matches(r"\ftag{pr:detach}").count(), 1);
        for medium in ["markdown", "html"] {
            let recovered = prepared
                .corpus_slot_recovery_export(
                    medium,
                    "documents/paper/parts/partD.tex",
                    422,
                    422,
                    tag_id,
                )
                .unwrap();
            assert_eq!(
                recovered["text"]
                    .as_str()
                    .unwrap()
                    .matches("pr:agg")
                    .count(),
                2
            );
            assert_eq!(
                recovered["text"]
                    .as_str()
                    .unwrap()
                    .matches("pr:detach")
                    .count(),
                1
            );
        }
    }
    let paper_id = "sec:corpus:ccadaf2cc3dc17d84c32c7584c51d8ff6647fec15731f8859dbfcf384492f40a";
    let paper_fragment = prepared
        .artifacts()
        .iter()
        .find(|artifact| {
            artifact.path()
                == format!(
                    "generated/documents/paper-pilot/{}.tex",
                    paper_id.replace(':', "-")
                )
        })
        .unwrap();
    assert!(std::str::from_utf8(paper_fragment.bytes())?.starts_with("Recovery of a quantity"));
    for medium in ["markdown", "html"] {
        let recovered = prepared
            .corpus_slot_recovery_export(
                medium,
                "documents/paper/parts/partA.tex",
                37,
                38,
                paper_id,
            )
            .unwrap();
        assert!(
            recovered["text"]
                .as_str()
                .unwrap()
                .starts_with("Recovery of a quantity")
        );
    }
    let path = "generated/documents/explainer-pilot/sec-explainer-plain.tex";
    let artifact = prepared
        .artifacts()
        .iter()
        .find(|artifact| artifact.path() == path)
        .unwrap();
    let fragment = std::str::from_utf8(artifact.bytes())?;
    assert!(fragment.ends_with("\n\\par\n"));
    assert!(fragment.starts_with("\\section{The Whole Idea, in Plain Words}\n\\label{sec:explainer:plain}\n\n\\PaperNativeParagraph{sec:reading:plain-intro}"));
    assert_eq!(
        fragment
            .matches(r"\PaperNativeParagraph{sec:reading:plain-intro}")
            .count(),
        1
    );
    assert_eq!(fragment.matches(r"\enspace ").count(), 3);
    let markdown = prepared
        .corpus_slot_recovery_export(
            "markdown",
            "documents/paper/explainer/explainer.tex",
            44,
            98,
            "sec:explainer:plain",
        )
        .unwrap();
    let html = prepared
        .corpus_slot_recovery_export(
            "html",
            "documents/paper/explainer/explainer.tex",
            44,
            98,
            "sec:explainer:plain",
        )
        .unwrap();
    assert_eq!(markdown["schema"], 1);
    assert_eq!(markdown["coverage"], "excerpt");
    assert_eq!(markdown["selection"], html["selection"]);
    assert_eq!(markdown["text"], html["text"]);
    let text = markdown["text"].as_str().unwrap();
    assert!(text.starts_with("The Whole Idea, in Plain Words This first section says"));
    assert!(text.contains("Ties. Start with two lives."));
    assert!(text.contains("Work. Left alone, ties loosen."));
    assert!(text.contains("Help and cost. Any act can be sorted"));
    assert!(!text.contains("  "));
    for export in [&markdown, &html] {
        let path = export["rendering"]["path"].as_str().unwrap();
        let bytes = fs::read(root.join(path))?;
        let digest = crate::hex(&sha2::Sha256::digest(&bytes));
        assert_eq!(export["rendering"]["sha256"], digest);
    }
    assert!(
        prepared
            .corpus_slot_recovery_export(
                "html",
                "documents/paper/explainer/explainer.tex",
                0,
                98,
                "sec:explainer:plain"
            )
            .is_none()
    );
    let mut changed = artifact.bytes().to_vec();
    let position = changed
        .windows(5)
        .position(|bytes| bytes == b"Ties.")
        .unwrap();
    changed[position] = b'L';
    fs::write(root.join(path), changed)?;
    let error = artifacts::verify(root, &prepared).unwrap_err();
    assert!(format!("{error:?}").contains(path));
    let econ_slot = root.join("units/corpus/econ-pow.toml");
    let original = fs::read_to_string(&econ_slot)?;
    assert_eq!(original.matches("role = \"econ\"").count(), 1);
    fs::write(
        &econ_slot,
        format!(
            "{}\n[[unit.blocks]]\nkind = \"paragraph\"\nruns = [{{ kind = \"text\", decoded = \"Next.\" }}]\n",
            original.replace("role = \"econ\"", "role = \"paragraph\"")
        ),
    )?;
    let error = generate_documents(root, &support).unwrap_err();
    assert!(format!("{error:?}").contains("paragraph owner without economics metadata"));
    fs::write(&econ_slot, original)?;
    let math_slot = root.join("units/corpus/explainer-plain.toml");
    let original = fs::read_to_string(&math_slot)?;
    let heading = "title = [{ kind = \"text\", decoded = \"The Whole Idea, in Plain Words\" }]";
    assert_eq!(original.matches(heading).count(), 1);
    fs::write(
        &math_slot,
        original.replace(heading, "title = [{ kind = \"math\", source = \"c_1\" }]"),
    )?;
    let error = generate_documents(root, &support).unwrap_err();
    assert!(format!("{error:?}").contains("M055"), "{error:?}");
    Ok(())
}

#[test]
fn support_required_nested_existing_paragraph_recovers_all_renderings()
-> Result<(), Box<dyn std::error::Error>> {
    const CHILD: &str = "FTOO_NESTED_PARAGRAPH_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe()?)
            .args([
                "--exact",
                "documents::tests::corpus::support_required_nested_existing_paragraph_recovers_all_renderings",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("test result: ok. 1 passed;"),
            "child status: {:?}\n{}{}",
            output.status,
            stdout,
            String::from_utf8_lossy(&output.stderr)
        );
        return Ok(());
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture = native_fixture();
    let root = &fixture.directory.0;
    for directory in [
        "crates",
        "docs",
        "documents",
        "generated",
        "licenses",
        "registry",
        "tools",
        "units",
    ] {
        copy_tree(&source.join(directory), &root.join(directory))?;
    }
    for file in ["Cargo.lock", "Cargo.toml", "README.md"] {
        fs::copy(source.join(file), root.join(file))?;
    }
    let path = root.join("documents/paper/explainer/explainer.tex");
    let original = fs::read_to_string(&path)?;
    let marker = "% generated: sec:explainer:two-feet\n";
    assert_eq!(original.matches(marker).count(), 1);
    let first = original.find(marker).unwrap();
    let first_line = original[..first]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1;
    let last_line = first_line;
    let support = NativeSupport::from_environment(root).map_err(|error| format!("{error:?}"))?;
    let prepared = generate_documents(root, &support)?;
    let artifact = |path: &str| {
        prepared
            .artifacts()
            .iter()
            .find(|artifact| artifact.path() == path)
            .unwrap()
    };
    let fragment = std::str::from_utf8(
        artifact("generated/documents/explainer-pilot/sec-explainer-two-feet.tex").bytes(),
    )?;
    assert_eq!(
        fragment
            .matches(r"\PaperNativeParagraph{sec:explainer:eight-words}")
            .count(),
        1
    );
    let labelled =
        std::str::from_utf8(artifact("generated/documents/explainer-pilot/en.labels.md").bytes())?;
    assert_eq!(
        labelled
            .matches("<!-- unit sec:explainer:eight-words document explainer-pilot language en -->")
            .count(),
        1
    );
    let words = [
        "wonder", "beauty", "goodness", "kindness", "love", "wisdom", "truth", "health",
    ];
    let plain = std::str::from_utf8(artifact("generated/documents/explainer-pilot/en.md").bytes())?;
    let html =
        std::str::from_utf8(artifact("generated/documents/explainer-pilot/en.html").bytes())?;
    for word in words {
        assert_eq!(
            labelled
                .matches(&format!("<!-- virtue v:{word} -->"))
                .count(),
            1
        );
        assert_eq!(plain.matches(&format!("virtue-{word}")).count(), 1);
        assert_eq!(html.matches(&format!("virtue-{word}")).count(), 1);
    }
    let markdown_recovery = prepared
        .corpus_slot_recovery_export(
            "markdown",
            "documents/paper/explainer/explainer.tex",
            first_line,
            last_line,
            "sec:explainer:two-feet",
        )
        .unwrap();
    let html_recovery = prepared
        .corpus_slot_recovery_export(
            "html",
            "documents/paper/explainer/explainer.tex",
            first_line,
            last_line,
            "sec:explainer:two-feet",
        )
        .unwrap();
    assert_eq!(markdown_recovery["text"], html_recovery["text"]);
    let recovered = markdown_recovery["text"].as_str().unwrap();
    let tail = recovered
        .split_once("eight welded words line up where they were earned:")
        .unwrap()
        .1;
    let mut tokens = tail.split(|character: char| !character.is_alphabetic());
    for word in words {
        assert!(tokens.any(|token| token == word));
    }
    // The published artifacts also retain the checked inventory.
    artifacts::verify(root, &prepared)?;
    Ok(())
}

#[test]
fn support_required_checked_equation_fragments_keep_one_outer_inclusion_and_recover_structure()
-> Result<(), Box<dyn std::error::Error>> {
    use ftoo_manifest::corpus::{
        ResultChild, ResultGradeCode, ResultKind, SlotBlock, SlotDraft, SlotPaperMint,
        admit_slot_with_equations, decode_equation,
    };
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::prepare_notation(&catalogue).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (file, key, number, nested, required) in [
        ("front.tex", "eq:gen:trich", "0.8", true, r"\hline"),
        (
            "partD.tex",
            "eq:pr:span-proof",
            "13.8",
            false,
            r"\begin{pmatrix}",
        ),
    ] {
        let path = format!("documents/paper/parts/{file}");
        let source = fs::read_to_string(root.join(&path))?;
        let at = source.find(&format!(r"\label{{{key}}}")).unwrap();
        let begin = source[..at].rfind(r"\begin{equation}").unwrap();
        let draft = decode_equation(&path, &source, begin, &mut |leaf| {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                .map(|parsed| parsed.draft().clone())
                .map_err(|error| format!("{error:?}"))
        })
        .unwrap();
        let owner = "equation-fixture.toml";
        let unit_site = ftoo_manifest::UnitSite {
            file: owner.into(),
            path: Vec::new(),
            anchor: ftoo_manifest::SourceAnchor::Unavailable,
            decoded: None,
            occurrence: None,
        };
        let slot_draft = if nested {
            SlotDraft {
                schema: 1,
                id: "result:gen:trich".into(),
                document: "paper-pilot".into(),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint: Some(SlotPaperMint {
                    selector: "gen:trich".into(),
                    key: "gen:trich".into(),
                    declaration: unit_site.clone(),
                    placement: unit_site.clone(),
                }),
                handle_mints: Vec::new(),
                equation_mints: Vec::new(),
                blocks: vec![SlotBlock::Result {
                    kind: ResultKind::Definition,
                    header: ftoo_manifest::corpus::SlotResultHeader::Registered {
                        target: "gen:trich".into(),
                        key: "gen:trich".into(),
                    },
                    grade: Some(ResultGradeCode::Nec),
                    grade_gap: false,
                    children: vec![ResultChild::Equation(draft)],
                }],
            }
        } else {
            SlotDraft {
                schema: 1,
                id: format!("sec:corpus:{}", "a".repeat(64)),
                document: "paper-pilot".into(),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint: None,
                handle_mints: Vec::new(),
                equation_mints: Vec::new(),
                blocks: vec![SlotBlock::Equation { draft }],
            }
        };
        let slot = admit_slot_with_equations(slot_draft, owner, |_, _, _| false, &mut |leaf| {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                .map(|parsed| parsed.draft().clone())
                .map_err(|error| format!("{error:?}"))
        })
        .unwrap();
        assert_eq!(slot.equations().len(), 1);
        let sources = BTreeMap::from([(path.clone(), source.into_bytes())]);
        let numbers = BTreeMap::from([(key.to_owned(), number.to_owned())]);
        let equation = super::super::equation::plan_equation(
            &slot.equations()[0].1,
            &notation,
            None,
            &numbers,
            &sources,
            None,
            &super::super::input::site(&path),
        )
        .unwrap();
        assert_eq!(equation.rows[0].number.as_deref(), Some(number));
        let mut block = super::super::plan::Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: slot.id().into(),
            depth: None,
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: unit_site,
            runs: Vec::new(),
        };
        if nested {
            block.result = Some(super::super::plan::ResultPlan {
                grants: Vec::new(),
                registered: true,
                kind: super::super::plan::ContainerKind::Result(ResultKind::Definition),
                key: "gen:trich".into(),
                title: "Three kinds".into(),
                number: number.into(),
                grade: Some(ResultGradeCode::Nec),
                grade_gap: false,
                children: vec![super::super::equation::ResultChildPlan::Equation(equation)],
                fragment: "result-gen-trich".into(),
            });
        } else {
            block.plain = Some(super::super::plan::PlainBlock::Equation(Box::new(equation)));
        }
        let blocks = [block];
        let fragment = super::super::corpus::fragment(&slot, &blocks)?;
        assert!(fragment.contains(required));
        assert_eq!(fragment.matches(r"\begin{equation}").count(), 1);
        assert!(!fragment.ends_with("\\par\n"));
        if nested {
            assert!(fragment.ends_with("\\end{definition}\n"));
        } else {
            assert!(fragment.ends_with("\\end{equation}\n"));
        }
        if nested {
            let result = blocks[0].result.as_ref().unwrap();
            assert!(
                super::super::plan::recover_result_latex(fragment.trim_end(), result,).is_some()
            );
            assert!(
                super::super::plan::recover_result_latex(&fragment.replace(required, ""), result,)
                    .is_none()
            );
        } else {
            assert!(
                super::super::plan::recover_plain_latex(fragment.trim_end(), &blocks[0],).is_some()
            );
            assert!(
                super::super::plan::recover_plain_latex(
                    &fragment.replace(required, ""),
                    &blocks[0],
                )
                .is_none()
            );
        }
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Reuse the same checked equation across all container writers.
#[test]
fn support_required_mixed_result_equation_children_recover_only_in_source_order()
-> Result<(), Box<dyn std::error::Error>> {
    use super::super::plan::Inline;
    use super::super::plan::{ContainerKind, PlainBlock, SeriesPlan, recover_plain_latex};
    use ftoo_manifest::corpus::{
        ResultChild, ResultKind, SlotBlock, SlotDraft, SlotPaperMint, SlotRun,
        admit_slot_with_equations,
    };
    use ftoo_manifest::corpus::{SeriesFamily, SeriesItem};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::prepare_notation(&catalogue).unwrap();
    let paper = "\\begin{serieslist}\n  \\titem{T:sample}{Sample} Before.\n    \\begin{equation}x\\end{equation}\n    After.\n\\end{serieslist}\n";
    let path = "documents/paper/parts/partG.tex";
    let source = paper.as_bytes();
    let imported = ftoo_manifest::corpus::import_source(
        path,
        source,
        crate::hex(&sha2::Sha256::digest(source)),
        &[],
    )
    .unwrap();
    let ftoo_manifest::corpus::BlockFields::Equation { draft } =
        &imported.blocks[0].children[0].children[1].fields
    else {
        unreachable!()
    };
    let owner = "mixed-equation.toml";
    let site = ftoo_manifest::UnitSite {
        file: owner.into(),
        path: Vec::new(),
        anchor: ftoo_manifest::SourceAnchor::Unavailable,
        decoded: None,
        occurrence: None,
    };
    let template = SlotDraft {
        schema: 1,
        id: "result:synthetic:one".into(),
        document: "paper-pilot".into(),
        composition: "corpus-slot".into(),
        language: "en".into(),
        paper_mint: Some(SlotPaperMint {
            selector: "synthetic".into(),
            key: "synthetic".into(),
            declaration: site.clone(),
            placement: site.clone(),
        }),
        handle_mints: Vec::new(),
        equation_mints: Vec::new(),
        blocks: vec![SlotBlock::Result {
            kind: ResultKind::Definition,
            header: ftoo_manifest::corpus::SlotResultHeader::Registered {
                target: "synthetic".into(),
                key: "synthetic".into(),
            },
            grade: None,
            grade_gap: false,
            children: vec![
                ResultChild::Paragraph(vec![SlotRun::Text("Before.".into())]),
                ResultChild::Equation(draft.clone()),
                ResultChild::Paragraph(vec![SlotRun::Text("After.".into())]),
            ],
        }],
    };
    let admit = |draft| {
        admit_slot_with_equations(draft, owner, |_, _, _| false, &mut |leaf| {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                .map(|parsed| parsed.draft().clone())
                .map_err(|error| format!("{error:?}"))
        })
        .unwrap()
    };
    let slot = admit(template.clone());
    let eq = &slot.equations()[0].1;
    let row_numbers = BTreeMap::from([(
        (eq.site().path.clone(), eq.site().start_byte, 0),
        "1.1".into(),
    )]);
    let equation = super::super::equation::plan_equation(
        eq,
        &notation,
        None,
        &BTreeMap::new(),
        &BTreeMap::new(),
        Some(&row_numbers),
        &site,
    )
    .unwrap();
    assert_eq!(equation.rows[0].number.as_deref(), Some("1.1"));
    assert!(equation.rows[0].fragment.is_none());
    let result = super::super::plan::ResultPlan {
        grants: Vec::new(),
        registered: true,
        kind: super::super::plan::ContainerKind::Result(ResultKind::Definition),
        key: "synthetic".into(),
        title: "Synthetic".into(),
        number: "1.1".into(),
        grade: None,
        grade_gap: false,
        children: vec![
            super::super::equation::ResultChildPlan::Paragraph(vec![Inline::Text(
                "Before.".into(),
            )]),
            super::super::equation::ResultChildPlan::Equation(equation),
            super::super::equation::ResultChildPlan::Paragraph(vec![Inline::Text("After.".into())]),
        ],
        fragment: "result-synthetic".into(),
    };
    let block = super::super::plan::Block {
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        unit: slot.id().into(),
        depth: None,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: Some(result),
        plain: None,
        site,
        runs: Vec::new(),
    };
    let blocks = [block];
    let fragment = super::super::corpus::fragment(&slot, &blocks)?;
    assert!(fragment.ends_with("\\end{definition}\n"));
    assert_eq!(fragment.matches(r"\begin{equation}").count(), 1);
    let result = blocks[0].result.as_ref().unwrap();
    let recover = |source: &str| super::super::plan::recover_result_latex(source, result);
    assert!(recover(fragment.trim_end()).is_some());
    assert!(recover(&fragment.replace("  Before.\n", "")).is_none());
    assert!(recover(&fragment.replace("  After.\n", "  Extra.\n  After.\n")).is_none());
    assert!(
        recover(
            &fragment
                .replace("  Before.\n", "  After.\n")
                .replace("  After.\n\\end", "  Before.\n\\end")
        )
        .is_none()
    );
    assert!(recover(&fragment.replacen(r"\begin{equation}", "", 1)).is_none());
    let mut statement = template;
    let [SlotBlock::Result { children, .. }] = statement.blocks.as_slice() else {
        unreachable!()
    };
    let children = children.clone();
    statement.paper_mint = None;
    statement.id = "block:statement:sample".into();
    statement.blocks = vec![SlotBlock::Statement {
        label: String::new(),
        title: vec![SlotRun::Text("Sample".into())],
        grade: None,
        children: children.clone(),
    }];
    let mut container = result.clone();
    container.registered = false;
    container.kind = ContainerKind::Statement;
    container.key.clear();
    container.fragment.clear();
    container.title = "Sample".into();
    let series_children = result.children.clone();
    let [mut example] = blocks;
    example.result = Some(container);
    let checked = admit(statement.clone());
    let tex = super::super::corpus::fragment(&checked, std::slice::from_ref(&example))?;
    assert!(
        super::super::plan::recover_result_latex(tex.trim_end(), example.result.as_ref().unwrap())
            .is_some()
    );

    let mut series = statement;
    series.id = "block:series:sample".into();
    let mut mint = slot.paper_mint().unwrap().clone();
    mint.selector = "T:sample".into();
    mint.key = mint.selector.clone();
    series.handle_mints.push(mint);
    series.blocks = vec![SlotBlock::SeriesList {
        items: vec![SeriesItem {
            family: SeriesFamily::Theorem,
            key: "T:sample".into(),
            title: vec![SlotRun::Text("Sample".into())],
            children,
        }],
    }];
    let series = admit(series);
    ftoo_manifest::corpus::check_transfer(&series, &imported, path, source, 1, 5).unwrap();
    example.result = None;
    example.plain = Some(PlainBlock::SeriesList {
        items: vec![SeriesPlan {
            family: SeriesFamily::Theorem,
            key: "T:sample".into(),
            title: "Sample".into(),
            number: "T1".into(),
            fragment: "item-T1".into(),
            children: series_children,
        }],
    });
    let tex = super::super::corpus::fragment(&series, std::slice::from_ref(&example))?;
    assert!(recover_plain_latex(tex.trim_end(), &example).is_some());
    assert!(recover_plain_latex(&tex.trim_end().replace("After.", "Other."), &example).is_none());
    Ok(())
}

#[test]
fn support_required_blank_statement_has_no_footer() {
    use super::super::plan::{ContainerKind, ResultPlan, recover_result_latex};
    let mut statement = ResultPlan {
        grants: Vec::new(),
        registered: false,
        kind: ContainerKind::Statement,
        key: String::new(),
        title: "Health".into(),
        number: "6.2".into(),
        grade: None,
        grade_gap: false,
        children: vec![super::super::equation::ResultChildPlan::Paragraph(vec![
            super::super::plan::Inline::Text("Body.".into()),
        ])],
        fragment: String::new(),
    };
    let source = "\\begin{statement}{}{Health}\n  Body.\n\\end{statement}";
    assert!(recover_result_latex(source, &statement).is_some());
    assert_eq!(statement.attributes(), [("class", "result")]);
    assert_eq!(statement.suffix(), "");
    assert!(recover_result_latex(&source.replace("{}", "{mod:facets}"), &statement).is_none());
    statement.key = "mod:facets".into();
    statement.fragment = "result-mod-facets".into();
    assert!(recover_result_latex(&source.replace("{}", "{mod:facets}"), &statement).is_some());
    assert_eq!(statement.attributes().len(), 2);
    assert!(recover_result_latex(source, &statement).is_none());

    statement.kind = ContainerKind::Epist {
        reference: "op:recess".into(),
        locator: "Def. 6.1".into(),
    };
    let epist = format!("{}\n  Body.\n\\end{{epist}}", statement.opening());
    assert!(recover_result_latex(&epist, &statement).is_some());
    for change in ["", ", departs=wall", ", cites=a:test", ", stopsat=wall"] {
        let changed = epist.replace(", ref=op:recess", change);
        assert!(recover_result_latex(&changed, &statement).is_none());
    }
    assert!(recover_result_latex(&epist.replace("Health", "Wealth"), &statement).is_none());
    assert!(statement.suffix().contains("at op:recess (Def. 6.1)"));
}

#[test]
fn remaining_source_equation_shapes_keep_their_outer_owner()
-> Result<(), Box<dyn std::error::Error>> {
    use ftoo_manifest::corpus::{EquationContainer, GridKind, RowGap, decode_equation};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (file, key, kind) in [
        ("partB.tex", "eq:dyn:stand", GridKind::Split),
        ("partD.tex", "eq:pr:span", GridKind::Cases),
        ("appendices.tex", "eq:recov:component", GridKind::Gathered),
    ] {
        let path = format!("documents/paper/parts/{file}");
        let source = fs::read_to_string(root.join(&path))?;
        let label = format!(r"\label{{{key}}}");
        let at = source.find(&label).unwrap();
        let begin = source[..at].rfind(r"\begin{equation}").unwrap();
        let draft = decode_equation(&path, &source, begin, &mut |_| {
            Ok(ftoo_manifest::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap();
        let checked = EquationContainer::admit(draft).unwrap();
        assert_eq!(checked.numbering().len(), 1, "{file}");
        assert_eq!(checked.rows().len(), 1, "{file}");
        assert_eq!(checked.rows()[0].label().unwrap().key, key, "{file}");
        let shape = format!("{:?}", checked.rows()[0].cells());
        assert!(shape.contains(&format!("kind: {kind:?}")), "{file}");
        if file == "partB.tex" {
            assert!(shape.contains("EmptyAlignmentCell"));
            assert!(source[begin..at].contains("&="));
            assert!(source[checked.site().end_byte..].contains(r"\begin{tabularx}"));
        } else {
            assert!(shape.contains("Boxed"));
            assert_eq!(shape.matches("Grid {").count(), 1);
        }
        if file == "partD.tex" {
            assert!(shape.contains(&format!("gap: {:?}", RowGap::FourPt)));
            assert!(source[begin..checked.site().end_byte].contains(r"\end{cases}}"));
            assert!(source[begin..checked.site().end_byte].contains(r"\qquad \dimratio"));
        }
        if file == "appendices.tex" {
            assert!(source[begin..at].contains(r"\Longleftrightarrow"));
        }
    }
    Ok(())
}
