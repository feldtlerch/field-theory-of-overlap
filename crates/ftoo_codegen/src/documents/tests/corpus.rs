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
