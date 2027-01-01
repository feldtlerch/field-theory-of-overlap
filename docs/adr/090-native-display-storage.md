# ADR 090: Native display storage · `rec:adr:090-native-display-storage`

**Decision (Statement)** · `dec:documents:native-display-storage`

Qualify the final sentence of the decision in ADR 088 (`dec:documents:corpus-display-equations-and-screen-profiles`). “Native unit storage for cells beginning with a relation and for display references or paragraph boxes remains closed.” Admit those forms through the existing corpus equation tree and the operand checks of ADR 088. Apply the same checked notation, reference spelling and bounded prose projection to a stored leaf as to the corresponding prepared operand. Keep the original spelling and source range for print recovery.

An alignment may store a separate relation mark or a cell beginning with a relation. Check each resulting mathematical operand and retain the mark in its own position. Keep the grant with its granting child and resolve the qualified quotient in its appendix context. Admission still requires the source owner, ordered row labels and annotations, numbering, layout and checking effects of the enclosing display. The screen evidence and parent restrictions of ADR 088 continue to govern projection.

Each stored leaf holds the exact source spelling, with byte length equal to `end_byte - start_byte`, keeping any trailing control space with its untrimmed range and refusing a length mismatch at the leaf before splitting operands.

**Reasons (Why)** · `arg:documents:native-display-storage-reasons`

The import path separates alignment marks before checking notation. A stored leaf reached notation checking before that separation. A reference also needs its documentary spelling, and a centered paragraph needs its width and embedded operands checked before its screen text can be read. Keeping those checks in the existing display preparation path lets the unit reader and the writer agree on the operand tree.

**Declined (Alternatives)** · `arg:documents:native-display-storage-alternatives`

Storing rendered text would discard the distinction between a paper reference and its printed face. Storing a prechecked expression would make the file responsible for its own validation. A second parser for display cells would duplicate ownership of relation boundaries and reference syntax.

**Consequences (Accepted)** · `arg:documents:native-display-storage-consequences`

At `gateways.tex:16` the dash is authored inside `\text{...}`, and at `partG.tex:103` the centered paragraph box is projected to `\text{...}`; under ADR 084 (`dec:notation:corpus-mathematics-leaves-and-relations`), HTML shows an em dash (U+2014) and Markdown keeps `---` in the source. The row annotation at `partA.tex:665` bypasses ordinary prose dash decoding; HTML shows literal `---` and Markdown escapes the three hyphens as `&#45;&#45;&#45;`. Conversion of that display to a live native corpus unit requires a decision on annotation em-dash decoding and a renewed observation.

The display inventory exercises 141 equations through the unit grammar and checked slot admission. The checked tree supplies native print, Markdown and HTML projection and recovery. The prepared display supplies the comparison tree. Changes to stored grammar, operands or reference ownership can fail before emission. Number, row, tag and parent changes can fail at projection or recovery. Production screen selection uses the reviewed source and parent, while standalone test fixtures select their own profile.

The stored grammar uses the existing display marks and spacing intents. This qualification changes the route to the checks in M051, M053 and M055 without extending their expression language or screen observations. Import diagnostics count authored blocks separately from native storage.
