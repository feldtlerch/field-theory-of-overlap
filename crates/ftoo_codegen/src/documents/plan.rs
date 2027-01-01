use super::diagnostics::{
    AssemblyDiagnostic, AssemblyErrors, AssemblyFault, DocumentError, EconReason, EmissionKind,
    EmissionRecord, GapPosition, RefrainRole,
};
use crate::RenderableNotation;
use ftoo_manifest::{
    AssemblySite, AssemblyStage, CheckedSkeletons, DocumentTarget, MathUseSite, RenderTarget,
    RuleId, SourceOrigin, UnitSite, WeldedUnits,
};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn invisible_handle_anchor(key: &str) -> String {
    use std::fmt::Write as _;
    let mut anchor = String::from("paper-mint-");
    for byte in Sha256::digest(key.as_bytes()) {
        write!(anchor, "{byte:02x}").expect("string write");
    }
    anchor
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum StyleKind {
    Emphasis,
    Strong,
    Smallcaps,
    Regular,
    Gloss,
    Explanation,
    GradeWord,
    RegisterName,
    Quoted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SlotInlineContext {
    Paragraph,
    Refrain,
    Unobserved,
    StyledOperand,
    ContainerBody,
    Note,
    ListItem,
    Heading,
    GlossExplanation,
    Quotation,
}

#[derive(Clone, Copy)]
pub(super) struct SlotInlineOwner<'a> {
    pub(super) document: &'a str,
    pub(super) unit: &'a str,
    pub(super) language: &'a str,
}

#[cfg(test)]
mod econ_controls {
    use super::*;
    use std::{fs, path::Path};

    #[test]
    #[allow(clippy::too_many_lines)] // Each mutation shares the same checked unit and source evidence.
    fn real_econ_unit_refuses_changed_title_owner_and_body_forms() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let declaration = crate::UnitSource {
            file: "units/documents.toml".into(),
            bytes: fs::read(root.join("units/documents.toml")).unwrap(),
        };
        let source = "units/statements/coda-flourishing-pole.toml";
        let original = fs::read_to_string(root.join(source)).unwrap();
        let load = |text: &str| {
            crate::load_unit_sources(
                declaration.clone(),
                vec![crate::UnitSource {
                    file: source.into(),
                    bytes: text.as_bytes().to_vec(),
                }],
            )
            .unwrap()
            .units()[0]
                .clone()
        };
        let unit = load(&original);
        let graph = ftoo_manifest::seed().unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let lookup = super::super::registry::CheckedPaperLookup::check(&root).unwrap();
        let mut inputs = BTreeMap::new();
        for path in [
            "documents/paper-build/sources.tsv",
            "documents/paper/econ_membrane.tex",
            "documents/paper/data/ftoo_manifest.tex",
        ] {
            inputs.insert(path.into(), fs::read(root.join(path)).unwrap());
        }
        for path in fs::read_to_string(root.join("documents/paper-build/sources.tsv"))
            .unwrap()
            .lines()
        {
            inputs.insert(path.into(), fs::read(root.join(path)).unwrap());
        }
        super::super::destinations::expand_heading_markers(&root, &mut inputs);
        let site = unit.econ().unwrap().citations[0].site.clone();
        let entry = super::super::bibliography::Entry {
            key: "a:sencapability".into(),
            author: "Sen, Amartya".into(),
            year: "1999".into(),
            title: "Development as Freedom".into(),
            details: super::super::bibliography::Details::Book {
                publisher: "Oxford University Press".into(),
                address: "Oxford".into(),
                doi: None,
            },
            raw: String::new(),
            label: "A. Sen 1999".into(),
            anchor: "bibliography-sen-1999".into(),
            note: None,
        };
        let citation = || Inline::BibliographyCitation {
            kind: ftoo_manifest::BibliographyCitationKind::Parenthetical,
            entries: vec![entry.clone()],
            label: "(A. Sen 1999)".into(),
            site: site.clone(),
        };
        let runs = vec![Inline::Text("The flourishing pole is ".into()), citation()];
        econ_plan(&unit, "en", &runs, &book, Some(&lookup), &inputs).unwrap();
        let changed_title = load(&original.replace(
            "title = { en = \"The flourishing pole\" }",
            "title = { en = \"Another title\" }",
        ));
        assert!(
            format!(
                "{:?}",
                econ_plan(&changed_title, "en", &runs, &book, Some(&lookup), &inputs).unwrap_err()
            )
            .contains("TitleMismatch")
        );
        let changed_owner = load(&original.replace(
            "id = \"sec:coda:flourishing-pole\"",
            "id = \"sec:coda:another-pole\"",
        ));
        assert!(
            format!(
                "{:?}",
                econ_plan(&changed_owner, "en", &runs, &book, Some(&lookup), &inputs).unwrap_err()
            )
            .contains("TargetOwnerMismatch")
        );
        let unsupported = vec![
            Inline::Tag {
                handle: "op:vmoral".into(),
                label: "op:vmoral".into(),
                token: "u0-t0".into(),
                site: site.clone(),
            },
            citation(),
        ];
        assert!(
            format!(
                "{:?}",
                econ_plan(&unit, "en", &unsupported, &book, Some(&lookup), &inputs).unwrap_err()
            )
            .contains("UnsupportedInline")
        );
        let twice = vec![citation(), citation()];
        assert!(
            format!(
                "{:?}",
                econ_plan(&unit, "en", &twice, &book, Some(&lookup), &inputs).unwrap_err()
            )
            .contains("CitationMismatch")
        );
        let expanded = load(&original.replace(
            "citations = [\"a:sencapability\"]",
            "citations = [\"a:sencapability\", \"a:signaling\"]",
        ));
        let mut signal = entry.clone();
        signal.key = "a:signaling".into();
        let textual = Inline::BibliographyCitation {
            kind: ftoo_manifest::BibliographyCitationKind::Textual,
            entries: vec![signal],
            label: "Spence 1973".into(),
            site: site.clone(),
        };
        assert!(
            format!(
                "{:?}",
                econ_plan(
                    &unit,
                    "en",
                    std::slice::from_ref(&textual),
                    &book,
                    Some(&lookup),
                    &inputs
                )
                .unwrap_err()
            )
            .contains("UnsupportedInline")
        );
        let ordered = vec![citation(), Inline::Text(" and ".into()), textual.clone()];
        for command in ["\\see", "\\zcref"] {
            let link = Inline::See {
                label: "B:salience".into(),
                source_command: Some(command.into()),
                locator: "B4".into(),
                owner: "paper-pilot".into(),
                language: "en".into(),
                fragment: "result-b-salience".into(),
                site: site.clone(),
            };
            let body = [citation(), link, textual.clone()];
            assert!(
                econ_plan_with_slots(
                    &expanded,
                    "en",
                    &body,
                    &book,
                    Some(&lookup),
                    &inputs,
                    &BTreeMap::new(),
                    true,
                )
                .is_ok()
            );
            assert!(econ_plan(&expanded, "en", &body, &book, Some(&lookup), &inputs).is_err());
        }
        let planned = econ_plan_with_slots(
            &expanded,
            "en",
            &ordered,
            &book,
            Some(&lookup),
            &inputs,
            &BTreeMap::new(),
            true,
        )
        .unwrap();
        assert_eq!(planned.citations, vec!["a:sencapability", "a:signaling"]);
        let subset = econ_plan_with_slots(
            &unit,
            "en",
            &ordered,
            &book,
            Some(&lookup),
            &inputs,
            &BTreeMap::new(),
            true,
        )
        .unwrap();
        assert_eq!(subset.citations.len(), 1);
        let swapped = vec![textual, Inline::Text(" and ".into()), citation()];
        assert!(
            format!(
                "{:?}",
                econ_plan_with_slots(
                    &expanded,
                    "en",
                    &swapped,
                    &book,
                    Some(&lookup),
                    &inputs,
                    &BTreeMap::new(),
                    true
                )
                .unwrap_err()
            )
            .contains("CitationMismatch")
        );
    }
}
impl StyleKind {
    fn from_checked(value: &str) -> Self {
        match value {
            "emphasis" => Self::Emphasis,
            "strong" => Self::Strong,
            "smallcaps" => Self::Smallcaps,
            "regular" => Self::Regular,
            _ => unreachable!("checked style kind"),
        }
    }
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Emphasis => "emphasis",
            Self::Strong => "strong",
            Self::Smallcaps => "smallcaps",
            Self::Gloss => "gloss",
            Self::Explanation => "explanation",
            Self::GradeWord => "grade-word",
            Self::RegisterName => "register-name",
            Self::Quoted => "quoted",
            Self::Regular => "regular",
        }
    }
}
impl std::fmt::Display for StyleKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}
#[cfg(test)]
#[path = "tests/citations.rs"]
pub(super) mod citation_tests;
#[cfg(test)]
#[path = "tests/reader.rs"]
mod reader_tests;
#[cfg(test)]
#[path = "tests/retained.rs"]
mod retained_tests;

#[derive(Clone)]
#[allow(clippy::large_enum_variant)] // Citation identity remains inline in the shared run representation.
pub(super) enum Inline {
    Text(String),
    Tag {
        handle: String,
        label: String,
        token: String,
        site: UnitSite,
    },
    PaperTag {
        value: ftoo_manifest::PaperTagValue,
        mint: Option<String>,
        source_command: Option<String>,
        star: bool,
        site: UnitSite,
    },
    DocumentaryPaperTag {
        value: ftoo_manifest::DocumentaryPaperTagValue,
        source_command: String,
        star: bool,
        site: UnitSite,
    },
    See {
        label: String,
        source_command: Option<String>,
        locator: String,
        owner: String,
        language: String,
        fragment: String,
        site: UnitSite,
    },
    Virtue {
        word: String,
        companion: bool,
        first_use: bool,
        key: String,
        semantic: String,
        owner: String,
        language: String,
        fragment: String,
        site: UnitSite,
    },
    Math {
        definition_site: UnitSite,
        key: String,
        markdown: String,
        latex: String,
        pending: Vec<crate::PendingEntry>,
        site: UnitSite,
    },
    Citation {
        identity: super::CitationIdentity,
        text: String,
        site: UnitSite,
    },
    BibliographyCitation {
        kind: ftoo_manifest::BibliographyCitationKind,
        entries: Vec<super::bibliography::Entry>,
        label: String,
        site: UnitSite,
    },
    Mention {
        text: String,
        site: UnitSite,
    },
    Styled {
        kind: StyleKind,
        children: Vec<Inline>,
        child_sites: Vec<UnitSite>,
        site: UnitSite,
    },
}

#[derive(Clone, Debug, PartialEq)]
enum Recovered {
    Text(String),
    Tag {
        handle: String,
        label: String,
        token: Option<String>,
    },
    DocumentaryTag {
        handle: String,
        key: String,
    },
    Math(String),
    Citation {
        handle: String,
        label: String,
        token: Option<String>,
    },
    BibliographyCitation {
        kind: ftoo_manifest::BibliographyCitationKind,
        keys: Vec<String>,
        label: String,
        anchors: Vec<String>,
    },
    Mention(String),
    See {
        label: Option<String>,
        source_command: Option<String>,
        locator: Option<String>,
        href: Option<String>,
    },
    Virtue {
        word: String,
        key: Option<String>,
        href: Option<String>,
        companion: Option<bool>,
    },
    Styled {
        kind: StyleKind,
        children: Vec<Recovered>,
    },
}

pub(super) fn entity(text: &str, code: bool) -> Option<(char, usize)> {
    let end = text.find(';')?;
    let name = &text[1..end];
    let c = match name {
        "amp" if code => '&',
        "lt" if code => '<',
        "gt" if code => '>',
        _ => char::from_u32(name.strip_prefix('#')?.parse().ok()?)?,
    };
    Some((c, end + 1))
}
fn decode_code(text: &str) -> Option<String> {
    let mut result = String::new();
    let mut at = 0;
    while at < text.len() {
        if text[at..].starts_with('&') {
            let (c, n) = entity(&text[at..], true)?;
            result.push(c);
            at += n;
        } else {
            let c = text[at..].chars().next()?;
            result.push(c);
            at += c.len_utf8();
        }
    }
    Some(result)
}
fn flush_text(output: &mut Vec<Recovered>, text: &mut String) {
    if !text.is_empty() {
        output.push(Recovered::Text(std::mem::take(text)));
    }
}
fn recover_bibliography_markdown(source: &str) -> Option<(Recovered, usize)> {
    let (kind, mut rest) = if let Some(rest) = source.strip_prefix("(<a href=\"#") {
        (ftoo_manifest::BibliographyCitationKind::Parenthetical, rest)
    } else {
        (
            ftoo_manifest::BibliographyCitationKind::Textual,
            source.strip_prefix("<a href=\"#")?,
        )
    };
    let mut anchors = Vec::new();
    let mut labels = Vec::new();
    loop {
        let (anchor, tail) = rest.split_once("\">")?;
        if !anchor.starts_with("bibliography-") {
            return None;
        }
        let (label, tail) = tail.split_once("</a>")?;
        anchors.push(anchor.to_owned());
        labels.push(decode_code(label)?);
        if let Some(next) = tail.strip_prefix("; <a href=\"#") {
            rest = next;
        } else {
            rest = tail;
            break;
        }
    }
    if kind == ftoo_manifest::BibliographyCitationKind::Parenthetical {
        rest = rest.strip_prefix(')')?;
    }
    let after = rest.strip_prefix("<!-- bibcite ")?;
    let (keys, rest) = after.split_once(" -->")?;
    let keys = keys.split(',').map(str::to_owned).collect::<Vec<_>>();
    if keys.len() != anchors.len() {
        return None;
    }
    let label = if kind == ftoo_manifest::BibliographyCitationKind::Parenthetical {
        format!("({})", labels.join("; "))
    } else {
        labels.join("; ")
    };
    let consumed = source.len() - rest.len();
    Some((
        Recovered::BibliographyCitation {
            kind,
            keys,
            label,
            anchors,
        },
        consumed,
    ))
}
fn inline_handle(run: &Inline) -> Option<&str> {
    match run {
        Inline::Tag { handle, .. }
        | Inline::PaperTag {
            value: ftoo_manifest::PaperTagValue {
                spelling: handle, ..
            },
            ..
        }
        | Inline::Citation {
            identity: super::CitationIdentity { handle, .. },
            ..
        } => Some(handle),
        Inline::DocumentaryPaperTag { value, .. } => Some(&value.spelling),
        _ => None,
    }
}
fn inline_handles(run: &Inline) -> Vec<&str> {
    match run {
        Inline::Styled { children, .. } => children.iter().flat_map(inline_handles).collect(),
        _ => inline_handle(run).into_iter().collect(),
    }
}
#[cfg(test)]
pub(super) fn candidate_matches(body: &str, runs: &[Inline]) -> bool {
    let expected: Vec<_> = runs
        .iter()
        .filter_map(|run| expected_run(run, DocumentTarget::Markdown, true))
        .collect();
    recover_markdown(body, std::iter::empty()).as_ref() == Some(&expected)
}

#[allow(clippy::too_many_lines)] // One pass preserves the order of all admitted inline forms.
fn recover_markdown<'a>(
    body: &str,
    handles: impl Iterator<Item = &'a str>,
) -> Option<Vec<Recovered>> {
    let handles: Vec<_> = handles.collect();
    let mut output = Vec::new();
    let mut text = String::new();
    let mut at = 0;
    while at < body.len() {
        let tail = &body[at..];
        if let Some(marked) = tail.strip_prefix("<!-- semantic ") {
            let (name, value) = marked.split_once(" -->")?;
            let kind = match name {
                "gloss" => StyleKind::Gloss,
                "explanation" => StyleKind::Explanation,
                "grade-word" => StyleKind::GradeWord,
                "register-name" => StyleKind::RegisterName,
                "quoted" => StyleKind::Quoted,
                _ => return None,
            };
            let closing = format!("<!-- /semantic {name} -->");
            let (inside, rest) = value.split_once(&closing)?;
            let inside = if at == 0 || body[..at].ends_with('\n') {
                inside.strip_prefix('\n')?
            } else {
                inside
            };
            let inner = if kind == StyleKind::Explanation {
                inside.strip_prefix('(')?.strip_suffix(')')?
            } else if inside.starts_with(" $") {
                text.push(' ');
                &inside[1..]
            } else {
                inside
            };
            flush_text(&mut output, &mut text);
            let children = recover_markdown(inner, handles.iter().copied())?;
            let children = if kind == StyleKind::Explanation {
                let mut joined = Vec::new();
                for child in children {
                    match child {
                        Recovered::Styled {
                            kind: StyleKind::Emphasis,
                            children,
                        } => {
                            joined.extend(children);
                        }
                        Recovered::Math(_) => joined.push(child),
                        Recovered::Text(ref space) if space.trim().is_empty() => joined.push(child),
                        _ => return None,
                    }
                }
                let mut merged = Vec::new();
                for child in joined {
                    if let Recovered::Text(text) = &child
                        && let Some(Recovered::Text(last)) = merged.last_mut()
                    {
                        last.push_str(text);
                    } else {
                        merged.push(child);
                    }
                }
                merged
            } else {
                children
            };
            if children.is_empty() {
                return None;
            }
            output.push(Recovered::Styled { kind, children });
            at = body.len() - rest.len();
            continue;
        }
        if let Some(after) = tail.strip_prefix("<a id=\"virtue-")
            && let Some((word, rest)) = after.split_once("\"><strong>")
        {
            let rest = rest
                .strip_prefix(word)?
                .strip_prefix("</strong></a><!-- virtue ")?;
            let (key, rest) = rest.split_once(" -->")?;
            flush_text(&mut output, &mut text);
            output.push(Recovered::Virtue {
                word: word.into(),
                key: Some(key.into()),
                href: Some(format!("#virtue-{word}")),
                companion: None,
            });
            at = body.len() - rest.len();
            continue;
        }
        if let Some(anchor_tail) = tail.strip_prefix("<a id=\"") {
            let (anchor, rest) = anchor_tail.split_once("\"></a><!-- handle ")?;
            let (declaration, _) = rest.split_once(" -->")?;
            let (selector, key) = declaration.split_once(' ')?;
            if !handles.contains(&key) || invisible_handle_anchor(key) != anchor {
                return None;
            }
            flush_text(&mut output, &mut text);
            output.push(Recovered::Tag {
                handle: key.into(),
                label: key.into(),
                token: Some(selector.into()),
            });
            at += tail.len() - rest.len() + declaration.len() + 4;
        } else if tail.starts_with("<!-- label ")
            || tail.starts_with("<!-- cite ")
            || tail.starts_with("<!-- handle ")
            || tail.starts_with("<!-- documentary ")
        {
            let citation = tail.starts_with("<!-- cite ");
            let mint = tail.starts_with("<!-- handle ");
            let documentary = tail.starts_with("<!-- documentary ");
            let comment_prefix = if citation {
                10
            } else if mint {
                12
            } else if documentary {
                17
            } else {
                11
            };
            let tail = &tail[comment_prefix..];
            let end = tail.find(" -->")?;
            let (selector, label) = if mint {
                let (selector, key) = tail[..end].split_once(' ')?;
                (Some(selector), key)
            } else {
                (None, &tail[..end])
            };
            let handle = handles
                .iter()
                .copied()
                .filter(|handle| text.ends_with(handle))
                .max_by_key(|handle| handle.len())?;
            let prefix = text.strip_suffix(handle)?.to_owned();
            text = prefix;
            flush_text(&mut output, &mut text);
            output.push(if documentary {
                Recovered::DocumentaryTag {
                    handle: handle.into(),
                    key: label.into(),
                }
            } else if citation {
                Recovered::Citation {
                    handle: handle.into(),
                    label: label.into(),
                    token: None,
                }
            } else {
                Recovered::Tag {
                    handle: handle.into(),
                    label: label.into(),
                    token: selector.map(str::to_owned),
                }
            });
            at += comment_prefix + end + 4;
        } else if tail.starts_with("(<a href=\"")
            || tail
                .strip_prefix("<a href=\"")
                .and_then(|_| tail.split_once("</a>"))
                .is_some_and(|(_, after)| {
                    after.starts_with("<!-- bibcite ")
                        || after.starts_with(")<!-- bibcite ")
                        || after.starts_with("; <a href=\"")
                })
        {
            flush_text(&mut output, &mut text);
            let (citation, consumed) = recover_bibliography_markdown(tail)?;
            output.push(citation);
            at += consumed;
        } else if tail
            .strip_prefix("<a href=\"")
            .and_then(|after| after.split_once("\">"))
            .is_some_and(|(_, body)| body.starts_with("<strong><em>"))
        {
            let end = tail.find(" -->")? + 4;
            let value = &tail[..end];
            let value = value.strip_prefix("<a href=\"")?;
            let (href, value) = value.split_once("\"><strong><em>")?;
            let (word, value) = value.split_once("</em></strong></a><!-- virtue ")?;
            let key = value.strip_suffix(" -->")?;
            if word.is_empty() || !word.bytes().all(|byte| byte.is_ascii_lowercase()) {
                return None;
            }
            flush_text(&mut output, &mut text);
            output.push(Recovered::Virtue {
                word: word.into(),
                key: Some(key.into()),
                href: Some(href.into()),
                companion: None,
            });
            at += end;
        } else if let Some(after) = tail.strip_prefix("<a href=\"") {
            let (inside, after) = after.split_once("</a>")?;
            let (href, visible) = inside.split_once("\">")?;
            let (name, _) = after.strip_prefix("<!-- ")?.split_once(' ')?;
            let (locator, source_command) = match name {
                "see" => (visible.strip_prefix("→ ")?, None),
                "psee" => (visible.strip_prefix("→ ")?, Some("\\psee".into())),
                "ptg" | "ptg*" | "zcref" | "papercref" | "papertitlecref" | "papercref*"
                | "papertitlecref*" => (visible, Some(format!("\\{name}"))),
                _ => return None,
            };
            let comment = format!("<!-- {name} ");
            if locator.contains('<') || locator.contains('>') {
                return None;
            }
            let label = after.strip_prefix(&comment)?.split_once(" -->")?.0;
            flush_text(&mut output, &mut text);
            output.push(Recovered::See {
                label: Some(label.into()),
                source_command,
                locator: Some(locator.into()),
                href: Some(href.into()),
            });
            at += tail.find(" -->")? + 4;
        } else if tail.starts_with('*') {
            flush_text(&mut output, &mut text);
            let (kind, delimiter) = if tail.starts_with("**") {
                (StyleKind::Strong, "**")
            } else {
                (StyleKind::Emphasis, "*")
            };
            let inside = tail.strip_prefix(delimiter)?;
            let end = inside.find(delimiter)?;
            if end == 0 {
                return None;
            }
            let children = recover_markdown(&inside[..end], handles.iter().copied())?;
            output.push(Recovered::Styled { kind, children });
            at += delimiter.len() * 2 + end;
        } else if let Some(tail) = tail.strip_prefix("<code>") {
            flush_text(&mut output, &mut text);
            let end = tail.find("</code>")?;
            let value = decode_code(&tail[..end])?;
            if super::markdown::code(&value) != body[at..at + 6 + end + 7] {
                return None;
            }
            at += 6 + end + 7;
            output.push(Recovered::Mention(value));
        } else if let Some(tail) = tail.strip_prefix("$`") {
            flush_text(&mut output, &mut text);
            let end = tail.find("`$")?;
            output.push(Recovered::Math(recover_inline_math(&tail[..end])?));
            at += end + 4;
        } else if tail.starts_with('$') {
            return None;
        } else if tail.starts_with('&') {
            let (c, n) = entity(tail, false)?;
            text.push(c);
            at += n;
        } else {
            let c = tail.chars().next()?;
            // This accepts raw ASCII punctuation that markdown::text encodes in authored text.
            // Heading, pending-notation, coverage and refrain frames share this path; strict refusal needs separate authored and frame bytes.
            if matches!(c, '<' | '>' | '`' | '*' | '\n' | '\r') {
                return None;
            }
            text.push(c);
            at += c.len_utf8();
        }
    }
    flush_text(&mut output, &mut text);
    (!output.iter().any(literal_recovered)).then_some(output)
}
fn literal_recovered(run: &Recovered) -> bool {
    match run {
        Recovered::Text(text) | Recovered::Mention(text) => {
            !ftoo_manifest::reader_label_literals(text).is_empty()
        }
        Recovered::Styled { children, .. } => children.iter().any(literal_recovered),
        _ => false,
    }
}
fn tex_literal(tail: &str) -> Option<(char, usize)> {
    for (spelling, c) in [
        (r"\space{}", ' '),
        (r"\textbackslash{}", '\\'),
        (r"\{", '{'),
        (r"\}", '}'),
        (r"\%", '%'),
        (r"\#", '#'),
        (r"\$", '$'),
        (r"\&", '&'),
        (r"\_", '_'),
        (r"\textasciicircum{}", '^'),
        (r"\textasciitilde{}", '~'),
    ] {
        if tail.starts_with(spelling) {
            return Some((c, spelling.len()));
        }
    }
    None
}
#[derive(Clone, Copy, PartialEq)]
enum TexLine {
    NewLine,
    MidLine,
    SkipBlanks,
}
// Literal coverage prose has no TeX whitespace normalization or control spaces.
fn exact_literal(mut encoded: &str, expected: &str) -> bool {
    for scalar in expected.chars() {
        if encoded.starts_with('\\') {
            let Some((decoded, size)) = tex_literal(encoded) else {
                return false;
            };
            if decoded != scalar || decoded == ' ' {
                return false;
            }
            encoded = &encoded[size..];
        } else {
            if matches!(
                scalar,
                '\\' | '{' | '}' | '%' | '_' | '#' | '$' | '&' | '^' | '~'
            ) {
                return false;
            }
            let Some(rest) = encoded.strip_prefix(scalar) else {
                return false;
            };
            encoded = rest;
        }
    }
    encoded.is_empty()
}
// Read escaped identity bytes and validate their discretionary boundaries from
// decoded scalar positions, independently of the writer's segment traversal.
fn recover_identity(source: &str) -> Option<String> {
    let mut value = String::new();
    let mut boundaries = Vec::new();
    let mut rest = source;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix(r"\allowbreak{}") {
            boundaries.push(value.chars().count());
            rest = tail;
        } else if rest.starts_with('\\') {
            let (scalar, size) = tex_literal(rest)?;
            value.push(scalar);
            rest = &rest[size..];
        } else {
            let scalar = rest.chars().next()?;
            if matches!(scalar, '{' | '}' | '%' | '_' | '#' | '$' | '&' | '^' | '~') {
                return None;
            }
            value.push(scalar);
            rest = &rest[scalar.len_utf8()..];
        }
    }
    let scalars: Vec<_> = value.chars().collect();
    let separator = |c: &char| matches!(c, ':' | '-' | '/' | '.');
    let expected: Vec<_> = (1..scalars.len())
        .filter(|&at| {
            if separator(&scalars[at - 1]) {
                return true;
            }
            let left = scalars[..at]
                .iter()
                .rposition(separator)
                .map_or(0, |i| i + 1);
            let right = scalars[at..]
                .iter()
                .position(separator)
                .map_or(scalars.len(), |i| at + i);
            at < right && right - left > 24
        })
        .collect();
    (boundaries == expected).then_some(value)
}

// Diagnostic inventories retain semantic names. Check their paragraph framing
// independently of the sweep writer, including the scope of paragraph layout.
pub(super) fn check_sweep_pending(source: &str, entries: &[crate::PendingEntry]) -> bool {
    if entries.is_empty() {
        return source.is_empty();
    }
    let Some(mut rest) = source
        .strip_prefix("{\\raggedright\nPending notation: ")
        .and_then(|body| body.strip_suffix(".\\par}\n\n"))
    else {
        return false;
    };
    for (index, entry) in entries.iter().enumerate() {
        if index != 0 {
            let Some(tail) = rest.strip_prefix(". ") else {
                return false;
            };
            rest = tail;
        }
        let Some(tail) = rest
            .strip_prefix("\\(")
            .and_then(|tail| tail.strip_prefix(entry.body_macro()))
            .and_then(|tail| tail.strip_prefix("\\): "))
        else {
            return false;
        };
        rest = tail;
        for (reason_index, reason) in entry.reasons().iter().enumerate() {
            if reason_index != 0 {
                let Some(tail) = rest.strip_prefix("; ") else {
                    return false;
                };
                rest = tail;
            }
            let expected = reason.to_string();
            for (word_index, word) in expected.split(' ').enumerate() {
                if word_index != 0 {
                    let Some(tail) = rest.strip_prefix(' ') else {
                        return false;
                    };
                    rest = tail;
                }
                // Consume exactly one encoded token by trying UTF-8 boundaries;
                // the decoder also verifies every discretionary break position.
                let Some(end) = rest
                    .char_indices()
                    .map(|(at, scalar)| at + scalar.len_utf8())
                    .find(|&end| recover_identity(&rest[..end]).as_deref() == Some(word))
                else {
                    return false;
                };
                rest = &rest[end..];
            }
        }
    }
    rest.is_empty()
}
// TeX's input processor precedes the closed-grammar recognizer. Opaque inline
// commands emit a nonblank token; comments discard their endline. Explicit
// control spaces expand independently of the input processor's blank state.
fn recover_latex(body: &str) -> Option<Vec<Recovered>> {
    recover_tex(body, false, TexLine::NewLine)
}
fn recover_prose_latex(body: &str) -> Option<Vec<Recovered>> {
    recover_tex(body, true, TexLine::NewLine)
}
fn tex_group_end(body: &str) -> Option<usize> {
    let mut depth = 1usize;
    let mut chars = body.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c == '\\'
            && chars
                .peek()
                .is_some_and(|(_, next)| matches!(next, '{' | '}' | '%'))
        {
            chars.next();
        } else if c == '%' {
            while chars.peek().is_some_and(|(_, next)| *next != '\n') {
                chars.next();
            }
        } else if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}
#[allow(clippy::too_many_lines)] // One TeX decoder keeps style boundaries and child runs in order.
fn recover_tex(body: &str, prose: bool, initial_line: TexLine) -> Option<Vec<Recovered>> {
    let mut output = Vec::new();
    let mut text = String::new();
    let mut at = 0;
    let mut line = initial_line;
    while at < body.len() {
        let tail = &body[at..];
        if let Some((prefix, spacing)) = [
            (r"\enspace ", " "),
            (r"\quad ", "\u{2003}"),
            (r"\qquad ", "\u{2003}\u{2003}"),
        ]
        .into_iter()
        .find(|(prefix, _)| tail.starts_with(prefix))
        {
            text.push_str(spacing);
            at += prefix.len();
            line = TexLine::SkipBlanks;
            continue;
        }
        if let Some(inside) = tail.strip_prefix(r"\gloss{") {
            flush_text(&mut output, &mut text);
            let end = tex_group_end(inside)?;
            let mut children = recover_tex(&inside[..end], prose, TexLine::MidLine)?;
            let second = inside[end..].strip_prefix("}{")?;
            let close = tex_group_end(second)?;
            let explanation = recover_tex(&second[..close], prose, TexLine::MidLine)?;
            if children.is_empty() || explanation.is_empty() {
                return None;
            }
            if let Some(Recovered::Text(last)) = children.last_mut() {
                last.push('\u{a0}');
            } else {
                children.push(Recovered::Text("\u{a0}".into()));
            }
            children.push(Recovered::Styled {
                kind: StyleKind::Explanation,
                children: explanation,
            });
            output.push(Recovered::Styled {
                kind: StyleKind::Gloss,
                children,
            });
            at += tail.len() - second.len() + close + 1;
            line = TexLine::MidLine;
            continue;
        }
        if let Some((kind, prefix)) = [
            (StyleKind::GradeWord, r"\gradeword{"),
            (StyleKind::RegisterName, r"\registername{"),
            (StyleKind::Quoted, r"\quoted{"),
            (StyleKind::Emphasis, r"\emph{"),
            (StyleKind::Strong, r"\textbf{"),
            (StyleKind::Smallcaps, r"{\scshape "),
            (StyleKind::Regular, r"{\normalfont "),
        ]
        .into_iter()
        .find(|(_, prefix)| tail.starts_with(prefix))
        {
            flush_text(&mut output, &mut text);
            let inside = &tail[prefix.len()..];
            let end = tex_group_end(inside)?;
            let children = recover_tex(&inside[..end], prose, TexLine::MidLine)?;
            output.push(Recovered::Styled { kind, children });
            at += prefix.len() + end + 1;
            line = TexLine::MidLine;
        } else if tail.starts_with(r"\parencite{") || tail.starts_with(r"\textcite{") {
            flush_text(&mut output, &mut text);
            let (kind, prefix) = if tail.starts_with(r"\parencite{") {
                (
                    ftoo_manifest::BibliographyCitationKind::Parenthetical,
                    r"\parencite{",
                )
            } else {
                (
                    ftoo_manifest::BibliographyCitationKind::Textual,
                    r"\textcite{",
                )
            };
            let body = &tail[prefix.len()..];
            let end = body.find('}')?;
            let keys = body[..end].split(',').map(str::to_owned).collect();
            output.push(Recovered::BibliographyCitation {
                kind,
                keys,
                label: String::new(),
                anchors: Vec::new(),
            });
            at += prefix.len() + end + 1;
            line = TexLine::MidLine;
        } else if let Some(tail) = tail.strip_prefix(r"\FtdocTag{") {
            flush_text(&mut output, &mut text);
            let (handle, end) = recover_handle(tail)?;
            let rest = tail[end..].strip_prefix('{')?;
            let token_end = rest.find('}')?;
            let after = &rest[token_end + 1..];
            let (citation, comment, prefix) = if let Some(comment) = after.strip_prefix("% cite ") {
                (true, comment, 7)
            } else {
                (false, after.strip_prefix("% label ")?, 8)
            };
            let comment_end = comment.find('\n')?;
            let label = comment[..comment_end].into();
            let token = Some(rest[..token_end].into());
            output.push(if citation {
                Recovered::Citation {
                    handle,
                    label,
                    token,
                }
            } else {
                Recovered::Tag {
                    handle,
                    label,
                    token,
                }
            });
            at += 10 + end + 1 + token_end + 1 + prefix + comment_end + 1;
            line = TexLine::NewLine;
        } else if let Some(tail) = tail.strip_prefix(r"\(") {
            flush_text(&mut output, &mut text);
            let end = tail.find(r"\)")?;
            output.push(Recovered::Math(tail[..end].into()));
            at += 2 + end + 2;
            line = TexLine::MidLine;
        } else if tail.starts_with(r"\virtue{") || tail.starts_with(r"\papervirtue{") {
            let (companion, prefix) = if tail.starts_with(r"\papervirtue{") {
                (true, r"\papervirtue{")
            } else {
                (false, r"\virtue{")
            };
            let rest = &tail[prefix.len()..];
            let end = rest.find('}')?;
            if !rest[..end].bytes().all(|byte| byte.is_ascii_lowercase()) || end == 0 {
                return None;
            }
            flush_text(&mut output, &mut text);
            output.push(Recovered::Virtue {
                word: rest[..end].into(),
                key: None,
                href: None,
                companion: Some(companion),
            });
            at += prefix.len() + end + 1;
            line = TexLine::MidLine;
        } else if tail.starts_with(r"\ftag{") || tail.starts_with(r"\ftag*{") {
            let (rest, prefix, star) = if let Some(rest) = tail.strip_prefix(r"\ftag*{") {
                (rest, r"\ftag*{", true)
            } else {
                (tail.strip_prefix(r"\ftag{")?, r"\ftag{", false)
            };
            let end = rest.find('}')?;
            if rest[..end].contains('{') {
                return None;
            }
            flush_text(&mut output, &mut text);
            output.push(Recovered::Tag {
                handle: rest[..end].into(),
                label: rest[..end].into(),
                token: star.then(|| "*".into()),
            });
            at += prefix.len() + end + 1;
            line = TexLine::MidLine;
        } else if let Some(rest) = tail.strip_prefix(r"\handle{") {
            let end = rest.find('}')?;
            if rest[..end].contains('{') {
                return None;
            }
            flush_text(&mut output, &mut text);
            output.push(Recovered::Tag {
                handle: rest[..end].into(),
                label: rest[..end].into(),
                token: None,
            });
            at += r"\handle{".len() + end + 1;
            line = TexLine::MidLine;
        } else if let Some(prefix) = [
            r"\see{",
            r"\zcref{",
            r"\ptg{",
            r"\ptg*{",
            r"\papercref{",
            r"\papercref*{",
            r"\papertitlecref{",
            r"\papertitlecref*{",
            r"\psee{",
        ]
        .into_iter()
        .find(|prefix| tail.starts_with(prefix))
        {
            let source_command = (prefix != r"\see{").then(|| prefix[..prefix.len() - 1].into());
            let rest = tail.strip_prefix(prefix)?;
            let end = rest.find('}')?;
            if rest[..end].contains('{') {
                return None;
            }
            flush_text(&mut output, &mut text);
            output.push(Recovered::See {
                label: Some(rest[..end].into()),
                source_command,
                locator: None,
                href: None,
            });
            at += prefix.len() + end + 1;
            line = TexLine::MidLine;
        } else if let Some(tail) = tail.strip_prefix(r"\texttt{") {
            flush_text(&mut output, &mut text);
            let mut value = String::new();
            let mut end = 0;
            while !tail[end..].starts_with('}') {
                if tail[end..].starts_with(r"\allowbreak{}") {
                    end += r"\allowbreak{}".len();
                } else if tail[end..].starts_with('\\') {
                    let (c, n) = tex_literal(&tail[end..])?;
                    value.push(c);
                    end += n;
                } else {
                    let c = tail[end..].chars().next()?;
                    value.push(c);
                    end += c.len_utf8();
                }
            }
            at += 8 + end + 1;
            let encoded = &tail[..end];
            if encoded.contains(r"\allowbreak{}") {
                return None;
            }
            output.push(Recovered::Mention(value));
            line = TexLine::MidLine;
        } else if tail.starts_with('\\') {
            let (c, n) = tex_literal(tail)?;
            text.push(c);
            at += n;
            line = TexLine::MidLine;
        } else {
            let c = tail.chars().next()?;
            if matches!(c, '{' | '}' | '%' | '\r') {
                return None;
            }
            if matches!(c, ' ' | '\t' | '\n') {
                if c == '\n' && line == TexLine::NewLine {
                    // A blank line is a paragraph token, outside an inline region.
                    return None;
                }
                if line == TexLine::MidLine {
                    text.push(' ');
                    line = TexLine::SkipBlanks;
                }
                if c == '\n' {
                    line = TexLine::NewLine;
                }
            } else {
                // Straight prose apostrophes share the TeX spelling of curved ones until admission narrows.
                text.push(if prose && c == '\'' { '’' } else { c });
                line = TexLine::MidLine;
            }
            at += c.len_utf8();
        }
    }
    flush_text(&mut output, &mut text);
    (!output.iter().any(literal_recovered)).then_some(output)
}
fn expected_runs(block: &Block, target: DocumentTarget) -> Vec<Recovered> {
    expected_runs_in_context(block, target, false)
}
fn expected_prose_runs(block: &Block, target: DocumentTarget) -> Vec<Recovered> {
    expected_runs_in_context(block, target, true)
}
fn expected_runs_in_context(block: &Block, target: DocumentTarget, prose: bool) -> Vec<Recovered> {
    block
        .runs
        .iter()
        .filter_map(|run| expected_run(run, target, prose))
        .collect()
}
#[allow(clippy::too_many_lines)] // Each planned inline kind has one recovery expectation.
fn expected_run(run: &Inline, target: DocumentTarget, prose: bool) -> Option<Recovered> {
    Some(match run {
        Inline::Text(text) if text.is_empty() => return None,
        Inline::Text(text) => {
            // Recovery compares reader characters while legacy straight prose remains admitted.
            Recovered::Text(if prose && target == DocumentTarget::Latex {
                text.replace('\'', "’")
            } else {
                text.clone()
            })
        }
        Inline::Tag {
            handle,
            label,
            token,
            ..
        } => Recovered::Tag {
            handle: handle.clone(),
            label: label.clone(),
            token: (target == DocumentTarget::Latex).then(|| token.clone()),
        },
        Inline::PaperTag {
            value, mint, star, ..
        } => Recovered::Tag {
            handle: value.spelling.clone(),
            label: value.target.clone(),
            token: if target == DocumentTarget::Markdown {
                mint.clone()
            } else {
                star.then(|| "*".into())
            },
        },
        Inline::DocumentaryPaperTag { value, star, .. } => {
            if target == DocumentTarget::Markdown {
                Recovered::DocumentaryTag {
                    handle: value.spelling.clone(),
                    key: value.key.clone(),
                }
            } else {
                Recovered::Tag {
                    handle: value.spelling.clone(),
                    label: value.key.clone(),
                    token: star.then(|| "*".into()),
                }
            }
        }
        Inline::See {
            label,
            source_command,
            locator,
            owner,
            language,
            fragment,
            ..
        } => Recovered::See {
            label: Some(label.clone()),
            source_command: source_command
                .as_ref()
                .filter(|command| command.as_str() != "\\see")
                .cloned(),
            locator: (target == DocumentTarget::Markdown).then(|| locator.clone()),
            href: (target == DocumentTarget::Markdown)
                .then(|| markdown_document_href(owner, language, fragment)),
        },
        Inline::Virtue {
            word,
            first_use,
            key,
            companion,
            owner,
            language,
            fragment,
            ..
        } => Recovered::Virtue {
            word: word.clone(),
            key: (target == DocumentTarget::Markdown).then(|| key.clone()),
            href: (target == DocumentTarget::Markdown).then(|| {
                if *first_use {
                    format!("#{fragment}")
                } else {
                    markdown_document_href(owner, language, fragment)
                }
            }),
            companion: (target == DocumentTarget::Latex).then_some(*companion),
        },
        Inline::Math {
            markdown, latex, ..
        } => Recovered::Math(
            if target == DocumentTarget::Markdown {
                markdown
            } else {
                latex
            }
            .clone(),
        ),
        Inline::Citation { text, identity, .. } => Recovered::Citation {
            handle: identity.handle.clone(),
            label: text.clone(),
            token: (target == DocumentTarget::Latex).then(|| identity.token.clone()),
        },
        Inline::BibliographyCitation { kind, entries, .. } => Recovered::BibliographyCitation {
            kind: *kind,
            keys: entries.iter().map(|entry| entry.key.clone()).collect(),
            label: if target == DocumentTarget::Markdown {
                super::bibliography::citation_label(*kind, entries)
            } else {
                String::new()
            },
            anchors: if target == DocumentTarget::Markdown {
                entries.iter().map(|entry| entry.anchor.clone()).collect()
            } else {
                Vec::new()
            },
        },
        Inline::Mention { text, .. } => Recovered::Mention(text.clone()),
        Inline::Styled { kind, children, .. } => Recovered::Styled {
            kind: *kind,
            children: children
                .iter()
                .filter_map(|child| expected_run(child, target, prose))
                .collect(),
        },
    })
}
#[allow(clippy::too_many_lines)] // Compare one complete candidate inventory, including captions and bodies.
pub(super) fn check_emission(
    plan: &DocumentPlan,
    source: &str,
    target: DocumentTarget,
) -> Result<(), DocumentError> {
    check_coverage(plan, source, target)?;
    if target == DocumentTarget::Markdown && plan.screen.is_some() {
        return check_excerpt_emission(plan, source);
    }
    let marker = if target == DocumentTarget::Markdown {
        "<!-- unit "
    } else {
        "% unit "
    };
    let positions: Vec<_> = source
        .match_indices(marker)
        .filter(|(at, _)| {
            envelope(plan, source, target) && (*at == 0 || source.as_bytes()[at - 1] == b'\n')
        })
        .map(|(at, _)| at)
        .collect();
    let expected = plan.records(target);
    let mut missing = Vec::new();
    let mut unexpected = Vec::new();
    let mut changed = Vec::new();
    let mut actual_records = Vec::new();
    let mut first_range = None;
    for (index, &start) in positions.iter().enumerate() {
        let end = positions.get(index + 1).copied().unwrap_or(source.len());
        let chunk = &source[start..end];
        let newline = chunk.find('\n').unwrap_or(chunk.len());
        let metadata = &chunk[..newline];
        let block = plan
            .blocks
            .iter()
            .find(|block| metadata == block_metadata(plan, block, target));
        let Some(block) = block else {
            actual_records.push(unknown_block(plan, target, metadata, chunk, start..end));
            first_range.get_or_insert(start..end);
            continue;
        };
        let records: Vec<_> = expected
            .iter()
            .filter(|r| r.unit == block.unit)
            .cloned()
            .collect();
        let mut body = &chunk[newline + 1..];
        if target == DocumentTarget::Latex && index + 1 == positions.len() {
            body = body.strip_suffix("\\end{document}\n").unwrap_or(body);
            if !super::bibliography::entries(plan).is_empty() {
                body = body.strip_suffix("\\printbibliography\n").unwrap_or(body);
            }
        }
        let separator = if target == DocumentTarget::Markdown && index + 1 == positions.len() {
            "\n"
        } else {
            "\n\n"
        };
        let framed = body.strip_suffix(separator);
        let (framed, explanation) =
            match framed.and_then(|body| body.split_once("\n\nPending notation: ")) {
                Some((main, explanation)) => (Some(main), Some(explanation)),
                None => (framed, None),
            };
        let pending_expected = pending_records(plan, block, target);
        let pending_actual = recover_pending(plan, block, target, explanation, &pending_expected);
        if pending_actual != pending_expected {
            first_range.get_or_insert(start..end);
        }
        let records: Vec<_> = records
            .into_iter()
            .filter(|r| !matches!(r.kind, EmissionKind::PendingExplanation(_)))
            .collect();
        if let Some(result) = &block.result {
            let value = framed.and_then(|body| recover_result_latex(body, result));
            let recovered_children = value.is_some();
            let mut record = records[0].clone();
            record.value = value.unwrap_or_else(|| framed.unwrap_or(body).into());
            if record != records[0] || plan.blocks.get(index).is_none_or(|b| b.unit != block.unit) {
                first_range.get_or_insert(start..end);
            }
            actual_records.push(record);
            if recovered_children {
                actual_records.extend(records.iter().skip(1).cloned());
            }
            actual_records.extend(pending_actual);
            continue;
        }
        if block.plain.is_some() {
            let value = framed.and_then(|body| recover_plain_latex(body, block));
            let recovered_children = value.is_some()
                && matches!(
                    block.plain,
                    Some(
                        PlainBlock::Itemize { .. }
                            | PlainBlock::FormalNote { .. }
                            | PlainBlock::RefrainBody { .. }
                            | PlainBlock::SeriesList { .. }
                            | PlainBlock::Table(_)
                            | PlainBlock::Equation(_)
                    )
                );
            let mut record = records[0].clone();
            record.value = value.unwrap_or_else(|| framed.unwrap_or(body).into());
            if record != records[0] {
                first_range.get_or_insert(start..end);
            }
            actual_records.push(record);
            if recovered_children {
                actual_records.extend(records.iter().skip(1).cloned());
            }
            actual_records.extend(pending_actual);
            continue;
        }
        if let Some(display) = block.displays.get(&target) {
            let actual = framed
                .and_then(|body| recover_display_block(body, block, display, &records, target));
            if let Some(actual) = actual {
                if actual != records {
                    first_range.get_or_insert(start..end);
                }
                actual_records.extend(actual);
            } else {
                let text = framed.unwrap_or(body);
                if let Some((caption, display)) = text.split_once("\n\n")
                    && let Some(recovered) = recover_block(caption, block, target)
                {
                    let count = records
                        .iter()
                        .position(|r| r.kind == EmissionKind::Body)
                        .expect("display record");
                    actual_records.extend(recovered_records(
                        block,
                        &recovered,
                        &records[..count],
                        target,
                    ));
                    let mut record = records[count].clone();
                    record.value = display.into();
                    actual_records.push(record);
                } else {
                    let mut actual = records[0].clone();
                    actual.value = text.into();
                    actual_records.push(actual);
                }
                first_range.get_or_insert(start..end);
            }
            actual_records.extend(pending_actual);
            continue;
        }
        let recovered = framed.and_then(|body| recover_block(body, block, target));
        if let Some(recovered) = recovered {
            let mut actual = recovered_records(block, &recovered, &records, target);
            if actual == records && recovered != expected_prose_runs(block, target) {
                actual[0].value = chunk.into();
            }
            if actual != records
                || plan
                    .blocks
                    .get(index)
                    .is_none_or(|expected| expected.unit != block.unit)
            {
                first_range.get_or_insert(start..end);
            }
            actual_records.extend(actual);
        } else {
            let mut actual = records[0].clone();
            actual.value = framed.unwrap_or(body).into();
            actual_records.push(actual);
            first_range.get_or_insert(start..end);
        }
        actual_records.extend(pending_actual);
    }
    difference(
        &expected,
        &actual_records,
        &mut missing,
        &mut unexpected,
        &mut changed,
    );
    if !missing.is_empty() || !unexpected.is_empty() || !changed.is_empty() {
        return Err(emission_failure(
            plan,
            target,
            first_range.unwrap_or(source.len()..source.len()),
            AssemblyFault::EmissionMismatch {
                missing,
                unexpected,
                changed,
            },
        ));
    }
    Ok(())
}
fn excerpt_text(source: &str) -> Option<String> {
    let recovered = recover_markdown(source, std::iter::empty())?;
    let [Recovered::Text(value)] = recovered.as_slice() else {
        return None;
    };
    Some(value.clone())
}
fn slot_recovered_text(runs: &[Recovered]) -> Option<String> {
    let mut text = String::new();
    for run in runs {
        match run {
            Recovered::Text(value) | Recovered::Mention(value) => text.push_str(value),
            Recovered::Tag { handle, .. } | Recovered::DocumentaryTag { handle, .. } => {
                text.push_str(handle);
            }
            Recovered::Styled { children, .. } => text.push_str(&slot_recovered_text(children)?),
            Recovered::Virtue { word, .. } => text.push_str(word),
            Recovered::BibliographyCitation { label, .. } => text.push_str(label),
            Recovered::Math(_) => {}
            Recovered::See {
                locator: Some(locator),
                source_command,
                ..
            } => {
                if matches!(source_command.as_deref(), None | Some("\\see" | "\\psee")) {
                    text.push_str("→ ");
                }
                text.push_str(locator);
            }
            _ => return None,
        }
    }
    Some(text)
}

#[allow(clippy::too_many_lines)] // Each checked block form has a separate recovery branch.
pub(super) fn slot_markdown_text(
    plan: &DocumentPlan,
    slot: &ftoo_manifest::corpus::CheckedSlot,
    source: &str,
) -> Result<String, DocumentError> {
    check_excerpt_emission(plan, source)?;
    let start = plan
        .blocks
        .iter()
        .position(|block| {
            block.unit == slot.id()
                || block.unit == format!("{}::paragraph:0", slot.id())
                || matches!(slot.blocks().first(), Some(ftoo_manifest::corpus::SlotBlock::Refrain { unit, .. }) if block.unit == *unit)
                || matches!(slot.blocks().first(), Some(ftoo_manifest::corpus::SlotBlock::Use { unit, role }) if role == "econ" && block.unit == *unit)
        })
        .ok_or_else(|| {
            emission_failure(
                plan,
                DocumentTarget::Markdown,
                0..source.len(),
                AssemblyFault::EmissionMismatch {
                    missing: plan.records(DocumentTarget::Markdown),
                    unexpected: vec![],
                    changed: vec![],
                },
            )
        })?;
    let children = plan
        .blocks
        .get(start..start + slot.blocks().len())
        .ok_or_else(|| {
            emission_failure(
                plan,
                DocumentTarget::Markdown,
                0..source.len(),
                AssemblyFault::EmissionMismatch {
                    missing: plan.records(DocumentTarget::Markdown),
                    unexpected: vec![],
                    changed: vec![],
                },
            )
        })?;
    let mut words = Vec::new();
    let chunks = grouped_excerpt_chunks(plan, source);
    for block in children {
        let body = chunks
            .iter()
            .find_map(|chunk| {
                let (unit, _, _, body) = excerpt_unit(chunk)?;
                (unit == block.unit).then_some(body)
            })
            .ok_or_else(|| {
                emission_failure(
                    plan,
                    DocumentTarget::Markdown,
                    0..source.len(),
                    AssemblyFault::EmissionMismatch {
                        missing: plan.records(DocumentTarget::Markdown),
                        unexpected: vec![],
                        changed: vec![],
                    },
                )
            })?;
        if let Some(result) = &block.result {
            let text = excerpt_result(body, result, &block.unit).ok_or_else(|| {
                emission_failure(
                    plan,
                    DocumentTarget::Markdown,
                    0..source.len(),
                    AssemblyFault::EmissionMismatch {
                        missing: plan.records(DocumentTarget::Markdown),
                        unexpected: vec![],
                        changed: vec![],
                    },
                )
            })?;
            words.push(text);
            continue;
        }
        if let Some(econ) = &block.econ {
            let recovered = excerpt_econ(body, block, econ).ok_or_else(|| {
                emission_failure(
                    plan,
                    DocumentTarget::Markdown,
                    0..source.len(),
                    AssemblyFault::EmissionMismatch {
                        missing: plan.records(DocumentTarget::Markdown),
                        unexpected: vec![],
                        changed: vec![],
                    },
                )
            })?;
            let text = slot_recovered_text(&recovered).ok_or_else(|| {
                emission_failure(
                    plan,
                    DocumentTarget::Markdown,
                    0..source.len(),
                    AssemblyFault::EmissionMismatch {
                        missing: plan.records(DocumentTarget::Markdown),
                        unexpected: vec![],
                        changed: vec![],
                    },
                )
            })?;
            words.push(format!(
                "Economics {}. {} (on {}) {} {} d:{}",
                econ.number, econ.title, econ.reference, text, econ.target, econ.departure
            ));
            continue;
        }
        if block.plain.is_some() {
            let text = excerpt_plain(body, block).ok_or_else(|| {
                emission_failure(
                    plan,
                    DocumentTarget::Markdown,
                    0..source.len(),
                    AssemblyFault::EmissionMismatch {
                        missing: plan.records(DocumentTarget::Markdown),
                        unexpected: vec![],
                        changed: vec![],
                    },
                )
            })?;
            words.push(text.1);
            continue;
        }
        let body = if let Some(depth) = block.depth {
            body.strip_prefix(&format!("{} ", "#".repeat(depth)))
        } else {
            Some(body)
        }
        .ok_or_else(|| {
            emission_failure(
                plan,
                DocumentTarget::Markdown,
                0..source.len(),
                AssemblyFault::EmissionMismatch {
                    missing: plan.records(DocumentTarget::Markdown),
                    unexpected: vec![],
                    changed: vec![],
                },
            )
        })?;
        let recovered = recover_markdown(body, block.runs.iter().flat_map(inline_handles));
        let text = recovered
            .as_deref()
            .and_then(slot_recovered_text)
            .ok_or_else(|| {
                emission_failure(
                    plan,
                    DocumentTarget::Markdown,
                    0..source.len(),
                    AssemblyFault::EmissionMismatch {
                        missing: plan.records(DocumentTarget::Markdown),
                        unexpected: vec![],
                        changed: vec![],
                    },
                )
            })?;
        words.push(text);
    }
    Ok(words.join(" "))
}
fn excerpt_paragraph(source: &str, block: &Block) -> Option<String> {
    let actual = recover_markdown(source, block.runs.iter().flat_map(inline_handles))?;
    (actual == expected_runs(block, DocumentTarget::Markdown))
        .then(|| block.runs.iter().map(canonical_run).collect())
}
fn excerpt_econ(source: &str, block: &Block, econ: &EconPlan) -> Option<Vec<Recovered>> {
    let header = format!(
        "<table>\n<tr>\n<td>\n<p><a id=\"{}\"></a><strong>Economics {}. {}</strong> (on {}<!-- label {} -->)</p><!-- econ {} {} -->\n\n",
        econ.fragment,
        econ.number,
        super::markdown::text(&econ.title),
        super::markdown::text(&econ.reference),
        econ.reference_identity,
        block.unit,
        econ.target
    );
    let footer = format!(
        "\n\n<p align=\"right\">{}<!-- label {} --> · d:{}<!-- label {} --></p>\n</td>\n</tr>\n</table>",
        super::markdown::text(&econ.target),
        econ.target_identity,
        super::markdown::text(&econ.departure),
        econ.departure_identity
    );
    let body = source.strip_prefix(&header)?.strip_suffix(&footer)?;
    let actual = recover_markdown(body, block.runs.iter().flat_map(inline_handles))?;
    (actual == expected_runs(block, DocumentTarget::Markdown)).then_some(actual)
}
fn excerpt_result(source: &str, result: &ResultPlan, unit: &str) -> Option<String> {
    let mut parts = source.split("\n\n");
    let header = parts.next()?;
    let header = if result.key.is_empty() {
        header
    } else {
        header.strip_suffix(&format!(" <a id=\"{}\"></a>", result.fragment))?
    };
    let grade = result
        .grade
        .map_or_else(String::new, |grade| format!(" {}", grade.name()));
    let header = header.strip_suffix(&grade)?;
    let heading = if result.key.is_empty() {
        header
    } else {
        header.strip_suffix(&format!(" · {}", super::markdown::text(&result.key)))?
    };
    let heading = heading.strip_suffix(&super::markdown::text(&result.at_reference()))?;
    let style = if result.kind.strong() { "**" } else { "*" };
    let heading = heading.strip_prefix(style)?.strip_suffix(style)?;
    let kind = result.kind_label();
    let (number, title) = heading
        .strip_prefix(kind)?
        .strip_prefix(' ')?
        .split_once(" (")?;
    if number != result.number || title.strip_suffix(')')? != super::markdown::text(&result.title) {
        return None;
    }
    let mut recovered = vec![
        kind.to_owned(),
        number.into(),
        result.title.clone(),
        result.key.clone(),
    ];
    if let Some(grade) = result.grade {
        recovered.push(grade.name().into());
    }
    let chunks: Vec<_> = parts.collect();
    let mut cursor = 0;
    for (index, expected) in result.children.iter().enumerate() {
        if let Some(grant) = result.grant_at(index) {
            if !grant.matches_markdown(chunks.get(cursor)?) {
                return None;
            }
            cursor += 1;
        }
        let width = match expected {
            super::equation::ResultChildPlan::Use { .. }
            | super::equation::ResultChildPlan::Paragraph(_) => 1,
            super::equation::ResultChildPlan::Equation(eq) => {
                1 + super::equation::render_markdown_with_unit(eq, Some(unit))
                    .0
                    .matches("\n\n")
                    .count()
            }
        };
        let source = chunks.get(cursor..cursor + width)?.join("\n\n");
        cursor += width;
        recovered.push(match expected {
            super::equation::ResultChildPlan::Use { runs, .. }
            | super::equation::ResultChildPlan::Paragraph(runs) => {
                let actual = recover_markdown(&source, runs.iter().flat_map(inline_handles))?;
                let reference: Vec<_> = runs
                    .iter()
                    .filter_map(|run| expected_run(run, DocumentTarget::Markdown, false))
                    .collect();
                if actual != reference {
                    return None;
                }
                slot_recovered_text(&actual)?
            }
            super::equation::ResultChildPlan::Equation(eq) => {
                super::equation::recover_annotated_markdown(&source, eq, unit)?
            }
        });
    }
    if cursor != chunks.len() {
        return None;
    }
    Some(recovered.join(" "))
}

fn list_paragraph(part: &str) -> Option<String> {
    part.split('\n')
        .enumerate()
        .map(|(i, line)| {
            if i == 0 || line.is_empty() {
                Some(line)
            } else {
                line.strip_prefix("  ")
            }
        })
        .collect::<Option<Vec<_>>>()
        .map(|lines| lines.join("\n"))
}

fn recover_series(
    source: &str,
    items: &[SeriesPlan],
    target: DocumentTarget,
    unit: &str,
) -> Option<String> {
    let latex = target == DocumentTarget::Latex;
    let mut body = if latex && items.first()?.kind.is_list() {
        source
            .strip_prefix("\\begin{serieslist}\n")?
            .strip_suffix("\\end{serieslist}")?
    } else {
        source
    };
    let mut words = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let start = if latex {
            item.opening()
        } else {
            item.markdown_opening()
        };
        body = body.strip_prefix(&start)?;
        words.push(item.lead());
        for (position, child) in item.children.iter().enumerate() {
            let raw = if latex {
                if position > 0
                    && match (&item.children[position - 1], child) {
                        (super::equation::ResultChildPlan::Equation(eq), _) => {
                            eq.layout.blank_after
                        }
                        (_, super::equation::ResultChildPlan::Equation(eq)) => {
                            eq.layout.blank_before
                        }
                        _ => true,
                    }
                {
                    body = body.strip_prefix('\n')?;
                }
                let (line, tail) = body.strip_prefix(item.indent())?.split_once('\n')?;
                body = tail;
                line.to_owned()
            } else {
                body = body.strip_prefix("\n\n  ")?;
                let internal = match child {
                    super::equation::ResultChildPlan::Equation(eq) => {
                        super::equation::render_markdown_with_unit(eq, Some(unit))
                            .0
                            .matches("\n\n")
                            .count()
                    }
                    _ => 0,
                };
                let end = body
                    .match_indices("\n\n  ")
                    .nth(internal)
                    .map(|(at, _)| at)
                    .into_iter()
                    .chain(body.find("\n- "))
                    .min()
                    .unwrap_or(body.len());
                let (part, tail) = body.split_at(end);
                body = tail;
                list_paragraph(part)?
            };
            words.push(match child {
                super::equation::ResultChildPlan::Paragraph(runs) => {
                    let recovered = if latex {
                        recover_prose_latex(&raw)?
                    } else {
                        recover_markdown(&raw, runs.iter().flat_map(inline_handles))?
                    };
                    let expected: Vec<_> = runs
                        .iter()
                        .filter_map(|run| expected_run(run, target, latex))
                        .collect();
                    if recovered != expected {
                        return None;
                    }
                    slot_recovered_text(&recovered)?
                }
                super::equation::ResultChildPlan::Equation(eq) if latex => {
                    super::equation::recover_latex(&raw, eq)?
                }
                super::equation::ResultChildPlan::Equation(eq) => {
                    super::equation::recover_annotated_markdown(&raw, eq, unit)?
                }
                super::equation::ResultChildPlan::Use { .. } => return None,
            });
        }
        if latex && !item.kind.is_list() {
            body = body.strip_suffix('\n').unwrap_or(body);
        }
        if !latex && index + 1 < items.len() {
            body = body.strip_prefix('\n')?;
        }
    }
    body.is_empty().then(|| words.join(" "))
}

fn excerpt_plain(source: &str, block: &Block) -> Option<(String, String)> {
    match block.plain.as_ref()? {
        PlainBlock::Table(table) if table.forge_admitted() => {
            let recovered = super::markdown::recover_grid(table, source)?;
            Some((recovered.clone(), recovered))
        }
        PlainBlock::Table(_) => {
            (source == WITHHELD_PASSAGE).then(|| (source.to_owned(), source.to_owned()))
        }
        PlainBlock::Equation(eq) => {
            let recovered = super::equation::recover_annotated_markdown(source, eq, &block.unit)?;
            Some((recovered.clone(), recovered))
        }
        PlainBlock::RefrainBody { .. } => {
            let body = source
                .strip_prefix("<p align=\"center\"><em>")?
                .strip_suffix("</em></p>")?;
            let actual = recover_markdown(body, block.runs.iter().flat_map(inline_handles))?;
            if actual != expected_runs(block, DocumentTarget::Markdown) {
                return None;
            }
            let prose = slot_recovered_text(&actual)?;
            Some((prose.clone(), prose))
        }
        PlainBlock::FormalNote { lead, .. } => {
            let body = source.strip_prefix(&format!("**{lead}** "))?;
            let actual = recover_markdown(body, block.runs.iter().flat_map(inline_handles))?;
            if actual != expected_runs(block, DocumentTarget::Markdown) {
                return None;
            }
            let prose = slot_recovered_text(&actual)?;
            Some((block.runs.iter().map(canonical_run).collect(), prose))
        }
        PlainBlock::Refrain { .. } => {
            let (actual, _, handle, label, role) = excerpt_refrain(source)?;
            if !handle.is_empty()
                || label != block.unit
                || (role == RefrainRole::Quoted) != block.quotation
                || actual != block.runs.iter().map(canonical_run).collect::<String>()
            {
                return None;
            }
            let canonical = block.runs.iter().map(canonical_run).collect();
            Some((canonical, actual))
        }
        PlainBlock::SeriesList { items } => {
            let actual = recover_series(source, items, DocumentTarget::Markdown, &block.unit)?;
            Some((series_text(items, DocumentTarget::Markdown), actual))
        }
        PlainBlock::Itemize { items } => {
            let lines: Vec<_> = source.strip_prefix("- ")?.split("\n- ").collect();
            if lines.len() != items.len() {
                return None;
            }
            let mut words = Vec::new();
            for (body, item) in lines.into_iter().zip(items) {
                let mut paragraphs = body.split("\n\n  ");
                for runs in item {
                    let line = list_paragraph(paragraphs.next()?)?;
                    let actual = recover_markdown(&line, std::iter::empty())?;
                    let expected: Vec<_> = runs
                        .iter()
                        .filter_map(|run| expected_run(run, DocumentTarget::Markdown, false))
                        .collect();
                    if actual != expected {
                        return None;
                    }
                    words.push(slot_recovered_text(&actual)?);
                }
                if paragraphs.next().is_some() {
                    return None;
                }
            }
            let canonical = items
                .iter()
                .flatten()
                .map(|item| item.iter().map(canonical_run).collect::<String>())
                .collect::<Vec<_>>()
                .join(" ");
            Some((canonical, words.join(" ")))
        }
    }
}

pub(super) fn recover_result_latex(source: &str, result: &ResultPlan) -> Option<String> {
    let mut begin = result.opening();
    if let Some(grade) = result.grade {
        use std::fmt::Write as _;
        write!(begin, "\\grade{{{}}}", grade.name()).expect("string write");
    }
    if result.grade_gap {
        begin.push_str("\\PaperGradeGap{-2pt}");
    }
    for effect in &result.effects {
        begin.push_str(effect);
    }
    begin.push('\n');
    let end = format!("\\end{{{}}}", result.kind.name());
    let mut body = source.strip_prefix(&begin)?;
    body = body.strip_suffix(&end)?.strip_suffix('\n')?;
    let mut children = body.lines();
    let mut fields = vec![
        result.kind_label().into(),
        result.number.clone(),
        result.title.clone(),
        result.key.clone(),
    ];
    if let Some(grade) = result.grade {
        fields.push(grade.name().into());
    }
    for (position, expected) in result.children.iter().enumerate() {
        if result.paragraph_break(position) && !children.next()?.is_empty() {
            return None;
        }
        if let Some(grant) = result
            .grants
            .iter()
            .find(|grant| grant.range.start == position)
            && children.next()?.strip_prefix("  ")? != grant.opening
        {
            return None;
        }
        let actual = children.next()?.strip_prefix("  ")?;
        fields.push(match expected {
            super::equation::ResultChildPlan::Use { runs, .. }
            | super::equation::ResultChildPlan::Paragraph(runs) => {
                let recovered = recover_prose_latex(actual)?;
                let reference: Vec<_> = runs
                    .iter()
                    .filter_map(|run| expected_run(run, DocumentTarget::Latex, true))
                    .collect();
                if recovered != reference {
                    return None;
                }
                slot_recovered_text(&recovered)?
            }
            super::equation::ResultChildPlan::Equation(eq) => {
                super::equation::recover_latex(actual, eq)?
            }
        });
        if result
            .grants
            .iter()
            .any(|grant| grant.range.end == position + 1)
            && children.next()? != r"  \end{granting}"
        {
            return None;
        }
    }
    children.next().is_none().then(|| fields.join(" "))
}

fn grouped_excerpt_chunks(plan: &DocumentPlan, source: &str) -> Vec<String> {
    let mut grouped: Vec<String> = Vec::new();
    for chunk in source.split("\n\n") {
        let belongs = grouped.last().is_some_and(|previous| {
            excerpt_unit(previous).is_some_and(|(unit, _, _, _)| {
                plan.blocks
                    .iter()
                    .find(|block| block.unit == unit)
                    .is_some_and(|block| {
                        let expected = if block.econ.is_some() {
                            3
                        } else if let Some(result) = &block.result {
                            1 + result.visible_grants().count()
                                + result
                                    .children
                                    .iter()
                                    .map(|child| match child {
                                        super::equation::ResultChildPlan::Use { .. }
                                        | super::equation::ResultChildPlan::Paragraph(_) => 1,
                                        super::equation::ResultChildPlan::Equation(eq) => {
                                            1 + super::equation::render_markdown_with_unit(
                                                eq,
                                                Some(unit),
                                            )
                                            .0
                                            .matches("\n\n")
                                            .count()
                                        }
                                    })
                                    .sum::<usize>()
                        } else if matches!(
                            block.plain,
                            Some(PlainBlock::SeriesList { .. } | PlainBlock::Itemize { .. })
                        ) {
                            return chunk.starts_with("  ");
                        } else if let Some(PlainBlock::Equation(eq)) = &block.plain {
                            1 + super::equation::render_markdown_with_unit(eq, Some(unit))
                                .0
                                .matches("\n\n")
                                .count()
                        } else {
                            1
                        };
                        previous.matches("\n\n").count() + 1 < expected
                    })
            })
        });
        if belongs {
            let previous = grouped.last_mut().expect("checked preceding block");
            previous.push_str("\n\n");
            previous.push_str(chunk);
        } else {
            grouped.push(chunk.into());
        }
    }
    grouped
}
fn excerpt_unit(source: &str) -> Option<(&str, &str, &str, &str)> {
    let (metadata, body) = source.split_once('\n')?;
    let fields = metadata.strip_prefix("<!-- unit ")?.strip_suffix(" -->")?;
    let mut fields = fields.split_ascii_whitespace();
    let unit = fields.next()?;
    let key = fields.next()?;
    let document = fields.next()?;
    let language_key = fields.next()?;
    let language = fields.next()?;
    (key == "document" && language_key == "language" && fields.next().is_none())
        .then_some((unit, document, language, body))
}
fn excerpt_refrain(source: &str) -> Option<(String, Vec<String>, String, String, RefrainRole)> {
    let mut rest = source.strip_prefix("<p align=\"center\">")?;
    if let Some(after) = rest.strip_prefix("<a href=\"") {
        let (href, after) = after.split_once("\"><em>")?;
        let (prose, after) = after.split_once("</em></a></p>\n<p align=\"right\"><!-- cite ")?;
        let label = after.strip_suffix(" --></p>")?;
        return Some((
            excerpt_text(prose)?,
            vec![href.into()],
            String::new(),
            label.into(),
            RefrainRole::Quoted,
        ));
    }
    let mut anchors = Vec::new();
    while let Some(after) = rest.strip_prefix("<a id=\"") {
        let (fragment, tail) = after.split_once("\"></a>")?;
        anchors.push(fragment.into());
        rest = tail;
    }
    let rest = rest.strip_prefix("<em>")?;
    let (prose, rest) = rest.split_once("</em></p>\n<p align=\"right\">")?;
    if let Some((handle, tail)) = rest.split_once("<!-- label ") {
        let label = tail.strip_suffix(" --></p>")?;
        return Some((
            excerpt_text(prose)?,
            anchors,
            if handle.is_empty() {
                String::new()
            } else {
                excerpt_text(handle)?
            },
            label.into(),
            RefrainRole::Owned,
        ));
    }
    if !anchors.is_empty() {
        return None;
    }
    let rest = rest.strip_prefix("<a href=\"")?;
    let (href, rest) = rest.split_once("\">")?;
    let (handle, rest) = rest.split_once("</a><!-- cite ")?;
    let label = rest.strip_suffix(" --></p>")?;
    Some((
        excerpt_text(prose)?,
        vec![href.into()],
        excerpt_text(handle)?,
        label.into(),
        RefrainRole::Quoted,
    ))
}
#[allow(clippy::too_many_lines)] // The excerpt's ordered blocks and their source ranges form one recovery pass.
fn check_excerpt_emission(plan: &DocumentPlan, source: &str) -> Result<(), DocumentError> {
    let sections = end_matter(plan);
    let references_heading = format!(
        "\n\n{} References\n\n",
        "#".repeat(end_matter_heading_depth(plan))
    );
    let entries = sections
        .iter()
        .find_map(|section| match section {
            EndMatter::References(entries) => Some(*entries),
            EndMatter::Unavailable(_) => None,
        })
        .unwrap_or(&[]);
    let base_source;
    let source = if entries.is_empty() {
        if source.contains(&references_heading) {
            return Err(emission_failure(
                plan,
                DocumentTarget::Markdown,
                0..source.len(),
                AssemblyFault::EmissionMismatch {
                    missing: vec![],
                    unexpected: vec![],
                    changed: vec![],
                },
            ));
        }
        source
    } else {
        let Some((prefix, section)) = source.split_once(&references_heading) else {
            return Err(emission_failure(
                plan,
                DocumentTarget::Markdown,
                0..source.len(),
                AssemblyFault::EmissionMismatch {
                    missing: plan.records(DocumentTarget::Markdown),
                    unexpected: vec![],
                    changed: vec![],
                },
            ));
        };
        if !super::bibliography::recover_screen(section, entries) {
            return Err(emission_failure(
                plan,
                DocumentTarget::Markdown,
                prefix.len()..source.len(),
                AssemblyFault::EmissionMismatch {
                    missing: plan.records(DocumentTarget::Markdown),
                    unexpected: vec![],
                    changed: vec![],
                },
            ));
        }
        base_source = format!("{prefix}\n");
        &base_source
    };
    let screen = plan.screen.as_ref().expect("screen plan");
    let expected = plan.records(DocumentTarget::Markdown);
    if !envelope(plan, source, DocumentTarget::Markdown) {
        return Err(emission_failure(
            plan,
            DocumentTarget::Markdown,
            source.len()..source.len(),
            AssemblyFault::EmissionMismatch {
                missing: expected,
                unexpected: vec![],
                changed: vec![],
            },
        ));
    }
    let mut actual = Vec::new();
    let mut first_range = None;
    let start = source.find("<!-- unit ").unwrap_or(source.len());
    let mut cursor = start;
    let mut body_index = 0;
    for owned in grouped_excerpt_chunks(
        plan,
        source[start..]
            .strip_suffix('\n')
            .expect("checked envelope"),
    ) {
        let chunk = owned.as_str();
        let range = cursor..cursor + chunk.len();
        cursor = range.end + 2;
        let before = actual.len();
        if let Some((unit, document, language, body)) = excerpt_unit(chunk) {
            if document != plan.document {
                actual.push(unknown_block(
                    plan,
                    DocumentTarget::Markdown,
                    chunk.split_once('\n').map_or(chunk, |(head, _)| head),
                    chunk,
                    range.clone(),
                ));
                first_range.get_or_insert(range);
                continue;
            }
            if let Some((index, block)) = plan
                .blocks
                .iter()
                .enumerate()
                .find(|(_, block)| block.unit == unit)
            {
                let kind = if block.depth.is_some() {
                    EmissionKind::Heading
                } else {
                    EmissionKind::Paragraph
                };
                let econ_recovered = block
                    .econ
                    .as_ref()
                    .and_then(|econ| excerpt_econ(body, block, econ));
                let text = if let Some(result) = &block.result {
                    excerpt_result(body, result, &block.unit)
                } else if block.plain.is_some() {
                    excerpt_plain(body, block).map(|(canonical, _)| canonical)
                } else if let Some(depth) = block.depth {
                    body.strip_prefix(&format!("{} ", "#".repeat(depth)))
                        .and_then(excerpt_text)
                } else if block.econ.is_some() {
                    econ_recovered
                        .as_ref()
                        .map(|_| block.runs.iter().map(canonical_run).collect())
                } else if block.paragraph {
                    excerpt_paragraph(body, block)
                } else if block.equation {
                    recover_block(body, block, DocumentTarget::Markdown)
                        .map(|_| block.runs.iter().map(canonical_run).collect())
                } else {
                    excerpt_refrain(body).map(|value| value.0)
                };
                let recovered_children = text.is_some();
                actual.push(EmissionRecord {
                    kind,
                    unit: unit.into(),
                    language: language.into(),
                    target: DocumentTarget::Markdown,
                    occurrence: None,
                    value: text.unwrap_or_else(|| body.into()),
                    site: block.site.clone(),
                });
                if recovered_children
                    && (block.result.is_some()
                        || matches!(
                            block.plain,
                            Some(
                                PlainBlock::Itemize { .. }
                                    | PlainBlock::FormalNote { .. }
                                    | PlainBlock::RefrainBody { .. }
                                    | PlainBlock::SeriesList { .. }
                                    | PlainBlock::Table(_)
                                    | PlainBlock::Equation(_)
                            )
                        ))
                {
                    actual.extend(
                        expected
                            .iter()
                            .filter(|record| record.unit == block.unit)
                            .skip(1)
                            .cloned(),
                    );
                }
                if index > 0 {
                    if block.paragraph || block.equation {
                        if let Some(found) = if block.econ.is_some() {
                            econ_recovered.clone()
                        } else if block.equation {
                            recover_block(body, block, DocumentTarget::Markdown)
                        } else {
                            recover_markdown(body, block.runs.iter().flat_map(inline_handles))
                        } {
                            let mut planned = Vec::new();
                            flatten_runs(&block.runs, &mut planned);
                            let mut parts = Vec::new();
                            recovery_parts(&found, &mut parts);
                            let leaves = parts.into_iter().filter_map(|part| match part {
                                RecoveryPart::Run(run) => Some(run),
                                _ => None,
                            });
                            for (run, recovered) in planned
                                .into_iter()
                                .filter(|run| !matches!(run, Inline::Styled { .. }))
                                .zip(leaves.cloned())
                            {
                                let (kind, value, site) = match (run, recovered) {
                                    (
                                        Inline::PaperTag { site, .. },
                                        Recovered::Tag { label, .. },
                                    ) => (EmissionKind::Tag, label, site),
                                    (
                                        Inline::DocumentaryPaperTag { value, site, .. },
                                        Recovered::DocumentaryTag { handle, key },
                                    ) if handle == value.spelling && key == value.key => (
                                        EmissionKind::DocumentaryTag { key: key.clone() },
                                        key,
                                        site,
                                    ),
                                    (Inline::Mention { site, .. }, Recovered::Mention(value)) => {
                                        (EmissionKind::Mention, value, site)
                                    }
                                    (
                                        Inline::Math {
                                            key,
                                            site,
                                            markdown,
                                            ..
                                        },
                                        Recovered::Math(body),
                                    ) if body == *markdown => {
                                        (EmissionKind::Math, key.clone(), site)
                                    }
                                    (
                                        Inline::See { label, site, .. },
                                        Recovered::See {
                                            locator: Some(locator),
                                            href: Some(href),
                                            ..
                                        },
                                    ) => (
                                        EmissionKind::See {
                                            target: label.clone(),
                                        },
                                        format!("{locator}\t{href}"),
                                        site,
                                    ),
                                    (
                                        Inline::Virtue { key, site, .. },
                                        Recovered::Virtue {
                                            word,
                                            key: Some(found_key),
                                            href: Some(href),
                                            ..
                                        },
                                    ) if key == &found_key => (
                                        EmissionKind::Virtue { key: key.clone() },
                                        format!("{word}\t{href}"),
                                        site,
                                    ),
                                    (
                                        Inline::BibliographyCitation { site, .. },
                                        Recovered::BibliographyCitation {
                                            kind,
                                            keys,
                                            label,
                                            anchors,
                                        },
                                    ) => (
                                        EmissionKind::BibliographyCitation {
                                            kind,
                                            keys,
                                            anchors,
                                        },
                                        label,
                                        site,
                                    ),
                                    _ => continue,
                                };
                                actual.push(EmissionRecord {
                                    kind,
                                    unit: unit.into(),
                                    language: language.into(),
                                    target: DocumentTarget::Markdown,
                                    occurrence: site.occurrence,
                                    value,
                                    site: site.clone(),
                                });
                            }
                        }
                    } else if matches!(block.plain, Some(PlainBlock::Itemize { .. })) {
                        // The list has no public destination.
                    } else if let Some((_, destinations, handle, label, role)) =
                        excerpt_refrain(body)
                    {
                        let site = screen.refrains
                            [refrain_index(&plan.blocks, index).expect("refrain")]
                        .site
                        .clone();
                        for destination in destinations {
                            let kind = if role == RefrainRole::Quoted {
                                let planned = screen.refrains
                                    [refrain_index(&plan.blocks, index).expect("refrain")]
                                .quotation
                                .as_ref();
                                let (owner, language, fragment) = if let Some(planned) = planned
                                    && planned.href == destination
                                    && handle.is_empty()
                                {
                                    (
                                        planned.owner_document.as_str(),
                                        planned.language.as_str(),
                                        planned.fragment.as_str(),
                                    )
                                } else {
                                    let (owner, language, fragment, _) = parse_public_href(
                                        &destination,
                                    )
                                    .unwrap_or(("", "", "", String::new()));
                                    (owner, language, fragment)
                                };
                                EmissionKind::QuotationLink {
                                    owner_document: owner.into(),
                                    language: language.into(),
                                    reader_path: format!(
                                        "generated/documents/{owner}/{language}.md"
                                    ),
                                    fragment: fragment.into(),
                                }
                            } else {
                                EmissionKind::PublicAnchor {
                                    fragment: destination.clone(),
                                }
                            };
                            actual.push(EmissionRecord {
                                kind,
                                unit: unit.into(),
                                language: language.into(),
                                target: DocumentTarget::Markdown,
                                occurrence: refrain_index(&plan.blocks, index),
                                value: destination,
                                site: site.clone(),
                            });
                        }
                        if !handle.is_empty() {
                            actual.push(EmissionRecord {
                                kind: EmissionKind::RefrainHandle {
                                    role,
                                    handle: handle.clone(),
                                    bound_label: label,
                                },
                                unit: unit.into(),
                                language: language.into(),
                                target: DocumentTarget::Markdown,
                                occurrence: refrain_index(&plan.blocks, index),
                                value: handle,
                                site,
                            });
                        }
                    }
                    body_index += 1;
                }
            } else {
                actual.push(unknown_block(
                    plan,
                    DocumentTarget::Markdown,
                    chunk.split_once('\n').map_or(chunk, |(head, _)| head),
                    chunk,
                    range.clone(),
                ));
            }
        } else if chunk
            == format!(
                "{} References to unavailable content",
                "#".repeat(end_matter_heading_depth(plan))
            )
        {
            actual.push(EmissionRecord {
                kind: EmissionKind::IndexHeading,
                unit: String::new(),
                language: plan.language.clone(),
                target: DocumentTarget::Markdown,
                occurrence: None,
                value: chunk.into(),
                site: plan.blocks[0].site.clone(),
            });
        } else if let Some(rest) = chunk.strip_prefix("<a id=\"") {
            let entry = rest.split_once("\"></a>");
            let (fragment, value) = entry.unwrap_or(("", chunk));
            actual.push(EmissionRecord {
                kind: EmissionKind::IndexEntry {
                    fragment: fragment.into(),
                },
                unit: String::new(),
                language: plan.language.clone(),
                target: DocumentTarget::Markdown,
                occurrence: None,
                value: excerpt_text(value).unwrap_or_else(|| value.into()),
                site: plan.blocks[0].site.clone(),
            });
        } else {
            let gap_index = body_index;
            let position = if gap_index == 0 {
                GapPosition::Before
            } else if gap_index + 1 == plan.blocks.len() {
                GapPosition::After
            } else {
                GapPosition::Between
            };
            let site = screen
                .gaps
                .get(gap_index)
                .unwrap_or(&screen.gaps[0])
                .site
                .clone();
            actual.push(EmissionRecord {
                kind: EmissionKind::Gap {
                    index: gap_index,
                    position,
                },
                unit: String::new(),
                language: plan.language.clone(),
                target: DocumentTarget::Markdown,
                occurrence: Some(gap_index),
                value: excerpt_text(chunk).unwrap_or_else(|| chunk.into()),
                site,
            });
        }
        if expected.get(before..actual.len()) != Some(&actual[before..]) {
            first_range.get_or_insert(range);
        }
    }
    let (mut missing, mut unexpected, mut changed) = (vec![], vec![], vec![]);
    difference(
        &expected,
        &actual,
        &mut missing,
        &mut unexpected,
        &mut changed,
    );
    if missing.is_empty() && unexpected.is_empty() && changed.is_empty() {
        return Ok(());
    }
    Err(emission_failure(
        plan,
        DocumentTarget::Markdown,
        first_range.unwrap_or(start..source.len()),
        AssemblyFault::EmissionMismatch {
            missing,
            unexpected,
            changed,
        },
    ))
}
fn emission_failure(
    plan: &DocumentPlan,
    target: DocumentTarget,
    bytes: std::ops::Range<usize>,
    fault: AssemblyFault,
) -> DocumentError {
    super::failure(
        RuleId::M055,
        AssemblyStage::Emission,
        AssemblySite::Generated {
            path: format!(
                "generated/documents/{}/{}.{}",
                plan.document,
                plan.language,
                if target == DocumentTarget::Markdown {
                    "labels.md"
                } else {
                    "tex"
                }
            ),
            bytes,
            origins: plan.origins(target),
        },
        fault,
    )
}
fn unknown_block(
    plan: &DocumentPlan,
    target: DocumentTarget,
    metadata: &str,
    chunk: &str,
    bytes: std::ops::Range<usize>,
) -> EmissionRecord {
    let mut site = super::input::site(&format!(
        "generated/documents/{}/{}.{}",
        plan.document,
        plan.language,
        if target == DocumentTarget::Markdown {
            "labels.md"
        } else {
            "tex"
        }
    ));
    site.anchor = ftoo_manifest::SourceAnchor::Bytes(bytes.start, bytes.end);
    let fields = metadata
        .strip_prefix("<!-- unit ")
        .or_else(|| metadata.strip_prefix("% unit "))
        .unwrap_or("");
    EmissionRecord {
        kind: EmissionKind::Paragraph,
        unit: fields.split_ascii_whitespace().next().unwrap_or("").into(),
        language: fields.split_ascii_whitespace().nth(4).unwrap_or("").into(),
        target,
        occurrence: None,
        value: chunk.into(),
        site,
    }
}
fn block_metadata(plan: &DocumentPlan, block: &Block, target: DocumentTarget) -> String {
    if target == DocumentTarget::Markdown {
        format!(
            "<!-- unit {} document {} language {} -->",
            block.unit, plan.document, plan.language
        )
    } else {
        format!(
            "% unit {} document {} language {}",
            block.unit, plan.document, plan.language
        )
    }
}
fn envelope(plan: &DocumentPlan, source: &str, target: DocumentTarget) -> bool {
    source.starts_with(&coverage_prefix(plan, target))
        && if target == DocumentTarget::Markdown {
            source.ends_with('\n') && !source.ends_with("\n\n")
        } else if !super::bibliography::entries(plan).is_empty() {
            source.ends_with("\\printbibliography\n\\end{document}\n")
        } else {
            source.ends_with("\\end{document}\n")
        }
}

pub(super) struct DisplayBody {
    pub source: String,
    pub layout: ftoo_manifest::DisplayLayout,
    pub regions: Vec<Block>,
    pub site: UnitSite,
}
pub(super) struct Block {
    pub pending_names:
        BTreeMap<(DocumentTarget, ftoo_manifest::DefinitionId), Vec<super::PendingReaderName>>,
    pub displays: BTreeMap<DocumentTarget, DisplayBody>,
    pub unit: String,
    pub depth: Option<usize>,
    pub quotation: bool,
    pub paragraph: bool,
    pub equation: bool,
    pub econ: Option<EconPlan>,
    pub result: Option<ResultPlan>,
    pub plain: Option<PlainBlock>,
    pub site: UnitSite,
    pub runs: Vec<Inline>,
}
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum EntryKind {
    Series(ftoo_manifest::corpus::SeriesFamily),
    Appendix,
    Gateway,
}

impl EntryKind {
    pub(super) fn is_list(self) -> bool {
        matches!(self, Self::Series(_))
    }

    pub(super) fn command(self) -> &'static str {
        match self {
            Self::Series(family) => family.command(),
            Self::Appendix => "appblock",
            Self::Gateway => "gateway",
        }
    }
}

#[derive(Clone)]
pub(super) struct SeriesPlan {
    pub kind: EntryKind,
    pub key: String,
    pub title: String,
    pub number: String,
    pub fragment: String,
    pub children: Vec<super::equation::ResultChildPlan>,
}

type EntrySource<'a> = (
    EntryKind,
    &'a str,
    &'a [ftoo_manifest::corpus::SlotRun],
    &'a [ftoo_manifest::corpus::ResultChild],
);

pub(super) fn numbered_entries(block: &ftoo_manifest::corpus::SlotBlock) -> Vec<EntrySource<'_>> {
    use ftoo_manifest::corpus::SlotBlock;
    match block {
        SlotBlock::SeriesList { items } => items
            .iter()
            .map(|item| {
                (
                    EntryKind::Series(item.family),
                    item.key.as_str(),
                    item.title.as_slice(),
                    item.children.as_slice(),
                )
            })
            .collect(),
        SlotBlock::Gateway { key, title } => vec![(EntryKind::Gateway, key, title, &[])],
        SlotBlock::AppBlock {
            key,
            title,
            children,
        } => {
            vec![(EntryKind::Appendix, key, title, children)]
        }
        _ => Vec::new(),
    }
}

pub(super) fn series_text(items: &[SeriesPlan], target: DocumentTarget) -> String {
    let mut words = Vec::new();
    for item in items {
        words.push(item.lead());
        for child in &item.children {
            words.push(match child {
                super::equation::ResultChildPlan::Paragraph(runs) => {
                    if target == DocumentTarget::Markdown {
                        runs.iter().map(canonical_run).collect::<String>()
                    } else {
                        let decoded: Vec<_> = runs
                            .iter()
                            .filter_map(|run| {
                                expected_run(run, target, target == DocumentTarget::Latex)
                            })
                            .collect();
                        slot_recovered_text(&decoded).expect("checked series child")
                    }
                }
                super::equation::ResultChildPlan::Equation(eq) => super::equation::render_latex(eq),
                super::equation::ResultChildPlan::Use { .. } => unreachable!("checked series leaf"),
            });
        }
    }
    words.join(" ")
}

impl SeriesPlan {
    pub(super) fn indent(&self) -> &'static str {
        if self.kind.is_list() { "    " } else { "" }
    }

    pub(super) fn opening(&self) -> String {
        let margin = if self.kind.is_list() { "  " } else { "" };
        let end = if self.kind == EntryKind::Appendix
            && self
                .children
                .first()
                .is_some_and(|child| child.paragraph().is_some())
        {
            ""
        } else {
            "\n"
        };
        format!(
            "{margin}\\{}{{{}}}{{{}}}{end}",
            self.kind.command(),
            self.key,
            self.title
        )
    }

    pub(super) fn display_parent(&self) -> super::equation::DisplayParent {
        match self.kind {
            EntryKind::Appendix => super::equation::DisplayParent::Appendix,
            EntryKind::Series(_) | EntryKind::Gateway => super::equation::DisplayParent::Series,
        }
    }

    pub(super) fn markdown_opening(&self) -> String {
        let prefix = match self.kind {
            EntryKind::Series(_) => "- **",
            EntryKind::Gateway => "# ",
            EntryKind::Appendix => "**",
        };
        let suffix = if self.kind == EntryKind::Gateway {
            ""
        } else {
            "**"
        };
        format!(
            "{prefix}{}{suffix} <a id=\"{}\"></a>",
            super::markdown::text(&self.lead()),
            self.fragment
        )
    }

    pub(super) fn lead(&self) -> String {
        if self.kind == EntryKind::Gateway {
            return format!("Gateway {}: {}", self.number, self.title);
        }
        if self.kind == EntryKind::Appendix {
            return format!("{} — {}", self.number, self.title);
        }
        format!("{} · {}", self.number, self.title)
    }
}

/// Preserve the inherited paragraph layout on the paper route only.
pub(super) fn formal_opening(layout: &[String]) -> String {
    let mut text = "\\formalfoot{".to_owned();
    if !layout.is_empty() {
        text.push_str("\\PaperParagraph{");
        text.push_str(&layout.join(","));
        text.push('}');
    }
    text
}

#[derive(Clone)]
pub(super) enum PlainBlock {
    Table(Box<super::display::Grid>),
    RefrainBody { companion: bool },
    FormalNote { layout: Vec<String>, lead: String },
    SeriesList { items: Vec<SeriesPlan> },
    Refrain { quoted: bool },
    Itemize { items: Vec<Vec<Vec<Inline>>> },
    Equation(Box<super::equation::EquationPlan>),
}
#[derive(Clone, Debug)]
pub(super) struct EconPlan {
    pub target: String,
    pub target_identity: String,
    pub title: String,
    pub number: String,
    pub reference: String,
    pub reference_identity: String,
    pub departure: String,
    pub departure_identity: String,
    pub stops_at: String,
    pub citations: Vec<String>,
    pub fragment: String,
}
#[derive(Clone)]
pub(super) struct GrantSpan {
    pub constants: String,
    pub explanation: String,
    pub range: std::ops::Range<usize>,
    pub opening: String,
}

fn grant_explanation(runs: &[ftoo_manifest::corpus::SlotRun]) -> Option<String> {
    if runs.is_empty() {
        Some(String::new())
    } else {
        box_title(runs)
    }
}

#[test]
fn split_grant_explanation_is_refused() {
    use ftoo_manifest::corpus::SlotRun::Text;
    assert_eq!(grant_explanation(&[]).as_deref(), Some(""));
    assert_eq!(
        grant_explanation(&[Text("one".into())]).as_deref(),
        Some("one")
    );
    assert!(grant_explanation(&[Text("one ".into()), Text("debt".into())]).is_none());
}

fn box_title(title: &[ftoo_manifest::corpus::SlotRun]) -> Option<String> {
    match title {
        [ftoo_manifest::corpus::SlotRun::Text(value)] => Some(value.clone()),
        _ => None,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum ContainerKind {
    Result(ftoo_manifest::corpus::ResultKind),
    Statement,
    Epist { reference: String, locator: String },
}

impl ContainerKind {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Result(kind) => kind.name(),
            Self::Statement => "statement",
            Self::Epist { .. } => "epist",
        }
    }

    pub(super) fn strong(&self) -> bool {
        use ftoo_manifest::corpus::ResultKind;
        !matches!(self, Self::Result(ResultKind::Insight | ResultKind::Remark))
    }
}

#[derive(Clone)]
pub(super) struct ResultPlan {
    pub grants: Vec<GrantSpan>,
    pub registered: bool,
    pub kind: ContainerKind,
    pub key: String,
    pub title: String,
    pub number: String,
    pub grade: Option<ftoo_manifest::corpus::ResultGradeCode>,
    pub grade_gap: bool,
    pub effects: Vec<String>,
    pub children: Vec<super::equation::ResultChildPlan>,
    pub fragment: String,
}
impl GrantSpan {
    pub(super) fn lead(&self) -> (&str, String) {
        (&self.constants, format!(" — {})", self.explanation))
    }

    pub(super) fn matches_markdown(&self, chunk: &str) -> bool {
        chunk == self.markdown()
    }

    pub(super) fn markdown(&self) -> String {
        let (key, tail) = self.lead();
        format!("(granting *{key}*{}", super::markdown::text(&tail))
    }
}

fn observed_norms(runs: &[Inline]) -> bool {
    let [
        Inline::Text(_),
        Inline::Math {
            markdown: first, ..
        },
        Inline::Text(_),
        Inline::Math {
            markdown: second, ..
        },
        Inline::Text(_),
        Inline::Math {
            markdown: third, ..
        },
        Inline::Text(_),
    ] = runs
    else {
        return false;
    };
    super::html_recovery::quoted_screen(first)
        && first == third
        && second.strip_suffix(">0") == Some(first.as_str())
}

impl ResultPlan {
    pub(super) fn visible_grants(&self) -> impl Iterator<Item = &GrantSpan> {
        self.grants
            .iter()
            .filter(|grant| !grant.explanation.is_empty())
    }

    pub(super) fn grant_at(&self, index: usize) -> Option<&GrantSpan> {
        self.visible_grants()
            .find(|grant| grant.range.start == index)
    }

    pub(super) fn admitted_grants(&self) -> bool {
        use super::equation::{DisplayParent, ResultChildPlan, markdown_admitted};
        if self.grants.is_empty() {
            return true;
        }
        let [grant] = self.grants.as_slice() else {
            return false;
        };
        if grant.constants == "c:nu"
            && grant.explanation.replace('’', "'")
                == "the baseline converter is the ledger's one open debt: the registry posts its dimension, and what stays open is its calibration"
            && grant.range == (1..2)
        {
            return matches!(self.children.as_slice(), [
                ResultChildPlan::Paragraph(_), ResultChildPlan::Equation(eq), ResultChildPlan::Paragraph(runs)
            ] if (super::equation::scoped_parent(eq, DisplayParent::Granting) || markdown_admitted(eq,DisplayParent::Granting) && super::equation::html_admitted(eq,DisplayParent::Granting)) && observed_norms(runs));
        }
        grant.explanation.is_empty()
            && grant.constants == "c:Gstar"
            && grant.range == (1..2)
            && matches!(self.children.as_slice(), [
                ResultChildPlan::Paragraph(_),
                ResultChildPlan::Equation(eq),
                ResultChildPlan::Paragraph(_)
            ] if markdown_admitted(eq, DisplayParent::Granting))
    }

    pub(super) fn equation_parent(&self) -> super::equation::DisplayParent {
        match self.kind {
            ContainerKind::Result(kind) if self.grants.is_empty() => {
                super::equation::DisplayParent::Result(kind)
            }
            _ => super::equation::DisplayParent::Granting,
        }
    }

    pub(super) fn admits_display(&self, eq: &super::equation::EquationPlan) -> bool {
        if self.grants.is_empty()
            && let ContainerKind::Result(kind) = &self.kind
        {
            return super::equation::markdown_admitted(
                eq,
                super::equation::DisplayParent::Result(*kind),
            );
        }
        self.admitted_grants() && self.grants.iter().any(|grant| {
            matches!(&self.children[grant.range.start], super::equation::ResultChildPlan::Equation(child) if std::ptr::eq(child, eq))
        })
    }

    pub(super) fn paragraph_break(&self, position: usize) -> bool {
        use super::equation::ResultChildPlan::Equation;
        position > 0
            && match (&self.children[position - 1], &self.children[position]) {
                (Equation(left), _) => left.layout.blank_after,
                (_, Equation(right)) => right.layout.blank_before,
                _ => true,
            }
    }
    pub(super) fn opening(&self) -> String {
        match &self.kind {
            ContainerKind::Result(kind) => {
                format!("\\begin{{{}}}[{}]", kind.name(), self.tex_header())
            }
            ContainerKind::Statement => {
                format!("\\begin{{statement}}{{{}}}{{{}}}", self.key, self.title)
            }
            ContainerKind::Epist { reference, .. } => format!(
                "\\begin{{epist}}[label={}, title={{{}}}, ref={reference}]",
                self.key, self.title
            ),
        }
    }

    pub(super) fn tex_header(&self) -> String {
        if self.registered {
            format!("\\hdr{{{}}}", self.key)
        } else if self.key.is_empty() {
            format!("\\hdrtitleonly{{{}}}", self.title)
        } else {
            format!("\\hdrunbacked{{{}}}{{{}}}", self.title, self.key)
        }
    }

    pub(super) fn at_reference(&self) -> String {
        match &self.kind {
            ContainerKind::Epist { locator, .. } if observing_fixture() => {
                format!(" (at {locator})")
            }
            ContainerKind::Epist { reference, locator } => format!(" (at {reference} ({locator}))"),
            _ => String::new(),
        }
    }

    pub(super) fn suffix(&self) -> String {
        let mut suffix = self.at_reference();
        if !self.key.is_empty() {
            use std::fmt::Write as _;
            write!(suffix, " · {}", self.key).expect("string write");
        }
        if let Some(grade) = self.grade {
            suffix.push(' ');
            suffix.push_str(grade.name());
        }
        suffix
    }

    pub(super) fn attributes(&self) -> Vec<(&'static str, &str)> {
        let mut attrs = vec![("class", "result")];
        if !self.key.is_empty() {
            attrs.push(("id", self.fragment.as_str()));
        }
        attrs
    }

    pub(super) fn kind_label(&self) -> &'static str {
        let kind = match self.kind {
            ContainerKind::Result(kind) => kind,
            ContainerKind::Statement => return "Statement",
            ContainerKind::Epist { .. } => return "Epistemology",
        };
        match kind {
            ftoo_manifest::corpus::ResultKind::Insight => "Insight",
            ftoo_manifest::corpus::ResultKind::Remark => "Remark",
            ftoo_manifest::corpus::ResultKind::Definition => "Definition",
            ftoo_manifest::corpus::ResultKind::Theorem => "Theorem",
            ftoo_manifest::corpus::ResultKind::Proposition => "Proposition",
            ftoo_manifest::corpus::ResultKind::Lemma => "Lemma",
            ftoo_manifest::corpus::ResultKind::Corollary => "Corollary",
            ftoo_manifest::corpus::ResultKind::Postulate => "Postulate",
        }
    }
    fn record_value(&self, target: DocumentTarget) -> String {
        let mut fields = vec![
            self.kind_label().to_owned(),
            self.number.clone(),
            self.title.clone(),
            self.key.clone(),
        ];
        if let Some(grade) = self.grade {
            fields.push(grade.name().into());
        }
        for child in &self.children {
            fields.push(match child {
                super::equation::ResultChildPlan::Use { runs, .. }
                | super::equation::ResultChildPlan::Paragraph(runs) => {
                    let recovered: Vec<_> = runs
                        .iter()
                        .filter_map(|run| {
                            expected_run(run, target, target == DocumentTarget::Latex)
                        })
                        .collect();
                    slot_recovered_text(&recovered).expect("checked result child")
                }
                super::equation::ResultChildPlan::Equation(eq) => super::equation::render_latex(eq),
            });
        }
        fields.join(" ")
    }
}

#[cfg(test)]
mod result_recovery_tests {
    use super::{DocumentTarget, Inline, ResultPlan, excerpt_result, recover_result_latex};
    use ftoo_manifest::corpus::{ResultGradeCode, ResultKind};

    #[test]
    fn equal_text_changed_item_tree_refuses() {
        use super::{EntryKind, Inline, SeriesPlan, recover_series};
        use crate::documents::equation::ResultChildPlan;
        use ftoo_manifest::corpus::SeriesFamily;
        let item = |key: &str, number: &str, body: &[&str]| SeriesPlan {
            kind: EntryKind::Series(SeriesFamily::Theorem),
            key: key.into(),
            number: number.into(),
            title: "Same".into(),
            fragment: format!("item-{number}"),
            children: body
                .iter()
                .map(|value| ResultChildPlan::Paragraph(vec![Inline::Text((*value).into())]))
                .collect(),
        };
        let items = [
            item("T:a", "T1", &["First.", "Same."]),
            item("T:b", "T2", &["Last."]),
        ];
        let markdown = "- **T1 · Same** <a id=\"item-T1\"></a>\n\n  First.\n\n  Same.\n- **T2 · Same** <a id=\"item-T2\"></a>\n\n  Last.";
        let latex = "\\begin{serieslist}\n  \\titem{T:a}{Same}\n    First.\n\n    Same.\n  \\titem{T:b}{Same}\n    Last.\n\\end{serieslist}";
        let markdown_ok =
            |value: &str| recover_series(value, &items, DocumentTarget::Markdown, "unit").is_some();
        let latex_ok =
            |value: &str| recover_series(value, &items, DocumentTarget::Latex, "unit").is_some();
        assert!(markdown_ok(markdown));
        assert!(latex_ok(latex));
        assert!(!latex_ok(&latex.replace("\n\n", "\n")));
        for change in [
            markdown.replace("\n  Same.", "\n Same."),
            markdown.replace("item-T2", "item-T1"),
            markdown.replace("T2 ·", "W2 ·"),
            markdown.replace("\n- **T2", "\n  **T2"),
        ] {
            assert!(!markdown_ok(&change));
        }
        let moved = latex
            .replace("    Same.\n", "")
            .replace("    Last.", "    Same.\n    Last.");
        assert!(!latex_ok(&moved));
        assert!(!latex_ok(&latex.replace("\\titem", "\\witem")));
        assert!(!latex_ok(&latex.replace("T:b", "T:a")));
    }

    #[test]
    fn result_header_weight_follows_the_declared_style() {
        use ftoo_manifest::corpus::ResultKind;
        for kind in [
            ResultKind::Definition,
            ResultKind::Theorem,
            ResultKind::Proposition,
            ResultKind::Lemma,
            ResultKind::Corollary,
            ResultKind::Postulate,
        ] {
            assert!(super::ContainerKind::Result(kind).strong());
        }
        for kind in [ResultKind::Insight, ResultKind::Remark] {
            assert!(!super::ContainerKind::Result(kind).strong());
        }
        assert!(super::ContainerKind::Statement.strong());
    }

    #[test]
    fn result_recovery_rejects_changed_header_child_and_order() {
        let result = ResultPlan {
            grants: Vec::new(),
            registered: true,
            kind: super::ContainerKind::Result(ResultKind::Insight),
            key: "f:pool".into(),
            title: "Coherence pools, independence weighs".into(),
            number: "2.13".into(),
            grade: Some(ResultGradeCode::ContAnch),
            grade_gap: false,
            effects: Vec::new(),
            children: vec![super::super::equation::ResultChildPlan::Paragraph(vec![
                Inline::Text("Coherence pools the value; independence supplies the weight.".into()),
            ])],
            fragment: "result-f-pool".into(),
        };
        let latex = "\\begin{insight}[\\hdr{f:pool}]\\grade{cont-anch}\n  Coherence pools the value; independence supplies the weight.\n\\end{insight}";
        let markdown = "*Insight 2.13 (Coherence pools, independence weighs)* · f:pool cont-anch <a id=\"result-f-pool\"></a>\n\nCoherence pools the value; independence supplies the weight.";
        assert_eq!(
            recover_result_latex(latex, &result),
            Some(result.record_value(DocumentTarget::Latex))
        );
        assert_eq!(
            excerpt_result(markdown, &result, "unit:test"),
            Some(result.record_value(DocumentTarget::Markdown))
        );
        let mut authored = result.clone();
        authored.registered = false;
        let keyed = latex.replace(
            "\\hdr{f:pool}",
            "\\hdrunbacked{Coherence pools, independence weighs}{f:pool}",
        );
        assert!(recover_result_latex(&keyed, &authored).is_some());
        assert!(recover_result_latex(latex, &authored).is_none());
        authored.key.clear();
        authored.fragment.clear();
        let plain = latex.replace(
            "\\hdr{f:pool}",
            "\\hdrtitleonly{Coherence pools, independence weighs}",
        );
        assert!(recover_result_latex(&plain, &authored).is_some());
        assert!(recover_result_latex(&keyed, &authored).is_none());
        let unkeyed = markdown
            .replace(" · f:pool", "")
            .replace(" <a id=\"result-f-pool\"></a>", "");
        assert!(excerpt_result(&unkeyed, &authored, "unit:test").is_some());
        assert!(excerpt_result(markdown, &authored, "unit:test").is_none());
        assert!(recover_result_latex(&latex.replace("f:pool", "f:wrong"), &result).is_none());
        assert!(recover_result_latex(&latex.replace("weight.", "weighx."), &result).is_none());
        assert!(recover_result_latex(&latex.replace("cont-anch", "nec"), &result).is_none());
        assert!(excerpt_result(&markdown.replace("2.13", "2.14"), &result, "unit:test").is_none());
        assert!(
            excerpt_result(
                &markdown.replace("weight.", "weighx."),
                &result,
                "unit:test"
            )
            .is_none()
        );
        assert!(
            excerpt_result(
                &format!("{markdown}\n\nUnexpected child."),
                &result,
                "unit:test"
            )
            .is_none()
        );
    }
}
impl Block {
    pub(super) fn equation_pair(&self) -> Option<(&str, &str)> {
        if !self.equation {
            return None;
        }
        match self.runs.as_slice() {
            [
                Inline::Math {
                    markdown, latex, ..
                },
                Inline::Text(stop),
            ] if stop == "." => Some((markdown, latex)),
            _ => None,
        }
    }
    pub fn map_pending(
        &mut self,
        book: &ftoo_manifest::AddressBook<'_>,
        index: usize,
        document: &str,
        language: &str,
    ) -> Result<(), DocumentError> {
        let mut mapped = BTreeMap::new();
        let mut errors = vec![];
        for target in [DocumentTarget::Markdown, DocumentTarget::Latex] {
            let mut entries = BTreeMap::new();
            for run in self.target_runs(target) {
                if let Inline::Math { pending, .. } = run {
                    for entry in pending {
                        entries.entry(entry.order()).or_insert(entry);
                    }
                }
            }
            for (order, entry) in entries {
                let shared = self.runs.iter().any(|run| matches!(run, Inline::Math { pending, .. } if pending.iter().any(|e| e.definition() == entry.definition())));
                let selected_target = (!shared).then_some(target);
                let origins = self.pending_origins(&entry.definition(), language, selected_target);
                let mut names = vec![];
                for (reason, value) in entry.reasons().iter().enumerate() {
                    for part in value.text_parts() {
                        let ftoo_manifest::ReasonPart::Object { role, id: object } = part else {
                            continue;
                        };
                        let handle = match book.reader_identity(object) {
                            Ok(handle) => handle,
                            Err(fault) => {
                                collect_reader_error(
                                    &mut errors,
                                    reader_failure(
                                        fault,
                                        document,
                                        language,
                                        Some(&self.unit),
                                        selected_target,
                                        ftoo_manifest::ReaderIdentityPosition::Pending {
                                            unit: self.unit.clone(),
                                            definition: entry.definition(),
                                            reason,
                                        },
                                        origins.clone(),
                                    ),
                                );
                                continue;
                            }
                        };
                        names.push(super::PendingReaderName {
                            reason,
                            role,
                            object,
                            handle,
                            label: object.semantic_name().into(),
                            token: format!(
                                "u{index}-p{order}-r{reason}{}",
                                if role == ftoo_manifest::ReasonRole::Premise {
                                    "-premise"
                                } else {
                                    ""
                                }
                            ),
                        });
                    }
                }
                mapped.insert((target, entry.definition()), names);
            }
        }
        if let Some(errors) = AssemblyErrors::from_diagnostics(errors) {
            return Err(DocumentError::Assembly(errors));
        }
        self.pending_names = mapped;
        Ok(())
    }
    pub(super) fn pending_origins(
        &self,
        definition: &ftoo_manifest::DefinitionId,
        language: &str,
        target: Option<DocumentTarget>,
    ) -> Vec<SourceOrigin> {
        let mut regions = vec![(None, self.runs.as_slice())];
        for (&format, display) in &self.displays {
            if target.is_none_or(|target| target == format) {
                regions.extend(
                    display
                        .regions
                        .iter()
                        .map(|region| (Some(format), region.runs.as_slice())),
                );
            }
        }
        let mut origins = vec![];
        for (target, runs) in regions {
            for run in runs {
                if let Inline::Math {
                    pending,
                    site,
                    definition_site,
                    ..
                } = run
                    && pending
                        .iter()
                        .any(|entry| entry.definition() == *definition)
                {
                    origins.extend([
                        SourceOrigin {
                            unit: Some(self.unit.clone()),
                            language: Some(language.into()),
                            target: None,
                            site: definition_site.clone(),
                        },
                        SourceOrigin {
                            unit: Some(self.unit.clone()),
                            language: Some(language.into()),
                            target,
                            site: site.clone(),
                        },
                    ]);
                }
            }
        }
        origins
    }
    pub fn target_runs(&self, target: DocumentTarget) -> impl Iterator<Item = &Inline> {
        let mut flattened = Vec::new();
        flatten_runs(&self.runs, &mut flattened);
        for region in self
            .displays
            .get(&target)
            .into_iter()
            .flat_map(|body| body.regions.iter())
        {
            flatten_runs(&region.runs, &mut flattened);
        }
        flattened.into_iter()
    }
}

pub(super) fn check_equation_shape(block: &Block) -> Result<(), DocumentError> {
    if block.equation && block.equation_pair().is_none() {
        return Err(super::failure(
            RuleId::M054,
            AssemblyStage::Ownership,
            AssemblySite::Source(block.site.clone()),
            AssemblyFault::UnknownToken {
                value: block.unit.clone(),
                expected: vec![
                    "one display mathematics insertion followed by one terminal stop".into(),
                ],
            },
        ));
    }
    Ok(())
}

// Operator names and authored upright words share a visual alphabet.
// In code spans protect only colliding upright words with a printer group.
const FORGE_NAMES: [&str; 16] = [
    "Im",
    "Re",
    "Var",
    "col",
    "colour",
    "im",
    "integrity",
    "report",
    "sign",
    "stake",
    "supp",
    "reach",
    "info",
    "verdict",
    "diag",
    "rank",
];

pub(super) fn forge_operators(source: &str) -> String {
    source
        .replace(r"\operatorname*{arg\,max}", r"\mathop{\mathrm{arg\,max}}")
        .replace(r"\operatorname*{arg\,min}", r"\mathop{\mathrm{arg\,min}}")
        .replace(r"\operatorname{", r"\mathrm{")
}

pub(super) fn forge_inline_math(source: &str) -> String {
    let mut checked = source.to_owned();
    for name in FORGE_NAMES {
        let upright = format!(r"\mathrm{{{name}}}");
        if checked.contains(&upright) {
            checked = checked.replace(&upright, &format!(r"\mathrm{{{{{name}}}}}"));
        }
    }
    forge_operators(&checked)
}

fn recover_inline_math(source: &str) -> Option<String> {
    let mut original = source
        .replace(r"\mathop{\mathrm{arg\,max}}", r"\operatorname*{arg\,max}")
        .replace(r"\mathop{\mathrm{arg\,min}}", r"\operatorname*{arg\,min}");
    for name in FORGE_NAMES {
        let upright = format!(r"\mathrm{{{name}}}");
        original = original
            .replace(&upright, &format!(r"\operatorname{{{name}}}"))
            .replace(&format!(r"\mathrm{{{{{name}}}}}"), &upright);
    }
    (forge_inline_math(&original) == source).then_some(original)
}

#[test]
fn forge_operator_transport_preserves_upright_names_and_hashes() {
    let source = r"\mathrm{im}\operatorname{im}\operatorname*{arg\,min}\#";
    let emitted = forge_inline_math(source);
    assert_eq!(
        emitted,
        r"\mathrm{{im}}\mathrm{im}\mathop{\mathrm{arg\,min}}\#"
    );
    assert_eq!(recover_inline_math(&emitted).as_deref(), Some(source));
    assert!(recover_inline_math(source).is_none());
    assert!(markdown_display_spelling(source).ends_with(r"\\#"));
}

// Forge consumes punctuation escapes outside inline code spans.
pub(super) fn markdown_display_spelling(source: &str) -> String {
    let mut result = forge_operators(source);
    for (from, to) in [
        (r"\#", r"\\#"),
        (r"\;", r"\hspace{0.2778em}"),
        (r"\,", r"\hspace{0.1667em}"),
        (r"\:", r"\hspace{0.2222em}"),
        (r"\!", r"\hspace{-0.1667em}"),
        (r"\ ", r"\hspace{0.3333em}"),
        (r"\{", r"\lbrace "),
        (r"\}", r"\rbrace "),
    ] {
        result = result.replace(from, to);
    }
    result
}
#[cfg(test)]
std::thread_local! {
    pub(super) static SCREEN_PROBE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn observing_fixture() -> bool {
    #[cfg(test)]
    return SCREEN_PROBE.get();
    #[cfg(not(test))]
    false
}

pub(super) fn economics_style(kind: StyleKind, children: &[Inline]) -> bool {
    matches!(kind, StyleKind::Emphasis | StyleKind::Strong)
        && !children.is_empty()
        && children
            .iter()
            .all(|child| matches!(child, Inline::Text(text) if !text.is_empty()))
}

pub(super) fn economics_math(site: &UnitSite, source: &str) -> bool {
    site.file == "units/statements/econ-pow.toml" && source == "w"
}

pub(super) fn corpus_math(site: &UnitSite, source: &str) -> bool {
    use ftoo_manifest::PathPart::Key;
    if !site.file.starts_with("units/corpus/") {
        return false;
    }
    let [.., Key(parent), Key(runs), Key(_)] = site.path.as_slice() else {
        return false;
    };
    if runs != "runs" {
        return false;
    }
    match parent.as_str() {
        "term" | "explanation" => false,
        "children" => matches!(source, "i" | "λ"),
        _ => super::html_recovery::pilot_source(source),
    }
}

pub(super) fn semantic_math(site: &UnitSite, source: &str) -> bool {
    use ftoo_manifest::PathPart::Key;
    if economics_math(site, source) {
        return true;
    }
    let [.., Key(parent), Key(runs), Key(_)] = site.path.as_slice() else {
        return false;
    };
    runs == "runs" && super::html_recovery::semantic_source(parent, source)
}

pub(super) fn flatten_runs<'a>(runs: &'a [Inline], output: &mut Vec<&'a Inline>) {
    for run in runs {
        output.push(run);
        if let Inline::Styled {
            children,
            child_sites,
            ..
        } = run
        {
            debug_assert_eq!(children.len(), child_sites.len());
            flatten_runs(children, output);
        }
    }
}
#[derive(Clone)]
pub(super) struct Coverage {
    pub declaration: String,
    pub audit: Vec<Vec<Inline>>,
    pub runs: Vec<Inline>,
    pub objects: Vec<ftoo_manifest::NodeId>,
    pub site: UnitSite,
}
impl Coverage {
    pub(super) fn all_runs(&self) -> impl Iterator<Item = &Inline> {
        self.runs.iter().chain(self.audit.iter().flatten())
    }
    #[cfg(test)]
    pub fn fixture(declaration: &str, slice: &str) -> Self {
        Self {
            declaration: declaration.into(),
            audit: vec![],
            runs: vec![Inline::Text(slice.into())],
            objects: vec![],
            site: coverage_site(None),
        }
    }
    fn build(
        book: &ftoo_manifest::AddressBook<'_>,
        declaration: &str,
        document: &str,
        language: &str,
    ) -> Result<Self, DocumentError> {
        let mut objects = book.graph().coverage().slice.clone();
        objects.sort_by_key(|object| object.semantic_name());
        let mut errors = vec![];
        let mut runs = vec![Inline::Text("Declared slice: ".into())];
        if objects.is_empty() {
            runs.push(Inline::Text("(empty)".into()));
        }
        for (index, &object) in objects.iter().enumerate() {
            if index > 0 {
                runs.push(Inline::Text(", ".into()));
            }
            let site = coverage_site(Some(index));
            let handle = match book.reader_identity(object) {
                Ok(handle) => handle,
                Err(fault) => {
                    collect_reader_error(
                        &mut errors,
                        reader_failure(
                            fault,
                            document,
                            language,
                            None,
                            None,
                            ftoo_manifest::ReaderIdentityPosition::Coverage { index, object },
                            vec![SourceOrigin {
                                unit: None,
                                language: Some(language.into()),
                                target: None,
                                site: site.clone(),
                            }],
                        ),
                    );
                    continue;
                }
            };
            runs.push(Inline::Tag {
                handle,
                label: object.semantic_name().into(),
                token: format!("g-slice-{index}"),
                site,
            });
        }
        runs.push(Inline::Text(".".into()));
        if let Some(errors) = AssemblyErrors::from_diagnostics(errors) {
            return Err(DocumentError::Assembly(errors));
        }
        Ok(Self {
            declaration: declaration.into(),
            audit: vec![],
            runs,
            objects,
            site: coverage_site(None),
        })
    }
    fn block(&self) -> Block {
        Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: String::new(),
            depth: None,
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: self.site.clone(),
            runs: self.runs.clone(),
        }
    }
}
pub(super) fn coverage_site(index: Option<usize>) -> UnitSite {
    let mut site = super::input::site("generated/manifest.json");
    site.anchor = ftoo_manifest::SourceAnchor::Unavailable;
    site.path = vec![
        ftoo_manifest::PathPart::Key("coverage".into()),
        ftoo_manifest::PathPart::Key("slice".into()),
    ];
    if let Some(index) = index {
        site.path.push(ftoo_manifest::PathPart::Index(index));
    }
    site
}
#[allow(clippy::too_many_arguments)] // Complete generated position and context are retained together.
pub(super) fn reader_failure(
    fault: ftoo_manifest::ReaderIdentityFault,
    document: &str,
    language: &str,
    unit: Option<&str>,
    target: Option<DocumentTarget>,
    position: ftoo_manifest::ReaderIdentityPosition,
    origins: Vec<SourceOrigin>,
) -> DocumentError {
    DocumentError::Assembly(
        AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
            rule: RuleId::M055,
            stage: AssemblyStage::Emission,
            document: Some(document.into()),
            language: Some(language.into()),
            unit: unit.map(Into::into),
            target,
            site: AssemblySite::ReaderIdentity { position, origins },
            fault: AssemblyFault::ReaderIdentity {
                target: fault.target,
                reason: fault.reason,
                candidates: fault.candidates,
            },
        }])
        .expect("one reader diagnostic"),
    )
}
fn coverage_prefix(plan: &DocumentPlan, target: DocumentTarget) -> String {
    if target == DocumentTarget::Markdown {
        format!(
            "<!-- generated document {} language {} -->\n",
            plan.document, plan.language
        )
    } else {
        super::latex::start_plan(plan)
    }
}
fn coverage_records(
    plan: &DocumentPlan,
    target: DocumentTarget,
    declaration: String,
    recovered: Option<&[Recovered]>,
    raw: &str,
) -> Vec<EmissionRecord> {
    let record = |kind, value, site| EmissionRecord {
        kind,
        unit: String::new(),
        language: plan.language.clone(),
        target,
        occurrence: None,
        value,
        site,
    };
    let mut records = vec![record(
        EmissionKind::CoverageDeclaration,
        declaration,
        plan.coverage.site.clone(),
    )];
    let mut text = String::new();
    let mut tags = Vec::new();
    if let Some(recovered) = recovered {
        for run in recovered {
            match run {
                Recovered::Text(value) => text.push_str(value),
                Recovered::Tag {
                    handle,
                    label,
                    token,
                } => {
                    use std::fmt::Write;
                    write!(text, "@tag{{{handle}}}").expect("string write");
                    let index = tags.len();
                    let object = plan
                        .coverage
                        .objects
                        .iter()
                        .copied()
                        .find(|object| object.semantic_name() == label);
                    let position = plan.coverage.objects.get(index).map(|&object| {
                        ftoo_manifest::ReaderIdentityPosition::Coverage { index, object }
                    });
                    tags.push(record(
                        EmissionKind::ReaderIdentity {
                            position,
                            object,
                            handle: handle.clone(),
                            token: token.clone().unwrap_or_else(|| format!("g-slice-{index}")),
                        },
                        label.clone(),
                        coverage_site(Some(index)),
                    ));
                }
                _ => text.push_str(raw),
            }
        }
    } else {
        text = raw.into();
    }
    records.push(record(
        EmissionKind::CoverageSlice,
        text,
        plan.coverage.site.clone(),
    ));
    records.extend(tags);
    records
}
fn check_coverage(
    plan: &DocumentPlan,
    source: &str,
    target: DocumentTarget,
) -> Result<(), DocumentError> {
    let prefix = coverage_prefix(plan, target);
    // Envelope failures retain the existing whole-document inventory refusal.
    let Some(rest) = source.strip_prefix(&prefix) else {
        return Ok(());
    };
    let separator = if target == DocumentTarget::Latex {
        "\n\n"
    } else {
        "<br>\n"
    };
    let (declaration, rest) = rest.split_once(separator).unwrap_or(("", rest));
    let (slice, audit_rest) = rest
        .split_once(if plan.coverage.audit.is_empty() {
            "\n\n"
        } else {
            separator
        })
        .unwrap_or((rest, ""));
    check_audit_paragraphs(
        plan,
        target,
        audit_rest,
        separator,
        source.len() - audit_rest.len(),
    )?;
    let block = plan.coverage.block();
    let expected_runs = expected_runs(&block, target);
    let expected = coverage_records(
        plan,
        target,
        plan.coverage.declaration.clone(),
        Some(&expected_runs),
        "",
    );
    let recovered = if target == DocumentTarget::Latex {
        recover_latex(slice)
    } else {
        recover_markdown(slice, block.runs.iter().flat_map(inline_handles))
    };
    let declaration = if target == DocumentTarget::Latex
        && exact_literal(declaration, &plan.coverage.declaration)
    {
        plan.coverage.declaration.clone()
    } else {
        declaration.into()
    };
    let actual = coverage_records(plan, target, declaration, recovered.as_deref(), slice);
    let (mut missing, mut unexpected, mut changed) = (vec![], vec![], vec![]);
    difference(
        &expected,
        &actual,
        &mut missing,
        &mut unexpected,
        &mut changed,
    );
    if missing.is_empty() && unexpected.is_empty() && changed.is_empty() {
        return Ok(());
    }
    Err(emission_failure(
        plan,
        target,
        prefix.len()..source.len() - rest.len() + slice.len(),
        AssemblyFault::EmissionMismatch {
            missing,
            unexpected,
            changed,
        },
    ))
}
fn check_audit_paragraphs(
    plan: &DocumentPlan,
    target: DocumentTarget,
    mut rest: &str,
    separator: &str,
    mut at: usize,
) -> Result<(), DocumentError> {
    for (index, runs) in plan.coverage.audit.iter().enumerate() {
        let ending = if target == DocumentTarget::Markdown && index + 1 == plan.coverage.audit.len()
        {
            if plan.blocks.is_empty() { "\n" } else { "\n\n" }
        } else {
            separator
        };
        let (source, next) = rest.split_once(ending).unwrap_or((rest, ""));
        rest = next;
        let begin = at;
        at += source.len() + ending.len();
        let mut block = plan.coverage.block();
        block.runs.clone_from(runs);
        let expected = expected_runs(&block, target);
        let actual = if target == DocumentTarget::Latex {
            recover_latex(source)
        } else {
            recover_markdown(source, runs.iter().flat_map(inline_handles))
        };
        {
            let records = |recovered: Option<&[Recovered]>, raw: &str| {
                let mut records = coverage_records(plan, target, String::new(), recovered, raw);
                let tags: Vec<_> = runs
                    .iter()
                    .filter(|run| matches!(run, Inline::Tag { .. }))
                    .collect();
                for (index, record) in records.iter_mut().skip(2).enumerate() {
                    if let EmissionKind::ReaderIdentity {
                        position,
                        object,
                        token,
                        ..
                    } = &mut record.kind
                    {
                        *object = ftoo_manifest::NodeId::ALL
                            .into_iter()
                            .find(|id| id.semantic_name() == record.value);
                        if let Some(Inline::Tag {
                            token: expected_token,
                            label,
                            site,
                            ..
                        }) = tags.get(index).copied()
                        {
                            if target == DocumentTarget::Markdown {
                                token.clone_from(expected_token);
                            }
                            record.site.clone_from(site);
                            let outcome_index = site
                                .path
                                .iter()
                                .find_map(|part| match part {
                                    ftoo_manifest::PathPart::Index(value) => Some(*value),
                                    ftoo_manifest::PathPart::Key(_) => None,
                                })
                                .unwrap_or(index);
                            *position = ftoo_manifest::NodeId::ALL
                                .into_iter()
                                .find(|id| id.semantic_name() == label)
                                .map(|object| ftoo_manifest::ReaderIdentityPosition::Coverage {
                                    index: outcome_index,
                                    object,
                                });
                        }
                    }
                }
                records
            };
            let (mut missing, mut unexpected, mut changed) = (vec![], vec![], vec![]);
            difference(
                &records(Some(&expected), ""),
                &records(actual.as_deref(), source),
                &mut missing,
                &mut unexpected,
                &mut changed,
            );
            if missing.is_empty() && unexpected.is_empty() && changed.is_empty() {
                continue;
            }
            return Err(emission_failure(
                plan,
                target,
                begin..begin + source.len(),
                AssemblyFault::EmissionMismatch {
                    missing,
                    unexpected,
                    changed,
                },
            ));
        }
    }
    Ok(())
}
pub(super) struct DocumentPlan {
    pub document: String,
    pub language: String,
    pub coverage: Coverage,
    pub blocks: Vec<Block>,
    pub screen: Option<ScreenPlan>,
}
#[derive(Clone, Debug)]
pub(super) struct ScreenPlan {
    pub gaps: Vec<ScreenGap>,
    pub refrains: Vec<ScreenRefrain>,
    pub index: Vec<super::destinations::IndexEntry>,
    pub html_gaps: BTreeMap<usize, ScreenGap>,
    pub end_matter: Vec<ScreenEndMatter>,
}
#[derive(Clone, Debug)]
pub(super) enum ScreenEndMatter {
    Unavailable(Vec<super::destinations::IndexEntry>),
    References(Vec<super::bibliography::Entry>),
}

pub(super) enum EndMatter<'a> {
    Unavailable(&'a [super::destinations::IndexEntry]),
    References(&'a [super::bibliography::Entry]),
}

pub(super) fn end_matter(plan: &DocumentPlan) -> Vec<EndMatter<'_>> {
    plan.screen
        .as_ref()
        .into_iter()
        .flat_map(|screen| &screen.end_matter)
        .map(|section| match section {
            ScreenEndMatter::Unavailable(entries) => EndMatter::Unavailable(entries),
            ScreenEndMatter::References(entries) => EndMatter::References(entries),
        })
        .collect()
}
pub(super) fn end_matter_heading_depth(plan: &DocumentPlan) -> usize {
    if plan
        .blocks
        .iter()
        .skip(1)
        .any(|block| block.depth == Some(1))
    {
        1
    } else {
        2
    }
}
pub(super) fn refrain_index(blocks: &[Block], index: usize) -> Option<usize> {
    (index > 0 && is_refrain(&blocks[index])).then(|| {
        blocks[1..index]
            .iter()
            .filter(|block| is_refrain(block))
            .count()
    })
}
impl Block {
    fn series_items(&self) -> &[SeriesPlan] {
        match &self.plain {
            Some(PlainBlock::SeriesList { items }) => items,
            _ => &[],
        }
    }

    pub(super) fn container_children(
        &self,
    ) -> impl Iterator<Item = &super::equation::ResultChildPlan> {
        self.result
            .iter()
            .flat_map(|result| &result.children)
            .chain(self.series_items().iter().flat_map(|item| &item.children))
    }

    fn container_fragments(&self) -> impl Iterator<Item = &String> {
        self.result
            .iter()
            .map(|result| &result.fragment)
            .chain(self.series_items().iter().map(|item| &item.fragment))
            .filter(|fragment| !fragment.is_empty())
    }
}

fn is_refrain(block: &Block) -> bool {
    block.depth.is_none()
        && !block.paragraph
        && !block.equation
        && !matches!(
            block.plain,
            Some(PlainBlock::Equation(_) | PlainBlock::Table(_))
        )
        && block.result.is_none()
        && !matches!(
            block.plain,
            Some(
                PlainBlock::Itemize { .. }
                    | PlainBlock::SeriesList { .. }
                    | PlainBlock::FormalNote { .. }
                    | PlainBlock::RefrainBody { .. }
            )
        )
}
#[derive(Clone, Debug)]
pub(super) struct ScreenGap {
    pub position: GapPosition,
    pub message: String,
    pub site: UnitSite,
    pub boundaries: Vec<UnitSite>,
}
#[derive(Clone, Debug)]
pub(super) struct ScreenRefrain {
    pub handle: String,
    pub bound_label: String,
    pub fragment: String,
    pub quotation: Option<ScreenQuotation>,
    pub site: UnitSite,
    pub binding_site: Option<UnitSite>,
}
#[derive(Clone, Debug)]
pub(super) struct ScreenQuotation {
    pub owner_document: String,
    pub language: String,
    pub reader_path: String,
    pub fragment: String,
    pub href: String,
    pub owner_site: UnitSite,
}
#[allow(clippy::too_many_lines)] // Public destinations share one collision inventory.
pub(super) fn check_public_anchors(plan: &DocumentPlan) -> Result<(), DocumentError> {
    let Some(screen) = &plan.screen else {
        return Ok(());
    };
    let mut seen = BTreeSet::from([
        "content".to_owned(),
        "references".to_owned(),
        "references-to-unavailable-content".to_owned(),
    ]);
    for block in plan
        .blocks
        .iter()
        .skip(1)
        .filter(|block| block.depth.is_some())
    {
        let fragment = heading_fragment(plan, block)?;
        if !seen.insert(fragment.clone()) {
            return Err(screen_failure(
                plan,
                &block.site,
                AssemblyFault::DuplicatePublicAnchor { fragment },
            ));
        }
    }
    for refrain in &screen.refrains {
        if refrain.quotation.is_some() {
            continue;
        }
        if refrain.fragment.starts_with("bibliography-") || !seen.insert(refrain.fragment.clone()) {
            return Err(screen_failure(
                plan,
                &refrain.site,
                AssemblyFault::DuplicatePublicAnchor {
                    fragment: refrain.fragment.clone(),
                },
            ));
        }
    }
    for econ in plan.blocks.iter().filter_map(|block| block.econ.as_ref()) {
        if !seen.insert(econ.fragment.clone()) {
            return Err(screen_failure(
                plan,
                &plan.blocks[0].site,
                AssemblyFault::DuplicatePublicAnchor {
                    fragment: econ.fragment.clone(),
                },
            ));
        }
    }
    for fragment in plan.blocks.iter().flat_map(Block::container_fragments) {
        if !seen.insert(fragment.clone()) {
            return Err(screen_failure(
                plan,
                &plan.blocks[0].site,
                AssemblyFault::DuplicatePublicAnchor {
                    fragment: fragment.clone(),
                },
            ));
        }
    }
    {
        for block in &plan.blocks {
            for eq in super::html::block_equations(block) {
                for row in &eq.rows {
                    if let Some(fragment) = &row.fragment
                        && !seen.insert(fragment.clone())
                    {
                        return Err(screen_failure(
                            plan,
                            &block.site,
                            AssemblyFault::DuplicatePublicAnchor {
                                fragment: fragment.clone(),
                            },
                        ));
                    }
                }
            }
        }
    }
    for section in &screen.end_matter {
        match section {
            ScreenEndMatter::Unavailable(entries) => {
                for entry in entries {
                    if entry.fragment.starts_with("bibliography-")
                        || !seen.insert(entry.fragment.clone())
                    {
                        return Err(screen_failure(
                            plan,
                            &plan.blocks[0].site,
                            AssemblyFault::DuplicatePublicAnchor {
                                fragment: entry.fragment.clone(),
                            },
                        ));
                    }
                }
            }
            ScreenEndMatter::References(entries) => {
                for entry in entries {
                    if !seen.insert(entry.anchor.clone()) {
                        return Err(screen_failure(
                            plan,
                            &plan.coverage.site,
                            AssemblyFault::DuplicatePublicAnchor {
                                fragment: entry.anchor.clone(),
                            },
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}
fn screen_failure(plan: &DocumentPlan, site: &UnitSite, fault: AssemblyFault) -> DocumentError {
    DocumentError::Assembly(
        AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
            rule: RuleId::M055,
            stage: AssemblyStage::Emission,
            document: Some(plan.document.clone()),
            unit: None,
            language: Some(plan.language.clone()),
            target: Some(DocumentTarget::Markdown),
            site: AssemblySite::Source(site.clone()),
            fault,
        }])
        .expect("one screen fault"),
    )
}
pub(super) const WITHHELD_PASSAGE: &str = "This passage is not yet available in this rendering.";

fn gap_template(language: &str, position: GapPosition) -> Option<&'static str> {
    (language == "en").then_some(match position {
        GapPosition::Before => "Not yet converted: earlier material is omitted from this excerpt.",
        GapPosition::Between => {
            "Not yet converted: intervening material is omitted from this excerpt."
        }
        GapPosition::After => "Not yet converted: later material is omitted from this excerpt.",
    })
}
pub(super) fn screen_gap(
    plan: &DocumentPlan,
    site: &UnitSite,
    position: GapPosition,
) -> Result<ScreenGap, DocumentError> {
    let Some(message) = gap_template(&plan.language, position) else {
        return Err(screen_failure(
            plan,
            site,
            AssemblyFault::MissingScreenTemplates {
                language: plan.language.clone(),
            },
        ));
    };
    Ok(ScreenGap {
        position,
        message: message.into(),
        site: site.clone(),
        boundaries: Vec::new(),
    })
}

fn formal_note_reference(command: &str) -> bool {
    matches!(
        command,
        r"\ptg" | r"\ptg*" | r"\papercref" | r"\psee" | r"\papertitlecref*"
    )
}

#[allow(clippy::too_many_lines)] // Validate all admitted families against one ordered excerpt.
pub(super) fn check_excerpt_shape(
    plan: &DocumentPlan,
    site: &UnitSite,
) -> Result<(), DocumentError> {
    for block in &plan.blocks {
        if matches!(block.plain, Some(PlainBlock::FormalNote { .. }))
            && let Some(Inline::See { site, .. }) = block.runs.iter().find(|run| {
                matches!(run, Inline::See { source_command: Some(command), .. }
                    if !formal_note_reference(command))
            })
        {
            return Err(screen_failure(
                plan,
                site,
                AssemblyFault::ExcerptShape {
                    document: plan.document.clone(),
                    positions: plan.blocks.len(),
                },
            ));
        }
    }
    let shape = plan.blocks.len() >= 2
        && plan.blocks[0].depth == Some(1)
        && plan.blocks[1..].iter().all(|block| {
            let corpus_child = block.site.file.starts_with("units/corpus/");
            if let Some(result) = &block.result {
                return corpus_child
                    && result.admitted_grants()
                    && !result.children.is_empty()
                    && result.children.iter().all(|child| {
                        if let super::equation::ResultChildPlan::Equation(eq) = child {
                            return result.admits_display(eq);
                        }
                        let Some(child) = child.paragraph() else {
                            return false;
                        };
                        !child.is_empty()
                            && child.iter().all(|run| {
                                if matches!(run, Inline::Math { .. })
                                    && observed_norms(child)
                                    && result.grants.len() == 1
                                    && result.grants[0].opening.ends_with("{c:nu}")
                                {
                                    return true;
                                }
                                matches!(
                                    run,
                                    Inline::Text(_)
                                        | Inline::PaperTag { mint: None, .. }
                                        | Inline::DocumentaryPaperTag { .. }
                                )
                            })
                    });
            }
            if let Some(plain) = &block.plain {
                if !corpus_child {
                    return false;
                }
                let runs_ok = |runs: &[Inline]| {
                    !runs.is_empty()
                        && runs.iter().all(|run| match run {
                            Inline::Text(_) => true,
                            Inline::See {
                                source_command: Some(_),
                                ..
                            } => {
                                matches!(plain, PlainBlock::FormalNote { .. })
                            }
                            Inline::Styled { kind, children, .. } => {
                                matches!(kind, StyleKind::Strong | StyleKind::Emphasis)
                                    && children
                                        .iter()
                                        .all(|child| matches!(child, Inline::Text(_)))
                            }
                            _ => false,
                        })
                };
                return match plain {
                    PlainBlock::Table(_) => true, // A withheld passage is also a checked emission.
                    PlainBlock::Equation(eq) => super::equation::markdown_admitted(
                        eq,
                        super::equation::DisplayParent::TopLevel,
                    ),
                    PlainBlock::Refrain { .. }
                    | PlainBlock::RefrainBody { .. }
                    | PlainBlock::FormalNote { .. } => runs_ok(&block.runs),
                    PlainBlock::SeriesList { items } => items.iter().all(|item| {
                        item.children.iter().all(|child| match child {
                            super::equation::ResultChildPlan::Paragraph(runs) => runs_ok(runs),
                            super::equation::ResultChildPlan::Equation(eq) => {
                                super::equation::markdown_admitted(eq, item.display_parent())
                            }
                            super::equation::ResultChildPlan::Use { .. } => false,
                        })
                    }),
                    PlainBlock::Itemize { items } => {
                        !items.is_empty() && items.iter().flatten().all(|item| runs_ok(item))
                    }
                };
            }
            if block.depth.is_some() {
                return corpus_child && matches!(block.runs.as_slice(), [Inline::Text(_)]);
            }
            block.depth.is_none()
                && block.displays.is_empty()
                && if block.equation {
                    block.equation_pair().is_some()
                } else if block.paragraph {
                    !block.runs.is_empty()
                        && block.runs.iter().all(|run| match run {
                            Inline::Text(_)
                            | Inline::Mention { .. }
                            | Inline::PaperTag { .. }
                            | Inline::DocumentaryPaperTag { .. }
                            | Inline::BibliographyCitation { .. }
                            | Inline::See { .. }
                            | Inline::Virtue { .. } => true,
                            Inline::Math { latex, .. } => {
                                native_paragraph_command(latex) || block.econ.is_some()
                            }
                            Inline::Styled { kind, children, .. } => {
                                (matches!(
                                    kind,
                                    StyleKind::Gloss
                                        | StyleKind::Quoted
                                        | StyleKind::GradeWord
                                        | StyleKind::RegisterName
                                ) && corpus_child)
                                    || (*kind == StyleKind::Emphasis
                                        || (*kind == StyleKind::Strong
                                            && (corpus_child || block.econ.is_some())))
                                        && children
                                            .iter()
                                            .all(|child| matches!(child, Inline::Text(_)))
                            }
                            _ => false,
                        })
                } else {
                    matches!(block.runs.as_slice(), [Inline::Text(_)])
                }
        });
    if shape {
        Ok(())
    } else {
        Err(screen_failure(
            plan,
            site,
            AssemblyFault::ExcerptShape {
                document: plan.document.clone(),
                positions: plan.blocks.len(),
            },
        ))
    }
}
pub(super) fn native_paragraph_command(latex: &str) -> bool {
    matches!(latex, "\\comovfield{}" | "\\willvirtue{}" | "\\gensym{}")
}

fn source_material_between(
    first: &super::input::Inclusion,
    second: &super::input::Inclusion,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> bool {
    if first.source != second.source {
        return true;
    }
    let bytes = &inputs[&first.source];
    bytes
        .split(|byte| *byte == b'\n')
        .skip(first.line)
        .take(second.line.saturating_sub(first.line + 1))
        .any(|line| line.iter().any(|byte| !byte.is_ascii_whitespace()))
}
pub(super) fn public_fragment(
    plan: &DocumentPlan,
    site: &UnitSite,
    handle: &str,
) -> Result<String, DocumentError> {
    encode_fragment(handle).map_err(|(character, offset)| {
        screen_failure(
            plan,
            site,
            AssemblyFault::UnsupportedPublicHandle {
                handle: handle.into(),
                character,
                offset,
            },
        )
    })
}
pub(super) fn heading_fragment(
    plan: &DocumentPlan,
    block: &Block,
) -> Result<String, DocumentError> {
    if block.depth != Some(1) || !block.unit.starts_with("sec:corpus:") {
        return public_fragment(plan, &block.site, &block.unit);
    }
    let [Inline::Text(title)] = block.runs.as_slice() else {
        return Err(screen_failure(
            plan,
            &block.site,
            AssemblyFault::EmissionMismatch {
                missing: vec![],
                unexpected: vec![],
                changed: vec![],
            },
        ));
    };
    super::destinations::title_fragment(title).ok_or_else(|| {
        let (offset, character) = title
            .char_indices()
            .find(|(_, scalar)| {
                !scalar.is_ascii_alphanumeric()
                    && !scalar.is_whitespace()
                    && !scalar.is_ascii_punctuation()
                    && *scalar != '’'
            })
            .unwrap_or((0, '\0'));
        screen_failure(
            plan,
            &block.site,
            AssemblyFault::UnsupportedPublicHandle {
                handle: title.clone(),
                character,
                offset,
            },
        )
    })
}
fn encode_fragment(handle: &str) -> Result<String, (char, usize)> {
    let mut fragment = String::new();
    if handle.is_empty() {
        return Err(('\0', 0));
    }
    for (offset, scalar) in handle.char_indices() {
        match scalar {
            'a'..='z' | '0'..='9' => fragment.push(scalar),
            '-' => fragment.push_str("--"),
            ':' => fragment.push_str("-c"),
            'A'..='Z' => {
                fragment.push_str("-u");
                fragment.push(scalar.to_ascii_lowercase());
            }
            _ => return Err((scalar, offset)),
        }
    }
    Ok(fragment)
}
pub(super) fn inverse_fragment(fragment: &str) -> Option<String> {
    let mut handle = String::new();
    let mut chars = fragment.chars().peekable();
    while let Some(scalar) = chars.next() {
        match scalar {
            'a'..='z' | '0'..='9' => handle.push(scalar),
            '-' => match chars.next()? {
                '-' => handle.push('-'),
                'c' => handle.push(':'),
                'u' => {
                    let letter = chars.next()?;
                    if !letter.is_ascii_lowercase() {
                        return None;
                    }
                    handle.push(letter.to_ascii_uppercase());
                }
                _ => return None,
            },
            _ => return None,
        }
    }
    (!handle.is_empty() && encode_fragment(&handle).ok().as_deref() == Some(fragment))
        .then_some(handle)
}
pub(super) fn parse_public_href(href: &str) -> Option<(&str, &str, &str, String)> {
    if !href.bytes().all(|byte| {
        byte.is_ascii_lowercase()
            || byte.is_ascii_digit()
            || matches!(byte, b'-' | b'.' | b'/' | b'#')
    }) {
        return None;
    }
    let (path, fragment) = href.split_once('#')?;
    let (owner, filename) = path.strip_prefix("../")?.split_once('/')?;
    let language = filename.strip_suffix(".md")?;
    let component = |value: &str| {
        value.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
            && value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            && !value.ends_with('-')
            && !value.contains("--")
    };
    (component(owner) && component(language))
        .then(|| inverse_fragment(fragment).map(|handle| (owner, language, fragment, handle)))?
}
pub(super) fn markdown_document_href(owner: &str, language: &str, fragment: &str) -> String {
    format!("../{owner}/{language}.md#{fragment}")
}

fn public_href(
    plan: &DocumentPlan,
    site: &UnitSite,
    owner: &str,
    language: &str,
    fragment: &str,
) -> Result<String, DocumentError> {
    let href = markdown_document_href(owner, language, fragment);
    if parse_public_href(&href).is_none() {
        return Err(screen_failure(
            plan,
            site,
            AssemblyFault::InvalidQuotationHref { href },
        ));
    }
    Ok(href)
}
pub(super) fn plain_refrain_href(owner: &str, language: &str, fragment: &str) -> Option<String> {
    let suffix = fragment.strip_prefix("refrain-")?;
    let valid = !suffix.is_empty()
        && suffix.contains('-')
        && !suffix.starts_with('-')
        && !suffix.ends_with('-')
        && suffix
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
    (valid && parse_public_href(&markdown_document_href(owner, language, "a")).is_some())
        .then(|| markdown_document_href(owner, language, fragment))
}
fn valid_see_href(owner: &str, language: &str, fragment: &str) -> bool {
    parse_public_href(&markdown_document_href(owner, language, "a")).is_some()
        && super::destinations::valid_fragment(fragment)
}
#[derive(Clone)]
struct OwnedDestination {
    document: String,
    refrain: ScreenRefrain,
}
pub(super) fn html_gaps(plan: &DocumentPlan) -> BTreeMap<usize, ScreenGap> {
    plan.blocks
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, block)| {
            !if let Some(plain) = &block.plain {
                match plain {
                    PlainBlock::Table(grid) => grid.screen_admitted(),
                    PlainBlock::Equation(eq) => {
                        !super::equation::scoped_display(eq)
                            && super::equation::html_admitted(
                                eq,
                                super::equation::DisplayParent::TopLevel,
                            )
                    }
                    PlainBlock::Refrain { .. }
                    | PlainBlock::RefrainBody { .. }
                    | PlainBlock::FormalNote { .. } => super::html::realizable(&block.runs, false),
                    PlainBlock::SeriesList { items } => items.iter().all(|item| {
                        item.children.iter().all(|child| match child {
                            super::equation::ResultChildPlan::Paragraph(runs) => {
                                super::html::realizable(runs, false)
                                    || super::html::candidate_realizable(
                                        runs,
                                        super::html_recovery::CandidateMathParent::ListItem,
                                    )
                            }
                            super::equation::ResultChildPlan::Equation(eq) => {
                                super::equation::markdown_admitted(eq, item.display_parent())
                                    && super::equation::html_admitted(eq, item.display_parent())
                            }
                            super::equation::ResultChildPlan::Use { .. } => false,
                        })
                    }),
                    PlainBlock::Itemize { items } => items.iter().flatten().all(|item| {
                        super::html::realizable(item, false)
                            || super::html::candidate_realizable(
                                item,
                                super::html_recovery::CandidateMathParent::ListItem,
                            )
                    }),
                }
            } else if block.equation {
                super::html::realizable_equation(block)
            } else if let Some(result) = &block.result {
                result.children.iter().all(|child| match child {
                    super::equation::ResultChildPlan::Use { runs, .. }
                    | super::equation::ResultChildPlan::Paragraph(runs) => {
                        super::html::realizable(runs, false)
                            || super::html::candidate_realizable(
                                runs,
                                super::html_recovery::CandidateMathParent::ResultBody,
                            )
                    }
                    super::equation::ResultChildPlan::Equation(eq) => {
                        result.admits_display(eq)
                            && super::equation::html_admitted(eq, result.equation_parent())
                    }
                })
            } else if block.depth.is_some() {
                super::html::realizable(&block.runs, false)
                    || super::html::candidate_realizable(
                        &block.runs,
                        super::html_recovery::CandidateMathParent::Heading,
                    )
            } else {
                super::html::realizable(&block.runs, block.paragraph)
            }
        })
        .map(|(index, block)| {
            (
                index,
                ScreenGap {
                    position: GapPosition::Between,
                    message: WITHHELD_PASSAGE.into(),
                    site: block.site.clone(),
                    boundaries: vec![block.site.clone()],
                },
            )
        })
        .collect()
}
fn missing_markdown_owner(
    plan: &DocumentPlan,
    site: &UnitSite,
    owner: &str,
    unit: &str,
    document_sites: &BTreeMap<String, UnitSite>,
) -> DocumentError {
    screen_failure(
        plan,
        site,
        AssemblyFault::MissingMarkdownOwnerTarget {
            owner: owner.into(),
            language: plan.language.clone(),
            unit: unit.into(),
            owner_site: document_sites[owner].clone(),
        },
    )
}
fn reading(document: &str) -> Option<super::destinations::Reading> {
    match document {
        "paper-pilot" => Some(super::destinations::Reading::Paper),
        "explainer-pilot" => Some(super::destinations::Reading::Explainer),
        _ => None,
    }
}
fn apply_companion_modes(
    runs: &mut [Inline],
    flags: &[(String, bool, bool)],
) -> Result<(), (String, UnitSite)> {
    let mut modes = flags.iter();
    for run in runs {
        if let Inline::See {
            source_command: Some(command),
            site,
            label,
            locator,
            ..
        } = run
            && matches!(command.as_str(), "\\ptg" | "\\ptg*")
        {
            let Some((key, star, located)) = modes.next() else {
                return Err((label.clone(), site.clone()));
            };
            if key != label || *star != (command == "\\ptg*") || (*star && *located) {
                return Err((label.clone(), site.clone()));
            }
            if !located && !star {
                let Some((spelling, _)) = locator.rsplit_once(" (") else {
                    return Err((label.clone(), site.clone()));
                };
                locator.truncate(spelling.len());
            }
        }
    }
    if let Some((key, _, _)) = modes.next() {
        return Err((
            key.clone(),
            super::input::site("tools/paper/fixtures/companion-print.json"),
        ));
    }
    Ok(())
}

fn apply_virtue_modes(
    runs: &mut [Inline],
    rows: &[(String, bool)],
) -> Result<(), (String, UnitSite)> {
    let mut modes = rows.iter();
    for run in runs {
        if let Inline::Virtue {
            word,
            first_use,
            companion: false,
            site,
            ..
        } = run
        {
            let Some((key, first)) = modes.next() else {
                return Err((word.clone(), site.clone()));
            };
            if *key != format!("v:{word}") {
                return Err((key.clone(), site.clone()));
            }
            *first_use = *first;
        }
    }
    if let Some((key, _)) = modes.next() {
        return Err((
            key.clone(),
            super::input::site("tools/paper/fixtures/companion-print.json"),
        ));
    }
    Ok(())
}

fn bind_see(
    runs: &mut [Inline],
    links: &BTreeMap<String, (String, String, String, String)>,
    virtues: &BTreeMap<String, super::registry::VirtueBinding>,
) -> Result<(), (String, UnitSite)> {
    for run in runs {
        match run {
            Inline::See {
                label,
                source_command,
                locator,
                owner,
                language,
                fragment,
                site,
                ..
            } => {
                let printed = source_command
                    .as_deref()
                    .map(|command| format!("{command}{{{label}}}"));
                let Some((number, document, lang, anchor)) = printed
                    .as_ref()
                    .and_then(|printed| links.get(printed))
                    .or_else(|| {
                        let command = source_command.as_deref().unwrap_or("\\see");
                        if matches!(command, "\\see" | "\\zcref" | "\\ptg" | "\\ptg*") {
                            links.get(label)
                        } else {
                            None
                        }
                    })
                else {
                    return Err((label.clone(), site.clone()));
                };
                if number.is_empty() || document.is_empty() || lang.is_empty() || anchor.is_empty()
                {
                    return Err((label.clone(), site.clone()));
                }
                if source_command
                    .as_deref()
                    .is_some_and(|command| command.starts_with("\\paper") || command == "\\psee")
                    && document != "paper-pilot"
                {
                    return Err((label.clone(), site.clone()));
                }
                if matches!(source_command.as_deref(), Some("\\ptg" | "\\ptg*")) {
                    if document != "paper-pilot" || locator.is_empty() {
                        return Err((label.clone(), site.clone()));
                    }
                    if source_command.as_deref() == Some("\\ptg") {
                        locator.push_str(" (");
                        locator.push_str(number);
                        locator.push(')');
                    }
                } else {
                    locator.clone_from(number);
                }
                owner.clone_from(document);
                language.clone_from(lang);
                fragment.clone_from(anchor);
            }
            Inline::Virtue {
                word,
                key,
                semantic,
                owner,
                language,
                fragment,
                site,
                ..
            } => {
                let label = format!("v:{word}");
                let Some(binding) = virtues.get(word) else {
                    return Err((label, site.clone()));
                };
                let Some((_, document, lang, anchor)) = links.get(&label) else {
                    return Err((label, site.clone()));
                };
                key.clone_from(&binding.key);
                semantic.clone_from(&binding.target);
                owner.clone_from(document);
                language.clone_from(lang);
                fragment.clone_from(anchor);
            }
            Inline::Styled { children, .. } => bind_see(children, links, virtues)?,
            _ => {}
        }
    }
    Ok(())
}
type SeeLinks = BTreeMap<String, BTreeMap<String, (String, String, String, String)>>;
type SeeIndexes = BTreeMap<String, Vec<super::destinations::IndexEntry>>;
fn reference_runs(block: &Block) -> Vec<&Inline> {
    let mut runs = Vec::new();
    flatten_runs(&block.runs, &mut runs);
    {
        for child in block.container_children() {
            if let super::equation::ResultChildPlan::Use { runs: body, .. }
            | super::equation::ResultChildPlan::Paragraph(body) = child
            {
                flatten_runs(body, &mut runs);
            }
        }
    }
    if let Some(PlainBlock::Itemize { items }) = &block.plain {
        for item in items.iter().flatten() {
            flatten_runs(item, &mut runs);
        }
    }
    runs
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // Resolution retains each reference's source plan and site through one checked destination pass.
fn resolve_see(
    plans: &[DocumentPlan],
    selected: &BTreeMap<String, Vec<ftoo_manifest::DocumentOutput>>,
    inputs: &BTreeMap<String, Vec<u8>>,
    mints: &BTreeMap<String, ftoo_manifest::MintOrigin>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
    anchors: &BTreeSet<(String, String, String)>,
    virtues: &BTreeMap<String, super::registry::VirtueBinding>,
    paired: &BTreeMap<String, super::registry::CompanionTarget>,
) -> Result<(SeeLinks, SeeIndexes), DocumentError> {
    use super::destinations::{self, Reference, Target};
    let mut by_language: BTreeMap<String, Vec<(Reference, UnitSite, usize)>> = BTreeMap::new();
    let mut companion_sites = Vec::new();
    let mut heading_only = BTreeSet::new();
    for (plan_index, plan) in plans.iter().enumerate() {
        if !selected[&plan.document].contains(&ftoo_manifest::DocumentOutput::Markdown) {
            for block in &plan.blocks {
                let mut runs = Vec::new();
                flatten_runs(&block.runs, &mut runs);
                if let Some(Inline::Virtue { word, site, .. }) = runs
                    .into_iter()
                    .find(|run| matches!(run, Inline::Virtue { .. }))
                {
                    return Err(screen_failure(
                        plan,
                        site,
                        AssemblyFault::ReferenceDestination {
                            label: format!("v:{word}"),
                            reason: "virtue requires a screen document".into(),
                        },
                    ));
                }
            }
            continue;
        }
        for block in &plan.blocks {
            for run in reference_runs(block) {
                if let Inline::See {
                    label,
                    site,
                    source_command,
                    ..
                } = run
                {
                    if let Some(command) = source_command.as_deref()
                        && matches!(
                            command,
                            "\\papercref"
                                | "\\papertitlecref"
                                | "\\papercref*"
                                | "\\papertitlecref*"
                                | "\\psee"
                        )
                    {
                        let literal = if command == "\\psee" {
                            Some(("RARROW", "\\textrightarrow"))
                        } else if command.ends_with('*') {
                            Some(("PAGEABBR", "p."))
                        } else {
                            None
                        };
                        if let Some((name, spelling)) = literal
                            && explainer_literal(inputs, &plan.language, name) != Some(spelling)
                        {
                            return Err(screen_failure(
                                plan,
                                site,
                                AssemblyFault::ReferenceDestination {
                                    label: label.clone(),
                                    reason: format!("missing or changed companion literal {name}"),
                                },
                            ));
                        }
                        companion_sites.push((
                            plan.language.clone(),
                            label.clone(),
                            command.to_owned(),
                        ));
                    }
                    if matches!(source_command.as_deref(), None | Some("\\see")) {
                        heading_only.insert(label.clone());
                    }
                    if label.starts_with("v:") {
                        return Err(screen_failure(
                            plan,
                            site,
                            AssemblyFault::ReferenceDestination {
                                label: label.clone(),
                                reason: "virtue requires its typed occurrence".into(),
                            },
                        ));
                    }
                    let Some(document) = reading(&plan.document) else {
                        return Err(screen_failure(
                            plan,
                            site,
                            AssemblyFault::ReferenceDestination {
                                label: label.clone(),
                                reason: "unsupported reading".into(),
                            },
                        ));
                    };
                    let references = by_language.entry(plan.language.clone()).or_default();
                    references.push((
                        Reference {
                            document,
                            position: references.len(),
                            target: label.clone(),
                        },
                        site.clone(),
                        plan_index,
                    ));
                } else if let Inline::Virtue { word, site, .. } = run {
                    let label = format!("v:{word}");
                    if plan.language != "en" {
                        return Err(screen_failure(
                            plan,
                            site,
                            AssemblyFault::ReferenceDestination {
                                label,
                                reason: "virtue requires an English paragraph".into(),
                            },
                        ));
                    }
                    if !virtues.contains_key(word) {
                        return Err(screen_failure(
                            plan,
                            site,
                            AssemblyFault::ReferenceDestination {
                                label,
                                reason: "unknown virtue roster word".into(),
                            },
                        ));
                    }
                    let Some(document) = reading(&plan.document) else {
                        return Err(screen_failure(
                            plan,
                            site,
                            AssemblyFault::ReferenceDestination {
                                label,
                                reason: "unsupported virtue reading".into(),
                            },
                        ));
                    };
                    let references = by_language.entry(plan.language.clone()).or_default();
                    references.push((
                        Reference {
                            document,
                            position: references.len(),
                            target: label,
                        },
                        site.clone(),
                        plan_index,
                    ));
                }
            }
        }
    }
    let mut links = BTreeMap::new();
    let mut indexes = BTreeMap::new();
    for (language, located) in by_language {
        let fault = |label: &str, reason: String| {
            let (_, site, plan_index) = located
                .iter()
                .find(|(reference, _, _)| reference.target == label)
                .unwrap_or(&located[0]);
            screen_failure(
                &plans[*plan_index],
                site,
                AssemblyFault::ReferenceDestination {
                    label: label.into(),
                    reason,
                },
            )
        };
        let mut targets = BTreeMap::<String, Target>::new();
        for (reference, _, _) in &located {
            if targets.contains_key(&reference.target) {
                continue;
            }
            let mut target = if let Some(word) = reference.target.strip_prefix("v:") {
                let binding = virtues
                    .get(word)
                    .ok_or_else(|| fault(&reference.target, "unknown virtue roster word".into()))?;
                Target {
                    document: destinations::Reading::Paper,
                    label: binding.key.clone(),
                    decoded_title: binding.word.clone(),
                    address: destinations::Address::Virtue,
                    available: anchors.contains(&(
                        "paper-pilot".into(),
                        language.clone(),
                        format!("virtue-{word}"),
                    )),
                    locator: String::new(),
                }
            } else {
                destinations::target_from_inputs_with_slots(&reference.target, mints, inputs, slots)
                    .map_err(|error| {
                        let reason =
                            if matches!(error, destinations::DestinationError::MissingHeading(_)) {
                                "target kind has no checked printed reference".into()
                            } else {
                                format!("{error:?}")
                            };
                        fault(&reference.target, reason)
                    })?
            };
            if destinations::requires_zcref(&target.address)
                && heading_only.contains(&reference.target)
            {
                return Err(fault(
                    &reference.target,
                    match target.address {
                        destinations::Address::Equation => "equation reference requires zcref",
                        _ => "result reference requires zcref",
                    }
                    .into(),
                ));
            }
            let fragment = destinations::fragment(&target)
                .map_err(|error| fault(&reference.target, format!("{error:?}")))?;
            target.available =
                anchors.contains(&("paper-pilot".into(), language.clone(), fragment));
            targets.insert(reference.target.clone(), target);
        }
        let body: Vec<_> = anchors
            .iter()
            .filter(|(_, lang, _)| lang == &language)
            .filter_map(|(document, _, fragment)| {
                reading(document).map(|reading| (reading, fragment.clone()))
            })
            .collect();
        let targets: Vec<_> = targets.into_values().collect();
        let references: Vec<_> = located
            .iter()
            .map(|(reference, _, _)| reference.clone())
            .collect();
        let entries =
            destinations::resolve(&targets, &references, &body, &language).map_err(|error| {
                let label = match &error {
                    destinations::DestinationError::UnknownTarget(label)
                    | destinations::DestinationError::DuplicateTarget(label)
                    | destinations::DestinationError::InvalidFragment(label)
                    | destinations::DestinationError::MissingHeading(label)
                    | destinations::DestinationError::UnsupportedOutline(label) => label.as_str(),
                    destinations::DestinationError::MissingBody { fragment, .. }
                    | destinations::DestinationError::DuplicateFragment { fragment, .. } => targets
                        .iter()
                        .find_map(|target| {
                            (destinations::fragment(target).ok().as_deref()
                                == Some(fragment.as_str()))
                            .then_some(target.label.as_str())
                        })
                        .unwrap_or(references[0].target.as_str()),
                    destinations::DestinationError::ReaderLabel(value) => targets
                        .iter()
                        .find(|target| target.decoded_title.contains(value))
                        .map_or(references[0].target.as_str(), |target| {
                            target.label.as_str()
                        }),
                    _ => references[0].target.as_str(),
                };
                fault(label, format!("{error:?}"))
            })?;
        for entry in &entries {
            let owner = match entry.document {
                destinations::Reading::Paper => "paper-pilot",
                destinations::Reading::Explainer => "explainer-pilot",
            };
            let placed = plans.iter().any(|plan| {
                plan.document == owner
                    && plan.language == language
                    && selected.get(owner).is_some_and(|outputs| {
                        outputs.contains(&ftoo_manifest::DocumentOutput::Markdown)
                            && outputs.contains(&ftoo_manifest::DocumentOutput::Fragment)
                    })
            });
            if !placed {
                let label = targets
                    .iter()
                    .find(|target| {
                        target.document == entry.document
                            && destinations::fragment(target).ok().as_deref()
                                == Some(entry.fragment.as_str())
                    })
                    .map_or(references[0].target.as_str(), |target| {
                        target.label.as_str()
                    });
                return Err(fault(
                    label,
                    "unavailable target has no owning screen".into(),
                ));
            }
        }
        let mut resolved = BTreeMap::new();
        for target in &targets {
            let fragment = destinations::fragment(target)
                .map_err(|error| fault(&target.label, format!("{error:?}")))?;
            let owner = match target.document {
                destinations::Reading::Paper => "paper-pilot",
                destinations::Reading::Explainer => "explainer-pilot",
            };
            if !valid_see_href(owner, &language, &fragment) {
                return Err(fault(&target.label, "invalid public href".into()));
            }
            for (lang, key, command) in &companion_sites {
                if lang == &language && key == &target.label {
                    let page = paired.get(key).map(|proof| proof.page);
                    let printed = destinations::companion_locator(command, target, lang, page)
                        .map_err(|why| fault(key, why.into()))?;
                    resolved.insert(
                        format!("{command}{{{key}}}"),
                        (printed, owner.into(), language.clone(), fragment.clone()),
                    );
                }
            }
            resolved.insert(
                target.label.clone(),
                (
                    target.locator.clone(),
                    owner.into(),
                    language.clone(),
                    fragment,
                ),
            );
        }
        links.insert(language.clone(), resolved);
        indexes.insert(language, entries);
    }
    Ok((links, indexes))
}
#[cfg(test)]
#[allow(clippy::too_many_arguments)] // Test fixtures use the ordinary screen context.
pub(super) fn plan_screens(
    plans: &mut [DocumentPlan],
    selected: &BTreeMap<String, Vec<ftoo_manifest::DocumentOutput>>,
    book: &ftoo_manifest::AddressBook<'_>,
    skeletons: &CheckedSkeletons<'_>,
    document_sites: &BTreeMap<String, UnitSite>,
    inclusions: &[super::input::Inclusion],
    inputs: &BTreeMap<String, Vec<u8>>,
    mints: &BTreeMap<String, ftoo_manifest::MintOrigin>,
    lookup: Option<&super::registry::CheckedPaperLookup>,
) -> Result<(), DocumentError> {
    plan_screens_with_slots(
        plans,
        selected,
        book,
        skeletons,
        document_sites,
        inclusions,
        &BTreeMap::new(),
        inputs,
        mints,
        lookup,
    )
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // Both passes share checked ownership and destination identities.
pub(super) fn plan_screens_with_slots(
    plans: &mut [DocumentPlan],
    selected: &BTreeMap<String, Vec<ftoo_manifest::DocumentOutput>>,
    book: &ftoo_manifest::AddressBook<'_>,
    skeletons: &CheckedSkeletons<'_>,
    document_sites: &BTreeMap<String, UnitSite>,
    inclusions: &[super::input::Inclusion],
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
    inputs: &BTreeMap<String, Vec<u8>>,
    mints: &BTreeMap<String, ftoo_manifest::MintOrigin>,
    lookup: Option<&super::registry::CheckedPaperLookup>,
) -> Result<(), DocumentError> {
    let empty_virtues = BTreeMap::new();
    let virtues = lookup.map_or(&empty_virtues, super::registry::CheckedPaperLookup::virtues);
    let mut owned = BTreeMap::<(String, String), OwnedDestination>::new();
    let mut anchors = BTreeSet::new();
    for plan in plans.iter() {
        let targets = &selected[&plan.document];
        if !targets.contains(&ftoo_manifest::DocumentOutput::Markdown)
            || !targets.contains(&ftoo_manifest::DocumentOutput::Fragment)
        {
            continue;
        }
        let positions = &skeletons.documents()[&plan.document];
        check_excerpt_shape(plan, positions[0].site())?;
        if gap_template(&plan.language, GapPosition::Before).is_none() {
            return Err(screen_failure(
                plan,
                &document_sites[&plan.document],
                AssemblyFault::MissingScreenTemplates {
                    language: plan.language.clone(),
                },
            ));
        }
        for (index, block) in plan.blocks.iter().enumerate().skip(1) {
            {
                for eq in super::html::block_equations(block) {
                    for row in &eq.rows {
                        if let Some(fragment) = &row.fragment
                            && !anchors.insert((
                                plan.document.clone(),
                                plan.language.clone(),
                                fragment.clone(),
                            ))
                        {
                            return Err(screen_failure(
                                plan,
                                &block.site,
                                AssemblyFault::DuplicatePublicAnchor {
                                    fragment: fragment.clone(),
                                },
                            ));
                        }
                    }
                }
            }
            for fragment in block.container_fragments() {
                if !anchors.insert((
                    plan.document.clone(),
                    plan.language.clone(),
                    fragment.clone(),
                )) {
                    return Err(screen_failure(
                        plan,
                        &block.site,
                        AssemblyFault::DuplicatePublicAnchor {
                            fragment: fragment.clone(),
                        },
                    ));
                }
            }
            if block.result.is_some() {
                continue;
            }
            if let Some(econ) = &block.econ
                && !anchors.insert((
                    plan.document.clone(),
                    plan.language.clone(),
                    econ.fragment.clone(),
                ))
            {
                return Err(screen_failure(
                    plan,
                    &block.site,
                    AssemblyFault::DuplicatePublicAnchor {
                        fragment: econ.fragment.clone(),
                    },
                ));
            }
            if !is_refrain(block) || block.quotation {
                continue;
            }
            let site = if slots.is_empty() {
                positions[index].site()
            } else {
                &block.site
            };
            let plain_refrain = matches!(block.plain, Some(PlainBlock::Refrain { quoted: false }));
            let (handle, fragment) = if plain_refrain {
                let slug = block
                    .unit
                    .strip_prefix("sec:refrain:")
                    .expect("checked refrain id");
                (String::new(), format!("refrain-{slug}"))
            } else {
                let target = ftoo_manifest::AddressTarget::Documentary(block.unit.clone());
                let handle = book.reader_identity(target).map_err(|fault| {
                    screen_failure(
                        plan,
                        site,
                        AssemblyFault::ReaderIdentity {
                            target: fault.target,
                            reason: fault.reason,
                            candidates: fault.candidates,
                        },
                    )
                })?;
                let fragment = public_fragment(plan, site, &handle)?;
                (handle, fragment)
            };
            if !anchors.insert((
                plan.document.clone(),
                plan.language.clone(),
                fragment.clone(),
            )) {
                return Err(screen_failure(
                    plan,
                    site,
                    AssemblyFault::DuplicatePublicAnchor { fragment },
                ));
            }
            let binding_site = (!plain_refrain)
                .then(|| {
                    book.common_descriptors()
                        .find(|descriptor| descriptor.handle() == handle.as_str())
                        .and_then(|descriptor| match descriptor.origin() {
                            ftoo_manifest::CommonOrigin::Documentary { admitted_at, .. } => {
                                Some(admitted_at.clone())
                            }
                            ftoo_manifest::CommonOrigin::Theory(_) => None,
                        })
                })
                .flatten();
            let refrain = ScreenRefrain {
                handle,
                bound_label: block.unit.clone(),
                fragment,
                quotation: None,
                site: site.clone(),
                binding_site,
            };
            let duplicate_fragment = refrain.fragment.clone();
            if owned
                .insert(
                    (block.unit.clone(), plan.language.clone()),
                    OwnedDestination {
                        document: plan.document.clone(),
                        refrain,
                    },
                )
                .is_some()
            {
                return Err(screen_failure(
                    plan,
                    site,
                    AssemblyFault::DuplicatePublicAnchor {
                        fragment: duplicate_fragment,
                    },
                ));
            }
        }
    }
    let empty_targets = BTreeMap::new();
    let paired = lookup.map_or(&empty_targets, |lookup| &lookup.paired);
    let empty_prints = super::registry::PrintEvidence::default();
    let prints = lookup.map_or(&empty_prints, |lookup| &lookup.prints);
    for plan in plans.iter_mut() {
        for block in &mut plan.blocks {
            let rows = prints
                .virtues
                .get(&block.unit)
                .map_or(&[][..], Vec::as_slice);
            if block.unit.contains("::paragraph:")
                && let Err((label, site)) = apply_virtue_modes(&mut block.runs, rows)
            {
                return Err(super::failure(
                    RuleId::M055,
                    AssemblyStage::Emission,
                    AssemblySite::Source(site),
                    AssemblyFault::ReferenceDestination {
                        label,
                        reason: "missing shipped virtue mode".into(),
                    },
                ));
            }
            for run in &block.runs {
                if let Inline::Virtue {
                    first_use: true,
                    word,
                    site,
                    ..
                } = run
                    && !anchors.insert((
                        plan.document.clone(),
                        plan.language.clone(),
                        format!("virtue-{word}"),
                    ))
                {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Emission,
                        AssemblySite::Source(site.clone()),
                        AssemblyFault::DuplicatePublicAnchor {
                            fragment: format!("virtue-{word}"),
                        },
                    ));
                }
            }
        }
    }
    let (links, indexes) = resolve_see(
        plans, selected, inputs, mints, slots, &anchors, virtues, paired,
    )?;
    for plan in plans.iter_mut() {
        let targets = &selected[&plan.document];
        if !targets.contains(&ftoo_manifest::DocumentOutput::Markdown)
            || !targets.contains(&ftoo_manifest::DocumentOutput::Fragment)
        {
            continue;
        }
        let positions = &skeletons.documents()[&plan.document];
        let empty_links = BTreeMap::new();
        let link = links.get(&plan.language).unwrap_or(&empty_links);
        for block in &mut plan.blocks {
            let flags = prints.tags.get(&block.unit).map_or(&[][..], Vec::as_slice);
            let mut groups = vec![&mut block.runs];
            {
                let series = match &mut block.plain {
                    Some(PlainBlock::SeriesList { items }) => items.as_mut_slice(),
                    Some(PlainBlock::Itemize { items }) => {
                        groups.extend(items.iter_mut().flatten());
                        &mut []
                    }
                    _ => &mut [],
                };
                for child in block
                    .result
                    .iter_mut()
                    .flat_map(|result| &mut result.children)
                    .chain(series.iter_mut().flat_map(|item| &mut item.children))
                {
                    if let super::equation::ResultChildPlan::Use { runs: body, .. }
                    | super::equation::ResultChildPlan::Paragraph(body) = child
                    {
                        groups.push(body);
                    }
                }
            }
            if let Err((label, site)) = groups
                .into_iter()
                .try_for_each(|runs| bind_see(runs, link, virtues))
                .and_then(|()| apply_companion_modes(&mut block.runs, flags))
            {
                return Err(screen_failure(
                    plan,
                    &site,
                    AssemblyFault::ReferenceDestination {
                        label,
                        reason: "unbound reference destination".into(),
                    },
                ));
            }
        }
        let mut gaps = Vec::new();
        for index in 0..plan.blocks.len() {
            let position = if index == 0 {
                GapPosition::Before
            } else if index + 1 == plan.blocks.len() {
                GapPosition::After
            } else {
                GapPosition::Between
            };
            let mut gap = screen_gap(plan, positions[0].site(), position)?;
            if position == GapPosition::Between {
                let fragment = |block: &Block| {
                    super::input::fragment_path(
                        &plan.document,
                        super::corpus::physical_owner(&block.unit, &plan.document, slots),
                    )
                };
                let first = inclusions
                    .iter()
                    .find(|inclusion| inclusion.fragment == fragment(&plan.blocks[index]))
                    .expect("checked excerpt inclusion");
                let second = inclusions
                    .iter()
                    .find(|inclusion| inclusion.fragment == fragment(&plan.blocks[index + 1]))
                    .expect("checked excerpt inclusion");
                if !source_material_between(first, second, inputs) {
                    gap.message.clear();
                }
            }
            if index > 0 {
                gap.boundaries.push(if slots.is_empty() {
                    positions[index].site().clone()
                } else {
                    plan.blocks[index].site.clone()
                });
            }
            if index + 1 < plan.blocks.len() {
                gap.boundaries.push(if slots.is_empty() {
                    positions[index + 1].site().clone()
                } else {
                    plan.blocks[index + 1].site.clone()
                });
            }
            gaps.push(gap);
        }
        let mut refrains = Vec::new();
        for (index, block) in plan.blocks.iter().enumerate().skip(1) {
            if !is_refrain(block) {
                continue;
            }
            let site = if slots.is_empty() {
                positions[index].site()
            } else {
                &block.site
            };
            let source_document = skeletons
                .corpus()
                .units()
                .iter()
                .find(|unit| unit.label().as_str() == block.unit)
                .expect("checked skeleton unit")
                .document();
            if !block.quotation && source_document != plan.document {
                return Err(screen_failure(
                    plan,
                    site,
                    AssemblyFault::ExcerptShape {
                        document: plan.document.clone(),
                        positions: plan.blocks.len(),
                    },
                ));
            }
            if block.quotation
                && (!selected.get(source_document).is_some_and(|targets| {
                    targets.contains(&ftoo_manifest::DocumentOutput::Markdown)
                }) || !skeletons.corpus().documents()[source_document].contains(&plan.language))
            {
                return Err(missing_markdown_owner(
                    plan,
                    site,
                    source_document,
                    &block.unit,
                    document_sites,
                ));
            }
            let Some(destination) = owned.get(&(block.unit.clone(), plan.language.clone())) else {
                return Err(missing_markdown_owner(
                    plan,
                    site,
                    source_document,
                    &block.unit,
                    document_sites,
                ));
            };
            if destination.document != source_document {
                return Err(missing_markdown_owner(
                    plan,
                    site,
                    source_document,
                    &block.unit,
                    document_sites,
                ));
            }
            let mut refrain = destination.refrain.clone();
            if block.quotation {
                let reader_path =
                    format!("generated/documents/{source_document}/{}.md", plan.language);
                let href = if refrain.handle.is_empty() {
                    plain_refrain_href(source_document, &plan.language, &refrain.fragment)
                        .ok_or_else(|| {
                            screen_failure(
                                plan,
                                site,
                                AssemblyFault::InvalidQuotationHref {
                                    href: refrain.fragment.clone(),
                                },
                            )
                        })?
                } else {
                    public_href(
                        plan,
                        site,
                        source_document,
                        &plan.language,
                        &refrain.fragment,
                    )?
                };
                refrain.quotation = Some(ScreenQuotation {
                    owner_document: source_document.into(),
                    language: plan.language.clone(),
                    reader_path,
                    fragment: refrain.fragment.clone(),
                    href,
                    owner_site: destination.refrain.site.clone(),
                });
                refrain.site = site.clone();
            }
            refrains.push(refrain);
        }
        let reading = reading(&plan.document);
        let index: Vec<_> = indexes
            .get(&plan.language)
            .into_iter()
            .flatten()
            .filter(|entry| Some(entry.document) == reading)
            .cloned()
            .collect();
        let html_gaps = html_gaps(plan);
        let entries = super::bibliography::entries(plan);
        let mut end_matter = Vec::new();
        if !index.is_empty() {
            end_matter.push(ScreenEndMatter::Unavailable(index.clone()));
        }
        if !entries.is_empty() {
            end_matter.push(ScreenEndMatter::References(entries));
        }
        plan.screen = Some(ScreenPlan {
            gaps,
            refrains,
            index,
            html_gaps,
            end_matter,
        });
        check_public_anchors(plan)?;
    }
    for plan in plans.iter() {
        require_bibliography_screen(plan)?;
    }
    Ok(())
}

fn require_bibliography_screen(plan: &DocumentPlan) -> Result<(), DocumentError> {
    if plan.screen.is_some() {
        return Ok(());
    }
    for block in &plan.blocks {
        if let Some(Inline::BibliographyCitation { site, .. }) = block
            .runs
            .iter()
            .find(|run| matches!(run, Inline::BibliographyCitation { .. }))
        {
            return Err(super::failure(
                RuleId::M055,
                AssemblyStage::Ownership,
                AssemblySite::Source(site.clone()),
                AssemblyFault::UnknownToken {
                    value: "bibliography citation".into(),
                    expected: vec!["screen bibliography consumer".into()],
                },
            ));
        }
    }
    Ok(())
}
impl DocumentPlan {
    pub(super) fn planned_equation_targets(&self) -> Vec<super::PlannedEquationTarget> {
        let mut targets = Vec::new();
        for block in &self.blocks {
            for eq in super::html::block_equations(block) {
                for row in &eq.rows {
                    let key = row
                        .label
                        .as_ref()
                        .map(|label| label.key.as_str())
                        .or_else(|| row.tag.as_ref().map(|tag| tag.key.as_str()));
                    if let (Some(key), Some(number), Some(fragment)) =
                        (key, &row.number, &row.fragment)
                    {
                        targets.push(super::PlannedEquationTarget {
                            document: self.document.clone(),
                            language: self.language.clone(),
                            unit: block.unit.clone(),
                            key: key.into(),
                            number: number.clone(),
                            fragment: fragment.clone(),
                            source: row.site.path.clone(),
                            start_byte: row.site.start_byte,
                        });
                    }
                }
            }
        }
        targets
    }
    #[allow(clippy::too_many_lines)] // Every target's records retain one source-ordered inventory.
    pub fn records(&self, target: DocumentTarget) -> Vec<EmissionRecord> {
        let mut records = Vec::new();
        for (index, block) in self.blocks.iter().enumerate() {
            records.push(EmissionRecord {
                kind: if block.depth.is_some() {
                    EmissionKind::Heading
                } else if !block.displays.is_empty() {
                    EmissionKind::Caption
                } else {
                    EmissionKind::Paragraph
                },
                unit: block.unit.clone(),
                language: self.language.clone(),
                target,
                occurrence: None,
                value: {
                    if let Some(result) = &block.result {
                        result.record_value(target)
                    } else if let Some(PlainBlock::Table(grid)) = &block.plain {
                        if target == DocumentTarget::Markdown && !grid.forge_admitted() {
                            WITHHELD_PASSAGE.into()
                        } else {
                            super::latex::grid(grid)
                        }
                    } else if let Some(PlainBlock::Equation(eq)) = &block.plain {
                        super::equation::render_latex(eq)
                    } else if let Some(PlainBlock::SeriesList { items }) = &block.plain {
                        series_text(items, target)
                    } else if let Some(PlainBlock::Itemize { items }) = &block.plain {
                        items
                            .iter()
                            .flatten()
                            .map(|item| {
                                if target == DocumentTarget::Markdown {
                                    return item.iter().map(canonical_run).collect::<String>();
                                }
                                let recovered: Vec<_> = item
                                    .iter()
                                    .filter_map(|run| expected_run(run, target, false))
                                    .collect();
                                // Child admission rejects unresolved references before records are assembled.
                                slot_recovered_text(&recovered).expect("checked list item")
                            })
                            .collect::<Vec<_>>()
                            .join(" ")
                    } else {
                        // Only prose text shares apostrophe spellings; handles and mentions stay literal.
                        block
                            .runs
                            .iter()
                            .map(|run| match run {
                                Inline::Text(text) if target == DocumentTarget::Latex => {
                                    text.replace('\'', "’")
                                }
                                _ => canonical_run(run),
                            })
                            .collect::<String>()
                    }
                },
                site: block.site.clone(),
            });
            let mut inline_runs = Vec::new();
            flatten_runs(&block.runs, &mut inline_runs);
            {
                for child in block.container_children() {
                    match child {
                        super::equation::ResultChildPlan::Use { runs, .. }
                        | super::equation::ResultChildPlan::Paragraph(runs) => {
                            flatten_runs(runs, &mut inline_runs);
                        }
                        super::equation::ResultChildPlan::Equation(eq) => {
                            inline_runs.extend(eq.inline_runs());
                        }
                    }
                }
            }
            if let Some(PlainBlock::Equation(eq)) = &block.plain {
                inline_runs.extend(eq.inline_runs());
            }
            if let Some(PlainBlock::Itemize { items }) = &block.plain {
                for item in items.iter().flatten() {
                    flatten_runs(item, &mut inline_runs);
                }
            }
            for run in inline_runs {
                let (kind, value, site) = match run {
                    Inline::Text(_) | Inline::Styled { .. } => continue,
                    Inline::Tag { label, site, .. } => (EmissionKind::Tag, label, site),
                    Inline::PaperTag { value, site, .. } => {
                        (EmissionKind::Tag, &value.target, site)
                    }
                    Inline::DocumentaryPaperTag { value, site, .. } => (
                        EmissionKind::DocumentaryTag {
                            key: value.key.clone(),
                        },
                        &value.target,
                        site,
                    ),
                    Inline::See {
                        label,
                        locator,
                        owner,
                        language,
                        fragment,
                        site,
                        ..
                    } => {
                        records.push(EmissionRecord {
                            kind: EmissionKind::See {
                                target: label.clone(),
                            },
                            unit: block.unit.clone(),
                            language: self.language.clone(),
                            target,
                            occurrence: site.occurrence,
                            value: if target == DocumentTarget::Markdown {
                                format!(
                                    "{locator}\t{}",
                                    markdown_document_href(owner, language, fragment)
                                )
                            } else {
                                label.clone()
                            },
                            site: site.clone(),
                        });
                        continue;
                    }
                    Inline::Virtue {
                        first_use,
                        word,
                        key,
                        owner,
                        language,
                        fragment,
                        site,
                        ..
                    } => {
                        records.push(EmissionRecord {
                            kind: EmissionKind::Virtue { key: key.clone() },
                            unit: block.unit.clone(),
                            language: self.language.clone(),
                            target,
                            occurrence: site.occurrence,
                            value: if target == DocumentTarget::Markdown {
                                format!(
                                    "{word}\t{}",
                                    if *first_use {
                                        format!("#{fragment}")
                                    } else {
                                        markdown_document_href(owner, language, fragment)
                                    }
                                )
                            } else {
                                word.clone()
                            },
                            site: site.clone(),
                        });
                        continue;
                    }
                    Inline::Math { key, site, .. } => (EmissionKind::Math, key, site),
                    Inline::Citation {
                        text,
                        site,
                        identity,
                    } => (
                        EmissionKind::Citation(Box::new(identity.clone())),
                        text,
                        site,
                    ),
                    Inline::BibliographyCitation {
                        kind,
                        entries,
                        label,
                        site,
                    } => (
                        EmissionKind::BibliographyCitation {
                            kind: *kind,
                            keys: entries.iter().map(|entry| entry.key.clone()).collect(),
                            anchors: if target == DocumentTarget::Markdown {
                                entries.iter().map(|entry| entry.anchor.clone()).collect()
                            } else {
                                Vec::new()
                            },
                        },
                        label,
                        site,
                    ),
                    Inline::Mention { text, site } => (EmissionKind::Mention, text, site),
                };
                records.push(EmissionRecord {
                    kind,
                    unit: block.unit.clone(),
                    language: self.language.clone(),
                    target,
                    occurrence: site.occurrence,
                    value: value.clone(),
                    site: site.clone(),
                });
            }
            if let Some(body) = block.displays.get(&target) {
                records.push(EmissionRecord {
                    kind: EmissionKind::Body,
                    unit: block.unit.clone(),
                    language: self.language.clone(),
                    target,
                    occurrence: None,
                    value: body.source.clone(),
                    site: body.site.clone(),
                });
                for region in &body.regions {
                    let plan = DocumentPlan {
                        document: self.document.clone(),
                        language: self.language.clone(),
                        coverage: self.coverage.clone(),
                        blocks: Vec::new(),
                        screen: None,
                    };
                    records.extend(region_records(region, &plan, target));
                }
            }
            records.extend(pending_records(self, block, target));
            if target == DocumentTarget::Markdown
                && let Some(screen) = &self.screen
            {
                if let Some(refrain_index) = refrain_index(&self.blocks, index) {
                    let refrain = &screen.refrains[refrain_index];
                    if let Some(quotation) = &refrain.quotation {
                        records.push(EmissionRecord {
                            kind: EmissionKind::QuotationLink {
                                owner_document: quotation.owner_document.clone(),
                                language: quotation.language.clone(),
                                reader_path: quotation.reader_path.clone(),
                                fragment: quotation.fragment.clone(),
                            },
                            unit: block.unit.clone(),
                            language: self.language.clone(),
                            target,
                            occurrence: Some(refrain_index),
                            value: quotation.href.clone(),
                            site: refrain.site.clone(),
                        });
                    } else {
                        records.push(EmissionRecord {
                            kind: EmissionKind::PublicAnchor {
                                fragment: refrain.fragment.clone(),
                            },
                            unit: block.unit.clone(),
                            language: self.language.clone(),
                            target,
                            occurrence: Some(refrain_index),
                            value: refrain.fragment.clone(),
                            site: refrain.site.clone(),
                        });
                    }
                    if !refrain.handle.is_empty() {
                        records.push(EmissionRecord {
                            kind: EmissionKind::RefrainHandle {
                                role: if refrain.quotation.is_some() {
                                    RefrainRole::Quoted
                                } else {
                                    RefrainRole::Owned
                                },
                                handle: refrain.handle.clone(),
                                bound_label: refrain.bound_label.clone(),
                            },
                            unit: block.unit.clone(),
                            language: self.language.clone(),
                            target,
                            occurrence: Some(refrain_index),
                            value: refrain.handle.clone(),
                            site: refrain.site.clone(),
                        });
                    }
                }
                let gap = &screen.gaps[index];
                if !gap.message.is_empty() {
                    records.push(EmissionRecord {
                        kind: EmissionKind::Gap {
                            index,
                            position: gap.position,
                        },
                        unit: String::new(),
                        language: self.language.clone(),
                        target,
                        occurrence: Some(index),
                        value: gap.message.clone(),
                        site: gap.site.clone(),
                    });
                }
            }
        }
        if target == DocumentTarget::Markdown {
            for section in end_matter(self) {
                let EndMatter::Unavailable(entries) = section else {
                    continue;
                };
                records.push(EmissionRecord {
                    kind: EmissionKind::IndexHeading,
                    unit: String::new(),
                    language: self.language.clone(),
                    target,
                    occurrence: None,
                    value: format!(
                        "{} References to unavailable content",
                        "#".repeat(end_matter_heading_depth(self))
                    ),
                    site: self.blocks[0].site.clone(),
                });
                for entry in entries {
                    records.push(EmissionRecord {
                        kind: EmissionKind::IndexEntry {
                            fragment: entry.fragment.clone(),
                        },
                        unit: String::new(),
                        language: self.language.clone(),
                        target,
                        occurrence: None,
                        value: super::destinations::index_text(entry),
                        site: self.blocks[0].site.clone(),
                    });
                }
            }
        }
        records
    }
    pub fn origins(&self, target: DocumentTarget) -> Vec<SourceOrigin> {
        self.records(target)
            .into_iter()
            .flat_map(|record| {
                if let EmissionKind::Citation(identity) = &record.kind {
                    citation_origins(identity, &record.site, &record.unit, &record.language)
                } else if let EmissionKind::PendingExplanation(entry) = record.kind {
                    entry
                        .occurrences
                        .into_iter()
                        .flat_map(|occurrence| [occurrence.definition, occurrence.source])
                        .collect::<Vec<_>>()
                } else if let EmissionKind::Gap { index, .. } = record.kind {
                    std::iter::once(record.site)
                        .chain(
                            self.screen
                                .as_ref()
                                .into_iter()
                                .flat_map(|screen| screen.gaps[index].boundaries.iter().cloned()),
                        )
                        .map(|site| SourceOrigin {
                            unit: None,
                            language: Some(record.language.clone()),
                            target: Some(target),
                            site,
                        })
                        .collect::<Vec<_>>()
                } else if matches!(
                    &record.kind,
                    EmissionKind::RefrainHandle { .. } | EmissionKind::QuotationLink { .. }
                ) {
                    let quotation_link = matches!(&record.kind, EmissionKind::QuotationLink { .. });
                    let mut sites = vec![record.site];
                    if let Some(screen) = &self.screen
                        && let Some(index) = record.occurrence
                    {
                        if let Some(binding) = &screen.refrains[index].binding_site {
                            sites.push(binding.clone());
                        }
                        if quotation_link && let Some(quotation) = &screen.refrains[index].quotation
                        {
                            sites.push(quotation.owner_site.clone());
                        }
                    }
                    sites
                        .into_iter()
                        .map(|site| SourceOrigin {
                            unit: Some(record.unit.clone()),
                            language: Some(record.language.clone()),
                            target: Some(target),
                            site,
                        })
                        .collect::<Vec<_>>()
                } else {
                    vec![SourceOrigin {
                        unit: Some(record.unit),
                        language: Some(record.language),
                        target: Some(target),
                        site: record.site,
                    }]
                }
            })
            .chain(self.coverage.all_runs().filter_map(|run| match run {
                Inline::Tag { site, .. } => Some(SourceOrigin {
                    unit: None,
                    language: Some(self.language.clone()),
                    target: Some(target),
                    site: site.clone(),
                }),
                _ => None,
            }))
            .collect()
    }
}
fn collect_reader_error(errors: &mut Vec<AssemblyDiagnostic>, error: DocumentError) {
    let DocumentError::Assembly(found) = error else {
        unreachable!("reader identity fault")
    };
    for diagnostic in found.diagnostics() {
        // Shared statement runs are mapped for both targets, but have one site.
        if !errors.contains(diagnostic) {
            errors.push(diagnostic.clone());
        }
    }
}
pub(super) fn check_handle_position(
    document: &str,
    unit: &ftoo_manifest::CheckedUnit,
    language: &str,
    paragraph: bool,
    paper_documents: &BTreeSet<String>,
    errors: &mut Vec<AssemblyDiagnostic>,
) {
    if paragraph && paper_documents.contains(document) {
        return;
    }
    for placement in unit.texts()[language].handle_occurrences() {
        errors.push(AssemblyDiagnostic {
            rule: RuleId::M039,
            stage: AssemblyStage::Emission,
            document: Some(document.into()),
            unit: Some(unit.label().as_str().into()),
            language: Some(language.into()),
            target: None,
            site: AssemblySite::Source(placement.site().clone()),
            fault: AssemblyFault::UnsupportedParagraphBody {
                reason: "auxiliary handle is outside an owning paper paragraph".into(),
            },
        });
    }
}

#[allow(clippy::too_many_lines)] // Document positions, recovery sites and screen inventories share one pass.
#[allow(clippy::too_many_arguments)] // All checked document inputs remain explicit at this boundary.
fn slot_child_inline(
    source: &[ftoo_manifest::corpus::SlotRun],
    site: &UnitSite,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    notation: Option<&RenderableNotation<'_, '_, '_>>,
    context: SlotInlineContext,
    owner: SlotInlineOwner<'_>,
) -> Result<Vec<Inline>, DocumentError> {
    fn check(
        source: &[ftoo_manifest::corpus::SlotRun],
        site: &UnitSite,
    ) -> Result<(), DocumentError> {
        for (index, run) in source.iter().enumerate() {
            let run_site = site.child("runs").child(&index.to_string());
            match run {
                ftoo_manifest::corpus::SlotRun::Reference { command, key } => {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(run_site),
                        AssemblyFault::UnknownToken {
                            value: format!("{command}{{{key}}}"),
                            expected: vec![
                                "result or list child without an unresolved reference".into(),
                            ],
                        },
                    ));
                }
                ftoo_manifest::corpus::SlotRun::Style { children, .. } => {
                    check(children, &run_site)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
    check(source, site)?;
    slot_inline(source, site, paper_lookup, notation, context, owner)
}

fn slot_math_error(
    owner: SlotInlineOwner<'_>,
    site: &UnitSite,
    key: &str,
    bytes: std::ops::Range<usize>,
    fault: AssemblyFault,
) -> DocumentError {
    let mut diagnostic =
        equation_diagnostic(owner.document, owner.unit, site, key, vec![], bytes, fault);
    diagnostic.language = Some(owner.language.into());
    DocumentError::Assembly(
        AssemblyErrors::from_diagnostics(vec![diagnostic]).expect("one mathematical diagnostic"),
    )
}

pub(super) fn slot_inline_checked(
    source: &str,
    definition_site: UnitSite,
    site: UnitSite,
    key: String,
    notation: &RenderableNotation<'_, '_, '_>,
    owner: SlotInlineOwner<'_>,
) -> Result<Inline, DocumentError> {
    let (effect, operand) =
        ftoo_manifest::corpus::scoped_operand(source, false).map_err(|why| {
            slot_math_error(
                owner,
                &definition_site,
                &key,
                0..source.len(),
                AssemblyFault::UnknownToken {
                    value: source.into(),
                    expected: vec![why],
                },
            )
        })?;
    let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus(notation.catalogue(), &operand)
        .map_err(|(bytes, fault)| {
            slot_math_error(
                owner,
                &definition_site,
                &key,
                bytes,
                AssemblyFault::UnknownToken {
                    value: format!("{fault:?}"),
                    expected: vec!["checked corpus math syntax".into()],
                },
            )
        })?;
    let checked = parsed.check_corpus().map_err(|cause| {
        slot_math_error(
            owner,
            &definition_site,
            &key,
            0..source.len(),
            AssemblyFault::MathNotation {
                cause: crate::NotationRenderError::Admission(cause),
            },
        )
    })?;
    let bound = notation.bind_corpus(checked).map_err(|cause| {
        slot_math_error(
            owner,
            &definition_site,
            &key,
            notation_bytes(&cause, &[], source.len()),
            AssemblyFault::MathNotation { cause },
        )
    })?;
    let unicode = bound
        .render_source(RenderTarget::Unicode)
        .map_err(|cause| {
            slot_math_error(
                owner,
                &definition_site,
                &key,
                notation_bytes(&cause, &[], source.len()),
                AssemblyFault::MathNotation { cause },
            )
        })?;
    let macro_form = bound.render_source(RenderTarget::Macro).map_err(|cause| {
        slot_math_error(
            owner,
            &definition_site,
            &key,
            notation_bytes(&cause, &[], source.len()),
            AssemblyFault::MathNotation { cause },
        )
    })?;
    check_equation_mode(
        &key,
        source.len(),
        false,
        unicode.is_display(),
        macro_form.is_display(),
    )
    .map_err(|(bytes, fault)| slot_math_error(owner, &definition_site, &key, bytes, fault))?;
    Ok(Inline::Math {
        definition_site,
        key,
        markdown: if effect == Some(ftoo_manifest::corpus::MathScope::QuoteBeforeComparison) {
            format!("{}>0", unicode.source())
        } else {
            unicode.source().into()
        },
        latex: if effect.is_some() {
            source.into()
        } else {
            macro_form.source().into()
        },
        pending: unicode.pending_entries().to_vec(),
        site,
    })
}

pub(super) fn semantic_span(kind: StyleKind, children: Vec<Inline>, site: UnitSite) -> Inline {
    let child_sites = (0..children.len())
        .map(|index| site.child("runs").child(&index.to_string()))
        .collect();
    Inline::Styled {
        kind,
        children,
        child_sites,
        site,
    }
}

#[allow(clippy::too_many_lines)] // Each admitted run kind keeps its own located decoding arm.
fn slot_inline(
    source: &[ftoo_manifest::corpus::SlotRun],
    site: &UnitSite,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    notation: Option<&RenderableNotation<'_, '_, '_>>,
    context: SlotInlineContext,
    owner: SlotInlineOwner<'_>,
) -> Result<Vec<Inline>, DocumentError> {
    slot_paragraph_inline(source, site, paper_lookup, notation, context, owner, "")
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // Keep each checked run near its source diagnostic.
fn slot_paragraph_inline(
    source: &[ftoo_manifest::corpus::SlotRun],
    site: &UnitSite,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    notation: Option<&RenderableNotation<'_, '_, '_>>,
    context: SlotInlineContext,
    owner: SlotInlineOwner<'_>,
    bibliography: &str,
) -> Result<Vec<Inline>, DocumentError> {
    let mut output = Vec::new();
    for (index, run) in source.iter().enumerate() {
        match run {
            ftoo_manifest::corpus::SlotRun::Math { source } => {
                if let Some(notation) = notation {
                    let mut run_site = site.child("runs").child(&index.to_string());
                    run_site.occurrence = Some(index);
                    let definition_site = run_site.child("source");
                    let key = format!("corpus_math_{:?}_{index}", site.path);
                    let checked = slot_inline_checked(
                        source,
                        definition_site,
                        run_site,
                        key,
                        notation,
                        owner,
                    )?;
                    let observed = match &checked {
                        Inline::Math { site, markdown, .. } => corpus_math(site, markdown),
                        _ => false,
                    };
                    if (observed
                        && matches!(
                            context,
                            SlotInlineContext::Paragraph | SlotInlineContext::StyledOperand
                        ))
                        || (matches!(context, SlotInlineContext::ContainerBody)
                            && matches!(
                                source.as_str(),
                                r"\quoted{\normGcov{\caringcovector{i}{j}}}"
                                    | r"\quoted{\normGcov{\caringcovector{i}{j}}}>0"
                            ))
                        || matches!(
                            (context, source.as_str()),
                            (SlotInlineContext::GlossExplanation, "-1" | "1")
                                | (
                                    SlotInlineContext::Quotation,
                                    r"\felttotal{i}{j}"
                                        | r"\capgate{i}{j}"
                                        | r"\realizedstake{i}{j}"
                                )
                        )
                    {
                        output.push(checked);
                        continue;
                    }
                }
                return Err(super::failure(
                    RuleId::M055,
                    AssemblyStage::Ownership,
                    AssemblySite::Source(site.child("runs").child(&index.to_string())),
                    AssemblyFault::UnknownToken {
                        value: "corpus mathematics".into(),
                        expected: vec![format!("observed {context:?} mathematics context")],
                    },
                ));
            }
            ftoo_manifest::corpus::SlotRun::Text(value) => {
                if let Some(Inline::Text(previous)) = output.last_mut() {
                    previous.push_str(value);
                } else {
                    output.push(Inline::Text(value.clone()));
                }
            }
            ftoo_manifest::corpus::SlotRun::Mention(text) => {
                let mut run_site = site.child("runs").child(&index.to_string());
                run_site.occurrence = Some(index);
                output.push(Inline::Mention {
                    text: text.clone(),
                    site: run_site,
                });
            }
            ftoo_manifest::corpus::SlotRun::ParagraphLayout(_) => {}
            ftoo_manifest::corpus::SlotRun::Quad | ftoo_manifest::corpus::SlotRun::QQuad => {
                if context != SlotInlineContext::Paragraph {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(site.child("runs").child(&index.to_string())),
                        AssemblyFault::UnknownToken {
                            value: "wide spacing".into(),
                            expected: vec!["prose paragraph".into()],
                        },
                    ));
                }
                let space = if matches!(run, ftoo_manifest::corpus::SlotRun::Quad) {
                    "\u{2003}"
                } else {
                    "\u{2003}\u{2003}"
                };
                if let Some(Inline::Text(previous)) = output.last_mut() {
                    previous.push_str(space);
                } else {
                    output.push(Inline::Text(space.into()));
                }
            }
            ftoo_manifest::corpus::SlotRun::ControlSpace
            | ftoo_manifest::corpus::SlotRun::EnSpace => {
                if let Some(Inline::Text(previous)) = output.last_mut() {
                    previous.push(' ');
                } else {
                    output.push(Inline::Text(" ".into()));
                }
            }
            ftoo_manifest::corpus::SlotRun::Style { kind, children } => {
                if children
                    .iter()
                    .any(|child| matches!(child, ftoo_manifest::corpus::SlotRun::Math { .. }))
                    && !(context == SlotInlineContext::Paragraph && kind.admits_children(children))
                {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(site.child("runs").child(&index.to_string())),
                        AssemblyFault::UnknownToken {
                            value: "styled mathematics".into(),
                            expected: vec!["unstyled corpus mathematics".into()],
                        },
                    ));
                }
                let span_site = site.child("runs").child(&index.to_string());
                let nested = if context == SlotInlineContext::Paragraph {
                    SlotInlineContext::StyledOperand
                } else {
                    context
                };
                let children = slot_inline(
                    children,
                    &span_site.child("children"),
                    paper_lookup,
                    notation,
                    nested,
                    owner,
                )?;
                output.push(Inline::Styled {
                    kind: match kind {
                        ftoo_manifest::corpus::SlotStyle::Strong => StyleKind::Strong,
                        ftoo_manifest::corpus::SlotStyle::Emphasis => StyleKind::Emphasis,
                    },
                    child_sites: (0..children.len())
                        .map(|i| span_site.child("children").child(&i.to_string()))
                        .collect(),
                    children,
                    site: span_site,
                });
            }
            ftoo_manifest::corpus::SlotRun::PaperTag { command, star, key } => {
                let mut run_site = site.child("runs").child(&index.to_string());
                run_site.occurrence = Some(index);
                let resolution = paper_lookup
                    .and_then(|lookup| lookup.resolve(key))
                    .ok_or_else(|| {
                        super::failure(
                            RuleId::M042,
                            AssemblyStage::Ownership,
                            AssemblySite::Source(run_site.clone()),
                            AssemblyFault::UnknownToken {
                                value: key.clone(),
                                expected: vec!["available checked paper reference tag".into()],
                            },
                        )
                    })?;
                match resolution {
                    ftoo_manifest::PaperResolution::Available(value)
                        if command == "\\ptg"
                            && value.key == *key
                            && matches!(value.target_kind.as_str(), "node" | "evidence")
                            && owner.document == "explainer-pilot"
                            && owner.language == "en" =>
                    {
                        output.push(Inline::See {
                            label: key.clone(),
                            source_command: Some(if *star { "\\ptg*" } else { "\\ptg" }.into()),
                            locator: value.spelling,
                            owner: String::new(),
                            language: String::new(),
                            fragment: String::new(),
                            site: run_site,
                        });
                    }
                    ftoo_manifest::PaperResolution::Available(value)
                        if value.key == *key && command != r"\ptg" =>
                    {
                        output.push(Inline::PaperTag {
                            value,
                            mint: None,
                            source_command: Some(command.clone()),
                            star: *star,
                            site: run_site,
                        });
                    }
                    ftoo_manifest::PaperResolution::Documentary(value)
                        if command == "\\ftag" && value.key == *key =>
                    {
                        output.push(Inline::DocumentaryPaperTag {
                            value,
                            source_command: command.clone(),
                            star: *star,
                            site: run_site,
                        });
                    }
                    ftoo_manifest::PaperResolution::Documentary(value)
                        if command == "\\ptg"
                            && value.key == *key
                            && owner.document == "explainer-pilot"
                            && owner.language == "en" =>
                    {
                        output.push(Inline::See {
                            label: key.clone(),
                            source_command: Some(if *star { "\\ptg*" } else { "\\ptg" }.into()),
                            locator: value.spelling,
                            owner: String::new(),
                            language: String::new(),
                            fragment: String::new(),
                            site: run_site,
                        });
                    }
                    _ => {
                        return Err(super::failure(
                            RuleId::M042,
                            AssemblyStage::Ownership,
                            AssemblySite::Source(run_site),
                            AssemblyFault::UnknownToken {
                                value: key.clone(),
                                expected: vec!["available checked paper reference tag".into()],
                            },
                        ));
                    }
                }
            }
            ftoo_manifest::corpus::SlotRun::VisibleHandle { key }
            | ftoo_manifest::corpus::SlotRun::InvisibleHandle { key } => {
                let mut run_site = site.child("runs").child(&index.to_string());
                run_site.occurrence = Some(index);
                let mut value = checked_handle_binding(key, &run_site, |key| {
                    paper_lookup.and_then(|lookup| lookup.resolve_mint(key))
                })?;
                value.target.clone_from(key);
                output.push(Inline::PaperTag {
                    value,
                    mint: Some(key.clone()),
                    source_command: Some("\\handle".into()),
                    star: matches!(run, ftoo_manifest::corpus::SlotRun::InvisibleHandle { .. }),
                    site: run_site,
                });
            }
            ftoo_manifest::corpus::SlotRun::Virtue { word, companion } => {
                output.push(Inline::Virtue {
                    word: word.clone(),
                    companion: *companion,
                    first_use: false,
                    key: String::new(),
                    semantic: String::new(),
                    owner: String::new(),
                    language: String::new(),
                    fragment: String::new(),
                    site: site.child("runs").child(&index.to_string()),
                });
            }
            ftoo_manifest::corpus::SlotRun::BibliographyCitation { command, keys } => {
                let run_site = site.child("runs").child(&index.to_string());
                let kind = if command == "\\parencite" {
                    ftoo_manifest::BibliographyCitationKind::Parenthetical
                } else {
                    ftoo_manifest::BibliographyCitationKind::Textual
                };
                let derived = paper_lookup.map_or(
                    "",
                    super::registry::CheckedPaperLookup::derived_bibliography,
                );
                let entries = keys
                    .iter()
                    .map(|key| {
                        super::bibliography::resolve_with_lookup(
                            bibliography,
                            derived,
                            key,
                            &run_site,
                            kind,
                            paper_lookup,
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                output.push(Inline::BibliographyCitation {
                    kind,
                    label: super::bibliography::citation_label(kind, &entries),
                    entries,
                    site: run_site,
                });
            }
            ftoo_manifest::corpus::SlotRun::Gloss { term, explanation } => {
                let run_site = site.child("runs").child(&index.to_string());
                let term_site = run_site.child("term");
                let explanation_site = run_site.child("explanation");
                if explanation
                    .iter()
                    .any(|child| matches!(child, ftoo_manifest::corpus::SlotRun::Style { .. }))
                {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(explanation_site),
                        AssemblyFault::UnknownToken {
                            value: "styled gloss explanation".into(),
                            expected: vec!["plain explanation".into()],
                        },
                    ));
                }
                let mut children =
                    slot_inline(term, &term_site, paper_lookup, notation, context, owner)?;
                let context = if context == SlotInlineContext::Paragraph
                    && owner.document == "explainer-pilot"
                    && explanation.iter().all(|run| {
                        matches!(
                            run,
                            ftoo_manifest::corpus::SlotRun::Math { .. }
                                | ftoo_manifest::corpus::SlotRun::Text(_)
                        )
                    }) {
                    SlotInlineContext::GlossExplanation
                } else {
                    context
                };
                let body = slot_inline(
                    explanation,
                    &explanation_site,
                    paper_lookup,
                    notation,
                    context,
                    owner,
                )?;
                if let Some(Inline::Text(last)) = children.last_mut() {
                    last.push('\u{a0}');
                } else {
                    children.push(Inline::Text("\u{a0}".into()));
                }
                children.push(semantic_span(
                    StyleKind::Explanation,
                    body,
                    explanation_site,
                ));
                output.push(semantic_span(StyleKind::Gloss, children, run_site));
            }
            ftoo_manifest::corpus::SlotRun::Quoted { children } => {
                let run_site = site.child("runs").child(&index.to_string());
                let context = if context == SlotInlineContext::Paragraph
                    && owner.document == "paper-pilot"
                    && matches!(
                        children.as_slice(),
                        [ftoo_manifest::corpus::SlotRun::Math { .. }]
                    ) {
                    SlotInlineContext::Quotation
                } else {
                    SlotInlineContext::Unobserved
                };
                let body = slot_inline(
                    children,
                    &run_site.child("children"),
                    paper_lookup,
                    notation,
                    context,
                    owner,
                )?;
                output.push(semantic_span(StyleKind::Quoted, body, run_site));
            }
            ftoo_manifest::corpus::SlotRun::GradeWord { word }
            | ftoo_manifest::corpus::SlotRun::RegisterName { word } => {
                let kind = if matches!(run, ftoo_manifest::corpus::SlotRun::GradeWord { .. }) {
                    StyleKind::GradeWord
                } else {
                    StyleKind::RegisterName
                };
                output.push(semantic_span(
                    kind,
                    vec![Inline::Text(word.clone())],
                    site.child("runs").child(&index.to_string()),
                ));
            }
            ftoo_manifest::corpus::SlotRun::CompanionReference { command, star, key } => {
                let mut run_site = site.child("runs").child(&index.to_string());
                run_site.occurrence = Some(index);
                if owner.document != "explainer-pilot" || owner.language != "en" {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(run_site),
                        AssemblyFault::UnknownToken {
                            value: key.clone(),
                            expected: vec!["English companion occurrence".into()],
                        },
                    ));
                }
                output.push(Inline::See {
                    label: key.clone(),
                    source_command: Some(format!("{command}{}", if *star { "*" } else { "" })),
                    locator: String::new(),
                    owner: String::new(),
                    language: String::new(),
                    fragment: String::new(),
                    site: run_site,
                });
            }
            ftoo_manifest::corpus::SlotRun::Reference { command, key } => {
                let mut run_site = site.child("runs").child(&index.to_string());
                run_site.occurrence = Some(index);
                output.push(Inline::See {
                    label: key.clone(),
                    source_command: Some(command.clone()),
                    locator: String::new(),
                    owner: String::new(),
                    language: String::new(),
                    fragment: String::new(),
                    site: run_site,
                });
            }
        }
    }
    Ok(output)
}

/// The recovery grammar for the companion reader has one observed language.
/// Take the lead from that language and require its page and arrow spellings.
fn explainer_literal<'a>(
    inputs: &'a BTreeMap<String, Vec<u8>>,
    language: &str,
    name: &str,
) -> Option<&'a str> {
    if language != "en" {
        return None;
    }
    let text = std::str::from_utf8(inputs.get("documents/paper-build/templates.toml")?).ok()?;
    let mut sections = text.split("[english]");
    sections.next()?;
    let section = sections.next()?.split("\n[").next()?;
    if sections.next().is_some() {
        return None;
    }
    let prefix = format!("{name} = '");
    let mut values = section
        .lines()
        .filter_map(|line| line.strip_prefix(&prefix)?.strip_suffix('\''));
    let value = values.next()?;
    (!value.is_empty() && values.next().is_none()).then_some(value)
}

#[allow(clippy::too_many_arguments)] // The checked child uses the ordinary plan's full owner context.
#[allow(clippy::too_many_lines)] // Both slot forms use the same ordered owner traversal.
fn slot_blocks(
    slot: &ftoo_manifest::corpus::CheckedSlot,
    notation: &RenderableNotation<'_, '_, '_>,
    result_numbers: &BTreeMap<String, String>,
    equation_row_numbers: &super::destinations::EquationRowNumbers,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
    corpus: &ftoo_manifest::LanguageCheckedUnits,
    welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>,
    equations: &Equations,
    displays: &ftoo_manifest::CheckedDisplays<'_>,
    bibliography: &str,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    book: &ftoo_manifest::AddressBook<'_>,
    inputs: &BTreeMap<String, Vec<u8>>,
    document: &str,
    language: &str,
    paper_documents: &BTreeSet<String>,
    errors: &mut Vec<AssemblyDiagnostic>,
) -> Result<Vec<Block>, DocumentError> {
    use ftoo_manifest::corpus::{SlotBlock, SlotResultHeader};
    let mut blocks = Vec::with_capacity(slot.blocks().len());
    let owner = SlotInlineOwner {
        document,
        unit: slot.id(),
        language,
    };
    for (child_index, child) in slot.blocks().iter().enumerate() {
        let site = super::input::site(slot.source())
            .child("unit")
            .child("blocks")
            .child(&child_index.to_string());
        let (unit, depth, paragraph, runs) = match child {
            ftoo_manifest::corpus::SlotBlock::Granting { .. } => {
                unreachable!("checked result child")
            }
            ftoo_manifest::corpus::SlotBlock::Table {
                columns,
                header,
                rows,
            } => {
                let grid = super::display::Grid::from_slot(columns, header, rows);
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: slot.id().into(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: Some(PlainBlock::Table(Box::new(grid))),
                    site,
                    runs: Vec::new(),
                });
                continue;
            }
            ftoo_manifest::corpus::SlotBlock::Equation { .. } => {
                let checked = slot
                    .equations()
                    .iter()
                    .find(|(path, _)| path.as_slice() == [child_index]);
                let Some((_, checked)) = checked else {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(site.clone()),
                        AssemblyFault::UnknownToken {
                            value: slot.id().into(),
                            expected: vec!["checked equation".into()],
                        },
                    ));
                };
                let planned = super::equation::plan_equation(
                    super::equation::DisplayParent::TopLevel,
                    checked,
                    notation,
                    paper_lookup,
                    &BTreeMap::new(),
                    inputs,
                    Some(equation_row_numbers),
                    &site,
                )
                .map_err(|reason| {
                    super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(site.clone()),
                        AssemblyFault::UnknownToken {
                            value: reason,
                            expected: vec!["planned equation".into()],
                        },
                    )
                })?;
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: slot.id().into(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: Some(PlainBlock::Equation(Box::new(planned))),
                    site,
                    runs: Vec::new(),
                });
                continue;
            }
            ftoo_manifest::corpus::SlotBlock::RefrainBody {
                companion, runs, ..
            } => {
                let planned = slot_paragraph_inline(
                    runs,
                    &site,
                    paper_lookup,
                    Some(notation),
                    SlotInlineContext::Refrain,
                    owner,
                    bibliography,
                )?;
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: slot.id().into(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: Some(PlainBlock::RefrainBody {
                        companion: *companion,
                    }),
                    site,
                    runs: planned,
                });
                continue;
            }
            ftoo_manifest::corpus::SlotBlock::FormalNote { layout, runs } => {
                let lead = explainer_literal(inputs, language, "FORMALLY")
                    .filter(|lead| lead.chars().all(|ch| ch.is_alphabetic() || ch == ':'))
                    .ok_or_else(|| {
                        super::failure(
                            RuleId::M055,
                            AssemblyStage::Ownership,
                            AssemblySite::Source(site.clone()),
                            AssemblyFault::UnknownToken {
                                value: language.into(),
                                expected: vec!["formal note lead".into()],
                            },
                        )
                    })?;
                let planned = slot_paragraph_inline(
                    runs,
                    &site,
                    paper_lookup,
                    Some(notation),
                    SlotInlineContext::Note,
                    owner,
                    bibliography,
                )?;
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: slot.id().into(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: Some(PlainBlock::FormalNote {
                        layout: layout.clone(),
                        lead: lead.into(),
                    }),
                    site,
                    runs: planned,
                });
                continue;
            }
            ftoo_manifest::corpus::SlotBlock::Refrain { quoted, unit } => {
                let native = corpus
                    .units()
                    .iter()
                    .find(|entry| entry.label().as_str() == unit)
                    .expect("checked native refrain");
                let text = native.texts()[language].text();
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: unit.clone(),
                    depth: None,
                    quotation: *quoted,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: Some(PlainBlock::Refrain { quoted: *quoted }),
                    site: site.clone(),
                    runs: vec![Inline::Text(text.into())],
                });
                continue;
            }
            SlotBlock::SeriesList { .. }
            | SlotBlock::Gateway { .. }
            | SlotBlock::AppBlock { .. } => {
                let mut planned = Vec::new();
                for (index, (kind, key, heading, body)) in
                    numbered_entries(child).into_iter().enumerate()
                {
                    let item_site = site.child("items").child(&index.to_string());
                    let missing = |value: &str| {
                        super::failure(
                            RuleId::M055,
                            AssemblyStage::Ownership,
                            AssemblySite::Source(item_site.clone()),
                            AssemblyFault::UnknownToken {
                                value: value.to_owned(),
                                expected: vec!["checked series item".into()],
                            },
                        )
                    };
                    let title = box_title(heading).ok_or_else(|| missing(key))?;
                    let number = result_numbers.get(key).ok_or_else(|| missing(key))?;
                    let fragment =
                        super::destinations::result_fragment(key).ok_or_else(|| missing(key))?;
                    let mut children = Vec::new();
                    for (position, nested) in body.iter().enumerate() {
                        let child_site = item_site.child("children").child(&position.to_string());
                        let child = match nested {
                            ftoo_manifest::corpus::ResultChild::Paragraph(runs) => {
                                super::equation::ResultChildPlan::Paragraph(slot_inline(
                                    runs,
                                    &child_site,
                                    paper_lookup,
                                    Some(notation),
                                    SlotInlineContext::ContainerBody,
                                    owner,
                                )?)
                            }
                            ftoo_manifest::corpus::ResultChild::Equation(_) => {
                                let (_, checked) = slot
                                    .equations()
                                    .iter()
                                    .find(|(path, _)| {
                                        if kind.is_list() {
                                            path.as_slice() == [child_index, index, position]
                                        } else {
                                            path.as_slice() == [child_index, position]
                                        }
                                    })
                                    .ok_or_else(|| missing(key))?;
                                let equation = super::equation::plan_equation(
                                    match kind {
                                        EntryKind::Appendix => {
                                            super::equation::DisplayParent::Appendix
                                        }
                                        _ => super::equation::DisplayParent::Series,
                                    },
                                    checked,
                                    notation,
                                    paper_lookup,
                                    &BTreeMap::new(),
                                    inputs,
                                    Some(equation_row_numbers),
                                    &child_site,
                                )
                                .map_err(|why| missing(&why))?;
                                super::equation::ResultChildPlan::Equation(equation)
                            }
                            ftoo_manifest::corpus::ResultChild::Block(_) => {
                                return Err(missing(key));
                            }
                        };
                        children.push(child);
                    }
                    planned.push(SeriesPlan {
                        kind,
                        key: key.into(),
                        title,
                        number: number.clone(),
                        fragment,
                        children,
                    });
                }
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: slot.id().into(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: Some(PlainBlock::SeriesList { items: planned }),
                    site,
                    runs: Vec::new(),
                });
                continue;
            }
            ftoo_manifest::corpus::SlotBlock::Itemize { items } => {
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: slot.id().into(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: None,
                    plain: Some(PlainBlock::Itemize {
                        items: items
                            .iter()
                            .enumerate()
                            .map(|(index, paragraphs)| {
                                paragraphs
                                    .iter()
                                    .enumerate()
                                    .map(|(position, runs)| {
                                        slot_child_inline(
                                            runs,
                                            &site
                                                .child("items")
                                                .child(&index.to_string())
                                                .child("children")
                                                .child(&position.to_string()),
                                            paper_lookup,
                                            Some(notation),
                                            SlotInlineContext::ListItem,
                                            owner,
                                        )
                                    })
                                    .collect::<Result<Vec<_>, _>>()
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                    }),
                    site,
                    runs: Vec::new(),
                });
                continue;
            }
            SlotBlock::Result { children, .. }
            | SlotBlock::Statement { children, .. }
            | SlotBlock::Epist { children, .. } => {
                let mut grants = Vec::new();
                let mut ordered = Vec::new();
                for (index, child) in children.iter().enumerate() {
                    let child_site = site.child("children").child(&index.to_string());
                    if let ftoo_manifest::corpus::ResultChild::Block(inner) = child
                        && let ftoo_manifest::corpus::SlotBlock::Granting {
                            explanation,
                            constants,
                            children: body,
                        } = inner.as_ref()
                    {
                        let mut opening = String::from("\\begin{granting}");
                        if !explanation.is_empty() {
                            let lead = slot_inline(
                                explanation,
                                &child_site.child("explanation"),
                                paper_lookup,
                                Some(notation),
                                SlotInlineContext::ContainerBody,
                                owner,
                            )?;
                            opening.push('[');
                            super::latex::prose_inline(&mut opening, &lead);
                            opening.push(']');
                        }
                        opening.push('{');
                        opening.push_str(&constants.join(","));
                        opening.push('}');
                        let first = ordered.len();
                        for (position, nested) in body.iter().enumerate() {
                            ordered.push((
                                nested,
                                vec![child_index, index, position],
                                child_site.child("children").child(&position.to_string()),
                            ));
                        }
                        grants.push(GrantSpan {
                            constants: constants.join(","),
                            explanation: grant_explanation(explanation).ok_or_else(|| {
                                super::failure(
                                    RuleId::M055,
                                    AssemblyStage::Ownership,
                                    AssemblySite::Source(child_site.child("explanation")),
                                    AssemblyFault::UnknownToken {
                                        value: "granting".into(),
                                        expected: vec!["single explanation text run".into()],
                                    },
                                )
                            })?,
                            range: first..ordered.len(),
                            opening,
                        });
                    } else {
                        ordered.push((child, vec![child_index, index], child_site));
                    }
                }
                let (kind, key, title, grade, grade_gap, registered) = match child {
                    SlotBlock::Result {
                        kind,
                        header,
                        grade,
                        grade_gap,
                        ..
                    } => {
                        let key = header.key().unwrap_or_default();
                        let title = match header {
                            SlotResultHeader::Registered { .. } => paper_lookup
                                .and_then(|lookup| lookup.result_header(key))
                                .map(|row| row.title.clone()),
                            SlotResultHeader::Unbacked { title, .. }
                            | SlotResultHeader::TitleOnly { title } => Some(title.clone()),
                        };
                        (
                            ContainerKind::Result(*kind),
                            key,
                            title,
                            *grade,
                            *grade_gap,
                            matches!(header, SlotResultHeader::Registered { .. }),
                        )
                    }
                    SlotBlock::Statement {
                        label,
                        title,
                        grade,
                        ..
                    } => (
                        ContainerKind::Statement,
                        label.as_str(),
                        box_title(title),
                        *grade,
                        false,
                        false,
                    ),
                    SlotBlock::Epist {
                        label,
                        title,
                        reference,
                        ..
                    } => (
                        ContainerKind::Epist {
                            reference: reference.clone(),
                            locator: paper_lookup
                                .and_then(|lookup| lookup.resolve(reference))
                                .filter(|row| matches!(row, ftoo_manifest::PaperResolution::Available(value) if value.key == *reference))
                                .and_then(|_| {
                                    let mints = welded.integrated().mints();
                                    #[cfg(test)]
                                    let documentary;
                                    #[cfg(test)]
                                    let mints = if observing_fixture() {
                                        documentary = super::registry::paper_mint_rows(
                                            inputs.get(super::registry::PAPER_MINTS)?,
                                        ).ok()?.into_iter().map(|(key, file)| {
                                            (key, ftoo_manifest::MintOrigin {
                                                kind: ftoo_manifest::MintKind::PaperTex,
                                                site: ftoo_manifest::LabelSite::PaperMintFile { file },
                                            })
                                        }).collect();
                                        &documentary
                                    } else {
                                        mints
                                    };
                                    super::destinations::target_from_inputs_with_slots(
                                        reference, mints, inputs, slots,
                                    ).ok()
                                })
                                .map(|target| target.locator)
                                .ok_or_else(|| super::failure(
                                    RuleId::M055, AssemblyStage::Ownership,
                                    AssemblySite::Source(site.child("ref")),
                                    AssemblyFault::UnknownToken {
                                        value: reference.clone(),
                                        expected: vec!["resolved epistemology reference".into()],
                                    },
                                ))?,
                        },
                        label.as_str(),
                        box_title(title),
                        None,
                        false,
                        false,
                    ),
                    _ => unreachable!("checked container"),
                };
                let number = result_numbers.get(slot.id());
                let fragment = if key.is_empty() {
                    Some(String::new())
                } else {
                    super::destinations::result_fragment(key)
                };
                let (Some(title), Some(number), Some(fragment)) = (title, number, fragment) else {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(site),
                        AssemblyFault::UnknownToken {
                            value: key.to_owned(),
                            expected: vec!["checked result title, number and destination".into()],
                        },
                    ));
                };
                blocks.push(Block {
                    pending_names: BTreeMap::new(),
                    displays: BTreeMap::new(),
                    unit: slot.id().into(),
                    depth: None,
                    quotation: false,
                    paragraph: false,
                    equation: false,
                    econ: None,
                    result: Some(ResultPlan {
                        kind: kind.clone(),
                        key: key.to_owned(),
                        title,
                        registered,
                        number: number.clone(),
                        grade,
                        grade_gap,
                        effects: match child {
                            SlotBlock::Result { effects, .. } => effects.clone(),
                            _ => Vec::new(),
                        },
                        grants: grants.clone(),
                        children: ordered
                            .into_iter()
                            .enumerate()
                            .map(
                                |(position_in_body, (child, address, child_site))| match child {
                                    ftoo_manifest::corpus::ResultChild::Block(inner) => {
                                        let ftoo_manifest::corpus::SlotBlock::Use { unit, .. } =
                                            inner.as_ref()
                                        else {
                                            unreachable!("admitted nested inclusion")
                                        };
                                        let (owner_index, checked) = corpus
                                            .units()
                                            .iter()
                                            .enumerate()
                                            .find(|(_, entry)| {
                                                entry.label().as_str() == unit
                                                    && entry.econ().is_none()
                                            })
                                            .ok_or_else(|| {
                                                super::failure(
                                                    RuleId::M055,
                                                    AssemblyStage::Ownership,
                                                    AssemblySite::Source(child_site.clone()),
                                                    AssemblyFault::UnknownToken {
                                                        value: unit.clone(),
                                                        expected: vec![
                                                            "checked paragraph owner".into(),
                                                        ],
                                                    },
                                                )
                                            })?;
                                        check_reader_literals(checked, language, displays, errors);
                                        check_handle_position(
                                            document,
                                            checked,
                                            language,
                                            true,
                                            paper_documents,
                                            errors,
                                        );
                                        let body = runs(
                                            owner_index,
                                            checked,
                                            language,
                                            welded,
                                            equations,
                                            bibliography,
                                            paper_lookup,
                                        )?;
                                        Ok(super::equation::ResultChildPlan::Use {
                                            unit: unit.clone(),
                                            site: child_site,
                                            runs: body,
                                        })
                                    }
                                    ftoo_manifest::corpus::ResultChild::Paragraph(runs) => {
                                        slot_inline(
                                            runs,
                                            &child_site,
                                            paper_lookup,
                                            Some(notation),
                                            SlotInlineContext::ContainerBody,
                                            owner,
                                        )
                                        .map(super::equation::ResultChildPlan::Paragraph)
                                    }
                                    ftoo_manifest::corpus::ResultChild::Equation(_) => {
                                        let checked = slot
                                            .equations()
                                            .iter()
                                            .find(|(path, _)| path == &address);
                                        let Some((_, checked)) = checked else {
                                            return Err(super::failure(
                                                RuleId::M055,
                                                AssemblyStage::Ownership,
                                                AssemblySite::Source(child_site.clone()),
                                                AssemblyFault::UnknownToken {
                                                    value: key.to_owned(),
                                                    expected: vec![
                                                        "checked nested equation".into(),
                                                    ],
                                                },
                                            ));
                                        };
                                        super::equation::plan_equation(
                                            match &kind {
                                                ContainerKind::Result(family)
                                                    if !grants.iter().any(|grant| {
                                                        grant.range.contains(&position_in_body)
                                                    }) =>
                                                {
                                                    super::equation::DisplayParent::Result(*family)
                                                }
                                                _ => super::equation::DisplayParent::Granting,
                                            },
                                            checked,
                                            notation,
                                            paper_lookup,
                                            &BTreeMap::new(),
                                            inputs,
                                            Some(equation_row_numbers),
                                            &child_site,
                                        )
                                        .map(super::equation::ResultChildPlan::Equation)
                                        .map_err(
                                            |reason| {
                                                super::failure(
                                                    RuleId::M055,
                                                    AssemblyStage::Ownership,
                                                    AssemblySite::Source(child_site.clone()),
                                                    AssemblyFault::UnknownToken {
                                                        value: reason,
                                                        expected: vec![
                                                            "planned nested equation".into(),
                                                        ],
                                                    },
                                                )
                                            },
                                        )
                                    }
                                },
                            )
                            .collect::<Result<Vec<_>, _>>()?,
                        fragment,
                    }),
                    plain: None,
                    site,
                    runs: Vec::new(),
                });
                continue;
            }
            ftoo_manifest::corpus::SlotBlock::Heading { level, title, .. } => (
                slot.id().to_owned(),
                Some(match level.as_str() {
                    "part" | "coda" => 1,
                    "section" => 2,
                    "subsection" => 3,
                    _ => unreachable!("checked corpus heading level"),
                }),
                false,
                slot_inline(
                    title,
                    &site,
                    paper_lookup,
                    Some(notation),
                    SlotInlineContext::Heading,
                    owner,
                )?,
            ),
            ftoo_manifest::corpus::SlotBlock::Paragraph { runs } => (
                format!("{}::paragraph:{child_index}", slot.id()),
                None,
                true,
                slot_paragraph_inline(
                    runs,
                    &site,
                    paper_lookup,
                    Some(notation),
                    SlotInlineContext::Paragraph,
                    owner,
                    bibliography,
                )?,
            ),
            ftoo_manifest::corpus::SlotBlock::Use { unit, role } => {
                let (index, checked) = corpus
                    .units()
                    .iter()
                    .enumerate()
                    .find(|(_, entry)| entry.label().as_str() == unit)
                    .expect("checked skeleton child use");
                if role == "paragraph" && checked.econ().is_some() {
                    return Err(super::failure(
                        RuleId::M055,
                        AssemblyStage::Ownership,
                        AssemblySite::Source(site),
                        AssemblyFault::UnknownToken {
                            value: unit.clone(),
                            expected: vec!["paragraph owner without economics metadata".into()],
                        },
                    ));
                }
                check_reader_literals(checked, language, displays, errors);
                check_handle_position(
                    document,
                    checked,
                    language,
                    role == "paragraph",
                    paper_documents,
                    errors,
                );
                let child_runs = runs(
                    index,
                    checked,
                    language,
                    welded,
                    equations,
                    bibliography,
                    paper_lookup,
                )?;
                if role == "econ" {
                    if checked.econ().is_none() {
                        return Err(super::failure(
                            RuleId::M055,
                            AssemblyStage::Ownership,
                            AssemblySite::Source(site),
                            AssemblyFault::UnknownToken {
                                value: unit.clone(),
                                expected: vec!["checked economics owner".into()],
                            },
                        ));
                    }
                    let econ = econ_plan_with_slots(
                        checked,
                        language,
                        &child_runs,
                        book,
                        paper_lookup,
                        inputs,
                        slots,
                        true,
                    )?;
                    let mut block = Block {
                        pending_names: BTreeMap::new(),
                        displays: BTreeMap::new(),
                        unit: unit.clone(),
                        depth: None,
                        quotation: false,
                        paragraph: true,
                        equation: false,
                        econ: Some(econ),
                        result: None,
                        plain: None,
                        site,
                        runs: child_runs,
                    };
                    if let Err(error) = block.map_citations(book, document, language) {
                        collect_reader_error(errors, error);
                    }
                    blocks.push(block);
                    continue;
                }
                (unit.clone(), None, true, child_runs)
            }
        };
        let mut block = Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit,
            depth,
            quotation: false,
            paragraph,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site,
            runs,
        };
        if let Err(error) = block.map_citations(book, document, language) {
            collect_reader_error(errors, error);
        }
        blocks.push(block);
    }
    Ok(blocks)
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)] // Existing fixtures exercise the ordinary document route.
pub(super) fn build(
    skeletons: &CheckedSkeletons<'_>,
    welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>,
    notation: &RenderableNotation<'_, '_, '_>,
    metadata: &BTreeMap<String, UnitSite>,
    displays: &ftoo_manifest::CheckedDisplays<'_>,
    bibliography: &str,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    inputs: &BTreeMap<String, Vec<u8>>,
    paper_documents: &BTreeSet<String>,
) -> Result<Vec<DocumentPlan>, DocumentError> {
    build_with_slots(
        skeletons,
        &BTreeMap::new(),
        welded,
        notation,
        metadata,
        displays,
        bibliography,
        paper_lookup,
        inputs,
        paper_documents,
    )
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // One traversal binds the checked positions to ordinary and coarse children.
pub(super) fn build_with_slots(
    skeletons: &CheckedSkeletons<'_>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
    welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>,
    notation: &RenderableNotation<'_, '_, '_>,
    metadata: &BTreeMap<String, UnitSite>,
    displays: &ftoo_manifest::CheckedDisplays<'_>,
    bibliography: &str,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    inputs: &BTreeMap<String, Vec<u8>>,
    paper_documents: &BTreeSet<String>,
) -> Result<Vec<DocumentPlan>, DocumentError> {
    let result_numbers = super::destinations::result_numbers(inputs, slots).map_err(|error| {
        super::failure(
            RuleId::M055,
            AssemblyStage::Ownership,
            AssemblySite::Source(super::input::site("documents/paper/main.tex")),
            AssemblyFault::UnknownToken {
                value: format!("{error:?}"),
                expected: vec!["checked result counter order".into()],
            },
        )
    })?;
    let equation_row_numbers = if slots.values().any(|slot| !slot.equations().is_empty()) {
        super::destinations::equation_row_numbers(inputs, slots).map_err(|error| {
            super::failure(
                RuleId::M055,
                AssemblyStage::Ownership,
                AssemblySite::Source(super::input::site("documents/paper/main.tex")),
                AssemblyFault::UnknownToken {
                    value: format!("{error:?}"),
                    expected: vec!["checked equation counter order".into()],
                },
            )
        })?
    } else {
        BTreeMap::new()
    };
    let corpus = skeletons.corpus();
    let book = welded.integrated().resolved().book();
    let equation_units: BTreeSet<_> = skeletons
        .documents()
        .values()
        .flatten()
        .filter(|position| position.equation())
        .map(|position| position.unit().to_owned())
        .collect();
    let equations = equations(corpus, notation, displays, &equation_units)?;
    let coverage = book.graph().coverage();
    let gate = match coverage.release_gate {
        ftoo_manifest::ReleaseGate::ExplicitPartial => "explicit-partial",
        ftoo_manifest::ReleaseGate::Complete => "complete",
    };
    let closed = coverage.closed_world;
    let first = format!(
        "Coverage declaration: {gate}. Closed world: referents={}; relations={}; audit={}. Evidence context: {}.",
        closed.referents,
        closed.relations,
        closed.audit,
        if notation.retained().is_some() {
            "retained audit accepted"
        } else {
            "unaudited base graph"
        }
    );
    let mut plans = Vec::new();
    let mut errors = vec![];
    for (document, positions) in skeletons.documents() {
        for language in &corpus.documents()[document] {
            let coverage = match Coverage::build(book, &first, document, language) {
                Ok(coverage) => Some(coverage),
                Err(error) => {
                    collect_reader_error(&mut errors, error);
                    None
                }
            };
            let mut blocks = Vec::new();
            for position in positions {
                if position.corpus_slot() {
                    let slot = &slots[position.unit()];
                    let children = slot_blocks(
                        slot,
                        notation,
                        &result_numbers,
                        &equation_row_numbers,
                        slots,
                        corpus,
                        welded,
                        &equations,
                        displays,
                        bibliography,
                        paper_lookup,
                        book,
                        inputs,
                        document,
                        language,
                        paper_documents,
                        &mut errors,
                    )?;
                    blocks.extend(children);
                    continue;
                }
                let (index, unit) = corpus
                    .units()
                    .iter()
                    .enumerate()
                    .find(|(_, u)| u.label().as_str() == position.unit())
                    .expect("checked skeleton unit");
                check_reader_literals(unit, language, displays, &mut errors);
                check_handle_position(
                    document,
                    unit,
                    language,
                    position.paragraph(),
                    paper_documents,
                    &mut errors,
                );
                let runs = runs(
                    index,
                    unit,
                    language,
                    welded,
                    &equations,
                    bibliography,
                    paper_lookup,
                )?;
                let econ = if position.econ() {
                    Some(econ_plan_with_slots(
                        unit,
                        language,
                        &runs,
                        book,
                        paper_lookup,
                        inputs,
                        slots,
                        false,
                    )?)
                } else {
                    None
                };
                let bodies = display_plans(index, unit, language, welded, &equations, displays);
                let mut block = Block {
                    pending_names: BTreeMap::new(),
                    displays: bodies,
                    unit: position.unit().into(),
                    depth: position.depth(),
                    quotation: position.quotation(),
                    paragraph: position.paragraph(),
                    equation: position.equation(),
                    econ,
                    result: None,
                    plain: None,
                    site: if position.paragraph() || position.equation() {
                        unit.texts()[language].site().clone()
                    } else {
                        metadata[position.unit()].clone()
                    },
                    runs,
                };
                check_equation_shape(&block)?;
                if let Err(error) = block.map_citations(book, document, language) {
                    collect_reader_error(&mut errors, error);
                }
                if let Err(error) = block.map_pending(book, index, document, language) {
                    collect_reader_error(&mut errors, error);
                }
                blocks.push(block);
            }
            if let Some(mut coverage) = coverage {
                if let Some(view) = notation.retained() {
                    coverage.audit =
                        super::retained::coverage(book, view, &blocks, document, language)?;
                }
                plans.push(DocumentPlan {
                    document: document.clone(),
                    language: language.clone(),
                    coverage,
                    blocks,
                    screen: None,
                });
            }
        }
    }
    if let Some(errors) = AssemblyErrors::from_diagnostics(errors) {
        return Err(DocumentError::Assembly(errors));
    }
    Ok(plans)
}

#[cfg(test)]
fn econ_plan(
    unit: &ftoo_manifest::CheckedUnit,
    language: &str,
    runs: &[Inline],
    book: &ftoo_manifest::AddressBook<'_>,
    lookup: Option<&super::registry::CheckedPaperLookup>,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> Result<EconPlan, DocumentError> {
    econ_plan_with_slots(
        unit,
        language,
        runs,
        book,
        lookup,
        inputs,
        &BTreeMap::new(),
        false,
    )
}

#[allow(clippy::too_many_lines)] // Bind each econ field and refusal to its source site in one plan boundary.
#[allow(clippy::too_many_arguments)] // Keep source evidence explicit at the economics boundary.
fn econ_plan_with_slots(
    unit: &ftoo_manifest::CheckedUnit,
    language: &str,
    runs: &[Inline],
    book: &ftoo_manifest::AddressBook<'_>,
    lookup: Option<&super::registry::CheckedPaperLookup>,
    inputs: &BTreeMap<String, Vec<u8>>,
    slots: &BTreeMap<String, ftoo_manifest::corpus::CheckedSlot>,
    corpus_econ: bool,
) -> Result<EconPlan, DocumentError> {
    let metadata = unit.econ().expect("econ role requires metadata");
    let site = &metadata.target.site;
    let refuse = |site: &UnitSite, reason: EconReason| {
        super::failure(
            RuleId::M055,
            AssemblyStage::Ownership,
            AssemblySite::Source(site.clone()),
            AssemblyFault::Econ { reason },
        )
    };
    let lookup = lookup.ok_or_else(|| refuse(site, EconReason::MissingPaperEvidence))?;
    let value = |key: &str, field_site: &UnitSite| {
        match book.resolve(key) {
            Err(ftoo_manifest::TagResolutionFault::UnknownTag { .. }) => {}
            _ => {
                return Err(refuse(
                    field_site,
                    EconReason::HandleOutsidePaper { key: key.into() },
                ));
            }
        }
        match lookup.resolve(key) {
            Some(ftoo_manifest::PaperResolution::Available(value)) => Ok(value.target),
            _ => Err(refuse(
                field_site,
                EconReason::MissingBinding { key: key.into() },
            )),
        }
    };
    let target_identity = value(&metadata.target.value, &metadata.target.site)?;
    let reference_identity = value(&metadata.reference.value, &metadata.reference.site)?;
    let departure_handle = format!("d:{}", metadata.departure.value);
    let checked_departure = value(&departure_handle, &metadata.departure.site)?;
    let departure_identity = lookup
        .departure(&metadata.departure.value)
        .ok_or_else(|| refuse(&metadata.departure.site, EconReason::MissingDeparture))?
        .to_owned();
    if departure_identity != checked_departure {
        return Err(refuse(
            &metadata.departure.site,
            EconReason::DepartureMismatch,
        ));
    }
    let (owner, origin) = lookup
        .native_target(&metadata.target.value)
        .ok_or_else(|| refuse(site, EconReason::MissingTarget))?;
    if owner != unit.label().as_str() || origin.file != metadata.target.site.file {
        return Err(refuse(site, EconReason::TargetOwnerMismatch));
    }
    let title = metadata.title[language].value.value.clone();
    let inherited_title =
        super::destinations::economics_title(&target_identity, inputs).map_err(|error| {
            refuse(
                &metadata.title[language].value.site,
                EconReason::PaperTitle {
                    detail: format!("{error:?}"),
                },
            )
        })?;
    if title != inherited_title {
        return Err(refuse(
            &metadata.title[language].value.site,
            EconReason::TitleMismatch,
        ));
    }
    let number =
        super::destinations::economics_number_with_slots(unit.label().as_str(), inputs, slots)
            .map_err(|error| {
                refuse(
                    site,
                    EconReason::CounterContext {
                        detail: format!("{error:?}"),
                    },
                )
            })?;
    let mut citations = Vec::new();
    let mut citation_sites = Vec::new();
    for run in runs {
        match run {
            Inline::Text(_) => {}
            Inline::PaperTag {
                mint: None,
                star: false,
                ..
            } if corpus_econ => {}
            Inline::Styled { kind, children, .. }
                if corpus_econ && economics_style(*kind, children) => {}
            Inline::Math { latex, site, .. } if corpus_econ && economics_math(site, latex) => {}
            Inline::See {
                source_command: Some(command),
                ..
            } if corpus_econ && matches!(command.as_str(), "\\see" | "\\zcref") => {}
            Inline::BibliographyCitation {
                kind,
                entries,
                site: citation_site,
                ..
            } if corpus_econ || *kind == ftoo_manifest::BibliographyCitationKind::Parenthetical => {
                citations.push(
                    entries
                        .iter()
                        .map(|entry| entry.key.clone())
                        .collect::<Vec<_>>(),
                );
                citation_sites.push(citation_site);
            }
            _ => {
                let source = match run {
                    Inline::Tag { site, .. }
                    | Inline::PaperTag { site, .. }
                    | Inline::DocumentaryPaperTag { site, .. }
                    | Inline::See { site, .. }
                    | Inline::Math { site, .. }
                    | Inline::Citation { site, .. }
                    | Inline::Virtue { site, .. }
                    | Inline::BibliographyCitation { site, .. }
                    | Inline::Mention { site, .. }
                    | Inline::Styled { site, .. } => site,
                    Inline::Text(_) => unreachable!("admitted econ text"),
                };
                return Err(refuse(source, EconReason::UnsupportedInline));
            }
        }
    }
    let option_citations = metadata
        .citations
        .iter()
        .map(|entry| entry.value.clone())
        .collect::<Vec<_>>();
    if !corpus_econ && citation_sites.len() > 1 {
        return Err(refuse(citation_sites[1], EconReason::CitationMismatch));
    }
    if option_citations.is_empty()
        || (corpus_econ && {
            let mut body = citations.iter().flatten();
            option_citations
                .iter()
                .any(|key| !body.any(|candidate| candidate == key))
        })
        || (!corpus_econ && (citations.len() != 1 || citations[0] != option_citations))
    {
        return Err(refuse(
            metadata.citations.first().map_or(site, |entry| &entry.site),
            EconReason::CitationMismatch,
        ));
    }
    let fragment = super::destinations::econ_fragment(&title).ok_or_else(|| {
        refuse(
            &metadata.title[language].value.site,
            EconReason::InvalidPublicFragment,
        )
    })?;
    Ok(EconPlan {
        target: metadata.target.value.clone(),
        target_identity,
        title,
        number,
        reference: metadata.reference.value.clone(),
        reference_identity,
        departure: metadata.departure.value.clone(),
        departure_identity,
        stops_at: metadata.stops_at[language].value.value.clone(),
        citations: option_citations,
        fragment,
    })
}
type Equations = BTreeMap<(String, String), (String, String, Vec<crate::PendingEntry>)>;
pub(super) fn check_equation_mode(
    key: &str,
    source_len: usize,
    requested: bool,
    unicode_returned: bool,
    macro_returned: bool,
) -> Result<(), (std::ops::Range<usize>, AssemblyFault)> {
    if unicode_returned == requested && macro_returned == requested {
        Ok(())
    } else {
        Err((
            0..source_len,
            AssemblyFault::UnknownToken {
                value: key.into(),
                expected: vec!["matching rendered display mode".into()],
            },
        ))
    }
}

#[allow(clippy::too_many_arguments)] // One diagnostic retains its document, unit, source and mathematical use sites.
pub(super) fn equation_diagnostic(
    document: &str,
    unit: &str,
    site: &UnitSite,
    key: &str,
    uses: Vec<MathUseSite>,
    bytes: std::ops::Range<usize>,
    fault: AssemblyFault,
) -> AssemblyDiagnostic {
    AssemblyDiagnostic {
        rule: RuleId::M053,
        stage: AssemblyStage::Math,
        document: Some(document.into()),
        unit: Some(unit.into()),
        language: None,
        target: None,
        site: AssemblySite::Math {
            definition: site.clone(),
            key: key.into(),
            bytes,
            uses,
        },
        fault,
    }
}
#[allow(clippy::too_many_lines)] // Each source is checked for either inline or display mode at the same use sites.
fn equations(
    corpus: &ftoo_manifest::LanguageCheckedUnits,
    notation: &RenderableNotation<'_, '_, '_>,
    displays: &ftoo_manifest::CheckedDisplays<'_>,
    equation_units: &BTreeSet<String>,
) -> Result<Equations, DocumentError> {
    let mut equations = BTreeMap::new();
    let mut errors = Vec::new();
    for unit in corpus.units() {
        for (key, source) in unit.math() {
            let mut uses: Vec<_> = unit
                .texts()
                .iter()
                .flat_map(|(language, text)| {
                    text.occurrences()
                        .iter()
                        .filter(|o| o.name() == key)
                        .map(|o| MathUseSite {
                            language: language.clone(),
                            target: None,
                            site: o.site().clone(),
                        })
                })
                .collect();
            if let Some(bodies) = displays.bodies().get(unit.label().as_str()) {
                for ((target, language), body) in bodies {
                    for region in body.regions() {
                        uses.extend(region.math().iter().filter(|o| o.name() == key).map(|o| {
                            MathUseSite {
                                language: language.clone(),
                                target: Some(*target),
                                site: region.site(o.site()),
                            }
                        }));
                    }
                }
            }
            let is_display = equation_units.contains(unit.label().as_str());
            let parsed = if is_display {
                ftoo_manifest::parse_assembly_display_math(notation.catalogue(), &source.value)
            } else {
                ftoo_manifest::parse_assembly_math(notation.catalogue(), &source.value)
            };
            let outcome = match parsed {
                Ok(parsed) => {
                    let ranges = parsed.ranges().to_vec();
                    (if is_display {
                        notation.check_document_expression(parsed.into_draft())
                    } else {
                        notation.check_expression(parsed.into_draft())
                    })
                    .and_then(|expr| {
                        let unicode = if is_display {
                            expr.render_display(RenderTarget::Unicode)?
                        } else {
                            expr.render(RenderTarget::Unicode)?
                        };
                        let macro_form = if is_display {
                            expr.render_display(RenderTarget::Macro)?
                        } else {
                            expr.render(RenderTarget::Macro)?
                        };
                        let markdown_returned = if is_display {
                            Some(notation.check_markdown_display_source(&format!(
                                "{}.",
                                markdown_display_spelling(unicode.source())
                            ))?)
                        } else {
                            None
                        };
                        Ok((
                            unicode.source().to_owned(),
                            macro_form.source().to_owned(),
                            unicode.pending_entries().to_vec(),
                            unicode.is_display(),
                            macro_form.is_display(),
                            markdown_returned,
                        ))
                    })
                    .map_err(|cause| {
                        (
                            notation_bytes(&cause, &ranges, source.value.len()),
                            AssemblyFault::MathNotation { cause },
                        )
                    })
                    .and_then(
                        |(
                            unicode,
                            macro_form,
                            pending,
                            unicode_returned,
                            macro_returned,
                            markdown_returned,
                        )| {
                            check_equation_mode(
                                key,
                                source.value.len(),
                                is_display,
                                unicode_returned,
                                macro_returned,
                            )?;
                            if let Some(markdown_returned) = markdown_returned {
                                check_equation_mode(
                                    key,
                                    source.value.len(),
                                    is_display,
                                    markdown_returned,
                                    markdown_returned,
                                )?;
                            }
                            Ok((unicode, macro_form, pending))
                        },
                    )
                }
                Err((bytes, fault)) => Err((bytes, fault.into())),
            };
            match outcome {
                Ok(pair) => {
                    equations.insert((unit.label().as_str().to_owned(), key.clone()), pair);
                }
                Err((bytes, fault)) => errors.push(equation_diagnostic(
                    unit.document(),
                    unit.label().as_str(),
                    &source.site,
                    key,
                    uses,
                    bytes,
                    fault,
                )),
            }
        }
    }
    if let Some(errors) = AssemblyErrors::from_diagnostics(errors) {
        return Err(DocumentError::Assembly(errors));
    }
    Ok(equations)
}
pub(super) fn notation_bytes(
    cause: &crate::NotationRenderError,
    ranges: &[ftoo_manifest::MathSourceRange],
    source_length: usize,
) -> std::ops::Range<usize> {
    use ftoo_manifest::{NotationPathPart, NotationSite};
    let crate::NotationRenderError::Admission(errors) = cause else {
        return 0..source_length;
    };
    let path = errors
        .diagnostics()
        .iter()
        .find_map(|diagnostic| match &diagnostic.site {
            NotationSite::Expression { path } => Some(path),
            NotationSite::Rendered { origins, .. } => origins
                .iter()
                .find(|origin| origin.definition.is_none())
                .map(|origin| &origin.path),
            NotationSite::Catalogue { .. } | NotationSite::Registry { .. } => None,
        });
    let Some(path) = path else {
        return 0..source_length;
    };
    let arguments: Vec<_> = path
        .iter()
        .filter_map(|part| match part {
            NotationPathPart::Argument(index) => Some(*index),
            NotationPathPart::Field(_) => None,
        })
        .collect();
    ranges
        .iter()
        .find(|range| range.path == arguments)
        .map_or(0..source_length, |range| range.bytes.clone())
}
pub(super) fn checked_handle_binding(
    key: &str,
    site: &UnitSite,
    resolve: impl Fn(&str) -> Option<ftoo_manifest::PaperResolution>,
) -> Result<ftoo_manifest::PaperTagValue, DocumentError> {
    let value = resolve(key)
        .and_then(|resolution| match resolution {
            ftoo_manifest::PaperResolution::Available(value) => Some(value),
            ftoo_manifest::PaperResolution::Documentary(_)
            | ftoo_manifest::PaperResolution::Unavailable { .. } => None,
        })
        .ok_or_else(|| {
            DocumentError::PaperLookup(super::registry::PaperLookupError {
                rule: ftoo_manifest::RuleId::M039,
                site: site.to_string(),
                fault: super::registry::PaperLookupFault::ProtocolInvalid {
                    reason: format!(
                        "auxiliary paper target {key:?} has no available checked binding"
                    ),
                },
            })
        })?;
    if value.key != key || value.spelling != key || value.alias_site.is_some() {
        return Err(DocumentError::PaperLookup(
            super::registry::PaperLookupError {
                rule: ftoo_manifest::RuleId::M039,
                site: site.to_string(),
                fault: super::registry::PaperLookupFault::ProtocolInvalid {
                    reason: format!(
                        "auxiliary paper target {key:?} is not a canonical printed key"
                    ),
                },
            },
        ));
    }
    Ok(value)
}

#[allow(clippy::too_many_lines)] // One replacement inventory retains source order across inline kinds.
fn runs(
    index: usize,
    unit: &ftoo_manifest::CheckedUnit,
    language: &str,
    welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>,
    equations: &Equations,
    bibliography: &str,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
) -> Result<Vec<Inline>, DocumentError> {
    let text = &unit.texts()[language];
    let mut replacements = Vec::new();
    for occurrence in text.tag_occurrences() {
        let range = occurrence
            .site()
            .decoded
            .clone()
            .expect("admitted occurrence");
        let target = welded
            .integrated()
            .resolved()
            .tags()
            .iter()
            .find(|tag| {
                tag.unit() == unit.label()
                    && tag.language() == language
                    && tag.occurrence().site() == occurrence.site()
            })
            .expect("resolved occurrence from checked corpus");
        replacements.push((
            range,
            match target.resolved_target() {
                ftoo_manifest::ResolvedTagTarget::Theory(node) => Inline::Tag {
                    handle: occurrence.input().into(),
                    label: node.semantic_name().into(),
                    token: format!(
                        "u{index}-t{}",
                        occurrence.site().occurrence.expect("insertion index")
                    ),
                    site: occurrence.site().clone(),
                },
                ftoo_manifest::ResolvedTagTarget::Paper(value) => Inline::PaperTag {
                    value: value.clone(),
                    mint: None,
                    source_command: None,
                    star: false,
                    site: occurrence.site().clone(),
                },
            },
        ));
    }
    for placement in text.handle_occurrences() {
        let declaration = &unit.documentary_targets()[placement.selector()];
        let key = &declaration.value;
        let mut value = checked_handle_binding(key, placement.site(), |key| {
            paper_lookup.and_then(|lookup| lookup.resolve(key))
        })?;
        value.target.clone_from(key);
        replacements.push((
            placement
                .site()
                .decoded
                .clone()
                .expect("admitted placement"),
            Inline::PaperTag {
                value,
                mint: Some(placement.selector().to_owned()),
                source_command: None,
                star: false,
                site: placement.site().clone(),
            },
        ));
    }
    for occurrence in text.occurrences() {
        let (markdown, latex, pending) =
            &equations[&(unit.label().as_str().into(), occurrence.name().into())];
        replacements.push((
            occurrence
                .site()
                .decoded
                .clone()
                .expect("admitted occurrence"),
            Inline::Math {
                definition_site: unit.math()[occurrence.name()].site.clone(),
                key: occurrence.name().into(),
                markdown: markdown.clone(),
                latex: latex.clone(),
                pending: pending.clone(),
                site: occurrence.site().clone(),
            },
        ));
    }
    for occurrence in text.reference_occurrences() {
        replacements.push((
            occurrence
                .site()
                .decoded
                .clone()
                .expect("admitted occurrence"),
            Inline::See {
                label: occurrence.label().into(),
                source_command: unit.econ().map(|_| occurrence.source_command().into()),
                locator: String::new(),
                owner: String::new(),
                language: String::new(),
                fragment: String::new(),
                site: occurrence.site().clone(),
            },
        ));
    }
    for occurrence in text.virtue_occurrences() {
        replacements.push((
            occurrence
                .site()
                .decoded
                .clone()
                .expect("admitted occurrence"),
            Inline::Virtue {
                word: occurrence.word().into(),
                companion: unit.document() == "explainer-pilot",
                first_use: false,
                key: String::new(),
                semantic: String::new(),
                owner: String::new(),
                language: String::new(),
                fragment: String::new(),
                site: occurrence.site().clone(),
            },
        ));
    }
    for occurrence in text.bibliography_citations() {
        let derived_bibliography = paper_lookup.map_or(
            "",
            super::registry::CheckedPaperLookup::derived_bibliography,
        );
        let entries = occurrence
            .keys()
            .iter()
            .map(|key| {
                super::bibliography::resolve_with_lookup(
                    bibliography,
                    derived_bibliography,
                    key,
                    occurrence.site(),
                    occurrence.kind(),
                    paper_lookup,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let label = super::bibliography::citation_label(occurrence.kind(), &entries);
        replacements.push((
            occurrence
                .site()
                .decoded
                .clone()
                .expect("admitted occurrence"),
            Inline::BibliographyCitation {
                kind: occurrence.kind(),
                entries,
                label,
                site: occurrence.site().clone(),
            },
        ));
    }
    spans(
        index,
        unit.label().as_str(),
        language,
        text,
        welded,
        &mut replacements,
    );
    replacements.sort_by_key(|(r, _)| r.start);
    let styles: Vec<_> = text
        .style_occurrences()
        .map(|(kind, body, site)| (StyleKind::from_checked(kind), body, site.clone()))
        .collect();
    let mut runs = scoped_runs(text.text(), 0..text.text().len(), &replacements, &styles);
    normalize(&mut runs);
    Ok(runs)
}
fn scoped_runs(
    source: &str,
    scope: std::ops::Range<usize>,
    replacements: &[(std::ops::Range<usize>, Inline)],
    styles: &[(StyleKind, std::ops::Range<usize>, UnitSite)],
) -> Vec<Inline> {
    scoped_runs_with_sites(source, scope, replacements, styles, None).0
}
fn scoped_runs_with_sites(
    source: &str,
    scope: std::ops::Range<usize>,
    replacements: &[(std::ops::Range<usize>, Inline)],
    styles: &[(StyleKind, std::ops::Range<usize>, UnitSite)],
    parent: Option<&UnitSite>,
) -> (Vec<Inline>, Vec<UnitSite>) {
    let mut runs = Vec::new();
    let mut sites = Vec::new();
    let mut at = scope.start;
    while at < scope.end {
        if let Some((kind, body, site)) = styles
            .iter()
            .find(|(_, _, site)| site.decoded.as_ref().is_some_and(|range| range.start == at))
        {
            let (children, child_sites) =
                scoped_runs_with_sites(source, body.clone(), replacements, &[], Some(site));
            runs.push(Inline::Styled {
                kind: *kind,
                children,
                child_sites,
                site: site.clone(),
            });
            sites.push(site.clone());
            at = site.decoded.as_ref().expect("checked style span").end;
            continue;
        }
        if let Some((range, run)) = replacements.iter().find(|(range, _)| range.start == at) {
            runs.push(run.clone());
            let mut site = match run {
                Inline::Tag { site, .. }
                | Inline::PaperTag { site, .. }
                | Inline::DocumentaryPaperTag { site, .. }
                | Inline::See { site, .. }
                | Inline::Virtue { site, .. }
                | Inline::Math { site, .. }
                | Inline::Citation { site, .. }
                | Inline::BibliographyCitation { site, .. }
                | Inline::Mention { site, .. }
                | Inline::Styled { site, .. } => site.clone(),
                Inline::Text(_) => unreachable!("replacement is not text"),
            };
            site.decoded = Some(range.clone());
            sites.push(site);
            at = range.end;
            continue;
        }
        let next = replacements
            .iter()
            .filter(|(range, _)| range.start > at)
            .map(|(range, _)| range.start)
            .chain(
                styles
                    .iter()
                    .filter_map(|(_, _, site)| site.decoded.as_ref().map(|range| range.start))
                    .filter(|start| *start > at),
            )
            .min()
            .unwrap_or(scope.end)
            .min(scope.end);
        runs.push(Inline::Text(source[at..next].replace("@@", "@")));
        let mut site = parent.cloned().unwrap_or_else(|| {
            let mut site = super::input::site("generated/manifest.json");
            site.decoded = Some(at..next);
            site
        });
        site.decoded = Some(at..next);
        site.occurrence = None;
        sites.push(site);
        at = next;
    }
    (runs, sites)
}
fn spans(
    index: usize,
    unit: &str,
    language: &str,
    text: &ftoo_manifest::CheckedText,
    welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>,
    replacements: &mut Vec<(std::ops::Range<usize>, Inline)>,
) {
    let welded_language = welded
        .units()
        .iter()
        .find(|u| u.unit() == unit)
        .expect("same weld")
        .languages()
        .iter()
        .find(|l| l.language() == language)
        .expect("same language");
    for (span, (value, site, citation)) in ftoo_manifest::assembly_text_spans(text)
        .into_iter()
        .enumerate()
    {
        assert!(if citation {
            welded_language
                .citations()
                .iter()
                .any(|c| c.label() == value && c.site().site == site)
        } else {
            welded_language.mentions().iter().any(|m| m.site == site)
        });
        replacements.push((
            site.decoded.clone().expect("span range"),
            if citation {
                citation_run(
                    value,
                    site,
                    format!("u{index}-c{span}"),
                    unit,
                    span,
                    None,
                    welded,
                )
            } else {
                Inline::Mention { text: value, site }
            },
        ));
    }
}
fn normalize(runs: &mut [Inline]) {
    let mut whitespace = false;
    for run in runs.iter_mut() {
        if let Inline::Styled { children, .. } = run {
            normalize(children);
            whitespace = false;
        } else if let Inline::Text(text) = run {
            let mut output = String::new();
            for c in text.chars() {
                if c.is_whitespace() {
                    if !whitespace {
                        output.push(' ');
                    }
                    whitespace = true;
                } else {
                    output.push(c);
                    whitespace = false;
                }
            }
            *text = output;
        } else {
            whitespace = false;
        }
    }
    if let Some(Inline::Text(text)) = runs.first_mut() {
        *text = text.trim_start_matches(' ').into();
    }
    if let Some(Inline::Text(text)) = runs.last_mut() {
        text.truncate(text.trim_end_matches(' ').len());
    }
}

pub(super) fn recover_plain_latex(body: &str, block: &Block) -> Option<String> {
    match block.plain.as_ref()? {
        PlainBlock::Table(grid) => super::latex::recover_grid(grid, body),
        PlainBlock::Equation(eq) => super::equation::recover_latex(body, eq),
        PlainBlock::FormalNote { layout, .. } => {
            let source = body
                .strip_prefix(&formal_opening(layout))?
                .strip_suffix('}')?;
            let actual = recover_prose_latex(source)?;
            if actual != expected_runs(block, DocumentTarget::Latex) {
                return None;
            }
            Some(block.runs.iter().map(canonical_run).collect())
        }
        PlainBlock::RefrainBody { companion: quoted } | PlainBlock::Refrain { quoted } => {
            let prefix = if *quoted {
                "\\paperrefrain{}{"
            } else {
                "\\refrain{}{"
            };
            let actual = recover_prose_latex(body.strip_prefix(prefix)?.strip_suffix('}')?)?;
            (actual == expected_runs(block, DocumentTarget::Latex))
                .then(|| slot_recovered_text(&actual))
                .flatten()
        }
        PlainBlock::SeriesList { items } => {
            recover_series(body, items, DocumentTarget::Latex, &block.unit)
        }
        PlainBlock::Itemize { items } => {
            let body = body
                .strip_prefix("\\begin{itemize}[leftmargin=*]\n")?
                .strip_suffix("\n\\end{itemize}")?;
            let lines: Vec<_> = body.strip_prefix("\\item ")?.split("\n\\item ").collect();
            if lines.len() != items.len() {
                return None;
            }
            let mut parts = Vec::new();
            for (body, item) in lines.into_iter().zip(items) {
                let mut paragraphs = body.split("\n\n");
                for runs in item {
                    let line = paragraphs.next()?;
                    let actual = recover_prose_latex(line)?;
                    let expected: Vec<_> = runs
                        .iter()
                        .filter_map(|run| expected_run(run, DocumentTarget::Latex, false))
                        .collect();
                    if actual != expected {
                        return None;
                    }
                    parts.push(slot_recovered_text(&actual)?);
                }
                if paragraphs.next().is_some() {
                    return None;
                }
            }
            Some(parts.join(" "))
        }
    }
}

fn recover_block(body: &str, block: &Block, target: DocumentTarget) -> Option<Vec<Recovered>> {
    if block.equation {
        let (markdown, latex) = block.equation_pair()?;
        let expected = if target == DocumentTarget::Markdown {
            format!("$$\n{}.\n$$", markdown_display_spelling(markdown))
        } else {
            format!("\\[\n{latex}.\n\\]")
        };
        return (body == expected).then(|| {
            vec![
                Recovered::Math(
                    if target == DocumentTarget::Markdown {
                        markdown
                    } else {
                        latex
                    }
                    .into(),
                ),
                Recovered::Text(".".into()),
            ]
        });
    }
    if target == DocumentTarget::Markdown {
        let heading = block
            .depth
            .map_or_else(String::new, |d| format!("{} ", "#".repeat(d)));
        body.strip_prefix(&heading)
            .and_then(|body| recover_markdown(body, block.runs.iter().flat_map(inline_handles)))
    } else {
        let framed = if let Some(depth) = block.depth {
            let prefix = match depth {
                1 => r"\section*{",
                2 => r"\subsection*{",
                3 => r"\subsubsection*{",
                4 => r"\paragraph*{",
                5 => r"\subparagraph*{",
                _ => r"{\noindent\textbf{",
            };
            body.strip_prefix(prefix)
                .and_then(|b| b.strip_suffix(if depth == 6 { r"}\par}" } else { "}" }))
        } else {
            Some(body)
        };
        framed.and_then(recover_prose_latex).map(|mut recovered| {
            for actual in &mut recovered {
                if let Recovered::Tag { handle, label, .. } = actual
                    && let Some(value) = block.runs.iter().find_map(|planned| match planned {
                        Inline::PaperTag { value, .. } if value.spelling == *handle => Some(value),
                        _ => None,
                    })
                {
                    label.clone_from(&value.target);
                }
            }
            recovered
        })
    }
}

pub(super) fn canonical_run(run: &Inline) -> String {
    match run {
        Inline::Text(text) => text.clone(),
        Inline::Tag { handle, .. } => format!("@tag{{{handle}}}"),
        Inline::PaperTag {
            value, mint, star, ..
        } => mint.as_ref().map_or_else(
            || format!("@tag{{{}}}", value.key),
            |selector| format!("@handle{}{{{selector}}}", if *star { "*" } else { "" }),
        ),
        Inline::DocumentaryPaperTag { value, .. } => format!("@tag{{{}}}", value.key),
        Inline::See {
            label,
            source_command,
            ..
        } => format!(
            "@{}{{{label}}}",
            source_command
                .as_deref()
                .unwrap_or("\\see")
                .trim_start_matches('\\')
        ),
        Inline::Virtue { word, .. } => format!("@virtue{{{word}}}"),
        Inline::Math { key, .. } => format!("@math{{{key}}}"),
        Inline::Citation { text, .. } => format!("`{text}`"),
        Inline::BibliographyCitation { kind, entries, .. } => {
            let form = match kind {
                ftoo_manifest::BibliographyCitationKind::Parenthetical => "parencite",
                ftoo_manifest::BibliographyCitationKind::Textual => "textcite",
            };
            format!(
                "@{form}{{{}}}",
                entries
                    .iter()
                    .map(|entry| entry.key.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
        Inline::Mention { text, .. } => format!("``{text}``"),
        Inline::Styled { kind, children, .. } => format!(
            "@{kind}{{{}}}",
            children.iter().map(canonical_run).collect::<String>()
        ),
    }
}
fn recovered_tag_site(
    block: &Block,
    run: &Recovered,
    records: &[EmissionRecord],
) -> Option<UnitSite> {
    let mut flattened = Vec::new();
    flatten_runs(&block.runs, &mut flattened);
    let tag_sites: Vec<_> = if let Recovered::Tag { handle, .. } = run {
        flattened
            .into_iter()
            .filter_map(|run| match run {
                Inline::Tag {
                    handle: expected,
                    site,
                    ..
                } if expected == handle => Some(site),
                Inline::PaperTag {
                    value,
                    mint: Some(_),
                    site,
                    ..
                } if value.spelling == *handle => Some(site),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };
    let used_tag_sites = records
        .iter()
        .filter(|record| tag_sites.contains(&&record.site))
        .count();
    tag_sites
        .get(used_tag_sites)
        .or_else(|| tag_sites.last())
        .copied()
        .cloned()
}
fn recovered_citation_site(
    block: &Block,
    run: &Recovered,
    records: &[EmissionRecord],
) -> Option<UnitSite> {
    if matches!(run, Recovered::Citation { .. }) {
        let mut flattened = Vec::new();
        flatten_runs(&block.runs, &mut flattened);
        let sites = flattened
            .into_iter()
            .filter_map(|run| {
                if let Inline::Citation { site, .. } = run {
                    Some(site)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let used = records
            .iter()
            .filter(|r| matches!(r.kind, EmissionKind::Citation(_)))
            .count();
        sites.get(used).or_else(|| sites.last()).copied().cloned()
    } else {
        None
    }
}
enum RecoveryPart<'a> {
    Open(StyleKind),
    Close,
    Run(&'a Recovered),
}
fn recovery_parts<'a>(runs: &'a [Recovered], output: &mut Vec<RecoveryPart<'a>>) {
    for run in runs {
        if let Recovered::Styled { kind, children } = run {
            output.push(RecoveryPart::Open(*kind));
            recovery_parts(children, output);
            output.push(RecoveryPart::Close);
        } else {
            output.push(RecoveryPart::Run(run));
        }
    }
}
#[allow(clippy::too_many_lines)] // One record walk retains nested boundaries and identities.
fn recovered_records(
    block: &Block,
    recovered: &[Recovered],
    expected: &[EmissionRecord],
    target: DocumentTarget,
) -> Vec<EmissionRecord> {
    use std::fmt::Write;
    let mut records = vec![expected[0].clone()];
    let mut body = String::new();
    let mut parts = Vec::new();
    recovery_parts(recovered, &mut parts);
    for part in parts {
        let run = match part {
            RecoveryPart::Open(kind) => {
                write!(body, "@{kind}{{").expect("string write");
                continue;
            }
            RecoveryPart::Close => {
                body.push('}');
                continue;
            }
            RecoveryPart::Run(run) => run,
        };
        let (kind, value) = match run {
            Recovered::Text(text) => {
                body.push_str(text);
                continue;
            }
            Recovered::Tag {
                handle,
                label,
                token,
            } => {
                let selector = block
                    .runs
                    .iter()
                    .flat_map(inline_handles)
                    .find(|candidate| *candidate == handle)
                    .and_then(|_| {
                        let mut flattened = Vec::new();
                        flatten_runs(&block.runs, &mut flattened);
                        flattened.into_iter().find_map(|run| match run {
                            Inline::PaperTag {
                                value,
                                mint: Some(selector),
                                star,
                                ..
                            } if value.spelling == *handle => Some((selector.as_str(), *star)),
                            _ => None,
                        })
                    });
                if let Some((selector, star)) = selector {
                    if target == DocumentTarget::Markdown && token.as_deref() != Some(selector) {
                        body.push_str("@invalid-handle");
                    } else {
                        write!(body, "@handle{}{{{selector}}}", if star { "*" } else { "" })
                            .expect("string write");
                    }
                } else {
                    write!(body, "@tag{{{handle}}}").expect("string write");
                }
                let documentary = block.runs.iter().any(|run| {
                    matches!(run, Inline::DocumentaryPaperTag { value, .. }
                        if value.key == *label && value.spelling == *handle)
                });
                (
                    if documentary {
                        EmissionKind::DocumentaryTag { key: label.clone() }
                    } else {
                        EmissionKind::Tag
                    },
                    label.clone(),
                )
            }
            Recovered::DocumentaryTag { handle: _, key } => {
                write!(body, "@tag{{{key}}}").expect("string write");
                (
                    EmissionKind::DocumentaryTag { key: key.clone() },
                    key.clone(),
                )
            }
            Recovered::Math(source) => {
                let candidates = block
                    .runs
                    .iter()
                    .filter_map(|run| match run {
                        Inline::Math {
                            key,
                            markdown,
                            latex,
                            ..
                        } if source
                            == if target == DocumentTarget::Markdown {
                                markdown
                            } else {
                                latex
                            } =>
                        {
                            Some(key.clone())
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                let used = records
                    .iter()
                    .filter(|record| {
                        record.kind == EmissionKind::Math && candidates.contains(&record.value)
                    })
                    .count();
                let key = candidates
                    .get(used)
                    .cloned()
                    .unwrap_or_else(|| format!("unexpected-math-{used}"));
                write!(body, "@math{{{key}}}").expect("string write");
                (EmissionKind::Math, key)
            }
            Recovered::Citation {
                handle,
                label,
                token,
            } => {
                write!(body, "`{label}`").expect("string write");
                let index = records
                    .iter()
                    .filter(|record| matches!(record.kind, EmissionKind::Citation(_)))
                    .count();
                let identity = recovered_citation(block, index, handle, label, token.as_deref());
                (EmissionKind::Citation(Box::new(identity)), label.clone())
            }
            Recovered::BibliographyCitation {
                kind,
                keys,
                label,
                anchors,
            } => {
                let form = match kind {
                    ftoo_manifest::BibliographyCitationKind::Parenthetical => "parencite",
                    ftoo_manifest::BibliographyCitationKind::Textual => "textcite",
                };
                write!(body, "@{form}{{{}}}", keys.join(",")).expect("string write");
                let value = if target == DocumentTarget::Markdown {
                    label.clone()
                } else {
                    let mut flattened = Vec::new();
                    flatten_runs(&block.runs, &mut flattened);
                    flattened
                        .into_iter()
                        .find_map(|run| match run {
                            Inline::BibliographyCitation {
                                kind: expected_kind,
                                entries,
                                label,
                                ..
                            } if expected_kind == kind
                                && entries.iter().map(|entry| &entry.key).eq(keys.iter()) =>
                            {
                                Some(label.clone())
                            }
                            _ => None,
                        })
                        .unwrap_or_default()
                };
                (
                    EmissionKind::BibliographyCitation {
                        kind: *kind,
                        keys: keys.clone(),
                        anchors: anchors.clone(),
                    },
                    value,
                )
            }
            Recovered::Mention(text) => {
                write!(body, "``{text}``").expect("string write");
                (EmissionKind::Mention, text.clone())
            }
            Recovered::See {
                label,
                source_command,
                locator,
                href,
            } => {
                let reference = label.as_deref().unwrap_or("");
                let kind = source_command
                    .as_deref()
                    .unwrap_or("\\see")
                    .trim_start_matches('\\');
                write!(body, "@{kind}{{{reference}}}").expect("string write");
                (
                    EmissionKind::See {
                        target: reference.into(),
                    },
                    if target == DocumentTarget::Markdown {
                        format!(
                            "{}\t{}",
                            locator.as_deref().unwrap_or(""),
                            href.as_deref().unwrap_or("")
                        )
                    } else {
                        reference.into()
                    },
                )
            }
            Recovered::Virtue {
                word, key, href, ..
            } => {
                write!(body, "@virtue{{{word}}}").expect("string write");
                (
                    EmissionKind::Virtue {
                        key: key.clone().unwrap_or_else(|| format!("v:{word}")),
                    },
                    if target == DocumentTarget::Markdown {
                        format!("{word}\t{}", href.as_deref().unwrap_or(""))
                    } else {
                        word.clone()
                    },
                )
            }
            Recovered::Styled { .. } => unreachable!("flattened recovery part"),
        };
        let index = records.iter().filter(|r| r.kind == kind).count();
        let matching = expected
            .iter()
            .filter(|r| r.kind == kind && r.value == value)
            .collect::<Vec<_>>();
        let repeated = records
            .iter()
            .filter(|r| r.kind == kind && r.value == value)
            .count();
        let citation_site = recovered_citation_site(block, run, &records);
        let site = citation_site
            .or_else(|| recovered_tag_site(block, run, &records))
            .unwrap_or_else(|| {
                matching
                    .get(repeated)
                    .or_else(|| matching.last())
                    .copied()
                    .or_else(|| expected.iter().filter(|r| r.kind == kind).nth(index))
                    .map_or_else(|| block.site.clone(), |r| r.site.clone())
            });
        records.push(EmissionRecord {
            kind,
            unit: block.unit.clone(),
            language: expected[0].language.clone(),
            target,
            occurrence: site.occurrence,
            value,
            site,
        });
    }
    records[0].value = body;
    records
}
pub(super) fn difference(
    expected: &[EmissionRecord],
    actual: &[EmissionRecord],
    missing: &mut Vec<EmissionRecord>,
    unexpected: &mut Vec<EmissionRecord>,
    changed: &mut Vec<super::diagnostics::EmissionChange>,
) {
    let (mut left, mut right) = (0, 0);
    while left < expected.len() && right < actual.len() {
        if expected[left] == actual[right] {
            left += 1;
            right += 1;
        } else if expected[left + 1..].contains(&actual[right]) {
            missing.push(expected[left].clone());
            left += 1;
        } else if actual[right + 1..].contains(&expected[left]) {
            unexpected.push(actual[right].clone());
            right += 1;
        } else if expected[left].kind == actual[right].kind
            && expected[left].site == actual[right].site
            && expected[left].unit == actual[right].unit
            && expected[left].language == actual[right].language
            && expected[left].target == actual[right].target
        {
            changed.push(super::diagnostics::EmissionChange {
                expected: expected[left].clone(),
                actual: actual[right].clone(),
            });
            left += 1;
            right += 1;
        } else {
            missing.push(expected[left].clone());
            unexpected.push(actual[right].clone());
            left += 1;
            right += 1;
        }
    }
    missing.extend_from_slice(&expected[left..]);
    unexpected.extend_from_slice(&actual[right..]);
}

fn region_records(
    block: &Block,
    plan: &DocumentPlan,
    target: DocumentTarget,
) -> Vec<EmissionRecord> {
    let mut inline_runs = Vec::new();
    flatten_runs(&block.runs, &mut inline_runs);
    inline_runs
        .into_iter()
        .filter_map(|run| {
            let (kind, value, site) = match run {
                Inline::Text(_) | Inline::Styled { .. } | Inline::See { .. } => return None,
                Inline::Virtue {
                    word, key, site, ..
                } => (EmissionKind::Virtue { key: key.clone() }, word, site),
                Inline::Tag { label, site, .. } => (EmissionKind::Tag, label, site),
                Inline::PaperTag { value, site, .. } => (EmissionKind::Tag, &value.target, site),
                Inline::DocumentaryPaperTag { value, site, .. } => (
                    EmissionKind::DocumentaryTag {
                        key: value.key.clone(),
                    },
                    &value.target,
                    site,
                ),
                Inline::Math { key, site, .. } => (EmissionKind::Math, key, site),
                Inline::Citation {
                    text,
                    site,
                    identity,
                } => (
                    EmissionKind::Citation(Box::new(identity.clone())),
                    text,
                    site,
                ),
                Inline::BibliographyCitation {
                    kind,
                    entries,
                    label,
                    site,
                } => (
                    EmissionKind::BibliographyCitation {
                        kind: *kind,
                        keys: entries.iter().map(|entry| entry.key.clone()).collect(),
                        anchors: if target == DocumentTarget::Markdown {
                            entries.iter().map(|entry| entry.anchor.clone()).collect()
                        } else {
                            Vec::new()
                        },
                    },
                    label,
                    site,
                ),
                Inline::Mention { text, site } => (EmissionKind::Mention, text, site),
            };
            Some(EmissionRecord {
                kind,
                unit: block.unit.clone(),
                language: plan.language.clone(),
                target,
                occurrence: site.occurrence,
                value: value.clone(),
                site: site.clone(),
            })
        })
        .collect()
}
#[allow(clippy::too_many_lines)] // One source-ordered walk retains whole-body insertion and citation coordinates.
pub(super) fn display_plans(
    index: usize,
    unit: &ftoo_manifest::CheckedUnit,
    language: &str,
    welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>,
    equations: &Equations,
    displays: &ftoo_manifest::CheckedDisplays<'_>,
) -> BTreeMap<DocumentTarget, DisplayBody> {
    let mut result = BTreeMap::new();
    let Some(bodies) = displays.bodies().get(unit.label().as_str()) else {
        return result;
    };
    for ((target, body_language), body) in bodies {
        if language != body_language {
            continue;
        }
        let mut regions = Vec::new();
        let mut span = 0;
        for region in body.regions() {
            let text = &region.source().value;
            let mut replacements = Vec::new();
            for occurrence in region.tags() {
                let target_id = welded
                    .integrated()
                    .resolved()
                    .book()
                    .resolve(occurrence.input())
                    .expect("checked display tag");
                let site = region.site(occurrence.site());
                let insertion = site.occurrence.expect("checked insertion index");
                let target_name = if *target == DocumentTarget::Markdown {
                    "markdown"
                } else {
                    "latex"
                };
                replacements.push((
                    occurrence.site().decoded.clone().expect("insertion"),
                    Inline::Tag {
                        handle: occurrence.input().into(),
                        label: target_id.label().into(),
                        token: format!("u{index}-d{target_name}-{language}-o{insertion}"),
                        site,
                    },
                ));
            }
            for occurrence in region.math() {
                let (markdown, latex, pending) =
                    &equations[&(unit.label().as_str().into(), occurrence.name().into())];
                replacements.push((
                    occurrence.site().decoded.clone().expect("insertion"),
                    Inline::Math {
                        definition_site: unit.math()[occurrence.name()].site.clone(),
                        key: occurrence.name().into(),
                        markdown: markdown.clone(),
                        latex: latex.clone(),
                        pending: pending.clone(),
                        site: region.site(occurrence.site()),
                    },
                ));
            }
            for (value, local, citation) in region.spans() {
                let site = region.site(&local);
                replacements.push((
                    local.decoded.expect("span"),
                    if citation {
                        citation_run(
                            value,
                            site,
                            format!(
                                "u{index}-d{}-{language}-c{span}",
                                if *target == DocumentTarget::Markdown {
                                    "markdown"
                                } else {
                                    "latex"
                                }
                            ),
                            unit.label().as_str(),
                            span,
                            Some(*target),
                            welded,
                        )
                    } else {
                        Inline::Mention { text: value, site }
                    },
                ));
                span += 1;
            }
            replacements.sort_by_key(|(r, _)| r.start);
            let mut runs = Vec::new();
            let mut at = 0;
            for (range, run) in replacements {
                if at < range.start {
                    runs.push(Inline::Text(text[at..range.start].replace("@@", "@")));
                }
                runs.push(run);
                at = range.end;
            }
            if at < text.len() {
                runs.push(Inline::Text(text[at..].replace("@@", "@")));
            }
            normalize(&mut runs);
            regions.push(Block {
                pending_names: BTreeMap::new(),
                unit: unit.label().as_str().into(),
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
        result.insert(
            *target,
            DisplayBody {
                source: body.source().value.clone(),
                layout: body.layout().clone(),
                regions,
                site: body.source().site.clone(),
            },
        );
    }
    result
}

// Consume actual target delimiters independently of the writer's Part sequence.
#[allow(clippy::too_many_lines)] // Keep the independent layout reader and its record reconstruction together.
fn recover_display_block(
    source: &str,
    block: &Block,
    body: &DisplayBody,
    records: &[EmissionRecord],
    target: DocumentTarget,
) -> Option<Vec<EmissionRecord>> {
    fn take(rest: &mut &str, token: &str) -> Option<()> {
        *rest = rest.strip_prefix(token)?;
        Some(())
    }
    fn region<'a>(rest: &mut &'a str, end: &str) -> Option<&'a str> {
        let at = rest.find(end)?;
        let text = &rest[..at];
        *rest = &rest[at..];
        Some(text)
    }
    use ftoo_manifest::{DisplayLayout, PictureCommand};
    let (caption, display) = source.split_once("\n\n").unwrap_or((source, ""));
    let caption_count = records.iter().position(|r| r.kind == EmissionKind::Body)?;
    let recovered = recover_block(caption, block, target)?;
    let mut result = recovered_records(block, &recovered, &records[..caption_count], target);
    if recovered != expected_prose_runs(block, target) && result == records[..caption_count] {
        result[0].value = caption.into();
    }
    if display.is_empty() {
        return Some(result);
    }
    let full = format!("{display}\n");
    let mut rest = full.as_str();
    let mut values = Vec::new();

    match &body.layout {
        DisplayLayout::Table {
            columns,
            rows,
            rules,
        } => {
            if target == DocumentTarget::Latex {
                take(
                    &mut rest,
                    &format!(
                        "\\begin{{center}}\n\\begin{{tabular}}{{{}}}\n",
                        columns.concat()
                    ),
                )?;
            }
            for (row, cells) in rows.iter().enumerate() {
                if target == DocumentTarget::Markdown {
                    take(&mut rest, "| ")?;
                } else if rules.contains(&row) {
                    take(&mut rest, "\\hline\n")?;
                }
                for (column, index) in cells.iter().enumerate() {
                    let delimiter = match (target, column + 1 == cells.len()) {
                        (DocumentTarget::Markdown, false) => " | ",
                        (DocumentTarget::Markdown, true) => " |\n",
                        (DocumentTarget::Latex, false) => " & ",
                        (DocumentTarget::Latex, true) => concat!(" ", r"\\", "\n"),
                    };
                    values.push((*index, region(&mut rest, delimiter)?));
                    take(&mut rest, delimiter)?;
                }
                if target == DocumentTarget::Markdown && row == 0 {
                    take(&mut rest, &format!("| {} |\n", columns.join(" | ")))?;
                }
            }
            if target == DocumentTarget::Latex {
                take(&mut rest, "\\end{tabular}\n\\end{center}\n")?;
            }
        }
        DisplayLayout::Quote { rows } => {
            for row in rows {
                if let Some(index) = row {
                    take(&mut rest, "> ")?;
                    values.push((*index, region(&mut rest, "\n")?));
                } else {
                    take(&mut rest, ">")?;
                }
                take(&mut rest, "\n")?;
            }
        }
        DisplayLayout::Picture {
            width,
            height,
            commands,
        } => {
            take(
                &mut rest,
                &format!(
                    "\\begingroup\\setlength{{\\unitlength}}{{1pt}}\n\\begin{{picture}}({width},{height})\n"
                ),
            )?;
            for command in commands {
                match command {
                    PictureCommand::Label {
                        x,
                        y,
                        region: index,
                    } => {
                        take(&mut rest, &format!("\\put({x},{y}){{"))?;
                        values.push((*index, region(&mut rest, "}\n")?));
                        take(&mut rest, "}\n")?;
                    }
                    PictureCommand::Line {
                        x,
                        y,
                        dx,
                        dy,
                        length,
                        vector,
                    } => {
                        let name = if *vector { "vector" } else { "line" };
                        take(
                            &mut rest,
                            &format!("\\put({x},{y}){{\\{name}({dx},{dy}){{{length}}}}}\n"),
                        )?;
                    }
                }
            }
            take(&mut rest, "\\end{picture}\n\\endgroup\n")?;
        }
    }
    let consumed = full.len() - rest.len();
    let mut repetitions = 1;
    while !rest.is_empty() {
        rest = rest.strip_prefix('\n').unwrap_or(rest);
        rest = rest.strip_prefix(&full[..consumed])?;
        repetitions += 1;
    }
    let mut body_record = records[caption_count].clone();
    let mut changed = false;
    let mut uses = Vec::new();
    for (index, source) in values {
        let region = &body.regions[index];
        let recovered = recover_block(source, region, target)?;
        let expected: Vec<_> = records[caption_count + 1..]
            .iter()
            .filter(|r| r.site.path == region.site.path)
            .cloned()
            .collect();
        let mut region_records = vec![EmissionRecord {
            kind: EmissionKind::Body,
            unit: block.unit.clone(),
            language: records[0].language.clone(),
            target,
            occurrence: None,
            value: region.runs.iter().map(canonical_run).collect(),
            site: region.site.clone(),
        }];
        region_records.extend(expected);
        let actual = recovered_records(region, &recovered, &region_records, target);
        changed |= recovered != expected_prose_runs(region, target);
        uses.extend(actual.into_iter().skip(1));
    }
    if changed {
        body_record.value = display.into();
    }
    for _ in 0..repetitions {
        result.push(body_record.clone());
        result.extend(uses.clone());
    }
    Some(result)
}

fn pending_records(
    plan: &DocumentPlan,
    block: &Block,
    target: DocumentTarget,
) -> Vec<EmissionRecord> {
    // Independently walk the caption/heading/prose and each target region.
    // Deduplicate by semantic identity, then order by the checked catalogue index.
    let mut collected = BTreeMap::new();
    let mut regions = vec![block.runs.as_slice()];
    if let Some(display) = block.displays.get(&target) {
        for region in &display.regions {
            regions.push(region.runs.as_slice());
        }
    }
    for runs in regions {
        for run in runs {
            if let Inline::Math {
                pending,
                site,
                definition_site,
                ..
            } = run
            {
                for entry in pending {
                    let (_, explanation) =
                        collected.entry(entry.definition()).or_insert_with(|| {
                            (
                                entry.order(),
                                super::PendingExplanation {
                                    definition: entry.definition(),
                                    body_macro: entry.body_macro().into(),
                                    body_unicode: entry.body_unicode().into(),
                                    reasons: entry.reasons().to_vec(),
                                    names: block.pending_names[&(target, entry.definition())]
                                        .clone(),
                                    occurrences: vec![],
                                },
                            )
                        });
                    explanation.occurrences.push(super::PendingOccurrence {
                        definition: SourceOrigin {
                            unit: Some(block.unit.clone()),
                            language: Some(plan.language.clone()),
                            target: None,
                            site: definition_site.clone(),
                        },
                        source: SourceOrigin {
                            unit: Some(block.unit.clone()),
                            language: Some(plan.language.clone()),
                            target: Some(target),
                            site: site.clone(),
                        },
                        notation: entry.origins().to_vec(),
                    });
                }
            }
        }
    }
    let mut entries: Vec<_> = collected.into_values().collect();
    entries.sort_by_key(|(order, _)| *order);
    entries
        .into_iter()
        .map(|(_, entry)| entry)
        .map(|entry| {
            let body = if target == DocumentTarget::Latex {
                &entry.body_macro
            } else {
                &entry.body_unicode
            };
            let value = format!(
                "{body}: {}",
                entry
                    .reasons
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; ")
            );
            EmissionRecord {
                kind: EmissionKind::PendingExplanation(Box::new(entry)),
                unit: block.unit.clone(),
                language: plan.language.clone(),
                target,
                occurrence: None,
                value,
                site: block.site.clone(),
            }
        })
        .collect()
}

fn recover_pending(
    plan: &DocumentPlan,
    block: &Block,
    target: DocumentTarget,
    source: Option<&str>,
    expected: &[EmissionRecord],
) -> Vec<EmissionRecord> {
    let Some(source) = source else { return vec![] };
    let mut wanted = vec![];
    let mut prose = String::from("Pending notation: ");
    for (index, record) in expected.iter().enumerate() {
        let EmissionKind::PendingExplanation(entry) = &record.kind else {
            unreachable!("pending record")
        };
        flush_text(&mut wanted, &mut prose);
        wanted.push(Recovered::Math(if target == DocumentTarget::Latex {
            entry.body_macro.clone()
        } else {
            entry.body_unicode.clone()
        }));
        prose.push_str(": ");
        let mut names = entry.names.iter();
        for (reason, value) in entry.reasons.iter().enumerate() {
            if reason != 0 {
                prose.push_str("; ");
            }
            for part in value.text_parts() {
                match part {
                    ftoo_manifest::ReasonPart::Text(text) => prose.push_str(&text),
                    ftoo_manifest::ReasonPart::Object { .. } => {
                        let name = names.next().expect("every reason object resolved");
                        flush_text(&mut wanted, &mut prose);
                        wanted.push(Recovered::Tag {
                            handle: name.handle.clone(),
                            label: name.label.clone(),
                            token: (target == DocumentTarget::Latex).then(|| name.token.clone()),
                        });
                    }
                }
            }
        }
        prose.push_str(if index + 1 == expected.len() {
            "."
        } else {
            ". "
        });
    }
    flush_text(&mut wanted, &mut prose);
    let full = format!("Pending notation: {source}");
    let recovered = match target {
        DocumentTarget::Markdown => recover_markdown(
            &full,
            wanted.iter().filter_map(|run| match run {
                Recovered::Tag { handle, .. } => Some(handle.as_str()),
                _ => None,
            }),
        ),
        DocumentTarget::Latex => recover_latex(&full),
    };
    if recovered == Some(wanted) {
        return expected.to_vec();
    }
    let mut record = expected.first().cloned().unwrap_or_else(|| EmissionRecord {
        kind: EmissionKind::Paragraph,
        unit: block.unit.clone(),
        language: plan.language.clone(),
        target,
        occurrence: None,
        value: String::new(),
        site: block.site.clone(),
    });
    if let (Some(recovered), EmissionKind::PendingExplanation(entry)) =
        (recovered, &mut record.kind)
    {
        let tags: Vec<_> = recovered
            .into_iter()
            .filter_map(|run| match run {
                Recovered::Tag {
                    handle,
                    label,
                    token,
                } => Some((handle, label, token)),
                _ => None,
            })
            .collect();
        for (name, (handle, label, token)) in entry.names.iter_mut().zip(tags) {
            name.handle = handle;
            name.label = label;
            if let Some(token) = token {
                name.token = token;
            }
        }
    }
    record.value = full;
    vec![record]
}

fn citation_run(
    text: String,
    site: UnitSite,
    token: String,
    unit: &str,
    span: usize,
    target: Option<DocumentTarget>,
    welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>,
) -> Inline {
    let mint = welded.integrated().mints()[&text].clone();
    let resolved = match mint.kind {
        ftoo_manifest::MintKind::RustIdentity => {
            let ftoo_manifest::LabelSite::RustIdentity { identity, .. } = &mint.site else {
                unreachable!("checked Rust mint retains its identity site")
            };
            ftoo_manifest::AddressTarget::Theory(*identity)
        }
        ftoo_manifest::MintKind::Markdown
        | ftoo_manifest::MintKind::UnitMetadata
        | ftoo_manifest::MintKind::OpenQuestion => {
            ftoo_manifest::AddressTarget::Documentary(text.clone())
        }
        ftoo_manifest::MintKind::PaperTex | ftoo_manifest::MintKind::UnitPaperMint => {
            unreachable!("strict unit integration refuses paper mints")
        }
    };
    Inline::Citation {
        identity: super::CitationIdentity {
            label: text.clone(),
            resolved: Some(resolved),
            handle: String::new(),
            token,
            position: ftoo_manifest::ReaderIdentityPosition::Citation {
                unit: unit.into(),
                span,
                target,
            },
            mint: Some(mint),
        },
        text,
        site,
    }
}
impl Block {
    fn map_citations(
        &mut self,
        book: &ftoo_manifest::AddressBook<'_>,
        document: &str,
        language: &str,
    ) -> Result<(), DocumentError> {
        let mut errors = vec![];
        let unit = self.unit.clone();
        map_citations_in_runs(&mut self.runs, book, document, language, &unit, &mut errors);
        for region in self
            .displays
            .values_mut()
            .flat_map(|body| body.regions.iter_mut())
        {
            map_citations_in_runs(
                &mut region.runs,
                book,
                document,
                language,
                &unit,
                &mut errors,
            );
        }
        AssemblyErrors::from_diagnostics(errors)
            .map_or(Ok(()), |errors| Err(DocumentError::Assembly(errors)))
    }
}
fn map_citations_in_runs(
    runs: &mut [Inline],
    book: &ftoo_manifest::AddressBook<'_>,
    document: &str,
    language: &str,
    unit: &str,
    errors: &mut Vec<AssemblyDiagnostic>,
) {
    for run in runs {
        if let Inline::Styled { children, .. } = run {
            map_citations_in_runs(children, book, document, language, unit, errors);
        } else if let Inline::Citation { identity, site, .. } = run {
            let target = match &identity.position {
                ftoo_manifest::ReaderIdentityPosition::Citation { target, .. } => *target,
                _ => unreachable!("citation position"),
            };
            match book.reader_identity(identity.resolved.clone().expect("checked citation target"))
            {
                Ok(handle) => identity.handle = handle,
                Err(fault) => collect_reader_error(
                    errors,
                    reader_failure(
                        fault,
                        document,
                        language,
                        Some(unit),
                        target,
                        identity.position.clone(),
                        citation_origins(identity, site, unit, language),
                    ),
                ),
            }
        }
    }
}

fn recover_handle(tail: &str) -> Option<(String, usize)> {
    if let Some(encoded) = tail.strip_prefix(r"\FtdocHandle{") {
        let end = encoded.find('}')?;
        let mut value = String::new();
        for scalar in encoded[..end].split(',') {
            let n = scalar.parse::<u32>().ok()?;
            if n.to_string() != scalar {
                return None;
            }
            value.push(char::from_u32(n)?);
        }
        if value.is_empty()
            || value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":-/.".contains(&b))
        {
            return None;
        }
        let used = r"\FtdocHandle{".len() + end + 1;
        tail[used..].strip_prefix('}')?;
        Some((value, used + 1))
    } else {
        let end = tail.find('}')?;
        let value = &tail[..end];
        if value.is_empty()
            || !value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":-/.".contains(&b))
        {
            return None;
        }
        Some((value.into(), end + 1))
    }
}
fn recovered_citation(
    block: &Block,
    index: usize,
    handle: &str,
    label: &str,
    token: Option<&str>,
) -> super::CitationIdentity {
    let mut flattened = Vec::new();
    flatten_runs(&block.runs, &mut flattened);
    let candidates = flattened
        .into_iter()
        .filter_map(|run| {
            if let Inline::Citation { identity, .. } = run {
                Some(identity)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let candidate = candidates.get(index).or_else(|| candidates.last()).copied();
    let mut identity = candidate
        .cloned()
        .unwrap_or_else(|| super::CitationIdentity {
            label: String::new(),
            resolved: None,
            handle: String::new(),
            token: String::new(),
            position: ftoo_manifest::ReaderIdentityPosition::Citation {
                unit: block.unit.clone(),
                span: index,
                target: None,
            },
            mint: None,
        });
    if identity.label != label {
        identity.resolved = None;
        identity.mint = None;
    }
    identity.label = label.into();
    identity.handle = handle.into();
    if let Some(token) = token {
        identity.token = token.into();
    }
    identity
}
pub(super) fn citation_origins(
    identity: &super::CitationIdentity,
    site: &UnitSite,
    unit: &str,
    language: &str,
) -> Vec<SourceOrigin> {
    let target = match &identity.position {
        ftoo_manifest::ReaderIdentityPosition::Citation { target, .. } => *target,
        _ => unreachable!("citation position"),
    };
    let mut origins = vec![SourceOrigin {
        unit: Some(unit.into()),
        language: Some(language.into()),
        target,
        site: site.clone(),
    }];
    if let Some(mint) = &identity.mint {
        let (unit, site) = match &mint.site {
            ftoo_manifest::LabelSite::Unit { unit, site } => (Some(unit.clone()), site.clone()),
            ftoo_manifest::LabelSite::Markdown { file, bytes } => (
                None,
                UnitSite {
                    file: file.clone(),
                    path: vec![],
                    anchor: ftoo_manifest::SourceAnchor::Bytes(bytes.start, bytes.end),
                    decoded: None,
                    occurrence: None,
                },
            ),
            ftoo_manifest::LabelSite::RustIdentity { file, .. }
            | ftoo_manifest::LabelSite::OpenQuestion { file, .. } => (
                None,
                UnitSite {
                    file: file.clone(),
                    path: vec![],
                    anchor: ftoo_manifest::SourceAnchor::Unavailable,
                    decoded: None,
                    occurrence: None,
                },
            ),
            ftoo_manifest::LabelSite::RustHistory { .. }
            | ftoo_manifest::LabelSite::UnitPaperMint { .. }
            | ftoo_manifest::LabelSite::PaperMintFile { .. }
            | ftoo_manifest::LabelSite::PaperTagRow { .. }
            | ftoo_manifest::LabelSite::MintContext => unreachable!("checked mint origin"),
        };
        origins.push(SourceOrigin {
            unit,
            language: None,
            target: None,
            site,
        });
    }
    origins
}

fn insertion_protection(text: &ftoo_manifest::CheckedText) -> Vec<std::ops::Range<usize>> {
    text.tag_occurrences()
        .iter()
        .map(ftoo_manifest::TagOccurrence::site)
        .chain(
            text.occurrences()
                .iter()
                .map(ftoo_manifest::MathOccurrence::site),
        )
        .chain(
            text.reference_occurrences()
                .iter()
                .map(ftoo_manifest::ReferenceOccurrence::site),
        )
        .filter_map(|site| site.decoded.clone())
        .collect()
}
fn check_reader_literals(
    unit: &ftoo_manifest::CheckedUnit,
    language: &str,
    displays: &ftoo_manifest::CheckedDisplays<'_>,
    errors: &mut Vec<AssemblyDiagnostic>,
) {
    let text = &unit.texts()[language];
    let spans = ftoo_manifest::assembly_text_spans(text);
    let protected = insertion_protection(text)
        .into_iter()
        .chain(
            spans
                .iter()
                .filter(|(_, _, citation)| *citation)
                .filter_map(|(_, site, _)| site.decoded.clone()),
        )
        .collect::<Vec<_>>();
    literal_region(
        unit,
        language,
        None,
        text.text(),
        text.site(),
        &spans,
        &protected,
        0,
        errors,
    );
    if let Some(bodies) = displays.bodies().get(unit.label().as_str()) {
        for ((target, body_language), body) in bodies {
            if body_language != language {
                continue;
            }
            for region in body.regions() {
                let spans = region.spans();
                let protected = region
                    .tags()
                    .iter()
                    .map(ftoo_manifest::TagOccurrence::site)
                    .chain(
                        region
                            .math()
                            .iter()
                            .map(ftoo_manifest::MathOccurrence::site),
                    )
                    .filter_map(|site| site.decoded.clone())
                    .chain(
                        spans
                            .iter()
                            .filter(|(_, _, citation)| *citation)
                            .filter_map(|(_, site, _)| site.decoded.clone()),
                    )
                    .collect::<Vec<_>>();
                literal_region(
                    unit,
                    language,
                    Some(*target),
                    &region.source().value,
                    &region.source().site,
                    &spans,
                    &protected,
                    region.bytes().start,
                    errors,
                );
            }
        }
    }
}
#[allow(clippy::too_many_arguments)] // Preserve the source region and its original decoded coordinate system.
fn literal_region(
    unit: &ftoo_manifest::CheckedUnit,
    language: &str,
    target: Option<DocumentTarget>,
    text: &str,
    site: &UnitSite,
    spans: &[(String, UnitSite, bool)],
    protected: &[std::ops::Range<usize>],
    offset: usize,
    errors: &mut Vec<AssemblyDiagnostic>,
) {
    for bytes in ftoo_manifest::reader_label_literals(text) {
        if protected
            .iter()
            .any(|range| range.start <= bytes.start && bytes.end <= range.end)
        {
            continue;
        }
        let mut site = spans
            .iter()
            .find(|(_, site, citation)| {
                !citation
                    && site
                        .decoded
                        .as_ref()
                        .is_some_and(|range| range.start <= bytes.start && bytes.end <= range.end)
            })
            .map_or_else(|| site.clone(), |(_, site, _)| site.clone());
        if let Some(range) = &mut site.decoded {
            range.start += offset;
            range.end += offset;
        }
        errors.push(AssemblyDiagnostic {
            rule: RuleId::M055,
            stage: AssemblyStage::Emission,
            document: Some(unit.document().into()),
            unit: Some(unit.label().as_str().into()),
            language: Some(language.into()),
            target,
            site: AssemblySite::Source(site),
            fault: AssemblyFault::ReaderLabelLiteral {
                value: text[bytes.clone()].into(),
                bytes: bytes.start + offset..bytes.end + offset,
            },
        });
    }
}

#[cfg(test)]
pub(super) fn fixture_citation_plan(welded: &WeldedUnits<'_, '_, '_, '_, '_, '_>) -> DocumentPlan {
    let book = welded.integrated().resolved().book();
    let unit = &welded.integrated().resolved().corpus().units()[0];
    let mut block = Block {
        unit: unit.label().as_str().into(),
        depth: None,
        quotation: false,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: super::input::site("fixture.toml"),
        pending_names: BTreeMap::new(),
        displays: BTreeMap::new(),
        runs: runs(0, unit, "en", welded, &BTreeMap::new(), "", None).unwrap(),
    };
    block.map_citations(book, "fixture", "en").unwrap();
    DocumentPlan {
        document: "fixture".into(),
        language: "en".into(),
        coverage: Coverage::fixture("Coverage.", "Slice."),
        blocks: vec![block],
        screen: None,
    }
}

/// Rich table readings keep source cells separate from checked literal slots.
pub(super) struct TableWitness {
    pub title: String,
    pub key: String,
    pub grid: ftoo_manifest::StructuredTable<String>,
}

pub(super) fn check_table_witnesses(tables: &[TableWitness]) {
    let count = |key: &str| {
        let mut matching = tables.iter().filter(|table| table.key == key);
        let table = matching.next().unwrap_or_else(|| panic!("missing {key}"));
        assert!(matching.next().is_none(), "duplicate {key}");
        table.grid.rows().body.len()
    };
    for (key, rows) in [
        ("tbl:log:concordance", 34),
        ("tbl:ledger", 13),
        ("tbl:rulings", 0),
        ("tbl:branches", 5),
        ("tbl:equivalences", 0),
        ("tbl:ev", 6),
        ("visible-index", 329 + 29),
    ] {
        assert_eq!(count(key), rows, "{key}");
    }
}

#[cfg(test)]
mod spacing_tests {
    use super::*;

    const OWNER: SlotInlineOwner<'static> = SlotInlineOwner {
        document: "paper-pilot",
        unit: "sec:fixture",
        language: "en",
    };

    #[test]
    fn economics_080_rejects_other_sources_and_owners() {
        let site = super::super::input::site("units/statements/econ-pow.toml");
        assert!(economics_math(&site, "w"));
        for other in ["x", "ww", r"\dimratio", r"\dimwelfare", r"\leanbare"] {
            assert!(!economics_math(&site, other));
        }
        let other = super::super::input::site("units/statements/other.toml");
        assert!(!economics_math(&other, "w"));
    }

    #[test]
    fn formal_note_commands_are_closed() {
        for command in [
            r"\ptg",
            r"\ptg*",
            r"\papercref",
            r"\psee",
            r"\papertitlecref*",
        ] {
            assert!(formal_note_reference(command), "{command}");
        }
        for command in [
            r"\papertitlecref",
            r"\psee*",
            r"\see",
            r"\zcref",
            r"\papercref*",
        ] {
            assert!(!formal_note_reference(command), "{command}");
        }
    }

    #[test]
    fn companion_tag_occurrences_require_print_evidence_and_keep_stars() {
        let mut runs = [false, true, false, false].map(|star| Inline::See {
            label: "op:cos".into(),
            source_command: Some(if star { "\\ptg*" } else { "\\ptg" }.into()),
            locator: "cos".into(),
            owner: String::new(),
            language: String::new(),
            fragment: String::new(),
            site: super::super::input::site("units/corpus/fixture.toml"),
        });
        let links = BTreeMap::from([(
            "op:cos".into(),
            (
                "Eq. 2".into(),
                "paper-pilot".into(),
                "en".into(),
                "equation-op-cos".into(),
            ),
        )]);
        bind_see(&mut runs, &links, &BTreeMap::new()).unwrap();
        apply_companion_modes(
            &mut runs,
            &[(false, true), (true, false), (false, false), (false, true)]
                .map(|(star, located)| ("op:cos".into(), star, located)),
        )
        .unwrap();
        let locators = runs
            .iter()
            .map(|run| match run {
                Inline::See { locator, .. } => locator.as_str(),
                _ => panic!("expected companion tag"),
            })
            .collect::<Vec<_>>();
        assert_eq!(locators, ["cos (Eq. 2)", "cos", "cos", "cos (Eq. 2)"]);
        let mut paper = String::new();
        super::super::latex::inline(&mut paper, &runs);
        assert_eq!(paper, r"\ptg{op:cos}\ptg*{op:cos}\ptg{op:cos}\ptg{op:cos}");
        assert!(apply_companion_modes(&mut runs, &[]).is_err());
    }

    #[test]
    fn companion_commands_keep_print_form_and_public_target() {
        use ftoo_manifest::corpus::SlotRun;
        let site = super::super::input::site("units/corpus/fixture.toml");
        let label = "sec:generators";
        let owner = SlotInlineOwner {
            document: "explainer-pilot",
            ..OWNER
        };
        for (command, star) in [
            ("\\papercref", false),
            ("\\papertitlecref", false),
            ("\\psee", false),
            ("\\papercref", true),
            ("\\papertitlecref", true),
        ] {
            let source = [SlotRun::CompanionReference {
                command: command.into(),
                star,
                key: label.into(),
            }];
            let mut planned = slot_inline(
                &source,
                &site,
                None,
                None,
                SlotInlineContext::Paragraph,
                owner,
            )
            .unwrap();
            let spelling = format!("{command}{}", if star { "*" } else { "" });
            let mut links = BTreeMap::new();
            assert!(bind_see(&mut planned, &links, &BTreeMap::new()).is_err());
            links.insert(
                format!("{spelling}{{{label}}}"),
                (
                    "§3".into(),
                    "paper-pilot".into(),
                    "en".into(),
                    "generators".into(),
                ),
            );
            bind_see(&mut planned, &links, &BTreeMap::new()).unwrap();
            let mut tex = String::new();
            super::super::latex::inline(&mut tex, &planned);
            assert_eq!(tex, format!("{spelling}{{{label}}}"));
            let mut annotated = String::new();
            super::super::markdown::inline(&mut annotated, &planned);
            assert_eq!(annotated.contains("→ "), command == "\\psee");
            let expected = vec![expected_run(&planned[0], DocumentTarget::Markdown, true).unwrap()];
            assert_eq!(
                recover_markdown(&annotated, std::iter::empty()).as_ref(),
                Some(&expected)
            );
            for changed in [
                annotated.replace("§3", "§2"),
                annotated.replace("#generators", "#other"),
            ] {
                assert_ne!(
                    recover_markdown(&changed, std::iter::empty()).as_ref(),
                    Some(&expected)
                );
            }
        }
    }

    #[test]
    fn semantic_arguments_refuse_nested_explanation_styles() {
        use ftoo_manifest::corpus::{SlotRun, SlotStyle};
        let site = super::super::input::site("units/corpus/negative.toml");
        let run = SlotRun::Gloss {
            term: vec![SlotRun::Text("term".into())],
            explanation: vec![
                SlotRun::Text("an ".into()),
                SlotRun::Style {
                    kind: SlotStyle::Emphasis,
                    children: vec![SlotRun::Text("x".into())],
                },
                SlotRun::Text(" y".into()),
            ],
        };
        let Err(error) = slot_inline(
            &[run],
            &site,
            None,
            None,
            SlotInlineContext::Paragraph,
            OWNER,
        ) else {
            panic!("nested emphasis must refuse")
        };
        assert!(format!("{error:?}").contains("styled gloss explanation"));
    }

    #[test]
    fn semantic_openers_leave_paragraph_and_list_prose_on_the_next_line() {
        use super::super::equation::ResultChildPlan;
        use super::super::markdown::{erase_annotations, inline};
        use ftoo_manifest::corpus::SeriesFamily;
        let site = super::super::input::site("units/corpus/fixture.toml");
        let math = Inline::Math {
            definition_site: site.clone(),
            key: "one".into(),
            markdown: "1".into(),
            latex: "1".into(),
            pending: Vec::new(),
            site: site.clone(),
        };
        let styled = |kind, children| Inline::Styled {
            kind,
            children,
            child_sites: Vec::new(),
            site: site.clone(),
        };
        let word = |s: &str| Inline::Text(s.into());
        let gloss = vec![
            styled(StyleKind::Gloss, vec![word("term")]),
            word("\u{a0}"),
            styled(
                StyleKind::Explanation,
                vec![word("between "), math.clone(), word(", inclusive")],
            ),
        ];
        for (runs, reader) in [
            (gloss, "term\u{a0}(*between* $`1`$*, inclusive*)"),
            (vec![styled(StyleKind::GradeWord, vec![word("nec")])], "nec"),
            (
                vec![styled(StyleKind::RegisterName, vec![word("econ")])],
                "econ",
            ),
            (vec![styled(StyleKind::Quoted, vec![math])], "$`1`$"),
        ] {
            let expected: Vec<_> = runs
                .iter()
                .filter_map(|run| expected_run(run, DocumentTarget::Markdown, false))
                .collect();
            let mut paragraph = String::new();
            inline(&mut paragraph, &runs);
            assert_eq!(
                recover_markdown(&paragraph, std::iter::empty()),
                Some(expected)
            );
            for prefix in ["", "- ", "- First.\n\n  "] {
                let mut encoded = prefix.to_owned();
                inline(&mut encoded, &runs);
                let (header, _) = encoded[prefix.len()..].split_once('\n').unwrap();
                assert!(header.starts_with("<!-- semantic ") && header.ends_with(" -->"));
                assert_eq!(
                    erase_annotations(&encoded).unwrap(),
                    format!("{prefix}{reader}")
                );
                let joined = encoded.replacen(" -->\n", " -->", 1);
                assert!(erase_annotations(&joined).is_err());
                if prefix.is_empty() {
                    assert!(recover_markdown(&joined, std::iter::empty()).is_none());
                }
            }
            let mut list = Block {
                pending_names: BTreeMap::new(),
                displays: BTreeMap::new(),
                unit: "unit".into(),
                depth: None,
                quotation: false,
                paragraph: false,
                equation: false,
                econ: None,
                result: None,
                plain: Some(PlainBlock::Itemize {
                    items: vec![vec![runs.clone(), runs.clone()]],
                }),
                site: site.clone(),
                runs: Vec::new(),
            };
            let mut encoded = "- ".to_string();
            inline(&mut encoded, &runs);
            encoded.push_str("\n\n  ");
            inline(&mut encoded, &runs);
            assert!(excerpt_plain(&encoded, &list).is_some());
            assert!(excerpt_plain(&encoded.replace(" -->\n  ", " -->"), &list).is_none());
            let series = SeriesPlan {
                kind: EntryKind::Series(SeriesFamily::Theorem),
                key: "T:a".into(),
                number: "T1".into(),
                title: "Same".into(),
                fragment: "item-T1".into(),
                children: vec![ResultChildPlan::Paragraph(runs)],
            };
            let mut body = series.markdown_opening();
            body.push_str("\n\n  ");
            inline(&mut body, series.children[0].paragraph().unwrap());
            list.plain = Some(PlainBlock::SeriesList {
                items: vec![series],
            });
            assert!(excerpt_plain(&body, &list).is_some());
            assert!(excerpt_plain(&body.replace(" -->\n  ", " -->"), &list).is_none());
        }
    }

    #[test]
    fn semantic_runs_recover_both_gloss_children_and_spacing() {
        use ftoo_manifest::corpus::SlotRun;
        let site = super::super::input::site("units/corpus/fixture.toml");
        let source = [
            SlotRun::Gloss {
                term: vec![SlotRun::Text("term".into())],
                explanation: vec![SlotRun::Text("meaning".into())],
            },
            SlotRun::Quad,
            SlotRun::GradeWord { word: "nec".into() },
            SlotRun::QQuad,
            SlotRun::RegisterName {
                word: "[econ]".into(),
            },
        ];
        let planned = slot_inline(
            &source,
            &site,
            None,
            None,
            SlotInlineContext::Paragraph,
            OWNER,
        )
        .unwrap();
        let mut annotated = String::new();
        super::super::markdown::inline(&mut annotated, &planned);
        let mut tex = String::new();
        super::super::latex::inline(&mut tex, &planned);
        for (encoded, target) in [
            (&annotated, DocumentTarget::Markdown),
            (&tex, DocumentTarget::Latex),
        ] {
            let expected = planned
                .iter()
                .filter_map(|run| expected_run(run, target, true))
                .collect::<Vec<_>>();
            let recover = |text: &str| {
                if target == DocumentTarget::Markdown {
                    recover_markdown(text, std::iter::empty())
                } else {
                    recover_prose_latex(text)
                }
            };
            assert_eq!(recover(encoded), Some(expected.clone()));
            for changed in [
                encoded.replace("term", "meaning"),
                encoded.replace("meaning", "term"),
                encoded.replace("nec", "feas"),
                encoded.replace("econ", "other"),
            ] {
                assert_ne!(recover(&changed).as_ref(), Some(&expected));
            }
        }
        assert!(annotated.contains("\u{a0}"));
        assert!(annotated.contains("\u{2003}\u{2003}"));
        assert!(
            recover_markdown(
                &annotated.replace("(*meaning*)", "meaning"),
                std::iter::empty()
            )
            .is_none()
        );
    }

    #[test]
    fn support_required_nested_semantic_math_refuses_with_notation() {
        use ftoo_manifest::corpus::SlotRun;
        let graph = ftoo_manifest::seed().unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let catalogue = ftoo_manifest::notation(&book).unwrap();
        let notation = crate::notation::prepare_notation(&catalogue).unwrap();
        let block = super::super::input::site("units/corpus/fixture.toml")
            .child("unit")
            .child("blocks")
            .child("0");
        let math = || {
            vec![SlotRun::Math {
                source: "g=0".into(),
            }]
        };
        let text = || vec![SlotRun::Text("term".into())];
        for run in [
            SlotRun::Quoted { children: math() },
            SlotRun::Gloss {
                term: math(),
                explanation: text(),
            },
            SlotRun::Gloss {
                term: text(),
                explanation: math(),
            },
        ] {
            assert!(
                slot_inline(
                    &[run],
                    &block,
                    None,
                    Some(&notation),
                    SlotInlineContext::Paragraph,
                    OWNER
                )
                .is_err()
            );
        }
    }

    fn checked_semantic_parents(block: &UnitSite, notation: &RenderableNotation<'_, '_, '_>) {
        use ftoo_manifest::corpus::SlotRun;
        let math = |source: &str| SlotRun::Math {
            source: source.into(),
        };
        let term = || vec![SlotRun::Text("cosines".into())];
        let gloss = |explanation| SlotRun::Gloss {
            term: term(),
            explanation,
        };
        let quote = |source| SlotRun::Quoted {
            children: vec![math(source)],
        };
        let companion = SlotInlineOwner {
            document: "explainer-pilot",
            ..OWNER
        };
        let check =
            |run, parent, owner| slot_inline(&[run], block, None, Some(notation), parent, owner);
        let prose = SlotInlineContext::Paragraph;
        assert!(check(gloss(vec![math("-1"), math("1")]), prose, companion).is_ok());
        for command in [
            r"\felttotal{i}{j}",
            r"\capgate{i}{j}",
            r"\realizedstake{i}{j}",
        ] {
            assert!(check(quote(command), prose, OWNER).is_ok());
            assert!(check(quote(command), prose, companion).is_err());
        }
        assert!(check(gloss(vec![math("1")]), prose, OWNER).is_err());
        assert!(check(gloss(vec![math("g=0")]), prose, companion).is_err());
        assert!(check(quote("g=0"), prose, OWNER).is_err());
        assert!(
            check(
                SlotRun::Gloss {
                    term: vec![math("1")],
                    explanation: term()
                },
                prose,
                companion
            )
            .is_err()
        );
        for context in [
            SlotInlineContext::ContainerBody,
            SlotInlineContext::Note,
            SlotInlineContext::ListItem,
            SlotInlineContext::Heading,
        ] {
            assert!(check(gloss(vec![math("1")]), context, companion).is_err());
            assert!(check(quote(r"\capgate{i}{j}"), context, OWNER).is_err());
        }
    }

    #[test]
    fn support_required_observed_corpus_math_binds_source_and_file() {
        use ftoo_manifest::corpus::SlotRun;
        let graph = ftoo_manifest::seed().unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let catalogue = ftoo_manifest::notation(&book).unwrap();
        let notation = crate::notation::prepare_notation(&catalogue).unwrap();
        let file = super::super::input::site("units/corpus/fixture.toml");
        let block = file.child("paragraph");
        let observed = [SlotRun::Math { source: "i".into() }];
        let runs = slot_inline(
            &observed,
            &block,
            None,
            Some(&notation),
            SlotInlineContext::Paragraph,
            OWNER,
        )
        .unwrap();
        let [Inline::Math { site, markdown, .. }] = runs.as_slice() else {
            panic!("checked inline observation")
        };
        assert!(corpus_math(site, markdown));
        for context in [
            SlotInlineContext::Refrain,
            SlotInlineContext::Note,
            SlotInlineContext::ListItem,
            SlotInlineContext::ContainerBody,
        ] {
            assert!(slot_inline(&observed, &block, None, Some(&notation), context, OWNER).is_err());
        }
        assert!(!corpus_math(
            &super::super::input::site("other.toml"),
            markdown
        ));
        assert!(!corpus_math(site, "never-observed"));
        for context in [
            SlotInlineContext::Paragraph,
            SlotInlineContext::ContainerBody,
            SlotInlineContext::Note,
            SlotInlineContext::ListItem,
        ] {
            for source in ["i", r"\heldweight"] {
                let quoted = [SlotRun::Quoted {
                    children: vec![SlotRun::Math {
                        source: source.into(),
                    }],
                }];
                let result = slot_inline(&quoted, &block, None, Some(&notation), context, OWNER);
                assert!(result.is_err(), "{context:?} {source}");
            }
        }
    }

    #[test]
    fn support_required_checked_corpus_math_keeps_sites_while_all_unobserved_contexts_refuse() {
        use ftoo_manifest::corpus::{SlotRun, SlotStyle};
        let graph = ftoo_manifest::seed().unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let catalogue = ftoo_manifest::notation(&book).unwrap();
        let notation = crate::notation::prepare_notation(&catalogue).unwrap();
        let block = super::super::input::site("units/corpus/fixture.toml")
            .child("unit")
            .child("blocks")
            .child("0");
        let first = slot_inline_checked(
            "c_1",
            block.child("runs").child("0").child("source"),
            block.child("runs").child("0"),
            "corpus_math_0".into(),
            &notation,
            OWNER,
        )
        .unwrap();
        let second = slot_inline_checked(
            "c_1",
            block.child("runs").child("2").child("source"),
            block.child("runs").child("2"),
            "corpus_math_2".into(),
            &notation,
            OWNER,
        )
        .unwrap();
        let (
            Inline::Math {
                key: first_key,
                site: first_site,
                markdown: first_body,
                ..
            },
            Inline::Math {
                key: second_key,
                site: second_site,
                markdown: second_body,
                ..
            },
        ) = (&first, &second)
        else {
            panic!("checked corpus math")
        };
        assert_eq!(first_body, second_body);
        assert_ne!(first_key, second_key);
        assert_ne!(first_site, second_site);
        checked_semantic_parents(&block, &notation);
        for context in [
            SlotInlineContext::Paragraph,
            SlotInlineContext::ContainerBody,
            SlotInlineContext::Note,
            SlotInlineContext::ListItem,
            SlotInlineContext::Heading,
        ] {
            let Err(error) = slot_inline(
                &[SlotRun::Math {
                    source: "c_1".into(),
                }],
                &block,
                None,
                Some(&notation),
                context,
                OWNER,
            ) else {
                panic!("unobserved context must refuse")
            };
            assert!(format!("{error:?}").contains(&format!("{context:?}")));
        }
        let styled = [SlotRun::Style {
            kind: SlotStyle::Emphasis,
            children: vec![SlotRun::Math {
                source: "c_1".into(),
            }],
        }];
        let Err(error) = slot_inline(
            &styled,
            &block,
            None,
            Some(&notation),
            SlotInlineContext::Paragraph,
            OWNER,
        ) else {
            panic!("styled math must refuse")
        };
        assert!(format!("{error:?}").contains("styled mathematics"));
    }

    #[test]
    fn list_item_refuses_the_observed_paragraph_operand() {
        use ftoo_manifest::corpus::{SlotRun, SlotStyle};
        let block = super::super::input::site("units/corpus/fixture.toml");
        let styled = [SlotRun::Style {
            kind: SlotStyle::Emphasis,
            children: vec![
                SlotRun::Math { source: "i".into() },
                SlotRun::Text("'s".into()),
            ],
        }];
        let result = slot_inline(
            &styled,
            &block,
            None,
            None,
            SlotInlineContext::ListItem,
            OWNER,
        );
        let Err(error) = result else {
            panic!("list item must refuse the paragraph operand")
        };
        assert!(format!("{error:?}").contains("styled mathematics"));
    }

    #[test]
    fn recovered_math_has_empty_prose_contribution() {
        let runs = vec![
            Recovered::Text("A ".into()),
            Recovered::Math("x+1".into()),
            Recovered::Text(" follows.".into()),
        ];
        assert_eq!(slot_recovered_text(&runs).as_deref(), Some("A  follows."));
    }

    #[test]
    fn result_and_list_children_refuse_unresolved_references_at_the_run() {
        use ftoo_manifest::corpus::{SlotRun, SlotStyle};
        let base = super::super::input::site("units/corpus/fixture.toml")
            .child("unit")
            .child("blocks")
            .child("0");
        let reference = SlotRun::Reference {
            command: "\\zcref".into(),
            key: "r:fixture".into(),
        };
        for (site, runs, mut expected_site) in [
            (
                base.child("children").child("0"),
                vec![reference.clone()],
                base.child("children").child("0").child("runs").child("0"),
            ),
            (
                base.child("items").child("0"),
                vec![SlotRun::Style {
                    kind: SlotStyle::Emphasis,
                    children: vec![reference],
                }],
                base.child("items")
                    .child("0")
                    .child("runs")
                    .child("0")
                    .child("children")
                    .child("runs")
                    .child("0"),
            ),
        ] {
            let mut planned =
                slot_inline(&runs, &site, None, None, SlotInlineContext::ListItem, OWNER).unwrap();
            let (_, refused) =
                bind_see(&mut planned, &BTreeMap::new(), &BTreeMap::new()).unwrap_err();
            expected_site.occurrence = Some(0);
            assert_eq!(refused, expected_site);
        }
    }

    #[test]
    fn resolved_child_reference_keeps_nested_site() {
        let expected_site = super::super::input::site("units/corpus/fixture.toml")
            .child("blocks")
            .child("0")
            .child("items")
            .child("2")
            .child("children")
            .child("1")
            .child("runs")
            .child("0");
        let label = "r:fixture".to_owned();
        let mut planned = vec![Inline::See {
            label: label.clone(),
            source_command: Some("\\zcref".into()),
            locator: String::new(),
            owner: String::new(),
            language: String::new(),
            fragment: String::new(),
            site: expected_site.clone(),
        }];
        let links = BTreeMap::from([(
            label,
            (
                "Thm. 1".into(),
                "paper-pilot".into(),
                "en".into(),
                "fixture".into(),
            ),
        )]);
        bind_see(&mut planned, &links, &BTreeMap::new()).unwrap();
        let mut leaves = Vec::new();
        flatten_runs(&planned, &mut leaves);
        assert!(leaves.iter().any(|run| matches!(run, Inline::See { site, fragment, .. } if *site == expected_site && fragment == "fixture")));
    }

    #[test]
    fn documentary_markdown_recovers_its_checked_source_key() {
        assert_eq!(
            recover_markdown(
                "g:knock<!-- documentary g:knock -->",
                std::iter::once("g:knock"),
            ),
            Some(vec![Recovered::DocumentaryTag {
                handle: "g:knock".into(),
                key: "g:knock".into(),
            }])
        );
    }

    #[test]
    fn corpus_paper_alias_keeps_source_key_and_checked_printed_spelling() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let lookup = super::super::registry::CheckedPaperLookup::check(&root).unwrap();
        let source = [ftoo_manifest::corpus::SlotRun::PaperTag {
            command: r"\ftag".into(),
            star: false,
            key: "dyn:exact".into(),
        }];
        let runs = slot_inline(
            &source,
            &super::super::input::site("units/corpus/fixture.toml"),
            Some(&lookup),
            None,
            SlotInlineContext::Paragraph,
            OWNER,
        )
        .unwrap();
        let [
            Inline::PaperTag {
                value,
                source_command,
                star,
                site,
                ..
            },
        ] = runs.as_slice()
        else {
            panic!("checked alias must retain its paper tag run")
        };
        assert_eq!(value.key, "dyn:exact");
        assert_eq!(value.spelling, "dyn:stat");
        assert_eq!(source_command.as_deref(), Some(r"\ftag"));
        assert!(!*star);
        assert_eq!(site.occurrence, Some(0));
        let unavailable = [ftoo_manifest::corpus::SlotRun::PaperTag {
            command: r"\ftag".into(),
            star: false,
            key: "g:knock".into(),
        }];
        let documentary = slot_inline(
            &unavailable,
            &super::super::input::site("units/corpus/fixture.toml"),
            Some(&lookup),
            None,
            SlotInlineContext::Paragraph,
            OWNER,
        )
        .unwrap();
        let [Inline::DocumentaryPaperTag { value, .. }] = documentary.as_slice() else {
            panic!("reviewed documentary tag must retain its separate checked domain")
        };
        assert_eq!(value.key, "g:knock");
        assert_eq!(value.spelling, "g:knock");
        let unflagged = [ftoo_manifest::corpus::SlotRun::PaperTag {
            command: r"\ftag".into(),
            star: false,
            key: "eq:dyn:flow".into(),
        }];
        let Err(error) = slot_inline(
            &unflagged,
            &super::super::input::site("units/corpus/fixture.toml"),
            Some(&lookup),
            None,
            SlotInlineContext::Paragraph,
            OWNER,
        ) else {
            panic!("an unflagged documentary tag must remain unavailable")
        };
        assert!(format!("{error:?}").contains("available checked paper reference tag"));
    }

    #[test]
    fn identity_literals_require_exact_escaping() {
        for (raw, escaped) in [
            ("_", r"\_"),
            ("#", r"\#"),
            ("$", r"\$"),
            ("&", r"\&"),
            ("^", r"\textasciicircum{}"),
            ("~", r"\textasciitilde{}"),
        ] {
            assert_eq!(recover_identity(raw), None);
            assert_eq!(recover_identity(escaped), Some(raw.into()));
            assert!(exact_literal(escaped, raw));
            assert!(!exact_literal(raw, raw));
        }
        assert!(exact_literal("Coverage text.", "Coverage text."));
        for encoded in [
            r"Coverage\space{}text.",
            "Coverage  text.",
            "Coverage\ntext.",
            r"Cover\allowbreak{}age text.",
        ] {
            assert!(!exact_literal(encoded, "Coverage text."));
        }
    }

    #[test]
    fn identity_boundaries_decode_exactly_and_refuse_extra_or_missing_breaks() {
        for (encoded, decoded) in [
            (
                r"a:\allowbreak{}b-\allowbreak{}c/\allowbreak{}d.\allowbreak{}e",
                "a:b-c/d.e",
            ),
            ("abcdefghijklmnopqrstuvwx", "abcdefghijklmnopqrstuvwx"),
            (
                r"a\allowbreak{}b\allowbreak{}c\allowbreak{}d\allowbreak{}e\allowbreak{}f\allowbreak{}g\allowbreak{}h\allowbreak{}i\allowbreak{}j\allowbreak{}k\allowbreak{}l\allowbreak{}m\allowbreak{}n\allowbreak{}o\allowbreak{}p\allowbreak{}q\allowbreak{}r\allowbreak{}s\allowbreak{}t\allowbreak{}u\allowbreak{}v\allowbreak{}w\allowbreak{}x\allowbreak{}λ",
                "abcdefghijklmnopqrstuvwxλ",
            ),
        ] {
            assert_eq!(recover_identity(encoded), Some(decoded.into()));
            assert_eq!(
                recover_identity(&format!("{encoded}\\allowbreak{{}}")),
                None
            );
            if encoded.contains(r"\allowbreak{}") {
                assert_eq!(
                    recover_identity(&encoded.replacen(r"\allowbreak{}", "", 1)),
                    None
                );
            }
            assert_eq!(recover_identity(encoded), Some(decoded.into()));
        }
    }

    #[test]
    fn token_spaces_normalize_source_lines_and_observe_tex_line_states() {
        let site = UnitSite {
            file: "fixture.toml".into(),
            path: vec![],
            anchor: ftoo_manifest::SourceAnchor::WholeFile,
            decoded: None,
            occurrence: None,
        };
        let mut runs = vec![
            Inline::Text(" \n  before\t ".into()),
            Inline::Tag {
                handle: "c:1".into(),
                label: "def:fixture:one".into(),
                token: "u0-t0".into(),
                site,
            },
            Inline::Text("\n\t after  \n".into()),
        ];
        normalize(&mut runs);
        let mut emitted = String::new();
        super::super::latex::inline(&mut emitted, &runs);
        assert_eq!(
            emitted,
            "before \\FtdocTag{c:1}{u0-t0}% label def:fixture:one\n\\space{}after"
        );
        assert_eq!(
            recover_latex(&emitted),
            Some(vec![
                Recovered::Text("before ".into()),
                Recovered::Tag {
                    handle: "c:1".into(),
                    label: "def:fixture:one".into(),
                    token: Some("u0-t0".into())
                },
                Recovered::Text(" after".into())
            ])
        );
        for source in ["word next", "word\n  next", "  word\t \n  next"] {
            assert_eq!(
                recover_latex(source),
                Some(vec![Recovered::Text("word next".into())])
            );
        }
        assert_eq!(recover_latex("word\n\nnext"), None);
        assert_eq!(
            recover_latex(r"\space{}\space{}word"),
            Some(vec![Recovered::Text("  word".into())])
        );
    }
}
