use super::{
    AssemblyInputFault as Fault, AssemblyResource as Resource, MathSyntaxReason as Reason,
};
use crate::{
    Callee, CheckedExpression, CheckedNotation, DefinitionId, DefinitionKind, DefinitionSpec,
    ExprDraft, NotationErrors, PrimitiveId, PrimitiveSpec, TextRun, check_document_expression,
};
use std::ops::Range;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MathCommandUse {
    pub definition: DefinitionId,
    pub bytes: Range<usize>,
    pub arguments: Vec<Range<usize>>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MathSourceRange {
    pub path: Vec<usize>,
    pub bytes: Range<usize>,
}
/// Source-level presentation that the expression tree cannot encode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MathSpacingIntent {
    Ordinary,
    Thin,
    NegativeThin,
    ExplicitSpace,
    Medium,
    Thick,
    Quad,
    DoubleQuad,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FractionStyle {
    Automatic,
    Text,
    Display,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DelimiterSize {
    Natural,
    Automatic,
    Big1,
    Big2,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MathSurfaceEvent {
    Spacing {
        intent: MathSpacingIntent,
        bytes: Range<usize>,
    },
    Group {
        opening: bool,
        bytes: Range<usize>,
    },
    TerminalPunctuation {
        mark: char,
        bytes: Range<usize>,
    },
}
/// Checked source presentation attached to an expression path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MathPrintKind {
    InvisibleGroup,
    BinaryMinus,
    FractionStyle(FractionStyle),
    DelimiterStyle {
        left: DelimiterSize,
        right: DelimiterSize,
    },
    Spacing {
        boundary: u8,
        intent: MathSpacingIntent,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MathPrintEvent {
    pub path: Vec<usize>,
    pub kind: MathPrintKind,
    pub bytes: Range<usize>,
}
/// Grammar used to admit and reparse a checked source expression.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MathSourceGrammar {
    Corpus,
    CorpusDisplay,
}
/// A corpus expression checked against the effective notation catalogue.
#[derive(Debug)]
pub struct CheckedCorpusMath<'catalogue, 'book, 'graph> {
    expression: CheckedExpression<'catalogue, 'book, 'graph>,
    surface: Vec<MathSurfaceEvent>,
    commands: Vec<MathCommandUse>,
    ranges: Vec<MathSourceRange>,
    print: Vec<MathPrintEvent>,
    grammar: MathSourceGrammar,
}
impl<'catalogue, 'book, 'graph> CheckedCorpusMath<'catalogue, 'book, 'graph> {
    /// Returns checked symbol occurrences, including repeats and transitive uses, sorted by definition token; constructors have no symbol use.
    pub fn effective_dependencies(&self) -> impl Iterator<Item = DefinitionId> + '_ {
        self.expression
            .uses()
            .iter()
            .map(crate::SymbolUse::definition)
    }
    #[must_use]
    pub fn surface(&self) -> &[MathSurfaceEvent] {
        &self.surface
    }
    #[must_use]
    pub fn commands(&self) -> &[MathCommandUse] {
        &self.commands
    }
    #[must_use]
    pub fn ranges(&self) -> &[MathSourceRange] {
        &self.ranges
    }
    /// Transfer the checked expression and its bound presentation to the renderer.
    #[must_use]
    pub fn into_render_parts(
        self,
    ) -> (
        CheckedExpression<'catalogue, 'book, 'graph>,
        Vec<MathPrintEvent>,
        MathSourceGrammar,
    ) {
        (self.expression, self.print, self.grammar)
    }
}
/// Parsed syntax still requires the existing notation expression checker.
#[derive(Debug)]
pub struct ParsedAssemblyMath {
    draft: ExprDraft,
    commands: Vec<MathCommandUse>,
    ranges: Vec<MathSourceRange>,
    surface: Vec<MathSurfaceEvent>,
    print: Vec<MathPrintEvent>,
}
pub type DiagnosticTokens = Vec<(String, Range<usize>)>;
/// A corpus parse retains presentation boundaries until notation checking.
#[derive(Debug)]
pub struct ParsedCorpusMath<'catalogue, 'book, 'graph> {
    parsed: ParsedAssemblyMath,
    catalogue: &'catalogue CheckedNotation<'book, 'graph>,
    grammar: MathSourceGrammar,
}
impl<'catalogue, 'book, 'graph> ParsedCorpusMath<'catalogue, 'book, 'graph> {
    #[must_use]
    pub const fn draft(&self) -> &ExprDraft {
        &self.parsed.draft
    }
    #[must_use]
    pub fn node_count_bounded(&self, ceiling: usize) -> Option<usize> {
        self.parsed.draft.node_count_bounded(ceiling)
    }
    #[must_use]
    pub fn surface(&self) -> &[MathSurfaceEvent] {
        &self.parsed.surface
    }
    #[must_use]
    pub fn print(&self) -> &[MathPrintEvent] {
        &self.parsed.print
    }
    /// Check the corpus expression and retain its source presentation events.
    /// # Errors
    /// Returns notation diagnostics for an invalid checked expression.
    pub fn check_corpus(
        self,
    ) -> std::result::Result<CheckedCorpusMath<'catalogue, 'book, 'graph>, NotationErrors> {
        let parsed = self.parsed;
        let expression = check_document_expression(self.catalogue, parsed.draft)?;
        Ok(CheckedCorpusMath {
            expression,
            surface: parsed.surface,
            commands: parsed.commands,
            ranges: parsed.ranges,
            print: parsed.print,
            grammar: self.grammar,
        })
    }
}
impl ParsedAssemblyMath {
    /// Parse a diagnostic parameter template with the shared expression grammar.
    /// # Errors
    /// Returns the first source range and parser fault for an invalid template.
    pub fn diagnostic_template(
        primitives: &[PrimitiveSpec],
        definitions: &[DefinitionSpec],
        source: &str,
        arity: u8,
    ) -> std::result::Result<Self, (Range<usize>, Fault)> {
        parse_inner(
            Vocabulary::Construction(primitives, definitions),
            source,
            false,
            false,
            false,
            Some(arity),
            true,
        )
        .map_err(|failure| *failure)
    }
    /// Inspect source tokens with the same bounded lexer used by expression parsing.
    /// # Errors
    /// Returns the first source range and lexer fault when tokenization refuses.
    pub fn diagnostic_tokens(
        source: &str,
    ) -> std::result::Result<DiagnosticTokens, (Range<usize>, Fault)> {
        Self::diagnostic_tokens_in_regime(source, false)
    }
    /// Inspect captured expl3 control names as complete source tokens.
    /// # Errors
    /// Returns the first source range and lexer fault when tokenization refuses.
    pub fn diagnostic_tokens_in_regime(
        source: &str,
        expl3: bool,
    ) -> std::result::Result<DiagnosticTokens, (Range<usize>, Fault)> {
        lex_in_regime(source, expl3, false, false)
            .map(|tokens| {
                tokens
                    .into_iter()
                    .map(|token| (token.text, token.bytes))
                    .collect()
            })
            .map_err(|failure| *failure)
    }
    /// Parse source spellings of existing script operations for measurement only.
    /// # Errors
    /// Returns the first source range and parser fault for an invalid expression.
    pub fn diagnostic_source(
        primitives: &[PrimitiveSpec],
        definitions: &[DefinitionSpec],
        source: &str,
    ) -> std::result::Result<Self, (Range<usize>, Fault)> {
        parse_inner(
            Vocabulary::Construction(primitives, definitions),
            source,
            false,
            false,
            false,
            None,
            true,
        )
        .map_err(|failure| *failure)
    }
    /// Parse one complete corpus expression, including its terminal punctuation.
    /// # Errors
    /// Returns the first decisive source range and parser fault.
    pub fn parse_corpus<'catalogue, 'book, 'graph>(
        catalogue: &'catalogue CheckedNotation<'book, 'graph>,
        source: &str,
    ) -> std::result::Result<ParsedCorpusMath<'catalogue, 'book, 'graph>, (Range<usize>, Fault)>
    {
        parse_inner(
            Vocabulary::Checked(catalogue),
            source,
            false,
            true,
            false,
            None,
            false,
        )
        .map(|parsed| ParsedCorpusMath {
            parsed,
            catalogue,
            grammar: MathSourceGrammar::Corpus,
        })
        .map_err(|failure| *failure)
    }
    /// Parse a corpus display leaf without applying the legacy skeleton chain grammar.
    /// # Errors
    /// Returns the first decisive source range and parser fault.
    pub fn parse_corpus_display<'catalogue, 'book, 'graph>(
        catalogue: &'catalogue CheckedNotation<'book, 'graph>,
        source: &str,
    ) -> std::result::Result<ParsedCorpusMath<'catalogue, 'book, 'graph>, (Range<usize>, Fault)>
    {
        parse_inner(
            Vocabulary::Checked(catalogue),
            source,
            false,
            true,
            true,
            None,
            false,
        )
        .map(|parsed| ParsedCorpusMath {
            parsed,
            catalogue,
            grammar: MathSourceGrammar::CorpusDisplay,
        })
        .map_err(|failure| *failure)
    }
    /// Transfer the bounded syntax tree to the existing notation checker.
    #[must_use]
    pub fn into_draft(self) -> ExprDraft {
        self.draft
    }
    #[must_use]
    pub const fn draft(&self) -> &ExprDraft {
        &self.draft
    }
    #[must_use]
    pub fn commands(&self) -> &[MathCommandUse] {
        &self.commands
    }
    #[must_use]
    pub fn ranges(&self) -> &[MathSourceRange] {
        &self.ranges
    }
    #[must_use]
    pub fn surface(&self) -> &[MathSurfaceEvent] {
        &self.surface
    }
    #[must_use]
    pub fn print(&self) -> &[MathPrintEvent] {
        &self.print
    }
}
// Keep the larger assembly fault family off recursive parser stack frames.
// The public result still returns the original range/fault pair.
type Failure = Box<(Range<usize>, Fault)>;
type Result<T> = std::result::Result<T, Failure>;
#[derive(Clone)]
struct Token {
    text: String,
    bytes: Range<usize>,
    decoded_text: Option<(String, Range<usize>)>,
}
struct Node {
    draft: ExprDraft,
    bytes: Range<usize>,
    index: usize,
}
enum Vocabulary<'a, 'b, 'g> {
    Checked(&'a CheckedNotation<'b, 'g>),
    Construction(&'a [PrimitiveSpec], &'a [DefinitionSpec]),
}
impl Vocabulary<'_, '_, '_> {
    fn primitives(&self) -> &[PrimitiveSpec] {
        match self {
            Self::Checked(catalogue) => catalogue.primitives(),
            Self::Construction(primitives, _) => primitives,
        }
    }
    fn definition(&self, token: &str, has_option: bool) -> Option<(DefinitionId, u8, bool)> {
        let matches_variant = |id: &DefinitionId| match id {
            DefinitionId::Generated(generated) => {
                let variant = generated.variant();
                if has_option {
                    variant == "present-populated"
                } else {
                    matches!(variant, "absent" | "default" | "required" | "none")
                }
            }
            _ => !has_option,
        };
        match self {
            Self::Checked(catalogue) => catalogue.definitions().iter().find_map(|entry| {
                (entry.command() == token && matches_variant(&entry.spec().id())).then(|| {
                    let spec = entry.spec();
                    (
                        spec.id(),
                        spec.signature().arity,
                        matches!(spec.kind(), DefinitionKind::Inherited { .. }),
                    )
                })
            }),
            Self::Construction(_, definitions) => definitions.iter().find_map(|spec| {
                (spec.command() == token && matches_variant(&spec.id())).then(|| {
                    (
                        spec.id(),
                        spec.signature().arity,
                        matches!(spec.kind(), DefinitionKind::Inherited { .. }),
                    )
                })
            }),
        }
    }
    fn inherited(&self, id: DefinitionId) -> bool {
        match self {
            Self::Checked(catalogue) => matches!(
                catalogue
                    .definition(id)
                    .expect("catalogue-resolved identity")
                    .spec()
                    .kind(),
                DefinitionKind::Inherited { .. }
            ),
            Self::Construction(_, definitions) => definitions.iter().any(|spec| {
                spec.id() == id && matches!(spec.kind(), DefinitionKind::Inherited { .. })
            }),
        }
    }
}
struct Parser<'a, 'b, 'g> {
    vocabulary: Vocabulary<'a, 'b, 'g>,
    source: String,
    tokens: Vec<Token>,
    at: usize,
    eof: usize,
    depth: usize,
    nodes: usize,
    commands: Vec<MathCommandUse>,
    arena: Vec<(Range<usize>, Vec<usize>)>,
    print_nodes: Vec<(usize, MathPrintKind, Range<usize>)>,
    display: bool,
    corpus: bool,
    corpus_display: bool,
    template_arity: Option<u8>,
}
fn limit(bytes: Range<usize>, resource: Resource, maximum: usize) -> Failure {
    Box::new((
        bytes,
        Fault::Limit {
            resource,
            limit: maximum,
            actual: maximum + 1,
        },
    ))
}
#[allow(clippy::too_many_lines)] // The captured regime changes only control-name token boundaries.
fn lex_in_regime(source: &str, expl3: bool, corpus: bool, display: bool) -> Result<Vec<Token>> {
    if source.len() > 262_144 {
        return Err(limit(262_144..262_145, Resource::MathBytes, 262_144));
    }
    let mut chars = source.char_indices().peekable();
    let mut tokens = Vec::new();
    while let Some((start, c)) = chars.next() {
        if matches!(c, ' ' | '\t' | '\r' | '\n') {
            continue;
        }
        let mut end = start + c.len_utf8();
        if c == '\\' {
            if let Some(&(at, next)) = chars.peek() {
                if next.is_ascii_alphabetic() || (expl3 && matches!(next, '_' | ':')) {
                    while let Some(&(at, next)) = chars.peek() {
                        if !(next.is_ascii_alphabetic() || (expl3 && matches!(next, '_' | ':'))) {
                            break;
                        }
                        end = at + 1;
                        chars.next();
                    }
                } else {
                    end = at + next.len_utf8();
                    chars.next();
                }
            }
        } else if c.is_ascii_digit() {
            while let Some(&(at, next)) = chars.peek() {
                if !next.is_ascii_digit() {
                    break;
                }
                end = at + 1;
                chars.next();
            }
        }
        if &source[start..end] == "\\text" && chars.peek().is_some_and(|(_, c)| *c == '{') {
            chars.next();
            let body_start = end + 1;
            let mut body_end = body_start;
            let mut closed = false;
            let mut previous = None;
            while let Some((at, value)) = chars.next() {
                if value == '}' {
                    end = at + 1;
                    closed = true;
                    break;
                }
                if corpus
                    && value == '\n'
                    && previous != Some(' ')
                    && !source[body_start..at].contains('\n')
                    && source[body_start..at]
                        .ends_with(|c: char| c.is_ascii_alphabetic() || c == ';')
                    && source[at + 1..]
                        .trim_start_matches(' ')
                        .starts_with(|c: char| c.is_ascii_alphabetic())
                {
                    while chars.next_if(|(_, c)| *c == ' ').is_some() {}
                    previous = Some(' ');
                    continue;
                }
                let body = &source[body_start..];
                let Some(width) = TextRun::plain_width(body, at - body_start, corpus, display)
                else {
                    let expected = if corpus && display {
                        "ASCII letter, single space, comma, hyphen, + ; : . ( ), word dash or one wrap"
                    } else if corpus {
                        "ASCII letter, single space, comma, hyphen, + ; . ( ), word dash or one wrap"
                    } else {
                        "ASCII letter, single space, comma or single hyphen"
                    };
                    return Err(Box::new((
                        at..at + value.len_utf8(),
                        Fault::MathSyntax {
                            reason: Reason::InvalidTextCharacter,
                            token: value.to_string(),
                            expected: vec![expected.into()],
                        },
                    )));
                };
                for _ in 1..width {
                    chars.next();
                }
                previous = Some(value);
                body_end = at + width;
                if body_end - body_start > 256 {
                    return Err(limit(at..at + 1, Resource::MathTextBytes, 256));
                }
            }
            if !closed {
                return Err(Box::new((
                    start..start + 5,
                    Fault::MathSyntax {
                        reason: Reason::UnclosedText,
                        token: "\\text".into(),
                        expected: vec!["}".into()],
                    },
                )));
            }
            if source[body_start..body_end].trim_matches(' ').is_empty() {
                return Err(Box::new((
                    body_start..body_end.max(body_start + 1),
                    Fault::MathSyntax {
                        reason: Reason::EmptyText,
                        token: source[body_start..body_end].into(),
                        expected: vec!["non-space text".into()],
                    },
                )));
            }
            if tokens.len() == 16_384 {
                return Err(limit(start..end, Resource::MathTokens, 16_384));
            }
            tokens.push(Token {
                text: "\\text".into(),
                bytes: start..end,
                decoded_text: Some((source[body_start..body_end].into(), body_start..body_end)),
            });
            continue;
        }
        if tokens.len() == 16_384 {
            return Err(limit(start..end, Resource::MathTokens, 16_384));
        }
        tokens.push(Token {
            text: source[start..end].into(),
            bytes: start..end,
            decoded_text: None,
        });
    }
    Ok(tokens)
}
impl Parser<'_, '_, '_> {
    fn corpus_admits(&self, callee: Callee) -> bool {
        match callee {
            Callee::Primitive(_) => true,
            Callee::Definition(id) => {
                (self.corpus_display || id != DefinitionId::Readout)
                    && self.vocabulary.inherited(id)
            }
        }
    }
    fn token(&self) -> Token {
        self.tokens.get(self.at).cloned().unwrap_or(Token {
            text: String::new(),
            bytes: self.eof..self.eof,
            decoded_text: None,
        })
    }
    fn is(&self, text: &str) -> bool {
        self.token().text == text
    }
    fn take(&mut self) -> Token {
        let token = self.token();
        self.at += usize::from(self.at < self.tokens.len());
        token
    }
    fn one_token_atom(&mut self) -> Result<Node> {
        if self.is("{") {
            return self.group("}", false);
        }
        let token = self.token();
        if token.text.len() > 1 && token.text.bytes().all(|b| b.is_ascii_digit()) {
            let first = Token {
                text: token.text[..1].into(),
                bytes: token.bytes.start..token.bytes.start + 1,
                decoded_text: None,
            };
            self.tokens[self.at].text.remove(0);
            self.tokens[self.at].bytes.start += 1;
            return self.literal_one(first);
        }
        self.atom()
    }
    fn literal_one(&mut self, token: Token) -> Result<Node> {
        if self.nodes == 4096 {
            return Err(limit(token.bytes, Resource::MathNodes, 4096));
        }
        self.nodes += 1;
        let index = self.arena.len();
        self.arena.push((token.bytes.clone(), Vec::new()));
        Ok(Node {
            draft: ExprDraft::Literal { value: token.text },
            bytes: token.bytes,
            index,
        })
    }
    fn command_boundary(&mut self, operator: &Token) {
        if operator.text.starts_with('\\')
            && self.is("{")
            && self
                .tokens
                .get(self.at + 1)
                .is_some_and(|next| next.text == "}")
        {
            self.take();
            self.take();
        }
    }
    fn syntax(&self, reason: Reason, expected: &[&str]) -> Failure {
        let token = self.token();
        Box::new((
            token.bytes,
            Fault::MathSyntax {
                reason,
                token: token.text,
                expected: expected.iter().map(|s| (*s).into()).collect(),
            },
        ))
    }
    fn call(&mut self, callee: Callee, arguments: Vec<Node>, bytes: Range<usize>) -> Result<Node> {
        // Backstop: every corpus path refuses earlier, at its source token.
        if self.corpus && !self.corpus_admits(callee.clone()) {
            return Err(Box::new((
                bytes.clone(),
                Fault::MathSyntax {
                    reason: Reason::UnexpectedToken,
                    token: format!("{callee:?}"),
                    expected: vec!["admitted corpus operation or definition".into()],
                },
            )));
        }
        if self.nodes == 4096 {
            return Err(limit(bytes, Resource::MathNodes, 4096));
        }
        self.nodes += 1;
        let index = self.arena.len();
        self.arena
            .push((bytes.clone(), arguments.iter().map(|n| n.index).collect()));
        let draft = ExprDraft::Call {
            callee,
            arguments: arguments.into_iter().map(|n| n.draft).collect(),
        };
        Ok(Node {
            draft,
            bytes,
            index,
        })
    }
    fn primitive(&mut self, id: PrimitiveId, args: Vec<Node>, bytes: Range<usize>) -> Result<Node> {
        self.call(Callee::Primitive(id), args, bytes)
    }
    fn equality(&mut self) -> Result<Node> {
        let mut left = self.equality_inner()?;
        while self.is(",") && !(self.corpus && self.at + 1 == self.tokens.len()) {
            self.take();
            let right = self.equality_inner()?;
            let bytes = left.bytes.start..right.bytes.end;
            left = self.primitive(PrimitiveId::Comma, vec![left, right], bytes)?;
        }
        Ok(left)
    }
    fn equality_inner(&mut self) -> Result<Node> {
        let mut left = self.sum()?;
        if self.display
            && self.is("\\;")
            && self.tokens.get(self.at + 1).is_some_and(|t| t.text == "=")
        {
            self.take();
        } else if self.display && self.is("=") {
            return Err(self.syntax(Reason::UnexpectedToken, &["\\;"]));
        }
        while let Some(id) = self.relation() {
            let operator = self.take();
            self.command_boundary(&operator);
            if self.display && id == PrimitiveId::Equal && !self.is("\\;") {
                return Err(Box::new((
                    operator.bytes,
                    Fault::MathSyntax {
                        reason: Reason::UnexpectedToken,
                        token: operator.text,
                        expected: vec!["\\;".into()],
                    },
                )));
            }
            if self.display && id == PrimitiveId::Equal {
                self.take();
            }
            let right = self.sum()?;
            if !self.corpus && self.relation().is_some() {
                return Err(self.syntax(Reason::ChainedEquality, &["end of expression"]));
            }
            let bytes = left.bytes.start..right.bytes.end;
            left = self.primitive(id, vec![left, right], bytes)?;
        }
        Ok(left)
    }
    fn relation(&self) -> Option<PrimitiveId> {
        let text = self.token().text;
        if self.corpus_display && text == ":" {
            return Some(PrimitiveId::Condition);
        }
        if text == "=" {
            return Some(PrimitiveId::Equal);
        }
        self.vocabulary
            .primitives()
            .iter()
            .find(|p| {
                matches!(
                    p.id(),
                    PrimitiveId::LessEqual
                        | PrimitiveId::LongDoubleArrow
                        | PrimitiveId::LongImplies
                        | PrimitiveId::Implies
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
                ) && (p.operation().host_tokens().contains(&text.as_str())
                    || p.operation().unicode_scalar() == Some(text.as_str()))
            })
            .map(PrimitiveSpec::id)
    }
    fn minus(&self) -> bool {
        self.is("-") || self.is("−")
    }
    fn sum(&mut self) -> Result<Node> {
        let mut left = self.product()?;
        while self.is("+")
            || self.minus()
            || self.is("\\pm")
            || self.is("±")
            || (self.display
                && self.is("\\;")
                && self
                    .tokens
                    .get(self.at + 1)
                    .is_some_and(|t| matches!(t.text.as_str(), "+" | "-" | "−")))
        {
            if self.display && !self.is("\\;") {
                return Err(self.syntax(Reason::UnexpectedToken, &["\\;"]));
            }
            if self.display && self.is("\\;") {
                self.take();
            }
            let negate = self.minus();
            let plus_minus = self.is("\\pm") || self.is("±");
            let sign = self.take();
            if self.display && !self.is("\\;") {
                return Err(Box::new((
                    sign.bytes,
                    Fault::MathSyntax {
                        reason: Reason::UnexpectedToken,
                        token: sign.text,
                        expected: vec!["\\;".into()],
                    },
                )));
            }
            if self.display {
                self.take();
            }
            let mut right = self.product()?;
            if negate && !self.display {
                let bytes = sign.bytes.start..right.bytes.end;
                right = self.primitive(PrimitiveId::Negate, vec![right], bytes)?;
            }
            let bytes = left.bytes.start..right.bytes.end;
            left = self.primitive(
                if plus_minus {
                    PrimitiveId::PlusMinus
                } else if negate && self.display {
                    PrimitiveId::Subtract
                } else {
                    PrimitiveId::Add
                },
                vec![left, right],
                bytes,
            )?;
            if negate && !self.display {
                self.print_nodes
                    .push((left.index, MathPrintKind::BinaryMinus, sign.bytes));
            }
        }
        Ok(left)
    }
    fn infix(&self) -> Option<PrimitiveId> {
        let text = self.token().text;
        if text == "/" {
            return Some(PrimitiveId::Slash);
        }
        if text == "\\wedge" || text == "∧" {
            return Some(PrimitiveId::Wedge);
        }
        self.vocabulary
            .primitives()
            .iter()
            .find(|p| {
                matches!(
                    p.id(),
                    PrimitiveId::Multiply | PrimitiveId::Juxtapose | PrimitiveId::Times
                ) && (p.operation().host_tokens().contains(&text.as_str())
                    || p.operation().unicode_scalar() == Some(text.as_str()))
            })
            .map(crate::PrimitiveSpec::id)
    }
    fn atom_start(&self) -> bool {
        let token = self.token();
        if token.text == "#" && self.template_arity.is_some() {
            return true;
        }
        if self.corpus_display && self.is("|") {
            return self.tokens[self.at + 1..].iter().any(|t| t.text == "|");
        }
        if self.relation().is_some()
            || matches!(
                token.text.as_str(),
                "," | "+"
                    | "-"
                    | "−"
                    | "\\pm"
                    | "±"
                    | "\\right"
                    | "\\bigr"
                    | "\\Bigr"
                    | "\\big"
                    | "\\Big"
                    | "\\rangle"
                    | "\\rVert"
                    | "\\rvert"
                    | "\\}"
                    | ")"
                    | "]"
                    | "}"
            )
        {
            return false;
        }
        (self.corpus_display
            && token
                .text
                .chars()
                .next()
                .is_some_and(|c| !c.is_ascii() && c.is_alphabetic()))
            || token
                .text
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphanumeric)
            || matches!(token.text.as_str(), "{" | "(" | "[" | "α" | "β")
            || (token.text.starts_with('\\') && self.infix().is_none())
    }
    fn adjacency(&self, left: &Node, right: &Node) -> PrimitiveId {
        // The inherited decay term expands with an unspaced gamma-sigma
        // join. Distinguish that operation from a separated product during
        // source-aware display reparse.
        if self.corpus_display
            && left.bytes.end == right.bytes.start
            && matches!(
                &left.draft,
                ExprDraft::Call {
                    callee: Callee::Primitive(PrimitiveId::Gamma),
                    ..
                }
            )
            && matches!(
                &right.draft,
                ExprDraft::Call {
                    callee: Callee::Primitive(PrimitiveId::Sigma),
                    ..
                }
            )
        {
            PrimitiveId::TightJoin
        } else {
            PrimitiveId::Juxtapose
        }
    }
    fn product(&mut self) -> Result<Node> {
        let mut left = self.unary()?;
        loop {
            if self.display && self.is("\\;") {
                break;
            }
            let id = if let Some(id) = self.infix() {
                if self.corpus && !self.corpus_admits(Callee::Primitive(id)) {
                    return Err(self.syntax(Reason::UnexpectedToken, &["\\cdot"]));
                }
                let operator = self.take();
                self.command_boundary(&operator);
                id
            } else if self.atom_start() {
                PrimitiveId::Juxtapose
            } else {
                break;
            };
            let right = if matches!(id, PrimitiveId::Multiply | PrimitiveId::Times) {
                self.corpus_implicit_run()?
            } else {
                self.unary()?
            };
            let bytes = left.bytes.start..right.bytes.end;
            let id = if id == PrimitiveId::Juxtapose {
                self.adjacency(&left, &right)
            } else {
                id
            };
            left = self.primitive(id, vec![left, right], bytes)?;
        }
        Ok(left)
    }
    fn corpus_implicit_run(&mut self) -> Result<Node> {
        let mut left = self.unary()?;
        while self.atom_start() && self.infix().is_none() {
            let right = self.unary()?;
            let bytes = left.bytes.start..right.bytes.end;
            let product = self.adjacency(&left, &right);
            left = self.primitive(product, vec![left, right], bytes)?;
        }
        Ok(left)
    }
    fn unary(&mut self) -> Result<Node> {
        let mut signs = Vec::new();
        while self.minus() || self.is("\\pm") || self.is("±") {
            if signs.len() == 64 {
                return Err(limit(self.token().bytes, Resource::MathDepth, 64));
            }
            let token = self.take();
            signs.push((token.bytes, token.text == "\\pm" || token.text == "±"));
        }
        let mut node = self.scripted()?;
        for (sign, plus_minus) in signs.into_iter().rev() {
            let bytes = sign.start..node.bytes.end;
            node = self.primitive(
                if plus_minus {
                    PrimitiveId::PlusMinusPrefix
                } else {
                    PrimitiveId::Negate
                },
                vec![node],
                bytes,
            )?;
        }
        Ok(node)
    }
    fn display_postfix(&mut self, mut node: Node) -> Result<Node> {
        if self.is("'") {
            let tick = self.take();
            let bytes = node.bytes.start..tick.bytes.end;
            let prime = self.primitive(PrimitiveId::PrimeMark, Vec::new(), tick.bytes)?;
            node = self.primitive(PrimitiveId::Superscript, vec![node, prime], bytes)?;
        }
        if self.is(r"\big") && self.tokens.get(self.at + 1).is_some_and(|t| t.text == "|") {
            self.take();
            self.take();
            if !self.is("_") {
                return Err(self.syntax(Reason::UnexpectedToken, &["_"]));
            }
            self.take();
            if !self.is("{") {
                return Err(self.syntax(Reason::UnexpectedToken, &["{"]));
            }
            let script = self.group("}", false)?;
            let bytes = node.bytes.start..script.bytes.end;
            node = self.primitive(PrimitiveId::Restriction, vec![node, script], bytes)?;
        }
        Ok(node)
    }
    fn scripted(&mut self) -> Result<Node> {
        let mut node = if self.corpus_display && self.is("\\lim") {
            let token = self.take();
            if !self.is("_") {
                return Err(self.syntax(Reason::UnexpectedToken, &["_"]));
            }
            self.primitive(PrimitiveId::Limit, Vec::new(), token.bytes)?
        } else {
            self.atom()?
        };
        if self.corpus_display {
            node = self.display_postfix(node)?;
        }
        let mut sub = None;
        let mut sup = None;
        while self.is("_") || self.is("^") {
            let is_sub = self.is("_");
            if self.corpus && !self.corpus_display && (sub.is_some() || sup.is_some()) {
                return Err(self.syntax(Reason::UnexpectedToken, &["one script per base"]));
            }
            if (is_sub && sub.is_some()) || (!is_sub && sup.is_some()) {
                return Err(self.syntax(
                    if is_sub {
                        Reason::RepeatedSubscript
                    } else {
                        Reason::RepeatedSuperscript
                    },
                    &["atom", "operator", "end of expression"],
                ));
            }
            self.take();
            let braced_mark = self.is("{")
                && self.tokens.get(self.at + 1).is_some_and(|next| {
                    matches!(next.text.as_str(), "+" | "-" | "−" | "\\perp" | "\\cdot")
                })
                && self
                    .tokens
                    .get(self.at + 2)
                    .is_some_and(|next| next.text == "}");
            let argument = if braced_mark {
                self.take();
                let mark = self.take();
                let close = self.take();
                let id = match mark.text.as_str() {
                    "+" => PrimitiveId::PlusMark,
                    "-" | "−" => PrimitiveId::MinusMark,
                    "\\perp" => PrimitiveId::PerpendicularMark,
                    _ => PrimitiveId::CenteredDotMark,
                };
                self.primitive(id, Vec::new(), mark.bytes.start..close.bytes.end)?
            } else if matches!(
                self.token().text.as_str(),
                "+" | "-" | "−" | "\\perp" | "\\cdot"
            ) {
                let mark = self.take();
                let id = match mark.text.as_str() {
                    "+" => PrimitiveId::PlusMark,
                    "-" | "−" => PrimitiveId::MinusMark,
                    "\\perp" => PrimitiveId::PerpendicularMark,
                    _ => PrimitiveId::CenteredDotMark,
                };
                self.primitive(id, Vec::new(), mark.bytes)?
            } else if self.is("{") {
                self.group("}", false)?
            } else {
                self.one_token_atom()?
            };
            if is_sub {
                sub = Some(argument);
            } else {
                sup = Some(argument);
            }
        }
        if let Some(arg) = sub {
            let bytes = node.bytes.start..node.bytes.end.max(arg.bytes.end);
            node = self.primitive(PrimitiveId::Subscript, vec![node, arg], bytes)?;
        }
        if let Some(arg) = sup {
            let bytes = node.bytes.start..node.bytes.end.max(arg.bytes.end);
            node = self.primitive(PrimitiveId::Superscript, vec![node, arg], bytes)?;
        }
        while self.is("\\transpose") {
            let modifier = self.take();
            let Some((id, 1, _)) = self.vocabulary.definition("\\transpose", false) else {
                return Err(self.syntax(Reason::UnexpectedToken, &["compared transpose"]));
            };
            let bytes = node.bytes.start..modifier.bytes.end;
            self.commands.push(MathCommandUse {
                definition: id.clone(),
                bytes: modifier.bytes,
                arguments: vec![node.bytes.clone()],
            });
            node = self.call(Callee::Definition(id), vec![node], bytes)?;
        }
        Ok(node)
    }
    fn group(&mut self, closer: &str, record_invisible: bool) -> Result<Node> {
        if self.depth == 64 {
            return Err(limit(self.token().bytes, Resource::MathDepth, 64));
        }
        let open = self.take();
        if self.is(closer) {
            return Err(self.syntax(Reason::EmptyGroup, &["atom"]));
        }
        self.depth += 1;
        let result = self.equality();
        self.depth -= 1;
        let mut node = result?;
        if !self.is(closer) {
            return Err(self.syntax(
                if self.at == self.tokens.len() {
                    Reason::UnclosedGroup
                } else if matches!(self.token().text.as_str(), "}" | ")" | "]") {
                    Reason::MismatchedCloser
                } else {
                    Reason::UnexpectedToken
                },
                &[closer],
            ));
        }
        let close = self.take();
        node.bytes = open.bytes.start..close.bytes.end;
        self.arena[node.index].0 = node.bytes.clone();
        if closer == "}" && record_invisible {
            self.print_nodes.push((
                node.index,
                MathPrintKind::InvisibleGroup,
                open.bytes.start..close.bytes.end,
            ));
        }
        Ok(node)
    }
    fn delimiter(&mut self) -> Result<Node> {
        let prefix = self.token();
        let (left_size, right_prefix) = match prefix.text.as_str() {
            "\\left" => (DelimiterSize::Automatic, "\\right"),
            "\\big" | "\\bigl" => (DelimiterSize::Big1, "\\bigr"),
            "\\Big" | "\\Bigl" => (DelimiterSize::Big2, "\\Bigr"),
            _ => (DelimiterSize::Natural, ""),
        };
        if left_size != DelimiterSize::Natural {
            self.take();
        }
        let opening = self.token();
        let (closer, id) = match opening.text.as_str() {
            "(" => (")", PrimitiveId::Parentheses),
            "[" => ("]", PrimitiveId::Dimension),
            "\\{" => ("\\}", PrimitiveId::Braces),
            "\\langle" => ("\\rangle", PrimitiveId::AngleBrackets),
            "|" | "\\lvert" => ("|", PrimitiveId::Absolute),
            "\\lVert" => ("\\rVert", PrimitiveId::Norm),
            _ => return Err(self.syntax(Reason::UnexpectedToken, &["opening delimiter"])),
        };
        self.take();
        if self.depth == 64 {
            return Err(limit(opening.bytes, Resource::MathDepth, 64));
        }
        self.depth += 1;
        let body = self.equality();
        self.depth -= 1;
        let body = body?;
        let right_size = if left_size == DelimiterSize::Natural {
            DelimiterSize::Natural
        } else {
            let actual = self.token();
            if actual.text != right_prefix
                && !(left_size == DelimiterSize::Big1 && actual.text == "\\big")
                && !(left_size == DelimiterSize::Big2 && actual.text == "\\Big")
            {
                return Err(self.syntax(Reason::UnclosedGroup, &[right_prefix]));
            }
            self.take();
            left_size
        };
        if !(self.is(closer) || closer == "|" && self.is("\\rvert")) {
            return Err(self.syntax(
                if self.at == self.tokens.len() {
                    Reason::UnclosedGroup
                } else {
                    Reason::MismatchedCloser
                },
                &[closer],
            ));
        }
        let close = self.take();
        self.command_boundary(&close);
        let bytes = prefix.bytes.start..close.bytes.end;
        let node = self.primitive(id, vec![body], bytes)?;
        self.print_nodes.push((
            node.index,
            MathPrintKind::DelimiterStyle {
                left: left_size,
                right: right_size,
            },
            prefix.bytes.start..close.bytes.end,
        ));
        Ok(node)
    }
    #[allow(clippy::too_many_lines)] // Every display-only atom checks its original token site.
    fn atom(&mut self) -> Result<Node> {
        let token = self.token();
        if self.corpus && token.text == "\\lim" {
            return Err(self.syntax(Reason::UnexpectedToken, &["scripted display limit"]));
        }
        if token.text == "\\transpose" {
            return Err(self.syntax(Reason::ExpectedAtom, &["transpose receiver"]));
        }
        if self.corpus_display
            && self.is(r"\mathord")
            && self.tokens.get(self.at + 1).is_some_and(|t| t.text == "{")
            && self.tokens.get(self.at + 2).is_some_and(|t| t.text == "}")
        {
            let start = self.take().bytes.start;
            self.take();
            let end = self.take().bytes.end;
            return self.primitive(PrimitiveId::EmptyIndex, Vec::new(), start..end);
        }
        if self.corpus_display && (self.is(r"\ast") || self.is("*")) {
            let star = self.take();
            self.command_boundary(&star);
            return self.primitive(PrimitiveId::AsteriskMark, Vec::new(), star.bytes);
        }
        if self.corpus_display && self.is(r"\prime") {
            let prime = self.take();
            self.command_boundary(&prime);
            return self.primitive(PrimitiveId::PrimeMark, Vec::new(), prime.bytes);
        }
        if self.corpus_display && self.is(r"\parallel") {
            let symbol = self.take();
            self.command_boundary(&symbol);
            return self.primitive(PrimitiveId::ParallelMark, Vec::new(), symbol.bytes);
        }
        if token.text == "#"
            && let Some(arity) = self.template_arity
        {
            let following = self.tokens.get(self.at + 1).cloned();
            let Some(index) = following
                .as_ref()
                .and_then(|next| next.text.parse::<u8>().ok())
            else {
                return Err(self.syntax(Reason::ExpectedAtom, &["formal parameter"]));
            };
            if index == 0 || index > arity {
                return Err(self.syntax(Reason::ExpectedAtom, &["declared formal parameter"]));
            }
            self.take();
            let end = self.take().bytes.end;
            if self.nodes == 4096 {
                return Err(limit(token.bytes, Resource::MathNodes, 4096));
            }
            self.nodes += 1;
            let arena = self.arena.len();
            self.arena.push((token.bytes.start..end, Vec::new()));
            return Ok(Node {
                draft: ExprDraft::Slot { index: index - 1 },
                bytes: token.bytes.start..end,
                index: arena,
            });
        }
        if let Some((value, source)) = token.decoded_text.clone() {
            if !(self.display || self.corpus) {
                return Err(self.syntax(Reason::UnexpectedToken, &["inline atom"]));
            }
            self.take();
            if self.nodes == 4096 {
                return Err(limit(token.bytes, Resource::MathNodes, 4096));
            }
            self.nodes += 1;
            let index = self.arena.len();
            self.arena.push((token.bytes.clone(), Vec::new()));
            return Ok(Node {
                draft: ExprDraft::Text {
                    runs: if let Some((head, tail)) = value.split_once('\n') {
                        let tail = tail.trim_start_matches(' ');
                        let split = head.len() + 1;
                        vec![
                            TextRun {
                                decoded: 0..split,
                                text: format!("{head} "),
                                source: source.start..source.start + split,
                            },
                            TextRun {
                                decoded: split..split + tail.len(),
                                text: tail.into(),
                                source: source.end - tail.len()..source.end,
                            },
                        ]
                    } else {
                        vec![TextRun {
                            decoded: 0..value.len(),
                            text: value,
                            source,
                        }]
                    },
                },
                bytes: token.bytes,
                index,
            });
        }
        match token.text.as_str() {
            "{" => {
                if self.tokens.get(self.at + 2).is_some_and(|t| t.text == "}") {
                    let mark = self.tokens.get(self.at + 1).map(|t| t.text.as_str());
                    let id = match mark {
                        Some("+") => Some(PrimitiveId::PlusMark),
                        Some("-" | "−") => Some(PrimitiveId::MinusMark),
                        Some("\\perp") => Some(PrimitiveId::PerpendicularMark),
                        Some("\\cdot") => Some(PrimitiveId::CenteredDotMark),
                        _ => None,
                    };
                    if let Some(id) = id {
                        let start = self.take().bytes.start;
                        self.take();
                        let end = self.take().bytes.end;
                        return self.primitive(id, Vec::new(), start..end);
                    }
                }
                return self.group("}", true);
            }
            "(" | "[" | "\\{" | "\\langle" | "\\lVert" | "|" | "\\lvert" | "\\left" | "\\big"
            | "\\Big" | "\\bigl" | "\\Bigl" => return self.delimiter(),
            _ => {}
        }
        if token.text == "\\mathrm" || token.text == "\\operatorname" {
            let operator = token.text == "\\operatorname";
            self.take();
            let starred = operator && self.is("*");
            if starred {
                self.take();
            }
            if !operator && !self.is("{") {
                let id = match self.token().text.as_str() {
                    "S" => Some(PrimitiveId::UprightS),
                    "K" => Some(PrimitiveId::UprightK),
                    "a" => Some(PrimitiveId::UprightLowerA),
                    _ => None,
                };
                if let Some(id) = id {
                    let end = self.take().bytes.end;
                    return self.primitive(id, Vec::new(), token.bytes.start..end);
                }
            }
            if !self.is("{") {
                return Err(self.syntax(Reason::UnexpectedToken, &["{"]));
            }
            let body_start = self.take().bytes.end;
            while !self.is("}") && !self.token().text.is_empty() {
                self.take();
            }
            let raw_word = &self.source[body_start..self.token().bytes.start];
            let Some(id) = PrimitiveId::ALL.iter().copied().find(|id| {
                id.operation().word_spelling() == Some(raw_word)
                    && (id.operation().operator_limits().is_some() == operator)
                    && (starred
                        == matches!(
                            id,
                            PrimitiveId::OperatorArgMax | PrimitiveId::OperatorArgMin
                        ))
            }) else {
                return Err(self.syntax(Reason::UnexpectedToken, &["reviewed mathematical word"]));
            };
            if !self.is("}") {
                return Err(self.syntax(Reason::UnexpectedToken, &["}"]));
            }
            let close = self.take();
            return self.primitive(id, Vec::new(), token.bytes.start..close.bytes.end);
        }
        if token.text == "\\underbrace" {
            if !(self.display || self.corpus_display) {
                return Err(self.syntax(Reason::UnexpectedToken, &["inline atom"]));
            }
            self.take();
            if !self.is("{") {
                return Err(self.syntax(Reason::UnexpectedToken, &["{"]));
            }
            let base = self.group("}", false)?;
            if !self.is("_") {
                return Err(self.syntax(Reason::UnexpectedToken, &["_"]));
            }
            self.take();
            if !self.is("{") {
                return Err(self.syntax(Reason::UnexpectedToken, &["{"]));
            }
            let annotation = self.group("}", false)?;
            if let ExprDraft::Text { runs } = &annotation.draft
                && TextRun::pending_annotation(runs)
            {
                return Err(Box::new((
                    runs[0].source.clone(),
                    Fault::MathSyntax {
                        reason: Reason::PendingAnnotation,
                        token: "pending".into(),
                        expected: vec!["authored annotation".into()],
                    },
                )));
            }
            let bytes = token.bytes.start..annotation.bytes.end;
            return self.primitive(PrimitiveId::Underbrace, vec![base, annotation], bytes);
        }
        let primitive = self.vocabulary.primitives().iter().find(|p| {
            (p.operation().is_symbol()
                || p.signature().arity == 0
                || p.operation().font_role().is_some()
                || matches!(
                    p.id(),
                    PrimitiveId::Fraction
                        | PrimitiveId::Dot
                        | PrimitiveId::Bar
                        | PrimitiveId::Hat
                        | PrimitiveId::Overline
                        | PrimitiveId::WideHat
                        | PrimitiveId::WideTilde
                        | PrimitiveId::SquareRoot
                ))
                && (p.operation().host_tokens().contains(&token.text.as_str())
                    || p.operation().unicode_scalar() == Some(token.text.as_str()))
        });
        let definition = self.vocabulary.definition(
            &token.text,
            self.tokens
                .get(self.at + 1)
                .is_some_and(|next| next.text == "["),
        );
        let signature = primitive
            .map(|p| (Callee::Primitive(p.id()), p.signature().arity))
            .or(match token.text.as_str() {
                "\\mathcal" => Some((Callee::Primitive(PrimitiveId::Calligraphic), 1)),
                "\\mathbb" => Some((Callee::Primitive(PrimitiveId::Blackboard), 1)),
                _ => None,
            })
            .or_else(|| {
                matches!(token.text.as_str(), "\\tfrac" | "\\dfrac")
                    .then_some((Callee::Primitive(PrimitiveId::Fraction), 2))
            })
            .or_else(|| definition.map(|(id, arity, _)| (Callee::Definition(id), arity)));
        if let Some((callee, arity)) = signature {
            if token.text == "\\sqrt" && self.tokens.get(self.at + 1).is_some_and(|t| t.text == "[")
            {
                self.take();
                let index = self.group("]", false)?;
                let body = self.one_token_atom()?;
                let bytes = token.bytes.start..body.bytes.end;
                return self.primitive(PrimitiveId::Root, vec![index, body], bytes);
            }
            return self.command(token, callee, arity);
        }
        self.literal(token)
    }
    #[allow(clippy::too_many_lines)] // Optional state admission and ordinary argument parsing share one command boundary.
    fn command(&mut self, token: Token, callee: Callee, arity: u8) -> Result<Node> {
        if self.corpus && !self.corpus_admits(callee.clone()) {
            return Err(Box::new((
                token.bytes,
                Fault::MathSyntax {
                    reason: Reason::UnexpectedToken,
                    token: token.text,
                    expected: vec!["admitted corpus operation or definition".into()],
                },
            )));
        }
        self.take();
        if let Callee::Definition(DefinitionId::Generated(generated)) = &callee
            && matches!(
                generated.variant(),
                "absent" | "default" | "present-populated"
            )
        {
            if generated.variant() == "present-populated" {
                if !self.is("[") {
                    return Err(self.syntax(Reason::UnexpectedToken, &["["]));
                }
                if self
                    .tokens
                    .get(self.at + 1)
                    .is_some_and(|next| next.text == "]")
                {
                    let start = self.token().bytes.start;
                    let end = self.tokens[self.at + 1].bytes.end;
                    return Err(Box::new((
                        start..end,
                        Fault::MathSyntax {
                            reason: Reason::EmptyGroup,
                            token: "[]".into(),
                            expected: vec!["populated optional expression".into()],
                        },
                    )));
                }
                let argument = self.group("]", false)?;
                let bytes = token.bytes.start..argument.bytes.end;
                self.commands.push(MathCommandUse {
                    definition: DefinitionId::Generated(generated.clone()),
                    bytes: token.bytes.clone(),
                    arguments: vec![argument.bytes.clone()],
                });
                return self.call(callee, vec![argument], bytes);
            }
            return self.call(callee, Vec::new(), token.bytes);
        }
        if let Callee::Definition(ref id) = callee
            && self.vocabulary.inherited(id.clone())
            && arity == 0
            && self.is("{")
            && self
                .tokens
                .get(self.at + 1)
                .is_none_or(|next| next.text != "}")
        {
            return Err(Box::new((
                self.token().bytes,
                Fault::MathArguments {
                    command: token.text,
                    expected: 0,
                    actual: 1,
                    argument: 0,
                },
            )));
        }
        let mut arguments = Vec::new();
        let mut ranges = Vec::new();
        for argument in 0..arity {
            if self.token().text.is_empty() {
                return Err(Box::new((
                    self.token().bytes,
                    Fault::MathArguments {
                        command: token.text,
                        expected: arity,
                        actual: arguments.len(),
                        argument: usize::from(argument),
                    },
                )));
            }
            let node = if self.corpus_display
                && argument == 0
                && arity == 2
                && token.text == r"\alignpair"
                && self.is("{")
                && self.tokens.get(self.at + 1).is_some_and(|t| t.text == "}")
            {
                let start = self.take().bytes.start;
                let end = self.take().bytes.end;
                self.primitive(PrimitiveId::EmptyIndex, Vec::new(), start..end)?
            } else {
                self.one_token_atom()?
            };
            if let Callee::Primitive(id) = &callee
                && id.operation().font_role().is_some()
                && !matches!(&node.draft, ExprDraft::Literal { value } if value.len() == 1 && value.as_bytes()[0].is_ascii_alphanumeric())
                && !matches!(&node.draft, ExprDraft::Slot { .. })
            {
                return Err(self.syntax(Reason::UnexpectedToken, &["one ASCII letter or digit"]));
            }
            ranges.push(node.bytes.clone());
            arguments.push(node);
        }
        let mut end = ranges.last().map_or(token.bytes.end, |r| r.end);
        if arity == 0 && self.is("{") && self.tokens.get(self.at + 1).is_some_and(|t| t.text == "}")
        {
            self.take();
            end = self.take().bytes.end;
            if self.corpus
                && (self.is("_") || self.is("^"))
                && !(self.corpus_display && matches!(callee, Callee::Definition(_)))
            {
                return Err(self.syntax(Reason::UnexpectedToken, &["script on the preceding atom"]));
            }
        }
        if let Callee::Definition(ref definition) = callee {
            self.commands.push(MathCommandUse {
                definition: definition.clone(),
                bytes: token.bytes.clone(),
                arguments: ranges,
            });
        }
        let node = self.call(callee, arguments, token.bytes.start..end)?;
        let style = match token.text.as_str() {
            "\\tfrac" => Some(FractionStyle::Text),
            "\\dfrac" => Some(FractionStyle::Display),
            "\\frac" => Some(FractionStyle::Automatic),
            _ => None,
        };
        if let Some(style) = style {
            self.print_nodes
                .push((node.index, MathPrintKind::FractionStyle(style), token.bytes));
        }
        Ok(node)
    }
    fn literal(&mut self, token: Token) -> Result<Node> {
        if self
            .vocabulary
            .primitives()
            .iter()
            .any(|p| p.operation().host_tokens().contains(&token.text.as_str()))
        {
            return Err(self.syntax(
                Reason::ExpectedAtom,
                &["letter", "digits", "command", "{", "(", "["],
            ));
        }
        if token.text.starts_with('\\')
            && token.text[1..].bytes().all(|b| b.is_ascii_alphabetic())
            && token.text.len() > 1
        {
            return Err(Box::new((
                token.bytes,
                Fault::UnknownMathCommand {
                    command: token.text,
                },
            )));
        }
        if (token.text.len() == 1 && token.text.as_bytes()[0].is_ascii_alphabetic())
            || (!token.text.is_empty() && token.text.bytes().all(|b| b.is_ascii_digit()))
        {
            self.take();
            if self.nodes == 4096 {
                return Err(limit(token.bytes, Resource::MathNodes, 4096));
            }
            self.nodes += 1;
            let index = self.arena.len();
            self.arena.push((token.bytes.clone(), Vec::new()));
            return Ok(Node {
                draft: ExprDraft::Literal { value: token.text },
                bytes: token.bytes,
                index,
            });
        }
        Err(self.syntax(
            Reason::ExpectedAtom,
            &["letter", "digits", "command", "{", "(", "["],
        ))
    }
}

/// Parse the complete authored entry without evaluating any TeX.
/// # Errors
/// Returns the first decisive decoded range and complete parser fault.
pub fn parse_assembly_math(
    catalogue: &CheckedNotation<'_, '_>,
    source: &str,
) -> std::result::Result<ParsedAssemblyMath, (Range<usize>, Fault)> {
    parse_inner(
        Vocabulary::Checked(catalogue),
        source,
        false,
        false,
        false,
        None,
        false,
    )
    .map_err(|failure| *failure)
}
/// Parse a mathematical display with its explicit thick-space boundaries.
/// # Errors
/// Returns the first decisive decoded range and complete parser fault.
pub fn parse_assembly_display_math(
    catalogue: &CheckedNotation<'_, '_>,
    source: &str,
) -> std::result::Result<ParsedAssemblyMath, (Range<usize>, Fault)> {
    parse_inner(
        Vocabulary::Checked(catalogue),
        source,
        true,
        false,
        false,
        None,
        false,
    )
    .map_err(|failure| *failure)
}
/// Parse an inherited declaration body with the same grammar and bounds as document mathematics.
pub(crate) fn parse_catalogue_body(
    primitives: &[PrimitiveSpec],
    definitions: &[DefinitionSpec],
    source: &str,
) -> std::result::Result<ParsedAssemblyMath, (Range<usize>, Fault)> {
    parse_inner(
        Vocabulary::Construction(primitives, definitions),
        source,
        false,
        false,
        false,
        None,
        false,
    )
    .map_err(|failure| *failure)
}
/// Parse the complete authored entry without evaluating any TeX.
/// # Errors
/// Returns the first decisive decoded range and complete parser fault.
#[allow(clippy::too_many_lines, clippy::fn_params_excessive_bools)] // Entry modes retain their existing call sites.
fn parse_inner(
    vocabulary: Vocabulary<'_, '_, '_>,
    source: &str,
    display: bool,
    corpus: bool,
    corpus_display: bool,
    template_arity: Option<u8>,
    diagnostic_aliases: bool,
) -> Result<ParsedAssemblyMath> {
    let mut tokens = lex_in_regime(source, false, corpus, corpus_display)?;
    if corpus {
        for index in 0..tokens.len() {
            let marker = match tokens[index].text.as_str() {
                "\\sb" => "_",
                "\\sp" => "^",
                _ => continue,
            };
            if tokens.get(index + 1).is_none_or(|next| next.text != "{") {
                return Err(Box::new((
                    tokens[index].bytes.clone(),
                    Fault::MathSyntax {
                        reason: Reason::UnexpectedToken,
                        token: tokens[index].text.clone(),
                        expected: vec!["braced script".into()],
                    },
                )));
            }
            tokens[index].text = marker.into();
        }
    } else if diagnostic_aliases {
        for token in &mut tokens {
            token.text = match token.text.as_str() {
                "\\sb" => "_".into(),
                "\\sp" => "^".into(),
                _ => continue,
            };
        }
    }
    let mut surface = Vec::new();
    let mut retained_spacing = Vec::new();
    for (index, token) in tokens.iter().cloned().enumerate() {
        let intent = match token.text.as_str() {
            "\\," => Some(MathSpacingIntent::Thin),
            "\\!" => Some(MathSpacingIntent::NegativeThin),
            "\\ " | "\\\n" => Some(MathSpacingIntent::ExplicitSpace),
            _ => None,
        };
        if let Some(intent) = intent {
            if (index > 0 && matches!(tokens[index - 1].text.as_str(), "_" | "^"))
                || tokens
                    .get(index + 1)
                    .is_some_and(|next| matches!(next.text.as_str(), "_" | "^"))
            {
                return Err(Box::new((
                    token.bytes,
                    Fault::MathSyntax {
                        reason: Reason::UnexpectedToken,
                        token: token.text,
                        expected: vec!["spacing away from scripts".into()],
                    },
                )));
            }
            surface.push(MathSurfaceEvent::Spacing {
                intent,
                bytes: token.bytes,
            });
        } else {
            retained_spacing.push(token);
        }
    }
    let mut tokens = retained_spacing;
    if corpus {
        let mut retained = Vec::new();
        let mut previous_end = 0;
        for (index, token) in tokens.iter().cloned().enumerate() {
            if previous_end < token.bytes.start {
                surface.push(MathSurfaceEvent::Spacing {
                    intent: MathSpacingIntent::Ordinary,
                    bytes: previous_end..token.bytes.start,
                });
            }
            previous_end = token.bytes.end;
            let intent = match token.text.as_str() {
                "\\," => Some(MathSpacingIntent::Thin),
                "\\:" => Some(MathSpacingIntent::Medium),
                "\\;" => Some(MathSpacingIntent::Thick),
                "\\quad" => Some(MathSpacingIntent::Quad),
                "\\qquad" => Some(MathSpacingIntent::DoubleQuad),
                _ => None,
            };
            if let Some(intent) = intent {
                if (index > 0 && matches!(tokens[index - 1].text.as_str(), "_" | "^"))
                    || tokens
                        .get(index + 1)
                        .is_some_and(|next| matches!(next.text.as_str(), "_" | "^"))
                {
                    return Err(Box::new((
                        token.bytes,
                        Fault::MathSyntax {
                            reason: Reason::UnexpectedToken,
                            token: token.text,
                            expected: vec!["spacing away from scripts".into()],
                        },
                    )));
                }
                surface.push(MathSurfaceEvent::Spacing {
                    intent,
                    bytes: token.bytes,
                });
            } else {
                if matches!(token.text.as_str(), "{" | "(" | "[") {
                    surface.push(MathSurfaceEvent::Group {
                        opening: true,
                        bytes: token.bytes.clone(),
                    });
                } else if matches!(token.text.as_str(), "}" | ")" | "]") {
                    surface.push(MathSurfaceEvent::Group {
                        opening: false,
                        bytes: token.bytes.clone(),
                    });
                }
                retained.push(token);
            }
        }
        if previous_end < source.len() {
            surface.push(MathSurfaceEvent::Spacing {
                intent: MathSpacingIntent::Ordinary,
                bytes: previous_end..source.len(),
            });
        }
        tokens = retained;
    }
    let mut parser = Parser {
        vocabulary,
        source: source.into(),
        tokens,
        at: 0,
        eof: source.len(),
        depth: 0,
        nodes: 0,
        commands: Vec::new(),
        arena: Vec::new(),
        print_nodes: Vec::new(),
        display,
        corpus,
        corpus_display,
        template_arity,
    };
    let root = parser.equality()?;
    if corpus && matches!(parser.token().text.as_str(), "," | ".") {
        let token = parser.take();
        if parser.at == parser.tokens.len() {
            surface.push(MathSurfaceEvent::TerminalPunctuation {
                mark: token.text.chars().next().expect("punctuation token"),
                bytes: token.bytes,
            });
        } else {
            return Err(Box::new((
                token.bytes,
                Fault::MathSyntax {
                    reason: Reason::UnexpectedToken,
                    token: token.text,
                    expected: vec!["terminal punctuation".into()],
                },
            )));
        }
    }
    if parser.at != parser.tokens.len() {
        return Err(parser.syntax(Reason::UnexpectedToken, &["end of expression"]));
    }
    surface.sort_by_key(|event| match event {
        MathSurfaceEvent::Spacing { bytes, .. }
        | MathSurfaceEvent::Group { bytes, .. }
        | MathSurfaceEvent::TerminalPunctuation { bytes, .. } => bytes.start,
    });
    let mut ranges = Vec::new();
    let mut print = Vec::new();
    let mut stack = vec![(root.index, Vec::new())];
    while let Some((node, path)) = stack.pop() {
        let (bytes, children) = &parser.arena[node];
        ranges.push(MathSourceRange {
            path: path.clone(),
            bytes: bytes.clone(),
        });
        for (_, kind, bytes) in parser
            .print_nodes
            .iter()
            .filter(|(index, _, _)| *index == node)
        {
            print.push(MathPrintEvent {
                path: path.clone(),
                kind: *kind,
                bytes: bytes.clone(),
            });
        }
        for (index, child) in children.iter().enumerate().rev() {
            let mut path = path.clone();
            path.push(index);
            stack.push((*child, path));
        }
    }
    for event in &surface {
        let MathSurfaceEvent::Spacing { intent, bytes } = event else {
            continue;
        };
        if !matches!(
            intent,
            MathSpacingIntent::Thin
                | MathSpacingIntent::NegativeThin
                | MathSpacingIntent::ExplicitSpace
        ) {
            continue;
        }
        let owner = ranges
            .iter()
            .filter(|range| range.bytes.start <= bytes.start && range.bytes.end >= bytes.end)
            .max_by_key(|range| range.path.len())
            .unwrap_or(&ranges[0]);
        let arity = parser
            .arena
            .iter()
            .find(|(span, _)| *span == owner.bytes)
            .map_or(0, |(_, children)| children.len());
        let boundary = ranges
            .iter()
            .filter(|range| {
                range.path.len() == owner.path.len() + 1
                    && range.path.starts_with(&owner.path)
                    && range.bytes.end <= bytes.start
            })
            .count()
            .min(arity);
        let boundary =
            u8::try_from(boundary).map_err(|_| limit(bytes.clone(), Resource::MathNodes, 4096))?;
        print.push(MathPrintEvent {
            path: owner.path.clone(),
            kind: MathPrintKind::Spacing {
                boundary,
                intent: *intent,
            },
            bytes: bytes.clone(),
        });
    }
    parser.commands.sort_by_key(|c| c.bytes.start);
    Ok(ParsedAssemblyMath {
        draft: root.draft,
        commands: parser.commands,
        ranges,
        surface,
        print,
    })
}

#[cfg(test)]
mod inherited_tests {
    use super::*;
    use crate::{addressing, check_expression, notation, seed};

    #[test]
    fn corpus_display_limits_own_their_scripts() {
        let graph = seed().unwrap();
        let book = addressing(&graph).unwrap();
        let catalogue = notation(&book).unwrap();
        for (source, bytes, reason) in [
            (r"\lim{}", 4..5, Reason::UnexpectedToken),
            (r"\lim^{x}", 4..5, Reason::UnexpectedToken),
            (r"{\lim}_{x}", 5..6, Reason::UnexpectedToken),
            (r"\sb{}", 0..3, Reason::ExpectedAtom),
            (r"x\sb{}", 5..6, Reason::EmptyGroup),
            ("x<<y", 2..3, Reason::ExpectedAtom),
            ("x>>y", 2..3, Reason::ExpectedAtom),
            (r"\sqrt\lim_{x}", 5..9, Reason::UnexpectedToken),
            (r"\bar\lim_{x}", 4..8, Reason::UnexpectedToken),
            (r"\hat\lim_{x}", 4..8, Reason::UnexpectedToken),
            (r"\overline\lim_{x}", 9..13, Reason::UnexpectedToken),
        ] {
            let (range, fault) =
                ParsedAssemblyMath::parse_corpus_display(&catalogue, source).unwrap_err();
            assert_eq!(range, bytes, "{source}");
            assert!(
                matches!(fault, Fault::MathSyntax { reason: actual, .. } if actual == reason),
                "{source}: {fault:?}"
            );
        }
        let limit = ParsedAssemblyMath::parse_corpus_display(&catalogue, r"\lim_{x}").unwrap();
        let ExprDraft::Call {
            callee: Callee::Primitive(PrimitiveId::Subscript),
            arguments,
        } = limit.draft()
        else {
            panic!("expected a subscript");
        };
        assert!(matches!(
            arguments.as_slice(),
            [
                ExprDraft::Call {
                    callee: Callee::Primitive(PrimitiveId::Limit),
                    arguments: empty,
                },
                ExprDraft::Literal { value },
            ] if empty.is_empty() && value == "x"
        ));
    }

    #[test]
    fn corpus_text_checks_the_complete_decoded_annotation() {
        let graph = seed().unwrap();
        let book = addressing(&graph).unwrap();
        let catalogue = notation(&book).unwrap();
        let inline =
            ParsedAssemblyMath::parse_corpus(&catalogue, r"\text{ is identified}").unwrap();
        inline.check_corpus().unwrap();
        let source = "\\underbrace{x}_{\\text{pending\n    review}}";
        let parsed = ParsedAssemblyMath::parse_corpus_display(&catalogue, source).unwrap();
        let ExprDraft::Call { arguments, .. } = parsed.draft() else {
            panic!("expected underbrace");
        };
        let ExprDraft::Text { runs } = &arguments[1] else {
            panic!("expected text");
        };
        assert_eq!(runs[0].text, "pending ");
        assert_eq!(runs[1].text, "review");
        assert_eq!(&source[runs[1].source.clone()], "review");
        parsed.check_corpus().unwrap();
        let pending = r"\underbrace{x}_{\text{pending}}";
        let (range, fault) =
            ParsedAssemblyMath::parse_corpus_display(&catalogue, pending).unwrap_err();
        assert_eq!(&pending[range], "pending");
        assert!(matches!(
            fault,
            Fault::MathSyntax {
                reason: Reason::PendingAnnotation,
                ..
            }
        ));
    }

    #[test]
    fn corpus_equation_keeps_operations_dependencies_and_surface() {
        let graph = seed().unwrap();
        let book = addressing(&graph).unwrap();
        let catalogue = notation(&book).unwrap();
        let paper = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../documents/paper/parts/partA.tex"
        ));
        let source = paper
            .lines()
            .find(|line| line.contains(r"\nabla_{\comovfield}\rewardfield"))
            .unwrap();
        let parsed = ParsedAssemblyMath::parse_corpus(&catalogue, source).unwrap();
        let primitive = |id, arguments| ExprDraft::Call {
            callee: Callee::Primitive(id),
            arguments,
        };
        let definition = |id| ExprDraft::Call {
            callee: Callee::Definition(id),
            arguments: vec![],
        };
        let gradient = |field| {
            primitive(
                PrimitiveId::Juxtapose,
                vec![
                    primitive(
                        PrimitiveId::Subscript,
                        vec![
                            primitive(PrimitiveId::Nabla, vec![]),
                            definition(DefinitionId::Comovfield),
                        ],
                    ),
                    definition(field),
                ],
            )
        };
        assert_eq!(
            parsed.draft(),
            &primitive(
                PrimitiveId::LessEqual,
                vec![
                    primitive(
                        PrimitiveId::Multiply,
                        vec![
                            gradient(DefinitionId::Rewardfield),
                            gradient(DefinitionId::Accountability)
                        ],
                    ),
                    ExprDraft::Literal { value: "0".into() },
                ],
            )
        );
        assert!(parsed.surface().iter().any(|event| matches!(event, MathSurfaceEvent::Spacing { intent: MathSpacingIntent::Ordinary, bytes } if &source[bytes.clone()] == "    ")));
        assert!(parsed.surface().iter().any(|event| matches!(event, MathSurfaceEvent::TerminalPunctuation { mark: ',', bytes } if &source[bytes.clone()] == ",")));
        assert_eq!(
            parsed
                .surface()
                .iter()
                .filter(|event| matches!(event, MathSurfaceEvent::Group { .. }))
                .count(),
            4
        );
        let checked = parsed.check_corpus().unwrap();
        let dependencies: Vec<_> = checked.effective_dependencies().collect();
        for id in [
            DefinitionId::Comovfield,
            DefinitionId::Rewardfield,
            DefinitionId::Accountability,
        ] {
            assert!(dependencies.contains(&id));
        }
    }

    #[test]
    fn corpus_spacing_is_named_and_unsupported_forms_refuse_at_source() {
        let graph = seed().unwrap();
        let book = addressing(&graph).unwrap();
        let catalogue = notation(&book).unwrap();
        for (token, intent) in [
            (r"\,", MathSpacingIntent::Thin),
            (r"\:", MathSpacingIntent::Medium),
            (r"\;", MathSpacingIntent::Thick),
            (r"\quad", MathSpacingIntent::Quad),
            (r"\qquad", MathSpacingIntent::DoubleQuad),
        ] {
            let source = format!(r"\nabla{token}\rewardfield");
            let parsed = ParsedAssemblyMath::parse_corpus(&catalogue, &source).unwrap();
            assert!(parsed.surface().iter().any(|event| matches!(event, MathSurfaceEvent::Spacing { intent: actual, bytes } if *actual == intent && &source[bytes.clone()] == token)));
        }
        let superscript = ParsedAssemblyMath::parse_corpus(&catalogue, r"\nabla^2").unwrap();
        assert!(matches!(
            superscript.draft(),
            ExprDraft::Call {
                callee: Callee::Primitive(PrimitiveId::Superscript),
                ..
            }
        ));
        let comma = ParsedAssemblyMath::parse_corpus(&catalogue, r"\nabla,").unwrap();
        let period = ParsedAssemblyMath::parse_corpus(&catalogue, r"\nabla.").unwrap();
        assert!(matches!(
            comma.surface().last(),
            Some(MathSurfaceEvent::TerminalPunctuation { mark: ',', .. })
        ));
        assert!(matches!(
            period.surface().last(),
            Some(MathSurfaceEvent::TerminalPunctuation { mark: '.', .. })
        ));
        assert_ne!(
            comma.surface(),
            ParsedAssemblyMath::parse_corpus(&catalogue, r"{\nabla},")
                .unwrap()
                .surface()
        );
        for (source, token, reason) in [
            (r"\readout", r"\readout", Some(Reason::UnexpectedToken)),
            (r"\DisplayClass{dynamics}", r"\DisplayClass", None),
            (r"\nabla\label{eq:f:opp}", r"\label", None),
            (r"\nabla\,_{c}", r"\,", Some(Reason::UnexpectedToken)),
            (r"\nabla_\,{c}", r"\,", Some(Reason::UnexpectedToken)),
            (r"\nabla{}_{c}", "_", Some(Reason::UnexpectedToken)),
        ] {
            let (range, fault) = ParsedAssemblyMath::parse_corpus(&catalogue, source).unwrap_err();
            assert_eq!(&source[range], token, "{source}");
            match (fault, reason) {
                (
                    Fault::MathSyntax {
                        reason: actual,
                        token: actual_token,
                        ..
                    },
                    Some(expected),
                ) => {
                    assert_eq!(actual, expected, "{source}");
                    assert_eq!(actual_token, token, "{source}");
                }
                (Fault::UnknownMathCommand { command }, None) => assert_eq!(command, token),
                (actual, expected) => panic!("{source}: {actual:?} did not match {expected:?}"),
            }
        }
    }

    #[test]
    fn source_names_parse_with_located_refusals() {
        let graph = seed().unwrap();
        let book = addressing(&graph).unwrap();
        let catalogue = notation(&book).unwrap();
        for id in [
            DefinitionId::Comovfield,
            DefinitionId::Readout,
            DefinitionId::Willvirtue,
            DefinitionId::Gensym,
        ] {
            let source = format!("\\{}", id.token());
            let parsed = parse_assembly_math(&catalogue, &source).unwrap();
            assert_eq!(parsed.commands()[0].bytes, 0..source.len());
            check_expression(&catalogue, parsed.into_draft()).unwrap();
        }
        let (bytes, fault) = parse_assembly_math(&catalogue, r"\unknown").unwrap_err();
        assert_eq!(bytes, 0..8);
        assert!(matches!(fault, Fault::UnknownMathCommand { .. }));
        let (bytes, fault) = parse_assembly_math(&catalogue, r"\gensym{x}").unwrap_err();
        assert_eq!(bytes, 7..8);
        assert!(matches!(fault, Fault::MathArguments { expected: 0, .. }));
    }
}

#[cfg(test)]
mod text_tests {
    use super::*;
    use crate::{
        NotationFault, NotationResource, addressing, check_document_expression, check_expression,
        notation, seed,
    };

    #[test]
    #[allow(clippy::too_many_lines)] // One fixture checks each text-grammar refusal at its range.
    fn math_text_is_decoded_not_tex() {
        let graph = seed().unwrap();
        let book = addressing(&graph).unwrap();
        let catalogue = notation(&book).unwrap();
        let source = r"\underbrace{\dot{\sigma}}_{\text{change in overlap}}";
        let parsed = parse_assembly_display_math(&catalogue, source).unwrap();
        let ExprDraft::Call { arguments, .. } = parsed.draft() else {
            panic!("underbrace root");
        };
        let ExprDraft::Text { runs } = &arguments[1] else {
            panic!("text annotation");
        };
        assert_eq!(runs[0].text, "change in overlap");
        assert_eq!(&source[runs[0].source.clone()], "change in overlap");
        assert_eq!(runs[0].decoded, 0..17);
        assert!(parsed.ranges().iter().any(|r| r.path == [1] && &source[r.bytes.clone()] == r"{\text{change in overlap}}"));
        for (source, reason, fragment) in [
            (r"\text{a@tag{x}}", Reason::InvalidTextCharacter, "@"),
            (r"\text{a\alpha}", Reason::InvalidTextCharacter, "\\"),
            ("\\text{a\nb}", Reason::InvalidTextCharacter, "\n"),
            (r"\text{a{b}", Reason::InvalidTextCharacter, "{"),
            (r"\text{a--b}", Reason::InvalidTextCharacter, "-"),
            (r"\text{a,,b}", Reason::InvalidTextCharacter, ","),
            (r"\text{a  b}", Reason::InvalidTextCharacter, " "),
            (r"\text{}", Reason::EmptyText, "}"),
            (r"\text{ }", Reason::EmptyText, " "),
            (r"\text{abc", Reason::UnclosedText, r"\text"),
        ] {
            let (range, fault) = parse_assembly_display_math(&catalogue, source).unwrap_err();
            assert!(source[range].contains(fragment), "{source:?}: {fault:?}");
            assert!(matches!(fault, Fault::MathSyntax { reason: actual, .. } if actual == reason));
        }
        for (source, pair) in [
            (r"\text{a--b}", "--"),
            (r"\text{a,,b}", ",,"),
            (r"\text{a  b}", "  "),
        ] {
            let (range, _) = parse_assembly_display_math(&catalogue, source).unwrap_err();
            let second = source.find(pair).unwrap() + 1;
            assert_eq!(range, second..second + 1);
        }
        for source in [r"\text{a}", r"\underbrace{x}_{\text{a}}"] {
            let (range, fault) = parse_assembly_math(&catalogue, source).unwrap_err();
            assert_eq!(
                &source[range],
                if source.starts_with(r"\text") {
                    r"\text{a}"
                } else {
                    r"\underbrace"
                }
            );
            assert!(matches!(
                fault,
                Fault::MathSyntax {
                    reason: Reason::UnexpectedToken,
                    ..
                }
            ));
        }
        let (range, fault) = parse_assembly_display_math(&catalogue, r"\text{a}}").unwrap_err();
        assert_eq!(range, 8..9);
        assert!(matches!(
            fault,
            Fault::MathSyntax {
                reason: Reason::UnexpectedToken,
                ..
            }
        ));
        for forbidden in [
            "$", "`", "<", ">", "&", "|", "_", "^", "~", "*", ":", "1", "'", ".", "\t",
        ] {
            let source = format!("\\text{{a{forbidden}b}}");
            let (range, fault) = parse_assembly_display_math(&catalogue, &source).unwrap_err();
            let start = source.find(forbidden).unwrap();
            assert_eq!(range, start..start + forbidden.len(), "{source}");
            assert!(matches!(
                fault,
                Fault::MathSyntax {
                    reason: Reason::InvalidTextCharacter,
                    ..
                }
            ));
        }
        let (range, fault) = parse_assembly_display_math(&catalogue, "x=y").unwrap_err();
        assert_eq!(range, 1..2);
        assert!(matches!(
            fault,
            Fault::MathSyntax {
                reason: Reason::UnexpectedToken,
                ..
            }
        ));
        let (range, fault) = parse_assembly_display_math(&catalogue, r"x\;=\;y+z").unwrap_err();
        assert_eq!(range, 7..8);
        assert!(matches!(
            fault,
            Fault::MathSyntax {
                reason: Reason::UnexpectedToken,
                ..
            }
        ));
        let (range, fault) =
            parse_assembly_display_math(&catalogue, r"\underbrace{x}_{\text{pending}}")
                .unwrap_err();
        let start = r"\underbrace{x}_{\text{pending}}".find("pending").unwrap();
        assert_eq!(range, start..start + 7);
        assert!(matches!(
            fault,
            Fault::MathSyntax {
                reason: Reason::PendingAnnotation,
                ..
            }
        ));
        let parsed = parse_assembly_display_math(&catalogue, source).unwrap();
        let standalone = check_expression(&catalogue, parsed.draft().clone()).unwrap_err();
        assert!(
            standalone
                .diagnostics()
                .iter()
                .any(|d| matches!(d.fault, NotationFault::TextOutsideDocument))
        );
        check_document_expression(&catalogue, parsed.into_draft()).unwrap();
        let merged = check_document_expression(
            &catalogue,
            ExprDraft::Text {
                runs: vec![
                    TextRun {
                        text: "change ".into(),
                        source: 0..7,
                        decoded: 0..7,
                    },
                    TextRun {
                        text: "in overlap".into(),
                        source: 7..17,
                        decoded: 7..17,
                    },
                ],
            },
        )
        .unwrap();
        let ExprDraft::Text { runs } = merged.draft() else {
            panic!("merged text");
        };
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "change in overlap");
        assert_eq!(runs[0].source, 0..17);
        let too_long = "a".repeat(257);
        let at_limit = "a".repeat(256);
        let accepted =
            parse_assembly_display_math(&catalogue, &format!("\\text{{{at_limit}}}")).unwrap();
        check_document_expression(&catalogue, accepted.into_draft()).unwrap();
        let (range, fault) =
            parse_assembly_display_math(&catalogue, &format!("\\text{{{too_long}}}")).unwrap_err();
        assert_eq!(range, 262..263);
        assert!(matches!(
            fault,
            Fault::Limit {
                resource: Resource::MathTextBytes,
                limit: 256,
                ..
            }
        ));
        let invalid = ExprDraft::Text {
            runs: vec![TextRun {
                text: too_long,
                source: 0..257,
                decoded: 0..257,
            }],
        };
        let error = check_document_expression(&catalogue, invalid).unwrap_err();
        assert!(error.diagnostics().iter().any(|d| matches!(
            d.fault,
            NotationFault::NotationLimit {
                resource: NotationResource::TextBytes,
                limit: 256,
                ..
            }
        )));
        let pending = ExprDraft::Call {
            callee: Callee::Primitive(PrimitiveId::Underbrace),
            arguments: vec![
                ExprDraft::Literal { value: "x".into() },
                ExprDraft::Text {
                    runs: vec![TextRun {
                        text: " pending ".into(),
                        source: 0..9,
                        decoded: 0..9,
                    }],
                },
            ],
        };
        let error = check_document_expression(&catalogue, pending).unwrap_err();
        assert!(
            error
                .diagnostics()
                .iter()
                .any(|d| matches!(d.fault, NotationFault::PendingAnnotation))
        );
    }
}
