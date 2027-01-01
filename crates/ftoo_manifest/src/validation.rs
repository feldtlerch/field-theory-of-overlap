use crate::{
    Awaiting, ClaimAudit, ENGINE_PIN, Edge, ManifestDraft, NodeId, NodeKind, NodePayload,
    RelationKind, ValidatedManifest, adapter_implemented,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Permanent numbers in the manifest rule register.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RuleId {
    M001,
    M002,
    M003,
    M004,
    M005,
    M006,
    M007,
    M008,
    M009,
    M010,
    M011,
    M012,
    M013,
    M014,
    M015,
    M016,
    M017,
    M018,
    M019,
    M020,
    M021,
    M022,
    M023,
    M024,
    M025,
    M026,
    M027,
    M028,
    M029,
    M030,
    M031,
    M032,
    M033,
    M034,
    M035,
    M036,
    M037,
    M038,
    M039,
    M040,
    M041,
    M042,
    M043,
    M044,
    M045,
    M046,
    M047,
    M048,
    M049,
    M050,
    M051,
    M052,
    M053,
    M054,
    M055,
    M056,
    M057,
    M058,
    M059,
    M060,
    M061,
    M062,
    M063,
    M064,
    M065,
    M066,
    M067,
    M068,
    M069,
    M070,
    M071,
    M072,
    M073,
    M074,
    M078,
    M079,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuleState {
    Structural,
    Enforced,
    DeferredM2,
    DeferredExclusiveRoutes,
    DeferredCompleteGraph,
}

/// Scope and deferral are part of the rule, not inferred from an empty domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuleSpec {
    pub number: RuleId,
    pub statement: &'static str,
    pub scope: &'static str,
    pub state: RuleState,
    pub deferred_reason: Option<&'static str>,
}

pub const RULES: [RuleSpec; 76] = [
    RuleSpec {
        number: RuleId::M001,
        statement: "Input is valid UTF-8 without a BOM.",
        scope: "Every byte load.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M002,
        statement: "Decoded object keys are unique and input contains exactly one document.",
        scope: "Every object at every depth.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M003,
        statement: "Numeric tokens are integers and the wire schema is exactly integer 1.",
        scope: "Every numeric token at the byte boundary.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M004,
        statement: "Wire fields have exact required shapes and exclusive variant fields.",
        scope: "Every wire object and scalar.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M005,
        statement: "Identifiers, kinds, relations, guards, status, binding, capabilities, budgets, verdict classifications and Unconditional routes are closed; payload determines kind.",
        scope: "Every admitted Rust value.",
        state: RuleState::Structural,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M006,
        statement: "Node IDs are unique, payload kinds match identity, and descriptions are nonblank.",
        scope: "Every draft node.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M007,
        statement: "Every edge endpoint and coverage member resolves to a present node.",
        scope: "All references regardless of closure flags.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M008,
        statement: "Endpoint kinds satisfy the relation's own permitted pair table.",
        scope: "Edges with resolved, valid nodes.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M009,
        statement: "Edge tuples are unique and self edges obey the relation policy.",
        scope: "Every directed (relation, source, target, guard) record.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M010,
        statement: "Each acyclic relation has no cycle in its entire subgraph.",
        scope: "Edges passing endpoint and self-edge checks, including nodes outside the slice; multiplicity does not affect connectivity.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M011,
        statement: "Only maturity is authored; base status derives from identity/payload and AuditedStatus only through private checked-report construction.",
        scope: "Base and audited status APIs.",
        state: RuleState::Structural,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M012,
        statement: "Assertions equal their surface's derivation: unaudited projection or replay-checked audited report.",
        scope: "Every loaded status assertion.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M013,
        statement: "Every declared slice member is unique and is a claim; M007 resolves membership before this shape check.",
        scope: "Resolved members; shape precedes eligibility.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M014,
        statement: "GraphAdmission requires each slice claim Bound; RegistryAdmission requires transitive claim premises selected; ReportConsumption requires reached IDs equal the declared slice.",
        scope: "GraphAdmission, RegistryAdmission and ReportConsumption.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M015,
        statement: "Audit closure true requires every claim Bound to its implementation; ExplicitPartial and Complete satisfy the stated report predicates, including nonvacuity.",
        scope: "Every manifest, including an empty graph.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M016,
        statement: "Shared weighting compares paths of the same kind only.",
        scope: "Holding and covector payloads carrying weighting paths.",
        state: RuleState::DeferredM2,
        deferred_reason: Some("M2 must admit typed weighting paths and their consumer."),
    },
    RuleSpec {
        number: RuleId::M017,
        statement: "Reads-through is required only for field-anchored readings.",
        scope: "Field readings, not latent readings.",
        state: RuleState::DeferredM2,
        deferred_reason: Some("M2 must admit anchored readings and route checking."),
    },
    RuleSpec {
        number: RuleId::M018,
        statement: "Converters satisfy their declared input, conversion and output.",
        scope: "Converter declarations, not inferred derivation contracts.",
        state: RuleState::DeferredM2,
        deferred_reason: Some("M2 must admit converters and their checking consumer."),
    },
    RuleSpec {
        number: RuleId::M019,
        statement: "Indexed-space families and operations satisfy family-level typing at their node index.",
        scope: "Every admitted indexed family and operation.",
        state: RuleState::DeferredM2,
        deferred_reason: Some("M2 must admit indexed spaces and operation typing."),
    },
    RuleSpec {
        number: RuleId::M020,
        statement: "Every Bound claim has exactly its designated implementation and every implementation exactly one present Bound claim; admitted contracts pass their numbered consumers.",
        scope: "Bound claims and the executing registry.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M021,
        statement: "Every symmetric edge has its reverse with the same relation and guard.",
        scope: "Edges passing M007, M008 and self-edge policy; compatibility only.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M022,
        statement: "Fixed producers have exactly their declared dependencies; Certified premises unlock execution and target witnesses contain full coefficient dependencies.",
        scope: "Registry and execution consumers.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M023,
        statement: "Every Bound claim has its designated reviewed budget; all records are used, pin/profile agree and claim work shares one budget.",
        scope: "Registry and execution consumers.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M024,
        statement: "Supported means adapter-implemented at this pin solely from the table; unsupported requirements never execute and Awaiting supported contracts is refused.",
        scope: "Registry and execution consumers.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M025,
        statement: "Exactly one outcome exists per claim, none for quantities; claim, producer, revision, pin, budget and semantic snapshot match.",
        scope: "Report domain and semantic provenance.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M026,
        statement: "Certified/Refuted consume matching replay-checked evidence; only typed limits yield exhaustion and invalid construction never refutes.",
        scope: "Private receipt construction and verdict interpretation.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M027,
        statement: "Each execution has a fresh store and one budget; gated evidence is independent of measurements and previous caches.",
        scope: "Fresh execution and complete gated report reproducibility.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M028,
        statement: "Every unselected or blocked claim has its exact derived deferral; uncertified prerequisites cannot promote dependents.",
        scope: "Total report blockers and Certified-premise scheduling.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M029,
        statement: "Alternative routes execute alone and combine by a reviewed rule.",
        scope: "Registry and execution consumers.",
        state: RuleState::DeferredExclusiveRoutes,
        deferred_reason: Some("Exclusive routes await their first claim and isolation consumer."),
    },
    RuleSpec {
        number: RuleId::M030,
        statement: "Tag targets and spellings are fixed; no lifecycle operation can rebind or rename a tag or reactivate a retired tag.",
        scope: "Every public addressing value and operation.",
        state: RuleState::Structural,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M031,
        statement: "Tag spellings are nonempty, contain no whitespace or control character, and are unique by exact UTF-8 bytes.",
        scope: "CatalogAdmission over theory and documentary descriptors, including retired handles in both domains.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M032,
        statement: "History admits every permanent identity and tag exactly once, in a contiguous event order, with identity admission before tag admission.",
        scope: "HistoryAdmission over the whole ledger, not just present nodes.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M033,
        statement: "History records carry nonblank reasons, valid authority-record labels and nonblank original identity formulations.",
        scope: "HistoryAdmission for every event's metadata.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M034,
        statement: "Retirement is terminal, follows admission, and a retired identity cannot remain in the addressed graph.",
        scope: "HistoryAdmission and StoreConstruction.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M035,
        statement: "The live, retired and out-of-slice stores partition every admitted tag according to retirement and declared-slice dependency support.",
        scope: "StoreConstruction over the full catalog.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M036,
        statement: "Every permanent theory identity has a tag, and the theory branch of resolution returns its bound NodeId in a Theory result only for a live exact handle, otherwise its exact named refusal.",
        scope: "Completed theory catalog coverage and the theory branch of the common resolution consumer.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M037,
        statement: "A projection preserves every graph record and fixed authority assertion, including complete budgets, bindings, descriptors, history and store event references.",
        scope: "Projection loading of fixed assertions and generation/check semantic comparison against Rust authority.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M038,
        statement: "Generation and check share one canonical writer, and a generated projection must equal its regenerated bytes.",
        scope: "The generated manifest artifact and its shared generation/check path.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M039,
        statement: "Unit metadata carries a well-formed primary label unique within the admitted unit corpus and references a declared document language contract; document names obey the admitted grammar. Auxiliary paper-mint metadata declares distinct local names and canonical paper keys; unknown fields, aliases, duplicate declarations and use outside an owning English paper paragraph, econ box, owning checked English paper corpus result header, or owning checked English paper corpus equation refuse. Optional econ metadata selects one declared auxiliary paper target and has a reference, ordered nonempty distinct citation keys, one departure and nonblank title and stopping text for every required language; it admits no authored counter, arbitrary option or target-specific body. One native paragraph, series item or result child can own a confirmed documentary handle after its authored row retires. Duplicate ownership refuses.",
        scope: "Statement-unit metadata and document declaration names in one corpus admission.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M040,
        statement: "Documents declare nonempty distinct language sets, a main document is declared and requires English alone, and each unit has exactly one nonblank authored text per required language and no text for an undeclared language; language tokens obey the admitted grammar. A document's optional targets list is a nonempty set of distinct values from fragment, markdown, latex and html, and defaults to markdown and latex. A document's optional paper-context is exactly paper; omission supplies no paper-scoped resolver.",
        scope: "Document language, target and paper-context declarations and all associated statement-unit texts, including econ titles and stopping texts.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M041,
        statement: "Statement texts use the admitted insertion syntax and reference only their unit's shared nonblank TeX math entries, each of which is used; ordinary prose and math entries use only the admitted characters and fragment syntax, and math names obey the local-name grammar. Bibliography citation insertions retain their parenthetical or textual form and an ordered nonempty list of distinct keys in the grammar (a|foil):[A-Za-z0-9-]+; a citation inside a style refuses. Inline styles use the four semantic insertion kinds, retain located child identities, and refuse nesting, empty bodies, boundary whitespace, adjacent same-kind runs, a run containing its own closer, and styled mathematics. Each auxiliary paper mint is declared once in metadata and has exactly one local-selector placement: (1) a visible @handle in its owning English paper paragraph; (2) the generated label option of its owning English econ environment; (3) the keyed header of its owning checked English paper corpus result container; (4) the checked row label or tag of its owning English paper corpus equation. Unknown, unused, repeated or nested selectors and placements in other roles refuse; an econ target selector placed inline also refuses. Header placement preserves the paper mint's origin and documentary scope. A virtue insertion names one literal roster word, retains its site, and is admitted only as a top-level insertion in an English paragraph of a paper-context document or of the explainer reading, which uses the companion form; a nested, unknown or nonliteral word refuses. An admitted corpus paragraph additionally admits located gloss term and explanation sequences, validated grade words and bracketed register names, checked quoted scopes, distinct en-space, quad and double-quad intents, checked visible and invisible handle placements and checked paper or companion runs in their owning document. Each visible corpus handle extends placement (1) at its own checked paragraph site in the owning English paper document. A top-level paragraph virtue first use requires the unique checked paper mint and subsequent uses require its binding. A companion virtue never mints. Each mathematical child retains its independent expression and observation requirements. No new style or citation nesting follows from this route. Result child references preserve their ordered run sites. In English explainer paragraphs the two observed gloss explanation leaves retain their own sites and boundaries. A paper prose quotation owns exactly one of the three checked inline leaves in ADR 079. Math in the term, nested explanation styles and other parents refuse. A result checks its ordered definitions against the quantity register. Its local spend mask expires at the closing boundary.",
        scope: "Every authored statement text, shared math entry, local math insertion and econ metadata selector placement and virtue insertion. Includes each semantic corpus run and its ordered arguments.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M042,
        statement: "Every tag-facing statement-text occurrence and each econ reference and derived departure-handle occurrence first resolves through the supplied AddressBook's live resolver. Only an unknown permanent spelling in a document declaring paper context may fall back to the checked paper-scoped lookup; retired and out-of-slice refusals remain terminal. A live documentary target is accepted only for a corpus paper reference-tag run expressly admitted by ADR 073 or ADR 080; all other documentary-target uses refuse. The fallback accepts only paper or alias rows of kind node or evidence; admitted and candidate rows refuse. The ADR 073 documentary case is a distinct documentary resolution, not a node or evidence fallback. Resolution preserves the target domain, printed spelling, source key and evidence without permanent admission, or refuses with its unit, language and site. Corpus paper reference-tag runs in the paper document use the same resolution order and refusals under that document's paper context, with the slot, child and run occurrence retained in the checked result. An ADR 073 or ADR 080 run requires its reviewed corpus-reference admission, confirmed reader spelling, live documentary binding to its source key and uniquely owned declaring paper destination; its checked result retains the documentary domain and no theory target. A companion tag retains its source spelling, star, checked bare or located mode, paper binding and unique external destination at its run site. ADR 080 extends only reviewed documentary bindings to companion tags. A companion cross-reference uses the checked external destination inventory independently of tag lookup. Title-only result headers supply no mint. English formal notes admit ptg, starred ptg, papercref, psee and starred papertitlecref under ADR 080. ADR 080 admits the observed formal note and companion documentary links. Resolve both tag forms in occurrence order with the same starred and located evidence as companion paragraphs and check the unstarred papercref, unstarred psee and starred papertitlecref* destinations against the companion inventory.",
        scope: "All tag insertions in every admitted language text, the reference and derived departure-handle occurrences of econ metadata, and checked paper reference-tag runs in admitted corpus-slot paragraphs. Includes companion tags and their checked paper destinations.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M043,
        statement: "Every label has one mint across the permanent Rust identity catalog, Markdown mint occurrences and admitted unit metadata; Markdown citations resolve within the Markdown mint domain.",
        scope: "The complete supplied Markdown corpus, every permanent NodeId and every admitted unit metadata mint.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M044,
        statement: "Every Rust-held authority-record citation resolves to exactly one Markdown mint.",
        scope: "Every history event in the supplied resolved corpus's AddressBook, including admission and retirement records.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M045,
        statement: "Unit texts never mint labels; bare label spans cite uniquely minted labels and doubled spans mention without harvesting or resolution.",
        scope: "Every admitted statement text in every required language, with citations resolved in the joint label domain.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M046,
        statement: "Within each statement unit, every language has equal addressed tag sets and equal cited label sets, compared separately from the shared metadata mint and independently of position or multiplicity.",
        scope: "All language texts of each resolved unit after joint label and citation admission.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M047,
        statement: "Notation expressions use only the closed registry, exact signatures, bounded literal grammar and scoped constructor parameters, and every formal is used, within declared notation limits. Inherited signatures and decoded bodies obey the same grammar and limits, with no checking-effect fields. Mathematics-text nodes contain bounded decoded plain runs in submitted document expressions; text nodes in catalogue bodies and tag runs refuse. An authored underbrace annotation whose decoded text, after trimming ASCII spaces, is pending refuses to preserve the derived status marker's distinction. Generated inherited definitions may have required arguments and finite optional-invocation variants, each with exact arity and complete formal-use checking. Reviewed mathematical words and font roles use closed primitive identities. Optional states are lowered through a closed source decoder with exact admitted or refused dispositions. The compared transpose source modifier has one explicit expression receiver in its lowered signature and no source argument; the decoder accounts for that receiver separately from source formals.",
        scope: "Every primitive descriptor, definition body and submitted notation expression.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M048,
        statement: "Definitions have their kind's signature shape and any backing equals their object; stems obey the reserved alphabetic grammar and generated names are unique; every permanent object has exactly one canonical symbol; aliases preserve that object and terminate at its canonical symbol; all definition dependencies are acyclic. An inherited definition has a checked signature and decoded body but no theory object or backing; an identical fully expanded body with an object-bound canonical symbol or a dependency on a non-inherited definition in its own body refuses admission. Admitted inherited signatures may have arguments and finite optional-invocation variants; generated inherited identities occupy a deterministic disjoint namespace and pass the same catalogue checks. For every argument-template variant, a consistent binding of its formal slots to any well-formed expression trees that makes its fully expanded body structurally equal to a canonical body refuses admission; the existing nullary comparison remains, including for unused definitions. Unresolved comparison or invalid expansion cannot count as a noncollision, and the check is not limited to sampled corpus uses.",
        scope: "The complete notation definition catalogue, including absent objects and unused definitions.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M049,
        statement: "Symbol tiers are derived from the supplied graph, an accepted retained audit context where supplied, and transitive symbol uses; an alias takes the lesser of its own binding tier and its target tier, retaining every pending reason. An inherited definition without a theory object is pending with a missing-binding reason, which every definition using it retains; generated notation-status evidence lists every inherited definition and its reason.",
        scope: "Base checked notation catalogues, accepted retained notation views and all exposed symbol-status values, including inherited missing bindings, transitive uses and generated/notation-status.json.",
        state: RuleState::Structural,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M050,
        statement: "Generated notation declarations refuse collisions in the consuming typesetting context. Temporary inherited declarations used by the sweep and expression validation refuse collisions in that same checked KaTeX context.",
        scope: "Every emitted notation declaration and temporary inherited declaration used in the checked KaTeX context.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M051,
        statement: "Both notation forms derive from the same checked AST with explicit token boundaries and within the output limit; full Unicode expansion contains no project commands and every returned expression passes the pinned KaTeX grammar. For inherited definitions instead, the paper form invokes the existing checked source declaration by name, whose body is source-compared with the admitted AST, and the strict screen form derives from that AST; pending marks and visible pending explanations are omitted only when every pending reason is an inherited missing binding. Rendering uses parent precedence and operand position rather than unconditional visible wrappers. For source-backed corpus expressions in an admitted grammar, both visual spellings preserve the decoded source's ordered mathematical symbol choices under the compared declaration and admitted symbol mappings and authored visible delimiters, using checked nonprinting groups and operator intent where the expression tree alone is insufficient. Missing or inconsistent presentation intent refuses that form. This preservation concerns admitted symbol mappings and grouping, not PDF extraction code points, glyph outlines, spacing or page layout; it does not waive observed screen profiles or final reading. Generated inherited native invocations retain their source name and optional-state spelling; temporary strict invocations use distinct internal names and lowered fixed arities. A compared postfix source modifier emits its checked receiver before its native source name. Expanded mathematical minus uses U+2212 for unary and binary forms, while native TeX uses ASCII minus; all rendering paths preserve operator identity and checked grouping under this mapping. Display spelling preserves checked Unicode symbols, invisible argument groups and script spacing through both reparsers.",
        scope: "Generated declaration bodies, macro invocations, fully expanded notation expressions and admitted source-backed corpus expressions in their checked contexts, including named inherited paper invocations and their checked source-comparison exception. This includes required, absent, default and populated optional invocations and the compared postfix receiver form. This includes source-free, source-backed, inline, display and mathematical script-minus spellings. Includes corpus display leaves and mathematical row annotations under ADR 088.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M052,
        statement: "A generated sweep typesets every emitted notation command with its declared arguments and checks its fully expanded counterpart. The KaTeX sweep includes temporary declarations and fully expanded strict screen forms for inherited definitions. Sweeps cover each admitted lowered variant and verify refusal of excluded optional states; native checked invocations and temporary pure visual declarations are exercised separately.",
        scope: "The complete emitted command inventory, including aliases, constructors, pending symbols and temporary inherited declarations in KaTeX. Generated inherited entries are included, with required-argument cases and every finite optional-invocation state represented; concrete corpus uses also pass the same typed expansion and strict checks. Present-empty states are refusal cases, not emitted definitions; the compared postfix receiver is exercised with a nonempty operand.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M053,
        statement: "Every shared math source parses completely into the closed notation AST within the assembly math bounds, resolves every command with its declared syntax, and passes both rendering consumers with all authored use sites retained. Text bodies use only the bounded decoded plain-text grammar at their source ranges. Parsing a source-backed corpus expression retains bounded, expression-associated visible and nonprinting grouping and operator-spelling intent; both renderings consume that checked intent with the same expression. Each emitted source-backed corpus expression is reparsed in both admitted spellings and must preserve its expanded operator and argument tree, disregarding only source locations, nonprinting braces and explicitly identified printer-introduced groups, while retaining authored delimiter intent; no algebraic reassociation is allowed. Corpus-slot mathematical runs retain their source occurrence and checked presentation through both rendering consumers; syntax checking does not supply observed screen-context admission. Structured corpus mathematics preserves its checked environment tree, ordered rows and cells, expression associations and authored delimiter intent through rendering and structural recovery; checking metadata and numbering are container data, not mathematical leaves. A scalar mapping change passes the native and expanded reparsers and strict inline and display consumers before its observed context is admitted. Display parsing retains ordered annotations, nested arrays, gathered rows, split rows, cases and matrices together with their checked operands, delimiters, rules and row gaps.",
        scope: "All math entries of every welded unit consumed by assembly and admitted corpus expressions in their checked source and display contexts. This includes corpus-slot mathematical runs and their independently checked parent contexts. Includes the display grammar and qualification boundaries of ADR 088.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M054,
        statement: "Every declared document has one ordered skeleton, every skeleton names a declared document, and every admitted unit occurs exactly once in its associated document's skeleton within the assembly bounds. A quotation child names an existing unit owned by another document with text in every language the quoting document requires, and adds no membership. A paragraph child is an owning prose position, not a heading, refrain or quotation. An econ child is one owning prose position with checked econ metadata; metadata and role must agree. An econ quotation is not admitted without its own consumer. An equation child is an owning unnumbered display position whose text selects one shared mathematical expression and a terminal full stop.",
        scope: "The complete skeleton and admitted unit corpora, including heading positions.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M055,
        statement: "Markdown and LaTeX emission preserves the checked block and occurrence inventory, uses the matching notation and addressing context, refuses every unavailable runtime tag at its site, and generated documents contribute no Markdown mint or documentary citation. A checked see-reference to an existing paper section, subsection or appendix heading retains its source label, checked ordinal, owning document and fragment in the shared plan; Markdown emission forms its public link, an unavailable target has one end-index entry in its owning reader document, and a changed link, locator or index entry refuses emission. The plan derives heading and admitted corpus result ordinals from captured master inclusion order and admitted source counter events; missing or ambiguous heading or result ownership and unsupported outline events refuse. Each paper pair compares the plan ordinal of each heading or keyed corpus result with the typesetter counter and the PDF destination. A local corpus-slot reference run admits only \\see or \\zcref with its source command and key bound to one existing target and one checked printed reference; TeX retains the inherited command, and Markdown and HTML emit and recover the same printed link. At each pair build, the screen command and arrow form, configured kind prefix, auxiliary kind (zc@type) and counter (default), and PDF destination are checked against typesetter evidence. For a result, table or equation target, the shared plan holds the occurrence's complete printed reference text and public destination; each paper pair checks its configured kind name, auxiliary counter or tag, and PDF destination against the typesetter. An absent or ambiguous target, a target kind without checked printed text, or changed printed text or public destination refuses at its occurrence; an unavailable target follows the existing refusal or end-index rule for its kind. A companion reference admits papercref or papertitlecref with its actual star, or unstarred psee, only with checked external kind, number, requested title and page, arrow form, owning language and public destination. Missing evidence or a printed source-key fallback refuses. Bibliography citations resolve ordered keys against the stock paper bibliography where their entries are unchanged by the paper bibliography derivation, with the changed-key set pinned to that derivation, except for the compared parenthetical a:sencapability book admission. That admission consumes the Python producer's pinned derived bytes and compares its one shortauthor insertion with the stock row. The parenthetical a:multidim article compares the complete stock and derived entries after the one recorded author accent regrouping and title break. The screen reads the unbroken stock title. All remaining changed keys refuse. TeX recovery preserves command form and ordered keys, Markdown and HTML recovery preserve printed labels and destinations, and each screen has one source-derived entry at the planned References position for each cited key; a citation without a screen, a missing, extra, reordered or changed citation link or entry, or a changed References position refuses. Each cited bibliography key matches exactly one admitted article, book, incollection or inproceedings entry ignoring key case; a:sencapability alone consumes compared stock and derived book rows. Native textual use of that book refuses until independently admitted. Regular entries require braced author, title and four-digit year. An article also requires journal, volume and pages and permits number, doi and note. A book also requires publisher and address and permits doi and note. An incollection also requires booktitle, publisher, address and pages and permits editor and note. An inproceedings also requires booktitle, series, volume, publisher and pages and permits doi and note. No other fields are admitted. Volume is ASCII alphanumeric. Pages and number each admit one ASCII alphanumeric token or two separated by a double hyphen. DOI admits only ASCII letters, digits and ./_-(). Decode ordered authors, editors, prose and note emphasis with the bounded typography of ADR 076. Checked starred bibliography-note paper tags carry their target in annotated Markdown and their spelling in an HTML span.bibnote-tag. The admitted book has exactly braced literal author, title, publisher, address and four-digit year fields; its derived row differs only by one nested-brace shortauthor insertion. Its decoded shortauthor has one or more ASCII uppercase-initial/period/space groups followed by the stock author's ASCII-letter surname. Unsupported fields, TeX commands, derivation changes or shapes refuse. A bibliography containing a percent sign or an @comment command refuses. Every other regular stock entry must yield a braced author and four-digit year. For the same year, an undecodable first surname or a case-insensitive match of the decoded first surname refuses. Styled runs preserve ordered boundaries and child identities through TeX and Markdown recovery; HTML recovery compares decoded prose, ordered style boundaries, bibliography citation kinds, link labels and destinations, ordered end-matter entries, coverage and gaps against checked plan fields, and embedded font bytes, face declarations and licence texts against pinned loaded faces and retained licence files; HTML emits screen documents with whole pinned font files and bibliography citations linked to planned References entries; a paragraph, refrain or equation whose content has no HTML emitter becomes a plan-recorded, unlinked notice at that block position, recovered by position and wording, and a withheld quotation shows the notice without a link; an emitted quotation requires an emitted owner destination and refuses at the quotation site otherwise; release checks refuse HTML block gaps; missing screen plans and unrealizable coverage refuse. Structured native display bodies and heading content require an admitted emitter and recovery for their closed kinds and contexts; otherwise they refuse, except for the bounded Markdown and HTML notices for withheld tables under ADR 081. Corpus mathematics may use a bounded observed construct-and-context MathML profile under ADR 053; unsupported mathematics remains a plan-recorded notice and release gap under M065. Existing exact-source admissions remain valid. The complete explainer flow is emitted in HTML only as the observed exact-source unnumbered MathML display with its terminal stop; other mathematical blocks without an admitted display profile remain plan-recorded gaps. Mathematical presentation derives from each admitted run's strict expanded source; recovery compares its source annotation with that run's planned source followed by the planned terminal stop for an unnumbered equation, its visible tree with the prepared presentation for that occurrence, and its face declaration and embedded bytes with the pinned mathematics face; an adapter fault, unsupported output for an admitted source, a missing or mismatched mathematics face file, or a mismatch of a recovered mathematical occurrence refuses at the mathematical use site. The stylesheet line, face declaration, and font and licence inventories refuse at the coverage site. Markdown emits styles only in observed faithful contexts and refuses unsupported kinds or contexts, a punctuation inner edge whose outer neighbour is present and is neither ASCII whitespace nor ASCII punctuation, and direct mathematics, style, tag or citation adjacency at the style source site. Generated coverage and pending object names require a unique live tag. Every reader-document documentary citation requires a unique live tag for its cited label and retains that label in its cite comment; literal semantic-label tokens are refused in reader text. The only paper-key exceptions are the exact planned emitted spelling spans of: (1) checked paper tag runs; (2) visible auxiliary handle placements; (3) econ header and footer runs; (4) checked corpus result-header keys; (5) checked bibliography-note starred paper tag runs; (6) checked corpus granting-opening constant keys with a nonempty explanation; in every case their printed spelling equals their own source key. The same bytes elsewhere in text, titles, hrefs or ids remain refused. Markdown mathematics is emitted only in admitted observed contexts, with a body that satisfies the delimiter and citation boundary, and refuses an unobserved context, forbidden body character or direct tag/citation, mathematics or code-mention adjacency at the mathematical use site before sizing or emission. An unnumbered equation uses checked display-mode output, a double-dollar Markdown envelope with the dimensioned thick-space spelling corresponding to the source thick-space command, and recovery of its complete expression and terminal stop. A fragment target emits each non-heading position in its document as one TeX macro line: a plain-text refrain or quotation, or a paragraph containing admitted text, checked paper tags and visible auxiliary handle placements, checked see references, bibliography citations, plain-text emphasis runs, checked virtue references and mathematics invoking one of the compared inherited commands covered by the native sweep (comovfield, willvirtue or gensym), or an unnumbered equation containing one checked display expression and its terminal full stop; readout remains refused until its mathematics-alphabet context is decided; other bodies refuse. An econ position instead emits one complete econ environment on one physical line, generated from checked econ metadata and its admitted prose body. The econ form preserves the inherited environment's counter event, target mint, title reference, departure validation, five-field concordance insertion and closing footer; arbitrary environments and options refuse. Econ option values are emitted in braces; braces, brackets, backslash, percent, hash and line breaks in decoded option values refuse. A bounded corpus-slot is a distinct composition mode: one unique source marker is replaced by the canonical multiline body of a checked coarse unit. Its heading form contains source paragraph bodies with decoded text, strong and emphasis runs, named en-space intent and checked code mentions, and unchanged uses of existing native paragraph units; in the explainer an unnumbered section heading of the admitted form may precede them. A heading-only corpus slot contains one plain-titled section, subsection, part or coda with its checked level and starred state and its existing label where present; it emits the inherited sectioning command, and the shared plan and output recovery check its title, numbering and destination. Each source paragraph body begins after a blank line or, as a heading-led prose tail, after an unchanged section or subsection and its own label and optional section grade or after a generated heading marker uniquely bound to a checked native section or subsection at that source position with its own label and unchanged optional section grade; ordered leading starred handles admitted by ADR 066 may begin that tail, and the body ends before a blank line or a section or subsection. No other generated marker proves a paragraph boundary. A run-in heading or printed section grade remains outside a heading-led prose tail as the unchanged prefix of the same TeX paragraph, and the emitted body begins with that tail's prose itself. A paragraph-only slot's replaced interval contains no heading, label or mint other than a checked invisible starred handle mint or a checked visible handle mint, checking effect or layout event other than one admitted layout prefix; those around it remain outside and unchanged. A comment or a display, list, float, label or other command boundary does not by itself establish a paragraph boundary. An empty line-end comment that follows a nonspace character joins the next source line when that line begins with a nonspace character. It may also close leading or final invisible handles or a checked result opening effect at its boundary. Whole-line comments skipped by the container paragraph importer are outside the body. Word-bearing comments and other comments within the body refuse. Other continuations, nested bodies and other paragraphs with layout events require their own admission. Its result form contains one checked registered insight, remark, definition, theorem, proposition, lemma, corollary or postulate header, its actual optional grade and admitted grade gap, and ordered independently admitted paragraph children containing plain text and, where admitted under the corpus paper reference-tag clauses, paper reference-tag runs. A paper corpus slot may contain one unkeyed plain refrain whose body comes from one checked native text unit; it emits the inherited refrain without a printed handle and its screens carry a checked public anchor. An explainer corpus slot may contain one plain itemize list with ordered checked items; each item's Markdown styles pass their observed context check. Both forms require recovery of their complete body and order, and a companion quotation or unsupported child refuses. Complete source accounting, exactly-once existing inclusions, checked mint and checking-effect representations, and emission and recovery for every admitted kind are required; other kinds and unresolved children refuse. These are checks of the current native source and its generated outputs; old-to-new content correspondence and checking-effect comparison follow ADR 061, not a proof for each transfer. Recovery compares the ordered children, decoded text, style and spacing intent, identities and targets with the checked plan. Paper retains en-space intent; both screens spell it as one ASCII space. This mode does not widen any fragment body grammar. Fragment paragraph target spellings preserve decoded characters and refuse merging hyphen/em-dash runs in plain text and emphasis or text requiring braced, backslash or multiline output. Corpus-slot paragraphs preserve the same decoded characters and distinctions through their admitted run grammar. A corpus-slot code mention from \\texttt admits a nonempty ASCII letter, digit, hyphen or underscore body or the exact verbatim mention `\\RegisterVariance` of ADR 087, prints through the existing TeX and screen mention writers, and is recovered as one ordered run; any other body refuses at its source site. For paper-context paragraph tags, an unstarred @tag occurrence must have bare print output; a located result refuses except for the unchanged sec:log:andreoni-joint/J:occ occurrence expressly retained by `rec:adr:048-reference-forms`. The exception is pinned by unit bytes, marker and occurrence index and remains located. Located-print admission for new conversions requires the separately admitted @tag-located form and occurrence-level print-mode evidence. That evidence joins the occurrence's shipped identity row to its own locator row at the fragment site and applies the existing auxiliary/PDF destination check. Reference-tag branches remain plain unlinked handles on screen; print mode is checked against shipped identity and locator evidence. Paper reference tags in corpus-slot paragraphs (ftag, starred or unstarred, outside styles and mathematics) preserve their source command, star, key and order and print through the paper's existing command, with print mode checked against the inherited occurrence's own evidence; the bare-print requirement for unstarred statement-unit @tag occurrences and the @tag-located form required for their located print do not apply to them, and their planned screen handle spans are checked paper tag runs under the paper-key exception. Each occurrence joins its own shipped identity row and, when located, its own locator row, and passes the existing auxiliary and PDF destination checks; missing or ambiguous resolution or a missing, extra or misassociated evidence row refuses. ADR 073 documentary references retain these checks and the same reader form as bound paper references; generated occurrence evidence identifies them as unbound to theory objects. Their source key and confirmed printed spelling remain distinct, and they add no screen link, mint or documentary citation. A paper corpus paragraph may begin with ordered invisible starred handle mints whose keys, documentary targets and sites are checked against the unit declarations and paper identity inventory; TeX retains the commands, while Markdown and HTML retain unique empty public anchors without visible label text, and recovery checks their keys and order. Apart from checked visible corpus handles and independently resolved companion tags in their admitted prose positions, other handle mints, companion tags, tag lists or families, styled tags and tags inside mathematics refuse. Each declared fragment or corpus slot replaces exactly one unique matching marker line in its declared source; malformed, repeated, undeclared or absent markers, role disagreements and authored duplicates of a converted body refuse. Each paragraph-role child-use line in a corpus-slot artifact passes preparation's paragraph-role checks, including the checked reference-domain resolution admitted by M042 and auxiliary-key uniqueness, and an economics child-use line passes preparation's checked economics-fragment checks; the slot's paragraph bodies join the authored-duplicate check. An econ inclusion replaces its complete environment and all six authored options; any remaining authored copy or second target mint refuses. Preparation admits auxiliary handle commands only in a checked fragment body, a checked corpus result header or a checked corpus paragraph's invisible starred handle runs or a checked visible corpus handle, and refuses duplicate auxiliary keys across these owners and retained authored definitions of those keys in the declared paper sources. The final auxiliary evidence contains exactly one label definition and a matching PDF destination for each auxiliary key. Every generated artifact path is unique. Outside the separately admitted corpus-slot economics form, an econ body admits only text and one parenthetical bibliography citation; other inline forms and a second citation refuse at their source site. A corpus-slot economics box retains the inherited econ environment, all six authored options, the exact title, counter, target, referenced object, departure, footer, subsection checking audit and five-field concordance insertion; its body admits ordered text, checked local references and parenthetical or textual bibliography citation runs only for keys already admitted by the checked bibliography source. ADR 080 admits the observed economics emphasis, strong text, bare paper tag and inline w in the proof-of-work box with blank lines around the Markdown body. Other mathematics contexts require separate observation. The checked plan binds each run's command, ordered keys, printed label and destination to its source occurrence and checks the nonempty departure keys in cites as an ordered subsequence of the flattened body keys under ADR 080; TeX retains the inherited commands and Markdown and HTML emit and recover those labels and links inside the existing economics box presentation. A missing, extra, reordered or changed option, body run, checking outcome, concordance argument, printed label or destination refuses at its site. A selected target or role without an emitter refuses; Markdown quotations require the checked owner destination, and LaTeX quotations remain refused. A reference-only virtue run retains its word, paper semantic binding, paper anchor, owning occurrence and reference mode through all three renderings and recovery; its screen link resolves through the existing availability inventory. Pair evidence compares its expected word and mode with the inherited command's shipped evidence and checks the auxiliary and PDF destination. Missing, extra, reordered or changed occurrences, a wrong owner, a native first-use occurrence in the reference-only admission, or a mismatched recovered screen link or word refuse. A corpus-slot mathematical run is emitted only from its source-associated checked expression in an admitted parent context; missing context admission, styled mathematics outside the two complete operands of ADR 087 and paper tags inside mathematics refuse. Recovery retains mathematical occurrence order and the checked target spelling alongside surrounding runs. An admitted corpus equation owns its checked outer numbering events, labels and nested mathematical children; inner layout rows do not create independent counters or targets. Source-order section and equation events determine each printed number, and each declared equation target is checked against typesetter evidence, while unlabeled row stepping is exercised by native counter fixtures. Unknown events, ambiguous labels, duplicate owners and missing evidence refuse. Screen emission additionally requires the observed construct and parent-context profile. Each admitted mathematical screen profile binds the implemented structural consumer, exact emitted spelling and parent context to retained independently reviewed observation evidence; changed bytes or unobserved contexts do not inherit that acceptance. The semantic corpus paragraph route extends the paragraph run inventory with the forms admitted under M041 and M042. Recovery compares both ordered gloss sequences, nonbreaking separation, parentheses and emphasis, semantic tokens and brackets, ordered quotation and checking boundaries, spacing intent, virtue mint or link mode, citation order, handle visibility and exact external printed identity and destination. Changed or unobserved presentation refuses. Recover each result header and ordered paragraph, inclusion and equation at its checked site. Check statement number, grade and title, the epistemology reference and locator, and the footer exactly when the header carries a key. Recover each list marker, continuation and display within the checked item. Duplicate title destinations, joined siblings and changed counter families refuse. The ADR 079 observation admits the two-row granting alignment in its result and the five parent-bound inline presentations with checked recovery. Forge semantic comments at paragraph and list openings occupy a separate line. An appendix block admits only the numbered \\boxed{x} display under ADR 079 and the numbered appendix cosine display under ADR 082. A bare cosine fraction remains refused. Math adjacency checks cross both edges of a single-math prose quotation. All other unobserved mathematical parents refuse. The shared result plan checks visible grant keys in colon spelling and the explanation through both screen recoveries. Both screens check strong result headers except for Insight and Remark. Direct result paragraphs check each visible handle against a distinct declaration. Statement paragraphs can refer to an existing roster word. A layout prefix belongs to one paragraph and emits only in print. An explanation contributes one parenthesis pair to recovery and contributes no mathematical text. ADR 082 admits only the observed converter alignment under its explained grant, the appendix cosine display and the result paragraph norm with or without the trailing positive comparison. These reduced fixture profiles exclude the full part C alignment, trailing definition condition and appendix prose parents. ADR 085 compares ordered checking effects and paragraph layout in TeX recovery. A prefix can follow invisible handles. Adjacent mixed displays preserve paragraph continuation. ADR 088 admits the observed top-level, eight result-kind, series, four-column granting and qualified appendix displays with exact row, tag, target and annotation recovery. Forge projects checked named operators to upright spelling in both math envelopes and doubles the hash escape only in displays. Recovery preserves authored upright text and operator identity. Under ADR 086, an HTML-admitted table withheld in selected Markdown records a markdown-table gap and blocks release under M065. Recovery export checks each target independently. Corpus inline mathematics in an admitted parent preserves checked expression order, style boundaries and the observed presentation tree with its exact source annotation.",
        scope: "Every selected document target, its declared fragment and bounded corpus source slots, including heading-only slots, and generated notation and addressing support, and every paper pair build. Plain unkeyed paper refrains and plain explainer itemize slots are included. Corpus-slot mathematical runs are included only in independently admitted parent contexts. This includes structured corpus equations, their row numbering, nested layouts and equation references. This includes the independently admitted HTML and Forge mathematical construct and context profiles recorded under ADR 068. Includes every semantic run, argument and external reference occurrence. Includes explained grant openings and bounded mathematical quotation contexts under ADR 082. ADR 086 checks the native table body and each admitted screen independently. HTML preserves headerless rows and two-column groups. Forge requires an authored column head and single-column cells. Markdown substitutes one bounded passage notice per withheld table. Includes the observed corpus display parents and Forge operator spellings under ADR 088. Includes the corpus inline and list contexts of ADR 087.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M056,
        statement: "Every generated LaTeX document and every derived notation sweep case except readout and generated inherited definitions whose expanded template invokes calligraphic or blackboard mathematics-alphabet primitives absent from the native sweep preamble pass the pinned native document context with checked dependency integrity. Inherited paper commands retain checked source comparison and their screen forms retain the strict KaTeX sweep. Admitted generated inherited native cases retain their compared quantity and metric checking interfaces; pure visual temporary cases do not substitute for those native checks.",
        scope: "Prepared LaTeX documents, their actual preamble and support files, including the compared inherited support files, and every derived notation sweep case except readout and generated inherited definitions whose expanded template invokes calligraphic or blackboard mathematics-alphabet primitives absent from the native sweep preamble. This includes admitted generated inherited invocations and their checked native fixtures, subject to these closed exclusions.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M057,
        statement: "Document generation and check share one preparation and writer, and the complete generated document and support inventory equals its regenerated bytes. That inventory includes generated/notation-status.json and generated/native-paper-support.tex.",
        scope: "Generated Markdown, LaTeX and HTML documents, notation.tex, notation-status.json, native-paper-support.tex and addressing.tex.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M058,
        statement: "Every display has one existing unit owner, exactly one admitted body per target and required language, every body occurrence resolves under that unit's checked context, and a display unit occurs only as a skeleton leaf. For an uncaptioned corpus table check ordered head and body geometry, including the width of each group at the owning block index (ADR 086).",
        scope: "All display companion records and every cell or figure-label occurrence. Includes checked uncaptioned corpus grids in TeX and their admitted screens under ADR 086.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M059,
        statement: "Within each display, addressed tag sets and cited label sets are separately equal across all target and language bodies, retaining every occurrence independently of order and multiplicity. For an uncaptioned corpus table compare ordered physical rows, header roles, spans and text against source and draft and recover each admitted target independently under ADR 086.",
        scope: "All display bodies after complete body reference resolution. Includes checked uncaptioned corpus grids in TeX and their admitted screens under ADR 086.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M060,
        statement: "Documentary handles have immutable bindings to uniquely minted non-theory labels; their ordered provenance ledger admits each handle once and permits only terminal retirement; label-shaped documentary handles are refused and each documentary label has at most one live handle throughout replay; retained target and authority mints resolve, derived live and retired stores partition all admitted documentary handles, and resolution returns the bound documentary label only for a live exact handle. Target labels use the unit-label grammar or an exact paper-origin target evidenced by the paper's label-mint inventory or a checked native unit documentary-targets entry; both paper origins remain outside strict-unit scope, and authority labels always use the unit-label grammar.",
        scope: "The complete documentary tag registry, its joint-mint binding context and common-resolver documentary branch, including unused and retired handles.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M061,
        statement: "Retained audit bytes bind the exact current projection, audit/codec contract revision and linked engine source revision, and no retained assertion is accepted before complete gated re-derivation and byte equality.",
        scope: "Strict retained-report admission, provenance, bounds, canonical equality and every retained evidence context supplied to a consumer.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M062,
        statement: "Report generation and check use one canonical writer; a release claiming retained audit evidence requires a stable reread accepted report and matching generated artifacts.",
        scope: "Retained-report file lifecycle, committed report byte gate and release-retention consumer.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M063,
        statement: "Paper-scoped tag pairs are checked for uniqueness, grammar, exact source coverage and collision with both permanent registries; a changed row surfaces through the byte-input receipt and PDF byte gate. Confirmed admissions preserve immutable bindings and name their confirmation records. Aliases resolve to paper spellings and retain their own origin and their target's declaration origins; exact and case-insensitive reserved-name collisions and overlapping candidate ownership refuse. Each paper target-evidence row names a unique key and an existing declared source file containing that whole key; its file origin joins native and Markdown mint evidence without duplicate ownership and without entering strict-unit scope. A checked native unit documentary-targets declaration is a distinct paper-mint origin in that joint evidence, checked for uniqueness before strict-unit filtering and excluded from strict-unit scope. An econ target selector places one such origin through its generated environment label option; it is not an extra label-mint inventory row. Native paper resolution consumes the same Python-checked bindings, departure roster, native-target evidence and pinned derived bibliography bytes through a strict, bounded hand-off with complete input digests and retained source evidence; malformed hand-offs, checker failures and changed inputs refuse. Check-only inputs invalidate document checking without becoming PDF byte inputs. The checked bridge also derives the virtue roster from the inherited manifest's class and slug declarations and its existing paper bindings. For a registered corpus result header it additionally derives the title from the same captured manifest's heading property, requiring a canonical tag, its reverse binding and exactly one heading; a missing or conflicting declaration refuses. Unknown roster words and conflicting class, slug or binding declarations refuse.",
        scope: "The paper's tag lookup with paper spellings, admissions, aliases and a provisional list, source declarations, permanent registries and reserved histories, and its checked departure, native-target and derived-bibliography and virtue-roster hand-off; consumed by paper preparation, documentary admission and native paper unit admission, label integration, welding, document assembly and recovery.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M064,
        statement: "Every rendered object identity resolves through an admitted, paper-scoped or explicit provisional binding to a two-part spelling; missing bindings refuse every build, and provisional bindings refuse release. A virtue occurrence prints its checked roster word rather than its tag spelling; its shipped command mode and destination are compared with the shared plan, with exactly one shipped paper first-use row and one auxiliary definition per roster word and no companion mint. Virtue rows remain separate from printed-tag ink coverage.",
        scope: "Expanded paper identity output, shipped occurrence ledgers and rendered-text leak checking; enforced by reader-hooks.tex, tools/paper/identities.py and tools/paper/ledger.py through the support-required paper gate. Number-only and family locators do not mint identities.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M065,
        statement: "Paper release requires no provisional printed identity, no unavailable screen destination or content gap, no HTML block gap, acceptance matching all nineteen final self-description passages, and an equal PDF pair and input receipt.",
        scope: "The paper check --release consumer conjoins existing identity, screen-destination and content-gap, HTML block gap, acceptance and byte checks and names the failing part in one release refusal. The nineteen final passage acceptances are required at release, not for development production during native conversion. Page acceptance and publication permission remain separate.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M066,
        statement: "Open-question states, concerns and reference kinds are closed sets; a settled, succeeded or withdrawn record cannot be constructed without its settlement references and answer, its successors, or its reason; admitted records are immutable, so no operation reopens a closed record.",
        scope: "Every admitted open-question value.",
        state: RuleState::Structural,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M067,
        statement: "The open-question store is one strict TOML document of schema 1, at most 1 MiB and 4096 records, whose records carry exactly the fields their state requires, with no empty optional list and no repeated list entry; labels have kind open and are unique and in label order; titles, questions, settling criteria, answers and withdrawal reasons are nonblank single-line sentences without backtick or vertical bar, a title has no terminal punctuation, a question ends with a question mark and every other text with a full stop; titles are unique and questions are unique after whitespace normalization.",
        scope: "registry/open-questions.toml, every record in every state.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M068,
        statement: "Labels of kind open are minted only by the open-question store: no Rust identity, Markdown mint, unit metadata, paper label-mint key or paper tag target uses the kind, and no store label has a second mint in the joint inventory; store labels do not yet enter any citation domain.",
        scope: "The joint label domain extended by the open-question store, and the paper's label-mint keys and tag targets.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M069,
        statement: "Every typed reference resolves in its own domain: node among permanent graph identities, rule in the register, unit in the admitted unit corpus, record among Markdown mints, paper among the paper's tag targets and label-mint keys, file as an existing regular repository file reached without symlink or parent step, open in the store; about is nonempty, blocks names no open record, and no record refers to itself.",
        scope: "The about, blocks, rests-on, settled-by and succeeded-by references of every record.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M070,
        statement: "Rests-on and succeeded-by are acyclic over the store; an open record rests only on open records; a settlement names only node, rule, unit, record or paper references; a succession names only open records or graph nodes.",
        scope: "The whole open-question store.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M071,
        statement: "Register generation and check share one writer; generated/open-questions.md equals its regenerated bytes, its counts are generated from the store, and it contains no Markdown mint span and no parenthesised label span.",
        scope: "The generated open-question register and its shared generate and check path.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M072,
        statement: "At the complete-graph boundary, the paper's debts table is generated from the open-question store: one row per record the paper cites, its state rendered from the record, and no authored row. Before that boundary, its complete-document rendering derives from one checked structured native table preserving the source-compared reader content; this does not discharge the graph-derived generation obligation.",
        scope: "The paper's debts table and its generator.",
        state: RuleState::DeferredCompleteGraph,
        deferred_reason: Some(
            "Graph-derived debts rows await the complete-graph boundary under ADR 030; complete-document conversion preserves the source-compared debts body as one structured native table under ADR 053.",
        ),
    },
    RuleSpec {
        number: RuleId::M073,
        statement: "No Rust theory identity, Markdown mint, unit metadata, paper label-mint key, paper tag target or documentary admission target uses label kind read or audit; those kinds are kept for reading declarations and derived audit identities.",
        scope: "The joint mint inventory, the paper's label-mint keys and tag targets, and the label field of documentary admission events.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M074,
        statement: "Constructed reading names satisfy the semantic-label grammar with the reserved reading kind; identifiers and names are unique, specifications match their fixed declarations, and each quotation names an allocated owning occurrence in another reading.",
        scope: "Every constructed reading declaration.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    // M077 is retired. Native conversion retention and final acceptance are governed by ADR 061; the former selected-occurrence and complete-stream conversion proof is not required.
    RuleSpec {
        number: RuleId::M078,
        statement: "Each inherited source declaration has the admitted signature, decoded visual body and complete dependency closure, with named quantity, metric and registered-variance interfaces unchanged. A source/expression pairing is reviewed individually or established by an admitted closed declaration decoder. Each inherited definition is compared at its effective declaration in the captured load order, with its complete source and dependency closure and every intervening definition, removal and redeclaration in a recognised definition form accounted for. A typed-tooling redeclaration is compared as an explicitly admitted source case, including its checking calls, or refuses; an earlier body alone cannot satisfy the comparison. Registered-variance declaration sites for each inherited name across that effective closure equal its recorded count. For admitted quantity declarations and the seven compared metric or variance wrappers, extracted visual bodies are checked separately from the complete ordered source checking interface. Every admitted optional or postfix lowering remains paired with its complete effective source declaration. ADR 082 compares the posted converter projection and binds grant and quotation effects to checked corpus operands before visual expansion.",
        scope: "The three named source files and the explicitly admitted typed-tooling/predecessor inputs that determine an inherited name's effective declaration, bytes, signature, dependencies and checking interface. A dynamic-target definition site in a recognised form other than the admitted template, a quantity-store operation outside the admitted typed-tooling sites, and a changed sequence of recognised load commands refuse. The admitted generated selection uses the captured symbols, historical symbols, macro, typed-tooling and register load sequence; generated declaration templates remain the only admitted dynamic-target cases. Includes ordered grant membership, the checking projection and scoped mathematical operands under ADR 082.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    RuleSpec {
        number: RuleId::M079,
        statement: "Each top-level excerpt occurrence is declared once in the one source scope record that names its paper source, with its document, unit and role; a second record for one source, a source outside the closed source list, an unknown document or role, or a repeated occurrence refuses, and the source holds exactly one marker line for each top-level recorded unit (M055). A corpus-slot occurrence owns ordered checked children; an existing native child use appears exactly once there, has no separate source marker within the replaced interval and must not also be declared as an independent top-level occurrence. A child use counts as an occurrence for the repeated-occurrence refusal. The econ role requires matching checked unit metadata and derives its owning skeleton position and inclusion from that same source scope record; no separate authored use or position is admitted. Excerpt skeleton uses are ordered by the closed source list (documents/paper-build/sources.tsv) and then by marker line, with corpus children in their checked order; document generation writes the two excerpt skeletons, and document checking refuses a committed excerpt skeleton whose uses differ before skeleton admission. Excerpt declarations remain authored and must equal the fixed excerpt template's required languages, targets and paper context, including its explicitly admitted corpus-slot mode. Document generation emits one inclusion list containing physical source slots only, checked byte for byte with the other generated documents; paper preparation consumes only that list and refuses a malformed row. A corpus-slot row has the distinct corpus-slot role and replaces one unique marker with the canonical body of its checked coarse unit; current source accounting, child order and exactly-once existing inclusions are checked during generation. Parent-to-candidate interval and inclusion-row correspondence is not a retention requirement under ADR 061. In the admitted corpus mode a result container and its children occupy one checked ordered slot; its header mint, checking boundaries and child uses are checked without admitting it as a paragraph fragment. A nested equation child belongs to exactly one ordered corpus parent and contributes no separate physical inclusion or repeated counter, target or checking event. Child export retains that ownership and the surrounding source order; an unsupported sibling prevents admission of the containing conversion. Each nested paragraph use counts once across the slot and excludes a separate source marker or declaration. Statement and epistemology children use this same paragraph ownership check. A statement equation belongs to its direct child site. Lists preserve item order, independent series counter families, item title and mint sites, and the complete item and child address of each paragraph or display. Appendix blocks retain the key, title and ordered body at the source command, including the first display when present. A gateway ends at the title. Formal notes retain the observed paragraph layout and companion language. The companion note admits ptg, starred ptg, papercref, psee and starred papertitlecref under ADR 080 with the ordered paper-reference evidence of M042. Nested granting displays retain their result owner under M055. Direct refrains require a blank label and their own document mode. Corpus economics uses one checked body with source-ordered references and citation groups. An uncaptioned table owns one ordered slot position including its head and grouped cells under ADR 086. Container children retain their paragraph prefixes, and the result owns its ordered checking effects.",
        scope: "Source scope records, excerpt document declarations and skeletons, bounded corpus-slot child correspondence, and checked paper inclusions. This includes nested mathematical child ownership and physical inclusion of corpus equations.",
        state: RuleState::Enforced,
        deferred_reason: None,
    },
    // M082 is retired. Native conversion retention and final acceptance are governed by ADR 061; the former assigned-plain-scope eligibility is not required.
    // M083 is retired. Native conversion retention and final acceptance are governed by ADR 061; the former complete plain-conversion gate is not required.
];

/// Original draft positions, retained separately from semantic sorting.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DraftLocation {
    Node(usize),
    Edge(usize),
    Slice(usize),
    Coverage,
    Binding(usize),
    Budget(usize),
    Capability(usize),
    Verdict(usize),
    Provenance,
    Cycle {
        relation: RelationKind,
        edges: Vec<usize>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub stage: AdmissionStage,
    pub rule: RuleId,
    /// Edge-scoped IDs retain source/target order; other IDs use semantic order,
    /// except cycles which retain their concrete traversal path order.
    pub ids: Vec<NodeId>,
    pub edge: Option<Edge>,
    pub location: DraftLocation,
    pub explanation: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationErrors {
    diagnostics: Vec<Diagnostic>,
}
impl ValidationErrors {
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
impl fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for diagnostic in &self.diagnostics {
            writeln!(
                f,
                "{:?} at {:?}: {}",
                diagnostic.rule, diagnostic.location, diagnostic.explanation
            )?;
        }
        Ok(())
    }
}
impl Error for ValidationErrors {}

fn report(
    diagnostics: &mut Vec<Diagnostic>,
    rule: RuleId,
    ids: Vec<NodeId>,
    edge: Option<Edge>,
    location: DraftLocation,
    explanation: String,
) {
    diagnostics.push(Diagnostic {
        stage: AdmissionStage::GraphAdmission,
        rule,
        ids,
        edge,
        location,
        explanation,
    });
}

/// Validate in dependency stages without inventing kinds for missing endpoints.
/// Node admission precedes resolution; endpoint contracts, tuple/self checks and
/// slice shape precede symmetry, cycles and eligibility. M021 depends on M008:
/// an invalid endpoint suppresses symmetry for that edge. Independent defects
/// accumulate; all diagnostics sort by rule, semantic tuple/identity, location.
///
/// # Errors
/// Returns deterministic diagnostics for every reached enforced-rule refusal.
pub fn validate(draft: ManifestDraft) -> Result<ValidatedManifest, ValidationErrors> {
    let mut diagnostics = Vec::new();
    let nodes = check_nodes(&draft, &mut diagnostics);
    let edges = check_edges(&draft, &nodes, &mut diagnostics);
    check_coverage(&draft, &nodes, &mut diagnostics);
    check_relations(&edges, &mut diagnostics);
    for (index, node) in draft.nodes.iter().enumerate() {
        if nodes.get(&node.id) == Some(&Some(NodeKind::Claim))
            && let NodePayload::Claim {
                audit: ClaimAudit::Awaiting(Awaiting::Capability(id)),
                ..
            } = node.payload
            && adapter_implemented(id, ENGINE_PIN)
        {
            report(
                &mut diagnostics,
                RuleId::M024,
                vec![node.id],
                None,
                DraftLocation::Capability(index),
                "cannot await an implemented adapter".into(),
            );
        }
    }
    diagnostics.sort_by(|a, b| {
        (a.rule, a.edge, &a.ids, &a.location, &a.explanation).cmp(&(
            b.rule,
            b.edge,
            &b.ids,
            &b.location,
            &b.explanation,
        ))
    });
    if diagnostics.is_empty() {
        Ok(ValidatedManifest::from_checked(draft))
    } else {
        Err(ValidationErrors { diagnostics })
    }
}

// None retains presence while withholding a kind when node admission failed.
fn check_nodes(
    draft: &ManifestDraft,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeMap<NodeId, Option<NodeKind>> {
    let mut counts = BTreeMap::new();
    for node in &draft.nodes {
        *counts.entry(node.id).or_insert(0_usize) += 1;
    }
    let mut nodes = BTreeMap::new();
    for (index, node) in draft.nodes.iter().enumerate() {
        let mut valid = true;
        for (failed, reason) in [
            (counts[&node.id] != 1, "identity occurs more than once"),
            (
                node.id.expected_kind() != node.payload.kind(),
                "payload kind disagrees with identity",
            ),
            (
                node.payload.description().trim().is_empty(),
                "description is blank",
            ),
        ] {
            if failed {
                valid = false;
                report(
                    diagnostics,
                    RuleId::M006,
                    vec![node.id],
                    None,
                    DraftLocation::Node(index),
                    format!("{}: {reason}", node.id.semantic_name()),
                );
            }
        }
        nodes.insert(node.id, valid.then_some(node.payload.kind()));
    }
    nodes
}

fn check_edges(
    draft: &ManifestDraft,
    nodes: &BTreeMap<NodeId, Option<NodeKind>>,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeMap<Edge, usize> {
    let mut counts = BTreeMap::new();
    for edge in &draft.edges {
        *counts.entry(*edge).or_insert(0_usize) += 1;
    }
    let mut admitted = BTreeMap::new();
    for (index, edge) in draft.edges.iter().enumerate() {
        let location = DraftLocation::Edge(index);
        let mut missing: Vec<_> = [edge.source, edge.target]
            .into_iter()
            .filter(|id| !nodes.contains_key(id))
            .collect();
        missing.sort();
        missing.dedup();
        for id in missing {
            report(
                diagnostics,
                RuleId::M007,
                vec![id],
                Some(*edge),
                location.clone(),
                format!("endpoint {} is absent", id.semantic_name()),
            );
        }
        let self_refused = edge.source == edge.target && !edge.relation.contract().allow_self;
        for (failed, reason) in [
            (counts[edge] != 1, "duplicate edge tuple"),
            (self_refused, "self edge is forbidden"),
        ] {
            if failed {
                report(
                    diagnostics,
                    RuleId::M009,
                    vec![edge.source, edge.target],
                    Some(*edge),
                    location.clone(),
                    reason.into(),
                );
            }
        }
        if let (Some(Some(source)), Some(Some(target))) =
            (nodes.get(&edge.source), nodes.get(&edge.target))
        {
            if !edge
                .relation
                .contract()
                .endpoints
                .contains(&(*source, *target))
            {
                report(
                    diagnostics,
                    RuleId::M008,
                    vec![edge.source, edge.target],
                    Some(*edge),
                    location,
                    format!(
                        "{} does not admit {source:?} -> {target:?}",
                        edge.relation.name()
                    ),
                );
            } else if !self_refused {
                // Multiplicity is already refused; a unique semantic projection
                // still permits independent symmetry and cycle checks.
                admitted.entry(*edge).or_insert(index);
            }
        }
    }
    admitted
}

fn check_coverage(
    draft: &ManifestDraft,
    nodes: &BTreeMap<NodeId, Option<NodeKind>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut counts = BTreeMap::new();
    for id in &draft.coverage.slice {
        *counts.entry(*id).or_insert(0_usize) += 1;
    }
    for (index, id) in draft.coverage.slice.iter().enumerate() {
        let location = DraftLocation::Slice(index);
        let Some(kind) = nodes.get(id) else {
            report(
                diagnostics,
                RuleId::M007,
                vec![*id],
                None,
                location,
                format!("slice member {} is absent", id.semantic_name()),
            );
            continue;
        };
        let Some(kind) = kind else {
            continue;
        };
        if counts[id] != 1 || *kind != NodeKind::Claim {
            report(
                diagnostics,
                RuleId::M013,
                vec![*id],
                None,
                location,
                format!("{} must occur once and be a claim", id.semantic_name()),
            );
        } else if draft.nodes.iter().any(|n| {
            n.id == *id
                && matches!(
                    n.payload,
                    NodePayload::Claim {
                        audit: ClaimAudit::Awaiting(_),
                        ..
                    }
                )
        }) {
            report(
                diagnostics,
                RuleId::M014,
                vec![*id],
                None,
                location,
                format!(
                    "{} awaits AuditBinding and is not audit-eligible",
                    id.semantic_name()
                ),
            );
        }
    }
    if draft.coverage.closed_world.audit
        && draft.nodes.iter().any(|n| {
            nodes.get(&n.id) == Some(&Some(NodeKind::Claim))
                && matches!(
                    n.payload,
                    NodePayload::Claim {
                        audit: ClaimAudit::Awaiting(_),
                        ..
                    }
                )
        })
    {
        report(
            diagnostics,
            RuleId::M015,
            vec![],
            None,
            DraftLocation::Coverage,
            "audit closure requires every present claim Bound".into(),
        );
    }
}

fn check_relations(edges: &BTreeMap<Edge, usize>, diagnostics: &mut Vec<Diagnostic>) {
    for (edge, index) in edges {
        if edge.relation.contract().symmetric && !edges.contains_key(&edge.reverse()) {
            report(
                diagnostics,
                RuleId::M021,
                vec![edge.source, edge.target],
                Some(*edge),
                DraftLocation::Edge(*index),
                format!(
                    "missing reverse {}: {} -> {} with {:?}",
                    edge.relation.name(),
                    edge.target.semantic_name(),
                    edge.source.semantic_name(),
                    edge.guard
                ),
            );
        }
    }
    for relation in RelationKind::ALL {
        if !relation.contract().acyclic {
            continue;
        }
        let mut adjacency: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
        for edge in edges.keys().filter(|edge| edge.relation == relation) {
            adjacency
                .entry(edge.source)
                .or_default()
                .insert(edge.target);
        }
        // Search roots in semantic order. The first successful root is the
        // smallest member of any concrete cycle; successor order is also fixed.
        for start in adjacency.keys() {
            let mut path = vec![*start];
            if cycle_from(*start, *start, &adjacency, &mut path) {
                let positions = path
                    .windows(2)
                    .filter_map(|pair| {
                        edges
                            .iter()
                            .find(|(edge, _)| {
                                edge.relation == relation
                                    && edge.source == pair[0]
                                    && edge.target == pair[1]
                            })
                            .map(|(_, index)| *index)
                    })
                    .collect();
                let names: Vec<_> = path.iter().map(|id| id.semantic_name()).collect();
                report(
                    diagnostics,
                    RuleId::M010,
                    path,
                    None,
                    DraftLocation::Cycle {
                        relation,
                        edges: positions,
                    },
                    format!("{} cycle: {}", relation.name(), names.join(" -> ")),
                );
                break;
            }
        }
    }
}

fn cycle_from(
    start: NodeId,
    current: NodeId,
    adjacency: &BTreeMap<NodeId, BTreeSet<NodeId>>,
    path: &mut Vec<NodeId>,
) -> bool {
    if let Some(successors) = adjacency.get(&current) {
        for next in successors {
            if *next == start {
                path.push(start);
                return true;
            }
            if !path.contains(next) {
                path.push(*next);
                if cycle_from(start, *next, adjacency, path) {
                    return true;
                }
                path.pop();
            }
        }
    }
    false
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdmissionStage {
    GraphAdmission,
    RegistryAdmission,
    ReportConsumption,
}
