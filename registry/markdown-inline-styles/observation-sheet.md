# Inline-style observation sheet

The candidate pages were viewed signed out in the public forge file view at commit `f88f7a11828ef50cd585456173bfe6c8add93670`. The rendered article element was read with anchor links and descriptive paragraphs omitted and `dir="auto"` attributes removed. The structures below are received element structures, not raw Markdown bytes or a font inventory. Only the proposed delimiters and identity comments follow the writer's bytes; surrounding fixture text can differ because the writer encodes ASCII punctuation as numeric entities. Admission is narrower than rendering: ADR 022 refuses styled mathematics, the unit style syntax refuses nesting, and display cases S25–S26 were not viewed.

The mention writer entity-escapes every ASCII punctuation character except comma, period, colon, semicolon, question mark and exclamation mark; it would emit `&#92;` for the backslash in S06. S06 records the candidate page's observed structure, not the writer's bytes, and the mention scanner refuses that backslash.

| Candidate page | Candidate commit | SHA-256 before viewing |
| --- | --- | --- |
| [basic faces](candidates/01-basic.md) | `f88f7a11828ef50cd585456173bfe6c8add93670` | `7b4283ad497dd257e096c97461745317c14a9251366529b6ebf8a40ff7722e40` |
| [boundaries](candidates/02-boundaries.md) | `f88f7a11828ef50cd585456173bfe6c8add93670` | `f509b2ec2f0167ed3ea11e1b3d6c4d722bb40243252ceb0a5deb38bc36d0023a` |
| [identity comments and mathematics](candidates/03-contexts.md) | `f88f7a11828ef50cd585456173bfe6c8add93670` | `b2c433c9cd1952ff7c6ca021b063a1071f6cebdd9658713ecce615083d20475d` |
| [structural contexts](candidates/04-structural.md) | `f88f7a11828ef50cd585456173bfe6c8add93670` | `0525ffff266676393d1da596bd04e3b6454284f6a5c0d0e1b1975c974dd614f2` |

| Case | Received element structure | Rendering verdict | Admission |
| --- | --- | --- | --- |
| S01 | `<p><em>could</em> move through this edge.</p>` | Faithful emphasis | Emphasis in ordinary prose |
| S02 | `<p><strong>capacity</strong>: how much could move.</p>` | Faithful strong weight | Strong in ordinary prose |
| S03 | Table with one header cell `Comparison` and one body cell `<td><em>what could move / what did move</em></td>` | Faithful style in cell | Refused while table structure is outside this style admission |
| S04 | `<h4 tabindex="-1" class="heading-element"><span>A Field Theory of Overlap</span></h4>`; `style` removed | Unfaithful small capitals | Refused |
| S05 | `<p>A <code>nec</code> subsection.</p>` | Faithful code mention | Existing mention path |
| S06 | `<p><code>\RegisterVariance</code> supplies variance heads.</p>` | Faithful literal code element | Mention parser must first admit backslash |
| S07 | `<p><strong>capacity</strong>: how much <em>could</em> move.</p>` | Faithful runs separated by text | Strong and emphasis in prose with intervening text |
| S08 | `<p><strong>felt <em>total</em></strong> remains.</p>` | Faithful constructed nesting | Refused authored nesting |
| S09 | `<p><em>a <strong>fact</strong></em> remains.</p>` | Faithful constructed nesting | Refused authored nesting |
| S10 | `<p><em>helped</em>, <em>untouched</em>, or <em>harmed</em>.</p>` | Faithful commas outside emphasis | Emphasis in prose |
| S11 | `<p><em>And must — once the sufferer's own weighing is in hand</em>: the total is built on no shared rod.</p>` | Faithful colon outside emphasis | Emphasis in prose |
| S12 | `<p>What the event cost or paid <em>you, by your own caring</em>. This is the quiet marvel.</p>` | Faithful period outside emphasis | Emphasis in prose |
| S13 | `<p><strong>non-dimensional source</strong> src:nd, recovered never.</p>` | Faithful strong beside invisible label comment | Strong and tag in prose with intervening space |
| S14 | `<p><em>De gustibus</em> a:degustibus forbids exactly this.</p>` | Faithful emphasis beside invisible cite comment | Emphasis and citation in prose with intervening space |
| S15 | `<p><em>Existence</em> gen:w-exists: there is an input.</p>` | Faithful emphasis beside invisible label comment | Emphasis and tag in prose with intervening space |
| S16 | `<p><em>word src:nd</em>; <em>word a:degustibus</em>.</p>` | Faithful constructed comments inside emphasis | Comment-bearing children may retain identity |
| S17 | `<p><em>instrument</em>: <math-renderer class="js-inline-math" ...>$R$</math-renderer> cannot read a rate at rest.</p>` | Faithful style beside mathematics | Mathematics remains governed by ADR 022 |
| S18 | `<td><strong><math-renderer ...>$g$</math-renderer> (the on/off)</strong></td>` | Mathematics visibly rendered inside strong | Styled mathematics refused by ADR 022 |
| S19 | `<p><em><math-renderer ...>$i$</math-renderer>'s</em> counterfactual defector.</p>` | Mathematics visibly rendered inside emphasis | Styled mathematics refused by ADR 022 |
| S20 | First table header row `<th><span>register</span></th><th><span>tags</span></th><th><span>gloss</span></th>`; `style` removed | Unfaithful regular weight; default header weight remains | Refused |
| S21 | `<p>The anchor-<em>scarce</em> corner.</p>` | Faithful hyphen before emphasis | Emphasis in prose |
| S22 | `<p>The <em>self</em>-believed report.</p>` | Faithful hyphen after emphasis | Emphasis in prose |
| S23 | `<ul><li><strong>Ambivalence</strong>: real stake, but the components cancel.</li></ul>` | Faithful strong in list item | Admitted for checked plain itemize items; emphasis in a list item still needs its own observation |
| S24 | Second table header row `<th><strong>the plain rule</strong></th><th><strong>why it matters</strong></th>` | Faithful strong in table header | Refused while table structure is outside this style admission |
| S25 | No received structure; display case not viewed | Unobserved | Refused pending display admission |
| S26 | No received structure; display case not viewed | Unobserved | Refused pending display admission |

## ADR 079 Stage A

The independent screen check used an embedded Chromium-class webview at 1024 × 768 and 375 × 812. GitHub showed the Sign in link in the header. The HTML and Markdown comparison at `4ed4046` used the files from `c9ffaae9`. Five files carry the same bytes at `dec5f51d`. The signed-out GitHub check at `c9c0655` covered the corrected annotated explainer and a second reading of its reader Markdown. The temporary branches were removed after capture.

All six surfaces passed at both widths. The HTML bounding box measured 1009.2px within 1024px and 360px within 375px. Both local HTML pages returned HTTP 200 with zero external requests, console errors, `.merror` elements, raw dollar signs or literal `\hline` commands. At 375 × 812 the wide explainer display scrolled inside a 328.01px container with a visible focus outline. The page held its width.

**ACCEPT WITH NOTES** under (`dec:documents:typed-multi-child-containers`). The viewer exposed neither `navigator.userAgent` nor `document.fonts`. Other engines, browser zoom, screen-reader speech and a light/dark comparison remain unobserved. The grade in the front table at line 275, nested series displays, math-mode `\quoted`, heading math and table math remain outside this admission. Plain prose already passes in series items. Every authored series item still contains unsupported content. The epistemology heading and the coda paragraph with overlapping `snk:anch` and `snk:anch-t` use the test-only `observing_fixture()` switch. Both remain closed in release builds.

Gateway I (`#result-part-probe`) preceded appendix block 1.1 (`#result-app-probe`) and the display-first 18.1 (`#result-app-alignment`). Statement 1.1 (The directive) cont-anch held two paragraphs. Statement 1.2 (Love and wisdom) had a blank grade. Insight 1.2 and Remark 1.3 · probe:graded feas (`#result-probe-graded`) kept their numbers. Epistemology 18.1 had no departure footer. Economics 13.1 linked → §0 and B4. The explainer retained its Formal: notes and the direct italic refrain *What does the premise buy?*

The HTML gloss kept `cosines`, the nonbreaking space and the small parenthesized explanation in one span. The three emphasized phrases were “pure direction-numbers between ”, “ and ” and “, with all size divided out”. The two MathML siblings read −1 and 1. The reader at `4ed4046` and the annotated explainer at `c9c0655` each showed three `<em>` elements in the gloss paragraph and three math renderers in the document, with zero literal asterisks, raw dollar signs or visible comments. On HTML and GitHub, “Keep the standing balance apart from each event.” stayed inside the first Ambivalence item before Felt-zero and The seal. Formal: linked pr:agg, pr:agg (Thm. 15.2), §0 and pr:agg in order to `#result-pr-agg` and `#the-object-the-stance-the-generators`.

Seven linked citation groups reached the nine entries at the `#bibliography-*` destinations in source order. The readings were Akerlof 1970; Spence 1973, Rothschild and Stiglitz (1976), Duhem 1954; Quine 1951, A. Sen 1999, Douceur (2002), Goodhart 1984 and Andreoni 1990.

Each destination resolved once. The checked fragments were `#the-object-the-stance-the-generators`, `#result-b-salience`, `#equation-eq-op-recess`, `#method-self-limit` and `#result-deon-test`.

Each explainer Markdown role showed three math renderers and each paper role showed six. The prose quotations beside f:felt, f:cap and f:stake, the two-row align under granting and the boxed equation 18.1 in the appendix block rendered cleanly. The paper had zero raw dollar signs, literal `\hline` commands or visible comments.

The paragraph beginning “Three tenses of one verb.” appeared in full on HTML and GitHub with valid `#method-self-limit` and `#result-deon-test` links and no stray markup.

At `4ed4046`, column zero of `explainer-pilot/en.annotated.md:61` began with `<!-- semantic gloss -->` followed immediately by prose. CommonMark HTML block type 2 consumed the line and exposed emphasis delimiters and formula source. Paragraph and item openings now place the semantic comment on its own line. At `c9c0655` the annotated explainer showed all three emphasis segments and both −1 and 1 math leaves with zero literal asterisks, raw dollar signs or comment leaks.

| Pilot | Candidate | SHA-256 | Status |
| --- | --- | --- | --- |
| explainer-pilot | [en.annotated.md](../markdown-inline-styles/candidates/079/explainer-pilot/en.annotated.md) | `c40d743f91cfc6bfa2c193c4dd7ddc1ec5d9a40d0971b2bf3e1692c3668b29f3` | ACCEPT WITH NOTES |
| explainer-pilot | [en.html](../markdown-inline-styles/candidates/079/explainer-pilot/en.html) | `8452aa7e8fb9de4ff7f7d4e37c2ef5c5de9652a97b8f2d35bea2f62e0ebc6c99` | ACCEPT WITH NOTES |
| explainer-pilot | [en.md](../markdown-inline-styles/candidates/079/explainer-pilot/en.md) | `12cb05c48cc871bc9d8b033658ebee9f491b3f45d374575f0763a7d09ae86f98` | ACCEPT WITH NOTES |
| paper-pilot | [en.annotated.md](../markdown-inline-styles/candidates/079/paper-pilot/en.annotated.md) | `c28a3ced75bea8363baabafc2b7e37847ddde5ae9dee389228d6ab90e8791bc2` | ACCEPT WITH NOTES |
| paper-pilot | [en.html](../markdown-inline-styles/candidates/079/paper-pilot/en.html) | `10d0c34466c5cd28e81b133fe6bd4f7332fd69b2ef6786fb5a1a5c90f2dc3eb6` | ACCEPT WITH NOTES |
| paper-pilot | [en.md](../markdown-inline-styles/candidates/079/paper-pilot/en.md) | `19567448e0173d18f2a8222104fd75df6b0d974c6a861d40e49f1639eeda7eb5` | ACCEPT WITH NOTES |

## ADR 080 Stage A

Independent review at 1024 × 768 and 375 × 812 passed all six retained surfaces under (`dec:documents:reviewed-paper-references-and-economics-departures`). Both local HTML pages returned HTTP 200 without external requests or console errors. Signed-out GitHub rendered reader and annotated Markdown alike without visible comments. All pages held their width.

The companion displayed the documentary record link and five formal-note links with the expected arrow, title and page. The coda kept both overlapping keys. Economics 13.1 showed emphasis, inline w, strong text, B4 and both linked citations inside one cell with a right-aligned footer. Economics 22.1 retained A. Sen 1999 and its own departure.

The first Forge reading left the emphasis delimiters and math backticks visible inside the raw economics paragraph. The second reading covered the two corrected paper Markdown files. Blank lines now separate the cell header, prose and footer. Four surfaces retained their first reading unchanged.

The companion gloss retained −1 and 1. The proof-of-work variable between Compare and at appeared as inline MathML in HTML and as a single w in the Forge math renderer without quotes or backticks. Other economics expressions and parents remain outside this reading.

**ACCEPT WITH NOTES** for the listed contexts. Other engines, zoom levels and speech output remain unobserved.

| Surface | SHA-256 | Result |
| --- | --- | --- |
| [explainer-pilot/en.annotated.md](candidates/080/explainer-pilot/en.annotated.md) | `eaf94ab3207d23637e62748771ae17ff3fcc4b18fe32c41cbf65e10d5db97baa` | PASS |
| [explainer-pilot/en.html](candidates/080/explainer-pilot/en.html) | `1303b61086fc546e6d18a4710a2d6459cb30e655d9ec5cee69f838edc04ac755` | PASS |
| [explainer-pilot/en.md](candidates/080/explainer-pilot/en.md) | `58da6171c944bb7ebbaa2a755f1b6e66207481cc7ebafd7bf72b6b8552501860` | PASS |
| [paper-pilot/en.annotated.md](candidates/080/paper-pilot/en.annotated.md) | `dae7c9364497f1826b8dbc64723ec6ffe4290e12b100723962b8cdedb6235fa9` | PASS |
| [paper-pilot/en.html](candidates/080/paper-pilot/en.html) | `de7a6bbc6109e0330d665623bde17c11be193f3346faa7e08a22e73e27f6ae5e` | PASS |
| [paper-pilot/en.md](candidates/080/paper-pilot/en.md) | `8ac3539789669e17cfcedfdece6ca7f2738d6a07d1c97ff96ae6be04fb8728a9` | PASS |

## ADR 082 Stage A

Independent readings at `1024 × 768` and `375 × 812` covered local HTML and signed-out GitHub reading and annotated Markdown. Remark A.10 retained the italic `c:nu`, its colon, the explanation after the dash and the closing parenthesis. Only an explained grant has a visible opening. Row 2 of (A.26) held the upright posted subscript. Its `\colon` leaves a slight punctuation space before `nu`. Appendix (18.1) displayed the complete cosine fraction. All three inline norms rendered with `>0` inside the second expression. Both Markdown readings agreed, annotations stayed invisible and the pages fit both widths. Other engines, zoom settings and speech output remain unobserved.

**ACCEPT WITH NOTES** applies only to these expressions and parents.

| Pilot | Candidate | SHA-256 | Status |
| --- | --- | --- | --- |
| paper-pilot | [en.annotated.md](../markdown-inline-styles/candidates/082/paper-pilot/en.annotated.md) | `864d7f4ee152478832536e1b85579974e304a040accf829cb8ae34819f5364cd` | ACCEPT WITH NOTES |
| paper-pilot | [en.html](../markdown-inline-styles/candidates/082/paper-pilot/en.html) | `ccce1eac86cb6470865f5e519de3cbd1944871ce66663a1f909d6a2f2aafa02b` | ACCEPT WITH NOTES |
| paper-pilot | [en.md](../markdown-inline-styles/candidates/082/paper-pilot/en.md) | `9d27f8b29205fa4d8da616afc58d7f627baa844d3d94d98db1f8e531937f45bd` | ACCEPT WITH NOTES |
