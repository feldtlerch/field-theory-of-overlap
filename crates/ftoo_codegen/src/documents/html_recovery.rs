use super::{
    diagnostics::{AssemblyFault, DocumentError},
    failure,
    html::{Fonts, MathRun, Node},
    plan::{DocumentPlan, Inline, StyleKind},
};
use ftoo_manifest::{AssemblySite, AssemblyStage, RuleId};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::ops::Range;

const MAX_BYTES: usize = 16_777_216;
const MAX_NODES: usize = 100_000;
const MAX_DEPTH: usize = 64;

struct Parser<'a> {
    source: &'a str,
    at: usize,
    nodes: usize,
    library: bool,
}
impl Parser<'_> {
    fn consume(&mut self, expected: &str) -> bool {
        if self.source[self.at..].starts_with(expected) {
            self.at += expected.len();
            true
        } else {
            false
        }
    }

    fn token(&mut self, allowed: impl Fn(char) -> bool) -> Option<String> {
        let start = self.at;
        while let Some(character) = self.source[self.at..].chars().next() {
            if !allowed(character) {
                break;
            }
            self.at += character.len_utf8();
        }
        (self.at > start).then(|| self.source[start..self.at].into())
    }

    fn decode(&mut self, until: char) -> Option<String> {
        let mut result = String::new();
        loop {
            let character = self.source[self.at..].chars().next()?;
            if character == until {
                break;
            }
            if character == '&' {
                let rest = &self.source[self.at..];
                let (entity, value) = [
                    ("&amp;", '&'),
                    ("&lt;", '<'),
                    ("&gt;", '>'),
                    ("&quot;", '"'),
                    ("&#39;", '\''),
                    ("&#x27;", '\''),
                ]
                .into_iter()
                .find(|(entity, _)| {
                    rest.starts_with(entity) && (self.library || *entity != "&#x27;")
                })?;
                result.push(value);
                self.at += entity.len();
            } else {
                if matches!(character, '>' | '"' | '\'') {
                    return None;
                }
                result.push(character);
                self.at += character.len_utf8();
            }
        }
        Some(result)
    }

    fn element(&mut self, depth: usize) -> Option<Node> {
        if depth > MAX_DEPTH || self.nodes >= MAX_NODES || !self.consume("<") {
            return None;
        }
        self.nodes += 1;
        let name = self.token(|c| c.is_ascii_lowercase() || c.is_ascii_digit())?;
        let mut attributes = Vec::new();
        while self.consume(" ") {
            if self.library && self.source[self.at..].starts_with("/>") {
                break;
            }
            let key = self.token(|c| c.is_ascii_lowercase() || c == '-')?;
            if self.library {
                self.consume(" ");
            }
            if !self.consume("=\"") || attributes.iter().any(|(prior, _)| prior == &key) {
                return None;
            }
            let value = self.decode('"')?;
            if !self.consume("\"") {
                return None;
            }
            attributes.push((key, value));
        }
        let empty = self.library && self.consume("/>");
        if !empty && !self.consume(">") {
            return None;
        }
        let mut children = Vec::new();
        if empty {
        } else if name == "style" {
            let end = self.source[self.at..].find("</style>")? + self.at;
            let raw = &self.source[self.at..end];
            if raw.contains('<') || raw.contains('&') {
                return None;
            }
            children.push(Node::Text(raw.into()));
            self.at = end + "</style>".len();
        } else if name != "meta" {
            loop {
                if self.consume(&format!("</{name}>")) {
                    break;
                }
                if self.source[self.at..].starts_with('<') {
                    children.push(self.element(depth + 1)?);
                } else {
                    if self.nodes >= MAX_NODES {
                        return None;
                    }
                    self.nodes += 1;
                    children.push(Node::Text(self.decode('<')?));
                }
            }
        }
        Some(Node::Element {
            name,
            attributes,
            children,
        })
    }
}

pub(super) fn library_fragment(source: &str) -> Option<Node> {
    if source.len() > 262_144 {
        return None;
    }
    let mut parser = Parser {
        source,
        at: 0,
        nodes: 0,
        library: true,
    };
    let root = parser.element(0)?;
    (parser.at == source.len()).then_some(root)
}

pub(super) fn equation_math_fragment(fragment: &Node, source: &str) -> Option<Node> {
    let Node::Element {
        name,
        attributes,
        children,
    } = fragment
    else {
        return None;
    };
    if name != "span" || attributes != &[("class".into(), "katex".into())] {
        return None;
    }
    let [math] = children.as_slice() else {
        return None;
    };
    let Node::Element {
        name, attributes, ..
    } = math
    else {
        return None;
    };
    (name == "math"
        && attributes == &[("xmlns".into(), "http://www.w3.org/1998/Math/MathML".into())]
        && math_annotation(math) == Some(source))
    .then(|| math.clone())
}

// Exact mathematical source profiles are recorded at reg:documents:html-mathematics-observations.
pub(super) fn math_profile(fragment: &Node, expanded: &str) -> Option<Node> {
    fn node<'a>(value: &'a Node, name: &str, attrs: &[(&str, &str)]) -> Option<&'a [Node]> {
        let Node::Element {
            name: actual,
            attributes,
            children,
        } = value
        else {
            return None;
        };
        (actual == name
            && attributes
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .eq(attrs.iter().copied()))
        .then_some(children)
    }
    fn e(name: &str, attrs: &[(&str, &str)], children: Vec<Node>) -> Node {
        Node::Element {
            name: name.into(),
            attributes: attrs
                .iter()
                .map(|(k, v)| ((*k).into(), (*v).into()))
                .collect(),
            children,
        }
    }
    fn leaf(name: &str, attrs: &[(&str, &str)], value: &str) -> Node {
        e(name, attrs, vec![Node::Text(value.into())])
    }
    let sub = || {
        e(
            "msub",
            &[],
            vec![leaf("mi", &[], "c"), leaf("mn", &[], "1")],
        )
    };
    let expected = match expanded {
        "({\\underbrace{{c}_{1}}_{\\text{pending}}}={\\frac{1}{3}})" => e(
            "mrow",
            &[],
            vec![
                leaf("mo", &[("stretchy", "false")], "("),
                e(
                    "munder",
                    &[],
                    vec![
                        e(
                            "munder",
                            &[],
                            vec![sub(), leaf("mo", &[("stretchy", "true")], "⏟")],
                        ),
                        leaf("mtext", &[], "pending"),
                    ],
                ),
                leaf("mo", &[], "="),
                e(
                    "mfrac",
                    &[],
                    vec![leaf("mn", &[], "1"), leaf("mn", &[], "3")],
                ),
                leaf("mo", &[("stretchy", "false")], ")"),
            ],
        ),
        "{c}_{1}" => e("mrow", &[], vec![sub()]),
        "S" => e("mrow", &[], vec![leaf("mi", &[], "S")]),
        _ => return None,
    };
    let span = node(fragment, "span", &[("class", "katex")])?;
    let [math] = span else { return None };
    let semantics = node(
        math,
        "math",
        &[("xmlns", "http://www.w3.org/1998/Math/MathML")],
    )?;
    let [semantics] = semantics else { return None };
    let children = node(semantics, "semantics", &[])?;
    let [visible, annotation] = children else {
        return None;
    };
    if visible != &expected {
        return None;
    }
    let text = node(
        annotation,
        "annotation",
        &[("encoding", "application/x-tex")],
    )?;
    if !matches!(text, [Node::Text(value)] if value == expanded) {
        return None;
    }
    Some(math.clone())
}

fn observed_flow_math() -> Option<Node> {
    let page = include_str!("../../../../registry/html-mathematics/explainer-flow.html");
    let mut digest = String::new();
    for byte in Sha256::digest(page.as_bytes()) {
        write!(digest, "{byte:02x}").ok()?;
    }
    if digest != "1fb8faf3e405fef308d51357b905d967efa014e715d5201123755988d75869b3" {
        return None;
    }
    let start = page.find("<math ")?;
    let end = start + page[start..].find("</math>")? + "</math>".len();
    library_fragment(&page[start..end])
}

pub(super) fn admitted_flow_source(source: &str) -> bool {
    observed_flow_math()
        .and_then(|math| {
            math_annotation(&math).map(|annotation| annotation == format!("{source}."))
        })
        .unwrap_or(false)
}

pub(super) fn display_math_profile(fragment: &Node, source: &str) -> Option<Node> {
    let expected = observed_flow_math()?;
    if math_annotation(&expected)? != format!("{source}.") {
        return None;
    }
    let Node::Element {
        name,
        attributes,
        children,
    } = fragment
    else {
        return None;
    };
    if name != "span" || attributes != &[("class".into(), "katex".into())] {
        return None;
    }
    let [math] = children.as_slice() else {
        return None;
    };
    (math == &expected).then_some(math.clone())
}

fn mismatch(plan: &DocumentPlan, aspect: &str) -> DocumentError {
    failure(
        RuleId::M055,
        AssemblyStage::Emission,
        AssemblySite::Source(plan.coverage.site.clone()),
        AssemblyFault::UnknownToken {
            value: aspect.into(),
            expected: vec!["checked HTML plan realization".into()],
        },
    )
}

fn public_text(plan: &DocumentPlan, known: &[&str], value: &str) -> Result<(), DocumentError> {
    if !ftoo_manifest::reader_label_literals(value).is_empty()
        || known.iter().any(|label| value.contains(label))
    {
        return Err(mismatch(plan, "HTML reader label literal"));
    }
    Ok(())
}

fn public_run_text(
    plan: &DocumentPlan,
    known: &[&str],
    value: &str,
    paper: &[Range<usize>],
) -> Result<(), DocumentError> {
    let label_character = |c: char| c.is_alphanumeric() || matches!(c, ':' | '-' | '_');
    if paper.iter().any(|range| {
        range.start > range.end
            || range.end > value.len()
            || !value.is_char_boundary(range.start)
            || !value.is_char_boundary(range.end)
    }) {
        return Err(mismatch(plan, "HTML reader label literal"));
    }
    if ftoo_manifest::reader_label_literals(value)
        .iter()
        .any(|range| !paper.contains(range))
        || known.iter().any(|label| {
            value
                .match_indices(label)
                .any(|(start, _)| !paper.contains(&(start..start + label.len())))
        })
        || paper.iter().any(|range| {
            value[..range.start]
                .chars()
                .next_back()
                .is_some_and(label_character)
                || {
                    let after = &value[range.end..];
                    after.chars().next().is_some_and(label_character) && !after.starts_with(": ")
                }
        })
    {
        return Err(mismatch(plan, "HTML reader label literal"));
    }
    Ok(())
}

fn element<'a>(
    plan: &DocumentPlan,
    known: &[&str],
    node: &'a Node,
    name: &str,
    attrs: &[(&str, &str)],
    aspect: &str,
) -> Result<&'a [Node], DocumentError> {
    let Node::Element {
        name: actual_name,
        attributes,
        children,
    } = node
    else {
        return Err(mismatch(plan, aspect));
    };
    for (_, value) in attributes {
        public_text(plan, known, value)?;
    }
    if actual_name != name
        || attributes.len() != attrs.len()
        || attributes
            .iter()
            .zip(attrs)
            .any(|((key, value), (expected_key, expected_value))| {
                key != expected_key || value != expected_value
            })
    {
        return Err(mismatch(plan, aspect));
    }
    Ok(children)
}

fn text(
    plan: &DocumentPlan,
    known: &[&str],
    nodes: &[Node],
    expected: &str,
    aspect: &str,
) -> Result<(), DocumentError> {
    let [Node::Text(actual)] = nodes else {
        return Err(mismatch(plan, aspect));
    };
    public_text(plan, known, actual)?;
    if actual != expected {
        return Err(mismatch(plan, aspect));
    }
    Ok(())
}

fn flat(runs: &[Inline]) -> String {
    let mut result = String::new();
    for run in runs {
        match run {
            Inline::Text(value) | Inline::Mention { text: value, .. } => result.push_str(value),
            Inline::Tag { handle, .. } => result.push_str(handle),
            Inline::PaperTag {
                mint: Some(_),
                star: true,
                ..
            } => {}
            Inline::PaperTag { value, .. } => result.push_str(&value.spelling),
            Inline::DocumentaryPaperTag { value, .. } => result.push_str(&value.spelling),
            Inline::Citation { identity, .. } => result.push_str(&identity.handle),
            Inline::See {
                locator,
                source_command,
                ..
            } => {
                if source_command.as_deref() != Some(r"\zcref") {
                    result.push_str("→ ");
                }
                result.push_str(locator);
            }
            Inline::Styled { children, .. } => result.push_str(&flat(children)),
            Inline::Math { .. } | Inline::BibliographyCitation { .. } | Inline::Virtue { .. } => {
                unreachable!("unrealizable heading refused before recovery")
            }
        }
    }
    result
}

fn bibliography_citation(
    plan: &DocumentPlan,
    known: &[&str],
    node: &Node,
    kind: ftoo_manifest::BibliographyCitationKind,
    entries: &[super::bibliography::Entry],
    label: &str,
) -> Result<(), DocumentError> {
    let parenthetical = kind == ftoo_manifest::BibliographyCitationKind::Parenthetical;
    let children = element(
        plan,
        known,
        node,
        "span",
        &[(
            "data-kind",
            if parenthetical {
                "parenthetical"
            } else {
                "textual"
            },
        )],
        "HTML bibliography citation kind",
    )?;
    let expected_nodes = if entries.is_empty() {
        usize::from(parenthetical)
    } else {
        2 * entries.len() - 1 + 2 * usize::from(parenthetical)
    };
    if children.len() != expected_nodes {
        return Err(mismatch(plan, "HTML bibliography citation link inventory"));
    }
    if label != super::bibliography::citation_label(kind, entries) {
        return Err(mismatch(plan, "HTML bibliography citation planned label"));
    }
    let mut at = 0;
    if parenthetical {
        let node = children
            .get(at)
            .ok_or_else(|| mismatch(plan, "HTML bibliography citation link inventory"))?;
        text(
            plan,
            known,
            std::slice::from_ref(node),
            "(",
            "HTML bibliography citation punctuation",
        )?;
        at += 1;
    }
    for (index, entry) in entries.iter().enumerate() {
        if index != 0 {
            let node = children
                .get(at)
                .ok_or_else(|| mismatch(plan, "HTML bibliography citation link inventory"))?;
            text(
                plan,
                known,
                std::slice::from_ref(node),
                "; ",
                "HTML bibliography citation punctuation",
            )?;
            at += 1;
        }
        let node = children
            .get(at)
            .ok_or_else(|| mismatch(plan, "HTML bibliography citation link inventory"))?;
        let href = format!("#{}", entry.anchor);
        let link = element(
            plan,
            known,
            node,
            "a",
            &[("href", &href)],
            "HTML bibliography citation destination",
        )?;
        text(
            plan,
            known,
            link,
            &super::bibliography::screen_citation_piece(kind, entry),
            "HTML bibliography citation label",
        )?;
        at += 1;
    }
    if parenthetical {
        let node = children
            .get(at)
            .ok_or_else(|| mismatch(plan, "HTML bibliography citation link inventory"))?;
        text(
            plan,
            known,
            std::slice::from_ref(node),
            ")",
            "HTML bibliography citation punctuation",
        )?;
        at += 1;
    }
    if at != children.len() {
        return Err(mismatch(plan, "HTML bibliography citation link inventory"));
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Each inline kind has its own recovery comparison.
fn runs(
    plan: &DocumentPlan,
    known: &[&str],
    source: &[Inline],
    actual: &[Node],
    inside_style: bool,
    block: usize,
    prepared: &[MathRun],
) -> Result<(), DocumentError> {
    let mut at = 0;
    let mut math_at = 0;
    let mut pending = String::new();
    let mut paper = Vec::new();
    let flush = |pending: &mut String,
                 paper: &mut Vec<Range<usize>>,
                 at: &mut usize|
     -> Result<(), DocumentError> {
        if !pending.is_empty() {
            let Some(Node::Text(value)) = actual.get(*at) else {
                return Err(mismatch(
                    plan,
                    if inside_style {
                        "HTML style boundary"
                    } else {
                        "HTML inline text or identity"
                    },
                ));
            };
            public_run_text(plan, known, value, paper)?;
            if value != pending {
                return Err(mismatch(
                    plan,
                    if inside_style {
                        "HTML style boundary"
                    } else {
                        "HTML inline text or identity"
                    },
                ));
            }
            pending.clear();
            paper.clear();
            *at += 1;
        }
        Ok(())
    };
    for (run_index, run) in source.iter().enumerate() {
        match run {
            Inline::Text(value) => {
                pending.push_str(value);
            }
            Inline::Tag { handle, .. } => {
                pending.push_str(handle);
            }
            Inline::PaperTag {
                value,
                mint: Some(_),
                star: true,
                ..
            } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let node = actual
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML invisible handle"))?;
                let anchor = super::plan::invisible_handle_anchor(&value.key);
                if !element(
                    plan,
                    known,
                    node,
                    "a",
                    &[("id", &anchor)],
                    "HTML invisible handle",
                )?
                .is_empty()
                {
                    return Err(mismatch(plan, "HTML invisible handle"));
                }
                at += 1;
            }
            Inline::PaperTag { value, .. } => {
                let start = pending.len();
                pending.push_str(&value.spelling);
                if value.key == value.spelling {
                    paper.push(start..pending.len());
                }
            }
            Inline::DocumentaryPaperTag { value, .. } => {
                let start = pending.len();
                pending.push_str(&value.spelling);
                if value.key == value.spelling {
                    paper.push(start..pending.len());
                }
            }
            Inline::Citation { identity, .. } => {
                pending.push_str(&identity.handle);
            }
            Inline::Mention { text: value, .. } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let node = actual
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML mention boundary"))?;
                let children = element(plan, known, node, "code", &[], "HTML mention boundary")?;
                text(plan, known, children, value, "HTML mention text")?;
                at += 1;
            }
            Inline::Styled { kind, children, .. } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let node = actual
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML style boundary"))?;
                let (name, attrs): (&str, &[(&str, &str)]) = match kind {
                    StyleKind::Emphasis => ("em", &[]),
                    StyleKind::Strong => ("strong", &[]),
                    StyleKind::Smallcaps => ("span", &[("style", "font-variant:small-caps")]),
                    StyleKind::Regular => {
                        ("span", &[("style", "font-weight:normal;font-style:normal")])
                    }
                };
                let actual_children =
                    element(plan, known, node, name, attrs, "HTML style boundary")?;
                runs(plan, known, children, actual_children, true, block, &[])?;
                at += 1;
            }
            Inline::Math { markdown, site, .. } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let expected = prepared
                    .iter()
                    .filter(|item| item.block == block)
                    .nth(math_at)
                    .ok_or_else(|| math_mismatch(site, "HTML mathematical occurrence"))?;
                math_at += 1;
                if expected.run != run_index || expected.source != *markdown {
                    return Err(math_mismatch(site, "HTML mathematical source occurrence"));
                }
                let node = actual
                    .get(at)
                    .ok_or_else(|| math_mismatch(site, "HTML mathematical inventory"))?;
                math_text(plan, known, site, node)?;
                let annotation = math_annotation(node)
                    .ok_or_else(|| math_mismatch(site, "HTML mathematical annotation"))?;
                if annotation != markdown {
                    return Err(math_mismatch(site, "HTML mathematical annotation"));
                }
                if node != &expected.node {
                    return Err(math_mismatch(site, "HTML mathematical presentation"));
                }
                at += 1;
            }
            Inline::BibliographyCitation {
                kind,
                entries,
                label,
                ..
            } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let node = actual
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML bibliography citation position"))?;
                bibliography_citation(plan, known, node, *kind, entries, label)?;
                at += 1;
            }
            Inline::Virtue {
                word,
                owner,
                language,
                fragment,
                ..
            } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let node = actual
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML virtue position"))?;
                let href = super::html::destination(super::html::Destination::Virtue {
                    owner,
                    language,
                    fragment,
                });
                let linked = element(
                    plan,
                    known,
                    node,
                    "a",
                    &[("href", &href)],
                    "HTML virtue link",
                )?;
                let bold = linked
                    .first()
                    .ok_or_else(|| mismatch(plan, "HTML virtue strong"))?;
                let bold = element(plan, known, bold, "strong", &[], "HTML virtue strong")?;
                let italic = bold
                    .first()
                    .ok_or_else(|| mismatch(plan, "HTML virtue emphasis"))?;
                let italic = element(plan, known, italic, "em", &[], "HTML virtue emphasis")?;
                text(plan, known, italic, word, "HTML virtue word")?;
                if linked.len() != 1 || bold.len() != 1 {
                    return Err(mismatch(plan, "HTML virtue nesting"));
                }
                at += 1;
            }
            Inline::See {
                label: _,
                source_command: Some(command),
                locator,
                owner,
                language,
                fragment,
                ..
            } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let node = actual
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML reference position"))?;
                let href = super::html::destination(super::html::Destination::Virtue {
                    owner,
                    language,
                    fragment,
                });
                let children = element(
                    plan,
                    known,
                    node,
                    "a",
                    &[("href", &href)],
                    "HTML reference link",
                )?;
                let visible = if command == "\\see" {
                    format!("→ {locator}")
                } else {
                    locator.clone()
                };
                text(plan, known, children, &visible, "HTML reference text")?;
                at += 1;
            }
            Inline::See { .. } => unreachable!("unrealizable block withheld before recovery"),
        }
    }
    flush(&mut pending, &mut paper, &mut at)?;
    if at != actual.len() {
        return Err(mismatch(plan, "HTML inline boundary"));
    }
    Ok(())
}

fn math_mismatch(site: &ftoo_manifest::UnitSite, aspect: &str) -> DocumentError {
    failure(
        RuleId::M055,
        AssemblyStage::Emission,
        AssemblySite::Source(site.clone()),
        AssemblyFault::UnknownToken {
            value: aspect.into(),
            expected: vec!["checked mathematical occurrence".into()],
        },
    )
}
fn math_text(
    plan: &DocumentPlan,
    known: &[&str],
    site: &ftoo_manifest::UnitSite,
    node: &Node,
) -> Result<(), DocumentError> {
    match node {
        Node::Text(value) => public_text(plan, known, value)
            .map_err(|_| math_mismatch(site, "HTML reader label literal")),
        Node::Element {
            attributes,
            children,
            ..
        } => {
            for (_, value) in attributes {
                public_text(plan, known, value)
                    .map_err(|_| math_mismatch(site, "HTML reader label literal"))?;
            }
            for child in children {
                math_text(plan, known, site, child)?;
            }
            Ok(())
        }
    }
}
pub(super) fn math_annotation(node: &Node) -> Option<&str> {
    let Node::Element { children: math, .. } = node else {
        return None;
    };
    let [
        Node::Element {
            children: semantics,
            ..
        },
    ] = math.as_slice()
    else {
        return None;
    };
    let [
        _,
        Node::Element {
            children: annotation,
            ..
        },
    ] = semantics.as_slice()
    else {
        return None;
    };
    let [Node::Text(value)] = annotation.as_slice() else {
        return None;
    };
    Some(value)
}

fn base64_value(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn decode_font(source: &str) -> Option<Vec<u8>> {
    let bytes = source.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let mut output = Vec::with_capacity(bytes.len() / 4 * 3);
    for (index, group) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let final_group = index + 1 == bytes.len() / 4;
        let padding = group.iter().rev().take_while(|&&c| c == b'=').count();
        if padding > 2 || (!final_group && padding > 0) {
            return None;
        }
        let mut value = 0_u32;
        for &c in group {
            value = (value << 6) | u32::from(if c == b'=' { 0 } else { base64_value(c)? });
        }
        output.push(u8::try_from((value >> 16) & 255).ok()?);
        if padding < 2 {
            output.push(u8::try_from((value >> 8) & 255).ok()?);
        }
        if padding == 0 {
            output.push(u8::try_from(value & 255).ok()?);
        }
    }
    Some(output)
}

fn stylesheet(plan: &DocumentPlan, fonts: &Fonts, nodes: &[Node]) -> Result<(), DocumentError> {
    let [Node::Text(raw)] = nodes else {
        return Err(mismatch(plan, "HTML stylesheet raw text"));
    };
    let mut lines = raw.lines();
    for (face, bytes) in &fonts.0 {
        let line = lines
            .next()
            .ok_or_else(|| mismatch(plan, "HTML font inventory"))?;
        let prefix = format!(
            "@font-face{{font-family:'{}';src:url(data:font/otf;base64,",
            face.family
        );
        let suffix = format!(
            ");font-weight:{};font-style:{}}}",
            face.weight,
            if face.italic { "italic" } else { "normal" }
        );
        let encoded = line
            .strip_prefix(&prefix)
            .and_then(|tail| tail.strip_suffix(&suffix))
            .ok_or_else(|| mismatch(plan, "HTML font family or face declaration"))?;
        let decoded = decode_font(encoded).ok_or_else(|| mismatch(plan, "HTML font data"))?;
        if &decoded != bytes {
            return Err(mismatch(plan, "HTML font byte identity"));
        }
    }
    let mut layout = String::from(
        "body{font-family:'Pagella',serif;max-width:46rem;margin:auto;padding:0 1rem;line-height:1.5}h1{font-weight:700}a:focus-visible,summary:focus-visible{outline:3px solid #a34500;outline-offset:3px}.refrain{text-align:center;font-style:italic}.attribution{text-align:right;font-size:smaller}.gap{color:#444}",
    );
    if plan.blocks.iter().any(|block| block.econ.is_some()) {
        layout.push_str(
            ".econ{background:#f7f6f3;padding:1rem;margin:1rem 0}.econ footer{text-align:right}",
        );
    }
    layout.push_str(
        ".licenses pre{white-space:pre-wrap;overflow-wrap:anywhere;font-family:'Pagella',serif}",
    );
    if lines.next() != Some(layout.as_str()) {
        return Err(mismatch(plan, "HTML stylesheet layout and fallback"));
    }
    let mono = fonts.0.iter().any(|(face, _)| face.family == "Inconsolata");
    if mono
        && lines.next()
            != Some("code{font-family:'Inconsolata',monospace;font-weight:400;font-style:normal}")
    {
        return Err(mismatch(plan, "HTML monospace face"));
    }
    let math = fonts.0.iter().any(|(face, _)| face.is_math());
    if math
        && lines.next()
            != Some(
                "math{font-family:'Pagella Math';font-weight:400;font-style:normal}math mtext{font-family:'Pagella',serif}",
            )
    {
        return Err(mismatch(plan, "HTML mathematical face"));
    }
    if plan.blocks.iter().any(super::html::realizable_equation)
        && lines.next()
            != Some(
                ".equation{max-width:100%;min-width:0;overflow-x:auto}.equation:focus-visible{outline:3px solid #a34500;outline-offset:3px}",
            )
    {
        return Err(mismatch(plan, "HTML equation layout and focus"));
    }
    if lines.next().is_some() {
        return Err(mismatch(plan, "HTML stylesheet inventory"));
    }
    Ok(())
}

fn check_faces(plan: &DocumentPlan, fonts: &Fonts) -> Result<(), DocumentError> {
    fn visit(runs: &[Inline], bold: bool, italic: bool, used: &mut BTreeSet<&'static str>) {
        for run in runs {
            match run {
                Inline::Styled { kind, children, .. } => {
                    let (bold, italic) = match kind {
                        StyleKind::Emphasis => (bold, true),
                        StyleKind::Strong => (true, italic),
                        StyleKind::Smallcaps => (bold, italic),
                        StyleKind::Regular => (false, false),
                    };
                    used.insert(match (bold, italic) {
                        (false, false) => "texgyrepagella-regular.otf",
                        (false, true) => "texgyrepagella-italic.otf",
                        (true, false) => "texgyrepagella-bold.otf",
                        (true, true) => "texgyrepagella-bolditalic.otf",
                    });
                    visit(children, bold, italic, used);
                }
                Inline::Mention { .. } => {
                    used.insert("Inconsolatazi4-Regular.otf");
                }
                Inline::Math { .. } => {
                    used.insert("texgyrepagella-math.otf");
                }
                _ => {}
            }
        }
    }
    let mut used = BTreeSet::from(["texgyrepagella-regular.otf", "texgyrepagella-bold.otf"]);
    if plan.screen.as_ref().is_some_and(|screen| {
        plan.blocks.iter().enumerate().any(|(index, block)| {
            !block.paragraph
                && !block.equation
                && block.depth.is_none()
                && !screen.html_gaps.contains_key(&index)
        })
    }) {
        used.insert("texgyrepagella-italic.otf");
    }
    visit(&plan.coverage.runs, false, false, &mut used);
    for runs in &plan.coverage.audit {
        visit(runs, false, false, &mut used);
    }
    for (index, block) in plan.blocks.iter().enumerate() {
        if plan
            .screen
            .as_ref()
            .is_some_and(|screen| screen.html_gaps.contains_key(&index))
        {
            continue;
        }
        if super::equation::screen_admitted()
            && (matches!(block.plain, Some(super::plan::PlainBlock::Equation(_)))
                || block.result.as_ref().is_some_and(|result| {
                    result
                        .children
                        .iter()
                        .any(|child| matches!(child, super::equation::ResultChildPlan::Equation(_)))
                }))
        {
            used.insert("texgyrepagella-math.otf");
        }
        visit(
            &block.runs,
            block.depth.is_some(),
            !block.paragraph && block.depth.is_none(),
            &mut used,
        );
    }
    let actual: BTreeSet<_> = fonts.0.iter().map(|(face, _)| face.file).collect();
    if used != actual {
        return Err(mismatch(plan, "HTML font inventory"));
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Each block and gap retains a separate plan comparison.
fn check_main(
    plan: &DocumentPlan,
    known: &[&str],
    prepared: &[MathRun],
    nodes: &[Node],
) -> Result<(), DocumentError> {
    let screen = plan
        .screen
        .as_ref()
        .ok_or_else(|| mismatch(plan, "HTML screen plan"))?;
    let heading = nodes
        .first()
        .ok_or_else(|| mismatch(plan, "HTML heading"))?;
    let heading = element(
        plan,
        known,
        heading,
        "h1",
        &[("id", "content")],
        "HTML heading",
    )?;
    runs(
        plan,
        known,
        &plan.blocks[0].runs,
        heading,
        false,
        0,
        prepared,
    )?;
    let mut at = 1;
    for (index, block) in plan.blocks.iter().enumerate().skip(1) {
        if !screen.gaps[index - 1].message.is_empty() {
            let gap = nodes
                .get(at)
                .ok_or_else(|| mismatch(plan, "HTML gap inventory"))?;
            let gap = element(
                plan,
                known,
                gap,
                "p",
                &[("class", "gap")],
                "HTML gap boundary",
            )?;
            text(
                plan,
                known,
                gap,
                &screen.gaps[index - 1].message,
                "HTML gap sentence",
            )?;
            at += 1;
        }
        let body = nodes
            .get(at)
            .ok_or_else(|| mismatch(plan, "HTML block inventory"))?;
        if let Some(gap) = screen.html_gaps.get(&index) {
            let body = element(
                plan,
                known,
                body,
                "p",
                &[("class", "gap")],
                "HTML withheld block boundary",
            )?;
            text(
                plan,
                known,
                body,
                &gap.message,
                "HTML withheld block sentence",
            )?;
            at += 1;
            continue;
        }
        if let Some(depth) = block.depth {
            let fragment = super::plan::heading_fragment(plan, block)?;
            let heading = element(
                plan,
                known,
                body,
                &format!("h{depth}"),
                &[("id", &fragment)],
                "HTML corpus heading",
            )?;
            runs(plan, known, &block.runs, heading, false, index, prepared)?;
            at += 1;
            continue;
        }
        if let Some(plain) = &block.plain {
            match plain {
                super::plan::PlainBlock::Equation(eq) => {
                    let mut leaves = prepared.iter().filter(|item| {
                        item.block == index && item.run >= super::html::EQUATION_RUN_BASE
                    });
                    let expected = super::equation::render_html(eq, &mut leaves)
                        .ok_or_else(|| mismatch(plan, "HTML equation leaves"))?;
                    if body != &expected || leaves.next().is_some() {
                        return Err(mismatch(plan, "HTML equation structure"));
                    }
                }
                super::plan::PlainBlock::Refrain { .. } => {
                    let refrain = &screen.refrains[super::plan::refrain_index(&plan.blocks, index)
                        .ok_or_else(|| mismatch(plan, "HTML refrain position"))?];
                    let attrs = if refrain.quotation.is_some() {
                        vec![("class", "refrain")]
                    } else {
                        vec![("class", "refrain"), ("id", refrain.fragment.as_str())]
                    };
                    let content = element(plan, known, body, "p", &attrs, "HTML refrain")?;
                    if let Some(quotation) = &refrain.quotation {
                        let href = super::html::destination(super::html::Destination::Quotation(
                            quotation,
                        ));
                        let link = content
                            .first()
                            .ok_or_else(|| mismatch(plan, "HTML quotation link"))?;
                        let inside = element(
                            plan,
                            known,
                            link,
                            "a",
                            &[("href", &href)],
                            "HTML quotation link",
                        )?;
                        if content.len() != 1 {
                            return Err(mismatch(plan, "HTML quotation body"));
                        }
                        runs(plan, known, &block.runs, inside, false, index, prepared)?;
                    } else {
                        runs(plan, known, &block.runs, content, false, index, prepared)?;
                    }
                }
                super::plan::PlainBlock::Itemize { items } => {
                    let children = element(plan, known, body, "ul", &[], "HTML itemize")?;
                    if children.len() != items.len() {
                        return Err(mismatch(plan, "HTML itemize count"));
                    }
                    for (item, node) in items.iter().zip(children) {
                        let content = element(plan, known, node, "li", &[], "HTML itemize item")?;
                        runs(plan, known, item, content, false, index, prepared)?;
                    }
                }
            }
            at += 1;
            continue;
        }
        if let Some(result) = &block.result {
            let section = element(
                plan,
                known,
                body,
                "section",
                &[("class", "result"), ("id", &result.fragment)],
                "HTML result section",
            )?;
            let [header, children @ ..] = section else {
                return Err(mismatch(plan, "HTML result inventory"));
            };
            if children.len() != result.children.len() {
                return Err(mismatch(plan, "HTML result child count"));
            }
            let header = element(plan, known, header, "header", &[], "HTML result header")?;
            let [header] = header else {
                return Err(mismatch(plan, "HTML result header inventory"));
            };
            let header = element(plan, known, header, "p", &[], "HTML result heading")?;
            let [styled, key] = header else {
                return Err(mismatch(plan, "HTML result heading inventory"));
            };
            let style = if matches!(result.kind, ftoo_manifest::corpus::ResultKind::Definition) {
                "strong"
            } else {
                "em"
            };
            let styled = element(plan, known, styled, style, &[], "HTML result title")?;
            text(
                plan,
                known,
                styled,
                &format!(
                    "{} {} ({})",
                    result.kind_label(),
                    result.number,
                    result.title
                ),
                "HTML result title and number",
            )?;
            let expected = format!(
                " · {}{}",
                result.key,
                result
                    .grade
                    .map_or_else(String::new, |grade| format!(" {}", grade.name()))
            );
            let [Node::Text(actual)] = std::slice::from_ref(key) else {
                return Err(mismatch(plan, "HTML result key"));
            };
            let begin = expected.find(&result.key).expect("checked result key");
            public_run_text(
                plan,
                known,
                actual,
                std::slice::from_ref(&(begin..begin + result.key.len())),
            )?;
            if actual != &expected {
                return Err(mismatch(plan, "HTML result key and grade"));
            }
            let mut equation_leaves = prepared
                .iter()
                .filter(|item| item.block == index && item.run >= super::html::EQUATION_RUN_BASE);
            for (child, expected) in children.iter().zip(&result.children) {
                match expected {
                    super::equation::ResultChildPlan::Paragraph(runs_expected) => {
                        let child = element(plan, known, child, "p", &[], "HTML result child")?;
                        runs(plan, known, runs_expected, child, false, index, prepared)?;
                    }
                    super::equation::ResultChildPlan::Equation(eq) => {
                        let expected = super::equation::render_html(eq, &mut equation_leaves)
                            .ok_or_else(|| mismatch(plan, "HTML result equation leaves"))?;
                        if child != &expected {
                            return Err(mismatch(plan, "HTML result equation structure"));
                        }
                    }
                }
            }
            if equation_leaves.next().is_some() {
                return Err(mismatch(plan, "HTML result equation leaf inventory"));
            }
            at += 1;
            continue;
        }
        if let Some(econ) = &block.econ {
            let header_id = format!("{}-header", econ.fragment);
            let section = element(
                plan,
                known,
                body,
                "section",
                &[
                    ("class", "econ"),
                    ("id", &econ.fragment),
                    ("aria-labelledby", &header_id),
                ],
                "HTML econ section",
            )?;
            let [header, body, footer] = section else {
                return Err(mismatch(plan, "HTML econ inventory"));
            };
            let header = element(plan, known, header, "header", &[], "HTML econ header")?;
            let [header] = header else {
                return Err(mismatch(plan, "HTML econ header inventory"));
            };
            let header = element(
                plan,
                known,
                header,
                "p",
                &[("id", &header_id)],
                "HTML econ heading",
            )?;
            let [strong, reference] = header else {
                return Err(mismatch(plan, "HTML econ heading inventory"));
            };
            let strong = element(plan, known, strong, "strong", &[], "HTML econ title")?;
            text(
                plan,
                known,
                strong,
                &format!("Economics {}. {}", econ.number, econ.title),
                "HTML econ number and title",
            )?;
            let expected = format!(" (on {})", econ.reference);
            let [Node::Text(actual)] = std::slice::from_ref(reference) else {
                return Err(mismatch(plan, "HTML econ reference"));
            };
            let begin = expected.find(&econ.reference).expect("checked reference");
            public_run_text(
                plan,
                known,
                actual,
                std::slice::from_ref(&(begin..begin + econ.reference.len())),
            )?;
            if actual != &expected {
                return Err(mismatch(plan, "HTML econ reference"));
            }
            let body = element(plan, known, body, "p", &[], "HTML econ body")?;
            runs(plan, known, &block.runs, body, false, index, prepared)?;
            let footer = element(plan, known, footer, "footer", &[], "HTML econ footer")?;
            let [footer] = footer else {
                return Err(mismatch(plan, "HTML econ footer inventory"));
            };
            let footer = element(plan, known, footer, "p", &[], "HTML econ footer text")?;
            let expected = format!("{} · d:{}", econ.target, econ.departure);
            let [Node::Text(actual)] = footer else {
                return Err(mismatch(plan, "HTML econ footer text"));
            };
            let departure = format!("d:{}", econ.departure);
            let second = expected.find(&departure).expect("checked departure");
            public_run_text(
                plan,
                known,
                actual,
                &[0..econ.target.len(), second..second + departure.len()],
            )?;
            if actual != &expected {
                return Err(mismatch(plan, "HTML econ footer text"));
            }
            at += 1;
            continue;
        }
        if block.paragraph {
            let body = element(plan, known, body, "p", &[], "HTML paragraph boundary")?;
            runs(plan, known, &block.runs, body, false, index, prepared)?;
            at += 1;
            continue;
        }
        if block.equation {
            let Some(Inline::Math { site, .. }) = block.runs.first() else {
                return Err(mismatch(plan, "HTML equation plan"));
            };
            let Some((source, _)) = block.equation_pair() else {
                return Err(mismatch(plan, "HTML equation plan"));
            };
            let expected = prepared
                .iter()
                .find(|item| item.block == index && item.run == 0)
                .ok_or_else(|| math_mismatch(site, "HTML mathematical occurrence"))?;
            let contents = element(
                plan,
                known,
                body,
                "div",
                &[("class", "equation"), ("tabindex", "0")],
                "HTML equation boundary",
            )?;
            let [actual] = contents else {
                return Err(math_mismatch(site, "HTML mathematical inventory"));
            };
            math_text(plan, known, site, actual)?;
            if expected.source != source {
                return Err(math_mismatch(site, "HTML mathematical source occurrence"));
            }
            if math_annotation(actual) != Some(format!("{}.", expected.source).as_str()) {
                return Err(math_mismatch(site, "HTML mathematical annotation"));
            }
            if actual != &expected.node {
                return Err(math_mismatch(site, "HTML mathematical presentation"));
            }
            at += 1;
            continue;
        }
        let refrain_index = super::plan::refrain_index(&plan.blocks, index)
            .ok_or_else(|| mismatch(plan, "HTML refrain index"))?;
        let refrain = &screen.refrains[refrain_index];
        let attrs = if refrain.quotation.is_some() {
            vec![("class", "refrain")]
        } else {
            vec![("class", "refrain"), ("id", refrain.fragment.as_str())]
        };
        let body = element(plan, known, body, "p", &attrs, "HTML refrain fragment")?;
        runs(plan, known, &block.runs, body, false, index, prepared)?;
        at += 1;
        let attribution = nodes
            .get(at)
            .ok_or_else(|| mismatch(plan, "HTML attribution"))?;
        let attribution = element(
            plan,
            known,
            attribution,
            "p",
            &[("class", "attribution")],
            "HTML attribution boundary",
        )?;
        if let Some(quotation) = &refrain.quotation {
            let [link] = attribution else {
                return Err(mismatch(plan, "HTML quotation link"));
            };
            let href = format!(
                "../{}/{}.html#{}",
                quotation.owner_document, quotation.language, quotation.fragment
            );
            let link = element(
                plan,
                known,
                link,
                "a",
                &[("href", &href)],
                "HTML quotation href",
            )?;
            text(plan, known, link, &refrain.handle, "HTML quotation handle")?;
        } else {
            text(
                plan,
                known,
                attribution,
                &refrain.handle,
                "HTML refrain handle",
            )?;
        }
        at += 1;
    }
    let last = nodes
        .get(at)
        .ok_or_else(|| mismatch(plan, "HTML final gap"))?;
    let last = element(
        plan,
        known,
        last,
        "p",
        &[("class", "gap")],
        "HTML final gap",
    )?;
    text(
        plan,
        known,
        last,
        &screen
            .gaps
            .last()
            .ok_or_else(|| mismatch(plan, "HTML final gap plan"))?
            .message,
        "HTML final gap sentence",
    )?;
    at += 1;
    for section in &screen.end_matter {
        match section {
            super::plan::ScreenEndMatter::Unavailable(entries) => {
                let heading = nodes
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML unavailable-content heading position"))?;
                let heading = element(
                    plan,
                    known,
                    heading,
                    &format!("h{}", super::plan::end_matter_heading_depth(plan)),
                    &[("id", "references-to-unavailable-content")],
                    "HTML unavailable-content heading anchor",
                )?;
                text(
                    plan,
                    known,
                    heading,
                    "References to unavailable content",
                    "HTML unavailable-content heading text",
                )?;
                at += 1;
                for entry in entries {
                    let row = nodes.get(at).ok_or_else(|| {
                        mismatch(plan, "HTML unavailable-content entry inventory")
                    })?;
                    let row =
                        element(plan, known, row, "p", &[], "HTML unavailable-content entry")?;
                    let [anchor, copy] = row else {
                        return Err(mismatch(plan, "HTML unavailable-content entry shape"));
                    };
                    element(
                        plan,
                        known,
                        anchor,
                        "a",
                        &[("id", &entry.fragment)],
                        "HTML unavailable-content entry anchor",
                    )?;
                    text(
                        plan,
                        known,
                        std::slice::from_ref(copy),
                        &super::destinations::index_text(entry),
                        "HTML unavailable-content entry text",
                    )?;
                    at += 1;
                }
            }
            super::plan::ScreenEndMatter::References(entries) => {
                let heading = nodes
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML bibliography heading position"))?;
                let heading = element(
                    plan,
                    known,
                    heading,
                    &format!("h{}", super::plan::end_matter_heading_depth(plan)),
                    &[("id", "references")],
                    "HTML bibliography heading anchor",
                )?;
                text(
                    plan,
                    known,
                    heading,
                    "References",
                    "HTML bibliography heading text",
                )?;
                at += 1;
                for entry in entries {
                    let row = nodes
                        .get(at)
                        .ok_or_else(|| mismatch(plan, "HTML bibliography entry inventory"))?;
                    let row = element(
                        plan,
                        known,
                        row,
                        "p",
                        &[],
                        "HTML bibliography entry position",
                    )?;
                    let [anchor, content] = row else {
                        return Err(mismatch(plan, "HTML bibliography entry inventory"));
                    };
                    if !element(
                        plan,
                        known,
                        anchor,
                        "a",
                        &[("id", &entry.anchor)],
                        "HTML bibliography entry anchor",
                    )?
                    .is_empty()
                    {
                        return Err(mismatch(plan, "HTML bibliography entry anchor"));
                    }
                    text(
                        plan,
                        known,
                        std::slice::from_ref(content),
                        &super::bibliography::screen_text(entry),
                        "HTML bibliography entry text",
                    )?;
                    at += 1;
                }
            }
        }
    }
    if nodes.len() != at {
        return Err(mismatch(plan, "HTML end-matter inventory"));
    }
    Ok(())
}

fn check_licences(
    plan: &DocumentPlan,
    known: &[&str],
    fonts: &Fonts,
    node: &Node,
    label: &str,
) -> Result<(), DocumentError> {
    let nodes = element(
        plan,
        known,
        node,
        "details",
        &[("class", "licenses")],
        "HTML licence section",
    )?;
    let summary = nodes
        .first()
        .ok_or_else(|| mismatch(plan, "HTML licence heading"))?;
    let summary = element(plan, known, summary, "summary", &[], "HTML licence heading")?;
    text(plan, known, summary, label, "HTML licence heading")?;
    let mut files = vec![
        (
            "GUST-FONT-LICENSE.txt",
            include_str!("../../../../licenses/fonts/GUST-FONT-LICENSE.txt"),
        ),
        (
            "LPPL-1.3c.txt",
            include_str!("../../../../licenses/fonts/LPPL-1.3c.txt"),
        ),
        (
            "README-TeX-Gyre-Pagella.txt",
            include_str!("../../../../licenses/fonts/README-TeX-Gyre-Pagella.txt"),
        ),
        (
            "MANIFEST-TeX-Gyre-Pagella.txt",
            include_str!("../../../../licenses/fonts/MANIFEST-TeX-Gyre-Pagella.txt"),
        ),
    ];
    if fonts.0.iter().any(|(face, _)| face.family == "Inconsolata") {
        files.extend([
            (
                "OFL-1.1.txt",
                include_str!("../../../../licenses/fonts/OFL-1.1.txt"),
            ),
            (
                "OFL-Inconsolata.txt",
                include_str!("../../../../licenses/fonts/OFL-Inconsolata.txt"),
            ),
            (
                "Apache-2.0.txt",
                include_str!("../../../../licenses/fonts/Apache-2.0.txt"),
            ),
            (
                "README-Inconsolata.txt",
                include_str!("../../../../licenses/fonts/README-Inconsolata.txt"),
            ),
        ]);
    }
    if fonts.0.iter().any(|(face, _)| face.is_math()) {
        files.extend([
            (
                "README-TeX-Gyre-Math.txt",
                include_str!("../../../../licenses/fonts/README-TeX-Gyre-Math.txt"),
            ),
            (
                "README-TeX-Gyre-Pagella-Math.txt",
                include_str!("../../../../licenses/fonts/README-TeX-Gyre-Pagella-Math.txt"),
            ),
        ]);
    }
    files.extend(fonts.0.iter().map(|(face, _)| (face.file, face.notice)));
    if nodes.len() != files.len() + 1 {
        return Err(mismatch(plan, "HTML licence inventory"));
    }
    for (node, (file, expected)) in nodes[1..].iter().zip(files) {
        let children = element(
            plan,
            known,
            node,
            "pre",
            &[("data-file", file)],
            "HTML licence file",
        )?;
        if !matches!(children, [Node::Text(actual)] if actual == expected) {
            return Err(mismatch(plan, "HTML licence bytes"));
        }
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Independent document sections report separate mismatches.
pub(super) fn check(
    plan: &DocumentPlan,
    fonts: &Fonts,
    prepared: &[MathRun],
    known_labels: &[&str],
    source: &str,
) -> Result<(), DocumentError> {
    if source.len() > MAX_BYTES {
        return Err(mismatch(plan, "HTML byte limit"));
    }
    if let Some(raw) = source
        .split_once("<style>")
        .and_then(|(_, rest)| rest.split_once("</style>"))
        .map(|(raw, _)| raw)
        && (raw.contains('<') || raw.contains('&'))
    {
        return Err(mismatch(plan, "HTML stylesheet raw text"));
    }
    let mut parser = Parser {
        source,
        at: 0,
        nodes: 0,
        library: false,
    };
    if !parser.consume("<!doctype html>") {
        return Err(mismatch(plan, "HTML doctype"));
    }
    let actual = parser
        .element(0)
        .ok_or_else(|| mismatch(plan, "HTML syntax"))?;
    if parser.at != source.len() {
        return Err(mismatch(plan, "HTML trailing bytes"));
    }
    let root = element(
        plan,
        known_labels,
        &actual,
        "html",
        &[("lang", &plan.language)],
        "HTML language",
    )?;
    let [head, body] = root else {
        return Err(mismatch(plan, "HTML document structure"));
    };
    let head = element(plan, known_labels, head, "head", &[], "HTML head")?;
    let [meta, viewport, title, style] = head else {
        return Err(mismatch(plan, "HTML head inventory"));
    };
    if !element(
        plan,
        known_labels,
        meta,
        "meta",
        &[("charset", "utf-8")],
        "HTML charset",
    )?
    .is_empty()
    {
        return Err(mismatch(plan, "HTML charset"));
    }
    if !element(
        plan,
        known_labels,
        viewport,
        "meta",
        &[
            ("name", "viewport"),
            ("content", "width=device-width, initial-scale=1"),
        ],
        "HTML viewport",
    )?
    .is_empty()
    {
        return Err(mismatch(plan, "HTML viewport"));
    }
    let heading = &plan.blocks[0];
    let heading_text = flat(&heading.runs);
    let (contents_label, licences_label) = match plan.language.as_str() {
        "en" => ("Contents", "Font licences"),
        _ => return Err(mismatch(plan, "HTML screen labels")),
    };
    let title = element(plan, known_labels, title, "title", &[], "HTML title")?;
    text(plan, known_labels, title, &heading_text, "HTML title text")?;
    let style = element(
        plan,
        known_labels,
        style,
        "style",
        &[],
        "HTML stylesheet element",
    )?;
    check_faces(plan, fonts)?;
    stylesheet(plan, fonts, style)?;
    let body = element(plan, known_labels, body, "body", &[], "HTML body")?;
    let [coverage, nav, main, licences] = body else {
        return Err(mismatch(plan, "HTML body inventory"));
    };
    let coverage = element(
        plan,
        known_labels,
        coverage,
        "section",
        &[("id", "coverage")],
        "HTML coverage section",
    )?;
    if coverage.len() != plan.coverage.audit.len() + 2 {
        return Err(mismatch(plan, "HTML coverage inventory"));
    }
    let declaration = element(
        plan,
        known_labels,
        &coverage[0],
        "p",
        &[],
        "HTML coverage declaration",
    )?;
    text(
        plan,
        known_labels,
        declaration,
        &plan.coverage.declaration,
        "HTML coverage declaration",
    )?;
    let audit = std::iter::once(&plan.coverage.runs).chain(plan.coverage.audit.iter());
    for (index, source_runs) in audit.enumerate() {
        let paragraph = element(
            plan,
            known_labels,
            &coverage[index + 1],
            "p",
            &[],
            "HTML coverage paragraph",
        )?;
        runs(
            plan,
            known_labels,
            source_runs,
            paragraph,
            false,
            usize::MAX,
            &[],
        )?;
    }
    let nav = element(
        plan,
        known_labels,
        nav,
        "nav",
        &[("aria-label", contents_label)],
        "HTML navigation",
    )?;
    let [link] = nav else {
        return Err(mismatch(plan, "HTML navigation inventory"));
    };
    let link = element(
        plan,
        known_labels,
        link,
        "a",
        &[("href", "#content")],
        "HTML navigation href",
    )?;
    text(
        plan,
        known_labels,
        link,
        &heading_text,
        "HTML navigation title",
    )?;
    let main = element(plan, known_labels, main, "main", &[], "HTML main")?;
    check_main(plan, known_labels, prepared, main)?;
    check_licences(plan, known_labels, fonts, licences, licences_label)?;
    Ok(())
}

fn slot_node_text(node: &Node) -> Option<String> {
    match node {
        Node::Text(value) => Some(value.clone()),
        Node::Element {
            name,
            attributes,
            children,
        } if name == "a"
            && children.is_empty()
            && attributes.len() == 1
            && attributes[0].0 == "id"
            && attributes[0].1.starts_with("paper-mint-") =>
        {
            Some(String::new())
        }
        Node::Element {
            name,
            attributes,
            children,
        } if name == "a"
            && attributes.len() == 1
            && attributes[0].0 == "href"
            && attributes[0].1.starts_with("../")
            && attributes[0].1.contains(".html#")
            && matches!(children.as_slice(), [Node::Text(_)]) =>
        {
            let [Node::Text(value)] = children.as_slice() else {
                unreachable!()
            };
            Some(value.clone())
        }
        Node::Element {
            name,
            attributes,
            children,
        } if name == "a"
            && attributes.len() == 1
            && attributes[0].0 == "href"
            && attributes[0]
                .1
                .starts_with("../paper-pilot/en.html#refrain-") =>
        {
            let [Node::Text(value)] = children.as_slice() else {
                return None;
            };
            Some(value.clone())
        }
        Node::Element {
            name,
            attributes,
            children,
        } if name == "a" && attributes.len() == 1 && attributes[0].0 == "href" => {
            let [
                Node::Element {
                    name: strong,
                    attributes: strong_attributes,
                    children: strong_children,
                },
            ] = children.as_slice()
            else {
                return None;
            };
            let [
                Node::Element {
                    name: emphasis,
                    attributes: emphasis_attributes,
                    children: emphasis_children,
                },
            ] = strong_children.as_slice()
            else {
                return None;
            };
            let [Node::Text(word)] = emphasis_children.as_slice() else {
                return None;
            };
            (strong == "strong"
                && emphasis == "em"
                && strong_attributes.is_empty()
                && emphasis_attributes.is_empty()
                && attributes[0].1 == format!("../paper-pilot/en.html#virtue-{word}"))
            .then(|| word.clone())
        }
        Node::Element {
            name,
            attributes,
            children,
        } if matches!(
            name.as_str(),
            "strong" | "em" | "p" | "h1" | "h2" | "h3" | "li"
        ) || (name == "code" && attributes.is_empty()) =>
        {
            let mut text = String::new();
            for child in children {
                text.push_str(&slot_node_text(child)?);
            }
            Some(text)
        }
        Node::Element { .. } => None,
    }
}

fn slot_node_math_text(
    plan: &DocumentPlan,
    node: &Node,
    runs: &[Inline],
    prepared: &[super::html::MathRun],
    block_index: usize,
) -> Result<String, DocumentError> {
    if !runs.iter().any(|run| matches!(run, Inline::Math { .. })) {
        return slot_node_text(node).ok_or_else(|| mismatch(plan, "HTML corpus child text"));
    }
    let Node::Element { children, .. } = node else {
        return Err(mismatch(plan, "HTML corpus mathematical parent"));
    };
    if children.len() != runs.len() {
        return Err(mismatch(plan, "HTML corpus mathematical run count"));
    }
    let mut output = String::new();
    let mut ordinal = 0;
    for (run_index, (run, child)) in runs.iter().zip(children).enumerate() {
        if let Inline::Math { markdown, site, .. } = run {
            let expected = prepared
                .iter()
                .filter(|item| item.block == block_index)
                .nth(ordinal)
                .ok_or_else(|| math_mismatch(site, "HTML corpus mathematical occurrence"))?;
            ordinal += 1;
            if expected.run != run_index || expected.source != *markdown {
                return Err(math_mismatch(
                    site,
                    "HTML corpus mathematical source occurrence",
                ));
            }
            math_text(plan, &[], site, child)?;
            if math_annotation(child) != Some(markdown.as_str()) || child != &expected.node {
                return Err(math_mismatch(site, "HTML corpus mathematical presentation"));
            }
        } else {
            output.push_str(
                &slot_node_text(child).ok_or_else(|| mismatch(plan, "HTML corpus child text"))?,
            );
        }
    }
    Ok(output)
}

fn econ_slot_text(node: &Node) -> Option<String> {
    match node {
        Node::Text(value) => Some(value.clone()),
        Node::Element { name, children, .. }
            if matches!(name.as_str(), "p" | "span" | "a" | "em" | "strong") =>
        {
            let mut text = String::new();
            for child in children {
                text.push_str(&econ_slot_text(child)?);
            }
            Some(text)
        }
        Node::Element { .. } => None,
    }
}

#[cfg(test)]
pub(super) fn slot_html_text(
    plan: &DocumentPlan,
    slot: &ftoo_manifest::corpus::CheckedSlot,
    source: &str,
    prepared: &[super::html::MathRun],
) -> Result<String, DocumentError> {
    recover_slot(plan, slot, &parse_slots(plan, source)?, prepared)
}

pub(super) fn parse_slots(plan: &DocumentPlan, source: &str) -> Result<Vec<Node>, DocumentError> {
    let mut parser = Parser {
        source,
        at: 0,
        nodes: 0,
        library: false,
    };
    if !parser.consume("<!doctype html>") {
        return Err(mismatch(plan, "HTML corpus recovery"));
    }
    let root = parser
        .element(0)
        .ok_or_else(|| mismatch(plan, "HTML corpus recovery"))?;
    let Node::Element { children: root, .. } = root else {
        return Err(mismatch(plan, "HTML corpus recovery"));
    };
    Ok(root)
}

#[allow(clippy::too_many_lines)] // Slot recovery checks each admitted block form in source order.
pub(super) fn recover_slot(
    plan: &DocumentPlan,
    slot: &ftoo_manifest::corpus::CheckedSlot,
    root: &[Node],
    prepared: &[super::html::MathRun],
) -> Result<String, DocumentError> {
    let Some(Node::Element { children: body, .. }) = root.get(1) else {
        return Err(mismatch(plan, "HTML corpus recovery"));
    };
    let Some(Node::Element { children: main, .. }) = body.get(2) else {
        return Err(mismatch(plan, "HTML corpus recovery"));
    };
    if let Some(result) = plan.blocks.iter().find_map(|block| {
        (block.unit == slot.id())
            .then_some(block.result.as_ref())
            .flatten()
    }) {
        let section = main.iter().find(|node| matches!(node,
            Node::Element { name, attributes, .. }
                if name == "section" && attributes.iter().any(|(key, value)| key == "id" && value == &result.fragment)
        )).ok_or_else(|| mismatch(plan, "HTML corpus result"))?;
        let Node::Element { children, .. } = section else {
            return Err(mismatch(plan, "HTML corpus result"));
        };
        let Some(Node::Element {
            children: header, ..
        }) = children.first()
        else {
            return Err(mismatch(plan, "HTML corpus result header"));
        };
        let heading = header
            .first()
            .and_then(slot_node_text)
            .ok_or_else(|| mismatch(plan, "HTML corpus result header"))?;
        let expected_heading = format!(
            "{} {} ({}) · {}{}",
            result.kind_label(),
            result.number,
            result.title,
            result.key,
            result
                .grade
                .map_or_else(String::new, |grade| format!(" {}", grade.name()))
        );
        if heading != expected_heading || children.len() != result.children.len() + 1 {
            return Err(mismatch(plan, "HTML corpus result header"));
        }
        let mut parts = vec![
            result.kind_label().to_owned(),
            result.number.clone(),
            result.title.clone(),
            result.key.clone(),
        ];
        if let Some(grade) = result.grade {
            parts.push(grade.name().into());
        }
        let block_index = plan
            .blocks
            .iter()
            .position(|block| block.unit == slot.id() && block.result.is_some())
            .ok_or_else(|| mismatch(plan, "HTML corpus result plan"))?;
        let mut equation_leaves = prepared
            .iter()
            .filter(|item| item.block == block_index && item.run >= super::html::EQUATION_RUN_BASE);
        for (index, child) in children[1..].iter().enumerate() {
            parts.push(match &result.children[index] {
                super::equation::ResultChildPlan::Paragraph(runs) => {
                    slot_node_math_text(plan, child, runs, prepared, block_index)?
                }
                super::equation::ResultChildPlan::Equation(eq) => {
                    let expected = super::equation::render_html(eq, &mut equation_leaves)
                        .ok_or_else(|| mismatch(plan, "HTML corpus equation leaves"))?;
                    if child != &expected {
                        return Err(mismatch(plan, "HTML corpus equation structure"));
                    }
                    super::equation::render_latex(eq)
                }
            });
        }
        if equation_leaves.next().is_some() {
            return Err(mismatch(plan, "HTML corpus equation leaf inventory"));
        }
        return Ok(parts.join(" "));
    }
    if let [ftoo_manifest::corpus::SlotBlock::Use { unit, role }] = slot.blocks()
        && role == "econ"
    {
        let block = plan
            .blocks
            .iter()
            .find(|block| block.unit == *unit)
            .ok_or_else(|| mismatch(plan, "HTML corpus economics plan"))?;
        let econ = block
            .econ
            .as_ref()
            .ok_or_else(|| mismatch(plan, "HTML corpus economics plan"))?;
        let section = main.iter().find(|node| matches!(node, Node::Element { name, attributes, .. }
            if name == "section" && attributes.iter().any(|(key, value)| key == "id" && value == &econ.fragment)))
            .ok_or_else(|| mismatch(plan, "HTML corpus economics section"))?;
        let Node::Element { children, .. } = section else {
            return Err(mismatch(plan, "HTML corpus economics section"));
        };
        let body = children
            .get(1)
            .ok_or_else(|| mismatch(plan, "HTML corpus economics body"))?;
        let actual =
            econ_slot_text(body).ok_or_else(|| mismatch(plan, "HTML corpus economics body"))?;
        let mut expected = String::new();
        for run in &block.runs {
            match run {
                Inline::Text(value) => expected.push_str(value),
                Inline::BibliographyCitation { label, .. } => expected.push_str(label),
                _ => return Err(mismatch(plan, "HTML corpus economics body")),
            }
        }
        if actual != expected {
            return Err(mismatch(plan, "HTML corpus economics body"));
        }
        return Ok(format!(
            "Economics {}. {} (on {}) {} {} d:{}",
            econ.number, econ.title, econ.reference, actual, econ.target, econ.departure
        ));
    }
    if matches!(
        slot.blocks(),
        [ftoo_manifest::corpus::SlotBlock::Refrain { .. }
            | ftoo_manifest::corpus::SlotBlock::Itemize { .. }]
    ) {
        let start = slot_html_start(plan, slot, main, prepared)?;
        let node = main
            .get(start)
            .ok_or_else(|| mismatch(plan, "HTML corpus plain block"))?;
        return match node {
            Node::Element { name, children, .. } if name == "ul" => {
                let mut words = Vec::new();
                let block_index = plan
                    .blocks
                    .iter()
                    .position(|block| {
                        block.unit == slot.id()
                            && matches!(block.plain, Some(super::plan::PlainBlock::Itemize { .. }))
                    })
                    .ok_or_else(|| mismatch(plan, "HTML corpus list plan"))?;
                let Some(super::plan::PlainBlock::Itemize { items }) =
                    &plan.blocks[block_index].plain
                else {
                    return Err(mismatch(plan, "HTML corpus list plan"));
                };
                for (index, child) in children.iter().enumerate() {
                    words.push(slot_node_math_text(
                        plan,
                        child,
                        &items[index],
                        prepared,
                        block_index,
                    )?);
                }
                Ok(words.join(" "))
            }
            _ => slot_node_text(node).ok_or_else(|| mismatch(plan, "HTML corpus refrain")),
        };
    }
    let start = slot_html_start(plan, slot, main, prepared)?;
    let mut parts = Vec::new();
    let first_block = plan
        .blocks
        .iter()
        .position(|block| {
            block.unit == slot.id() || block.unit == format!("{}::paragraph:0", slot.id())
        })
        .ok_or_else(|| mismatch(plan, "HTML corpus planned first block"))?;
    for (offset, node) in main
        .get(start..start + slot.blocks().len())
        .ok_or_else(|| mismatch(plan, "HTML corpus children"))?
        .iter()
        .enumerate()
    {
        let block_index = first_block + offset;
        parts.push(
            if let Some(super::plan::PlainBlock::Equation(eq)) = &plan.blocks[block_index].plain {
                let mut leaves = prepared.iter().filter(|item| {
                    item.block == block_index && item.run >= super::html::EQUATION_RUN_BASE
                });
                let expected = super::equation::render_html(eq, &mut leaves)
                    .ok_or_else(|| mismatch(plan, "HTML corpus equation leaves"))?;
                if node != &expected || leaves.next().is_some() {
                    return Err(mismatch(plan, "HTML corpus equation structure"));
                }
                super::equation::render_latex(eq)
            } else {
                slot_node_math_text(
                    plan,
                    node,
                    &plan.blocks[block_index].runs,
                    prepared,
                    block_index,
                )?
            },
        );
    }
    Ok(parts.join(" "))
}

fn slot_html_start(
    plan: &DocumentPlan,
    slot: &ftoo_manifest::corpus::CheckedSlot,
    main: &[Node],
    prepared: &[super::html::MathRun],
) -> Result<usize, DocumentError> {
    if matches!(
        slot.blocks().first(),
        Some(ftoo_manifest::corpus::SlotBlock::Heading { .. })
    ) {
        let block = plan
            .blocks
            .iter()
            .find(|block| block.unit == slot.id())
            .ok_or_else(|| mismatch(plan, "HTML corpus heading plan"))?;
        let depth = block
            .depth
            .ok_or_else(|| mismatch(plan, "HTML corpus heading depth"))?;
        let fragment = super::plan::heading_fragment(plan, block)?;
        main.iter().position(|node| matches!(node,
            Node::Element { name, attributes, .. } if name == &format!("h{depth}") && attributes == &[("id".into(), fragment.clone())]
        )).ok_or_else(|| mismatch(plan, "HTML corpus heading"))
    } else {
        let plain_block = matches!(
            slot.blocks().first(),
            Some(
                ftoo_manifest::corpus::SlotBlock::Refrain { .. }
                    | ftoo_manifest::corpus::SlotBlock::Itemize { .. }
                    | ftoo_manifest::corpus::SlotBlock::Equation { .. }
            )
        );
        if !plain_block
            && !matches!(
                slot.blocks().first(),
                Some(ftoo_manifest::corpus::SlotBlock::Paragraph { .. })
            )
        {
            return Err(mismatch(plan, "HTML corpus first paragraph"));
        }
        let first = plan
            .blocks
            .iter()
            .position(|block| {
                block.unit
                    == if plain_block {
                        match &slot.blocks()[0] {
                            ftoo_manifest::corpus::SlotBlock::Refrain { unit, .. } => unit.clone(),
                            _ => slot.id().to_owned(),
                        }
                    } else {
                        format!("{}::paragraph:0", slot.id())
                    }
            })
            .ok_or_else(|| mismatch(plan, "HTML corpus paragraph position"))?;
        let screen = plan
            .screen
            .as_ref()
            .ok_or_else(|| mismatch(plan, "HTML corpus paragraph position"))?;
        let mut at = 1; // The document heading occupies the first main node.
        for index in 1..=first {
            at += usize::from(!screen.gaps[index - 1].message.is_empty());
            if index < first {
                at += super::html::screen_block_node_count(
                    &plan.blocks[index],
                    screen.html_gaps.contains_key(&index),
                );
            }
        }
        let Some(Node::Element { name, .. }) = main.get(at) else {
            return Err(mismatch(plan, "HTML corpus paragraph position"));
        };
        let equation = matches!(
            slot.blocks().first(),
            Some(ftoo_manifest::corpus::SlotBlock::Equation { .. })
        );
        let expected_element = if equation {
            "div"
        } else if matches!(
            slot.blocks().first(),
            Some(ftoo_manifest::corpus::SlotBlock::Itemize { .. })
        ) {
            "ul"
        } else {
            "p"
        };
        if name != expected_element {
            return Err(mismatch(plan, "HTML corpus paragraph position"));
        }
        let expected_runs = plan.blocks[first]
            .runs
            .iter()
            .filter(|run| !matches!(run, Inline::Math { .. }))
            .cloned()
            .collect::<Vec<_>>();
        let expected = flat(&expected_runs);
        if expected_element == "p"
            && slot_node_math_text(plan, &main[at], &plan.blocks[first].runs, prepared, first)?
                != expected
        {
            return Err(mismatch(plan, "HTML corpus paragraph position"));
        }
        Ok(at)
    }
}

#[cfg(test)]
mod corpus_alias_tests {
    use super::{Inline, flat};

    #[test]
    fn corpus_alias_position_uses_checked_printed_spelling() {
        let site = ftoo_manifest::PaperEvidenceSite {
            file: "documents/paper-build/paper-tags.tsv".into(),
            line: 1,
        };
        let run = Inline::PaperTag {
            value: ftoo_manifest::PaperTagValue {
                key: "dyn:exact".into(),
                spelling: "dyn:stat".into(),
                target: "dyn:stat".into(),
                target_kind: "paper".into(),
                lookup_site: site.clone(),
                alias_site: Some(site.clone()),
                declaration_sites: vec![site],
            },
            mint: None,
            source_command: Some("ftag".into()),
            star: false,
            site: super::super::input::site("corpus-alias.toml"),
        };
        assert_eq!(flat(&[run]), "dyn:stat");
    }
}

#[cfg(test)]
mod slot_text_tests {
    use super::*;

    fn element(name: &str, children: Vec<Node>) -> Node {
        Node::Element {
            name: name.into(),
            attributes: Vec::new(),
            children,
        }
    }

    #[test]
    fn checked_reference_and_virtue_links_contribute_slot_text() {
        let word = Node::Text("wonder".into());
        let virtue = Node::Element {
            name: "a".into(),
            attributes: vec![("href".into(), "../paper-pilot/en.html#virtue-wonder".into())],
            children: vec![element("strong", vec![element("em", vec![word.clone()])])],
        };
        assert_eq!(slot_node_text(&virtue), Some("wonder".into()));
        let wrong_target = Node::Element {
            name: "a".into(),
            attributes: vec![("href".into(), "../paper-pilot/en.html#virtue-beauty".into())],
            children: vec![element("strong", vec![element("em", vec![word.clone()])])],
        };
        assert_eq!(slot_node_text(&wrong_target), None);
        let reference = Node::Element {
            name: "a".into(),
            attributes: vec![(
                "href".into(),
                "../paper-pilot/en.html#the-three-tenses".into(),
            )],
            children: vec![Node::Text("§22.1".into())],
        };
        assert_eq!(slot_node_text(&reference), Some("§22.1".into()));
        let other = Node::Element {
            name: "a".into(),
            attributes: vec![("href".into(), "#other".into())],
            children: vec![word],
        };
        assert_eq!(slot_node_text(&other), None);
    }
}
