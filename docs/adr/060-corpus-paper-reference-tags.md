# ADR 060: Paper reference tags in corpus paragraphs · `rec:adr:060-corpus-paper-reference-tags`

**Decision (Statement)** · `dec:documents:corpus-paper-reference-tags`

Paper reference tags in a checked paper corpus paragraph retain their source command, star, key and order as ordered runs, each bound to its own occurrence site. Each run resolves in the paper context, prints through the inherited command, and retains its checked printed handle and optional locator in current identity and destination checks. The reader shows the plain handle without a link. A tag inside a style or mathematics run, a companion tag, and an unresolved or mismatched occurrence refuse.

**Reasons (Why)** · `arg:documents:corpus-paper-reference-tags-reasons`

An occurrence can print a locator even when another occurrence of its key prints bare. Binding each run to its own checked identity, locator and printed form preserves that distinction without deriving print mode from the key alone.

**Declined (Alternatives)** · `arg:documents:corpus-paper-reference-tags-declined`

Key-wide print-mode inference cannot distinguish repeated occurrences. A screen link would claim a destination the admitted reader form does not provide. A tag's presence inside a paragraph does not admit another command or run kind.

**Consequences (Accepted)** · `arg:documents:corpus-paper-reference-tags-consequences`

The checked native runs, generated TeX and recovered screens retain ordered occurrence evidence. The identity, print-mode, destination and output-recovery checks of the current product each apply to these runs; none substitutes for another.

**Amendment (Corpus tag runs)** · `amend:documents:corpus-paper-reference-tags`

The following quoted clauses are replaced; unrelated obligations remain in force.

| Clause | Before | After |
| --- | --- | --- |
| M042 statement | Resolution preserves the target domain, printed spelling, source key and evidence without permanent admission, or refuses with its unit, language and site. | Resolution preserves the target domain, printed spelling, source key and evidence without permanent admission, or refuses with its unit, language and site. Corpus paper reference-tag runs in the paper document use the same resolution order and refusals under that document's paper context, with the slot, child and run occurrence retained in the checked result. |
| M042 scope | All tag insertions in every admitted language text and the reference and derived departure-handle occurrences of econ metadata. | All tag insertions in every admitted language text, the reference and derived departure-handle occurrences of econ metadata, and checked paper reference-tag runs in admitted corpus-slot paragraphs. |
| M055 corpus reference tags | Reference-tag branches remain plain unlinked handles on screen; print mode is checked against shipped identity and locator evidence. | Reference-tag branches remain plain unlinked handles on screen; print mode is checked against shipped identity and locator evidence. Paper reference tags in corpus-slot paragraphs (ftag, starred or unstarred, outside styles and mathematics) preserve their source command, star, key and order and print through the paper's existing command, with print mode checked against the inherited occurrence's own evidence; the bare-print requirement for unstarred statement-unit @tag occurrences and the @tag-located form required for their located print do not apply to them, and their planned screen handle spans are checked paper tag runs under the paper-key exception. Each occurrence joins its own shipped identity row and, when located, its own locator row, and passes the existing auxiliary and PDF destination checks; missing or ambiguous resolution or a missing, extra or misassociated evidence row refuses. This admission does not admit companion tags, handle mints, tag lists or families, styled tags or tags inside mathematics. |
| ADR 055 admitted kinds as qualified by ADR 058 | The admitted kinds are source paragraph bodies and heading-led prose tails under M055, with decoded text, strong and emphasis runs and named en-space intent, optionally preceded in the explainer by an unnumbered section heading. | The admitted kinds are source paragraph bodies and heading-led prose tails under M055, with decoded text, strong and emphasis runs, named en-space intent and paper reference tags under M055, optionally preceded in the explainer by an unnumbered section heading. |
| ADR 048 located unstarred occurrences | A located unstarred occurrence requires the separately admitted @tag-located form and occurrence-level print-mode evidence; until then new located occurrences refuse. | A located unstarred @tag occurrence requires the separately admitted @tag-located form and occurrence-level print-mode evidence; until then new located @tag occurrences refuse. Paper reference tags in corpus-slot paragraphs instead follow M055's corpus reference-tag clause. |
