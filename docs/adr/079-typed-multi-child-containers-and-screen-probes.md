# ADR 079: Typed multi-child containers and screen probes · `rec:adr:079-typed-multi-child-containers-and-screen-probes`

**Decision (Statement)** · `dec:documents:typed-multi-child-containers`

Use the Forge Markdown transport of ADR 022 and the observed mathematical profiles of ADR 068. Extend the corpus slots of ADR 058 and the semantic runs of ADR 078 under (`dec:documents:whole-corpus-import`). Amend M041, M042, M055 and M079 under (`dec:graph:validation-rules`). Each container owns an ordered child sequence. Resolve each reference at its full document, block, item, child and run path against one destination in reading order. Preserve the inherited header, counter, checking effects and footer presence. Refuse an unsupported child at its site and withhold the containing conversion.

A result has one header. A registered header carries its target and key, an unbacked header its title and key, and a title-only header its title. Retain the registered input spelling. Use `result-unbacked` and `result-title-only` for the two authored titles. Preserve the result family, shared ordinal, grade and grade gap. Admit paragraphs, equations, checked paragraph uses and granting scopes in source order.

A granting scope belongs to one result child. Admit a nonempty ordered mask of distinct constants from the inherited register prefix before passage 19. Its optional plain explanation precedes its paragraphs and equations. Each display retains the result, scope and child indices. Close the mask before the next sibling. The native support includes the reference face used by the inherited constant label. Keep unsupported constants and wrappers closed. The observed result contains one `granting` child with the sole constant `c:Gstar`, no optional explanation and one two-row `align`. The unnumbered first row has the checked four-point gap. The second row keeps its automatic number. Both writers require the exact measured row profile. The display stays between the two enclosing paragraphs. A display under a series item or another unobserved wrapper stays closed.

### Stage A screen evidence

The [observation sheet](../../registry/markdown-inline-styles/observation-sheet.md) records all six surfaces and their byte digests. Under M041 and M055 the English explainer prose gloss permits checked source `-1` and `1` in the explanation. The term keeps its own text boundary and a nonbreaking separator. Preserve the single parenthesis pair and the three emphasized segments around the two math leaves. Place paragraph-initial and list-initial semantic comments on separate lines so Markdown readers parse the prose. Both Markdown roles recover the same child order. HTML checks the sibling MathML trees, their source annotations and the compared glyphs.

In paper paragraphs a prose `\quoted` child contains one checked occurrence of `\felttotal{i}{j}`, `\capgate{i}{j}` or `\realizedstake{i}{j}`. Its paper tag remains outside the quotation. The checked source, emitted spelling and parent must all agree. Keep the term of a gloss, nested explanation styles, mixed quotations, math-mode quotations, table cells, headings and the `g=0` semantic controls closed. Check math adjacency across both quotation boundaries. The front table grade and nested series displays still need their own observations. Plain prose already passes in series items. Every authored series item still contains unsupported content. The epistemology heading and the coda paragraph with overlapping `snk:anch` and `snk:anch-t` use the test-only `observing_fixture()` switch. Both remain closed in release builds.

M042 and M079 bind an English formal note’s `\ptg` and `\ptg*` to the same checked companion occurrence order, locator and destination as prose. A forced bare occurrence leaves the next located use available. The only other reference command in that note is unstarred `\papercref` with its checked companion destination.

A statement carries its authored label, title and optional grade. A blank label steps the counter without creating a destination or a footer. The paper restarts numbering at each section and the explainer counts continuously. Epistemology binds one section-numbered box to its checked reference and rejects economics options and a second occurrence. Both boxes own paragraphs and checked paragraph inclusions. Only statements among these two boxes admit display children.

An itemize marker begins one nonempty sequence of paragraphs. The compact runs form represents one paragraph. Each series item owns its command, documentary key, title, source interval and ordered paragraphs and displays. Its family counter restarts with each paper section. The item and child coordinates keep identical sentences and equation rows at their own sites through transfer, fragment emission and recovery.

An appendix block joins its numbered title to the first prose or opens directly onto a display. Only the observed numbered `\boxed{x}` display (Eq. 18.1) passes inside an appendix block. The block ends before the next structural command. Each authored row advances the section counter independently. A gateway contributes one part-level heading and one Roman ordinal. Its second argument closes the owner.

An explainer formal note binds its exact paragraph layout and companion calls to the selected language templates. A direct refrain retains its empty label and paper or companion command through recovery. No direct body supplies a new identity.

Corpus economics reads the single owned unit in source order. The unit spelling `@zcref` distinguishes a numbered reference from `@see`. Preserve the source command, printed locator and link at each occurrence and compare citation groups in order against the declared keys. The ordinary economics form retains its single parenthetical citation.

**Reasons (Why)** · `arg:documents:typed-multi-child-containers-reasons`

A title can identify a result to readers even when the source supplies no public destination. A paragraph inclusion also retains its own physical owner inside a result.

**Declined (Alternatives)** · `arg:documents:typed-multi-child-containers-declined`

Flattening children loses the position of a moved equation or an exchanged paragraph owner.

**Consequences (Accepted)** · `arg:documents:typed-multi-child-containers-consequences`

Title-only results advance the ordinal without a mint or anchor. Compare each child with its source and recover it in order on every admitted surface. Retain the screen limits outside the measured parent and spelling pairs.
