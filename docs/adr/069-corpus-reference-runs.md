# ADR 069: Checked corpus reference runs · `rec:adr:069-corpus-reference-runs`

**Decision (Statement)** · `dec:documents:corpus-reference-runs`

A corpus paragraph may carry an inherited `\see` or `\zcref` run with its command, key and position preserved. Admission requires one existing target, a checked printed reference for its kind and a public destination. At each pair build, the screen command and arrow form, configured kind prefix, auxiliary kind (zc@type) and counter (default), and PDF destination are checked against typesetter evidence. TeX retains the inherited command; Markdown and HTML show the same printed link, with no source label shown to the reader. A target kind without a checked printed reference refuses. `\papertitlecref` remains outside this form.

**Reasons (Why)** · `arg:documents:corpus-reference-runs-reasons`

The source command and key identify the reference but do not decide its reader text. The existing heading locator route derives a planned reference and checks the typesetter counter and PDF destination. Extending that route to corpus runs retains the same evidence while allowing both screen renderings to show the reference at the paragraph's position. The HTML emitter is admitted here because the earlier heading decision left it out.

**Declined (Alternatives)** · `arg:documents:corpus-reference-runs-declined`

A guessed reference for a result, equation, table or other target kind has no checked printed text. A plain source key on screen would expose a label instead of the printed reference. Neither is admitted. A general title reference needs its own checked title form.

**Consequences (Accepted)** · `arg:documents:corpus-reference-runs-consequences`

The importer, unit admission, shared plan, three emitters and both screen recoveries retain and compare the command, key, printed text and destination. The paper pair checks the command and arrow form, configured kind prefix, auxiliary kind and counter, and PDF destination against typesetter evidence. Missing or duplicate targets and changed text or links refuse under M055. An unavailable target follows M055's existing refusal or end-index rule for its kind. Paragraphs blocked by another inline form or by a target kind without checked printed text remain authored.

**Amendment (Corpus reference runs)** · `amend:documents:corpus-reference-runs`

M055 gains the following clauses after its paper-pair ordinal sentence; its other clauses and scope remain unchanged.

| Place | Added text |
| --- | --- |
| M055, after paper-pair ordinal sentence | A corpus-slot reference run admits only \see or \zcref with its source command and key bound to one existing target and one checked printed reference; TeX retains the inherited command, and Markdown and HTML emit and recover the same printed link. At each pair build, the screen command and arrow form, configured kind prefix, auxiliary kind (zc@type) and counter (default), and PDF destination are checked against typesetter evidence. An absent or ambiguous target, a target kind without checked printed text, or changed printed text or public destination refuses at its occurrence; an unavailable target follows the existing refusal or end-index rule for its kind. \papertitlecref remains refused. |
