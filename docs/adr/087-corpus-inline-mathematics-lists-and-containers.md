# ADR 087: Corpus inline mathematics, lists and containers · `rec:adr:087-corpus-inline-mathematics-lists-and-containers`

**Decision (Statement)** · `dec:documents:corpus-inline-mathematics-lists-and-containers`

Extend the bounded parent profiles of ADR 068 and ADR 079 to checked corpus inline runs. Reuse the notation checking of ADR 084 and the operator projection of ADR 088. Amend M055 under (`dec:graph:validation-rules`) by qualifying the two clauses below and appending the statement and scope.

**M055** Corpus inline mathematics in an admitted parent preserves checked expression order, style boundaries and the observed presentation tree with its exact source annotation.

M055’s “styled mathematics and paper tags inside mathematics refuse” clause admits exactly the emphasis around the possessive at B854 and the strong span around the held operand at F357. Each contains one complete operand. Z670’s isolated relation remains refused. M055’s code mention clause “admits a nonempty ASCII letter, digit, hyphen or underscore body” also admits the exact verbatim mention `\RegisterVariance` at Z986, including its initial backslash.

ADR 084 states “Forge Markdown emission of inline bodies containing `<` remains closed until a dedicated record reviews the boundary and records an observation in the proposed screen context.” The exception is the observed comparison ending in `<0` within the checked inline envelope. B456, B603 and B606 contribute to the 682 observed paper expressions and still fail the production Markdown check because their comparisons fall outside that exception.

The production paragraph profile excludes raw HTML refrains, formal notes, list items and result children. The two styled admissions require their checked source arguments and a paragraph parent. A quotation never borrows a style observation. The previously observed quoted result operands retain their own profile.

Scope. Includes the corpus inline and list contexts of ADR 087.

**Reasons (Why)** · `arg:documents:corpus-inline-mathematics-lists-and-containers-reasons`

A dollar boundary gives a source extent. Admission also needs a complete checked expression, a parent that owns that occurrence and independent recovery on each surface. The two checked strict comparisons at B678 raise the paper sample from 680 to 682 expressions. The explainer contributes six. The checker still refuses 83 of the original 84 sites. The refusal inventory in `inline_candidates.rs` retains the source positions, including the small matrix at A215 and the continued B711 expression. The four isolated relation glyphs at D266, Z670 and Z737 are screen observations only. The expression checker continues to refuse them.

**Declined (Alternatives)** · `arg:documents:corpus-inline-mathematics-lists-and-containers-declined`

A spelling-only screen test would accept a changed operand tree behind the same annotation. Compare the entire strict adapter result against the digest-bound HTML observations instead. A common display and inline inventory would reduce repeated lookup code but would lose the independent admission boundaries and digest checks of the two profiles.

**Consequences (Accepted)** · `arg:documents:corpus-inline-mathematics-lists-and-containers-consequences`

The paired Forge pages split between complete units before the next unit would take either page over 28 expressions. Reader recovery erases the documentary marks. The observed comparison with zero keeps the literal less-than inside the Forge math envelope and escapes it in HTML. The operator projection retains the argument gap and starred limit identity. Item emphasis shares the existing style boundary checks.

The observations include appendix openings through the first table boundary, formal notes, alternate headings and paired refrains. A captured excerpt establishes evidence for its runs only. A complete container still requires independent admission of every child. The earlier unpaginated captures remain available for comparison. The result, series and appendix body excerpts were captured as bare paragraphs. Their parent wrappers, the notes, alternate headings, paired refrains, counter event and closing square have excerpt evidence only. Z723 and Z830 remain blocked by the plain-text requirement of `box_title`. Z778 stops at its table.

The Stage-B capture at 1024 × 768 and 375 × 812 passed all 12 probes. The two local HTML files returned HTTP 200 with 682 paper and six explainer expressions, zero external requests or console errors and no overflow. A signed-out browser directly opened 10 of 52 Forge pages, both copies of paper pages 01, 16, 21 and 25 and explainer page 01. All returned HTTP 200 with no MathJax errors, leaked delimiters, raw operator commands, exposed comments or overflow. Page 16 showed the starred operator. The retained-file test verifies the other 42 pages byte for byte. Across the 52 Markdown files, 36 reach `MAX_MATH=28`, including both paper copies of `en-01`, `en-16` and `en-21`. The explainer retains three list items, three strong spans and two emphasis spans.
