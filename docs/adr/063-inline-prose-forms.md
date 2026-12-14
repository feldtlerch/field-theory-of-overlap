# ADR 063: Code mentions in corpus paragraphs · `rec:adr:063-inline-prose-forms`

**Decision (Statement)** · `dec:documents:corpus-code-mentions`

A corpus paragraph admits a `\texttt` run only when its argument is a nonempty ASCII sequence of letters, digits, hyphens or underscores. The checked run retains its text and position, emits through the existing mention form in TeX, Markdown and HTML, and recovers as one ordered mention. A command, space, nested brace or other argument character refuses at its source range.

**Reasons (Why)** · `arg:documents:corpus-code-mentions-reasons`

The existing mention form already carries code typography and recovery in all three renderings. The bounded argument grammar keeps the inherited source's simple code word unchanged without adding a second escaping or presentation rule.

**Declined (Alternatives)** · `arg:documents:corpus-code-mentions-declined`

Treating `\texttt` as ordinary prose would erase its visible type distinction. A general TeX argument grammar would admit unreviewed nested commands and escaping. This record admits no glossary, reference, display, structural or small-capital form.

**Consequences (Accepted)** · `arg:documents:corpus-code-mentions-consequences`

Import admission, native unit admission, document planning and output recovery retain the run boundary and text. The paragraph may move into native data only when its other forms and source boundary are admitted.

**Amendment (Corpus code mentions)** · `amend:documents:corpus-code-mentions`

The following quoted clauses are replaced; unrelated obligations remain in force.

| Clause | Before | After |
| --- | --- | --- |
| M055 heading form | Its heading form contains source paragraph bodies with decoded text, strong and emphasis runs and named en-space intent, and unchanged uses of existing native paragraph units; in the explainer an unnumbered section heading of the admitted form may precede them. | Its heading form contains source paragraph bodies with decoded text, strong and emphasis runs, named en-space intent and checked code mentions, and unchanged uses of existing native paragraph units; in the explainer an unnumbered section heading of the admitted form may precede them. |
| M055 mention recovery | Corpus-slot paragraphs preserve the same decoded characters and distinctions through their admitted run grammar. | Corpus-slot paragraphs preserve the same decoded characters and distinctions through their admitted run grammar. A corpus-slot code mention from \texttt admits a nonempty ASCII letter, digit, hyphen or underscore body, prints through the existing TeX and screen mention writers, and is recovered as one ordered run; any other body refuses at its source site. |
| ADR 055 admitted kinds as qualified by ADR 060 | The admitted kinds are source paragraph bodies and heading-led prose tails under M055, with decoded text, strong and emphasis runs, named en-space intent and paper reference tags under M055, optionally preceded in the explainer by an unnumbered section heading. | The admitted kinds are source paragraph bodies and heading-led prose tails under M055, with decoded text, strong and emphasis runs, named en-space intent, paper reference tags and bounded code mentions under M055, optionally preceded in the explainer by an unnumbered section heading. |
