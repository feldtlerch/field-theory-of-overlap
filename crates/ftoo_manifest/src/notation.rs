//! Closed semantic notation, checked before any rendering exists.
//! Syntax admission proves neither quantity typing nor mathematical truth.
mod ast;
mod catalogue;
mod diagnostics;
mod inherited;
mod primitives;
#[cfg(test)]
mod tests;
mod tiers;

use crate::{AddressBook, NodeId, NodeKind};
pub use ast::{
    ExprDraft, MAX_AST_NODES, MAX_DEPTH, MAX_EXPANSION_NODES, MAX_EXPRESSION_TEXT_BYTES,
    MAX_LITERAL_BYTES, MAX_TEXT_BYTES, MAX_TEXT_RUNS, MathSort, Signature, TextRun,
};
pub use catalogue::{
    DefinitionCategory, DefinitionId, DefinitionKind, DefinitionSpec, GeneratedDefinitionId,
    INHERITED_SOURCE_DECLARATIONS, INHERITED_SOURCE_FILES, INHERITED_VARIANCE_DECLARATION,
    inherited_decoded_declarations,
};
pub use diagnostics::{
    AliasTargetReason, DefinitionShapeReason, LiteralReason, NotationDiagnostic, NotationErrors,
    NotationFault, NotationOrigin, NotationPathPart, NotationResource, NotationSite, NotationStage,
    RegistryEntry, SymbolLookupFault,
};
pub use diagnostics::{RenderOwner, RenderTarget};
pub use inherited::GeneratedSourceEvidence;
pub use primitives::{PrimitiveId, PrimitiveOperation, PrimitiveSpec};
mod evidence;
pub use evidence::*;
pub use tiers::{PendingReason, SymbolStatus, SymbolTier};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Callee {
    Primitive(PrimitiveId),
    Definition(DefinitionId),
}

/// Checked entries cannot be assembled from authored statuses.
/// ```compile_fail,E0451
/// use ftoo_manifest::{CheckedDefinition, DefinitionSpec, NotationSite};
/// fn forge(spec: DefinitionSpec, site: NotationSite) -> CheckedDefinition {
///     CheckedDefinition { spec, command: "fake".into(), status: None, site }
/// }
/// ```
#[derive(Debug)]
pub struct CheckedDefinition {
    spec: DefinitionSpec,
    command: String,
    status: Option<SymbolStatus>,
    site: NotationSite,
}
impl CheckedDefinition {
    #[must_use]
    pub const fn spec(&self) -> &DefinitionSpec {
        &self.spec
    }
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }
    #[must_use]
    pub const fn status(&self) -> Option<&SymbolStatus> {
        self.status.as_ref()
    }
    #[must_use]
    pub const fn site(&self) -> &NotationSite {
        &self.site
    }
}
/// Catalogue admitted for production document output.
#[derive(Debug)]
pub struct ProductionUse;
/// Catalogue confined to diagnostic candidate measurements.
#[derive(Debug)]
pub struct DiagnosticUse;
/// A caller-supplied expected source key, independent of decoded body rows.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CandidateKey {
    pub command: String,
    pub signature: String,
    pub variant: String,
    pub source_path: String,
    pub source_declaration: String,
}
/// An immutable catalogue borrowing the exact supplied book.
/// ```compile_fail,E0451
/// use ftoo_manifest::{CheckedNotation, AddressBook};
/// fn forge<'a, 'g>(book: &'a AddressBook<'g>) -> CheckedNotation<'a, 'g> {
///     CheckedNotation { book, primitives: vec![], definitions: vec![], diagnostic_only: false,
///         generated_sources: Default::default(), use_kind: std::marker::PhantomData }
/// }
/// ```
/// ```compile_fail,E0277
/// let n: ftoo_manifest::CheckedNotation<'_, '_> = ().into();
/// ```
/// ```compile_fail,E0616
/// fn alter(n: &mut ftoo_manifest::CheckedNotation<'_, '_>) { n.definitions.clear(); }
/// ```
/// ```compile_fail,E0599
/// let n = ftoo_manifest::CheckedNotation::default();
/// ```
/// ```compile_fail,E0277
/// let n: ftoo_manifest::CheckedNotation<'_, '_> = serde_json::from_str("{}").unwrap();
/// ```
/// ```compile_fail,E0597
/// let graph = ftoo_manifest::seed().unwrap();
/// let notation = {
///     let book = ftoo_manifest::addressing(&graph).unwrap();
///     ftoo_manifest::notation(&book).unwrap()
/// };
/// println!("{:?}", notation);
/// ```
#[derive(Debug)]
pub struct CheckedNotation<'book, 'graph, Use = ProductionUse> {
    book: &'book AddressBook<'graph>,
    primitives: Vec<PrimitiveSpec>,
    definitions: Vec<CheckedDefinition>,
    diagnostic_only: bool,
    generated_sources: std::collections::BTreeMap<DefinitionId, GeneratedSourceEvidence>,
    use_kind: std::marker::PhantomData<Use>,
}
impl<Use> CheckedNotation<'_, '_, Use> {
    /// Exact graph and addressing bytes underlying this catalogue.
    /// # Errors
    /// Preserves projection and addressing validation faults.
    pub fn projection_bytes(&self) -> Result<Vec<u8>, crate::ProjectionError> {
        crate::wire::write_projection(self.book)
    }
    #[must_use]
    pub fn primitives(&self) -> &[PrimitiveSpec] {
        &self.primitives
    }
    #[must_use]
    pub fn definitions(&self) -> &[CheckedDefinition] {
        &self.definitions
    }
    #[must_use]
    pub const fn diagnostic_only(&self) -> bool {
        self.diagnostic_only
    }
    #[must_use]
    pub fn generated_sources(
        &self,
    ) -> &std::collections::BTreeMap<DefinitionId, GeneratedSourceEvidence> {
        &self.generated_sources
    }
    /// # Errors
    /// Refuses an identity absent from this checked catalogue.
    #[allow(clippy::result_large_err)] // Keep the existing structured diagnostic payload at the lookup boundary.
    #[allow(clippy::needless_pass_by_value)] // Preserve the established checked-catalogue lookup API.
    pub fn definition(&self, id: DefinitionId) -> Result<&CheckedDefinition, NotationDiagnostic> {
        self.definitions
            .iter()
            .find(|d| d.spec.id == id)
            .ok_or_else(|| NotationDiagnostic {
                rule: crate::RuleId::M047,
                stage: NotationStage::Catalogue,
                site: NotationSite::Expression { path: vec![] },
                fault: NotationFault::UnknownCallee {
                    callee: Callee::Definition(id),
                },
            })
    }
    /// Select the unique canonical without implying tag liveness.
    /// # Errors
    /// Refuses an object absent from this book's graph.
    /// # Panics
    /// Panics only if internal canonical coverage is corrupted, which callers cannot arrange.
    pub fn object_symbol(&self, object: NodeId) -> Result<&CheckedDefinition, SymbolLookupFault> {
        if self.book.graph().node(object).is_none() {
            return Err(SymbolLookupFault::AbsentObject { object });
        }
        Ok(self.definitions.iter().find(|d| matches!(d.spec.kind, DefinitionKind::Canonical { object: id, .. } if id == object)).expect("complete canonical coverage"))
    }
    /// # Errors
    /// Refuses absent objects before refusing a present nonquantity.
    /// ```compile_fail,E0308
    /// fn misuse(n: &ftoo_manifest::CheckedNotation<'_, '_>) {
    ///     n.quantity_symbol(ftoo_manifest::DefinitionId::Dimension);
    /// }
    /// ```
    pub fn quantity_symbol(&self, object: NodeId) -> Result<&CheckedDefinition, SymbolLookupFault> {
        let Some(node) = self.book.graph().node(object) else {
            return Err(SymbolLookupFault::AbsentObject { object });
        };
        match node.payload.kind() {
            NodeKind::Quantity => self.object_symbol(object),
            actual @ NodeKind::Claim => Err(SymbolLookupFault::NotQuantity { object, actual }),
        }
    }
}

/// Validate the compiled authority and derive status solely from this book.
/// # Errors
/// Returns complete, ordered diagnostics without a partially admitted catalogue.
pub fn notation<'book, 'graph>(
    book: &'book AddressBook<'graph>,
) -> Result<CheckedNotation<'book, 'graph>, NotationErrors> {
    construct(book, primitives::catalogue(), catalogue::try_catalogue()?)
}
/// Construct report-only notation from captured declarations and an independent expected set.
/// The returned type cannot be passed to document production's notation preparation.
/// # Errors
/// Refuses incomplete keys, unresolved source forms, or any shared catalogue fault.
pub fn diagnostic_notation<'book, 'graph>(
    book: &'book AddressBook<'graph>,
    captured: &[(&str, &str)],
    expected: &[CandidateKey],
) -> Result<CheckedNotation<'book, 'graph, DiagnosticUse>, String> {
    let primitives = primitives::catalogue();
    let (definitions, generated_ids, sources) =
        inherited::candidate_specs(captured, expected, &primitives)?;
    let mut inventory = DefinitionId::ALL.to_vec();
    inventory.extend(generated_ids.iter().cloned());
    let edges = catalogue::admit_selected(&primitives, &definitions, &inventory, &generated_ids)
        .map_err(|error| format!("candidate catalogue refused: {error:?}"))?;
    Ok(from_admitted(
        book,
        primitives,
        definitions,
        &edges,
        true,
        sources,
    ))
}
fn construct<'book, 'graph>(
    book: &'book AddressBook<'graph>,
    primitives: Vec<PrimitiveSpec>,
    definitions: Vec<DefinitionSpec>,
) -> Result<CheckedNotation<'book, 'graph>, NotationErrors> {
    let edges = catalogue::admit(&primitives, &definitions)?;
    Ok(from_admitted(
        book,
        primitives,
        definitions,
        &edges,
        false,
        std::collections::BTreeMap::new(),
    ))
}
fn from_admitted<'book, 'graph, Use>(
    book: &'book AddressBook<'graph>,
    primitives: Vec<PrimitiveSpec>,
    definitions: Vec<DefinitionSpec>,
    edges: &catalogue::Dependencies,
    diagnostic_only: bool,
    generated_sources: std::collections::BTreeMap<DefinitionId, GeneratedSourceEvidence>,
) -> CheckedNotation<'book, 'graph, Use> {
    let statuses: Vec<_> = definitions
        .iter()
        .map(|spec| {
            if matches!(spec.kind, DefinitionKind::Constructor { .. }) {
                None
            } else {
                Some(tiers::derive(spec.id.clone(), book, &definitions, edges))
            }
        })
        .collect();
    let checked = definitions
        .into_iter()
        .zip(statuses)
        .enumerate()
        .map(|(i, (spec, status))| CheckedDefinition {
            status,
            command: spec.command(),
            site: generated_sources.get(&spec.id).map_or_else(
                || catalogue::site(i, spec.id.clone()),
                |source| NotationSite::Registry {
                    file: source.path.clone(),
                    entry: RegistryEntry::Definition(spec.id.clone()),
                    index: i,
                    path: vec![],
                    source_range: Some(source.bytes.clone()),
                },
            ),
            spec,
        })
        .collect();
    CheckedNotation {
        book,
        primitives,
        definitions: checked,
        diagnostic_only,
        generated_sources,
        use_kind: std::marker::PhantomData,
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SymbolUse {
    definition: DefinitionId,
    origins: Vec<NotationOrigin>,
    status: SymbolStatus,
}
impl SymbolUse {
    #[must_use]
    pub fn definition(&self) -> DefinitionId {
        self.definition.clone()
    }
    #[must_use]
    pub fn origins(&self) -> &[NotationOrigin] {
        &self.origins
    }
    #[must_use]
    pub const fn status(&self) -> &SymbolStatus {
        &self.status
    }
}
/// A closed expression with bounded substitution and immutable provenance.
/// ```compile_fail,E0597
/// let graph = ftoo_manifest::seed().unwrap();
/// let book = ftoo_manifest::addressing(&graph).unwrap();
/// let catalogue = ftoo_manifest::notation(&book).unwrap();
/// let draft = {
///     let expression = ftoo_manifest::check_expression(&catalogue,
///         ftoo_manifest::ExprDraft::Literal { value: "x".into() }).unwrap();
///     expression.draft()
/// };
/// println!("{:?}", draft);
/// ```
/// ```compile_fail,E0451
/// use ftoo_manifest::{CheckedExpression, CheckedNotation, ExprDraft};
/// fn forge<'c, 'b, 'g>(catalogue: &'c CheckedNotation<'b, 'g>) -> CheckedExpression<'c, 'b, 'g> {
///     CheckedExpression { catalogue, draft: ExprDraft::Slot { index: 0 }, uses: vec![] }
/// }
/// ```
/// ```compile_fail,E0599
/// let e = ftoo_manifest::CheckedExpression::default();
/// ```
/// ```compile_fail,E0277
/// let e: ftoo_manifest::CheckedExpression<'_, '_, '_> = serde_json::from_str("{}").unwrap();
/// ```
/// ```compile_fail,E0277
/// let e: ftoo_manifest::CheckedExpression<'_, '_, '_> = ftoo_manifest::ExprDraft::Slot { index: 0 }.into();
/// ```
/// ```compile_fail,E0597
/// let n = {
///     let graph = ftoo_manifest::seed().unwrap();
///     let book = ftoo_manifest::addressing(&graph).unwrap();
///     ftoo_manifest::notation(&book).unwrap()
/// };
/// println!("{:?}", n);
/// ```
/// ```compile_fail,E0616
/// fn mutate(e: &mut ftoo_manifest::CheckedExpression<'_, '_, '_>) {
///     e.draft = ftoo_manifest::ExprDraft::Slot { index: 0 };
/// }
/// ```
/// ```compile_fail,E0597
/// let graph = ftoo_manifest::seed().unwrap();
/// let book = ftoo_manifest::addressing(&graph).unwrap();
/// let expression = {
///     let n = ftoo_manifest::notation(&book).unwrap();
///     ftoo_manifest::check_expression(&n, ftoo_manifest::ExprDraft::Literal { value: "x".into() }).unwrap()
/// };
/// println!("{:?}", expression);
/// ```
#[derive(Debug)]
pub struct CheckedExpression<'catalogue, 'book, 'graph, Use = ProductionUse> {
    catalogue: &'catalogue CheckedNotation<'book, 'graph, Use>,
    draft: ExprDraft,
    uses: Vec<SymbolUse>,
}
impl<'catalogue, 'book, 'graph, Use> CheckedExpression<'catalogue, 'book, 'graph, Use> {
    #[must_use]
    pub const fn catalogue(&self) -> &'catalogue CheckedNotation<'book, 'graph, Use> {
        self.catalogue
    }
    #[must_use]
    pub const fn draft(&self) -> &ExprDraft {
        &self.draft
    }
    #[must_use]
    pub fn uses(&self) -> &[SymbolUse] {
        &self.uses
    }
}
/// Check closed syntax and every transitive substituted occurrence.
/// # Errors
/// Returns AST or expansion diagnostics; never renderer readiness.
/// # Panics
/// Panics only if checked symbol status is internally corrupted, which callers cannot arrange.
pub fn check_expression<'catalogue, 'book, 'graph, Use>(
    catalogue: &'catalogue CheckedNotation<'book, 'graph, Use>,
    draft: ExprDraft,
) -> Result<CheckedExpression<'catalogue, 'book, 'graph, Use>, NotationErrors> {
    check_expression_inner(catalogue, draft, false)
}
/// Check a document-owned expression whose decoded text runs are admitted.
/// # Errors
/// Returns AST or expansion diagnostics; never renderer readiness.
pub fn check_document_expression<'catalogue, 'book, 'graph, Use>(
    catalogue: &'catalogue CheckedNotation<'book, 'graph, Use>,
    draft: ExprDraft,
) -> Result<CheckedExpression<'catalogue, 'book, 'graph, Use>, NotationErrors> {
    check_expression_inner(catalogue, draft, true)
}
fn check_expression_inner<'catalogue, 'book, 'graph, Use>(
    catalogue: &'catalogue CheckedNotation<'book, 'graph, Use>,
    mut draft: ExprDraft,
    allow_text: bool,
) -> Result<CheckedExpression<'catalogue, 'book, 'graph, Use>, NotationErrors> {
    if allow_text {
        ast::merge_plain_runs(&mut draft);
    }
    let definitions: Vec<_> = catalogue
        .definitions
        .iter()
        .map(|d| d.spec.clone())
        .collect();
    let site = NotationSite::Expression { path: vec![] };
    diagnostics::finish(ast::validate(
        &draft,
        0,
        &site,
        &catalogue.primitives,
        &definitions,
        allow_text,
    ))?;
    let uses = ast::expand(&draft, site, &definitions, 0)
        .map_err(|e| NotationErrors::from_diagnostics(vec![*e]).expect("one diagnostic"))?;
    let uses = uses
        .into_iter()
        .map(|(id, origins)| SymbolUse {
            definition: id.clone(),
            origins,
            status: catalogue
                .definition(id)
                .expect("validated expression identity")
                .status()
                .expect("symbol status")
                .clone(),
        })
        .collect();
    Ok(CheckedExpression {
        catalogue,
        draft,
        uses,
    })
}
