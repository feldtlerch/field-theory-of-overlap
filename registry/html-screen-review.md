# HTML pilot screen review

An independent screen review examined the generated paper and explainer pilot pages in a Chromium-based browser served locally, at 1024 × approximately 609 CSS pixels with device pixel ratio 1 and at 375 × 812 CSS pixels with device pixel ratio 2; browser zoom at 200% was unavailable.

| Page | First reviewed SHA-256 | Confirmed SHA-256 |
| --- | --- | --- |
| `generated/documents/paper-pilot/en.html` | `2a95ee5956e009c2d8e64b8145bae0053878a75668ed5ddd1ca2b97dcdb30e51` | `a43d82e9995803efcfe281eb1dcf9bf6668069ddd7682a817e147e69e7d88994` |
| `generated/documents/explainer-pilot/en.html` | `ac5fff492a69a45eec654cce3e8330b9c06ee089d879656eabd22249ea547487` | `edaafda92cf89a8c788088c2ff7cc3d4cae588127ddf2f3746b6d1a903678cd5` |

The coda-only paper page has SHA-256 `b6c8bcd06ab40e867333856ea2fab1565e229f0c19bc33e932ec9f57b022d1af` and was reviewed with the verdict **accept with notes** in the paper coda acceptance sheet. Against the last reviewed page, SHA-256 `ae5c5a45737e2278ec367f966767513d3ca3e15c3bc49c54715adb30bbfb405f`, accepted with notes in the paper citation sheet, it adds one unlinked passage notice at the coda paragraph's position; nothing else changes. The earlier confirmed paper verdict below applies only to its named hash.

The explainer page at SHA-256 `ca57feaaf4e29c5ca8e0a6975f80e5317b44f16248deb0d162a4d1c71c281bef` had an independent screen review that accepted it with notes recorded under `reg:documents:explainer-plain-intro-screen-review`; the page bytes were supplied from the tree at that hash, and the viewer did not compute the hash. The earlier confirmed explainer verdict below applies only to its named hash.

The reviewed pages loaded embedded Pagella regular, italic and bold faces; the computed body family was Pagella with a serif fallback, and the heading and refrains showed the corresponding weights and styles. At the desktop viewport the 46rem column, 1.5 line height, centred italic refrains and small right-aligned handles were readable; the seven paper and four explainer gap notices were secondary and legible. The open licence block wrapped within the paper column without horizontal overflow. The review inspected screenshots, rendered fonts, computed styles, landmarks, heading order, language, link destinations, keyboard traversal, focus indication and the collapsed and expanded licence block.

The paper contents link resolved to `#content`. The explainer contents link resolved to its own `#content`, and its three refrain links resolved to matching sentences at `sec-cwhich--way`, `sec-cenemy--to--none` and `sec-crecord--limit` on the paper page. Both pages had one heading, a labelled navigation landmark and a main landmark; the gap text colour `#444` against the white canvas measured 9.74:1. The earlier focus outline was visible but thin. Bare handle link text has limited meaning without the handle convention.

At 375 CSS pixels the first reviewed pages had no viewport declaration and used a 980 pixel layout viewport, cutting off text on the device width; they also had no narrow-screen side padding. The confirmed hashes in the table add the viewport declaration, side padding, licence-text wrapping and an explicit focus outline. The first verdict, **screen accept with notes**, applies to the first reviewed hashes in the table. A confirming independent look at both confirmed hashes, in the same browser at 375 × 812 and 1024 CSS pixels wide, found each page 375 CSS pixels wide in a 375 pixel viewport with 16 pixel side padding and no overflowing element, the opened licence text wrapped within its block, a solid 3px outline on a focused link and on the focused licence summary, the three Pagella faces loaded, and the explainer's three refrain links still resolving on the paper page; it raised no new note. Verdict for the confirmed paper hash `a43d82e9995803efcfe281eb1dcf9bf6668069ddd7682a817e147e69e7d88994` and explainer hash `edaafda92cf89a8c788088c2ff7cc3d4cae588127ddf2f3746b6d1a903678cd5`: **screen confirmed**.

The coverage block remains above the title and its wording and separation remain an appearance choice. The pilot contents link repeats the page title, the paper has no reciprocal explainer link, and the explainer handle links retain their bare handle text. These are recorded limits of the reviewed pages.

The later paper citation notice page at SHA-256 `ae5c5a45737e2278ec367f966767513d3ca3e15c3bc49c54715adb30bbfb405f` is covered by `registry/paper-citation-screen-review.md`. An independent look at the citation page at SHA-256 `a650204c3348aa8a8a083385b7f5b8addd97af3d848a7d2d378dd28f4d17a35e` is recorded in `registry/paper-citation-html-review.md`; its verdict is **accept with notes**. The notes are the single colour scheme, the plain-text DOI and the short page's limited jump to the entry.

The citation rendering at SHA-256 `a650204c3348aa8a8a083385b7f5b8addd97af3d848a7d2d378dd28f4d17a35e` and the coda notice at SHA-256 `b6c8bcd06ab40e867333856ea2fab1565e229f0c19bc33e932ec9f57b022d1af` were each accepted with notes in their separate sheets. The joined paper page at SHA-256 `2660842014c6f78145461504095bab435e2d6a25372d487acd8698575c2740f8` combines them: against the citation page it adds the coda mathematics notice before the record-limit refrain; against the coda page it replaces the citing passage's notice with the paragraph, linked citation and References entry. An independent screen look of the joined page at that hash found no defect and recorded a pass in `registry/paper-citation-html-review.md`; the viewer did not compute the hash.

Main's reviewed paper page at `bbb1add` has SHA-256 `3ddcbb60c3990eda4523c07ddd619e6c55c3084855916a419b8d1541b6393c76` and replaces the coda passage notice with its paragraph and inline comoving field symbol. An independent screen look at that hash recorded accept with notes in `registry/paper-comoving-html-review.md`; the tool's accessibility tree omitted the symbol, and screen-reader speech was not observed. The earlier verdicts apply only to their named hashes.

The joined paper page at SHA-256 `0144c762a186e686c46883e1472aea8e65dae6ca98d9dca9f782d3a9beb963f3` adds the see-reference passage notice and a “References to unavailable content” section before References. An independent screen look at this hash recorded accept with notes in `registry/see-reference-screen-review.md`; the viewer did not compute the hash.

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
