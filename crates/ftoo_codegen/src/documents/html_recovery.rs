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

#[cfg(test)]
pub(super) fn recover_candidate_display(
    source: &str,
    plan: &super::equation::EquationPlan,
    leaves: &[super::html::MathRun],
) -> bool {
    let mut prepared = leaves.iter();
    let Some(expected) = super::equation::render_html(plan, &mut prepared) else {
        return false;
    };
    let Some(recovered) = library_fragment(source) else {
        return false;
    };
    // Adjacent prose and parentheses coalesce into one DOM text node.
    let mut canonical = String::new();
    let mut observed = String::new();
    super::html::serialize(&expected, &mut canonical);
    super::html::serialize(&recovered, &mut observed);
    prepared.next().is_none() && observed == canonical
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

pub(super) fn observed_display_leaf(source: &str) -> Option<&'static Node> {
    static LEAVES: std::sync::OnceLock<Option<std::collections::BTreeMap<String, Node>>> =
        std::sync::OnceLock::new();
    LEAVES
        .get_or_init(|| {
            let page =
                include_str!("../../../../registry/html-mathematics/adr068-display-matrix.html");
            if Sha256::digest(page.as_bytes()).as_slice()
                != [
                    94, 144, 100, 39, 43, 140, 225, 251, 208, 186, 159, 50, 115, 101, 116, 7, 44,
                    227, 173, 125, 244, 156, 109, 242, 251, 132, 206, 155, 48, 148, 147, 124,
                ]
            {
                return None;
            }
            let mut leaves = std::collections::BTreeMap::new();
            let start = r#"<math xmlns="http://www.w3.org/1998/Math/MathML">"#;
            let corpus = include_str!(
                "../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en.html"
            );
            if Sha256::digest(corpus.as_bytes()).as_slice()
                != [
                    198, 74, 15, 130, 3, 120, 135, 242, 35, 249, 200, 43, 57, 250, 171, 144, 176,
                    2, 210, 32, 155, 1, 35, 50, 106, 11, 247, 234, 23, 167, 231, 163,
                ]
            {
                return None;
            }
            for page in [page, corpus] {
                for (offset, _) in page.match_indices(start) {
                    let tail = &page[offset..];
                    let end = tail.find("</math>")? + "</math>".len();
                    let tree = library_fragment(&tail[..end])?;
                    let key = math_annotation(&tree)?.to_owned();
                    if let Some(old) = leaves.insert(key, tree.clone())
                        && old != tree
                    {
                        return None;
                    }
                }
            }
            Some(leaves)
        })
        .as_ref()?
        .get(source)
}

pub(super) fn admitted_display_equation_math(fragment: &Node, source: &str) -> Option<Node> {
    let math = equation_math_fragment(fragment, source)?;
    (&math == observed_display_leaf(source)?).then_some(math)
}

#[allow(dead_code)] // Other parent contexts are checked through the candidate-only fixture gate.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CandidateMathParent {
    Paragraph,
    ResultBody,
    Note,
    ListItem,
    Heading,
    TableCell,
}

fn candidate_parent_allows(source: &str, parent: CandidateMathParent) -> bool {
    match parent {
        CandidateMathParent::Paragraph => candidate_fixture_source(source),
        CandidateMathParent::ResultBody
        | CandidateMathParent::ListItem
        | CandidateMathParent::Heading => source == "g=0",
        CandidateMathParent::Note => false,
        CandidateMathParent::TableCell => source == r"a\vert b",
    }
}

fn candidate_fixture_source(source: &str) -> bool {
    inline_observation(source).is_some()
}

fn inline_observation(source: &str) -> Option<&'static Node> {
    static INLINE: std::sync::OnceLock<Option<std::collections::BTreeMap<String, Node>>> =
        std::sync::OnceLock::new();
    INLINE
        .get_or_init(|| {
            let page =
                include_str!("../../../../registry/html-mathematics/adr068-inline-matrix.html");
            if Sha256::digest(page.as_bytes()).as_slice()
                != [
                    147, 155, 193, 243, 90, 216, 81, 55, 15, 118, 163, 113, 24, 146, 163, 95, 104,
                    238, 125, 220, 43, 219, 57, 42, 2, 3, 83, 99, 166, 81, 7, 169,
                ]
            {
                return None;
            }
            let mut cases = std::collections::BTreeMap::new();
            for segment in page.split("<p data-case=\"").skip(1) {
                let start = segment.find("<math ")?;
                let end = segment.find("</math>")? + "</math>".len();
                let tree = library_fragment(segment.get(start..end)?)?;
                cases.insert(math_annotation(&tree)?.to_owned(), tree);
            }
            Some(cases)
        })
        .as_ref()?
        .get(source)
}

fn normalize_equation(node: &mut Node) -> Option<()> {
    let Node::Element {
        name,
        attributes,
        children,
    } = node
    else {
        return Some(());
    };
    if name == "span"
        && attributes
            .iter()
            .any(|(key, value)| key == "class" && value == "equation-row")
    {
        for (key, value) in attributes {
            if key == "id" {
                let suffix = value.strip_prefix("equation-")?;
                if suffix.is_empty()
                    || !suffix
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                {
                    return None;
                }
                *value = "equation-*".into();
            }
        }
    } else if name == "span"
        && attributes
            .iter()
            .any(|(key, value)| key == "class" && value == "equation-number")
    {
        let [Node::Text(value)] = children.as_mut_slice() else {
            return None;
        };
        let (chapter, index) = value
            .strip_prefix('(')?
            .strip_suffix(')')?
            .split_once('.')?;
        if !(chapter.parse::<u32>().is_ok()
            || (chapter.len() == 1 && chapter.as_bytes()[0].is_ascii_uppercase()))
            || index.parse::<u32>().is_err()
        {
            return None;
        }
        *value = "(*)".into();
    }
    for child in children {
        normalize_equation(child)?;
    }
    Some(())
}

pub(super) fn observed_equation(mut tree: Node) -> bool {
    static TREES: std::sync::OnceLock<Option<Vec<Node>>> = std::sync::OnceLock::new();
    if normalize_equation(&mut tree).is_none() {
        return false;
    }
    TREES
        .get_or_init(|| {
            let page =
                include_str!("../../../../registry/html-mathematics/adr068-display-matrix.html");
            if Sha256::digest(page.as_bytes()).as_slice()
                != [
                    94, 144, 100, 39, 43, 140, 225, 251, 208, 186, 159, 50, 115, 101, 116, 7, 44,
                    227, 173, 125, 244, 156, 109, 242, 251, 132, 206, 155, 48, 148, 147, 124,
                ]
            {
                return None;
            }
            let mut trees = Vec::new();
            for (offset, _) in page.match_indices(r#"<div class="equation""#) {
                let tail = &page[offset..];
                let mut observed = library_fragment(&tail[..tail.find("</div>")? + 6])?;
                normalize_equation(&mut observed)?;
                trees.push(observed);
            }
            (trees.len() == 10).then_some(trees)
        })
        .as_ref()
        .is_some_and(|trees| trees.contains(&tree))
}

fn pinned_candidate_fonts() -> Option<&'static (Vec<u8>, Vec<u8>)> {
    static FONTS: std::sync::OnceLock<Option<(Vec<u8>, Vec<u8>)>> = std::sync::OnceLock::new();
    FONTS
        .get_or_init(|| {
            let page = include_str!("../../../../registry/html-mathematics/h4.html");
            let mut encoded = page.split("data:font/otf;base64,").skip(1);
            let regular = decode_font(encoded.next()?.split_once(')')?.0)?;
            let _bold = encoded.next()?;
            let math = decode_font(encoded.next()?.split_once(')')?.0)?;
            let digest = |bytes: &[u8]| {
                let mut output = String::new();
                for byte in Sha256::digest(bytes) {
                    write!(output, "{byte:02x}").ok()?;
                }
                Some(output)
            };
            if digest(&regular)?.as_str()
                != "44e64260716d8f2bbe412baa1ee99b7c995190ac4573177c24def0b9200438c7"
                || digest(&math)?.as_str()
                    != "1f9e010f60e947d0e925910009b2ea85ad54edc7cefb106f8cdefb9ffd1d5f2f"
            {
                return None;
            }
            Some((regular, math))
        })
        .as_ref()
}

fn candidate_glyphs(node: &Node) -> bool {
    fn visit(node: &Node, regular: &[u8], math: &[u8]) -> bool {
        let Node::Element { name, children, .. } = node else {
            return true;
        };
        if matches!(name.as_str(), "mi" | "mn" | "mo" | "mtext") {
            let [Node::Text(value)] = children.as_slice() else {
                return false;
            };
            return value.chars().all(|scalar| {
                if name == "mtext" {
                    matches!(scalar, ' ' | '\u{a0}') || font_cmap_has(regular, scalar)
                } else {
                    font_cmap_has(math, scalar)
                }
            });
        }
        children.iter().all(|child| visit(child, regular, math))
    }
    let Some((regular, math)) = pinned_candidate_fonts() else {
        return false;
    };
    visit(node, regular, math)
}

pub(super) fn quoted_screen(source: &str) -> bool {
    const NORM: &str = r"{\lVert {\mathbf{m}}_{{i}\,{j}}\rVert{}}_{{{G}_{\star{}}}^{−1}}";
    matches!(source.strip_prefix(NORM), Some("" | ">0"))
}

pub(super) fn candidate_inline_source(source: &str, parent: CandidateMathParent) -> bool {
    source.len() <= 4096
        && !source
            .chars()
            .any(|c| matches!(c, '<' | '>' | '`' | '$' | '\n' | '\r'))
        && candidate_parent_allows(source, parent)
}

pub(super) fn is_candidate_inline_source(source: &str) -> bool {
    candidate_fixture_source(source)
}

type MathScalar = char;

fn mathematical_alphanumeric(c: char, variant: &str) -> Option<MathScalar> {
    let (upper, lower, digit) = match variant {
        "bold" => (0x1d400, 0x1d41a, 0x1d7ce),
        "sans-serif" => (0x1d5a0, 0x1d5ba, 0x1d7e2),
        "script" => (0x1d49c, 0x1d4b6, 0),
        "double-struck" => (0x1d538, 0x1d552, 0x1d7d8),
        _ => return None,
    };
    let hole = match (variant, c) {
        ("script", 'B') => Some('ℬ'),
        ("script", 'E') => Some('ℰ'),
        ("script", 'F') => Some('ℱ'),
        ("script", 'H') => Some('ℋ'),
        ("script", 'I') => Some('ℐ'),
        ("script", 'L') => Some('ℒ'),
        ("script", 'M') => Some('ℳ'),
        ("script", 'R') => Some('ℛ'),
        ("script", 'e') => Some('ℯ'),
        ("script", 'g') => Some('ℊ'),
        ("script", 'o') => Some('ℴ'),
        ("double-struck", 'C') => Some('ℂ'),
        ("double-struck", 'H') => Some('ℍ'),
        ("double-struck", 'N') => Some('ℕ'),
        ("double-struck", 'P') => Some('ℙ'),
        ("double-struck", 'Q') => Some('ℚ'),
        ("double-struck", 'R') => Some('ℝ'),
        ("double-struck", 'Z') => Some('ℤ'),
        _ => None,
    };
    if let Some(hole) = hole {
        return Some(hole);
    }
    let code = if c.is_ascii_uppercase() {
        upper + u32::from(c) - u32::from('A')
    } else if c.is_ascii_lowercase() {
        lower + u32::from(c) - u32::from('a')
    } else if c.is_ascii_digit() && digit != 0 {
        digit + u32::from(c) - u32::from('0')
    } else {
        return None;
    };
    char::from_u32(code)
}

#[allow(clippy::too_many_lines)] // The closed Core grammar and lowering are reviewed together.
fn candidate_core_math(math: &Node) -> Option<Node> {
    #[allow(clippy::too_many_lines)] // Each accepted attribute and child shape is explicit.
    fn lower(node: &Node, depth: usize, count: &mut usize) -> Option<Node> {
        *count += 1;
        if depth > 32 || *count > 512 {
            return None;
        }
        let Node::Element {
            name,
            attributes,
            children,
        } = node
        else {
            return None;
        };
        let allowed = matches!(
            name.as_str(),
            "mrow"
                | "mfrac"
                | "msqrt"
                | "mroot"
                | "msub"
                | "msup"
                | "msubsup"
                | "munder"
                | "munderover"
                | "mtr"
                | "mtd"
                | "mover"
                | "mtable"
                | "menclose"
                | "mstyle"
                | "mi"
                | "mn"
                | "mo"
                | "mtext"
        );
        if !allowed {
            return None;
        }
        let mut keys = BTreeSet::new();
        for (key, value) in attributes {
            if !keys.insert(key.as_str()) {
                return None;
            }
            let valid = match (name.as_str(), key.as_str()) {
                ("mi" | "mn", "mathvariant") => matches!(
                    value.as_str(),
                    "normal" | "bold" | "script" | "double-struck" | "sans-serif"
                ),
                ("mo", "fence" | "stretchy") | ("mover", "accent") | ("mstyle", "displaystyle") => {
                    matches!(value.as_str(), "true" | "false")
                }
                ("mstyle", "scriptlevel") => value == "0" || value == "1" || value == "2",
                ("menclose", "notation") => value == "box",
                ("mtable", "columnalign") => value
                    .split_whitespace()
                    .all(|v| matches!(v, "left" | "center" | "right")),
                ("mtable", "rowspacing" | "columnspacing") => {
                    value.len() <= 40
                        && value.chars().all(|c| {
                            c.is_ascii_digit() || matches!(c, '.' | 'e' | 'm' | 'p' | 't' | ' ')
                        })
                }
                _ => false,
            };
            if !valid {
                return None;
            }
        }
        if matches!(name.as_str(), "mi" | "mn" | "mo" | "mtext") {
            let [Node::Text(value)] = children.as_slice() else {
                return None;
            };
            if value.len() > 256 {
                return None;
            }
            let variant = attributes
                .iter()
                .find(|(key, _)| key == "mathvariant")
                .map(|(_, value)| value.as_str());
            let lowered =
                if let Some(variant @ ("bold" | "script" | "double-struck" | "sans-serif")) =
                    variant
                {
                    value
                        .chars()
                        .map(|c| mathematical_alphanumeric(c, variant))
                        .collect::<Option<String>>()?
                } else {
                    value.clone()
                };
            let mut attrs = attributes.clone();
            if variant.is_some() {
                attrs.retain(|(key, _)| key != "mathvariant");
                attrs.push(("mathvariant".into(), "normal".into()));
            }
            return Some(Node::Element {
                name: name.clone(),
                attributes: attrs,
                children: vec![Node::Text(lowered)],
            });
        }
        let mut children = children
            .iter()
            .map(|child| lower(child, depth + 1, count))
            .collect::<Option<Vec<_>>>()?;
        if name == "mover"
            && attributes
                .iter()
                .any(|(key, value)| key == "accent" && value == "true")
        {
            let Some(Node::Element {
                name: accent_name,
                attributes: accent_attrs,
                children: accent_children,
            }) = children.get_mut(1)
            else {
                return None;
            };
            if accent_name != "mo" {
                return None;
            }
            let [Node::Text(mark)] = accent_children.as_mut_slice() else {
                return None;
            };
            let combining = match mark.as_str() {
                "^" | "\u{0302}" => "\u{0302}",
                "~" | "\u{0303}" => "\u{0303}",
                "¯" | "\u{0304}" => "\u{0304}",
                "˙" | "\u{0307}" => "\u{0307}",
                "¨" | "\u{0308}" => "\u{0308}",
                "ˇ" | "\u{030c}" => "\u{030c}",
                _ => return None,
            };
            *mark = combining.into();
            if accent_attrs.is_empty() {
                accent_attrs.push(("stretchy".into(), "false".into()));
            } else if accent_attrs != &[("stretchy".into(), "false".into())] {
                return None;
            }
        }
        let count_ok = match name.as_str() {
            "mfrac" | "mroot" | "msub" | "msup" | "munder" | "mover" => children.len() == 2,
            "msubsup" | "munderover" => children.len() == 3,
            "msqrt" | "mrow" | "mtr" | "mtd" | "mtable" | "menclose" | "mstyle" => {
                !children.is_empty()
            }
            _ => false,
        };
        let shape_ok = children.iter().all(|child| {
            let Node::Element {
                name: child_name, ..
            } = child
            else {
                return false;
            };
            match name.as_str() {
                "mtable" => child_name == "mtr",
                "mtr" => child_name == "mtd",
                _ => !matches!(child_name.as_str(), "mtr" | "mtd"),
            }
        });
        (count_ok && shape_ok).then(|| Node::Element {
            name: name.clone(),
            attributes: attributes.clone(),
            children,
        })
    }
    let Node::Element {
        name,
        attributes,
        children,
    } = math
    else {
        return None;
    };
    if name != "math"
        || attributes != &[("xmlns".into(), "http://www.w3.org/1998/Math/MathML".into())]
    {
        return None;
    }
    let [
        Node::Element {
            name: semantics,
            attributes: sem_attrs,
            children: sem_children,
        },
    ] = children.as_slice()
    else {
        return None;
    };
    if semantics != "semantics" || !sem_attrs.is_empty() {
        return None;
    }
    let [presentation, annotation] = sem_children.as_slice() else {
        return None;
    };
    let Node::Element {
        name: ann_name,
        attributes: ann_attrs,
        children: ann_children,
    } = annotation
    else {
        return None;
    };
    if ann_name != "annotation"
        || ann_attrs != &[("encoding".into(), "application/x-tex".into())]
        || !matches!(ann_children.as_slice(), [Node::Text(_)])
    {
        return None;
    }
    let mut count = 0;
    let lowered = lower(presentation, 0, &mut count)?;
    Some(Node::Element {
        name: name.clone(),
        attributes: attributes.clone(),
        children: vec![Node::Element {
            name: semantics.clone(),
            attributes: sem_attrs.clone(),
            children: vec![lowered, annotation.clone()],
        }],
    })
}

fn semantic_digest(source: &str) -> Option<&'static str> {
    Some(match source {
        r"−1" => "4cafd62f5ac515daa72abeaab6baa2d48de5ede6176d9e2fa25103d6fb1d1d5a",
        r"1" => "6ed20dbc06f9964bdef4da1861d85da8985abbb242d8bcfb6a5bd139381bacc2",
        r"{r}_{i←j}" => "7aff591723ad6166e4a44fab86eded0b64f10da861092fb59615994e0a4c1ed1",
        r"{\lVert {S}_{i→j}\rVert{}}_{\mathrm{op},{G}_{\star{}}}" => {
            "f796fbb85535c18a285aabfeeadabdd12197dacb913c0e2755cd70bf2317f46a"
        }
        r"{\lVert {{S}_{i→j}}\,{{Δ}\,{{\mathbf{u}}_{j}}}\rVert{}}_{{G}_{\star{}}}" => {
            "c8d8ad500ba26de6632d737f827354f30f8f0f0ac668fd3e11178f738488513c"
        }
        _ => return None,
    })
}

pub(super) fn semantic_source(parent: &str, source: &str) -> bool {
    if matches!(source, "−1" | "1") {
        parent == "explanation"
    } else {
        parent == "children" && semantic_digest(source).is_some()
    }
}

// Keep the checked expression's entire presentation and annotation together.
// A repeated spelling with a second tree invalidates the entire inventory.
fn pilot_leaf(source: &str) -> Option<&'static Node> {
    static LEAVES: std::sync::OnceLock<Option<std::collections::BTreeMap<String, Node>>> =
        std::sync::OnceLock::new();
    LEAVES
        .get_or_init(|| {
            let mut leaves = std::collections::BTreeMap::new();
            for (page, digest, count) in [
                (
                    include_str!(
                        "../../../../registry/markdown-inline-styles/candidates/087b/explainer-pilot/en.html"
                    ),
                    "a199ecdd946289bb32b49d11e2b747f4a336a94b8582f6b605e9e85699a9133b",
                    6,
                ),
                (
                    include_str!(
                        "../../../../registry/markdown-inline-styles/candidates/087b/paper-pilot/en.html"
                    ),
                    "ceedb3a09ab7fabaca0d8a6251fa42de1a8acd03ce219ba96c5ab585ad87cc04",
                    682,
                ),
            ] {
                if crate::hex(&Sha256::digest(page.as_bytes())) != digest {
                    return None;
                }
                let mut seen = 0;
                for (offset, _) in page.match_indices("<math ") {
                    let tail = &page[offset..];
                    let end = tail.find("</math>")? + "</math>".len();
                    let tree = library_fragment(&tail[..end])?;
                    let key = math_annotation(&tree)?.to_owned();
                    if let Some(old) = leaves.insert(key, tree.clone())
                        && old != tree
                    {
                        return None;
                    }
                    seen += 1;
                }
                if seen != count {
                    return None;
                }
            }
            Some(leaves)
        })
        .as_ref()?
        .get(source)
}

pub(super) fn pilot_source(source: &str) -> bool {
    pilot_leaf(source).is_some()
}

pub(super) fn pilot_math(fragment: &Node, source: &str) -> Option<Node> {
    let checked = equation_math_fragment(fragment, source)?;
    (&checked == pilot_leaf(source)?).then_some(checked)
}

pub(super) fn semantic_math(fragment: &Node, source: &str) -> Option<Node> {
    if source == "w" {
        let math = equation_math_fragment(fragment, source)?;
        let core = candidate_core_math(&math).filter(candidate_glyphs)?;
        let mut rendered = String::new();
        super::html::serialize(&core, &mut rendered);
        return (crate::hex(&Sha256::digest(rendered.as_bytes()))
            == "654f31f765c0ffbd31fe56911f44532878e048528521c2464f881069e29297a8")
            .then_some(core);
    }
    let digest = semantic_digest(source)?;
    let math = equation_math_fragment(fragment, source)?;
    let mut rendered = String::new();
    super::html::serialize(&math, &mut rendered);
    flow_math(&rendered, digest).filter(candidate_glyphs)
}

pub(super) fn candidate_inline_math(
    fragment: &Node,
    source: &str,
    parent: CandidateMathParent,
) -> Option<Node> {
    if quoted_screen(source) && matches!(parent, CandidateMathParent::ResultBody) {
        return equation_math_fragment(fragment, source);
    }
    if !candidate_inline_source(source, parent) {
        return None;
    }
    let math = equation_math_fragment(fragment, source)?;
    let lowered = candidate_core_math(&math)?;
    (candidate_glyphs(&lowered) && &lowered == inline_observation(source)?).then_some(lowered)
}

fn exact_element<'a>(value: &'a Node, name: &str, attrs: &[(&str, &str)]) -> Option<&'a [Node]> {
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

// Exact mathematical source profiles are recorded at reg:documents:html-mathematics-observations.
pub(super) fn math_profile(fragment: &Node, expanded: &str) -> Option<Node> {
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
    if quoted_screen(expanded) {
        return equation_math_fragment(fragment, expanded);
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
        _ => return candidate_inline_math(fragment, expanded, CandidateMathParent::Paragraph),
    };
    let span = exact_element(fragment, "span", &[("class", "katex")])?;
    let [math] = span else { return None };
    let semantics = exact_element(
        math,
        "math",
        &[("xmlns", "http://www.w3.org/1998/Math/MathML")],
    )?;
    let [semantics] = semantics else { return None };
    let children = exact_element(semantics, "semantics", &[])?;
    let [visible, annotation] = children else {
        return None;
    };
    if visible != &expected {
        return None;
    }
    let text = exact_element(
        annotation,
        "annotation",
        &[("encoding", "application/x-tex")],
    )?;
    if !matches!(text, [Node::Text(value)] if value == expanded) {
        return None;
    }
    Some(math.clone())
}

fn flow_math(page: &str, expected_digest: &str) -> Option<Node> {
    let mut digest = String::new();
    for byte in Sha256::digest(page.as_bytes()) {
        write!(digest, "{byte:02x}").ok()?;
    }
    if digest != expected_digest {
        return None;
    }
    let start = page.find("<math ")?;
    let end = start + page[start..].find("</math>")? + "</math>".len();
    library_fragment(&page[start..end])
}

fn observed_flow_math() -> Option<Node> {
    flow_math(
        include_str!("../../../../registry/html-mathematics/explainer-flow.html"),
        "1fb8faf3e405fef308d51357b905d967efa014e715d5201123755988d75869b3",
    )
}

fn candidate_flow_math() -> Option<Node> {
    flow_math(
        include_str!("../../../../registry/html-mathematics/adr068-explainer-flow.html"),
        "f46f65cbe068b37d785f6fdd2a2608ca9a3c058a285c5ae92febbaccf57eaef5",
    )
}

pub(super) fn admitted_flow_source(source: &str) -> bool {
    let expected = format!("{source}.");
    observed_flow_math()
        .into_iter()
        .chain(candidate_flow_math())
        .any(|math| math_annotation(&math) == Some(expected.as_str()))
}

pub(super) fn display_math_profile(fragment: &Node, source: &str) -> Option<Node> {
    let annotation = format!("{source}.");
    let expected = observed_flow_math()
        .filter(|math| math_annotation(math) == Some(annotation.as_str()))
        .or_else(candidate_flow_math)?;
    if math_annotation(&expected)? != annotation {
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
            value.match_indices(label).any(|(start, _)| {
                !paper
                    .iter()
                    .any(|span| span.start == start && start + label.len() <= span.end)
            })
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
            Inline::Math { .. }
            | Inline::PaperTag {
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
                if matches!(source_command.as_deref(), None | Some(r"\see" | r"\psee")) {
                    result.push_str("→ ");
                }
                result.push_str(locator);
            }
            Inline::Styled {
                kind: StyleKind::Explanation,
                children,
                ..
            } => {
                result.push('(');
                result.push_str(&flat(children));
                result.push(')');
            }
            Inline::Styled { children, .. } => result.push_str(&flat(children)),
            Inline::Virtue { word, .. } => result.push_str(word),
            Inline::BibliographyCitation { label, .. } => result.push_str(label),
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
    runs_at(
        plan,
        known,
        source,
        actual,
        inside_style,
        &mut prepared.iter().filter(|item| item.block == block),
        &mut 0,
    )
}

#[allow(clippy::too_many_lines)] // The comparison position is shared by nested semantic arguments.
fn runs_at<'a>(
    plan: &DocumentPlan,
    known: &[&str],
    source: &[Inline],
    actual: &[Node],
    inside_style: bool,
    prepared: &mut impl Iterator<Item = &'a MathRun>,
    occurrence: &mut usize,
) -> Result<(), DocumentError> {
    let mut at = 0;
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
    for run in source {
        let run_index = *occurrence;
        *occurrence += 1;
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
                    StyleKind::Gloss => ("span", &[("class", "gloss")]),
                    StyleKind::Quoted => ("span", &[("class", "quoted")]),
                    StyleKind::GradeWord | StyleKind::RegisterName => ("span", &[("class", "sc")]),
                    StyleKind::Explanation => ("small", &[]),
                    StyleKind::Smallcaps => ("span", &[("style", "font-variant:small-caps")]),
                    StyleKind::Regular => {
                        ("span", &[("style", "font-weight:normal;font-style:normal")])
                    }
                };
                let actual_children =
                    element(plan, known, node, name, attrs, "HTML style boundary")?;
                let body = if *kind == StyleKind::Explanation {
                    let [open, middle @ .., close] = actual_children else {
                        return Err(mismatch(plan, "gloss explanation boundaries"));
                    };
                    text(
                        plan,
                        known,
                        std::slice::from_ref(open),
                        "(",
                        "gloss opening",
                    )?;
                    text(
                        plan,
                        known,
                        std::slice::from_ref(close),
                        ")",
                        "gloss closing",
                    )?;
                    if middle.len() != children.len() {
                        return Err(mismatch(plan, "gloss explanation inventory"));
                    }
                    for (child, node) in children.iter().zip(middle) {
                        let group = if matches!(child, Inline::Math { .. }) {
                            std::slice::from_ref(node)
                        } else {
                            element(plan, known, node, "em", &[], "gloss explanation emphasis")?
                        };
                        runs_at(
                            plan,
                            known,
                            std::slice::from_ref(child),
                            group,
                            true,
                            prepared,
                            occurrence,
                        )?;
                    }
                    at += 1;
                    continue;
                } else {
                    actual_children
                };
                runs_at(plan, known, children, body, true, prepared, occurrence)?;
                at += 1;
            }
            Inline::Math { markdown, site, .. } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let expected = prepared
                    .next()
                    .ok_or_else(|| math_mismatch(site, "HTML mathematical occurrence"))?;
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
                first_use: true,
                word,
                fragment,
                ..
            } => {
                flush(&mut pending, &mut paper, &mut at)?;
                let node = actual
                    .get(at)
                    .ok_or_else(|| mismatch(plan, "HTML virtue definition position"))?;
                let anchor = element(
                    plan,
                    known,
                    node,
                    "a",
                    &[("id", fragment)],
                    "HTML virtue definition",
                )?;
                let [strong] = anchor else {
                    return Err(mismatch(plan, "HTML virtue definition nesting"));
                };
                let bold = element(
                    plan,
                    known,
                    strong,
                    "strong",
                    &[],
                    "HTML virtue definition strong",
                )?;
                text(plan, known, bold, word, "HTML virtue definition word")?;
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
                label,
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
                let visible = if matches!(command.as_str(), "\\see" | "\\psee") {
                    format!("→ {locator}")
                } else {
                    locator.clone()
                };
                if matches!(command.as_str(), "\\ptg" | "\\ptg*")
                    && (locator == label || locator.starts_with(&format!("{label} (")))
                {
                    let [Node::Text(actual)] = children else {
                        return Err(mismatch(plan, "HTML companion spelling"));
                    };
                    if actual != &visible {
                        return Err(mismatch(plan, "HTML companion locator"));
                    }
                    let span = 0..label.len();
                    public_run_text(plan, known, actual, std::slice::from_ref(&span))?;
                } else {
                    text(plan, known, children, &visible, "HTML reference text")?;
                }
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

fn font_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(
        bytes.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn font_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn font_cmap_has(bytes: &[u8], scalar: char) -> bool {
    let Some(tables) = font_u16(bytes, 4) else {
        return false;
    };
    let cmap = (0..usize::from(tables)).find_map(|index| {
        let record = 12 + index * 16;
        (bytes.get(record..record + 4)? == b"cmap")
            .then(|| usize::try_from(font_u32(bytes, record + 8)?).ok())
            .flatten()
    });
    let Some(cmap) = cmap else { return false };
    let Some(records) = font_u16(bytes, cmap + 2) else {
        return false;
    };
    let code = u32::from(scalar);
    for index in 0..usize::from(records) {
        let record = cmap + 4 + index * 8;
        let Some(platform) = font_u16(bytes, record) else {
            return false;
        };
        let Some(encoding) = font_u16(bytes, record + 2) else {
            return false;
        };
        if platform != 3 || !matches!(encoding, 1 | 10) {
            continue;
        }
        let Some(offset) = font_u32(bytes, record + 4).and_then(|v| usize::try_from(v).ok()) else {
            return false;
        };
        let Some(table) = cmap.checked_add(offset) else {
            return false;
        };
        match font_u16(bytes, table) {
            Some(12) if encoding == 10 => {
                let Some(groups) = font_u32(bytes, table + 12) else {
                    return false;
                };
                for group in 0..usize::try_from(groups).unwrap_or(0) {
                    let at = table + 16 + group * 12;
                    let (Some(first), Some(last), Some(glyph)) = (
                        font_u32(bytes, at),
                        font_u32(bytes, at + 4),
                        font_u32(bytes, at + 8),
                    ) else {
                        return false;
                    };
                    if (first..=last).contains(&code) {
                        return glyph + code - first != 0;
                    }
                }
            }
            Some(4) if encoding == 1 && code <= 0xffff => {
                let Some(segments) = font_u16(bytes, table + 6) else {
                    return false;
                };
                let segments = usize::from(segments / 2);
                let ends = table + 14;
                let starts = ends + 2 * segments + 2;
                let deltas = starts + 2 * segments;
                let ranges = deltas + 2 * segments;
                for segment in 0..segments {
                    let (Some(end), Some(start)) = (
                        font_u16(bytes, ends + 2 * segment),
                        font_u16(bytes, starts + 2 * segment),
                    ) else {
                        return false;
                    };
                    if code < u32::from(start) || code > u32::from(end) {
                        continue;
                    }
                    let Some(delta) = font_u16(bytes, deltas + 2 * segment) else {
                        return false;
                    };
                    let Some(range) = font_u16(bytes, ranges + 2 * segment) else {
                        return false;
                    };
                    let glyph = if range == 0 {
                        u16::try_from(code).unwrap_or_default().wrapping_add(delta)
                    } else {
                        let at = ranges
                            + 2 * segment
                            + usize::from(range)
                            + 2 * (code as usize - usize::from(start));
                        let Some(value) = font_u16(bytes, at) else {
                            return false;
                        };
                        if value == 0 {
                            0
                        } else {
                            value.wrapping_add(delta)
                        }
                    };
                    return glyph != 0;
                }
            }
            _ => {}
        }
    }
    false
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
    if plan.blocks.iter().any(|block| {
        block.runs.iter().any(|run| {
            matches!(
                run,
                Inline::Styled {
                    kind: StyleKind::GradeWord | StyleKind::RegisterName,
                    ..
                }
            )
        })
    }) {
        layout.push_str(".sc{font-variant:small-caps}");
    }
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
    if math
        && super::html::uses_box_style(plan)
        && lines.next() != Some(super::html::CANDIDATE_INLINE_CSS)
    {
        return Err(mismatch(plan, "HTML boxed mathematics style"));
    }
    if plan.blocks.iter().any(super::html::realizable_equation)
        && lines.next()
            != Some(
                ".equation{max-width:100%;min-width:0;overflow-x:auto}.equation:focus-visible{outline:3px solid #a34500;outline-offset:3px}",
            )
    {
        return Err(mismatch(plan, "HTML equation layout and focus"));
    }
    if super::html::has_visible_equation(plan)
        && lines.next() != Some(super::html::equation_css(plan).as_str())
    {
        return Err(mismatch(plan, "HTML equation layout and focus"));
    }
    if super::html::has_visible_table(plan) && !table_style(lines.next()) {
        return Err(mismatch(plan, "HTML table layout"));
    }
    if lines.next().is_some() {
        return Err(mismatch(plan, "HTML stylesheet inventory"));
    }
    Ok(())
}

pub(super) fn table_style(line: Option<&str>) -> bool {
    line == Some(super::html::TABLE_LAYOUT_CSS)
}

fn check_faces(plan: &DocumentPlan, fonts: &Fonts) -> Result<(), DocumentError> {
    fn visit(runs: &[Inline], bold: bool, italic: bool, used: &mut BTreeSet<&'static str>) {
        for run in runs {
            match run {
                Inline::Styled { kind, children, .. } => {
                    let (bold, italic) = match kind {
                        StyleKind::Emphasis | StyleKind::Explanation => (bold, true),
                        StyleKind::Strong => (true, italic),
                        StyleKind::Gloss
                        | StyleKind::GradeWord
                        | StyleKind::RegisterName
                        | StyleKind::Quoted
                        | StyleKind::Smallcaps => (bold, italic),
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
        if super::html::block_equations(block).next().is_some() {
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
                super::plan::PlainBlock::Table(table) => {
                    if !recover_grid(body, table) {
                        return Err(mismatch(plan, "HTML table structure"));
                    }
                }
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
                super::plan::PlainBlock::FormalNote { lead, .. } => {
                    let body = element(
                        plan,
                        known,
                        body,
                        "p",
                        &[("class", "formal-note")],
                        "HTML formal note",
                    )?;
                    let Some((heading, rest)) = body.split_first() else {
                        return Err(mismatch(plan, "HTML formal lead"));
                    };
                    let prefix = element(plan, known, heading, "strong", &[], "HTML formal lead")?;
                    text(plan, known, prefix, lead, "HTML formal lead")?;
                    let mut content = rest.to_vec();
                    let Some(Node::Text(first)) = content.first_mut() else {
                        return Err(mismatch(plan, "HTML formal separation"));
                    };
                    *first = first
                        .strip_prefix(' ')
                        .ok_or_else(|| mismatch(plan, "HTML formal separation"))?
                        .to_owned();
                    if first.is_empty() {
                        content.remove(0);
                    }
                    runs(plan, known, &block.runs, &content, false, index, prepared)?;
                }
                super::plan::PlainBlock::RefrainBody { .. } => {
                    let content = element(
                        plan,
                        known,
                        body,
                        "p",
                        &[("class", "refrain")],
                        "HTML direct refrain",
                    )?;
                    let [italic] = content else {
                        return Err(mismatch(plan, "HTML direct refrain structure"));
                    };
                    let children =
                        element(plan, known, italic, "em", &[], "HTML refrain emphasis")?;
                    runs(plan, known, &block.runs, children, false, index, prepared)?;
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
                super::plan::PlainBlock::SeriesList { items } => {
                    recover_series(plan, known, body, items, index, prepared)?;
                }
                super::plan::PlainBlock::Itemize { items } => {
                    let children = element(plan, known, body, "ul", &[], "HTML itemize")?;
                    if children.len() != items.len() {
                        return Err(mismatch(plan, "HTML itemize count"));
                    }
                    for (item, node) in items.iter().zip(children) {
                        let content = element(plan, known, node, "li", &[], "HTML itemize item")?;
                        if let [paragraph] = item.as_slice() {
                            runs(plan, known, paragraph, content, false, index, prepared)?;
                        } else {
                            if item.len() != content.len() {
                                return Err(mismatch(plan, "HTML item paragraph count"));
                            }
                            for (paragraph, body) in item.iter().zip(content) {
                                let prose =
                                    element(plan, known, body, "p", &[], "HTML item paragraph")?;
                                runs(plan, known, paragraph, prose, false, index, prepared)?;
                            }
                        }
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
                &result.attributes(),
                "HTML result section",
            )?;
            let [header, children @ ..] = section else {
                return Err(mismatch(plan, "HTML result inventory"));
            };
            if children.len() != result.children.len() + result.visible_grants().count() {
                return Err(mismatch(plan, "HTML result child count"));
            }
            let header = element(plan, known, header, "header", &[], "HTML result header")?;
            let [header] = header else {
                return Err(mismatch(plan, "HTML result header inventory"));
            };
            let header = element(plan, known, header, "p", &[], "HTML result heading")?;
            let Some((styled, suffix)) = header.split_first() else {
                return Err(mismatch(plan, "HTML result heading inventory"));
            };
            let style = if result.kind.strong() { "strong" } else { "em" };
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
            let expected = result.suffix();
            if !expected.is_empty() {
                let [Node::Text(actual)] = suffix else {
                    return Err(mismatch(plan, "HTML result suffix"));
                };
                if !result.key.is_empty() {
                    let Some(begin) = actual.find(&result.key) else {
                        return Err(mismatch(plan, "HTML result key"));
                    };
                    public_run_text(
                        plan,
                        known,
                        actual,
                        std::slice::from_ref(&(begin..begin + result.key.len())),
                    )?;
                }
                if actual != &expected {
                    return Err(mismatch(plan, "HTML result key and grade"));
                }
            } else if !suffix.is_empty() {
                return Err(mismatch(plan, "HTML title-only header"));
            }
            let mut equation_leaves = prepared
                .iter()
                .filter(|item| item.block == index && item.run >= super::html::EQUATION_RUN_BASE);
            let mut cursor = children.iter();
            for (position, expected) in result.children.iter().enumerate() {
                if let Some(grant) = result.grant_at(position)
                    && !matches_grant(cursor.next(), grant)
                {
                    return Err(mismatch(plan, "HTML grant opening"));
                }
                let child = cursor
                    .next()
                    .ok_or_else(|| mismatch(plan, "HTML grant body"))?;
                match expected {
                    super::equation::ResultChildPlan::Use {
                        runs: runs_expected,
                        ..
                    }
                    | super::equation::ResultChildPlan::Paragraph(runs_expected) => {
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
                    let Some((anchor, content)) = row.split_first() else {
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
                    let Some((base, rest)) = content.split_first() else {
                        return Err(mismatch(plan, "HTML bibliography entry text"));
                    };
                    let base_text = if entry.note.is_some() {
                        format!("{} ", super::bibliography::screen_base(entry))
                    } else {
                        super::bibliography::screen_base(entry)
                    };
                    text(
                        plan,
                        known,
                        std::slice::from_ref(base),
                        &base_text,
                        "HTML bibliography entry text",
                    )?;
                    if let Some(note) = &entry.note {
                        if rest.len() != note.len() {
                            return Err(mismatch(plan, "HTML bibliography note inventory"));
                        }
                        for (node, part) in rest.iter().zip(note) {
                            match part {
                                super::bibliography::NotePart::Text(value) => {
                                    let children = element(
                                        plan,
                                        known,
                                        node,
                                        "span",
                                        &[("class", "bibnote-text")],
                                        "HTML bibliography note text",
                                    )?;
                                    text(
                                        plan,
                                        known,
                                        children,
                                        value,
                                        "HTML bibliography note text",
                                    )?;
                                }
                                super::bibliography::NotePart::Emphasis(value) => {
                                    let children = element(
                                        plan,
                                        known,
                                        node,
                                        "em",
                                        &[],
                                        "HTML bibliography note emphasis",
                                    )?;
                                    text(
                                        plan,
                                        known,
                                        children,
                                        value,
                                        "HTML bibliography note emphasis",
                                    )?;
                                }
                                super::bibliography::NotePart::PaperTag(value) => {
                                    let children = element(
                                        plan,
                                        known,
                                        node,
                                        "span",
                                        &[("class", "bibnote-tag")],
                                        "HTML bibliography note tag",
                                    )?;
                                    let [Node::Text(actual)] = children else {
                                        return Err(mismatch(plan, "HTML bibliography note tag"));
                                    };
                                    if actual != &value.spelling {
                                        return Err(mismatch(plan, "HTML bibliography note tag"));
                                    }
                                    let span = 0..value.spelling.len();
                                    public_run_text(
                                        plan,
                                        known,
                                        actual,
                                        if value.key == value.spelling {
                                            std::slice::from_ref(&span)
                                        } else {
                                            &[]
                                        },
                                    )?;
                                }
                            }
                        }
                    } else if !rest.is_empty() {
                        return Err(mismatch(plan, "HTML bibliography note inventory"));
                    }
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

pub(super) fn matches_grant(node: Option<&Node>, grant: &super::plan::GrantSpan) -> bool {
    node == Some(&super::html::grant_node(grant))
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

fn slot_virtue_link(href: &str, children: &[Node]) -> Option<String> {
    let [
        Node::Element {
            name: strong,
            attributes: strong_attributes,
            children: strong_children,
        },
    ] = children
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
        && href == format!("../paper-pilot/en.html#virtue-{word}"))
    .then(|| word.clone())
}

fn slot_virtue_definition(id: &str, children: &[Node]) -> Option<String> {
    let [
        Node::Element {
            name,
            attributes: bold_attrs,
            children: bold,
        },
    ] = children
    else {
        return None;
    };
    let [Node::Text(word)] = bold.as_slice() else {
        return None;
    };
    (name == "strong" && bold_attrs.is_empty() && id == format!("virtue-{word}"))
        .then(|| word.clone())
}

fn slot_node_text(node: &Node) -> Option<String> {
    match node {
        Node::Element { name, .. } if name == "math" && math_annotation(node).is_some() => {
            Some(String::new())
        }
        Node::Element {
            name,
            attributes,
            children,
        } if name == "a"
            && matches!(attributes.as_slice(),[(attr,href)] if attr=="href" && href.starts_with("#bibliography-")) =>
        {
            let [Node::Text(label)] = children.as_slice() else {
                return None;
            };
            Some(label.clone())
        }
        Node::Text(value) => Some(value.clone()),
        Node::Element {
            name,
            attributes,
            children,
        } if name == "a"
            && attributes.len() == 1
            && attributes[0].0 == "id"
            && attributes[0].1.starts_with("virtue-") =>
        {
            slot_virtue_definition(&attributes[0].1, children)
        }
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
            slot_virtue_link(&attributes[0].1, children)
        }
        Node::Element {
            name,
            attributes,
            children,
        } if matches!(
            name.as_str(),
            "strong" | "em" | "p" | "h1" | "h2" | "h3" | "li"
        ) || (name == "span"
            && matches!(attributes.as_slice(), [(key, value)] if key == "class" && matches!(value.as_str(), "gloss" | "quoted" | "sc")))
            || (name == "span"
                && matches!(attributes.as_slice(), [(key,value)] if key=="data-kind" && matches!(value.as_str(),"textual"|"parenthetical")))
            || (matches!(name.as_str(), "code" | "small") && attributes.is_empty()) =>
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
    if runs.iter().any(|run| matches!(run, Inline::Styled { .. })) {
        let Node::Element { children, .. } = node else {
            return Err(mismatch(plan, "HTML semantic paragraph"));
        };
        let mut checked = prepared.iter().filter(|item| item.block == block_index);
        runs_at(plan, &[], runs, children, false, &mut checked, &mut 0)?;
        return slot_node_text(node).ok_or_else(|| mismatch(plan, "HTML semantic child text"));
    }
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

fn recover_series(
    plan: &DocumentPlan,
    known: &[&str],
    body: &Node,
    items: &[super::plan::SeriesPlan],
    index: usize,
    prepared: &[super::html::MathRun],
) -> Result<(), DocumentError> {
    if let [gateway] = items
        && gateway.kind == super::plan::EntryKind::Gateway
    {
        let heading = element(
            plan,
            known,
            body,
            "h1",
            &[("id", &gateway.fragment)],
            "HTML gateway",
        )?;
        return text(plan, known, heading, &gateway.lead(), "HTML gateway title");
    }
    let pairs = element(plan, known, body, "dl", &[], "HTML series")?;
    if pairs.len() != items.len() * 2 {
        return Err(mismatch(plan, "HTML series inventory"));
    }
    let mut leaves = prepared
        .iter()
        .filter(|item| item.block == index && item.run >= super::html::EQUATION_RUN_BASE);
    for (item, pair) in items.iter().zip(pairs.as_chunks::<2>().0) {
        let term = element(
            plan,
            known,
            &pair[0],
            "dt",
            &[("id", &item.fragment)],
            "HTML series term",
        )?;
        text(
            plan,
            known,
            term,
            &item.lead(),
            "HTML series number and title",
        )?;
        let nodes = element(plan, known, &pair[1], "dd", &[], "HTML series definition")?;
        if nodes.len() != item.children.len() {
            return Err(mismatch(plan, "HTML series child count"));
        }
        for (child, projected) in nodes.iter().zip(&item.children) {
            match projected {
                super::equation::ResultChildPlan::Paragraph(expected) => {
                    let prose = element(plan, known, child, "p", &[], "HTML series paragraph")?;
                    runs(plan, known, expected, prose, false, index, prepared)?;
                }
                super::equation::ResultChildPlan::Equation(eq) => {
                    if super::equation::render_html(eq, &mut leaves).as_ref() != Some(child) {
                        return Err(mismatch(plan, "HTML series equation owner"));
                    }
                }
                super::equation::ResultChildPlan::Use { .. } => {
                    return Err(mismatch(plan, "HTML series child"));
                }
            }
        }
    }
    if leaves.next().is_some() {
        return Err(mismatch(plan, "HTML series math inventory"));
    }
    Ok(())
}

// A blank statement and a title-only result have no public fragment.
fn slot_position(plan: &DocumentPlan, first: usize) -> Result<usize, DocumentError> {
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
    Ok(at)
}

fn slot_failure(
    slot: &ftoo_manifest::corpus::CheckedSlot,
    index: usize,
    error: DocumentError,
) -> DocumentError {
    let DocumentError::Assembly(errors) = &error else {
        return error;
    };
    let mut diagnostics = errors.diagnostics().to_vec();
    for diagnostic in &mut diagnostics {
        diagnostic.unit = Some(slot.id().to_owned());
        if diagnostic.rule == RuleId::M055 {
            let mut site = super::input::site(slot.source()).child("blocks");
            site.path.push(ftoo_manifest::PathPart::Index(index));
            diagnostic.site = AssemblySite::Source(site);
        }
        if let AssemblyFault::UnknownToken { value, .. } = &mut diagnostic.fault {
            *value = format!("{} blocks[{index}]: {value}", slot.id());
        }
    }
    DocumentError::Assembly(
        super::diagnostics::AssemblyErrors::from_diagnostics(diagnostics)
            .expect("assembly failure"),
    )
}

pub(super) fn recover_slot(
    plan: &DocumentPlan,
    slot: &ftoo_manifest::corpus::CheckedSlot,
    root: &[Node],
    prepared: &[super::html::MathRun],
) -> Result<String, DocumentError> {
    recover_slot_at(plan, slot, root, prepared).map_err(|error| {
        if let DocumentError::Assembly(errors) = &error
            && errors.diagnostics().iter().any(|item| item.unit.is_some())
        {
            return error;
        }
        slot_failure(slot, 0, error)
    })
}

#[allow(clippy::too_many_lines)] // Slot recovery checks each admitted block form in source order.
fn recover_slot_at(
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
        let block_index = plan
            .blocks
            .iter()
            .position(|block| block.unit == slot.id() && block.result.is_some())
            .ok_or_else(|| mismatch(plan, "HTML corpus result plan"))?;
        let section = main
            .get(slot_position(plan, block_index)?)
            .ok_or_else(|| mismatch(plan, "HTML corpus result"))?;
        let children = element(
            plan,
            &[],
            section,
            "section",
            &result.attributes(),
            "HTML corpus result",
        )?;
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
            "{} {} ({}){}",
            result.kind_label(),
            result.number,
            result.title,
            result.suffix()
        );
        if heading != expected_heading
            || children.len() != result.children.len() + result.visible_grants().count() + 1
        {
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
        let mut equation_leaves = prepared
            .iter()
            .filter(|item| item.block == block_index && item.run >= super::html::EQUATION_RUN_BASE);
        let mut cursor = children[1..].iter();
        for index in 0..result.children.len() {
            if let Some(grant) = result.grant_at(index)
                && !matches_grant(cursor.next(), grant)
            {
                return Err(mismatch(plan, "HTML corpus grant"));
            }
            let child = cursor
                .next()
                .ok_or_else(|| mismatch(plan, "HTML corpus grant body"))?;
            parts.push(match &result.children[index] {
                super::equation::ResultChildPlan::Use { runs, .. }
                | super::equation::ResultChildPlan::Paragraph(runs) => {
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
        let (index, block) = plan
            .blocks
            .iter()
            .enumerate()
            .find(|(_, block)| block.unit == *unit)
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
        let children = element(plan, &[], body, "p", &[], "HTML corpus economics body")?;
        runs(plan, &[], &block.runs, children, false, index, prepared)?;
        let actual =
            slot_node_text(body).ok_or_else(|| mismatch(plan, "HTML corpus economics text"))?;
        return Ok(format!(
            "Economics {}. {} (on {}) {} {} d:{}",
            econ.number, econ.title, econ.reference, actual, econ.target, econ.departure
        ));
    }
    if matches!(
        slot.blocks(),
        [ftoo_manifest::corpus::SlotBlock::Refrain { .. }
            | ftoo_manifest::corpus::SlotBlock::Itemize { .. }
            | ftoo_manifest::corpus::SlotBlock::SeriesList { .. }
            | ftoo_manifest::corpus::SlotBlock::AppBlock { .. }
            | ftoo_manifest::corpus::SlotBlock::Gateway { .. }]
    ) {
        let start = slot_html_start(plan, slot, main, prepared)?;
        if let Some((index, super::plan::PlainBlock::SeriesList { items })) =
            plan.blocks.iter().enumerate().find_map(|(index, block)| {
                (block.unit == slot.id()).then_some((index, block.plain.as_ref()?))
            })
        {
            let node = main
                .get(start)
                .ok_or_else(|| mismatch(plan, "HTML series owner"))?;
            recover_series(plan, &[], node, items, index, prepared)?;
            return Ok(super::plan::series_text(
                items,
                ftoo_manifest::DocumentTarget::Markdown,
            ));
        }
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
                for (item, node) in items.iter().zip(children) {
                    if let [runs] = item.as_slice() {
                        words.push(slot_node_math_text(
                            plan,
                            node,
                            runs,
                            prepared,
                            block_index,
                        )?);
                    } else {
                        let Node::Element {
                            children: paragraphs,
                            ..
                        } = node
                        else {
                            return Err(mismatch(plan, "HTML list item boundary"));
                        };
                        if paragraphs.len() != item.len() {
                            return Err(mismatch(plan, "HTML list paragraph count"));
                        }
                        for (runs, paragraph) in item.iter().zip(paragraphs) {
                            words.push(slot_node_math_text(
                                plan,
                                paragraph,
                                runs,
                                prepared,
                                block_index,
                            )?);
                        }
                    }
                }
                Ok(words.join(" "))
            }
            _ => slot_node_text(node).ok_or_else(|| mismatch(plan, "HTML corpus refrain")),
        };
    }
    if let [
        ftoo_manifest::corpus::SlotBlock::FormalNote { .. }
        | ftoo_manifest::corpus::SlotBlock::RefrainBody { .. },
    ] = slot.blocks()
    {
        let start = slot_html_start(plan, slot, main, prepared)?;
        let index = plan
            .blocks
            .iter()
            .position(|block| block.unit == slot.id())
            .ok_or_else(|| mismatch(plan, "HTML corpus note owner"))?;
        let block = &plan.blocks[index];
        let Node::Element { children, .. } = &main[start] else {
            return Err(mismatch(plan, "HTML corpus note"));
        };
        let mut content = children.clone();
        if let Some(super::plan::PlainBlock::FormalNote { lead, .. }) = &block.plain {
            let Some((heading, rest)) = content.split_first_mut() else {
                return Err(mismatch(plan, "HTML note heading"));
            };
            let prefix = element(plan, &[], heading, "strong", &[], "HTML note lead")?;
            text(plan, &[], prefix, lead, "HTML note lead")?;
            let Some(Node::Text(first)) = rest.first_mut() else {
                return Err(mismatch(plan, "HTML note separator"));
            };
            *first = first
                .strip_prefix(' ')
                .ok_or_else(|| mismatch(plan, "HTML note separator"))?
                .to_owned();
            let skip = if first.is_empty() { 2 } else { 1 };
            content.drain(..skip);
        } else {
            content = element(
                plan,
                &[],
                &main[start],
                "p",
                &[("class", "refrain")],
                "HTML refrain body",
            )?
            .to_vec();
            let [em] = content.as_slice() else {
                return Err(mismatch(plan, "HTML refrain emphasis"));
            };
            content = element(plan, &[], em, "em", &[], "HTML refrain emphasis")?.to_vec();
        }
        runs(plan, &[], &block.runs, &content, false, index, prepared)?;
        return Ok(block.runs.iter().map(super::plan::canonical_run).collect());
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
    for offset in 0..slot.blocks().len() {
        let block_index = first_block + offset;
        let at_block = |aspect| slot_failure(slot, offset, mismatch(plan, aspect));
        let node = main
            .get(start + offset)
            .ok_or_else(|| at_block("HTML corpus child absent"))?;
        let planned = plan
            .blocks
            .get(block_index)
            .ok_or_else(|| at_block("HTML corpus plan child absent"))?;
        parts.push(
            if let Some(super::plan::PlainBlock::Table(grid)) = &planned.plain {
                if !recover_grid(node, grid) {
                    return Err(at_block("HTML corpus table structure"));
                }
                super::latex::grid(grid)
            } else if let Some(super::plan::PlainBlock::Equation(eq)) = &planned.plain {
                let mut leaves = prepared.iter().filter(|item| {
                    item.block == block_index && item.run >= super::html::EQUATION_RUN_BASE
                });
                let expected = super::equation::render_html(eq, &mut leaves)
                    .ok_or_else(|| at_block("HTML corpus equation leaves"))?;
                if node != &expected || leaves.next().is_some() {
                    return Err(at_block("HTML corpus equation structure"));
                }
                super::equation::render_latex(eq)
            } else {
                slot_node_math_text(plan, node, &planned.runs, prepared, block_index)
                    .map_err(|error| slot_failure(slot, offset, error))?
            },
        );
    }
    Ok(parts.join(" "))
}

#[allow(clippy::too_many_lines)] // Slot ownership and position share one ordered screen walk.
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
                    | ftoo_manifest::corpus::SlotBlock::FormalNote { .. }
                    | ftoo_manifest::corpus::SlotBlock::RefrainBody { .. }
                    | ftoo_manifest::corpus::SlotBlock::Itemize { .. }
                    | ftoo_manifest::corpus::SlotBlock::SeriesList { .. }
                    | ftoo_manifest::corpus::SlotBlock::AppBlock { .. }
                    | ftoo_manifest::corpus::SlotBlock::Gateway { .. }
                    | ftoo_manifest::corpus::SlotBlock::Table { .. }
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
        let at = slot_position(plan, first)?;
        let Some(Node::Element { name, .. }) = main.get(at) else {
            return Err(mismatch(
                plan,
                "HTML corpus paragraph position: missing element",
            ));
        };
        let equation = matches!(
            slot.blocks().first(),
            Some(ftoo_manifest::corpus::SlotBlock::Equation { .. })
        );
        let expected_element = match slot.blocks().first() {
            Some(
                ftoo_manifest::corpus::SlotBlock::SeriesList { .. }
                | ftoo_manifest::corpus::SlotBlock::AppBlock { .. },
            ) => "dl",
            Some(ftoo_manifest::corpus::SlotBlock::Table { .. }) => "section",
            Some(ftoo_manifest::corpus::SlotBlock::Gateway { .. }) => "h1",
            Some(ftoo_manifest::corpus::SlotBlock::Itemize { .. }) => "ul",
            _ if equation => "div",
            _ => "p",
        };
        if name != expected_element {
            return Err(mismatch(
                plan,
                "HTML corpus paragraph position: wrong wrapper",
            ));
        }
        if matches!(
            plan.blocks[first].plain,
            Some(
                super::plan::PlainBlock::FormalNote { .. }
                    | super::plan::PlainBlock::RefrainBody { .. }
            )
        ) {
            return Ok(at);
        }
        let expected = flat(&plan.blocks[first].runs);
        if expected_element == "p"
            && slot_node_math_text(plan, &main[at], &plan.blocks[first].runs, prepared, first)?
                != expected
        {
            return Err(mismatch(
                plan,
                "HTML corpus paragraph position: text differs",
            ));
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

pub(super) fn recover_grid(node: &Node, table: &super::display::Grid) -> bool {
    let clean = |text: &str| ftoo_manifest::reader_label_literals(text).is_empty();
    if !table.screen_admitted()
        || !clean(&table.caption)
        || !table
            .ordered()
            .flatten()
            .all(|cell| clean(cell.content.value()))
    {
        return false;
    }
    recover_grid_groups(node, table).is_some()
}

fn recover_grid_groups(node: &Node, table: &super::display::Grid) -> Option<()> {
    use super::display::Content;

    fn label(nodes: &[Node], value: &str) -> bool {
        match nodes {
            [] => value.is_empty(),
            [Node::Text(text)] => !value.is_empty() && text == value,
            _ => false,
        }
    }

    let [inner] = exact_element(node, "section", super::html::TABLE_REGION)? else {
        return None;
    };
    let mut groups = exact_element(inner, "table", &[])?.iter();
    if !table.key.is_empty()
        && !label(
            exact_element(groups.next()?, "caption", &[("id", &table.key)])?,
            &table.caption,
        )
    {
        return None;
    }
    let grid = table.cells.rows();
    for (name, records) in [("thead", &grid.header), ("tbody", &grid.body)] {
        if records.is_empty() {
            if name == "tbody" && !exact_element(groups.next()?, name, &[])?.is_empty() {
                return None;
            }
            continue;
        }
        let mut rows = [].iter();
        for (i, record) in records.iter().enumerate() {
            if i == 0 || matches!(record[0].content, Content::Group(_)) {
                if rows.next().is_some() {
                    return None;
                }
                rows = exact_element(groups.next()?, name, &[])?.iter();
            }
            let cells = exact_element(rows.next()?, "tr", &[])?;
            if cells.len() != record.len() {
                return None;
            }
            for (node, cell) in cells.iter().zip(record) {
                let body = if cell.column_span > 1 {
                    let width = cell.column_span.to_string();
                    exact_element(node, "th", &[("colspan", &width), ("scope", "rowgroup")])?
                } else if name == "thead" {
                    exact_element(node, "th", &[("scope", "col")])?
                } else {
                    exact_element(node, "td", &[])?
                };
                let leaf = match (&cell.content, body) {
                    (Content::Strong(_), [child]) => exact_element(child, "strong", &[])?,
                    (Content::Link(_, href), [child]) => {
                        exact_element(child, "a", &[("href", href)])?
                    }
                    (Content::Group(_) | Content::Text(_), _) => body,
                    _ => return None,
                };
                if !label(leaf, cell.content.value()) {
                    return None;
                }
            }
        }
        if rows.next().is_some() {
            return None;
        }
    }
    groups.next().is_none().then_some(())
}
