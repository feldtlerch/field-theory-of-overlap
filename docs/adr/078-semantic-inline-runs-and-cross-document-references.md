# ADR 078: Semantic inline runs and cross-document references · `rec:adr:078-semantic-inline-runs-and-cross-document-references`

**Decision (Statement)** · `dec:documents:semantic-inline-runs`

Extend the corpus paragraph of ADR 058 with ordered, located semantic runs. This qualifies the tag and handle exclusions of ADRs 060 and 066 and the local reference boundary of ADR 069 as extended by ADR 072. It amends M041, M042 and M055 under (`dec:graph:validation-rules`). Each argument has its own path within the occurrence. Admission requires support in the importer, native decoder, source comparison, checked plan, all three writers and recovery under (`dec:documents:whole-corpus-import`).

A gloss owns a nonempty term sequence and a nonempty explanation sequence. Print the term, a nonbreaking space and the italic explanation in small parentheses. Check grade words against nec, feas, cont, cont-anch and cont-comm. The observed register argument includes its own brackets in `[econ]`. A quoted scope retains the start and end of checking around its children. Within a formula the expression owns that scope. Each mathematical child still requires its own observed construct and parent context under (`dec:documents:corpus-inline-mathematics`). Keep the inherited en-space command in TeX and its one ASCII space on both screens. A prose quad prints one em space on screen and a double quad prints two. A style grants no citation, tag or mathematics admission.

A visible handle in its owning English paper paragraph uses the declared selector once and prints its checked spelling at that site. Leading invisible starred handles retain their empty anchors. The first paper use of a roster virtue needs unique mint evidence. Later occurrences link to that binding. An explainer virtue only links. Compare the ordered command evidence, owner and destination for each use.

A companion tag retains its star and its paper binding. A star forces bare output. Capture the shipped bare or located branch at each invocation. Match the identity and any following locator by prepared file, line and occurrence within the line, allowing an intervening page break. A draft can show the same key several times at one site. Neither a count by key nor a replay of section resets proves which occurrence printed the locator. The live resolver and terminal refusals of M042 apply at each site. ADR 073's documentary admission stays confined to its reviewed paper occurrences.

Resolve companion references against the external paper inventory independently of tag lookup. Preserve the star of `\papercref` and `\papertitlecref`, which requests a page when present. The title form also requires the checked title. Only unstarred `\psee` supplies the arrow. Bind the external prefix, type, counter, requested fields, language and unique public destination to pair evidence. Refuse stale, missing or ambiguous evidence and any source-key fallback.

A paragraph citation retains its one braced ordered key list and command under (`dec:documents:bibliography-entry-shapes`). Resolve it through the existing References plan. Citation options refuse. Economics retains its separate grammar under (`dec:documents:corpus-economics-boxes`).

**Reasons (Why)** · `arg:documents:semantic-inline-runs-reasons`

A gloss can have the same words after a change to the argument boundary. A companion link can have the right number and point to the wrong document. Recovery needs both the ordered argument sites and the checked public destination to detect either change.

**Declined (Alternatives)** · `arg:documents:semantic-inline-runs-declined`

Encoding a gloss as ordinary emphasis loses the nonbreaking separator and the position of the parentheses. Replaying a command string bypasses the document and evidence checks. Keeping the two gloss arguments on the existing run tree lets each writer use the same checked children.

**Consequences (Accepted)** · `arg:documents:semantic-inline-runs-consequences`

Compare decoded spelling, argument order, quotation boundaries, checking effects, spacing, handle visibility, virtue mode, citation sequence and printed links with the plan. Transparent boundaries require occurrence evidence and TeX recovery. Changed or unobserved screen contexts refuse. A paragraph admission confers no result-child, list, table or equation-tag admission. Final reading remains governed by (`dec:documents:final-conversion-reading`) and release by (`dec:publication:version-boundaries`).

ADR 048's restriction of a visible handle to a checked paragraph fragment also admits the owning checked paper corpus paragraph. ADR 052's refusal of a shipped native first use yields only to a site with first-use mint evidence in that paragraph. A later use links to the same destination. A companion use creates no paper mint.

The pair produces and compares the ordered companion target inventory alongside its PDFs and receipt under ADR 006 and ADR 019. A missing or changed row fails the byte comparison. The document assembly reads that inventory independently of the paper PDF. Its companion print fixture records each observed tag and the ordered slot projections for companion tags and paper virtue uses. The pair compares these projections with the shipped identities, and a fresh print capture must preserve text and glyph positions against the uninstrumented companion.
