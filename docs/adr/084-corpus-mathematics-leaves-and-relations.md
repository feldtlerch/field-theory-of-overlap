# ADR 084: Corpus mathematics leaves and relations · `rec:adr:084-corpus-mathematics-leaves-and-relations`

**Decision (Statement)** · `dec:notation:corpus-mathematics-leaves-and-relations`

Admit these spellings in checked corpus mathematics under the closed expression grammar (`dec:notation:closed-ast`). Preserve the operation tree, operand order, source ranges and authored delimiters through both spellings and their reparses under M053. The scope of M047 and M053 stays fixed.

**Amendments (Earlier records)** · `amend:notation:corpus-mathematics-leaves-records`

|Clause|Before|After|
|---|---|---|
|ADR 044:5 (`dec:notation:mathematics-text`)|“It admits ASCII letters, spaces, comma and hyphen for the explainer flow” and “Adjacent spaces, commas and hyphens refuse”|Keep the explainer grammar for authored unit displays. Corpus inline and display mathematics additionally admit the punctuation, word separator and source wrap specified below.|
|ADR 053:49–52, N5/N6 (`dec:documents:whole-corpus-import`)|“Other text grammar remains refused” and “The coda grammar expands only by parentheses and checked tag runs, not by arbitrary TeX text.”|Extend only the plain corpus runs below. Keep the existing checked tag profile and its destination obligations.|
|ADR 022:19 (`dec:documents:markdown-mathematics`)|“any proposed primitive that introduces one requires an explicit reviewed boundary and observation before admission”|Admit strict comparisons in notation and the checked typesetter sweeps. Retain the observation requirement for screen emission in every affected context.|
|ADR 053:54 (`dec:documents:whole-corpus-import`)|“N1 does not silently legalize a pipe or less-than sign inside an inline body.”|A strict comparison can parse in the corpus. The forge Markdown writer still refuses a literal less-than sign in an inline body. The pipe boundary also stays closed.|

In corpus inline and display `\text{...}`, allow ASCII letters, a single space including at either edge, comma, hyphen and the additional characters `+`, `;`, `.`, `(` and `)`. Refuse an empty or space-only body, doubled spaces and repeated punctuation. Only `---` between words, optionally with one space on each side, spells an em dash. Refuse two or four or more adjacent hyphens. Allow at most one physical newline after a letter or semicolon before the next word. Decode the newline and following ASCII spaces to one space and retain the source ranges. Keep the 256-byte source bound. Compare a pending annotation over the complete decoded text. Reject embedded commands, including starred tags. Catalogue bodies still refuse text. Authored unit displays keep their original punctuation and whitespace restrictions.

In either corpus mode, `\sb{...}` and `\sp{...}` spell subscript and superscript on an existing base. Require one nonempty braced argument and one script per base. In a corpus display, `\lim` requires an immediate subscript. The subscript owns the limit nucleus and its nonempty operand. An unbraced prefix argument cannot take the bare nucleus. Inline corpus parsing refuses this display production. Preserve the display limit placement and keep `\operatorname` within the reviewed word inventory.

The primitive operations `Less` and `Greater` each require two operands at relation precedence. Use literal `<` and `>` in both the macro and Unicode mathematics sources. Escape them at HTML and MathML serialization. Exercise both directions and their nested operands in the KaTeX and Tectonic sweeps. Forge Markdown emission of inline bodies containing `<` remains closed until a dedicated record reviews the boundary and records an observation in the proposed screen context.

**Reasons (Why)** · `arg:notation:corpus-mathematics-leaves-reasons`

The comparison in `partB.tex:456`, the indexed limit in `partG.tex:163` and the wrapped phrase in `front.tex:250–251` need these forms to preserve the authored operands and words during import.

A prefix taking a bare limit can put the index on the prefix instead of the limit. Parsing the limit with its script prevents that change before import counts the expression. A physical wrap can split a phrase after its first word, so the complete annotation determines whether an author left a placeholder. One bounded punctuation grammar lets the scanner and expression checker agree on the decoded words.

**Declined (Alternatives)** · `arg:notation:corpus-mathematics-leaves-declined`

The literal relation signs keep the same spelling in both targets and reparse directly. A future record could compare `\lt` and `\gt` with the pinned renderer and observe them on the forge. Changing the spelling alone supplies no screen evidence. Retaining `---` preserves the authored TeX punctuation through reparsing. Decoding it to U+2014 remains an option after comparing both renderers and the recovered text.

**Consequences (Accepted)** · `arg:notation:corpus-mathematics-leaves-consequences`

The two binary relations add 952 sweep rows and 1,904 typesetting calls. A successful syntax probe can still leave an enclosing display or a screen context refused. Screen review must account for the actual relation spelling and dash treatment before expanding those contexts.
