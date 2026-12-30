# HTML mathematics observation candidates · `reg:documents:html-mathematics-observations`

The bounded exact-source profile admits direct inline mathematical runs in paragraph bodies whose expanded sources are `({\underbrace{{c}_{1}}_{\text{pending}}}={\frac{1}{3}})` and `{c}_{1}`; the compared comovfield source `S` with native invocation `\comovfield{}` extends the profile only with a passing H6 browser observation. Their presentation nodes are `math`, `semantics`, `mrow`, `mi`, `mn`, `mo`, `mtext`, `msub`, `munder`, `mfrac` and `annotation`; the source-specific inventory includes `stretchy="true"` and `stretchy="false"` on `mo`. The complete explainer flow is admitted as one unnumbered display with its terminal stop in the explainer screen, under its own observed exact-source profile: `math` with the MathML namespace and `display="block"`, `semantics`, `mrow`, `mi` with `mathvariant="normal"` where emitted, `mo` with `stretchy="true"` where emitted, `mtext`, `msub`, `munder`, `mover` with `accent="true"`, and `annotation` with `encoding="application/x-tex"`, inside `div class="equation" tabindex="0"` with `.equation{max-width:100%;min-width:0;overflow-x:auto}` and `.equation:focus-visible{outline:3px solid #a34500;outline-offset:3px}`. Its face line is `math{font-family:'Pagella Math';font-weight:400;font-style:normal}math mtext{font-family:'Pagella',serif}`. The writer checks the source-specific tree and the emitted container before emission, and recovery checks them after emission; the [independent page review](explainer-flow-html-review.md) records the emitted style's difference from the candidate. The measured browser results admit the coefficient sources and the compared comovfield source only for their named direct paragraph contexts, and the complete flow only for its named display context; the other pages are evidence probes.

The retained [first observation](html-mathematics/observation-first.md) and [second observation](html-mathematics/observation-second.md) record Chromium 156.0.8078.100 on Linux; the [empty sheet](html-mathematics/observation-sheet.md) preserves the measurement form. H4 is byte-equal to the generated paragraph fixture asserted by the codegen test. H1, H2, H3, H5 and G1 are hand-composed boundary probes and admit no production transformation. Their source-to-node correspondences are given on the pages; linked handles in the probes target local test anchors, which do not establish public document destinations.

H1 displays the paper's equation number (22.1) and H3 displays (A.21), both read from retained PDF text. H1 and H2 showed lowercase linked handles and genuine italic small capitals in formulas and upright small capitals in handles with synthesis disabled. H1's display numbers were beside and vertically centred on the formula at desktop width; at 375 px the numbers overprinted formulas in the unscrolled grid cells. The revised H1 page adds `overflow-x:auto` to each grid-cell display body as a proposal that has not been observed. H3's separate accent sat properly, while its reserved line height doubled the pitch. H5's original variant attributes lost their alphabet distinctions and its proposed Unicode letters preserved them; G1's measured fraction geometry supports MATH-table use. None of these probe repairs is admitted for production.

| Case | Source or control | Retained page | SHA-256 | Status |
| --- | --- | --- | --- | --- |
| H1 | `documents/paper/parts/coda.tex:14-20`, boxed three-way display | `html-mathematics/h1.html` | `36ccae1ac000e9fb0e96c64ab38d5a5e6169c3453d9022ca9fb01bcb6cd76c0c` | Original and border measured at prior hash; grid-cell scrolling pending |
| H2 | `documents/paper/parts/front.tex:232`, inline linked set | `html-mathematics/h2.html` | `d6c44e0b8364f1a59047c33479defdc6bc1905a4dfe5d144c8f0d41f584c9daf` | Links and small capitals measured |
| H3 | `documents/paper/parts/appendices.tex:174-176`, numbered unboxed display | `html-mathematics/h3.html` | `8a7b0107993a26c5d4fe9e071d0f72deb8c9fb72cc02cb1f8df36176ff2805b8` | Display and proposals measured; repairs unadmitted |
| H4 | Pre-ADR 074 parenthesized coefficient and subscript probe (`({\underbrace{{c}_{1}}_{\text{pending}}}={\frac{1}{3}})` and `{c}_{1}`); `crates/ftoo_codegen/src/documents/tests/html.rs:1277` (`COEFFICIENT`) | `html-mathematics/h4.html` | `a8a05ff26e9973ff1d397bf9fa603b07a35648d565e282ec4c7d06952e1894ac` | Direct paragraph profile observed |
| H5 | `documents/paper/parts/partB.tex:731` and `appendices.tex:33,358`, alphabet forms | `html-mathematics/h5.html` | `4c804f8523f09a3807b5934e469227b0e48f36e5bce2ac7b96f2d32927c6aaa9` | Original loses variants; Unicode repair measured, unadmitted |
| G1 | Controlled fraction from H4 with prose-face control | `html-mathematics/g1.html` | `5a1f8a70af97320072a00a55b6ad835cdc74b5a55961384a83455c2c464abead` | Math-face layout table use supported by measurements; bar thickness measured at prior hash `6d54793e0a2bc1af7d700b744ec51c5e6966b1b2734655003734943a629c1166` |
| H6 | `units/statements/coda-whole-field.toml:8`, compared comovfield source `S`, inline in prose and standing alone; `support_required_html_comoving_symbol_recovers_exact_presentation` ties the probe to the writer | `html-mathematics/h6.html` | `f8068bbc7dae84fcbe14796550aa42c7832bed455b2a6b3fec0ecc78d929dad7` | Observed pass in the [observation sheet](html-mathematics/h6-observation-sheet.md); the tool's accessibility tree omitted the symbol and speech was not observed |
| `explainer-flow-block` | `units/statements/explainer-overlap-flow.toml`, complete unnumbered display rendered through the pinned strict adapter in display mode; [observation](html-mathematics/explainer-flow-observation.md) | `html-mathematics/explainer-flow.html` | `1fb8faf3e405fef308d51357b905d967efa014e715d5201123755988d75869b3` | Observed exact-source display profile admitted for the explainer screen only; unobserved contexts remain withheld |

The two filled component sheets distinguish measured results, proposed repairs and unobserved engines, zoom and speech; the revised H1 grid-cell scroll remains pending a separate look. The unfilled component sheet remains a reusable observation form; the explainer flow's filled sheet states its measured and unobserved slots.

## ADR 079 Stage A

The independent screen check used an embedded Chromium-class webview at 1024 × 768 and 375 × 812. GitHub showed the Sign in link in the header. The HTML and Markdown comparison at `4ed4046` used the files from `c9ffaae9`. Five files carry the same bytes at `dec5f51d`. The signed-out GitHub check at `c9c0655` covered the corrected annotated explainer and a second reading of its reader Markdown. The temporary branches were removed after capture.

All six surfaces passed at both widths. The HTML bounding box measured 1009.2px within 1024px and 360px within 375px. Both local HTML pages returned HTTP 200 with zero external requests, console errors, `.merror` elements, raw dollar signs or literal `\hline` commands. At 375 × 812 the wide explainer display scrolled inside a 328.01px container with a visible focus outline. The page held its width.

**ACCEPT WITH NOTES** under (`dec:documents:typed-multi-child-containers`). The viewer exposed neither `navigator.userAgent` nor `document.fonts`. Other engines, browser zoom, screen-reader speech and a light/dark comparison remain unobserved. The grade in the front table at line 275, nested series displays, math-mode `\quoted`, heading math and table math remain outside this admission. Plain prose already passes in series items. Every authored series item still contains unsupported content. The epistemology heading and the coda paragraph with overlapping `snk:anch` and `snk:anch-t` use the test-only `observing_fixture()` switch. Both remain closed in release builds.

The HTML gloss kept `cosines`, the nonbreaking space and the small parenthesized explanation in one span. The three emphasized phrases were “pure direction-numbers between ”, “ and ” and “, with all size divided out”. The two MathML siblings read −1 and 1. The reader at `4ed4046` and the annotated explainer at `c9c0655` each showed three `<em>` elements in the gloss paragraph and three math renderers in the document, with zero literal asterisks, raw dollar signs or visible comments. On HTML and GitHub, “Keep the standing balance apart from each event.” stayed inside the first Ambivalence item before Felt-zero and The seal. Formal: linked pr:agg, pr:agg (Thm. 15.2), §0 and pr:agg in order to `#result-pr-agg` and `#the-object-the-stance-the-generators`.

Each explainer Markdown role showed three math renderers and each paper role showed six. The prose quotations beside f:felt, f:cap and f:stake, the two-row align under granting and the boxed equation 18.1 in the appendix block rendered cleanly. The paper had zero raw dollar signs, literal `\hline` commands or visible comments.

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

The companion gloss retained −1 and 1. The proof-of-work variable between Compare and at appeared as inline MathML in HTML and as a single w in the Forge math renderer without quotes or backticks. Other economics expressions and parents remain outside this reading.

**ACCEPT WITH NOTES** for the listed contexts. Other engines, zoom levels and speech output remain unobserved.

| Surface | SHA-256 | Result |
| --- | --- | --- |
| [explainer-pilot/en.html](markdown-inline-styles/candidates/080/explainer-pilot/en.html) | `1303b61086fc546e6d18a4710a2d6459cb30e655d9ec5cee69f838edc04ac755` | PASS |
| [paper-pilot/en.html](markdown-inline-styles/candidates/080/paper-pilot/en.html) | `de7a6bbc6109e0330d665623bde17c11be193f3346faa7e08a22e73e27f6ae5e` | PASS |

## ADR 082 Stage A

Independent readings at `1024 × 768` and `375 × 812` covered local HTML and signed-out GitHub reading and annotated Markdown. Remark A.10 retained the italic `c:nu`, its colon, the explanation after the dash and the closing parenthesis. Only an explained grant has a visible opening. Row 2 of (A.26) held the upright posted subscript. Its `\colon` leaves a slight punctuation space before `nu`. Appendix (18.1) displayed the complete cosine fraction. All three inline norms rendered with `>0` inside the second expression. Both Markdown readings agreed, annotations stayed invisible and the pages fit both widths. Other engines, zoom settings and speech output remain unobserved.

**ACCEPT WITH NOTES** applies only to these expressions and parents.

| Pilot | Candidate | SHA-256 | Status |
| --- | --- | --- | --- |
| paper-pilot | [en.annotated.md](markdown-inline-styles/candidates/082/paper-pilot/en.annotated.md) | `864d7f4ee152478832536e1b85579974e304a040accf829cb8ae34819f5364cd` | ACCEPT WITH NOTES |
| paper-pilot | [en.html](markdown-inline-styles/candidates/082/paper-pilot/en.html) | `ccce1eac86cb6470865f5e519de3cbd1944871ce66663a1f909d6a2f2aafa02b` | ACCEPT WITH NOTES |
| paper-pilot | [en.md](markdown-inline-styles/candidates/082/paper-pilot/en.md) | `9d27f8b29205fa4d8da616afc58d7f627baa844d3d94d98db1f8e531937f45bd` | ACCEPT WITH NOTES |
