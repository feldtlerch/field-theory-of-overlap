# ADR 076: Bibliography entry shapes and foil citations · `rec:adr:076-bibliography-entry-shapes-and-foil-citations`

**Decision (Statement)** · `dec:documents:bibliography-entry-shapes`

A citation retains its command and distinct keys in source order. Each key matches `(a|foil):[A-Za-z0-9-]+`. A citation inside a style refuses. Each key resolves case-insensitively to one article, book, incollection or inproceedings entry. Only the compared Sen book may consume a changed row. Its textual use still refuses.

Regular entries require braced author, title and four-digit year. An article also requires journal, volume and pages and permits number, doi and note. A book also requires publisher and address and permits doi and note. An incollection also requires booktitle, publisher, address and pages and permits editor and note. An inproceedings also requires booktitle, series, volume, publisher and pages and permits doi and note. No other fields are admitted. Volume is ASCII alphanumeric. Pages and number each admit one ASCII alphanumeric token or two separated by a double hyphen. DOI admits only ASCII letters, digits and ./_-(). Decode ordered authors, editors, prose and note emphasis with the bounded typography of ADR 076. Checked starred bibliography-note paper tags carry their target in annotated Markdown and their spelling in an HTML span.bibnote-tag.

Balanced braces protect case. A backslash followed by space or ampersand emits that character. Acute e and umlaut o admit a bare or braced letter. Other commands refuse. Collapse whitespace, decode paired backticks and doubled apostrophes as opening and closing double quotes, a single apostrophe as a right apostrophe, and two or three hyphens as an en or em dash. Longer hyphen runs, isolated backticks, doubled commas or angle signs, unescaped ampersands and TeX special characters refuse. Names use lowercase `and` between individuals. Corporate names and abbreviated lists ending in `others` refuse. The anchor retains ASCII letters, digits and hyphens from the surname in lowercase.

**Reasons (Why)** · `arg:documents:bibliography-entry-shapes-reasons`

An editor and a proceedings volume identify the containing work. Flattening either into a title loses field boundaries needed to recover an entry. Foil keys distinguish works that can share a surname and year with other sources.

**Declined (Alternatives)** · `arg:documents:bibliography-entry-shapes-declined`

An unrestricted bibliography parser would accept commands with no checked screen spelling. Assigning an article key to a foil would change the identity used by the paper.

**Consequences (Accepted)** · `arg:documents:bibliography-entry-shapes-consequences`

Compare the ordered links and the single entry for each cited work at the planned References position in both screens. Missing, additional, reordered or altered entries refuse. Unsupported fields, commands and derivation changes refuse. The whole-bibliography surname and year collision check still applies.

**Amendment (Governing clauses)** · `amend:documents:bibliography-entry-shapes`

M041 admits the additional `foil:` prefix under the same ordered, distinct key and style restrictions. ADR 065 retains its economics body and option checks for both namespaces. The following clauses replace ADR 050's bibliography admission as qualified by the compared book route and the paper-key exceptions as extended by ADR 068.

**M055 bibliography clause 2 (ADR 050).**

> Each cited bibliography key matches exactly one article entry ignoring key case, except that a:sencapability matches exactly one book in both stock and derived inputs. Native textual use of that book refuses until independently admitted.

Replacement

> Each cited bibliography key matches exactly one admitted article, book, incollection or inproceedings entry ignoring key case; a:sencapability alone consumes compared stock and derived book rows. Native textual use of that book refuses until independently admitted.

**M055 bibliography clause 3 (ADR 050).**

> An article admits only braced author, title, journal, volume, number, pages, year and doi fields, one literal author with an ASCII-letter surname, a four-digit year, and no TeX markup or font ligature spellings except a double hyphen in pages normalized to an en dash. The admitted book has exactly braced literal author, title, publisher, address and four-digit year fields; its derived row differs only by one nested-brace shortauthor insertion. Its decoded shortauthor has one or more ASCII uppercase-initial/period/space groups followed by the stock author's ASCII-letter surname. Other fields, markup, kinds, derivation changes or shapes refuse.

Replacement

> Regular entries require braced author, title and four-digit year. An article also requires journal, volume and pages and permits number, doi and note. A book also requires publisher and address and permits doi and note. An incollection also requires booktitle, publisher, address and pages and permits editor and note. An inproceedings also requires booktitle, series, volume, publisher and pages and permits doi and note. No other fields are admitted. Volume is ASCII alphanumeric. Pages and number each admit one ASCII alphanumeric token or two separated by a double hyphen. DOI admits only ASCII letters, digits and ./_-(). Decode ordered authors, editors, prose and note emphasis with the bounded typography of ADR 076. Checked starred bibliography-note paper tags carry their target in annotated Markdown and their spelling in an HTML span.bibnote-tag. The admitted book has exactly braced literal author, title, publisher, address and four-digit year fields; its derived row differs only by one nested-brace shortauthor insertion. Its decoded shortauthor has one or more ASCII uppercase-initial/period/space groups followed by the stock author's ASCII-letter surname. Unsupported fields, TeX commands, derivation changes or shapes refuse. A bibliography containing a percent sign or an @comment command refuses.

**M055 bibliography clause 4 (ADR 050).**

> For both admitted articles and the admitted book, every other regular stock entry must yield a braced author and four-digit year for the whole-bibliography surname-and-year collision check, or the citation refuses; equal surname and year refuse.

Replacement

> Every other regular stock entry must yield a braced author and four-digit year. For the same year, an undecodable first surname or a case-insensitive match of the decoded first surname refuses.

**M055 paper-key exceptions.**

> The only paper-key exceptions are the exact planned emitted spelling spans of: (1) checked paper tag runs; (2) visible auxiliary handle placements; (3) econ header and footer runs; (4) checked corpus result-header keys; in every case their printed spelling equals their own source key.

Replacement

> The only paper-key exceptions are the exact planned emitted spelling spans of: (1) checked paper tag runs; (2) visible auxiliary handle placements; (3) econ header and footer runs; (4) checked corpus result-header keys; (5) checked bibliography-note starred paper tag runs; in every case their printed spelling equals their own source key.

Only a resolved starred note tag admits this span. Annotated Markdown places `<!-- label ... -->` immediately after the spelling and reader Markdown removes the annotation. HTML uses `span.bibnote-tag` with exactly one text child. Both recoveries compare the planned occurrence. Literal keys elsewhere remain refused.
