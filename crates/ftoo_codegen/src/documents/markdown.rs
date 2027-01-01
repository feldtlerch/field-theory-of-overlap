use super::{
    diagnostics::{
        AssemblyDiagnostic, AssemblyErrors, AssemblyFault, DocumentError, MarkdownMathReason,
        MarkdownStyleReason, StyleBoundarySide, StyleNeighbor,
    },
    plan::{DocumentPlan, Inline, StyleKind},
};
use ftoo_manifest::{AssemblySite, AssemblyStage, DisplayLayout, DocumentTarget, RuleId, UnitSite};
use std::fmt::Write;
use std::ops::Range;
pub(super) fn text(source: &str) -> String {
    let mut output = String::new();
    for c in source.chars() {
        if c.is_ascii_punctuation() && !matches!(c, ',' | '.' | ':' | ';' | '?' | '!') {
            write!(output, "&#{};", u32::from(c)).expect("string write");
        } else {
            output.push(c);
        }
    }
    output
}
pub(super) fn code(source: &str) -> String {
    let mut output = String::from("<code>");
    output.push_str(&text(source));
    output.push_str("</code>");
    output
}

fn math_failure(
    plan: &DocumentPlan,
    unit: Option<&str>,
    site: &UnitSite,
    definition_site: &UnitSite,
    key: &str,
    context: &str,
    reason: MarkdownMathReason,
) -> DocumentError {
    DocumentError::Assembly(
        AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
            rule: RuleId::M055,
            stage: AssemblyStage::Emission,
            document: Some(plan.document.clone()),
            unit: unit.map(str::to_owned),
            language: Some(plan.language.clone()),
            target: Some(DocumentTarget::Markdown),
            site: AssemblySite::Source(site.clone()),
            fault: AssemblyFault::UnsupportedMarkdownMath {
                context: context.into(),
                reason,
                key: key.into(),
                definition_site: definition_site.clone(),
            },
        }])
        .expect("one diagnostic"),
    )
}
fn style_failure(
    plan: &DocumentPlan,
    unit: Option<&str>,
    site: &UnitSite,
    kind: &str,
    context: &str,
    reason: MarkdownStyleReason,
) -> DocumentError {
    DocumentError::Assembly(
        AssemblyErrors::from_diagnostics(vec![AssemblyDiagnostic {
            rule: RuleId::M055,
            stage: AssemblyStage::Emission,
            document: Some(plan.document.clone()),
            unit: unit.map(str::to_owned),
            language: Some(plan.language.clone()),
            target: Some(DocumentTarget::Markdown),
            site: AssemblySite::Source(site.clone()),
            fault: AssemblyFault::UnsupportedMarkdownStyle {
                kind: kind.into(),
                context: context.into(),
                reason,
            },
        }])
        .expect("one diagnostic"),
    )
}

#[allow(clippy::too_many_arguments)] // A refusal retains both source sites and its exact context.
fn check_math_body(
    plan: &DocumentPlan,
    unit: Option<&str>,
    site: &UnitSite,
    definition_site: &UnitSite,
    key: &str,
    context: &str,
    admitted: bool,
    body: &str,
    adjacent: Option<MarkdownMathReason>,
) -> Result<(), DocumentError> {
    let unobserved_space = body.split(r"\hspace").skip(1).any(|tail| {
        !(context == "top-level display" || context == "checked equation" && admitted)
            || !(tail.starts_with("{0.2778em}") || tail.starts_with("{0.1667em}"))
    });
    let reason = if !admitted || unobserved_space || body.contains(r"\operatorname") {
        Some(MarkdownMathReason::UnobservedContext)
    } else if adjacent.is_some() {
        adjacent
    } else {
        body.char_indices().find_map(|(offset, character)| {
            if character == '<'
                && site.file.starts_with("units/corpus/")
                && body[offset..].starts_with("<0")
            {
                return None;
            }
            matches!(
                character,
                '`' | '$' | '|' | '<' | '&' | '*' | ':' | '\n' | '\r'
            )
            .then_some(MarkdownMathReason::ForbiddenBodyCharacter { character, offset })
        })
    };
    if let Some(reason) = reason {
        return Err(math_failure(
            plan,
            unit,
            site,
            definition_site,
            key,
            context,
            reason,
        ));
    }
    Ok(())
}

fn following_math_edge(runs: &[Inline]) -> Option<MarkdownMathReason> {
    let next = runs
        .iter()
        .find(|run| !matches!(run, Inline::Text(text) if text.is_empty()))?;
    match next {
        Inline::Math { .. } => Some(MarkdownMathReason::DirectMathAdjacency),
        Inline::PaperTag { .. }
        | Inline::Tag { .. }
        | Inline::DocumentaryPaperTag { .. }
        | Inline::Citation { .. }
        | Inline::See { .. }
        | Inline::Virtue { .. }
        | Inline::BibliographyCitation { .. } => {
            Some(MarkdownMathReason::DirectTagOrCitationAdjacency)
        }
        Inline::Mention { .. } => Some(MarkdownMathReason::DirectCodeMentionAdjacency),
        _ => None,
    }
}

#[allow(clippy::too_many_lines)] // One ordered pass retains the first source fault across run kinds.
fn check_runs(
    plan: &DocumentPlan,
    unit: Option<&str>,
    runs: &[Inline],
    context: &str,
    admitted: bool,
) -> Result<(), DocumentError> {
    // Check each argument in its own context before checking outer boundaries.
    for run in runs {
        if let Inline::Styled { kind, children, .. } = run
            && matches!(
                kind,
                StyleKind::Gloss | StyleKind::Explanation | StyleKind::Quoted
            )
        {
            let parent = match kind {
                StyleKind::Explanation => "gloss explanation",
                StyleKind::Quoted => "prose quotation",
                _ => "semantic argument",
            };
            check_runs(plan, unit, children, parent, false)?;
        }
    }
    let mut adjacent = None;
    for (index, run) in runs.iter().enumerate() {
        match run {
            Inline::Text(text) if !text.is_empty() => adjacent = None,
            Inline::Text(_) => {}
            Inline::Tag { .. }
            | Inline::PaperTag { .. }
            | Inline::DocumentaryPaperTag { .. }
            | Inline::Citation { .. }
            | Inline::See { .. }
            | Inline::Virtue { .. }
            | Inline::BibliographyCitation { .. } => {
                adjacent = Some(MarkdownMathReason::DirectTagOrCitationAdjacency);
            }
            Inline::Mention { .. } => {
                adjacent = Some(MarkdownMathReason::DirectCodeMentionAdjacency);
            }
            Inline::Styled {
                kind,
                children,
                site,
                ..
            } => {
                if *kind == StyleKind::Quoted
                    && let [
                        Inline::Math {
                            site,
                            definition_site,
                            key,
                            ..
                        },
                    ] = children.as_slice()
                {
                    if let Some(reason) = adjacent
                        .clone()
                        .or_else(|| following_math_edge(&runs[index + 1..]))
                    {
                        return Err(math_failure(
                            plan,
                            unit,
                            site,
                            definition_site,
                            key,
                            "prose quotation",
                            reason,
                        ));
                    }
                    adjacent = Some(MarkdownMathReason::DirectMathAdjacency);
                    continue;
                }
                if matches!(
                    kind,
                    StyleKind::GradeWord
                        | StyleKind::RegisterName
                        | StyleKind::Gloss
                        | StyleKind::Explanation
                        | StyleKind::Quoted
                ) {
                    adjacent = None;
                    continue;
                }
                if !matches!(*kind, StyleKind::Emphasis | StyleKind::Strong) {
                    return Err(style_failure(
                        plan,
                        unit,
                        site,
                        kind.as_str(),
                        context,
                        MarkdownStyleReason::UnsupportedKind,
                    ));
                }
                if context != "ordinary prose"
                    && !(context == "list item"
                        && (*kind == StyleKind::Strong || site.file.starts_with("units/corpus/")))
                {
                    return Err(style_failure(
                        plan,
                        unit,
                        site,
                        kind.as_str(),
                        context,
                        MarkdownStyleReason::UnobservedContext,
                    ));
                }
                let previous = match adjacent.as_ref() {
                    Some(MarkdownMathReason::DirectMathAdjacency) => {
                        Some(StyleNeighbor::Mathematics)
                    }
                    Some(MarkdownMathReason::DirectTagOrCitationAdjacency) => {
                        Some(StyleNeighbor::TagOrCitation)
                    }
                    _ => None,
                };
                if let Some(neighbor) = previous.or_else(|| next_style_neighbor(&runs[index + 1..]))
                {
                    return Err(style_failure(
                        plan,
                        unit,
                        site,
                        kind.as_str(),
                        context,
                        MarkdownStyleReason::DirectAdjacency { neighbor },
                    ));
                }
                let mut emitted = String::new();
                inline(&mut emitted, children);
                let left = runs[..index]
                    .iter()
                    .rev()
                    .find_map(|run| edge_char(run, false));
                let right = runs[index + 1..]
                    .iter()
                    .find_map(|run| edge_char(run, true));
                let side = if emitted.chars().next().is_some_and(punctuation_edge)
                    && left.is_some_and(|character| !safe_outer_edge(character))
                {
                    Some(StyleBoundarySide::Start)
                } else if emitted.chars().last().is_some_and(punctuation_edge)
                    && right.is_some_and(|character| !safe_outer_edge(character))
                {
                    Some(StyleBoundarySide::End)
                } else {
                    None
                };
                if let Some(side) = side {
                    return Err(style_failure(
                        plan,
                        unit,
                        site,
                        kind.as_str(),
                        context,
                        MarkdownStyleReason::PunctuationEdge { side },
                    ));
                }
                check_runs(plan, unit, children, "styled span", false)?;
                adjacent = None;
            }
            Inline::Math {
                definition_site,
                key,
                markdown,
                pending,
                site,
                ..
            } => {
                let candidate_parent = match context {
                    "ordinary prose" => Some(super::html_recovery::CandidateMathParent::Paragraph),
                    "result paragraph" => {
                        Some(super::html_recovery::CandidateMathParent::ResultBody)
                    }
                    "list item" => Some(super::html_recovery::CandidateMathParent::ListItem),
                    "level-four heading" | "screen heading" => {
                        Some(super::html_recovery::CandidateMathParent::Heading)
                    }
                    "table body cell" => Some(super::html_recovery::CandidateMathParent::TableCell),
                    _ => None,
                };
                let candidate_admitted = (matches!(context, "ordinary prose" | "styled span")
                    && super::plan::corpus_math(site, markdown))
                    || (context == "ordinary prose" && super::plan::economics_math(site, markdown))
                    || (context == "result paragraph"
                        && super::html_recovery::quoted_screen(markdown))
                    || (matches!(context, "gloss explanation" | "prose quotation")
                        && super::plan::semantic_math(site, markdown))
                    || candidate_parent.is_some_and(|parent| {
                        use super::html_recovery::CandidateMathParent as Parent;
                        match parent {
                            Parent::Paragraph => matches!(
                                markdown.as_str(),
                                "g=0"
                                    | "{−x}"
                                    | "−x"
                                    | r"{−\frac{1}{2}}"
                                    | "a−b"
                                    | "{−{−x}}"
                                    | "a−{−b}"
                                    | "x^{−1}"
                                    | "ω"
                                    | "ϕ"
                                    | "σ"
                            ),
                            Parent::Heading => markdown == "g=0",
                            Parent::ListItem => markdown == "{−x}",
                            Parent::TableCell => {
                                matches!(markdown.as_str(), r"a\vert b" | "{−x}" | "a−b")
                            }
                            Parent::ResultBody | Parent::Note => false,
                        }
                    });
                check_math_body(
                    plan,
                    unit,
                    site,
                    definition_site,
                    key,
                    context,
                    context != "refrain HTML block"
                        && ((admitted
                            && !super::html_recovery::is_candidate_inline_source(markdown))
                            || candidate_admitted),
                    &super::plan::forge_inline_math(markdown),
                    adjacent
                        .clone()
                        .or_else(|| following_math_edge(&runs[index + 1..])),
                )?;
                for entry in pending {
                    check_math_body(
                        plan,
                        unit,
                        site,
                        definition_site,
                        key,
                        "pending prose",
                        true,
                        entry.body_unicode(),
                        None,
                    )?;
                }
                adjacent = Some(MarkdownMathReason::DirectMathAdjacency);
            }
        }
    }
    Ok(())
}

fn next_style_neighbor(runs: &[Inline]) -> Option<StyleNeighbor> {
    for run in runs {
        match run {
            Inline::Text(text) if text.is_empty() => {}
            Inline::Math { .. } => return Some(StyleNeighbor::Mathematics),
            Inline::Styled { .. } => return Some(StyleNeighbor::Style),
            Inline::Tag { .. }
            | Inline::PaperTag { .. }
            | Inline::Citation { .. }
            | Inline::See { .. }
            | Inline::Virtue { .. }
            | Inline::BibliographyCitation { .. } => {
                return Some(StyleNeighbor::TagOrCitation);
            }
            _ => return None,
        }
    }
    None
}

fn edge_char(run: &Inline, first: bool) -> Option<std::primitive::char> {
    let mut emitted = String::new();
    inline(&mut emitted, std::slice::from_ref(run));
    if first {
        emitted.chars().next()
    } else {
        emitted.chars().last()
    }
}

fn punctuation_edge(value: char) -> bool {
    !value.is_alphanumeric() && !value.is_whitespace()
}

fn safe_outer_edge(value: char) -> bool {
    value.is_ascii_whitespace() || value.is_ascii_punctuation()
}

#[allow(clippy::too_many_lines)] // Admission follows the same nested order as each list writer.
pub(super) fn check_math_admission(plan: &DocumentPlan) -> Result<(), DocumentError> {
    check_runs(plan, None, &plan.coverage.runs, "coverage prose", true)?;
    for runs in &plan.coverage.audit {
        check_runs(plan, None, runs, "audit prose", true)?;
    }
    for (index, block) in plan.blocks.iter().enumerate() {
        if let Some(super::plan::PlainBlock::Equation(eq)) = &block.plain {
            check_equation_math(
                plan,
                &block.unit,
                eq,
                super::equation::DisplayParent::TopLevel,
            )?;
        }
        if let Some(result) = &block.result {
            if !result.admitted_grants() {
                return Err(super::failure(
                    RuleId::M055,
                    AssemblyStage::Emission,
                    AssemblySite::Source(block.site.clone()),
                    AssemblyFault::UnknownToken {
                        value: "granting".into(),
                        expected: vec!["observed result child context".into()],
                    },
                ));
            }
            for child in &result.children {
                match child {
                    super::equation::ResultChildPlan::Use { runs, .. }
                    | super::equation::ResultChildPlan::Paragraph(runs) => {
                        check_runs(plan, Some(&block.unit), runs, "result paragraph", false)?;
                    }
                    super::equation::ResultChildPlan::Equation(eq) => {
                        check_equation_math(
                            plan,
                            &block.unit,
                            eq,
                            match &result.kind {
                                super::plan::ContainerKind::Result(kind)
                                    if result.grants.is_empty() =>
                                {
                                    super::equation::DisplayParent::Result(*kind)
                                }
                                _ => super::equation::DisplayParent::Granting,
                            },
                        )?;
                    }
                }
            }
        }
        if block.equation {
            let [
                Inline::Math {
                    markdown: source,
                    site,
                    definition_site,
                    key,
                    ..
                },
                Inline::Text(_),
            ] = block.runs.as_slice()
            else {
                unreachable!("checked equation body")
            };
            check_math_body(
                plan,
                Some(&block.unit),
                site,
                definition_site,
                key,
                "top-level display",
                true,
                &super::plan::markdown_display_spelling(source),
                None,
            )?;
            continue;
        }
        let (context, admitted) = if plan.screen.is_some() {
            if index == 0 {
                ("screen heading", false)
            } else if block.paragraph {
                ("ordinary prose", true)
            } else {
                ("refrain HTML block", false)
            }
        } else {
            match block.depth {
                None => ("ordinary prose", true),
                Some(4) => ("level-four heading", true),
                Some(_) => ("unobserved heading", false),
            }
        };
        check_runs(plan, Some(&block.unit), &block.runs, context, admitted)?;
        if let Some(super::plan::PlainBlock::SeriesList { items }) = &block.plain {
            for item in items {
                for child in &item.children {
                    match child {
                        super::equation::ResultChildPlan::Paragraph(runs) => {
                            check_runs(plan, Some(&block.unit), runs, "series child", true)?;
                        }
                        super::equation::ResultChildPlan::Equation(eq) => {
                            check_equation_math(plan, &block.unit, eq, item.display_parent())?;
                        }
                        super::equation::ResultChildPlan::Use { .. } => {
                            unreachable!("checked series leaf")
                        }
                    }
                }
            }
        }
        if let Some(super::plan::PlainBlock::Itemize { items }) = &block.plain {
            for item in items.iter().flatten() {
                check_runs(plan, Some(&block.unit), item, "list item", true)?;
            }
        }
        if let Some(body) = block.displays.get(&DocumentTarget::Markdown) {
            for (region_index, region) in body.regions.iter().enumerate() {
                let (context, admitted) = match &body.layout {
                    DisplayLayout::Table { rows, .. }
                        if rows
                            .first()
                            .is_some_and(|header| header.contains(&region_index)) =>
                    {
                        ("table header cell", false)
                    }
                    DisplayLayout::Table { .. } => ("table body cell", true),
                    DisplayLayout::Quote { .. } => ("blockquote", false),
                    DisplayLayout::Picture { .. } => ("picture", false),
                };
                check_runs(plan, Some(&block.unit), &region.runs, context, admitted)?;
            }
        }
    }
    Ok(())
}

fn check_equation_math(
    plan: &DocumentPlan,
    unit: &str,
    equation: &super::equation::EquationPlan,
    parent: super::equation::DisplayParent,
) -> Result<(), DocumentError> {
    if super::equation::observed_display(equation, parent) {
        // The retained block covers alignment characters, annotation runs
        // and display-only escapes as one reviewed occurrence.
        return Ok(());
    }
    let admitted = super::equation::markdown_admitted(equation, parent);
    for run in equation.inline_runs() {
        if let Inline::Math {
            markdown,
            site,
            definition_site,
            key,
            ..
        } = run
        {
            check_math_body(
                plan,
                Some(unit),
                site,
                definition_site,
                key,
                "checked equation",
                admitted,
                &super::plan::markdown_display_spelling(markdown),
                None,
            )?;
        }
    }
    Ok(())
}
pub(super) fn render(plan: &DocumentPlan) -> String {
    render_with_paper_spans(plan).0
}

fn inline_with_paper_spans(
    output: &mut String,
    spans: &mut Vec<(Range<usize>, String)>,
    runs: &[Inline],
) {
    for run in runs {
        let start = output.len();
        inline(output, std::slice::from_ref(run));
        match run {
            Inline::PaperTag {
                value, mint, star, ..
            } if mint.is_none() || !star => spans.push((
                start..start + text(&value.spelling).len(),
                value.key.clone(),
            )),
            Inline::See {
                label,
                source_command: Some(command),
                locator,
                ..
            } if matches!(command.as_str(), "\\ptg" | "\\ptg*")
                && (locator == label || locator.starts_with(&format!("{label} ("))) =>
            {
                let visible =
                    output[start..].find("\">").expect("checked companion link") + start + 2;
                spans.push((visible..visible + text(label).len(), label.clone()));
            }
            Inline::DocumentaryPaperTag { value, .. } => spans.push((
                start..start + text(&value.spelling).len(),
                value.key.clone(),
            )),
            _ => {}
        }
    }
}

fn list_display(
    output: &mut String,
    body: &str,
    spans: Vec<(Range<usize>, String)>,
    paper_spans: &mut Vec<(Range<usize>, String)>,
) {
    let offset = output.len();
    let mut indents = Vec::new();
    for (index, line) in body.split('\n').enumerate() {
        if index > 0 {
            output.push('\n');
            if !line.is_empty() {
                indents.push(output.len() - offset - 2 * indents.len());
                output.push_str("  ");
            }
        }
        output.push_str(line);
    }
    let locate = |at| offset + at + 2 * indents.partition_point(|&start| start <= at);
    for (range, key) in spans {
        paper_spans.push((locate(range.start)..locate(range.end), key));
    }
}

#[test]
fn list_display_indents_only_nonempty_lines_and_preserves_handles() {
    let mut output = String::from("- Item\n\n  ");
    let mut spans = Vec::new();
    let tags = vec![(3..6, "tag".into())];
    list_display(&mut output, "x\n\ntag", tags, &mut spans);
    assert_eq!(output, "- Item\n\n  x\n\n  tag");
    assert_eq!(&output[spans[0].0.clone()], "tag");
    let nested = "  <!-- equation unit eq:x -->\n  $$\n  x\n  $$";
    assert_eq!(erase_annotations(nested).unwrap(), "  $$\n  x\n  $$");
}

#[allow(clippy::too_many_lines)] // One traversal binds emitted paper tags to their exact reader spans.
fn render_with_paper_spans(plan: &DocumentPlan) -> (String, Vec<(Range<usize>, String)>) {
    let mut paper_spans = Vec::new();
    let mut output = format!(
        "<!-- generated document {} language {} -->\n{}<br>\n",
        plan.document, plan.language, plan.coverage.declaration
    );
    inline(&mut output, &plan.coverage.runs);
    for runs in &plan.coverage.audit {
        output.push_str("<br>\n");
        inline(&mut output, runs);
    }
    output.push_str("\n\n");
    if let Some(screen) = &plan.screen {
        let heading = &plan.blocks[0];
        writeln!(
            output,
            "<!-- unit {} document {} language {} -->",
            heading.unit, plan.document, plan.language
        )
        .expect("string write");
        output.push_str("# ");
        inline(&mut output, &heading.runs);
        output.push_str("\n\n");
        for (index, block) in plan.blocks.iter().enumerate().skip(1) {
            if !screen.gaps[index - 1].message.is_empty() {
                writeln!(output, "{}\n", text(&screen.gaps[index - 1].message))
                    .expect("string write");
            }
            writeln!(
                output,
                "<!-- unit {} document {} language {} -->",
                block.unit, plan.document, plan.language
            )
            .expect("string write");
            if let Some(depth) = block.depth {
                write!(output, "{} ", "#".repeat(depth)).expect("string write");
                inline(&mut output, &block.runs);
                output.push_str("\n\n");
                continue;
            }
            if let Some(result) = &block.result {
                let kind = result.kind_label();
                let style = if result.kind.strong() { "**" } else { "*" };
                write!(
                    output,
                    "{style}{kind} {} ({}){style}",
                    result.number,
                    text(&result.title)
                )
                .expect("string write");
                output.push_str(&text(&result.at_reference()));
                if !result.key.is_empty() {
                    output.push_str(" · ");
                    let begin = output.len();
                    output.push_str(&text(&result.key));
                    paper_spans.push((begin..output.len(), result.key.clone()));
                }
                if let Some(grade) = result.grade {
                    write!(output, " {}", grade.name()).expect("string write");
                }
                if !result.fragment.is_empty() {
                    write!(output, " <a id=\"{}\"></a>", result.fragment).expect("string write");
                }
                output.push_str("\n\n");
                for (index, child) in result.children.iter().enumerate() {
                    if let Some(grant) = result.grant_at(index) {
                        let (key, _) = grant.lead();
                        let start = output.len() + "(granting *".len();
                        output.push_str(&grant.markdown());
                        paper_spans.push((start..start + key.len(), key.into()));
                        output.push_str("\n\n");
                    }
                    match child {
                        super::equation::ResultChildPlan::Use { runs, .. }
                        | super::equation::ResultChildPlan::Paragraph(runs) => {
                            inline_with_paper_spans(&mut output, &mut paper_spans, runs);
                        }
                        super::equation::ResultChildPlan::Equation(eq) => {
                            let start = output.len();
                            let (body, spans) =
                                super::equation::render_markdown_with_unit(eq, Some(&block.unit));
                            output.push_str(&body);
                            paper_spans.extend(
                                spans.into_iter().map(|(range, key)| {
                                    (range.start + start..range.end + start, key)
                                }),
                            );
                        }
                    }
                    output.push_str("\n\n");
                }
                continue;
            }
            if let Some(plain) = &block.plain {
                match plain {
                    super::plan::PlainBlock::Table(table) => {
                        if let Some(fragment) = grid(table) {
                            output.push_str(&fragment);
                        } else {
                            output.push_str(super::plan::WITHHELD_PASSAGE);
                        }
                        output.push_str("\n\n");
                        continue;
                    }
                    super::plan::PlainBlock::Equation(eq) => {
                        let start = output.len();
                        let (body, spans) =
                            super::equation::render_markdown_with_unit(eq, Some(&block.unit));
                        output.push_str(&body);
                        paper_spans.extend(
                            spans
                                .into_iter()
                                .map(|(range, key)| (range.start + start..range.end + start, key)),
                        );
                        output.push_str("\n\n");
                        continue;
                    }
                    super::plan::PlainBlock::FormalNote { lead, .. } => {
                        write!(output, "**{lead}** ").expect("string write");
                        inline_with_paper_spans(&mut output, &mut paper_spans, &block.runs);
                        output.push_str("\n\n");
                    }
                    super::plan::PlainBlock::RefrainBody { .. } => {
                        output.push_str("<p align=\"center\"><em>");
                        inline_with_paper_spans(&mut output, &mut paper_spans, &block.runs);
                        output.push_str("</em></p>\n\n");
                    }
                    super::plan::PlainBlock::Refrain { .. } => {
                        let refrain =
                            &screen.refrains[super::plan::refrain_index(&plan.blocks, index)
                                .expect("checked refrain")];
                        if let Some(quotation) = &refrain.quotation {
                            write!(
                                output,
                                "<p align=\"center\"><a href=\"{}\"><em>",
                                quotation.href
                            )
                            .expect("string write");
                        } else {
                            write!(
                                output,
                                "<p align=\"center\"><a id=\"{}\"></a><em>",
                                refrain.fragment
                            )
                            .expect("string write");
                        }
                        inline(&mut output, &block.runs);
                        output.push_str(if refrain.quotation.is_some() {
                            "</em></a></p>\n<p align=\"right\"><!-- cite "
                        } else {
                            "</em></p>\n<p align=\"right\"><!-- label "
                        });
                        output.push_str(&refrain.bound_label);
                        output.push_str(" --></p>\n\n");
                    }
                    super::plan::PlainBlock::SeriesList { items } => {
                        for item in items {
                            output.push_str(&item.markdown_opening());
                            for child in &item.children {
                                output.push_str("\n\n  ");
                                match child {
                                    super::equation::ResultChildPlan::Paragraph(runs) => {
                                        inline_with_paper_spans(
                                            &mut output,
                                            &mut paper_spans,
                                            runs,
                                        );
                                    }
                                    super::equation::ResultChildPlan::Equation(eq) => {
                                        let (body, spans) =
                                            super::equation::render_markdown_with_unit(
                                                eq,
                                                Some(&block.unit),
                                            );
                                        list_display(&mut output, &body, spans, &mut paper_spans);
                                    }
                                    super::equation::ResultChildPlan::Use { .. } => {
                                        unreachable!("checked series leaf")
                                    }
                                }
                            }
                            output.push('\n');
                        }
                        output.push('\n');
                    }
                    super::plan::PlainBlock::Itemize { items } => {
                        for item in items {
                            output.push_str("- ");
                            for (position, runs) in item.iter().enumerate() {
                                if position > 0 {
                                    output.push_str("\n\n  ");
                                }
                                inline(&mut output, runs);
                            }
                            output.push('\n');
                        }
                        output.push('\n');
                    }
                }
                continue;
            }
            if let Some(econ) = &block.econ {
                output.push_str("<table>\n<tr>\n<td>\n");
                let header_start = output.len();
                writeln!(output, "<p><a id=\"{}\"></a><strong>Economics {}. {}</strong> (on {}<!-- label {} -->)</p><!-- econ {} {} -->", econ.fragment, econ.number, text(&econ.title), text(&econ.reference), econ.reference_identity, block.unit, econ.target).expect("string write");
                let reference_at = output[header_start..]
                    .find(&text(&econ.reference))
                    .expect("checked econ reference")
                    + header_start;
                paper_spans.push((
                    reference_at..reference_at + text(&econ.reference).len(),
                    econ.reference.clone(),
                ));
                // End the raw HTML block so Forge parses the economics prose as Markdown.
                output.push('\n');
                inline_with_paper_spans(&mut output, &mut paper_spans, &block.runs);
                output.push_str("\n\n");
                let footer_start = output.len();
                writeln!(
                    output,
                    "<p align=\"right\">{}<!-- label {} --> · d:{}<!-- label {} --></p>",
                    text(&econ.target),
                    econ.target_identity,
                    text(&econ.departure),
                    econ.departure_identity
                )
                .expect("string write");
                for key in [&econ.target, &format!("d:{}", econ.departure)] {
                    let at = output[footer_start..]
                        .find(&text(key))
                        .expect("checked econ footer")
                        + footer_start;
                    paper_spans.push((at..at + text(key).len(), key.clone()));
                }
                output.push_str("</td>\n</tr>\n</table>\n\n");
                continue;
            }
            if block.paragraph {
                inline_with_paper_spans(&mut output, &mut paper_spans, &block.runs);
                output.push_str("\n\n");
                continue;
            }
            if block.equation {
                let (source, _) = block.equation_pair().expect("checked equation body");
                writeln!(
                    output,
                    "$$\n{}.\n$$\n",
                    super::plan::markdown_display_spelling(source)
                )
                .expect("string write");
                continue;
            }
            let refrain = &screen.refrains[super::plan::refrain_index(&plan.blocks, index)
                .expect("non-paragraph screen position")];
            if refrain.quotation.is_some() {
                output.push_str("<p align=\"center\"><em>");
            } else {
                write!(
                    output,
                    "<p align=\"center\"><a id=\"{}\"></a><em>",
                    refrain.fragment
                )
                .expect("string write");
            }
            inline(&mut output, &block.runs);
            output.push_str("</em></p>\n<p align=\"right\">");
            if let Some(quotation) = &refrain.quotation {
                write!(
                    output,
                    "<a href=\"{}\">{}</a>",
                    quotation.href,
                    text(&refrain.handle)
                )
                .expect("string write");
                writeln!(output, "<!-- cite {} --></p>\n", refrain.bound_label)
                    .expect("string write");
            } else {
                output.push_str(&text(&refrain.handle));
                writeln!(output, "<!-- label {} --></p>\n", refrain.bound_label)
                    .expect("string write");
            }
        }
        writeln!(
            output,
            "{}\n",
            text(&screen.gaps.last().expect("gap").message)
        )
        .expect("string write");
        for section in super::plan::end_matter(plan) {
            match section {
                super::plan::EndMatter::Unavailable(entries) => {
                    writeln!(
                        output,
                        "{} References to unavailable content\n",
                        "#".repeat(super::plan::end_matter_heading_depth(plan))
                    )
                    .expect("string write");
                    for entry in entries {
                        if entry.locator.is_empty() {
                            writeln!(
                                output,
                                "<a id=\"{}\"></a>{}. {}\n",
                                entry.fragment,
                                text(&entry.title),
                                text(entry.message)
                            )
                            .expect("string write");
                        } else {
                            writeln!(
                                output,
                                "<a id=\"{}\"></a>{} — {}. {}\n",
                                entry.fragment,
                                text(&entry.locator),
                                text(&entry.title),
                                text(entry.message)
                            )
                            .expect("string write");
                        }
                    }
                }
                super::plan::EndMatter::References(entries) => {
                    writeln!(
                        output,
                        "{} References\n",
                        "#".repeat(super::plan::end_matter_heading_depth(plan))
                    )
                    .expect("string write");
                    for entry in entries {
                        write!(output, "<a id=\"{}\"></a>", entry.anchor).expect("string write");
                        let start = output.len();
                        let (row, spans) = super::bibliography::screen_markdown_with_spans(entry);
                        output.push_str(&row);
                        paper_spans.extend(
                            spans
                                .into_iter()
                                .map(|(range, key)| (range.start + start..range.end + start, key)),
                        );
                        writeln!(output, "<!-- bibentry {} -->\n", entry.key)
                            .expect("string write");
                    }
                }
            }
        }
        output.pop();
        return (output, paper_spans);
    }
    for block in &plan.blocks {
        writeln!(
            output,
            "<!-- unit {} document {} language {} -->",
            block.unit, plan.document, plan.language
        )
        .expect("string write");
        if block.equation {
            let (source, _) = block.equation_pair().expect("checked equation body");
            writeln!(
                output,
                "$$\n{}.\n$$\n",
                super::plan::markdown_display_spelling(source)
            )
            .expect("string write");
            continue;
        }
        if let Some(depth) = block.depth {
            write!(output, "{} ", "#".repeat(depth)).expect("string write");
        }
        inline(&mut output, &block.runs);
        output.push_str("\n\n");
        if let Some(body) = block.displays.get(&ftoo_manifest::DocumentTarget::Markdown) {
            output.push_str(&super::display::render(
                body,
                ftoo_manifest::DocumentTarget::Markdown,
            ));
            output.push('\n');
        }
        output.push_str(&super::pending::paragraph(
            block,
            &plan.language,
            ftoo_manifest::DocumentTarget::Markdown,
        ));
    }
    output.pop();
    (output, paper_spans)
}

pub(super) fn render_roles(plan: &DocumentPlan) -> Result<(String, String), DocumentError> {
    let annotated = render(plan);
    let reader = erase_annotations(&annotated).map_err(|at| {
        role_failure(
            plan,
            true,
            at..at + 1,
            AssemblyFault::MarkdownRoleMismatch { offset: at },
        )
    })?;
    Ok((annotated, reader))
}

pub(super) fn emit(
    plan: &DocumentPlan,
    known_labels: &[&str],
) -> Result<(String, String), DocumentError> {
    check_math_admission(plan)?;
    let roles = render_roles(plan)?;
    let origins = plan.origins(DocumentTarget::Markdown);
    super::check_rendered_bytes(
        &format!(
            "generated/documents/{}/{}.labels.md",
            plan.document, plan.language
        ),
        roles.0.as_bytes(),
        &origins,
    )?;
    super::check_rendered_bytes(
        &format!("generated/documents/{}/{}.md", plan.document, plan.language),
        roles.1.as_bytes(),
        &origins,
    )?;
    check_reader(plan, &roles.1, known_labels)?;
    Ok(roles)
}

pub(super) fn erase_annotations(source: &str) -> Result<String, usize> {
    let mut reader = String::with_capacity(source.len());
    let mut at = 0;
    while let Some(relative) = source[at..].find("<!--") {
        let start = at + relative;
        reader.push_str(&source[at..start]);
        let Some(end) = source[start..].find("-->").map(|offset| start + offset + 3) else {
            return Err(start);
        };
        let comment = &source[start..end];
        if ![
            "<!-- generated document ",
            "<!-- unit ",
            "<!-- label ",
            "<!-- documentary ",
            "<!-- handle ",
            "<!-- cite ",
            "<!-- see ",
            "<!-- semantic ",
            "<!-- /semantic ",
            "<!-- psee ",
            "<!-- ptg ",
            "<!-- ptg* ",
            "<!-- papercref ",
            "<!-- papercref* ",
            "<!-- papertitlecref ",
            "<!-- papertitlecref* ",
            "<!-- zcref ",
            "<!-- virtue ",
            "<!-- bibcite ",
            "<!-- bibentry ",
            "<!-- econ ",
            "<!-- equation ",
            "<!-- equation-row ",
            "<!-- equation-grid-gap ",
        ]
        .iter()
        .any(|prefix| comment.starts_with(prefix))
        {
            return Err(start);
        }
        let prefix = source[..start].rsplit('\n').next();
        let semantic = comment.starts_with("<!-- semantic ");
        if prefix == Some("- ") && semantic {
            if !source[end..].starts_with("\n  ") {
                return Err(start);
            }
            at = end + 3;
            continue;
        }
        let indent = prefix == Some("  ") && (comment.starts_with("<!-- equation") || semantic);
        if indent {
            reader.truncate(reader.len() - 2);
        }
        let line = indent || start == 0 || source.as_bytes()[start - 1] == b'\n';
        at = end;
        if line {
            if !source[at..].starts_with('\n') {
                return Err(start);
            }
            at += 1;
        }
    }
    reader.push_str(&source[at..]);
    Ok(reader)
}

fn role_failure(
    plan: &DocumentPlan,
    annotated: bool,
    bytes: Range<usize>,
    fault: AssemblyFault,
) -> DocumentError {
    super::failure(
        RuleId::M055,
        AssemblyStage::Emission,
        AssemblySite::Generated {
            path: format!(
                "generated/documents/{}/{}{}",
                plan.document,
                plan.language,
                if annotated { ".labels.md" } else { ".md" }
            ),
            bytes,
            origins: plan.origins(DocumentTarget::Markdown),
        },
        fault,
    )
}

#[allow(clippy::too_many_lines)] // Decoded text offsets and public anchors share one reader scan.
pub(super) fn check_reader(
    plan: &DocumentPlan,
    reader: &str,
    known_labels: &[&str],
) -> Result<(), DocumentError> {
    if let Some(at) = reader.find("<!--") {
        return Err(role_failure(
            plan,
            false,
            at..at + 1,
            AssemblyFault::MarkdownRoleMismatch { offset: at },
        ));
    }
    let mut decoded = String::with_capacity(reader.len());
    let mut offsets = Vec::with_capacity(reader.len());
    let mut at = 0;
    while at < reader.len() {
        let tail = &reader[at..];
        if let Some(rest) = tail.strip_prefix("&#")
            && let Some(end) = rest.find(';')
            && let Ok(number) = rest[..end].parse::<u32>()
            && let Some(value) = char::from_u32(number)
        {
            decoded.push(value);
            offsets.extend(std::iter::repeat_n(at, value.len_utf8()));
            at += end + 3;
        } else {
            let value = tail.chars().next().expect("nonempty tail");
            decoded.push(value);
            offsets.extend(std::iter::repeat_n(at, value.len_utf8()));
            at += value.len_utf8();
        }
    }
    let (annotated, planned_spans) = render_with_paper_spans(plan);
    let allowed: Vec<_> = planned_spans
        .into_iter()
        .filter_map(|(range, key)| {
            let spelling = text(&key);
            (annotated[range.clone()] == spelling).then(|| {
                let start = erase_annotations(&annotated[..range.start])
                    .expect("generated annotation prefix")
                    .len();
                (start..start + spelling.len(), key)
            })
        })
        .filter(|(range, key)| reader.get(range.clone()) == Some(text(key).as_str()))
        .collect();
    // A shorter known key can begin a complete, independently checked spelling.
    let permitted = |range: &Range<usize>, label: &str| {
        allowed.iter().any(|(span, key)| {
            span.start == range.start
                && key.starts_with(label)
                && range.end == range.start + text(label).len()
        })
    };
    let mut leak = None;
    for range in ftoo_manifest::reader_label_literals(&decoded) {
        let start = offsets[range.start];
        let end = offsets.get(range.end).copied().unwrap_or(reader.len());
        let bytes = start..end;
        if !permitted(&bytes, &decoded[range.clone()]) {
            select_leak(&mut leak, bytes, &decoded[range]);
        }
    }
    for &label in known_labels {
        for (start, _) in reader.match_indices(label) {
            let bytes = start..start + label.len();
            if !permitted(&bytes, label) {
                select_leak(&mut leak, bytes, label);
            }
        }
        for (start, _) in decoded.match_indices(label) {
            let end = start + label.len();
            let raw_start = offsets[start];
            let raw_end = offsets.get(end).copied().unwrap_or(reader.len());
            let bytes = raw_start..raw_end;
            if !permitted(&bytes, label) {
                select_leak(&mut leak, bytes, label);
            }
        }
    }
    // A checked paper handle in this plan makes a literal label in an attribute
    // a leak even when the attribute's address is malformed.
    if let Some((bytes, value)) = leak.as_ref().filter(|_| !allowed.is_empty()) {
        return Err(role_failure(
            plan,
            false,
            bytes.clone(),
            AssemblyFault::ReaderLabelLiteral {
                value: value.clone(),
                bytes: bytes.clone(),
            },
        ));
    }
    if plan.screen.is_some() {
        let bibliography = super::bibliography::entries(plan);
        let mut refrain_index = 0;
        for (at, prefix) in reader.match_indices("id=\"") {
            let start = at + prefix.len();
            let tag_end = reader[start..].find('>').map(|offset| start + offset);
            let end = reader[start..].find('"').map(|offset| start + offset);
            let Some(end) = end.filter(|end| tag_end.is_none_or(|tag_end| *end < tag_end)) else {
                let end = tag_end.unwrap_or(reader.len());
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::UnterminatedPublicAnchor {
                        fragment: reader[start..end].into(),
                    },
                ));
            };
            let fragment = &reader[start..end];
            if bibliography.iter().any(|entry| entry.anchor == fragment) {
                if reader.matches(&format!("id=\"{fragment}\"")).count() != 1 {
                    return Err(role_failure(
                        plan,
                        false,
                        start..end,
                        AssemblyFault::InvalidPublicAnchor {
                            fragment: fragment.into(),
                        },
                    ));
                }
                continue;
            }
            if plan
                .screen
                .as_ref()
                .is_some_and(|screen| screen.index.iter().any(|entry| entry.fragment == fragment))
            {
                continue;
            }
            if plan.blocks.iter().any(|block| {
                block
                    .econ
                    .as_ref()
                    .is_some_and(|econ| econ.fragment == fragment)
            }) {
                if reader.matches(&format!("id=\"{fragment}\"")).count() != 1 {
                    return Err(role_failure(
                        plan,
                        false,
                        start..end,
                        AssemblyFault::InvalidPublicAnchor {
                            fragment: fragment.into(),
                        },
                    ));
                }
                continue;
            }
            if plan.blocks.iter().any(|block| {
                block
                    .result
                    .as_ref()
                    .is_some_and(|result| result.fragment == fragment)
                    || matches!(&block.plain, Some(super::plan::PlainBlock::SeriesList { items })
                        if items.iter().any(|item| item.fragment == fragment))
            }) {
                if reader.matches(&format!("id=\"{fragment}\"")).count() != 1 {
                    return Err(role_failure(
                        plan,
                        false,
                        start..end,
                        AssemblyFault::InvalidPublicAnchor {
                            fragment: fragment.into(),
                        },
                    ));
                }
                continue;
            }
            if plan.blocks.iter().any(|block| {
                super::html::block_equations(block)
                    .flat_map(|eq| eq.rows.iter())
                    .any(|row| row.fragment.as_deref() == Some(fragment))
            }) {
                if reader.matches(&format!("id=\"{fragment}\"")).count() != 1 {
                    return Err(role_failure(
                        plan,
                        false,
                        start..end,
                        AssemblyFault::InvalidPublicAnchor {
                            fragment: fragment.into(),
                        },
                    ));
                }
                continue;
            }
            if plan.blocks.iter().any(|block| {
                block.runs.iter().any(|run| {
                    matches!(run, Inline::PaperTag { mint: Some(key), star: true, .. }
                        if super::plan::invisible_handle_anchor(key) == fragment)
                })
            }) {
                if reader.matches(&format!("id=\"{fragment}\"")).count() != 1 {
                    return Err(role_failure(
                        plan,
                        false,
                        start..end,
                        AssemblyFault::InvalidPublicAnchor {
                            fragment: fragment.into(),
                        },
                    ));
                }
                continue;
            }
            if plan.screen.as_ref().is_some_and(|screen| {
                screen.refrains.iter().any(|refrain| {
                    refrain.handle.is_empty()
                        && refrain.quotation.is_none()
                        && refrain.fragment == fragment
                })
            }) {
                if reader.matches(&format!("id=\"{fragment}\"")).count() != 1 {
                    return Err(role_failure(
                        plan,
                        false,
                        start..end,
                        AssemblyFault::InvalidPublicAnchor {
                            fragment: fragment.into(),
                        },
                    ));
                }
                refrain_index += 1;
                continue;
            }
            let Some(handle) = super::plan::inverse_fragment(fragment) else {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::InvalidPublicAnchor {
                        fragment: fragment.into(),
                    },
                ));
            };
            if known_labels.iter().any(|label| handle.contains(label))
                || !ftoo_manifest::reader_label_literals(&handle).is_empty()
            {
                select_leak(&mut leak, start..end, &handle);
            } else if let Some(refrain) = plan.screen.as_ref().and_then(|screen| {
                screen
                    .refrains
                    .iter()
                    .filter(|refrain| refrain.quotation.is_none())
                    .nth(refrain_index)
            }) && handle != refrain.handle
            {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::PublicAnchorMismatch {
                        fragment: fragment.into(),
                        handle,
                        expected: refrain.handle.clone(),
                    },
                ));
            }
            refrain_index += 1;
        }
    }
    if let Some((bytes, value)) = leak {
        return Err(role_failure(
            plan,
            false,
            bytes.clone(),
            AssemblyFault::ReaderLabelLiteral { value, bytes },
        ));
    }
    check_quotation_links(plan, reader, known_labels)?;
    // Erasure produces the reader from the generated comment forms, so
    // repeating erasure cannot independently check equality. Any comment
    // opener remaining in the reader is refused before publication.
    Ok(())
}

#[allow(clippy::too_many_lines)] // One link check binds its syntax, printed handle and planned destination.
fn check_quotation_links(
    plan: &DocumentPlan,
    reader: &str,
    known_labels: &[&str],
) -> Result<(), DocumentError> {
    let quotations: Vec<_> = plan
        .screen
        .iter()
        .flat_map(|screen| &screen.refrains)
        .filter_map(|refrain| refrain.quotation.as_ref().map(|quote| (refrain, quote)))
        .collect();
    let bibliography = super::bibliography::entries(plan);
    let mut quotation_index = 0;
    for (at, prefix) in reader.match_indices("href=\"") {
        let start = at + prefix.len();
        let tag_end = reader[start..].find('>').map(|offset| start + offset);
        let end = reader[start..].find('"').map(|offset| start + offset);
        let Some(end) = end.filter(|end| tag_end.is_none_or(|tag_end| *end < tag_end)) else {
            return Err(role_failure(
                plan,
                false,
                start..tag_end.unwrap_or(reader.len()),
                AssemblyFault::InvalidQuotationHref {
                    href: reader[start..tag_end.unwrap_or(reader.len())].into(),
                },
            ));
        };
        let href = &reader[start..end];
        if let Some(anchor) = href.strip_prefix('#')
            && bibliography.iter().any(|entry| entry.anchor == anchor)
        {
            continue;
        }
        if let Some(after) = reader[end..].strip_prefix("\">→ ")
            && let Some((locator, _)) = after.split_once("</a>")
        {
            let known = plan.blocks.iter().any(|block| {
                let mut runs = Vec::new();
                super::plan::flatten_runs(&block.runs, &mut runs);
                runs.iter().any(|run| matches!(run, Inline::See { locator: number, owner, language, fragment, .. } if locator == number && href == super::plan::markdown_document_href(owner, language, fragment)))
            });
            if !known {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::ReferenceDestination {
                        label: String::new(),
                        reason: "reader link differs from checked destination".into(),
                    },
                ));
            }
            continue;
        }
        if let Some(after) = reader[end..].strip_prefix("\">")
            && let Some((locator, _)) = after.split_once("</a>")
        {
            let known = plan.blocks.iter().any(|block| {
                let mut runs = Vec::new();
                super::plan::flatten_runs(&block.runs, &mut runs);
                runs.iter().any(|run| matches!(run, Inline::See { source_command: Some(command), locator: number, owner, language, fragment, .. }
                    if matches!(command.as_str(), "\\zcref" | "\\ptg" | "\\ptg*" | "\\papercref" | "\\papercref*" | "\\papertitlecref" | "\\papertitlecref*") && locator == number && href == super::plan::markdown_document_href(owner, language, fragment)))
            });
            if known {
                continue;
            }
            if locator.starts_with('§')
                || locator.starts_with("appendix ")
                || [
                    "Thm. ", "Prop. ", "Lem. ", "Cor. ", "Def. ", "Rem. ", "Post. ",
                ]
                .iter()
                .any(|prefix| locator.starts_with(prefix))
            {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::ReferenceDestination {
                        label: href.into(),
                        reason: "reader reference link differs from checked destination".into(),
                    },
                ));
            }
        }
        if let Some(after) = reader[end..].strip_prefix("\"><strong><em>") {
            let Some((word, _)) = after.split_once("</em></strong></a>") else {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::InvalidQuotationHref { href: href.into() },
                ));
            };
            let known = plan.blocks.iter().any(|block| {
                let mut runs = Vec::new();
                super::plan::flatten_runs(&block.runs, &mut runs);
                runs.iter().any(|run| matches!(run, Inline::Virtue { word: planned, owner, language, fragment, .. }
                    if planned == word && href == super::plan::markdown_document_href(owner, language, fragment)))
            });
            if !known {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::ReferenceDestination {
                        label: format!("v:{word}"),
                        reason: "reader virtue link differs from checked destination".into(),
                    },
                ));
            }
            continue;
        }
        if let Some((refrain, quotation)) = quotations.get(quotation_index)
            && refrain.handle.is_empty()
        {
            let Some(after) = reader[end..].strip_prefix("\"><em>") else {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::InvalidQuotationHref { href: href.into() },
                ));
            };
            let Some((printed, _)) = after.split_once("</em></a>") else {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::InvalidQuotationHref { href: href.into() },
                ));
            };
            let expected = plan
                .blocks
                .iter()
                .find(|block| block.unit == refrain.bound_label && block.quotation)
                .map(|block| {
                    let mut value = String::new();
                    inline(&mut value, &block.runs);
                    value
                });
            if href != quotation.href || expected.as_deref() != Some(printed) {
                return Err(role_failure(
                    plan,
                    false,
                    start..end,
                    AssemblyFault::QuotationDestinationMismatch {
                        href: href.into(),
                        expected: quotation.href.clone(),
                    },
                ));
            }
            quotation_index += 1;
            continue;
        }
        let Some((_, _, fragment, decoded_handle)) = super::plan::parse_public_href(href) else {
            return Err(role_failure(
                plan,
                false,
                start..end,
                AssemblyFault::InvalidQuotationHref { href: href.into() },
            ));
        };
        let fragment_start = start + href.find('#').expect("parsed href") + 1;
        let fragment_range = fragment_start..end;
        if known_labels
            .iter()
            .any(|label| decoded_handle.contains(label))
            || !ftoo_manifest::reader_label_literals(&decoded_handle).is_empty()
        {
            return Err(role_failure(
                plan,
                false,
                fragment_range.clone(),
                AssemblyFault::ReaderLabelLiteral {
                    value: decoded_handle,
                    bytes: fragment_range,
                },
            ));
        }
        let Some((refrain, quotation)) = quotations.get(quotation_index) else {
            return Err(role_failure(
                plan,
                false,
                start..end,
                AssemblyFault::InvalidQuotationHref { href: href.into() },
            ));
        };
        quotation_index += 1;
        if !reader[..at].ends_with("<a ") || !reader[end..].starts_with("\">") {
            return Err(role_failure(
                plan,
                false,
                start..end,
                AssemblyFault::InvalidQuotationHref { href: href.into() },
            ));
        }
        let text_start = end + 2;
        let Some(close) = reader[text_start..]
            .find("</a>")
            .map(|offset| text_start + offset)
        else {
            return Err(role_failure(
                plan,
                false,
                text_start..reader.len(),
                AssemblyFault::QuotationHandleMismatch {
                    fragment: fragment.into(),
                    handle: reader[text_start..].into(),
                },
            ));
        };
        let printed = &reader[text_start..close];
        if printed != text(&decoded_handle) || decoded_handle != refrain.handle {
            return Err(role_failure(
                plan,
                false,
                text_start..close,
                AssemblyFault::QuotationHandleMismatch {
                    fragment: fragment.into(),
                    handle: printed.into(),
                },
            ));
        }
        if href != quotation.href {
            return Err(role_failure(
                plan,
                false,
                start..end,
                AssemblyFault::QuotationDestinationMismatch {
                    href: href.into(),
                    expected: quotation.href.clone(),
                },
            ));
        }
    }
    Ok(())
}

fn select_leak(leak: &mut Option<(Range<usize>, String)>, bytes: Range<usize>, value: &str) {
    if leak
        .as_ref()
        .is_none_or(|(known, _)| bytes.start < known.start)
    {
        *leak = Some((bytes, value.to_owned()));
    }
}

fn explanation(output: &mut String, children: &[Inline]) {
    output.push('(');
    for child in children {
        if let Inline::Text(prose) = child {
            let start = prose.len() - prose.trim_start().len();
            output.push_str(&prose[..start]);
            let body = prose.trim();
            if !body.is_empty() {
                write!(output, "*{}*", text(body)).expect("string write");
                output.push_str(&prose[start + body.len()..]);
            }
        } else {
            inline(output, std::slice::from_ref(child));
        }
    }
    output.push(')');
}

#[allow(clippy::too_many_lines)] // The ordered insertion arms share one output cursor and source order.
pub(super) fn inline(output: &mut String, runs: &[Inline]) {
    for run in runs {
        match run {
            Inline::Text(value) => output.push_str(&text(value)),
            Inline::Tag { handle, label, .. } => {
                write!(output, "{}<!-- label {label} -->", text(handle)).expect("string write");
            }
            Inline::PaperTag {
                value,
                mint: Some(selector),
                star: true,
                ..
            } => {
                write!(
                    output,
                    "<a id=\"{}\"></a><!-- handle {selector} {} -->",
                    super::plan::invisible_handle_anchor(&value.key),
                    value.key
                )
                .expect("string write");
            }
            Inline::PaperTag { value, mint, .. } => {
                if let Some(selector) = mint {
                    write!(
                        output,
                        "{}<!-- handle {selector} {} -->",
                        text(&value.spelling),
                        value.key
                    )
                    .expect("string write");
                } else {
                    write!(
                        output,
                        "{}<!-- label {} -->",
                        text(&value.spelling),
                        value.target
                    )
                    .expect("string write");
                }
            }
            Inline::DocumentaryPaperTag { value, .. } => {
                write!(
                    output,
                    "{}<!-- documentary {} -->",
                    text(&value.spelling),
                    value.key
                )
                .expect("string write");
            }
            Inline::See {
                label,
                source_command,
                locator,
                owner,
                language,
                fragment,
                ..
            } => {
                let href = super::plan::markdown_document_href(owner, language, fragment);
                let command = source_command.as_deref().unwrap_or("\\see");
                let arrow = if matches!(command, "\\see" | "\\psee") {
                    "→ "
                } else {
                    ""
                };
                let name = command.trim_start_matches('\\');
                write!(
                    output,
                    "<a href=\"{href}\">{arrow}{locator}</a><!-- {name} {label} -->"
                )
                .expect("string write");
            }
            Inline::Virtue {
                first_use: true,
                word,
                key,
                fragment,
                ..
            } => {
                write!(
                    output,
                    "<a id=\"{fragment}\"><strong>{word}</strong></a><!-- virtue {key} -->"
                )
                .expect("string write");
            }
            Inline::Virtue {
                word,
                key,
                owner,
                language,
                fragment,
                ..
            } => {
                let href = super::plan::markdown_document_href(owner, language, fragment);
                write!(
                    output,
                    "<a href=\"{href}\"><strong><em>{word}</em></strong></a><!-- virtue {key} -->"
                )
                .expect("string write");
            }
            Inline::Math { markdown, .. } => {
                write!(output, "$`{}`$", super::plan::forge_inline_math(markdown))
                    .expect("string write");
            }
            Inline::Citation {
                text: label,
                identity,
                ..
            } => {
                write!(output, "{}<!-- cite {label} -->", text(&identity.handle))
                    .expect("string write");
            }
            Inline::BibliographyCitation { kind, entries, .. } => {
                if *kind == ftoo_manifest::BibliographyCitationKind::Parenthetical {
                    output.push('(');
                }
                for (index, entry) in entries.iter().enumerate() {
                    if index != 0 {
                        output.push_str("; ");
                    }
                    let label = super::bibliography::screen_citation_piece(*kind, entry);
                    write!(output, "<a href=\"#{}\">{}</a>", entry.anchor, text(&label))
                        .expect("string write");
                }
                if *kind == ftoo_manifest::BibliographyCitationKind::Parenthetical {
                    output.push(')');
                }
                write!(
                    output,
                    "<!-- bibcite {} -->",
                    entries
                        .iter()
                        .map(|entry| entry.key.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                )
                .expect("string write");
            }
            Inline::Mention { text, .. } => output.push_str(&code(text)),
            Inline::Styled { kind, children, .. } => {
                let delimiter = match *kind {
                    StyleKind::Emphasis => "*",
                    StyleKind::Strong => "**",
                    StyleKind::Gloss
                    | StyleKind::GradeWord
                    | StyleKind::RegisterName
                    | StyleKind::Quoted
                    | StyleKind::Explanation => {
                        let name = kind.as_str();
                        let math_first = matches!(children.first(), Some(Inline::Math { .. }));
                        let prefix = output.rsplit('\n').next().unwrap_or(output.as_str());
                        let suffix = match prefix {
                            "" => "\n",
                            "  " | "- " => "\n  ",
                            _ => "",
                        };
                        let move_space = suffix.is_empty() && math_first;
                        if move_space && output.ends_with(' ') {
                            output.pop();
                        }
                        write!(output, "<!-- semantic {name} -->{suffix}").expect("string write");
                        if *kind == StyleKind::Explanation {
                            explanation(output, children);
                        } else {
                            if move_space {
                                output.push(' ');
                            }
                            inline(output, children);
                        }
                        write!(output, "<!-- /semantic {name} -->").expect("string write");
                        continue;
                    }
                    StyleKind::Smallcaps | StyleKind::Regular => {
                        unreachable!("Markdown style admission precedes writing")
                    }
                };
                output.push_str(delimiter);
                inline(output, children);
                output.push_str(delimiter);
            }
        }
    }
}

fn grid_cell(value: &super::display::Content) -> String {
    use super::display::Content;
    let content = text(value.value());
    match value {
        Content::Text(_) => content,
        Content::Group(_) | Content::Strong(_) => format!("**{content}**"),
        Content::Link(_, href) => format!("[{content}]({href})"),
    }
}

fn write_grid_cell(output: &mut String, cell: &str) {
    debug_assert!(!cell.contains(['|', '\r', '\n']));
    write!(output, " {cell} |").unwrap();
}

pub(super) fn candidate_grid(
    table: &super::plan::TableWitness,
    id: &str,
    runs: impl Fn(&str) -> String,
) -> String {
    let rows = table.grid.rows();
    let mut output = format!("<a id=\"{id}\"></a>{}\n\n", runs(&table.title));
    if rows.header.is_empty() {
        writeln!(output, "|{}", "  |".repeat(rows.body[0].len())).unwrap();
    }
    for row in &rows.header {
        output.push('|');
        for cell in row {
            write_grid_cell(&mut output, &runs(&cell.content));
        }
        output.push('\n');
    }
    writeln!(output, "|{}", " --- |".repeat(table.grid.columns().len())).unwrap();
    for row in &rows.body {
        output.push('|');
        for cell in row {
            write_grid_cell(&mut output, &runs(&cell.content));
            if cell.column_span == 2 {
                write_grid_cell(&mut output, "");
            }
        }
        output.push('\n');
    }
    output
}

pub(super) fn grid(table: &super::display::Grid) -> Option<String> {
    if !table.forge_admitted() {
        return None;
    }
    let mut output = String::new();
    if !table.key.is_empty() {
        writeln!(
            output,
            "<a id=\"{}\"></a>\n\n**{}**\n",
            table.key,
            text(&table.caption)
        )
        .unwrap();
    }
    for (i, row) in table.ordered().enumerate() {
        if i > 0 {
            output.push('\n');
        }
        output.push('|');
        for cell in row {
            write_grid_cell(&mut output, &grid_cell(&cell.content));
        }
        if i == 0 {
            output.push('\n');
            output.push_str(&"| --- ".repeat(table.columns.len()));
            output.push('|');
        }
    }
    Some(output)
}

pub(super) fn recover_grid(table: &super::display::Grid, source: &str) -> Option<String> {
    use super::display::Content;

    fn plain(field: &str, expected: &str) -> Option<()> {
        let mut rest = field;
        for c in expected.chars() {
            if rest.starts_with("&#") {
                let (decoded, size) = super::plan::entity(rest, false)?;
                if rest.starts_with("&#0") || rest.starts_with("&#+") || decoded != c {
                    return None;
                }
                rest = &rest[size..];
            } else {
                if c.is_ascii_punctuation() && !matches!(c, ',' | '.' | ':' | ';' | '?' | '!') {
                    return None;
                }
                rest = rest.strip_prefix(c)?;
            }
        }
        rest.is_empty().then_some(())
    }

    if !table.forge_admitted() || source.contains('\r') || source.ends_with('\n') {
        return None;
    }
    let mut lines = source.lines();
    if !table.key.is_empty() {
        if lines.next()? != format!("<a id=\"{}\"></a>", table.key) || !lines.next()?.is_empty() {
            return None;
        }
        let title = lines.next()?.strip_prefix("**")?.strip_suffix("**")?;
        plain(title, &table.caption)?;
        if !lines.next()?.is_empty() {
            return None;
        }
    }
    for (i, row) in table.ordered().enumerate() {
        let mut cells = lines
            .next()?
            .strip_prefix('|')?
            .strip_suffix('|')?
            .split('|');
        for cell in row {
            let field = cells.next()?.strip_prefix(' ')?.strip_suffix(' ')?;
            let visible = match &cell.content {
                Content::Text(_) => field,
                Content::Strong(_) | Content::Group(_) => {
                    field.strip_prefix("**")?.strip_suffix("**")?
                }
                Content::Link(_, href) => {
                    let (label, destination) = field.strip_prefix('[')?.split_once("](")?;
                    if destination.strip_suffix(')')? != href {
                        return None;
                    }
                    label
                }
            };
            plain(visible, cell.content.value())?;
        }
        if cells.next().is_some() {
            return None;
        }
        if i == 0 && lines.next()? != format!("{}|", "| --- ".repeat(table.columns.len())) {
            return None;
        }
    }
    lines.next().is_none().then(|| super::latex::grid(table))
}
