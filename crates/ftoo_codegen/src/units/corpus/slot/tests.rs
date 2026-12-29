use super::*;
use crate::units::corpus::digest;
use ftoo_manifest::corpus::{
    SlotFault, admit_slot, admitted_intervals, check_transfer, import_source,
};
use std::{fs, path::Path};

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixture() -> String {
    fs::read_to_string(root().join("units/fixtures/explainer-plain.toml")).unwrap()
}

fn inherited_source() -> Vec<u8> {
    fs::read(root().join("units/fixtures/explainer-prefix-source.tex")).unwrap()
}

fn parsed(text: &str) -> Result<ftoo_manifest::corpus::SlotDraft, String> {
    parse_slot(&UnitSource {
        file: "units/fixtures/explainer-plain.toml".into(),
        bytes: text.as_bytes().to_vec(),
    })
    .map_err(|error| error.to_string())
}

fn equation_fixture() -> String {
    let site =
        r#"{ path = "fixture.tex", start-byte = 0, end-byte = 8, start-line = 1, end-line = 1 }"#;
    let leaf = format!(r#"{{ kind = "math", source = "x+1", site = {site} }}"#);
    let row =
        format!(r#"{{ cells = [{leaf}], site = {site}, gap = "none", suppression = "none" }}"#);
    let event = format!(r#"{{ row = 0, kind = "automatic", site = {site} }}"#);
    format!(
        r#"schema = 1
[unit]
id = "sec:corpus:{}"
document = "paper-pilot"
composition = "corpus-slot"
language = "en"
blocks = [{{ kind = "equation", equation-kind = "equation", star = false, rows = [{row}], numbering = [{event}], checking = [], site = {site} }}]
"#,
        "a".repeat(64)
    )
}

#[test]
fn itemize_legacy_and_ordered_paragraphs_are_exclusive() {
    let source = r#"schema = 1
[unit]
id = "block:itemize:sample"
document = "explainer-pilot"
composition = "corpus-slot"
language = "en"
[[unit.blocks]]
kind = "itemize"
items = [{ runs = [{kind = "text", decoded = "Body."}] }]
"#;
    let nested = source
        .replace("runs = [{", "children = [{kind = \"paragraph\", runs = [{")
        .replace("}] }]", "}] }] }]");
    assert_eq!(parsed(source).unwrap(), parsed(&nested).unwrap());
    assert!(parsed(&source.replace("runs =", "children = [], runs =")).is_err());
    assert!(parsed(&nested.replace("paragraph", "equation")).is_err());
}

#[test]
fn series_declarations_are_placed_per_item() {
    use ftoo_manifest::corpus::{SlotBlock, admit_slot};
    let text = r#"schema = 1
[unit]
id = "block:series:sample"
document = "paper-pilot"
composition = "corpus-slot"
language = "en"
[unit.documentary-targets]
"B:one" = "B:one"
"R:two" = "R:two"
[[unit.blocks]]
kind = "series-list"
items = [
{ family = "bitem", key = "B:one", title = [{kind = "text", decoded = "One"}], children = [{kind = "paragraph", runs = [{kind = "text", decoded = "Same."}]}] },
{ family = "ritem", key = "R:two", title = [{kind = "text", decoded = "Two"}], children = [{kind = "paragraph", runs = [{kind = "text", decoded = "Same."}]}] },
]
"#;
    let slot = parsed(text).unwrap();
    let file = slot.handle_mints[0].placement.file.clone();
    assert_eq!(slot.handle_mints.len(), 2);
    assert_ne!(
        slot.handle_mints[0].placement,
        slot.handle_mints[1].placement
    );
    let admit = |draft| admit_slot(draft, &file, |_, _, _| false);
    assert!(admit(slot.clone()).is_ok());
    let mut changed = slot.clone();
    let [SlotBlock::SeriesList { items }] = changed.blocks.as_mut_slice() else {
        panic!("series list")
    };
    for run in [
        ftoo_manifest::corpus::SlotRun::VisibleHandle {
            key: "B:other".into(),
        },
        ftoo_manifest::corpus::SlotRun::Virtue {
            word: "wonder".into(),
            companion: false,
        },
    ] {
        let mut invalid = slot.clone();
        let [SlotBlock::SeriesList { items }] = invalid.blocks.as_mut_slice() else {
            panic!("series list")
        };
        items[0].children = vec![ResultChild::Paragraph(vec![run])];
        assert!(admit(invalid).is_err());
    }
    let path = "documents/paper/parts/partG.tex";
    let bytes = b"\\begin{serieslist}\n  \\bitem{B:one}{One} Same.\n  \\ritem{R:two}{Two} Same.\n\\end{serieslist}\n";
    let source = import_source(path, bytes, digest(bytes), &[]).unwrap();
    check_transfer(&admit(slot.clone()).unwrap(), &source, path, bytes, 1, 4).unwrap();
    items.swap(0, 1);
    assert!(admit(changed).is_err());
    assert!(parsed(&text.replace("ritem", "unknown")).is_err());
    assert!(admit(parsed(&text.replace("ritem", "witem")).unwrap()).is_err());
    assert!(parsed(&text.replace("R:two", "B:one")).is_err());
}

#[test]
fn equation_documentary_mint_is_optional_and_exact() {
    let site =
        r#"{ path = "fixture.tex", start-byte = 0, end-byte = 8, start-line = 1, end-line = 1 }"#;
    let labeled = equation_fixture().replace(
        "suppression = \"none\"",
        &format!("suppression = \"none\", label = {{ key = \"eq:fixture\", owner-row = 0, site = {site} }}"),
    );
    assert_eq!(parsed(&labeled).unwrap().equation_mints, Vec::new());
    let declared =
        format!("{labeled}[unit.documentary-targets]\n\"eq:fixture\" = \"eq:fixture\"\n");
    let draft = parsed(&declared).unwrap();
    assert_eq!(draft.equation_mints.len(), 1);
    assert_eq!(draft.equation_mints[0].key, "eq:fixture");
    assert!(parsed(&declared.replace("= \"eq:fixture\"\n", "= \"eq:wrong\"\n")).is_err());
    assert!(parsed(&declared.replace("\"eq:fixture\" =", "\"eq:other\" =")).is_err());
}

#[test]
fn fixed_equation_fields_refuse_alignment_and_unknown_fields() {
    let source = equation_fixture();
    let draft = parsed(&source).unwrap();
    assert!(matches!(
        draft.blocks.as_slice(),
        [SlotBlock::Equation { .. }]
    ));
    assert!(parsed(&source.replace("source = \"x+1\"", "source = \"x&y\"")).is_err());
    assert!(parsed(&source.replace("source = \"x+1\"", r#"source = "x\\\\y""#)).is_err());
    assert!(parsed(&source.replace("source = \"x+1\"", "source = \"x+1\", extra = 1")).is_err());
    let leaf = source
        .split("cells = [")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    assert!(
        parsed(&source.replace(
            &format!("cells = [{leaf}]"),
            &format!("cells = [{}]", vec![leaf; 17].join(", "))
        ))
        .is_err()
    );
    assert!(parsed(&source.replace("gap = \"none\"", "gap = \"5pt\"")).is_err());
    assert!(parsed(&source.replace("suppression = \"none\"", "suppression = \"notag\", label = { key = \"eq:x\", owner-row = 0, site = { path = \"fixture.tex\", start-byte = 0, end-byte = 8, start-line = 1, end-line = 1 } }")).is_err());
}

#[test]
fn equation_sequence_keeps_located_punctuation_and_spacing() {
    let source = equation_fixture();
    let site =
        r#"{ path = "fixture.tex", start-byte = 0, end-byte = 8, start-line = 1, end-line = 1 }"#;
    let leaf = format!(r#"{{ kind = "math", source = "x+1", site = {site} }}"#);
    let punct = format!(r#"{{ kind = "punctuation", mark = ",", site = {site} }}"#);
    let space = format!(r#"{{ kind = "spacing", space = "\\qquad", site = {site} }}"#);
    let sequence =
        format!(r#"{{ kind = "sequence", children = [{leaf}, {punct}, {space}], site = {site} }}"#);
    let decoded = parsed(&source.replace(&leaf, &sequence)).unwrap();
    let [SlotBlock::Equation { draft }] = decoded.blocks.as_slice() else {
        panic!("one equation")
    };
    assert!(
        matches!(&draft.rows[0].cells[0], EquationNodeDraft::Sequence { children, .. }
        if matches!(children.as_slice(), [EquationNodeDraft::RawMath { .. }, EquationNodeDraft::Punctuation { mark: ',', .. }, EquationNodeDraft::Spacing { .. }]))
    );
    assert!(
        parsed(&source.replace(&leaf, &sequence.replace("mark = \",\"", "mark = \",x\""))).is_err()
    );
}

#[test]
fn result_equation_children_keep_source_order() {
    let equation = equation_fixture();
    let block = equation
        .split("blocks = [")
        .nth(1)
        .unwrap()
        .trim_end()
        .trim_end_matches(']');
    let source = format!(
        "schema = 1\n[unit]\nid = \"result:f:pool\"\ndocument = \"paper-pilot\"\ncomposition = \"corpus-slot\"\nlanguage = \"en\"\n[unit.documentary-targets]\nheader = \"f:pool\"\n[[unit.blocks]]\nkind = \"result\"\nresult-kind = \"insight\"\ntarget = \"header\"\nkey = \"f:pool\"\nchildren = [{{kind = \"paragraph\", runs = [{{kind = \"text\", decoded = \"before\"}}]}}, {block}, {{kind = \"paragraph\", runs = [{{kind = \"text\", decoded = \"after\"}}]}}]\n"
    );
    let draft = parsed(&source).unwrap();
    let [SlotBlock::Result { children, .. }] = draft.blocks.as_slice() else {
        panic!("one result")
    };
    assert!(matches!(
        &children[..],
        [
            ResultChild::Paragraph(_),
            ResultChild::Equation(_),
            ResultChild::Paragraph(_)
        ]
    ));
}

#[test]
fn math_run_requires_exact_source_field() {
    let source = "schema = 1\n[unit]\nid = \"result:f:pool\"\ndocument = \"paper-pilot\"\ncomposition = \"corpus-slot\"\nlanguage = \"en\"\n[unit.documentary-targets]\nheader = \"f:pool\"\n[[unit.blocks]]\nkind = \"result\"\nresult-kind = \"insight\"\ntarget = \"header\"\nkey = \"f:pool\"\ngrade-gap = false\nchildren = [{ kind = \"paragraph\", runs = [{ kind = \"math\", source = \"x+1\" }] }]\n";
    let draft = parsed(source).unwrap();
    assert!(
        matches!(&draft.blocks[..], [ftoo_manifest::corpus::SlotBlock::Result { children, .. }]
        if matches!(&children[0], ftoo_manifest::corpus::ResultChild::Paragraph(runs) if matches!(&runs[..], [ftoo_manifest::corpus::SlotRun::Math { source }] if source == "x+1")))
    );
    assert!(parsed(&source.replace("source = \"x+1\"", "value = \"x+1\"")).is_err());
    assert!(parsed(&source.replace("source = \"x+1\"", "source = \"x+1\", extra = 1")).is_err());
}

fn checked(text: &str) -> Result<ftoo_manifest::corpus::CheckedSlot, SlotFault> {
    let units = crate::load_unit_files(&root()).unwrap();
    admit_slot(
        parsed(text).unwrap(),
        "units/fixtures/explainer-plain.toml",
        |unit, document, language| {
            units.units().iter().any(|entry| {
                entry.label().as_str() == unit
                    && entry.document() == document
                    && entry.texts().contains_key(language)
            })
        },
    )
}

fn imported(bytes: &[u8]) -> ftoo_manifest::corpus::SourceDraft {
    let path = "documents/paper/explainer/explainer.tex";
    let markers = fs::read_to_string(root().join("units/fixtures/explainer-prefix-inclusions.tsv"))
        .unwrap()
        .lines()
        .filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            (fields.first().copied() == Some(path))
                .then(|| (fields[1].to_owned(), fields[3].to_owned()))
        })
        .collect::<Vec<_>>();
    import_source(path, bytes, digest(bytes), &markers).unwrap()
}

#[test]
fn registered_result_shape_keeps_kind_grade_gap_and_ordered_plain_children() {
    let source = "schema = 1\n[unit]\nid = \"result:f:pool\"\ndocument = \"paper-pilot\"\ncomposition = \"corpus-slot\"\nlanguage = \"en\"\n[unit.documentary-targets]\nheader = \"f:pool\"\n[[unit.blocks]]\nkind = \"result\"\nresult-kind = \"insight\"\ntarget = \"header\"\nkey = \"f:pool\"\ngrade = \"cont-anch\"\ngrade-gap = false\nchildren = [{ kind = \"paragraph\", runs = [{ kind = \"text\", decoded = \"Coherence pools the value; independence supplies the weight.\" }] }]\n";
    let draft = parsed(source).unwrap();
    assert!(
        matches!(&draft.blocks[..], [ftoo_manifest::corpus::SlotBlock::Result {
        kind: ftoo_manifest::corpus::ResultKind::Insight,
        header: ftoo_manifest::corpus::SlotResultHeader::Registered{key,..}, grade: Some(ftoo_manifest::corpus::ResultGradeCode::ContAnch),
        grade_gap: false, children, ..
    }] if key == "f:pool" && children.len() == 1)
    );
    let changed = source.replace("result-kind = \"insight\"", "result-kind = \"proof\"");
    assert!(parsed(&changed).unwrap_err().contains("UnknownToken"));
    let changed = source.replace("kind = \"paragraph\"", "kind = \"heading\"");
    assert!(parsed(&changed).is_err());
    let changed = source.replace("target = \"header\"", "target = \"missing\"");
    assert!(parsed(&changed).unwrap_err().contains("MissingField"));
    let changed = source.replace("header = \"f:pool\"", "header = \"f:other\"");
    assert!(parsed(&changed).unwrap_err().contains("UnknownToken"));
}

#[test]
fn real_result_fixtures_match_their_source_intervals() {
    use ftoo_manifest::corpus::{BlockFields, ResultHeader};
    for (fixture, source_fixture, part, key) in [
        (
            "result-pool.toml",
            "result-pool-source.tex",
            "partA.tex",
            "f:pool",
        ),
        (
            "result-modest.toml",
            "result-modest-source.tex",
            "partC.tex",
            "nrm:modest",
        ),
    ] {
        let unit_path = format!("units/fixtures/{fixture}");
        let unit_bytes = fs::read(root().join(&unit_path)).unwrap();
        let draft = parse_slot(&UnitSource {
            file: unit_path.clone(),
            bytes: unit_bytes,
        })
        .unwrap();
        let checked = admit_slot(draft, &unit_path, |_, _, _| false).unwrap();
        assert_eq!(checked.paper_mint().unwrap().key, key);
        let source_path = format!("documents/paper/parts/{part}");
        let bytes = fs::read(root().join("units/fixtures").join(source_fixture)).unwrap();
        let source = import_source(&source_path, &bytes, digest(&bytes), &[]).unwrap();
        let result = source
            .blocks
            .iter()
            .find(|block| {
                matches!(&block.fields,
                BlockFields::Result { header: ResultHeader::Registered { key: actual, .. }, .. }
                    if actual == key)
            })
            .unwrap();
        let first = result.site.start_line;
        let last = bytes[..result.site.end_byte.saturating_sub(1)]
            .split(|byte| *byte == b'\n')
            .count();
        check_transfer(&checked, &source, &source_path, &bytes, first, last)
            .unwrap_or_else(|error| panic!("{fixture}: {error:?}; source={:?}", result.children));
    }
}

#[test]
fn real_prefix_admits_exact_six_children_and_all_source_pieces() {
    let slot = checked(&fixture()).unwrap();
    let bytes = inherited_source();
    let draft = imported(&bytes);
    check_transfer(
        &slot,
        &draft,
        "documents/paper/explainer/explainer.tex",
        &bytes,
        44,
        98,
    )
    .unwrap();
    assert_eq!(slot.blocks().len(), 6);
    assert_eq!(slot.id(), "sec:explainer:plain");
}

#[test]
fn slot_identity_uses_the_semantic_label_grammar() {
    for id in ["sec:x", "sec::", "sec:explainer:plain::paragraph:1"] {
        let mut draft = parsed(&fixture()).unwrap();
        draft.id = id.into();
        assert_eq!(
            admit_slot(draft, "units/fixtures/explainer-plain.toml", |_, _, _| true).unwrap_err(),
            SlotFault::Identity
        );
    }
}

#[test]
fn census_reaches_a_paragraph_after_an_existing_use() {
    let bytes = inherited_source();
    let source = imported(&bytes);
    let intervals = admitted_intervals(
        &source,
        &bytes,
        |_, _, _| true,
        &std::collections::BTreeSet::new(),
        |_, _, _| format!("sec:corpus:{}", "0".repeat(64)),
    );
    assert!(
        intervals
            .iter()
            .any(|interval| interval.first == 44 && interval.last == 98)
    );
}

#[test]
fn unknown_fields_styles_events_and_children_refuse() {
    let source = fixture();
    let unknown_field = source.replace("language = \"en\"", "language = \"en\"\nunknown = 1");
    assert!(parsed(&unknown_field).unwrap_err().contains("UnknownField"));
    let unknown_style = source.replacen("style = \"strong\"", "style = \"smallcaps\"", 1);
    assert!(parsed(&unknown_style).unwrap_err().contains("UnknownToken"));
    let unknown_event = source.replace("kind = \"heading\"", "kind = \"event\"");
    assert!(parsed(&unknown_event).unwrap_err().contains("UnknownToken"));
    let unknown_child = source.replace("kind = \"use\"", "kind = \"nested\"");
    assert!(parsed(&unknown_child).unwrap_err().contains("UnknownToken"));
    let mut omitted = parsed(&source).unwrap();
    omitted.blocks.remove(3);
    let admitted = admit_slot(omitted, "units/fixtures/explainer-plain.toml", |_, _, _| {
        true
    })
    .unwrap();
    let bytes = inherited_source();
    assert_eq!(
        check_transfer(
            &admitted,
            &imported(&bytes),
            "documents/paper/explainer/explainer.tex",
            &bytes,
            44,
            98
        )
        .unwrap_err(),
        SlotFault::ChildOrder { index: 5 }
    );
}

#[test]
fn reordered_or_changed_prose_refuses_against_the_imported_source() {
    let source = fixture();
    let bytes = inherited_source();
    let imported = imported(&bytes);
    let mut swapped = parsed(&source).unwrap();
    swapped.blocks.swap(4, 5);
    let swapped = admit_slot(swapped, "units/fixtures/explainer-plain.toml", |_, _, _| {
        true
    })
    .unwrap();
    assert_eq!(
        check_transfer(
            &swapped,
            &imported,
            "documents/paper/explainer/explainer.tex",
            &bytes,
            44,
            98
        )
        .unwrap_err(),
        SlotFault::SourceContent { index: 4 }
    );
    let changed = source.replacen("Start with two lives.", "Start with three lives.", 1);
    assert_eq!(
        check_transfer(
            &checked(&changed).unwrap(),
            &imported,
            "documents/paper/explainer/explainer.tex",
            &bytes,
            44,
            98
        )
        .unwrap_err(),
        SlotFault::SourceContent { index: 2 }
    );
}

#[test]
fn duplicate_heading_mint_and_unrelated_event_refuse_at_transfer() {
    let slot = checked(&fixture()).unwrap();
    let source = String::from_utf8(inherited_source()).unwrap();
    let duplicated = source.replacen(
        "\\label{sec:explainer:plain}",
        "\\label{sec:explainer:plain}\\label{sec:explainer:plain}",
        1,
    );
    let bytes = duplicated.as_bytes();
    assert_eq!(
        check_transfer(
            &slot,
            &imported(bytes),
            "documents/paper/explainer/explainer.tex",
            bytes,
            44,
            98
        )
        .unwrap_err(),
        SlotFault::SourceMint
    );
    let event = source.replacen(
        "\\label{sec:explainer:plain}",
        "\\label{sec:explainer:plain}\\vspace{1pt}",
        1,
    );
    let bytes = event.as_bytes();
    assert_eq!(
        check_transfer(
            &slot,
            &imported(bytes),
            "documents/paper/explainer/explainer.tex",
            bytes,
            44,
            98
        )
        .unwrap_err(),
        SlotFault::SourceEvent
    );
}

#[test]
fn native_child_owner_is_required_even_when_the_marker_exists() {
    let draft = parsed(&fixture()).unwrap();
    assert_eq!(
        admit_slot(draft, "units/fixtures/explainer-plain.toml", |_, _, _| {
            false
        })
        .unwrap_err(),
        SlotFault::ChildOwner
    );
}

#[test]
fn duplicate_child_use_refuses_without_a_second_source_marker() {
    let mut draft = parsed(&fixture()).unwrap();
    draft.blocks[2] = draft.blocks[1].clone();
    assert_eq!(
        admit_slot(draft, "units/fixtures/explainer-plain.toml", |_, _, _| true).unwrap_err(),
        SlotFault::ChildOrder { index: 2 }
    );
}

#[test]
fn changed_named_spacing_refuses_source_correspondence() {
    let bytes = inherited_source();
    let mut draft = parsed(&fixture()).unwrap();
    let ftoo_manifest::corpus::SlotBlock::Paragraph { runs } = &mut draft.blocks[2] else {
        unreachable!();
    };
    runs[1] = ftoo_manifest::corpus::SlotRun::Text(" ".into());
    let checked = admit_slot(draft, "units/fixtures/explainer-plain.toml", |_, _, _| true).unwrap();
    assert_eq!(
        check_transfer(
            &checked,
            &imported(&bytes),
            "documents/paper/explainer/explainer.tex",
            &bytes,
            44,
            98
        )
        .unwrap_err(),
        SlotFault::SourceContent { index: 2 }
    );
}

#[test]
fn tex_merging_sequences_refuse_slot_admission() {
    use ftoo_manifest::corpus::{SlotBlock, SlotRun};
    for text in [
        "well--known",
        "a''b",
        "``word",
        "well-—known",
        "hand’’s",
        "‘no’”",
    ] {
        let mut draft = parsed(&fixture()).unwrap();
        let SlotBlock::Paragraph { runs } = &mut draft.blocks[2] else {
            unreachable!();
        };
        *runs = vec![SlotRun::Text(text.into())];
        assert_eq!(
            admit_slot(draft, "units/fixtures/explainer-plain.toml", |_, _, _| true).unwrap_err(),
            SlotFault::UnsupportedRun { index: 2 }
        );
    }
    let mut draft = parsed(&fixture()).unwrap();
    let SlotBlock::Paragraph { runs } = &mut draft.blocks[2] else {
        unreachable!();
    };
    *runs = vec![
        SlotRun::Text("well-".into()),
        SlotRun::Text("-known".into()),
    ];
    assert_eq!(
        admit_slot(draft, "units/fixtures/explainer-plain.toml", |_, _, _| true).unwrap_err(),
        SlotFault::UnsupportedRun { index: 2 }
    );
}
