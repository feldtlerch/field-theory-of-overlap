//! Two derived forms, admitted only with the actual grammar and complete sweep.
// Large typed evidence retains original bytes and paths without lossy boxing seams.
#![allow(clippy::result_large_err)]
mod katex;
mod render;
mod support;
mod sweep;
#[cfg(test)]
mod tests;

use ftoo_manifest::{
    CheckedExpression, CheckedNotation, DefinitionId, NotationDiagnostic, NotationErrors,
    NotationFault, NotationOrigin, NotationSite, NotationStage, PendingReason, RenderOwner,
    RenderTarget, RuleId, SymbolLookupFault, SymbolUse,
};
use std::{fmt, io, path::PathBuf};
pub use support::{
    InstalledPackageChange, SupportCopy, SupportEntryKind, SupportIntegrityFault,
    SupportIoOperation, SupportMetadataReason,
};
pub use sweep::SweepRow;

pub const MAX_NOTATION_OUTPUT_BYTES: usize = 262_144;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterComponent {
    Runtime,
    KaTeX,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterOperation {
    ReadRuntimePin,
    Spawn,
    WriteInput,
    WaitOutput,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProtocolReason {
    InvalidUtf8,
    UnexpectedStatus,
    UnexpectedStderr,
    EmptyOutput,
    MissingMathml,
    InvalidVersionResponse,
    SetupFailure,
    BatchFrame { index: usize, reason: BatchReason },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BatchReason {
    TruncatedHeader,
    TruncatedPayload,
    WrongIndex { expected: u64, actual: u64 },
    UnknownStatus { value: u8 },
    TooManyRequests { maximum: usize, actual: usize },
    UnexpectedEof,
    ChangedAdapter { expected: Vec<u8>, actual: Vec<u8> },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SupportReason {
    Missing,
    Relative,
    RepositoryOverlap,
    EscapingEntry {
        component: AdapterComponent,
        resolved: PathBuf,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NotationAdapterFault {
    SupportChanged {
        member: String,
        expected: crate::SupportIdentity,
        actual: Option<crate::SupportIdentity>,
    },
    SupportConfiguration {
        value: Option<PathBuf>,
        reason: SupportReason,
    },
    Integrity(SupportIntegrityFault),
    Unavailable {
        component: AdapterComponent,
        kind: io::ErrorKind,
    },
    VersionMismatch {
        component: AdapterComponent,
        expected: String,
        actual: String,
    },
    Io {
        operation: AdapterOperation,
        kind: io::ErrorKind,
    },
    Protocol {
        status: Option<i32>,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        reason: ProtocolReason,
    },
}
impl fmt::Display for NotationAdapterFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NotationRenderError {
    Admission(NotationErrors),
    Adapter(NotationAdapterFault),
    Lookup(SymbolLookupFault),
}
impl fmt::Display for NotationRenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Admission(e) => e.fmt(f),
            Self::Adapter(_) | Self::Lookup(_) => write!(f, "{self:?}"),
        }
    }
}
impl std::error::Error for NotationRenderError {}
impl From<NotationAdapterFault> for NotationRenderError {
    fn from(e: NotationAdapterFault) -> Self {
        Self::Adapter(e)
    }
}
impl From<NotationErrors> for NotationRenderError {
    fn from(e: NotationErrors) -> Self {
        Self::Admission(e)
    }
}
type Result<T> = std::result::Result<T, NotationRenderError>;
fn admission(
    rule: RuleId,
    stage: NotationStage,
    site: NotationSite,
    fault: NotationFault,
) -> NotationRenderError {
    NotationRenderError::Admission(
        NotationErrors::from_diagnostics(vec![NotationDiagnostic {
            rule,
            stage,
            site,
            fault,
        }])
        .expect("one diagnostic"),
    )
}
fn rendered_site(
    owner: RenderOwner,
    case: &str,
    source: &str,
    origins: Vec<NotationOrigin>,
) -> NotationSite {
    NotationSite::Rendered {
        owner,
        case: case.into(),
        bytes: 0..source.len(),
        origins,
    }
}
#[cfg(test)]
fn typeset(
    support: &support::Support,
    target: RenderTarget,
    source: &str,
    site: NotationSite,
) -> Result<()> {
    typeset_with_mode(support, target, source, site, false).map(|_| ())
}
fn typeset_with_mode(
    support: &support::Support,
    target: RenderTarget,
    source: &str,
    site: NotationSite,
    display: bool,
) -> Result<bool> {
    typeset_with_adapter(target, source, site, || {
        if display {
            katex::invoke_display(support, source)
        } else {
            katex::invoke(support, Some(source))
        }
    })
}

fn typeset_with_adapter(
    target: RenderTarget,
    source: &str,
    site: NotationSite,
    invoke: impl FnOnce() -> std::result::Result<
        std::result::Result<String, String>,
        NotationAdapterFault,
    >,
) -> Result<bool> {
    let result = invoke()?;
    let markup = result.map_err(|message| {
        admission(
            RuleId::M051,
            NotationStage::Typesetting,
            site,
            NotationFault::KaTeXRejected {
                target,
                source: source.into(),
                message,
            },
        )
    })?;
    Ok(returned_display_mode(&markup))
}

pub(crate) fn returned_display_mode(markup: &str) -> bool {
    markup.starts_with("<span class=\"katex-display\">")
}

/// The only declaration/export surface; construction requires every sweep row.
/// ```compile_fail,E0616
/// fn alter(n: &mut ftoo_codegen::RenderableNotation<'_, '_, '_>) { n.declarations.clear(); }
/// ```
/// ```compile_fail,E0599
/// let n = ftoo_codegen::RenderableNotation::default();
/// ```
/// ```compile_fail,E0277
/// let n: ftoo_codegen::RenderableNotation<'_, '_, '_> = serde_json::from_str("{}").unwrap();
/// ```
/// ```compile_fail,E0451
/// fn forge(n: ftoo_codegen::RenderableNotation<'_, '_, '_>) {
///     let _ = ftoo_codegen::RenderableNotation { declarations: String::new(), ..n };
/// }
/// ```
/// ```compile_fail,E0515
/// fn escape(n: &ftoo_manifest::CheckedNotation<'_, '_>) -> ftoo_codegen::RenderedExpression<'static, 'static, 'static, 'static> {
///     let prepared = ftoo_codegen::prepare_notation(n).unwrap();
///     let e = prepared.check_expression(ftoo_manifest::ExprDraft::Literal { value: "x".into() }).unwrap();
///     e.render(ftoo_manifest::RenderTarget::Unicode).unwrap()
/// }
/// ```
#[derive(Debug)]
pub struct RenderableNotation<'catalogue, 'book, 'graph, Use = ftoo_manifest::ProductionUse> {
    catalogue: &'catalogue CheckedNotation<'book, 'graph, Use>,
    effective: Option<ftoo_audit::retention::RetainedNotation<'catalogue, 'book, 'graph>>,
    support: std::rc::Rc<support::Support>,
    declarations: String,
    rows: Vec<SweepRow>,
    pending: Vec<PendingEntry>,
}
impl<'catalogue, 'book, 'graph, Use> RenderableNotation<'catalogue, 'book, 'graph, Use> {
    /// Keep a verified support bracket and a scoped notation session around related renders.
    /// # Errors
    /// Refuses support changes, adapter faults, and errors returned by the caller.
    pub(crate) fn with_support_scope<T, E: From<NotationAdapterFault>>(
        &self,
        run: impl FnOnce() -> std::result::Result<T, E>,
    ) -> std::result::Result<T, E> {
        self.support.scope(
            &support::repository().join("tools/notation/check.cjs"),
            || {
                self.support.enable_session();
                run()
            },
        )
    }
    /// Check the complete emitted Markdown display body with the pinned strict adapter.
    /// # Errors
    /// Refuses changed support, adapter failure, or rejected display mathematics.
    pub(crate) fn check_markdown_display_source(&self, source: &str) -> Result<bool> {
        self.support.scope(
            &support::repository().join("tools/notation/check.cjs"),
            || {
                typeset_with_mode(
                    &self.support,
                    RenderTarget::Unicode,
                    source,
                    rendered_site(
                        RenderOwner::Expression,
                        "markdown display",
                        source,
                        Vec::new(),
                    ),
                    true,
                )
            },
        )
    }
    /// Render a checked expanded source as `MathML` through the pinned strict adapter.
    /// # Errors
    /// Refuses unavailable or changed notation support and returns parser refusals unchanged.
    pub(crate) fn mathml_inline(
        &self,
        source: &str,
    ) -> std::result::Result<std::result::Result<String, String>, NotationAdapterFault> {
        katex::invoke_mathml(&self.support, source)
    }
    /// Render a checked expanded display source as `MathML` through the pinned strict adapter.
    /// # Errors
    /// Refuses unavailable or changed notation support and returns parser refusals unchanged.
    pub(crate) fn mathml_display(
        &self,
        source: &str,
    ) -> std::result::Result<std::result::Result<String, String>, NotationAdapterFault> {
        katex::invoke_mathml_display(&self.support, source)
    }
    /// # Panics
    /// Panics only if an admitted inherited definition has no derived status, which callers cannot arrange.
    #[must_use]
    pub fn status_artifact(&self) -> Vec<u8> {
        let inherited: Vec<_> = self
            .catalogue
            .definitions()
            .iter()
            .filter(|definition| {
                matches!(
                    definition.spec().kind(),
                    ftoo_manifest::DefinitionKind::Inherited { .. }
                )
            })
            .map(|definition| {
                let status = self
                    .pending
                    .iter()
                    .find(|entry| entry.definition() == definition.spec().id())
                    .expect("inherited status");
                serde_json::json!({
                    "definition": definition.spec().id().token(),
                    "tier": "pending",
                    "reasons": status.reasons().iter().map(ToString::to_string).collect::<Vec<_>>()
                })
            })
            .collect();
        let dependents: Vec<_> = self
            .pending
            .iter()
            .filter(|entry| {
                matches!(
                    self.catalogue
                        .definition(entry.definition())
                        .expect("checked pending identity")
                        .spec()
                        .kind(),
                    ftoo_manifest::DefinitionKind::Canonical { .. }
                        | ftoo_manifest::DefinitionKind::Alias { .. }
                ) && entry
                    .reasons()
                    .iter()
                    .all(|reason| matches!(reason, PendingReason::InheritedUnbound { .. }))
            })
            .map(|entry| {
                serde_json::json!({
                    "definition": entry.definition().token(),
                    "tier": "pending",
                    "reasons": entry.reasons().iter().map(ToString::to_string).collect::<Vec<_>>()
                })
            })
            .collect();
        let mut bytes =
            serde_json::json!({"schema": 1, "inherited": inherited, "dependents": dependents})
                .to_string()
                .into_bytes();
        bytes.push(b'\n');
        bytes
    }
    #[must_use]
    pub fn declarations(&self) -> &str {
        &self.declarations
    }
    #[must_use]
    pub(crate) fn retained(&self) -> Option<&ftoo_audit::retention::RetainedNotation<'_, '_, '_>> {
        self.effective.as_ref()
    }
    #[must_use]
    pub fn sweep_rows(&self) -> &[SweepRow] {
        &self.rows
    }
    /// Count the strict typesetting calls for this checked catalogue.
    /// # Panics
    /// Panics only if a checked pending entry lacks its catalogue definition, which the constructor cannot arrange.
    #[must_use]
    pub fn typesetting_calls(&self) -> usize {
        (self.rows.len() + self.pending.len()) * 2
            - self
                .pending
                .iter()
                .filter(|entry| {
                    matches!(
                        self.catalogue
                            .definition(entry.definition())
                            .expect("checked pending identity")
                            .spec()
                            .kind(),
                        ftoo_manifest::DefinitionKind::Inherited { .. }
                    )
                })
                .count()
    }
    #[must_use]
    pub const fn catalogue(&self) -> &'catalogue CheckedNotation<'book, 'graph, Use> {
        self.catalogue
    }
    /// Bind a closed expression to this exact renderable catalogue.
    /// # Errors
    /// Returns the unchanged semantic admission faults for an invalid draft.
    pub fn check_expression<'a>(
        &'a self,
        draft: ftoo_manifest::ExprDraft,
    ) -> Result<RenderableExpression<'a, 'catalogue, 'book, 'graph, Use>> {
        let expression = ftoo_manifest::check_expression(self.catalogue, draft)?;
        Ok(RenderableExpression {
            notation: self,
            expression,
        })
    }
    /// Bind a checked document expression, including its bounded plain text runs.
    /// # Errors
    /// Returns semantic admission faults for an invalid draft.
    pub fn check_document_expression<'a>(
        &'a self,
        draft: ftoo_manifest::ExprDraft,
    ) -> Result<RenderableExpression<'a, 'catalogue, 'book, 'graph, Use>> {
        let expression = ftoo_manifest::check_document_expression(self.catalogue, draft)?;
        Ok(RenderableExpression {
            notation: self,
            expression,
        })
    }
    fn render<'a>(
        &'a self,
        expression: &CheckedExpression<'catalogue, 'book, 'graph, Use>,
        target: RenderTarget,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph, Use>> {
        self.support.scope(
            &support::repository().join("tools/notation/check.cjs"),
            || self.render_inner(expression, target, false, None, false),
        )
    }
    fn render_display<'a>(
        &'a self,
        expression: &CheckedExpression<'catalogue, 'book, 'graph, Use>,
        target: RenderTarget,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph, Use>> {
        self.support.scope(
            &support::repository().join("tools/notation/check.cjs"),
            || self.render_inner(expression, target, true, None, false),
        )
    }
    fn render_inner<'a>(
        &'a self,
        expression: &CheckedExpression<'catalogue, 'book, 'graph, Use>,
        target: RenderTarget,
        display: bool,
        print: Option<&[ftoo_manifest::MathPrintEvent]>,
        corpus_display: bool,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph, Use>> {
        let render_expression = if display && !corpus_display {
            render::display_expression_with_print
        } else {
            render::expression_with_print
        };
        let expanded = render_expression(
            self.effective.as_ref(),
            self.catalogue,
            expression.draft(),
            RenderTarget::Unicode,
            RenderOwner::Expression,
            "expression",
            print,
        )?;
        let unicode_display = typeset_with_mode(
            &self.support,
            RenderTarget::Unicode,
            &expanded.source,
            expanded.site(RenderOwner::Expression, "expression"),
            display,
        )?;
        let (source, returned_display) = match target {
            RenderTarget::Unicode => (expanded.source, unicode_display),
            RenderTarget::Macro => {
                let result = render_expression(
                    self.effective.as_ref(),
                    self.catalogue,
                    expression.draft(),
                    target,
                    RenderOwner::Expression,
                    "expression",
                    print,
                )?;
                let uses_inherited = expression.uses().iter().any(|usage| {
                    matches!(
                        self.catalogue
                            .definition(usage.definition())
                            .expect("checked expression identity")
                            .spec()
                            .kind(),
                        ftoo_manifest::DefinitionKind::Inherited { .. }
                    )
                });
                let context = if uses_inherited {
                    render::temporary_context(self.effective.as_ref(), self.catalogue)?
                } else {
                    self.declarations.clone()
                };
                let temporary_result = if uses_inherited {
                    let temporary_render = if display && !corpus_display {
                        render::temporary_display_expression_with_print
                    } else {
                        render::temporary_expression_with_print
                    };
                    Some(temporary_render(
                        self.effective.as_ref(),
                        self.catalogue,
                        expression.draft(),
                        target,
                        RenderOwner::Expression,
                        "expression",
                        print,
                    )?)
                } else {
                    None
                };
                let validation_source = temporary_result
                    .as_ref()
                    .map_or(result.source.as_str(), |temporary| {
                        temporary.source.as_str()
                    });
                let combined = render::combine(
                    &context,
                    validation_source,
                    result.site(RenderOwner::Expression, "expression"),
                )?;
                let returned_display = typeset_with_mode(
                    &self.support,
                    target,
                    &combined,
                    rendered_site(
                        RenderOwner::Expression,
                        "expression",
                        &combined,
                        expanded.origins,
                    ),
                    display,
                )?;
                (result.source, returned_display)
            }
        };
        Ok(RenderedExpression {
            notation: self,
            source,
            display: returned_display,
            uses: expression.uses().to_vec(),
            pending: pending_uses(&self.pending, expression.uses()),
        })
    }
}

/// An admitted expression that selects its own renderable catalogue; callers
/// cannot pass it to another catalogue or substitute a cached status.
/// ```compile_fail,E0616
/// fn change(e: &mut ftoo_codegen::RenderableExpression<'_, '_, '_, '_>) { e.expression = todo!(); }
/// ```
#[derive(Debug)]
pub struct RenderableExpression<'a, 'catalogue, 'book, 'graph, Use = ftoo_manifest::ProductionUse> {
    notation: &'a RenderableNotation<'catalogue, 'book, 'graph, Use>,
    expression: CheckedExpression<'catalogue, 'book, 'graph, Use>,
}
/// Corpus rendering owns the checked grammar and source intent.
/// ```compile_fail,E0599
/// let graph = ftoo_manifest::seed().unwrap();
/// let book = ftoo_manifest::addressing(&graph).unwrap();
/// let catalogue = ftoo_manifest::notation(&book).unwrap();
/// let prepared = ftoo_codegen::prepare_notation(&catalogue).unwrap();
/// let parsed = ftoo_manifest::ParsedAssemblyMath::parse_corpus(&catalogue, "g=0").unwrap();
/// let corpus = prepared.bind_corpus(parsed.check_corpus().unwrap()).unwrap();
/// corpus.render(ftoo_manifest::RenderTarget::Unicode).unwrap();
/// ```
#[derive(Debug)]
pub struct RenderableCorpusMath<'a, 'catalogue, 'book, 'graph> {
    expression: RenderableExpression<'a, 'catalogue, 'book, 'graph>,
    print: Vec<ftoo_manifest::MathPrintEvent>,
    grammar: ftoo_manifest::MathSourceGrammar,
}
impl<'a, 'catalogue, 'book, 'graph> RenderableCorpusMath<'a, 'catalogue, 'book, 'graph> {
    /// Render source-backed corpus mathematics using its admitted grammar.
    /// # Errors
    /// Refuses missing or inconsistent presentation and changed structure.
    pub fn render_source(
        &self,
        target: RenderTarget,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph>> {
        self.expression
            .render_source_inner(target, &self.print, false, Some(self.grammar))
    }
    /// Render a corpus display with display layout and corpus grammar.
    /// # Errors
    /// Refuses missing or inconsistent presentation and changed structure.
    pub fn render_display_source(
        &self,
        target: RenderTarget,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph>> {
        self.expression
            .render_source_inner(target, &self.print, true, Some(self.grammar))
    }
}
impl<'catalogue, 'book, 'graph>
    RenderableNotation<'catalogue, 'book, 'graph, ftoo_manifest::ProductionUse>
{
    /// Bind a checked corpus carrier to its checked rendering catalogue.
    /// # Errors
    /// Refuses a carrier checked against a different catalogue.
    pub fn bind_corpus<'a>(
        &'a self,
        corpus: ftoo_manifest::CheckedCorpusMath<'catalogue, 'book, 'graph>,
    ) -> Result<RenderableCorpusMath<'a, 'catalogue, 'book, 'graph>> {
        let (expression, print, grammar) = corpus.into_render_parts();
        if !std::ptr::eq(expression.catalogue(), self.catalogue) {
            return Err(admission(
                RuleId::M051,
                NotationStage::Ast,
                NotationSite::Expression { path: vec![] },
                NotationFault::SourcePresentation {
                    reason: "corpus presentation belongs to another catalogue".into(),
                },
            ));
        }
        Ok(RenderableCorpusMath {
            expression: RenderableExpression {
                notation: self,
                expression,
            },
            print,
            grammar,
        })
    }
}
impl<'a, 'catalogue, 'book, 'graph, Use> RenderableExpression<'a, 'catalogue, 'book, 'graph, Use> {
    /// # Errors
    /// Refuses output limits, changed support, adapter failures and grammar rejection.
    pub fn render(
        &self,
        target: RenderTarget,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph, Use>> {
        self.notation.render(&self.expression, target)
    }
    /// Render a display spelling under the library's display layout.
    /// # Errors
    /// Refuses output limits, changed support, adapter failures and grammar rejection.
    pub fn render_display(
        &self,
        target: RenderTarget,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph, Use>> {
        self.notation.render_display(&self.expression, target)
    }
}
impl<'a, 'catalogue, 'book, 'graph>
    RenderableExpression<'a, 'catalogue, 'book, 'graph, ftoo_manifest::ProductionUse>
{
    /// Render one source-backed expression and reparse its emitted spelling.
    /// # Errors
    /// Refuses a source presentation or rendering that changes the checked structure.
    pub fn render_source(
        &self,
        target: RenderTarget,
        print: &[ftoo_manifest::MathPrintEvent],
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph>> {
        self.render_source_inner(target, print, false, None)
    }
    /// Render and reparse a source-backed display expression.
    /// # Errors
    /// Refuses a source presentation or rendering that changes the checked structure.
    pub fn render_display_source(
        &self,
        target: RenderTarget,
        print: &[ftoo_manifest::MathPrintEvent],
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph>> {
        self.render_source_inner(target, print, true, None)
    }
    fn render_source_inner(
        &self,
        target: RenderTarget,
        print: &[ftoo_manifest::MathPrintEvent],
        display: bool,
        grammar: Option<ftoo_manifest::MathSourceGrammar>,
    ) -> Result<RenderedExpression<'a, 'catalogue, 'book, 'graph>> {
        let rendered = self.notation.support.scope(
            &support::repository().join("tools/notation/check.cjs"),
            || {
                self.notation.render_inner(
                    &self.expression,
                    target,
                    display,
                    Some(print),
                    matches!(
                        grammar,
                        Some(ftoo_manifest::MathSourceGrammar::CorpusDisplay)
                    ),
                )
            },
        )?;
        let catalogue = self.notation.catalogue;
        let parsed = if matches!(
            grammar,
            Some(ftoo_manifest::MathSourceGrammar::CorpusDisplay)
        ) {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(catalogue, rendered.source())
                .map(|parsed| (parsed.draft().clone(), parsed.print().to_vec()))
        } else if matches!(grammar, Some(ftoo_manifest::MathSourceGrammar::Corpus)) {
            ftoo_manifest::ParsedAssemblyMath::parse_corpus(catalogue, rendered.source())
                .map(|parsed| (parsed.draft().clone(), parsed.print().to_vec()))
        } else if display {
            ftoo_manifest::parse_assembly_display_math(catalogue, rendered.source())
                .map(|parsed| (parsed.draft().clone(), parsed.print().to_vec()))
        } else {
            ftoo_manifest::parse_assembly_math(catalogue, rendered.source())
                .map(|parsed| (parsed.draft().clone(), parsed.print().to_vec()))
        }
        .map_err(|(bytes, cause)| {
            admission(
                RuleId::M053,
                NotationStage::Ast,
                NotationSite::Expression { path: vec![] },
                NotationFault::SourcePresentation {
                    reason: format!("emitted spelling does not reparse at {bytes:?}: {cause:?}"),
                },
            )
        })?;
        if !catalogue.same_expanded_draft(self.expression.draft(), &parsed.0) {
            return Err(admission(
                RuleId::M053,
                NotationStage::Ast,
                NotationSite::Expression { path: vec![] },
                NotationFault::SourcePresentation {
                    reason: "emitted spelling changes the expanded operation tree".into(),
                },
            ));
        }
        for event in print {
            if !parsed
                .1
                .iter()
                .any(|actual| actual.path == event.path && actual.kind == event.kind)
            {
                return Err(admission(
                    RuleId::M053,
                    NotationStage::Ast,
                    NotationSite::Expression { path: vec![] },
                    NotationFault::SourcePresentation {
                        reason: "emitted spelling loses source grouping or operator intent".into(),
                    },
                ));
            }
        }
        binary_minus_preserved(print, &parsed.1)?;
        Ok(rendered)
    }
}
fn binary_minus_preserved(
    source: &[ftoo_manifest::MathPrintEvent],
    emitted: &[ftoo_manifest::MathPrintEvent],
) -> Result<()> {
    for event in emitted
        .iter()
        .filter(|event| event.kind == ftoo_manifest::MathPrintKind::BinaryMinus)
    {
        if !source.iter().any(|original| {
            original.kind == ftoo_manifest::MathPrintKind::BinaryMinus
                && original.path == event.path
        }) {
            return Err(admission(
                RuleId::M053,
                NotationStage::Ast,
                NotationSite::Expression { path: vec![] },
                NotationFault::SourcePresentation {
                    reason: "emitted spelling adds binary-minus intent".into(),
                },
            ));
        }
    }
    Ok(())
}

/// Returned bytes have passed the pinned grammar under retained integrity.
/// ```compile_fail,E0616
/// fn alter(e: &mut ftoo_codegen::RenderedExpression<'_, '_, '_, '_>) { e.source.clear(); }
/// ```
/// ```compile_fail,E0277
/// let e: ftoo_codegen::RenderedExpression<'_, '_, '_, '_> = String::new().into();
/// ```
/// ```compile_fail,E0599
/// let e = ftoo_codegen::RenderedExpression::default();
/// ```
/// ```compile_fail,E0277
/// let e: ftoo_codegen::RenderedExpression<'_, '_, '_, '_> = serde_json::from_str("{}").unwrap();
/// ```
/// ```compile_fail,E0624
/// fn cross(a: &ftoo_codegen::RenderableNotation<'_, '_, '_>, b: &ftoo_manifest::CheckedExpression<'_, '_, '_>) {
///     a.render(b, ftoo_manifest::RenderTarget::Unicode).unwrap();
/// }
/// ```
#[derive(Debug)]
pub struct RenderedExpression<'a, 'catalogue, 'book, 'graph, Use = ftoo_manifest::ProductionUse> {
    notation: &'a RenderableNotation<'catalogue, 'book, 'graph, Use>,
    source: String,
    display: bool,
    uses: Vec<SymbolUse>,
    pending: Vec<PendingEntry>,
}
impl<'a, 'catalogue, 'book, 'graph, Use> RenderedExpression<'a, 'catalogue, 'book, 'graph, Use> {
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }
    #[must_use]
    pub const fn is_display(&self) -> bool {
        self.display
    }
    #[must_use]
    pub fn pending_entries(&self) -> &[PendingEntry] {
        &self.pending
    }
    #[must_use]
    pub fn uses(&self) -> &[SymbolUse] {
        &self.uses
    }
    #[must_use]
    pub const fn notation(&self) -> &'a RenderableNotation<'catalogue, 'book, 'graph, Use> {
        self.notation
    }
}

/// Admit declarations, collisions and the entire generated invocation sweep.
/// # Errors
/// Missing support requires separate preparation; this function never installs,
/// fetches, repairs, caches external integrity or skips a missing prerequisite.
pub fn prepare_notation<'catalogue, 'book, 'graph>(
    catalogue: &'catalogue CheckedNotation<'book, 'graph>,
) -> Result<RenderableNotation<'catalogue, 'book, 'graph>> {
    prepare_checked_notation(catalogue)
}
/// Prepare a report-only catalogue through the same declaration and strict sweep.
/// Its use type cannot enter document production's preparation entry points.
/// # Errors
/// Returns the unchanged preparation and strict-adapter refusals.
/// ```compile_fail,E0308
/// fn leak<'c, 'b, 'g>(n: &'c ftoo_manifest::CheckedNotation<'b, 'g, ftoo_manifest::DiagnosticUse>) {
///     let _ = ftoo_codegen::prepare_notation(n);
/// }
/// ```
pub fn prepare_diagnostic_notation<'catalogue, 'book, 'graph>(
    catalogue: &'catalogue CheckedNotation<'book, 'graph, ftoo_manifest::DiagnosticUse>,
) -> Result<RenderableNotation<'catalogue, 'book, 'graph, ftoo_manifest::DiagnosticUse>> {
    prepare_checked_notation(catalogue)
}
fn prepare_checked_notation<'catalogue, 'book, 'graph, Use>(
    catalogue: &'catalogue CheckedNotation<'book, 'graph, Use>,
) -> Result<RenderableNotation<'catalogue, 'book, 'graph, Use>> {
    let _phase = crate::telemetry::Phase::new("notation.preparation");
    let location = std::env::var_os("FTOO_NOTATION_SUPPORT").map(PathBuf::from);
    let support = std::rc::Rc::new(support::resolve(location.as_deref())?);
    let records = render::declarations(None, catalogue)?;
    let (declarations, rows, pending) =
        sweep::prepared(None, catalogue, &support, &records, false)?;
    Ok(RenderableNotation {
        catalogue,
        effective: None,
        support,
        declarations,
        rows,
        pending,
    })
}

pub(crate) fn with_preparation<'c, 'b, 'g, T, E>(
    effective: Option<&ftoo_audit::retention::RetainedNotation<'c, 'b, 'g>>,
    catalogue: &'c CheckedNotation<'b, 'g>,
    run: impl FnOnce(&RenderableNotation<'_, '_, '_>) -> std::result::Result<T, E>,
) -> std::result::Result<T, E>
where
    E: From<NotationRenderError> + From<NotationAdapterFault>,
{
    let location = std::env::var_os("FTOO_NOTATION_SUPPORT").map(PathBuf::from);
    let support = std::rc::Rc::new(support::resolve(location.as_deref())?);
    let records = render::declarations(effective, catalogue)?;
    sweep::with_prepared(
        effective,
        catalogue,
        &support,
        &records,
        false,
        |(declarations, rows, pending)| {
            let notation = RenderableNotation {
                catalogue,
                effective: effective.cloned(),
                support: std::rc::Rc::clone(&support),
                declarations,
                rows,
                pending,
            };
            run(&notation)
        },
    )
}

/// Checked explanation for one pending symbol. Construction is private to preparation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PendingEntry {
    definition: DefinitionId,
    order: usize,
    macro_body: String,
    unicode_body: String,
    reasons: Vec<PendingReason>,
    origins: Vec<NotationOrigin>,
}
impl PendingEntry {
    #[cfg(test)]
    pub(crate) fn fixture(
        definition: DefinitionId,
        order: usize,
        body: &str,
        reasons: Vec<PendingReason>,
        origins: Vec<NotationOrigin>,
    ) -> Self {
        Self {
            definition,
            order,
            macro_body: body.into(),
            unicode_body: body.into(),
            reasons,
            origins,
        }
    }
    pub(crate) const fn order(&self) -> usize {
        self.order
    }
    #[must_use]
    pub fn body_macro(&self) -> &str {
        &self.macro_body
    }
    #[must_use]
    pub fn body_unicode(&self) -> &str {
        &self.unicode_body
    }
    #[must_use]
    pub fn definition(&self) -> DefinitionId {
        self.definition.clone()
    }
    #[must_use]
    pub fn body(&self, target: RenderTarget) -> &str {
        match target {
            RenderTarget::Macro => &self.macro_body,
            RenderTarget::Unicode => &self.unicode_body,
        }
    }
    #[must_use]
    pub fn reasons(&self) -> &[PendingReason] {
        &self.reasons
    }
    #[must_use]
    pub fn origins(&self) -> &[NotationOrigin] {
        &self.origins
    }
}
fn pending_uses(prepared: &[PendingEntry], uses: &[SymbolUse]) -> Vec<PendingEntry> {
    prepared
        .iter()
        .filter_map(|entry| {
            let occurrence = uses
                .iter()
                .find(|used| used.definition() == entry.definition)?;
            if entry
                .reasons
                .iter()
                .all(|reason| matches!(reason, PendingReason::InheritedUnbound { .. }))
            {
                return None;
            }
            let mut result = entry.clone();
            result.origins = occurrence.origins().to_vec();
            Some(result)
        })
        .collect()
}
