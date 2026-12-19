# ADR 072: Printed references to results, tables and equations · `rec:adr:072-printed-references-to-results-tables-and-equations`

**Decision (Statement)** · `dec:documents:printed-references-to-results-tables-and-equations`

A corpus reference to a result, table or equation enters only when the shared plan can derive its complete printed kind name and counter or tag from the source and bind a public destination that the paper pair checks against the typesetter. Registered paper result headers have such a source-order counter and an explicit unavailable-content destination; the supported registered kinds enter this form through their existing `\zcref` command. A table or equation without an independently checked counter and public screen destination remains refused. Admission requires one existing target, a checked printed reference for its kind and a public destination. Result, table and equation targets enter this form only when the shared plan has the complete printed kind name and counter or tag for the occurrence and the target's public destination, all checked against the paper's typesetter.

**Reasons (Why)** · `arg:documents:printed-references-to-results-tables-and-equations-reasons`

The source key identifies the target but does not supply its printed text. For a registered result, the existing source-order result counter and the paper's configured singular kind name determine that text, while the existing result fragment preserves the target's public identity as its body becomes available. The pair checks the planned kind and counter against auxiliary evidence and checks the auxiliary destination against the PDF; it does not extract glyphs at every reference occurrence.

**Declined (Alternatives)** · `arg:documents:printed-references-to-results-tables-and-equations-declined`

A source key is not a reader reference. An auxiliary counter without a checked kind name does not establish the printed form. A still-authored table with no public screen destination cannot acquire one from its PDF anchor. These routes remain refused.

**Consequences (Accepted)** · `arg:documents:printed-references-to-results-tables-and-equations-consequences`

The paper keeps its inherited reference command; both screens emit and recover the same printed link. A known unavailable result points to its explicit end-index entry, which remains a release refusal. A changed source counter, configured kind name, auxiliary kind or counter, recovered link, or PDF destination refuses. Table and equation targets remain outside this admitted set until their source-order counters and public destinations have the same checks.

**Amendment (Printed reference targets)** · `amend:documents:printed-references-to-results-tables-and-equations`

The following clauses qualify ADR 069 and M055; their other clauses and scopes remain unchanged.

| Place | Before | After |
| --- | --- | --- |
| ADR 069 Decision, second sentence | Admission requires one existing target, a checked printed reference for its kind and a public destination. | Admission requires one existing target, a checked printed reference for its kind and a public destination. Result, table and equation targets enter this form only when the shared plan has the complete printed kind name and counter or tag for the occurrence and the target's public destination, all checked against the paper's typesetter. |
| M055 statement, paper-pair reference sentence | At each pair build, the screen command and arrow form, configured kind prefix, auxiliary kind (zc@type) and counter (default), and PDF destination are checked against typesetter evidence. | At each pair build, the screen command and arrow form, configured kind prefix, auxiliary kind (zc@type) and counter (default), and PDF destination are checked against typesetter evidence. For a result, table or equation target, the shared plan holds the occurrence's complete printed reference text and public destination; each paper pair checks its configured kind name, auxiliary counter or tag, and PDF destination against the typesetter. |
