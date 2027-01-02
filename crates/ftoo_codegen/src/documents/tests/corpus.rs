use super::*;
use sha2::Digest as _;

#[test]
fn explained_grant_recovery_refuses_changes() {
    use super::super::{html, html_recovery, plan};
    let explanation = "ledger’s entry";
    let grant = plan::GrantSpan {
        range: 1..2,
        constants: "c:nu".into(),
        explanation: explanation.into(),
        opening: r"\begin{granting}[ledger's entry]{c:nu}".into(),
    };
    let mut node = html::grant_node(&grant);
    let mut page = String::new();
    html::serialize(&node, &mut page);
    assert!(page.contains(explanation));
    assert!(html_recovery::matches_grant(Some(&node), &grant));
    let html::Node::Element { children, .. } = &mut node else {
        unreachable!()
    };
    children.pop();
    assert!(!html_recovery::matches_grant(Some(&node), &grant));
    let reader = grant.markdown();
    assert!(reader.contains(explanation));
    assert!(grant.matches_markdown(&reader));
    assert!(!grant.matches_markdown(&reader.replace('’', "'")));
    assert!(!grant.matches_markdown(&reader.replace("c:nu", "c:q")));
}

#[test]
fn support_required_082_candidates() -> Result<(), Box<dyn std::error::Error>> {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            super::super::plan::SCREEN_PROBE.set(self.0);
        }
    }
    let _reset = Reset(super::super::plan::SCREEN_PROBE.replace(true));

    semantic_fixture(true, false, true)
}

fn observed_block<'a>(value: &'a str, marker: &str) -> &'a str {
    let (before, after) = value.split_once(marker).expect("observed occurrence");
    if value.contains("<body>") {
        let (start, end) = if marker.starts_with('\\') {
            ("<div class=\"equation\"", "</div>")
        } else if marker.starts_with("(granting") {
            ("<p>", "</div>")
        } else {
            ("<p>", "</p>")
        };
        return &value
            [before.rfind(start).unwrap()..before.len() + marker.len() + after.find(end).unwrap()];
    }
    let start = before.rfind("\n\n").unwrap();
    let end = if marker.starts_with("(granting") {
        "\\end{aligned}"
    } else {
        "\n\n"
    };
    &value[start..before.len() + marker.len() + after.find(end).unwrap()]
}

#[test]
fn retained_082_bytes() {
    let registry = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../registry/markdown-inline-styles/candidates/082/paper-pilot");
    for (file, digest) in [
        (
            "en.annotated.md",
            "864d7f4ee152478832536e1b85579974e304a040accf829cb8ae34819f5364cd",
        ),
        (
            "en.html",
            "ccce1eac86cb6470865f5e519de3cbd1944871ce66663a1f909d6a2f2aafa02b",
        ),
        (
            "en.md",
            "9d27f8b29205fa4d8da616afc58d7f627baa844d3d94d98db1f8e531937f45bd",
        ),
    ] {
        assert_eq!(
            crate::hex(&sha2::Sha256::digest(
                fs::read(registry.join(file)).unwrap()
            )),
            digest
        );
    }
}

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
    semantic_fixture(false, false, false)
}

#[test]
#[ignore = "write the reviewed table fixture directory explicitly"]
fn support_required_086_write_tables() -> Result<(), Box<dyn std::error::Error>> {
    support_required_081_table_probes()?;
    super::super::fixed_views::tables::project_tables(true);
    Ok(())
}

#[test]
#[ignore = "write the reviewed rich-table fixture directory explicitly"]
fn support_required_089_write_tables() -> Result<(), Box<dyn std::error::Error>> {
    rich_tables(true)
}

#[test]
fn support_required_089_retained_tables() -> Result<(), Box<dyn std::error::Error>> {
    rich_tables(false)
}

#[test]
fn rich_table_html_preserves_operator_identity() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../registry/markdown-inline-styles/candidates/089a/paper-pilot/en.html");
    let source = fs::read_to_string(path).unwrap();
    for name in ["Im", "Re", "sign", "supp"] {
        let operator = format!("<mi mathvariant=\"normal\">{name}</mi><mo>\u{2061}</mo>");
        let annotation = format!(r"\operatorname{{{name}}}");
        let intact = |page: &str| {
            page.split("<math").skip(1).any(|part| {
                let (formula, _) = part.split_once("</math>").unwrap();
                formula.contains(&operator) && formula.contains(&annotation)
            })
        };
        assert!(intact(&source), "{name}");
        assert!(!intact(
            &source.replace(&annotation, &format!(r"\mathrm{{{name}}}"))
        ));
        let split = name
            .chars()
            .map(String::from)
            .collect::<Vec<_>>()
            .join("</mi><mi>");
        let letters = format!("<mi>{split}</mi><mo>\u{2061}</mo>");
        assert!(!intact(&source.replace(&operator, &letters)));
    }
}

fn rich_tables(write: bool) -> Result<(), Box<dyn std::error::Error>> {
    use super::super::{display::Grid, fixed_views::tables, html, html_recovery};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let support = NativeSupport::from_environment(&root).map_err(|error| format!("{error:?}"))?;
    let pages = crate::prepare_table_pages(&root, &support).map_err(|e| format!("{e:?}"))?;
    for (name, files) in pages {
        let folder = root
            .join("registry/markdown-inline-styles/candidates/089a")
            .join(&name);
        let observed: Vec<_> = files
            .into_iter()
            .map(|(file, bytes)| {
                let original = bytes.replace(" aria-label=\"Scrollable table\"", "");
                (file, original)
            })
            .collect();
        tables::screens::freeze(&folder, observed, write);
    }
    let (_fixture, prepared) = table_slots()?;
    let artifact = prepared
        .artifacts()
        .iter()
        .find(|a| a.path().ends_with("/explainer-pilot/en.html"))
        .unwrap();
    let mut page = std::str::from_utf8(artifact.bytes())?.to_owned();
    let columns = ["Scale", "Result", "Gate", "Outcome", "Status"];
    let header = columns.map(String::from);
    let body = ["First", "Second", "Third", "Fourth", "Fifth"].map(String::from);
    let mut extra = String::new();
    for rows in [vec![body.to_vec()], vec![]] {
        let grid = Grid::from_slot("lllll", &header, &rows);
        let node = html::grid(&grid);
        assert!(html_recovery::recover_grid(&node, &grid));
        html::serialize(&node, &mut extra);
    }
    assert_eq!(page.matches("</main>").count(), 1);
    page = page.replace("</main>", &format!("{extra}</main>"));
    assert!(page.contains(".table-scroll:focus-visible"));
    assert_eq!(page.matches("<table>").count(), 5);
    assert_eq!(page.matches("table-scroll\" tabindex=\"0\"").count(), 5);
    assert_eq!(page.matches("aria-label=\"Scrollable table\"").count(), 5);
    let observed = page
        .replace(" aria-label=\"Scrollable table\"", "")
        .replace(".table-scroll:focus-visible{outline:3px solid #a34500}", "")
        .replace(
            "</style>",
            ".table-scroll:focus-visible{outline:3px solid #a34500}</style>",
        );
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../registry/markdown-inline-styles/candidates/089b");
    let path = folder.join("table-slots.html");
    if write {
        fs::create_dir_all(folder)?;
        fs::write(path, observed)?;
    } else {
        assert_eq!(fs::read_to_string(path)?, observed);
    }
    Ok(())
}

#[test]
fn support_required_086_retained_tables() -> Result<(), Box<dyn std::error::Error>> {
    support_required_081_table_probes()?;
    super::super::fixed_views::tables::project_tables(false);
    Ok(())
}

#[test]
fn support_required_081_table_probes() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let support = NativeSupport::from_environment(&root).map_err(|error| format!("{error:?}"))?;
    super::super::fixed_views::tables::ACTIVE.set(true);
    let result = super::super::prepare_documents(&root, &support);
    super::super::fixed_views::tables::ACTIVE.set(false);
    result.map_err(|error| format!("{error:?}"))?;
    Ok(())
}

#[test]
fn support_required_079_screen_probes() -> Result<(), Box<dyn std::error::Error>> {
    semantic_fixture(true, false, false)
}

#[test]
fn retained_080_bytes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../registry/markdown-inline-styles/candidates/080");
    for (file, digest) in [
        (
            "explainer-pilot/en.annotated.md",
            "eaf94ab3207d23637e62748771ae17ff3fcc4b18fe32c41cbf65e10d5db97baa",
        ),
        (
            "explainer-pilot/en.html",
            "1303b61086fc546e6d18a4710a2d6459cb30e655d9ec5cee69f838edc04ac755",
        ),
        (
            "explainer-pilot/en.md",
            "58da6171c944bb7ebbaa2a755f1b6e66207481cc7ebafd7bf72b6b8552501860",
        ),
        (
            "paper-pilot/en.annotated.md",
            "dae7c9364497f1826b8dbc64723ec6ffe4290e12b100723962b8cdedb6235fa9",
        ),
        (
            "paper-pilot/en.html",
            "de7a6bbc6109e0330d665623bde17c11be193f3346faa7e08a22e73e27f6ae5e",
        ),
        (
            "paper-pilot/en.md",
            "8ac3539789669e17cfcedfdece6ca7f2738d6a07d1c97ff96ae6be04fb8728a9",
        ),
    ] {
        let bytes = fs::read(root.join(file)).unwrap();
        assert_eq!(crate::hex(&sha2::Sha256::digest(bytes)), digest, "{file}");
    }
}

fn check_080_scope(expected: &[u8], actual: &[u8], pilot: &str, file: &str) {
    let retained = std::str::from_utf8(expected).unwrap();
    let rendered = std::str::from_utf8(actual).unwrap();
    let scopes: &[(&str, &str, &str)] = if pilot == "paper-pilot" {
        &[
            ("Economics 13.1.", "<section", "</footer></section>"),
            ("Economics 22.1.", "<section", "</footer></section>"),
            ("Three tenses of one verb.", "<p>", "</p>"),
        ]
    } else {
        &[
            ("cosines", "<p>", "</p>"),
            ("Formal:", "<p class=\"formal-note\">", "</p>"),
            ("Compare <a href=\"../paper-pilot/en.", "<p>", "</p>"),
        ]
    };
    for &(marker, opening, closing) in scopes {
        let (before, tail) = retained.split_once(marker).unwrap();
        let (start, end) = if file == "en.html" {
            (opening, closing)
        } else if marker.starts_with("Economics ") {
            ("<table>", "</table>")
        } else {
            ("\n\n", "\n\n")
        };
        let (_, prefix) = before.rsplit_once(start).unwrap();
        let (body, _) = tail.split_once(end).unwrap();
        assert!(
            rendered.contains(&format!("{start}{prefix}{marker}{body}{end}")),
            "{pilot}/{file}: {marker}"
        );
    }
}

#[test]
fn support_required_080_screen_probes() -> Result<(), Box<dyn std::error::Error>> {
    semantic_fixture(true, true, false)
}

fn economics_probe(root: &Path, rich: bool) -> std::io::Result<()> {
    let econ = root.join("units/statements/econ-pow.toml");
    let text = fs::read_to_string(&econ)?;
    fs::write(
            econ,
            text.replace(
                "@textcite{",
                if rich {
                    "@emphasis{Compare} @math{sample} at @strong{stake} at @tag{pr:agg} and @zcref{B:salience}. @textcite{a:lemons} and @textcite{"
                } else {
                    "@see{sec:generators} and @zcref{B:salience}. @textcite{"
                },
            ).replace("[unit.math]", if rich { "[unit.math]\nsample = 'w'" } else { "[unit.math]" }),
        )?;
    Ok(())
}

fn semantic_fixture(
    probes: bool,
    rich: bool,
    scopes: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::fmt::Write as _;
    struct Reset(bool, bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            super::super::plan::SCREEN_PROBE.set(self.0);
            super::super::equation::STANDALONE.set(self.1);
        }
    }
    let _reset = Reset(
        super::super::plan::SCREEN_PROBE.replace(probes),
        super::super::equation::STANDALONE.replace(probes),
    );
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
    if rich {
        let index = source.matches("[[unit.blocks]]").count();
        let key = "B:record";
        tags.push(format!(r#"{{"unit":"sec:explainer:plain::paragraph:{index}","key":"{key}","star":true,"located":false}}"#));
        source.push_str(r#"
[[unit.blocks]]
kind = "paragraph"
runs = [{kind="text",decoded="Compare "},{kind="paper-tag",command='\ptg',star=true,key="B:record"},{kind="text",decoded="."}]
"#);
    }
    if probes {
        tags.push(
            r#"{"unit":"block:probe:links","key":"pr:agg","star":true,"located":false}"#.into(),
        );
        tags.push(
            r#"{"unit":"block:probe:links","key":"pr:agg","star":false,"located":true}"#.into(),
        );
        tags.push(
            r#"{"unit":"block:probe:links","key":"pr:agg","star":false,"located":false}"#.into(),
        );
    }
    fs::write(&path, &source)?;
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
    if probes {
        economics_probe(root, rich)?;
        source.push_str(r#"
[[unit.blocks]]
kind = "paragraph"
runs = [
 {kind="gloss", term=[{kind="text",decoded="cosines"}], explanation=[{kind="text",decoded="pure direction-numbers between "},{kind="math",source="-1"},{kind="text",decoded=" and "},{kind="math",source="1"},{kind="text",decoded=", with all size divided out"}]},
 {kind="text",decoded=", and they need not coincide."}
]
"#);
        fs::write(&path, &source)?;
        paragraph.truncate(paragraph.trim_end().len() - 1);
        paragraph.push_str(r#", {kind = "text", decoded = " Compare "}, {kind = "bibliography-citation", command = '\parencite', keys = ["foil:duhem","foil:quine"]}, {kind = "text", decoded = " with "}, {kind = "bibliography-citation", command = '\parencite', keys = ["a:sencapability"]}, {kind = "text", decoded = ". Read "}, {kind = "bibliography-citation", command = '\textcite', keys = ["a:sybil"]}, {kind = "text", decoded = " alongside "}, {kind = "bibliography-citation", command = '\parencite', keys = ["a:goodhart"]}, {kind = "text", decoded = "."}]
"#);
        let end = paragraph.trim_end().strip_suffix(']').unwrap();
        paragraph = format!(
            r#"{end}, {{kind="text",decoded=" Compare "}}, {{kind="reference",command='\see',key="sec:generators"}}, {{kind="text",decoded=" and "}}, {{kind="reference",command='\zcref',key="B:salience"}}, {{kind="text",decoded=" with "}}, {{kind="reference",command='\zcref',key="eq:op:recess"}}, {{kind="text",decoded=". The felt total "}}, {{kind="quoted",children=[{{kind="math",source='\felttotal{{i}}{{j}}'}}]}}, {{kind="text",decoded=" ("}}, {{kind="paper-tag",command='\ftag',star=true,key="f:felt"}}, {{kind="text",decoded="), its capacity gate "}}, {{kind="quoted",children=[{{kind="math",source='\capgate{{i}}{{j}}'}}]}}, {{kind="text",decoded=" ("}}, {{kind="paper-tag",command='\ftag',star=true,key="f:cap"}}, {{kind="text",decoded="), and its realized stake "}}, {{kind="quoted",children=[{{kind="math",source='\realizedstake{{i}}{{j}}'}}]}}, {{kind="text",decoded=" ("}}, {{kind="paper-tag",command='\ftag',star=true,key="f:stake"}}, {{kind="text",decoded="); the three quantities differ."}}]
"#
        );
    }
    fs::write(&paper, paragraph)?;
    let admitted = fs::read_to_string(&path)?;
    if !probes {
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
        fs::write(&path, &admitted)?;
    }
    direct_notes(root, probes, rich)?;
    if probes {
        reviewed_paper_excerpt(root)?;
        paper_probes(root, scopes, false)?;
        if scopes {
            install_cosine(root)?;
        }
    }
    if !probes {
        assert!(!super::super::plan::observing_fixture());
        economics_probe(root, true)?;
    }
    let prepared = generate_documents(root, &support)?;
    if !probes {
        assert!(prepared.artifacts().iter().any(|item| {
            if Path::new(item.path())
                .extension()
                .is_none_or(|ext| ext != "tex")
            {
                return false;
            }
            std::str::from_utf8(item.bytes()).is_ok_and(|text| {
                text.contains(r"\begin{econ}")
                    && text.contains(r"\emph{Compare} \(w\) at \textbf{stake} at \ftag{pr:agg}")
            })
        }));
        for suffix in ["en.md", "en.labels.md", "en.html"] {
            let path = format!("generated/documents/paper-pilot/{suffix}");
            let item = prepared
                .artifacts()
                .iter()
                .find(|item| item.path() == path)
                .unwrap();
            let text = std::str::from_utf8(item.bytes())?;
            let expected = if suffix == "en.html" {
                "<strong>stake</strong>"
            } else {
                "*Compare* $\x60w\x60$ at **stake**"
            };
            assert!(text.contains(expected), "{suffix}");
        }
    }
    for suffix in ["en.md", "en.labels.md", "en.html"] {
        let name = format!("generated/documents/explainer-pilot/{suffix}");
        let actual = prepared
            .artifacts()
            .iter()
            .find(|item| item.path() == name)
            .unwrap();
        let text = std::str::from_utf8(actual.bytes())?;
        assert!(text.contains("This conclusion uses the stated premise."));
        assert!(text.contains("What does the premise buy?"));
        if !probes {
            assert!(text.contains("Scarlet"));
            if suffix == "en.html" {
                assert!(text.contains("<tbody><tr><td>First</td>"));
                assert!(text.contains("<td>Fourth</td>"));
            } else {
                assert!(text.contains(super::super::plan::WITHHELD_PASSAGE));
                assert!(!text.contains("Fourth"));
            }
        }
    }
    if !probes {
        let path = "documents/paper/explainer/explainer.tex";
        for (medium, name, available) in [
            ("html", "table", true),
            ("markdown", "table", false),
            ("html", "headed", true),
            ("markdown", "headed", true),
        ] {
            let unit = format!("block:probe:{name}");
            let export = prepared.corpus_slot_recovery_export(medium, path, 1, 1, &unit);
            assert_eq!(export.is_some(), available, "{medium} {name}");
        }
        check_table_gap(prepared.html_gap_rows());
        let table = prepared
            .artifacts()
            .iter()
            .find(|item| {
                Path::new(item.path())
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("tex"))
                    && String::from_utf8_lossy(item.bytes()).starts_with(r"\begin{tabular}{lr}")
            })
            .expect("generated table slot");
        check_table_transfer(root, table.bytes())?;
    }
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
    if scopes {
        let artifact = |file: &str| {
            let path = format!("generated/documents/paper-pilot/{file}");
            prepared
                .artifacts()
                .iter()
                .find(|item| item.path() == path)
                .unwrap()
                .bytes()
        };
        let annotated = std::str::from_utf8(artifact("en.labels.md"))?;
        assert_eq!(
            markdown::erase_annotations(annotated).unwrap().as_bytes(),
            artifact("en.md")
        );
        let reader = std::str::from_utf8(artifact("en.md"))?;
        for term in [
            "(granting *c:nu* — ",
            r"\begin{aligned}",
            r"\mathrel{\propto}_{\mathrm{c\colon nu}}",
            r"\cos\angle",
            ">0",
        ] {
            assert!(reader.contains(term), "{term}");
        }
        let registry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../registry/markdown-inline-styles/candidates/082/paper-pilot");
        let directory = std::env::var_os("FTOO_WRITE_082_CANDIDATES").map(std::path::PathBuf::from);
        for (file, name) in [
            ("en.html", "en.html"),
            ("en.md", "en.md"),
            ("en.labels.md", "en.annotated.md"),
        ] {
            let bytes = artifact(file);
            let text = std::str::from_utf8(bytes)?;
            assert!(
                text.contains("granting") && text.contains("calibration"),
                "{file}"
            );
            if let Some(output) = &directory {
                fs::create_dir_all(output)?;
                fs::write(output.join(name), bytes)?;
            }
            let retained = fs::read_to_string(registry.join(name))?;
            for marker in ["(granting ", "Divide out ", r"\cos\angle("] {
                assert_eq!(
                    observed_block(text, marker),
                    observed_block(&retained, marker)
                );
            }
        }
    } else if probes {
        let registry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../registry/markdown-inline-styles/candidates")
            .join(if rich { "080" } else { "079" });
        let output = std::env::var_os(if rich {
            "FTOO_WRITE_080_CANDIDATES"
        } else {
            "FTOO_WRITE_079_CANDIDATES"
        })
        .map(std::path::PathBuf::from);
        for pilot in ["paper-pilot", "explainer-pilot"] {
            let artifact = |file: &str| {
                let name = format!("generated/documents/{pilot}/{file}");
                prepared
                    .artifacts()
                    .iter()
                    .find(|item| item.path() == name)
                    .unwrap()
                    .bytes()
            };
            let labels = std::str::from_utf8(artifact("en.labels.md"))?;
            if pilot == "paper-pilot" && rich {
                assert!(labels.contains("e:pow -->\n\n*Compare* $`w`$ at **stake**"));
            }
            if pilot == "explainer-pilot" {
                let reader = std::str::from_utf8(artifact("en.md"))?;
                assert!(reader.contains("\n\n  Keep the standing balance apart from each event."));
                assert!(reader.lines().all(|line| line.trim_end() == line));
            }
            assert_eq!(
                markdown::erase_annotations(labels).unwrap().as_bytes(),
                artifact("en.md")
            );
            for (file, candidate) in [
                ("en.html", "en.html"),
                ("en.md", "en.md"),
                ("en.labels.md", "en.annotated.md"),
            ] {
                let relative = Path::new(pilot).join(candidate);
                if let Some(directory) = &output {
                    fs::create_dir_all(directory.join(pilot))?;
                    fs::write(directory.join(&relative), artifact(file))?;
                }
                if !rich {
                    let expected = match (pilot, candidate) {
                        ("explainer-pilot", "en.annotated.md") => {
                            "c40d743f91cfc6bfa2c193c4dd7ddc1ec5d9a40d0971b2bf3e1692c3668b29f3"
                        }
                        ("explainer-pilot", "en.html") => {
                            "8452aa7e8fb9de4ff7f7d4e37c2ef5c5de9652a97b8f2d35bea2f62e0ebc6c99"
                        }
                        ("explainer-pilot", "en.md") => {
                            "12cb05c48cc871bc9d8b033658ebee9f491b3f45d374575f0763a7d09ae86f98"
                        }
                        ("paper-pilot", "en.annotated.md") => {
                            "c28a3ced75bea8363baabafc2b7e37847ddde5ae9dee389228d6ab90e8791bc2"
                        }
                        ("paper-pilot", "en.html") => {
                            "10d0c34466c5cd28e81b133fe6bd4f7332fd69b2ef6786fb5a1a5c90f2dc3eb6"
                        }
                        ("paper-pilot", "en.md") => {
                            "19567448e0173d18f2a8222104fd75df6b0d974c6a861d40e49f1639eeda7eb5"
                        }
                        _ => unreachable!(),
                    };
                    let reviewed = fs::read(registry.join(&relative))?;
                    assert_eq!(crate::hex(&sha2::Sha256::digest(&reviewed)), expected);
                }
                let expected = fs::read(output.as_ref().unwrap_or(&registry).join(relative))?;
                if rich {
                    check_080_scope(&expected, artifact(file), pilot, file);
                } else if pilot == "paper-pilot" && file != "en.html" && output.is_none() {
                    // Replay the retained 079 paragraph wrappers without rewriting the evidence.
                    let mut historical = std::str::from_utf8(artifact(file))?.to_owned();
                    for (header, _) in labels.match_indices("<!-- econ ") {
                        let body = labels[header..].split("\n\n").nth(1).unwrap();
                        let prose = if file == "en.md" {
                            markdown::erase_annotations(body).unwrap()
                        } else {
                            body.to_owned()
                        };
                        historical = historical.replacen(
                            &format!("\n\n{prose}\n\n"),
                            &format!("\n<p>{prose}</p>\n"),
                            1,
                        );
                    }
                    assert_eq!(expected, historical.as_bytes());
                } else {
                    assert_eq!(expected, artifact(file));
                }
            }
        }
    }
    if rich {
        super::super::plan::SCREEN_PROBE.set(false);
        assert!(!super::super::plan::observing_fixture());
        let error = generate_documents(root, &support)
            .expect_err("epistemology requires the probe inventory");
        assert!(format!("{error:?}").contains("resolved epistemology reference"));
    }
    Ok(())
}

// Recreate the reviewed excerpt before adding the synthetic gateway at its original site.
// These authored boundaries are specific to the frozen screen fixture.
fn reviewed_paper_excerpt(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use std::fmt::Write as _;

    let mints = root.join("documents/paper-build/label-mints.tsv");
    let mut rows = fs::read_to_string(&mints)?;
    for (name, title) in [("anchor", "The anchor"), ("hip", "The hip")] {
        let path = root.join("documents/paper/parts/gateways.tex");
        let text = fs::read_to_string(&path)?;
        let marker = format!("% generated: block:gateway:{name}");
        let command = format!(r"\gateway{{part:gw:{name}}}{{{title}}}");
        fs::write(path, text.replace(&marker, &command))?;
        writeln!(rows, "part:gw:{name}\tdocuments/paper/parts/gateways.tex")?;
    }
    for (key, part) in [
        ("e:witness", "partA"),
        ("nrm:anchbase", "partG"),
        ("nrm:anchmetric", "partG"),
    ] {
        writeln!(rows, "{key}\tdocuments/paper/parts/{part}.tex")?;
    }
    let mut lines: Vec<_> = rows.lines().collect();
    lines.sort_unstable();
    fs::write(mints, format!("{}\n", lines.join("\n")))?;

    for (part, unit, file, role) in [
        (
            "partA",
            "sec:corpus:fed8b383ac7fb44f53bf22f232046918c8148c8bb35e32d81397a7927900212e",
            "corpus/econ-witness",
            "corpus-slot",
        ),
        (
            "partG",
            "sec:corpus:e03eea7ca5212690e6c8688613ffc779bdd5532767cbc7666c5d793e65ac736a",
            "corpus/paragraph-e03eea7ca5212690e6c86886",
            "corpus-slot",
        ),
        (
            "gateways",
            "block:gateway:anchor",
            "corpus/gateway-anchor",
            "corpus-slot",
        ),
        (
            "gateways",
            "block:gateway:hip",
            "corpus/gateway-hip",
            "corpus-slot",
        ),
        (
            "partE",
            "sec:profile:gate-thresholds",
            "statements/profile-gate-thresholds",
            "paragraph",
        ),
    ] {
        let path = root.join(format!("documents/paper/parts/{part}.tex"));
        let source = fs::read_to_string(&path)?;
        // Restore the paper text that supplies the excerpt's authored mint evidence.
        let body = if let Some(hash) = unit.strip_prefix("sec:corpus:") {
            let fragment = format!("generated/documents/paper-pilot/sec-corpus-{hash}.tex");
            // The authored counter walk reads the environment close on its own line.
            fs::read_to_string(root.join(fragment))?.replace("\\end{econ}", "\n\\end{econ}")
        } else {
            String::new()
        };
        fs::write(
            path,
            source.replace(&format!("% generated: {unit}\n"), &body),
        )?;
        let scope = root.join(format!("units/scopes/{}.toml", part.to_lowercase()));
        let order = fs::read_to_string(&scope)?;
        let row = format!("[[scope.occurrences]]\nunit = \"{unit}\"\nrole = \"{role}\"\n");
        assert_eq!(order.matches(&row).count(), 1);
        fs::write(scope, order.replace(&row, ""))?;
        fs::remove_file(root.join(format!("units/{file}.toml")))?;
        if let Some(name) = file.strip_prefix("corpus/econ-") {
            fs::remove_file(root.join(format!("units/statements/econ-{name}.toml")))?;
        }
    }
    Ok(())
}

fn install_cosine(root: &Path) -> std::io::Result<()> {
    let directory = root.join("units/corpus");
    let probe = directory.join("block-probe-display.toml");
    let authored = fs::read_to_string(&probe)?;
    let start = authored.find(r#"{kind="boxed",child="#).unwrap();
    let end = authored[start..].find("],site=").unwrap() + start;
    let mut display = authored;
    let formula = r"\lean{i}{j}=\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}} {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}} =\cos\angle(\caringcovector{i}{j},\,\feelingcovector{j}),\qquad\dimratio,\quad";
    let length = formula.len();
    let cell = format!(
        r#"{{kind="math",source='{formula}',site={{path="fixture.tex",start-byte=0,end-byte={length},start-line=1,end-line=1}}}}"#
    );
    display.replace_range(start..end, &cell);
    fs::write(probe, display)?;
    Ok(())
}

#[test]
fn support_required_082_production_recovery() -> Result<(), Box<dyn std::error::Error>> {
    assert!(!super::super::plan::observing_fixture());
    let fixture = prefix_fixture()?;
    let root = &fixture.directory.0;
    let support = NativeSupport::from_environment(root).map_err(|error| format!("{error:?}"))?;
    paper_probes(root, true, true)?;
    install_cosine(root)?;
    let path = root.join("units/corpus/result-recov-scope.toml");
    let source = fs::read_to_string(&path)?;
    assert!(source.contains("ledger's"));
    let split = source.replace("ledger's", r#"ledger"},{kind="text",decoded="'s"#);
    fs::write(&path, split)?;
    let error = generate_documents(root, &support).unwrap_err();
    let message = format!("{error:?}");
    assert!(
        message.contains("M055") && message.contains("single explanation text run"),
        "{message}"
    );
    fs::write(path, source.replace("ledger's", "ledger’s"))?;
    let generated = generate_documents(root, &support)?;
    let mut native = false;
    let mut screens = 0;
    for file in generated
        .artifacts()
        .iter()
        .filter(|item| item.path().contains("/paper-pilot/"))
    {
        let path = file.path();
        if path.ends_with("/en.html") || path.ends_with("/en.md") || path.ends_with("/en.labels.md")
        {
            screens += 1;
            let text = std::str::from_utf8(file.bytes())?;
            for marker in ["ledger’s", "calibration", "Divide out ", r"\cos\angle("] {
                assert!(text.contains(marker), "{path}: {marker}");
            }
        }
        if Path::new(path).extension().is_some_and(|ext| ext == "tex")
            && file.bytes().windows(8).any(|window| window == b"ledger's")
        {
            native = true;
        }
    }
    assert!(native);
    assert_eq!(screens, 3);
    Ok(())
}

fn paper_probes(
    root: &Path,
    scopes: bool,
    reduced: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::fmt::Write as _;
    // Use this result’s physical marker for the inherited row counter.
    let result = root.join("units/corpus/result-recov-scope.toml");
    let original = fs::read_to_string(&result)?;
    let (parent, _) = original.split_once("children = ").unwrap();
    let path = "documents/paper/parts/appendices.tex";
    let parts = fs::read_to_string(root.join(path))?;
    let start = parts.find("% generated: result:recov:scope").unwrap();
    let line = parts[..start].lines().count() + 1;
    let end = start + 8;
    let site = format!(
        r#"{{path="{path}",start-byte={start},end-byte={end},start-line={line},end-line={line}}}"#
    );
    let cell = |formula: &str| {
        let finish = start + formula.len();
        let range = site.replace(&format!("end-byte={end}"), &format!("end-byte={finish}"));
        format!(r#"{{kind="math",source='{formula}',site={range}}}"#)
    };
    let row = |a: &str, b: &str, gap: &str, suppression: &str| {
        let left = cell(a);
        let right = cell(b);
        format!(r#"{{cells=[{left},{right}],site={site},gap="{gap}",suppression="{suppression}"}}"#)
    };
    let [x, y, a, b] = if scopes {
        [
            r"\moralvel",
            r"\alignrateactual-\alignrateself",
            r"\framepull",
            r"\proptoconst{c:nu} \nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}+\sum_j\foldchangeterm{i}{j}\right)",
        ]
    } else {
        ["x", "y", "a", "b"]
    };
    let top = row(x, y, "4pt", "notag");
    let bottom = row(a, b, "none", "none");
    fs::write(
        &result,
        format!(
            r#"{parent}children = [
{{kind="paragraph",runs=[{{kind="text",decoded="Compare the two rows under one grant."}}]}},
{{kind="granting",explanation=[],constants=["c:Gstar"],children=[
{{kind="equation",equation-kind="align",star=false,rows=[{top},{bottom}],numbering=[{{row=0,kind="notag",site={site}}},{{row=1,kind="automatic",site={site}}}],checking=[],site={site}}}
]}},
{{kind="paragraph",runs=[{{kind="text",decoded="The grant ends with the display."}}]}}
]
"#
        ),
    )?;
    if scopes {
        let grant = fs::read_to_string(&result)?
            .replace("c:Gstar", "c:nu")
            .replace("explanation=[]", r#"explanation=[{kind="text",decoded="the baseline converter is the ledger's one open debt: the registry posts its dimension, and what stays open is its calibration"}]"#);
        fs::write(&result, grant)?;
    }
    if scopes {
        let text = fs::read_to_string(&result)?;
        let tail = r#"{kind="paragraph",runs=[{kind="text",decoded="Divide out "},{kind="math",source='\quoted{\normGcov{\caringcovector{i}{j}}}'},{kind="text",decoded=". The tie holds "},{kind="math",source='\quoted{\normGcov{\caringcovector{i}{j}}}>0'},{kind="text",decoded=". The pure cosine divides "},{kind="math",source='\quoted{\normGcov{\caringcovector{i}{j}}}'},{kind="text",decoded=" out."}]}"#;
        let (head, _) = text.rsplit_once("{kind=\"paragraph\"").unwrap();
        fs::write(&result, format!("{head}{tail}\n]\n"))?;
    }
    if !reduced {
        let coda = root.join("documents/paper/parts/coda.tex");
        let source = fs::read_to_string(&coda)?;
        let start = source.find("Three tenses of one verb.").unwrap();
        let end = source[start..].find("\n\n").unwrap() + start;
        let key = crate::hex(&sha2::Sha256::digest(&source.as_bytes()[start..end]));
        let id = format!("sec:corpus:{key}");
        let marker = format!("% generated: {id}");
        fs::write(
            coda,
            format!("{}{marker}{}", &source[..start], &source[end..]),
        )?;
        // The temporary slot replaces the original handle at its source position.
        let mints = root.join("documents/paper-build/label-mints.tsv");
        let rows = fs::read_to_string(&mints)?;
        let owner = "snk:two\tdocuments/paper/parts/coda.tex\n";
        assert!(rows.contains(owner));
        fs::write(mints, rows.replace(owner, ""))?;
        let scope = root.join("units/scopes/coda.toml");
        let order = fs::read_to_string(&scope)?;
        let position = order.find("unit = \"sec:coda:audit-bottoms\"").unwrap();
        let entry = format!("unit = \"{id}\"\nrole = \"corpus-slot\"\n\n[[scope.occurrences]]\n");
        fs::write(
            scope,
            format!("{}{entry}{}", &order[..position], &order[position..]),
        )?;
        let body = r#"
[unit.documentary-targets]
"snk:two" = "snk:two"

[[unit.blocks]]
kind = "paragraph"
runs = [
{kind="text",decoded="Three tenses of one verb. The first two are the feet "},
{kind="visible-handle",key="snk:two"},
{kind="text",decoded=": "},
{kind="paper-tag",command='\ftag',star=false,key="snk:ker"},
{kind="text",decoded=" is the still center, what an instrument reads only through the holder’s own transactions; "},
{kind="paper-tag",command='\ftag',star=false,key="snk:anch"},
{kind="text",decoded=" is the fabrication line and the forward predicate, what no instrument settles now but time may settle later (both halves; the self-applied case at "},
{kind="reference",command='\see',key="app:self-limit"},
{kind="text",decoded=" carries only "},
{kind="paper-tag",command='\ftag',star=true,key="snk:anch-t"},
{kind="text",decoded="). There is no third foot. The third tense is not a foot but the ground the feet stand on: a converter spent into no currency is not slow to read; there is nothing to read, by type. The one thread that escapes both feet — the deontic — escapes them not as a third terminus but onto that ground: it runs to "},
{kind="paper-tag",command='\ftag',star=false,key="src:nd"},
{kind="text",decoded=", and terminating there "},
{kind="style",style="emphasis",children=[{kind="text",decoded="is what out-of-scope means"}]},
{kind="text",decoded=". The record’s instruments run a ladder — persistence, trembling, release, circulation ("},
{kind="paper-tag",command='\ftag',star=false,key="epi:shadow"},
{kind="text",decoded=", "},
{kind="paper-tag",command='\ftag',star=false,key="J:tremble"},
{kind="text",decoded=", "},
{kind="paper-tag",command='\ftag',star=false,key="dyn:pitch"},
{kind="text",decoded=", "},
{kind="paper-tag",command='\ftag',star=false,key="dyn:loop"},
{kind="text",decoded=") — and each rung removes something from the dark and "},
{kind="style",style="emphasis",children=[{kind="text",decoded="nothing from this residue"}]},
{kind="text",decoded=". That is what a well-founded darkness looks like: not a retreating shadow but a fixed complement, the ledger’s, exactly. And one darkness on this ground is "},
{kind="style",style="emphasis",children=[{kind="text",decoded="asymmetric"}]},
{kind="text",decoded=": the bind label is refutable, never verifiable ("},
{kind="reference",command='\zcref',key="deon:test"},
{kind="text",decoded=") — neither foot nor ground but a one-way membrane. Nor is it alone: the will’s identification flags misfit and never certifies honesty; the reservoir is bounded and never excluded; the funded fake settles only in arrears; the broker is detected only against an anchored counterfactual. Every deep warrant in this document is one-sided — falsification-bright, verification-dark — and that is not an accident of method but "},
{kind="paper-tag",command='\ftag',star=false,key="epi:conv"},
{kind="text",decoded=" applied to the theory itself: a posit is readable only where it is spent, and spending happens in the direction of failure. Whether that is the deepest consistency or the most elegant immunization is the one question this document cannot close — and by its own lights, should not be able to. Duty is the thing a life can only ever fail to prove."}
]
"#;
        fs::write(
            root.join(format!("units/corpus/paragraph-{}.toml", &key[..24])),
            format!(
                "schema = 1\n\n[unit]\nid = \"{id}\"\ndocument = \"paper-pilot\"\ncomposition = \"corpus-slot\"\nlanguage = \"en\"\n{body}"
            ),
        )?;
    }
    let original = fs::read_to_string(root.join("units/corpus/paper-readability.toml"))?;
    let anchor = original
        .lines()
        .find(|line| line.starts_with("id = "))
        .unwrap();
    let mut markers = String::new();
    let mut entries = String::new();
    for (id, body) in [
        (
            "block:probe:gateway",
            r#"[unit.documentary-targets]
"part:probe" = "part:probe"

[[unit.blocks]]
kind = "gateway"
key = "part:probe"
title = [{kind="text",decoded="The anchor"}]"#,
        ),
        (
            "block:probe:appendix",
            r#"[unit.documentary-targets]
"app:probe" = "app:probe"

[[unit.blocks]]
kind = "app-block"
key = "app:probe"
title = [{kind="text",decoded="The coupling and the spectrum."}]
children = [{kind="paragraph",runs=[{kind="text",decoded="The derivation graph is acyclic."}]},{kind="paragraph",runs=[{kind="text",decoded="The dynamical graph carries a feedback loop."}]}]"#,
        ),
        (
            "block:probe:display",
            r#"[unit.documentary-targets]
"app:alignment" = "app:alignment"
"eq:op:recess" = "eq:op:recess"

[[unit.blocks]]
kind = "app-block"
key = "app:alignment"
title = [{kind="text",decoded="A display before the first paragraph."}]
children = [
{kind="equation",equation-kind="equation",star=false,rows=[{cells=[{kind="boxed",child={kind="math",source="x",site={path="fixture.tex",start-byte=7,end-byte=8,start-line=1,end-line=1}},site={path="fixture.tex",start-byte=0,end-byte=9,start-line=1,end-line=1}}],site={path="fixture.tex",start-byte=0,end-byte=29,start-line=1,end-line=1},gap="none",suppression="none",label={key="eq:op:recess",owner-row=0,site={path="fixture.tex",start-byte=9,end-byte=29,start-line=1,end-line=1}}}],numbering=[{row=0,kind="automatic",site={path="fixture.tex",start-byte=0,end-byte=29,start-line=1,end-line=1}}],checking=[],site={path="fixture.tex",start-byte=0,end-byte=29,start-line=1,end-line=1}},
{kind="paragraph",runs=[{kind="text",decoded="The first sentence follows the display."}]}
]"#,
        ),
        (
            "block:probe:graded",
            r#"[[unit.blocks]]
kind = "statement"
label = ""
title = [{kind="text",decoded="The directive"}]
grade = "cont-anch"
children = [{kind="paragraph",runs=[{kind="text",decoded="The qualification follows the premise."}]},{kind="paragraph",runs=[{kind="text",decoded="It stays within the statement."}]}]"#,
        ),
        (
            "block:probe:epistemology",
            r#"[unit.documentary-targets]
"epist:sample" = "epist:sample"

[[unit.blocks]]
kind = "epist"
label = "epist:sample"
title = [{kind="text",decoded="Underdetermination over a known palette"}]
ref = "op:recess"
children = [{kind="paragraph",runs=[{kind="text",decoded="A theory meets experience as a whole."}]},{kind="paragraph",runs=[{kind="text",decoded="No experiment tests one hypothesis in isolation."}]}]"#,
        ),
        (
            "result:probe:ordinal",
            r#"[[unit.blocks]]
kind = "result-title-only"
result-kind = "insight"
title = "An ordinal without a destination"
children = [{kind="paragraph",runs=[{kind="text",decoded="Read both premises."}]},{kind="paragraph",runs=[{kind="text",decoded="Keep their order."}]}]"#,
        ),
        (
            "result:probe:graded",
            r#"[[unit.blocks]]
kind = "result-unbacked"
result-kind = "remark"
title = "A qualified inference"
key = "probe:graded"
grade = "feas"
children = [{kind="paragraph",runs=[{kind="text",decoded="The grade qualifies the inference."}]}]"#,
        ),
        (
            "block:probe:statement",
            r#"[[unit.blocks]]
kind = "statement"
label = ""
title = [{kind="text",decoded="Love and wisdom"}]
children = [{kind="paragraph",runs=[{kind="text",decoded="Two virtues."}]}]"#,
        ),
        (
            "block:probe:refrain",
            r#"[[unit.blocks]]
kind = "refrain-body"
companion = false
label = ""
runs = [{kind="text",decoded="What does the premise buy?"}]"#,
        ),
    ] {
        if reduced && id != "block:probe:display" {
            continue;
        }
        let unit = format!(
            r#"schema = 1

[unit]
id = "{id}"
document = "paper-pilot"
composition = "corpus-slot"
language = "en"

{body}
"#
        );
        let mut unit = unit;
        if id == "block:probe:display" {
            // Transfer the existing row label to a bounded fixture display in its own part.
            let file = "documents/paper/parts/partF.tex";
            let path = root.join(file);
            let mut source = fs::read_to_string(&path)?;
            let label = r"\label{eq:op:recess}";
            let inventory = root.join("documents/paper-build/label-mints.tsv");
            let rows = fs::read_to_string(&inventory)?;
            let previous = format!("eq:op:recess\t{file}\n");
            assert_eq!(rows.matches(&previous).count(), 1);
            fs::write(inventory, rows.replace(&previous, ""))?;
            let at = source.find(r"\begin{equation}").unwrap();
            let stop = source[at..].find(r"\end{equation}").unwrap() + at + r"\end{equation}".len();
            assert!(source[at..stop].contains(label));
            let display = format!(r"\boxed{{x}}{label}");
            let evidence = format!("% {display}");
            let after = source.find(r"\end{definition}").unwrap() + r"\end{definition}".len();
            source.insert_str(after, &format!("\n\n% generated: {id}"));
            source.replace_range(at..stop, &evidence);
            let offset = at + evidence.find(r"\boxed{x}").unwrap();
            let line = source[..at].lines().count() + 1;
            for (lo, hi) in [(7, 8), (9, 29), (0, 29)] {
                let start = offset + lo;
                let end = offset + hi;
                unit = unit.replace(
                    &format!(r#"path="fixture.tex",start-byte={lo},end-byte={hi},start-line=1,end-line=1"#),
                    &format!(r#"path="{file}",start-byte={start},end-byte={end},start-line={line},end-line={line}"#),
                );
            }
            fs::write(path, source)?;
            let scope = root.join("units/scopes/partf.toml");
            let mut order = fs::read_to_string(&scope)?;
            let next = order.find("unit = \"subsec:decep:Lrestrict\"").unwrap();
            let at = order[..next].rfind("[[scope.occurrences]]").unwrap();
            order.insert_str(
                at,
                &format!("[[scope.occurrences]]\nunit = \"{id}\"\nrole = \"corpus-slot\"\n\n"),
            );
            fs::write(scope, order)?;
        }
        fs::write(
            root.join(format!("units/corpus/{}.toml", id.replace(':', "-"))),
            unit,
        )?;
        if id == "block:probe:display" {
            continue;
        }
        if id == "block:probe:epistemology" {
            let path = root.join("documents/paper/parts/partF.tex");
            let mut text = fs::read_to_string(&path)?;
            let start = text.find(r"\begin{epist}").unwrap();
            let stop = text.find(r"\end{epist}").unwrap() + r"\end{epist}".len();
            text.replace_range(start..stop, &format!("% generated: {id}"));
            fs::write(path, text)?;
            let scope = root.join("units/scopes/partf.toml");
            let mut order = fs::read_to_string(&scope)?;
            let next = order
                .find("unit = \"subsec:decep:second-prediction\"")
                .unwrap();
            let at = order[..next].rfind("[[scope.occurrences]]").unwrap();
            order.insert_str(
                at,
                &format!("[[scope.occurrences]]\nunit = \"{id}\"\nrole = \"corpus-slot\"\n\n"),
            );
            fs::write(scope, order)?;
            continue;
        }
        writeln!(markers, "% generated: {id}")?;
        writeln!(
            entries,
            "[[scope.occurrences]]\nunit = \"{id}\"\nrole = \"corpus-slot\"\n"
        )?;
    }
    if reduced {
        return Ok(());
    }
    let id = anchor.split('"').nth(1).unwrap();
    for (file, marker, extra) in [
        (
            "documents/paper/parts/partA.tex",
            format!("% generated: {id}"),
            markers,
        ),
        (
            "units/scopes/parta.toml",
            format!("[[scope.occurrences]]\nunit = \"{id}\""),
            entries,
        ),
    ] {
        let path = root.join(file);
        let source = fs::read_to_string(&path)?;
        assert_eq!(source.matches(&marker).count(), 1);
        fs::write(path, source.replace(&marker, &format!("{extra}{marker}")))?;
    }
    Ok(())
}

#[test]
fn table_targets_recover_checked_rows() {
    use super::super::{display::Grid, html, html_recovery, markdown};
    let rows = vec![
        vec!["One".into(), "Two".into()],
        vec!["Red".into(), "Blue".into()],
    ];
    let header = vec!["Name".into(), "Color".into()];
    for (head, body, forge) in [
        (header.clone(), rows.clone(), true),
        (vec![], rows, false),
        (header, vec![vec!["Both".into()]], false),
    ] {
        let grid = Grid::from_slot("ll", &head, &body);
        let node = html::grid(&grid);
        assert!(html_recovery::recover_grid(&node, &grid));
        let mut markup = String::new();
        html::serialize(&node, &mut markup);
        assert!(html_recovery::recover_grid(
            &html_recovery::library_fragment(&markup).unwrap(),
            &grid
        ));
        let tex = super::super::latex::grid(&grid);
        assert!(super::super::latex::recover_grid(&grid, &tex).is_some());
        if !head.is_empty() {
            for rule in [r"\toprule", r"\midrule", r"\bottomrule"] {
                for changed in [tex.replace(rule, ""), tex.replace(rule, &rule.repeat(2))] {
                    assert!(super::super::latex::recover_grid(&grid, &changed).is_none());
                }
            }
        }
        assert_eq!(markdown::grid(&grid).is_some(), forge);
        if let Some(md) = markdown::grid(&grid) {
            assert!(markdown::recover_grid(&grid, &md).is_some());
            assert!(markdown::recover_grid(&grid, &md.replace("Two", "One")).is_none());
        }
    }
}

fn check_table_gap(rows: &[super::super::HtmlGapRow]) {
    use crate::paper::{PaperFault, html_gaps};
    assert!(!rows.iter().any(|row| row.unit == "block:probe:headed"));
    for key in ["block:probe:table", "block:probe:grouped"] {
        let mut found = rows.iter().filter(|row| row.unit == key);
        let row = found.next().unwrap();
        assert!(found.next().is_none());
        assert_eq!(row.inline_kind, "markdown-table");
        assert!(matches!(
            html_gaps::refusal(std::slice::from_ref(row)),
            Err(PaperFault::Release {
                part: "Markdown table gaps",
                ..
            })
        ));
    }
}

fn table_slots()
-> Result<(NativeFixture, super::super::PreparedDocuments), Box<dyn std::error::Error>> {
    let fixture = prefix_fixture()?;
    let root = &fixture.directory.0;
    let support = NativeSupport::from_environment(root).map_err(|error| format!("{error:?}"))?;
    direct_notes(root, false, false)?;
    let prepared = generate_documents(root, &support).map_err(|error| format!("{error:?}"))?;
    Ok((fixture, prepared))
}

#[test]
fn support_required_086b_production_html_tables() -> Result<(), Box<dyn std::error::Error>> {
    let (_fixture, prepared) = table_slots()?;
    check_table_gap(prepared.html_gap_rows());
    let artifact = prepared
        .artifacts()
        .iter()
        .find(|a| a.path().ends_with("/explainer-pilot/en.html"))
        .unwrap();
    let source = std::str::from_utf8(artifact.bytes())?;
    assert_eq!(source.matches("<table>").count(), 3);
    assert_eq!(source.matches(r#"scope="rowgroup""#).count(), 2);
    let css = super::super::html::TABLE_LAYOUT_CSS;
    assert_eq!(source.matches(css).count(), 1);
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../registry/markdown-inline-styles/candidates/086b/table-slots.html");
    let original = source
        .replace(" tabindex=\"0\" aria-label=\"Scrollable table\"", "")
        .replace(".table-scroll:focus-visible{outline:3px solid #a34500}", "");
    assert_eq!(fs::read_to_string(path)?, original);
    Ok(())
}

#[test]
fn table_style_recovery_rejects_missing_or_changed_width() {
    use super::super::{html::TABLE_LAYOUT_CSS, html_recovery::table_style};
    assert!(table_style(Some(TABLE_LAYOUT_CSS)));
    assert!(!table_style(None));
    let changed = TABLE_LAYOUT_CSS.replace("min-width:6em", "min-width:8em");
    assert!(!table_style(Some(&changed)));
}

#[test]
fn support_required_089_table_focus_recovery() {
    use super::super::{display::Grid, html, html_recovery};
    let header = ["Name".into(), "Meaning".into()];
    let grid = Grid::from_slot("ll", &header, &[]);
    let mut source = String::new();
    html::serialize(&html::grid(&grid), &mut source);
    for changed in [
        source.replace(" tabindex=\"0\"", ""),
        source.replace("Scrollable table", "Other"),
    ] {
        let node = html_recovery::library_fragment(&changed).unwrap();
        assert!(!html_recovery::recover_grid(&node, &grid));
    }
}

#[test]
fn support_required_documents_recovery_html_only_table() -> Result<(), Box<dyn std::error::Error>> {
    let (fixture, prepared) = table_slots()?;
    let output = fixture.directory.0.join("recovery");
    fs::create_dir_all(&output)?;
    fs::write(output.join("markdown-recovery.json"), "stale")?;
    crate::paper::write_slot_recovery(&output, |medium| {
        prepared.corpus_slot_recovery_export(
            medium,
            "documents/paper/explainer/explainer.tex",
            1,
            1,
            "block:probe:table",
        )
    })?;
    assert!(output.join("html-recovery.json").is_file());
    assert!(!output.join("markdown-recovery.json").exists());
    Ok(())
}

fn check_table_transfer(root: &Path, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    use ftoo_manifest::corpus::{admit_slot, check_transfer, import_source};
    let file = "units/corpus/probe-table.toml";
    let draft = crate::units::corpus::parse_slot(&crate::UnitSource {
        file: file.into(),
        bytes: fs::read(root.join(file))?,
    })
    .unwrap();
    let slot = admit_slot(draft, file, |_, _, _| false).unwrap();
    let path = "documents/paper/explainer/explainer.tex";
    let source = import_source(path, bytes, crate::hex(&sha2::Sha256::digest(bytes)), &[]).unwrap();
    let lines = std::str::from_utf8(bytes)?.lines().count();
    check_transfer(&slot, &source, path, bytes, 1, lines).unwrap();
    let swapped = std::str::from_utf8(bytes)?.replace("Third & Fourth", "Fourth & Third");
    assert_ne!(swapped.as_bytes(), bytes);
    let changed = import_source(
        path,
        swapped.as_bytes(),
        crate::hex(&sha2::Sha256::digest(swapped.as_bytes())),
        &[],
    )
    .unwrap();
    assert!(check_transfer(&slot, &changed, path, swapped.as_bytes(), 1, lines).is_err());
    check_grouped_transfer(root, path);
    Ok(())
}

#[test]
fn same_cells_different_header() {
    use ftoo_manifest::corpus::{admit_slot, check_transfer, import_source};
    let file = "units/corpus/probe-table.toml";
    let path = "documents/paper/explainer/explainer.tex";
    let parse = |text: &str| {
        let draft = crate::units::corpus::parse_slot(&crate::UnitSource {
            file: file.into(),
            bytes: text.as_bytes().to_vec(),
        })
        .unwrap();
        admit_slot(draft, file, |_, _, _| false).unwrap()
    };
    let base = r#"schema = 1

[unit]
id = "block:probe:table"
document = "explainer-pilot"
composition = "corpus-slot"
language = "en"

[[unit.blocks]]
kind = "table"
columns = "lr"
rows = [["First","Second"],["Third","Fourth"]]"#;
    let slot = parse(base);
    let headed = parse(
        &base
            .replace("kind = \"table\"", "kind = \"structured-table\"")
            .replace(
                r#"rows = [["First","Second"],"#,
                "header = [\"First\",\"Second\"]\nrows = [",
            ),
    );
    let ruled = r"\begin{tabular}{lr}
\toprule
First & Second \\
\midrule
Third & Fourth \\
\bottomrule
\end{tabular}
";
    let bytes = ruled.as_bytes();
    let digest = crate::hex(&sha2::Sha256::digest(bytes));
    let imported = import_source(path, bytes, digest, &[]).unwrap();
    assert!(check_transfer(&slot, &imported, path, bytes, 1, ruled.lines().count()).is_err());
    check_transfer(&headed, &imported, path, bytes, 1, ruled.lines().count()).unwrap();
}

fn check_grouped_transfer(root: &Path, path: &str) {
    use ftoo_manifest::corpus::{admit_slot, check_transfer, import_source};
    let grouped = "units/corpus/probe-grouped.toml";
    let raw = fs::read_to_string(root.join(grouped)).unwrap();
    let parse = |text: &str| {
        crate::units::corpus::parse_slot(&crate::UnitSource {
            file: grouped.into(),
            bytes: text.as_bytes().to_vec(),
        })
    };
    assert!(parse(&raw.replace(r#"["Warm","Cool"]"#, "[]")).is_err());
    let checked = admit_slot(parse(&raw).unwrap(), grouped, |_, _, _| false).unwrap();
    let tex = r"\begin{tabular}{lr}
\toprule
Warm & Cool \\
\midrule
\multicolumn{2}{l}{Morning} \\
Orange & Green \\
\multicolumn{2}{l}{Evening} \\
Gold & Indigo \\
\bottomrule
\end{tabular}
";
    let accepts = |body: &str| {
        let bytes = body.as_bytes();
        let digest = crate::hex(&sha2::Sha256::digest(bytes));
        let imported = import_source(path, bytes, digest, &[]).unwrap();
        check_transfer(&checked, &imported, path, bytes, 1, body.lines().count()).is_ok()
    };
    assert!(accepts(tex));
    for changed in [
        tex.replace(r"\midrule", ""),
        tex.replace(r"\multicolumn{2}", r"\multicolumn{1}"),
        tex.replace("Morning", "Later")
            .replace("Evening", "Morning")
            .replace("Later", "Evening"),
    ] {
        assert!(!accepts(&changed));
    }
}

fn direct_notes(root: &Path, probes: bool, rich: bool) -> Result<(), Box<dyn std::error::Error>> {
    use std::fmt::Write as _;
    let path = root.join("documents/paper/explainer/explainer.tex");
    let text = fs::read_to_string(&path)?;
    let scope = root.join("units/scopes/explainer.toml");
    let mut order = fs::read_to_string(&scope)?;
    let mut markers = String::new();
    let mut entries = String::new();
    for (name, body) in [
        (
            "list",
            r#"kind = "itemize"
items = [
{children=[{kind="paragraph",runs=[{kind="style",style="strong",children=[{kind="text",decoded="Ambivalence"}]},{kind="text",decoded=": real stake, but the components cancel."}]},{kind="paragraph",runs=[{kind="text",decoded="Keep the standing balance apart from each event."}]}]},
{runs=[{kind="style",style="strong",children=[{kind="text",decoded="Felt-zero"}]},{kind="text",decoded=": you do not feel the tie, but it exists."}]},
{runs=[{kind="style",style="strong",children=[{kind="text",decoded="The seal"}]},{kind="text",decoded=": no co-movement. This is the only true wall."}]},
]"#,
        ),
        (
            "links",
            r#"kind = "formal-note"
layout = ["stretch=2em","wholewords"]
runs = [{kind="text",decoded="First "},{kind="paper-tag",command='\ptg',star=true,key="pr:agg"},{kind="text",decoded=". Compare "},{kind="paper-tag",command='\ptg',star=false,key="pr:agg"},{kind="text",decoded=" with "},{kind="companion-reference",command='\papercref',star=false,key="sec:generators"},{kind="text",decoded=". Return to "},{kind="paper-tag",command='\ptg',star=false,key="pr:agg"},{kind="text",decoded="."}]"#,
        ),
        (
            "table",
            r#"kind = "table"
columns = "lr"
rows = [["First","Second"],["Third","Fourth"]]"#,
        ),
        (
            "grouped",
            r#"kind = "structured-table"
columns = "lr"
rows = [["Morning"],["Orange","Green"],["Evening"],["Gold","Indigo"]]
header = ["Warm","Cool"]"#,
        ),
        (
            "headed",
            r#"kind = "structured-table"
columns = "lr"
rows = [["Scarlet","Violet"],["Olive","Black"]]
header = ["Warm","Cool"]"#,
        ),
        (
            "note",
            r#"kind = "formal-note"
layout = ["stretch=2em","wholewords"]
runs = [{kind="text",decoded="This conclusion uses the stated premise."}]"#,
        ),
        (
            "body",
            r#"kind = "refrain-body"
companion = true
label = ""
runs = [{kind="text",decoded="What does the premise buy?"}]"#,
        ),
    ] {
        if (matches!(name, "list" | "links") && !probes)
            || (matches!(name, "table" | "headed" | "grouped") && probes)
        {
            continue;
        }
        let body = if name == "links" && rich {
            body.replace(
                r#"command='\papercref',star=false,key="sec:generators""#,
                r#"command='\psee',star=false,key="sec:generators"},{kind="text",decoded=" and "},{kind="companion-reference",command='\papertitlecref',star=true,key="sec:generators""#,
            )
        } else {
            body.to_owned()
        };
        let id = format!("block:probe:{name}");
        let unit = format!(
            r#"schema = 1

[unit]
id = "{id}"
document = "explainer-pilot"
composition = "corpus-slot"
language = "en"

[[unit.blocks]]
{body}
"#
        );
        fs::write(root.join(format!("units/corpus/probe-{name}.toml")), unit)?;
        writeln!(markers, "% generated: {id}")?;
        writeln!(
            entries,
            "[[scope.occurrences]]\nunit = \"{id}\"\nrole = \"corpus-slot\"\n"
        )?;
    }
    let marker = "% generated: sec:explainer:plain\n";
    fs::write(path, text.replace(marker, &format!("{marker}{markers}")))?;
    let at = order.find("unit = \"sec:explainer:plain\"").unwrap();
    let after = order[at..].find("[[scope.occurrences]]").unwrap() + at;
    order.insert_str(after, &entries);
    fs::write(scope, order)?;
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
    // Each screen writer emits the eight words together in one paragraph.
    let paragraph = |text: &str| {
        let mut lines = text
            .lines()
            .filter(|line| line.contains("eight welded words"));
        let line = lines.next().unwrap();
        assert!(lines.next().is_none());
        line.split("<p>")
            .find(|body| body.contains("eight welded words"))
            .unwrap()
            .split("</p>")
            .next()
            .unwrap()
            .to_owned()
    };
    let labelled = paragraph(labelled);
    let plain = paragraph(plain);
    let html = paragraph(html);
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
                    effects: Vec::new(),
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
            super::super::equation::DisplayParent::TopLevel,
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
                effects: Vec::new(),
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
    use super::super::plan::ContainerKind;
    use super::super::plan::Inline;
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
            effects: Vec::new(),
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
        super::super::equation::DisplayParent::TopLevel,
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
        effects: Vec::new(),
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
    Ok(())
}

#[test]
#[allow(clippy::too_many_lines)] // Exercise the real prefix through planning and every writer in one support context.
fn support_required_formal_note_layout_and_gateway_navigation_recover()
-> Result<(), Box<dyn std::error::Error>> {
    prefix_planning(false)
}

#[allow(clippy::too_many_lines)] // Reuse the checked paper context for both native and authored fixtures.
pub(super) fn prefix_planning(native_display: bool) -> Result<(), Box<dyn std::error::Error>> {
    use super::super::{corpus, html, html_recovery, input, markdown, plan, registry};
    use ftoo_manifest::corpus::{
        ResultChild, SeriesFamily, SeriesItem, SlotBlock, SlotDraft, SlotPaperMint, SlotRun,
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let support = NativeSupport::from_environment(&root).map_err(|error| format!("{error:?}"))?;
    let projection = fs::read(root.join("generated/manifest.json"))?;
    let loaded = ftoo_manifest::load_projection(&projection)?;
    let book = loaded.addressing().unwrap();
    let declaration = crate::UnitSource {
        file: "units/documents.toml".into(),
        bytes: input::read(&root, "units/documents.toml")?,
    };
    let mut statements =
        input::sources(&root, &input::discover(&root, "units/statements", false)?)?;
    let pow = statements
        .iter_mut()
        .find(|source| source.file == "units/statements/econ-pow.toml")
        .unwrap();
    pow.bytes = std::str::from_utf8(&pow.bytes)?
        .replace(
            "@textcite{",
            "@see{sec:generators} and @zcref{B:salience}. @textcite{",
        )
        .into_bytes();
    let corpus = crate::load_unit_sources(declaration.clone(), statements.clone()).unwrap();
    let markdown = crate::load_markdown_files(&root).unwrap();
    let joint = ftoo_manifest::collect_joint_mints(&corpus, &markdown).unwrap();
    let registry_joint = joint
        .clone()
        .with_paper_mints(
            registry::paper_mint_rows(&input::read(&root, registry::PAPER_MINTS)?).unwrap(),
        )
        .unwrap();
    let book = book
        .with_documentary(
            &registry_joint,
            registry::load(&registry::read(&root).unwrap()).unwrap(),
        )
        .unwrap();
    let resolved = crate::units::checked_resolution(&root, &declaration, &corpus, &book).unwrap();
    let integrated =
        ftoo_manifest::integrate_joint_labels(&resolved, &joint.strict_units()).unwrap();
    let welded = ftoo_manifest::weld_units(&integrated).unwrap();
    let sources = input::sources(&root, &input::discover(&root, "units/skeletons", false)?)?;
    let displays = input::sources(&root, &input::discover(&root, "units/displays", true)?)?;
    let (drafts, display_drafts) = input::assembly_sources(&sources, &displays)?;
    let (metadata, owners) = super::super::metadata(&statements);
    let document_sites = super::super::document_sites(&corpus);
    let (slots, _) = super::super::corpus::load(&root, &corpus)?;
    let skeletons = ftoo_manifest::check_skeletons_with_slots(
        &corpus,
        &drafts,
        &metadata,
        &owners,
        &document_sites,
        &slots,
    )
    .unwrap();
    let displays = ftoo_manifest::check_displays(&display_drafts, &skeletons, &welded).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let bibliography = fs::read_to_string(root.join("documents/paper/references.bib"))?;
    let paper_lookup = registry::CheckedPaperLookup::check(&root)?;
    let paper_documents = crate::units::toml::paper_contexts(&declaration)
        .unwrap()
        .into_keys()
        .collect();

    let mut inputs = paper_lookup.inputs().clone();
    inputs.insert(
        "documents/paper-build/templates.toml".into(),
        fs::read(root.join("documents/paper-build/templates.toml"))?,
    );
    let selected = crate::units::toml::selected_targets(&declaration).unwrap();
    let scopes = input::sources(&root, &input::discover(&root, "units/scopes", false)?)?;
    let inclusions = input::composition_with_slots(&root, &declaration, &scopes, &drafts, &slots)?;
    let known: Vec<_> = registry_joint.mints().keys().map(String::as_str).collect();
    let readability = fs::read_to_string(root.join("units/corpus/paper-readability.toml"))?;
    let id = readability
        .lines()
        .find_map(|line| line.strip_prefix("id = \"")?.strip_suffix('"'))
        .unwrap();
    let prose = |value: &str| vec![SlotRun::Text(value.into())];
    let child = |value: &str| ResultChild::Paragraph(prose(value));
    let series = |children| SlotBlock::SeriesList {
        items: vec![SeriesItem {
            family: SeriesFamily::Theorem,
            key: "T:sample".into(),
            title: prose("Sample"),
            children,
        }],
    };
    let source =
        b"\\appblock{app:display}{Display heading.}\n\\begin{equation}x\\end{equation}\nFollowing.";
    let imported = ftoo_manifest::corpus::import_source(
        "documents/paper/parts/appendices.tex",
        source,
        crate::hex(&sha2::Sha256::digest(source)),
        &[],
    )
    .unwrap();
    let ftoo_manifest::corpus::BlockFields::Equation { draft } =
        &imported.blocks[0].children[0].fields
    else {
        unreachable!()
    };
    let cases = [
        (
            SlotBlock::AppBlock {
                key: "app:display".into(),
                title: prose("Display heading."),
                children: vec![ResultChild::Equation(draft.clone()), child("Following.")],
            },
            "Display heading.",
            "Following.",
        ),
        (
            series(vec![
                child("Before."),
                ResultChild::Equation(draft.clone()),
                child("After."),
            ]),
            "Sample",
            "After.",
        ),
        (
            series(vec![child("Before."), child("After.")]),
            "Sample",
            "After.",
        ),
        (
            SlotBlock::AppBlock {
                key: "app:sample".into(),
                title: prose("Sample heading."),
                children: vec![child("Run in."), child("Second body.")],
            },
            "Sample heading.",
            "Run in.",
        ),
        (
            SlotBlock::Gateway {
                key: "part:gw:anchor".into(),
                title: prose("Sample gateway"),
            },
            "Sample gateway",
            "Sample gateway",
        ),
        (
            SlotBlock::RefrainBody {
                companion: false,
                label: String::new(),
                runs: prose("Sample refrain."),
            },
            "Sample refrain.",
            "Sample refrain.",
        ),
    ];
    crate::notation::with_preparation(None, &catalogue, |notation| -> Result<(), DocumentError> {
        if native_display {
            use super::super::equation::{DisplayParent, html_admitted, markdown_admitted};
            let path = "documents/paper/parts/front.tex";
            let original = std::str::from_utf8(&inputs[path]).unwrap();
            let start = original.find(r"\boxed{\text{no equating state}").unwrap();
            let start = original[..start].rfind(r"\begin{equation}").unwrap();
            let checked = ftoo_manifest::corpus::EquationContainer::from_display_source(
                path,
                original,
                start,
                &mut |source| {
                    super::super::equation::parse_display_leaf(
                        source,
                        DisplayParent::TopLevel,
                        notation,
                        &paper_lookup,
                    )
                },
            )
            .unwrap();
            let owner = slots[id].source();
            let draft = SlotDraft {
                schema: 1,
                id: id.into(),
                document: "paper-pilot".into(),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint: None,
                handle_mints: vec![],
                equation_mints: vec![],
                blocks: vec![SlotBlock::Equation {
                    draft: checked.display_draft(),
                }],
            };
            let native = ftoo_manifest::corpus::admit_slot_with_equations(
                draft,
                owner,
                |_, _, _| false,
                &mut |leaf| {
                    ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                        .map(|p| p.draft().clone())
                        .map_err(|error| format!("{error:?}"))
                },
            )
            .unwrap();
            let mut active = slots.clone();
            active.insert(id.to_string(), native);
            let mut relocated = inputs.clone();
            let marker = format!("% generated: {id}");
            for (file, bytes) in &mut relocated {
                if file.starts_with("documents/paper/parts/") {
                    let mut converted = std::str::from_utf8(bytes).unwrap().to_owned();
                    if file == path {
                        converted.replace_range(start..checked.site().end_byte, &marker);
                        converted.insert_str(0, "% shifted native ownership\n");
                    } else if converted.contains(&marker) {
                        converted = converted.replace(&marker, "% moved paragraph");
                    }
                    *bytes = converted.into_bytes();
                }
            }
            for (shifted, source) in [(false, &inputs), (true, &relocated)] {
                let built = plan::build_with_slots(
                    &skeletons,
                    &active,
                    &welded,
                    notation,
                    &metadata,
                    &displays,
                    &bibliography,
                    Some(&paper_lookup),
                    source,
                    &paper_documents,
                )?;
                let planned = built
                    .iter()
                    .flat_map(|doc| &doc.blocks)
                    .find_map(|block| match &block.plain {
                        Some(plan::PlainBlock::Equation(eq)) if block.unit == id => Some(eq),
                        _ => None,
                    })
                    .expect("checked native equation");
                assert!(
                    markdown_admitted(planned, DisplayParent::TopLevel),
                    "shifted={} {}",
                    shifted,
                    super::super::equation::render_markdown(planned)
                );
                assert!(html_admitted(planned, DisplayParent::TopLevel));
            }
            return Ok(());
        }
        for (block, heading, body) in cases {
            // Keep the gateway counter bounded by replacing its first owner.
            let mut slots = slots.clone();
            let mut inclusions = inclusions.clone();
            let gateway = matches!(&block, SlotBlock::Gateway { .. });
            let id = if gateway { "block:gateway:anchor" } else { id };
            let position = inclusions.iter_mut().find(|row| row.unit == id).unwrap();
            if !gateway {
                position.unit = "block:probe:gateway".into();
                position.fragment = input::fragment_path("paper-pilot", &position.unit);
            }
            let probe_id = position.unit.clone();
            let owner = slots[id].source().to_owned();
            let site = input::site(&owner);
            let mint = |key: &str| SlotPaperMint {
                selector: key.into(),
                key: key.into(),
                declaration: site.clone(),
                placement: site.clone(),
            };
            let paper_mint = match &block {
                SlotBlock::AppBlock { key, .. } | SlotBlock::Gateway { key, .. } => Some(mint(key)),
                _ => None,
            };
            let handle_mints = if matches!(block, SlotBlock::SeriesList { .. }) {
                vec![mint("T:sample")]
            } else {
                vec![]
            };
            let draft = SlotDraft {
                schema: 1,
                id: probe_id.clone(),
                document: "paper-pilot".into(),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint,
                handle_mints,
                equation_mints: Vec::new(),
                blocks: vec![block],
            };
            if matches!(draft.blocks[0], SlotBlock::RefrainBody { .. }) {
                let mut invalid = draft.clone();
                invalid.document = "explainer-pilot".into();
                assert!(
                    ftoo_manifest::corpus::admit_slot(invalid, &owner, |_, _, _| false).is_err()
                );
                let mut invalid = draft.clone();
                let SlotBlock::RefrainBody { label, .. } = &mut invalid.blocks[0] else {
                    unreachable!()
                };
                *label = "unexpected".into();
                assert!(
                    ftoo_manifest::corpus::admit_slot(invalid, &owner, |_, _, _| false).is_err()
                );
            }
            let checked = ftoo_manifest::corpus::admit_slot_with_equations(
                draft,
                &owner,
                |_, _, _| false,
                &mut |leaf| {
                    ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                        .map(|parsed| parsed.draft().clone())
                        .map_err(|error| format!("{error:?}"))
                },
            )
            .unwrap();
            slots.insert(id.into(), checked);
            let mut plans = plan::build_with_slots(
                &skeletons,
                &slots,
                &welded,
                notation,
                &metadata,
                &displays,
                &bibliography,
                Some(&paper_lookup),
                &inputs,
                &paper_documents,
            )?;
            plans.retain(|p| p.document == "paper-pilot");
            let title = plans[0].blocks[0].unit.clone();
            plans[0].blocks.retain(|block| {
                block.unit == title
                    || block.unit == probe_id
                    || heading == "Sample" && block.unit == "sec:econ:pow"
            });
            if heading == "Sample heading." {
                formal_note_shape_control(&mut plans[0], &probe_id);
            }
            let plan = &plans[0];
            let slot = &slots[id];
            let entry = plan.blocks.iter().find(|b| b.unit == slot.id()).unwrap();
            let tex = corpus::fragment(slot, std::slice::from_ref(entry))?;
            assert!(tex.contains(heading), "{tex}");
            let tex = if matches!(
                slot.blocks(),
                [SlotBlock::AppBlock { .. } | SlotBlock::Gateway { .. }]
            ) {
                tex.as_str()
            } else {
                tex.trim_end()
            };
            assert!(plan::recover_plain_latex(tex, entry).is_some(), "{tex}");
            let latex = super::super::latex::render(plan);
            assert!(latex.contains(tex), "{heading}");
            if heading == "Sample refrain." {
                assert!(tex.contains(r"\refrain{}{Sample refrain.}"));
            }
            let wrong = tex.replace(body, "Corrupted.");
            assert!(plan::recover_plain_latex(&wrong, entry).is_none());
            if tex.contains(r"\begin{equation}") {
                assert!(plan::check_excerpt_shape(plan, &entry.site).is_err());
                if heading == "Display heading." {
                    appendix_shape_control(&mut plans[0], &probe_id);
                }
                continue;
            }
            plan::plan_screens_with_slots(
                &mut plans,
                &selected,
                &book,
                &skeletons,
                &document_sites,
                &inclusions,
                &slots,
                &inputs,
                registry_joint.mints(),
                Some(&paper_lookup),
            )?;
            let plan = plans.iter().find(|p| p.document == "paper-pilot").unwrap();
            let md = markdown::render(plan);
            if heading == "Sample gateway" {
                assert!(md.contains("# Gateway I: Sample gateway"));
            }
            assert!(plan::slot_markdown_text(plan, slot, &md)?.contains(body));
            assert!(plan::slot_markdown_text(plan, slot, &md.replace(body, "Corrupted.")).is_err());
            let (page, prepared) =
                html::render_with_prepared(plan, &support, &known, Some(notation))?;
            let recover = |bytes: &str| {
                let tree = html_recovery::parse_slots(plan, bytes)?;
                html_recovery::recover_slot(plan, slot, &tree, &prepared)
            };
            if heading == "Sample" {
                let econ = slots.values().find(|slot| matches!(slot.blocks(), [SlotBlock::Use { unit, role }] if unit == "sec:econ:pow" && role == "econ")).unwrap();
                let block = plan
                    .blocks
                    .iter()
                    .find(|block| block.unit == "sec:econ:pow")
                    .unwrap();
                let fragment = corpus::fragment(econ, std::slice::from_ref(block))?;
                assert!(
                    fragment.contains(r"\see{sec:generators} and \zcref{B:salience}"),
                    "{fragment}"
                );
                let words = plan::slot_markdown_text(plan, econ, &md)?;
                assert!(words.contains("→ §0 and B4"), "{words}");
                assert!(
                    html_recovery::slot_html_text(plan, econ, &page, &prepared)?
                        .contains("→ §0 and B4")
                );
                for (before, after) in [("→ ", ""), ("B4", "B7")] {
                    assert!(
                        plan::slot_markdown_text(plan, econ, &md.replace(before, after)).is_err()
                    );
                    assert!(
                        html_recovery::slot_html_text(
                            plan,
                            econ,
                            &page.replace(before, after),
                            &prepared
                        )
                        .is_err()
                    );
                }
            }
            assert!(recover(&page)?.contains(body));
            assert!(recover(&page.replace(body, "Corrupted.")).is_err());
        }
        Ok(())
    })?;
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
        effects: Vec::new(),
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

fn appendix_shape_control(plan: &mut super::super::plan::DocumentPlan, id: &str) {
    use super::super::equation::{EquationNodePlan, ResultChildPlan};
    use super::super::plan::{PlainBlock, check_excerpt_shape};
    let position = plan
        .blocks
        .iter()
        .position(|block| block.unit == id)
        .unwrap();
    let site = plan.blocks[position].site.clone();
    let display = |plan: &mut super::super::plan::DocumentPlan, boxed| {
        let Some(PlainBlock::SeriesList { items }) = &mut plan.blocks[position].plain else {
            unreachable!()
        };
        let ResultChildPlan::Equation(eq) = &mut items[0].children[0] else {
            unreachable!()
        };
        if boxed {
            eq.rows[0].number = Some("18.1".into());
            eq.rows[0].fragment = Some("equation-eq-op-recess".into());
            let cell = &mut eq.rows[0].cells[0];
            *cell = EquationNodePlan::Boxed {
                child: Box::new(cell.clone()),
                site: eq.site.clone(),
            };
        } else {
            eq.rows[0].label = None;
            eq.rows[0].fragment = None;
        }
    };
    display(plan, true);
    check_excerpt_shape(plan, &site).unwrap();
    display(plan, false);
    assert!(check_excerpt_shape(plan, &site).is_err());
}

fn formal_note_shape_control(plan: &mut super::super::plan::DocumentPlan, id: &str) {
    use super::super::plan::{Inline, PlainBlock, check_excerpt_shape};
    let position = plan
        .blocks
        .iter()
        .position(|block| block.unit == id)
        .unwrap();
    let block = &mut plan.blocks[position];
    let original = block.plain.replace(PlainBlock::FormalNote {
        layout: Vec::new(),
        lead: String::new(),
    });
    let outer = block.site.clone();
    let site = outer.child("runs").child("1");
    let runs = std::mem::replace(
        &mut block.runs,
        vec![
            Inline::Text("Read ".into()),
            Inline::See {
                label: "sec:generators".into(),
                source_command: Some(r"\papercref".into()),
                locator: "§0".into(),
                owner: "paper-pilot".into(),
                language: "en".into(),
                fragment: "generators".into(),
                site: site.clone(),
            },
        ],
    );
    check_excerpt_shape(plan, &outer).unwrap();
    let Inline::See { source_command, .. } = &mut plan.blocks[position].runs[1] else {
        unreachable!()
    };
    *source_command = Some(r"\psee*".into());
    let refused = check_excerpt_shape(plan, &outer).unwrap_err();
    assert!(format!("{refused:?}").contains(&format!("{site:?}")));
    plan.blocks[position].plain = original;
    plan.blocks[position].runs = runs;
}
