//! Checked equation structure shared by document renderers.

use super::plan::Inline;
use crate::RenderableNotation;
use ftoo_manifest::corpus::{
    AnnotationRun, ArrayColumn, CheckingScope, DisplayChecking, EquationContainer, EquationKind,
    EquationLabel, EquationNodeDraft, EquationRowDraft, EquationTagCells, GridKind, RowGap, Site,
    Suppression,
};
use ftoo_manifest::{MathSpacingIntent, ParsedAssemblyMath, RenderTarget, UnitSite};
use std::collections::BTreeMap;
use std::fmt::Write as _;

fn observed_operands(parent: DisplayParent, operands: &[&str]) -> bool {
    match parent {
        DisplayParent::Granting => {
            operands
                == [
                    r"\moralvel{}",
                    r"\alignrateactual-\alignrateself",
                    r"\framepull",
                    r"\proptoconst{c:nu} \nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}+\sum_j\foldchangeterm{i}{j}\right)",
                ]
        }
        DisplayParent::Appendix => {
            operands
                == [
                    r"\lean{i}{j}=\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}} {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}} =\cos\angle(\caringcovector{i}{j},\,\feelingcovector{j}),\qquad\dimratio,\quad",
                ]
        }
        _ => false,
    }
}

pub(super) fn scoped_display(eq: &EquationPlan) -> bool {
    let parent = if eq.kind == EquationKind::Align {
        DisplayParent::Granting
    } else {
        DisplayParent::Appendix
    };
    scoped_parent(eq, parent)
}

pub(super) fn scoped_parent(eq: &EquationPlan, parent: DisplayParent) -> bool {
    if eq.starred || eq.rows.iter().any(|row| row.tag.is_some()) {
        return false;
    }
    let Some(operands) = eq
        .inline_runs()
        .iter()
        .map(|run| match run {
            Inline::Math { latex, .. } => Some(latex.as_str()),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    if !observed_operands(parent, &operands) {
        return false;
    }
    match (parent, eq.kind, eq.rows.as_slice()) {
        (DisplayParent::Granting, EquationKind::Align, [a, b]) => {
            a.cells.len() == 2
                && b.cells.len() == 2
                && a.gap == RowGap::FourPt
                && a.suppression == Suppression::Notag
                && a.number.is_none()
                && b.number.is_some()
                && b.gap == RowGap::None
                && b.suppression == Suppression::None
        }
        (DisplayParent::Appendix, EquationKind::Equation, [row]) => {
            row.cells.len() == 1
                && row.number.is_some()
                && row.gap == RowGap::None
                && row.suppression == Suppression::None
        }
        _ => false,
    }
}

#[test]
fn observed_082_parents() {
    assert!(!super::plan::observing_fixture());
    let converter = [
        r"\moralvel{}",
        r"\alignrateactual-\alignrateself",
        r"\framepull",
        r"\proptoconst{c:nu} \nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}+\sum_j\foldchangeterm{i}{j}\right)",
    ];
    assert!(observed_operands(DisplayParent::Granting, &converter));
    assert!(!observed_operands(DisplayParent::Appendix, &converter));
    let mut altered = converter;
    altered[3] = r"\proptoconst{c:q}";
    assert!(!observed_operands(DisplayParent::Granting, &altered));
    let cosine = [
        r"\lean{i}{j}=\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}} {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}} =\cos\angle(\caringcovector{i}{j},\,\feelingcovector{j}),\qquad\dimratio,\quad",
    ];
    assert!(observed_operands(DisplayParent::Appendix, &cosine));
    assert!(!observed_operands(DisplayParent::TopLevel, &cosine));
    for other in [
        r"\CheckedSum{x}",
        r"\dimof{x}",
        r"\quoted{x}",
        r"\proptoconst{c:q}",
    ] {
        assert!(!observed_operands(DisplayParent::Appendix, &[other]));
    }
}

pub(super) fn html_admitted(eq: &EquationPlan, parent: DisplayParent) -> bool {
    if observed_parent(eq).is_some() && !observed_display(eq, parent) {
        return false;
    }
    if observed_parent(eq).is_none() && scoped_display(eq) {
        return true;
    }
    let Some(leaves) = eq
        .inline_runs()
        .iter()
        .map(|run| {
            let Inline::Math { markdown, .. } = run else {
                return None;
            };
            Some(super::html::MathRun {
                block: 0,
                run: 0,
                source: markdown.clone(),
                node: super::html_recovery::observed_display_leaf(markdown)?.clone(),
            })
        })
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    render_html(eq, &mut leaves.iter()).is_some_and(|tree| {
        if observed_parent(eq).is_some() {
            let mut projected = String::new();
            super::html::serialize(&tree, &mut projected);
            return include_str!(
                "../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en.html"
            )
            .contains(&projected);
        }
        super::html_recovery::observed_equation(tree)
            || (eq.kind == EquationKind::Align && markdown_admitted(eq, DisplayParent::Granting))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DisplayParent {
    Result(ftoo_manifest::corpus::ResultKind),
    TopLevel,
    Appendix,
    Series,
    Granting,
}

pub(super) fn requires_display_css(eq: &EquationPlan) -> bool {
    observed_parent(eq).is_some_and(|parent| observed_display(eq, parent))
}

// Bind the ordered keys to the file. The projection also identifies the unlabelled box.
#[allow(clippy::too_many_lines)] // Keep each reviewed file and ordered key tuple explicit.
fn observed_parent(eq: &EquationPlan) -> Option<DisplayParent> {
    // The reduced ADR 082 operands have their own checked parents even
    // when the probe retains the full display’s file and key.
    if scoped_display(eq) {
        return None;
    }
    let file = eq
        .site
        .path
        .strip_prefix("documents/paper/parts/")?
        .strip_suffix(".tex")?;
    // ADR 079 transfers this anchor to a separately reviewed boxed operand.
    if eq
        .rows
        .first()
        .and_then(|row| row.label.as_ref())
        .is_some_and(|label| label.key == "eq:op:recess")
        && render_markdown(eq).split("\n\n").next() == Some("$$\n\\boxed{x}\n$$")
    {
        return None;
    }
    // ADR 068 probes these two corpus displays standalone at number 2.4 in adr068-display-matrix.html.
    if eq.rows.len() == 1
        && eq.rows[0].number.as_deref() == Some("2.4")
        && matches!(
            eq.rows[0].label.as_ref().map(|label| label.key.as_str()),
            Some("eq:gen:trich" | "eq:pr:span-proof")
        )
    {
        return None;
    }
    let keys = eq
        .rows
        .iter()
        .filter_map(|row| {
            row.label
                .as_ref()
                .map(|label| label.key.as_str())
                .or_else(|| row.tag.as_ref().map(|tag| tag.key.as_str()))
        })
        .collect::<Vec<_>>()
        .join(",");
    Some(match (file, keys.as_str()) {
        ("front", "gen:obj" | "gen:alph" | "eq:gen:fact" | "P:vec" | "")
        | (
            "partA",
            "eq:epi:vel,eq:epi:null"
            | "eq:loom:standing"
            | "eq:loom:event"
            | "f:ambiv,f:feltzero,f:sealed"
            | "nrm:expo"
            | "eq:opp:enemy",
        )
        | ("partB", "eq:fixed:beta")
        | ("partC", "eq:vmoral:cancel-exact")
        | ("partD", "eq:pr:span-proof" | "eq:conv:normalform")
        | ("partF", "eq:bd:two" | "eq:bd:Gdef")
        | ("gateways", "eq:anchor:split" | "nrm:assign" | "eq:hip:cartel")
        | ("coda", "eq:coda:feet")
        | ("appendices", "recov:estimand") => DisplayParent::TopLevel,
        (
            "front",
            "eq:gen:goods,eq:gen:Srange,eq:gen:wgrade"
            | "eq:gen:dimspace"
            | "eq:gen:extdef,eq:gen:pool"
            | "eq:gen:trich",
        )
        | (
            "partA",
            "eq:nrm:grid"
            | "op:cos,op:cosev,f:couple"
            | "eq:f:felt,f:feltmag,f:feltsign"
            | "eq:f:cap,f:stake"
            | "eq:c:exch"
            | "eq:f:holonomy"
            | "eq:f:holonomy-coherence"
            | "eq:nrm:incl,eq:nrm:holding,eq:nrm:holding-cos"
            | "eq:f:Ncount"
            | "eq:f:defector"
            | "eq:f:reach"
            | "eq:f:eff"
            | "eq:f:acc,eq:f:charge"
            | "eq:f:rew"
            | "eq:w:signed,w:con,w:rec,w:anti,w:sev,eq:will:passive-decay"
            | "eq:w:faces,eq:w:virtue,w:exp,w:vir,w:enl,w:res",
        )
        | (
            "partB",
            "eq:dyn:flow,w:net,dyn:lapse,dyn:gamma,dyn:formclose"
            | "eq:op:M,eq:op:Mproj"
            | "eq:dyn:split,dyn:sym,dyn:skew"
            | "eq:dyn:polar"
            | "eq:dyn:pitch"
            | "eq:dyn:jac"
            | "eq:dyn:jaccouple",
        )
        | (
            "partD",
            "eq:pr:report,pr:colour"
            | "eq:pr:gain"
            | "eq:pr:span-moments"
            | "eq:pr:span"
            | "bf:ind,bf:unb,bf:cred,bf:mot"
            | "eq:pr:info,eq:pr:info-unb,eq:pr:info-cred"
            | "eq:pr:woven"
            | "eq:pr:stand,pr:verdict",
        )
        | ("partF", "eq:op:recess" | "eq:deon:open" | "eq:bd:edge" | "eq:op:afriat")
        | ("gateways", "eq:nrm:public") => {
            DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Definition)
        }
        ("partA", "eq:epi:decompose") => {
            DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Postulate)
        }
        ("partA", "eq:f:split")
        | (
            "partB",
            "dyn:sub,dyn:seed,dyn:spont"
            | "eq:dyn:moment"
            | "eq:dyn:exact"
            | "eq:dyn:response"
            | "eq:J:occ"
            | "eq:J:occ:exact"
            | "eq:J:seal"
            | "eq:J:broker"
            | "eq:dyn:reconcile"
            | "eq:dyn:floor"
            | "eq:dyn:scramble"
            | "eq:dyn:radial"
            | "eq:dyn:loop"
            | "eq:dyn:pitchpair"
            | "eq:dyn:stand",
        )
        | ("partC", "eq:normative:lived-return")
        | (
            "partD",
            "eq:verd:decompose"
            | "eq:pr:agg"
            | "eq:pr:fact-intercept"
            | "eq:pr:verdict-colour"
            | "eq:pr:colour-detached"
            | "eq:conv:positive-holding"
            | "eq:conv:telos"
            | "eq:nrm:wedge"
            | "eq:conv:forge",
        )
        | ("partE", "eq:P:nonorm-expand")
        | ("partG", "eq:art:keepers")
        | ("gateways", "eq:J:anchor")
        | (
            "appendices",
            "eq:recov:covering" | "eq:recov:reparam" | "eq:recov:invariant" | "eq:recov:compare"
            | "eq:recov:component",
        ) => DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Theorem),
        ("partA", "eq:f:ceiling" | "eq:f:opp")
        | ("partB", "eq:dyn:bif" | "eq:maint:knee" | "eq:maint:ident")
        | ("partC", "eq:J:triage-cancel")
        | ("partD", "eq:pr:span-model" | "eq:pr:span-ident")
        | ("partF", "eq:decep:L")
        | (
            "appendices",
            "eq:recov:woodJ,eq:recov:woodd,eq:recov:woodG"
            | "eq:recov:sat"
            | "eq:recov:block"
            | "eq:recov:cleanreads,eq:recov:infopool"
            | "recov:effreads,eq:recov:effprecision"
            | "eq:recov:blocksum"
            | "eq:recov:ceiling"
            | "eq:recov:route"
            | "eq:recov:routecorner"
            | "eq:recov:effharm"
            | "eq:recov:margclean"
            | "eq:recov:marginfo"
            | "eq:recov:certceil"
            | "eq:recov:anchorprec"
            | "eq:recov:anchorode"
            | "eq:recov:anchordecay",
        ) => DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Proposition),
        ("partB", "eq:J:power" | "eq:tremble:curve" | "eq:seal:floor")
        | ("partD", "eq:pr:deltaspan") => {
            DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Corollary)
        }
        ("partC", "eq:op:vmoral,eq:op:vmoralself") => DisplayParent::Granting,
        ("partC", "eq:vmoral:cancel") => {
            DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Lemma)
        }
        ("partF", "eq:bd:fabcount" | "eq:bd:burncost" | "eq:bd:fabpower")
        | (
            "appendices",
            "eq:recov:reports"
            | "eq:recov:covsplit"
            | "eq:recov:gls"
            | "eq:recov:spanmodel"
            | "eq:recov:lhat,eq:recov:Q",
        ) => DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Remark),
        ("partG", "eq:T:certnull-ceiling" | "eq:T:audited" | "eq:T:justice") => {
            DisplayParent::Series
        }
        ("appendices", "eq:recov:split-cred,eq:recov:split-unbias") => {
            DisplayParent::Result(ftoo_manifest::corpus::ResultKind::Insight)
        }
        ("appendices", "eq:cosine:def") => DisplayParent::Appendix,
        _ => return None,
    })
}

pub(super) fn observed_display(eq: &EquationPlan, parent: DisplayParent) -> bool {
    if observed_parent(eq) != Some(parent) {
        return false;
    }
    let file = eq
        .site
        .path
        .rsplit('/')
        .next()
        .unwrap()
        .trim_end_matches(".tex");
    let prefix = format!("display:{file}:");

    [
        include_str!("../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en-01.annotated.md"),
        include_str!("../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en-02.annotated.md"),
        include_str!("../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en-03.annotated.md"),
        include_str!("../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en-04.annotated.md"),
        include_str!("../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en-05.annotated.md"),
        include_str!("../../../../registry/markdown-inline-styles/candidates/088a/paper-pilot/en-06.annotated.md"),
    ]
    .iter().any(|page| page.split("\n\n<!-- equation-row ").any(|block| {
        let Some(unit)=block.trim().trim_start_matches("<!-- equation-row ").split_whitespace().next() else { return false; };
        unit.starts_with(&prefix) && {
            let marked=render_markdown_with_unit(eq,Some(unit)).0;
            block.trim_end().trim_start_matches("<!-- equation-row ") == marked.trim_start_matches("<!-- equation-row ")
        }
    }))
}

pub(super) fn markdown_admitted(eq: &EquationPlan, parent: DisplayParent) -> bool {
    if matches!(parent, DisplayParent::Result(_)) || observed_parent(eq).is_some() {
        return observed_display(eq, parent);
    }
    if scoped_display(eq) {
        return scoped_parent(eq, parent);
    }
    let in_result = parent == DisplayParent::Granting;
    if parent == DisplayParent::Series
        || (in_result && eq.kind != EquationKind::Align)
        || eq.starred
        || eq.rows.iter().any(|row| row.tag.is_some())
    {
        return false;
    }
    let numbered = |row: &EquationRowPlan| {
        row.number.is_some()
            && row.fragment.is_some() != in_result
            && row.gap == RowGap::None
            && row.suppression == Suppression::None
    };
    let rendered = render_markdown(eq);
    let block = rendered.split("\n\n").next();
    if parent == DisplayParent::Appendix && block != Some("$$\n\\boxed{x}\n$$") {
        return false;
    }
    match (eq.kind, eq.rows.as_slice()) {
        (EquationKind::Equation, [row]) => {
            numbered(row)
                && matches!(
                    block,
                    Some(
                        "$$\n\\boxed{x}\n$$"
                            | "$$\n\\begin{cases}\na&b\\\\\nc&d\n\\end{cases}\n$$"
                            | "$$\n\\begin{pmatrix}\na&b\\\\\nc&d\n\\end{pmatrix}\n$$"
                            | "$$\n\\begin{array}{c|c|c}\na&b&c\\\\\n\\hline d&e&f\n\\end{array}\n$$"
                    )
                )
        }
        (EquationKind::Align, [first, last]) => {
            first.number.is_none()
                && first.fragment.is_none()
                && first.gap == RowGap::FourPt
                && first.suppression == Suppression::Notag
                && numbered(last)
                && block == Some("$$\n\\begin{aligned}\nx&y\\\\\na&b\n\\end{aligned}\n$$")
        }
        _ => false,
    }
}

#[derive(Clone)]
pub(super) struct EquationPlan {
    pub layout: ftoo_manifest::corpus::DisplayLayout,
    pub kind: EquationKind,
    pub starred: bool,
    pub rows: Vec<EquationRowPlan>,
    pub checking: Vec<DisplayChecking>,
    #[allow(dead_code)]
    // Site remains available for the plan evidence added with screen admission.
    pub site: Site,
    pub inline: Vec<Inline>,
}

#[derive(Clone)]
pub(super) struct EquationRowPlan {
    pub cells: Vec<EquationNodePlan>,
    pub gap: RowGap,
    pub suppression: Suppression,
    pub label: Option<EquationLabel>,
    pub label_command: Option<&'static str>,
    pub tag: Option<EquationTagPlan>,
    #[allow(dead_code)] // Printed rows become visible when screen equation profiles are admitted.
    pub number: Option<String>,
    #[allow(dead_code)]
    pub fragment: Option<String>,
    #[allow(dead_code)]
    pub site: Site,
}

#[derive(Clone)]
pub(super) enum EquationNodePlan {
    Math {
        run: Box<Inline>,
        #[allow(dead_code)]
        site: Site,
    },
    EmptyAlignmentCell {
        #[allow(dead_code)]
        site: Site,
    },
    Punctuation {
        mark: char,
        #[allow(dead_code)]
        site: Site,
    },
    Spacing {
        intent: MathSpacingIntent,
        #[allow(dead_code)]
        site: Site,
    },
    Sequence {
        children: Vec<Self>,
        #[allow(dead_code)]
        site: Site,
    },
    Grid {
        kind: GridKind,
        rows: Vec<EquationRowPlan>,
        columns: Vec<ArrayColumn>,
        separators: Vec<bool>,
        rules_after: Vec<bool>,
        #[allow(dead_code)]
        site: Site,
    },
    Boxed {
        child: Box<Self>,
        #[allow(dead_code)]
        site: Site,
    },
}

#[derive(Clone)]
pub(super) struct EquationTagPlan {
    pub star: bool,
    pub key: String,
    pub annotation: Vec<EquationAnnotationPlan>,
    #[allow(dead_code)]
    pub site: Site,
}

#[derive(Clone)]
pub(super) enum EquationAnnotationPlan {
    Command { source: String, printed: String },
    LineBreak,
    Prose(String),
    Math(Box<Inline>),
}

#[derive(Clone)]
pub(super) enum ResultChildPlan {
    Use {
        unit: String,
        site: UnitSite,
        runs: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    Equation(EquationPlan),
}

impl ResultChildPlan {
    pub(super) fn paragraph(&self) -> Option<&[Inline]> {
        match self {
            Self::Use { runs, .. } | Self::Paragraph(runs) => Some(runs),
            Self::Equation(_) => None,
        }
    }
}

impl std::ops::Deref for ResultChildPlan {
    type Target = [Inline];
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Use { runs, .. } | Self::Paragraph(runs) => runs,
            Self::Equation(eq) => &eq.inline,
        }
    }
}

impl EquationPlan {
    pub(super) fn inline_runs(&self) -> Vec<&Inline> {
        fn node<'a>(value: &'a EquationNodePlan, runs: &mut Vec<&'a Inline>) {
            match value {
                EquationNodePlan::Math { run, .. } => runs.push(run),
                EquationNodePlan::Sequence { children, .. } => {
                    for child in children {
                        node(child, runs);
                    }
                }
                EquationNodePlan::Grid { rows, .. } => {
                    for row in rows {
                        for cell in &row.cells {
                            node(cell, runs);
                        }
                    }
                }
                EquationNodePlan::Boxed { child, .. } => node(child, runs),
                EquationNodePlan::EmptyAlignmentCell { .. }
                | EquationNodePlan::Punctuation { .. }
                | EquationNodePlan::Spacing { .. } => {}
            }
        }
        let mut runs = Vec::new();
        for row in &self.rows {
            for cell in &row.cells {
                node(cell, &mut runs);
            }
            if let Some(tag) = &row.tag {
                for annotation in &tag.annotation {
                    if let EquationAnnotationPlan::Math(run) = annotation {
                        runs.push(run);
                    }
                }
            }
        }
        runs
    }
}

/// Check each inherited operand with its own print evidence. The quotation
/// masks checking calls only within its operand. Native text keeps the scope.
pub(super) fn checking_visual(
    source: &str,
    notation: &RenderableNotation<'_, '_, '_>,
) -> Result<(String, Vec<crate::PendingEntry>), String> {
    let mut output = String::new();
    let mut pending = Vec::new();
    let mut rest = source;
    while !rest.is_empty() {
        let Some(operand) = [
            r"\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}",
            r"\normGcov{\caringcovector{i}{j}}",
            r"\normGcov{\feelingcovector{j}}",
            r"\selfweight{i}\transpose",
            r"\foldchangeterm{i}{j}",
            // The angle after the quotient repeats both covectors as standalone operands.
            r"\caringcovector{i}{j}",
            r"\feelingcovector{j}",
            r"\outcomechange{i}",
            r"\lean{i}{j}",
            r"\leanbare",
            r"\dimratio",
        ]
        .into_iter()
        .find(|leaf| rest.starts_with(leaf)) else {
            let next = rest.chars().next().ok_or("missing checked operand")?;
            output.push(next);
            rest = &rest[next.len_utf8()..];
            continue;
        };
        let parsed = ParsedAssemblyMath::parse_corpus_display(notation.catalogue(), operand)
            .map_err(|fault| format!("{operand}: {fault:?}"))?;
        let checked = parsed
            .check_corpus()
            .map_err(|error| format!("{error:?}"))?;
        let bound = notation
            .bind_corpus(checked)
            .map_err(|error| format!("{error:?}"))?;
        let rendered = bound
            .render_display_source(RenderTarget::Unicode)
            .map_err(|error| format!("{error:?}"))?;
        pending.extend_from_slice(rendered.pending_entries());
        output.push_str(rendered.source());
        rest = &rest[operand.len()..];
    }
    Ok((output, pending))
}

// This observed qualification lies outside the quotation. Its source is
// compared in full before the scoped projection is used.
const COSINE_DOMAIN: &str = r"\text{defined where }\caringcovector{i}{j}\neq0";

pub(super) fn qualified_operand(source: &str) -> (&str, &str) {
    if let Some(prefix) = source.strip_suffix(COSINE_DOMAIN)
        && observed_operands(
            DisplayParent::Appendix,
            &[&prefix.split_whitespace().collect::<Vec<_>>().join(" ")],
        )
    {
        return (prefix.trim_end(), COSINE_DOMAIN);
    }
    (source, "")
}

/// Width and font instructions belong to the display, outside the
/// expression catalogue. Keep the source for exact native recovery and
/// feed only checked operands and resolved annotation text to the renderer.
pub(super) fn screen_operand(
    source: &str,
    lookup: Option<&super::registry::CheckedPaperLookup>,
) -> Result<String, String> {
    if let Some(text) = source
        .strip_prefix(r"\textbf{")
        .and_then(|b| b.strip_suffix('}'))
    {
        return Ok(format!(r"\text{{{text}}}"));
    }
    if let Some(body) = source.strip_prefix(r"\parbox{") {
        let (width, contents) = body
            .split_once(r"}{\centering")
            .ok_or("missing centered text")?;
        if !matches!(width, r"0.85\linewidth" | r"0.86\linewidth") {
            return Err("unreviewed box width".into());
        }
        let value = contents.strip_suffix('}').ok_or("unclosed prose box")?;
        let mut checked = String::new();
        for (index, segment) in value.split('$').enumerate() {
            if index % 2 == 0 {
                write!(
                    checked,
                    r"\text{{{}}}",
                    segment.split_whitespace().collect::<Vec<_>>().join(" ")
                )
                .expect("string write");
            } else if matches!(segment, "=" | "k") {
                checked.push_str(segment);
            } else {
                return Err("unsupported prose box operand".into());
            }
        }
        return Ok(checked);
    }
    if !source.contains(r"\ftag") {
        return Ok(source.into());
    }
    let mut rest = source;
    let mut result = String::new();
    while let Some((head, command)) = rest.split_once(r"\ftag") {
        let (key, tail) = command
            .strip_prefix("*{")
            .or_else(|| command.strip_prefix('{'))
            .and_then(|s| s.split_once('}'))
            .ok_or("missing display reference")?;
        let printed = match lookup.and_then(|book| book.resolve(key)) {
            Some(ftoo_manifest::PaperResolution::Available(tag)) => tag.spelling,
            Some(ftoo_manifest::PaperResolution::Documentary(tag)) => tag.spelling,
            _ => return Err(format!("unresolved display reference {key}")),
        };
        if head.ends_with('(') && tail.starts_with(')') {
            let prefix = head.trim_end_matches('(');
            if prefix.trim().is_empty() {
                write!(result, r"\text{{({printed})}}").expect("string write");
                rest = &tail[1..];
                continue;
            }
        }
        if head.is_empty() && tail.is_empty() {
            return Ok(format!(r"\text{{{printed}}}"));
        }
        if !head.contains(r"\text{") || !tail.starts_with(")}") {
            return Err("unsupported display reference position".into());
        }
        result.push_str(&head.split_whitespace().collect::<Vec<_>>().join(" "));
        result.push_str(&printed);
        rest = tail;
    }
    result.push_str(rest);
    Ok(result)
}

fn math_run(
    source: &str,
    expression: &ftoo_manifest::ExprDraft,
    site: &Site,
    notation: &RenderableNotation<'_, '_, '_>,
    owner: &UnitSite,
    display: bool,
) -> Result<Inline, String> {
    let (operand_source, qualification) = qualified_operand(source);
    let (effect, operand) = ftoo_manifest::corpus::scoped_operand(operand_source, display)?;
    if let Some(scope) = effect {
        let (mut visual, pending) = checking_visual(&operand, notation)?;
        if scope == ftoo_manifest::corpus::MathScope::Grant {
            visual = format!("{} {visual}", r"\mathrel{\propto}_{\mathrm{c\colon nu}}");
        }
        let pending = if qualification.is_empty() {
            pending
        } else {
            let (tail, extra) = checking_visual(qualification, notation)?;
            visual.push_str(&tail);
            let mut merged = pending;
            merged.extend(extra);
            merged
        };
        return Ok(Inline::Math {
            definition_site: owner.clone(),
            key: format!("{}:{}-{}", site.path, site.start_byte, site.end_byte),
            markdown: visual,
            latex: source.into(),
            pending,
            site: owner.clone(),
        });
    }
    let parsed = if display {
        ParsedAssemblyMath::parse_corpus_display(notation.catalogue(), source)
    } else {
        ParsedAssemblyMath::parse_corpus(notation.catalogue(), source)
    }
    .map_err(|error| {
        format!(
            "equation parse at {}:{}: {error:?}",
            site.path, site.start_line
        )
    })?;
    if parsed.draft() != expression {
        return Err(format!(
            "equation AST changed at {}:{}",
            site.path, site.start_line
        ));
    }
    let checked = parsed.check_corpus().map_err(|error| {
        format!(
            "equation admission at {}:{}: {error:?}",
            site.path, site.start_line
        )
    })?;
    let bound = notation.bind_corpus(checked).map_err(|error| {
        format!(
            "equation bind at {}:{}: {error:?}",
            site.path, site.start_line
        )
    })?;
    let unicode = if display {
        bound.render_display_source(RenderTarget::Unicode)
    } else {
        bound.render_source(RenderTarget::Unicode)
    }
    .map_err(|error| {
        format!(
            "equation Unicode at {}:{}: {error:?}",
            site.path, site.start_line
        )
    })?;
    let macro_form = if display {
        bound.render_display_source(RenderTarget::Macro)
    } else {
        bound.render_source(RenderTarget::Macro)
    }
    .map_err(|error| {
        format!(
            "equation macro at {}:{}: {error:?}",
            site.path, site.start_line
        )
    })?;
    Ok(Inline::Math {
        definition_site: owner.clone(),
        key: format!("{}:{}-{}", site.path, site.start_byte, site.end_byte),
        markdown: unicode.source().into(),
        latex: macro_form.source().into(),
        pending: unicode.pending_entries().to_vec(),
        site: owner.clone(),
    })
}

fn plan_node(
    lookup: Option<&super::registry::CheckedPaperLookup>,
    node: &EquationNodeDraft,
    notation: &RenderableNotation<'_, '_, '_>,
    owner: &UnitSite,
) -> Result<EquationNodePlan, String> {
    Ok(match node {
        EquationNodeDraft::Math {
            source,
            expression,
            site,
        } => EquationNodePlan::Math {
            run: Box::new({
                let operand = screen_operand(source, lookup)?;
                let run = math_run(operand.as_str(), expression, site, notation, owner, true)?;
                let mut run = run;
                if operand != *source
                    && let Inline::Math {
                        markdown, latex, ..
                    } = &mut run
                {
                    latex.clone_from(source);
                    if source.starts_with(r"\textbf{") {
                        *markdown = markdown.replacen(r"\text{", r"\textbf{", 1);
                    }
                }
                run
            }),
            site: site.clone(),
        },
        EquationNodeDraft::EmptyAlignmentCell { site } => {
            EquationNodePlan::EmptyAlignmentCell { site: site.clone() }
        }
        EquationNodeDraft::Punctuation { mark, site } => EquationNodePlan::Punctuation {
            mark: *mark,
            site: site.clone(),
        },
        EquationNodeDraft::Spacing { intent, site } => EquationNodePlan::Spacing {
            intent: *intent,
            site: site.clone(),
        },
        EquationNodeDraft::Sequence { children, site } => EquationNodePlan::Sequence {
            children: children
                .iter()
                .map(|child| plan_node(lookup, child, notation, owner))
                .collect::<Result<_, _>>()?,
            site: site.clone(),
        },
        EquationNodeDraft::Grid {
            kind,
            rows,
            columns,
            separators,
            rules_after,
            site,
        } => EquationNodePlan::Grid {
            kind: *kind,
            rows: rows
                .iter()
                .map(|row| {
                    plan_row(
                        None,
                        row,
                        notation,
                        owner,
                        &BTreeMap::new(),
                        &BTreeMap::new(),
                        None,
                    )
                })
                .collect::<Result<_, _>>()?,
            columns: columns.clone(),
            separators: separators.clone(),
            rules_after: rules_after.clone(),
            site: site.clone(),
        },
        EquationNodeDraft::Boxed { child, site } => EquationNodePlan::Boxed {
            child: Box::new(plan_node(lookup, child, notation, owner)?),
            site: site.clone(),
        },
        EquationNodeDraft::RawMath { site, .. } | EquationNodeDraft::Outer { site, .. } => {
            return Err(format!(
                "unplanned equation node at {}:{}",
                site.path, site.start_line
            ));
        }
    })
}

fn plan_tag(
    lookup: Option<&super::registry::CheckedPaperLookup>,
    tag: &EquationTagCells,
    notation: &RenderableNotation<'_, '_, '_>,
    owner: &UnitSite,
) -> Result<EquationTagPlan, String> {
    let mut annotation = Vec::new();
    for run in &tag.annotation {
        annotation.push(match run {
            AnnotationRun::LineBreak => EquationAnnotationPlan::LineBreak,
            AnnotationRun::Command(source) if matches!(source.as_str(), r"$\times$" | "$=$") => {
                EquationAnnotationPlan::Command {
                    source: source.clone(),
                    printed: if source == "$=$" { "=" } else { "×" }.into(),
                }
            }
            AnnotationRun::Command(source) => {
                let (name, value) = source.split_once('{').ok_or("missing annotation command")?;
                let key = value
                    .strip_suffix('}')
                    .ok_or("unclosed annotation command")?;
                let printed = match name {
                    r"\ftag*" => match lookup.and_then(|book| book.resolve(key)) {
                        Some(ftoo_manifest::PaperResolution::Available(tag)) => tag.spelling,
                        Some(ftoo_manifest::PaperResolution::Documentary(tag)) => tag.spelling,
                        _ => return Err(format!("unresolved equation reference {key}")),
                    },
                    r"\gradeword" | r"\emph" => key.to_owned(),
                    _ => return Err("unsupported equation command".into()),
                };
                EquationAnnotationPlan::Command {
                    source: source.clone(),
                    printed,
                }
            }
            AnnotationRun::Prose(text) => EquationAnnotationPlan::Prose(text.clone()),
            AnnotationRun::Math { source, expression } => EquationAnnotationPlan::Math(Box::new(
                math_run(source, expression, &tag.site, notation, owner, true)?,
            )),
            AnnotationRun::RawMath(_) => return Err("unparsed equation tag".into()),
        });
    }
    Ok(EquationTagPlan {
        star: tag.star,
        key: tag.key.clone(),
        annotation,
        site: tag.site.clone(),
    })
}

fn plan_row(
    lookup: Option<&super::registry::CheckedPaperLookup>,
    row: &EquationRowDraft,
    notation: &RenderableNotation<'_, '_, '_>,
    owner: &UnitSite,
    numbers: &BTreeMap<String, String>,
    source: &BTreeMap<String, Vec<u8>>,
    outer_number: Option<&str>,
) -> Result<EquationRowPlan, String> {
    let label_command = row
        .label
        .as_ref()
        .map(|label| -> Result<&'static str, String> {
            let bytes = source
                .get(&label.site.path)
                .and_then(|bytes| bytes.get(label.site.start_byte..label.site.end_byte))
                .ok_or_else(|| {
                    format!(
                        "missing equation label source at {}:{}",
                        label.site.path, label.site.start_line
                    )
                })?;
            if bytes.starts_with(br"\ftoolabel{") {
                Ok("ftoolabel")
            } else if bytes.starts_with(br"\label{") {
                Ok("label")
            } else {
                Err(format!(
                    "unknown equation label command at {}:{}",
                    label.site.path, label.site.start_line
                ))
            }
        })
        .transpose()?;
    let key = row
        .label
        .as_ref()
        .map(|label| label.key.as_str())
        .or_else(|| row.tag.as_ref().map(|tag| tag.key.as_str()));
    let number = outer_number
        .map(str::to_owned)
        .or_else(|| key.and_then(|key| numbers.get(key)).cloned());
    let fragment = key.and_then(super::destinations::equation_fragment);
    if key.is_some() && (number.is_none() || fragment.is_none()) {
        return Err(format!(
            "missing equation destination at {}:{}",
            row.site.path, row.site.start_line
        ));
    }
    Ok(EquationRowPlan {
        cells: row
            .cells
            .iter()
            .map(|node| plan_node(lookup, node, notation, owner))
            .collect::<Result<_, _>>()?,
        gap: row.gap,
        suppression: row.suppression,
        label: row.label.clone(),
        label_command,
        tag: row
            .tag
            .as_ref()
            .map(|tag| plan_tag(lookup, tag, notation, owner))
            .transpose()?,
        number,
        fragment,
        site: row.site.clone(),
    })
}

/// Check a stored operand in its enclosing display scope before projection.
pub(super) fn parse_display_leaf(
    leaf: &str,
    parent: DisplayParent,
    notation: &RenderableNotation<'_, '_, '_>,
    lookup: &super::registry::CheckedPaperLookup,
) -> Result<ftoo_manifest::ExprDraft, String> {
    let checked = screen_operand(leaf, Some(lookup))?;
    let (body, _) = qualified_operand(&checked);
    let (effect, pure) = ftoo_manifest::corpus::scoped_operand(body, true)?;
    if effect == Some(ftoo_manifest::corpus::MathScope::Grant) && parent != DisplayParent::Granting
    {
        return Err("relation outside grant".into());
    }
    if effect == Some(ftoo_manifest::corpus::MathScope::Quote) && parent != DisplayParent::Appendix
    {
        return Err("quotation outside appendix".into());
    }
    ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(notation.catalogue(), &pure)
        .map(|p| p.draft().clone())
        .map_err(|e| format!("{leaf}: {e:?}"))
}

/// Plan only a closed, admitted equation tree.
#[allow(clippy::too_many_arguments)] // The enclosing context controls checking effects.
pub(super) fn plan_equation(
    parent: DisplayParent,
    equation: &EquationContainer,
    notation: &RenderableNotation<'_, '_, '_>,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    numbers: &BTreeMap<String, String>,
    source: &BTreeMap<String, Vec<u8>>,
    row_numbers: Option<&super::destinations::EquationRowNumbers>,
    owner: &UnitSite,
) -> Result<EquationPlan, String> {
    if let (Some(lookup), Some(_)) = (paper_lookup, row_numbers)
        && equation.site().path.starts_with("documents/paper/parts/")
    {
        let checked =
            EquationContainer::prepare_display(equation.display_draft(), None, &mut |leaf| {
                parse_display_leaf(leaf, parent, notation, lookup)
            })
            .map_err(|error| format!("{error:?}"))?;
        return project_equation(
            &checked,
            notation,
            paper_lookup,
            numbers,
            source,
            row_numbers,
            owner,
        );
    }
    project_equation(
        equation,
        notation,
        paper_lookup,
        numbers,
        source,
        row_numbers,
        owner,
    )
}

fn project_equation(
    equation: &EquationContainer,
    notation: &RenderableNotation<'_, '_, '_>,
    paper_lookup: Option<&super::registry::CheckedPaperLookup>,
    numbers: &BTreeMap<String, String>,
    source: &BTreeMap<String, Vec<u8>>,
    row_numbers: Option<&super::destinations::EquationRowNumbers>,
    owner: &UnitSite,
) -> Result<EquationPlan, String> {
    crate::RenderableNotation::with_display_groups(|| {
        // The closed container owns rows; the row draft accessor is read-only.
        let rows = equation
            .rows()
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let draft = EquationRowDraft {
                    cells: row
                        .cells()
                        .iter()
                        .map(|cell| cell.draft().clone())
                        .collect(),
                    site: row.site().clone(),
                    gap: row.gap(),
                    suppression: row.suppression(),
                    label: row.label().cloned(),
                    tag: row.tag().cloned(),
                };
                let outer_number = row_numbers.and_then(|numbers| {
                    numbers.get(&(
                        equation.site().path.clone(),
                        equation.site().start_byte,
                        index,
                    ))
                });
                plan_row(
                    paper_lookup,
                    &draft,
                    notation,
                    owner,
                    numbers,
                    source,
                    outer_number.map(String::as_str),
                )
            })
            .collect::<Result<_, _>>()?;
        let mut plan = EquationPlan {
            layout: equation.layout().clone(),
            kind: equation.kind(),
            starred: equation.starred(),
            rows,
            checking: equation.checking().to_vec(),
            site: equation.site().clone(),
            inline: Vec::new(),
        };
        plan.inline = plan.inline_runs().into_iter().cloned().collect();
        Ok(plan)
    })
}

fn math_tex(run: &Inline) -> &str {
    match run {
        Inline::Math { latex, .. } => latex,
        _ => unreachable!("planned equation math"),
    }
}

fn spacing(intent: MathSpacingIntent) -> &'static str {
    match intent {
        MathSpacingIntent::Ordinary => " ",
        MathSpacingIntent::Thin => r"\,",
        MathSpacingIntent::NegativeThin => r"\!",
        MathSpacingIntent::ExplicitSpace => r"\ ",
        MathSpacingIntent::Medium => r"\:",
        MathSpacingIntent::Thick => r"\;",
        MathSpacingIntent::Quad => r"\quad",
        MathSpacingIntent::DoubleQuad => r"\qquad",
    }
}

fn environment(kind: GridKind) -> &'static str {
    match kind {
        GridKind::Gathered => "gathered",
        GridKind::Split => "split",
        GridKind::Cases => "cases",
        GridKind::Pmatrix => "pmatrix",
        GridKind::Smallmatrix => "smallmatrix",
        GridKind::Array => "array",
    }
}

fn display_mark(mark: char) -> String {
    match mark {
        '≈' => r"\approx ",
        '≤' => r"\le ",
        '⧸' => r"\Big/ ",
        '⊊' => r"\subsetneq ",
        '⊋' => r"\supsetneq ",
        '⟼' => r"\longmapsto ",
        '⇏' => r"\not\Rightarrow ",
        '⟹' => r"\Longrightarrow ",
        '⇒' => r"\Rightarrow ",
        '⟺' => r"\Longleftrightarrow ",
        '⇔' => r"\iff ",
        '≠' => r"\neq ",
        '≥' => r"\ge ",
        '⊥' => r"\perp ",
        '≡' => r"\equiv ",
        '∈' => r"\in ",
        _ => return mark.to_string(),
    }
    .into()
}

fn render_node(output: &mut String, node: &EquationNodePlan) {
    match node {
        EquationNodePlan::Math { run, .. } => output.push_str(math_tex(run)),
        EquationNodePlan::EmptyAlignmentCell { .. } => {}
        EquationNodePlan::Punctuation { mark, .. } => output.push_str(&display_mark(*mark)),
        EquationNodePlan::Spacing { intent, .. } => output.push_str(spacing(*intent)),
        EquationNodePlan::Sequence { children, .. } => {
            for child in children {
                render_node(output, child);
            }
        }
        EquationNodePlan::Boxed { child, .. } => {
            output.push_str(r"\boxed{");
            render_node(output, child);
            output.push('}');
        }
        EquationNodePlan::Grid {
            kind,
            rows,
            columns,
            separators,
            rules_after,
            ..
        } => {
            write!(output, "\\begin{{{}}}", environment(*kind)).expect("string write");
            if *kind == GridKind::Array {
                output.push('{');
                for (index, column) in columns.iter().enumerate() {
                    if separators[index] {
                        output.push('|');
                    }
                    output.push(match column {
                        ArrayColumn::Left => 'l',
                        ArrayColumn::Center => 'c',
                        ArrayColumn::Right => 'r',
                    });
                }
                if separators[columns.len()] {
                    output.push('|');
                }
                output.push('}');
            }
            for (index, row) in rows.iter().enumerate() {
                render_cells(output, row);
                if index + 1 < rows.len() {
                    output.push_str(r"\\");
                    if row.gap == RowGap::FourPt {
                        output.push_str("[4pt]");
                    }
                    if rules_after[index] {
                        output.push_str(r"\hline");
                    }
                }
            }
            write!(output, "\\end{{{}}}", environment(*kind)).expect("string write");
        }
    }
}

fn render_cells(output: &mut String, row: &EquationRowPlan) {
    for (index, cell) in row.cells.iter().enumerate() {
        if index > 0 {
            output.push('&');
        }
        render_node(output, cell);
    }
}

fn screen_math(run: &Inline) -> &str {
    match run {
        Inline::Math { markdown, .. } => markdown,
        _ => unreachable!("planned equation math"),
    }
}

fn screen_node(output: &mut String, node: &EquationNodePlan) {
    match node {
        EquationNodePlan::Math { run, .. } => output.push_str(screen_math(run)),
        EquationNodePlan::EmptyAlignmentCell { .. } => {}
        EquationNodePlan::Punctuation { mark, .. } => output.push_str(&display_mark(*mark)),
        EquationNodePlan::Spacing { intent, .. } => {
            output.push_str(spacing(*intent));
            // An expanded operand can begin with a Latin letter. End the
            // control word before joining the Markdown display leaves.
            if matches!(
                intent,
                MathSpacingIntent::Quad | MathSpacingIntent::DoubleQuad
            ) {
                output.push(' ');
            }
        }
        EquationNodePlan::Sequence { children, .. } => {
            for child in children {
                screen_node(output, child);
            }
        }
        EquationNodePlan::Boxed { child, .. } => {
            output.push_str(r"\boxed{");
            screen_node(output, child);
            output.push('}');
        }
        EquationNodePlan::Grid {
            kind,
            rows,
            columns,
            separators,
            rules_after,
            ..
        } => {
            write!(output, "\\begin{{{}}}", environment(*kind)).expect("string write");
            if *kind == GridKind::Array {
                output.push('{');
                for (index, column) in columns.iter().enumerate() {
                    if separators[index] {
                        output.push('|');
                    }
                    output.push(match column {
                        ArrayColumn::Left => 'l',
                        ArrayColumn::Center => 'c',
                        ArrayColumn::Right => 'r',
                    });
                }
                if separators[columns.len()] {
                    output.push('|');
                }
                output.push('}');
            }
            output.push('\n');
            for (index, row) in rows.iter().enumerate() {
                screen_cells(output, row);
                if index + 1 < rows.len() {
                    output.push_str("\\\\\n");
                    if rules_after[index] {
                        output.push_str("\\hline ");
                    }
                }
            }
            output.push('\n');
            write!(output, "\\end{{{}}}", environment(*kind)).expect("string write");
        }
    }
}

fn grid_gap_metadata(output: &mut String, node: &EquationNodePlan, unit: &str, path: &str) {
    match node {
        EquationNodePlan::Grid { rows, .. } => {
            for (row_index, row) in rows.iter().enumerate() {
                let gap = if row.gap == RowGap::FourPt {
                    "4pt"
                } else {
                    "none"
                };
                writeln!(
                    output,
                    "<!-- equation-grid-gap {unit} {path} {row_index} {gap} -->"
                )
                .expect("string write");
                for (cell_index, cell) in row.cells.iter().enumerate() {
                    grid_gap_metadata(
                        output,
                        cell,
                        unit,
                        &format!("{path}.{row_index}.{cell_index}"),
                    );
                }
            }
        }
        EquationNodePlan::Sequence { children, .. } => {
            for (index, child) in children.iter().enumerate() {
                grid_gap_metadata(output, child, unit, &format!("{path}.{index}"));
            }
        }
        EquationNodePlan::Boxed { child, .. } => grid_gap_metadata(output, child, unit, path),
        EquationNodePlan::Math { .. }
        | EquationNodePlan::EmptyAlignmentCell { .. }
        | EquationNodePlan::Punctuation { .. }
        | EquationNodePlan::Spacing { .. } => {}
    }
}

fn screen_cells(output: &mut String, row: &EquationRowPlan) {
    for (index, cell) in row.cells.iter().enumerate() {
        if index > 0 {
            output.push('&');
        }
        screen_node(output, cell);
    }
}

/// A checked screen spelling whose entire structure can be compared on recovery.
#[allow(dead_code)] // Clean spelling remains the corpus text and test recovery contract.
pub(super) fn render_markdown(plan: &EquationPlan) -> String {
    render_markdown_with_unit(plan, None).0
}

#[allow(clippy::too_many_lines)] // Display and exact metadata share one checked spelling.
pub(super) fn render_markdown_with_unit(
    plan: &EquationPlan,
    unit: Option<&str>,
) -> (String, Vec<(std::ops::Range<usize>, String)>) {
    let kind = match plan.kind {
        EquationKind::Equation => "equation",
        EquationKind::Align => "align",
    };
    let star = if plan.starred { "*" } else { "" };
    let mut math = String::new();
    if plan.kind == EquationKind::Align {
        math.push_str("\\begin{aligned}\n");
    }
    for (index, row) in plan.rows.iter().enumerate() {
        if index > 0 {
            math.push_str("\\\\\n");
        }
        screen_cells(&mut math, row);
    }
    if plan.kind == EquationKind::Align {
        math.push_str("\n\\end{aligned}");
    }
    let math = super::plan::markdown_display_spelling(&math);
    // Forge spelling may insert a separator after the last control word.
    let math = math.trim_end();
    let mut output = format!("$$\n{math}\n$$");
    let mut spans = Vec::new();
    let mut trailing = String::new();
    for row in &plan.rows {
        if !trailing.is_empty() {
            trailing.push(' ');
        }
        if let Some(fragment) = &row.fragment {
            write!(trailing, "<a id=\"{fragment}\"></a>").expect("string write");
        }
        if let Some(tag) = &row.tag {
            trailing.push(' ');
            let start = output.len() + 2 + trailing.len();
            trailing.push_str(&super::markdown::text(&tag.key));
            spans.push((
                start..start + super::markdown::text(&tag.key).len(),
                tag.key.clone(),
            ));
            trailing.push_str(" & ");
            if !tag.star {
                trailing.push('(');
            }
            for annotation in &tag.annotation {
                match annotation {
                    EquationAnnotationPlan::LineBreak => trailing.push_str("<br>"),
                    EquationAnnotationPlan::Command { source, printed } => {
                        let value = super::markdown::text(printed);
                        if source.starts_with(r"\emph{") {
                            write!(trailing, "*{value}*").expect("string write");
                        } else {
                            trailing.push_str(&value);
                        }
                    }
                    EquationAnnotationPlan::Prose(value) => {
                        trailing.push_str(&super::markdown::text(value));
                    }
                    EquationAnnotationPlan::Math(run) => {
                        trailing.push_str("$`");
                        trailing.push_str(&super::plan::forge_inline_math(screen_math(run)));
                        trailing.push_str("`$");
                    }
                }
            }
            if !tag.star {
                trailing.push(')');
            }
        }
        if let Some(number) = &row.number {
            write!(trailing, " ({number})").expect("string write");
        }
    }
    if !trailing.is_empty() {
        output.push_str("\n\n");
        output.push_str(&trailing);
    }
    if let Some(unit) = unit {
        let mut metadata = String::new();
        for (index, row) in plan.rows.iter().enumerate() {
            let gap = if row.gap == RowGap::FourPt {
                "4pt"
            } else {
                "none"
            };
            let suppression = match row.suppression {
                Suppression::None => "none",
                Suppression::Notag => "notag",
                Suppression::Nonumber => "nonumber",
            };
            writeln!(
                metadata,
                "<!-- equation-row {unit} {kind}{star} {index} {gap} {suppression} -->"
            )
            .expect("string write");
            for (cell_index, cell) in row.cells.iter().enumerate() {
                grid_gap_metadata(&mut metadata, cell, unit, &format!("{index}.{cell_index}"));
            }
            if row.number.is_some()
                && row.fragment.is_some()
                && let Some(key) = row
                    .label
                    .as_ref()
                    .map(|label| label.key.as_str())
                    .or_else(|| row.tag.as_ref().map(|tag| tag.key.as_str()))
            {
                writeln!(metadata, "<!-- equation {unit} {key} -->").expect("string write");
            }
        }
        for (range, _) in &mut spans {
            range.start += metadata.len();
            range.end += metadata.len();
        }
        output.insert_str(0, &metadata);
    }
    (output, spans)
}

#[test]
fn forge_display_spelling_keeps_operator_gaps_and_escapes_hashes() {
    let source = r"{\operatorname{Var}}\hspace{0.1667em}{x}[\#]";
    let projected = super::plan::markdown_display_spelling(source);
    assert_eq!(projected, r"{\mathrm{Var}}\hspace{0.1667em}{x}[\\#]");
    assert_eq!(
        super::plan::markdown_display_spelling(r"\mathrm{Var}"),
        r"\mathrm{Var}"
    );
    assert_eq!(
        super::plan::markdown_display_spelling(r"\operatorname*{arg\,max}_{i}"),
        r"\mathop{\mathrm{arg\hspace{0.1667em}max}}_{i}"
    );
}

// Both recovery roles compare against the original plan's exact projection.
// Blindly inverting upright prose would turn authored roman text into operators.
#[allow(dead_code)] // Clean spelling remains available for corpus text recovery.
pub(super) fn recover_markdown(source: &str, plan: &EquationPlan) -> Option<String> {
    (source == render_markdown(plan)).then(|| render_latex(plan))
}

pub(super) fn recover_annotated_markdown(
    source: &str,
    plan: &EquationPlan,
    unit: &str,
) -> Option<String> {
    (source == render_markdown_with_unit(plan, Some(unit)).0).then(|| render_latex(plan))
}

fn html_element(
    name: &str,
    attributes: Vec<(String, String)>,
    children: Vec<super::html::Node>,
) -> super::html::Node {
    super::html::Node::Element {
        name: name.into(),
        attributes,
        children,
    }
}

fn grid_cell_attributes(
    columns: &[ArrayColumn],
    separators: &[bool],
    column: usize,
) -> Option<[(String, String); 2]> {
    let alignment = match columns.get(column)? {
        ArrayColumn::Left => "l",
        ArrayColumn::Center => "c",
        ArrayColumn::Right => "r",
    };
    let left = *separators.get(column)?;
    let right = column + 1 == columns.len() && *separators.get(column + 1)?;
    let separator = match (left, right) {
        (true, true) => "lr",
        (true, false) => "l",
        (false, true) => "r",
        (false, false) => "none",
    };
    Some([
        ("data-align".into(), alignment.into()),
        ("data-sep".into(), separator.into()),
    ])
}

#[allow(clippy::too_many_lines)] // Grid cell boundaries stay with the closed node renderer.
fn html_node<'a>(
    node: &EquationNodePlan,
    leaves: &mut impl Iterator<Item = &'a super::html::MathRun>,
) -> Option<super::html::Node> {
    use super::html::Node;
    Some(match node {
        EquationNodePlan::Math { run, .. } => {
            let prepared = leaves.next()?;
            if prepared.source != screen_math(run) {
                return None;
            }
            prepared.node.clone()
        }
        EquationNodePlan::EmptyAlignmentCell { .. } => html_element(
            "span",
            vec![("class".into(), "empty-alignment-cell".into())],
            vec![],
        ),
        EquationNodePlan::Punctuation { mark, .. } => html_element(
            "span",
            vec![("class".into(), "punctuation".into())],
            vec![Node::Text(mark.to_string())],
        ),
        EquationNodePlan::Spacing { intent, .. } => html_element(
            "span",
            vec![
                ("class".into(), "spacing".into()),
                ("data-intent".into(), spacing(*intent).into()),
            ],
            vec![],
        ),
        EquationNodePlan::Sequence { children, .. } => html_element(
            "span",
            vec![("class".into(), "sequence".into())],
            children
                .iter()
                .map(|child| html_node(child, leaves))
                .collect::<Option<Vec<_>>>()?,
        ),
        EquationNodePlan::Boxed { child, .. } => html_element(
            "span",
            vec![("class".into(), "boxed".into())],
            vec![html_node(child, leaves)?],
        ),
        EquationNodePlan::Grid {
            kind,
            rows,
            columns,
            separators,
            rules_after,
            ..
        } => {
            let mut spec = String::new();
            for (index, column) in columns.iter().enumerate() {
                let column = match column {
                    ArrayColumn::Left => 'l',
                    ArrayColumn::Center => 'c',
                    ArrayColumn::Right => 'r',
                };
                if separators[index] {
                    spec.push('|');
                }
                spec.push(column);
            }
            if separators[columns.len()] {
                spec.push('|');
            }
            let mut children = Vec::new();
            for (index, row) in rows.iter().enumerate() {
                let mut inner = html_row(row, false, leaves)?;
                if *kind == GridKind::Array {
                    let Node::Element {
                        children: cells, ..
                    } = &mut inner
                    else {
                        return None;
                    };
                    if cells.len() != columns.len() || separators.len() != columns.len() + 1 {
                        return None;
                    }
                    for (column, cell) in cells.iter_mut().enumerate() {
                        let Node::Element { attributes, .. } = cell else {
                            return None;
                        };
                        attributes.extend(grid_cell_attributes(columns, separators, column)?);
                    }
                }
                children.push(inner);
                if rules_after[index] {
                    children.push(html_element(
                        "hr",
                        vec![("class".into(), "array-rule".into())],
                        vec![],
                    ));
                }
            }
            html_element(
                "span",
                vec![
                    ("class".into(), "grid".into()),
                    ("data-kind".into(), environment(*kind).into()),
                    ("data-columns".into(), spec),
                ],
                children,
            )
        }
    })
}

fn html_row<'a>(
    row: &EquationRowPlan,
    outer: bool,
    leaves: &mut impl Iterator<Item = &'a super::html::MathRun>,
) -> Option<super::html::Node> {
    use super::html::Node;
    let gap = if row.gap == RowGap::FourPt {
        "4pt"
    } else {
        "none"
    };
    let suppression = match row.suppression {
        Suppression::None => "none",
        Suppression::Notag => "notag",
        Suppression::Nonumber => "nonumber",
    };
    let mut attrs = vec![
        ("class".into(), "equation-row".into()),
        ("data-gap".into(), gap.into()),
        ("data-suppression".into(), suppression.into()),
    ];
    if outer && let Some(fragment) = &row.fragment {
        attrs.push(("id".into(), fragment.clone()));
    }
    let mut children = Vec::new();
    for cell in &row.cells {
        children.push(html_element(
            "span",
            vec![("class".into(), "equation-cell".into())],
            vec![html_node(cell, leaves)?],
        ));
    }
    if outer {
        if let Some(tag) = &row.tag {
            let mut annotation = Vec::new();
            if !tag.star {
                annotation.push(Node::Text("(".into()));
            }
            for run in &tag.annotation {
                annotation.push(match run {
                    EquationAnnotationPlan::LineBreak => html_element(
                        "span",
                        vec![("class".into(), "annotation-break".into())],
                        vec![Node::Text("\n".into())],
                    ),
                    EquationAnnotationPlan::Command { source, printed } => {
                        let name = if source.starts_with(r"\emph{") {
                            "em"
                        } else {
                            "span"
                        };
                        html_element(name, vec![], vec![Node::Text(printed.clone())])
                    }
                    EquationAnnotationPlan::Prose(value) => Node::Text(value.clone()),
                    EquationAnnotationPlan::Math(run) => {
                        let prepared = leaves.next()?;
                        if prepared.source != screen_math(run) {
                            return None;
                        }
                        prepared.node.clone()
                    }
                });
            }
            if !tag.star {
                annotation.push(Node::Text(")".into()));
            }
            children.push(html_element(
                "span",
                vec![("class".into(), "equation-tag".into())],
                vec![Node::Text(tag.key.clone())],
            ));
            children.push(html_element(
                "span",
                vec![
                    ("class".into(), "equation-annotation".into()),
                    ("data-star".into(), tag.star.to_string()),
                ],
                annotation,
            ));
        }
        if let Some(number) = &row.number {
            children.push(html_element(
                "span",
                vec![("class".into(), "equation-number".into())],
                vec![Node::Text(format!("({number})"))],
            ));
        }
    }
    Some(html_element("span", attrs, children))
}

pub(super) fn render_html<'a>(
    plan: &EquationPlan,
    leaves: &mut impl Iterator<Item = &'a super::html::MathRun>,
) -> Option<super::html::Node> {
    let kind = match plan.kind {
        EquationKind::Equation => "equation",
        EquationKind::Align => "align",
    };
    let children = plan
        .rows
        .iter()
        .map(|row| html_row(row, true, leaves))
        .collect::<Option<Vec<_>>>()?;
    Some(html_element(
        "div",
        vec![
            ("class".into(), "equation".into()),
            (
                "data-kind".into(),
                format!("{kind}{}", if plan.starred { "*" } else { "" }),
            ),
        ],
        children,
    ))
}

/// Render checked structure without printing a manual counter value.
pub(super) fn render_latex(plan: &EquationPlan) -> String {
    let kind = match plan.kind {
        EquationKind::Equation => "equation",
        EquationKind::Align => "align",
    };
    let star = if plan.starred { "*" } else { "" };
    let mut output = format!("{}\\begin{{{kind}{star}}}", plan.layout.prefix);
    for checking in &plan.checking {
        if checking.scope == CheckingScope::Container {
            output.push_str(r"\DisplayClass{dynamics}");
        }
    }
    for (index, row) in plan.rows.iter().enumerate() {
        for checking in &plan.checking {
            if checking.scope == CheckingScope::Row(index) {
                output.push_str(r"\DisplayClass{dynamics}");
            }
        }
        render_cells(&mut output, row);
        if let Some(label) = &row.label {
            write!(
                output,
                "\\{}{{{}}}",
                row.label_command.unwrap_or("label"),
                label.key
            )
            .expect("string write");
        }
        if let Some(tag) = &row.tag {
            write!(
                output,
                "\\eqtag{}{{{}}}{{",
                if tag.star { "*" } else { "" },
                tag.key
            )
            .expect("string write");
            let stacked = tag
                .annotation
                .iter()
                .any(|item| matches!(item, EquationAnnotationPlan::LineBreak));
            if stacked {
                output.push_str(r"\vtop{\hbox{");
            }
            for run in &tag.annotation {
                match run {
                    EquationAnnotationPlan::Command { source, .. } => output.push_str(source),
                    EquationAnnotationPlan::LineBreak => output.push_str(r"}\hbox{\ "),
                    EquationAnnotationPlan::Prose(text) => {
                        output.push_str(&super::latex::text(text));
                    }
                    EquationAnnotationPlan::Math(run) => {
                        output.push('$');
                        output.push_str(math_tex(run));
                        output.push('$');
                    }
                }
            }
            if stacked {
                output.push_str("}}");
            }
            output.push('}');
        }
        match row.suppression {
            Suppression::None => {}
            Suppression::Notag => output.push_str(r"\notag"),
            Suppression::Nonumber => output.push_str(r"\nonumber"),
        }
        if index + 1 < plan.rows.len() {
            output.push_str(r"\\");
            if row.gap == RowGap::FourPt {
                output.push_str("[4pt]");
            }
        }
    }
    write!(output, "\\end{{{kind}{star}}}").expect("string write");
    output
}

struct LatexCursor<'a> {
    rest: &'a str,
}

impl LatexCursor<'_> {
    fn eat(&mut self, token: &str) -> Option<()> {
        self.rest = self.rest.strip_prefix(token)?;
        Some(())
    }

    fn cells(&mut self, row: &EquationRowPlan) -> Option<()> {
        for (index, cell) in row.cells.iter().enumerate() {
            if index > 0 {
                self.eat("&")?;
            }
            self.node(cell)?;
        }
        Some(())
    }

    fn node(&mut self, node: &EquationNodePlan) -> Option<()> {
        match node {
            EquationNodePlan::Math { run, .. } => self.eat(math_tex(run)),
            EquationNodePlan::EmptyAlignmentCell { .. } => Some(()),
            EquationNodePlan::Punctuation { mark, .. } => self.eat(&display_mark(*mark)),
            EquationNodePlan::Spacing { intent, .. } => self.eat(spacing(*intent)),
            EquationNodePlan::Sequence { children, .. } => {
                for child in children {
                    self.node(child)?;
                }
                Some(())
            }
            EquationNodePlan::Boxed { child, .. } => {
                self.eat(r"\boxed{")?;
                self.node(child)?;
                self.eat("}")
            }
            EquationNodePlan::Grid {
                kind,
                rows,
                columns,
                separators,
                rules_after,
                ..
            } => {
                self.eat(&format!("\\begin{{{}}}", environment(*kind)))?;
                if *kind == GridKind::Array {
                    self.eat("{")?;
                    for (index, column) in columns.iter().enumerate() {
                        if separators[index] {
                            self.eat("|")?;
                        }
                        self.eat(match column {
                            ArrayColumn::Left => "l",
                            ArrayColumn::Center => "c",
                            ArrayColumn::Right => "r",
                        })?;
                    }
                    if separators[columns.len()] {
                        self.eat("|")?;
                    }
                    self.eat("}")?;
                }
                for (index, row) in rows.iter().enumerate() {
                    self.cells(row)?;
                    if index + 1 < rows.len() {
                        self.eat(r"\\")?;
                        if row.gap == RowGap::FourPt {
                            self.eat("[4pt]")?;
                        }
                        if rules_after[index] {
                            self.eat(r"\hline")?;
                        }
                    }
                }
                self.eat(&format!("\\end{{{}}}", environment(*kind)))
            }
        }
    }
}

/// Recover every child in its checked parent and lexical order.
pub(super) fn recover_latex(source: &str, plan: &EquationPlan) -> Option<String> {
    let kind = match plan.kind {
        EquationKind::Equation => "equation",
        EquationKind::Align => "align",
    };
    let star = if plan.starred { "*" } else { "" };
    let mut cursor = LatexCursor {
        rest: source.strip_prefix(&plan.layout.prefix)?,
    };
    cursor.eat(&format!("\\begin{{{kind}{star}}}"))?;
    for checking in &plan.checking {
        if checking.scope == CheckingScope::Container {
            cursor.eat(r"\DisplayClass{dynamics}")?;
        }
    }
    for (index, row) in plan.rows.iter().enumerate() {
        for checking in &plan.checking {
            if checking.scope == CheckingScope::Row(index) {
                cursor.eat(r"\DisplayClass{dynamics}")?;
            }
        }
        cursor.cells(row)?;
        if let Some(label) = &row.label {
            cursor.eat(&format!("\\{}{{{}}}", row.label_command?, label.key))?;
        }
        if let Some(tag) = &row.tag {
            cursor.eat(&format!(
                "\\eqtag{}{{{}}}{{",
                if tag.star { "*" } else { "" },
                tag.key
            ))?;
            let stacked = tag
                .annotation
                .iter()
                .any(|item| matches!(item, EquationAnnotationPlan::LineBreak));
            if stacked {
                cursor.eat(r"\vtop{\hbox{")?;
            }
            for run in &tag.annotation {
                match run {
                    EquationAnnotationPlan::Command { source, .. } => cursor.eat(source)?,
                    EquationAnnotationPlan::LineBreak => cursor.eat(r"}\hbox{\ ")?,
                    EquationAnnotationPlan::Prose(text) => cursor.eat(&super::latex::text(text))?,
                    EquationAnnotationPlan::Math(run) => {
                        cursor.eat("$")?;
                        cursor.eat(math_tex(run))?;
                        cursor.eat("$")?;
                    }
                }
            }
            if stacked {
                cursor.eat("}}")?;
            }
            cursor.eat("}")?;
        }
        match row.suppression {
            Suppression::None => {}
            Suppression::Notag => cursor.eat(r"\notag")?,
            Suppression::Nonumber => cursor.eat(r"\nonumber")?,
        }
        if index + 1 < plan.rows.len() {
            cursor.eat(r"\\")?;
            if row.gap == RowGap::FourPt {
                cursor.eat("[4pt]")?;
            }
        }
    }
    cursor.eat(&format!("\\end{{{kind}{star}}}"))?;
    cursor.rest.is_empty().then(|| source.to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn markdown_screen_checks_number_anchor_and_nested_boundary() {
        let mut plan = outer(EquationNodePlan::Boxed {
            child: Box::new(math("x")),
            site: site(),
        });
        plan.rows[0].number = Some("2.3".into());
        plan.rows[0].fragment = Some("equation-eq-test".into());
        let rendered = render_markdown(&plan);
        assert!(rendered.contains(r"\boxed{x}"));
        assert!(rendered.contains("(2.3)"));
        assert!(rendered.starts_with("$$\n"));
        assert!(rendered.contains(" id=\"equation-eq-test\"></a>"));
        assert!(!rendered.contains("<div"));
        assert!(recover_markdown(&rendered, &plan).is_some());
        for changed in [
            rendered.replace("(2.3)", "(2.4)"),
            rendered.replace("equation-eq-test", "equation-eq-other"),
            rendered.replace(r"\boxed{x}", "x"),
        ] {
            assert!(recover_markdown(&changed, &plan).is_none());
        }
    }
    use super::*;
    use ftoo_manifest::corpus::{EquationDraft, EquationRowDraft, NumberingEvent, NumberingKind};

    fn site() -> Site {
        Site {
            path: "fixture.tex".into(),
            start_byte: 0,
            end_byte: 1,
            start_line: 1,
            end_line: 1,
        }
    }

    fn math(source: &str) -> EquationNodePlan {
        EquationNodePlan::Math {
            run: Box::new(Inline::Math {
                definition_site: super::super::input::site("fixture.tex"),
                key: source.into(),
                markdown: source.into(),
                latex: source.into(),
                pending: Vec::new(),
                site: super::super::input::site("fixture.tex"),
            }),
            site: site(),
        }
    }

    fn row(cells: Vec<EquationNodePlan>) -> EquationRowPlan {
        EquationRowPlan {
            cells,
            gap: RowGap::None,
            suppression: Suppression::None,
            label: None,
            label_command: None,
            tag: None,
            number: None,
            fragment: None,
            site: site(),
        }
    }

    #[test]
    fn display_instruction_is_part_of_print_recovery() {
        let mut plan = outer(math("x"));
        plan.layout.prefix = r"\PaperDisplayParagraph{equation}{lastline}".into();
        let tex = render_latex(&plan);
        assert!(tex.starts_with(&plan.layout.prefix));
        assert!(recover_latex(&tex, &plan).is_some());
        assert!(recover_latex(&tex.replace("lastline", "stretch=2em"), &plan).is_none());
    }

    fn outer(node: EquationNodePlan) -> EquationPlan {
        EquationPlan {
            layout: ftoo_manifest::corpus::DisplayLayout::default(),
            kind: EquationKind::Equation,
            starred: false,
            rows: vec![row(vec![node])],
            checking: Vec::new(),
            site: site(),
            inline: Vec::new(),
        }
    }

    #[test]
    fn support_required_planned_leaf_keeps_checked_source_presentation() {
        let graph = ftoo_manifest::seed().unwrap();
        let book = ftoo_manifest::addressing(&graph).unwrap();
        let catalogue = ftoo_manifest::notation(&book).unwrap();
        let notation = crate::prepare_notation(&catalogue).unwrap();
        let parsed = ParsedAssemblyMath::parse_corpus_display(&catalogue, "x").unwrap();
        let row = EquationRowDraft {
            cells: vec![EquationNodeDraft::Math {
                source: "x".into(),
                expression: parsed.draft().clone(),
                site: site(),
            }],
            site: site(),
            gap: RowGap::None,
            suppression: Suppression::None,
            label: None,
            tag: None,
        };
        let draft = EquationDraft {
            layout: ftoo_manifest::corpus::DisplayLayout::default(),
            kind: EquationKind::Equation,
            starred: false,
            rows: vec![row],
            numbering: vec![NumberingEvent {
                row: 0,
                kind: NumberingKind::Automatic,
                site: site(),
            }],
            site: site(),
            checking: Vec::new(),
        };
        let checked = EquationContainer::admit(draft).unwrap();
        let plan = plan_equation(
            super::DisplayParent::TopLevel,
            &checked,
            &notation,
            None,
            &BTreeMap::new(),
            &BTreeMap::new(),
            None,
            &super::super::input::site("fixture.tex"),
        )
        .unwrap();
        let latex = render_latex(&plan);
        assert!(latex.contains('x'));
        assert!(recover_latex(&latex, &plan).is_some());
        assert!(recover_latex(&latex.replace('x', "y"), &plan).is_none());

        for (file, key, required) in [
            ("front.tex", "eq:gen:trich", r"\hline"),
            ("partD.tex", "eq:pr:span-proof", r"\begin{pmatrix}"),
        ] {
            let path = format!("documents/paper/parts/{file}");
            let source = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../..")
                    .join(&path),
            )
            .unwrap();
            let at = source.find(&format!(r"\label{{{key}}}")).unwrap();
            let begin = source[..at].rfind(r"\begin{equation}").unwrap();
            let draft =
                ftoo_manifest::corpus::decode_equation(&path, &source, begin, &mut |leaf| {
                    ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                        .map(|parsed| parsed.draft().clone())
                        .map_err(|error| format!("{error:?}"))
                })
                .unwrap();
            let checked = EquationContainer::admit(draft).unwrap();
            let sources = BTreeMap::from([(path.clone(), source.into_bytes())]);
            let numbers = BTreeMap::from([(key.to_owned(), "1.1".to_owned())]);
            let plan = plan_equation(
                super::DisplayParent::TopLevel,
                &checked,
                &notation,
                None,
                &numbers,
                &sources,
                None,
                &super::super::input::site(&path),
            )
            .unwrap();
            let latex = render_latex(&plan);
            assert!(latex.contains(required), "{file}: {latex}");
            assert!(latex.contains(&format!(r"\label{{{key}}}")));
            assert!(recover_latex(&latex, &plan).is_some());
            assert!(recover_latex(&latex.replace(required, ""), &plan).is_none());
            let label = format!(r"\label{{{key}}}");
            let shifted = latex.replace(&label, "").replacen(
                "\\begin{equation}",
                &format!("\\begin{{equation}}{label}"),
                1,
            );
            assert!(recover_latex(&shifted, &plan).is_none());
        }
    }

    #[test]
    fn nested_boundaries_and_rules_refuse_mutation() {
        let array = EquationNodePlan::Grid {
            kind: GridKind::Array,
            rows: vec![
                row(vec![math("a"), math("b"), math("c")]),
                row(vec![math("d"), math("e"), math("f")]),
            ],
            columns: vec![ArrayColumn::Center; 3],
            separators: vec![false, true, true, false],
            rules_after: vec![true, false],
            site: site(),
        };
        let plan = outer(array);
        let latex = render_latex(&plan);
        assert!(latex.contains(r"{c|c|c}"));
        assert!(latex.contains(r"\hline"));
        assert!(recover_latex(&latex.replace(r"\hline", ""), &plan).is_none());
        assert!(recover_latex(&latex.replace("a&b&c", "b&a&c"), &plan).is_none());
        assert!(recover_latex(&latex.replace("a&b&c", "a&b&c&z"), &plan).is_none());

        let matrix = EquationNodePlan::Grid {
            kind: GridKind::Pmatrix,
            rows: vec![
                row(vec![math("a"), math("b")]),
                row(vec![math("c"), math("d")]),
            ],
            columns: vec![ArrayColumn::Center; 2],
            separators: vec![false; 3],
            rules_after: vec![false; 2],
            site: site(),
        };
        let sequence = outer(EquationNodePlan::Sequence {
            children: vec![
                matrix,
                EquationNodePlan::Punctuation {
                    mark: ',',
                    site: site(),
                },
                EquationNodePlan::Spacing {
                    intent: MathSpacingIntent::DoubleQuad,
                    site: site(),
                },
                math(r"\countof\,\varcolourgain"),
            ],
            site: site(),
        });
        let latex = render_latex(&sequence);
        assert!(latex.contains(r"\end{pmatrix},\qquad\countof\,\varcolourgain"));
        assert!(recover_latex(&latex.replace(r"\end{pmatrix}", ""), &sequence).is_none());
    }

    #[test]
    fn split_cases_gathered_and_row_scopes_refuse_mutation() {
        let split = EquationNodePlan::Grid {
            kind: GridKind::Split,
            rows: vec![
                row(vec![math("a"), math("b")]),
                row(vec![
                    EquationNodePlan::EmptyAlignmentCell { site: site() },
                    math("c"),
                ]),
            ],
            columns: vec![ArrayColumn::Left, ArrayColumn::Left],
            separators: vec![false; 3],
            rules_after: vec![false; 2],
            site: site(),
        };
        assert!(render_latex(&outer(split)).contains(r"\\&c"));
        for kind in [GridKind::Cases, GridKind::Gathered] {
            let columns = if kind == GridKind::Cases { 2 } else { 1 };
            let mut first = row((0..columns).map(|_| math("x")).collect());
            first.gap = RowGap::FourPt;
            let grid = EquationNodePlan::Grid {
                kind,
                rows: vec![first, row((0..columns).map(|_| math("y")).collect())],
                columns: vec![ArrayColumn::Left; columns],
                separators: vec![false; columns + 1],
                rules_after: vec![false; 2],
                site: site(),
            };
            let plan = outer(EquationNodePlan::Boxed {
                child: Box::new(grid),
                site: site(),
            });
            let latex = render_latex(&plan);
            assert!(latex.contains(r"\\[4pt]"));
            assert!(recover_latex(&latex.replace("[4pt]", ""), &plan).is_none());
            let (annotated, _) = render_markdown_with_unit(&plan, Some("unit:fixture"));
            assert!(annotated.contains("<!-- equation-grid-gap unit:fixture 0.0 0 4pt -->"));
            assert!(!annotated.contains(r"\\[4pt]"));
            assert_eq!(
                super::super::markdown::erase_annotations(&annotated),
                Ok(render_markdown(&plan))
            );
            assert!(
                recover_annotated_markdown(
                    &annotated.replace(" 0 4pt -->", " 0 none -->"),
                    &plan,
                    "unit:fixture"
                )
                .is_none()
            );
        }
        let mut plan = EquationPlan {
            layout: ftoo_manifest::corpus::DisplayLayout::default(),
            kind: EquationKind::Align,
            starred: false,
            rows: vec![
                row(vec![math("a"), math("b")]),
                row(vec![math("c"), math("d")]),
                row(vec![math("e"), math("f")]),
                row(vec![math("g"), math("h")]),
            ],
            checking: vec![DisplayChecking {
                class: "dynamics".into(),
                scope: CheckingScope::Row(3),
                site: site(),
            }],
            site: site(),
            inline: Vec::new(),
        };
        plan.rows[0].tag = Some(EquationTagPlan {
            star: false,
            key: "eq:first".into(),
            annotation: vec![EquationAnnotationPlan::Prose("first".into())],
            site: site(),
        });
        plan.rows[1].tag = Some(EquationTagPlan {
            star: true,
            key: "eq:second".into(),
            annotation: vec![EquationAnnotationPlan::Math(Box::new(match math("x") {
                EquationNodePlan::Math { run, .. } => *run,
                _ => unreachable!(),
            }))],
            site: site(),
        });
        plan.rows[2].suppression = Suppression::Notag;
        plan.rows[3].suppression = Suppression::Nonumber;
        let latex = render_latex(&plan);
        assert!(latex.contains(r"\eqtag{eq:first}{first}"));
        assert!(latex.contains(r"\eqtag*{eq:second}{$x$}"));
        assert!(latex.contains(r"\notag\\\DisplayClass{dynamics}"));
        assert!(latex.contains(r"\nonumber"));
        assert!(recover_latex(&latex.replace(r"\DisplayClass{dynamics}", ""), &plan).is_none());
        let leaked = latex.replacen(r"\begin{align}", r"\begin{align}\DisplayClass{dynamics}", 1);
        assert!(recover_latex(&leaked, &plan).is_none());
    }
}
