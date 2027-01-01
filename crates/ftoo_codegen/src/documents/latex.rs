use super::plan::{DocumentPlan, Inline};
use std::fmt::Write;
#[derive(Clone, Copy)]
pub(super) struct RawTex(pub &'static str);
#[derive(Clone, Copy)]
pub(super) struct Insertion<'a>(pub &'a str);
#[derive(Clone, Copy)]
pub(super) enum Piece<'a> {
    Raw(RawTex),
    Insert(Insertion<'a>),
}
pub(super) fn append(output: &mut String, piece: Piece<'_>) {
    output.push_str(match piece {
        Piece::Raw(RawTex(s)) | Piece::Insert(Insertion(s)) => s,
    });
}
pub(super) const PREAMBLE: &str = r"\documentclass{article}
\usepackage{amsmath}
\usepackage{amssymb}
\usepackage{fontspec}
\tracinglostchars=3
\hfuzz=0pt
\vfuzz=0pt
\setmainfont{lmroman10}[Extension=.otf,UprightFont=*-regular,BoldFont=*-bold,ItalicFont=*-italic,BoldItalicFont=*-bolditalic]
\setmonofont{lmmono10}[Extension=.otf,UprightFont=*-regular,ItalicFont=*-italic,BoldFont=lmmonolt10-bold,BoldItalicFont=lmmonolt10-boldoblique]
\input{native-paper-support.tex}
\input{notation.tex}
\input{addressing.tex}
";
pub(super) const BIBLATEX_OPTIONS: &str = "backend=bibtex,style=authoryear,maxcitenames=2,mincitenames=1,uniquename=full,uniquelist=true,doi=true,isbn=false,url=false";
pub(super) const BIBLATEX_EXECUTE_OPTIONS: &str = "ibidtracker=false,idemtracker=false";
pub(super) fn text(source: &str) -> String {
    escaped(source, false)
}
pub(super) fn prose_text(source: &str) -> String {
    escaped(source, true)
}
fn escaped(source: &str, prose: bool) -> String {
    let mut output = String::new();
    for c in source.chars() {
        match c {
            '\\' => output.push_str(r"\textbackslash{}"),
            '{' => output.push_str(r"\{"),
            '}' => output.push_str(r"\}"),
            '%' => output.push_str(r"\%"),
            '#' => output.push_str(r"\#"),
            '$' => output.push_str(r"\$"),
            '&' => output.push_str(r"\&"),
            '_' => output.push_str(r"\_"),
            '^' => output.push_str(r"\textasciicircum{}"),
            '~' => output.push_str(r"\textasciitilde{}"),
            '’' if prose => output.push('\''),
            _ => output.push(c),
        }
    }
    output
}
pub(super) fn start(document: &str, language: &str) -> String {
    let mut output = String::new();
    append(&mut output, Piece::Raw(RawTex(PREAMBLE)));
    let context = format!("\\FtdocContext{{{document}}}{{{language}}}\n\\begin{{document}}\n");
    append(&mut output, Piece::Insert(Insertion(&context)));
    output
}
pub(super) fn start_plan(plan: &DocumentPlan) -> String {
    let bibliography = super::bibliography::entries(plan);
    if bibliography.is_empty() {
        return start(&plan.document, &plan.language);
    }
    let mut source = String::from("\\begin{filecontents*}{references.bib}\n");
    for entry in &bibliography {
        writeln!(source, "{}", entry.raw).expect("string write");
    }
    source.push_str("\\end{filecontents*}\n");
    append(&mut source, Piece::Raw(RawTex(PREAMBLE)));
    writeln!(source, "\\usepackage[{BIBLATEX_OPTIONS}]{{biblatex}}").expect("string write");
    writeln!(
        source,
        "\\ExecuteBibliographyOptions{{{BIBLATEX_EXECUTE_OPTIONS}}}"
    )
    .expect("string write");
    source.push_str("\\addbibresource{references.bib}\n");
    writeln!(
        source,
        "\\FtdocContext{{{}}}{{{}}}\n\\begin{{document}}",
        plan.document, plan.language
    )
    .expect("string write");
    source
}
#[allow(clippy::too_many_lines)] // One ordered document pass owns its block delimiters.
pub(super) fn render(plan: &DocumentPlan) -> String {
    let bibliography = super::bibliography::entries(plan);
    let mut output = start_plan(plan);
    writeln!(output, "{}\n", text(&plan.coverage.declaration)).expect("string write");
    inline(&mut output, &plan.coverage.runs);
    for runs in &plan.coverage.audit {
        output.push_str("\n\n");
        inline(&mut output, runs);
    }
    output.push_str("\n\n");
    for block in &plan.blocks {
        writeln!(
            output,
            "% unit {} document {} language {}",
            block.unit, plan.document, plan.language
        )
        .expect("string write");
        if let Some(result) = &block.result {
            output.push_str(&result.opening());
            if let Some(grade) = result.grade {
                write!(output, "\\grade{{{}}}", grade.name()).expect("string write");
            }
            if result.grade_gap {
                output.push_str("\\PaperGradeGap{-2pt}");
            }
            for effect in &result.effects {
                output.push_str(effect);
            }
            output.push('\n');
            for (position, child) in result.children.iter().enumerate() {
                if result.paragraph_break(position) {
                    output.push('\n');
                }
                if let Some(grant) = result
                    .grants
                    .iter()
                    .find(|grant| grant.range.start == position)
                {
                    writeln!(output, "  {}", grant.opening).expect("string write");
                }
                output.push_str("  ");
                match child {
                    super::equation::ResultChildPlan::Use { runs, .. }
                    | super::equation::ResultChildPlan::Paragraph(runs) => {
                        prose_inline(&mut output, runs);
                    }
                    super::equation::ResultChildPlan::Equation(eq) => {
                        output.push_str(&super::equation::render_latex(eq));
                    }
                }
                output.push('\n');
                if result
                    .grants
                    .iter()
                    .any(|grant| grant.range.end == position + 1)
                {
                    output.push_str("  \\end{granting}\n");
                }
            }
            writeln!(output, "\\end{{{}}}\n", result.kind.name()).expect("string write");
            continue;
        }
        if let Some(plain) = &block.plain {
            match plain {
                super::plan::PlainBlock::FormalNote { layout, .. } => {
                    output.push_str(&super::plan::formal_opening(layout));
                    prose_inline(&mut output, &block.runs);
                    output.push_str("}\n\n");
                }
                super::plan::PlainBlock::RefrainBody { companion: quoted }
                | super::plan::PlainBlock::Refrain { quoted } => {
                    output.push_str(if *quoted {
                        "\\paperrefrain{}{"
                    } else {
                        "\\refrain{}{"
                    });
                    prose_inline(&mut output, &block.runs);
                    output.push_str("}\n\n");
                }
                super::plan::PlainBlock::SeriesList { items } => {
                    let list = items.first().is_some_and(|item| item.kind.is_list());
                    if list {
                        output.push_str("\\begin{serieslist}\n");
                    }
                    for item in items {
                        output.push_str(&item.opening());
                        for (position, child) in item.children.iter().enumerate() {
                            if position > 0
                                && match (&item.children[position - 1], child) {
                                    (super::equation::ResultChildPlan::Equation(eq), _) => {
                                        eq.layout.blank_after
                                    }
                                    (_, super::equation::ResultChildPlan::Equation(eq)) => {
                                        eq.layout.blank_before
                                    }
                                    _ => true,
                                }
                            {
                                output.push('\n');
                            }
                            output.push_str(item.indent());
                            match child {
                                super::equation::ResultChildPlan::Paragraph(runs) => {
                                    prose_inline(&mut output, runs);
                                }
                                super::equation::ResultChildPlan::Equation(eq) => {
                                    output.push_str(&super::equation::render_latex(eq));
                                }
                                super::equation::ResultChildPlan::Use { .. } => {
                                    unreachable!("checked series leaf")
                                }
                            }
                            output.push('\n');
                        }
                    }
                    if list {
                        output.push_str("\\end{serieslist}\n");
                    }
                    output.push('\n');
                }
                super::plan::PlainBlock::Itemize { items } => {
                    output.push_str("\\begin{itemize}[leftmargin=*]\n");
                    for item in items {
                        output.push_str("\\item ");
                        for (position, runs) in item.iter().enumerate() {
                            if position > 0 {
                                output.push_str("\n\n");
                            }
                            prose_inline(&mut output, runs);
                        }
                        output.push('\n');
                    }
                    output.push_str("\\end{itemize}\n\n");
                }
                super::plan::PlainBlock::Table(table) => {
                    output.push_str(&super::latex::grid(table));
                    output.push_str("\n\n");
                }
                super::plan::PlainBlock::Equation(eq) => {
                    output.push_str(&super::equation::render_latex(eq));
                    output.push_str("\n\n");
                }
            }
            continue;
        }
        if block.equation {
            let (_, source) = block.equation_pair().expect("checked equation body");
            writeln!(output, "\\[\n{source}.\n\\]\n").expect("string write");
            continue;
        }
        if let Some(depth) = block.depth {
            output.push_str(match depth {
                1 => r"\section*{",
                2 => r"\subsection*{",
                3 => r"\subsubsection*{",
                4 => r"\paragraph*{",
                5 => r"\subparagraph*{",
                _ => r"{\noindent\textbf{",
            });
        }
        prose_inline(&mut output, &block.runs);
        if let Some(depth) = block.depth {
            output.push_str(if depth == 6 { "}\\par}" } else { "}" });
        }
        output.push_str("\n\n");
        if let Some(body) = block.displays.get(&ftoo_manifest::DocumentTarget::Latex) {
            output.push_str(&super::display::render(
                body,
                ftoo_manifest::DocumentTarget::Latex,
            ));
            output.push('\n');
        }
        output.push_str(&super::pending::paragraph(
            block,
            &plan.language,
            ftoo_manifest::DocumentTarget::Latex,
        ));
    }
    if !bibliography.is_empty() {
        output.push_str("\\printbibliography\n");
    }
    output.push_str("\\end{document}\n");
    output
}

pub(super) fn inline(output: &mut String, runs: &[Inline]) {
    emit_inline(output, runs, false);
}
pub(super) fn prose_inline(output: &mut String, runs: &[Inline]) {
    emit_inline(output, runs, true);
}
#[allow(clippy::too_many_lines)] // Each admitted inline kind keeps its checked TeX spelling in one dispatch.
fn emit_inline(output: &mut String, runs: &[Inline], prose: bool) {
    let mut commented = false;
    for run in runs {
        if matches!(run, Inline::Text(value) if value.is_empty()) {
            continue;
        }
        let previous_comment = std::mem::replace(&mut commented, false);
        match run {
            Inline::Text(value) => {
                let value = if previous_comment && let Some(rest) = value.strip_prefix(' ') {
                    output.push_str(r"\space{}");
                    rest
                } else {
                    value
                };
                output.push_str(&escaped(value, prose));
            }
            Inline::Tag {
                handle,
                label,
                token,
                ..
            } => {
                let handle = handle_argument(handle);
                writeln!(output, "\\FtdocTag{{{handle}}}{{{token}}}% label {label}")
                    .expect("string write");
                commented = true;
            }
            Inline::PaperTag {
                value,
                mint,
                source_command,
                star,
                ..
            } => {
                write!(
                    output,
                    "\\{}{}{{{}}}",
                    if mint.is_some() {
                        "handle"
                    } else if source_command.as_deref() == Some("\\ptg") {
                        "ptg"
                    } else {
                        "ftag"
                    },
                    if source_command.is_some() && *star {
                        "*"
                    } else {
                        ""
                    },
                    value.key
                )
                .expect("string write");
            }
            Inline::DocumentaryPaperTag {
                value,
                source_command,
                star,
                ..
            } => {
                write!(
                    output,
                    "{source_command}{}{{{}}}",
                    if *star { "*" } else { "" },
                    value.key
                )
                .expect("string write");
            }
            Inline::See {
                label,
                source_command,
                ..
            } => {
                write!(
                    output,
                    "{}{{{label}}}",
                    source_command.as_deref().unwrap_or("\\see")
                )
                .expect("string write");
            }
            Inline::Virtue {
                word, companion, ..
            } => {
                let command = if *companion { "papervirtue" } else { "virtue" };
                write!(output, "\\{command}{{{word}}}").expect("string write");
            }
            Inline::Math { latex, .. } => {
                write!(output, "\\({latex}\\)").expect("string write");
            }
            Inline::Citation {
                text: label,
                identity,
                ..
            } => {
                writeln!(
                    output,
                    "\\FtdocTag{{{}}}{{{}}}% cite {label}",
                    handle_argument(&identity.handle),
                    identity.token
                )
                .expect("string write");
                commented = true;
            }
            Inline::BibliographyCitation { kind, entries, .. } => {
                let command = match kind {
                    ftoo_manifest::BibliographyCitationKind::Parenthetical => "parencite",
                    ftoo_manifest::BibliographyCitationKind::Textual => "textcite",
                };
                write!(
                    output,
                    "\\{command}{{{}}}",
                    entries
                        .iter()
                        .map(|entry| entry.key.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                )
                .expect("string write");
            }
            Inline::Mention { text: value, .. } => {
                write!(output, "\\texttt{{{}}}", text(value)).expect("string write");
            }
            Inline::Styled { kind, children, .. } => {
                if *kind == super::plan::StyleKind::Gloss {
                    let [
                        term @ ..,
                        Inline::Text(last),
                        Inline::Styled {
                            children: explanation,
                            ..
                        },
                    ] = children.as_slice()
                    else {
                        unreachable!("checked gloss argument boundary")
                    };
                    output.push_str("\\gloss{");
                    emit_inline(output, term, prose);
                    let end = last
                        .strip_suffix('\u{a0}')
                        .expect("checked gloss separator");
                    output.push_str(&escaped(end, prose));
                    output.push_str("}{");
                    emit_inline(output, explanation, prose);
                    output.push('}');
                    continue;
                }
                output.push_str(match *kind {
                    super::plan::StyleKind::GradeWord => "\\gradeword{",
                    super::plan::StyleKind::RegisterName => "\\registername{",
                    super::plan::StyleKind::Quoted => "\\quoted{",
                    super::plan::StyleKind::Gloss | super::plan::StyleKind::Explanation => {
                        unreachable!("paired gloss spelling")
                    }
                    super::plan::StyleKind::Emphasis => "\\emph{",
                    super::plan::StyleKind::Strong => "\\textbf{",
                    super::plan::StyleKind::Smallcaps => "{\\scshape ",
                    super::plan::StyleKind::Regular => "{\\normalfont ",
                });
                emit_inline(output, children, prose);
                output.push('}');
            }
        }
    }
}

pub(super) fn handle_argument(handle: &str) -> String {
    if handle
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b":-/.".contains(&b))
    {
        return handle.into();
    }
    let scalars = handle
        .chars()
        .map(|c| u32::from(c).to_string())
        .collect::<Vec<_>>()
        .join(",");
    format!("\\FtdocHandle{{{scalars}}}")
}

pub(super) fn grid(table: &super::display::Grid) -> String {
    use super::display::Content;
    use std::fmt::Write as _;
    let mut output = String::new();
    if !table.key.is_empty() {
        writeln!(
            output,
            "\\begin{{table}}\n\\caption{{{}}}\\label{{{}}}",
            text(&table.caption),
            table.key
        )
        .unwrap();
    }
    writeln!(output, "\\begin{{tabular}}{{{}}}", table.columns).unwrap();
    let ruled = !table.cells.rows().header.is_empty();
    if ruled {
        output.push_str("\\toprule\n");
    }
    for (index, cells) in table.ordered().enumerate() {
        let parts = cells
            .iter()
            .map(|cell| {
                let value = text(cell.content.value());
                match &cell.content {
                    Content::Strong(_) => format!("\\textbf{{{value}}}"),
                    Content::Link(_, href) => format!("\\href{{{}}}{{{value}}}", text(href)),
                    Content::Group(_) => {
                        format!("\\multicolumn{{{}}}{{l}}{{{value}}}", cell.column_span)
                    }

                    Content::Text(_) => value,
                }
            })
            .collect::<Vec<_>>();
        output.push_str(&parts.join(" & "));
        output.push_str(" \\\\\n");
        if ruled && index == 0 {
            output.push_str("\\midrule\n");
        }
    }
    if ruled {
        output.push_str("\\bottomrule\n");
    }
    output.push_str("\\end{tabular}");
    if !table.key.is_empty() {
        output.push_str("\n\\end{table}");
    }
    output
}

pub(super) fn recover_grid(table: &super::display::Grid, source: &str) -> Option<String> {
    let source = source.trim_end();
    let mut body = source;
    if !table.key.is_empty() {
        body = body
            .strip_prefix(&format!(
                "\\begin{{table}}\n\\caption{{{}}}\\label{{{}}}\n",
                text(&table.caption),
                table.key
            ))?
            .strip_suffix("\n\\end{table}")?;
    }
    let body = body
        .strip_prefix(&format!("\\begin{{tabular}}{{{}}}\n", table.columns))?
        .strip_suffix("\\end{tabular}")?;
    let ruled = !table.cells.rows().header.is_empty();
    let mut lines = body.lines();
    if ruled && lines.next()? != r"\toprule" {
        return None;
    }
    for (index, row) in table.ordered().enumerate() {
        if ruled && index == 1 && lines.next()? != r"\midrule" {
            return None;
        }
        let mut cells = lines.next()?.strip_suffix(r" \\")?.split(" & ");
        for cell in row {
            let actual = cells.next()?;
            let value = match &cell.content {
                super::display::Content::Text(_) => actual,
                super::display::Content::Group(_) => actual
                    .strip_prefix(&format!("\\multicolumn{{{}}}{{l}}{{", cell.column_span))?
                    .strip_suffix('}')?,
                super::display::Content::Strong(_) => {
                    actual.strip_prefix(r"\textbf{")?.strip_suffix('}')?
                }
                super::display::Content::Link(_, href) => actual
                    .strip_prefix(&format!("\\href{{{}}}{{", text(href)))?
                    .strip_suffix('}')?,
            };
            let expected = cell.content.value();
            if value != text(expected) {
                return None;
            }
        }
        if cells.next().is_some() {
            return None;
        }
    }
    if ruled
        && ((table.cells.rows().body.is_empty() && lines.next()? != r"\midrule")
            || lines.next()? != r"\bottomrule")
    {
        return None;
    }
    lines.next().is_none().then(|| source.to_owned())
}
