# ADR 088: Corpus display equations and screen profiles · `rec:adr:088-corpus-display-equations-and-screen-profiles`

**Decision (Statement)** · `dec:documents:corpus-display-equations-and-screen-profiles`

Extend the display boundaries of ADR 022 and ADR 042, the exact screen evidence of ADR 068 and the parent checks of ADR 074 and ADR 079. Qualify the reduced grant and appendix restrictions of ADR 082 and extend the expression spellings of ADR 084. Preserve the display continuation and layout prefix of ADR 085 through native emission and recovery. Amend the following rules under (`dec:graph:validation-rules`) by appending the respective statement and scope sentences. The full granting alignment and the trailing definition condition supersede the corresponding exclusions in M055 for the observed occurrences alone.

**M051** Display spelling preserves checked Unicode symbols, invisible argument groups and script spacing through both reparsers.

Scope. Includes corpus display leaves and mathematical row annotations under ADR 088.

**M053** Display parsing retains ordered annotations, nested arrays, gathered rows, split rows, cases and matrices together with their checked operands, delimiters, rules and row gaps.

Scope. Includes the display grammar and qualification boundaries of ADR 088.

**M055** ADR 088 admits the observed top-level, eight result-kind, series, four-column granting and qualified appendix displays with exact row, tag, target and annotation recovery. Forge projects checked named operators to upright spelling in both math envelopes and doubles the hash escape only in displays. Recovery preserves authored upright text and operator identity.

Scope. Includes the observed corpus display parents and Forge operator spellings under ADR 088.

Keep each equation with its row commentary. Preserve the alignment separator in the printed tags, the authored equality and dimension cells, the two distinct granting numbers and the condition following the cosine fraction. Keep the asterisk on a native reference and resolve its checked face before screen projection. Compare prose, emphasis, line breaks, mathematical runs and reference ownership in order. A changed parent, shifted tag, missing cell or altered annotation refuses. Keep the two centered boxes in their own series items. Keep the earlier reduced fixtures within their original contexts.

Qualify ADR 085's 'Words after the percent sign refuse': whole-line comments skipped by the container paragraph importer are outside the body, and M055 states this exemption.

Qualify ADR 084's “one script per base” for corpus displays. A base may carry one subscript and one superscript in either order. Repeated subscripts and repeated superscripts refuse. Only corpus displays add a colon to the punctuation admitted in `\text{...}`. Inline corpus text keeps the punctuation of ADR 084.

These profiles admit prepared displays. Native unit storage for cells beginning with a relation and for display references or paragraph boxes remains closed.

**Reasons (Why)** · `arg:documents:corpus-display-equations-reasons`

A display can parse successfully while assigning a condition to the wrong row. Source ownership and comparison with the reviewed projection catch that change. Forge consumes punctuation escapes differently inside a code span and a block. An upright symbol can share its letters with an operator, so recovering every upright word as an operator loses authored intent.

**Declined (Alternatives)** · `arg:documents:corpus-display-equations-declined`

A command list alone cannot distinguish the qualified fraction from a bare fraction. Splitting a long alignment between pages would separate its labels and checking explanation from the row that owns them.

**Consequences (Accepted)** · `arg:documents:corpus-display-equations-consequences`

The observation sheet binds the retained HTML and paired Markdown pages to their digests. Count inline mathematics in annotations against the same limit of 28 expressions as display blocks. Erasing annotations must recover the clean page byte for byte. Native TeX and MathML retain their operator spelling. A new source file, equation key or enclosing parent requires review of the affected profile.
