use super::{
    NativeSupport,
    diagnostics::{AssemblyFault, DocumentError},
    failure, html_recovery,
    plan::{Block, DocumentPlan, Inline, StyleKind},
};
use crate::RenderableNotation;
use ftoo_manifest::{AssemblySite, AssemblyStage, DocumentOutput, RuleId, UnitSite};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
};

const MAX_HTML_BYTES: usize = 16_777_216;
pub(super) const DISPLAY_CANDIDATE_CSS: &str = concat!(
    ".annotation-break{display:block}",
    ".equation[data-kind='align']>.equation-row{grid-template-columns:repeat(4,minmax(0,1fr)) repeat(3,auto)}",
    ".equation>.equation-row>.equation-tag,.equation>.equation-row>.equation-annotation,.equation>.equation-row>.equation-number{grid-column:auto;white-space:normal}",
);
pub(super) const EQUATION_LAYOUT_CSS: &str = concat!(
    ".equation[data-kind]{max-width:100%;min-width:0}",
    ".equation>.equation-row{display:grid;grid-template-columns:minmax(0,1fr) max-content;align-items:baseline;max-width:100%;min-width:0}",
    ".equation[data-kind='align']>.equation-row{grid-template-columns:minmax(0,1fr) minmax(0,1fr) 3.5em}",
    ".equation[data-kind='align']>.equation-row>.equation-cell:nth-child(odd){text-align:right}",
    ".equation[data-kind='align']>.equation-row>.equation-cell:nth-child(even){text-align:left}",
    ".equation-row[data-gap='4pt']{margin-top:4pt}",
    ".equation>.equation-row>.equation-cell{min-width:0;overflow-x:auto;overflow-y:hidden;padding-block:2px}",
    ".equation>.equation-row>.equation-number,.equation>.equation-row>.equation-tag,.equation>.equation-row>.equation-annotation{grid-column:-2;padding-inline-start:.5em;white-space:nowrap}",
    ".boxed,menclose[notation='box']{border:1px solid currentColor;padding:.2em}",
    ".grid{display:inline-table;vertical-align:middle;border-collapse:collapse}",
    ".grid>.equation-row{display:table-row}",
    ".grid>.equation-row>.equation-cell{display:table-cell;padding:.12em .35em;overflow:visible;flex:none}",
    ".grid>.equation-row>.equation-cell[data-align='l']{text-align:left}",
    ".grid>.equation-row>.equation-cell[data-align='c']{text-align:center}",
    ".grid>.equation-row>.equation-cell[data-align='r']{text-align:right}",
    ".grid>.equation-row>.equation-cell[data-sep='l'],.grid>.equation-row>.equation-cell[data-sep='lr']{border-left:1px solid currentColor}",
    ".grid>.equation-row>.equation-cell[data-sep='r'],.grid>.equation-row>.equation-cell[data-sep='lr']{border-right:1px solid currentColor}",
    ".grid>.equation-row:has(+.array-rule)>.equation-cell{border-bottom:1px solid currentColor}.grid>.array-rule{display:none}",
    ".grid[data-kind='pmatrix'],.grid[data-kind='smallmatrix']{padding-inline:1em;background-image:url(\"data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20viewBox='0%200%2012%20100'%3E%3Cpath%20d='M10%201%20Q2%201%202%2050%20Q2%2099%2010%2099'%20fill='none'%20stroke='black'/%3E%3C/svg%3E\"),url(\"data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20viewBox='0%200%2012%20100'%3E%3Cpath%20d='M2%201%20Q10%201%2010%2050%20Q10%2099%202%2099'%20fill='none'%20stroke='black'/%3E%3C/svg%3E\");background-repeat:no-repeat;background-size:.8em 100%,.8em 100%;background-position:left center,right center}",
    ".grid[data-kind='smallmatrix']{font-size:.82em}",
    ".grid[data-kind='cases']{padding-left:1em;background-image:url(\"data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20viewBox='0%200%2012%20100'%3E%3Cpath%20d='M10%201%20Q3%201%203%2025%20Q3%2048%201%2050%20Q3%2052%203%2075%20Q3%2099%2010%2099'%20fill='none'%20stroke='black'/%3E%3C/svg%3E\");background-repeat:no-repeat;background-size:.8em 100%;background-position:left center}",
    ".spacing[data-intent]{display:inline-block;min-width:.2em}"
);
pub(super) const CANDIDATE_INLINE_CSS: &str =
    "menclose[notation='box']{border:1px solid currentColor;padding:.2em}";

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Node {
    Text(String),
    Element {
        name: String,
        attributes: Vec<(String, String)>,
        children: Vec<Node>,
    },
}

pub(super) fn grant_node(grant: &super::plan::GrantSpan) -> Node {
    let (key, tail) = grant.lead();
    element(
        "p",
        &[],
        vec![
            Node::Text("(granting ".into()),
            element("i", &[], vec![Node::Text(key.into())]),
            Node::Text(tail),
        ],
    )
}

fn element(name: &str, attributes: &[(&str, &str)], children: Vec<Node>) -> Node {
    Node::Element {
        name: name.into(),
        attributes: attributes
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect(),
        children,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Face {
    pub(super) file: &'static str,
    pub(super) digest: &'static str,
    pub(super) family: &'static str,
    pub(super) weight: u16,
    pub(super) italic: bool,
    pub(super) notice: &'static str,
}
impl Face {
    pub(super) fn is_math(&self) -> bool {
        self.file == MATH.file
    }
}

const REGULAR: Face = Face {
    file: "texgyrepagella-regular.otf",
    digest: "44e64260716d8f2bbe412baa1ee99b7c995190ac4573177c24def0b9200438c7",
    family: "Pagella",
    weight: 400,
    italic: false,
    notice: include_str!("../../../../licenses/fonts/notices/texgyrepagella-regular.otf.txt"),
};
const ITALIC: Face = Face {
    file: "texgyrepagella-italic.otf",
    digest: "069bb27f48eb98a741715227fc6e4b7baf3639c29fc13925f70d1ed8884ac29a",
    family: "Pagella",
    weight: 400,
    italic: true,
    notice: include_str!("../../../../licenses/fonts/notices/texgyrepagella-italic.otf.txt"),
};
const BOLD: Face = Face {
    file: "texgyrepagella-bold.otf",
    digest: "dd4f9b69f0b24f1fb9be8634abf1fce2009e5c68a30842a3e9f5d6e535900abd",
    family: "Pagella",
    weight: 700,
    italic: false,
    notice: include_str!("../../../../licenses/fonts/notices/texgyrepagella-bold.otf.txt"),
};
const BOLD_ITALIC: Face = Face {
    file: "texgyrepagella-bolditalic.otf",
    digest: "556fd64655a92bd9f5485ae2c03f7b9cdaf745a27a91d7edb3c3abde997206d2",
    family: "Pagella",
    weight: 700,
    italic: true,
    notice: include_str!("../../../../licenses/fonts/notices/texgyrepagella-bolditalic.otf.txt"),
};
const MONO: Face = Face {
    file: "Inconsolatazi4-Regular.otf",
    digest: "fa4d0728e461e228e4c3b706cc0836f72cb146852a757127c92647d8c405b638",
    family: "Inconsolata",
    weight: 400,
    italic: false,
    notice: include_str!("../../../../licenses/fonts/notices/Inconsolatazi4-Regular.otf.txt"),
};
const MATH: Face = Face {
    file: "texgyrepagella-math.otf",
    digest: "1f9e010f60e947d0e925910009b2ea85ad54edc7cefb106f8cdefb9ffd1d5f2f",
    family: "Pagella Math",
    weight: 400,
    italic: false,
    notice: include_str!("../../../../licenses/fonts/notices/texgyrepagella-math.otf.txt"),
};

#[derive(Clone)]
pub(super) struct MathRun {
    pub(super) block: usize,
    pub(super) run: usize,
    pub(super) source: String,
    pub(super) node: Node,
}
pub(super) const EQUATION_RUN_BASE: usize = 1_000_000;

pub(super) fn equation_css(plan: &DocumentPlan) -> String {
    let mut css = EQUATION_LAYOUT_CSS.to_owned();
    if plan.blocks.iter().enumerate().any(|(index, block)| {
        !plan
            .screen
            .as_ref()
            .is_some_and(|screen| screen.html_gaps.contains_key(&index))
            && block_equations(block).any(super::equation::requires_display_css)
    }) {
        css.push_str(DISPLAY_CANDIDATE_CSS);
    }
    css
}

pub(super) fn has_visible_equation(plan: &DocumentPlan) -> bool {
    plan.blocks.iter().enumerate().any(|(index, block)| {
        !plan
            .screen
            .as_ref()
            .is_some_and(|screen| screen.html_gaps.contains_key(&index))
            && block_equations(block).next().is_some()
    })
}

pub(super) fn block_equations(
    block: &Block,
) -> impl Iterator<Item = &super::equation::EquationPlan> {
    let top = block.plain.iter().filter_map(|plain| match plain {
        super::plan::PlainBlock::Equation(eq) => Some(eq.as_ref()),
        _ => None,
    });
    let nested = block.container_children().filter_map(|child| match child {
        super::equation::ResultChildPlan::Equation(eq) => Some(eq),
        super::equation::ResultChildPlan::Use { .. }
        | super::equation::ResultChildPlan::Paragraph(_) => None,
    });
    top.chain(nested)
}

pub(super) struct Fonts(pub(super) Vec<(Face, Vec<u8>)>);

fn font_failure(plan: &DocumentPlan, file: &str) -> DocumentError {
    failure(
        RuleId::M055,
        AssemblyStage::Emission,
        AssemblySite::Source(plan.coverage.site.clone()),
        AssemblyFault::UnknownToken {
            value: file.into(),
            expected: vec!["pinned embedded font face".into()],
        },
    )
}
fn math_failure(site: &UnitSite, value: &str, expected: &str) -> DocumentError {
    failure(
        RuleId::M055,
        AssemblyStage::Emission,
        AssemblySite::Source(site.clone()),
        AssemblyFault::UnknownToken {
            value: value.into(),
            expected: vec![expected.into()],
        },
    )
}

pub(super) fn uses_box_style(plan: &DocumentPlan) -> bool {
    plan.blocks.iter().any(|block| {
        let boxed = |runs: &[Inline]| {
            runs.iter()
                .any(|run| matches!(run, Inline::Math { markdown, .. } if markdown == r"\boxed{x}"))
        };
        boxed(&block.runs)
            || block_equations(block).any(|eq| {
                eq.inline_runs().iter().any(
                    |run| matches!(run, Inline::Math { markdown, .. } if markdown == r"\boxed{x}"),
                )
            })
    })
}

fn admitted_math(source: &str, latex: &str) -> bool {
    matches!(
        source,
        "({\\underbrace{{c}_{1}}_{\\text{pending}}}={\\frac{1}{3}})" | "{c}_{1}"
    ) || (source == "S" && latex == "\\comovfield{}")
        || html_recovery::candidate_inline_source(
            source,
            html_recovery::CandidateMathParent::Paragraph,
        )
}

pub(super) fn checked_math_fragment(
    fragment: &Node,
    source: &str,
    site: &UnitSite,
) -> Result<Node, DocumentError> {
    html_recovery::math_profile(fragment, source)
        .ok_or_else(|| math_failure(site, source, "bounded exact-source MathML profile"))
}

pub(super) fn candidate_realizable(
    runs: &[Inline],
    parent: html_recovery::CandidateMathParent,
) -> bool {
    runs.iter().all(|run| match run {
        Inline::Text(_) => true,
        Inline::Math {
            markdown, latex, ..
        } => {
            (matches!(parent, html_recovery::CandidateMathParent::ResultBody)
                && latex.starts_with(r"\quoted{")
                && html_recovery::quoted_screen(markdown))
                || html_recovery::candidate_inline_source(markdown, parent)
        }
        _ => false,
    })
}

#[test]
fn corpus_math_in_unobserved_children_refuses_before_emission() {
    let site = super::input::site("units/corpus/fixture.toml")
        .child("paragraph")
        .child("runs")
        .child("0");
    let runs = [Inline::Math {
        markdown: "i".into(),
        latex: "i".into(),
        pending: Vec::new(),
        definition_site: site.child("source"),
        key: "operand".into(),
        site,
    }];
    assert!(matches!(
        &runs[0],
        Inline::Math { site, markdown, .. } if super::plan::corpus_math(site, markdown)
    ));
    for parent in [
        html_recovery::CandidateMathParent::ResultBody,
        html_recovery::CandidateMathParent::ListItem,
    ] {
        let mut prepared = Vec::new();
        assert!(prepare_candidate_inline_runs(&mut prepared, 1, &runs, parent, None).is_err());
        assert!(prepared.is_empty());
    }
}

fn prepare_candidate_inline_runs(
    prepared: &mut Vec<MathRun>,
    block: usize,
    runs: &[Inline],
    parent: html_recovery::CandidateMathParent,
    notation: Option<&RenderableNotation<'_, '_, '_>>,
) -> Result<(), DocumentError> {
    if !candidate_realizable(runs, parent) {
        let mut ordered = Vec::new();
        super::plan::flatten_runs(runs, &mut ordered);
        for run in ordered {
            if let Inline::Math { site, markdown, .. } = run {
                return Err(math_failure(
                    site,
                    markdown,
                    "observed child mathematics parent",
                ));
            }
        }
        return Ok(());
    }
    for (run, item) in runs.iter().enumerate() {
        let Inline::Math { markdown, site, .. } = item else {
            continue;
        };
        let adapter =
            notation.ok_or_else(|| math_failure(site, markdown, "prepared notation adapter"))?;
        let returned = adapter
            .mathml_inline(markdown)
            .map_err(|error| {
                math_failure(site, &format!("{error:?}"), "pinned strict MathML adapter")
            })?
            .map_err(|error| math_failure(site, &error, "strict MathML expression"))?;
        let fragment = html_recovery::library_fragment(&returned)
            .ok_or_else(|| math_failure(site, markdown, "bounded MathML fragment"))?;
        let node = html_recovery::candidate_inline_math(&fragment, markdown, parent)
            .ok_or_else(|| math_failure(site, markdown, "bounded parent MathML profile"))?;
        prepared.push(MathRun {
            block,
            run,
            source: markdown.clone(),
            node,
        });
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // Checked display and equation preparation share one ordered pass.
pub(super) fn prepare_math(
    plan: &DocumentPlan,
    notation: Option<&RenderableNotation<'_, '_, '_>>,
) -> Result<Vec<MathRun>, DocumentError> {
    let mut prepared = Vec::new();
    for (block, section) in plan.blocks.iter().enumerate() {
        let visible = !plan
            .screen
            .as_ref()
            .is_some_and(|screen| screen.html_gaps.contains_key(&block));
        if block > 0 && visible {
            if section.depth.is_some() {
                prepare_candidate_inline_runs(
                    &mut prepared,
                    block,
                    &section.runs,
                    html_recovery::CandidateMathParent::Heading,
                    notation,
                )?;
            }
            if let Some(result) = &section.result {
                for child in &result.children {
                    if let super::equation::ResultChildPlan::Use { runs, .. }
                    | super::equation::ResultChildPlan::Paragraph(runs) = child
                    {
                        prepare_candidate_inline_runs(
                            &mut prepared,
                            block,
                            runs,
                            html_recovery::CandidateMathParent::ResultBody,
                            notation,
                        )?;
                    }
                }
            }
            if let Some(super::plan::PlainBlock::SeriesList { items }) = &section.plain {
                for child in items.iter().flat_map(|item| &item.children) {
                    if let super::equation::ResultChildPlan::Paragraph(runs) = child {
                        prepare_candidate_inline_runs(
                            &mut prepared,
                            block,
                            runs,
                            html_recovery::CandidateMathParent::ListItem,
                            notation,
                        )?;
                    }
                }
            }
            if let Some(super::plan::PlainBlock::Itemize { items }) = &section.plain {
                for item in items.iter().flatten() {
                    prepare_candidate_inline_runs(
                        &mut prepared,
                        block,
                        item,
                        html_recovery::CandidateMathParent::ListItem,
                        notation,
                    )?;
                }
            }
        }
        if !plan
            .screen
            .as_ref()
            .is_some_and(|screen| screen.html_gaps.contains_key(&block))
        {
            let mut run_index = EQUATION_RUN_BASE;
            for equation in block_equations(section) {
                for item in equation.inline_runs() {
                    let Inline::Math {
                        markdown: source,
                        site,
                        ..
                    } = item
                    else {
                        unreachable!("planned equation leaf")
                    };
                    let adapter = notation
                        .ok_or_else(|| math_failure(site, source, "prepared notation adapter"))?;
                    let returned = adapter
                        .mathml_inline(source)
                        .map_err(|error| {
                            math_failure(
                                site,
                                &format!("{error:?}"),
                                "pinned strict MathML adapter",
                            )
                        })?
                        .map_err(|error| math_failure(site, &error, "strict MathML expression"))?;
                    let fragment = html_recovery::library_fragment(&returned)
                        .ok_or_else(|| math_failure(site, source, "bounded MathML fragment"))?;
                    let node = if super::equation::scoped_display(equation) {
                        html_recovery::equation_math_fragment(&fragment, source)
                    } else {
                        html_recovery::admitted_display_equation_math(&fragment, source)
                    }
                    .ok_or_else(|| {
                        math_failure(site, source, "exact prepared MathML annotation")
                    })?;
                    prepared.push(MathRun {
                        block,
                        run: run_index,
                        source: source.clone(),
                        node,
                    });
                    run_index += 1;
                }
            }
        }
        if !(section.paragraph || section.equation)
            || plan
                .screen
                .as_ref()
                .is_some_and(|screen| screen.html_gaps.contains_key(&block))
        {
            continue;
        }
        if section.equation {
            let (source, _) = section
                .equation_pair()
                .expect("checked equation shape before HTML emission");
            let Inline::Math { site, .. } = &section.runs[0] else {
                unreachable!("checked equation pair begins with mathematics")
            };
            if !realizable_equation(section) {
                return Err(math_failure(
                    site,
                    source,
                    "observed complete display profile",
                ));
            }
            let adapter =
                notation.ok_or_else(|| math_failure(site, source, "prepared notation adapter"))?;
            let returned = adapter
                .mathml_display(&format!("{source}."))
                .map_err(|error| {
                    math_failure(site, &format!("{error:?}"), "pinned strict MathML adapter")
                })?
                .map_err(|error| math_failure(site, &error, "strict MathML display expression"))?;
            let fragment = html_recovery::library_fragment(&returned)
                .ok_or_else(|| math_failure(site, source, "bounded MathML display fragment"))?;
            let node = html_recovery::display_math_profile(&fragment, source)
                .ok_or_else(|| math_failure(site, source, "observed complete display profile"))?;
            prepared.push(MathRun {
                block,
                run: 0,
                source: source.into(),
                node,
            });
            continue;
        }
        let mut ordered = Vec::new();
        super::plan::flatten_runs(&section.runs, &mut ordered);
        for (run, item) in ordered.into_iter().enumerate() {
            let Inline::Math {
                markdown: source,
                latex,
                site,
                ..
            } = item
            else {
                continue;
            };
            let semantic = super::plan::semantic_math(site, source);
            let observed = super::plan::corpus_math(site, source);
            if !admitted_math(source, latex) && !semantic && !observed {
                return Err(math_failure(site, source, "realizable mathematical source"));
            }
            let adapter =
                notation.ok_or_else(|| math_failure(site, source, "prepared notation adapter"))?;
            let returned = adapter
                .mathml_inline(source)
                .map_err(|error| {
                    math_failure(site, &format!("{error:?}"), "pinned strict MathML adapter")
                })?
                .map_err(|error| math_failure(site, &error, "strict MathML expression"))?;
            let fragment = html_recovery::library_fragment(&returned)
                .ok_or_else(|| math_failure(site, source, "bounded MathML fragment"))?;
            let node = if observed {
                html_recovery::pilot_math(&fragment, source)
                    .ok_or_else(|| math_failure(site, source, "observed inline presentation"))?
            } else if semantic && let Some(node) = html_recovery::semantic_math(&fragment, source) {
                node
            } else {
                checked_math_fragment(&fragment, source, site)?
            };
            prepared.push(MathRun {
                block,
                run,
                source: source.clone(),
                node,
            });
        }
    }
    Ok(prepared)
}

fn need_faces(plan: &DocumentPlan) -> Vec<Face> {
    fn visit(runs: &[Inline], bold: bool, italic: bool, selected: &mut BTreeSet<&'static str>) {
        for run in runs {
            match run {
                Inline::Styled { kind, children, .. } => {
                    let (b, i) = match kind {
                        StyleKind::Emphasis | StyleKind::Explanation => (bold, true),
                        StyleKind::Strong => (true, italic),
                        StyleKind::Gloss
                        | StyleKind::GradeWord
                        | StyleKind::RegisterName
                        | StyleKind::Quoted
                        | StyleKind::Smallcaps => (bold, italic),
                        StyleKind::Regular => (false, false),
                    };
                    selected.insert(match (b, i) {
                        (false, false) => REGULAR.file,
                        (false, true) => ITALIC.file,
                        (true, false) => BOLD.file,
                        (true, true) => BOLD_ITALIC.file,
                    });
                    visit(children, b, i, selected);
                }
                Inline::Mention { .. } => {
                    selected.insert(MONO.file);
                }
                Inline::Math { .. } => {
                    selected.insert(MATH.file);
                }
                _ => {}
            }
        }
    }
    let mut selected = BTreeSet::from([REGULAR.file, BOLD.file]);
    if plan.screen.as_ref().is_some_and(|screen| {
        plan.blocks.iter().enumerate().any(|(index, block)| {
            !block.paragraph
                && !block.equation
                && block.depth.is_none()
                && !screen.html_gaps.contains_key(&index)
        })
    }) {
        selected.insert(ITALIC.file);
    }
    visit(&plan.coverage.runs, false, false, &mut selected);
    for runs in &plan.coverage.audit {
        visit(runs, false, false, &mut selected);
    }
    for (index, block) in plan.blocks.iter().enumerate() {
        if plan
            .screen
            .as_ref()
            .is_some_and(|screen| screen.html_gaps.contains_key(&index))
        {
            continue;
        }
        if block_equations(block).next().is_some() {
            selected.insert(MATH.file);
        }
        visit(
            &block.runs,
            block.depth.is_some(),
            !block.paragraph && block.depth.is_none(),
            &mut selected,
        );
    }
    [REGULAR, ITALIC, BOLD, BOLD_ITALIC, MONO, MATH]
        .into_iter()
        .filter(|face| selected.contains(face.file))
        .collect()
}

pub(super) fn load_fonts(
    plan: &DocumentPlan,
    support: &NativeSupport,
) -> Result<Fonts, DocumentError> {
    let mut fonts = Vec::new();
    for face in need_faces(plan) {
        let path = support.directory().join("bundle").join(face.file);
        let fault = || {
            if face.is_math() {
                let site = plan
                    .blocks
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| {
                        !plan
                            .screen
                            .as_ref()
                            .is_some_and(|screen| screen.html_gaps.contains_key(index))
                    })
                    .flat_map(|(_, block)| &block.runs)
                    .find_map(|run| {
                        if let Inline::Math { site, .. } = run {
                            Some(site)
                        } else {
                            None
                        }
                    })
                    .or_else(|| {
                        plan.blocks
                            .iter()
                            .flat_map(block_equations)
                            .flat_map(super::equation::EquationPlan::inline_runs)
                            .find_map(|run| match run {
                                Inline::Math { site, .. } => Some(site),
                                _ => None,
                            })
                    })
                    .expect("math face requires a math run");
                math_failure(site, face.file, "pinned embedded mathematics face")
            } else {
                font_failure(plan, face.file)
            }
        };
        let bytes = fs::read(path).map_err(|_| fault())?;
        let mut digest = String::new();
        for byte in Sha256::digest(&bytes) {
            write!(digest, "{byte:02x}").expect("string write");
        }
        if digest != face.digest {
            return Err(fault());
        }
        fonts.push((face, bytes));
    }
    Ok(Fonts(fonts))
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let value = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (index, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            result.push(if index < chunk.len() + 1 {
                char::from(ALPHABET[((value >> shift) & 63) as usize])
            } else {
                '='
            });
        }
    }
    result
}

fn css(plan: &DocumentPlan, fonts: &Fonts) -> String {
    let mut result = String::new();
    for (face, bytes) in &fonts.0 {
        writeln!(
            result,
            "@font-face{{font-family:'{}';src:url(data:font/otf;base64,{});font-weight:{};font-style:{}}}",
            face.family,
            base64(bytes),
            face.weight,
            if face.italic { "italic" } else { "normal" }
        )
        .expect("string write");
    }
    result.push_str("body{font-family:'Pagella',serif;max-width:46rem;margin:auto;padding:0 1rem;line-height:1.5}h1{font-weight:700}a:focus-visible,summary:focus-visible{outline:3px solid #a34500;outline-offset:3px}.refrain{text-align:center;font-style:italic}.attribution{text-align:right;font-size:smaller}.gap{color:#444}");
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
        result.push_str(".sc{font-variant:small-caps}");
    }
    if plan.blocks.iter().any(|block| block.econ.is_some()) {
        result.push_str(
            ".econ{background:#f7f6f3;padding:1rem;margin:1rem 0}.econ footer{text-align:right}",
        );
    }
    result.push_str(
        ".licenses pre{white-space:pre-wrap;overflow-wrap:anywhere;font-family:'Pagella',serif}\n",
    );
    if fonts.0.iter().any(|(face, _)| face.file == MONO.file) {
        result.push_str(
            "code{font-family:'Inconsolata',monospace;font-weight:400;font-style:normal}\n",
        );
    }
    if fonts.0.iter().any(|(face, _)| face.is_math()) {
        result.push_str("math{font-family:'Pagella Math';font-weight:400;font-style:normal}math mtext{font-family:'Pagella',serif}\n");
        if uses_box_style(plan) {
            result.push_str(CANDIDATE_INLINE_CSS);
            result.push('\n');
        }
    }
    if plan.blocks.iter().any(realizable_equation) {
        result.push_str(".equation{max-width:100%;min-width:0;overflow-x:auto}.equation:focus-visible{outline:3px solid #a34500;outline-offset:3px}\n");
    }
    if has_visible_equation(plan) {
        result.push_str(&equation_css(plan));
        result.push('\n');
    }
    if has_visible_table(plan) {
        result.push_str(TABLE_LAYOUT_CSS);
        result.push('\n');
    }
    result
}

pub(super) const TABLE_REGION: &[(&str, &str)] = &[
    ("class", "table-scroll"),
    ("tabindex", "0"),
    ("aria-label", "Scrollable table"),
];
pub(super) const TABLE_LAYOUT_CSS: &str = ".table-scroll{max-width:100%;overflow-x:auto;margin:1rem 0}.table-scroll table{border-collapse:collapse;width:100%}.table-scroll th,.table-scroll td{padding:.5em;vertical-align:top;text-align:left;min-width:6em}.table-scroll tr{border-bottom:1px solid #bbb}.table-scroll th[colspan]{text-align:center}.table-scroll caption{font-weight:700;text-align:left}.table-scroll:focus-visible{outline:3px solid #a34500}";

pub(super) fn has_visible_table(plan: &DocumentPlan) -> bool {
    plan.blocks.iter().enumerate().any(|(index, block)| {
        matches!(&block.plain, Some(super::plan::PlainBlock::Table(grid)) if grid.screen_admitted())
            && !plan
                .screen
                .as_ref()
                .is_some_and(|screen| screen.html_gaps.contains_key(&index))
    })
}

fn licence_nodes(fonts: &Fonts) -> Vec<Node> {
    const GUST: &str = include_str!("../../../../licenses/fonts/GUST-FONT-LICENSE.txt");
    const LPPL: &str = include_str!("../../../../licenses/fonts/LPPL-1.3c.txt");
    const README: &str = include_str!("../../../../licenses/fonts/README-TeX-Gyre-Pagella.txt");
    const MANIFEST: &str = include_str!("../../../../licenses/fonts/MANIFEST-TeX-Gyre-Pagella.txt");
    const OFL: &str = include_str!("../../../../licenses/fonts/OFL-1.1.txt");
    const INCONSOLATA_OFL: &str = include_str!("../../../../licenses/fonts/OFL-Inconsolata.txt");
    const APACHE: &str = include_str!("../../../../licenses/fonts/Apache-2.0.txt");
    const INCONSOLATA_README: &str =
        include_str!("../../../../licenses/fonts/README-Inconsolata.txt");
    const MATH_README: &str = include_str!("../../../../licenses/fonts/README-TeX-Gyre-Math.txt");
    const PAGELLA_MATH_README: &str =
        include_str!("../../../../licenses/fonts/README-TeX-Gyre-Pagella-Math.txt");
    let mut files = vec![
        ("GUST-FONT-LICENSE.txt", GUST),
        ("LPPL-1.3c.txt", LPPL),
        ("README-TeX-Gyre-Pagella.txt", README),
        ("MANIFEST-TeX-Gyre-Pagella.txt", MANIFEST),
    ];
    if fonts.0.iter().any(|(face, _)| face.file == MONO.file) {
        files.extend([
            ("OFL-1.1.txt", OFL),
            ("OFL-Inconsolata.txt", INCONSOLATA_OFL),
            ("Apache-2.0.txt", APACHE),
            ("README-Inconsolata.txt", INCONSOLATA_README),
        ]);
    }
    if fonts.0.iter().any(|(face, _)| face.is_math()) {
        files.extend([
            ("README-TeX-Gyre-Math.txt", MATH_README),
            ("README-TeX-Gyre-Pagella-Math.txt", PAGELLA_MATH_README),
        ]);
    }
    files.extend(fonts.0.iter().map(|(face, _)| (face.file, face.notice)));
    files
        .into_iter()
        .map(|(file, content)| {
            element(
                "pre",
                &[("data-file", file)],
                vec![Node::Text(content.into())],
            )
        })
        .collect()
}

#[derive(Clone, Copy)]
pub(super) enum Destination<'a> {
    Artifact(&'a DocumentPlan),
    Quotation(&'a super::plan::ScreenQuotation),
    Virtue {
        owner: &'a str,
        language: &'a str,
        fragment: &'a str,
    },
}

pub(super) fn destination(value: Destination<'_>) -> String {
    match value {
        Destination::Artifact(plan) => {
            format!(
                "generated/documents/{}/{}.html",
                plan.document, plan.language
            )
        }
        Destination::Quotation(quotation) => format!(
            "../{}/{}.html#{}",
            quotation.owner_document, quotation.language, quotation.fragment
        ),
        Destination::Virtue {
            owner,
            language,
            fragment,
        } => {
            format!("../{owner}/{language}.html#{fragment}")
        }
    }
}

pub(super) fn inline(runs: &[Inline], prepared: &[MathRun], block: usize) -> Vec<Node> {
    inline_at(runs, prepared, block, &mut 0)
}

#[allow(clippy::too_many_lines)] // Each checked inline kind retains its own emitted node shape.
fn inline_at(
    runs: &[Inline],
    prepared: &[MathRun],
    block: usize,
    position: &mut usize,
) -> Vec<Node> {
    let mut nodes = Vec::new();
    for run in runs {
        let run_index = *position;
        *position += 1;
        nodes.push(match run {
            Inline::Text(text) => Node::Text(text.clone()),
            Inline::Tag { handle, .. } => Node::Text(handle.clone()),
            Inline::PaperTag {
                value,
                mint: Some(_),
                star: true,
                ..
            } => {
                let anchor = super::plan::invisible_handle_anchor(&value.key);
                element("a", &[("id", &anchor)], vec![])
            }
            Inline::PaperTag { value, .. } => Node::Text(value.spelling.clone()),
            Inline::DocumentaryPaperTag { value, .. } => Node::Text(value.spelling.clone()),
            Inline::Citation { identity, .. } => Node::Text(identity.handle.clone()),
            Inline::Mention { text, .. } => element("code", &[], vec![Node::Text(text.clone())]),
            Inline::Styled { kind, children, .. } => {
                let name = match kind {
                    StyleKind::Emphasis => "em",
                    StyleKind::Strong => "strong",
                    StyleKind::Explanation => "small",
                    StyleKind::Gloss
                    | StyleKind::Quoted
                    | StyleKind::GradeWord
                    | StyleKind::RegisterName
                    | StyleKind::Smallcaps
                    | StyleKind::Regular => "span",
                };
                let attrs = match kind {
                    StyleKind::Gloss => vec![("class", "gloss")],
                    StyleKind::Quoted => vec![("class", "quoted")],
                    StyleKind::GradeWord | StyleKind::RegisterName => vec![("class", "sc")],
                    StyleKind::Smallcaps => vec![("style", "font-variant:small-caps")],
                    StyleKind::Regular => {
                        vec![("style", "font-weight:normal;font-style:normal")]
                    }
                    _ => vec![],
                };
                if *kind == StyleKind::Explanation {
                    let mut body = vec![Node::Text("(".into())];
                    for child in children {
                        let content =
                            inline_at(std::slice::from_ref(child), prepared, block, position);
                        if matches!(child, Inline::Math { .. }) {
                            body.extend(content);
                        } else {
                            body.push(element("em", &[], content));
                        }
                    }
                    body.push(Node::Text(")".into()));
                    element(name, &attrs, body)
                } else {
                    element(name, &attrs, inline_at(children, prepared, block, position))
                }
            }
            Inline::Math { markdown, .. } => {
                let Some(item) = prepared.iter().find(|item| {
                    item.block == block && item.run == run_index && item.source == *markdown
                }) else {
                    // Independent recovery refuses the missing occurrence before export.
                    return Vec::new();
                };
                item.node.clone()
            }
            Inline::BibliographyCitation { kind, entries, .. } => {
                let parenthetical = *kind == ftoo_manifest::BibliographyCitationKind::Parenthetical;
                let mut children = Vec::new();
                if parenthetical {
                    children.push(Node::Text("(".into()));
                }
                for (index, entry) in entries.iter().enumerate() {
                    if index != 0 {
                        children.push(Node::Text("; ".into()));
                    }
                    let href = format!("#{}", entry.anchor);
                    children.push(element(
                        "a",
                        &[("href", &href)],
                        vec![Node::Text(super::bibliography::screen_citation_piece(
                            *kind, entry,
                        ))],
                    ));
                }
                if parenthetical {
                    children.push(Node::Text(")".into()));
                }
                element(
                    "span",
                    &[(
                        "data-kind",
                        if parenthetical {
                            "parenthetical"
                        } else {
                            "textual"
                        },
                    )],
                    children,
                )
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
                let href = destination(Destination::Virtue {
                    owner,
                    language,
                    fragment,
                });
                let visible = if matches!(command.as_str(), "\\see" | "\\psee") {
                    format!("→ {locator}")
                } else {
                    locator.clone()
                };
                element("a", &[("href", &href)], vec![Node::Text(visible)])
            }
            Inline::See { .. } => unreachable!("unrealizable block withheld before emission"),
            Inline::Virtue {
                first_use: true,
                word,
                fragment,
                ..
            } => element(
                "a",
                &[("id", fragment)],
                vec![element("strong", &[], vec![Node::Text(word.clone())])],
            ),
            Inline::Virtue {
                word,
                owner,
                language,
                fragment,
                ..
            } => {
                let href = destination(Destination::Virtue {
                    owner,
                    language,
                    fragment,
                });
                element(
                    "a",
                    &[("href", &href)],
                    vec![element(
                        "strong",
                        &[],
                        vec![element("em", &[], vec![Node::Text(word.clone())])],
                    )],
                )
            }
        });
    }
    nodes
}

pub(super) fn realizable(runs: &[Inline], math_allowed: bool) -> bool {
    unrealizable_kinds(runs, math_allowed).is_empty()
}

pub(super) fn realizable_equation(block: &Block) -> bool {
    block.unit == "eq:explainer:overlap-flow"
        && block
            .equation_pair()
            .is_some_and(|(source, _)| html_recovery::admitted_flow_source(source))
}

pub(super) fn unrealizable_kinds(runs: &[Inline], math_allowed: bool) -> BTreeSet<&'static str> {
    let mut kinds = BTreeSet::new();
    for run in runs {
        match run {
            Inline::Styled { kind, children, .. } => {
                if *kind == StyleKind::Explanation
                    && children
                        .iter()
                        .any(|run| matches!(run, Inline::Styled { .. }))
                {
                    kinds.insert("nested style");
                }
                kinds.extend(unrealizable_kinds(children, false));
            }
            Inline::Math {
                markdown,
                latex,
                site,
                ..
            } if (!math_allowed || !admitted_math(markdown, latex))
                && !super::plan::semantic_math(site, markdown)
                && !super::plan::corpus_math(site, markdown) =>
            {
                kinds.insert("mathematics");
            }
            Inline::See {
                source_command: None,
                ..
            } => {
                // HTML needs a checked reference link emitter and recovery for its destination.
                kinds.insert("see-reference");
            }
            Inline::See { .. }
            | Inline::BibliographyCitation { .. }
            | Inline::Math { .. }
            | Inline::Text(_)
            | Inline::Tag { .. }
            | Inline::PaperTag { .. }
            | Inline::DocumentaryPaperTag { .. }
            | Inline::Citation { .. }
            | Inline::Virtue { .. }
            | Inline::Mention { .. } => {}
        }
    }
    kinds
}

fn bibliography_end_matter(plan: &DocumentPlan) -> Result<(), DocumentError> {
    fn first_bibliography_citation(runs: &[Inline]) -> Option<&UnitSite> {
        runs.iter().find_map(|run| match run {
            Inline::BibliographyCitation { site, .. } => Some(site),
            Inline::Styled { children, .. } => first_bibliography_citation(children),
            _ => None,
        })
    }
    let screen = plan.screen.as_ref().expect("screen checked above");
    let cited = plan
        .blocks
        .iter()
        .find_map(|block| first_bibliography_citation(&block.runs));
    if !screen
        .end_matter
        .iter()
        .any(|section| matches!(section, super::plan::ScreenEndMatter::References(_)))
        && let Some(site) = cited
    {
        return Err(failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(site.clone()),
            AssemblyFault::UnknownToken {
                value: plan.document.clone(),
                expected: vec!["HTML References section for bibliography citations".into()],
            },
        ));
    }
    let derived = super::bibliography::entries(plan);
    let references = screen
        .end_matter
        .iter()
        .filter_map(|section| match section {
            super::plan::ScreenEndMatter::Unavailable(_) => None,
            super::plan::ScreenEndMatter::References(entries) => Some(entries),
        })
        .collect::<Vec<_>>();
    let index_match = match screen.end_matter.first() {
        Some(super::plan::ScreenEndMatter::Unavailable(entries)) => {
            !screen.index.is_empty() && *entries == screen.index
        }
        _ => screen.index.is_empty(),
    };
    let entries_match = (match references.as_slice() {
        [] => derived.is_empty(),
        [entries] => **entries == derived,
        _ => false,
    }) && index_match
        && screen.end_matter.len() == references.len() + usize::from(!screen.index.is_empty());
    if !entries_match {
        return Err(failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(cited.unwrap_or(&plan.coverage.site).clone()),
            AssemblyFault::UnknownToken {
                value: plan.document.clone(),
                expected: vec![
                    "HTML bibliography end-matter entries derived from citations".into(),
                ],
            },
        ));
    }
    Ok(())
}

#[allow(clippy::too_many_lines)] // One ordered refusal pass preserves the first located source fault.
pub(super) fn prose_only(plan: &DocumentPlan) -> Result<(), DocumentError> {
    fn first_math(runs: &[Inline]) -> Option<&UnitSite> {
        runs.iter().find_map(|run| match run {
            Inline::Math { site, .. } => Some(site),
            Inline::Styled { children, .. } => first_math(children),
            _ => None,
        })
    }
    fn first_unrealizable(runs: &[Inline]) -> Option<&UnitSite> {
        runs.iter().find_map(|run| match run {
            Inline::Styled { children, .. } => first_unrealizable(children),
            Inline::Math { site, .. }
            | Inline::BibliographyCitation { site, .. }
            | Inline::See { site, .. }
            | Inline::Virtue { site, .. } => Some(site),
            _ => None,
        })
    }
    fn first_heading_fault(runs: &[Inline]) -> Option<&UnitSite> {
        runs.iter().find_map(|run| match run {
            Inline::Tag { site, .. }
            | Inline::PaperTag { site, .. }
            | Inline::Citation { site, .. }
            | Inline::BibliographyCitation { site, .. }
            | Inline::Math { site, .. }
            | Inline::See { site, .. }
            | Inline::Virtue { site, .. } => Some(site),
            Inline::Styled { children, .. } => first_heading_fault(children),
            _ => None,
        })
    }
    let refused = plan
        .screen
        .is_none()
        .then_some(&plan.coverage.site)
        .or_else(|| first_unrealizable(&plan.coverage.runs))
        .or_else(|| (!realizable(&plan.coverage.runs, false)).then_some(&plan.coverage.site))
        .or_else(|| {
            plan.coverage
                .audit
                .iter()
                .find_map(|runs| first_unrealizable(runs))
        })
        .or_else(|| {
            plan.coverage
                .audit
                .iter()
                .any(|runs| !realizable(runs, false))
                .then_some(&plan.coverage.site)
        })
        .or_else(|| {
            plan.blocks.first().and_then(|block| {
                first_heading_fault(&block.runs)
                    .or_else(|| (!realizable(&block.runs, false)).then_some(&block.site))
            })
        })
        .or_else(|| {
            plan.blocks.iter().find_map(|block| {
                if !block.displays.is_empty() {
                    return first_math(&block.runs).or(Some(&block.site));
                }
                None
            })
        })
        .or_else(|| {
            plan.blocks
                .iter()
                .enumerate()
                .skip(1)
                .find_map(|(index, block)| {
                    (plan
                        .screen
                        .as_ref()
                        .is_some_and(|screen| screen.html_gaps.contains_key(&index))
                        == if let Some(super::plan::PlainBlock::Table(table)) = &block.plain {
                            table.screen_admitted()
                        } else if let Some(super::plan::PlainBlock::Equation(eq)) = &block.plain {
                            !super::equation::scoped_display(eq)
                                && super::equation::html_admitted(
                                    eq,
                                    super::equation::DisplayParent::TopLevel,
                                )
                        } else if block.equation {
                            realizable_equation(block)
                        } else if let Some(result) = &block.result {
                            result.children.iter().all(|child| match child {
                                super::equation::ResultChildPlan::Use { runs, .. }
                                | super::equation::ResultChildPlan::Paragraph(runs) => {
                                    realizable(runs, false)
                                        || candidate_realizable(
                                            runs,
                                            html_recovery::CandidateMathParent::ResultBody,
                                        )
                                }
                                super::equation::ResultChildPlan::Equation(eq) => {
                                    result.admits_display(eq)
                                        && super::equation::html_admitted(
                                            eq,
                                            result.equation_parent(),
                                        )
                                }
                            })
                        } else if block.depth.is_some() {
                            realizable(&block.runs, false)
                                || candidate_realizable(
                                    &block.runs,
                                    html_recovery::CandidateMathParent::Heading,
                                )
                        } else {
                            realizable(&block.runs, block.paragraph)
                        })
                    .then_some(&block.site)
                })
        });
    if let Some(site) = refused {
        return Err(failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(site.clone()),
            AssemblyFault::UnknownToken {
                value: plan.document.clone(),
                expected: vec!["checked HTML block realization and notice inventory".into()],
            },
        ));
    }
    bibliography_end_matter(plan)
}

pub(super) fn plain(runs: &[Inline]) -> String {
    let mut result = String::new();
    for run in runs {
        match run {
            Inline::Text(value) | Inline::Mention { text: value, .. } => result.push_str(value),
            Inline::Tag { handle, .. } => result.push_str(handle),
            Inline::PaperTag { value, .. } => result.push_str(&value.spelling),
            Inline::DocumentaryPaperTag { value, .. } => result.push_str(&value.spelling),
            Inline::Citation { identity, .. } => result.push_str(&identity.handle),
            Inline::Styled { children, .. } => result.push_str(&plain(children)),
            Inline::Math { .. }
            | Inline::BibliographyCitation { .. }
            | Inline::See { .. }
            | Inline::Virtue { .. } => {
                unreachable!("unrealizable heading refused before title")
            }
        }
    }
    result
}

fn labels(language: &str) -> Option<(&'static str, &'static str)> {
    (language == "en").then_some(("Contents", "Font licences"))
}

pub(super) fn check_destinations(
    plan: &DocumentPlan,
    plans: &[DocumentPlan],
    selected: &BTreeMap<String, Vec<DocumentOutput>>,
) -> Result<(), DocumentError> {
    if let Some((refrain, quotation)) = plan.screen.iter().find_map(|screen| {
        plan.blocks
            .iter()
            .enumerate()
            .skip(1)
            .find_map(|(index, _)| {
                if screen.html_gaps.contains_key(&index) {
                    return None;
                }
                let refrain = super::plan::refrain_index(&plan.blocks, index)
                    .and_then(|position| screen.refrains.get(position))?;
                refrain.quotation.as_ref().and_then(|quotation| {
                    (!selected
                        .get(&quotation.owner_document)
                        .is_some_and(|targets| targets.contains(&DocumentOutput::Html))
                        || !plans.iter().any(|owner| {
                            owner.document == quotation.owner_document
                                && owner.language == quotation.language
                                && owner.screen.as_ref().is_some_and(|screen| {
                                    owner
                                        .blocks
                                        .iter()
                                        .enumerate()
                                        .skip(1)
                                        .any(|(index, block)| {
                                            super::plan::refrain_index(&owner.blocks, index)
                                                .and_then(|refrain_index| {
                                                    screen.refrains.get(refrain_index)
                                                })
                                                .is_some_and(|candidate| {
                                                    candidate.quotation.is_none()
                                                        && candidate.fragment == quotation.fragment
                                                        && !screen.html_gaps.contains_key(&index)
                                                        && realizable(&block.runs, block.paragraph)
                                                })
                                        })
                                })
                        }))
                    .then_some((refrain, quotation))
                })
            })
    }) {
        return Err(failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(refrain.site.clone()),
            AssemblyFault::UnknownToken {
                value: quotation.owner_document.clone(),
                expected: vec!["HTML owner destination".into()],
            },
        ));
    }
    Ok(())
}

pub(super) fn screen_block_node_count(block: &Block, withheld: bool) -> usize {
    if withheld
        || block.depth.is_some()
        || block.result.is_some()
        || block.plain.is_some()
        || block.econ.is_some()
        || block.paragraph
        || block.equation
    {
        1
    } else {
        2 // A refrain or quotation has a body and an attribution.
    }
}

#[allow(clippy::too_many_lines)] // Each document section is assembled in its visible order.
pub(super) fn model(
    plan: &DocumentPlan,
    fonts: &Fonts,
    prepared: &[MathRun],
) -> Result<Node, DocumentError> {
    prose_only(plan)?;
    let screen = plan.screen.as_ref().expect("checked screen");
    let heading = &plan.blocks[0];
    let (contents_label, licences_label) = labels(&plan.language).ok_or_else(|| {
        failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(plan.coverage.site.clone()),
            AssemblyFault::UnknownToken {
                value: plan.language.clone(),
                expected: vec!["HTML screen labels".into()],
            },
        )
    })?;
    let stylesheet = css(plan, fonts);
    if stylesheet.contains('<') || stylesheet.contains('&') {
        return Err(failure(
            RuleId::M055,
            AssemblyStage::Emission,
            AssemblySite::Source(plan.coverage.site.clone()),
            AssemblyFault::UnknownToken {
                value: "HTML stylesheet raw text".into(),
                expected: vec!["CSS without raw HTML delimiters".into()],
            },
        ));
    }
    let mut coverage = vec![element(
        "p",
        &[],
        vec![Node::Text(plan.coverage.declaration.clone())],
    )];
    coverage.push(element("p", &[], inline(&plan.coverage.runs, &[], 0)));
    for runs in &plan.coverage.audit {
        coverage.push(element("p", &[], inline(runs, &[], 0)));
    }
    let heading_nodes = inline(&heading.runs, &[], 0);
    let title = plain(&heading.runs);
    let mut body = vec![element("section", &[("id", "coverage")], coverage)];
    body.push(element(
        "nav",
        &[("aria-label", contents_label)],
        vec![element(
            "a",
            &[("href", "#content")],
            vec![Node::Text(title.clone())],
        )],
    ));
    let mut main = vec![element("h1", &[("id", "content")], heading_nodes)];
    for (index, block) in plan.blocks.iter().enumerate().skip(1) {
        let expected_nodes = screen_block_node_count(block, screen.html_gaps.contains_key(&index));
        if !screen.gaps[index - 1].message.is_empty() {
            main.push(element(
                "p",
                &[("class", "gap")],
                vec![Node::Text(screen.gaps[index - 1].message.clone())],
            ));
        }
        if let Some(gap) = screen.html_gaps.get(&index) {
            debug_assert_eq!(expected_nodes, 1);
            main.push(element(
                "p",
                &[("class", "gap")],
                vec![Node::Text(gap.message.clone())],
            ));
            continue;
        }
        if let Some(depth) = block.depth {
            debug_assert_eq!(expected_nodes, 1);
            let fragment = super::plan::heading_fragment(plan, block)?;
            main.push(element(
                &format!("h{depth}"),
                &[("id", &fragment)],
                inline(&block.runs, prepared, index),
            ));
            continue;
        }
        if let Some(result) = &block.result {
            debug_assert_eq!(expected_nodes, 1);
            let kind = result.kind_label();
            let title = format!("{kind} {} ({})", result.number, result.title);
            let style = if result.kind.strong() { "strong" } else { "em" };
            let mut heading = vec![element(style, &[], vec![Node::Text(title)])];
            let suffix = result.suffix();
            if !suffix.is_empty() {
                heading.push(Node::Text(suffix));
            }
            let header = element("header", &[], vec![element("p", &[], heading)]);
            let mut contents = vec![header];
            let mut equation_leaves = prepared
                .iter()
                .filter(|item| item.block == index && item.run >= EQUATION_RUN_BASE);
            for (position, child) in result.children.iter().enumerate() {
                if let Some(grant) = result.grant_at(position) {
                    contents.push(grant_node(grant));
                }
                contents.push(match child {
                    super::equation::ResultChildPlan::Use { runs, .. }
                    | super::equation::ResultChildPlan::Paragraph(runs) => {
                        element("p", &[], inline(runs, prepared, index))
                    }
                    super::equation::ResultChildPlan::Equation(eq) => {
                        super::equation::render_html(eq, &mut equation_leaves)
                            .expect("prepared equation leaves")
                    }
                });
            }
            main.push(element("section", &result.attributes(), contents));
            continue;
        }
        if let Some(plain) = &block.plain {
            debug_assert_eq!(expected_nodes, 1);
            match plain {
                super::plan::PlainBlock::Table(table) => {
                    main.push(grid(table));
                    continue;
                }
                super::plan::PlainBlock::Equation(eq) => {
                    let mut leaves = prepared
                        .iter()
                        .filter(|item| item.block == index && item.run >= EQUATION_RUN_BASE);
                    main.push(
                        super::equation::render_html(eq, &mut leaves)
                            .expect("prepared equation leaves"),
                    );
                    continue;
                }
                super::plan::PlainBlock::FormalNote { lead, .. } => {
                    let mut children = vec![
                        element("strong", &[], vec![Node::Text(lead.clone())]),
                        Node::Text(" ".into()),
                    ];
                    children.extend(inline(&block.runs, prepared, index));
                    main.push(element("p", &[("class", "formal-note")], children));
                }
                super::plan::PlainBlock::RefrainBody { .. } => {
                    main.push(element(
                        "p",
                        &[("class", "refrain")],
                        vec![element("em", &[], inline(&block.runs, prepared, index))],
                    ));
                }
                super::plan::PlainBlock::Refrain { .. } => {
                    let refrain = &screen.refrains
                        [super::plan::refrain_index(&plan.blocks, index).expect("checked refrain")];
                    let mut children = inline(&block.runs, prepared, index);
                    let attrs = if let Some(quotation) = &refrain.quotation {
                        let href = destination(Destination::Quotation(quotation));
                        children = vec![element("a", &[("href", &href)], children)];
                        vec![("class", "refrain")]
                    } else {
                        vec![("class", "refrain"), ("id", refrain.fragment.as_str())]
                    };
                    main.push(element("p", &attrs, children));
                }
                super::plan::PlainBlock::SeriesList { items } => {
                    let mut nodes = Vec::new();
                    let mut leaves = prepared
                        .iter()
                        .filter(|item| item.block == index && item.run >= EQUATION_RUN_BASE);
                    for item in items {
                        if item.kind == super::plan::EntryKind::Gateway {
                            main.push(element(
                                "h1",
                                &[("id", &item.fragment)],
                                vec![Node::Text(item.lead())],
                            ));
                            continue;
                        }
                        nodes.push(element(
                            "dt",
                            &[("id", &item.fragment)],
                            vec![Node::Text(item.lead())],
                        ));
                        let body = item
                            .children
                            .iter()
                            .map(|child| match child {
                                super::equation::ResultChildPlan::Paragraph(runs) => {
                                    element("p", &[], inline(runs, prepared, index))
                                }
                                super::equation::ResultChildPlan::Equation(eq) => {
                                    super::equation::render_html(eq, &mut leaves)
                                        .expect("prepared item displays")
                                }
                                super::equation::ResultChildPlan::Use { .. } => {
                                    unreachable!("checked series leaf")
                                }
                            })
                            .collect();
                        nodes.push(element("dd", &[], body));
                    }
                    if !nodes.is_empty() {
                        main.push(element("dl", &[], nodes));
                    }
                }
                super::plan::PlainBlock::Itemize { items } => main.push(element(
                    "ul",
                    &[],
                    items
                        .iter()
                        .map(|item| {
                            let children = if let [runs] = item.as_slice() {
                                inline(runs, prepared, index)
                            } else {
                                item.iter()
                                    .map(|runs| element("p", &[], inline(runs, prepared, index)))
                                    .collect()
                            };
                            element("li", &[], children)
                        })
                        .collect(),
                )),
            }
            continue;
        }
        if let Some(econ) = &block.econ {
            debug_assert_eq!(expected_nodes, 1);
            let header_id = format!("{}-header", econ.fragment);
            main.push(element(
                "section",
                &[
                    ("class", "econ"),
                    ("id", &econ.fragment),
                    ("aria-labelledby", &header_id),
                ],
                vec![
                    element(
                        "header",
                        &[],
                        vec![element(
                            "p",
                            &[("id", &header_id)],
                            vec![
                                element(
                                    "strong",
                                    &[],
                                    vec![Node::Text(format!(
                                        "Economics {}. {}",
                                        econ.number, econ.title
                                    ))],
                                ),
                                Node::Text(format!(" (on {})", econ.reference)),
                            ],
                        )],
                    ),
                    element("p", &[], inline(&block.runs, prepared, index)),
                    element(
                        "footer",
                        &[],
                        vec![element(
                            "p",
                            &[],
                            vec![Node::Text(format!(
                                "{} · d:{}",
                                econ.target, econ.departure
                            ))],
                        )],
                    ),
                ],
            ));
            continue;
        }
        if block.paragraph {
            debug_assert_eq!(expected_nodes, 1);
            main.push(element("p", &[], inline(&block.runs, prepared, index)));
            continue;
        }
        if block.equation {
            debug_assert_eq!(expected_nodes, 1);
            let math = prepared
                .iter()
                .find(|item| item.block == index && item.run == 0)
                .expect("prepared admitted equation");
            main.push(element(
                "div",
                &[("class", "equation"), ("tabindex", "0")],
                vec![math.node.clone()],
            ));
            continue;
        }
        let refrain =
            &screen.refrains[super::plan::refrain_index(&plan.blocks, index).expect("refrain")];
        debug_assert_eq!(expected_nodes, 2);
        let attrs = if refrain.quotation.is_none() {
            vec![("class", "refrain"), ("id", refrain.fragment.as_str())]
        } else {
            vec![("class", "refrain")]
        };
        main.push(element("p", &attrs, inline(&block.runs, &[], index)));
        let handle = &refrain.handle;
        let attribution = if let Some(quotation) = &refrain.quotation {
            let href = destination(Destination::Quotation(quotation));
            element("a", &[("href", &href)], vec![Node::Text(handle.clone())])
        } else {
            Node::Text(handle.clone())
        };
        main.push(element("p", &[("class", "attribution")], vec![attribution]));
    }
    main.push(element(
        "p",
        &[("class", "gap")],
        vec![Node::Text(screen.gaps.last().expect("gap").message.clone())],
    ));
    for section in &screen.end_matter {
        match section {
            super::plan::ScreenEndMatter::Unavailable(entries) => {
                main.push(element(
                    &format!("h{}", super::plan::end_matter_heading_depth(plan)),
                    &[("id", "references-to-unavailable-content")],
                    vec![Node::Text("References to unavailable content".into())],
                ));
                for entry in entries {
                    main.push(element(
                        "p",
                        &[],
                        vec![
                            element("a", &[("id", &entry.fragment)], vec![]),
                            Node::Text(if entry.locator.is_empty() {
                                format!("{}. {}", entry.title, entry.message)
                            } else {
                                format!("{} — {}. {}", entry.locator, entry.title, entry.message)
                            }),
                        ],
                    ));
                }
            }
            super::plan::ScreenEndMatter::References(entries) => {
                main.push(element(
                    &format!("h{}", super::plan::end_matter_heading_depth(plan)),
                    &[("id", "references")],
                    vec![Node::Text("References".into())],
                ));
                for entry in entries {
                    let mut children = vec![
                        element("a", &[("id", &entry.anchor)], vec![]),
                        Node::Text(if entry.note.is_some() {
                            format!("{} ", super::bibliography::screen_base(entry))
                        } else {
                            super::bibliography::screen_base(entry)
                        }),
                    ];
                    if let Some(note) = &entry.note {
                        for part in note {
                            match part {
                                super::bibliography::NotePart::Text(value) => {
                                    children.push(element(
                                        "span",
                                        &[("class", "bibnote-text")],
                                        vec![Node::Text(value.clone())],
                                    ));
                                }
                                super::bibliography::NotePart::Emphasis(value) => children
                                    .push(element("em", &[], vec![Node::Text(value.clone())])),
                                super::bibliography::NotePart::PaperTag(value) => {
                                    children.push(element(
                                        "span",
                                        &[("class", "bibnote-tag")],
                                        vec![Node::Text(value.spelling.clone())],
                                    ));
                                }
                            }
                        }
                    }
                    main.push(element("p", &[], children));
                }
            }
        }
    }
    body.push(element("main", &[], main));
    let mut licences = vec![element(
        "summary",
        &[],
        vec![Node::Text(licences_label.into())],
    )];
    licences.extend(licence_nodes(fonts));
    body.push(element("details", &[("class", "licenses")], licences));
    Ok(element(
        "html",
        &[("lang", &plan.language)],
        vec![
            element(
                "head",
                &[],
                vec![
                    element("meta", &[("charset", "utf-8")], vec![]),
                    element(
                        "meta",
                        &[
                            ("name", "viewport"),
                            ("content", "width=device-width, initial-scale=1"),
                        ],
                        vec![],
                    ),
                    element("title", &[], vec![Node::Text(title)]),
                    element("style", &[], vec![Node::Text(stylesheet)]),
                ],
            ),
            element("body", &[], body),
        ],
    ))
}

fn escape(source: &str, output: &mut String) {
    for character in source.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(character),
        }
    }
}

pub(super) fn serialize(node: &Node, output: &mut String) {
    match node {
        Node::Text(value) => escape(value, output),
        Node::Element {
            name,
            attributes,
            children,
        } => {
            write!(output, "<{name}").expect("string write");
            for (key, value) in attributes {
                write!(output, " {key}=\"").expect("string write");
                escape(value, output);
                output.push('"');
            }
            output.push('>');
            if name != "meta" {
                for child in children {
                    if name == "style" {
                        if let Node::Text(value) = child {
                            output.push_str(value);
                        }
                    } else {
                        serialize(child, output);
                    }
                }
                write!(output, "</{name}>").expect("string write");
            }
        }
    }
}

#[allow(dead_code)] // Test and compatibility callers use the output-only route.
pub(super) fn render(
    plan: &DocumentPlan,
    support: &NativeSupport,
    known_labels: &[&str],
    notation: Option<&RenderableNotation<'_, '_, '_>>,
) -> Result<String, DocumentError> {
    render_with_prepared(plan, support, known_labels, notation).map(|(output, _)| output)
}

pub(super) fn render_with_prepared(
    plan: &DocumentPlan,
    support: &NativeSupport,
    known_labels: &[&str],
    notation: Option<&RenderableNotation<'_, '_, '_>>,
) -> Result<(String, Vec<MathRun>), DocumentError> {
    prose_only(plan)?;
    let prepared = prepare_math(plan, notation)?;
    let fonts = load_fonts(plan, support)?;
    let tree = model(plan, &fonts, &prepared)?;
    let mut output = String::from("<!doctype html>");
    serialize(&tree, &mut output);
    if output.len() > MAX_HTML_BYTES {
        return Err(font_failure(plan, "HTML document byte limit"));
    }
    super::html_recovery::check(plan, &fonts, &prepared, known_labels, &output)?;
    Ok((output, prepared))
}

pub(super) fn grid(table: &super::display::Grid) -> Node {
    use super::display::Content;
    assert!(table.screen_admitted(), "unobserved table profile");
    let mut children = Vec::new();
    if !table.key.is_empty() {
        children.push(element(
            "caption",
            &[("id", &table.key)],
            vec![Node::Text(table.caption.clone())],
        ));
    }
    for (name, rows, tag) in [
        ("thead", &table.cells.rows().header, "th"),
        ("tbody", &table.cells.rows().body, "td"),
    ] {
        if name == "thead" && rows.is_empty() {
            continue;
        }
        let mut group = Vec::new();
        for row in rows {
            if !group.is_empty()
                && matches!(
                    row.first().map(|cell| &cell.content),
                    Some(Content::Group(_))
                )
            {
                children.push(element(name, &[], std::mem::take(&mut group)));
            }
            let mut cells = Vec::new();
            for cell in row {
                let text = Node::Text(cell.content.value().into());
                let content = match &cell.content {
                    Content::Text(_) | Content::Group(_) => text,
                    Content::Strong(_) => element("strong", &[], vec![text]),
                    Content::Link(_, href) => element("a", &[("href", href)], vec![text]),
                };
                let content = if matches!(&content, Node::Text(s) if s.is_empty()) {
                    Vec::new()
                } else {
                    vec![content]
                };
                cells.push(if cell.column_span > 1 {
                    element(
                        "th",
                        &[
                            ("colspan", &cell.column_span.to_string()),
                            ("scope", "rowgroup"),
                        ],
                        content,
                    )
                } else if tag == "th" {
                    element(tag, &[("scope", "col")], content)
                } else {
                    element(tag, &[], content)
                });
            }
            group.push(element("tr", &[], cells));
        }
        children.push(element(name, &[], group));
    }
    element(
        "section",
        TABLE_REGION,
        vec![element("table", &[], children)],
    )
}

/// Table pages share the production DOM serializer and styles. Rich cell fragments
/// are parsed before insertion so a cell cannot open a sibling or close a row.
pub(super) fn candidate_grid(
    table: &super::plan::TableWitness,
    id: &str,
    runs: impl Fn(&str) -> String,
) -> String {
    let children = |source: &str| {
        let span = format!("<span>{}</span>", runs(source));
        let Some(Node::Element { children, .. }) = super::html_recovery::library_fragment(&span)
        else {
            panic!("invalid cell in {}: {span}", table.key)
        };
        children
    };
    let mut groups = Vec::new();
    if !table.title.is_empty() {
        groups.push(element("caption", &[], children(&table.title)));
    }
    let grid = table.grid.rows();
    for (name, rows) in [("thead", &grid.header), ("tbody", &grid.body)] {
        if rows.is_empty() {
            continue;
        }
        let mut records = Vec::new();
        for row in rows {
            let mut cells = Vec::new();
            for cell in row {
                let body = children(&cell.content);
                let node = if cell.column_span == 2 {
                    element("th", &[("colspan", "2")], body)
                } else if name == "thead" {
                    element("th", &[("scope", "col")], body)
                } else if cell.column == 0 && cell.content.starts_with("\\textbf") {
                    element("th", &[("scope", "row")], body)
                } else {
                    element("td", &[], body)
                };
                cells.push(node);
            }
            records.push(element("tr", &[], cells));
        }
        groups.push(element(name, &[], records));
    }
    let node = element(
        "section",
        &[
            ("id", id),
            ("class", "table-scroll"),
            ("tabindex", "0"),
            ("aria-label", "Scrollable table"),
        ],
        vec![element("table", &[], groups)],
    );
    let mut output = String::new();
    serialize(&node, &mut output);
    output
}
