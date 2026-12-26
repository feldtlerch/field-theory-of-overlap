# ADR 077: Debts at the complete-graph boundary · `rec:adr:077-debts-complete-graph-boundary`

**Decision (Statement)** · `dec:questions:debts-complete-graph`

At the complete-document boundary, render the debts table from one checked structured native body under ADR 053. Preserve all ten rows in order, including the visible-label index and companion explainer rows carrying Passages 11 and 12. Recover the body in PDF, Markdown and HTML.

At the complete-graph boundary, generate the table from the open-question store. Each record cited by the paper supplies one row and its recorded state. No authored row remains at that boundary.

**Reasons (Why)** · `arg:questions:debts-complete-graph-reasons`

A document can reproduce the account readers see before the graph contains all its relationships. A checked body establishes what each rendering says. Deriving its rows also needs evidence of which records the paper cites.

**Declined (Alternatives)** · `arg:questions:debts-complete-graph-declined`

Making appendix conversion trigger generation couples prose ownership to graph completeness. Treating a native table as evidence of generation would conceal an outstanding obligation. Removing discharged rows would alter the published account.

**Consequences (Accepted)** · `arg:questions:debts-complete-graph-consequences`

The sole statement-unit deferral moves to the graph boundary, removing its unused state from the public rule register. M072 remains visibly deferred as `DeferredCompleteGraph`. The native body must preserve the compared source content until the store supplies the rows. All nineteen protected passage identities retain the final-byte acceptance requirements of ADR 061.

**Amendment (Governing clauses)** · `amend:questions:debts-complete-graph`

ADR 015's clause “deferred until the appendices are statement units” is replaced by “due at the complete-graph boundary”. ADR 030's complete-document requirement covers the native table body by 0.6.0 and its complete-graph requirement includes generation from cited records by 0.7.0. M072 retains its scope and takes this statement:

> At the complete-graph boundary, the paper's debts table is generated from the open-question store: one row per record the paper cites, its state rendered from the record, and no authored row. Before that boundary, its complete-document rendering derives from one checked structured native table preserving the source-compared reader content; this does not discharge the graph-derived generation obligation.
