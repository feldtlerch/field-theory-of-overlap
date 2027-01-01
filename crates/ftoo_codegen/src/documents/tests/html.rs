use super::*;
use std::fmt::Write as _;

const ADR068_INLINE_CASES: &[(&str, &str)] = &[
    ("bare-equality", "g=0"),
    ("coefficient-relation", "2g=0"),
    ("authored-parentheses", "(a+b)"),
    ("invisible-braces", "{a+b}"),
    ("nested-subtraction", "a−(b−c)"),
    ("gradient-left", r"\nabla a\cdot b"),
    ("gradient-right", r"a\cdot\nabla b"),
    ("minus-atom", "−x"),
    ("binary-minus", "a−b"),
    ("grouped-unary", "{−x}"),
    ("adjacent-negation", "{−{−x}}"),
    ("subtract-negative", "a−{−b}"),
    ("script-minus", "x^{−1}"),
    ("minus-fraction", r"{−\frac{1}{2}}"),
    ("roman", r"\mathrm{word}"),
    ("sans", r"\mathsf{x}"),
    ("bold", r"\mathbf{x}"),
    ("calligraphic", r"\mathcal{B}"),
    ("blackboard", r"\mathbb{R}"),
    ("bounded-text", r"\text{two words, here}"),
    ("omega", "ω"),
    ("phi", "ϕ"),
    ("sigma", "σ"),
    ("nested-fraction", r"\frac{\frac{1}{2}}{3}"),
    ("combined-script", "x_{1}^{2}"),
    ("delimiters", r"\left(a+b\right)"),
    ("accent", r"\dot{x}"),
    ("underbrace", r"\underbrace{a+b}_{c}"),
    ("boxed", r"\boxed{x}"),
    ("matrix", r"\begin{pmatrix}a&b\\c&d\end{pmatrix}"),
    ("cases", r"\begin{cases}a&b\\c&d\end{cases}"),
    ("pipe-safe", r"a\vert b"),
];

#[test]
fn support_required_adr068_inline_matrix_probe() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    let mut body =
        String::from("<main><h1 id=\"content\">ADR 068 inline mathematics candidates</h1>");
    for (id, source) in ADR068_INLINE_CASES {
        let markup = notation.mathml_inline(source).unwrap().unwrap();
        let fragment = html_recovery::library_fragment(&markup).unwrap();
        let math = html_recovery::candidate_inline_math(
            &fragment,
            source,
            html_recovery::CandidateMathParent::Paragraph,
        )
        .unwrap();
        let wrapper = super::super::html::Node::Element {
            name: "span".into(),
            attributes: vec![("class".into(), "katex".into())],
            children: vec![math],
        };
        let mut lowered = String::new();
        super::super::html::serialize(&wrapper, &mut lowered);
        write!(body, "<p data-case=\"{id}\">{lowered}</p>").unwrap();
    }
    let specimen = |source: &str, parent| {
        let markup = notation.mathml_inline(source).unwrap().unwrap();
        let fragment = html_recovery::library_fragment(&markup).unwrap();
        let math = html_recovery::candidate_inline_math(&fragment, source, parent).unwrap();
        let mut output = String::new();
        super::super::html::serialize(&math, &mut output);
        output
    };
    let equal = specimen("g=0", html_recovery::CandidateMathParent::ResultBody);
    let pipe = specimen(r"a\vert b", html_recovery::CandidateMathParent::TableCell);
    write!(body, "<div class=\"result\"><p>Then {equal}, nearby.</p></div><ul><li>When {equal}, continue.</li></ul><h4>Case {equal}</h4><table><tbody><tr><td>Side {pipe}.</td></tr></tbody></table>").unwrap();
    body.push_str("</main>");
    let template = include_str!("../../../../../registry/html-mathematics/h4.html");
    let page = template.replacen(
        "<title>A reading</title>",
        "<title>ADR 068 inline mathematics candidates</title>",
        1,
    );
    let page = page.replacen(
        ">A reading</a>",
        ">ADR 068 inline mathematics candidates</a>",
        1,
    );
    let page = page.replacen(
        "</style>",
        "menclose[notation='box']{border:1px solid currentColor;padding:.2em}</style>",
        1,
    );
    let main_start = page.find("<main>").unwrap();
    let main_end = page.find("</main>").unwrap() + "</main>".len();
    let page = format!("{}{}{}", &page[..main_start], body, &page[main_end..]);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../registry/html-mathematics/adr068-inline-matrix.html");
    if std::env::var_os("FTOO_WRITE_ADR068_PROBE").is_some() {
        std::fs::write(&path, &page).unwrap();
    }
    assert_eq!(std::fs::read(path).unwrap(), page.as_bytes());
}

#[test]
fn support_required_adr068_inline_profiles_are_gated_and_exact() {
    use html_recovery::CandidateMathParent as Parent;
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    for (_, source) in ADR068_INLINE_CASES {
        let markup = notation.mathml_inline(source).unwrap().unwrap();
        let fragment = html_recovery::library_fragment(&markup).unwrap();
        assert!(html_recovery::math_profile(&fragment, source).is_some());
        let lowered = html_recovery::math_profile(&fragment, source).unwrap();
        let mut lowered_html = String::new();
        super::super::html::serialize(&lowered, &mut lowered_html);
        match *source {
            r"\mathbf{x}" => {
                assert!(lowered_html.contains("<mi mathvariant=\"normal\">𝐱</mi>"));
            }
            r"\mathcal{B}" => {
                assert!(lowered_html.contains("<mi mathvariant=\"normal\">ℬ</mi>"));
            }
            r"\mathbb{R}" => {
                assert!(lowered_html.contains("<mi mathvariant=\"normal\">ℝ</mi>"));
            }
            r"\dot{x}" => {
                assert!(lowered_html.contains(
                    "<mover accent=\"true\"><mi>x</mi><mo stretchy=\"false\">̇</mo></mover>"
                ));
            }
            _ => {}
        }
        assert!(
            html_recovery::candidate_inline_math(&fragment, source, Parent::Paragraph).is_some()
        );
        let altered = markup.replacen("application/x-tex", "application/x-other", 1);
        let altered = html_recovery::library_fragment(&altered).unwrap();
        assert!(
            html_recovery::candidate_inline_math(&altered, source, Parent::Paragraph).is_none()
        );
        assert!(
            html_recovery::candidate_inline_math(&fragment, "changed-source", Parent::Paragraph)
                .is_none()
        );
        for parent in [
            Parent::ResultBody,
            Parent::ListItem,
            Parent::Heading,
            Parent::TableCell,
        ] {
            assert_eq!(
                html_recovery::candidate_inline_math(&fragment, source, parent).is_some(),
                matches!((parent, *source), (Parent::TableCell, r"a\vert b"))
                    || (source == &"g=0" && !matches!(parent, Parent::TableCell)),
                "{source}"
            );
        }
        assert!(html_recovery::candidate_inline_math(&fragment, source, Parent::Note).is_none());
    }
    let markup = notation.mathml_inline("g=0").unwrap().unwrap();
    for altered in [
        markup
            .replacen("<mrow>", "<mtable>", 1)
            .replacen("</mrow>", "</mtable>", 1),
        markup.replacen("<mi>g</mi>", "<mi data-role=\"unknown\">g</mi>", 1),
        markup.replacen("<mi>g</mi>", "<mi>🚀</mi>", 1),
    ] {
        assert_ne!(altered, markup);
        let fragment = html_recovery::library_fragment(&altered).unwrap();
        assert!(
            html_recovery::candidate_inline_math(&fragment, "g=0", Parent::Paragraph).is_none()
        );
    }
    assert!(!html_recovery::candidate_inline_source(
        "a|b",
        Parent::TableCell
    ));
}

#[test]
fn support_required_observed_parent_blocks_emit_exact_sources() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    let support = support();
    let site = input::site("fixture.toml");
    let math = || plan::Inline::Math {
        definition_site: site.clone(),
        key: "fixture".into(),
        markdown: "g=0".into(),
        latex: "g=0".into(),
        pending: vec![],
        site: site.clone(),
    };
    for kind in ["heading", "list", "result"] {
        let mut plan = prose_plan("Words.");
        plan.blocks[1].paragraph = false;
        match kind {
            "heading" => {
                plan.blocks[1].depth = Some(2);
                plan.blocks[1].runs = vec![plan::Inline::Text("Value ".into()), math()];
            }
            "list" => {
                plan.blocks[1].runs = vec![plan::Inline::Text("List.".into())];
                plan.blocks[1].plain = Some(plan::PlainBlock::Itemize {
                    items: vec![vec![vec![plan::Inline::Text("Value ".into()), math()]]],
                });
            }
            "result" => {
                plan.blocks[1].runs = vec![plan::Inline::Text("Result.".into())];
                plan.blocks[1].result = Some(plan::ResultPlan {
                    grants: Vec::new(),
                    registered: true,
                    kind: plan::ContainerKind::Result(
                        ftoo_manifest::corpus::ResultKind::Definition,
                    ),
                    key: "fixture".into(),
                    title: "A result".into(),
                    number: "2.1".into(),
                    grade: None,
                    grade_gap: false,
                    effects: Vec::new(),
                    children: vec![super::super::equation::ResultChildPlan::Paragraph(vec![
                        plan::Inline::Text("Value ".into()),
                        math(),
                    ])],
                    fragment: "result-fixture".into(),
                });
            }
            _ => unreachable!(),
        }
        assert!(plan::html_gaps(&plan).is_empty(), "{kind}");
        assert!(plan::html_gaps(&plan).is_empty(), "{kind}");
        let prepared = super::super::html::prepare_math(&plan, Some(&notation)).unwrap();
        assert_eq!(prepared.len(), 1, "{kind}");
        let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
        let page = super::super::html::render(&plan, &support, &[], Some(&notation)).unwrap();
        assert!(page.contains("<math "), "{kind}");
        html_recovery::check(&plan, &fonts, &prepared, &[], &page).unwrap();
        let changed = page.replacen("<mi>g</mi>", "<mi>h</mi>", 1);
        assert_ne!(changed, page);
        assert!(html_recovery::check(&plan, &fonts, &prepared, &[], &changed).is_err());
    }
}

#[test]
fn support_required_checked_equation_screens_render_and_refuse_mutations()
-> Result<(), Box<dyn std::error::Error>> {
    use ftoo_manifest::corpus::{EquationContainer, decode_equation};
    fn display_fragment(html: &str) -> &str {
        let begin = html.find("<div class=\"equation\"").unwrap();
        let mut end = begin;
        let mut depth = 0usize;
        loop {
            let open = html[end..].find("<div").map(|offset| end + offset);
            let close = html[end..].find("</div>").map(|offset| end + offset);
            match (open, close) {
                (Some(open), Some(close)) if open < close => {
                    depth += 1;
                    end = open + 4;
                }
                (_, Some(close)) => {
                    depth -= 1;
                    end = close + "</div>".len();
                    if depth == 0 {
                        break;
                    }
                }
                _ => panic!("checked equation has an unclosed container"),
            }
        }
        &html[begin..end]
    }
    let graph = ftoo_manifest::seed()?;
    let book = ftoo_manifest::addressing(&graph)?;
    let catalogue = ftoo_manifest::notation(&book)?;
    crate::notation::with_preparation(None, &catalogue, |notation| -> Result<(), DocumentError> {
        let support = support();
        let mut probe_body =
            String::from("<main><h1 id=\"content\">ADR 068 display candidates</h1>");
        let mut probe_links = Vec::new();
        for (key, source, structure) in [
            (
                "eq:fixture:box",
                r"\begin{equation}\boxed{x}\label{eq:fixture:box}\end{equation}",
                "boxed",
            ),
            (
                "eq:fixture:matrix",
                r"\begin{equation}\begin{pmatrix}a&b\\c&d\end{pmatrix}\label{eq:fixture:matrix}\end{equation}",
                "pmatrix",
            ),
            (
                "eq:fixture:array",
                r"\begin{equation}\begin{array}{c|c|c}a&b&c\\\hline d&e&f\end{array}\label{eq:fixture:array}\end{equation}",
                "array",
            ),
            (
                "eq:fixture:align",
                r"\begin{align}x&y\notag\\[4pt]a&b\label{eq:fixture:align}\end{align}",
                "align",
            ),
            (
                "eq:fixture:split",
                r"\begin{equation}\begin{split}a&b\\c&d\end{split}\label{eq:fixture:split}\end{equation}",
                "split",
            ),
            (
                "eq:fixture:gathered",
                r"\begin{equation}\begin{gathered}a=b\\c=d\end{gathered}\label{eq:fixture:gathered}\end{equation}",
                "gathered",
            ),
            (
                "eq:fixture:cases",
                r"\begin{equation}\begin{cases}a&b\\c&d\end{cases}\label{eq:fixture:cases}\end{equation}",
                "cases",
            ),
            (
                "eq:fixture:smallmatrix",
                r"\begin{equation}\begin{smallmatrix}a&b\\c&d\end{smallmatrix}\label{eq:fixture:smallmatrix}\end{equation}",
                "smallmatrix",
            ),
        ] {
            let path = "synthetic.tex";
            let draft = decode_equation(path, source, 0, &mut |leaf| {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                    .map(|parsed| parsed.draft().clone())
                    .map_err(|error| format!("{error:?}"))
            })
            .unwrap();
            let checked = EquationContainer::admit(draft).unwrap();
            let numbers = BTreeMap::from([(key.to_owned(), "2.3".to_owned())]);
            let sources = BTreeMap::from([(path.to_owned(), source.as_bytes().to_vec())]);
            let eq = super::super::equation::plan_equation(
                super::super::equation::DisplayParent::TopLevel,
                &checked,
                notation,
                None,
                &numbers,
                &sources,
                None,
                &input::site("units/corpus/fixture.toml"),
            )
            .unwrap();
            let mut plan = prose_plan("Words.");
            plan.blocks[1].unit = "sec:corpus:fixture".into();
            plan.blocks[1].site = input::site("units/corpus/fixture.toml");
            plan.blocks[1].paragraph = false;
            plan.blocks[1].runs.clear();
            plan.blocks[1].plain = Some(plan::PlainBlock::Equation(Box::new(eq.clone())));
            assert!(super::super::equation::html_admitted(
                &eq,
                super::super::equation::DisplayParent::TopLevel
            ));
            if structure == "boxed" {
                let mut unseen = eq.clone();
                let super::super::equation::EquationNodePlan::Boxed { child, .. } =
                    &mut unseen.rows[0].cells[0]
                else {
                    panic!("boxed fixture")
                };
                let super::super::equation::EquationNodePlan::Math { run, .. } = child.as_mut()
                else {
                    panic!("boxed leaf")
                };
                let plan::Inline::Math { markdown, .. } = run.as_mut() else {
                    panic!("math run")
                };
                *markdown = "z_9+w_9=0".into();
                let mut refused = prose_plan("Words.");
                refused.blocks[1].paragraph = false;
                refused.blocks[1].runs.clear();
                refused.blocks[1].plain = Some(plan::PlainBlock::Equation(Box::new(unseen)));
                let gaps = plan::html_gaps(&refused);
                assert!(gaps.contains_key(&1));
                assert!(super::super::html::prepare_math(&refused, Some(notation)).is_err());
                refused.screen.as_mut().unwrap().html_gaps = gaps;
                let prepared = super::super::html::prepare_math(&refused, Some(notation))?;
                let fonts = super::super::html::load_fonts(&refused, &support)?;
                let page = super::super::html::render(&refused, &support, &[], Some(notation))?;
                assert!(!page.contains(super::super::html::EQUATION_LAYOUT_CSS));
                html_recovery::check(&refused, &fonts, &prepared, &[], &page)?;
            }
            let mut nested = prose_plan("Words.");
            nested.blocks[1].unit = "result:fixture:one".into();
            nested.blocks[1].site = input::site("units/corpus/fixture.toml");
            nested.blocks[1].paragraph = false;
            nested.blocks[1].runs.clear();
            nested.blocks[1].result = Some(plan::ResultPlan {
                grants: Vec::new(),
                registered: true,
                kind: plan::ContainerKind::Result(ftoo_manifest::corpus::ResultKind::Definition),
                key: "fixture".into(),
                title: "A result".into(),
                number: "2.1".into(),
                grade: None,
                grade_gap: false,
                effects: Vec::new(),
                children: vec![super::super::equation::ResultChildPlan::Equation(
                    eq.clone(),
                )],
                fragment: "result-fixture".into(),
            });
            assert!(plan::html_gaps(&plan).is_empty());
            let observed = matches!(structure, "boxed" | "pmatrix" | "array" | "align" | "cases");
            let shape = plan::check_excerpt_shape(&plan, &plan.blocks[0].site);
            let admission = super::super::markdown::check_math_admission(&plan);
            if observed {
                shape?;
                admission?;
            } else {
                assert!(shape.is_err());
                assert!(admission.is_err());
            }
            plan::check_public_anchors(&plan)?;
            let markdown = super::super::equation::render_markdown(&eq);
            assert_eq!(markdown.matches("(2.3)").count(), 1);
            assert_eq!(markdown.matches("id=\"equation-").count(), 1);
            assert!(!markdown.contains(key));
            assert!(markdown.contains(structure));
            assert!(super::super::equation::recover_markdown(&markdown, &eq).is_some());
            for changed in [
                markdown.replace("(2.3)", "(2.4)"),
                markdown.replace("id=\"equation-", "id=\"wrong-"),
                markdown.replace(structure, "flattened"),
            ] {
                assert!(super::super::equation::recover_markdown(&changed, &eq).is_none());
            }
            let prepared = super::super::html::prepare_math(&plan, Some(notation))?;
            let fonts = super::super::html::load_fonts(&plan, &support)?;
            let html = super::super::html::render(&plan, &support, &[key], Some(notation))?;
            let display = display_fragment(&html);
            let id = display
                .split("id=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            probe_links.push(id.to_owned());
            write!(
                probe_body,
                "<section><h2>{structure}</h2>{display}</section>"
            )
            .unwrap();
            assert!(html.contains(super::super::html::EQUATION_LAYOUT_CSS));
            assert!(html.contains(".equation>.equation-row>.equation-cell{min-width:0;overflow-x:auto;overflow-y:hidden;padding-block:2px}"));
            assert!(html.contains(".grid>.equation-row>.equation-cell{display:table-cell"));
            let changed_css = html.replacen(
                ".equation>.equation-row>.equation-cell{min-width:0;overflow-x:auto",
                ".equation>.equation-row>.equation-cell{min-width:auto;overflow-x:visible",
                1,
            );
            assert_ne!(changed_css, html);
            assert!(html_recovery::check(&plan, &fonts, &prepared, &[key], &changed_css).is_err());
            assert_eq!(html.matches("id=\"equation-").count(), 1);
            assert_eq!(html.matches("(2.3)").count(), 1);
            assert!(!html.contains(key));
            if structure == "array" {
                assert!(html.contains("data-columns=\"c|c|c\""));
                assert!(html.contains("data-align=\"c\" data-sep=\"l\""));
                assert!(html.contains("class=\"array-rule\""));
            }
            html_recovery::check(&plan, &fonts, &prepared, &[key], &html)?;
            if structure == "boxed" {
                assert!(plan::html_gaps(&nested).contains_key(&1));
                assert!(plan::check_excerpt_shape(&nested, &nested.blocks[0].site).is_err());
                assert!(super::super::markdown::check_math_admission(&nested).is_err());
            }
            for changed in [
                html.replacen("id=\"equation-", "id=\"wrong-", 1),
                html.replacen("(2.3)", "(2.4)", 1),
                if structure == "boxed" {
                    html.replacen("class=\"boxed\"", "class=\"flattened\"", 1)
                } else {
                    html.replacen(
                        &format!("data-kind=\"{structure}\""),
                        "data-kind=\"flattened\"",
                        1,
                    )
                },
            ] {
                assert!(html_recovery::check(&plan, &fonts, &prepared, &[key], &changed).is_err());
            }
        }
        super::super::equation::STANDALONE.set(true);
        for (file, key) in [
            ("front.tex", "eq:gen:trich"),
            ("partD.tex", "eq:pr:span-proof"),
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
            let draft = decode_equation(&path, &source, begin, &mut |leaf| {
                ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                    .map(|parsed| parsed.draft().clone())
                    .map_err(|error| format!("{error:?}"))
            })
            .unwrap();
            let checked = EquationContainer::admit(draft).unwrap();
            let numbers = BTreeMap::from([(key.to_owned(), "2.4".to_owned())]);
            let sources = BTreeMap::from([(path.clone(), source.into_bytes())]);
            let eq = super::super::equation::plan_equation(
                super::super::equation::DisplayParent::TopLevel,
                &checked,
                notation,
                None,
                &numbers,
                &sources,
                None,
                &input::site(&path),
            )
            .unwrap();
            let mut plan = prose_plan("Words.");
            plan.blocks[1].unit = format!("sec:fixture:{key}");
            plan.blocks[1].site = input::site(&path);
            plan.blocks[1].paragraph = false;
            plan.blocks[1].runs.clear();
            plan.blocks[1].plain = Some(plan::PlainBlock::Equation(Box::new(eq)));
            let prepared = super::super::html::prepare_math(&plan, Some(notation))?;
            let fonts = super::super::html::load_fonts(&plan, &support)?;
            let html = super::super::html::render(&plan, &support, &[key], Some(notation))?;
            html_recovery::check(&plan, &fonts, &prepared, &[key], &html)?;
            write!(
                probe_body,
                "<section><h2>{file}: {key}</h2>{}</section>",
                display_fragment(&html)
            )
            .unwrap();
        }
        super::super::equation::STANDALONE.set(false);
        let part_b = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../documents/paper/parts/partB.tex"),
        )
        .unwrap();
        let bottomrule = part_b.find(r"\bottomrule").unwrap();
        assert!(
            decode_equation(
                "documents/paper/parts/partB.tex",
                &part_b,
                bottomrule,
                &mut |_| Err("table rule is not an equation".into())
            )
            .is_err()
        );
        let part_d = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../documents/paper/parts/partD.tex"),
        )
        .unwrap();
        let span = part_d.find(r"\label{eq:pr:span}").unwrap();
        let span_begin = part_d[..span].rfind(r"\begin{equation}").unwrap();
        assert!(
            decode_equation(
                "documents/paper/parts/partD.tex",
                &part_d,
                span_begin,
                &mut |leaf| {
                    ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                        .map(|parsed| parsed.draft().clone())
                        .map_err(|error| format!("{error:?}"))
                }
            )
            .is_err()
        );
        let appendices = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../documents/paper/parts/appendices.tex"),
        )
        .unwrap();
        let component = appendices.find(r"\label{eq:recov:component}").unwrap();
        let component_begin = appendices[..component].rfind(r"\begin{equation}").unwrap();
        assert!(
            decode_equation(
                "documents/paper/parts/appendices.tex",
                &appendices,
                component_begin,
                &mut |leaf| {
                    ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                        .map(|parsed| parsed.draft().clone())
                        .map_err(|error| format!("{error:?}"))
                }
            )
            .is_err()
        );
        let stand = part_b.find(r"\label{eq:dyn:stand}").unwrap();
        let stand_begin = part_b[..stand].rfind(r"\begin{equation}").unwrap();
        assert!(
            decode_equation(
                "documents/paper/parts/partB.tex",
                &part_b,
                stand_begin,
                &mut |leaf| {
                    ftoo_manifest::ParsedAssemblyMath::parse_corpus_display(&catalogue, leaf)
                        .map(|parsed| parsed.draft().clone())
                        .map_err(|error| format!("{error:?}"))
                }
            )
            .is_err()
        );
        probe_body.push_str("<p>References: ");
        for id in &probe_links {
            write!(probe_body, "<a href=\"#{id}\">Eq. 2.3</a> ").unwrap();
        }
        probe_body.push_str("</p></main>");
        let template = include_str!("../../../../../registry/html-mathematics/h4.html");
        let page = template
            .replacen(
                "<title>A reading</title>",
                "<title>ADR 068 display candidates</title>",
                1,
            )
            .replacen(">A reading</a>", ">ADR 068 display candidates</a>", 1)
            .replacen(
                "</style>",
                &format!("{}</style>", super::super::html::EQUATION_LAYOUT_CSS),
                1,
            );
        let main_start = page.find("<main>").unwrap();
        let main_end = page.find("</main>").unwrap() + "</main>".len();
        let page = format!("{}{}{}", &page[..main_start], probe_body, &page[main_end..]);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../registry/html-mathematics/adr068-display-matrix.html");
        if std::env::var_os("FTOO_WRITE_ADR068_PROBE").is_some() {
            std::fs::write(&path, &page).unwrap();
        }
        assert_eq!(std::fs::read(path).unwrap(), page.as_bytes());
        Ok(())
    })?;
    Ok(())
}

fn flow_probe_page(candidate: bool) -> String {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    let unit: toml_edit::DocumentMut =
        include_str!("../../../../../units/statements/explainer-overlap-flow.toml")
            .parse()
            .unwrap();
    let source = unit["unit"]["math"]["flow"].as_str().unwrap();
    let parsed = ftoo_manifest::parse_assembly_display_math(&catalogue, source).unwrap();
    let checked = notation
        .check_document_expression(parsed.into_draft())
        .unwrap();
    let rendered = checked
        .render_display(ftoo_manifest::RenderTarget::Unicode)
        .unwrap();
    assert!(rendered.is_display());
    let historical = rendered.source().replacen(r"\;−\;", r"\;-\;", 1);
    assert_ne!(historical, rendered.source());
    let source = if candidate {
        rendered.source()
    } else {
        &historical
    };
    let returned = notation
        .mathml_display(&format!("{source}."))
        .unwrap()
        .unwrap();
    let fragment = html_recovery::library_fragment(&returned).unwrap();
    let mut canonical = String::new();
    super::super::html::serialize(&fragment, &mut canonical);
    assert!(canonical.contains("display=\"block\""));
    let start = canonical.find("<math ").unwrap();
    let end = canonical.find("</math>").unwrap() + "</math>".len();
    let math = &canonical[start..end];
    let template = include_str!("../../../../../registry/html-mathematics/h4.html");
    let style = ".equation-probe{max-width:100%;min-width:0;overflow-x:auto} .equation-probe:focus-visible{outline:3px solid #a34500;outline-offset:3px} .equation-probe math{font-family:'Pagella Math',math} ";
    let page = template
        .replacen(
            "<title>A reading</title>",
            "<title>Explainer flow display probe</title>",
            1,
        )
        .replacen(">A reading</a>", ">Explainer flow display probe</a>", 1)
        .replacen("</style>", &format!("{style}</style>"), 1);
    let main_start = page.find("<main>").unwrap();
    let main_end = page.find("</main>").unwrap() + "</main>".len();
    let body = format!(
        "<main><h1 id=\"content\">Explainer flow display probe</h1><p>The complete unnumbered flow follows.</p><div class=\"equation-probe\" tabindex=\"0\">{math}</div><p>The stop belongs to the display.</p></main>"
    );
    let page = format!("{}{}{}", &page[..main_start], body, &page[main_end..]);
    page
}

#[test]
fn support_required_complete_flow_display_probe() {
    assert_eq!(
        flow_probe_page(false).as_bytes(),
        include_bytes!("../../../../../registry/html-mathematics/explainer-flow.html")
    );
}

#[test]
fn support_required_candidate_flow_display_probe() {
    let page = flow_probe_page(true);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../registry/html-mathematics/adr068-explainer-flow.html");
    if std::env::var_os("FTOO_WRITE_ADR068_PROBE").is_some() {
        std::fs::write(&path, &page).unwrap();
    }
    assert_eq!(std::fs::read(path).unwrap(), page.as_bytes());
}

#[test]
fn support_required_observed_flow_display_emits_and_recovers() {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    let unit: toml_edit::DocumentMut =
        include_str!("../../../../../units/statements/explainer-overlap-flow.toml")
            .parse()
            .unwrap();
    let authored = unit["unit"]["math"]["flow"].as_str().unwrap();
    let parsed = ftoo_manifest::parse_assembly_display_math(&catalogue, authored).unwrap();
    let checked = notation
        .check_document_expression(parsed.into_draft())
        .unwrap();
    let expanded = checked
        .render_display(ftoo_manifest::RenderTarget::Unicode)
        .unwrap();
    let site = input::site("units/statements/explainer-overlap-flow.toml");
    let mut plan = prose_plan("Words.");
    plan.blocks[1].unit = "eq:explainer:overlap-flow".into();
    plan.blocks[1].paragraph = false;
    plan.blocks[1].equation = true;
    plan.blocks[1].site = site.clone();
    plan.blocks[1].runs = vec![
        plan::Inline::Math {
            definition_site: site.clone(),
            key: "flow".into(),
            markdown: expanded.source().into(),
            latex: authored.into(),
            pending: vec![],
            site: site.clone(),
        },
        plan::Inline::Text(".".into()),
    ];
    let historical = expanded.source().replacen(r"\;−\;", r"\;-\;", 1);
    assert!(html_recovery::admitted_flow_source(&historical));
    assert!(html_recovery::admitted_flow_source(expanded.source()));
    assert!(super::super::html::realizable_equation(&plan.blocks[1]));
    assert!(super::super::html::realizable_equation(&plan.blocks[1]));
    let support = support();
    let prepared = super::super::html::prepare_math(&plan, Some(&notation)).unwrap();
    assert_eq!(prepared.len(), 1);
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], Some(&notation)).unwrap();
    assert!(rendered.contains("<div class=\"equation\" tabindex=\"0\"><math "));
    assert!(!rendered.contains("This passage is not yet available in this rendering."));
    html_recovery::check(&plan, &fonts, &prepared, &[], &rendered).unwrap();
    for (mutated, aspect) in [
        (
            rendered.replacen("tabindex=\"0\"", "tabindex=\"-1\"", 1),
            "HTML equation boundary",
        ),
        (
            rendered.replacen("<mo>×</mo>", "<mo>÷</mo>", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen("<mi mathvariant=\"normal\">.</mi>", "", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen(
                &format!("{}.</annotation>", expanded.source()),
                &format!("{}x.</annotation>", expanded.source()),
                1,
            ),
            "HTML mathematical annotation",
        ),
        (
            rendered.replacen(
                &format!("{}.</annotation>", expanded.source()),
                &format!("{}</annotation>", expanded.source()),
                1,
            ),
            "HTML mathematical annotation",
        ),
        (
            rendered.replacen(
                ".equation:focus-visible{outline:3px",
                ".equation:focus-visible{outline:1px",
                1,
            ),
            "HTML equation layout and focus",
        ),
    ] {
        assert_ne!(
            mutated, rendered,
            "{aspect} mutation must change emitted HTML"
        );
        let error = html_recovery::check(&plan, &fonts, &prepared, &[], &mutated).unwrap_err();
        assert!(format!("{error:?}").contains(aspect), "{error:?}");
    }
    let error = super::super::html::render(&plan, &support, &[], None).unwrap_err();
    assert!(format!("{error:?}").contains("prepared notation adapter"));
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let prepared_documents = super::super::prepare_documents(&root, &support).unwrap();
    let html = prepared_documents
        .artifacts()
        .iter()
        .find(|artifact| artifact.path() == "generated/documents/explainer-pilot/en.html")
        .unwrap();
    assert!(
        std::str::from_utf8(html.bytes())
            .unwrap()
            .contains("<div class=\"equation\" tabindex=\"0\"><math ")
    );
    assert_eq!(prepared_documents.html_gap_rows().len(), 1);
    assert_eq!(
        prepared_documents.html_gap_rows()[0].unit,
        "sec:coda:audit-bottoms"
    );
    plan.blocks[1].unit = "eq:fixture:unadmitted-flow".into();
    assert!(!super::super::html::realizable_equation(&plan.blocks[1]));
    let gaps = plan::html_gaps(&plan);
    assert_eq!(gaps.len(), 1);
    assert!(gaps.contains_key(&1));
    plan.screen.as_mut().unwrap().html_gaps = gaps;
    let selected =
        std::collections::BTreeMap::from([(plan.document.clone(), vec![DocumentOutput::Html])]);
    let rows = super::super::html_gap_rows(&[plan], &selected);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].unit, "eq:fixture:unadmitted-flow");
    assert_eq!(rows[0].block, 1);
    assert_eq!(rows[0].inline_kind, "mathematics");
}

fn support() -> NativeSupport {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    NativeSupport::from_environment(&root).unwrap()
}

fn prose_plan(text: &str) -> plan::DocumentPlan {
    let graph = ftoo_manifest::seed().unwrap();
    let book = reader_fixture_book(&graph);
    let mut plan = fixture_plan_from_text(&book, text);
    let site = input::site("fixture.toml");
    plan.blocks[0].paragraph = true;
    plan.blocks.insert(
        0,
        plan::Block {
            pending_names: std::collections::BTreeMap::default(),
            displays: std::collections::BTreeMap::default(),
            unit: "sec:fixture:heading".into(),
            depth: Some(1),
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: site.clone(),
            runs: vec![plan::Inline::Text("A reading".into())],
        },
    );
    plan.screen = Some(plan::ScreenPlan {
        gaps: vec![
            plan::ScreenGap {
                position: GapPosition::Before,
                message: "Earlier content is unavailable.".into(),
                site: site.clone(),
                boundaries: vec![],
            },
            plan::ScreenGap {
                position: GapPosition::After,
                message: "Later content is unavailable.".into(),
                site,
                boundaries: vec![],
            },
        ],
        refrains: vec![],
        index: vec![],
        html_gaps: std::collections::BTreeMap::new(),
        end_matter: vec![],
    });
    plan
}

#[test]
fn part_heading_uses_title_address_and_sets_end_matter_level() {
    let mut plan = prose_plan("Words.");
    let part = &mut plan.blocks[1];
    part.unit = format!("sec:corpus:{}", "a".repeat(64));
    part.depth = Some(1);
    part.paragraph = false;
    part.runs = vec![plan::Inline::Text("The heart".into())];
    assert_eq!(plan::end_matter_heading_depth(&plan), 1);
    assert_eq!(
        plan::heading_fragment(&plan, &plan.blocks[1]).unwrap(),
        "the-heart"
    );
    plan::check_public_anchors(&plan).unwrap();

    plan.blocks[1].runs = vec![plan::Inline::Text("References".into())];
    let error = plan::check_public_anchors(&plan).unwrap_err();
    assert!(format!("{error:?}").contains("DuplicatePublicAnchor"));

    plan.blocks[1].runs = vec![plan::Inline::Text("Content".into())];
    let error = plan::check_public_anchors(&plan).unwrap_err();
    assert!(format!("{error:?}").contains("DuplicatePublicAnchor"));

    plan.blocks[1].unit = "sec:labelled-part".into();
    assert_eq!(
        plan::heading_fragment(&plan, &plan.blocks[1]).unwrap(),
        plan::public_fragment(&plan, &plan.blocks[1].site, "sec:labelled-part").unwrap()
    );
}

#[test]
fn support_required_explanation_recovery_binds_the_second_slot() {
    use ftoo_manifest::corpus::{SlotBlock, SlotDraft, SlotRun, admit_slot};

    let id = format!("sec:corpus:{}", "b".repeat(64));
    let second = admit_slot(
        SlotDraft {
            schema: 1,
            id: id.clone(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Paragraph {
                runs: vec![SlotRun::Text("Original sentence.".into())],
            }],
        },
        "units/corpus/fixture.toml",
        |_, _, _| false,
    )
    .unwrap();
    let site = input::site(second.source());
    let first = format!("sec:corpus:{}", "a".repeat(64));
    let mut plan = prose_plan("Original sentence.");
    plan.blocks[1].unit = format!("{first}::paragraph:0");
    let mut later = prose_plan("Original sentence.").blocks.pop().unwrap();
    later.unit = format!("{id}::paragraph:0");
    later.runs = vec![
        plan::Inline::Text("Term.\u{a0}".into()),
        plan::Inline::Styled {
            kind: plan::StyleKind::Explanation,
            children: vec![plan::Inline::Text("Meaning.".into())],
            child_sites: vec![site.clone()],
            site,
        },
    ];
    plan.blocks.push(later);
    plan.screen.as_mut().unwrap().gaps[1].position = GapPosition::Between;
    plan.screen.as_mut().unwrap().gaps[1].message.clear();
    plan.screen.as_mut().unwrap().gaps.push(plan::ScreenGap {
        position: GapPosition::After,
        message: "Later content is unavailable.".into(),
        site: input::site("fixture.toml"),
        boundaries: vec![],
    });
    let page = super::super::html::render(&plan, &support(), &[], None).unwrap();
    let recover = |html: &str| html_recovery::slot_html_text(&plan, &second, html, &[]);
    assert_eq!(recover(&page).unwrap(), "Term.\u{a0}(Meaning.)");
    for changed in [
        page.replace("<small>(", "<small>["),
        page.replace("Term.\u{a0}", "Term. "),
        page.replace("em>Meaning.", "strong>Meaning.")
            .replace("/em>", "/strong>"),
    ] {
        assert_ne!(changed, page);
        let reason = format!("{:?}", recover(&changed).unwrap_err());
        assert!(reason.contains(id.as_str()), "{reason}");
        assert!(reason.contains(second.source()), "{reason}");
        assert!(reason.contains("blocks[0]"), "{reason}");
        assert!(!reason.contains(first.as_str()), "{reason}");
    }
}

#[test]
fn support_required_corpus_paragraph_recovery_uses_plan_position() {
    use ftoo_manifest::corpus::{SlotBlock, SlotDraft, SlotRun, admit_slot};

    let id = format!("sec:corpus:{}", "a".repeat(64));
    let slot = admit_slot(
        SlotDraft {
            schema: 1,
            id: id.clone(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Paragraph {
                runs: vec![SlotRun::Text("Original sentence.".into())],
            }],
        },
        "units/corpus/fixture.toml",
        |_, _, _| false,
    )
    .unwrap();
    let mut plan = prose_plan("Original sentence.");
    plan.blocks[1].unit = format!("{id}::paragraph:0");
    let mut later = prose_plan("Later sentence.").blocks.pop().unwrap();
    later.unit = "later".into();
    later.runs = vec![plan::Inline::Text("Later sentence.".into())];
    plan.blocks.push(later);
    plan.screen.as_mut().unwrap().gaps[1].position = GapPosition::Between;
    plan.screen.as_mut().unwrap().gaps[1].message.clear();
    plan.screen.as_mut().unwrap().gaps.push(plan::ScreenGap {
        position: GapPosition::After,
        message: "Later content is unavailable.".into(),
        site: input::site("fixture.toml"),
        boundaries: vec![],
    });
    let rendered = super::super::html::render(&plan, &support(), &[], None).unwrap();
    assert_eq!(
        html_recovery::slot_html_text(&plan, &slot, &rendered, &[]).unwrap(),
        "Original sentence."
    );
    let moved = rendered
        .replacen(">Original sentence.</p>", ">Moved sentence.</p>", 1)
        .replacen(">Later sentence.</p>", ">Original sentence.</p>", 1);
    assert_ne!(moved, rendered);
    assert!(
        format!(
            "{:?}",
            html_recovery::slot_html_text(&plan, &slot, &moved, &[]).unwrap_err()
        )
        .contains("HTML corpus paragraph position")
    );

    let site = input::site("fixture.toml");
    let mut preceded = prose_plan("Original sentence.");
    preceded.blocks[1].unit = format!("{id}::paragraph:0");
    preceded.blocks.insert(
        1,
        plan::Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: "sec:fixture:prior-refrain".into(),
            depth: None,
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: site.clone(),
            runs: vec![plan::Inline::Text("Prior refrain.".into())],
        },
    );
    let screen = preceded.screen.as_mut().unwrap();
    screen.gaps.insert(
        1,
        plan::ScreenGap {
            position: GapPosition::Between,
            message: String::new(),
            site: site.clone(),
            boundaries: vec![],
        },
    );
    screen.refrains.push(plan::ScreenRefrain {
        handle: "sec:record-limit".into(),
        bound_label: "sec:coda:record-limit".into(),
        fragment: "sec-crecord--limit".into(),
        quotation: None,
        site,
        binding_site: None,
    });
    let with_refrain = super::super::html::render(&preceded, &support(), &[], None).unwrap();
    assert_eq!(
        html_recovery::slot_html_text(&preceded, &slot, &with_refrain, &[]).unwrap(),
        "Original sentence."
    );
}

#[test]
fn support_required_corpus_math_uses_checked_plan_position() {
    use ftoo_manifest::corpus::{SlotBlock, SlotDraft, SlotRun, admit_slot};
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    let id = format!("sec:corpus:{}", "b".repeat(64));
    let slot = admit_slot(
        SlotDraft {
            schema: 1,
            id: id.clone(),
            document: "paper-pilot".into(),
            composition: "corpus-slot".into(),
            language: "en".into(),
            paper_mint: None,
            handle_mints: Vec::new(),
            equation_mints: Vec::new(),
            blocks: vec![SlotBlock::Paragraph {
                runs: vec![
                    SlotRun::Text("First ".into()),
                    SlotRun::Math {
                        source: "c_1".into(),
                    },
                    SlotRun::Text(" follows.".into()),
                ],
            }],
        },
        "units/corpus/fixture.toml",
        |_, _, _| false,
    )
    .unwrap();
    let site = input::site("units/corpus/fixture.toml");
    let math = plan::slot_inline_checked(
        "c_1",
        site.child("source"),
        site.child("runs").child("1"),
        "corpus_math_1".into(),
        &notation,
        plan::SlotInlineOwner {
            document: "paper-pilot",
            unit: &id,
            language: "en",
        },
    )
    .unwrap();
    let mut plan = prose_plan("First follows.");
    plan.blocks[1].unit = format!("{id}::paragraph:0");
    plan.blocks[1].runs = vec![
        plan::Inline::Text("First ".into()),
        math,
        plan::Inline::Text(" follows.".into()),
    ];
    let (rendered, prepared) =
        super::super::html::render_with_prepared(&plan, &support(), &[], Some(&notation)).unwrap();
    assert_eq!(prepared.len(), 1);
    let fragment = super::super::corpus::fragment(&slot, &plan.blocks[1..2]).unwrap();
    assert!(fragment.contains('$'));
    assert!(fragment.contains('c'));
    let markdown = super::super::markdown::render(&plan);
    assert!(markdown.contains("{c}_{1}"));
    assert_eq!(
        html_recovery::slot_html_text(&plan, &slot, &rendered, &prepared).unwrap(),
        "First  follows."
    );
    let changed = rendered.replacen("follows.", "moves.", 1);
    assert!(html_recovery::slot_html_text(&plan, &slot, &changed, &prepared).is_err());
    let mut prepared_node = String::new();
    super::super::html::serialize(&prepared[0].node, &mut prepared_node);
    let changed = rendered.replacen(&prepared_node, "<span>wrong presentation</span>", 1);
    assert!(html_recovery::slot_html_text(&plan, &slot, &changed, &prepared).is_err());
    let changed = rendered.replacen("annotation", "wrong-annotation", 1);
    assert!(html_recovery::slot_html_text(&plan, &slot, &changed, &prepared).is_err());
}

#[test]
fn support_required_corpus_heading_and_styled_space_recover_at_their_positions() {
    let support = support();
    let mut plan = prose_plan("Ties. Start with two lives.");
    let site = input::site("units/corpus/explainer-plain.toml");
    plan.blocks.insert(
        1,
        plan::Block {
            pending_names: BTreeMap::new(),
            displays: BTreeMap::new(),
            unit: "sec:explainer:plain".into(),
            depth: Some(2),
            quotation: false,
            paragraph: false,
            equation: false,
            econ: None,
            result: None,
            plain: None,
            site: site.clone(),
            runs: vec![plan::Inline::Text("The Whole Idea, in Plain Words".into())],
        },
    );
    plan.blocks[2].runs = vec![
        plan::Inline::Styled {
            kind: plan::StyleKind::Strong,
            children: vec![plan::Inline::Text("Ties.".into())],
            child_sites: vec![site.clone()],
            site: site.clone(),
        },
        plan::Inline::Text(" Start with two lives.".into()),
    ];
    plan.screen.as_mut().unwrap().gaps.insert(
        1,
        plan::ScreenGap {
            position: GapPosition::Between,
            message: String::new(),
            site,
            boundaries: vec![],
        },
    );
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    assert!(rendered.contains("<h2 id=\"sec-cexplainer-cplain\">The Whole Idea, in Plain Words</h2><p><strong>Ties.</strong> Start with two lives.</p>"));
    html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
    for (changed, aspect) in [
        (
            rendered.replacen(
                "The Whole Idea, in Plain Words</h2>",
                "The Whole Notion, in Plain Words</h2>",
                1,
            ),
            "HTML inline text or identity",
        ),
        (
            rendered.replacen(" Start with two lives.", " Begin with two lives.", 1),
            "HTML inline text or identity",
        ),
        (
            rendered.replacen("<strong>Ties.</strong> Start", "<em>Ties.</em> Start", 1),
            "HTML style boundary",
        ),
    ] {
        let error = html_recovery::check(&plan, &fonts, &[], &[], &changed).unwrap_err();
        assert!(format!("{error:?}").contains(aspect), "{error:?}");
    }
}

#[test]
fn support_required_html_virtue_link_recovers_its_destination_style_and_word() {
    let support = support();
    let mut plan = prose_plan("Words.");
    plan.blocks[1].runs = vec![
        plan::Inline::Text("The ".into()),
        plan::Inline::Virtue {
            word: "wonder".into(),
            companion: false,
            first_use: false,
            key: "v:wonder".into(),
            semantic: "sem:weld:wonder".into(),
            owner: "paper-pilot".into(),
            language: "en".into(),
            fragment: "virtue-wonder".into(),
            site: input::site("virtue-html.toml"),
        },
        plan::Inline::Text(".".into()),
    ];
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
    let link =
        "<a href=\"../paper-pilot/en.html#virtue-wonder\"><strong><em>wonder</em></strong></a>";
    assert!(rendered.contains(link));
    for (changed, reason) in [
        (
            link.replace("#virtue-wonder", "#virtue-beauty"),
            "HTML virtue link",
        ),
        (
            link.replace(
                "<strong><em>wonder</em></strong>",
                "<em><strong>wonder</strong></em>",
            ),
            "HTML virtue strong",
        ),
        (
            link.replace("wonder</em>", "beauty</em>"),
            "HTML virtue word",
        ),
    ] {
        let mutation = rendered.replacen(link, &changed, 1);
        let fault = html_recovery::check(&plan, &fonts, &[], &[], &mutation).unwrap_err();
        assert!(format!("{fault:?}").contains(reason), "{fault:?}");
    }
}

#[test]
fn support_required_corpus_reference_links_recover_text_and_destination() {
    let support = support();
    for (command, visible) in [("\\see", "→ appendix G"), ("\\zcref", "appendix G")] {
        let mut plan = prose_plan("Words.");
        plan.blocks[1].runs = vec![
            plan::Inline::Text("See ".into()),
            plan::Inline::See {
                label: "app:self-limit".into(),
                source_command: Some(command.into()),
                locator: "appendix G".into(),
                owner: "paper-pilot".into(),
                language: "en".into(),
                fragment: "method-self-limit".into(),
                site: input::site("reference-html.toml"),
            },
            plan::Inline::Text(".".into()),
        ];
        let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
        let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
        html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
        let link = format!("<a href=\"../paper-pilot/en.html#method-self-limit\">{visible}</a>");
        assert!(rendered.contains(&link));
        for (changed, reason) in [
            (
                link.replace("#method-self-limit", "#another"),
                "HTML reference",
            ),
            (link.replace(visible, "changed"), "HTML reference"),
            (String::new(), "HTML inline text or identity"),
        ] {
            let mutation = rendered.replacen(&link, &changed, 1);
            let fault = html_recovery::check(&plan, &fonts, &[], &[], &mutation).unwrap_err();
            assert!(format!("{fault:?}").contains(reason), "{fault:?}");
        }
    }
}

fn math(site: UnitSite) -> plan::Inline {
    plan::Inline::Math {
        definition_site: site.clone(),
        key: "x".into(),
        markdown: "x".into(),
        latex: "x".into(),
        pending: vec![],
        site,
    }
}

fn economics_test_tags(site: &ftoo_manifest::UnitSite) -> (plan::Inline, plan::Inline) {
    let evidence = ftoo_manifest::PaperEvidenceSite {
        file: "reader-tags.toml".into(),
        line: 1,
    };
    let tag = plan::Inline::PaperTag {
        value: ftoo_manifest::PaperTagValue {
            key: "J:occ".into(),
            spelling: "J:occ".into(),
            target: "sem:joint:occupancy".into(),
            target_kind: "node".into(),
            lookup_site: evidence.clone(),
            alias_site: None,
            declaration_sites: vec![evidence],
        },
        mint: None,
        source_command: None,
        star: false,
        site: site.clone(),
    };
    let documentary = plan::Inline::DocumentaryPaperTag {
        value: ftoo_manifest::DocumentaryPaperTagValue {
            key: "g:knock".into(),
            spelling: "g:knock".into(),
            target: "g:knock".into(),
            lookup_site: ftoo_manifest::PaperEvidenceSite {
                file: "documents/paper-build/reader-tags.toml".into(),
                line: 1,
            },
            declaring_owner: "documents/paper/parts/front.tex".into(),
            confirmation: "dec:reader:confirmed-tags".into(),
        },
        source_command: r"\ftag".into(),
        star: false,
        site: site.clone(),
    };
    (tag, documentary)
}

#[test]
fn economics_emission_refuses_unreviewed_runs() {
    use plan::{Inline, StyleKind};
    assert!(!plan::observing_fixture());
    let mut document = prose_plan("Body");
    let block = &mut document.blocks[1];
    let site = input::site("units/statements/econ-pow.toml");
    let mut emit = |run: Inline, corpus| {
        block.runs = vec![run];
        super::super::econ_fragment_body(block, corpus)
    };
    let math = |source: &str, owner: &str| Inline::Math {
        definition_site: site.clone(),
        key: "sample".into(),
        markdown: source.into(),
        latex: source.into(),
        pending: Vec::new(),
        site: input::site(owner),
    };
    let style = |kind, children: Vec<Inline>| Inline::Styled {
        kind,
        child_sites: vec![site.clone(); children.len()],
        children,
        site: site.clone(),
    };
    let (tag, documentary) = economics_test_tags(&site);
    let bare = math("w", &site.file);
    for good in [
        tag.clone(),
        bare.clone(),
        style(StyleKind::Emphasis, vec![Inline::Text("one".into())]),
        style(StyleKind::Strong, vec![Inline::Text("two".into())]),
    ] {
        assert!(emit(good.clone(), true).is_ok());
        assert!(emit(good, false).is_err());
    }
    assert!(emit(documentary, true).is_err());
    let mut changed = tag.clone();
    let Inline::PaperTag { star, .. } = &mut changed else {
        unreachable!()
    };
    *star = true;
    assert!(emit(changed, true).is_err());
    let mut changed = tag.clone();
    let Inline::PaperTag { mint, .. } = &mut changed else {
        unreachable!()
    };
    *mint = Some("owner".into());
    assert!(emit(changed, true).is_err());
    assert!(emit(math("w", "other.toml"), true).is_err());
    for source in [
        "x",
        "ww",
        r"\leanbare",
        r"\anchormetric",
        r"\dimwelfare",
        r"\dimratio",
        r"(\horizon,\welfarescale)",
    ] {
        assert!(emit(math(source, &site.file), true).is_err());
    }
    for kind in [
        StyleKind::Gloss,
        StyleKind::Quoted,
        StyleKind::GradeWord,
        StyleKind::RegisterName,
        StyleKind::Smallcaps,
        StyleKind::Regular,
    ] {
        assert!(emit(style(kind, vec![Inline::Text("test".into())]), true).is_err());
    }
    let citation = Inline::BibliographyCitation {
        kind: ftoo_manifest::BibliographyCitationKind::Textual,
        entries: vec![],
        label: String::new(),
        site: site.clone(),
    };
    for kind in [StyleKind::Emphasis, StyleKind::Strong] {
        for children in [
            vec![],
            vec![citation.clone()],
            vec![tag.clone()],
            vec![bare.clone()],
            vec![style(kind, vec![Inline::Text("nested".into())])],
            vec![Inline::Text("--".into())],
            vec![Inline::Text("{".into())],
        ] {
            assert!(emit(style(kind, children), true).is_err());
        }
    }
    assert_eq!(
        emit(
            style(StyleKind::Strong, vec![Inline::Text("a—b".into())]),
            true
        )
        .unwrap(),
        r"\textbf{a---b}"
    );
}

#[test]
fn support_required_real_econ_box_recovery_refuses_changed_html_and_markdown_title() {
    let source: toml_edit::DocumentMut =
        include_str!("../../../../../units/statements/coda-flourishing-pole.toml")
            .parse()
            .unwrap();
    let unit = &source["unit"];
    let econ = &unit["econ"];
    let title = econ["title"]["en"].as_str().unwrap();
    let body = unit["texts"]["en"].as_str().unwrap();
    let (before, after) = body.split_once("@parencite{a:sencapability}").unwrap();
    assert!(!after.contains("@parencite{"));
    let entry = super::super::bibliography::Entry {
        key: "a:sencapability".into(),
        author: "Sen, Amartya".into(),
        year: "1999".into(),
        title: "Development as Freedom".into(),
        details: super::super::bibliography::Details::Book {
            publisher: "Oxford University Press".into(),
            address: "Oxford".into(),
            doi: None,
        },
        raw: String::new(),
        label: "A. Sen 1999".into(),
        anchor: "bibliography-sen-1999".into(),
        note: None,
    };
    let mut plan = prose_plan("Words.");
    plan.document = "paper-pilot".into();
    let block = &mut plan.blocks[1];
    block.unit = unit["id"].as_str().unwrap().into();
    block.site = input::site("units/statements/coda-flourishing-pole.toml");
    block.paragraph = true;
    block.econ = Some(plan::EconPlan {
        target: unit["documentary-targets"]["box"].as_str().unwrap().into(),
        target_identity: "sem:membrane:capability".into(),
        title: title.into(),
        number: "22.1".into(),
        reference: econ["reference"].as_str().unwrap().into(),
        reference_identity: "sem:operator:moral-baseline".into(),
        departure: econ["departure"].as_str().unwrap().into(),
        departure_identity: "sem:departure:annex".into(),
        stops_at: econ["stops-at"]["en"].as_str().unwrap().into(),
        citations: vec!["a:sencapability".into()],
        fragment: super::super::destinations::econ_fragment(title).unwrap(),
    });
    block.runs = vec![
        plan::Inline::Text(before.into()),
        plan::Inline::BibliographyCitation {
            kind: ftoo_manifest::BibliographyCitationKind::Parenthetical,
            entries: vec![entry.clone()],
            label: "(A. Sen 1999)".into(),
            site: block.site.clone(),
        },
        plan::Inline::Text(after.into()),
    ];
    plan.screen
        .as_mut()
        .unwrap()
        .end_matter
        .push(plan::ScreenEndMatter::References(vec![entry]));
    let support = support();
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let html = super::super::html::render(&plan, &support, &[], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &[], &html).unwrap();
    let heading = format!("Economics 22.1. {title}");
    assert!(html.contains(&heading));
    let changed = html.replacen(&heading, "Economics 22.1. Changed title", 1);
    assert!(
        format!(
            "{:?}",
            html_recovery::check(&plan, &fonts, &[], &[], &changed).unwrap_err()
        )
        .contains("HTML econ number and title")
    );
    let markdown = super::super::markdown::render(&plan);
    plan::check_emission(&plan, &markdown, ftoo_manifest::DocumentTarget::Markdown).unwrap();
    let changed = markdown.replacen(&heading, "Economics 22.1. Changed title", 1);
    assert_ne!(changed, markdown);
    assert!(
        plan::check_emission(&plan, &changed, ftoo_manifest::DocumentTarget::Markdown).is_err()
    );

    let block = &mut plan.blocks[1];
    block.runs.insert(
        0,
        plan::Inline::Styled {
            kind: plan::StyleKind::Gloss,
            children: vec![plan::Inline::Text("Compare".into())],
            child_sites: vec![block.site.clone()],
            site: block.site.clone(),
        },
    );
    let annotated = super::super::markdown::render(&plan);
    assert!(annotated.contains("-->\n\n<!-- semantic gloss -->\nCompare<!-- /semantic gloss -->"));
    let reader = super::super::markdown::erase_annotations(&annotated).unwrap();
    let original = super::super::markdown::erase_annotations(&markdown).unwrap();
    assert_eq!(
        reader,
        original.replacen(")</p>\n\n", ")</p>\n\nCompare", 1)
    );
}

#[test]
fn html_gap_planning_uses_nested_realizability() {
    let site = input::site("gap-plan.toml");
    let mut plan = prose_plan("Words.");
    plan.blocks[1].runs.push(math(site.clone()));
    assert!(plan::html_gaps(&plan).contains_key(&1));
    assert_eq!(
        super::super::html::unrealizable_kinds(&plan.blocks[1].runs, true),
        std::collections::BTreeSet::from(["mathematics"])
    );
    let mut admitted = math(site.clone());
    let plan::Inline::Math { markdown, .. } = &mut admitted else {
        unreachable!()
    };
    *markdown = COEFFICIENT.into();
    plan.blocks[1].runs = vec![admitted.clone()];
    assert!(plan::html_gaps(&plan).is_empty());
    assert!(super::super::html::unrealizable_kinds(&plan.blocks[1].runs, true).is_empty());
    plan.blocks[1].paragraph = false;
    assert!(plan::html_gaps(&plan).contains_key(&1));
    plan.blocks[1].paragraph = true;
    plan.blocks[1].runs = vec![plan::Inline::Styled {
        kind: plan::StyleKind::Emphasis,
        children: vec![admitted],
        child_sites: vec![site.clone()],
        site: site.clone(),
    }];
    assert!(plan::html_gaps(&plan).contains_key(&1));
    plan.blocks[1].runs = vec![plan::Inline::BibliographyCitation {
        kind: ftoo_manifest::BibliographyCitationKind::Parenthetical,
        entries: vec![],
        label: "Andreoni 1990".into(),
        site: site.clone(),
    }];
    assert!(plan::html_gaps(&plan).is_empty());
    assert!(super::super::html::unrealizable_kinds(&plan.blocks[1].runs, true).is_empty());
    plan.blocks[1].runs = vec![plan::Inline::Styled {
        kind: plan::StyleKind::Emphasis,
        children: vec![plan::Inline::Mention {
            text: "code".into(),
            site: site.clone(),
        }],
        child_sites: vec![site.clone()],
        site,
    }];
    assert!(plan::html_gaps(&plan).is_empty());
}

#[test]
fn support_required_bibliography_note_tags_round_trip_on_both_screens() {
    use super::super::{bibliography, html, markdown, registry};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lookup = registry::CheckedPaperLookup::check(&root).unwrap();
    let source = include_str!("../../../../../documents/paper/references.bib");
    let site = input::site("references.bib");
    let kind = ftoo_manifest::BibliographyCitationKind::Parenthetical;
    let entries: Vec<_> = [
        "a:kamenica",
        "a:grossmanstiglitz",
        "a:goodhart",
        "a:goodwin",
        "a:rusbult",
        "a:internality",
        "a:lemons",
        "a:sybil",
        "foil:duhem",
        "foil:quine",
    ]
    .into_iter()
    .map(|key| {
        bibliography::resolve_with_lookup(source, "", key, &site, kind, Some(&lookup)).unwrap()
    })
    .collect();
    let mut plan = prose_plan("Words.");
    plan.blocks[1].runs = vec![plan::Inline::BibliographyCitation {
        kind,
        label: bibliography::citation_label(kind, &entries),
        entries: entries.clone(),
        site,
    }];
    plan.screen.as_mut().unwrap().end_matter = vec![plan::ScreenEndMatter::References(entries)];
    let known = &["e:colour", "e:hayek"];
    let (annotated, reader) = markdown::emit(&plan, known).unwrap();
    let check =
        |text: &str| plan::check_emission(&plan, text, ftoo_manifest::DocumentTarget::Markdown);
    check(&annotated).unwrap();
    let support = support();
    let fonts = html::load_fonts(&plan, &support).unwrap();
    let rendered = html::render(&plan, &support, known, None).unwrap();
    let recover = |text: &str| html_recovery::check(&plan, &fonts, &[], known, text);
    recover(&rendered).unwrap();
    for &key in known {
        let start = annotated.find(&format!("{key}<!-- label ")).unwrap() + key.len();
        let end = start + annotated[start..].find("-->").unwrap() + 3;
        assert!(check(&format!("{}{}", &annotated[..start], &annotated[end..])).is_err());
        assert!(reader.contains(key));
        assert!(markdown::check_reader(&plan, &format!("{reader} {key}"), known).is_err());
        let span = format!("<span class=\"bibnote-tag\">{key}</span>");
        assert!(rendered.contains(&span));
        assert!(recover(&rendered.replace(&span, key)).is_err());
        assert!(recover(&rendered.replace(&span, &format!("{span}{key}"))).is_err());
    }
}

#[test]
fn support_required_html_bibliography_links_and_entries_recover_by_position() {
    let support = support();
    let site = input::site("bibliography-html.toml");
    let source = include_str!("../../../../../documents/paper/references.bib");
    let first = super::super::bibliography::resolve(source, "a:andreoni", &site).unwrap();
    let mut second = first.clone();
    second.key = "a:second".into();
    second.author = "Bell, Example".into();
    second.year = "1991".into();
    second.label = "Bell 1991".into();
    second.anchor = "bibliography-bell-1991".into();
    let entries = vec![first.clone(), second.clone()];
    let mut plan = prose_plan("Words.");
    plan.screen.as_mut().unwrap().end_matter =
        vec![plan::ScreenEndMatter::References(entries.clone())];
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    for kind in [
        ftoo_manifest::BibliographyCitationKind::Parenthetical,
        ftoo_manifest::BibliographyCitationKind::Textual,
    ] {
        plan.blocks[1].runs = vec![
            plan::Inline::Text("See ".into()),
            plan::Inline::BibliographyCitation {
                kind,
                entries: entries.clone(),
                label: super::super::bibliography::citation_label(kind, &entries),
                site: site.clone(),
            },
            plan::Inline::Text(".".into()),
        ];
        let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
        html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
        let first_piece = super::super::bibliography::screen_citation_piece(kind, &first);
        let second_piece = super::super::bibliography::screen_citation_piece(kind, &second);
        let first_link = format!("<a href=\"#{}\">{}</a>", first.anchor, first_piece);
        let second_link = format!("<a href=\"#{}\">{}</a>", second.anchor, second_piece);
        let first_row = format!(
            "<p><a id=\"{}\"></a>{}</p>",
            first.anchor,
            super::super::bibliography::screen_text(&first)
        );
        let second_row = format!(
            "<p><a id=\"{}\"></a>{}</p>",
            second.anchor,
            super::super::bibliography::screen_text(&second)
        );
        let check = |changed: &str, aspect: &str| {
            assert_ne!(changed, rendered);
            let error = html_recovery::check(&plan, &fonts, &[], &[], changed).unwrap_err();
            assert!(format!("{error:?}").contains(aspect), "{error:?}");
        };
        check(
            &rendered.replacen(&first_link, "", 1),
            "HTML bibliography citation link inventory",
        );
        check(
            &rendered.replacen(
                &first_link,
                &first_link.replace(&first.anchor, "missing"),
                1,
            ),
            "HTML bibliography citation destination",
        );
        check(
            &rendered.replacen(
                &first_link,
                &first_link.replace(&first_piece, "Changed 1990"),
                1,
            ),
            "HTML bibliography citation label",
        );
        let pair = format!("{first_link}; {second_link}");
        check(
            &rendered.replacen(&pair, &format!("{second_link}; {first_link}"), 1),
            "HTML bibliography citation destination",
        );
        let end = if kind == ftoo_manifest::BibliographyCitationKind::Parenthetical {
            ")</span>"
        } else {
            "</span>"
        };
        let invented = format!("{}{first_link}</span>", end.trim_end_matches("</span>"));
        check(
            &rendered.replacen(end, &invented, 1),
            "HTML bibliography citation link inventory",
        );
        let actual_kind = if kind == ftoo_manifest::BibliographyCitationKind::Parenthetical {
            "parenthetical"
        } else {
            "textual"
        };
        check(
            &rendered.replacen(
                &format!("data-kind=\"{actual_kind}\""),
                "data-kind=\"changed\"",
                1,
            ),
            "HTML bibliography citation kind",
        );
        check(
            &rendered.replacen(&first_row, "", 1),
            "HTML bibliography entry anchor",
        );
        check(
            &rendered.replacen(
                &format!("{first_row}{second_row}"),
                &format!("{second_row}{first_row}"),
                1,
            ),
            "HTML bibliography entry anchor",
        );
        check(
            &rendered.replacen(
                &first_row,
                &first_row.replace(&first.title, "Changed title"),
                1,
            ),
            "HTML bibliography entry text",
        );
        check(
            &rendered.replacen(&second_row, &format!("{second_row}{first_row}"), 1),
            "HTML end-matter inventory",
        );
        check(
            &rendered.replacen(
                "<h2 id=\"references\">References</h2>",
                "<h2 id=\"wrong\">References</h2>",
                1,
            ),
            "HTML bibliography heading anchor",
        );
        check(
            &rendered.replacen(
                "<h2 id=\"references\">References</h2>",
                "<h2 id=\"references\">Other works</h2>",
                1,
            ),
            "HTML bibliography heading text",
        );
        let section = format!("<h2 id=\"references\">References</h2>{first_row}{second_row}");
        check(
            &rendered.replacen(&section, "", 1),
            "HTML bibliography heading position",
        );
        let final_gap = "<p class=\"gap\">Later content is unavailable.</p>";
        check(
            &rendered.replacen(
                &format!("{final_gap}{section}"),
                &format!("{section}{final_gap}"),
                1,
            ),
            "HTML final gap",
        );
        check(
            &rendered.replacen(&second_row, "", 1),
            "HTML bibliography entry inventory",
        );
    }
    let Some(plan::ScreenEndMatter::References(planned)) =
        plan.screen.as_mut().unwrap().end_matter.get_mut(0)
    else {
        panic!("planned References section")
    };
    planned[0].title = "A changed work".into();
    let error = super::super::html::prose_only(&plan).unwrap_err();
    assert!(
        format!("{error:?}")
            .contains("HTML bibliography end-matter entries derived from citations"),
        "{error:?}"
    );
    let Some(plan::ScreenEndMatter::References(planned)) =
        plan.screen.as_mut().unwrap().end_matter.get_mut(0)
    else {
        panic!("planned References section")
    };
    planned[0].title = first.title.clone();
    let end_matter = std::mem::take(&mut plan.screen.as_mut().unwrap().end_matter);
    let error = super::super::html::prose_only(&plan).unwrap_err();
    assert!(
        format!("{error:?}").contains("HTML References section for bibliography citations"),
        "{error:?}"
    );
    plan.screen.as_mut().unwrap().end_matter = end_matter;
    let Some(plan::ScreenEndMatter::References(planned)) =
        plan.screen.as_mut().unwrap().end_matter.get_mut(0)
    else {
        panic!("planned References section")
    };
    let anchor = planned[0].anchor.clone();
    planned[1].anchor = anchor;
    let error = plan::check_public_anchors(&plan).unwrap_err();
    assert!(
        format!("{error:?}").contains("DuplicatePublicAnchor"),
        "{error:?}"
    );
}

#[test]
fn support_required_html_bibliography_note_emphasis_recovers() {
    let support = support();
    let site = input::site("bibliography-note.toml");
    let source = include_str!("../../../../../documents/paper/references.bib");
    let entry = super::super::bibliography::resolve(source, "foil:duhem", &site).unwrap();
    let mut plan = prose_plan("Words.");
    plan.screen.as_mut().unwrap().end_matter =
        vec![plan::ScreenEndMatter::References(vec![entry.clone()])];
    plan.blocks[1].runs = vec![plan::Inline::BibliographyCitation {
        kind: ftoo_manifest::BibliographyCitationKind::Textual,
        entries: vec![entry.clone()],
        label: super::super::bibliography::citation_label(
            ftoo_manifest::BibliographyCitationKind::Textual,
            &[entry],
        ),
        site,
    }];
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    assert!(rendered.contains("<em>La Théorie Physique: son objet et sa structure</em>"));
    html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
    let changed = rendered
        .replace("<em>La Théorie", "<span>La Théorie")
        .replace("sa structure</em>", "sa structure</span>");
    assert!(html_recovery::check(&plan, &fonts, &[], &[], &changed).is_err());
}

#[test]
fn support_required_html_paper_tag_span_allows_following_punctuation_only_when_planned() {
    let support = support();
    let site = input::site("paper-tag-html.toml");
    let evidence = ftoo_manifest::PaperEvidenceSite {
        file: "documents/paper-build/paper-tags.tsv".into(),
        line: 6,
    };
    let mut plan = prose_plan("Words.");
    plan.blocks[1].runs = vec![
        plan::Inline::Text("is ".into()),
        plan::Inline::PaperTag {
            value: ftoo_manifest::PaperTagValue {
                key: "J:occ".into(),
                spelling: "J:occ".into(),
                target: "sem:joint:occupancy".into(),
                target_kind: "node".into(),
                lookup_site: evidence.clone(),
                alias_site: None,
                declaration_sites: vec![evidence],
            },
            mint: None,
            source_command: None,
            star: false,
            site,
        },
        plan::Inline::Text(": yes.".into()),
    ];
    let rendered = super::super::html::render(&plan, &support, &["J:occ"], None).unwrap();
    assert!(rendered.contains("is J:occ: yes."));
    plan.blocks[1].runs[2] = plan::Inline::Text(":x yes.".into());
    let error = super::super::html::render(&plan, &support, &["J:occ"], None).unwrap_err();
    assert!(
        format!("{error:?}").contains("HTML reader label literal"),
        "{error:?}"
    );
    plan.blocks[1].runs = vec![plan::Inline::Text("is J:occ: yes.".into())];
    let error = super::super::html::render(&plan, &support, &["J:occ"], None).unwrap_err();
    assert!(format!("{error:?}").contains("HTML reader label literal"));
}

#[test]
fn top_level_display_keeps_the_appendix_scope_gap() {
    use super::super::equation::{EquationNodePlan, EquationPlan, EquationRowPlan};
    use ftoo_manifest::corpus::{EquationKind, RowGap, Site, Suppression};
    let site = Site {
        path: "fixture.tex".into(),
        start_byte: 0,
        end_byte: 1,
        start_line: 1,
        end_line: 1,
    };
    let mut run = math(input::site("fixture.toml"));
    let plan::Inline::Math { latex, .. } = &mut run else {
        unreachable!()
    };
    *latex = r"\lean{i}{j}=\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}} {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}} =\cos\angle(\caringcovector{i}{j},\,\feelingcovector{j}),\qquad\dimratio,\quad".into();
    let equation = EquationPlan {
        layout: ftoo_manifest::corpus::DisplayLayout::default(),
        kind: EquationKind::Equation,
        starred: false,
        rows: vec![EquationRowPlan {
            cells: vec![EquationNodePlan::Math {
                run: Box::new(run),
                site: site.clone(),
            }],
            gap: RowGap::None,
            suppression: Suppression::None,
            label: None,
            label_command: None,
            tag: None,
            number: Some("18.1".into()),
            fragment: None,
            site: site.clone(),
        }],
        checking: vec![],
        site,
        inline: vec![],
    };
    assert!(super::super::equation::scoped_display(&equation));
    assert!(super::super::equation::html_admitted(
        &equation,
        super::super::equation::DisplayParent::TopLevel
    ));
    let mut plan = prose_plan("Words.");
    plan.blocks[1].plain = Some(plan::PlainBlock::Equation(Box::new(equation)));
    let gaps = plan::html_gaps(&plan);
    assert!(gaps.contains_key(&1));
    plan.screen.as_mut().unwrap().html_gaps = gaps;
    super::super::html::prose_only(&plan).unwrap();
    plan.screen.as_mut().unwrap().html_gaps.clear();
    assert!(super::super::html::prose_only(&plan).is_err());
}

#[test]
fn html_admission_refuses_gap_plan_disagreement_at_block() {
    let mut plan = prose_plan("Words.");
    let site = plan.blocks[1].site.clone();
    plan.blocks[1].runs.push(math(site.clone()));
    let error = super::super::html::prose_only(&plan).unwrap_err();
    assert!(format!("{error:?}").contains("checked HTML block realization and notice inventory"));
    let DocumentError::Assembly(errors) = error else {
        panic!("gap plan disagreement")
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(site.clone())
    );
    let gaps = plan::html_gaps(&plan);
    plan.screen.as_mut().unwrap().html_gaps = gaps;
    plan.blocks[1].runs = vec![plan::Inline::Text("Words.".into())];
    let error = super::super::html::prose_only(&plan).unwrap_err();
    let DocumentError::Assembly(errors) = error else {
        panic!("gap plan disagreement")
    };
    assert_eq!(errors.diagnostics()[0].site, AssemblySite::Source(site));
}

#[test]
fn support_required_html_swapped_notice_and_block_refuses() {
    let support = support();
    let mut plan = prose_plan("First words.");
    let site = input::site("second-block.toml");
    plan.blocks.push(plan::Block {
        pending_names: std::collections::BTreeMap::new(),
        displays: std::collections::BTreeMap::new(),
        unit: "sec:fixture:second".into(),
        depth: None,
        quotation: false,
        paragraph: true,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: site.clone(),
        runs: vec![plan::Inline::Text("Second words.".into())],
    });
    plan.blocks[1].runs.push(math(site.clone()));
    let gaps = plan::html_gaps(&plan);
    let screen = plan.screen.as_mut().unwrap();
    screen.html_gaps = gaps;
    screen.gaps.insert(
        1,
        plan::ScreenGap {
            position: GapPosition::Between,
            message: "Middle content is unavailable.".into(),
            site,
            boundaries: vec![],
        },
    );
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
    let notice = "<p class=\"gap\">This passage is not yet available in this rendering.</p>";
    let swapped = rendered
        .replacen(notice, "<p>First words. x</p>", 1)
        .replacen("<p>Second words.</p>", notice, 1);
    let error = html_recovery::check(&plan, &fonts, &[], &[], &swapped).unwrap_err();
    assert!(format!("{error:?}").contains("HTML withheld block boundary"));
}

#[test]
fn support_required_html_prose_round_trip_and_mutations() {
    let support = support();
    let plan = prose_plan("See @emphasis{strong words} beside `dec:fixture:source`.");
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered =
        super::super::html::render(&plan, &support, &["dec:fixture:source"], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &["dec:fixture:source"], &rendered).unwrap();
    let paragraph_start = rendered.find("<p>See ").unwrap();
    let paragraph_end = paragraph_start + rendered[paragraph_start..].find("</p>").unwrap() + 4;
    let invented_notice = rendered.replacen(
        &rendered[paragraph_start..paragraph_end],
        "<p class=\"gap\">This passage is not yet available in this rendering.</p>",
        1,
    );
    let error = html_recovery::check(
        &plan,
        &fonts,
        &[],
        &["dec:fixture:source"],
        &invented_notice,
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("HTML paragraph boundary"));
    assert!(rendered.contains("<em>strong words</em>"));
    assert!(!rendered.contains("dec:fixture:source"));
    assert!(!rendered.contains("#missing-"));
    assert!(!rendered.contains("Unavailable in this rendering"));
    assert!(rendered.contains("font-family:'Pagella'"));
    assert!(!rendered.contains("font-family:&"));
    assert!(rendered.contains("<title>A reading</title>"));
    assert!(
        rendered
            .contains("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">")
    );
    assert!(rendered.contains("outline:3px solid #a34500"));
    let mut font_changed = rendered.as_bytes().to_vec();
    let face_at = rendered.find("base64,").unwrap() + "base64,".len();
    font_changed[face_at] = if font_changed[face_at] == b'A' {
        b'B'
    } else {
        b'A'
    };
    let font_changed = String::from_utf8(font_changed).unwrap();
    let licence_start = rendered
        .find("<pre data-file=\"GUST-FONT-LICENSE.txt\">")
        .unwrap();
    let licence_end =
        rendered[licence_start..].find("</pre>").unwrap() + licence_start + "</pre>".len();
    let licence_entry = &rendered[licence_start..licence_end];
    for (changed, aspect) in [
        (
            rendered.replacen("<em>strong words</em>", "<em>strong</em> words", 1),
            "HTML style boundary",
        ),
        (
            rendered.replacen(
                "<section id=\"coverage\"><p>",
                "<section id=\"coverage\"><p>Changed ",
                1,
            ),
            "HTML coverage declaration",
        ),
        (
            rendered.replacen(
                "<p class=\"gap\">Earlier content is unavailable.",
                "<p class=\"gap\">Earlier material is unavailable.",
                1,
            ),
            "HTML gap sentence",
        ),
        (font_changed, "HTML font byte identity"),
        (
            rendered.replacen("max-width:46rem", "max-width:47rem", 1),
            "HTML stylesheet layout and fallback",
        ),
        (
            rendered.replacen("'Pagella',serif;max-width", "'Other',serif;max-width", 1),
            "HTML stylesheet layout and fallback",
        ),
        (
            rendered.replacen(
                "<title>A reading</title>",
                "<title>Other reading</title>",
                1,
            ),
            "HTML title text",
        ),
        (
            rendered.replacen("width=device-width, initial-scale=1", "width=980", 1),
            "HTML viewport",
        ),
        (
            rendered.replacen("outline:3px solid #a34500", "outline:1px solid #a34500", 1),
            "HTML stylesheet layout and fallback",
        ),
        (
            rendered.replacen("preliminary version", "final version", 1),
            "HTML licence bytes",
        ),
        (
            rendered.replacen(licence_entry, "", 1),
            "HTML licence inventory",
        ),
        (
            rendered.replacen("font-family:'Pagella'", "font-family:'Other'", 1),
            "HTML font family or face declaration",
        ),
        (
            rendered.replacen("font-family:'Pagella'", "font-family:&#39;Pagella&#39;", 1),
            "HTML stylesheet raw text",
        ),
        (
            rendered.replacen("strong words", "dec:fixture:source", 1),
            "HTML reader label literal",
        ),
        (
            rendered.replacen("href=\"#content\"", "href=\"dec:fixture:source\"", 1),
            "HTML reader label literal",
        ),
        (
            rendered.replacen("A reading</title>", "A&#x27;reading</title>", 1),
            "HTML syntax",
        ),
        (
            rendered.replacen("<p class=\"gap\">", "<p class=\"gap\"/>", 1),
            "HTML syntax",
        ),
        (
            rendered.replacen("<html lang=\"en\">", "<html lang =\"en\">", 1),
            "HTML syntax",
        ),
    ] {
        assert_ne!(
            changed, rendered,
            "mutation must change the generated HTML: {aspect}"
        );
        let error = html_recovery::check(&plan, &fonts, &[], &["dec:fixture:source"], &changed)
            .unwrap_err();
        assert!(format!("{error:?}").contains(aspect), "{aspect}: {error:?}");
    }
    let mut absent_face = fonts;
    absent_face.0.pop();
    let error = html_recovery::check(&plan, &absent_face, &[], &["dec:fixture:source"], &rendered)
        .unwrap_err();
    assert!(format!("{error:?}").contains("HTML font inventory"));
}

#[test]
fn support_required_html_published_excerpt_content_and_faces() {
    let support = support();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let prepared = prepare_documents(&root, &support).unwrap();
    let artifact = |path: &str| {
        prepared
            .artifacts()
            .iter()
            .find(|artifact| artifact.path() == path)
            .unwrap()
            .bytes()
    };
    let paper = std::str::from_utf8(artifact("generated/documents/paper-pilot/en.html")).unwrap();
    let explainer =
        std::str::from_utf8(artifact("generated/documents/explainer-pilot/en.html")).unwrap();
    assert_eq!(paper.matches("@font-face").count(), 5);
    assert_eq!(explainer.matches("@font-face").count(), 4);
    assert!(paper.contains("code{font-family:'Inconsolata'"));
    assert!(!explainer.contains("code{font-family:'Inconsolata'"));
    assert!(explainer.contains("<div class=\"equation\" tabindex=\"0\"><math "));
    assert!(paper.contains("by raising <math xmlns=\"http://www.w3.org/1998/Math/MathML\""));
    assert!(paper.contains("the fact is the shadow the principle casts"));
    assert!(paper.contains("id=\"sec-crecord--limit\""));
    assert!(explainer.contains("The record can watch the hand’s tremor turning."));
    assert!(explainer.contains("href=\"../paper-pilot/en.html#sec-crecord--limit\""));
    let prepared = prepare_documents(&root, &support).unwrap();
    let explainer = prepared
        .artifacts()
        .iter()
        .find(|artifact| artifact.path() == "generated/documents/explainer-pilot/en.html")
        .unwrap();
    let html = std::str::from_utf8(explainer.bytes()).unwrap();
    assert_eq!(html.matches("@font-face").count(), 4);
    assert!(html.contains("<div class=\"equation\" tabindex=\"0\"><math "));
}

#[test]
fn support_required_html_nested_styles_and_quotation_destination() {
    let support = support();
    let mut plan = prose_plan("Words.");
    let site = input::site("fixture.toml");
    plan.blocks[1].runs = vec![plan::Inline::Styled {
        kind: plan::StyleKind::Strong,
        children: vec![
            plan::Inline::Text("A ".into()),
            plan::Inline::Styled {
                kind: plan::StyleKind::Emphasis,
                children: vec![plan::Inline::Text("B".into())],
                child_sites: vec![site.clone()],
                site: site.clone(),
            },
            plan::Inline::Mention {
                text: "token".into(),
                site: site.clone(),
            },
        ],
        child_sites: vec![site.clone(), site.clone(), site.clone()],
        site: site.clone(),
    }];
    for (kind, word) in [
        (plan::StyleKind::Smallcaps, "Small"),
        (plan::StyleKind::Regular, "Plain"),
    ] {
        plan.blocks[1].runs.push(plan::Inline::Styled {
            kind,
            children: vec![plan::Inline::Text(word.into())],
            child_sites: vec![site.clone()],
            site: site.clone(),
        });
    }
    plan.blocks.push(plan::Block {
        pending_names: std::collections::BTreeMap::default(),
        displays: std::collections::BTreeMap::default(),
        unit: "sec:fixture:quotation".into(),
        depth: None,
        quotation: true,
        paragraph: false,
        equation: false,
        econ: None,
        result: None,
        plain: None,
        site: site.clone(),
        runs: vec![plan::Inline::Text("Closing words.".into())],
    });
    let screen = plan.screen.as_mut().unwrap();
    screen.gaps.push(plan::ScreenGap {
        position: GapPosition::After,
        message: "Later content is unavailable.".into(),
        site: site.clone(),
        boundaries: vec![],
    });
    screen.refrains.push(plan::ScreenRefrain {
        handle: "sec:record-limit".into(),
        bound_label: "sec:coda:record-limit".into(),
        fragment: "sec-crecord--limit".into(),
        quotation: Some(plan::ScreenQuotation {
            owner_document: "paper-pilot".into(),
            language: "en".into(),
            reader_path: "generated/documents/paper-pilot/en.md".into(),
            fragment: "sec-crecord--limit".into(),
            href: "../paper-pilot/en.md#sec-crecord--limit".into(),
            owner_site: site.clone(),
        }),
        site,
        binding_site: None,
    });
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let mut selected =
        std::collections::BTreeMap::from([("paper-pilot".to_owned(), vec![DocumentOutput::Html])]);
    let mut owner = prose_plan("Owner words.");
    owner.document = "paper-pilot".into();
    owner.blocks[1].paragraph = false;
    owner
        .screen
        .as_mut()
        .unwrap()
        .refrains
        .push(plan::ScreenRefrain {
            handle: "sec:record-limit".into(),
            bound_label: "sec:coda:record-limit".into(),
            fragment: "sec-crecord--limit".into(),
            quotation: None,
            site: input::site("owner.toml"),
            binding_site: None,
        });
    super::super::html::check_destinations(&plan, std::slice::from_ref(&owner), &selected).unwrap();
    owner.blocks[1].runs.push(math(input::site("owner.toml")));
    let DocumentError::Assembly(errors) =
        super::super::html::check_destinations(&plan, std::slice::from_ref(&owner), &selected)
            .unwrap_err()
    else {
        panic!("withheld destination fault")
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(plan.screen.as_ref().unwrap().refrains[0].site.clone())
    );
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    assert!(rendered.contains("<strong>A <em>B</em><code>token</code></strong>"));
    assert!(
        rendered.contains(
            "code{font-family:'Inconsolata',monospace;font-weight:400;font-style:normal}"
        )
    );
    let synthesized_code = rendered.replacen(
        "code{font-family:'Inconsolata',monospace;font-weight:400;font-style:normal}",
        "code{font-family:'Inconsolata',monospace;font-weight:700;font-style:normal}",
        1,
    );
    assert_ne!(synthesized_code, rendered);
    let error = html_recovery::check(&plan, &fonts, &[], &[], &synthesized_code).unwrap_err();
    assert!(format!("{error:?}").contains("HTML monospace face"));
    assert!(rendered.contains("<span style=\"font-variant:small-caps\">Small</span>"));
    assert!(rendered.contains("<span style=\"font-weight:normal;font-style:normal\">Plain</span>"));
    let expected_href = "../paper-pilot/en.html#sec-crecord--limit";
    assert!(rendered.contains(expected_href));
    html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
    let changed = rendered.replacen(expected_href, "../paper-pilot/en.html#sec-cother", 1);
    let error = html_recovery::check(&plan, &fonts, &[], &[], &changed).unwrap_err();
    assert!(format!("{error:?}").contains("HTML quotation href"));
    selected.clear();
    assert!(super::super::html::check_destinations(&plan, &[], &selected).is_err());
}

#[test]
fn html_math_adapter_absence_refuses_before_fonts() {
    let absent_support = NativeSupport::at(std::env::temp_dir().join("html-mathematics-no-fonts"));
    let plan = coefficient_plan();
    let error = super::super::html::render(&plan, &absent_support, &[], None).unwrap_err();
    let DocumentError::Assembly(errors) = error else {
        panic!("adapter absence must refuse before font loading")
    };
    let plan::Inline::Math { site, .. } = &plan.blocks[1].runs[1] else {
        unreachable!()
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(site.clone())
    );
    assert!(format!("{errors:?}").contains("prepared notation adapter"));
}

const COEFFICIENT: &str = r"({\underbrace{{c}_{1}}_{\text{pending}}}={\frac{1}{3}})";
const SUBSCRIPT: &str = "{c}_{1}";

fn comoving_plan() -> plan::DocumentPlan {
    let mut plan = prose_plan("By raising a field toward all.");
    let site = input::site("comoving.toml");
    plan.blocks[1].runs = vec![
        plan::Inline::Text("By raising ".into()),
        plan::Inline::Math {
            definition_site: site.clone(),
            key: "field".into(),
            markdown: "S".into(),
            latex: "\\comovfield{}".into(),
            pending: vec![],
            site,
        },
        plan::Inline::Text(" toward all.".into()),
    ];
    plan
}

#[test]
fn support_required_html_comoving_symbol_recovers_exact_presentation() {
    let support = support();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    let plan = comoving_plan();
    assert!(plan::html_gaps(&plan).is_empty());
    let prepared = super::super::html::prepare_math(&plan, Some(&notation)).unwrap();
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], Some(&notation)).unwrap();
    html_recovery::check(&plan, &fonts, &prepared, &[], &rendered).unwrap();
    let start = rendered.find("<math xmlns=").unwrap();
    let end = start + rendered[start..].find("</math>").unwrap() + "</math>".len();
    let symbol = &rendered[start..end];
    let probe = include_str!("../../../../../registry/html-mathematics/h6.html");
    assert_eq!(probe.matches(symbol).count(), 2);
    for (changed, aspect) in [
        (
            rendered.replacen("<mi>S</mi>", "<mi>T</mi>", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen("<mi>S</mi>", "<mi mathvariant=\"normal\">S</mi>", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen(symbol, "", 1),
            "HTML inline text or identity",
        ),
        (
            rendered.replacen(symbol, &format!("{symbol}{symbol}"), 1),
            "HTML inline text or identity",
        ),
    ] {
        assert_ne!(changed, rendered);
        let error = html_recovery::check(&plan, &fonts, &prepared, &[], &changed).unwrap_err();
        assert!(format!("{error:?}").contains(aspect), "{aspect}: {error:?}");
    }
    let mut wrong_source = comoving_plan();
    let plan::Inline::Math { latex, .. } = &mut wrong_source.blocks[1].runs[1] else {
        unreachable!()
    };
    *latex = "S".into();
    assert!(plan::html_gaps(&wrong_source).contains_key(&1));
}

fn coefficient_plan() -> plan::DocumentPlan {
    let mut plan = prose_plan("A coefficient.");
    let site = input::site("coefficient.toml");
    let math = |source: &str, line: usize| plan::Inline::Math {
        definition_site: site.clone(),
        key: format!("math:{line}"),
        markdown: source.into(),
        latex: source.into(),
        pending: vec![],
        site: ftoo_manifest::UnitSite {
            occurrence: Some(line),
            ..site.clone()
        },
    };
    plan.blocks[1].runs = vec![
        plan::Inline::Text("The coefficient ".into()),
        math(COEFFICIENT, 11),
        plan::Inline::Text(" and subscript ".into()),
        math(SUBSCRIPT, 13),
        plan::Inline::Text(" appear here.".into()),
    ];
    plan
}

#[test]
fn html_math_library_envelope() {
    let source = "<span class=\"katex\"><math xmlns =\"http://www.w3.org/1998/Math/MathML\"><semantics><mrow><mi>c</mi><mspace /></mrow><annotation encoding=\"application/x-tex\">&#x27;</annotation></semantics></math></span>";
    let tree = html_recovery::library_fragment(source).unwrap();
    let mut canonical = String::new();
    super::super::html::serialize(&tree, &mut canonical);
    assert!(canonical.contains("&#39;"));
    assert!(canonical.contains("<mspace></mspace>"));
    assert!(html_recovery::library_fragment(&canonical).is_some());
    for changed in [
        source.replacen("class=\"katex\"", "class=\"katex\" class=\"katex\"", 1),
        format!("{source}trailing"),
    ] {
        assert_ne!(changed, source);
        assert!(html_recovery::library_fragment(&changed).is_none());
    }
    let page = include_str!("../../../../../registry/html-mathematics/h4.html");
    let start = page.find("<math xmlns=").unwrap();
    let end = start + page[start..].find("</math>").unwrap() + "</math>".len();
    let fragment = format!("<span class=\"katex\">{}</span>", &page[start..end]);
    let admitted = html_recovery::library_fragment(&fragment).unwrap();
    assert!(html_recovery::math_profile(&admitted, COEFFICIENT).is_some());
    let plan = coefficient_plan();
    let plan::Inline::Math { site, .. } = &plan.blocks[1].runs[1] else {
        unreachable!()
    };
    for changed in [
        fragment.replacen("</math></span>", "</math><math></math></span>", 1),
        fragment.replacen("class=\"katex\"", "class=\"katex\" role=\"math\"", 1),
        fragment.replacen("<math xmlns=", "<math display=\"block\" xmlns=", 1),
        fragment.replacen(
            "www.w3.org/1998/Math/MathML",
            "www.w3.org/1998/Math/Wrong",
            1,
        ),
        fragment.replacen(COEFFICIENT, SUBSCRIPT, 1),
        fragment.replacen("<mtext>pending</mtext>", "<mtext>absent</mtext>", 1),
    ] {
        assert_ne!(changed, fragment);
        let changed = html_recovery::library_fragment(&changed).unwrap();
        let error =
            super::super::html::checked_math_fragment(&changed, COEFFICIENT, site).unwrap_err();
        assert!(format!("{error:?}").contains("bounded exact-source MathML profile"));
        let DocumentError::Assembly(errors) = error else {
            panic!("profile fault must be located")
        };
        assert_eq!(
            errors.diagnostics()[0].site,
            AssemblySite::Source(site.clone())
        );
    }
}

#[test]
fn support_required_html_math_paragraph_round_trip() {
    let support = support();
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    let notation = crate::notation::prepare_notation(&catalogue).unwrap();
    let plan = coefficient_plan();
    let prepared = super::super::html::prepare_math(&plan, Some(&notation)).unwrap();
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], Some(&notation)).unwrap();
    assert!(
        rendered.as_bytes() == include_bytes!("../../../../../registry/html-mathematics/h4.html")
    );
    html_recovery::check(&plan, &fonts, &prepared, &[], &rendered).unwrap();
    let positions = [
        rendered.find("<mn>1</mn>").unwrap(),
        rendered.find("<mtext>pending</mtext>").unwrap(),
    ];
    for (changed, aspect) in [
        (
            rendered.replacen("<mn>1</mn>", "<mn>3</mn>", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen("<mtext>pending</mtext>", "<mtext>absent</mtext>", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen(COEFFICIENT, SUBSCRIPT, 1),
            "HTML mathematical annotation",
        ),
        (
            rendered.replacen("application/x-tex", "application/x-other", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen("<math xmlns=", "<math display=\"block\" xmlns=", 1),
            "HTML mathematical presentation",
        ),
        (
            rendered.replacen("<math xmlns=", "<math xmlns=\"wrong\" xmlns=", 1),
            "HTML syntax",
        ),
    ] {
        assert_ne!(changed, rendered);
        let error = html_recovery::check(&plan, &fonts, &prepared, &[], &changed).unwrap_err();
        assert!(format!("{error:?}").contains(aspect), "{aspect}: {error:?}");
        if aspect.starts_with("HTML mathematical") {
            let DocumentError::Assembly(errors) = error else {
                panic!("mathematical source site")
            };
            let plan::Inline::Math { site, .. } = &plan.blocks[1].runs[1] else {
                unreachable!()
            };
            assert_eq!(
                errors.diagnostics()[0].site,
                AssemblySite::Source(site.clone())
            );
        }
    }
    assert!(positions[0] < positions[1]);
    let mut swapped = prepared.clone();
    swapped.swap(0, 1);
    let error = html_recovery::check(&plan, &fonts, &swapped, &[], &rendered).unwrap_err();
    assert!(format!("{error:?}").contains("HTML mathematical source occurrence"));
    let root_start = rendered.find("<math xmlns=").unwrap();
    let root_end = root_start + rendered[root_start..].find("</math>").unwrap() + "</math>".len();
    let root = &rendered[root_start..root_end];
    let next_start = root_end + rendered[root_end..].find("<math xmlns=").unwrap();
    let next_end = next_start + rendered[next_start..].find("</math>").unwrap() + "</math>".len();
    let next_root = &rendered[next_start..next_end];
    let swapped_page = rendered
        .replacen(root, "MATH_OCCURRENCE_SENTINEL", 1)
        .replacen(next_root, root, 1)
        .replacen("MATH_OCCURRENCE_SENTINEL", next_root, 1);
    assert_ne!(swapped_page, rendered);
    let error = html_recovery::check(&plan, &fonts, &prepared, &[], &swapped_page).unwrap_err();
    assert!(format!("{error:?}").contains("HTML mathematical annotation"));
    for (changed, aspect) in [
        (
            rendered.replacen(root, "", 1),
            "HTML inline text or identity",
        ),
        (
            rendered.replacen(root, &format!("{root}{root}"), 1),
            "HTML inline text or identity",
        ),
    ] {
        assert_ne!(changed, rendered);
        let error = html_recovery::check(&plan, &fonts, &prepared, &[], &changed).unwrap_err();
        assert!(format!("{error:?}").contains(aspect), "{aspect}: {error:?}");
    }
    let label_changed = rendered.replacen(
        "<mtext>pending</mtext>",
        "<mtext>dec:fixture:source</mtext>",
        1,
    );
    assert_ne!(label_changed, rendered);
    let error = html_recovery::check(
        &plan,
        &fonts,
        &prepared,
        &["dec:fixture:source"],
        &label_changed,
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("HTML reader label literal"));
    let DocumentError::Assembly(errors) = error else {
        panic!("mathematical label site")
    };
    let plan::Inline::Math { site, .. } = &plan.blocks[1].runs[1] else {
        unreachable!()
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(site.clone())
    );
    let css_changed = rendered.replacen(
        "math mtext{font-family:'Pagella',serif}",
        "math mtext{font-family:'Other',serif}",
        1,
    );
    assert_ne!(css_changed, rendered);
    let error = html_recovery::check(&plan, &fonts, &prepared, &[], &css_changed).unwrap_err();
    assert!(format!("{error:?}").contains("HTML mathematical face"));
    let face_line = rendered
        .lines()
        .find(|line| line.starts_with("@font-face{font-family:'Pagella Math'"))
        .unwrap();
    for changed in [
        rendered.replacen(&format!("{face_line}\n"), "", 1),
        rendered.replacen(
            face_line,
            &face_line.replacen("Pagella Math", "Wrong", 1),
            1,
        ),
    ] {
        assert_ne!(changed, rendered);
        let error = html_recovery::check(&plan, &fonts, &prepared, &[], &changed).unwrap_err();
        assert!(format!("{error:?}").contains("HTML font family or face declaration"));
    }
    let mut absent_face = super::super::html::Fonts(fonts.0.clone());
    absent_face
        .0
        .retain(|(face, _)| face.family != "Pagella Math");
    let error = html_recovery::check(&plan, &absent_face, &prepared, &[], &rendered).unwrap_err();
    assert!(format!("{error:?}").contains("HTML font inventory"));
    let face_start = rendered
        .find("@font-face{font-family:'Pagella Math'")
        .unwrap();
    let encoded = face_start + rendered[face_start..].find("base64,").unwrap() + "base64,".len();
    let mut changed = rendered.as_bytes().to_vec();
    changed[encoded] = if changed[encoded] == b'A' { b'B' } else { b'A' };
    let changed = String::from_utf8(changed).unwrap();
    let error = html_recovery::check(&plan, &fonts, &prepared, &[], &changed).unwrap_err();
    assert!(format!("{error:?}").contains("HTML font byte identity"));
    let notice_start = rendered
        .find("<pre data-file=\"texgyrepagella-math.otf\">")
        .unwrap();
    let notice_end =
        notice_start + rendered[notice_start..].find("</pre>").unwrap() + "</pre>".len();
    let changed = rendered.replacen(&rendered[notice_start..notice_end], "", 1);
    let error = html_recovery::check(&plan, &fonts, &prepared, &[], &changed).unwrap_err();
    assert!(format!("{error:?}").contains("HTML licence inventory"));
    let missing_path =
        std::env::temp_dir().join(format!("ftoo-html-math-missing-{}", std::process::id()));
    std::fs::create_dir_all(missing_path.join("bundle")).unwrap();
    for file in ["texgyrepagella-regular.otf", "texgyrepagella-bold.otf"] {
        std::os::unix::fs::symlink(
            support.directory().join("bundle").join(file),
            missing_path.join("bundle").join(file),
        )
        .unwrap();
    }
    let missing = NativeSupport::at(missing_path.clone());
    let Err(error) = super::super::html::load_fonts(&plan, &missing) else {
        panic!("missing mathematics face must refuse")
    };
    let DocumentError::Assembly(errors) = error else {
        panic!("missing mathematics face")
    };
    let plan::Inline::Math { site, .. } = &plan.blocks[1].runs[1] else {
        unreachable!()
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(site.clone())
    );
    std::fs::remove_dir_all(missing_path).unwrap();
}

#[test]
fn html_math_context_refusals() {
    let site = input::site("math-context.toml");
    let math = plan::Inline::Math {
        definition_site: site.clone(),
        key: "math:coefficient".into(),
        markdown: COEFFICIENT.into(),
        latex: COEFFICIENT.into(),
        pending: vec![],
        site: site.clone(),
    };
    for context in ["heading", "coverage", "display", "heading-display"] {
        let mut plan = prose_plan("Words.");
        match context {
            "heading" => plan.blocks[0].runs.push(math.clone()),
            "coverage" => plan.coverage.runs.push(math.clone()),
            "display" => {
                plan.blocks[1].displays.insert(
                    DocumentTarget::Latex,
                    plan::DisplayBody {
                        source: "fixture".into(),
                        layout: ftoo_manifest::DisplayLayout::Quote { rows: vec![] },
                        regions: vec![],
                        site: site.clone(),
                    },
                );
                plan.blocks[1].runs.push(math.clone());
            }
            "heading-display" => {
                plan.blocks[0].site = site.clone();
                plan.blocks[0].displays.insert(
                    DocumentTarget::Latex,
                    plan::DisplayBody {
                        source: "fixture".into(),
                        layout: ftoo_manifest::DisplayLayout::Quote { rows: vec![] },
                        regions: vec![],
                        site: site.clone(),
                    },
                );
            }
            _ => unreachable!(),
        }
        let absent = NativeSupport::at(std::env::temp_dir().join("html-math-context-no-fonts"));
        let error = super::super::html::render(&plan, &absent, &[], None).unwrap_err();
        assert!(
            format!("{error:?}").contains("checked HTML block realization and notice inventory"),
            "{context}: {error:?}"
        );
        let DocumentError::Assembly(errors) = error else {
            panic!("{context}: assembly fault")
        };
        assert_eq!(
            errors.diagnostics()[0].site,
            AssemblySite::Source(site.clone()),
            "{context}"
        );
    }
}

#[test]
fn html_math_untrusted_link_is_not_realizable() {
    let mut plan = coefficient_plan();
    let plan::Inline::Math { markdown, site, .. } = &mut plan.blocks[1].runs[1] else {
        unreachable!()
    };
    *markdown = r"\href{https://example.com}{c}".into();
    let site = site.clone();
    assert!(plan::html_gaps(&plan).contains_key(&1));
    let Err(error) = super::super::html::prepare_math(&plan, None) else {
        panic!("untrusted mathematical link must refuse")
    };
    assert!(format!("{error:?}").contains("realizable mathematical source"));
    let DocumentError::Assembly(errors) = error else {
        panic!("link refusal must be located")
    };
    assert_eq!(errors.diagnostics()[0].site, AssemblySite::Source(site));
}

#[test]
fn support_required_html_paper_key_exception_is_exact() {
    let support = support();
    let mut plan = prose_plan("Words.");
    let site = input::site("paper-key.toml");
    let evidence = ftoo_manifest::PaperEvidenceSite {
        file: "documents/paper-build/paper-tags.tsv".into(),
        line: 1,
    };
    plan.blocks[1].runs = vec![
        plan::Inline::Text("A ".into()),
        plan::Inline::PaperTag {
            value: ftoo_manifest::PaperTagValue {
                key: "src:nd".into(),
                spelling: "src:nd".into(),
                target: "node".into(),
                target_kind: "node".into(),
                lookup_site: evidence.clone(),
                alias_site: None,
                declaration_sites: vec![evidence],
            },
            mint: None,
            source_command: None,
            star: false,
            site: site.clone(),
        },
        plan::Inline::Text(" span.".into()),
    ];
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &["src:nd"], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &["src:nd"], &rendered).unwrap();
    for changed in [
        rendered.replacen("<title>A reading</title>", "<title>src:nd</title>", 1),
        rendered.replacen("id=\"content\"", "id=\"src:nd\"", 1),
        rendered.replacen("href=\"#content\"", "href=\"src:nd\"", 1),
        rendered.replacen(" span.", " src:nd span.", 1),
    ] {
        assert_ne!(changed, rendered);
        let error = html_recovery::check(&plan, &fonts, &[], &["src:nd"], &changed).unwrap_err();
        assert!(
            format!("{error:?}").contains("HTML reader label literal"),
            "{error:?}"
        );
    }
    plan.blocks[1].runs[2] = plan::Inline::Text("extra span.".into());
    let Err(error) = super::super::html::render(&plan, &support, &["src:nd"], None) else {
        panic!("paper key joined to text must refuse")
    };
    assert!(
        format!("{error:?}").contains("HTML reader label literal"),
        "{error:?}"
    );
    plan.blocks[1].runs[2] = plan::Inline::Text(" span.".into());
    let plan::Inline::PaperTag { value, .. } = &mut plan.blocks[1].runs[1] else {
        panic!("paper tag fixture")
    };
    value.key = "src:other".into();
    let Err(error) = super::super::html::render(&plan, &support, &["src:nd"], None) else {
        panic!("alias spelling must not receive the paper-key exception")
    };
    assert!(
        format!("{error:?}").contains("HTML reader label literal"),
        "{error:?}"
    );
}

#[test]
fn support_required_documentary_paper_reference_remains_unlinked_on_html() {
    let support = support();
    let mut plan = prose_plan("Words.");
    let site = input::site("documentary-key.toml");
    plan.blocks[1].runs = vec![
        plan::Inline::Text("A ".into()),
        plan::Inline::DocumentaryPaperTag {
            value: ftoo_manifest::DocumentaryPaperTagValue {
                key: "g:knock".into(),
                spelling: "g:knock".into(),
                target: "g:knock".into(),
                lookup_site: ftoo_manifest::PaperEvidenceSite {
                    file: "documents/paper-build/reader-tags.toml".into(),
                    line: 1,
                },
                declaring_owner: "documents/paper/parts/front.tex".into(),
                confirmation: "dec:reader:confirmed-tags".into(),
            },
            source_command: r"\ftag".into(),
            star: false,
            site,
        },
        plan::Inline::Text(" span.".into()),
    ];
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &["g:knock"], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &["g:knock"], &rendered).unwrap();
    let changed = rendered.replacen(
        "A g:knock span.",
        "A <a href=\"#g-knock\">g:knock</a> span.",
        1,
    );
    assert_ne!(changed, rendered);
    assert!(html_recovery::check(&plan, &fonts, &[], &["g:knock"], &changed).is_err());
}

#[test]
fn support_required_html_auxiliary_handles_keep_both_plain_spans() {
    let support = support();
    let mut plan = prose_plan("Words.");
    let site = input::site("auxiliary-handles.toml");
    let evidence = ftoo_manifest::PaperEvidenceSite {
        file: "documents/paper-build/paper-tags.tsv".into(),
        line: 1,
    };
    let handle = |key: &str, selector: &str| plan::Inline::PaperTag {
        value: ftoo_manifest::PaperTagValue {
            key: key.into(),
            spelling: key.into(),
            target: key.into(),
            target_kind: "documentary".into(),
            lookup_site: evidence.clone(),
            alias_site: None,
            declaration_sites: vec![evidence.clone()],
        },
        mint: Some(selector.into()),
        source_command: None,
        star: false,
        site: site.clone(),
    };
    plan.blocks[1].runs = vec![
        handle("bd:rep", "representation"),
        plan::Inline::Text(" and ".into()),
        handle("bd:fab", "fabrication"),
    ];
    let labels = ["bd:rep", "bd:fab"];
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &labels, None).unwrap();
    assert!(rendered.contains("<p>bd:rep and bd:fab</p>"));
    html_recovery::check(&plan, &fonts, &[], &labels, &rendered).unwrap();
    for changed in [
        rendered.replacen("bd:rep and bd:fab", "bd:fab and bd:rep", 1),
        rendered.replacen("bd:rep and bd:fab", "bd:rep and ", 1),
        rendered.replacen("bd:rep and bd:fab", "bd:rep and bd:rep", 1),
    ] {
        assert_ne!(changed, rendered);
        assert!(html_recovery::check(&plan, &fonts, &[], &labels, &changed).is_err());
    }
}

#[test]
fn support_required_html_rejects_unplanned_links_in_plain_blocks() {
    let support = support();
    let plan = prose_plan("Words.");
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
    for changed in [
        rendered.replacen("<p>Words.</p>", "<p><a href=\"#other\">Words.</a></p>", 1),
        rendered.replacen(
            "<h1 id=\"content\">A reading</h1>",
            "<h1 id=\"content\"><a href=\"#other\">A reading</a></h1>",
            1,
        ),
    ] {
        assert_ne!(changed, rendered);
        assert!(html_recovery::check(&plan, &fonts, &[], &[], &changed).is_err());
    }
}

#[test]
fn support_required_html_invisible_handle_keeps_one_empty_anchor() {
    let support = support();
    let mut plan = prose_plan("Words.");
    let key = "nrm:good";
    let evidence = ftoo_manifest::PaperEvidenceSite {
        file: "documents/paper-build/paper-tags.tsv".into(),
        line: 1,
    };
    plan.blocks[1].runs = vec![
        plan::Inline::PaperTag {
            value: ftoo_manifest::PaperTagValue {
                key: key.into(),
                spelling: key.into(),
                target: "sem:normative:present-good".into(),
                target_kind: "node".into(),
                lookup_site: evidence.clone(),
                alias_site: None,
                declaration_sites: vec![evidence],
            },
            mint: Some(key.into()),
            source_command: Some("\\handle".into()),
            star: true,
            site: input::site("invisible-handle.toml"),
        },
        plan::Inline::Text("Words.".into()),
    ];
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[key], None).unwrap();
    let anchor = plan::invisible_handle_anchor(key);
    assert!(rendered.contains(&format!("<p><a id=\"{anchor}\"></a>Words.</p>")));
    html_recovery::check(&plan, &fonts, &[], &[key], &rendered).unwrap();
    for changed in [
        rendered.replacen(&anchor, "paper-mint-other", 1),
        rendered.replacen(&format!("<a id=\"{anchor}\"></a>"), "", 1),
        rendered.replacen(
            &format!("<a id=\"{anchor}\"></a>"),
            &format!("<a id=\"{anchor}\"></a><a id=\"{anchor}\"></a>"),
            1,
        ),
    ] {
        assert!(html_recovery::check(&plan, &fonts, &[], &[key], &changed).is_err());
    }
}

#[test]
fn html_heading_reference_refuses_at_its_own_site() {
    let mut plan = prose_plan("Words.");
    let site = input::site("heading-reference.toml");
    plan.blocks[0].runs.push(plan::Inline::Tag {
        handle: "v:1".into(),
        label: "dec:fixture:source".into(),
        token: "v:1".into(),
        site: site.clone(),
    });
    let DocumentError::Assembly(errors) = super::super::html::prose_only(&plan).unwrap_err() else {
        panic!("heading reference fault")
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(site.clone())
    );
    let math_site = input::site("heading-math.toml");
    plan.blocks[0].runs.insert(
        1,
        plan::Inline::Math {
            definition_site: math_site.clone(),
            key: "math:coefficient".into(),
            markdown: COEFFICIENT.into(),
            latex: COEFFICIENT.into(),
            pending: vec![],
            site: math_site.clone(),
        },
    );
    let DocumentError::Assembly(errors) = super::super::html::prose_only(&plan).unwrap_err() else {
        panic!("heading mathematics must precede a later reference fault")
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(math_site)
    );
}

#[test]
fn support_required_html_font_inventory_and_pinned_bytes() {
    let support = support();
    let plan = prose_plan("Words.");
    let temporary = std::env::temp_dir().join(format!("html-font-{}", std::process::id()));
    let bundle = temporary.join("bundle");
    std::fs::create_dir_all(&bundle).unwrap();
    let copied = NativeSupport::at(temporary.clone());
    assert!(super::super::html::load_fonts(&plan, &copied).is_err());
    for file in ["texgyrepagella-regular.otf", "texgyrepagella-bold.otf"] {
        std::fs::copy(
            support.directory().join("bundle").join(file),
            bundle.join(file),
        )
        .unwrap();
    }
    super::super::html::load_fonts(&plan, &copied).unwrap();
    let regular = bundle.join("texgyrepagella-regular.otf");
    let mut bytes = std::fs::read(&regular).unwrap();
    bytes[0] ^= 1;
    std::fs::write(&regular, bytes).unwrap();
    assert!(super::super::html::load_fonts(&plan, &copied).is_err());
    std::fs::remove_dir_all(temporary).unwrap();
}

#[test]
fn support_required_html_withheld_mathematics_round_trip_and_mutations() {
    let support = support();
    let mut plan = prose_plan("Words.");
    let site = input::site("math-only.toml");
    plan.blocks[1].runs.push(plan::Inline::Math {
        definition_site: site.clone(),
        key: "x".into(),
        markdown: "x".into(),
        latex: "x".into(),
        pending: vec![],
        site: site.clone(),
    });
    plan.blocks[1].runs.push(plan::Inline::Mention {
        text: "hidden-code".into(),
        site: site.clone(),
    });
    assert!(!super::super::html::realizable(&plan.blocks[1].runs, true));
    plan.screen.as_mut().unwrap().html_gaps.insert(
        1,
        plan::ScreenGap {
            position: GapPosition::Between,
            message: "This passage is not yet available in this rendering.".into(),
            site,
            boundaries: vec![],
        },
    );
    let fonts = super::super::html::load_fonts(&plan, &support).unwrap();
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    html_recovery::check(&plan, &fonts, &[], &[], &rendered).unwrap();
    let notice = "<p class=\"gap\">This passage is not yet available in this rendering.</p>";
    assert!(rendered.contains(notice));
    assert!(!rendered.contains("Words."));
    assert!(!rendered.contains("hidden-code"));
    assert!(!rendered.contains("Inconsolata"));
    assert!(!rendered.contains("math-only"));
    assert_eq!(plan.screen.as_ref().unwrap().html_gaps.len(), 1);
    let artifact = DocumentArtifact {
        path: "generated/documents/fixture/en.html".into(),
        bytes: rendered.as_bytes().to_vec(),
        origins: vec![],
        emissions: vec![],
        html_gap_sites: vec![input::site("math-only.toml")],
    };
    let DocumentError::Assembly(errors) =
        super::super::refuse_release_html_gaps(&[artifact]).unwrap_err()
    else {
        panic!("release gap fault")
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(input::site("math-only.toml"))
    );
    let artifact = DocumentArtifact {
        path: "generated/documents/fixture/en.html".into(),
        bytes: rendered.as_bytes().to_vec(),
        origins: vec![],
        emissions: vec![],
        html_gap_sites: vec![input::site("math-only.toml")],
    };
    let release = crate::paper::html_gaps::refusal(&[HtmlGapRow {
        document: "fixture".into(),
        unit: "math-only".into(),
        block: 1,
        inline_kind: "mathematics".into(),
        site: artifact.html_gap_sites[0].clone(),
    }])
    .unwrap_err();
    assert!(
        release
            .to_string()
            .contains("Paper release M065 refused at HTML block gaps")
    );
    for (changed, fault) in [
        (
            rendered.replacen(notice, "", 1),
            "HTML withheld block sentence",
        ),
        (
            rendered.replacen(notice, "<p>Words. x</p>", 1),
            "HTML withheld block boundary",
        ),
        (
            rendered.replacen("not yet available", "currently unavailable", 1),
            "HTML withheld block sentence",
        ),
        (
            rendered.replacen(
                "<p class=\"gap\">Earlier content is unavailable.</p>",
                notice,
                1,
            ),
            "HTML gap sentence",
        ),
    ] {
        let error = html_recovery::check(&plan, &fonts, &[], &[], &changed).unwrap_err();
        assert!(format!("{error:?}").contains(fault), "{error:?}");
    }
}

#[test]
fn support_required_html_withheld_refrain_has_no_destination_or_handle() {
    let support = support();
    let mut plan = prose_plan("Refrain words.");
    let site = input::site("refrain-math.toml");
    plan.blocks[1].paragraph = false;
    plan.blocks[1].runs.push(plan::Inline::Math {
        definition_site: site.clone(),
        key: "x".into(),
        markdown: "x".into(),
        latex: "x".into(),
        pending: vec![],
        site: site.clone(),
    });
    let screen = plan.screen.as_mut().unwrap();
    screen.refrains.push(plan::ScreenRefrain {
        handle: "reading:handle".into(),
        bound_label: "sec:fixture:refrain".into(),
        fragment: "reading-handle".into(),
        quotation: None,
        site: site.clone(),
        binding_site: None,
    });
    screen.html_gaps.insert(
        1,
        plan::ScreenGap {
            position: GapPosition::Between,
            message: "This passage is not yet available in this rendering.".into(),
            site,
            boundaries: vec![],
        },
    );
    let rendered = super::super::html::render(&plan, &support, &[], None).unwrap();
    assert!(!rendered.contains("Refrain words."));
    assert!(!rendered.contains("reading-handle"));
    assert!(!rendered.contains("reading:handle"));
}

#[test]
fn support_required_html_withheld_owner_and_quotation_show_two_notices() {
    let support = support();
    let site = input::site("quoted-math.toml");
    let mut owner = prose_plan("Shared words.");
    owner.document = "owner".into();
    owner.blocks[1].paragraph = false;
    owner.blocks[1].unit = "sec:fixture:shared".into();
    owner.blocks[1].runs.push(math(site.clone()));
    owner
        .screen
        .as_mut()
        .unwrap()
        .refrains
        .push(plan::ScreenRefrain {
            handle: "shared".into(),
            bound_label: "sec:fixture:shared".into(),
            fragment: "shared".into(),
            quotation: None,
            site: site.clone(),
            binding_site: None,
        });
    owner.screen.as_mut().unwrap().html_gaps = plan::html_gaps(&owner);
    let mut quote = prose_plan("Shared words.");
    quote.document = "quote".into();
    quote.blocks[1].paragraph = false;
    quote.blocks[1].quotation = true;
    quote.blocks[1].unit = "sec:fixture:shared".into();
    quote.blocks[1].runs.push(math(site.clone()));
    quote
        .screen
        .as_mut()
        .unwrap()
        .refrains
        .push(plan::ScreenRefrain {
            handle: "shared".into(),
            bound_label: "sec:fixture:shared".into(),
            fragment: "shared".into(),
            quotation: Some(plan::ScreenQuotation {
                owner_document: "owner".into(),
                language: "en".into(),
                reader_path: "generated/documents/owner/en.md".into(),
                fragment: "shared".into(),
                href: "../owner/en.md#shared".into(),
                owner_site: site.clone(),
            }),
            site,
            binding_site: None,
        });
    quote.screen.as_mut().unwrap().html_gaps = plan::html_gaps(&quote);
    let mut selected = std::collections::BTreeMap::new();
    selected.insert("owner".into(), vec![ftoo_manifest::DocumentOutput::Html]);
    super::super::html::check_destinations(&quote, std::slice::from_ref(&owner), &selected)
        .unwrap();
    let owner_html = super::super::html::render(&owner, &support, &[], None).unwrap();
    let quote_html = super::super::html::render(&quote, &support, &[], None).unwrap();
    let notice = "<p class=\"gap\">This passage is not yet available in this rendering.</p>";
    assert_eq!(
        owner_html.matches(notice).count() + quote_html.matches(notice).count(),
        2
    );
    assert!(!quote_html.contains("../owner/en.html#shared"));
    assert!(!owner_html.contains("id=\"shared\""));

    quote.blocks[1].runs = vec![plan::Inline::Text("Shared words.".into())];
    quote.screen.as_mut().unwrap().html_gaps.clear();
    let error = super::super::html::check_destinations(&quote, &[owner], &selected).unwrap_err();
    let DocumentError::Assembly(errors) = error else {
        panic!("owner anchor fault")
    };
    assert_eq!(
        errors.diagnostics()[0].site,
        AssemblySite::Source(quote.screen.as_ref().unwrap().refrains[0].site.clone())
    );
}
