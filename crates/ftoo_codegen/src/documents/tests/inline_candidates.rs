//! Source-bound screen observations. This module is compiled only in the unit-test binary.
use super::super::registry::CheckedPaperLookup;
use super::super::{html, html_recovery, input, markdown, plan};
use crate::notation::RenderableNotation;
use plan::{Inline, SlotInlineOwner, StyleKind};
use std::fmt::Write as _;
use std::path::Path;

// Opening lines grouped by nearest authored parent. Keep repeated leaves within
// one excerpt so that punctuation, spaces and style boundaries remain visible.
#[rustfmt::skip]
const EXCERPTS: &[(&str, &str, &[usize])] = &[
    ("X", "paragraph", &[174, 208, 210, 245]),
    ("X", "gloss", &[183]),
    ("T", "abstract", &[14, 16, 23, 25, 27]),
    ("T", "paragraph", &[63, 64, 71, 72, 73, 74, 75, 76, 77, 138, 139, 140, 216, 218, 227, 228, 259]),
    ("T", "definition", &[103, 114]),
    ("T", "postulate", &[164, 167]),
    ("T", "corollary", &[191]),
    ("T", "econ", &[337, 338, 339]),
    ("A", "paragraph", &[11, 12, 58, 59, 68, 90, 91, 92, 100, 101, 102, 103, 131, 215, 223, 224, 230, 232, 233, 236, 286, 287, 301, 302, 306, 442, 443, 444, 446, 448, 449, 453, 454, 521, 522, 523, 524, 551, 552, 555, 557, 558, 559, 571, 577, 578, 580, 581, 589, 593, 594, 595, 596, 597, 599, 601, 670, 671, 737]),
    ("A", "postulate", &[17, 18]),
    ("A", "definition", &[76, 124, 126, 127, 137, 176, 177, 247, 256, 263, 264, 280, 281, 352, 363, 369, 374, 380, 382, 383, 386, 391, 397, 438, 515, 516, 517]),
    ("A", "theorem", &[162, 681, 683, 684]),
    ("A", "proposition", &[187, 541, 542, 548]),
    ("A", "statement", &[196, 412, 414]),
    ("A", "econ", &[311, 312, 318, 338, 529, 530, 611, 615, 621, 622, 631, 632, 713, 717, 719]),
    ("A", "corollary", &[459, 461, 462]),
    ("B", "definition", &[42, 43, 47, 51, 53, 119, 120, 647, 648, 664, 671, 672, 673, 676, 678, 680, 681, 682, 794, 796, 797, 798]),
    ("B", "paragraph", &[61, 62, 63, 65, 66, 71, 81, 82, 145, 152, 155, 187, 290, 291, 293, 298, 332, 406, 412, 483, 484, 485, 486, 521, 525, 530, 531, 532, 654, 655, 656, 658, 780, 782, 804, 805, 850, 851, 853, 854, 925, 931, 933]),
    ("B", "econ", &[102, 105, 106, 107, 306, 310, 431, 547, 1010, 1016]),
    ("B", "lemma", &[132, 133, 137, 138]),
    ("B", "proposition", &[166, 175, 179, 181, 442, 450, 453, 454, 455, 456, 505, 938, 939]),
    ("B", "theorem", &[191, 192, 193, 203, 209, 220, 230, 232, 234, 239, 240, 258, 259, 260, 267, 268, 269, 270, 272, 274, 336, 342, 343, 351, 352, 353, 602, 603, 606, 689, 695, 696, 699, 700, 701, 711, 721, 723, 727, 728, 742, 751, 757, 811, 815, 816, 817, 882, 883, 894, 895, 912, 913, 914, 916]),
    ("B", "corollary", &[358, 368, 372, 379, 381, 382, 395, 396, 398, 572, 574, 576, 577, 772]),
    ("H", "paragraph", &[9, 11, 26, 31, 39, 50, 51, 99, 100, 118, 119, 129, 130, 133, 135]),
    ("H", "definition", &[113]),
    ("H", "econ", &[144]),
    ("C", "paragraph", &[11, 12, 14, 17, 18, 19, 27, 86, 116, 117, 124, 125, 126, 133, 134, 135, 156, 158, 180, 192, 193, 194, 218, 223, 234, 345, 347, 352, 355, 359, 372, 374]),
    ("C", "definition", &[51, 52, 53]),
    ("C", "lemma", &[77]),
    ("C", "statement", &[93, 94, 95]),
    ("C", "econ", &[144, 147, 244, 246, 383, 384]),
    ("C", "theorem", &[282, 284, 289]),
    ("C", "remark", &[313]),
    ("D", "paragraph", &[11, 12, 13, 30, 32, 34, 53, 54, 80, 81, 84, 113, 114, 131, 132, 133, 134, 135, 149, 151, 155, 157, 159, 240, 242, 243, 244, 265, 266, 267, 306, 470, 471, 478, 479, 500, 502]),
    ("D", "definition", &[16, 41, 77, 216, 226, 296]),
    ("D", "proposition", &[89, 99, 107, 109]),
    ("D", "corollary", &[144, 344, 345, 346, 347]),
    ("D", "insight", &[189, 253, 254, 256, 257, 258, 259, 261, 262]),
    ("D", "econ", &[203, 273, 279, 281, 399, 408, 413, 415]),
    ("D", "theorem", &[316, 317, 324, 325, 334, 371, 429, 454, 489, 490, 491]),
    ("E", "paragraph", &[28, 30, 58, 72, 73, 92, 154, 155, 158, 164, 165, 172]),
    ("E", "theorem", &[40, 48, 49]),
    ("E", "statement", &[54, 55, 168]),
    ("E", "econ", &[100, 102, 103]),
    ("F", "definition", &[14, 44, 207, 216, 218, 219]),
    ("F", "paragraph", &[24, 57, 58, 59, 79, 80, 102, 105, 107, 121, 168, 180, 181, 182, 183, 187, 188, 197, 239, 240, 247, 249, 256, 257, 258, 262, 323, 334, 343, 356, 357, 358, 361, 368, 369]),
    ("F", "theorem", &[224]),
    ("F", "remark", &[307, 309]),
    ("G", "statement", &[15, 16, 17]),
    ("G", "paragraph", &[24, 25, 27, 28, 30, 32, 132]),
    ("G", "serieslist", &[38, 41, 42, 43, 45, 49, 50, 51, 52, 57, 62, 72, 73, 75, 82, 116, 120]),
    ("G", "theorem", &[156, 157, 158]),
    ("G", "econ", &[207, 208]),
    ("K", "paragraph", &[50, 59, 62]),
    ("Z", "remark", &[32, 37, 43, 131, 132, 133, 135, 137, 176, 270]),
    ("Z", "paragraph", &[96, 344, 345, 401, 402, 407, 408, 596, 597, 598, 620, 627, 886, 917, 937, 939, 941, 943]),
    ("Z", "proposition", &[108, 119, 287]),
    ("Z", "theorem", &[180, 185, 197, 251, 252, 298, 299]),
    ("Z", "quotation", &[403, 404, 405]),
    ("Z", "appendix prose", &[653, 654, 670, 674, 701, 719, 731, 732, 733, 737, 752, 773, 774, 775, 802, 808, 809, 825, 853, 857, 859, 861, 862]),
    ("A", "econ-control", &[324, 332, 495, 744]),
    ("B", "econ-control", &[316, 468]),
    ("H", "econ-control", &[61]),
    ("C", "econ-control", &[252]),
    ("F", "econ-control", &[376]),
    ("G", "econ-control", &[216]),
    ("G", "statement-title", &[189]),
];

// The existing corpus expression checker refuses these sites. A successful
// check at any of them requires a fresh observation, as does a new refusal.
#[rustfmt::skip]
const REFUSALS: &[&str] = &[
    "T63", "T72", "T73", "T227", "T228",
    "A58", "A90", "A91", "A215", "A232", "A236", "A442", "A552", "A578", "A176", "A515", "A461", "A462",
    "B119", "B678", "B145", "B152", "B291", "B332", "B521", "B851", "B853", "B933", "B102", "B431", "B1010", "B137", "B138", "B193", "B269", "B270", "B274", "B602", "B701", "B711", "B751", "B757", "B883", "B368",
    "C134", "C158", "C193", "C194", "C234", "C359", "C372", "C374", "C144", "C147", "C246",
    "D155", "D77", "D253", "D273", "D429",
    "E73", "E165",
    "F44", "F219", "F57", "F79", "F80", "F121", "F183", "F197", "F240", "F249", "F343", "F357:after", "F361",
    "G42", "G43", "G116",
    "K59",
    "Z37", "Z270", "Z344", "Z287", "Z774",
];

fn part(code: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = match code {
        "X" => "units/fixtures/inline-087-explainer-source.tex".into(),
        "A" => "units/fixtures/inline-087-partA-source.tex".into(),
        "T" => "documents/paper/parts/front.tex".into(),
        "H" => "documents/paper/parts/gateways.tex".into(),
        "Z" => "documents/paper/parts/appendices.tex".into(),
        "K" => "documents/paper/parts/coda.tex".into(),
        _ => format!("documents/paper/parts/part{code}.tex"),
    };
    std::fs::read_to_string(root.join(path)).unwrap()
}

fn excerpt(lines: &[&str], first: usize, last: usize) -> String {
    lines[first - 1..last]
        .iter()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join(" ")
}

fn witness(code: &str, lines: &[&str], line: usize) -> String {
    let last = match (code, line) {
        ("B", 71 | 203 | 711 | 342) | ("D", 344) | ("G", 82) | ("K", 59) => line + 1,
        ("Z", 670) => 672,
        ("D", 266) => 267,
        _ => line,
    };
    let body = excerpt(lines, line, last);
    let slice = match (code, line) {
        ("X", 183) => {
            return format!(
                r"\gloss{}",
                excerpt(lines, 182, 183).split_once(r"\gloss").unwrap().1
            );
        }
        ("B", 61) | ("F", 368) | ("X", 174) | ("A", 681) => body.split_once('}').unwrap().1,
        ("X", 210) => body.split_once(r"\gloss").unwrap().0,
        ("A", 713) | ("D", 273) => body
            .strip_prefix("stopsat={")
            .unwrap()
            .strip_suffix("}]")
            .unwrap(),
        ("G", 189) => body
            .strip_prefix(r"\begin{statement}{}{")
            .unwrap()
            .strip_suffix('}')
            .unwrap(),
        ("Z", 670) => {
            return body
                .trim_start_matches(r"\noindent")
                .split_once("} The")
                .unwrap()
                .0
                .to_owned()
                + "}";
        }
        ("B", 343) | ("D", 267 | 345) => return String::new(),
        ("D", 266) => return body.replace(r"\{", "⦃").replace(r"\}", "⦄"),
        ("Z", 737) => return body.replace(r"\,", " "),
        ("G", 38 | 49 | 72) => body.split_once("} ").unwrap().1,
        _ => &body,
    };
    slice.trim().trim_start_matches(r"\noindent").to_owned()
}

struct Pilot<'a> {
    document: &'a str,
    paginated: bool,
    lookup: &'a CheckedPaperLookup,
    html: String,
    annotated: String,
    count: usize,
}

impl Pilot<'_> {
    fn emit(
        &mut self,
        unit: &str,
        element: &str,
        runs: &[Inline],
        notation: &RenderableNotation<'_, '_, '_>,
    ) {
        let mut prepared = Vec::new();
        let mut flat = Vec::new();
        plan::flatten_runs(runs, &mut flat);
        for (run, item) in flat.into_iter().enumerate() {
            if let Inline::Math { markdown, .. } = item {
                let returned = notation.mathml_inline(markdown).unwrap().unwrap();
                let fragment = html_recovery::library_fragment(&returned).unwrap();
                let node = html_recovery::equation_math_fragment(&fragment, markdown).unwrap();
                assert!(
                    html_recovery::equation_math_fragment(&fragment, &format!("{markdown}0"))
                        .is_none()
                );
                if self.paginated {
                    assert_eq!(
                        html_recovery::pilot_math(&fragment, markdown).as_ref(),
                        Some(&node),
                        "{unit}: {markdown}"
                    );
                    assert!(
                        html_recovery::pilot_math(&fragment, &format!("{markdown}0")).is_none()
                    );
                    if markdown == "i" {
                        let mut tree = String::new();
                        html::serialize(&fragment, &mut tree);
                        let forged = tree.replacen("<mi>i</mi>", "<mi>j</mi>", 1);
                        assert_ne!(tree, forged);
                        let altered = html_recovery::library_fragment(&forged).unwrap();
                        assert!(html_recovery::pilot_math(&altered, markdown).is_none());
                    }
                }
                prepared.push(html::MathRun {
                    block: 0,
                    run,
                    source: markdown.clone(),
                    node,
                });
            }
        }
        self.count += prepared.len();
        let node = html::Node::Element {
            name: element.into(),
            attributes: vec![],
            children: html::inline(runs, &prepared, 0),
        };
        let mut page = String::new();
        html::serialize(&node, &mut page);
        assert_eq!(
            html_recovery::library_fragment(&page).as_ref(),
            Some(&node),
            "{unit}"
        );
        let changed = page.replacen(&format!("</{element}>"), &format!("!</{element}>"), 1);
        assert_ne!(
            html_recovery::library_fragment(&changed).as_ref(),
            Some(&node)
        );
        writeln!(self.html, "{page}").unwrap();
        let mut body = String::new();
        markdown::inline(&mut body, runs);
        assert!(plan::candidate_matches(&body, runs), "{unit}: {body}");
        if unit == "excerpt:econ:A615" || unit == "excerpt:econ:A622" {
            assert!(body.contains("$`σ<0`$"));
            assert!(page.contains("σ&lt;0"));
            assert!(!plan::candidate_matches(&body.replace("<0", ">0"), runs));
        }
        assert!(!plan::candidate_matches(&format!("{body}!"), runs));
        let prefix = match element {
            "li" => "- ",
            "h2" => "## ",
            "blockquote" => "> ",
            _ => "",
        };
        writeln!(
            self.annotated,
            "<!-- unit {unit} document {} language en -->\n{prefix}{body}\n",
            self.document
        )
        .unwrap();
    }
}

fn spelling(lookup: &CheckedPaperLookup, key: &str) -> String {
    match lookup
        .resolve(key)
        .unwrap_or_else(|| panic!("unresolved tag {key}"))
    {
        ftoo_manifest::PaperResolution::Available(tag) => tag.spelling,
        ftoo_manifest::PaperResolution::Documentary(tag) => tag.spelling,
        ftoo_manifest::PaperResolution::Unavailable { .. } => panic!("unavailable tag {key}"),
    }
}

fn push_text(runs: &mut Vec<Inline>, value: &str) {
    if let Some(Inline::Text(previous)) = runs.last_mut() {
        previous.push_str(value);
    } else if !value.is_empty() {
        runs.push(Inline::Text(value.to_owned()));
    }
}

#[allow(clippy::too_many_lines)] // Keep each checked source contribution beside its parent transition.
fn located_runs(
    lookup: &CheckedPaperLookup,
    document: &str,
    unit: &str,
    source: &str,
    notation: &RenderableNotation<'_, '_, '_>,
) -> Vec<Inline> {
    if source.is_empty() {
        return Vec::new();
    }
    let owner = SlotInlineOwner {
        document,
        unit,
        language: "en",
    };
    let origin = input::site(unit);
    // These three style arguments include mathematics. Decode each child with
    // the same located walker without relaxing its production style boundary.
    let styled = match unit.rsplit(':').next().unwrap() {
        "B854" => Some((r"\emph{", StyleKind::Emphasis, " counter")),
        "F357" => Some((r"\textbf{", StyleKind::Strong, " in ")),
        "Z670" => Some((r"\emph{", StyleKind::Emphasis, "")),
        _ => None,
    };
    if let Some((opening, kind, after)) = styled {
        let (left, tail) = source.split_once(opening).unwrap();
        let delimiter = format!("}}{after}");
        let (inside, right) = tail.split_once(delimiter.as_str()).unwrap();
        let right = if after.is_empty() {
            String::new()
        } else {
            format!("{after}{right}")
        };
        let mut outer = located_runs(lookup, document, &format!("{unit}:before"), left, notation);
        let children = located_runs(
            lookup,
            document,
            &format!("{unit}:styled"),
            inside,
            notation,
        );
        assert!(!children.is_empty());
        outer.push(plan::semantic_span(kind, children, origin.child("style")));
        let suffix = located_runs(lookup, document, &format!("{unit}:after"), &right, notation);
        if !right.is_empty() && suffix.is_empty() {
            assert_eq!(unit, "excerpt:paragraph:F357");
            push_text(&mut outer, " …");
        }
        outer.extend(suffix);
        return outer;
    }
    let mut runs = Vec::new();
    let mut stack: Vec<(Vec<Inline>, StyleKind, _)> = Vec::new();
    let pieces = ftoo_manifest::corpus::located_inline(unit, source, 0, source.len())
        .unwrap_or_else(|error| panic!("{error} {source}"));
    // The walker records citation, reference and handle targets separately.
    // Mark omitted material at the observed boundary instead of joining prose
    // across a reference whose destination is outside this pilot.
    let mut previous = 0;
    for piece in pieces {
        if piece.start > previous && source[previous..piece.start].contains('\\') {
            push_text(&mut runs, "…");
        }
        previous = piece.end;
        let site = origin.child(&piece.start.to_string());
        match piece.control {
            Some("math") => {
                let body = &source[piece.start + 1..piece.end - 1];
                let definition_site = site.child("source");
                let key = format!("{unit}-{}", piece.start);
                let result = plan::slot_inline_checked(
                    body,
                    definition_site.clone(),
                    site.clone(),
                    key.clone(),
                    notation,
                    owner,
                );
                // Standalone relations are not complete expressions. Observe only
                // these four source-bound glyphs with the pinned strict adapter.
                // Keep the expression check's refusal as a negative control.
                if matches!(
                    (unit, body),
                    ("excerpt:paragraph:D266", "=")
                        | ("excerpt:appendix-prose:Z670:styled", r"\Rightarrow")
                        | ("excerpt:appendix-prose:Z737", r"\neq")
                ) {
                    assert!(result.is_err());
                    runs.push(Inline::Math {
                        markdown: body.into(),
                        latex: body.into(),
                        pending: vec![],
                        site,
                        definition_site,
                        key,
                    });
                    continue;
                }
                match result {
                    Ok(checked) => runs.push(checked),
                    Err(error) => {
                        let location = unit.splitn(3, ':').nth(2).unwrap();
                        assert_ne!(location, "B678");
                        assert!(REFUSALS.contains(&location), "{unit}: {body}: {error:?}");
                        eprintln!("REFUSED {unit} {body}");
                        return Vec::new();
                    }
                }
            }
            Some(
                "strong-open" | "emphasis-open" | "quoted-open" | "gloss-open" | "gloss-separator",
            ) => {
                let kind = match piece.control {
                    Some("strong-open") => StyleKind::Strong,
                    Some("quoted-open") => StyleKind::Quoted,
                    Some("gloss-open") => StyleKind::Gloss,
                    Some("gloss-separator") => {
                        let (mut parent, kind, start) = stack.pop().unwrap();
                        parent.push(plan::semantic_span(kind, runs, start));
                        runs = parent;
                        StyleKind::Explanation
                    }
                    _ => StyleKind::Emphasis,
                };
                stack.push((std::mem::take(&mut runs), kind, site));
            }
            Some("strong-close" | "emphasis-close" | "quoted-close" | "gloss-close") => {
                let (mut parent, kind, start) = stack.pop().unwrap();
                parent.push(plan::semantic_span(kind, runs, start));
                runs = parent;
            }
            Some("paper-tag") => push_text(&mut runs, &spelling(lookup, &piece.semantic)),
            Some("mention") => runs.push(Inline::Mention {
                text: piece.semantic,
                site,
            }),
            _ if piece.semantic == "⦃" => push_text(&mut runs, "{"),
            _ if piece.semantic == "⦄" => push_text(&mut runs, "}"),
            _ => push_text(&mut runs, &piece.semantic),
        }
    }
    if source[previous..].contains('\\') {
        push_text(&mut runs, "…");
    }
    assert!(stack.is_empty());
    runs
}

fn observe(
    pilot: &mut Pilot<'_>,
    notation: &RenderableNotation<'_, '_, '_>,
    code: &str,
    line: usize,
    parent: &str,
    body: &str,
) {
    let unit = format!("excerpt:{}:{code}{line}", parent.replace(' ', "-"));
    let runs = located_runs(pilot.lookup, pilot.document, &unit, body, notation);
    let refusal = REFUSALS.contains(&format!("{code}{line}").as_str());
    // ADR 088 checked both operands here. Preserve the earlier observation's omission.
    let added = code == "B" && line == 678;
    assert_eq!(runs.is_empty(), refusal && !added, "{unit}");
    if runs.is_empty() || (added && !pilot.paginated) {
        return;
    }
    pilot.emit(
        &unit,
        match parent {
            "itemize" => "li",
            "heading" | "appblock" => "h2",
            "auditnote" | "refrain" => "blockquote",
            _ => "p",
        },
        &runs,
        notation,
    );
}

#[test]
fn support_required_087a_candidates() {
    render_pilots(false);
}

#[test]
fn support_required_087b_candidates() {
    render_pilots(true);
}

fn render_pilots(paginated: bool) {
    let graph = ftoo_manifest::seed().unwrap();
    let book = ftoo_manifest::addressing(&graph).unwrap();
    let catalogue = ftoo_manifest::notation(&book).unwrap();
    crate::notation::with_preparation(
        None,
        &catalogue,
        |notation| -> Result<(), super::super::DocumentError> {
            capture(notation, paginated);
            Ok(())
        },
    )
    .unwrap();
}

fn appendix(pilot: &mut Pilot<'_>, notation: &RenderableNotation<'_, '_, '_>, lines: &[&str]) {
    let code = "Z";
    let lookup = pilot.lookup;
    for (line, expected) in [652, 677, 700, 723, 736, 756, 778, 807, 830]
        .into_iter()
        .zip([
            "app:port:spectrum",
            "app:port:fabline",
            "app:cos:covectors",
            "app:cos:cosine",
            "app:cos:stakemag",
            "app:cos:acctstake",
            "app:cos:dividends",
            "app:cos:inclexpo",
            "app:cos:propagation",
        ])
    {
        let (key, rest) = lines[line - 1]
            .strip_prefix(r"\appblock{")
            .unwrap()
            .split_once("}{")
            .unwrap();
        let (title, tail) = rest.split_once('}').unwrap();
        assert_eq!(key, expected);
        if line == 778 {
            assert!(tail.is_empty() && lines[779].starts_with(r"\begin{table}"));
        }
        observe(pilot, notation, code, line, "appblock", title);
    }
    for (first, last) in [(16, 17), (695, 698), (867, 868)] {
        let note = excerpt(lines, first, last);
        observe(
            pilot,
            notation,
            code,
            first,
            "auditnote",
            note.strip_prefix(r"\auditnote{")
                .unwrap()
                .strip_suffix('}')
                .unwrap(),
        );
    }
    for first in [311, 349] {
        let (tag, bookmark) = lines[first - 1]
            .strip_prefix(r"\subsection{The \texorpdfstring{\ftag*{")
            .unwrap()
            .split_once("}}{")
            .unwrap();
        let key = bookmark.strip_suffix("} log}").unwrap();
        assert_eq!(tag, key);
        assert_eq!(
            lines[first],
            format!(r"\label{{subsec:log:{}}}", key.strip_prefix("g:").unwrap())
        );
        observe(
            pilot,
            notation,
            code,
            first,
            "heading",
            &format!("The {} log", spelling(lookup, key)),
        );
    }
    let verb = lines[985]
        .strip_prefix(r"\verb|")
        .unwrap()
        .split_once('|')
        .unwrap()
        .0;
    assert_eq!(verb, r"\RegisterVariance");
    pilot.emit(
        "excerpt:mention:Z986",
        "p",
        &located_runs(
            lookup,
            pilot.document,
            "Z986",
            lines[985].split_once(' ').unwrap().0,
            notation,
        ),
        notation,
    );
}

fn series(pilot: &mut Pilot<'_>, notation: &RenderableNotation<'_, '_, '_>, lines: &[&str]) {
    let code = "G";
    let mut titles = 0;
    for first in [37, 71, 88, 135] {
        let end = lines[first..]
            .iter()
            .position(|l| *l == r"\end{serieslist}")
            .unwrap();
        let opening = lines[first - 1];
        assert!(opening.starts_with(r"\begin{serieslist}"));
        for (offset, row) in lines[first..first + end].iter().enumerate() {
            if let Some((_, tail)) = row.trim().split_once("item{") {
                let (label, title) = tail.split_once("}{").unwrap();
                assert!(label.contains(':'));
                titles += 1;
                observe(
                    pilot,
                    notation,
                    code,
                    first + offset + 1,
                    "series-title",
                    title.split_once('}').unwrap().0,
                );
            }
        }
    }
    assert_eq!(titles, 15);
}

fn capture(notation: &RenderableNotation<'_, '_, '_>, paginated: bool) {
    let mut refrains = std::collections::BTreeSet::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lookup = CheckedPaperLookup::check(&root).unwrap();
    for document in ["paper-pilot", "explainer-pilot"] {
        let mut pilot = Pilot {
            paginated,
            lookup: &lookup,
            document,
            html: "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Inline mathematics</title></head><body>\n".into(),
            annotated: String::new(),
            count: 0,
        };
        let codes: &[&str] = if document == "paper-pilot" {
            &["T", "A", "B", "H", "C", "D", "E", "F", "G", "K", "Z"]
        } else {
            &["X"]
        };
        for &code in codes {
            let source = part(code);
            let lines: Vec<_> = source.lines().collect();
            for (_, parent, openings) in EXCERPTS.iter().filter(|row| row.0 == code) {
                for &line in *openings {
                    let body = witness(code, &lines, line);
                    if !body.is_empty() {
                        observe(&mut pilot, notation, code, line, parent, &body);
                    }
                }
            }
            if code == "X" {
                assert_eq!(refrains.len(), 9);
            }
            if code == "G" {
                series(&mut pilot, notation, &lines);
            }
            for (at, row) in lines.iter().enumerate() {
                let line = at + 1;
                if row.starts_with(if code == "X" {
                    r"\paperrefrain{}{"
                } else {
                    r"\refrain{}{"
                }) {
                    let end = lines[at..]
                        .iter()
                        .position(|row| row.ends_with('}'))
                        .unwrap();
                    let block = excerpt(&lines, line, line + end);
                    let body = block.split_once("{}{").unwrap().1;
                    let prose = body.strip_suffix('}').unwrap();
                    if code == "X" {
                        assert!(refrains.remove(prose), "{prose}");
                    } else {
                        assert!(refrains.insert(prose.to_owned()));
                    }
                    observe(&mut pilot, notation, code, line, "refrain", prose);
                }
            }
            if code == "X" {
                assert!(refrains.is_empty());
                pilot.html.push_str("<ul>\n");
                for (start, end) in [(394, 398), (399, 400), (401, 401)] {
                    let item = excerpt(&lines, start, end);
                    observe(
                        &mut pilot,
                        notation,
                        code,
                        start,
                        "itemize",
                        item.strip_prefix(r"\item ").unwrap(),
                    );
                }
                pilot.html.push_str("</ul>\n");
            }
            if code == "Z" {
                appendix(&mut pilot, notation, &lines);
            }
            if code == "F" {
                assert!(lines[91].contains(r#"Holmstr\"om"#));
                observe(&mut pilot, notation, code, 92, "accent", "Holmström");
            }
            if code == "E" {
                assert_eq!(lines[7], r"\setcounter{subsection}{-1}%");
                assert_eq!(lines[9], "% generated: subsec:prof:gates");
                assert_eq!(lines[36], "% generated: subsec:prof:nonorm");
                assert!(lines[15].starts_with(r"\begin{table}"));
            }
            if code == "K" {
                assert_eq!(lines[74], r"\nobreak\noindent\hfill$\mdlgblksquare$\par");
                observe(&mut pilot, notation, code, 75, "closing", "◼");
            }
        }
        eprintln!("{document} {} inline leaves", pilot.count);
        pilot.html.push_str("</body></html>\n");
        assert!(pilot.annotated.ends_with("\n\n"));
        pilot.annotated.pop();
        let expected = match (document, paginated) {
            ("paper-pilot", true) => 682,
            ("paper-pilot", false) => 680,
            _ => 6,
        };
        assert_eq!(pilot.count, expected);
        if document == "explainer-pilot" {
            assert_eq!(pilot.html.matches("<li>").count(), 3);
            assert_eq!(
                pilot
                    .html
                    .split("<li>")
                    .skip(1)
                    .map(|part| part.split_once("</li>").unwrap().0.matches("<em>").count())
                    .sum::<usize>(),
                2
            );
        }
        let registry = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../registry/markdown-inline-styles/candidates");
        let (directory, mut files) = if paginated {
            (
                registry.join("087b").join(document),
                forge_pages(&pilot.annotated),
            )
        } else {
            let reader = markdown::erase_annotations(&pilot.annotated).unwrap();
            (
                registry.join("087a").join(document),
                vec![
                    ("en.md".into(), reader),
                    ("en.annotated.md".into(), pilot.annotated),
                ],
            )
        };
        files.push(("en.html".into(), pilot.html));
        for (name, bytes) in files {
            let file = directory.join(name);
            if paginated && std::env::var_os("FTOO_WRITE_087B_CANDIDATES").is_some() {
                std::fs::create_dir_all(&directory).unwrap();
                std::fs::write(&file, bytes).unwrap();
            } else {
                let frozen = std::fs::read_to_string(&file).unwrap();
                // The original Markdown predates the operator projection of ADR 088.
                if !paginated && file.extension().is_some_and(|ext| ext == "md") {
                    assert_eq!(plan::forge_operators(&frozen), bytes);
                } else {
                    assert_eq!(frozen, bytes);
                }
            }
        }
    }
}

// Keep each annotated unit intact, including list and heading boundaries.
// Count code-delimited equations, never dollars contributed by escaped text.
fn forge_pages(annotated: &str) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let mut page = String::new();
    let mut count = 0;
    for block in annotated.split("\n\n") {
        let leaves = block.matches("$`").count();
        assert!(leaves <= 28);
        if count + leaves > 28 {
            pages.push(std::mem::take(&mut page));
            count = 0;
        }
        if !page.is_empty() {
            page.push_str("\n\n");
        }
        page.push_str(block);
        count += leaves;
    }
    pages.push(page);
    let mut files = Vec::new();
    for (index, marked) in pages.into_iter().enumerate() {
        let number = index + 1;
        let reader = markdown::erase_annotations(&marked).unwrap();
        let leaves = marked.matches("$`").count();
        for body in [&reader, &marked] {
            assert!(leaves <= 28);
            assert_eq!(body.matches("$`").count(), leaves);
            assert_eq!(body.matches("`$").count(), leaves);
            assert!(!body.contains(r"\operatorname"));
            assert!(body.lines().all(|line| line.trim_end() == line));
        }
        files.push((format!("en-{number:02}.md"), reader));
        files.push((format!("en-{number:02}.annotated.md"), marked));
    }
    files
}

#[test]
fn forge_pages_keep_an_exactly_full_unit_together() {
    let block = "$`w`$".repeat(28);
    let files = forge_pages(&format!("{block}\n\n$`σ<0`$"));
    assert_eq!(files.len(), 4);
    assert_eq!(files[0].1, block);
    assert_eq!(files[2].1, "$`σ<0`$");
}
