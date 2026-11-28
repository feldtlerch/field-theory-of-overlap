# Native document coverage

[ADR 030](../adr/030-native-renderings-complete-graph-native-model.md) requires every paper and explainer passage to come from one native source for PDF, Markdown and HTML, and every rendered table to have a native body in each medium by release 0.6.0; a missing-content placeholder does not meet that boundary.

The identities below name measured file bytes, independent of the commit that contains them.

The 11 paper body files selected by `main.tex` and the explainer body are counted with each checked inclusion marker replaced by its generated fragment. Native means content from those inclusions; the remaining body TeX is authored. The paper's derived index and bibliography sections are counted as objects, but their entries are outside the body-word denominator.

## Classes

Each member is an occurrence of its class. Inline forms and objects may be nested, so class rows do not sum to a document block count. Native route names whether a checked route carries none, a subset, or all member forms; native counts measure inclusions in the body sources.

| Class | Paper native / members | Explainer native / members | All native / members | Native route | Basis |
|---|---:|---:|---:|---|---|
| inline mathematics | 1 / 1031 | 0 / 6 | 1 / 1037 | subset | Compared inherited symbols and observed HTML expressions cover selected contexts; `dec:notation:compared-inherited-native-support`, `rec:adr:042-html-mathematics`. |
| tag or handle references | 34 / 651 | 0 / 138 | 34 / 789 | subset | Checked paper tag runs and visible handles cover selected targets; `dec:documents:paper-tagged-paragraphs`, `rec:adr:048-reference-forms`. |
| paragraphs | 50 / 238 | 48 / 76 | 98 / 314 | subset | Tagged paragraph units and bounded corpus slots; `dec:documents:paper-tagged-paragraphs`, `dec:documents:bounded-corpus-slot`, `dec:documents:source-bounded-paragraph-slots`. |
| headings | 0 / 149 | 7 / 14 | 7 / 163 | subset | Plain-titled heading-only corpus slots and unnumbered explainer section headings; `dec:documents:native-heading-forms`, `dec:documents:bounded-corpus-slot`. |
| displayed equations | 0 / 141 | 1 / 1 | 1 / 142 | subset | The explainer's admitted equation unit covers one display form; M055 and `dec:documents:markdown-display-spacing`. |
| cross-references | 1 / 117 | 0 / 13 | 1 / 130 | subset | Checked see references and visible handles cover selected targets; `rec:adr:048-reference-forms`. |
| bibliography citations | 2 / 74 | 0 / 0 | 2 / 74 | subset | Verified parenthetical citations in native paragraphs and the economics box; `dec:documents:paper-tagged-paragraphs`, `dec:documents:native-econ`. |
| result box: definition | 1 / 42 | 0 / 0 | 1 / 42 | subset | A checked result-form slot carries a registered definition header, its actual optional grade and admitted gap, and one plain paragraph child; `dec:documents:checked-result-containers`. |
| tables | 0 / 32 | 0 / 3 | 0 / 35 | subset | A native display table exists outside the body inclusions; M055. |
| result box: econ | 1 / 34 | 0 / 0 | 1 / 34 | subset | The coda box's text and one parenthetical citation form; `dec:documents:native-econ`. |
| result box: theorem | 0 / 30 | 0 / 0 | 0 / 30 | none | No native theorem box is admitted. |
| refrains or quoted refrains | 5 / 17 | 3 / 12 | 8 / 29 | subset | Selected plain refrain units have a native route; M055. |
| result box: statement | 0 / 12 | 0 / 8 | 0 / 20 | none | No native statement box is admitted. |
| list items | 0 / 11 | 0 / 6 | 0 / 17 | none | No native list-item block is admitted. |
| result box: proposition | 0 / 17 | 0 / 0 | 0 / 17 | none | No native proposition box is admitted. |
| formal notes | 0 / 0 | 0 / 12 | 0 / 12 | none | No native formal-note block is admitted. |
| result box: corollary | 0 / 10 | 0 / 0 | 0 / 10 | none | No native corollary box is admitted. |
| result box: remark | 3 / 10 | 0 / 0 | 3 / 10 | subset | A checked result-form slot carries a registered remark header, its actual optional grade and admitted gap, and one plain paragraph child; `dec:documents:checked-result-containers`. |
| lists | 0 / 4 | 0 / 2 | 0 / 6 | none | No native list block is admitted. |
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
| tag/handle | 130 | 1 | 131 | not yet | The slot has no tag or handle run. |
| heading lead-in/context | 110 | 0 | 110 | not yet | The slot does not compose an arbitrary lead-in. |
| math: one symbol | 100 | 4 | 104 | not yet | The slot has no mathematics run. |
| emphasis | 68 | 35 | 103 | yes | The slot carries emph style runs. |
| math: compound | 89 | 1 | 90 | not yet | The slot has no mathematics run. |
| strong | 23 | 19 | 42 | yes | The slot carries textbf style runs. |
| other reference | 37 | 3 | 40 | not yet | The slot has no cross-reference run. |
| prose macro | 21 | 19 | 40 | not yet | The slot has no prose-expanding macro run. |
| display adjacency | 39 | 0 | 39 | not yet | The slot does not compose an adjacent display. |
| plain prose only | 4 | 12 | 16 | yes | The slot carries text runs. |
| layout hook | 13 | 1 | 14 | not yet | The slot does not carry paragraph layout hooks. |
| en-space | 0 | 6 | 6 | yes | The slot carries the named en-space intent. |
| other spacing | 5 | 1 | 6 | not yet | The slot admits only named en-space intent. |
| citation | 4 | 0 | 4 | not yet | Citation is not a corpus-slot run. |
| other command | 2 | 1 | 3 | not yet | The closed importer refuses unclassified commands. |
| structural artefact | 2 | 1 | 3 | not yet | A counted run may be structural text rather than a prose paragraph. |
| code mention | 2 | 0 | 2 | not yet | Opaque code is not a corpus-slot run. |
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
| prose macro | 14 |
| other reference | 2 |
| layout hook | 1 |

| Document | Paragraph members | Native | Using only admitted forms | Authored using only admitted forms |
|---|---:|---:|---:|---:|
| paper | 238 | 50 | 12 | 1 |
| explainer | 76 | 48 | 51 | 4 |
| all | 314 | 98 | 63 | 5 |

Of the 4 authored explainer paragraphs using only admitted forms, 3 lie wholly within admissible intervals from the [importer's dry run](../adr/053-whole-corpus-import.md). This retained snapshot lists explainer intervals; the importer source report enumerates all 12 body files.

## Importer blocks and refusals

The importer owns block splitting and diagnostic refusal counts. Its counts below differ from the lexical paragraph and word measures above; neither measure substitutes for the other.

| Kind | Fully decoded | Refused |
|---|---:|---:|
| abstract | 0 | 2 |
| display | 0 | 23 |
| economics-box | 0 | 33 |
| epistemology-box | 0 | 1 |
| existing-native-inclusion | 110 | 0 |
| heading | 151 | 2 |
| list | 0 | 2 |
| paragraph | 28 | 232 |
| refusal | 0 | 12 |
| statement-box | 0 | 20 |
| table | 0 | 33 |
| theorem-container | 1 | 113 |

| First refusal kind | Outer blocks |
|---|---:|
| `unresolved mathematics` | 119 |
| `unsupported result child` | 47 |
| `unsupported environment econ` | 33 |
| `unsupported environment table` | 33 |
| `unsupported environment theorem` | 30 |
| `unsupported environment statement` | 20 |
| `unsupported environment equation` | 19 |
| `unsupported environment proposition` | 17 |
| `unsupported command \\gloss` | 16 |
| `unsupported command \\formalfoot` | 12 |
| `unsupported command \\refrain` | 12 |
| `comment in content` | 10 |
| `unsupported command \\zcref` | 10 |
| `unsupported environment corollary` | 10 |
| `unsupported command \\appblock` | 9 |
| `unsupported command \\paperrefrain` | 9 |
| `unsupported environment center` | 6 |
| `unsupported command \\gradeword` | 5 |
| `unsupported command \\see` | 4 |
| `unsupported environment align` | 4 |
| `unsupported environment serieslist` | 4 |
| `unsupported command \\addcontentsline` | 3 |
| `unsupported command \\auditnote` | 3 |
| `unsupported environment lemma` | 3 |
| `unsupported environment postulate` | 3 |
| `unsupported result header` | 3 |
| `unsupported command \\gateway` | 2 |
| `unsupported command \\hypersetup` | 2 |
| `unsupported command \\registername` | 2 |
| `unsupported command \\texorpdfstring` | 2 |
| `unsupported environment abstract` | 2 |
| `unsupported environment itemize` | 2 |
| `unsupported environment xltabular` | 2 |
| `unsupported command \\GenerateBranchLedger` | 1 |
| `unsupported command \\GenerateConcordanceE` | 1 |
| `unsupported command \\GenerateEquivalences` | 1 |
| `unsupported command \\GenerateEvidence` | 1 |
| `unsupported command \\GenerateLedger` | 1 |
| `unsupported command \\GenerateRulings` | 1 |
| `unsupported command \\PaperNeedLines` | 1 |
| `unsupported command \\PaperParagraph` | 1 |
| `unsupported command \\hfill` | 1 |
| `unsupported command \\papervirtue` | 1 |
| `unsupported command \\setcounter` | 1 |
| `unsupported command \\texttt` | 1 |
| `unsupported command \\verb` | 1 |
| `unsupported command \\virtue` | 1 |
| `unsupported environment epist` | 1 |

| Explainer admissible interval | Stopping condition |
|---|---|
| 608–639 | `documents/paper/explainer/explainer.tex:640 Paragraph Unresolved` |

## Coverage by reader words

| Document | Native words / all | Word share |
|---|---:|---:|
| paper | 2478 / 28919 | 8.57% |
| explainer | 4062 / 8601 | 47.23% |
| all | 6540 / 37520 | 17.43% |

## Per-file detail

Word tokens count literal headings, captions, table cells and prose; they exclude comments, blank lines, preambles, command names and keys, math notation, reference and citation labels, and macro expansions. Multi-line mathematics and TeX-produced prose can escape this lexical count.

| Document | Source | Native words / all | Word share | Source blob |
|---|---|---:|---:|---|
| paper | [`documents/paper/parts/front.tex`](../../documents/paper/parts/front.tex) | 67 / 2163 | 3.10% | `50a5b7d775f7edf5aaabcf60839ea4b632690954` |
| paper | [`documents/paper/parts/partA.tex`](../../documents/paper/parts/partA.tex) | 240 / 3944 | 6.09% | `111ff93df2b9b5687e12489333df2c4136ed837d` |
| paper | [`documents/paper/parts/partB.tex`](../../documents/paper/parts/partB.tex) | 394 / 6180 | 6.38% | `ea295784c12ae6b789fc0cdb8e44feef3c914fe8` |
| paper | [`documents/paper/parts/gateways.tex`](../../documents/paper/parts/gateways.tex) | 71 / 863 | 8.23% | `1c896b8f61bdbf1ff07caefff5bcb974e0e0fbf9` |
| paper | [`documents/paper/parts/partC.tex`](../../documents/paper/parts/partC.tex) | 173 / 2569 | 6.73% | `71e0b3beadef7b0b3ac29eadb6c09c908ae3c4e3` |
| paper | [`documents/paper/parts/partD.tex`](../../documents/paper/parts/partD.tex) | 327 / 2690 | 12.16% | `f37c74b82c09fe923825bee9d0a66f0335e58b53` |
| paper | [`documents/paper/parts/partE.tex`](../../documents/paper/parts/partE.tex) | 117 / 1103 | 10.61% | `51504586122c857a3babb130b380ce8f08661bad` |
| paper | [`documents/paper/parts/partF.tex`](../../documents/paper/parts/partF.tex) | 210 / 2570 | 8.17% | `3ac8a359607d1230c8f16e2516ae72bedc7ece5c` |
| paper | [`documents/paper/parts/partG.tex`](../../documents/paper/parts/partG.tex) | 0 / 1369 | 0.00% | `affe4e9abf3c661d94e9efbfcfab29c4e015c844` |
| paper | [`documents/paper/parts/coda.tex`](../../documents/paper/parts/coda.tex) | 463 / 992 | 46.67% | `f32fad8baa9a806cb745c984509a53ebdad356f0` |
| paper | [`documents/paper/parts/appendices.tex`](../../documents/paper/parts/appendices.tex) | 416 / 4476 | 9.29% | `d523da048c11df501801d9c49bd4ff679f588ebb` |
| paper | Total | 2478 / 28919 | 8.57% | — |
| explainer | [`documents/paper/explainer/explainer.tex`](../../documents/paper/explainer/explainer.tex) | 4062 / 8601 | 47.23% | `4799beb3cdb222d60466b0a4dc51e5963d630be6` |
| explainer | Total | 4062 / 8601 | 47.23% | — |
| all | Total | 6540 / 37520 | 17.43% | — |

## Limits and regeneration

This source inventory cannot determine whether native text is still compared with retained wording, what a TeX macro expands into as prose, the printed words of references and citations, or whether a rendered link or object is correct. Mathematical annotations and derived index and bibliography entry text are not body words here. The form classifier reads lexical spellings and nearby boundaries; it cannot prove importer admission, source correspondence or complete rendering. It is not the PDF-extracted word comparison.

A later inventory can take its block and form boundaries directly from the importer's residue and leave only word share to the lexical reader. That would remove the present duplicate boundary interpretation while retaining the source-word measure the importer does not provide.

Input identities are Git blob IDs of the measured bytes. The importer source-list digest is SHA-256; its source digests in the snapshot bind the diagnostic measurement to all twelve body sources.

| Input | Blob ID |
|---|---|
| `documents/paper/main.tex` | `06bf235acb58b61df74058a8411e6b64a84d2bed` |
| `documents/paper-build/sources.tsv` | `03eb4406b96f3f730b7b4113b9306983b2e88ad3` |
| `generated/documents/inclusions.tsv` | `22ce5e66214247d13b3f0467e53f08e3a074dac9` |
| `tools/paper/native_coverage_capabilities.tsv` | `7da97678783029284fe58420d572a230d7b46326` |
| `tools/paper/native_coverage_slot_census.json` | `56b8208b5d381565349f5cddb23e54d4352e09bb` |
| `generated/documents/explainer-pilot/eq-explainer-overlap-flow.tex` | `b85e6aad8526aac08e02ea0bcf591bedf9fc060e` |
| `generated/documents/explainer-pilot/sec-coda-record-limit.tex` | `a65badd079a35732942e07e0142456f85c0b96f3` |
| `generated/documents/explainer-pilot/sec-corpus-0ed7d51c0403b52192167aa869f181a87971c8ac911012a7a340c56889b5ccdf.tex` | `6019d1e05e9c7d2ea23503cf60077d4e3b8638c3` |
| `generated/documents/explainer-pilot/sec-corpus-1142116b3ee4efb9eaf4f79b22870c603648dd5a82fa61f915906e0ab4a91d29.tex` | `9bec7b67650e21e08b05bd6b1966ad76d009e862` |
| `generated/documents/explainer-pilot/sec-corpus-188a1e2d7eb2e8efa89d78b3df12090f1be3d073b5ce81daac14e74380efa5be.tex` | `d32a2f710bd8987ccfd86dff43e0317f7b36a7f1` |
| `generated/documents/explainer-pilot/sec-corpus-2a264d0e81e568c1107a0c7d1ebbd8327927a308d24fa8f004e1449eda8d2334.tex` | `5d92ff8d90a6452a23a893d2b2e0e117f298f47c` |
| `generated/documents/explainer-pilot/sec-corpus-334625febf447c86feca7b23b14daac28b1cedd057b284ff61d277d8ee6cf8b9.tex` | `f5c7a9f2dacfff9d1a3b3bd78c3d07f91cdac690` |
| `generated/documents/explainer-pilot/sec-corpus-369d10cf18e43c260ab975f856b67ce2c70f220c63dd181c927eb9141d9a711a.tex` | `aeb096d78b7c66d77b75f5f27a95797f0a40de69` |
| `generated/documents/explainer-pilot/sec-corpus-39fab9b938b08d283418e3cb89e8264d90f3936749b9f121759775a635c5794e.tex` | `27c1b5fd24a0b97f8c178eb3e051eb9446ac6e9c` |
| `generated/documents/explainer-pilot/sec-corpus-3d127255a74b5def490a41a9f1bb9ab0fad2422b2e411972422ed445d0da3864.tex` | `cd9f0478a12b9a1f93de13cae9bfa6ab06476f68` |
| `generated/documents/explainer-pilot/sec-corpus-3e62bb745cfe9128b53ee84ec560116f932e30fe790bd7decd1e3164586be219.tex` | `28bf171f51534db50065bdc43de94a4f0e02517a` |
| `generated/documents/explainer-pilot/sec-corpus-478c97d19e4dce39fc6525c940a7676d1448723bff458abd65177e97bb558b58.tex` | `6159a45013a9157f687ae98c45d71988fd09c85d` |
| `generated/documents/explainer-pilot/sec-corpus-48d73ae4e6a7a55c6f3ed07ce895d0f3609134039e37f4c530f708490a17fbd4.tex` | `378b703bb00e78ba73fba6940fc9acc626f0288f` |
| `generated/documents/explainer-pilot/sec-corpus-5e9b9010e39a0c3bf8b9a182ae54992953e82cefd57abcb8a47497b9d98a817b.tex` | `e8db82517f1a3c359f0b2fd1d06e7b5979e5593d` |
| `generated/documents/explainer-pilot/sec-corpus-66e9a333b1cb0a063627721ae4e0517a2963d2e9f748dab507300ac843be8507.tex` | `101f9b70fb68253e70076d417013f86db886d928` |
| `generated/documents/explainer-pilot/sec-corpus-6801be34d94014711ff960b8e4e79c155cafbd0d5a0178a6512cb68e696a778d.tex` | `22def9b7ab37e26ea8e20729fdf86383dd1885e8` |
| `generated/documents/explainer-pilot/sec-corpus-794b16a09766042afc73d04a6c4e7dd5b7a14497c72e3fe182c459637527a2bc.tex` | `ecca09fb4220fe105fdecf91dfc548513d39de04` |
| `generated/documents/explainer-pilot/sec-corpus-7e0f0c5c635ebfe47cfdf887e5bff7a388050d8fa2178a607f31a9a7ce75251a.tex` | `e1da204ee3a5e1bddd58eff4a6eee4ffb6e1d1c2` |
| `generated/documents/explainer-pilot/sec-corpus-808c89283b28f05402f6e2c5070021c9c2a2069a6a7cb0b519c3fc483d1eeeb3.tex` | `fa53a79774d3023c017906d991632f9899afac73` |
| `generated/documents/explainer-pilot/sec-corpus-8496a0f6fb52c29c4c4dcc183768edf0ea1b64cbb44f4af5c2e6e12154065abd.tex` | `21ec333974d7c853348b500781a88dd6548d1b00` |
| `generated/documents/explainer-pilot/sec-corpus-8a7eab86fd18fd4f5bc022f6d61825f47202b2ee0e53c3528a2ea67aa17420ac.tex` | `77c1e19ef03a118cb07e6caf69e6b8cb8e09c991` |
| `generated/documents/explainer-pilot/sec-corpus-8def5490d6adbe861986d016022c6b4e9aadc2bc4c3c87d67e86ec77566699df.tex` | `803bec8a20f5366eab03ee867e4ec358cf64ac1e` |
| `generated/documents/explainer-pilot/sec-corpus-935ed2d8bb5634323c6b4d49cdaa5a987e9030903d4bd24fe76bf593822f9b8f.tex` | `a35cda3e29cdaa87c6e5f73c2ba2b55fe06c2800` |
| `generated/documents/explainer-pilot/sec-corpus-9dd35905179700015737ac881d95a6935c16df0143f736cac13af096a3cfae2c.tex` | `c223c3e5326c9e32c617ec394d78e89202686be0` |
| `generated/documents/explainer-pilot/sec-corpus-b37dcf6065b4401738c6b0757bc45c7feacdf261e6d9cbc7a543b30f51009b8e.tex` | `8def84bfd249074c3e430b62bfaa0583101e834b` |
| `generated/documents/explainer-pilot/sec-corpus-bc42830ca6e38ec193586acac66421295cde68ce781b4ab850125fe250e3b1bc.tex` | `79b53f4ee03ea7d4587cad6f57150bd4cbd2a972` |
| `generated/documents/explainer-pilot/sec-corpus-c3d10eb418b202691595690177aa7ee17a975e33f9528b718b1a62ac32481409.tex` | `38e3de48f3802692ebfa0fca9af1bffbf7e25388` |
| `generated/documents/explainer-pilot/sec-corpus-c4e962d1676d4b147cb072e46e9e43cfad7d451a2ef9ed48b2e142adf569f19c.tex` | `7f05404423d7c8366a629562566101c471ec19bc` |
| `generated/documents/explainer-pilot/sec-corpus-d1064c21a49b6a7d2670015e26d121dd84d7dde30ae908149d300caa26495b60.tex` | `68aac6b6e9573984b96968518ee3e2e71e57ee1a` |
| `generated/documents/explainer-pilot/sec-corpus-d432b639ab2edd8cd9435b6b19c2479d2fac478050775af0b971625600f4f6cc.tex` | `878256d0c24ceacc435fa9d03eceb411d56bec99` |
| `generated/documents/explainer-pilot/sec-corpus-dfa5c0fae8e115535ad532dab1e53a376172bd3d1b4e9b823b0d11b3db0ed83f.tex` | `4c9e44a828fde805057fcab6fdf6116d71c0b703` |
| `generated/documents/explainer-pilot/sec-corpus-f09778e737bc3be354d2c31a514d9c624bba172b617d9ec24de84c3bd07ac05f.tex` | `1b6b60aa48250a534f36d4167ce920e8767d6ff3` |
| `generated/documents/explainer-pilot/sec-corpus-f5d0bb51f9235f526ee78a6dbbdad7071dd71a2e9f1e1c0465cb7ca02774e545.tex` | `e7647791e46df85231707d21d7d03d52439da7df` |
| `generated/documents/explainer-pilot/sec-corpus-f8dbbda152ed6df98dba80237054d76db6802d8ac31113377c8f27ab326512c6.tex` | `f867a3354547fac1b1da521f09e709a3456938a0` |
| `generated/documents/explainer-pilot/sec-corpus-fceb57e5bb1b60ec56a3a2a5d866ab819e54bac11c172e43a9124fa65348ad3d.tex` | `04df510797b8fd1064f66b2fe4ca931f5aee8add` |
| `generated/documents/explainer-pilot/sec-explainer-accountability.tex` | `288faebf96c340e284e83cb1a248ca936cb0024f` |
| `generated/documents/explainer-pilot/sec-explainer-edge.tex` | `18d7a7134f02fdd2652e5db12039e29e11a10f8b` |
| `generated/documents/explainer-pilot/sec-explainer-falsifier.tex` | `599a6582f99a47566b551db244fab78d80820ff4` |
| `generated/documents/explainer-pilot/sec-explainer-log.tex` | `be7307dda2247ed163c7badb33ae783098eb25a3` |
| `generated/documents/explainer-pilot/sec-explainer-plain.tex` | `dbc811c11427ce161a883be934582a4ed7473b09` |
| `generated/documents/explainer-pilot/sec-explainer-two-feet.tex` | `73c37637360a11a5ca8720d71c91d856bd6fcf66` |
| `generated/documents/explainer-pilot/sec-explainer-verdicts-lives.tex` | `c200aa0f4b1936e0ffdda035ef6a4bef1a5233d5` |
| `generated/documents/explainer-pilot/sec-say-direction.tex` | `3c7f5590a578c5dcced2cebf2f856faff2f677df` |
| `generated/documents/explainer-pilot/sec-say-enemy-to-none.tex` | `24799d78631c1e1fbb6bd57e83b5fa9b49d78995` |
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
| `generated/documents/paper-pilot/sec-boundary-ratio-rate.tex` | `53b2cee7819403c753f604a395517dd07dc9266b` |
| `generated/documents/paper-pilot/sec-coda-audit-bottoms.tex` | `54dd9cce20c26390e517c3a16e8227e008988439` |
| `generated/documents/paper-pilot/sec-coda-eight-words.tex` | `db01f1b2c4f4f0d5a03d3355fd11dca3877aecb0` |
| `generated/documents/paper-pilot/sec-coda-flourishing-pole.tex` | `ff6de3c59c37ec44d9f485e3aa211049f539e90c` |
| `generated/documents/paper-pilot/sec-coda-record-limit.tex` | `4e692f961a84b1c7e31b17aa300249dd742057f6` |
| `generated/documents/paper-pilot/sec-coda-whole-field.tex` | `9a1406a274eef4ae74b9af51d7880160bde5bc7c` |
| `generated/documents/paper-pilot/sec-corpus-0b37f6d51bb0a248c356dbec6e053ab728b9a5e4826545f090a3afccccfe233b.tex` | `48858a94172e786502ff89f609b221b67ba101dc` |
| `generated/documents/paper-pilot/sec-corpus-1086845ced6d4e17e36cad32257104c0b54f767a6e96d3be0e7358ceea5fa225.tex` | `d5b81cd71de8977b2d25b8ba67a66aef707a3961` |
| `generated/documents/paper-pilot/sec-corpus-187ab77d588649ec2c10ec5afc4837d36e3a05d5ff2b5d678eedb3c18d569bc3.tex` | `b9c9132be9869aeda76d3697b47320689dde278f` |
| `generated/documents/paper-pilot/sec-corpus-197e8e933d3b6b019d64348055f64d05742fbff8311b2ef127b0cf8e312e7637.tex` | `02b1512aa103ceebd6df3fb68132b71fc5abee73` |
| `generated/documents/paper-pilot/sec-corpus-19d2c353dd55a9c09d23f64fe041b61ba569dd28bba3420e5812714f15e82d5a.tex` | `4a1571dabb00be53eb5a25c701ae07c0a10ad0cf` |
| `generated/documents/paper-pilot/sec-corpus-1a5756652ef94fe35cb4036c7b7d8053325c9fc650bf50a62e4e2e5d41d80911.tex` | `4ce3d81790751dd09aa62f0dc0af30aefb08f707` |
| `generated/documents/paper-pilot/sec-corpus-1fa53c75281e0db767104e2b5a7e3861c27680c45f84b84e08189b6822f71b3e.tex` | `64e6d7defda4bfceae90c46c449c157fd3a89e7c` |
| `generated/documents/paper-pilot/sec-corpus-2d487e295ab1aeead56018476f467559d4aa7dcb459976bec2c9dd3ad12fd26e.tex` | `61d9a7822b05c64414803f1999c485ad518707a4` |
| `generated/documents/paper-pilot/sec-corpus-2f7d20b9ca7833bab8dfe8c68aa1bcfa08bc02ff695f9d4c4db91a53b666bd49.tex` | `def7170baa89d6584fa7a5de30995ca8f1efcfe0` |
| `generated/documents/paper-pilot/sec-corpus-3182318e7c5155f8c401ffc30bf20253a4676aaabb9b5433a1dee127cb03c50b.tex` | `c3691db4cbfaa49f1b5034624f23b3abf6fb5f97` |
| `generated/documents/paper-pilot/sec-corpus-350b6f499f76b74ea938d33d02a6ec4f15aa9abefd4da38d03ef3b29ea2232a2.tex` | `3a52e7ea2d4925c5455bfa6695beb1e644e8617d` |
| `generated/documents/paper-pilot/sec-corpus-370498fbff99834750708dbeb52221583a4099a08d664998be4d1e65c2b71b2b.tex` | `b0c4aae084c477ca368d80622a5382902b290a1b` |
| `generated/documents/paper-pilot/sec-corpus-43cada34fdd2e70a02d6f5898e3d98218502f790ea7e3a2775490a8c55b22ce4.tex` | `45a63558ba214114d0a860474b412177bf92e466` |
| `generated/documents/paper-pilot/sec-corpus-478f7b53a8f410e87e1f90318b778a8895c72290e1b0ae162db48261cfd38af6.tex` | `f87af4e2a28b4c201f47fcc88a9877fe4f0649e8` |
| `generated/documents/paper-pilot/sec-corpus-4a37a6d8aa9d19a6e2a31eaf150f7d3884609430ceeefa33a083de6b6dd0d926.tex` | `c590d539377f51b1a7a5de18e2c6653fc3fa89b8` |
| `generated/documents/paper-pilot/sec-corpus-4c02b509e243d843df684cce3e9532aeb4a5cd7eb8745ec0a0a5b0c44077c81d.tex` | `17aaeb92d27e000474d35b761c9e055130846d9c` |
| `generated/documents/paper-pilot/sec-corpus-4d7630720de32d5fc52dd420a5b3ccd7b4ef9a628803ea29c8033337b0561d6d.tex` | `e47d123e4777943eff3a1b01c9c22cf464fbe610` |
| `generated/documents/paper-pilot/sec-corpus-4f0ad44fc4499efe28aef6d8e771a583180930468a6f96759d934658198de85a.tex` | `88e979bb259ea6abf77de840a7c28e9a7671b81f` |
| `generated/documents/paper-pilot/sec-corpus-565d159b36f121edeb76f77c8bf5862f6c8103b9322c9bb9c9f7e316c0977832.tex` | `489aa1c26306f677fb692287b5781a93e18bc601` |
| `generated/documents/paper-pilot/sec-corpus-5e1403bd25c394d471f393d341c81f18533adcd4c4ce03a2f81a6128f73abcf3.tex` | `0eb35a38391f44dc238d5cff369c3979dfd22822` |
| `generated/documents/paper-pilot/sec-corpus-65be354c9f3a384ec389189815d822527b965f891d40f7abf443a06e6c3aa658.tex` | `99b4d4a271e9aaf75430493f8a78c76208288a49` |
| `generated/documents/paper-pilot/sec-corpus-683c8feef7d5b39656777fc25a7e382c0df79376e784fc37b1eed8a7d18db7ef.tex` | `f98c0496d984383d31314b910ebd451430c74d9f` |
| `generated/documents/paper-pilot/sec-corpus-6b7a2d7c2a868cbb633359f9c154e4cf37717f44473a23cddfc2a45def49a223.tex` | `18e4b66fb39c84b63dca2720d3ec5b8a6d644113` |
| `generated/documents/paper-pilot/sec-corpus-796f14ed1ec545ea0fec6f924f28b1c96bdd41c9df9904f0c73c98cbd6548195.tex` | `bf07e7d5b9915349ee3186f31b2425bdf4f22dbd` |
| `generated/documents/paper-pilot/sec-corpus-7faea6a4af0595c600c0879cfcca4a37b51f0b766b62a775e8a0d370227f57f1.tex` | `9d5469b6f44e26d8f3a2f488723661fd8e466313` |
| `generated/documents/paper-pilot/sec-corpus-85649d76c93f474eda42913fa1520661a839480050e2fe144e3df1d35d9607fd.tex` | `603bf2dc7297b7a04ed03e4ca8c1022054cb53a0` |
| `generated/documents/paper-pilot/sec-corpus-89ef78a7c24e1e0a83a03a805f38149586f13c7e07c9164c30ddec4c7bb34fed.tex` | `0839de2bfbd464230b74543ec8769caa4f5b1808` |
| `generated/documents/paper-pilot/sec-corpus-9b22c7c3130050393a61ef5f6adad59f569c1e5bfa516641ea9c45539ef58be1.tex` | `121531be1305180c154d773a8e99944b236c07b7` |
| `generated/documents/paper-pilot/sec-corpus-9d0f227f8870fb8aeccfdf6886fe16df10b1a60c1a2dcff55b4614487c9bc076.tex` | `4de595da5e1612ce74b15d3e57818e511878552c` |
| `generated/documents/paper-pilot/sec-corpus-9deb6f3bbd6f4b832bab543f523f48fba25f98aedcc76f8d1178bd0547992839.tex` | `7ad84d0f9637d0abde6bb8cd50b4e9c84563bf04` |
| `generated/documents/paper-pilot/sec-corpus-a7f8035a8087a18e66add3a1d6b09cbc2d90ae6484310747a839e1ddb58aa0b2.tex` | `1d192f7f2bc88d281531806645c5a21aee50644e` |
| `generated/documents/paper-pilot/sec-corpus-a8219d682b98d1675980ef717c8b7a1be2bb95470417e78568ca882123262a12.tex` | `7ea88ccacb8a131439008346f18ac7103aabd111` |
| `generated/documents/paper-pilot/sec-corpus-ab44863d50a73da1af9b95e182f31ffe7634be57609edf59323b0b6f18ecb394.tex` | `217b6f61a99a996d5de4ec2b73a8994b021dbe33` |
| `generated/documents/paper-pilot/sec-corpus-b27235d8289bed56d9238af7a089b4dd44612c780b508ee99848ccd00114a833.tex` | `08c0a2e0a66c7669c62dc84efe51a5f40c050a6b` |
| `generated/documents/paper-pilot/sec-corpus-ba5d4f2c2548b57880b3a20aca1a292630d976d98088bda79ad655f933f64ad0.tex` | `80ad3d7fb410efb5981bb49f03a5d92976a0273d` |
| `generated/documents/paper-pilot/sec-corpus-c04144515892475c87c487006baf0db5e6b3084a4ee5c2a191961e45b029f5db.tex` | `10849cd9957b44bfbf181f2d8640f292b77e0b53` |
| `generated/documents/paper-pilot/sec-corpus-c62d695d1f446fd1d0305744e78bdcba00566550f586401bfb1881dd1fbee443.tex` | `3d71ddc6788bf4b9400f609c4b85321d937932e3` |
| `generated/documents/paper-pilot/sec-corpus-cb05cbec638f03c3a48929c0e31bae7e8987517271e230a3c168e93edccb82bb.tex` | `99ce85c93cd93b22de0e442b6f851d955aa26826` |
| `generated/documents/paper-pilot/sec-corpus-ccadaf2cc3dc17d84c32c7584c51d8ff6647fec15731f8859dbfcf384492f40a.tex` | `e7dfb7e04755639102cede50c184318983b777f1` |
| `generated/documents/paper-pilot/sec-corpus-e0a19014dbed30aff53736f45b318af6967be96d520caa5705e8a13224d8638c.tex` | `da4d54b8f4a1c2e5288a0dbd5c46fc6c699eda70` |
| `generated/documents/paper-pilot/sec-corpus-e48542db5f1c61330a35173e05806128525317e6ce8ffd18ef5f94ba6aedacbd.tex` | `a9c4c68817e754382a2ad34f360e7a96c702baae` |
| `generated/documents/paper-pilot/sec-corpus-eea4dddbe8aed24797df61b6a847991fc35c9378d1d9ecb7d33e6a49a19c1045.tex` | `002d9ce7d3797ccbb7f862cf21d7b3e88972b89a` |
| `generated/documents/paper-pilot/sec-corpus-fbe331aea2cc122bfa628427e0a635954e7c0c746eaf4998b16b9de8cea66725.tex` | `2971416f6615ca4623b1b92ab801ad3aa6ec2701` |
| `generated/documents/paper-pilot/sec-corpus-fdb9e3579ed039f07f7fd7985d0975e3158ba73720214541b54a40e7291bec5d.tex` | `dc67bc3c1c1b416b386fbf9a69e7a80681c99ba9` |
| `generated/documents/paper-pilot/sec-log-andreoni-joint.tex` | `503cc3699a946fc6ea4b2048d535e648c50a29ed` |
| `generated/documents/paper-pilot/sec-reading-shadow.tex` | `4d24564f24d4c7860a8fd3841246a07a116d0c43` |
| `generated/documents/paper-pilot/sec-say-direction.tex` | `21a05ec3f67d78af620773dde80c8cce27d783e8` |
| `generated/documents/paper-pilot/sec-say-enemy-to-none.tex` | `7ae2609a06b0638666ac3c42b334e4cc0ac2e778` |
| `generated/documents/paper-pilot/sec-say-harm-enlargement.tex` | `d176ea92cb1354422be09006170e568edeaac5a2` |
| `generated/documents/paper-pilot/sec-say-wonder-beauty.tex` | `8c9970a011b7e79099ee66857e9fb610893879e3` |

Importer source-list digest: `e3fa37f59b91c9d640737b309e7dcbd72e532fd29d998f6841b0ef117ea111fd`.

Regenerate this page with `python3 -B tools/paper/native_coverage.py`. The maintained capability judgments are in `tools/paper/native_coverage_capabilities.tsv`. After a body-source edit, run `paper import-dry-run --repository ROOT --output-dir DIR`, then `python3 -B tools/paper/native_coverage.py --import-residue DIR/residue.json`. The snapshot records the importer's measured sources and intervals; the page is then regenerated and checked with the other generated documents.
