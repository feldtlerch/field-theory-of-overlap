# ADR 065: Economics box headers and citations · `rec:adr:065-economics-box-headers-and-citations`

**Decision (Statement)** · `dec:documents:corpus-economics-boxes`

An economics box may occupy one bounded corpus slot as a use of one checked econ unit. The unit owns the six economics options and its body; the source scope owns the one physical occurrence. The only admitted child shape is one econ use in a paper slot, with no second child or separate top-level use. The inherited econ environment prints the title, number, reference, body and footer, mints the paper target, validates the departure and writes the concordance row. The inherited subsection audit remains its checking scope.

The body may contain ordered text and parenthetical or textual bibliography citation runs whose keys the checked bibliography already admits. The metadata's ordered cites list equals the concatenated ordered keys of those runs. Each run keeps its command and source site; the checked plan binds its printed label and bibliography destination, and both screens use the existing economics presentation and bibliography recovery. A source key whose entry kind or field shape is not admitted remains refused. Other inline forms, including paper tags, stay outside this body form. The separately admitted direct econ position retains its one-parenthetical-citation limit.

**Reasons (Why)** · `arg:documents:corpus-economics-boxes-reasons`

ADR 050 (`rec:adr:050-native-economics-box`) states: “The first form is English prose with one parenthetical bibliography insertion. New body forms enter only with checked consumers.” ADR 055 (`rec:adr:055-bounded-corpus-slot`) states: “A declared source interval may transfer to one coarse native unit containing an ordered heading, paragraphs and checked uses of existing native units.” This form supplies the checked consumer and makes an economics use a checked child of the bounded slot.

The checked econ unit already owns the target, title, reference, departure, stopping statement, counter proof and derived concordance arguments. Placing that owner as one corpus child retains those checks while source scopes keep the box's position. The existing bibliography plan resolves printed labels and screen destinations for both citation commands, and the existing economics screen framing can carry their links without another presentation choice. The paper pair still typesets the inherited environment, so its checking commands and derived row are executed by the same support.

**Declined (Alternatives)** · `arg:documents:corpus-economics-boxes-declined`

Raw TeX environment replay would leave the body outside the checked native form. Widening the direct `econ` position's one-parenthetical-citation limit without a consumer would bypass its admitted scope. Admitting unverified BibTeX entry shapes or non-citation inline runs by containment would bypass their own checks. A separate screen presentation for economics citations would diverge from the existing economics box and bibliography forms.

**Consequences (Accepted)** · `arg:documents:corpus-economics-boxes-consequences`

The one-use slot and typed econ metadata are both required; an unbound child, additional child, changed option, mismatched citation order or unsupported run refuses. The generated environment remains a complete box at its source marker and counts as one economics counter event. Markdown and HTML recover the number, title, body links and footer through their existing economics checks. The source's former authored environment is removed when the box is selected. Bibliography entries outside the admitted article and compared book shapes remain authored until their entry text and screen presentation have their own admission.

**Amendment (Rule clause)** · `amend:documents:corpus-economics-boxes`

Only the following M055 clauses change; every other sentence and its scope remain unchanged.

|Clause|Before|After|
|---|---|---|
|M055 child preparation; validation.rs:492|Each child-use line in a corpus-slot artifact passes preparation's paragraph-role checks, including the checked reference-domain resolution admitted by M042 and auxiliary-key uniqueness; the slot's paragraph bodies join the authored-duplicate check.|Each paragraph-role child-use line in a corpus-slot artifact passes preparation's paragraph-role checks, including the checked reference-domain resolution admitted by M042 and auxiliary-key uniqueness, and an economics child-use line passes preparation's checked economics-fragment checks; the slot's paragraph bodies join the authored-duplicate check.|
|M055 economics-body sentence|An econ body admits only text and one parenthetical bibliography citation; other inline forms and a second citation refuse at their source site.|Outside the separately admitted corpus-slot economics form, an econ body admits only text and one parenthetical bibliography citation; other inline forms and a second citation refuse at their source site. A corpus-slot economics box retains the inherited econ environment, all six authored options, the exact title, counter, target, referenced object, departure, footer, subsection checking audit and five-field concordance insertion; its body admits ordered text and parenthetical or textual bibliography citation runs only for keys already admitted by the checked bibliography source. The checked plan binds each run's command, ordered keys, printed label and destination to its source occurrence and to the cites option's ordered keys; TeX retains the inherited commands and Markdown and HTML emit and recover those labels and links inside the existing economics box presentation. A missing, extra, reordered or changed option, body run, checking outcome, concordance argument, printed label or destination refuses at its site.|

**Evidence (Observed)** · `arg:documents:corpus-economics-boxes-evidence`

The source box with target `e:pow` has one textual citation of the admitted article `a:signaling`, six options and one prose child. Its native unit keeps the printed economics title, reference and footer, and its generated fragment calls the inherited econ environment with the same ordered option values. The paper pair and screen recovery remain the checks on the produced artifacts; final page reading remains governed by ADR 061.
