# Markdown inline-style observations · `reg:documents:markdown-inline-styles-observations`

The source inventory is reproducible from the published body files with `rg -o '\\(emph|textbf|textsc|textit|itshape|scshape|texttt|verb)\b' documents/paper/parts/*.tex documents/paper/explainer/explainer.tex | sed 's/.*\\/\\/' | sort | uniq -c`; its counts are 310 `emph`, 234 `textbf`, 13 `itshape`, 2 `scshape`, 1 `texttt`, and 1 `verb`, totaling 561 calls across twelve files. `textsc` and `textit` have zero direct body calls. Declaration forms and verbatim syntax require context-aware conversion; this lexical count is not a claim that every call is prose.

Macro-mediated styles are outside that count: `rg -o '\\(gradeword|gloss|virtue)\b' documents/paper/parts/*.tex documents/paper/explainer/explainer.tex | sed 's/.*\\/\\/' | sort | uniq -c` gives 47 `gradeword` calls yielding small capitals, 19 `gloss` calls yielding footnote-sized italic, and 16 `virtue` calls yielding bold upright or bold italic; tag macros yield upright small capitals, while references alone add italic (`documents/paper/macros_overlap.tex:169-170,270,319-330`; `documents/paper/main_explainer.tex.in:159`).

The per-file command is `rg -o '\\(emph|textbf|textsc|textit|itshape|scshape|texttt|verb)\b' documents/paper/parts/*.tex documents/paper/explainer/explainer.tex | cut -d: -f1 | sort | uniq -c`; it yields front 25, partA 67, partB 81, gateways 7, partC 53, partD 33, partE 29, partF 43, partG 20, coda 8, appendices 76 and explainer 119, matching the source census's S column.

The candidate pages give exact cited source fragments or identify constructed controls, proposed Markdown spellings where the context permits a candidate, and faithful and unfaithful outcomes. No style argument in the twelve body files contains another style call. The signed-out forge view at commit `f88f7a11828ef50cd585456173bfe6c8add93670` received emphasis and strong as `em` and `strong` in the tested contexts, but removed the inline `style` attribute from both the small-capital heading and regular-weight table-header spans. The observation sheet records each received structure and the narrower admission. Mathematics inside styled spans and displays remains refused under ADR 022 (`dec:documents:markdown-mathematics`) unless separately admitted.

A style call followed directly by a comma occurs 40 times on 39 source lines, from `rg -o '\\(emph|textbf|itshape|scshape|texttt|verb)\{[^{}]*\},' documents/paper/parts/*.tex documents/paper/explainer/explainer.tex` and the corresponding `rg -n` command; S10 cites one such line.

Table layout is outside this style record: 134 style calls occur within `tabular`, `tabularx` or `xltabular` environments by `awk '/\\begin\{(tabular|tabularx|xltabular)\}/ { t=1 } t { c+=gsub(/\\(emph|textbf|textsc|textit|itshape|scshape|texttt|verb)([^[:alnum:]_]|$)/,"&") } /\\end\{(tabular|tabularx|xltabular)\}/ { t=0 } END { print c }' documents/paper/parts/*.tex documents/paper/explainer/explainer.tex`; S03, S20 and S24 probe style appearance without admitting the table structure. List structure is outside this style record: six `\item \textbf` openings occur, and S23 probes one without admitting list layout. Display translation is outside this style record: the one `\boxed{\textbf` occurrence and three `\eqtag` arguments containing `\emph` are retained as S25–S26 with no proposed Markdown display spelling. Heading layout is outside this style record: S04 preserves the small-capital title context without claiming its size or centering.

| Cases | Candidate page | Observation | Admission |
| --- | --- | --- | --- |
| S01–S06 | [basic faces](markdown-inline-styles/candidates/01-basic.md) | S01–S03 and S05–S06 faithful; S04 lost small capitals | S04 refused; code uses the existing mention path. |
| S07–S12 | [boundaries](markdown-inline-styles/candidates/02-boundaries.md) | Faithful; S08–S09 are constructed nested controls | Nesting refused; other tested prose boundaries admitted. |
| S13–S19 | [identity comments and mathematics](markdown-inline-styles/candidates/03-contexts.md) | Comments invisible; styles and mathematics rendered | S16 is constructed; styled mathematics remains refused by ADR 022. |
| S20–S26 | [structural contexts](markdown-inline-styles/candidates/04-structural.md) | S20 lost regular weight; S21–S24 faithful; S25–S26 unobserved | S20 and S25–S26 refused; table, list and display structure is outside this record. |

The [observation sheet](markdown-inline-styles/observation-sheet.md) records the expected and actual appearance independently for each case. The existing character record (`dec:units:reader-character-typography`) requires decoded punctuation and spacing to survive alongside styles.

## ADR 079 Stage A

The independent screen check used an embedded Chromium-class webview at 1024 × 768 and 375 × 812. GitHub showed the Sign in link in the header. The HTML and Markdown comparison at `4ed4046` used the files from `c9ffaae9`. Five files carry the same bytes at `dec5f51d`. The signed-out GitHub check at `c9c0655` covered the corrected annotated explainer and a second reading of its reader Markdown. The temporary branches were removed after capture.

All six surfaces passed at both widths. The HTML bounding box measured 1009.2px within 1024px and 360px within 375px. Both local HTML pages returned HTTP 200 with zero external requests, console errors, `.merror` elements, raw dollar signs or literal `\hline` commands. At 375 × 812 the wide explainer display scrolled inside a 328.01px container with a visible focus outline. The page held its width.

**ACCEPT WITH NOTES** under (`dec:documents:typed-multi-child-containers`). The viewer exposed neither `navigator.userAgent` nor `document.fonts`. Other engines, browser zoom, screen-reader speech and a light/dark comparison remain unobserved. The grade in the front table at line 275, nested series displays, math-mode `\quoted`, heading math and table math remain outside this admission. Plain prose already passes in series items. Every authored series item still contains unsupported content. The epistemology heading and the coda paragraph with overlapping `snk:anch` and `snk:anch-t` use the test-only `observing_fixture()` switch. Both remain closed in release builds.

Gateway I (`#result-part-probe`) preceded appendix block 1.1 (`#result-app-probe`) and the display-first 18.1 (`#result-app-alignment`). Statement 1.1 (The directive) cont-anch held two paragraphs. Statement 1.2 (Love and wisdom) had a blank grade. Insight 1.2 and Remark 1.3 · probe:graded feas (`#result-probe-graded`) kept their numbers. Epistemology 18.1 had no departure footer. Economics 13.1 linked → §0 and B4. The explainer retained its Formal: notes and the direct italic refrain *What does the premise buy?*

The HTML gloss kept `cosines`, the nonbreaking space and the small parenthesized explanation in one span. The three emphasized phrases were “pure direction-numbers between ”, “ and ” and “, with all size divided out”. The two MathML siblings read −1 and 1. The reader at `4ed4046` and the annotated explainer at `c9c0655` each showed three `<em>` elements in the gloss paragraph and three math renderers in the document, with zero literal asterisks, raw dollar signs or visible comments. On HTML and GitHub, “Keep the standing balance apart from each event.” stayed inside the first Ambivalence item before Felt-zero and The seal. Formal: linked pr:agg, pr:agg (Thm. 15.2), §0 and pr:agg in order to `#result-pr-agg` and `#the-object-the-stance-the-generators`.

At `4ed4046`, column zero of `explainer-pilot/en.annotated.md:61` began with `<!-- semantic gloss -->` followed immediately by prose. CommonMark HTML block type 2 consumed the line and exposed emphasis delimiters and formula source. Paragraph and item openings now place the semantic comment on its own line. At `c9c0655` the annotated explainer showed all three emphasis segments and both −1 and 1 math leaves with zero literal asterisks, raw dollar signs or comment leaks.

| Pilot | Candidate | SHA-256 | Status |
| --- | --- | --- | --- |
| explainer-pilot | [en.annotated.md](markdown-inline-styles/candidates/079/explainer-pilot/en.annotated.md) | `c40d743f91cfc6bfa2c193c4dd7ddc1ec5d9a40d0971b2bf3e1692c3668b29f3` | ACCEPT WITH NOTES |
| explainer-pilot | [en.html](markdown-inline-styles/candidates/079/explainer-pilot/en.html) | `8452aa7e8fb9de4ff7f7d4e37c2ef5c5de9652a97b8f2d35bea2f62e0ebc6c99` | ACCEPT WITH NOTES |
| explainer-pilot | [en.md](markdown-inline-styles/candidates/079/explainer-pilot/en.md) | `12cb05c48cc871bc9d8b033658ebee9f491b3f45d374575f0763a7d09ae86f98` | ACCEPT WITH NOTES |
| paper-pilot | [en.annotated.md](markdown-inline-styles/candidates/079/paper-pilot/en.annotated.md) | `c28a3ced75bea8363baabafc2b7e37847ddde5ae9dee389228d6ab90e8791bc2` | ACCEPT WITH NOTES |
| paper-pilot | [en.html](markdown-inline-styles/candidates/079/paper-pilot/en.html) | `10d0c34466c5cd28e81b133fe6bd4f7332fd69b2ef6786fb5a1a5c90f2dc3eb6` | ACCEPT WITH NOTES |
| paper-pilot | [en.md](markdown-inline-styles/candidates/079/paper-pilot/en.md) | `19567448e0173d18f2a8222104fd75df6b0d974c6a861d40e49f1639eeda7eb5` | ACCEPT WITH NOTES |

## ADR 080 Stage A

Independent review at 1024 × 768 and 375 × 812 passed all six retained surfaces under (`dec:documents:reviewed-paper-references-and-economics-departures`). Both local HTML pages returned HTTP 200 without external requests or console errors. Signed-out GitHub rendered reader and annotated Markdown alike without visible comments. All pages held their width.

The companion displayed the documentary record link and five formal-note links with the expected arrow, title and page. The coda kept both overlapping keys. Economics 13.1 showed emphasis, inline w, strong text, B4 and both linked citations inside one cell with a right-aligned footer. Economics 22.1 retained A. Sen 1999 and its own departure.

The first Forge reading left the emphasis delimiters and math backticks visible inside the raw economics paragraph. The second reading covered the two corrected paper Markdown files. Blank lines now separate the cell header, prose and footer. Four surfaces retained their first reading unchanged.

**ACCEPT WITH NOTES** for the listed contexts. Other engines, zoom levels and speech output remain unobserved.

| Surface | SHA-256 | Result |
| --- | --- | --- |
| [explainer-pilot/en.annotated.md](markdown-inline-styles/candidates/080/explainer-pilot/en.annotated.md) | `eaf94ab3207d23637e62748771ae17ff3fcc4b18fe32c41cbf65e10d5db97baa` | PASS |
| [explainer-pilot/en.md](markdown-inline-styles/candidates/080/explainer-pilot/en.md) | `58da6171c944bb7ebbaa2a755f1b6e66207481cc7ebafd7bf72b6b8552501860` | PASS |
| [paper-pilot/en.annotated.md](markdown-inline-styles/candidates/080/paper-pilot/en.annotated.md) | `dae7c9364497f1826b8dbc64723ec6ffe4290e12b100723962b8cdedb6235fa9` | PASS |
| [paper-pilot/en.md](markdown-inline-styles/candidates/080/paper-pilot/en.md) | `8ac3539789669e17cfcedfdece6ca7f2738d6a07d1c97ff96ae6be04fb8728a9` | PASS |

## ADR 082 Stage A

Independent readings at `1024 × 768` and `375 × 812` covered local HTML and signed-out GitHub reading and annotated Markdown. Remark A.10 retained the italic `c:nu`, its colon, the explanation after the dash and the closing parenthesis. Only an explained grant has a visible opening. Row 2 of (A.26) held the upright posted subscript. Its `\colon` leaves a slight punctuation space before `nu`. Appendix (18.1) displayed the complete cosine fraction. All three inline norms rendered with `>0` inside the second expression. Both Markdown readings agreed, annotations stayed invisible and the pages fit both widths. Other engines, zoom settings and speech output remain unobserved.

**ACCEPT WITH NOTES** applies only to these expressions and parents.

| Pilot | Candidate | SHA-256 | Status |
| --- | --- | --- | --- |
| paper-pilot | [en.annotated.md](markdown-inline-styles/candidates/082/paper-pilot/en.annotated.md) | `864d7f4ee152478832536e1b85579974e304a040accf829cb8ae34819f5364cd` | ACCEPT WITH NOTES |
| paper-pilot | [en.html](markdown-inline-styles/candidates/082/paper-pilot/en.html) | `ccce1eac86cb6470865f5e519de3cbd1944871ce66663a1f909d6a2f2aafa02b` | ACCEPT WITH NOTES |
| paper-pilot | [en.md](markdown-inline-styles/candidates/082/paper-pilot/en.md) | `9d27f8b29205fa4d8da616afc58d7f627baa844d3d94d98db1f8e531937f45bd` | ACCEPT WITH NOTES |
