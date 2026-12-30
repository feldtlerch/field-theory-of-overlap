# ADR 081: Structured tables and fixed views · `rec:adr:081-structured-tables-and-fixed-views`

**Decision (Statement)** · `dec:documents:structured-tables`

Qualify ADR 053 A2 for the first native subset under (`dec:documents:whole-corpus-import`). An uncaptioned plain tabular at a checked corpus block owns an ordered rectangle of text cells. Admission compares source and draft and reports faults at the block index. The TeX consumer checks ordered rows, columns and escaped cell spelling on recovery. Reject two or more consecutive ASCII hyphens until dash decoding is checked. A screen gap marks a withheld table. Both HTML and Forge table admission remain closed. The companion display rules keep their prior force.

The fixed-view readers check declarations, joins, counts and order for diagnostic use. Their in-memory examples carry synthetic destinations. The companion inventory omits economics labels prefixed by `e:` and departure labels prefixed by `d:`. Absence means only that the key is missing from `companion-targets.json`. Check actual paper anchors before index admission. A missing inventory entry cannot establish that the paper left a label unwritten.

ADR 046 and ADR 054 also cover gaps without unsupported inline runs. A withheld table records "table" in the existing `inline-kind` field of `registry/html-block-gaps.json` and blocks release under M065. A withheld equation without an inline kind records `equation`. Other gaps without inline kinds record `block`, including one row for a withheld list or result regardless of its children. Markdown emits one passage notice. A withheld table disables checked screen recovery export for its entire slot. Whole-document recovery still checks the other blocks in that slot.

The reader called by diagnostic tests pins authored economics counts per part. The tests supply two native examples. A data-only transfer under ADR 061 can change those counts or origins and require fixture maintenance. The integrated probe gets native rows from the checked plan. Standalone tests lack that plan, and a second reader would duplicate its ownership checks. A residual cross-file mismatch names the concordance generator because the aggregate inventory cannot identify which part lost a row.

**Reasons (Why)** · `arg:documents:structured-tables`

Checking geometry exposes gaps and overlaps that an unordered inventory loses. The PDF evidence reader checks specified bands and spans against measured text. Its live profiles use declared starts and literal counts. They supply no measurement of the complete index.

**Declined (Alternatives)** · `arg:documents:structured-tables-declined`

A preview with its own scrolling and fonts cannot settle production layout. Mathematical cells require the checked annotation route, and a declaration reader cannot itself establish a reader destination.

**Consequences (Accepted)** · `arg:documents:structured-tables-consequences`

The plain table profile limits M058 to geometry and M079 to block ownership for the admitted plain subset. M059 covers ordered TeX comparison for that subset. M055 grants no table screen profile. Row, cell and inline diagnostic paths beyond the block index, rule comparison, resolved occurrence comparison, captions, counter events and captioned fixed-view admission remain deferred. The two empty registers, reader spellings, protected passage identities and complete-document obligations retain their existing authority. Later admission needs implemented consumers and fresh observations of their actual output.
