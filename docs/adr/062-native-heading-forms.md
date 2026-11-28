# ADR 062: Heading-only corpus slots · `rec:adr:062-native-heading-forms`

**Decision (Statement)** · `dec:documents:native-heading-forms`

A heading-only corpus slot contains one plain-titled section, subsection, part or coda and no paragraph body. Its admitted level, starred state, title and existing label determine the inherited TeX sectioning command and the shared plan position; the plan's number and destination are checked against the rendered outputs. Paper sections, subsections, parts and the coda, and explainer sections and parts, take this route in all three renderings when their headings have this form. A title requiring a run outside the plain-text form, an unresolved heading context or a second child refuses admission.

**Reasons (Why)** · `arg:documents:native-heading-forms-reasons`

Sectioning is a document position with its own counter and destination, not prose in the following paragraph. A single checked heading child preserves that position while the existing plan, emitter and recovery owners establish its presentations. The inherited sectioning commands retain the paper's established counter behaviour and appearance.

**Declined (Alternatives)** · `arg:documents:native-heading-forms-declined`

Treating a heading as a paragraph would erase its level and counter event. Broadening title runs to admit unresolved references or mathematics would cross their separate admission boundaries. Replacing a heading with unplanned TeX text would lose the shared screen destination check.

**Consequences (Accepted)** · `arg:documents:native-heading-forms-consequences`

Each heading-only occurrence has one declared source marker and one admitted unit; labelled headings retain their existing mint. A heading with a title outside the admitted plain form, a layout hook that must stay with the heading, or a heading outside the declared body sources remains authored until its own form is admitted. A heading inside a bound self-description passage follows the protected-passage timing of ADR 061 (`rec:adr:061-final-conversion-reading`). Current generation, identity, destination and recovery checks remain in force, and final reading follows ADR 061 (`rec:adr:061-final-conversion-reading`).

**Amendment (Heading-only composition)** · `amend:documents:native-heading-forms`

The following exact clauses of M055 are extended; every other obligation remains.

| Clause and home | Before | After |
| --- | --- | --- |
| M055 heading-form clause (`crates/ftoo_manifest/src/validation.rs:492`) | Its heading form contains source paragraph bodies with decoded text, strong and emphasis runs and named en-space intent, and unchanged uses of existing native paragraph units; in the explainer an unnumbered section heading of the admitted form may precede them. | Its heading form contains source paragraph bodies with decoded text, strong and emphasis runs and named en-space intent, and unchanged uses of existing native paragraph units; in the explainer an unnumbered section heading of the admitted form may precede them. A heading-only corpus slot contains one plain-titled section, subsection, part or coda with its checked level and starred state and its existing label where present; it emits the inherited sectioning command, and the shared plan and output recovery check its title, numbering and destination. |
| M055 scope (`crates/ftoo_manifest/src/validation.rs:493`) | Every selected document target, its declared fragment and bounded corpus source slots and generated notation and addressing support, and every paper pair build. | Every selected document target, its declared fragment and bounded corpus source slots, including heading-only slots, and generated notation and addressing support, and every paper pair build. |
