//! Admission of a bounded ordered corpus slot and its independent source correspondence.

use super::{
    AccountOwner, BlockFields, BlockKind, BlockStatus, EquationAdmissionFault, EquationContainer,
    EquationDraft, ImportFault, MathDraft, ParagraphEdge, ResultGradeCode, ResultHeader,
    ResultKind, ResultPartKind, Run, SourceDraft, validate_accounting,
};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotStyle {
    Strong,
    Emphasis,
}

impl SlotRun {
    /// Canonical print prefix. Only paragraph admission accepts this run at position zero.
    #[must_use]
    pub fn paragraph_prefix(&self) -> Option<String> {
        let Self::ParagraphLayout(intent) = self else {
            return None;
        };
        match intent.as_str() {
            "noindent" => Some("\\noindent ".into()),
            option if super::import::admitted_layout(option) => {
                Some(format!("\\PaperParagraph{{{intent}}}"))
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SlotRun {
    ParagraphLayout(String),
    Gloss {
        term: Vec<Self>,
        explanation: Vec<Self>,
    },
    Quoted {
        children: Vec<Self>,
    },
    GradeWord {
        word: String,
    },
    RegisterName {
        word: String,
    },
    Virtue {
        word: String,
        companion: bool,
    },
    VisibleHandle {
        key: String,
    },
    BibliographyCitation {
        command: String,
        keys: Vec<String>,
    },
    CompanionReference {
        command: String,
        star: bool,
        key: String,
    },
    Text(String),
    InvisibleHandle {
        key: String,
    },
    Mention(String),
    Math {
        source: String,
    },
    PaperTag {
        command: String,
        star: bool,
        key: String,
    },
    Reference {
        command: String,
        key: String,
    },
    Style {
        kind: SlotStyle,
        children: Vec<Self>,
    },
    ControlSpace,
    EnSpace,
    Quad,
    QQuad,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SlotResultHeader {
    Registered { target: String, key: String },
    Unbacked { title: String, key: String },
    TitleOnly { title: String },
}

impl SlotResultHeader {
    #[must_use]
    pub fn key(&self) -> Option<&str> {
        match self {
            Self::Registered { key, .. } | Self::Unbacked { key, .. } => Some(key),
            Self::TitleOnly { .. } => None,
        }
    }

    fn corresponds(&self, source: &ResultHeader) -> bool {
        match (self, source) {
            (Self::Registered { key, .. }, ResultHeader::Registered { key: observed, .. }) => {
                key == observed
            }
            (
                Self::Unbacked { key, title },
                ResultHeader::Unbacked {
                    key: actual,
                    title: heading,
                    ..
                },
            ) => key == actual && title == heading,
            (
                Self::TitleOnly { title },
                ResultHeader::TitleOnly {
                    title: observed, ..
                },
            ) => title == observed,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SeriesFamily {
    Buildable,
    Refusal,
    Theorem,
    Will,
}

impl SeriesFamily {
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "bitem" => Some(Self::Buildable),
            "ritem" => Some(Self::Refusal),
            "titem" => Some(Self::Theorem),
            "witem" => Some(Self::Will),
            _ => None,
        }
    }

    #[must_use]
    pub fn command(self) -> &'static str {
        match self {
            Self::Buildable => "bitem",
            Self::Refusal => "ritem",
            Self::Theorem => "titem",
            Self::Will => "witem",
        }
    }

    #[must_use]
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Buildable => "B",
            Self::Refusal => "R",
            Self::Theorem => "T",
            Self::Will => "W",
        }
    }

    #[must_use]
    pub fn owns(self, key: &str) -> bool {
        key.split_once(':').is_some_and(|(prefix, suffix)| {
            prefix == self.prefix() && super::import::equation_key(suffix)
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeriesItem {
    pub family: SeriesFamily,
    pub key: String,
    pub title: Vec<SlotRun>,
    pub children: Vec<ResultChild>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SlotBlock {
    Table {
        header: Vec<String>,
        columns: String,
        rows: Vec<Vec<String>>,
    },
    Gateway {
        key: String,
        title: Vec<SlotRun>,
    },
    AppBlock {
        key: String,
        title: Vec<SlotRun>,
        children: Vec<ResultChild>,
    },
    FormalNote {
        layout: Vec<String>,
        runs: Vec<SlotRun>,
    },
    RefrainBody {
        companion: bool,
        label: String,
        runs: Vec<SlotRun>,
    },
    Statement {
        label: String,
        title: Vec<SlotRun>,
        grade: Option<ResultGradeCode>,
        children: Vec<ResultChild>,
    },
    Epist {
        label: String,
        title: Vec<SlotRun>,
        reference: String,
        children: Vec<ResultChild>,
    },
    Granting {
        explanation: Vec<SlotRun>,
        constants: Vec<String>,
        children: Vec<ResultChild>,
    },
    Refrain {
        quoted: bool,
        unit: String,
    },
    SeriesList {
        items: Vec<SeriesItem>,
    },
    Itemize {
        items: Vec<Vec<Vec<SlotRun>>>,
    },
    Heading {
        level: String,
        star: bool,
        title: Vec<SlotRun>,
        label: String,
    },
    Use {
        unit: String,
        role: String,
    },
    Paragraph {
        runs: Vec<SlotRun>,
    },
    Equation {
        draft: EquationDraft,
    },
    Result {
        kind: ResultKind,
        header: SlotResultHeader,
        grade: Option<ResultGradeCode>,
        grade_gap: bool,
        effects: Vec<String>,
        children: Vec<ResultChild>,
    },
}

impl SlotBlock {
    fn native_uses<'a>(&'a self, uses: &mut Vec<(&'a str, &'a str, bool)>) {
        match self {
            Self::Use { unit, role } => uses.push((unit, role, false)),
            Self::Refrain { unit, quoted } => uses.push((unit, "refrain", *quoted)),
            Self::AppBlock { children, .. }
            | Self::Statement { children, .. }
            | Self::Epist { children, .. }
            | Self::Result { children, .. } => {
                for child in children {
                    if let ResultChild::Block(block) = child {
                        block.native_uses(uses);
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResultChild {
    Block(Box<SlotBlock>),
    Paragraph(Vec<SlotRun>),
    Equation(EquationDraft),
}

impl ResultChild {
    /// Visit each leaf once in source order, preserving the enclosing grant in the slot.
    pub fn leaves(&self) -> impl Iterator<Item = &Self> {
        match self {
            Self::Block(inner) if let SlotBlock::Granting { children, .. } = inner.as_ref() => {
                children.as_slice()
            }
            _ => std::slice::from_ref(self),
        }
        .iter()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotPaperMint {
    pub selector: String,
    pub key: String,
    pub declaration: crate::UnitSite,
    pub placement: crate::UnitSite,
}

/// Parsed native data, still untrusted until admitted with its child-unit owner.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotDraft {
    pub schema: u32,
    pub id: String,
    pub document: String,
    pub composition: String,
    pub language: String,
    pub paper_mint: Option<SlotPaperMint>,
    pub handle_mints: Vec<SlotPaperMint>,
    pub equation_mints: Vec<SlotPaperMint>,
    pub blocks: Vec<SlotBlock>,
}

/// A closed, ordered slot; its fields cannot be constructed by a caller.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedSlot {
    draft: SlotDraft,
    source: String,
    equations: Vec<(Vec<usize>, EquationContainer)>,
}

impl CheckedSlot {
    #[must_use]
    pub fn id(&self) -> &str {
        &self.draft.id
    }

    #[must_use]
    pub fn document(&self) -> &str {
        &self.draft.document
    }

    #[must_use]
    pub fn language(&self) -> &str {
        &self.draft.language
    }

    #[must_use]
    pub fn blocks(&self) -> &[SlotBlock] {
        &self.draft.blocks
    }

    #[must_use]
    pub fn native_uses(&self) -> Vec<(&str, &str, bool)> {
        let mut uses = Vec::new();
        for block in self.blocks() {
            block.native_uses(&mut uses);
        }
        uses
    }

    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    #[must_use]
    pub fn equations(&self) -> &[(Vec<usize>, EquationContainer)] {
        &self.equations
    }

    #[must_use]
    pub fn paper_mint(&self) -> Option<&SlotPaperMint> {
        self.draft.paper_mint.as_ref()
    }

    #[must_use]
    pub fn handle_mints(&self) -> &[SlotPaperMint] {
        &self.draft.handle_mints
    }

    #[must_use]
    pub fn equation_mints(&self) -> &[SlotPaperMint] {
        &self.draft.equation_mints
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SlotFault {
    Schema,
    Identity,
    ChildOwner,
    ChildOrder {
        index: usize,
    },
    UnsupportedRun {
        index: usize,
    },
    Equation {
        index: usize,
        fault: EquationAdmissionFault,
    },
    GrantKey {
        child: usize,
        constant: usize,
    },
    Source(ImportFault),
    SourceSelection,
    SourceAccounting,
    SourceEvent,
    SourceMint,
    SourceBlock {
        index: usize,
    },
    SourceContent {
        index: usize,
    },
}

/// One maximal interval admitted by the same native grammar and source transfer check.
#[derive(Clone, Debug, Serialize)]
pub struct SlotInterval {
    pub unit: String,
    pub first: usize,
    pub last: usize,
    pub blocks: Vec<SlotIntervalBlock>,
    pub stopping_condition: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SlotIntervalBlock {
    pub kind: super::BlockKind,
    pub first: usize,
    pub last: usize,
}

impl std::fmt::Display for SlotFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for SlotFault {}

fn merges_tex_text(text: &str) -> bool {
    text.chars().zip(text.chars().skip(1)).any(|(left, right)| {
        (matches!(left, '-' | '—') && matches!(right, '-' | '—'))
            || (matches!(left, '\'' | '’') && matches!(right, '\'' | '’' | '”'))
            || (left == '`' && matches!(right, '`' | '“'))
            || (matches!(left, '!' | '?') && matches!(right, '`' | '“'))
    })
}

fn paragraph_semantic(run: &SlotRun) -> bool {
    matches!(
        run,
        SlotRun::Gloss { .. }
            | SlotRun::Quoted { .. }
            | SlotRun::GradeWord { .. }
            | SlotRun::RegisterName { .. }
            | SlotRun::Virtue { .. }
            | SlotRun::VisibleHandle { .. }
            | SlotRun::BibliographyCitation { .. }
            | SlotRun::CompanionReference { .. }
            | SlotRun::Quad
            | SlotRun::QQuad
    ) || matches!(run, SlotRun::PaperTag { command, .. } if command == "\\ptg")
}

fn semantic_argument(children: &[SlotRun]) -> bool {
    !children.is_empty()
        && children.iter().all(|child| match child {
            SlotRun::Text(value) => {
                !value.trim().is_empty()
                    && !merges_tex_text(value)
                    && !value.chars().any(char::is_control)
            }
            SlotRun::Math { source } => {
                !source.trim().is_empty() && !source.chars().any(char::is_control)
            }
            SlotRun::Style { children, .. } => valid_runs(children, true),
            _ => false,
        })
}

fn valid_prose_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_'))
}

fn semantic_run(run: &SlotRun, companion: bool) -> bool {
    match run {
        SlotRun::GradeWord { word } => matches!(
            word.as_str(),
            "nec" | "feas" | "cont" | "cont-anch" | "cont-comm"
        ),
        SlotRun::RegisterName { word } => word == "[econ]",
        SlotRun::Gloss { term, explanation } => {
            companion && semantic_argument(term) && semantic_argument(explanation)
        }
        SlotRun::Quoted { children } => {
            matches!(children.as_slice(), [SlotRun::Math { .. }]) && semantic_argument(children)
        }
        SlotRun::Virtue {
            word,
            companion: external,
        } => {
            companion == *external
                && !word.is_empty()
                && word.bytes().all(|b| b.is_ascii_lowercase())
        }
        SlotRun::VisibleHandle { key } => !companion && valid_prose_key(key),
        SlotRun::PaperTag { command, key, .. } => {
            companion && command == "\\ptg" && valid_prose_key(key)
        }
        SlotRun::CompanionReference { command, star, key } => {
            companion
                && valid_prose_key(key)
                && (matches!(command.as_str(), "\\papercref" | "\\papertitlecref")
                    || (command == "\\psee" && !star))
        }
        SlotRun::BibliographyCitation { command, keys } => {
            let mut seen = std::collections::BTreeSet::new();
            matches!(command.as_str(), "\\textcite" | "\\parencite")
                && !keys.is_empty()
                && keys.iter().all(|key| {
                    seen.insert(key.to_ascii_lowercase())
                        && key.split_once(':').is_some_and(|(prefix, name)| {
                            matches!(prefix, "a" | "foil")
                                && !name.is_empty()
                                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                        })
                })
        }
        SlotRun::Quad | SlotRun::QQuad => true,
        _ => false,
    }
}

fn paragraph_runs(runs: &[SlotRun]) -> &[SlotRun] {
    if let [prefix, prose @ ..] = runs
        && prefix.paragraph_prefix().is_some()
    {
        if prose.iter().any(|item| {
            matches!(
                item,
                SlotRun::InvisibleHandle { .. } | SlotRun::ParagraphLayout(_)
            )
        }) {
            return &[];
        }
        prose
    } else {
        runs
    }
}

fn after_handles(runs: &[SlotRun], index: usize) -> bool {
    index > 0
        && index + 1 < runs.len()
        && runs[index].paragraph_prefix().is_some()
        && runs[..index]
            .iter()
            .all(|item| matches!(item, SlotRun::InvisibleHandle { .. }))
}

impl SlotStyle {
    /// Admit ordinary style children and the two observed complete styled operands.
    #[must_use]
    pub fn admits_children(self, children: &[SlotRun]) -> bool {
        match (self, children) {
            (Self::Emphasis, [SlotRun::Math { source }, SlotRun::Text(tail)]) => {
                source == "i" && tail == "'s"
            }
            (
                Self::Strong,
                [
                    SlotRun::Text(left),
                    SlotRun::Math { source },
                    SlotRun::Text(right),
                ],
            ) => left == "held " && source == r"\heldweight" && right == " at rest",
            _ => valid_runs(children, true),
        }
    }
}

fn valid_mention(text: &str) -> bool {
    text == r"\RegisterVariance"
        || !text.is_empty()
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn valid_runs(runs: &[SlotRun], inside_style: bool) -> bool {
    if runs.is_empty() {
        return false;
    }
    let mut adjacent_text = String::new();
    let mut visible = false;
    let mut prefixed = false;
    for (index, run) in runs.iter().enumerate() {
        match run {
            SlotRun::ParagraphLayout(_) => {
                if prefixed || inside_style || !after_handles(runs, index) {
                    return false;
                }
                prefixed = true;
                visible = true;
            }
            SlotRun::InvisibleHandle { key } => {
                if inside_style
                    || visible
                    || key.is_empty()
                    || !key.bytes().all(|byte| {
                        byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_')
                    })
                {
                    return false;
                }
            }
            SlotRun::Text(text) => {
                if text.is_empty() || text.chars().any(char::is_control) {
                    return false;
                }
                adjacent_text.push_str(text);
                visible = true;
            }
            SlotRun::Mention(text) => {
                if merges_tex_text(&adjacent_text) || inside_style || !valid_mention(text) {
                    return false;
                }
                adjacent_text.clear();
                visible = true;
            }
            SlotRun::Math { source } => {
                if merges_tex_text(&adjacent_text) || inside_style || source.trim().is_empty() {
                    return false;
                }
                adjacent_text.clear();
                visible = true;
            }
            SlotRun::Style { kind, children } => {
                if merges_tex_text(&adjacent_text)
                    || inside_style
                    || !kind.admits_children(children)
                {
                    return false;
                }
                adjacent_text.clear();
                visible = true;
            }
            SlotRun::Gloss { .. }
            | SlotRun::Quoted { .. }
            | SlotRun::GradeWord { .. }
            | SlotRun::RegisterName { .. }
            | SlotRun::Virtue { .. }
            | SlotRun::VisibleHandle { .. }
            | SlotRun::BibliographyCitation { .. }
            | SlotRun::CompanionReference { .. }
            | SlotRun::Quad
            | SlotRun::QQuad
            | SlotRun::ControlSpace
            | SlotRun::EnSpace => {
                if inside_style || merges_tex_text(&adjacent_text) {
                    return false;
                }
                adjacent_text.clear();
                visible = true;
            }
            SlotRun::PaperTag { command, key, .. } | SlotRun::Reference { command, key } => {
                let allowed = match run {
                    SlotRun::PaperTag { .. } => matches!(command.as_str(), "\\ftag" | "\\ptg"),
                    _ => matches!(command.as_str(), "\\see" | "\\zcref"),
                };
                if !allowed
                    || inside_style
                    || merges_tex_text(&adjacent_text)
                    || !valid_prose_key(key)
                {
                    return false;
                }
                adjacent_text.clear();
                visible = true;
            }
        }
    }
    !merges_tex_text(&adjacent_text)
}

fn has_invisible_handle(runs: &[SlotRun]) -> bool {
    runs.iter().any(|run| match run {
        SlotRun::InvisibleHandle { .. } => true,
        SlotRun::Style { children, .. } => has_invisible_handle(children),
        SlotRun::PaperTag { .. }
        | SlotRun::Text(_)
        | SlotRun::Mention(_)
        | SlotRun::Math { .. }
        | SlotRun::Gloss { .. }
        | SlotRun::Quoted { .. }
        | SlotRun::GradeWord { .. }
        | SlotRun::RegisterName { .. }
        | SlotRun::Virtue { .. }
        | SlotRun::VisibleHandle { .. }
        | SlotRun::BibliographyCitation { .. }
        | SlotRun::CompanionReference { .. }
        | SlotRun::ParagraphLayout(_)
        | SlotRun::ControlSpace
        | SlotRun::EnSpace
        | SlotRun::Quad
        | SlotRun::QQuad
        | SlotRun::Reference { .. } => false,
    })
}

fn has_paper_tag(runs: &[SlotRun]) -> bool {
    runs.iter().any(|run| match run {
        SlotRun::PaperTag { .. } | SlotRun::InvisibleHandle { .. } => true,
        SlotRun::Style { children, .. } => has_paper_tag(children),
        SlotRun::Text(_)
        | SlotRun::Mention(_)
        | SlotRun::Math { .. }
        | SlotRun::Gloss { .. }
        | SlotRun::Quoted { .. }
        | SlotRun::GradeWord { .. }
        | SlotRun::RegisterName { .. }
        | SlotRun::Virtue { .. }
        | SlotRun::VisibleHandle { .. }
        | SlotRun::BibliographyCitation { .. }
        | SlotRun::CompanionReference { .. }
        | SlotRun::ParagraphLayout(_)
        | SlotRun::ControlSpace
        | SlotRun::EnSpace
        | SlotRun::Quad
        | SlotRun::QQuad
        | SlotRun::Reference { .. } => false,
    })
}

fn result_mint(draft: &SlotDraft, target: &str, key: &str, source: &str) -> bool {
    matches!(&draft.paper_mint, Some(mint)
        if mint.selector == target && mint.key == key
            && mint.declaration.file == source && mint.placement.file == source)
}

fn checked_handles(draft: &SlotDraft, handles: &[&String], source: &str) -> bool {
    let unique: std::collections::BTreeSet<_> = handles.iter().copied().collect();
    (handles.is_empty() || draft.document == "paper-pilot")
        && unique.len() == handles.len()
        && handles.len() == draft.handle_mints.len()
        && handles.iter().zip(&draft.handle_mints).all(|(key, mint)| {
            mint.key == **key
                && mint.selector == **key
                && mint.declaration.file == source
                && mint.placement.file == source
        })
}

/// Admit the native grammar and resolve every inherited child without reading old source bytes.
/// # Errors
/// Refuses an unsupported mode, child order, run or missing checked child owner.
#[allow(clippy::too_many_lines)] // Result and heading forms share one admission boundary.
pub fn admit_slot(
    draft: SlotDraft,
    source: &str,
    has_child: impl Fn(&str, &str, &str) -> bool,
) -> Result<CheckedSlot, SlotFault> {
    admit_slot_inner(draft, source, has_child, None)
}

/// Admit source-located equations using the caller's checked notation parser.
/// # Errors
/// Refuses a leaf, equation shape, source owner, or slot form at its checked boundary.
pub fn admit_slot_with_equations(
    draft: SlotDraft,
    source: &str,
    has_child: impl Fn(&str, &str, &str) -> bool,
    parse_math: &mut impl FnMut(&str) -> Result<crate::ExprDraft, String>,
) -> Result<CheckedSlot, SlotFault> {
    admit_slot_inner(draft, source, has_child, Some(parse_math))
}

fn ungranted_leaf(
    leaf: &str,
    parser: &mut EquationLeafParser<'_>,
) -> Result<crate::ExprDraft, String> {
    checked_leaf(leaf, &BTreeSet::new(), parser)
}

fn checked_leaf(
    leaf: &str,
    spend_mask: &BTreeSet<String>,
    parser: &mut EquationLeafParser<'_>,
) -> Result<crate::ExprDraft, String> {
    // ADR 088 checks the trailing condition again with its appendix owner at projection.
    let body = leaf
        .strip_suffix(r"\text{defined where }\caringcovector{i}{j}\neq0")
        .filter(|prefix| prefix.contains(r"\quoted"))
        .unwrap_or(leaf);
    let (scope, pure) = super::scoped_operand(body, true)?;
    if scope == Some(super::MathScope::Grant) && !spend_mask.contains("c:nu") {
        return Err("ungranted relation".into());
    }
    parser(&pure)
}

fn stored_display(
    index: usize,
    equation: &super::EquationDraft,
    parse: &mut EquationLeafParser<'_>,
) -> Result<EquationContainer, SlotFault> {
    let prepared = EquationContainer::prepare_display(equation.clone(), None, parse);
    prepared.map_err(|(site, reason)| SlotFault::Equation {
        index,
        fault: EquationAdmissionFault::Leaf { site, reason },
    })
}

type EquationLeafParser<'a> = dyn FnMut(&str) -> Result<crate::ExprDraft, String> + 'a;

#[allow(clippy::too_many_lines)] // Admission validates each block family at one boundary.
fn admit_slot_inner(
    draft: SlotDraft,
    source: &str,
    has_child: impl Fn(&str, &str, &str) -> bool,
    mut parse_math: Option<&mut EquationLeafParser<'_>>,
) -> Result<CheckedSlot, SlotFault> {
    if draft.schema != 1 {
        return Err(SlotFault::Schema);
    }
    let result_slot = matches!(draft.blocks.as_slice(), [SlotBlock::Result { .. }]);
    let econ_slot =
        matches!(draft.blocks.as_slice(), [SlotBlock::Use { role, .. }] if role == "econ");
    let unaddressed = matches!(
        draft.blocks.as_slice(),
        [SlotBlock::Table { .. }
            | SlotBlock::Refrain { .. }
            | SlotBlock::AppBlock { .. }
            | SlotBlock::Gateway { .. }
            | SlotBlock::RefrainBody { .. }
            | SlotBlock::FormalNote { .. }
            | SlotBlock::Itemize { .. }
            | SlotBlock::SeriesList { .. }
            | SlotBlock::Statement { .. }
            | SlotBlock::Epist { .. }]
    );
    let headed = matches!(draft.blocks.first(), Some(SlotBlock::Heading { .. }));
    let heading_only = matches!(draft.blocks.as_slice(), [SlotBlock::Heading { .. }]);
    let paragraph_id = draft.id.strip_prefix("sec:corpus:").is_some_and(|suffix| {
        suffix.len() == 64
            && suffix
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
    });
    if !(if result_slot {
        draft.id.starts_with("result:")
            && crate::units::label_name(&draft.id)
            && draft.document == "paper-pilot"
    } else if unaddressed {
        draft.id.starts_with("block:") && crate::units::label_name(&draft.id)
    } else if headed {
        matches!(draft.document.as_str(), "paper-pilot" | "explainer-pilot")
            && (draft.document == "paper-pilot" || draft.id.starts_with("sec:"))
            && (crate::units::label_name(&draft.id)
                || (heading_only
                    && (paragraph_id
                        || matches!(draft.blocks.first(), Some(SlotBlock::Heading { label, .. }) if !label.is_empty() && label == &draft.id && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_'))))))
    } else {
        paragraph_id
    }) || !matches!(draft.document.as_str(), "paper-pilot" | "explainer-pilot")
        || draft.composition != "corpus-slot"
        || draft.language != "en"
    {
        return Err(SlotFault::Identity);
    }
    let equation_keys: std::collections::BTreeSet<_> = draft
        .blocks
        .iter()
        .flat_map(|block| {
            let equations: Vec<_> = match block {
                SlotBlock::Equation { draft } => vec![draft],
                SlotBlock::SeriesList { items } => items
                    .iter()
                    .flat_map(|item| &item.children)
                    .filter_map(|child| match child {
                        ResultChild::Equation(draft) => Some(draft),
                        _ => None,
                    })
                    .collect(),
                SlotBlock::AppBlock { children, .. }
                | SlotBlock::Statement { children, .. }
                | SlotBlock::Result { children, .. } => children
                    .iter()
                    .flat_map(ResultChild::leaves)
                    .filter_map(|child| match child {
                        ResultChild::Equation(draft) => Some(draft),
                        ResultChild::Paragraph(_) | ResultChild::Block(_) => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            equations
                .into_iter()
                .flat_map(|equation| {
                    equation.rows.iter().flat_map(|row| {
                        row.label
                            .iter()
                            .map(|label| label.key.as_str())
                            .chain(row.tag.iter().map(|tag| tag.key.as_str()))
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let mut mint_keys = std::collections::BTreeSet::new();
    if !draft.equation_mints.is_empty()
        && (draft.document != "paper-pilot" || draft.language != "en")
        || draft.equation_mints.iter().any(|mint| {
            !mint_keys.insert(mint.key.as_str())
                || !equation_keys.contains(mint.key.as_str())
                || mint.selector != mint.key
                || mint.declaration.file != source
                || mint.placement.file != source
                || draft
                    .paper_mint
                    .as_ref()
                    .is_some_and(|paper| paper.key == mint.key)
                || draft
                    .handle_mints
                    .iter()
                    .any(|handle| handle.key == mint.key)
        })
    {
        return Err(SlotFault::SourceMint);
    }
    let mut checked_equations = Vec::new();
    if let [SlotBlock::Gateway { key, title }] = draft.blocks.as_slice() {
        if draft.document != "paper-pilot"
            || !super::import::equation_key(key)
            || !result_mint(&draft, key, key, source)
            || !draft.handle_mints.is_empty()
            || !matches!(title.as_slice(), [SlotRun::Text(value)] if !value.trim().is_empty())
            || !valid_runs(title, false)
        {
            return Err(SlotFault::SourceMint);
        }
        return Ok(CheckedSlot {
            draft,
            source: source.into(),
            equations: checked_equations,
        });
    }
    if let [
        container @ (SlotBlock::Result { children, .. }
        | SlotBlock::AppBlock { children, .. }
        | SlotBlock::Statement { children, .. }
        | SlotBlock::Epist { children, .. }),
    ] = draft.blocks.as_slice()
    {
        let mut spend_mask = BTreeSet::new();
        if let SlotBlock::Result {
            header,
            grade,
            grade_gap,
            effects,
            ..
        } = container
        {
            let valid_mint = match header {
                SlotResultHeader::Registered { target, key } => {
                    result_mint(&draft, target, key, source)
                }
                SlotResultHeader::Unbacked { .. } | SlotResultHeader::TitleOnly { .. } => {
                    draft.paper_mint.is_none()
                }
            };
            let handles: Vec<_> = children
                .iter()
                .filter_map(|child| match child {
                    ResultChild::Paragraph(runs) => Some(runs),
                    _ => None,
                })
                .flatten()
                .filter_map(|run| match run {
                    SlotRun::VisibleHandle { key } => Some(key),
                    _ => None,
                })
                .collect();
            if !valid_mint || !checked_handles(&draft, &handles, source) {
                return Err(SlotFault::SourceMint);
            }
            let valid_title = match header {
                SlotResultHeader::Registered { .. } => true,
                SlotResultHeader::Unbacked { title, .. }
                | SlotResultHeader::TitleOnly { title } => {
                    !title.trim().is_empty()
                        && !title.contains([
                            '\\', '$', '{', '}', '%', '#', '&', '^', '_', '~', '\n', '\r',
                        ])
                }
            };
            spend_mask = super::containers::result_scope(effects)
                .ok_or(SlotFault::ChildOrder { index: 0 })?;
            if !valid_title
                || header.key().is_some_and(|key| {
                    key.is_empty()
                        || !key.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_')
                        })
                })
                || *grade_gap && grade.is_none()
                || children.is_empty()
            {
                return Err(SlotFault::ChildOrder { index: 0 });
            }
        } else {
            let (label, title) = match container {
                SlotBlock::Statement { label, title, .. } => (label, title),
                SlotBlock::AppBlock { key, title, .. }
                    if draft.document == "paper-pilot" && !key.is_empty() =>
                {
                    (key, title)
                }
                SlotBlock::Epist {
                    label,
                    title,
                    reference,
                    ..
                } if draft.document == "paper-pilot"
                    && !label.is_empty()
                    && super::import::equation_key(reference)
                    && label != reference =>
                {
                    (label, title)
                }
                _ => return Err(SlotFault::ChildOrder { index: 0 }),
            };
            if !draft.handle_mints.is_empty()
                || if draft.document == "explainer-pilot" {
                    if label.is_empty() {
                        draft.paper_mint.is_some()
                    } else {
                        !matches!(
                            label.as_str(),
                            "xstmt:plain"
                                | "xstmt:comovement"
                                | "xstmt:converter"
                                | "xstmt:fact"
                                | "xstmt:fidelity"
                                | "xstmt:sweep"
                                | "xstmt:verdict"
                                | "xstmt:place"
                        ) || !result_mint(&draft, label, label, source)
                    }
                } else if label.is_empty() {
                    draft.paper_mint.is_some()
                } else {
                    !result_mint(&draft, label, label, source)
                }
            {
                return Err(SlotFault::SourceMint);
            }
            if !matches!(title.as_slice(), [SlotRun::Text(value)] if !value.trim().is_empty()
                && !value.contains(['\\', '$', '{', '}', '%', '#', '&', '^', '_', '~', '\n', '\r']))
                || (!label.is_empty() && !super::import::equation_key(label))
                || !valid_runs(title, false)
                || title.iter().any(paragraph_semantic)
                || has_invisible_handle(title)
                || children.is_empty()
            {
                return Err(SlotFault::ChildOrder { index: 0 });
            }
        }
        let mut owners = std::collections::BTreeSet::new();
        for (index, child) in children.iter().enumerate() {
            match child {
                ResultChild::Block(_) if matches!(container, SlotBlock::AppBlock { .. }) => {
                    return Err(SlotFault::ChildOrder { index });
                }
                ResultChild::Block(block) => {
                    if matches!(container, SlotBlock::Result { .. })
                        && let SlotBlock::Granting {
                            constants,
                            explanation,
                            children,
                        } = block.as_ref()
                    {
                        let mut available =
                            grant_mask(constants).map_err(|constant| SlotFault::GrantKey {
                                child: index,
                                constant,
                            })?;
                        if children.is_empty() || (!explanation.is_empty() && !valid_runs(explanation, false)) || explanation.iter().any(|run| !matches!(run, SlotRun::Text(value) if !value.contains([']','[']))) || has_invisible_handle(explanation) {
                            return Err(SlotFault::ChildOrder { index });
                        }
                        for (position, nested) in children.iter().enumerate() {
                            match nested {
                                ResultChild::Paragraph(runs)
                                    if valid_runs(runs, false)
                                        && !runs.iter().any(paragraph_semantic)
                                        && !has_invisible_handle(runs) => {}
                                ResultChild::Equation(equation) => {
                                    let parser = parse_math
                                        .as_deref_mut()
                                        .ok_or(SlotFault::UnsupportedRun { index })?;
                                    let mut inside = |leaf: &str| {
                                        let (scope, pure) = super::scoped_operand(leaf, true)?;
                                        // ADR 082 bounds admission to one relation per grant.
                                        // Native TeX logs every use until the group closes.
                                        if scope == Some(super::MathScope::Grant)
                                            && !spend_mask.contains("c:nu")
                                            && !available.remove("c:nu")
                                        {
                                            return Err(
                                                "missing or repeated converter grant".into()
                                            );
                                        }
                                        parser(&pure)
                                    };
                                    let checked = stored_display(index, equation, &mut inside)?;
                                    checked_equations.push((vec![0, index, position], checked));
                                }
                                _ => return Err(SlotFault::ChildOrder { index }),
                            }
                        }
                        continue;
                    }
                    let SlotBlock::Use { unit, role } = block.as_ref() else {
                        return Err(SlotFault::ChildOrder { index });
                    };
                    if role != "paragraph" || unit == &draft.id || !owners.insert(unit) {
                        return Err(SlotFault::ChildOrder { index });
                    }
                    if !has_child(unit, &draft.document, &draft.language) {
                        return Err(SlotFault::ChildOwner);
                    }
                }
                ResultChild::Paragraph(runs)
                    if valid_runs(paragraph_runs(runs), false)
                        && paragraph_runs(runs).iter().all(|run| match run {
                            SlotRun::Virtue {
                                companion: false, ..
                            } => {
                                matches!(container, SlotBlock::Statement { .. })
                                    && semantic_run(run, false)
                            }
                            SlotRun::VisibleHandle { .. } => {
                                matches!(container, SlotBlock::Result { .. })
                                    && semantic_run(run, false)
                            }
                            _ => !paragraph_semantic(run),
                        })
                        && !has_invisible_handle(runs) => {}
                ResultChild::Equation(_) if matches!(container, SlotBlock::Epist { .. }) => {
                    return Err(SlotFault::ChildOrder { index });
                }
                ResultChild::Equation(equation) => {
                    let parser = parse_math
                        .as_deref_mut()
                        .ok_or(SlotFault::UnsupportedRun { index })?;
                    let checked = stored_display(index, equation, &mut |leaf| {
                        checked_leaf(leaf, &spend_mask, parser)
                    })?;
                    checked_equations.push((vec![0, index], checked));
                }
                ResultChild::Paragraph(_) => return Err(SlotFault::UnsupportedRun { index }),
            }
        }
        return Ok(CheckedSlot {
            draft,
            source: source.into(),
            equations: checked_equations,
        });
    }
    if draft.paper_mint.is_some() {
        return Err(SlotFault::SourceMint);
    }
    let mut handles: Vec<_> = draft
        .blocks
        .iter()
        .filter_map(|block| match block {
            SlotBlock::Paragraph { runs } => Some(runs),
            _ => None,
        })
        .flat_map(|runs| runs.iter())
        .filter_map(|run| match run {
            SlotRun::InvisibleHandle { key } | SlotRun::VisibleHandle { key } => Some(key),
            _ => None,
        })
        .collect();
    if let [SlotBlock::SeriesList { items }] = draft.blocks.as_slice() {
        handles.extend(items.iter().map(|item| &item.key));
    }
    if !checked_handles(&draft, &handles, source) {
        return Err(SlotFault::SourceMint);
    }
    if let [
        SlotBlock::RefrainBody {
            companion,
            label,
            runs,
        },
    ] = draft.blocks.as_slice()
    {
        if !label.is_empty()
            || *companion != (draft.document == "explainer-pilot")
            || !valid_runs(runs, false)
            || runs
                .iter()
                .any(|run| paragraph_semantic(run) && !semantic_run(run, *companion))
        {
            return Err(SlotFault::UnsupportedRun { index: 0 });
        }
        return Ok(CheckedSlot {
            draft,
            source: source.into(),
            equations: checked_equations,
        });
    }
    if let [SlotBlock::FormalNote { layout, runs }] = draft.blocks.as_slice() {
        if draft.document != "explainer-pilot"
            || !layout.is_empty()
                && !matches!(layout.as_slice(), [one] if one == "stretch=2em")
                && !matches!(layout.as_slice(), [one, two] if one == "stretch=2em" && two == "wholewords")
            || !valid_runs(runs, false)
        {
            return Err(SlotFault::UnsupportedRun { index: 0 });
        }
        for (index, run) in runs.iter().enumerate() {
            if matches!(run, SlotRun::PaperTag { command, .. } if command != r"\ptg")
                || matches!(run, SlotRun::CompanionReference { command, star, .. }
                    if *star != (command == r"\papertitlecref"))
                || paragraph_semantic(run) && !semantic_run(run, true)
            {
                return Err(SlotFault::UnsupportedRun { index });
            }
        }
        return Ok(CheckedSlot {
            draft,
            source: source.into(),
            equations: checked_equations,
        });
    }
    if let [SlotBlock::Refrain { quoted, unit }] = draft.blocks.as_slice() {
        if !unit.strip_prefix("sec:refrain:").is_some_and(|slug| {
            slug.contains('-')
                && !slug.starts_with('-')
                && !slug.ends_with('-')
                && slug
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        }) || *quoted != (draft.document == "explainer-pilot")
        {
            return Err(SlotFault::ChildOrder { index: 0 });
        }
        if !has_child(unit, "paper-pilot", &draft.language) {
            return Err(SlotFault::ChildOwner);
        }
        return Ok(CheckedSlot {
            draft,
            source: source.into(),
            equations: checked_equations,
        });
    }
    if let [SlotBlock::SeriesList { items }] = draft.blocks.as_slice() {
        if draft.document != "paper-pilot"
            || draft.paper_mint.is_some()
            || items.is_empty()
            || draft.handle_mints.len() != items.len()
        {
            return Err(SlotFault::SourceMint);
        }
        let mut keys = std::collections::BTreeSet::new();
        for (index, (item, mint)) in items.iter().zip(&draft.handle_mints).enumerate() {
            if !item.family.owns(&item.key)
                || !keys.insert(&item.key)
                || mint.selector != item.key
                || mint.key != item.key
                || mint.declaration.file != source
                || mint.placement.file != source
            {
                return Err(SlotFault::SourceMint);
            }
            if !valid_runs(&item.title, false)
                || item.title.iter().any(paragraph_semantic)
                || has_invisible_handle(&item.title)
                || item.children.is_empty()
            {
                return Err(SlotFault::ChildOrder { index });
            }
            for (position, child) in item.children.iter().enumerate() {
                match child {
                    ResultChild::Paragraph(runs)
                        if valid_runs(paragraph_runs(runs), false)
                            && !paragraph_runs(runs).iter().any(paragraph_semantic)
                            && !has_invisible_handle(runs) => {}
                    ResultChild::Equation(equation) => {
                        let parser = parse_math
                            .as_deref_mut()
                            .ok_or(SlotFault::UnsupportedRun { index })?;
                        let checked = stored_display(index, equation, &mut |leaf| {
                            ungranted_leaf(leaf, parser)
                        })?;
                        checked_equations.push((vec![0, index, position], checked));
                    }
                    _ => return Err(SlotFault::ChildOrder { index }),
                }
            }
        }
        return Ok(CheckedSlot {
            draft,
            source: source.into(),
            equations: checked_equations,
        });
    }
    if let [SlotBlock::Itemize { items }] = draft.blocks.as_slice() {
        if draft.document != "explainer-pilot" || items.is_empty() {
            return Err(SlotFault::ChildOrder { index: 0 });
        }
        for (index, paragraphs) in items.iter().enumerate() {
            if paragraphs.is_empty() {
                return Err(SlotFault::ChildOrder { index });
            }
            for runs in paragraphs {
                if !valid_runs(runs, false)
                    || runs.iter().any(paragraph_semantic)
                    || has_paper_tag(runs)
                {
                    return Err(SlotFault::UnsupportedRun { index });
                }
            }
        }
        return Ok(CheckedSlot {
            draft,
            source: source.into(),
            equations: checked_equations,
        });
    }
    if draft.blocks.is_empty()
        || (!heading_only
            && !econ_slot
            && !draft.blocks.iter().any(|block| {
                matches!(
                    block,
                    SlotBlock::Paragraph { .. }
                        | SlotBlock::Table { .. }
                        | SlotBlock::Equation { .. }
                )
            }))
    {
        return Err(SlotFault::ChildOrder {
            index: draft.blocks.len(),
        });
    }
    if headed {
        match &draft.blocks[0] {
            SlotBlock::Heading {
                level,
                star,
                title,
                label,
            } if ((draft.document == "explainer-pilot"
                && level == "section"
                && !star
                && label == &draft.id)
                || (draft.document == "explainer-pilot"
                    && heading_only
                    && level == "part"
                    && *star
                    && label.is_empty()
                    && paragraph_id)
                || (draft.document == "paper-pilot"
                    && heading_only
                    && (((level == "section" || level == "subsection")
                        && !star
                        && label == &draft.id)
                        || ((level == "part" || level == "coda")
                            && (level != "coda" || !star)
                            && label.is_empty()
                            && paragraph_id))))
                && matches!(title.as_slice(), [SlotRun::Text(text)] if !text.trim().is_empty()
                && !text.chars().any(|ch| matches!(ch, '{' | '}' | '\\' | '\n' | '\r'))
                && !merges_tex_text(text)) => {}
            _ => return Err(SlotFault::ChildOrder { index: 0 }),
        }
    }
    let mut children = std::collections::BTreeSet::new();
    for (index, block) in draft.blocks.iter().enumerate().skip(usize::from(headed)) {
        match block {
            SlotBlock::Use { unit, role }
                if (role == "paragraph"
                    || (role == "econ"
                        && draft.document == "paper-pilot"
                        && draft.blocks.len() == 1))
                    && unit != &draft.id =>
            {
                if !children.insert(unit) {
                    return Err(SlotFault::ChildOrder { index });
                }
                if !has_child(unit, &draft.document, &draft.language) {
                    return Err(SlotFault::ChildOwner);
                }
            }
            SlotBlock::Paragraph { runs }
                if !valid_runs(paragraph_runs(runs), false)
                    || runs.iter().any(|run| {
                        paragraph_semantic(run)
                            && !semantic_run(run, draft.document == "explainer-pilot")
                    }) =>
            {
                return Err(SlotFault::UnsupportedRun { index });
            }
            SlotBlock::Table {
                columns,
                header,
                rows,
            } => {
                if super::containers::table_grid(columns, header, rows).is_none() {
                    return Err(SlotFault::UnsupportedRun { index });
                }
            }
            SlotBlock::Paragraph { .. } => {}
            SlotBlock::Equation { draft: equation } => {
                let parser = parse_math
                    .as_deref_mut()
                    .ok_or(SlotFault::UnsupportedRun { index })?;
                let checked =
                    stored_display(index, equation, &mut |leaf| ungranted_leaf(leaf, parser))?;
                checked_equations.push((vec![index], checked));
            }
            _ => return Err(SlotFault::ChildOrder { index }),
        }
    }
    Ok(CheckedSlot {
        draft,
        source: source.into(),
        equations: checked_equations,
    })
}

fn decoded_text(value: &str, final_run: bool) -> String {
    let mut output = String::new();
    let mut whitespace = false;
    for ch in value.chars() {
        if ch.is_ascii_whitespace() {
            if !whitespace {
                output.push(' ');
            }
            whitespace = true;
        } else {
            output.push(ch);
            whitespace = false;
        }
    }
    if final_run && output.ends_with(' ') {
        output.pop();
    }
    output
}

fn imported_spacing(intent: &str) -> Option<SlotRun> {
    match intent {
        "control-space" => Some(SlotRun::ControlSpace),
        "en-space" => Some(SlotRun::EnSpace),
        "quad" => Some(SlotRun::Quad),
        "qquad" => Some(SlotRun::QQuad),
        _ => None,
    }
}

fn imported_runs(runs: &[Run], final_paragraph: bool, math: &[MathDraft]) -> Option<Vec<SlotRun>> {
    runs.iter()
        .enumerate()
        .map(|(index, run)| match run {
            Run::Text {
                decoded,
                spacing_intent,
            } if decoded == " " && spacing_intent != "source" => imported_spacing(spacing_intent),
            Run::Text {
                decoded,
                spacing_intent,
            } if spacing_intent == "source" => Some(SlotRun::Text(decoded_text(
                decoded,
                final_paragraph && index + 1 == runs.len(),
            ))),
            Run::Gloss { term, explanation } => Some(SlotRun::Gloss {
                term: imported_runs(term, false, math)?,
                explanation: imported_runs(explanation, false, math)?,
            }),
            Run::Quoted { children } => Some(SlotRun::Quoted {
                children: imported_runs(children, false, math)?,
            }),
            Run::GradeWord { word } => Some(SlotRun::GradeWord { word: word.clone() }),
            Run::RegisterName { word } => Some(SlotRun::RegisterName { word: word.clone() }),
            Run::Virtue { command, word } => Some(SlotRun::Virtue {
                word: word.clone(),
                companion: command == "\\papervirtue",
            }),
            Run::Citation {
                command,
                ordered_keys,
            } => Some(SlotRun::BibliographyCitation {
                command: command.clone(),
                keys: ordered_keys.clone(),
            }),
            Run::Handle {
                star: false,
                selector,
            } => Some(SlotRun::VisibleHandle {
                key: selector.clone(),
            }),
            Run::Reference { command, star, key } if command == "\\ptg" => {
                Some(SlotRun::PaperTag {
                    command: command.clone(),
                    star: *star,
                    key: key.clone(),
                })
            }
            Run::Reference { command, star, key }
                if matches!(
                    command.as_str(),
                    "\\papercref" | "\\papertitlecref" | "\\psee"
                ) =>
            {
                Some(SlotRun::CompanionReference {
                    command: command.clone(),
                    star: *star,
                    key: key.clone(),
                })
            }
            Run::Style { style, runs } => Some(SlotRun::Style {
                kind: match style.as_str() {
                    "textbf" => SlotStyle::Strong,
                    "emph" => SlotStyle::Emphasis,
                    _ => return None,
                },
                children: imported_runs(runs, false, math)?,
            }),
            Run::Tag { command, star, key } if command == "\\ftag" => Some(SlotRun::PaperTag {
                command: command.clone(),
                star: *star,
                key: key.clone(),
            }),
            Run::Handle {
                star: true,
                selector,
            } => Some(SlotRun::InvisibleHandle {
                key: selector.clone(),
            }),
            Run::Mention { text } => Some(SlotRun::Mention(text.clone())),
            Run::Math { local_key } => {
                let mut matches = math.iter().filter(|draft| &draft.local_key == local_key);
                let source = matches.next()?.source.clone();
                matches.next().is_none().then_some(SlotRun::Math { source })
            }
            Run::Reference {
                command,
                star: false,
                key,
            } if matches!(command.as_str(), "\\see" | "\\zcref") => Some(SlotRun::Reference {
                command: command.clone(),
                key: key.clone(),
            }),
            _ => None,
        })
        .collect()
}

fn checked_paragraph(layout: &[String], runs: &[Run], math: &[MathDraft]) -> Option<Vec<SlotRun>> {
    let mut decoded = imported_runs(runs, true, math)?;
    match layout {
        [] => {}
        [intent] => {
            let prefix = SlotRun::ParagraphLayout(intent.clone());
            prefix.paragraph_prefix()?;
            let at = decoded
                .iter()
                .take_while(|run| matches!(run, SlotRun::InvisibleHandle { .. }))
                .count();
            if decoded
                .iter()
                .any(|run| matches!(run, SlotRun::ParagraphLayout(_)))
            {
                return None;
            }
            decoded.insert(at, prefix);
        }
        _ => return None,
    }
    Some(decoded)
}

fn imported_child(block: &super::BlockDraft, label: &str, math: &[MathDraft]) -> Option<SlotBlock> {
    if block.status != BlockStatus::Decoded {
        return None;
    }
    match (&block.kind, &block.fields) {
        (
            BlockKind::Heading,
            BlockFields::Heading {
                level,
                star,
                title,
                label_selector: None,
            },
        ) if level == "\\section" && !star => Some(SlotBlock::Heading {
            level: "section".into(),
            star: false,
            title: imported_runs(title, false, math)?,
            label: label.into(),
        }),
        (BlockKind::Paragraph, BlockFields::Paragraph { layout, runs, .. }) => {
            Some(SlotBlock::Paragraph {
                runs: checked_paragraph(layout, runs, math)?,
            })
        }
        (BlockKind::ExistingNativeInclusion, BlockFields::NativeInclusion { unit, role, .. })
            if role == "paragraph" =>
        {
            Some(SlotBlock::Use {
                unit: unit.clone(),
                role: role.clone(),
            })
        }
        _ => None,
    }
}

fn awaiting_paragraph(children: &[SlotBlock], fault: &SlotFault) -> bool {
    matches!(fault, SlotFault::ChildOrder { index } if *index == children.len())
        && !children
            .iter()
            .any(|child| matches!(child, SlotBlock::Paragraph { .. }))
}

/// Report maximal, nonoverlapping source-boundary and slot-grammar admissible intervals.
#[must_use]
pub fn admitted_intervals(
    source: &SourceDraft,
    bytes: &[u8],
    has_child: impl Fn(&str, &str, &str) -> bool,
    heading_units: &BTreeSet<String>,
    derive_id: impl Fn(&SourceDraft, usize, usize) -> String,
) -> Vec<SlotInterval> {
    if !matches!(source.document.as_str(), "paper" | "explainer") || source.language != "en" {
        return Vec::new();
    }
    let mut intervals = headed_intervals(source, bytes, &has_child);
    let paragraphs = paragraph_intervals(
        source,
        bytes,
        &intervals,
        &has_child,
        heading_units,
        &derive_id,
    );
    intervals.extend(paragraphs);
    intervals.sort_by_key(|interval| interval.first);
    intervals
}

fn headed_intervals(
    source: &SourceDraft,
    bytes: &[u8],
    has_child: &impl Fn(&str, &str, &str) -> bool,
) -> Vec<SlotInterval> {
    let mut intervals = Vec::new();
    for (heading_index, heading) in source.blocks.iter().enumerate() {
        if source.document != "explainer" {
            break;
        }
        if !matches!(heading.kind, BlockKind::Heading) {
            continue;
        }
        let next_start = source
            .blocks
            .get(heading_index + 1)
            .map_or(bytes.len(), |next| next.site.start_byte);
        let labels: Vec<_> = source
            .metadata_targets
            .iter()
            .filter(|target| {
                target.source_command == "\\label"
                    && target.site.start_byte >= heading.site.start_byte
                    && target.site.start_byte < next_start
                    && target.selector == target.exact_key
            })
            .collect();
        let [label] = labels.as_slice() else {
            continue;
        };
        let Some(first_child) = imported_child(heading, &label.exact_key, &source.math) else {
            continue;
        };
        let mut children = vec![first_child];
        let mut best = None;
        let mut stop = "end of source".to_owned();
        for index in heading_index + 1..source.blocks.len() {
            let block = &source.blocks[index];
            let Some(child) = imported_child(block, &label.exact_key, &source.math) else {
                stop = format!(
                    "{}:{} {:?} {:?}",
                    source.path, block.site.start_line, block.kind, block.status
                );
                break;
            };
            children.push(child);
            let last = source.blocks.get(index + 1).map_or_else(
                || bytes.split(|byte| *byte == b'\n').count(),
                |next| next.site.start_line.saturating_sub(1),
            );
            let candidate = SlotDraft {
                schema: 1,
                id: label.exact_key.clone(),
                document: "explainer-pilot".into(),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint: None,
                handle_mints: Vec::new(),
                equation_mints: Vec::new(),
                blocks: children.clone(),
            };
            let checked = match admit_slot(candidate, &source.path, has_child) {
                Ok(checked) => checked,
                Err(fault) if awaiting_paragraph(&children, &fault) => {
                    continue;
                }
                Err(fault) => {
                    stop = format!("{}:{} {fault}", source.path, block.site.start_line);
                    break;
                }
            };
            if let Err(fault) = check_transfer(
                &checked,
                source,
                &source.path,
                bytes,
                heading.site.start_line,
                last,
            ) {
                stop = format!("{}:{} {fault}", source.path, block.site.start_line);
                break;
            }
            let selected = headed_interval_blocks(source, heading_index, index, last);
            best = Some(SlotInterval {
                unit: label.exact_key.clone(),
                first: heading.site.start_line,
                last,
                blocks: selected,
                stopping_condition: String::new(),
            });
        }
        if let Some(mut interval) = best {
            interval.stopping_condition = stop;
            intervals.push(interval);
        }
    }
    intervals
}

fn headed_interval_blocks(
    source: &SourceDraft,
    heading_index: usize,
    end_index: usize,
    last: usize,
) -> Vec<SlotIntervalBlock> {
    source.blocks[heading_index..=end_index]
        .iter()
        .enumerate()
        .map(|(offset, selected)| SlotIntervalBlock {
            kind: selected.kind.clone(),
            first: selected.site.start_line,
            last: source
                .blocks
                .get(heading_index + offset + 1)
                .map_or(last, |next| next.site.start_line.saturating_sub(1)),
        })
        .collect()
}

#[allow(clippy::too_many_lines)] // The source-accounting walk keeps each refusal adjacent to its boundary.
fn paragraph_intervals(
    source: &SourceDraft,
    bytes: &[u8],
    intervals: &[SlotInterval],
    has_child: &impl Fn(&str, &str, &str) -> bool,
    heading_units: &BTreeSet<String>,
    derive_id: &impl Fn(&SourceDraft, usize, usize) -> String,
) -> Vec<SlotInterval> {
    let mut selected = Vec::new();
    for index in 0..source.blocks.len() {
        let first_block = &source.blocks[index];
        if first_block.kind != BlockKind::Paragraph
            || inside_intervals(intervals, first_block.site.start_line)
            || inside_intervals(&selected, first_block.site.start_line)
        {
            continue;
        }
        let Some(boundary) = source
            .paragraph_boundaries
            .iter()
            .find(|entry| entry.block_index == index)
        else {
            continue;
        };
        if !matches!(
            boundary.left,
            ParagraphEdge::Blank | ParagraphEdge::HeadingTail | ParagraphEdge::NativeHeadingTail
        ) {
            continue;
        }
        let mut children = Vec::new();
        let mut best = None;
        let mut stop = "end of source".to_owned();
        for end_index in index..source.blocks.len() {
            let block = &source.blocks[end_index];
            if inside_intervals(intervals, block.site.start_line) {
                stop = "existing headed interval".into();
                break;
            }
            let Some(child) = imported_child(block, "", &source.math) else {
                stop = format!(
                    "{}:{} {:?} {:?}",
                    source.path, block.site.start_line, block.kind, block.status
                );
                break;
            };
            children.push(child);
            let first = first_block.site.start_line;
            let last = block.site.end_line;
            let Some(begin) = line_start(bytes, first) else {
                break;
            };
            let end = line_start(bytes, last + 1).unwrap_or(bytes.len());
            let id = derive_id(source, begin, end);
            let candidate = SlotDraft {
                schema: 1,
                id: id.clone(),
                document: format!("{}-pilot", source.document),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint: None,
                handle_mints: Vec::new(),
                equation_mints: Vec::new(),
                blocks: children.clone(),
            };
            let checked = match admit_slot(candidate, &source.path, has_child) {
                Ok(checked) => checked,
                Err(fault) => {
                    stop = format!("{}:{} {fault}", source.path, block.site.start_line);
                    break;
                }
            };
            if let Err(fault) = check_transfer_with_headings(
                &checked,
                source,
                &source.path,
                bytes,
                first,
                last,
                heading_units,
            ) {
                stop = format!("{}:{} {fault}", source.path, block.site.start_line);
                break;
            }
            best = Some(SlotInterval {
                unit: id,
                first,
                last,
                blocks: source.blocks[index..=end_index]
                    .iter()
                    .enumerate()
                    .map(|(offset, child)| SlotIntervalBlock {
                        kind: child.kind.clone(),
                        first: child.site.start_line,
                        last: source
                            .blocks
                            .get(index + offset + 1)
                            .filter(|_| index + offset < end_index)
                            .map_or(child.site.end_line, |next| {
                                next.site.start_line.saturating_sub(1)
                            }),
                    })
                    .collect(),
                stopping_condition: String::new(),
            });
        }
        if let Some(mut interval) = best {
            interval.stopping_condition = stop;
            selected.push(interval);
        }
    }
    selected
}

fn inside_intervals(intervals: &[SlotInterval], line: usize) -> bool {
    intervals
        .iter()
        .any(|interval| interval.first <= line && line <= interval.last)
}

fn line_start(bytes: &[u8], line: usize) -> Option<usize> {
    if line == 1 {
        return Some(0);
    }
    bytes
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte == b'\n')
        .nth(line - 2)
        .map(|(index, _)| index + 1)
}

fn preceding_line(text: &str, at: usize) -> Option<(usize, &str)> {
    if at == 0 {
        return None;
    }
    let end = at - usize::from(text.as_bytes().get(at - 1) == Some(&b'\n'));
    let start = text[..end].rfind('\n').map_or(0, |index| index + 1);
    Some((start, &text[start..end]))
}

fn checked_native_heading_prefix(
    source: &SourceDraft,
    bytes: &[u8],
    block: &super::BlockDraft,
    heading_units: &BTreeSet<String>,
) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Some(start) = line_start(bytes, block.site.start_line) else {
        return false;
    };
    let Some((at, line)) = preceding_line(text, start) else {
        return false;
    };
    let (marker_at, marker) = if matches!(
        line.trim(),
        "\\secgrade{nec}%" | "\\secgrade{feas}%" | "\\secgrade{cont}%" | "\\secgrade{cont-anch}%"
    ) {
        let Some(prior) = preceding_line(text, at) else {
            return false;
        };
        prior
    } else {
        (at, line)
    };
    let Some(unit) = marker.strip_prefix("% generated: ") else {
        return false;
    };
    heading_units.contains(unit)
        && source.blocks.iter().any(|previous| {
            previous.site.start_byte == marker_at
                && previous.status == BlockStatus::Decoded
                && matches!(
                    &previous.fields,
                    BlockFields::NativeInclusion { unit: actual, role, marker: actual_marker }
                        if previous.kind == BlockKind::ExistingNativeInclusion
                            && actual == unit
                            && role == "corpus-slot"
                            && actual_marker == marker
                )
        })
}

/// Compare every selected draft block and accounting piece with the independently authored slot.
/// # Errors
/// Refuses changed child order, words, styles, spacing, mint, event or interval accounting.
pub fn check_transfer(
    slot: &CheckedSlot,
    source: &SourceDraft,
    expected_source: &str,
    bytes: &[u8],
    first: usize,
    last: usize,
) -> Result<(), SlotFault> {
    check_transfer_with_headings(
        slot,
        source,
        expected_source,
        bytes,
        first,
        last,
        &BTreeSet::new(),
    )
}

/// Check a selected source interval, including heading identities already checked by its owner.
/// # Errors
/// Refuses a changed source, child order, content, boundary or heading ownership.
#[allow(clippy::too_many_lines)] // Result children and ordinary slot blocks share the source-accounting traversal.
pub fn check_transfer_with_headings(
    slot: &CheckedSlot,
    source: &SourceDraft,
    expected_source: &str,
    bytes: &[u8],
    first: usize,
    last: usize,
    heading_units: &BTreeSet<String>,
) -> Result<(), SlotFault> {
    validate_accounting(source, bytes).map_err(SlotFault::Source)?;
    if source.path != expected_source || first > last {
        return Err(SlotFault::SourceSelection);
    }
    let begin = line_start(bytes, first).ok_or(SlotFault::SourceSelection)?;
    let end = line_start(bytes, last + 1).unwrap_or(bytes.len());
    if begin >= end {
        return Err(SlotFault::SourceSelection);
    }
    let blocks: Vec<_> = source
        .blocks
        .iter()
        .filter(|block| block.site.start_byte >= begin && block.site.start_byte < end)
        .collect();
    if blocks.len() != slot.blocks().len() {
        return Err(SlotFault::ChildOrder {
            index: blocks.len().min(slot.blocks().len()),
        });
    }
    for (index, (block, proposed)) in blocks.iter().zip(slot.blocks()).enumerate() {
        if block.site.end_byte > end
            || !(block.status == BlockStatus::Decoded
                || block.status == BlockStatus::ResolutionNeeded
                    && matches!(
                        block.fields,
                        BlockFields::Equation { .. }
                            | BlockFields::AppBlock { .. }
                            | BlockFields::Statement { .. }
                            | BlockFields::List { series: true }
                            | BlockFields::Result { .. }
                    ))
        {
            return Err(SlotFault::SourceBlock { index });
        }
        match (proposed, &block.kind, &block.fields) {
            (
                SlotBlock::Gateway { key, title },
                BlockKind::Heading,
                BlockFields::Gateway {
                    key: actual,
                    title: body,
                },
            ) if actual == key
                && imported_runs(body, false, &source.math).as_ref() == Some(title)
                && block.children.is_empty() => {}
            (
                SlotBlock::AppBlock {
                    key,
                    title,
                    children,
                },
                BlockKind::AppendixEvent,
                BlockFields::AppBlock {
                    key: actual,
                    title: body,
                },
            ) if actual == key
                && imported_runs(body, false, &source.math).as_ref() == Some(title) =>
            {
                check_container_children(children, &block.children, source, index)?;
            }
            (
                SlotBlock::RefrainBody {
                    companion,
                    label,
                    runs,
                },
                BlockKind::Refrain,
                BlockFields::RefrainBody {
                    companion: mode,
                    label: actual,
                    runs: body,
                },
            ) if mode == companion
                && actual == label
                && imported_runs(body, false, &source.math).as_deref() == Some(runs) => {}
            (
                SlotBlock::FormalNote { layout, runs },
                BlockKind::FormalNote,
                BlockFields::FormalNote {
                    layout: original,
                    runs: body,
                },
            ) if original == layout
                && imported_runs(body, false, &source.math).as_deref() == Some(runs) => {}
            (
                SlotBlock::Itemize { items },
                BlockKind::List,
                BlockFields::List { series: false },
            ) if items.len() == block.children.len() => {
                for (paragraphs, item) in items.iter().zip(&block.children) {
                    if !matches!(&item.fields, BlockFields::ListItem { family, label, title }
                        if family == "item" && label.is_empty() && title.is_empty())
                        || item.children.len() != paragraphs.len()
                        || !item.children.iter().zip(paragraphs).all(|(child, expected)| {
                            matches!(&child.fields, BlockFields::Paragraph { runs, layout, continuation: false }
                                if checked_paragraph(layout, runs, &source.math).as_ref() == Some(expected))
                        })
                    {
                        return Err(SlotFault::SourceContent { index });
                    }
                }
            }
            (
                SlotBlock::SeriesList { items },
                BlockKind::List,
                BlockFields::List { series: true },
            ) if items.len() == block.children.len() => {
                for (item, original) in items.iter().zip(&block.children) {
                    let BlockFields::ListItem {
                        family,
                        label,
                        title,
                    } = &original.fields
                    else {
                        return Err(SlotFault::SourceContent { index });
                    };
                    if item.family.command() != family
                        || item.key != *label
                        || imported_runs(title, false, &source.math).as_ref() != Some(&item.title)
                    {
                        return Err(SlotFault::SourceContent { index });
                    }
                    check_container_children(&item.children, &original.children, source, index)?;
                }
            }
            (
                SlotBlock::Statement {
                    label,
                    title,
                    grade,
                    children,
                },
                BlockKind::StatementBox,
                BlockFields::Statement {
                    label: actual,
                    title: heading,
                    grade: code,
                },
            ) if label == actual
                && grade == code
                && imported_runs(heading, false, &source.math).as_ref() == Some(title) =>
            {
                check_container_children(children, &block.children, source, index)?;
            }
            (
                SlotBlock::Epist {
                    label,
                    title,
                    reference,
                    children,
                },
                BlockKind::EpistemologyBox,
                BlockFields::Epist {
                    label: actual,
                    title: heading,
                    reference: target,
                },
            ) if label == actual
                && reference == target
                && imported_runs(heading, false, &source.math).as_ref() == Some(title) =>
            {
                check_container_children(children, &block.children, source, index)?;
            }
            (
                SlotBlock::Result {
                    kind,
                    header,
                    grade,
                    grade_gap,
                    effects,
                    children,
                },
                BlockKind::TheoremContainer,
                BlockFields::Result {
                    result_kind,
                    header: actual_header,
                    grade: actual_grade,
                    effects: observed,
                    parts,
                },
            ) if kind == result_kind && header.corresponds(actual_header) => {
                if effects != observed
                    || grade != &actual_grade.as_ref().map(|value| value.code)
                    || *grade_gap
                        != parts
                            .iter()
                            .any(|part| part.kind == ResultPartKind::GradeGap)
                    || children.len() != block.children.len()
                {
                    return Err(SlotFault::SourceContent { index });
                }
                check_container_children(children, &block.children, source, index)?;
            }
            (
                SlotBlock::Table {
                    columns,
                    header,
                    rows,
                },
                BlockKind::Table,
                BlockFields::Table {
                    columns: actual,
                    rows: source_rows,
                    caption: None,
                },
            ) if columns == actual
                && rows.len() + usize::from(!header.is_empty()) == source_rows.len()
                && std::iter::once(header)
                    .filter(|cells| !cells.is_empty())
                    .chain(rows)
                    .zip(source_rows)
                    .enumerate()
                    .all(|(index, (row, source))| {
                        row.len() == source.len()
                            && row.iter().zip(source).all(|(value, cell)| {
                                *value == cell.text
                                    && cell.row_span == 1
                                    && cell.column_span
                                        == if row.len() == 1 { columns.len() } else { 1 }
                                    && cell.header == (index == 0 && !header.is_empty())
                            })
                    }) => {}
            (
                SlotBlock::Equation { draft: expected },
                BlockKind::Display,
                BlockFields::Equation { draft },
            ) if block.status == BlockStatus::ResolutionNeeded && expected == draft => {}
            (
                SlotBlock::Heading {
                    level, star, title, ..
                },
                BlockKind::Heading,
                BlockFields::Heading {
                    level: actual,
                    star: actual_star,
                    title: actual_title,
                    label_selector: None,
                },
            ) if actual == &format!("\\{level}") && star == actual_star => {
                if imported_runs(actual_title, false, &source.math).as_deref() != Some(title) {
                    return Err(SlotFault::SourceContent { index });
                }
            }
            (
                SlotBlock::Use { unit, role },
                BlockKind::ExistingNativeInclusion,
                BlockFields::NativeInclusion {
                    unit: actual,
                    role: actual_role,
                    marker,
                },
            ) if unit == actual
                && role == actual_role
                && marker == &format!("% generated: {unit}") => {}
            (
                SlotBlock::Paragraph { runs },
                BlockKind::Paragraph,
                BlockFields::Paragraph {
                    continuation,
                    layout,
                    runs: actual,
                },
            ) => {
                let boundary = source
                    .paragraph_boundaries
                    .iter()
                    .find(|entry| entry.block_index == block.local_index)
                    .ok_or(SlotFault::SourceBlock { index })?;
                let follows_display = index > 0
                    && matches!(&slot.blocks()[index - 1], SlotBlock::Equation {draft} if !draft.layout.blank_after)
                    && blocks[index - 1].site.end_line + 1 == block.site.start_line;
                let precedes_display = matches!(
                    slot.blocks().get(index + 1),
                    Some(SlotBlock::Equation { draft }) if !draft.layout.blank_before
                ) && block.site.end_line + 1
                    == blocks[index + 1].site.start_line;
                if *continuation != follows_display
                    || (!follows_display
                        && !matches!(
                            boundary.left,
                            ParagraphEdge::Blank
                                | ParagraphEdge::HeadingTail
                                | ParagraphEdge::NativeHeadingTail
                        ))
                    || (!precedes_display
                        && !matches!(
                            boundary.right,
                            ParagraphEdge::Blank | ParagraphEdge::Heading
                        ))
                    || boundary.first_token.is_none()
                    || boundary.last_token.is_none()
                    || (boundary.left == ParagraphEdge::NativeHeadingTail
                        && !checked_native_heading_prefix(source, bytes, block, heading_units))
                {
                    return Err(SlotFault::SourceBlock { index });
                }
                if checked_paragraph(layout, actual, &source.math).as_deref() != Some(runs) {
                    return Err(SlotFault::SourceContent { index });
                }
            }
            _ => return Err(SlotFault::SourceBlock { index }),
        }
    }
    check_selected_accounting(slot, source, &blocks, begin, end)
}

// Keep the ordered source-event proof in one pass over the selected interval.
fn check_container_children(
    children: &[ResultChild],
    blocks: &[super::BlockDraft],
    source: &SourceDraft,
    index: usize,
) -> Result<(), SlotFault> {
    if children.len() != blocks.len() {
        return Err(SlotFault::SourceContent { index });
    }
    for (position, (expected, actual)) in children.iter().zip(blocks).enumerate() {
        match (expected, &actual.fields) {
            (
                ResultChild::Paragraph(expected),
                BlockFields::Paragraph {
                    continuation,
                    layout,
                    runs,
                },
            ) if actual.kind == BlockKind::Paragraph
                && actual.status == BlockStatus::Decoded
                && *continuation
                    == (position > 0
                        && matches!(&children[position - 1], ResultChild::Equation(eq) if !eq.layout.blank_after))
                && checked_paragraph(layout, runs, &source.math).as_deref() == Some(expected) => {}
            (ResultChild::Block(inner), BlockFields::NativeInclusion { unit, role, marker })
                if actual.kind == BlockKind::ExistingNativeInclusion
                    && matches!(inner.as_ref(),SlotBlock::Use {unit:expected,role:owner} if expected==unit && owner==role && marker==&format!("% generated: {unit}")) =>
                {}
            (
                ResultChild::Block(inner),
                BlockFields::Granting {
                    constants,
                    explanation,
                },
            ) if let SlotBlock::Granting {
                constants: keys,
                explanation: lead,
                children: nested,
            } = inner.as_ref()
                && keys == constants
                && (explanation.is_empty() && lead.is_empty()
                    || imported_runs(explanation, false, &source.math).as_ref() == Some(lead))
                && nested.len() == actual.children.len()
                && nested.iter().zip(&actual.children).all(|(item, original)| {
                    match (item, &original.fields) {
                        (ResultChild::Equation(value), BlockFields::Equation { draft }) => {
                            value == draft
                        }
                        (
                            ResultChild::Paragraph(value),
                            BlockFields::Paragraph {
                                runs,
                                layout,
                                continuation: false,
                            },
                        ) => checked_paragraph(layout, runs, &source.math).as_ref() == Some(value),
                        _ => false,
                    }
                }) => {}
            (ResultChild::Equation(expected), BlockFields::Equation { draft })
                if actual.kind == BlockKind::Display
                    && actual.status == BlockStatus::ResolutionNeeded
                    && expected == draft => {}
            _ => return Err(SlotFault::SourceContent { index }),
        }
    }
    Ok(())
}

fn run_tags(runs: &[SlotRun]) -> impl Iterator<Item = (String, &String)> {
    runs.iter().filter_map(|run| match run {
        SlotRun::PaperTag { command, star, key } if command != "\\ptg" => {
            Some((format!("{command}{}", if *star { "*" } else { "" }), key))
        }
        SlotRun::InvisibleHandle { key } => Some(("\\handle*".into(), key)),
        SlotRun::VisibleHandle { key } => Some(("\\handle".into(), key)),
        _ => None,
    })
}

fn collect_equation_targets<'a>(
    draft: &'a EquationDraft,
    labels: &mut Vec<super::EquationLabel>,
    tags: &mut Vec<(String, &'a String)>,
) {
    for row in &draft.rows {
        if let Some(label) = &row.label {
            labels.push(label.clone());
        }
        if let Some(tag) = &row.tag {
            tags.push((
                if tag.star { "\\eqtag*" } else { "\\eqtag" }.into(),
                &tag.key,
            ));
        }
    }
}

#[allow(clippy::too_many_lines)]
fn check_selected_accounting(
    slot: &CheckedSlot,
    source: &SourceDraft,
    blocks: &[&super::BlockDraft],
    begin: usize,
    end: usize,
) -> Result<(), SlotFault> {
    let mut cursor = begin;
    let mut labels = 0usize;
    for piece in source
        .accounting
        .iter()
        .filter(|piece| piece.start_byte < end && piece.end_byte > begin)
    {
        if piece.start_byte != cursor || piece.end_byte > end {
            return Err(SlotFault::SourceAccounting);
        }
        match piece.owner {
            AccountOwner::Content(index) | AccountOwner::ExistingNative(index) => {
                let block = source
                    .blocks
                    .get(index)
                    .ok_or(SlotFault::SourceAccounting)?;
                if block.site.start_byte != piece.start_byte
                    || block.site.end_byte != piece.end_byte
                    || !blocks.iter().any(|selected| selected.local_index == index)
                {
                    return Err(SlotFault::SourceAccounting);
                }
            }
            AccountOwner::Event(index) => {
                let event = source
                    .events
                    .get(index)
                    .ok_or(SlotFault::SourceAccounting)?;
                if event.site.start_byte != piece.start_byte
                    || event.site.end_byte != piece.end_byte
                {
                    return Err(SlotFault::SourceAccounting);
                }
                if event.kind == "label-event"
                    && matches!(slot.blocks().first(), Some(SlotBlock::Heading { label, .. }) if !label.is_empty() && event.source == format!("\\label{{{label}}}"))
                {
                    labels += 1;
                } else if event.kind == "layout-instruction" {
                    if !blocks.iter().any(|block|block.site.start_byte==piece.end_byte && matches!(&block.fields,BlockFields::Equation{draft} if !draft.layout.prefix.is_empty() && event.source.trim_start()==draft.layout.prefix)){
                        return Err(SlotFault::SourceEvent);
                    }
                } else if event.kind != "lexical-trivia"
                    || !event.source.chars().all(char::is_whitespace)
                {
                    return Err(SlotFault::SourceEvent);
                }
            }
            AccountOwner::Refusal(_) => return Err(SlotFault::SourceBlock { index: 0 }),
        }
        cursor = piece.end_byte;
    }
    if cursor != end {
        return Err(SlotFault::SourceAccounting);
    }
    let targets: Vec<_> = source
        .metadata_targets
        .iter()
        .filter(|target| target.site.start_byte >= begin && target.site.start_byte < end)
        .collect();
    let heading_label = match slot.blocks().first() {
        Some(SlotBlock::Heading { label, .. }) => label.as_str(),
        _ => "",
    };
    let label_targets: Vec<_> = targets
        .iter()
        .filter(|target| matches!(target.source_command.as_str(), "\\label" | "\\ftoolabel"))
        .collect();
    let tag_targets: Vec<_> = targets
        .iter()
        .filter(|target| !matches!(target.source_command.as_str(), "\\label" | "\\ftoolabel"))
        .collect();
    let mut equation_labels = Vec::new();
    let mut expected_tags = Vec::new();
    for block in slot.blocks() {
        let entries = match block {
            SlotBlock::Equation { draft } => {
                collect_equation_targets(draft, &mut equation_labels, &mut expected_tags);
                continue;
            }
            SlotBlock::Paragraph { runs }
            | SlotBlock::FormalNote { runs, .. }
            | SlotBlock::RefrainBody { runs, .. }
            | SlotBlock::Gateway { title: runs, .. } => {
                expected_tags.extend(run_tags(runs));
                continue;
            }
            SlotBlock::Itemize { items } => {
                expected_tags.extend(items.iter().flatten().flat_map(|runs| run_tags(runs)));
                continue;
            }
            SlotBlock::AppBlock {
                title, children, ..
            }
            | SlotBlock::Statement {
                title, children, ..
            }
            | SlotBlock::Epist {
                title, children, ..
            } => {
                expected_tags.extend(run_tags(title));
                vec![(None, children)]
            }
            SlotBlock::Granting { children, .. } | SlotBlock::Result { children, .. } => {
                vec![(None, children)]
            }
            SlotBlock::SeriesList { items } => items
                .iter()
                .map(|item| (Some(item), &item.children))
                .collect(),
            _ => continue,
        };
        for (marker, children) in entries {
            if let Some(item) = marker {
                expected_tags.push((format!("\\{}", item.family.command()), &item.key));
                expected_tags.extend(run_tags(&item.title));
            }
            for child in children.iter().flat_map(ResultChild::leaves) {
                match child {
                    ResultChild::Paragraph(runs) => expected_tags.extend(run_tags(runs)),
                    ResultChild::Equation(draft) => {
                        collect_equation_targets(draft, &mut equation_labels, &mut expected_tags);
                    }
                    ResultChild::Block(inner)
                        if matches!(inner.as_ref(), SlotBlock::Use { .. }) => {}
                    ResultChild::Block(_) => return Err(SlotFault::SourceMint),
                }
            }
        }
    }
    if equation_labels.len() + usize::from(!heading_label.is_empty()) != label_targets.len()
        || equation_labels.iter().any(|label| {
            !label_targets
                .iter()
                .any(|target| target.exact_key == label.key && target.site == label.site)
        })
    {
        return Err(SlotFault::SourceMint);
    }
    if (!heading_label.is_empty()
        && (labels != 1
            || !label_targets.iter().any(|target| {
                target.exact_key == heading_label && target.selector == heading_label
            })))
        || (heading_label.is_empty() && labels != 0)
        || tag_targets.len() != expected_tags.len()
        || tag_targets
            .iter()
            .zip(expected_tags)
            .any(|(target, (command, key))| {
                target.source_command != command
                    || target.exact_key != *key
                    || target.selector != *key
            })
    {
        return Err(SlotFault::SourceMint);
    }
    Ok(())
}

#[cfg(test)]
mod econ_slot_tests {
    use super::*;

    #[test]
    fn econ_child_requires_one_owned_paper_use() {
        let slot = SlotDraft {
            schema: 1,
            id: format!("sec:corpus:{}", "0".repeat(64)),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Use {
                unit: "sec:econ:pow".into(),
                role: "econ".into(),
            }],
        };
        let source = "units/corpus/econ-pow.toml";
        assert!(admit_slot(slot.clone(), source, |_, _, _| true).is_ok());
        assert_eq!(
            admit_slot(slot.clone(), source, |_, _, _| false),
            Err(SlotFault::ChildOwner)
        );
        let mut mixed = slot.clone();
        mixed.blocks.push(SlotBlock::Paragraph {
            runs: vec![SlotRun::Text("Extra.".into())],
        });
        assert_eq!(
            admit_slot(mixed, source, |_, _, _| true),
            Err(SlotFault::ChildOrder { index: 0 })
        );
        let mut explainer = slot.clone();
        explainer.document = "explainer-pilot".into();
        assert_eq!(
            admit_slot(explainer, source, |_, _, _| true),
            Err(SlotFault::ChildOrder { index: 0 })
        );
        let mut headed = slot.clone();
        headed.blocks.insert(
            0,
            SlotBlock::Heading {
                level: "section".into(),
                star: false,
                label: headed.id.clone(),
                title: vec![SlotRun::Text("Economics".into())],
            },
        );
        headed.blocks.push(SlotBlock::Paragraph {
            runs: vec![SlotRun::Text("Following prose.".into())],
        });
        assert_eq!(
            admit_slot(headed, source, |_, _, _| true),
            Err(SlotFault::ChildOrder { index: 0 })
        );
        let mut wrong_role = slot;
        wrong_role.blocks[0] = SlotBlock::Use {
            unit: "sec:econ:pow".into(),
            role: "result".into(),
        };
        assert_eq!(
            admit_slot(wrong_role, source, |_, _, _| true),
            Err(SlotFault::ChildOrder { index: 1 })
        );
    }
}

#[cfg(test)]
mod paper_tag_tests {
    use super::*;
    use crate::corpus::import_source;

    #[test]
    fn statement_tracks_paragraph_tags_in_source_order() {
        let path = "documents/paper/parts/appendices.tex";
        let bytes = b"\\begin{statement}{}{Love and wisdom}\nA \\ftag{pr:agg}.\n\\end{statement}\n";
        let source = import_source(path, bytes, "digest".into(), &[]).unwrap();
        let slot = SlotDraft {
            schema: 1,
            id: "block:statement:fixture".into(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Statement {
                label: String::new(),
                title: vec![SlotRun::Text("Love and wisdom".into())],
                grade: None,
                children: vec![ResultChild::Paragraph(vec![
                    SlotRun::Text("A ".into()),
                    SlotRun::PaperTag {
                        command: "\\ftag".into(),
                        star: false,
                        key: "pr:agg".into(),
                    },
                    SlotRun::Text(".".into()),
                ])],
            }],
        };
        let checked = admit_slot(slot, path, |_, _, _| false).unwrap();
        check_transfer(&checked, &source, path, bytes, 1, 3).unwrap();
    }

    #[test]
    fn checked_paragraph_tags_keep_each_command_star_key_and_site() {
        let path = "documents/paper/parts/partD.tex";
        let bytes = b"\n\nA \\ftag{pr:agg} B \\ftag*{pr:agg} C.\n\n";
        let source = import_source(path, bytes, "digest".into(), &[]).unwrap();
        let paragraph = source
            .blocks
            .iter()
            .find_map(|block| match &block.fields {
                BlockFields::Paragraph { runs, .. }
                    if runs.iter().any(|run| matches!(run, Run::Tag { .. })) =>
                {
                    Some(runs)
                }
                _ => None,
            })
            .unwrap();
        let runs = imported_runs(paragraph, true, &[]).unwrap();
        let make_slot = |runs| SlotDraft {
            schema: 1,
            id: format!("sec:corpus:{}", "0".repeat(64)),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Paragraph { runs }],
        };
        let checked = admit_slot(make_slot(runs.clone()), path, |_, _, _| false).unwrap();
        assert_eq!(check_transfer(&checked, &source, path, bytes, 3, 3), Ok(()));
        let mut changed = runs.clone();
        let SlotRun::PaperTag { star, .. } = &mut changed[3] else {
            panic!("second tag run is required")
        };
        *star = false;
        let checked = admit_slot(make_slot(changed), path, |_, _, _| false).unwrap();
        assert_eq!(
            check_transfer(&checked, &source, path, bytes, 3, 3),
            Err(SlotFault::SourceContent { index: 0 })
        );
        let mut changed = runs.clone();
        let SlotRun::PaperTag { command, .. } = &mut changed[1] else {
            panic!("first tag run is required")
        };
        *command = "\\other".into();
        assert_eq!(
            admit_slot(make_slot(changed), path, |_, _, _| false),
            Err(SlotFault::UnsupportedRun { index: 0 })
        );
        let nested = vec![SlotRun::Style {
            kind: SlotStyle::Emphasis,
            children: vec![runs[1].clone()],
        }];
        assert_eq!(
            admit_slot(make_slot(nested), path, |_, _, _| false),
            Err(SlotFault::UnsupportedRun { index: 0 })
        );
    }
}

#[cfg(test)]
mod native_heading_tail_tests {
    use super::*;
    use crate::corpus::import_source_with_headings;

    #[test]
    fn heading_marker_is_required_and_other_markers_stay_refused() {
        let path = "documents/paper/parts/partA.tex";
        let bytes = b"% generated: subsec:checked\n\\secgrade{nec}%\nCurrent prose.\n\n";
        let headings = BTreeSet::from(["subsec:checked".to_owned()]);
        let source = import_source_with_headings(
            path,
            bytes,
            "digest".into(),
            &[("subsec:checked".into(), "corpus-slot".into())],
            &headings,
        )
        .unwrap();
        let paragraph = source
            .blocks
            .iter()
            .find(|block| block.kind == BlockKind::Paragraph)
            .unwrap();
        let BlockFields::Paragraph { runs, .. } = &paragraph.fields else {
            panic!("paragraph is decoded")
        };
        let draft = SlotDraft {
            schema: 1,
            id: format!("sec:corpus:{}", "0".repeat(64)),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Paragraph {
                runs: imported_runs(runs, true, &[]).unwrap(),
            }],
        };
        let checked = admit_slot(draft, path, |_, _, _| false).unwrap();
        assert_eq!(
            check_transfer_with_headings(&checked, &source, path, bytes, 3, 3, &headings),
            Ok(())
        );
        assert_eq!(
            check_transfer(&checked, &source, path, bytes, 3, 3),
            Err(SlotFault::SourceBlock { index: 0 })
        );
        let wrong_role = import_source_with_headings(
            path,
            bytes,
            "digest".into(),
            &[("subsec:checked".into(), "paragraph".into())],
            &headings,
        )
        .unwrap();
        assert_eq!(
            check_transfer_with_headings(&checked, &wrong_role, path, bytes, 3, 3, &headings),
            Err(SlotFault::SourceBlock { index: 0 })
        );
    }
}

#[cfg(test)]
mod result_tests {
    use super::*;
    use crate::corpus::{EquationNodeDraft, ResultHeader, import_source};

    #[test]
    fn mixed_display_edges_belong_to_the_checked_transfer() {
        let path = "documents/paper/parts/partD.tex";
        for gap in ["\n", "\n\n"] {
            let text = format!(
                "\nBefore.{gap}\\PaperDisplayParagraph{{equation}}{{lastline}}\\begin{{equation}}x\\label{{eq:unit}}\\end{{equation}}{gap}After.\n\n"
            );
            let source = import_source(path, text.as_bytes(), "fixture".into(), &[]).unwrap();
            let BlockFields::Equation { draft } = &source.blocks[1].fields else {
                panic!("missing display")
            };
            assert_eq!(draft.layout.blank_after, gap == "\n\n");
            assert_eq!(draft.layout.blank_before, gap == "\n\n");
            let mut slot = SlotDraft {
                schema: 1,
                id: format!("sec:corpus:{}", "a".repeat(64)),
                document: "paper-pilot".into(),
                composition: "corpus-slot".into(),
                language: "en".into(),
                paper_mint: None,
                handle_mints: vec![],
                equation_mints: vec![],
                blocks: vec![
                    SlotBlock::Paragraph {
                        runs: vec![SlotRun::Text("Before.".into())],
                    },
                    SlotBlock::Equation {
                        draft: draft.clone(),
                    },
                    SlotBlock::Paragraph {
                        runs: vec![SlotRun::Text("After.".into())],
                    },
                ],
            };
            let admit = |draft| {
                admit_slot_with_equations(draft, path, |_, _, _| false, &mut |_| {
                    Ok(crate::ExprDraft::Literal { value: "x".into() })
                })
                .unwrap()
            };
            let end = text.lines().count() - 1;
            check_transfer(&admit(slot.clone()), &source, path, text.as_bytes(), 2, end).unwrap();
            let SlotBlock::Equation { draft } = &mut slot.blocks[1] else {
                unreachable!()
            };
            draft.layout.blank_after = !draft.layout.blank_after;
            assert!(check_transfer(&admit(slot), &source, path, text.as_bytes(), 2, end).is_err());
        }
    }

    fn mint(path: &str, key: &str) -> SlotPaperMint {
        let site = crate::UnitSite {
            file: path.into(),
            path: Vec::new(),
            anchor: crate::SourceAnchor::Unavailable,
            decoded: None,
            occurrence: None,
        };
        SlotPaperMint {
            selector: "header".into(),
            key: key.into(),
            declaration: site.clone(),
            placement: site,
        }
    }

    #[test]
    fn appendix_transfer_preserves_text_tags_and_display_labels() {
        use crate::corpus::BlockStatus;
        let path = "documents/paper/parts/appendices.tex";
        let text = "\\appblock{app:unit}{Heading.}A \\ftag{g:knock}.\n\\PaperDisplayParagraph{equation}{lastline}\\begin{equation}x\\label{eq:unit}\\end{equation}\n";
        let source = import_source(path, text.as_bytes(), "fixture".into(), &[]).unwrap();
        let block = &source.blocks[0];
        assert_eq!(block.status, BlockStatus::ResolutionNeeded);
        let BlockFields::Equation { draft } = &block.children[1].fields else {
            panic!("appendix equation");
        };
        let slot = SlotDraft {
            schema: 1,
            id: "block:appendix:fixture".into(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: Some(SlotPaperMint {
                selector: "app:unit".into(),
                ..mint(path, "app:unit")
            }),
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::AppBlock {
                key: "app:unit".into(),
                title: vec![SlotRun::Text("Heading.".into())],
                children: vec![
                    ResultChild::Paragraph(vec![
                        SlotRun::Text("A ".into()),
                        SlotRun::PaperTag {
                            command: "\\ftag".into(),
                            star: false,
                            key: "g:knock".into(),
                        },
                        SlotRun::Text(".".into()),
                    ]),
                    ResultChild::Equation(draft.clone()),
                ],
            }],
        };
        let admit = |draft| {
            admit_slot_with_equations(draft, path, |_, _, _| false, &mut |_| {
                Ok(crate::ExprDraft::Literal { value: "x".into() })
            })
            .unwrap()
        };
        assert_eq!(
            draft.layout.prefix,
            r"\PaperDisplayParagraph{equation}{lastline}"
        );
        check_transfer(&admit(slot.clone()), &source, path, text.as_bytes(), 1, 2).unwrap();
        let mut changed = slot;
        let SlotBlock::AppBlock { children, .. } = &mut changed.blocks[0] else {
            unreachable!()
        };
        let ResultChild::Equation(display) = &mut children[1] else {
            unreachable!()
        };
        display.layout.prefix.clear();
        assert!(check_transfer(&admit(changed), &source, path, text.as_bytes(), 1, 2).is_err());
    }

    #[test]
    fn part_g_series_displays_transfer_with_continuation_and_label_sites() {
        let path = "documents/paper/parts/partG.tex";
        let text = include_str!("../../../../../documents/paper/parts/partG.tex");
        let start = text[..text.find("\\titem{T:").unwrap()]
            .rfind("\\begin{serieslist}")
            .unwrap();
        let end =
            start + text[start..].find("\\end{serieslist}").unwrap() + "\\end{serieslist}\n".len();
        let bytes = text.as_bytes();
        let source = import_source(path, bytes, "digest".into(), &[]).unwrap();
        let list = source
            .blocks
            .iter()
            .find(|block| block.site.start_byte == start)
            .unwrap();
        let mut handles = Vec::new();
        let mut equations = Vec::new();
        let mut items = Vec::new();
        for item in &list.children {
            let BlockFields::ListItem {
                family,
                label,
                title,
            } = &item.fields
            else {
                panic!("series item")
            };
            let mut handle = mint(path, label);
            handle.selector = label.clone();
            handles.push(handle);
            let mut children = Vec::new();
            for child in &item.children {
                children.push(match &child.fields {
                    BlockFields::Paragraph { runs, .. } => {
                        ResultChild::Paragraph(imported_runs(runs, true, &source.math).unwrap())
                    }
                    BlockFields::Equation { draft } => {
                        for label in draft.rows.iter().filter_map(|row| row.label.as_ref()) {
                            let mut declaration = mint(path, &label.key);
                            declaration.selector = label.key.clone();
                            equations.push(declaration);
                        }
                        ResultChild::Equation(draft.clone())
                    }
                    _ => panic!("series leaf"),
                });
            }
            items.push(SeriesItem {
                family: SeriesFamily::from_name(family).unwrap(),
                key: label.clone(),
                title: imported_runs(title, false, &source.math).unwrap(),
                children,
            });
        }
        let draft = SlotDraft {
            schema: 1,
            id: "block:series:displays".into(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: handles,
            equation_mints: equations,
            blocks: vec![SlotBlock::SeriesList { items }],
        };
        let checked = admit_slot_with_equations(draft, path, |_, _, _| false, &mut |_| {
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap();
        let sites = checked
            .equations()
            .iter()
            .map(|(_, eq)| eq.site().start_line);
        assert!(sites.eq([92, 101, 122]));
        let separated = text.replacen(
            "\\end{equation}\n    and this",
            "\\end{equation}\n\n    and this",
            1,
        );
        assert_ne!(separated, text);
        let altered = import_source(path, separated.as_bytes(), "digest".into(), &[]).unwrap();
        assert!(
            check_transfer(
                &checked,
                &altered,
                path,
                separated.as_bytes(),
                list.site.start_line,
                text[..end].lines().count() + 1,
            )
            .is_err()
        );
        check_transfer(
            &checked,
            &source,
            path,
            bytes,
            list.site.start_line,
            text[..end].lines().count(),
        )
        .unwrap();
    }

    #[test]
    #[allow(clippy::too_many_lines)] // One live equation owner supplies the transfer mutation matrix.
    fn real_definition_equation_needs_a_checked_leaf_callback() {
        let path = "documents/paper/parts/front.tex";
        let source = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../")
                .join(path),
        )
        .unwrap();
        let label = source.find("\\label{eq:gen:trich}").unwrap();
        let begin = source[..label].rfind("\\begin{equation}").unwrap();
        let equation = super::super::import::decode_equation_source(path, &source, begin).unwrap();
        let slot = SlotDraft {
            schema: 1,
            id: "result:gen:trich".into(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: Some(mint(path, "gen:trich")),
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Result {
                kind: ResultKind::Definition,
                header: SlotResultHeader::Registered {
                    target: "header".into(),
                    key: "gen:trich".into(),
                },
                grade: Some(ResultGradeCode::Nec),
                grade_gap: false,
                effects: Vec::new(),
                children: vec![ResultChild::Equation(equation)],
            }],
        };
        assert!(admit_slot(slot.clone(), path, |_, _, _| false).is_err());
        let checked = admit_slot_with_equations(slot.clone(), path, |_, _, _| false, &mut |_| {
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap();
        assert_eq!(checked.equations().len(), 1);
        assert_eq!(checked.equations()[0].0, vec![0, 0]);
        let mut equation_mint = mint(path, "eq:gen:trich");
        equation_mint.selector = equation_mint.key.clone();
        let mut declared = slot.clone();
        declared.equation_mints.push(equation_mint.clone());
        let admitted =
            admit_slot_with_equations(declared.clone(), path, |_, _, _| false, &mut |_| {
                Ok(crate::ExprDraft::Literal { value: "x".into() })
            })
            .unwrap();
        assert_eq!(admitted.equation_mints(), &[equation_mint.clone()]);
        let mut wrong_selector = declared.clone();
        wrong_selector.equation_mints[0].selector = "eq:wrong".into();
        let mut unplaced = declared.clone();
        unplaced.equation_mints[0].key = "eq:absent".into();
        unplaced.equation_mints[0].selector = "eq:absent".into();
        let mut duplicate = declared.clone();
        duplicate.equation_mints.push(equation_mint.clone());
        for changed in [wrong_selector, unplaced, duplicate] {
            assert_eq!(
                admit_slot_with_equations(changed, path, |_, _, _| false, &mut |_| {
                    Ok(crate::ExprDraft::Literal { value: "x".into() })
                }),
                Err(SlotFault::SourceMint)
            );
        }
        let imported = import_source(path, source.as_bytes(), "fixture".into(), &[]).unwrap();
        let parent_begin = source[..begin].rfind("\\begin{definition}").unwrap();
        let parent_end = source[begin..].find("\\end{definition}").unwrap() + begin;
        let first = source[..parent_begin]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count()
            + 1;
        let last = source[..parent_end]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count()
            + 1;
        assert_eq!(
            check_transfer(&checked, &imported, path, source.as_bytes(), first, last),
            Ok(())
        );
        let mut duplicate = imported.clone();
        let target = duplicate
            .metadata_targets
            .iter()
            .find(|target| target.exact_key == "eq:gen:trich")
            .unwrap()
            .clone();
        duplicate.metadata_targets.push(target);
        assert!(
            check_transfer(&checked, &duplicate, path, source.as_bytes(), first, last).is_err()
        );
        let mut orphan = slot.clone();
        orphan.id = format!("sec:corpus:{}", "a".repeat(64));
        orphan.paper_mint = None;
        let SlotBlock::Result { children, .. } = orphan.blocks.remove(0) else {
            unreachable!()
        };
        orphan.blocks.push(SlotBlock::Equation {
            draft: match children.into_iter().next().unwrap() {
                ResultChild::Equation(draft) => draft,
                ResultChild::Paragraph(_) | ResultChild::Block(_) => unreachable!(),
            },
        });
        let mut top_level_mint = orphan.clone();
        top_level_mint.equation_mints.push(equation_mint);
        assert!(
            admit_slot_with_equations(top_level_mint.clone(), path, |_, _, _| false, &mut |_| {
                Ok(crate::ExprDraft::Literal { value: "x".into() })
            })
            .is_ok()
        );
        top_level_mint.document = "explainer-pilot".into();
        assert!(
            admit_slot_with_equations(top_level_mint, path, |_, _, _| false, &mut |_| {
                Ok(crate::ExprDraft::Literal { value: "x".into() })
            })
            .is_err()
        );
        let orphan = admit_slot_with_equations(orphan, path, |_, _, _| false, &mut |_| {
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap();
        assert!(check_transfer(&orphan, &imported, path, source.as_bytes(), first, last).is_err());
        let mut shifted = slot.clone();
        let SlotBlock::Result { children, .. } = &mut shifted.blocks[0] else {
            unreachable!()
        };
        let ResultChild::Equation(equation) = &mut children[0] else {
            unreachable!()
        };
        equation.rows[0].label.as_mut().unwrap().site.start_byte += 1;
        let shifted = admit_slot_with_equations(shifted, path, |_, _, _| false, &mut |_| {
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap();
        assert!(check_transfer(&shifted, &imported, path, source.as_bytes(), first, last).is_err());
        let mut changed = slot;
        let SlotBlock::Result { children, .. } = &mut changed.blocks[0] else {
            unreachable!()
        };
        let ResultChild::Equation(equation) = &mut children[0] else {
            unreachable!()
        };
        let EquationNodeDraft::Grid { rules_after, .. } = &mut equation.rows[0].cells[0] else {
            unreachable!()
        };
        rules_after.fill(false);
        let checked = admit_slot_with_equations(changed, path, |_, _, _| false, &mut |_| {
            Ok(crate::ExprDraft::Literal { value: "x".into() })
        })
        .unwrap();
        assert_eq!(
            check_transfer(&checked, &imported, path, source.as_bytes(), first, last),
            Err(SlotFault::SourceContent { index: 0 })
        );
    }

    fn live_result(part: &str, key: &str) -> (String, SourceDraft, SlotDraft, usize, usize) {
        let path = format!("documents/paper/parts/{part}");
        let bytes = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../units/fixtures")
                .join(format!(
                    "result-{}-source.tex",
                    if key == "f:pool" { "pool" } else { "modest" }
                )),
        )
        .unwrap();
        let source = import_source(&path, bytes.as_bytes(), "digest".into(), &[]).unwrap();
        let block = source
            .blocks
            .iter()
            .find(|block| {
                matches!(&block.fields, BlockFields::Result {
                header: ResultHeader::Registered { key: actual, .. }, ..
            } if actual == key)
            })
            .unwrap();
        let BlockFields::Result {
            result_kind,
            grade,
            parts,
            ..
        } = &block.fields
        else {
            panic!("result fields")
        };
        let children = block
            .children
            .iter()
            .map(|child| {
                let BlockFields::Paragraph { runs, .. } = &child.fields else {
                    panic!("paragraph child")
                };
                ResultChild::Paragraph(imported_runs(runs, true, &[]).unwrap())
            })
            .collect();
        let first = block.site.start_line;
        let last = 1 + bytes[..block.site.end_byte.saturating_sub(1)]
            .matches('\n')
            .count();
        let slot = SlotDraft {
            schema: 1,
            id: format!("result:{key}"),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: Some(mint(&source.path, key)),
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Result {
                kind: *result_kind,
                header: SlotResultHeader::Registered {
                    target: "header".into(),
                    key: key.into(),
                },
                grade: grade.as_ref().map(|value| value.code),
                grade_gap: parts
                    .iter()
                    .any(|part| part.kind == ResultPartKind::GradeGap),
                effects: Vec::new(),
                children,
            }],
        };
        (bytes, source, slot, first, last)
    }

    #[test]
    fn real_plain_results_require_key_grade_gap_and_child_words() {
        for (part, key) in [("partA.tex", "f:pool"), ("partC.tex", "nrm:modest")] {
            let (bytes, source, draft, first, last) = live_result(part, key);
            let checked = admit_slot(draft.clone(), &source.path, |_, _, _| false).unwrap();
            assert!(
                check_transfer(
                    &checked,
                    &source,
                    &source.path,
                    bytes.as_bytes(),
                    first,
                    last
                )
                .is_ok()
            );

            let mut missing_mint = draft.clone();
            missing_mint.paper_mint = None;
            assert_eq!(
                admit_slot(missing_mint, &source.path, |_, _, _| false),
                Err(SlotFault::SourceMint)
            );

            let mut wrong_selector = draft.clone();
            let SlotBlock::Result {
                header: SlotResultHeader::Registered { target, .. },
                ..
            } = &mut wrong_selector.blocks[0]
            else {
                unreachable!()
            };
            *target = "other".into();
            assert_eq!(
                admit_slot(wrong_selector, &source.path, |_, _, _| false),
                Err(SlotFault::SourceMint)
            );

            let mut changed = draft.clone();
            let SlotBlock::Result {
                header: SlotResultHeader::Registered { key, .. },
                ..
            } = &mut changed.blocks[0]
            else {
                unreachable!()
            };
            key.push('x');
            changed.paper_mint.as_mut().unwrap().key.push('x');
            let checked = admit_slot(changed, &source.path, |_, _, _| false).unwrap();
            assert_eq!(
                check_transfer(
                    &checked,
                    &source,
                    &source.path,
                    bytes.as_bytes(),
                    first,
                    last
                ),
                Err(SlotFault::SourceBlock { index: 0 })
            );
        }
    }

    #[test]
    fn real_plain_results_refuse_changed_content() {
        for (part, key) in [("partA.tex", "f:pool"), ("partC.tex", "nrm:modest")] {
            let (bytes, source, draft, first, last) = live_result(part, key);
            let mut changed = draft.clone();
            let SlotBlock::Result { grade_gap, .. } = &mut changed.blocks[0] else {
                unreachable!()
            };
            *grade_gap = !*grade_gap;
            let checked = admit_slot(changed, &source.path, |_, _, _| false).unwrap();
            assert_eq!(
                check_transfer(
                    &checked,
                    &source,
                    &source.path,
                    bytes.as_bytes(),
                    first,
                    last
                ),
                Err(SlotFault::SourceContent { index: 0 })
            );

            let mut changed = draft.clone();
            let SlotBlock::Result { grade, .. } = &mut changed.blocks[0] else {
                unreachable!()
            };
            *grade = None;
            if let Ok(checked) = admit_slot(changed, &source.path, |_, _, _| false) {
                assert_eq!(
                    check_transfer(
                        &checked,
                        &source,
                        &source.path,
                        bytes.as_bytes(),
                        first,
                        last
                    ),
                    Err(SlotFault::SourceContent { index: 0 })
                );
            }

            let mut changed = draft;
            let SlotBlock::Result { children, .. } = &mut changed.blocks[0] else {
                unreachable!()
            };
            let ResultChild::Paragraph(runs) = &mut children[0] else {
                unreachable!()
            };
            runs.push(SlotRun::Text("changed".into()));
            let checked = admit_slot(changed, &source.path, |_, _, _| false).unwrap();
            assert_eq!(
                check_transfer(
                    &checked,
                    &source,
                    &source.path,
                    bytes.as_bytes(),
                    first,
                    last
                ),
                Err(SlotFault::SourceContent { index: 0 })
            );
        }
    }

    #[test]
    fn ungraded_remark_keeps_absence_and_child_order() {
        let text = "\\begin{remark}[\\hdr{r:plain}]\nFirst.\n\nSecond.\n\\end{remark}\n";
        let path = "documents/paper/parts/partA.tex";
        let source = import_source(path, text.as_bytes(), "digest".into(), &[]).unwrap();
        let block = &source.blocks[0];
        assert_eq!(block.children.len(), 2);
        let children: Vec<_> = block
            .children
            .iter()
            .map(|child| {
                let BlockFields::Paragraph { runs, .. } = &child.fields else {
                    unreachable!()
                };
                ResultChild::Paragraph(imported_runs(runs, true, &[]).unwrap())
            })
            .collect();
        let draft = SlotDraft {
            schema: 1,
            id: "result:r:plain".into(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: Some(mint(path, "r:plain")),
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Result {
                kind: ResultKind::Remark,
                header: SlotResultHeader::Registered {
                    target: "header".into(),
                    key: "r:plain".into(),
                },
                grade: None,
                grade_gap: false,
                effects: Vec::new(),
                children,
            }],
        };
        let checked = admit_slot(draft.clone(), path, |_, _, _| false).unwrap();
        check_transfer(&checked, &source, path, text.as_bytes(), 1, 6).unwrap();

        let mut graded = draft.clone();
        let SlotBlock::Result { grade, .. } = &mut graded.blocks[0] else {
            unreachable!()
        };
        *grade = Some(ResultGradeCode::Nec);
        let checked = admit_slot(graded, path, |_, _, _| false).unwrap();
        assert_eq!(
            check_transfer(&checked, &source, path, text.as_bytes(), 1, 6),
            Err(SlotFault::SourceContent { index: 0 })
        );

        let mut reordered = draft;
        let SlotBlock::Result { children, .. } = &mut reordered.blocks[0] else {
            unreachable!()
        };
        children.swap(0, 1);
        let checked = admit_slot(reordered, path, |_, _, _| false).unwrap();
        assert_eq!(
            check_transfer(&checked, &source, path, text.as_bytes(), 1, 6),
            Err(SlotFault::SourceContent { index: 0 })
        );
    }
}

#[test]
fn companion_commands_refuse_wrong_document_and_star() {
    for command in ["\\papercref", "\\papertitlecref", "\\psee"] {
        for star in [false, true] {
            let run = SlotRun::CompanionReference {
                command: command.into(),
                star,
                key: "sec:generators".into(),
            };
            assert!(!semantic_run(&run, false));
            assert_eq!(semantic_run(&run, true), command != "\\psee" || !star);
        }
    }
}

#[test]
fn semantic_arguments_reject_tex_merges_and_control_bytes() {
    for text in ["a--b", "a\tb", "a\u{7}b"] {
        for term in [true, false] {
            let mut run = SlotRun::Gloss {
                term: vec![SlotRun::Text("term".into())],
                explanation: vec![SlotRun::Text("definition".into())],
            };
            if let SlotRun::Gloss {
                term: left,
                explanation: right,
            } = &mut run
            {
                let body = if term { left } else { right };
                body[0] = SlotRun::Text(text.into());
            }
            assert!(!semantic_run(&run, true));
        }
    }
}

/// Resolve the ordered mask against the declaration bytes selected for native use.
/// The environment owns its mask, so a failed lookup cannot alter the enclosing scope.
pub(super) fn grant_mask(keys: &[String]) -> Result<BTreeSet<&str>, usize> {
    let (prefix, _) =
        crate::native_register_sections(crate::INHERITED_SOURCE_FILES[2].1).ok_or(0usize)?;
    let mut mask = BTreeSet::new();
    if keys.is_empty() {
        return Err(0);
    }
    for (index, key) in keys.iter().enumerate() {
        let mut declarations = prefix
            .lines()
            .filter_map(|line| {
                let tail = line
                    .strip_prefix("\\PostConstant")
                    .or_else(|| line.strip_prefix("\\HoldConstant"))?;
                let body = tail.strip_prefix("[generate]").unwrap_or(tail);
                Some(body.strip_prefix('{')?.split_once("}{")?.0)
            })
            .filter(|name| *name == key.as_str());
        if declarations.next().is_none()
            || declarations.next().is_some()
            || !mask.insert(key.as_str())
        {
            return Err(index);
        }
    }
    Ok(mask)
}

#[test]
fn checking_effects_extend_only_the_enclosing_result() {
    let effects = [r"\defines{\alignstand,\alignevent}".to_owned()];
    let mask = super::containers::result_scope(&effects).unwrap();
    assert!(mask.contains("c:Gstar"));
    assert!(super::containers::result_scope(&[]).unwrap().is_empty());
    assert!(super::containers::result_scope(&[r"\defines{\missing}".into()]).is_none());
    assert!(super::containers::result_scope(&[]).unwrap().is_empty());
}

#[test]
fn granting_uses_the_compared_register_boundary() {
    let keys = "c:Gstar c:exch c:kappa0 c:q c:Wstar c:tau c:W0 c:Npool c:burn c:mu c:Da c:lam"
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mask = grant_mask(&keys).unwrap();
    assert_eq!(mask.len(), 12);
    assert!(grant_mask(&["c:nu".into()]).unwrap().contains("c:nu"));
    assert_eq!(grant_mask(&[]), Err(0));
    for unsupported in ["c:missing", "c:q", ""] {
        assert_eq!(grant_mask(&["c:q".into(), unsupported.into()]), Err(1));
    }
}

#[test]
fn one_layout_follows_all_invisible_handles() {
    let layout = SlotRun::ParagraphLayout("lastline".into());
    let handle = SlotRun::InvisibleHandle {
        key: "B:belief".into(),
    };
    let word = SlotRun::Text("Belief.".into());
    assert!(valid_runs(
        paragraph_runs(&[handle.clone(), layout.clone(), word.clone()]),
        false
    ));
    for runs in [
        vec![layout.clone(), handle.clone(), word.clone()],
        vec![layout.clone(), handle, layout, word],
    ] {
        assert!(!valid_runs(paragraph_runs(&runs), false));
    }
}
