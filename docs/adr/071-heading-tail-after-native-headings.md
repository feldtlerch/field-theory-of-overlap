# ADR 071: Heading-led prose after a checked native heading · `rec:adr:071-native-heading-tail`

**Decision (Statement)** · `dec:documents:native-heading-tail`

A source paragraph may retain the heading-led tail form after its section or subsection has become a checked native heading. The generated marker must uniquely identify that heading at the source position, with its own label; the optional section grade remains unchanged outside the paragraph interval. Ordered leading starred handles in the paragraph remain subject to ADR 066 (`rec:adr:066-invisible-corpus-handles`). No other generated marker establishes a paragraph edge.

**Reasons (Why)** · `arg:documents:native-heading-tail-reasons`

The checked heading occupies the same source position as the inherited heading it replaced. Its owned marker and checked heading unit provide the heading identity that an unchanged heading-and-label prefix previously supplied, while the grade and any leading invisible handles keep their existing owners. A marker for a paragraph, result, display or other unit has no such heading relation.

**Declined (Alternatives)** · `arg:documents:native-heading-tail-declined`

Counting every generated marker as a paragraph boundary would admit a paragraph after an unrelated native unit and lose the source-boundary proof of ADR 058 (`rec:adr:058-paragraph-source-boundaries`). Moving the grade or a handle into heading metadata would change its checked source position and mint ownership. A visual adjacency guess would not establish the authored TeX paragraph relation.

**Consequences (Accepted)** · `arg:documents:native-heading-tail-consequences`

The importer records a distinct native-heading-tail edge only for a declared marker whose checked unit is one section or subsection heading. Source transfer checks the marker, heading unit, position, grade and paragraph bounds again before an interval is admitted. The replaced interval contains the paragraph body, including only independently admitted leading handles; the heading marker and grade remain at their original positions. The existing refusal for other native markers remains in force.

**Amendment (Source-boundary evidence)** · `amend:documents:native-heading-tail`

The following exact clauses of ADR 058 and M055 are qualified or replaced; their other obligations remain in force.

| Clause | Before | After |
|---|---|---|
| ADR 058 Reasons, `arg:documents:source-bounded-paragraph-slots-reasons` | Captured blank lines and checked heading prefixes provide the narrower boundary evidence needed to preserve an inherited paragraph while moving its prose into native data. | Captured blank lines and checked heading prefixes, including a generated marker uniquely bound to a checked native section or subsection at that source position with its own label and unchanged optional section grade, provide the narrower boundary evidence needed to preserve an inherited paragraph while moving its prose into native data. |
| ADR 058 Consequences, `arg:documents:source-bounded-paragraph-slots-consequences` | The inherited heading and checking effects remain outside the selected interval. | The inherited heading, or its checked native heading marker, and the unchanged optional section grade and checking effects remain outside the selected interval. |
| M055 paragraph edge | Each source paragraph body begins after a blank line or, as a heading-led prose tail, after an unchanged section or subsection and its own label and optional section grade; it ends before a blank line or a section or subsection. | Each source paragraph body begins after a blank line or, as a heading-led prose tail, after an unchanged section or subsection and its own label and optional section grade or after a generated heading marker uniquely bound to a checked native section or subsection at that source position with its own label and unchanged optional section grade; ordered leading starred handles admitted by ADR 066 may begin that tail, and the body ends before a blank line or a section or subsection. No other generated marker proves a paragraph boundary. |
