# Markdown mathematics observations · `reg:documents:markdown-mathematics-observations`

The retained 2026-11-18 candidate pages give each exact body and its surrounding Markdown or HTML context; each M entry and A/B variant in the observation record gives its appearance and the received engine input where captured. Received bytes were measured for M02, M03, M05, M07, M12A, M22B, M25, M31, M42A and M47A; other transport conclusions are inferred from appearance. The signed-out forge view showed public commit 3e95972 at experiments/markdown-view/math/ on 2026-11-18 in Chromium 156 on Linux. Its mathematics engine was unidentified, no mathematical web font loaded, and no installed-font inventory or persistent screenshot or DOM extract was captured. These limits apply to the 2026-11-18 rows below.

The cases are indexed per candidate page; each page holds its variants and exact source context.

| Cases | Candidate page or source | Observation | Admission |
| --- | --- | --- | --- |
| M01–M08 | [delimiters](markdown-mathematics/2026-11-18/candidates/01-delimiters.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | M02's protected inline spelling; M04's separate-line display spelling; other spellings are evidence only. |
| M09A/B–M15A/B | [punctuation](markdown-mathematics/2026-11-18/candidates/02-punctuation.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | Protected inline in ordinary prose; delimiter, table, HTML, emphasis and citation-boundary characters in the body are refused. |
| M16A/B–M24A/B | [contexts](markdown-mathematics/2026-11-18/candidates/03-contexts.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | Protected inline in prose, a table body cell, a simple top-level list item, a level-four heading, or beside a comment with a separating space; HTML and direct comment adjacency are refused. |
| M25–M30 | [fenced displays](markdown-mathematics/2026-11-18/candidates/04-display-fences.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | Evidence only; fences are not an admitted display spelling. |
| M31–M36 | [dollar displays](markdown-mathematics/2026-11-18/candidates/05-display-dollars.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | Separate-line double-dollar top-level blocks with blank lines around them; M34 tags and M35 numbering are evidence only. |
| M37A/B–M42A/B | [expanded notation](markdown-mathematics/2026-11-18/candidates/06-expanded-notation.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | Transport evidence only; primitive admission remains with checked notation. |
| M43–M47A/B | [paper constructs](markdown-mathematics/2026-11-18/candidates/07-paper-constructs.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | Evidence only; unresolved fonts, boxes, operators and prime appearance do not authorize replacement spellings. |
| M48A/B–M51A/B | [failure controls](markdown-mathematics/2026-11-18/candidates/08-failure-controls.md) | [record](markdown-mathematics/2026-11-18/observation.txt) | Evidence only; rejection of an unknown macro or package command does not admit arbitrary commands. |
| Display spacing, 2026-11-24 | A fourteen-case probe on a test branch, not retained here; the generated explainer reader files are hash-identified in the record | [record](markdown-mathematics/2026-11-24/flow-spacing-observation.md) | The checked dimensioned thick-space spelling in the separate-line double-dollar display under ADR 051; the fenced result is evidence only. |
| Inherited single-symbol glyphs | `math-catalogue-symbols.md`, SHA-256 `7852b40d40cbc34965af0d2d276a0acbcc49be6fd98751cb2fe9f10bc98d342e`; companion PDF SHA-256 `4beb029600c48a94fc9e120b5d0aad9d86d7e842b533868232de10123df6b8d0` | Forge look pending; the companion PDF was typeset from the pinned mathematics bundle and its text extracted. | No additional glyph spelling is admitted by this row before the forge look is recorded. |

The [observation sheet](markdown-mathematics/2026-11-18/observation-sheet.md) is the recording protocol with each case's expected appearance; results are in the [observation record](markdown-mathematics/2026-11-18/observation.txt). The observation record and sheet are retained with the observing setup described in neutral terms and their measurements unchanged. Missing screenshots, retained DOM and font inventory cannot be inferred from the textual observations. New observations add a dated evidence set and a row here, leaving this record's earlier observations intact.

| Retained file | SHA256 |
| --- | --- |
| `candidates/01-delimiters.md` | `40f00866cef5cb0979b25638d3b2c690e59ab54d6bc9d0203501f0748bde26a0` |
| `candidates/02-punctuation.md` | `ce0e75b1042208ae8575c37b9906e688740888da6fc5e7f55a6c8cfdc885138e` |
| `candidates/03-contexts.md` | `a3b952af54e5aa83b98eeadce38473659a9190ba9b4928e25a4665299881a79f` |
| `candidates/04-display-fences.md` | `747436ecb10ff8f848a38b1e65480d5beb26908f8d93f9ef4c40250e942b778b` |
| `candidates/05-display-dollars.md` | `932f51af7b8fa8860c5b7b92e9273e8542a41eb58a74eefbf885e8857bc4915e` |
| `candidates/06-expanded-notation.md` | `6b1af4985211f90fafdbfda24a8915651ad3c5a204ba15a072fac81286d89313` |
| `candidates/07-paper-constructs.md` | `a13238a3691817f4282298480413279a796d3cd8468b3cd96384b3b3cb164cad` |
| `candidates/08-failure-controls.md` | `5d4ad4bc58606b81a914d4c48852623149bf6a3d7edb8db547e6354371da50b3` |
| `observation.txt` | `3db14e03ea06932a13e325ea20ef65da9e617e8ac00a79556d8db8af9b6a77a7` |
| `observation-sheet.md` | `8587edbe8a8a0a53eb5efdfc8b7a61e8d1d093d78cb81e041c3adede86d6d82e` |
| `2026-11-24/flow-spacing-observation.md` | `195f2de4a7e466020afa6f6d8fdb2b9601db798899d5bbb3f2ebf176e00149ce` |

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

The first Forge reading left the emphasis delimiters and math backticks visible inside the raw economics paragraph. The second reading covered the two corrected paper Markdown files. Blank lines now separate the cell header, prose and footer. Four surfaces retained their first reading unchanged.

The companion gloss retained −1 and 1. The proof-of-work variable between Compare and at appeared as inline MathML in HTML and as a single w in the Forge math renderer without quotes or backticks. Other economics expressions and parents remain outside this reading.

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
