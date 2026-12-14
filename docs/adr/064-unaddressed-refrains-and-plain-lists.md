# ADR 064: Unaddressed refrains and plain lists · `rec:adr:064-plain-block-forms`

**Status:** Accepted.

**Decision (Statement)** · `dec:documents:plain-block-forms`

A paper corpus slot may carry one unaddressed plain refrain whose text comes from one checked native unit, and an explainer corpus slot may carry one plain itemize list of ordered items. The refrain prints no handle; its body retains the inherited refrain command and its screens carry a checked public anchor. Every list item uses the admitted plain-run grammar in its own list-item context, and the inherited list environment retains its order. Both screens render and recover the complete bodies and order. A companion quotation is not admitted by this form.

**Reasons (Why)** · `arg:documents:plain-block-forms-reasons`

An empty source handle is an absence of attribution, not a reader handle to invent. A checked native text unit gives the paper refrain one body authority. The itemize form keeps list boundaries distinct from paragraphs while reusing the checked run grammar and its observed strong style context.

**Declined (Alternatives)** · `arg:documents:plain-block-forms-declined`

The separately authored quotation form would duplicate the refrain body and omit the required link to its paper destination. That form awaits a shared owner and a recorded observation of the new screen link. A list item with emphasis awaits its own screen observation. Raw TeX replay would leave the bodies outside the checked plan and recovery.

**Consequences (Accepted)** · `arg:documents:plain-block-forms-consequences`

The paper refrain has exactly one native text unit and one owning source position. A quotation of that unit, a handle on the plain refrain, a list in the paper, an empty list, or an item whose run or context is unsupported refuses. The admitted list contains only the observed strong style context. Existing addressed refrains and their destinations retain their prior admission.

**Amendment (Clauses)** · `amend:documents:plain-block-forms`

The table quotes each effective clause and gives its replacement; other sentences of M055 and the existing quotation and destination clauses remain in force.

| Rule or record | Before | After |
| --- | --- | --- |
| ADR 055, admitted kinds | Other kinds refuse. | Paper unkeyed plain refrains and explainer plain itemize lists are admitted only under the closed M055 forms; other kinds refuse. |
| M055 statement | Its result form contains one checked registered insight, remark or definition header, its actual optional grade and admitted grade gap, and ordered independently admitted plain paragraph children. | Its result form contains one checked registered insight, remark or definition header, its actual optional grade and admitted grade gap, and ordered independently admitted plain paragraph children. A paper corpus slot may contain one unkeyed plain refrain whose body comes from one checked native text unit; it emits the inherited refrain without a printed handle and its screens carry a checked public anchor. An explainer corpus slot may contain one plain itemize list with ordered checked items; each item's Markdown styles pass their observed context check. Both forms require recovery of their complete body and order, and a companion quotation or unsupported child refuses. |
| M055 scope | Every selected document target, its declared fragment and bounded corpus source slots, including heading-only slots, and generated notation and addressing support, and every paper pair build. | Every selected document target, its declared fragment and bounded corpus source slots, including heading-only slots, and generated notation and addressing support, and every paper pair build. Plain unkeyed paper refrains and plain explainer itemize slots are included. |
