//! Bounded equation structure. Importers build drafts; only admission creates checked trees.

use super::Site;
use crate::{ExprDraft, MathSpacingIntent};

/// Checked effects stay outside the algebraic operand. The original slot
/// owns the wrapper bytes and the enclosing grid owns the grant mask.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MathScope {
    Grant,
    Quote,
    QuoteBeforeComparison,
}

/// Recover a checked operand before passing its pure syntax to the catalogue.
/// # Errors
/// Returns an error for an unbounded or misplaced checking call.
pub fn scoped_operand(source: &str, display: bool) -> Result<(Option<MathScope>, String), String> {
    const RELATION: &str = r"\proptoconst{c:nu}";
    const NORM: &str = r"\quoted{\normGcov{\caringcovector{i}{j}}}";
    const FRACTION: &str = r"\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}} {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}}";
    if source.contains(r"\CheckedSum") || source.contains(r"\dimof") {
        return Err("unsupported checking command".into());
    }
    if source.contains(r"\proptoconst") {
        let body = source
            .trim_start()
            .strip_prefix(RELATION)
            .ok_or("uncompared posting")?
            .trim_start();
        let compact: String = body.split_whitespace().collect();
        if !display
            || compact
                != r"\nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}+\sum_j\foldchangeterm{i}{j}\right)"
        {
            return Err("unsupported granted relation".into());
        }
        return Ok((Some(MathScope::Grant), body.into()));
    }
    if source.contains(r"\quoted") {
        let compact = source.split_whitespace().collect::<Vec<_>>().join(" ");
        if display
            && let Some(prefix) = compact.strip_suffix(
                r"=\cos\angle(\caringcovector{i}{j},\,\feelingcovector{j}),\qquad\dimratio,\quad",
            )
            && let Some(body) = prefix.strip_prefix(r"\lean{i}{j}=")
            && body.trim() == FRACTION
        {
            return Ok((
                Some(MathScope::Quote),
                compact.replacen(FRACTION, &FRACTION[8..FRACTION.len() - 1], 1),
            ));
        }
        if !display
            && let Some(after) = compact.strip_prefix(NORM)
            && matches!(after, "" | ">0")
        {
            let scope = if after.is_empty() {
                MathScope::Quote
            } else {
                MathScope::QuoteBeforeComparison
            };
            return Ok((Some(scope), NORM[8..NORM.len() - 1].into()));
        }
        return Err("unsupported mathematical quotation".into());
    }
    Ok((None, source.into()))
}

const MAX_NESTING: usize = 16;
const MAX_GRID_ROWS: usize = 64;
const MAX_GRID_COLUMNS: usize = 16;
const MAX_CELLS: usize = 4096;
const MAX_TREE_NODES: usize = 8192;
const MAX_EXPRESSION_NODES: usize = 8192;
const MAX_LEAF_AST_NODES: usize = crate::MAX_AST_NODES;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EquationKind {
    Equation,
    Align,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GridKind {
    Gathered,
    Split,
    Cases,
    Pmatrix,
    Smallmatrix,
    Array,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrayColumn {
    Left,
    Center,
    Right,
}

impl ArrayColumn {
    #[must_use]
    pub fn parse(token: char) -> Option<Self> {
        match token {
            'l' => Some(Self::Left),
            'c' => Some(Self::Center),
            'r' => Some(Self::Right),
            _ => None,
        }
    }
}

/// A checked array specification has one separator flag at every column boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArrayColumns {
    columns: Vec<ArrayColumn>,
    separators: Vec<bool>,
}

impl ArrayColumns {
    /// # Errors
    /// Refuses unsupported decorators or a column count outside the bound.
    pub fn parse(spec: &str) -> Result<Self, EquationFault> {
        let mut columns = Vec::new();
        let mut separators = vec![false];
        for token in spec.chars() {
            if token == '|' {
                let last = separators.last_mut().ok_or(EquationFault::Shape)?;
                if *last {
                    return Err(EquationFault::Shape);
                }
                *last = true;
            } else {
                let column = ArrayColumn::parse(token).ok_or(EquationFault::Shape)?;
                if columns.len() >= MAX_GRID_COLUMNS {
                    return Err(EquationFault::Columns);
                }
                columns.push(column);
                separators.push(false);
            }
        }
        if columns.is_empty() {
            return Err(EquationFault::Columns);
        }
        Ok(Self {
            columns,
            separators,
        })
    }
    #[must_use]
    pub fn columns(&self) -> &[ArrayColumn] {
        &self.columns
    }
    #[must_use]
    pub fn separators(&self) -> &[bool] {
        &self.separators
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowGap {
    None,
    FourPt,
}
impl RowGap {
    #[must_use]
    pub fn parse(option: Option<&str>) -> Option<Self> {
        match option {
            None => Some(Self::None),
            Some("4pt") => Some(Self::FourPt),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Suppression {
    None,
    Notag,
    Nonumber,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NumberingKind {
    Automatic,
    Starred,
    Notag,
    Nonumber,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NumberingEvent {
    pub row: usize,
    pub kind: NumberingKind,
    pub site: Site,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationLabel {
    pub key: String,
    pub owner_row: usize,
    pub site: Site,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnnotationRun {
    Prose(String),
    Math {
        source: String,
        expression: ExprDraft,
    },
    RawMath(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationTagCells {
    pub star: bool,
    pub key: String,
    pub annotation: Vec<AnnotationRun>,
    pub site: Site,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckingScope {
    Container,
    Row(usize),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisplayChecking {
    pub class: String,
    pub scope: CheckingScope,
    pub site: Site,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EquationNodeDraft {
    Math {
        source: String,
        expression: ExprDraft,
        site: Site,
    },
    RawMath {
        source: String,
        site: Site,
    },
    EmptyAlignmentCell {
        site: Site,
    },
    Punctuation {
        mark: char,
        site: Site,
    },
    Spacing {
        intent: MathSpacingIntent,
        site: Site,
    },
    Sequence {
        children: Vec<Self>,
        site: Site,
    },
    Grid {
        kind: GridKind,
        rows: Vec<EquationRowDraft>,
        columns: Vec<ArrayColumn>,
        separators: Vec<bool>,
        rules_after: Vec<bool>,
        site: Site,
    },
    Boxed {
        child: Box<Self>,
        site: Site,
    },
    Outer {
        kind: EquationKind,
        site: Site,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationRowDraft {
    pub cells: Vec<EquationNodeDraft>,
    pub site: Site,
    pub gap: RowGap,
    pub suppression: Suppression,
    pub label: Option<EquationLabel>,
    pub tag: Option<EquationTagCells>,
}

/// Print instructions belong to the display and never to its mathematical cells.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DisplayLayout {
    pub prefix: String,
    pub blank_before: bool,
    pub blank_after: bool,
}

impl DisplayLayout {
    #[must_use]
    pub fn matches(&self, kind: EquationKind, starred: bool) -> bool {
        self.prefix.is_empty()
            || (!starred
                && super::import::matching_display_layout(
                    &self.prefix,
                    match kind {
                        EquationKind::Align => "\\begin{align}",
                        EquationKind::Equation => "\\begin{equation}",
                    },
                ))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationDraft {
    pub layout: DisplayLayout,
    pub kind: EquationKind,
    pub starred: bool,
    pub rows: Vec<EquationRowDraft>,
    pub numbering: Vec<NumberingEvent>,
    pub site: Site,
    pub checking: Vec<DisplayChecking>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationNode {
    draft: EquationNodeDraft,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationRow {
    draft: EquationRowDraft,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationContainer {
    layout: DisplayLayout,
    kind: EquationKind,
    starred: bool,
    rows: Vec<EquationRow>,
    numbering: Vec<NumberingEvent>,
    site: Site,
    checking: Vec<DisplayChecking>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EquationFault {
    Nesting,
    Rows,
    Columns,
    Cells,
    TreeNodes,
    ExpressionNodes,
    Shape,
    Label,
    Checking,
    Unparsed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EquationAdmissionFault {
    Structure(EquationFault),
    Leaf { site: Site, reason: String },
}

impl From<EquationFault> for EquationAdmissionFault {
    fn from(value: EquationFault) -> Self {
        Self::Structure(value)
    }
}

#[derive(Default)]
struct Count {
    cells: usize,
    nodes: usize,
    expression_nodes: usize,
}
impl Count {
    fn add(
        value: &mut usize,
        amount: usize,
        ceiling: usize,
        fault: EquationFault,
    ) -> Result<(), EquationFault> {
        *value = value
            .checked_add(amount)
            .filter(|sum| *sum <= ceiling)
            .ok_or(fault)?;
        Ok(())
    }
    fn expression(&mut self, expr: &ExprDraft) -> Result<(), EquationFault> {
        let nodes = expr
            .node_count_bounded(MAX_LEAF_AST_NODES)
            .ok_or(EquationFault::ExpressionNodes)?;
        Self::add(
            &mut self.expression_nodes,
            nodes,
            MAX_EXPRESSION_NODES,
            EquationFault::ExpressionNodes,
        )
    }
    fn annotation(&mut self, tag: &EquationTagCells) -> Result<(), EquationFault> {
        if tag.key.is_empty() || tag.annotation.is_empty() {
            return Err(EquationFault::Label);
        }
        for run in &tag.annotation {
            match run {
                AnnotationRun::Math { expression, .. } => self.expression(expression)?,
                AnnotationRun::RawMath(_) => return Err(EquationFault::Unparsed),
                AnnotationRun::Prose(text) if text.is_empty() => return Err(EquationFault::Shape),
                AnnotationRun::Prose(_) => {}
            }
        }
        Ok(())
    }
    fn row(&mut self, row: &EquationRowDraft, depth: usize) -> Result<(), EquationFault> {
        Self::add(&mut self.nodes, 1, MAX_TREE_NODES, EquationFault::TreeNodes)?;
        Self::add(
            &mut self.cells,
            row.cells.len(),
            MAX_CELLS,
            EquationFault::Cells,
        )?;
        if let Some(tag) = &row.tag {
            self.annotation(tag)?;
        }
        for cell in &row.cells {
            self.node(cell, depth)?;
        }
        Ok(())
    }
    fn node(&mut self, root: &EquationNodeDraft, depth: usize) -> Result<(), EquationFault> {
        let mut pending = vec![(root, depth, false)];
        while let Some((node, depth, allow_empty)) = pending.pop() {
            if depth > MAX_NESTING {
                return Err(EquationFault::Nesting);
            }
            Self::add(&mut self.nodes, 1, MAX_TREE_NODES, EquationFault::TreeNodes)?;
            match node {
                EquationNodeDraft::Math { expression, .. } => self.expression(expression)?,
                EquationNodeDraft::RawMath { .. } => return Err(EquationFault::Unparsed),
                EquationNodeDraft::EmptyAlignmentCell { .. } if allow_empty => {}
                EquationNodeDraft::EmptyAlignmentCell { .. } | EquationNodeDraft::Outer { .. } => {
                    return Err(EquationFault::Shape);
                }
                EquationNodeDraft::Punctuation { mark, .. } if !matches!(mark, ',' | ';' | '.') => {
                    return Err(EquationFault::Shape);
                }
                EquationNodeDraft::Punctuation { .. } | EquationNodeDraft::Spacing { .. } => {}
                EquationNodeDraft::Boxed { child, .. } => pending.push((child, depth + 1, false)),
                EquationNodeDraft::Sequence { children, .. } => {
                    pending.extend(children.iter().map(|child| (child, depth + 1, false)));
                }
                EquationNodeDraft::Grid {
                    kind,
                    rows,
                    columns,
                    separators,
                    rules_after,
                    ..
                } => {
                    if rows.is_empty() || rows.len() > MAX_GRID_ROWS {
                        return Err(EquationFault::Rows);
                    }
                    if columns.is_empty() || columns.len() > MAX_GRID_COLUMNS {
                        return Err(EquationFault::Columns);
                    }
                    if separators.len() != columns.len() + 1 || rules_after.len() != rows.len() {
                        return Err(EquationFault::Shape);
                    }
                    if !matches!(kind, GridKind::Array)
                        && (separators.iter().any(|flag| *flag)
                            || rules_after.iter().any(|flag| *flag))
                    {
                        return Err(EquationFault::Shape);
                    }
                    if rules_after.last() == Some(&true) {
                        return Err(EquationFault::Shape);
                    }
                    if matches!(kind, GridKind::Split | GridKind::Cases) && columns.len() != 2
                        || matches!(kind, GridKind::Gathered) && columns.len() != 1
                    {
                        return Err(EquationFault::Shape);
                    }
                    for row in rows {
                        if row.cells.len() != columns.len()
                            || row.suppression != Suppression::None
                            || row.label.is_some()
                            || row.tag.is_some()
                        {
                            return Err(EquationFault::Shape);
                        }
                        Self::add(&mut self.nodes, 1, MAX_TREE_NODES, EquationFault::TreeNodes)?;
                        Self::add(
                            &mut self.cells,
                            row.cells.len(),
                            MAX_CELLS,
                            EquationFault::Cells,
                        )?;
                        pending.extend(
                            row.cells
                                .iter()
                                .map(|cell| (cell, depth + 1, matches!(kind, GridKind::Split))),
                        );
                    }
                }
            }
        }
        Ok(())
    }
}

impl EquationContainer {
    /// Parse each source leaf with the caller's checked notation catalogue, then admit the tree.
    /// # Errors
    /// Returns a located leaf refusal or a bounded structural refusal.
    pub fn admit_with_parser(
        mut draft: EquationDraft,
        parse: &mut dyn FnMut(&str) -> Result<ExprDraft, String>,
    ) -> Result<Self, EquationAdmissionFault> {
        fn node(
            value: &mut EquationNodeDraft,
            depth: usize,
            visited: &mut usize,
            parse: &mut dyn FnMut(&str) -> Result<ExprDraft, String>,
        ) -> Result<(), EquationAdmissionFault> {
            if depth > MAX_NESTING {
                return Err(EquationFault::Nesting.into());
            }
            *visited = visited
                .checked_add(1)
                .filter(|count| *count <= MAX_TREE_NODES)
                .ok_or(EquationFault::TreeNodes)?;
            match value {
                EquationNodeDraft::RawMath { source, site } => {
                    let expression =
                        parse(source).map_err(|reason| EquationAdmissionFault::Leaf {
                            site: site.clone(),
                            reason,
                        })?;
                    *value = EquationNodeDraft::Math {
                        source: source.clone(),
                        expression,
                        site: site.clone(),
                    };
                }
                EquationNodeDraft::Sequence { children, .. } => {
                    for child in children {
                        node(child, depth + 1, visited, parse)?;
                    }
                }
                EquationNodeDraft::Grid { rows, .. } => {
                    for row in rows {
                        for cell in &mut row.cells {
                            node(cell, depth + 1, visited, parse)?;
                        }
                    }
                }
                EquationNodeDraft::Boxed { child, .. } => node(child, depth + 1, visited, parse)?,
                EquationNodeDraft::Math { .. }
                | EquationNodeDraft::EmptyAlignmentCell { .. }
                | EquationNodeDraft::Punctuation { .. }
                | EquationNodeDraft::Spacing { .. }
                | EquationNodeDraft::Outer { .. } => {}
            }
            Ok(())
        }
        let mut visited = 0;
        for row in &mut draft.rows {
            for cell in &mut row.cells {
                node(cell, 1, &mut visited, parse)?;
            }
            if let Some(tag) = &mut row.tag {
                for run in &mut tag.annotation {
                    if let AnnotationRun::RawMath(source) = run {
                        let expression =
                            parse(source).map_err(|reason| EquationAdmissionFault::Leaf {
                                site: tag.site.clone(),
                                reason,
                            })?;
                        *run = AnnotationRun::Math {
                            source: source.clone(),
                            expression,
                        };
                    }
                }
            }
        }
        Self::admit(draft).map_err(Into::into)
    }
    /// Admit a complete draft after all shape and aggregate bounds have been checked.
    /// # Errors
    /// Refuses malformed ownership, an unsupported shape, or a resource ceiling.
    pub fn admit(draft: EquationDraft) -> Result<Self, EquationFault> {
        if !draft.layout.matches(draft.kind, draft.starred) {
            return Err(EquationFault::Shape);
        }
        if draft.rows.is_empty()
            || matches!(draft.kind, EquationKind::Equation) && draft.rows.len() != 1
        {
            return Err(EquationFault::Rows);
        }
        let mut count = Count {
            nodes: 1,
            ..Count::default()
        };
        let mut labels = std::collections::BTreeSet::new();
        if draft.numbering.len() != draft.rows.len() {
            return Err(EquationFault::Shape);
        }
        for (index, row) in draft.rows.iter().enumerate() {
            let event = &draft.numbering[index];
            let expected = if draft.starred {
                NumberingKind::Starred
            } else {
                match row.suppression {
                    Suppression::None => NumberingKind::Automatic,
                    Suppression::Notag => NumberingKind::Notag,
                    Suppression::Nonumber => NumberingKind::Nonumber,
                }
            };
            if event.row != index || event.kind != expected || event.site != row.site {
                return Err(EquationFault::Shape);
            }
            if row.cells.is_empty()
                || matches!(draft.kind, EquationKind::Equation) && row.cells.len() != 1
            {
                return Err(EquationFault::Shape);
            }
            if (draft.starred || row.suppression != Suppression::None)
                && (row.label.is_some() || row.tag.is_some())
            {
                return Err(EquationFault::Label);
            }
            if let Some(label) = &row.label
                && (label.owner_row != index
                    || label.key.is_empty()
                    || !labels.insert(label.key.as_str()))
            {
                return Err(EquationFault::Label);
            }
            if let Some(tag) = &row.tag
                && !labels.insert(tag.key.as_str())
            {
                return Err(EquationFault::Label);
            }
            count.row(row, 1)?;
        }
        for checking in &draft.checking {
            if checking.class != "dynamics"
                || matches!(checking.scope, CheckingScope::Row(index) if index >= draft.rows.len())
            {
                return Err(EquationFault::Checking);
            }
        }
        Ok(Self {
            kind: draft.kind,
            starred: draft.starred,
            layout: draft.layout,
            rows: draft
                .rows
                .into_iter()
                .map(|draft| EquationRow { draft })
                .collect(),
            numbering: draft.numbering,
            site: draft.site,
            checking: draft.checking,
        })
    }
    #[must_use]
    pub fn layout(&self) -> &DisplayLayout {
        &self.layout
    }

    #[must_use]
    pub fn kind(&self) -> EquationKind {
        self.kind
    }
    #[must_use]
    pub fn rows(&self) -> &[EquationRow] {
        &self.rows
    }
    #[must_use]
    pub fn numbering(&self) -> &[NumberingEvent] {
        &self.numbering
    }
    #[must_use]
    pub fn starred(&self) -> bool {
        self.starred
    }
    #[must_use]
    pub fn site(&self) -> &Site {
        &self.site
    }
    #[must_use]
    pub fn checking(&self) -> &[DisplayChecking] {
        &self.checking
    }
}
impl EquationRow {
    #[must_use]
    pub fn site(&self) -> &Site {
        &self.draft.site
    }
    #[must_use]
    pub fn gap(&self) -> RowGap {
        self.draft.gap
    }
    #[must_use]
    pub fn tag(&self) -> Option<&EquationTagCells> {
        self.draft.tag.as_ref()
    }
    #[must_use]
    pub fn cells(&self) -> Vec<EquationNode> {
        self.draft
            .cells
            .iter()
            .cloned()
            .map(|draft| EquationNode { draft })
            .collect()
    }
    #[must_use]
    pub fn suppression(&self) -> Suppression {
        self.draft.suppression
    }
    #[must_use]
    pub fn label(&self) -> Option<&EquationLabel> {
        self.draft.label.as_ref()
    }
}
impl EquationNode {
    #[must_use]
    pub fn draft(&self) -> &EquationNodeDraft {
        &self.draft
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_operands_keep_the_comparison_outside() {
        let norm = r"\quoted{\normGcov{\caringcovector{i}{j}}}";
        let (effect, visual) = scoped_operand(&format!("{norm}>0"), false).unwrap();
        assert_eq!(effect, Some(MathScope::QuoteBeforeComparison));
        assert_eq!(visual, r"\normGcov{\caringcovector{i}{j}}");
        assert!(
            scoped_operand(
                r"\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}}
    {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}}",
                true
            )
            .is_err()
        );
        for command in [
            r"\quoted{x}",
            r"\quoted{\quoted{\normGcov{\caringcovector{i}{j}}}}",
            r"\proptoconst{c:missing} \nabla_{x}y",
            r"\proptoconst{c:nu}",
            r"\proptoconst{c:nu}\nabla_{x}y",
            r"\CheckedSum{x}",
            r"\dimof{x}",
        ] {
            assert!(scoped_operand(command, true).is_err());
        }
    }

    fn site() -> Site {
        Site {
            path: "fixture.tex".into(),
            start_byte: 0,
            end_byte: 1,
            start_line: 1,
            end_line: 1,
        }
    }
    fn leaf() -> EquationNodeDraft {
        EquationNodeDraft::Math {
            source: "x".into(),
            expression: ExprDraft::Literal { value: "x".into() },
            site: site(),
        }
    }
    fn row(cells: Vec<EquationNodeDraft>) -> EquationRowDraft {
        EquationRowDraft {
            cells,
            site: site(),
            gap: RowGap::None,
            suppression: Suppression::None,
            label: None,
            tag: None,
        }
    }
    fn outer(kind: EquationKind, rows: Vec<EquationRowDraft>) -> EquationDraft {
        let numbering = rows
            .iter()
            .enumerate()
            .map(|(row, item)| NumberingEvent {
                row,
                kind: NumberingKind::Automatic,
                site: item.site.clone(),
            })
            .collect();
        EquationDraft {
            layout: DisplayLayout::default(),
            kind,
            starred: false,
            rows,
            numbering,
            site: site(),
            checking: vec![],
        }
    }
    fn grid(kind: GridKind, rows: usize, columns: usize) -> EquationNodeDraft {
        EquationNodeDraft::Grid {
            kind,
            rows: (0..rows)
                .map(|_| row((0..columns).map(|_| leaf()).collect()))
                .collect(),
            columns: vec![ArrayColumn::Center; columns],
            separators: vec![false; columns + 1],
            rules_after: vec![false; rows],
            site: site(),
        }
    }
    fn single(node: EquationNodeDraft) -> EquationDraft {
        outer(EquationKind::Equation, vec![row(vec![node])])
    }

    #[test]
    fn outer_and_grid_shapes() {
        assert!(EquationContainer::admit(single(leaf())).is_ok());
        assert_eq!(
            EquationContainer::admit(single(EquationNodeDraft::EmptyAlignmentCell {
                site: site()
            }))
            .err(),
            Some(EquationFault::Shape)
        );
        assert_eq!(
            EquationContainer::admit(outer(
                EquationKind::Equation,
                vec![row(vec![leaf()]), row(vec![leaf()])]
            ))
            .err(),
            Some(EquationFault::Rows)
        );
        assert!(
            EquationContainer::admit(outer(
                EquationKind::Align,
                vec![row(vec![leaf()]), row(vec![leaf()])]
            ))
            .is_ok()
        );
        for (kind, columns) in [
            (GridKind::Gathered, 1),
            (GridKind::Split, 2),
            (GridKind::Cases, 2),
            (GridKind::Pmatrix, 2),
            (GridKind::Smallmatrix, 2),
            (GridKind::Array, 2),
        ] {
            assert!(EquationContainer::admit(single(grid(kind, 2, columns))).is_ok());
        }
        assert_eq!(
            EquationContainer::admit(single(grid(GridKind::Split, 1, 1))).err(),
            Some(EquationFault::Shape)
        );
        assert_eq!(
            EquationContainer::admit(single(grid(GridKind::Gathered, 1, 2))).err(),
            Some(EquationFault::Shape)
        );
        assert_eq!(
            EquationContainer::admit(single(grid(GridKind::Cases, 1, 1))).err(),
            Some(EquationFault::Shape)
        );
        assert_eq!(
            EquationContainer::admit(single(grid(GridKind::Pmatrix, 0, 1))).err(),
            Some(EquationFault::Rows)
        );
        assert_eq!(
            EquationContainer::admit(single(grid(GridKind::Array, 1, 0))).err(),
            Some(EquationFault::Columns)
        );
        let mut bad = grid(GridKind::Pmatrix, 1, 2);
        let EquationNodeDraft::Grid { rows, .. } = &mut bad else {
            unreachable!()
        };
        rows[0].cells.pop();
        assert_eq!(
            EquationContainer::admit(single(bad)).err(),
            Some(EquationFault::Shape)
        );
        let mut empty = grid(GridKind::Split, 1, 2);
        let EquationNodeDraft::Grid { rows, .. } = &mut empty else {
            unreachable!()
        };
        rows[0].cells[0] = EquationNodeDraft::EmptyAlignmentCell { site: site() };
        assert!(EquationContainer::admit(single(empty)).is_ok());
    }

    #[test]
    fn columns_rules_gaps_and_labels_refuse_bad_forms() {
        let columns = ArrayColumns::parse("c|c|c").unwrap();
        assert_eq!(columns.columns().len(), 3);
        assert_eq!(columns.separators(), &[false, true, true, false]);
        for spec in ["@{x}c", "!{x}c", "*{2}{c}", "p{2cm}", "c>{x}", "||c", ""] {
            assert!(ArrayColumns::parse(spec).is_err(), "{spec}");
        }
        assert_eq!(RowGap::parse(None), Some(RowGap::None));
        assert_eq!(RowGap::parse(Some("4pt")), Some(RowGap::FourPt));
        assert_eq!(RowGap::parse(Some("5pt")), None);
        let mut array = grid(GridKind::Array, 2, 1);
        let EquationNodeDraft::Grid { rules_after, .. } = &mut array else {
            unreachable!()
        };
        rules_after[0] = true;
        assert!(EquationContainer::admit(single(array)).is_ok());
        let mut trailing = grid(GridKind::Array, 2, 1);
        let EquationNodeDraft::Grid { rules_after, .. } = &mut trailing else {
            unreachable!()
        };
        rules_after[1] = true;
        assert_eq!(
            EquationContainer::admit(single(trailing)).err(),
            Some(EquationFault::Shape)
        );
        let mut bad = grid(GridKind::Split, 2, 2);
        let EquationNodeDraft::Grid { rules_after, .. } = &mut bad else {
            unreachable!()
        };
        rules_after[0] = true;
        assert_eq!(
            EquationContainer::admit(single(bad)).err(),
            Some(EquationFault::Shape)
        );
        for suppression in [Suppression::Notag, Suppression::Nonumber] {
            let mut draft = outer(EquationKind::Align, vec![row(vec![leaf()])]);
            draft.rows[0].suppression = suppression;
            draft.numbering[0].kind = match suppression {
                Suppression::Notag => NumberingKind::Notag,
                Suppression::Nonumber => NumberingKind::Nonumber,
                Suppression::None => NumberingKind::Automatic,
            };
            assert!(EquationContainer::admit(draft.clone()).is_ok());
            draft.rows[0].label = Some(EquationLabel {
                key: "eq:x".into(),
                owner_row: 0,
                site: site(),
            });
            assert_eq!(
                EquationContainer::admit(draft).err(),
                Some(EquationFault::Label)
            );
        }
        let mut draft = outer(
            EquationKind::Align,
            vec![row(vec![leaf()]), row(vec![leaf()])],
        );
        for (index, row) in draft.rows.iter_mut().enumerate() {
            row.label = Some(EquationLabel {
                key: "eq:x".into(),
                owner_row: index,
                site: site(),
            });
        }
        assert_eq!(
            EquationContainer::admit(draft).err(),
            Some(EquationFault::Label)
        );
    }

    #[test]
    fn checking_and_nested_outer_refuse() {
        assert_eq!(
            EquationContainer::admit(single(EquationNodeDraft::Outer {
                kind: EquationKind::Equation,
                site: site()
            }))
            .err(),
            Some(EquationFault::Shape)
        );
        let mut draft = single(leaf());
        draft.checking.push(DisplayChecking {
            class: "dynamics".into(),
            scope: CheckingScope::Container,
            site: site(),
        });
        assert!(EquationContainer::admit(draft.clone()).is_ok());
        draft.checking[0].class = "other".into();
        assert_eq!(
            EquationContainer::admit(draft).err(),
            Some(EquationFault::Checking)
        );
        let mut draft = single(leaf());
        draft.starred = true;
        draft.numbering[0].kind = NumberingKind::Starred;
        assert!(EquationContainer::admit(draft.clone()).is_ok());
        draft.numbering[0].kind = NumberingKind::Automatic;
        assert_eq!(
            EquationContainer::admit(draft).err(),
            Some(EquationFault::Shape)
        );
    }

    #[test]
    fn nesting_boundary() {
        fn nested(depth: usize) -> EquationNodeDraft {
            (1..depth).fold(leaf(), |child, _| EquationNodeDraft::Boxed {
                child: Box::new(child),
                site: site(),
            })
        }
        assert!(EquationContainer::admit(single(nested(16))).is_ok());
        assert_eq!(
            EquationContainer::admit(single(nested(17))).err(),
            Some(EquationFault::Nesting)
        );
    }

    #[test]
    fn row_and_column_boundaries() {
        assert!(EquationContainer::admit(single(grid(GridKind::Array, 64, 1))).is_ok());
        assert_eq!(
            EquationContainer::admit(single(grid(GridKind::Array, 65, 1))).err(),
            Some(EquationFault::Rows)
        );
        assert!(EquationContainer::admit(single(grid(GridKind::Array, 1, 16))).is_ok());
        assert_eq!(
            EquationContainer::admit(single(grid(GridKind::Array, 1, 17))).err(),
            Some(EquationFault::Columns)
        );
    }

    #[test]
    fn aggregate_cell_boundary() {
        let cells = |last_columns| EquationNodeDraft::Sequence {
            children: vec![
                grid(GridKind::Array, 64, 16),
                grid(GridKind::Array, 64, 16),
                grid(GridKind::Array, 64, 16),
                grid(GridKind::Array, 63, 16),
                grid(GridKind::Array, 1, last_columns),
            ],
            site: site(),
        };
        assert!(EquationContainer::admit(single(cells(15))).is_ok());
        assert_eq!(
            EquationContainer::admit(single(cells(16))).err(),
            Some(EquationFault::Cells)
        );
    }

    #[test]
    fn aggregate_tree_node_boundary() {
        let sequence = |count| EquationNodeDraft::Sequence {
            children: (0..count).map(|_| leaf()).collect(),
            site: site(),
        };
        assert!(EquationContainer::admit(single(sequence(8189))).is_ok());
        assert_eq!(
            EquationContainer::admit(single(sequence(8190))).err(),
            Some(EquationFault::TreeNodes)
        );
    }

    #[test]
    fn aggregate_expression_node_boundary_uses_real_ast() {
        fn balanced(depth: usize) -> ExprDraft {
            if depth == 0 {
                return ExprDraft::Literal { value: "x".into() };
            }
            ExprDraft::Call {
                callee: crate::Callee::Primitive(crate::PrimitiveId::Add),
                arguments: vec![balanced(depth - 1), balanced(depth - 1)],
            }
        }
        let big = balanced(11);
        assert_eq!(big.node_count_bounded(4096), Some(4095));
        let nodes = |extra| EquationNodeDraft::Sequence {
            children: vec![
                EquationNodeDraft::Math {
                    source: "x".into(),
                    expression: big.clone(),
                    site: site(),
                },
                EquationNodeDraft::Math {
                    source: "x".into(),
                    expression: big.clone(),
                    site: site(),
                },
                EquationNodeDraft::Math {
                    source: "x".into(),
                    expression: ExprDraft::Literal { value: "x".into() },
                    site: site(),
                },
                EquationNodeDraft::Math {
                    source: "x".into(),
                    expression: ExprDraft::Literal { value: "x".into() },
                    site: site(),
                },
            ]
            .into_iter()
            .chain((0..extra).map(|_| leaf()))
            .collect(),
            site: site(),
        };
        assert!(EquationContainer::admit(single(nodes(0))).is_ok());
        assert_eq!(
            EquationContainer::admit(single(nodes(1))).err(),
            Some(EquationFault::ExpressionNodes)
        );
        let oversized = balanced(12);
        assert_eq!(
            EquationContainer::admit(single(EquationNodeDraft::Math {
                source: "x".into(),
                expression: oversized,
                site: site()
            }))
            .err(),
            Some(EquationFault::ExpressionNodes)
        );
    }
}
