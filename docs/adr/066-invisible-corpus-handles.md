# ADR 066: Invisible paper handles in corpus paragraphs · `rec:adr:066-invisible-corpus-handles`

**Decision (Statement)** · `dec:documents:invisible-corpus-handles`

A checked paper corpus paragraph may begin with ordered starred handle mints that print no reader text. Each mint has one canonical paper key, one documentary target declaration in its owning unit, and one checked paper identity and destination. The unit owns the mint after its source paragraph is replaced. A handle after prose, an unstarred handle, a duplicate key, a missing declaration or an unmatched output refuses. An empty line-end comment joins the following prose line only when it follows a nonspace character and carries no text; nonempty or spaced comments remain outside this form.

**Reasons (Why)** · `arg:documents:invisible-corpus-handles-reasons`

The inherited starred command mints an identity without printing a word. A leading ordered run can retain that effect and its source order while leaving the paragraph's visible prose and TeX command unchanged. The empty comment is a line join, not reader content.

**Declined (Alternatives)** · `arg:documents:invisible-corpus-handles-declined`

A free-position handle would require deciding its relation to surrounding visible runs. Treating a nonempty comment as a join would discard authored source content. A documentary tag in the same paragraph still needs its own admitted reference form.

**Consequences (Accepted)** · `arg:documents:invisible-corpus-handles-consequences`

The checked run order, unit declarations, paper target inventory, prepared TeX and both recovered screens bind each mint to one owner. Markdown and HTML use empty public anchors, without printing the key. Source intervals beside displays or layout hooks remain outside this admission.

**Amendment (Corpus handle runs)** · `amend:documents:invisible-corpus-handles`

The following M055 clauses are replaced; all other clauses remain in force.

| Clause | Before | After |
| --- | --- | --- |
| Paragraph-only interval | A paragraph-only slot's replaced interval contains no heading, label, mint, checking effect or layout event; those around it remain outside and unchanged. | A paragraph-only slot's replaced interval contains no heading, label or mint other than a checked invisible starred handle mint, checking effect or layout event; those around it remain outside and unchanged. |
| Corpus tag exclusion | This admission does not admit companion tags, handle mints, tag lists or families, styled tags or tags inside mathematics. | A paper corpus paragraph may begin with ordered invisible starred handle mints whose keys, documentary targets and sites are checked against the unit declarations and paper identity inventory; TeX retains the commands, while Markdown and HTML retain unique empty public anchors without visible label text, and recovery checks their keys and order. Other handle mints, companion tags, tag lists or families, styled tags and tags inside mathematics refuse. |
| Preparation | Preparation admits auxiliary handle commands only in the checked fragment body, and header mints only in a checked corpus result header, and refuses duplicate auxiliary keys across fragments and corpus headers and retained authored definitions of those keys in the declared paper sources. | Preparation admits auxiliary handle commands only in a checked fragment body, a checked corpus result header or a checked corpus paragraph's invisible starred handle runs, and refuses duplicate auxiliary keys across these owners and retained authored definitions of those keys in the declared paper sources. |
| Paragraph source boundary | A comment or a display, list, float, label or other command boundary does not by itself establish a paragraph boundary. | A comment or a display, list, float, label or other command boundary does not by itself establish a paragraph boundary. An empty line-end comment that follows a nonspace character joins the next source line when that line begins with a nonspace character; other comments in a paragraph body refuse. |
