# ADR 086: Structured tables, fixed views and index screens · `rec:adr:086-structured-tables-fixed-views-and-index-screens`

**Decision (Statement)** · `dec:documents:checked-table-screens`

Qualify (`dec:documents:structured-tables`) for checked uncaptioned slots. Keep the physical block position and original column order. The plain table form still has no column headings. The structured form supplies one explicit header vector separately from its body. In the ruled TeX form a single middle rule closes the head. Top and bottom rules bound the entire grid. A single physical group cell in a two-column body occupies both columns. Compare row order, text, head membership and width before transfer. Count each head once.

HTML admits checked literal cells, including a headerless body, a two-column heading with a row group of its own and an empty body after a real head. Forge Markdown requires one explicit header and unit spans. Check the entire slot separately for each screen. If a table fails on a target, retain the owning passage notice and withhold that slot's recovery on that target. The gap inventory and release check of ADR 081 apply to remaining gaps.

ADR 081 says “Both HTML and Forge table admission remain closed.” The profiles above open only the stated cells. Blank header corners remain closed in literal slots. ADR 081 also says “A withheld table disables checked screen recovery export for its entire slot.” Apply that veto separately to each medium. For selected Markdown, record an HTML-admitted table withheld on Forge as `markdown-table` in the same register. Keep ADR 081’s `table` row for HTML gaps. Either kind blocks release under M065.

**Reasons (Why)** · `arg:documents:checked-table-screens`

The observations in (`reg:documents:adr068-mathematics-observations`) cover the paired 086a candidates. HTML has a native group heading and can retain two data rows without a head. A pipe separator assigns a header role to the preceding row. Padding hides the loss of a span. The signed-out rendering also exposed a doubled escape in protected math. A successful screen visit alone cannot establish that two equal labels still lead to their intended destinations.

Browser measurements covered ten of the 28 `086a` files directly. Reviewers observed the Table 18 link on page 08 reach an eleventh file, `paper-pilot/en-09.md#table-tbl-scales`, at 375 × 812 only. Paper Markdown pages 01 (headerless), 02, 03, 06, 10 and 11 were not observed in a browser. The retained-file test compares their bytes. Round one exposed doubled `\\#` escapes in the browser on pages 08 and 12. Static inspection found two more occurrences on pages 04 and 07, not visited in round one. Round two’s browser observations predate ADR 088’s change to keep the closing thin space inside square brackets. The regenerated paper HTML and both versions of Markdown page 12 have not been observed in a browser since that change.

**Declined (Alternatives)** · `arg:documents:checked-table-screens-declined`

Comparing a writer with itself would accept a shared serialization error. Read the HTML roles, attributes and exact child groups, and consume Markdown fields and their destinations in order. A table-wide export veto would discard valid HTML evidence when only Forge loses the structure.

**Consequences (Accepted)** · `arg:documents:checked-table-screens-consequences`

ADR 081 says “M055 grants no table screen profile.” For the checked subset M055 checks the target decision and recovery, M058 the admitted geometry, M059 ordered comparison and M079 ownership. The 086a set includes 33 floats, two authored long tables, four unwrapped grids, six generated views and the visible-label index. The index has 29 groups and 329 entries. These witnesses exercise richer cell contents than the literal slot reader accepts. Keep generated views and the index outside checked slot export until their routes, counters and cell occurrences can be compared in the shared plan. A page lookup cannot prove an absent tag.
