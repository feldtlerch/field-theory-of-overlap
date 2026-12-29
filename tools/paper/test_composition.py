"""Controls for checked inclusions and source markers."""
import pathlib
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from prepare import scope_fragments, declared_fragments, apply_fragment_replacements, corpus_slot_bodies, checked_econ_fragment, checked_equation_body
from identities import input_paths
import meson_adapter

FRAGMENTS = tuple(row[:4] for row in scope_fragments(pathlib.Path(__file__).resolve().parents[2]))


def checked_fragments(root, rows):
    from identities import CapturedInputs, assembly_json, bindings as real_bindings, virtue_roster
    repository = pathlib.Path(__file__).resolve().parents[2]
    roster = virtue_roster(repository, real_bindings(repository), CapturedInputs(repository))
    bridge = assembly_json(repository)
    with (patch('identities.bindings') as bindings,
          patch('prepare.assembly_json', return_value=bridge),
          patch('prepare.bindings') as fragment_bindings,
          patch('prepare.virtue_roster', return_value=roster)):
        bindings.return_value.get.side_effect = lambda name: {
            'source_status': 'paper', 'spelling': name}
        fragment_bindings.return_value = real_bindings(repository)
        return declared_fragments(root, rows)


class Composition(unittest.TestCase):
    def test_interrupted_check_reaps_child(self):
        from unittest.mock import call
        with patch.object(sys, 'argv', ['adapter', 'timed-check', '--name', 'check',
                                        '--warn-seconds', '1', '--', 'child']), \
                patch.object(subprocess, 'Popen') as launch:
            child = launch.return_value.__enter__.return_value
            child.wait.side_effect = [KeyboardInterrupt(), -9]
            with self.assertRaises(KeyboardInterrupt):
                meson_adapter.timed_check()
            self.assertEqual(child.method_calls, [call.wait(timeout=1), call.kill(), call.wait()])

    def test_timed_check(self):
        for status in (0, 7):
            command = [sys.executable, '-B', meson_adapter.__file__, 'timed-check',
                       '--name', 'fixture', '--warn-seconds', '0', '--',
                       sys.executable, '-c', f'import sys; sys.exit({status})']
            result = subprocess.run(command, capture_output=True)
            self.assertEqual(result.returncode, status)
            self.assertIn(b'warning: fixture exceeded 0s', result.stderr)

    def test_live_warning_and_signal_status(self):
        import select
        import signal

        for sig in (signal.SIGTERM, signal.SIGKILL):
            command = [sys.executable, '-B', meson_adapter.__file__, 'timed-check',
                       '--name', 'fixture', '--warn-seconds', '1', '--',
                       sys.executable, '-c', 'import os, sys; sys.stdin.readline(); os.kill(os.getpid(), '
                       + str(int(sig)) + ')']
            with subprocess.Popen(command, stdin=subprocess.PIPE, stderr=subprocess.PIPE) as child:
                try:
                    self.assertTrue(select.select([child.stderr], [], [], 10)[0])
                    self.assertIn(b'advisory duration threshold', child.stderr.readline())
                    self.assertIsNone(child.poll())
                finally:
                    _, remaining = child.communicate(b'go\n', timeout=10)
                self.assertEqual(remaining, b'')
                self.assertEqual(child.returncode, -sig)

    def test_prepare_routes_corpus_equations(self):
        import pathlib
        import tempfile
        from unittest.mock import patch
        import prepare

        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            (root/'documents/paper-build').mkdir(parents=True)
            (root/'documents/paper').mkdir()
            rows = ['documents/paper/'+str(i)+'.tex' for i in range(26)]
            (root/'documents/paper-build/sources.tsv').write_text('\n'.join(rows))
            equation = rb'\begin{equation}x = y\end{equation}'
            (root/rows[0]).write_bytes(b'% generated: fixture\n'+equation.replace(b' ', b'')+b'\n')
            slots = [(rows[0], 'fixture', 'slot.tex', 'corpus-slot', 1)]
            bridge = '{"native_targets":[],"result_headers":[]}'
            for parent in (b'', b'definition', b'remark', b'insight'):
                data = equation
                if parent:
                    data = b'\\begin{'+parent+b'}\n'+equation+b'\n\\end{'+parent+b'}'
                (root/'slot.tex').write_bytes(data+b'\n')
                with (self.subTest(parent=parent),
                      patch.object(prepare, 'scope_fragments', return_value=slots),
                      patch.object(prepare, 'assembly_json', return_value=bridge),
                      patch.object(prepare, 'equation_target_requests', return_value={}),
                      patch.object(prepare, 'corpus_slot_bodies',
                                   return_value=([prepare.equation_tokens(data)], set())),
                      self.assertRaisesRegex(ValueError, 'M055: Authored equation duplicates')):
                    prepare.prepare(root, root/'support', root/'work')

    def test_unlabelled_corpus_equation_duplicate_refuses(self):
        from prepare import equation_tokens, refuse_duplicate_equations
        body = rb'\begin{equation}x = y\end{equation}'
        with self.assertRaisesRegex(ValueError, 'M055: Authored equation duplicates'):
            refuse_duplicate_equations(body.replace(b' ', b''), [equation_tokens(body)], 'fixture.tex')

    def test_equation_body_owns_one_outer_target(self):
        block = {'kind': 'equation', 'equation-kind': 'align', 'star': False,
                 'rows': [{'label': {'key': 'eq:one'}},
                          {'suppression': 'notag'},
                          {'tag': {'key': 'eq:two'}}]}
        body = (b'\\begin{align}x&y\\label{eq:one}\\\\a&b\\notag'
                b'\\\\c&d\\eqtag{eq:two}{tag}\\end{align}')
        keys = set()
        checked_equation_body(body, block, 'fixture.tex', keys)
        self.assertEqual(keys, {'eq:one', 'eq:two'})
        for changed in (body.replace(b'eq:one', b'eq:other'),
                        body.replace(b'\\end{align}', b'\\end{equation}')):
            with self.assertRaises(ValueError):
                checked_equation_body(changed, block, 'fixture.tex', set())
        with self.assertRaisesRegex(ValueError, 'Duplicate auxiliary handle'):
            checked_equation_body(body, block, 'fixture.tex', {'eq:one'})

    def test_heading_only_slot_keeps_level_label_and_plain_title(self):
        repository = pathlib.Path(__file__).resolve().parents[2]
        unit = 'sec:foo'
        fragment = 'generated/documents/paper-pilot/sec-foo.tex'
        body = b'\\section{A plain title}\n\\label{sec:foo}\n'
        self.assertEqual(corpus_slot_bodies(
            body, unit, fragment, 'documents/paper/parts/front.tex', repository, set(), []),
            ([], set()))
        for changed, reason in (
            (body.replace(b'sec:foo', b'sec:other'), 'Corpus heading label differs'),
            (body.replace(b'\\section', b'\\part'), 'Corpus heading identity differs'),
            (body.replace(b'A plain title', b'A \\emph{title}'), 'Corpus slot body differs'),
        ):
            with self.subTest(changed=changed):
                with self.assertRaisesRegex(ValueError, reason):
                    corpus_slot_bodies(changed, unit, fragment,
                                       'documents/paper/parts/front.tex', repository, set(), [])

    def test_adapter_import_does_not_require_inclusions(self):
        repository = pathlib.Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            scripts = root/'tools/paper'
            scripts.mkdir(parents=True)
            for source in (repository/'tools/paper').glob('*.py'):
                shutil.copyfile(source, scripts/source.name)
            artifact = root/'generated/documents/inclusions.tsv'
            for data in (None, b'<<<<<<< merge\n'):
                if data is not None:
                    artifact.parent.mkdir(parents=True, exist_ok=True)
                    artifact.write_bytes(data)
                result = subprocess.run([sys.executable, '-B', str(scripts/'meson_adapter.py'),
                                         '--help'], capture_output=True, check=False)
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_paper_record_ignores_skeleton_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            skeleton = root/'units/skeletons/main.toml'
            skeleton.parent.mkdir(parents=True)
            skeleton.write_text('first')
            args = SimpleNamespace(repository=root, support=str(root/'support'),
                                   output=root/'paper-record.json')
            with (patch.object(meson_adapter, 'inventory', return_value={}),
                  patch.object(meson_adapter, 'python_closure', return_value={}),
                  patch.object(meson_adapter, 'tool', return_value={}),
                  patch.object(meson_adapter, 'pdf_libraries', return_value={})):
                meson_adapter.paper_record(args)
                before = args.output.read_bytes()
                skeleton.write_text('second')
                meson_adapter.paper_record(args)
                self.assertEqual(args.output.read_bytes(), before)

    def test_scope_change_invalidates_documents_record(self):
        repository = pathlib.Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            fixed = ['tools/paper/fixtures/companion-print.json', 'generated/paper/companion-targets.json', 'units/documents.toml', 'registry/documentary-tags.toml',
                     'generated/manifest.json', 'generated/notation.tex',
                     'generated/notation-status.json', 'generated/native-paper-support.tex',
                     'generated/addressing.tex', 'tools/assembly/native-lock.toml',
                     'tools/assembly/prepare-native.py', 'tools/notation/package-lock.json',
                     'tools/notation/package.json', 'tools/notation/support-digests.json',
                     'tools/notation/.node-version', 'tools/notation/check.cjs',
                     'tools/paper/native_coverage.py',
                     'tools/paper/native_coverage_capabilities.tsv',
                     'tools/paper/native_coverage_slot_census.json',
                     'documents/paper-build/label-mints.tsv',
                     'documents/paper-build/fontconfig.conf']
            for folder in ('units/statements', 'units/skeletons', 'units/scopes', 'units/displays', 'units/corpus'):
                fixed.extend(str(path.relative_to(repository)) for path in
                             (repository/folder).glob('*.toml'))
            fixed.append('documents/paper-build/templates.toml')
            for file in fixed:
                target = root/file
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(repository/file, target)
            for name in ('assembly', 'notation'):
                engine = root/name/'runtime/bin'/('tectonic' if name == 'assembly' else 'node')
                engine.parent.mkdir(parents=True)
                engine.write_bytes(b'fixture')
            args = SimpleNamespace(repository=root, support=root/'assembly',
                                   notation_support=root/'notation', output=root/'record.json')
            with (patch.object(meson_adapter.identities, 'input_paths', return_value=set()),
                  patch.object(meson_adapter, 'document_tree', return_value=set()),
                  patch.object(meson_adapter, 'markdown_sources', return_value=set())):
                meson_adapter.documents_record(args)
                before = args.output.read_bytes()
                source = root/'units/scopes/front.toml'
                source.write_text(source.read_text()+'\n')
                meson_adapter.documents_record(args)
                self.assertNotEqual(args.output.read_bytes(), before)
                source.write_text(source.read_text()[:-1])
                meson_adapter.documents_record(args)
                self.assertEqual(args.output.read_bytes(), before)
                corpus = root/'units/corpus/extra.toml'
                corpus.write_text('[unit]\n')
                meson_adapter.documents_record(args)
                self.assertNotEqual(args.output.read_bytes(), before)
                added = args.output.read_bytes()
                corpus.write_text('[unit]\nid = "one"\n')
                meson_adapter.documents_record(args)
                self.assertNotEqual(args.output.read_bytes(), added)
                corpus.unlink()
                meson_adapter.documents_record(args)
                self.assertEqual(args.output.read_bytes(), before)
                for name in ('generated/notation-status.json',
                             'generated/native-paper-support.tex'):
                    artifact = root/name
                    original = artifact.read_bytes()
                    artifact.write_bytes(original+b'!')
                    meson_adapter.documents_record(args)
                    self.assertNotEqual(args.output.read_bytes(), before)
                    artifact.write_bytes(original)

    def test_inclusion_rows_and_markers_refuse_changes(self):
        repository = pathlib.Path(__file__).resolve().parents[2]
        expected = len(scope_fragments(repository))
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            files = {'generated/documents/inclusions.tsv',
                     'documents/paper-build/label-mints.tsv',
                     'documents/paper-build/sources.tsv'}
            rows = (repository/'documents/paper-build/sources.tsv').read_text().splitlines()
            files.update(input_paths(repository))
            files.update(rows)
            files.update(source for source, _, _, _ in FRAGMENTS)
            files.update(fragment for _, _, fragment, _ in FRAGMENTS)
            files.update(str(path.relative_to(repository))
                         for path in (repository/'units/corpus').glob('*.toml'))
            files.update(str(path.relative_to(repository))
                         for path in (repository/'units/statements').glob('refrain-*.toml'))
            for file in files:
                target = root/file
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(repository/file, target)
            self.assertEqual(len(scope_fragments(root)), expected)
            self.assertEqual(len(checked_fragments(root, rows)), expected)
            artifact = root/'generated/documents/inclusions.tsv'
            original = artifact.read_text()
            artifact.write_text(original.replace('\tparagraph\t', '\tunknown\t', 1))
            with self.assertRaisesRegex(ValueError, 'M079: Inclusion row differs'):
                scope_fragments(root)
            artifact.write_text(original)
            entries = original.splitlines()
            fields = entries[0].split('\t')
            fields[4] = str(int(fields[4]) + 1)
            entries[0] = '\t'.join(fields)
            artifact.write_text('\n'.join(entries) + '\n')
            with self.assertRaisesRegex(ValueError, 'M055: Fragment marker/declaration differs'):
                checked_fragments(root, rows)
            artifact.write_text(original)
            source = root/FRAGMENTS[0][0]
            original = source.read_bytes()
            source.write_bytes(original.replace(b'% generated: ', b'% changed: ', 1))
            with self.assertRaisesRegex(ValueError, 'M055: Fragment marker/declaration differs'):
                checked_fragments(root, rows)
            source.write_bytes(original)
            equation_source, _, equation_fragment, _ = next(
                row for row in FRAGMENTS if row[3] == 'equation')
            equation_file = root/equation_source
            source_bytes = equation_file.read_bytes()
            parent = (repository/'registry/explainer-flow-parent.tex').read_bytes()
            self.assertIn(b'\\[\n', parent)
            self.assertIn(b'\n\\]', parent)
            equation_file.write_bytes(source_bytes + b'\n' + parent + b'\n')
            with self.assertRaisesRegex(ValueError, 'M055: Authored equation duplicates'):
                checked_fragments(root, rows)
            equation_file.write_bytes(source_bytes)
            equation_output = root/equation_fragment
            equation_bytes = equation_output.read_bytes()
            equation_output.write_bytes(equation_bytes.replace(b'\\[', b'\\(', 1))
            with self.assertRaisesRegex(ValueError, 'M055: Fragment equation envelope differs'):
                checked_fragments(root, rows)
            equation_output.write_bytes(equation_bytes)
            math_fragment = root/'generated/documents/paper-pilot/sec-coda-whole-field.tex'
            intact = math_fragment.read_bytes()
            altered = intact.replace(b'\\comovfield{}', b'\\unknown{}', 1)
            self.assertNotEqual(altered, intact)
            math_fragment.write_bytes(altered)
            with self.assertRaisesRegex(ValueError, 'M055: Fragment body differs'):
                checked_fragments(root, rows)
            math_fragment.write_bytes(intact)
            for command in (b'willvirtue', b'gensym'):
                admitted = intact.replace(b'\\comovfield{}', b'\\' + command + b'{}', 1)
                self.assertNotEqual(admitted, intact)
                math_fragment.write_bytes(admitted)
                self.assertEqual(len(checked_fragments(root, rows)), expected)
            refused = intact.replace(b'\\comovfield{}', b'\\readout{}', 1)
            self.assertNotEqual(refused, intact)
            math_fragment.write_bytes(refused)
            with self.assertRaisesRegex(ValueError, 'M055: Fragment body differs'):
                checked_fragments(root, rows)
            math_fragment.write_bytes(intact)
            virtue_fragment = root/'generated/documents/paper-pilot/sec-coda-eight-words.tex'
            virtue_intact = virtue_fragment.read_bytes()
            for changed, fault in [
                (virtue_intact.replace(b'\\virtue{wonder}', b'\\papervirtue{wonder}', 1),
                 'M055: Fragment virtue binding differs'),
                (virtue_intact.replace(b'\\virtue{wonder}', b'\\virtue{unknown}', 1),
                 'M055: Fragment virtue binding differs'),
                (virtue_intact.replace(b'\\virtue{wonder}', b'\\virtue{\\name}', 1),
                 'M055: Fragment body differs'),
            ]:
                self.assertNotEqual(changed, virtue_intact)
                virtue_fragment.write_bytes(changed)
                with self.assertRaisesRegex(ValueError, fault):
                    checked_fragments(root, rows)
            virtue_fragment.write_bytes(virtue_intact)
            self.assertEqual(len(scope_fragments(root)), expected)


class CorpusSlotPreparation(unittest.TestCase):
    def test_multiline_slot_does_not_shift_later_marker(self):
        with tempfile.TemporaryDirectory() as directory:
            work = pathlib.Path(directory)
            source = 'documents/paper/explainer/slot.tex'
            target = work / 'explainer/slot.tex'
            target.parent.mkdir(parents=True)
            target.write_bytes(b'Before\n% first\nBetween\n% second\nAfter\n')
            apply_fragment_replacements(work, {
                (source, 2): b'First line\nSecond line\n',
                (source, 4): b'Last fragment\n',
            })
            self.assertEqual(target.read_bytes(),
                             b'Before\nFirst line\nSecond line\nBetween\nLast fragment\nAfter\n')

    def test_slot_marker_child_and_authored_duplicates(self):
        source = 'documents/paper/explainer/slot.tex'
        unit = 'sec:explainer:plain'
        fragment = 'generated/documents/explainer-pilot/sec-explainer-plain.tex'
        body = (b'\\section{The Whole Idea}\n\\label{sec:explainer:plain}\n\n'
                b'\\PaperNativeParagraph{sec:reading:plain-intro}{The intro.}\n\n'
                b'\\textbf{Ties.}\\enspace First prose.\n\n'
                b'Another paragraph.\n\n'
                b'\\textbf{Work.}\\enspace More prose.\n\n'
                b'Help and cost.\n\\par\n')
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            source_file = root / source
            output_file = root / fragment
            inclusion = root / 'generated/documents/inclusions.tsv'
            for path in (source_file, output_file, inclusion):
                path.parent.mkdir(parents=True, exist_ok=True)
            source_file.write_bytes(b'% generated: sec:explainer:plain\n')
            output_file.write_bytes(body)
            inclusion.write_text(f'{source}\t{unit}\t{fragment}\tcorpus-slot\t1\n')
            with patch('prepare.assembly_json',
                       return_value=b'{"native_targets":[],"result_headers":[]}'), \
                    patch('prepare.bindings', return_value={}):
                self.assertEqual(scope_fragments(root)[0][3], 'corpus-slot')
                self.assertEqual(declared_fragments(root, [source])[(source, 1)], body)
                changed = body.replace(b'The intro.', b'\\handle{missing}', 1)
                output_file.write_bytes(changed)
                with self.assertRaisesRegex(ValueError, 'Fragment handle binding differs'):
                    declared_fragments(root, [source])
                output_file.write_bytes(body)
                source_file.write_bytes(source_file.read_bytes() +
                                        b'\\textbf{Ties.}\\enspace First prose.\n')
                with self.assertRaisesRegex(ValueError, 'Authored paragraph duplicates'):
                    declared_fragments(root, [source])
                source_file.write_bytes(b'% generated: sec:explainer:plain\n')
                source_file.write_bytes(source_file.read_bytes() + b'The intro.\n')
                with self.assertRaisesRegex(ValueError, 'Authored paragraph duplicates'):
                    declared_fragments(root, [source])
                source_file.write_bytes(b'% generated: sec:explainer:plain\n')
                output_file.write_bytes(body.replace(
                    b'Help and cost.',
                    b'\\PaperNativeParagraph{sec:reading:plain-intro}{The intro.}'))
                with self.assertRaisesRegex(ValueError, 'Corpus slot child differs'):
                    declared_fragments(root, [source])
                output_file.write_bytes(body)
                source_file.write_bytes(source_file.read_bytes() +
                                        b'\\label{sec:explainer:plain}\n')
                with self.assertRaisesRegex(ValueError, 'Authored mint duplicates'):
                    declared_fragments(root, [source])
                source_file.write_bytes(b'% generated: sec:explainer:plain\n'
                                        b'\\label{sec:reading:plain-intro}\n')
                with self.assertRaisesRegex(ValueError, 'Authored mint duplicates'):
                    declared_fragments(root, [source])
                source_file.write_bytes(b'% generated: sec:explainer:plain\n' * 2)
                with self.assertRaisesRegex(ValueError, 'Fragment marker/declaration differs'):
                    declared_fragments(root, [source])

    def test_result_authored_duplicate_uses_printed_spelling(self):
        repository = pathlib.Path(__file__).resolve().parents[2]
        source = 'documents/paper/parts/partC.tex'
        unit = 'result:nrm:modest'
        fragment = 'generated/documents/paper-pilot/result-nrm-modest.tex'
        unit_path = 'units/corpus/result-modest.toml'
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            for name in (source, fragment, unit_path):
                (root/name).parent.mkdir(parents=True, exist_ok=True)
            (root/fragment).write_bytes(
                b'\\begin{definition}[\\hdr{nrm:modest}]\\grade{nec}\\PaperGradeGap{-2pt}\n'
                b"  The known modest-good corner is the local, presently legible beneficiary-good region in which another's gain is read by that beneficiary's own measure and enlargement requires neither speculative surplus nor distant witnessing.\n"
                b'\\end{definition}\n')
            (root/unit_path).write_bytes((repository/'units/fixtures/result-modest.toml').read_bytes())
            printed = (root/fragment).read_bytes().splitlines()[1].strip()
            (root/source).write_bytes(('% generated: '+unit+'\n').encode()+printed+b'\n')
            bridge = dict(native_targets=[], result_headers=[
                dict(unit=unit, key='nrm:modest', unit_site=dict(file=unit_path))])
            with patch('prepare.scope_fragments', return_value=[
                    (source, unit, fragment, 'corpus-slot', 1)]), \
                    patch('prepare.assembly_json', return_value=json.dumps(bridge).encode()):
                with self.assertRaisesRegex(ValueError, 'Authored paragraph duplicates'):
                    declared_fragments(root, [source])
    def test_paragraph_tail_starts_with_its_prose(self):
        unit = 'sec:corpus:' + 'a' * 64
        body = b'Recovery of a quantity.\n\\par\n'
        self.assertEqual(corpus_slot_bodies(body, unit, 'fragment.tex',
                                            'documents/paper/parts/partA.tex', pathlib.Path('.'), set(), [])[0],
                         [b'Recovery of a quantity.'])
        for prefix in (b'\n', b'\\par\n', b' ', b'{'):
            with self.assertRaisesRegex(ValueError, 'Corpus slot prose opening differs'):
                corpus_slot_bodies(prefix + body, unit, 'fragment.tex',
                                   'documents/paper/parts/partA.tex', pathlib.Path('.'), set(), [])

    def test_corpus_reference_commands_keep_the_closed_preparation_form(self):
        unit = 'sec:corpus:' + 'a' * 64
        body = b'See \\see{subsec:one} and \\zcref{app:two}.\n\\par\n'
        args = (unit, 'fragment.tex', 'documents/paper/parts/partA.tex',
                pathlib.Path('.'), set(), [])
        self.assertEqual(corpus_slot_bodies(body, *args)[0],
                         [b'See \\see{subsec:one} and \\zcref{app:two}.'])
        for fragment in (rb'\gloss{term}{meaning}', rb'\quoted{$g=0$}', rb'\gradeword{nec}',
                         rb'\registername{[econ]}', rb'\quad A\qquad B', rb'\papervirtue{wonder}',
                         rb'\virtue{wonder}', rb'\parencite{a:a,foil:b}', rb'\textcite{a:a}',
                         rb'\papertitlecref*{sec:generators}', rb'\papercref*{pr:agg}'):
            paragraph = b'Read '+fragment+b'.\n\\par\n'
            self.assertEqual(corpus_slot_bodies(paragraph, *args)[0], [paragraph.splitlines()[0]])
        for command in (b'\\papercref', b'\\papertitlecref', b'\\ptg', b'\\psee'):
            changed = body.replace(b'\\zcref', command)
            self.assertEqual(corpus_slot_bodies(changed, *args,
                get_bindings=lambda: {'app:two': dict(source_status='paper')})[0],
                [changed.splitlines()[0]])
        for status in ('admitted', 'candidate'):
            with self.assertRaisesRegex(ValueError, 'companion binding'):
                corpus_slot_bodies(body.replace(b'\\zcref', b'\\ptg'), *args,
                                   get_bindings=lambda: {'app:two': dict(source_status=status)})
        for command in (b'\\cref', b'\\papertitlecrefx'):
            with self.assertRaisesRegex(ValueError, 'Corpus slot paragraph differs'):
                corpus_slot_bodies(body.replace(b'\\zcref', command), *args)

    def test_invisible_corpus_handles_keep_order_and_owner(self):
        unit = 'sec:corpus:' + 'a' * 64
        path = 'units/corpus/handles.toml'
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            (root/path).parent.mkdir(parents=True)
            (root/path).write_text(
                '[unit]\nid = "'+unit+'"\n[[unit.blocks]]\nkind = "paragraph"\n'
                'runs = [{kind = "invisible-handle", key = "nrm:good"}, '
                '{kind = "invisible-handle", key = "nrm:wise"}]\n', encoding='utf-8')
            rows = [dict(unit=unit, key=key, site=dict(file=path))
                    for key in ('nrm:good', 'nrm:wise')]
            body = b'\\handle*{nrm:good}\\handle*{nrm:wise}Words.\n\\par\n'
            self.assertEqual(corpus_slot_bodies(body, unit, 'fragment.tex',
                'documents/paper/parts/partA.tex', root, set(), [], rows)[0],
                [b'\\handle*{nrm:good}\\handle*{nrm:wise}Words.'])
            original = (root/path).read_text()
            (root/path).write_text(original.replace('invisible-handle", key = "nrm:wise"',
                                                    'visible-handle", key = "nrm:wise"'))
            visible = b'\\handle*{nrm:good}Read \\handle{nrm:wise}.\n\\par\n'
            self.assertEqual(corpus_slot_bodies(visible, unit, 'fragment.tex',
                'documents/paper/parts/partA.tex', root, set(), [], rows)[0],
                [visible.splitlines()[0]])
            (root/path).write_text(original)
            for changed in (body.replace(b'nrm:wise', b'nrm:good'),
                            body.replace(b'\\handle*{nrm:wise}', b''),
                            body.replace(b'nrm:good}\\handle*{nrm:wise}',
                                         b'nrm:wise}\\handle*{nrm:good}')):
                with self.assertRaisesRegex(ValueError, 'Corpus handle order differs'):
                    corpus_slot_bodies(changed, unit, 'fragment.tex',
                        'documents/paper/parts/partA.tex', root, set(), [], rows)


    def test_plain_block_preparation_refuses_changed_body(self):
        repository = pathlib.Path(__file__).resolve().parents[2]
        paper_unit = 'block:refrain:1670d0b4dfb19c07ba6b'
        paper_fragment = 'generated/documents/paper-pilot/block-refrain-1670d0b4dfb19c07ba6b.tex'
        paper = (repository/paper_fragment).read_bytes()
        self.assertEqual(len(corpus_slot_bodies(paper, paper_unit, paper_fragment,
                                                'documents/paper/parts/partE.tex', repository,
                                                set(), [])[0]), 1)
        with self.assertRaisesRegex(ValueError, 'Plain refrain body differs'):
            corpus_slot_bodies(paper.replace(b'Health', b'Illness', 1), paper_unit, paper_fragment,
                               'documents/paper/parts/partE.tex', repository, set(), [])
        list_unit = 'block:itemize:b4d784ce464ef8b82ba2'
        list_fragment = 'generated/documents/explainer-pilot/block-itemize-b4d784ce464ef8b82ba2.tex'
        itemize = (repository/list_fragment).read_bytes()
        self.assertEqual(len(corpus_slot_bodies(itemize, list_unit, list_fragment,
                                                'documents/paper/explainer/explainer.tex',
                                                repository, set(), [])[0]), 3)
        with self.assertRaisesRegex(ValueError, 'Plain list body differs'):
            corpus_slot_bodies(itemize.replace(b'\\textbf', b'\\emph', 1), list_unit,
                               list_fragment, 'documents/paper/explainer/explainer.tex',
                               repository, set(), [])


    def test_corpus_code_mention_uses_the_checked_paragraph_body(self):
        unit = 'sec:corpus:' + 'a' * 64
        body = b'A \\texttt{nec} subsection.\n\\par\n'
        self.assertEqual(corpus_slot_bodies(body, unit, 'fragment.tex',
                                            'documents/paper/parts/appendices.tex', pathlib.Path('.'), set(), [])[0],
                         [b'A \\texttt{nec} subsection.'])
        with self.assertRaisesRegex(ValueError, 'Corpus slot paragraph differs'):
            corpus_slot_bodies(body.replace(b'\\texttt', b'\\unknown'), unit, 'fragment.tex',
                               'documents/paper/parts/appendices.tex', pathlib.Path('.'), set(), [])


    def test_corpus_economics_fragment_binds_options_and_citation(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            statements = root/'units/statements'
            statements.mkdir(parents=True)
            (statements/'econ.toml').write_text(
                'schema = 1\n[unit]\nid = "sec:econ:test"\n'
                '[unit.documentary-targets]\nbox = "e:test"\n'
                '[unit.econ]\ntarget = "box"\nreference = "pr:span"\n'
                'citations = ["a:signaling"]\ndeparture = "flatten"\n'
                'title = { en = "Test" }\nstops-at = { en = "one" }\n', encoding='utf-8')
            data = (b'\\begin{econ}[label={e:test},title={Test},ref={pr:span},'
                    b'cites={a:signaling},departs={flatten},stopsat={one}]'
                    b'\\textcite{a:signaling} body\\end{econ}\n\\par\n')
            target = {'sec:econ:test': 'e:test'}
            body, label = checked_econ_fragment(
                data, 'sec:econ:test', 'fragment.tex', root, target, True)
            self.assertIn(b'\\textcite{a:signaling}', body)
            self.assertEqual(label, 'e:test')
            for changed, reason in (
                (data.replace(b'title={Test}', b'title={Other}'), 'Econ options differ'),
                (data.replace(b'\\textcite{a:signaling}', b''), 'Econ citation order differs'),
                (data.replace(b'\\textcite{a:signaling}',
                              b'\\textcite{a:signaling}\\textcite{a:signaling}'),
                 'Econ citation order differs'),
            ):
                with self.assertRaisesRegex(ValueError, reason):
                    checked_econ_fragment(changed, 'sec:econ:test', 'fragment.tex', root, target, True)
            source = 'documents/paper/parts/partA.tex'
            fragment = 'generated/documents/paper-pilot/econ-test.tex'
            for name in (source, fragment):
                (root/name).parent.mkdir(parents=True, exist_ok=True)
            (root/fragment).write_bytes(
                data.replace(b'\\textcite', b'\\parencite').removesuffix(b'\\par\n'))
            (root/source).write_bytes(
                b'% generated: sec:econ:test\n'
                b'\\begin{econ}[label={e:test}]Authored copy\\end{econ}\n')
            bridge = dict(native_targets=[dict(unit='sec:econ:test', key='e:test')],
                          result_headers=[])
            with patch('prepare.scope_fragments', return_value=[
                    (source, 'sec:econ:test', fragment, 'econ', 1)]), \
                    patch('prepare.assembly_json', return_value=json.dumps(bridge).encode()):
                with self.assertRaisesRegex(ValueError, 'Authored econ duplicates a declared fragment'):
                    declared_fragments(root, [source])


if __name__ == '__main__':
    unittest.main()
