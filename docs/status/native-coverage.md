# Native document coverage

[ADR 030](../adr/030-native-renderings-complete-graph-native-model.md) requires every paper and explainer passage to come from one native source for PDF, Markdown and HTML, and every rendered table to have a native body in each medium by release 0.6.0; a missing-content placeholder does not meet that boundary.

The identities below name measured file bytes, independent of the commit that contains them.

The 11 paper body files selected by `main.tex` and the explainer body are counted with each checked inclusion marker replaced by its generated fragment. Native means content from those inclusions; the remaining body TeX is authored. The paper's derived index and bibliography sections are counted as objects, but their entries are outside the body-word denominator.

## Classes

Each member is an occurrence of its class. Inline forms and objects may be nested, so class rows do not sum to a document block count. Native route names whether a checked route carries none, a subset, or all member forms; native counts measure inclusions in the body sources.

| Class | Paper native / members | Explainer native / members | All native / members | Native route | Basis |
|---|---:|---:|---:|---|---|
| inline mathematics | 1 / 1031 | 2 / 6 | 3 / 1037 | subset | Compared inherited symbols and observed HTML expressions cover selected contexts; `dec:notation:compared-inherited-native-support`, `rec:adr:042-html-mathematics`. |
| tag or handle references | 44 / 651 | 0 / 138 | 44 / 789 | subset | Checked paper tag runs, visible handles and leading invisible corpus handles cover selected targets; `dec:documents:paper-tagged-paragraphs`, `rec:adr:048-reference-forms`, `dec:documents:invisible-corpus-handles`. |
| paragraphs | 64 / 238 | 67 / 76 | 131 / 314 | subset | Tagged paragraph units and bounded corpus slots; `dec:documents:paper-tagged-paragraphs`, `dec:documents:bounded-corpus-slot`, `dec:documents:source-bounded-paragraph-slots`. |
| displayed equations | 0 / 141 | 1 / 1 | 1 / 142 | subset | The explainer's admitted equation unit covers one display form; M055 and `dec:documents:markdown-display-spacing`. |
| cross-references | 3 / 117 | 0 / 13 | 3 / 130 | subset | Checked see and corpus heading references and visible handles cover selected targets; `rec:adr:048-reference-forms`, `dec:documents:corpus-reference-runs`. |
| bibliography citations | 5 / 74 | 0 / 0 | 5 / 74 | subset | Verified parenthetical and corpus-economics textual citations in native paragraphs and economics boxes; `dec:documents:paper-tagged-paragraphs`, `dec:documents:native-econ`, `dec:documents:corpus-economics-boxes`. |
| result box: definition | 1 / 42 | 0 / 0 | 1 / 42 | subset | A checked result-form slot carries a registered definition header, its actual optional grade and admitted gap, and one plain paragraph child; `dec:documents:checked-result-containers`. |
| tables | 0 / 32 | 0 / 3 | 0 / 35 | subset | A native display table exists outside the body inclusions; M055. |
| result box: econ | 3 / 34 | 0 / 0 | 3 / 34 | subset | Direct text with one parenthetical citation, or one corpus-slot box with ordered text and admitted parenthetical or textual citations; `dec:documents:native-econ`, `dec:documents:corpus-economics-boxes`. |
| result box: theorem | 0 / 30 | 0 / 0 | 0 / 30 | none | No native theorem box is admitted. |
| result box: statement | 0 / 12 | 0 / 8 | 0 / 20 | none | No native statement box is admitted. |
| refrains or quoted refrains | 8 / 17 | 3 / 12 | 11 / 29 | subset | Selected plain refrain units have a native route; M055. |
| result box: proposition | 0 / 17 | 0 / 0 | 0 / 17 | none | No native proposition box is admitted. |
| list items | 0 / 15 | 6 / 6 | 6 / 21 | subset | Checked plain itemize blocks have a native route; M055. |
| formal notes | 0 / 0 | 0 / 12 | 0 / 12 | none | No native formal-note block is admitted. |
| result box: corollary | 0 / 10 | 0 / 0 | 0 / 10 | none | No native corollary box is admitted. |
| result box: remark | 3 / 10 | 0 / 0 | 3 / 10 | subset | A checked result-form slot carries a registered remark header, its actual optional grade and admitted gap, and one plain paragraph child; `dec:documents:checked-result-containers`. |
| headings | 144 / 149 | 14 / 14 | 158 / 163 | subset | Plain-titled heading-only corpus slots and unnumbered explainer section headings; `dec:documents:native-heading-forms`, `dec:documents:bounded-corpus-slot`. |
| lists | 0 / 4 | 2 / 2 | 2 / 6 | subset | Checked plain itemize blocks have a native route; M055. |
| result box: insight | 6 / 9 | 0 / 0 | 6 / 9 | subset | A checked result-form slot carries a registered insight header, its actual optional grade and admitted gap, and one plain paragraph child; `dec:documents:checked-result-containers`. |
| result box: lemma | 0 / 3 | 0 / 0 | 0 / 3 | none | No native lemma box is admitted. |
| result box: postulate | 0 / 3 | 0 / 0 | 0 / 3 | none | No native postulate box is admitted. |
| abstracts | 0 / 1 | 0 / 1 | 0 / 2 | none | No native abstract body is admitted. |
| contents | 0 / 1 | 0 / 1 | 0 / 2 | none | The TeX contents remains inherited. |
| bibliography section | 0 / 1 | 0 / 0 | 0 / 1 | none | The paper back matter is inherited; screen entries alone do not provide all three renderings. |
| granting notes | 0 / 1 | 0 / 0 | 0 / 1 | none | No native granting block is admitted. |
| result box: epist | 0 / 1 | 0 / 0 | 0 / 1 | none | No native epistemology box is admitted. |
| tag index section | 0 / 1 | 0 / 0 | 0 / 1 | none | The paper index remains a derived back-matter view. |
| figures | 0 / 0 | 0 / 0 | 0 / 0 | none | No native figure block is admitted. |
| footnotes | 0 / 0 | 0 / 0 | 0 / 0 | none | No native footnote block is admitted. |

## Paragraph forms

A paragraph is a lexical prose run outside boxes, notes, refrains, lists, tables, abstracts and displays. Forms overlap within a paragraph. A lexical one-symbol mathematics form is not a claim of mathematical simplicity. Title and setup text can still appear as structural artefacts. The corpus-slot run column describes only the bounded importer route, not other native paragraph units.

| Form | Paper members | Explainer members | All members | Corpus-slot run (`dec:documents:bounded-corpus-slot`) | Basis |
|---|---:|---:|---:|---|---|
| TeX quotes/dashes | 136 | 56 | 192 | yes | The importer decodes these source spellings into text. |
| paper tag | 122 | 0 | 122 | yes | Checked corpus paper tag runs preserve command, key, print mode and screen spelling under ADR 060 and M055. The form count is an upper bound because this census does not inspect style nesting; admission refuses a styled \ftag. |
| heading lead-in/context | 111 | 0 | 111 | not yet | The slot does not compose an arbitrary lead-in. |
| math: one symbol | 100 | 4 | 104 | not yet | The slot has no mathematics run. |
| emphasis | 68 | 35 | 103 | yes | The slot carries emph style runs. |
| math: compound | 89 | 1 | 90 | not yet | The slot has no mathematics run. |
| strong | 23 | 19 | 42 | yes | The slot carries textbf style runs. |
| other reference | 37 | 3 | 40 | not yet | Checked `\see` and `\zcref` runs cover heading and registered result targets under `dec:documents:corpus-reference-runs` and ADR 072; other target kinds and `\papertitlecref` remain refused. |
| prose macro | 21 | 19 | 40 | not yet | The slot has no prose-expanding macro run. |
| display adjacency | 39 | 0 | 39 | not yet | The slot does not compose an adjacent display. |
| tag/handle | 19 | 1 | 20 | not yet | Companion tags, tag lists and other handle forms remain outside the checked paper tag run. |
| plain prose only | 4 | 12 | 16 | yes | The slot carries text runs. |
| layout hook | 13 | 1 | 14 | not yet | The slot does not carry paragraph layout hooks. |
| en-space | 0 | 6 | 6 | yes | The slot carries the named en-space intent. |
| other spacing | 5 | 1 | 6 | not yet | The slot admits only named en-space intent. |
| citation | 4 | 0 | 4 | not yet | Citation is not a corpus-slot run. |
| other command | 2 | 1 | 3 | not yet | The closed importer refuses unclassified commands. |
| structural artefact | 2 | 1 | 3 | not yet | A counted run may be structural text rather than a prose paragraph. |
| code mention | 2 | 0 | 2 | not yet | Bounded `\texttt` words have a checked mention run under `rec:adr:063-inline-prose-forms`; this lexical form also counts opaque code, which the slot refuses. |
| other style | 1 | 1 | 2 | not yet | The slot admits emph and textbf styles only. |
| title typography | 1 | 1 | 2 | not yet | The slot has no title-typography run. |
| escaped punctuation | 0 | 0 | 0 | yes | The importer decodes these escaped source characters. |
| external link | 0 | 0 | 0 | not yet | The slot has no link run. |
| footnote | 0 | 0 | 0 | not yet | The slot has no footnote run. |
| list adjacency | 0 | 0 | 0 | not yet | The slot does not compose an adjacent list. |
| note/refrain adjacency | 0 | 0 | 0 | not yet | The slot does not compose an adjacent note or refrain. |
| note/refrain wrapper | 0 | 0 | 0 | not yet | The slot has no note or refrain child. |

## Explainer capability unlocks

A capability unlock counts an authored explainer paragraph whose only missing detected capability is that row. The two mathematics forms share one mathematics-run capability. This lexical screen does not prove importer admission or transfer of the surrounding source.

| Missing capability | Authored paragraphs opened |
|---|---:|
| other reference | 2 |
| prose macro | 1 |

| Document | Paragraph members | Native | Using only admitted forms | Authored using only admitted forms |
|---|---:|---:|---:|---:|
| paper | 238 | 64 | 23 | 2 |
| explainer | 76 | 67 | 51 | 0 |
| all | 314 | 131 | 74 | 2 |

Of the 0 authored explainer paragraphs using only admitted forms, 0 lie wholly within admissible intervals from the [importer's dry run](../adr/053-whole-corpus-import.md). This retained snapshot lists explainer intervals; the importer source report enumerates all 12 body files.

## Importer blocks and refusals

The importer owns block splitting and diagnostic refusal counts. Its counts below differ from the lexical paragraph and word measures above; neither measure substitutes for the other.

| Kind | Fully decoded | Refused |
|---|---:|---:|
| abstract | 0 | 2 |
| appendix-event | 7 | 2 |
| display | 0 | 22 |
| economics-box | 0 | 31 |
| epistemology-box | 1 | 0 |
| existing-native-inclusion | 301 | 0 |
| formal-note | 12 | 0 |
| heading | 1 | 2 |
| list | 3 | 1 |
| paragraph | 167 | 15 |
| refrain | 18 | 0 |
| refusal | 0 | 8 |
| statement-box | 20 | 0 |
| table | 0 | 33 |
| theorem-container | 23 | 91 |

| First refusal kind | Outer blocks |
|---|---:|
| `unsupported environment table` | 33 |
| `unsupported environment econ` | 31 |
| `unsupported environment center` | 6 |
| `unsupported command \\addcontentsline` | 3 |
| `unsupported command \\auditnote` | 3 |
| `unsupported result child` | 3 |
| `unsupported command \\texorpdfstring` | 2 |
| `unsupported environment abstract` | 2 |
| `unsupported environment xltabular` | 2 |
| `empty appendix body` | 1 |
| `styled mathematics` | 1 |
| `unsupported command \\GenerateBranchLedger` | 1 |
| `unsupported command \\GenerateConcordanceE` | 1 |
| `unsupported command \\GenerateEquivalences` | 1 |
| `unsupported command \\GenerateEvidence` | 1 |
| `unsupported command \\GenerateLedger` | 1 |
| `unsupported command \\GenerateRulings` | 1 |
| `unsupported command \\hfill` | 1 |
| `unsupported command \\hypersetup` | 1 |

| Explainer admissible interval | Stopping condition |
|---|---|
| 171–176 | `documents/paper/explainer/explainer.tex:178 ExistingNativeInclusion Decoded` |
| 200–208 | `documents/paper/explainer/explainer.tex:210 ExistingNativeInclusion Decoded` |
| 240–247 | `documents/paper/explainer/explainer.tex:249 ExistingNativeInclusion Decoded` |
| 296–301 | `documents/paper/explainer/explainer.tex:303 ExistingNativeInclusion Decoded` |
| 326–327 | `documents/paper/explainer/explainer.tex:329 ExistingNativeInclusion Decoded` |

## Coverage by reader words

| Document | Native words / all | Word share |
|---|---:|---:|
| paper | 3784 / 28898 | 13.09% |
| explainer | 6375 / 8601 | 74.12% |
| all | 10159 / 37499 | 27.09% |

## Per-file detail

Word tokens count literal headings, captions, table cells and prose; they exclude comments, blank lines, preambles, command names and keys, math notation, reference and citation labels, and macro expansions. Multi-line mathematics and TeX-produced prose can escape this lexical count.

| Document | Source | Native words / all | Word share | Source blob |
|---|---|---:|---:|---|
| paper | [`documents/paper/parts/front.tex`](../../documents/paper/parts/front.tex) | 92 / 2163 | 4.25% | `3e3a429c9269d6bb8924e4afa62a5cedb5b28ced` |
| paper | [`documents/paper/parts/partA.tex`](../../documents/paper/parts/partA.tex) | 415 / 3934 | 10.55% | `6de2699f13d29d7dc0190f648d975df1c69fc6f5` |
| paper | [`documents/paper/parts/partB.tex`](../../documents/paper/parts/partB.tex) | 535 / 6180 | 8.66% | `d3fcbf4761d0db93a7cffef152502c49961b6977` |
| paper | [`documents/paper/parts/gateways.tex`](../../documents/paper/parts/gateways.tex) | 110 / 863 | 12.75% | `8fde4f3bdb2f01fc00a76735cfd88d34bf172fe2` |
| paper | [`documents/paper/parts/partC.tex`](../../documents/paper/parts/partC.tex) | 273 / 2569 | 10.63% | `e5095e1cc5c574307637d0781d57c263c4f37ad8` |
| paper | [`documents/paper/parts/partD.tex`](../../documents/paper/parts/partD.tex) | 485 / 2679 | 18.10% | `50d63fa3f8d3a0c67f3aa7efa09a24de406c616a` |
| paper | [`documents/paper/parts/partE.tex`](../../documents/paper/parts/partE.tex) | 239 / 1103 | 21.67% | `b0be7e1bc1bdb60c198ebacaf9f2b88084eb1fb1` |
| paper | [`documents/paper/parts/partF.tex`](../../documents/paper/parts/partF.tex) | 406 / 2570 | 15.80% | `f46cc9eeb00357b59f92e5f5becadd2756a053d1` |
| paper | [`documents/paper/parts/partG.tex`](../../documents/paper/parts/partG.tex) | 24 / 1369 | 1.75% | `6ef7da4a56a8da923e2b88a51105175b67b736d1` |
| paper | [`documents/paper/parts/coda.tex`](../../documents/paper/parts/coda.tex) | 483 / 992 | 48.69% | `354821196b15c34abe8ef96d86fccccb8fd80b3a` |
| paper | [`documents/paper/parts/appendices.tex`](../../documents/paper/parts/appendices.tex) | 722 / 4476 | 16.13% | `e0c75083872481656bfb73a13dc2ac261e413219` |
| paper | Total | 3784 / 28898 | 13.09% | — |
| explainer | [`documents/paper/explainer/explainer.tex`](../../documents/paper/explainer/explainer.tex) | 6375 / 8601 | 74.12% | `ff68d0b6952a274b93ff7218714ebc8752dfad80` |
| explainer | Total | 6375 / 8601 | 74.12% | — |
| all | Total | 10159 / 37499 | 27.09% | — |

## Limits and regeneration

This source inventory cannot determine whether native text is still compared with retained wording, what a TeX macro expands into as prose, the printed words of references and citations, or whether a rendered link or object is correct. Mathematical annotations and derived index and bibliography entry text are not body words here. The form classifier reads lexical spellings and nearby boundaries; it cannot prove importer admission, source correspondence or complete rendering. It is not the PDF-extracted word comparison.

A later inventory can take its block and form boundaries directly from the importer's residue and leave only word share to the lexical reader. That would remove the present duplicate boundary interpretation while retaining the source-word measure the importer does not provide.

Input identities are Git blob IDs of the measured bytes. The importer source-list digest is SHA-256; its source digests in the snapshot bind the diagnostic measurement to all twelve body sources.

| Input | Blob ID |
|---|---|
| `documents/paper/main.tex` | `06bf235acb58b61df74058a8411e6b64a84d2bed` |
| `documents/paper-build/sources.tsv` | `03eb4406b96f3f730b7b4113b9306983b2e88ad3` |
| `generated/documents/inclusions.tsv` | `f38736bb139c7555d6862b6520b5f12773553368` |
| `tools/paper/native_coverage_capabilities.tsv` | `343f5d5827b2616506de93f730f239941524c499` |
| `tools/paper/native_coverage_slot_census.json` | `f00dfd3fb3c974cfc73e22ee787cdd7e43dc092c` |
| `generated/documents/explainer-pilot/block-itemize-4f907a20149504dae21d.tex` | `58b74e4ce9def5b7d9919b2778ff3e389587fa30` |
| `generated/documents/explainer-pilot/block-itemize-b4d784ce464ef8b82ba2.tex` | `de98889424dd652d0d4680aaf0e4c1bac16587ae` |
| `generated/documents/explainer-pilot/eq-explainer-overlap-flow.tex` | `b85e6aad8526aac08e02ea0bcf591bedf9fc060e` |
| `generated/documents/explainer-pilot/sec-coda-record-limit.tex` | `a65badd079a35732942e07e0142456f85c0b96f3` |
| `generated/documents/explainer-pilot/sec-corpus-0ed7d51c0403b52192167aa869f181a87971c8ac911012a7a340c56889b5ccdf.tex` | `6019d1e05e9c7d2ea23503cf60077d4e3b8638c3` |
| `generated/documents/explainer-pilot/sec-corpus-1142116b3ee4efb9eaf4f79b22870c603648dd5a82fa61f915906e0ab4a91d29.tex` | `9bec7b67650e21e08b05bd6b1966ad76d009e862` |
| `generated/documents/explainer-pilot/sec-corpus-142abc091b17589ddce1bf5756018d40b8a3be4a094bed9ea2fe111208917cd4.tex` | `4441d7cf31824b2639842464dee08aa380ac8c69` |
| `generated/documents/explainer-pilot/sec-corpus-177bc3d775451856a999c98deec372e7908234d0c5d428be345af6c1a0c4d2d4.tex` | `092be196b3275faf6e68c0655aa0fcc493ee5c32` |
| `generated/documents/explainer-pilot/sec-corpus-188a1e2d7eb2e8efa89d78b3df12090f1be3d073b5ce81daac14e74380efa5be.tex` | `d32a2f710bd8987ccfd86dff43e0317f7b36a7f1` |
| `generated/documents/explainer-pilot/sec-corpus-1c23a35aac2ff99f6a069fd0bf52ff1180a28f6abbae3b215e32380a592ab4cc.tex` | `c3fad0e5f9ec4f4c8b96bfa37a1cdbcfb0623e75` |
| `generated/documents/explainer-pilot/sec-corpus-2258fe243fa8137687b189cc461f112356631ef0da359f3f2150bf573e8d036a.tex` | `b5ac196b352030452b50fb7339cf9e6a33cb0112` |
| `generated/documents/explainer-pilot/sec-corpus-2a264d0e81e568c1107a0c7d1ebbd8327927a308d24fa8f004e1449eda8d2334.tex` | `5d92ff8d90a6452a23a893d2b2e0e117f298f47c` |
| `generated/documents/explainer-pilot/sec-corpus-334625febf447c86feca7b23b14daac28b1cedd057b284ff61d277d8ee6cf8b9.tex` | `f5c7a9f2dacfff9d1a3b3bd78c3d07f91cdac690` |
| `generated/documents/explainer-pilot/sec-corpus-369d10cf18e43c260ab975f856b67ce2c70f220c63dd181c927eb9141d9a711a.tex` | `aeb096d78b7c66d77b75f5f27a95797f0a40de69` |
| `generated/documents/explainer-pilot/sec-corpus-39d2f7a2028b6c1c895c35675f255cce23aabe18985956b32696854621cd75cd.tex` | `79f685ffc09efc388f02cea7a0c3620b756dd884` |
| `generated/documents/explainer-pilot/sec-corpus-39fab9b938b08d283418e3cb89e8264d90f3936749b9f121759775a635c5794e.tex` | `27c1b5fd24a0b97f8c178eb3e051eb9446ac6e9c` |
| `generated/documents/explainer-pilot/sec-corpus-3d127255a74b5def490a41a9f1bb9ab0fad2422b2e411972422ed445d0da3864.tex` | `cd9f0478a12b9a1f93de13cae9bfa6ab06476f68` |
| `generated/documents/explainer-pilot/sec-corpus-3e62bb745cfe9128b53ee84ec560116f932e30fe790bd7decd1e3164586be219.tex` | `28bf171f51534db50065bdc43de94a4f0e02517a` |
| `generated/documents/explainer-pilot/sec-corpus-430bc8ae0d896d83d6ca482c15a7fa0f5f52aa036d816f906718a18850c651d4.tex` | `32cea2b7498e51261389938b4895a1a36850a8f6` |
| `generated/documents/explainer-pilot/sec-corpus-478c97d19e4dce39fc6525c940a7676d1448723bff458abd65177e97bb558b58.tex` | `6159a45013a9157f687ae98c45d71988fd09c85d` |
| `generated/documents/explainer-pilot/sec-corpus-48d73ae4e6a7a55c6f3ed07ce895d0f3609134039e37f4c530f708490a17fbd4.tex` | `378b703bb00e78ba73fba6940fc9acc626f0288f` |
| `generated/documents/explainer-pilot/sec-corpus-4e5af3fce0e1b8125fbfa2739255cc18bb538a5ff0c94f77dd8c34fc6a88bbac.tex` | `847d688b9254131406b7200aeb09e10006426b66` |
| `generated/documents/explainer-pilot/sec-corpus-5aeaf4876d7bafde704a90bb66323d5e1682b72b93a810db28b1627be94050d1.tex` | `a1579a6292bb3d30181c3b8f9017aec9a6f26915` |
| `generated/documents/explainer-pilot/sec-corpus-5e9b9010e39a0c3bf8b9a182ae54992953e82cefd57abcb8a47497b9d98a817b.tex` | `e8db82517f1a3c359f0b2fd1d06e7b5979e5593d` |
| `generated/documents/explainer-pilot/sec-corpus-5ea16e4e57c917cac65b339896b0062eec540ee7b341e9d3c485e7a14330aa9b.tex` | `19242daa0e4d36e6ec3b5440def7c2c5799c823e` |
| `generated/documents/explainer-pilot/sec-corpus-66e9a333b1cb0a063627721ae4e0517a2963d2e9f748dab507300ac843be8507.tex` | `101f9b70fb68253e70076d417013f86db886d928` |
| `generated/documents/explainer-pilot/sec-corpus-6801be34d94014711ff960b8e4e79c155cafbd0d5a0178a6512cb68e696a778d.tex` | `22def9b7ab37e26ea8e20729fdf86383dd1885e8` |
| `generated/documents/explainer-pilot/sec-corpus-730830c7efae1b23e2bae1565c88c7d511e46880fda5dae9e5354b20b9b2c919.tex` | `30687bdc5b567587610cd906e0889e9a456bd435` |
| `generated/documents/explainer-pilot/sec-corpus-7498e19df78352cbd27c6f6b2b6c4891e23e6a67fa371e5ff20c177f969ac487.tex` | `a871db4ed59efa418b170cebf6b82a59601d8d77` |
| `generated/documents/explainer-pilot/sec-corpus-794b16a09766042afc73d04a6c4e7dd5b7a14497c72e3fe182c459637527a2bc.tex` | `ecca09fb4220fe105fdecf91dfc548513d39de04` |
| `generated/documents/explainer-pilot/sec-corpus-7e0f0c5c635ebfe47cfdf887e5bff7a388050d8fa2178a607f31a9a7ce75251a.tex` | `e1da204ee3a5e1bddd58eff4a6eee4ffb6e1d1c2` |
| `generated/documents/explainer-pilot/sec-corpus-808c89283b28f05402f6e2c5070021c9c2a2069a6a7cb0b519c3fc483d1eeeb3.tex` | `fa53a79774d3023c017906d991632f9899afac73` |
| `generated/documents/explainer-pilot/sec-corpus-8496a0f6fb52c29c4c4dcc183768edf0ea1b64cbb44f4af5c2e6e12154065abd.tex` | `21ec333974d7c853348b500781a88dd6548d1b00` |
| `generated/documents/explainer-pilot/sec-corpus-8a76651938f5e4238e315e45076d968d93ef2e8c8831707323394d1621af148f.tex` | `0f547d970f7201a814de6216983eddbd1de5e0e4` |
| `generated/documents/explainer-pilot/sec-corpus-8a7eab86fd18fd4f5bc022f6d61825f47202b2ee0e53c3528a2ea67aa17420ac.tex` | `77c1e19ef03a118cb07e6caf69e6b8cb8e09c991` |
| `generated/documents/explainer-pilot/sec-corpus-8def5490d6adbe861986d016022c6b4e9aadc2bc4c3c87d67e86ec77566699df.tex` | `803bec8a20f5366eab03ee867e4ec358cf64ac1e` |
| `generated/documents/explainer-pilot/sec-corpus-935ed2d8bb5634323c6b4d49cdaa5a987e9030903d4bd24fe76bf593822f9b8f.tex` | `a35cda3e29cdaa87c6e5f73c2ba2b55fe06c2800` |
| `generated/documents/explainer-pilot/sec-corpus-9a51aa4a92a695d7c65e22878ad968908146b4baae5acafa312e7ce01da2b2cd.tex` | `12362e3c0ce0565b8ef910114d5e560bb6e015d5` |
| `generated/documents/explainer-pilot/sec-corpus-9dd35905179700015737ac881d95a6935c16df0143f736cac13af096a3cfae2c.tex` | `c223c3e5326c9e32c617ec394d78e89202686be0` |
| `generated/documents/explainer-pilot/sec-corpus-9eac4ae5e2fb3b3ed84c57732f482e31e7f7d5d2d1043d1ca14a5c28c49aa805.tex` | `380674a01baaa409081e9e7aa59694c540b8469b` |
| `generated/documents/explainer-pilot/sec-corpus-9fc81fcd889685c2f0f888adc648f8fa249fa1e11b2716f915e71e008f2630ff.tex` | `88813ed37481329527303b96c952804d1fa70cf2` |
| `generated/documents/explainer-pilot/sec-corpus-ae2e18e557c31d8aad66e3b3eda66c8593593861c25a50c99cabba3326cba9ea.tex` | `e49efac671a53614149dee22a1638ec5dad8525c` |
| `generated/documents/explainer-pilot/sec-corpus-b37dcf6065b4401738c6b0757bc45c7feacdf261e6d9cbc7a543b30f51009b8e.tex` | `8def84bfd249074c3e430b62bfaa0583101e834b` |
| `generated/documents/explainer-pilot/sec-corpus-bc42830ca6e38ec193586acac66421295cde68ce781b4ab850125fe250e3b1bc.tex` | `79b53f4ee03ea7d4587cad6f57150bd4cbd2a972` |
| `generated/documents/explainer-pilot/sec-corpus-c3d10eb418b202691595690177aa7ee17a975e33f9528b718b1a62ac32481409.tex` | `38e3de48f3802692ebfa0fca9af1bffbf7e25388` |
| `generated/documents/explainer-pilot/sec-corpus-c4e962d1676d4b147cb072e46e9e43cfad7d451a2ef9ed48b2e142adf569f19c.tex` | `7f05404423d7c8366a629562566101c471ec19bc` |
| `generated/documents/explainer-pilot/sec-corpus-d1064c21a49b6a7d2670015e26d121dd84d7dde30ae908149d300caa26495b60.tex` | `68aac6b6e9573984b96968518ee3e2e71e57ee1a` |
| `generated/documents/explainer-pilot/sec-corpus-d208924c7d170e1f27de2b427542f70989687b70ef0d0393b9580a082d400019.tex` | `19862a1f6fd739a6a243e03c1f2fb13a09ec1b4d` |
| `generated/documents/explainer-pilot/sec-corpus-d432b639ab2edd8cd9435b6b19c2479d2fac478050775af0b971625600f4f6cc.tex` | `878256d0c24ceacc435fa9d03eceb411d56bec99` |
| `generated/documents/explainer-pilot/sec-corpus-dfa5c0fae8e115535ad532dab1e53a376172bd3d1b4e9b823b0d11b3db0ed83f.tex` | `4c9e44a828fde805057fcab6fdf6116d71c0b703` |
| `generated/documents/explainer-pilot/sec-corpus-e2d749f6fac301834e8448c2ee6b5cfb38ffdc6e35aca1aef671c1b63d6ce4ab.tex` | `67b3b92972b0c4e7e67e1e26675222654bbb25d6` |
| `generated/documents/explainer-pilot/sec-corpus-e59a1f838c82170e0326e0be0d0cea0d3fa65a7fcccc58cba31b8b596ed2d6d8.tex` | `abc9166b993535594e2f61c36d0c88aca81cb118` |
| `generated/documents/explainer-pilot/sec-corpus-f09778e737bc3be354d2c31a514d9c624bba172b617d9ec24de84c3bd07ac05f.tex` | `1b6b60aa48250a534f36d4167ce920e8767d6ff3` |
| `generated/documents/explainer-pilot/sec-corpus-f5d0bb51f9235f526ee78a6dbbdad7071dd71a2e9f1e1c0465cb7ca02774e545.tex` | `e7647791e46df85231707d21d7d03d52439da7df` |
| `generated/documents/explainer-pilot/sec-corpus-f8dbbda152ed6df98dba80237054d76db6802d8ac31113377c8f27ab326512c6.tex` | `f867a3354547fac1b1da521f09e709a3456938a0` |
| `generated/documents/explainer-pilot/sec-corpus-fceb57e5bb1b60ec56a3a2a5d866ab819e54bac11c172e43a9124fa65348ad3d.tex` | `04df510797b8fd1064f66b2fe4ca931f5aee8add` |
| `generated/documents/explainer-pilot/sec-corpus-ffc7542b37b451a3c20d1189813ab368dfecf3422c51cb6dd2bafd0bcf6368c0.tex` | `d457991351fbd4c1c1ea10aa70ddeee6e9af85e3` |
| `generated/documents/explainer-pilot/sec-explainer-accountability.tex` | `288faebf96c340e284e83cb1a248ca936cb0024f` |
| `generated/documents/explainer-pilot/sec-explainer-edge.tex` | `18d7a7134f02fdd2652e5db12039e29e11a10f8b` |
| `generated/documents/explainer-pilot/sec-explainer-falsifier.tex` | `599a6582f99a47566b551db244fab78d80820ff4` |
| `generated/documents/explainer-pilot/sec-explainer-good-wise.tex` | `6c1c50b9b9777130aa4a0afc7134e3e9822c9c6c` |
| `generated/documents/explainer-pilot/sec-explainer-goods.tex` | `4147d7ada73a9248c98f709275767520f07c1e89` |
| `generated/documents/explainer-pilot/sec-explainer-log.tex` | `be7307dda2247ed163c7badb33ae783098eb25a3` |
| `generated/documents/explainer-pilot/sec-explainer-plain.tex` | `dbc811c11427ce161a883be934582a4ed7473b09` |
| `generated/documents/explainer-pilot/sec-explainer-the-L.tex` | `3a1d83a03528e04da46a5268fc193b926522b6c0` |
| `generated/documents/explainer-pilot/sec-explainer-two-feet.tex` | `73c37637360a11a5ca8720d71c91d856bd6fcf66` |
| `generated/documents/explainer-pilot/sec-explainer-typed.tex` | `49e3e09d9ad1a6d8e3c1c08a8fc40aa20324bf2a` |
| `generated/documents/explainer-pilot/sec-explainer-verdicts-lives.tex` | `c200aa0f4b1936e0ffdda035ef6a4bef1a5233d5` |
| `generated/documents/explainer-pilot/sec-explainer-will.tex` | `0109714a404a7c46022169cabdc80df46f5754eb` |
| `generated/documents/explainer-pilot/sec-explainer-witnesses.tex` | `03510b5a3ff5c7712655a565bd3d5f4bac750d71` |
| `generated/documents/explainer-pilot/sec-say-direction.tex` | `3c7f5590a578c5dcced2cebf2f856faff2f677df` |
| `generated/documents/explainer-pilot/sec-say-enemy-to-none.tex` | `24799d78631c1e1fbb6bd57e83b5fa9b49d78995` |
| `generated/documents/paper-pilot/app-corners.tex` | `702e9494b4ad1e5b18ef215acae9672a91262ffc` |
| `generated/documents/paper-pilot/app-cosine.tex` | `6961630f79eecf39dd2735269b629237a918fe69` |
| `generated/documents/paper-pilot/app-index.tex` | `6ab77cfaffd2e6b4e46b1b4716002157ec2299ba` |
| `generated/documents/paper-pilot/app-ledger.tex` | `49e513b9d43f7e769cb32738b59ff9a8bcc042ca` |
| `generated/documents/paper-pilot/app-log.tex` | `0518bd59d2f6f54cc593e2f6c88ef5ff02dd1e19` |
| `generated/documents/paper-pilot/app-portraits.tex` | `5b773de7a881ae69a56bfc78f842f5f16fd8b477` |
| `generated/documents/paper-pilot/app-recovery.tex` | `59b4f51f7670dedee7b4b10f8d32a28a6fb6d728` |
| `generated/documents/paper-pilot/app-self-limit.tex` | `ae7608e37eac3dbc600a680f43345f22253eb179` |
| `generated/documents/paper-pilot/block-gateway-anchor.tex` | `cafb2a1afab13a09ead980a1e11396ca9eb3b36b` |
| `generated/documents/paper-pilot/block-gateway-hip.tex` | `f69033ee526804f365f0b08727e3feb9db2addf1` |
| `generated/documents/paper-pilot/block-refrain-1670d0b4dfb19c07ba6b.tex` | `d3763ccf7e855ae14a7c0d996a5b0f770817d168` |
| `generated/documents/paper-pilot/block-refrain-84307bfc0249c53348c5.tex` | `077281de90f3f1e5452ee4ae6e6108ba86e8b5a2` |
| `generated/documents/paper-pilot/block-refrain-ee496070be6da5265915.tex` | `569795e575ebbb2cbecb3da25d132310e8ba0944` |
| `generated/documents/paper-pilot/result-f-pool.tex` | `290034c96b157208dfa6158f57d93361f1ca0559` |
| `generated/documents/paper-pilot/result-nrm-funding.tex` | `0534beef25980b81d4be62c455cf86fcb29797f3` |
| `generated/documents/paper-pilot/result-nrm-modest.tex` | `b2756594af9c6992fcca7e7b5d101740133af3b4` |
| `generated/documents/paper-pilot/result-recov-auditor.tex` | `2a2c1e34710b3eb9115d95fe7a70adf15c41d821` |
| `generated/documents/paper-pilot/result-recov-contrast.tex` | `dbc9ecf964b331141f127359d5172904768d3f37` |
| `generated/documents/paper-pilot/result-recov-ext.tex` | `45024943ce61b396a80dcd29a7f8ec6550000971` |
| `generated/documents/paper-pilot/result-recov-held.tex` | `ff601695249663038396bc25b1dc13f42918f4db` |
| `generated/documents/paper-pilot/result-recov-hold.tex` | `02e13e772228ec0e4d54238f7490d99ae68f8706` |
| `generated/documents/paper-pilot/result-recov-scope.tex` | `c7f0109a9a65c618dd305ad812e870b9c70e3e03` |
| `generated/documents/paper-pilot/result-recov-victim.tex` | `68ad4b4aba313962d401808be4594c5abd0861c2` |
| `generated/documents/paper-pilot/sec-anchor.tex` | `b8bab8860e5518175594f816594445720c2028ba` |
| `generated/documents/paper-pilot/sec-artifact.tex` | `b735061e609bd791773aaabb48a9fbf88c543f98` |
| `generated/documents/paper-pilot/sec-boundary-ratio-rate.tex` | `53b2cee7819403c753f604a395517dd07dc9266b` |
| `generated/documents/paper-pilot/sec-coda-audit-bottoms.tex` | `54dd9cce20c26390e517c3a16e8227e008988439` |
| `generated/documents/paper-pilot/sec-coda-eight-words.tex` | `db01f1b2c4f4f0d5a03d3355fd11dca3877aecb0` |
| `generated/documents/paper-pilot/sec-coda-flourishing-pole.tex` | `ff6de3c59c37ec44d9f485e3aa211049f539e90c` |
| `generated/documents/paper-pilot/sec-coda-record-limit.tex` | `4e692f961a84b1c7e31b17aa300249dd742057f6` |
| `generated/documents/paper-pilot/sec-coda-whole-field.tex` | `9a1406a274eef4ae74b9af51d7880160bde5bc7c` |
| `generated/documents/paper-pilot/sec-coda.tex` | `c9064bb803e7eba8360cb3b8d2900d1442bbfaab` |
| `generated/documents/paper-pilot/sec-coloured-report.tex` | `40832dfc5b96d7eeb6bf3cd18c7df431ceb194a9` |
| `generated/documents/paper-pilot/sec-convergence.tex` | `29a5102d195e6b73c6ad8126136a626218657198` |
| `generated/documents/paper-pilot/sec-corpus-0b37f6d51bb0a248c356dbec6e053ab728b9a5e4826545f090a3afccccfe233b.tex` | `48858a94172e786502ff89f609b221b67ba101dc` |
| `generated/documents/paper-pilot/sec-corpus-1086845ced6d4e17e36cad32257104c0b54f767a6e96d3be0e7358ceea5fa225.tex` | `d5b81cd71de8977b2d25b8ba67a66aef707a3961` |
| `generated/documents/paper-pilot/sec-corpus-187ab77d588649ec2c10ec5afc4837d36e3a05d5ff2b5d678eedb3c18d569bc3.tex` | `b9c9132be9869aeda76d3697b47320689dde278f` |
| `generated/documents/paper-pilot/sec-corpus-197e8e933d3b6b019d64348055f64d05742fbff8311b2ef127b0cf8e312e7637.tex` | `02b1512aa103ceebd6df3fb68132b71fc5abee73` |
| `generated/documents/paper-pilot/sec-corpus-19d2c353dd55a9c09d23f64fe041b61ba569dd28bba3420e5812714f15e82d5a.tex` | `4a1571dabb00be53eb5a25c701ae07c0a10ad0cf` |
| `generated/documents/paper-pilot/sec-corpus-1a1abb8de93f2ead7a62461003ab33953dff2f0e9d56d09c029c1481e5192877.tex` | `9194558cbe1f2f22c03cfd6ce77faabaafd845a1` |
| `generated/documents/paper-pilot/sec-corpus-1a5756652ef94fe35cb4036c7b7d8053325c9fc650bf50a62e4e2e5d41d80911.tex` | `4ce3d81790751dd09aa62f0dc0af30aefb08f707` |
| `generated/documents/paper-pilot/sec-corpus-1cf15fa4ec84e75aebf27cccaaa8fa28f125d94a990cd3fac3a0be103f3f77d3.tex` | `c32614bdb3b9495008669da730834bd482824b59` |
| `generated/documents/paper-pilot/sec-corpus-1fa53c75281e0db767104e2b5a7e3861c27680c45f84b84e08189b6822f71b3e.tex` | `64e6d7defda4bfceae90c46c449c157fd3a89e7c` |
| `generated/documents/paper-pilot/sec-corpus-210ef1d63cf98b9715561c8843e596a8c3097c3b1240eff158eef587a9fe668c.tex` | `522e414a1ecc355c02bec7e908aecb43850683e4` |
| `generated/documents/paper-pilot/sec-corpus-21617a460a397d4f644b72dd0d6b1a95036593c7f5e9ac450d476808eb980ad0.tex` | `3f6c06c50687a2da1bae9902f23da86c9fa53abf` |
| `generated/documents/paper-pilot/sec-corpus-29cf0336325d9c3f3db09752b4baba6cfb9308a7bf9fc46101e505412324974f.tex` | `60400fd00f7593c311fd364e5371eeb709c3a143` |
| `generated/documents/paper-pilot/sec-corpus-2d487e295ab1aeead56018476f467559d4aa7dcb459976bec2c9dd3ad12fd26e.tex` | `61d9a7822b05c64414803f1999c485ad518707a4` |
| `generated/documents/paper-pilot/sec-corpus-2f7d20b9ca7833bab8dfe8c68aa1bcfa08bc02ff695f9d4c4db91a53b666bd49.tex` | `def7170baa89d6584fa7a5de30995ca8f1efcfe0` |
| `generated/documents/paper-pilot/sec-corpus-3182318e7c5155f8c401ffc30bf20253a4676aaabb9b5433a1dee127cb03c50b.tex` | `c3691db4cbfaa49f1b5034624f23b3abf6fb5f97` |
| `generated/documents/paper-pilot/sec-corpus-350b6f499f76b74ea938d33d02a6ec4f15aa9abefd4da38d03ef3b29ea2232a2.tex` | `3a52e7ea2d4925c5455bfa6695beb1e644e8617d` |
| `generated/documents/paper-pilot/sec-corpus-370498fbff99834750708dbeb52221583a4099a08d664998be4d1e65c2b71b2b.tex` | `b0c4aae084c477ca368d80622a5382902b290a1b` |
| `generated/documents/paper-pilot/sec-corpus-43cada34fdd2e70a02d6f5898e3d98218502f790ea7e3a2775490a8c55b22ce4.tex` | `45a63558ba214114d0a860474b412177bf92e466` |
| `generated/documents/paper-pilot/sec-corpus-478f7b53a8f410e87e1f90318b778a8895c72290e1b0ae162db48261cfd38af6.tex` | `f87af4e2a28b4c201f47fcc88a9877fe4f0649e8` |
| `generated/documents/paper-pilot/sec-corpus-479d99997a6be45a4bed54abb20fd7a4aa0617f8b750d6a9d3cf77579dd67a4b.tex` | `d572058515d3e9d2fc66c3ccc4f34e57a6206226` |
| `generated/documents/paper-pilot/sec-corpus-4a37a6d8aa9d19a6e2a31eaf150f7d3884609430ceeefa33a083de6b6dd0d926.tex` | `c590d539377f51b1a7a5de18e2c6653fc3fa89b8` |
| `generated/documents/paper-pilot/sec-corpus-4c02b509e243d843df684cce3e9532aeb4a5cd7eb8745ec0a0a5b0c44077c81d.tex` | `17aaeb92d27e000474d35b761c9e055130846d9c` |
| `generated/documents/paper-pilot/sec-corpus-4d7630720de32d5fc52dd420a5b3ccd7b4ef9a628803ea29c8033337b0561d6d.tex` | `e47d123e4777943eff3a1b01c9c22cf464fbe610` |
| `generated/documents/paper-pilot/sec-corpus-4de44907dd122cd21825488d928b23d7c782c368ed155446fb69173ca40d33f6.tex` | `caca3b9167502c23bea040cfaae33e987c6688fa` |
| `generated/documents/paper-pilot/sec-corpus-4f0ad44fc4499efe28aef6d8e771a583180930468a6f96759d934658198de85a.tex` | `88e979bb259ea6abf77de840a7c28e9a7671b81f` |
| `generated/documents/paper-pilot/sec-corpus-518eced36079b8daef6da02ecbd185a4f23618f9a530e1c8d58131c381a8d5b7.tex` | `1bcc076fde607c6f3670c013d542da4b8b5850d9` |
| `generated/documents/paper-pilot/sec-corpus-565d159b36f121edeb76f77c8bf5862f6c8103b9322c9bb9c9f7e316c0977832.tex` | `489aa1c26306f677fb692287b5781a93e18bc601` |
| `generated/documents/paper-pilot/sec-corpus-56a3c2a8d88bf27de7cb73c472b38fd4728dc4e79cb7b611e1ad780d0a70b1c7.tex` | `32c6f65d73dc4a846bea29e0fc4bbc0d09a71a54` |
| `generated/documents/paper-pilot/sec-corpus-5e1403bd25c394d471f393d341c81f18533adcd4c4ce03a2f81a6128f73abcf3.tex` | `0eb35a38391f44dc238d5cff369c3979dfd22822` |
| `generated/documents/paper-pilot/sec-corpus-65be354c9f3a384ec389189815d822527b965f891d40f7abf443a06e6c3aa658.tex` | `99b4d4a271e9aaf75430493f8a78c76208288a49` |
| `generated/documents/paper-pilot/sec-corpus-683c8feef7d5b39656777fc25a7e382c0df79376e784fc37b1eed8a7d18db7ef.tex` | `f98c0496d984383d31314b910ebd451430c74d9f` |
| `generated/documents/paper-pilot/sec-corpus-69ddd185eb426c5029ab91d1116a0d72d395918e69c68f1703a93b3ffc8eb87b.tex` | `b2babed38d8c8be1bd0090f36e07cf9f4ae1dadb` |
| `generated/documents/paper-pilot/sec-corpus-6b7a2d7c2a868cbb633359f9c154e4cf37717f44473a23cddfc2a45def49a223.tex` | `18e4b66fb39c84b63dca2720d3ec5b8a6d644113` |
| `generated/documents/paper-pilot/sec-corpus-72c3ac1fa240dda84d873f83bf67622da8771661170c7b3cf363f2e985318f90.tex` | `9804a880fb4a3427872915706b99daacffdebb78` |
| `generated/documents/paper-pilot/sec-corpus-7578f2a1ac2d064f2f725ba4c96576f626b34763fea9a355c3f4fdfb325e2814.tex` | `e7fca5f1890bdfc4fd397760308e73590702e171` |
| `generated/documents/paper-pilot/sec-corpus-796f14ed1ec545ea0fec6f924f28b1c96bdd41c9df9904f0c73c98cbd6548195.tex` | `bf07e7d5b9915349ee3186f31b2425bdf4f22dbd` |
| `generated/documents/paper-pilot/sec-corpus-7faea6a4af0595c600c0879cfcca4a37b51f0b766b62a775e8a0d370227f57f1.tex` | `9d5469b6f44e26d8f3a2f488723661fd8e466313` |
| `generated/documents/paper-pilot/sec-corpus-823971bd8b4bf3c8255848bbff27e66c9bd6c041f774baaf9b56b3a61c81bb4d.tex` | `54755e1a8d16f3480048932f8e3eabcb9505b416` |
| `generated/documents/paper-pilot/sec-corpus-85649d76c93f474eda42913fa1520661a839480050e2fe144e3df1d35d9607fd.tex` | `603bf2dc7297b7a04ed03e4ca8c1022054cb53a0` |
| `generated/documents/paper-pilot/sec-corpus-859eebe9c1ec9d8c22b0c006caaff31c89e94e5ed28f981e6efec1778c0b488f.tex` | `260750cf733084d19966fcfd418807966a12f28d` |
| `generated/documents/paper-pilot/sec-corpus-89ef78a7c24e1e0a83a03a805f38149586f13c7e07c9164c30ddec4c7bb34fed.tex` | `0839de2bfbd464230b74543ec8769caa4f5b1808` |
| `generated/documents/paper-pilot/sec-corpus-8e206f3c5ca5e0d21c881780b70ae365ed3611cc177ade3c5c643f65c09ac9e1.tex` | `65c30362ef8417f0e16f710ad992d971f4f95156` |
| `generated/documents/paper-pilot/sec-corpus-8f08c2dc161288dca0e722c91a07121be48f85ed0d4db5ba37133d33b99bbc8c.tex` | `51b99cf88bf5e9981abe350d077da1105a2bf86d` |
| `generated/documents/paper-pilot/sec-corpus-9b22c7c3130050393a61ef5f6adad59f569c1e5bfa516641ea9c45539ef58be1.tex` | `121531be1305180c154d773a8e99944b236c07b7` |
| `generated/documents/paper-pilot/sec-corpus-9d0f227f8870fb8aeccfdf6886fe16df10b1a60c1a2dcff55b4614487c9bc076.tex` | `4de595da5e1612ce74b15d3e57818e511878552c` |
| `generated/documents/paper-pilot/sec-corpus-9deb6f3bbd6f4b832bab543f523f48fba25f98aedcc76f8d1178bd0547992839.tex` | `7ad84d0f9637d0abde6bb8cd50b4e9c84563bf04` |
| `generated/documents/paper-pilot/sec-corpus-a08174520aa8f26a7a30119199eb3ede4774e8662a9b843655a831bcb08700b2.tex` | `a4290e0dffe6011a2c496c3ade8980ecc344ebfe` |
| `generated/documents/paper-pilot/sec-corpus-a7f8035a8087a18e66add3a1d6b09cbc2d90ae6484310747a839e1ddb58aa0b2.tex` | `1d192f7f2bc88d281531806645c5a21aee50644e` |
| `generated/documents/paper-pilot/sec-corpus-a8219d682b98d1675980ef717c8b7a1be2bb95470417e78568ca882123262a12.tex` | `7ea88ccacb8a131439008346f18ac7103aabd111` |
| `generated/documents/paper-pilot/sec-corpus-aa2c5a96d7d9750683e03b332abded4fcf521a4ecf2ddb8fe5fe6844d41eb5de.tex` | `bbc8f38a4c375ed703de03764c808a697eba35a4` |
| `generated/documents/paper-pilot/sec-corpus-ab44863d50a73da1af9b95e182f31ffe7634be57609edf59323b0b6f18ecb394.tex` | `217b6f61a99a996d5de4ec2b73a8994b021dbe33` |
| `generated/documents/paper-pilot/sec-corpus-b27235d8289bed56d9238af7a089b4dd44612c780b508ee99848ccd00114a833.tex` | `08c0a2e0a66c7669c62dc84efe51a5f40c050a6b` |
| `generated/documents/paper-pilot/sec-corpus-ba5d4f2c2548b57880b3a20aca1a292630d976d98088bda79ad655f933f64ad0.tex` | `80ad3d7fb410efb5981bb49f03a5d92976a0273d` |
| `generated/documents/paper-pilot/sec-corpus-c04144515892475c87c487006baf0db5e6b3084a4ee5c2a191961e45b029f5db.tex` | `10849cd9957b44bfbf181f2d8640f292b77e0b53` |
| `generated/documents/paper-pilot/sec-corpus-c31f31c1866b26fdd7cd08ba23cbed8fd4c9343ad278a36861bb04d3d7941740.tex` | `c3093cef9bfc893d4d29765769b32036bf238041` |
| `generated/documents/paper-pilot/sec-corpus-c4261be9cf21e3180e134bed7a5cd7cec046d707fad49d7156f6575391ea5efa.tex` | `8a22cb53212a9cd2962a245c373565d08e5e26fb` |
| `generated/documents/paper-pilot/sec-corpus-c62d695d1f446fd1d0305744e78bdcba00566550f586401bfb1881dd1fbee443.tex` | `3d71ddc6788bf4b9400f609c4b85321d937932e3` |
| `generated/documents/paper-pilot/sec-corpus-cb05cbec638f03c3a48929c0e31bae7e8987517271e230a3c168e93edccb82bb.tex` | `99ce85c93cd93b22de0e442b6f851d955aa26826` |
| `generated/documents/paper-pilot/sec-corpus-ccadaf2cc3dc17d84c32c7584c51d8ff6647fec15731f8859dbfcf384492f40a.tex` | `e7dfb7e04755639102cede50c184318983b777f1` |
| `generated/documents/paper-pilot/sec-corpus-e03eea7ca5212690e6c8688613ffc779bdd5532767cbc7666c5d793e65ac736a.tex` | `97b6e549f8646c14e13955f3b5e59626627044be` |
| `generated/documents/paper-pilot/sec-corpus-e0a19014dbed30aff53736f45b318af6967be96d520caa5705e8a13224d8638c.tex` | `da4d54b8f4a1c2e5288a0dbd5c46fc6c699eda70` |
| `generated/documents/paper-pilot/sec-corpus-e48542db5f1c61330a35173e05806128525317e6ce8ffd18ef5f94ba6aedacbd.tex` | `a9c4c68817e754382a2ad34f360e7a96c702baae` |
| `generated/documents/paper-pilot/sec-corpus-eea4dddbe8aed24797df61b6a847991fc35c9378d1d9ecb7d33e6a49a19c1045.tex` | `002d9ce7d3797ccbb7f862cf21d7b3e88972b89a` |
| `generated/documents/paper-pilot/sec-corpus-f7004a794f333342784e046c9bff29fcc271875fce263ade7a39a1ce8f67be12.tex` | `d797b81cd35faddbdb77fe7fea11a69dc495c158` |
| `generated/documents/paper-pilot/sec-corpus-fbe331aea2cc122bfa628427e0a635954e7c0c746eaf4998b16b9de8cea66725.tex` | `2971416f6615ca4623b1b92ab801ad3aa6ec2701` |
| `generated/documents/paper-pilot/sec-corpus-fdb9e3579ed039f07f7fd7985d0975e3158ba73720214541b54a40e7291bec5d.tex` | `dc67bc3c1c1b416b386fbf9a69e7a80681c99ba9` |
| `generated/documents/paper-pilot/sec-corpus-fed8b383ac7fb44f53bf22f232046918c8148c8bb35e32d81397a7927900212e.tex` | `e1cc3f44d7f07743c772b23c808b3a00c95aeaf3` |
| `generated/documents/paper-pilot/sec-epistemic.tex` | `dfb30a71c63118901bad22cc9ea4af8d9485e030` |
| `generated/documents/paper-pilot/sec-fixed-points.tex` | `256addd9e78c4fe080de2507a65de418488143f4` |
| `generated/documents/paper-pilot/sec-flow.tex` | `1a78dc4cb2edfe6240d40783c25edc0af38c70dc` |
| `generated/documents/paper-pilot/sec-generators.tex` | `af0f8dc4657ca8e6d15f43ae20d36a356b55ead4` |
| `generated/documents/paper-pilot/sec-good-wise.tex` | `ebb752152fbcaf322759ef7f253624ab621307e7` |
| `generated/documents/paper-pilot/sec-goodness.tex` | `0b08dcbd81f4fd91960f6e72077ba8286effedff` |
| `generated/documents/paper-pilot/sec-hip.tex` | `5f61250f1320f33e08896cde1b2d9f92e6069dc0` |
| `generated/documents/paper-pilot/sec-log-andreoni-joint.tex` | `503cc3699a946fc6ea4b2048d535e648c50a29ed` |
| `generated/documents/paper-pilot/sec-maintenance.tex` | `678ff019a95ec2f62eff8a01012b3490fbc8932e` |
| `generated/documents/paper-pilot/sec-nonnormable.tex` | `47c14f154f3b509989545b1e3379b025c0b6239d` |
| `generated/documents/paper-pilot/sec-null-verdict.tex` | `ac198e8c959a25c067ddba37c1ad186da997f61f` |
| `generated/documents/paper-pilot/sec-ontic-fields.tex` | `e0c0c88c6ed15e583c5933937264ee5625e2ebf9` |
| `generated/documents/paper-pilot/sec-oscillation.tex` | `8e1ab6f47072dde82ec9ba61785c3a2842b1a99e` |
| `generated/documents/paper-pilot/sec-profile-gate-thresholds.tex` | `42848883fb1ecb29427ddea12fb86bfae7ce6eee` |
| `generated/documents/paper-pilot/sec-reading-shadow.tex` | `4d24564f24d4c7860a8fd3841246a07a116d0c43` |
| `generated/documents/paper-pilot/sec-readout.tex` | `bc7cf48c0bd14649c117d597084c11dfdb855bb3` |
| `generated/documents/paper-pilot/sec-say-direction.tex` | `21a05ec3f67d78af620773dde80c8cce27d783e8` |
| `generated/documents/paper-pilot/sec-say-enemy-to-none.tex` | `7ae2609a06b0638666ac3c42b334e4cc0ac2e778` |
| `generated/documents/paper-pilot/sec-say-harm-enlargement.tex` | `d176ea92cb1354422be09006170e568edeaac5a2` |
| `generated/documents/paper-pilot/sec-say-wonder-beauty.tex` | `8c9970a011b7e79099ee66857e9fb610893879e3` |
| `generated/documents/paper-pilot/sec-self-deception.tex` | `22442dd810e06a783a1f944313754ebcd4c94c0a` |
| `generated/documents/paper-pilot/sec-signed-will.tex` | `561e13767590a9bc631edd690de36b22918030c2` |
| `generated/documents/paper-pilot/sec-still-center.tex` | `ab52eec98c28203078073370d351d1d1034ad069` |
| `generated/documents/paper-pilot/sec-two-boundaries.tex` | `a18ae56165bffe1757d01737cb9a02de099aecbf` |
| `generated/documents/paper-pilot/sec-witness-functional.tex` | `c3912abf2be60583f1edbc9613be58ded17e7106` |
| `generated/documents/paper-pilot/subsec-anchor-internal.tex` | `916a62ebd14123f4c11fc8e00ac9b931014c3831` |
| `generated/documents/paper-pilot/subsec-anchor-overlaps.tex` | `2b2f9c90c37ef4c84954567f7f5f40a48a3a4840` |
| `generated/documents/paper-pilot/subsec-anchor-second-foot.tex` | `60b611826bfafaa07b7d364ca5bf3441efbd1866` |
| `generated/documents/paper-pilot/subsec-artifact-buildables.tex` | `e5808a95cea580f67eceb78c712b560ba4cbde60` |
| `generated/documents/paper-pilot/subsec-artifact-directive.tex` | `2207203cd55f509d93b57f10cb2b993263948844` |
| `generated/documents/paper-pilot/subsec-artifact-refusals.tex` | `3428e169b6f5427e5ac002eea3cc0e25a917beb9` |
| `generated/documents/paper-pilot/subsec-artifact-theorems.tex` | `1caba7cb9fde6d2631a4d2b3ae4df502731377e7` |
| `generated/documents/paper-pilot/subsec-artifact-wills.tex` | `09737e74b7d60f5b287db06bb02ef60cb5814f2b` |
| `generated/documents/paper-pilot/subsec-bd-darknesses.tex` | `1d91ba6caed29b33f0d0c1f0872d4e734082b406` |
| `generated/documents/paper-pilot/subsec-bd-edge.tex` | `4eb64bb5ce6c65ecfaf6af197b4ee3add3612cbd` |
| `generated/documents/paper-pilot/subsec-bd-ratio-rate.tex` | `04ee2e2fe5721981202615da07c9100b3f3fa9bc` |
| `generated/documents/paper-pilot/subsec-coda-close.tex` | `09feb8dfb2bb4a2e8f55e3561af8e326048f1c0e` |
| `generated/documents/paper-pilot/subsec-coda-tenses.tex` | `424e827866f8846b89ae9f4b0f13e587585c935f` |
| `generated/documents/paper-pilot/subsec-coda-wall.tex` | `0204e8bce43cdd50cbfbf15b47861055124702ac` |
| `generated/documents/paper-pilot/subsec-coda-words.tex` | `bcd4618f3dd707251020fadde3997db6c284b408` |
| `generated/documents/paper-pilot/subsec-colour-span.tex` | `8aebeedb4c90d7462d2d2444f7c6938b004c6af1` |
| `generated/documents/paper-pilot/subsec-conv-forge.tex` | `20b784aa51f42d0e7ab97ee26343f1df28065de1` |
| `generated/documents/paper-pilot/subsec-conv-telos.tex` | `a787eb963ab248a35a7d2e9dcd9f2a852cd390b4` |
| `generated/documents/paper-pilot/subsec-corners-corners.tex` | `79a2f15e996ad76703d66965e44849587256110a` |
| `generated/documents/paper-pilot/subsec-corners-scales.tex` | `a8346b9beffe89a0447ca37e5567ab2a57a6cdfc` |
| `generated/documents/paper-pilot/subsec-decep-Lrestrict.tex` | `bdcd6b01955e0642e381c634a24947504a47cb01` |
| `generated/documents/paper-pilot/subsec-decep-coins.tex` | `a5885508cbe6bedd503c73de6c4fc59cab8a14ea` |
| `generated/documents/paper-pilot/subsec-decep-floor.tex` | `a3cb50fa3e980b6685cd5458e60e3661ca7dc591` |
| `generated/documents/paper-pilot/subsec-decep-recession.tex` | `c43a25dae7adc9683b41a984e2c56dfca87dee83` |
| `generated/documents/paper-pilot/subsec-decep-second-prediction.tex` | `d08566b2735956f9e5c871be6b17f21e190734e0` |
| `generated/documents/paper-pilot/subsec-epi-fact.tex` | `cd168f7a917ecee18fa9412858b6a90dfabd1203` |
| `generated/documents/paper-pilot/subsec-epi-grid.tex` | `57f5ac3deebe8dd4b8260ac92039a9c443017450` |
| `generated/documents/paper-pilot/subsec-epi-readability.tex` | `fe40a7be73adf1030717e0ec5265b4b5a2dc2f5c` |
| `generated/documents/paper-pilot/subsec-epi-scope.tex` | `35b18174b3fa8bb0389dd815c31de75863a785c7` |
| `generated/documents/paper-pilot/subsec-fixed-exact.tex` | `4b8f8bd66779a984dbaf1123241cf096d1475f7f` |
| `generated/documents/paper-pilot/subsec-fixed-gate.tex` | `438feb0e2bd3af482ff4ffd2c4a60d6cae8e268e` |
| `generated/documents/paper-pilot/subsec-fixed-latency.tex` | `d77efb2a7bd26dc518e265dcecfc688fe5a4d4c8` |
| `generated/documents/paper-pilot/subsec-fixed-tri.tex` | `a168ea4499438d7ce20ebfc939cffbe889590260` |
| `generated/documents/paper-pilot/subsec-flow-branch.tex` | `7d02fc73f31511f6eb35d137c8a17e010bd7f963` |
| `generated/documents/paper-pilot/subsec-flow-confluence.tex` | `69b077a36742bbac2ff681ffac1928167abbadc4` |
| `generated/documents/paper-pilot/subsec-gen-audit.tex` | `e5c11724a1a569dbcd88bb7af0e9f173329ac6e4` |
| `generated/documents/paper-pilot/subsec-gen-basins.tex` | `2efeb1b44d5c14b1236bb90174067996b0d1a596` |
| `generated/documents/paper-pilot/subsec-gen-covenant.tex` | `8c056b9f661c8530af40e36fd2812d6778acf7af` |
| `generated/documents/paper-pilot/subsec-gen-grades.tex` | `85e352addd0d3aea0920022c9fc376dc553217a0` |
| `generated/documents/paper-pilot/subsec-gen-object.tex` | `7eca6876ec1c93e58d07403c4aa6cc719d9f7b0d` |
| `generated/documents/paper-pilot/subsec-gen-place.tex` | `ed64d5f4880d37f268b6251abd5eb4518d29fea2` |
| `generated/documents/paper-pilot/subsec-gen-posits.tex` | `fade20e72e5a5159cd0c959355d51424142ed87c` |
| `generated/documents/paper-pilot/subsec-good-baseline.tex` | `b09a8282590e20ca9711eee102de579a6a349f21` |
| `generated/documents/paper-pilot/subsec-good-kernel.tex` | `a06122cf64c8f36f5c81132cd7b9a26f74aa4054` |
| `generated/documents/paper-pilot/subsec-good-licenses.tex` | `713bd510245ecf3cf7b732270c46f05270f9564c` |
| `generated/documents/paper-pilot/subsec-good-located.tex` | `74eecf5fc245a41f313106ea0a4192f69229ba33` |
| `generated/documents/paper-pilot/subsec-good-spends.tex` | `84bbbb0e12d654688f364cad0950fbb8d2e77b8f` |
| `generated/documents/paper-pilot/subsec-gw-bottom-left.tex` | `c82a1e1c2a2645f71611b1368d577da0dce4089c` |
| `generated/documents/paper-pilot/subsec-gw-temporal.tex` | `bc739715679156fcc98724b57f0360ba285a4abe` |
| `generated/documents/paper-pilot/subsec-gw-uniqueness.tex` | `7bfca8b127b854d2978d7e7aef7640e8cefcd616` |
| `generated/documents/paper-pilot/subsec-hip-cartel.tex` | `fb3e8fdb34867458a35c37dd79924fb3a693d157` |
| `generated/documents/paper-pilot/subsec-hip-split.tex` | `0fa4c0e9334d24c75f6c970f67dac377e9428559` |
| `generated/documents/paper-pilot/subsec-ledger-branches.tex` | `e2f1b7ea9433e4f8e1c097806cc4905815dbc785` |
| `generated/documents/paper-pilot/subsec-ledger-debts.tex` | `608a24e9e5a2379e2f6ffadb52654d446b641e8e` |
| `generated/documents/paper-pilot/subsec-ledger-equiv.tex` | `04b33c50df1a7fcde30b64d88237081916d06673` |
| `generated/documents/paper-pilot/subsec-ledger-evidence.tex` | `2884ef60f2159524e20b0196d14776ac3993741c` |
| `generated/documents/paper-pilot/subsec-ledger-rulings.tex` | `b22596abddefa5addc2f0949e878f2873ac26c24` |
| `generated/documents/paper-pilot/subsec-ledger-shapes.tex` | `2229dfd398381af629e8afbb8dbbd1eb5a6aba96` |
| `generated/documents/paper-pilot/subsec-ledger-verify.tex` | `5fdcd0cc81e87be53e692024d39cb2ef40b42824` |
| `generated/documents/paper-pilot/subsec-log-concordance.tex` | `fedd4bd2726f411e26a7e5f4b28ea67167fd1749` |
| `generated/documents/paper-pilot/subsec-maint-filled.tex` | `6fe9e3deb10437b1182265b92836fcd05e62a37c` |
| `generated/documents/paper-pilot/subsec-maint-ident.tex` | `9a14266c7caa71ebc4644b1ba44daf34e001d6b5` |
| `generated/documents/paper-pilot/subsec-maint-standing.tex` | `27b00fcaff6caa543247fef67f75ced9c1911a81` |
| `generated/documents/paper-pilot/subsec-maint-stock.tex` | `90de5b321c4815a1c63e363bfc3ed004d495d796` |
| `generated/documents/paper-pilot/subsec-maint-twosided.tex` | `db662e93afc5e7fde96d610ab7adb5b8cc61b00c` |
| `generated/documents/paper-pilot/subsec-ont-accountability.tex` | `72fd4fd517be95ce5891ca1eb62788c79c2d3db4` |
| `generated/documents/paper-pilot/subsec-ont-density.tex` | `b3891cda9ec6a02a5988ba72ea9ab2bb5456991c` |
| `generated/documents/paper-pilot/subsec-ont-loom.tex` | `4c8ca7b2e505b757abe7013da58945a0fa3a5b69` |
| `generated/documents/paper-pilot/subsec-ont-operator.tex` | `a48a9722adf0ca6578624396911b2f8f75736578` |
| `generated/documents/paper-pilot/subsec-ont-opposition.tex` | `2b697a8c1fbadc08e9aa1bd87e0cd9682fba35aa` |
| `generated/documents/paper-pilot/subsec-ont-zeros.tex` | `27caf0de0ffbd74cfe2124fe5545ec225245f53d` |
| `generated/documents/paper-pilot/subsec-osc-dag.tex` | `5bed4cd5d5c53a6b5dfe6d1f4ed5b2ea9237d8ee` |
| `generated/documents/paper-pilot/subsec-osc-polar.tex` | `a54dc5b70d47f688335ddafd0c612209b7897e1c` |
| `generated/documents/paper-pilot/subsec-osc-precommit.tex` | `a39e1f670745aafc8603003fc735e5e5ff5d8edf` |
| `generated/documents/paper-pilot/subsec-osc-release.tex` | `72b5ec7c2684b5fb21c2e529773a1f81c273f0eb` |
| `generated/documents/paper-pilot/subsec-osc-soft.tex` | `42e1c28cd3b6c66dde3b2c5285b854067a7417b4` |
| `generated/documents/paper-pilot/subsec-osc-spectrum.tex` | `c86de6472d8cc6bd3d3b9a6e59ca3dde116bbde6` |
| `generated/documents/paper-pilot/subsec-osc-split.tex` | `f92bcb5aff740d6ae6e016b0f5a0cead725c1f52` |
| `generated/documents/paper-pilot/subsec-osc-tremor.tex` | `63a5334e59cefd3edacb264a5903d3a4d9d3f5f0` |
| `generated/documents/paper-pilot/subsec-prof-antichain.tex` | `6136b66a43cb1bda4ace4e763127b87a4dd16201` |
| `generated/documents/paper-pilot/subsec-prof-athome.tex` | `12f8db488531e4243ed8f56419792002fb29f88b` |
| `generated/documents/paper-pilot/subsec-prof-dignity.tex` | `194094063a21341a575f296d2304f45fcf98b30d` |
| `generated/documents/paper-pilot/subsec-prof-gates.tex` | `5219979442da3a9f3f3cd675649eba2a90a409eb` |
| `generated/documents/paper-pilot/subsec-prof-leak.tex` | `6fd4553f253fb451eaa3fe25d56abea746a92888` |
| `generated/documents/paper-pilot/subsec-prof-nonorm.tex` | `74c97c371ac3db146bf0305d3b64a5509eb43a53` |
| `generated/documents/paper-pilot/subsec-prof-order.tex` | `fdaa41a0711f7cbb13cae6bea229aa19f8e723e6` |
| `generated/documents/paper-pilot/subsec-readout-image-kernel.tex` | `8e1e2d39d23d9b25f45d72286b2b3f8909ab7e33` |
| `generated/documents/paper-pilot/subsec-readout-kernel.tex` | `41d9a700456cf5a88232d6b8ccaab99941474b89` |
| `generated/documents/paper-pilot/subsec-rep-content.tex` | `0b057e0f91774224a2bfe9e2034d7f502fb78b04` |
| `generated/documents/paper-pilot/subsec-rep-factors.tex` | `1dc88e07d2c43ecfed0f298f5abee2ed55bf2e17` |
| `generated/documents/paper-pilot/subsec-rep-silencing.tex` | `df2ca501a3e39e799dcd24f0c1d37ac77a6d6a9b` |
| `generated/documents/paper-pilot/subsec-still-deontic.tex` | `f11ab9bda22a0c0f67ffcd90cd4db267c1c84bab` |
| `generated/documents/paper-pilot/subsec-still-hides.tex` | `e08e1bca6ce2a2905b3370509b9203e4282e7000` |
| `generated/documents/paper-pilot/subsec-still-severance.tex` | `d406416e0e5cd8b99b590ef1e55e3fd3faec67d3` |
| `generated/documents/paper-pilot/subsec-still-tenants.tex` | `e265feb33da4267b27c4fdb25e64671c4bfafff9` |
| `generated/documents/paper-pilot/subsec-verd-certificate.tex` | `eca8fe78feed5de77afa89e7f947524e5c534103` |
| `generated/documents/paper-pilot/subsec-verd-null-projection.tex` | `bd06f29cdc1793f5696fd96ff519dff18ee6a492` |
| `generated/documents/paper-pilot/subsec-verd-standing.tex` | `519a20fea195ef2159ee4abb3fb0e692c932fb47` |
| `generated/documents/paper-pilot/subsec-will-faces.tex` | `87ea1d0652cdc587924de38c3740338cafd1ddb9` |
| `generated/documents/paper-pilot/subsec-will-signed.tex` | `fa0b990cb1f6c461035139f89538fa96435062bf` |
| `generated/documents/paper-pilot/subsec-wit-functional.tex` | `bd787762318c09d0c53ff3ea827d894b33e35e0d` |
| `generated/documents/paper-pilot/subsec-wit-gate.tex` | `01022951e3f3479199450fe7413560ad6fa74d27` |
| `generated/documents/paper-pilot/subsec-wit-manifold.tex` | `367a48a7d92ddec48930963c2bf163262599ed05` |

Importer source-list digest: `e3fa37f59b91c9d640737b309e7dcbd72e532fd29d998f6841b0ef117ea111fd`.

Regenerate this page with `python3 -B tools/paper/native_coverage.py`. The maintained capability judgments are in `tools/paper/native_coverage_capabilities.tsv`. After a body-source edit, run `paper import-dry-run --repository ROOT --output-dir DIR`, then `python3 -B tools/paper/native_coverage.py --import-residue DIR/residue.json`. The snapshot records the importer's measured sources and intervals; the page is then regenerated and checked with the other generated documents.
