"""Controls for checked inclusions and source markers."""
import pathlib
import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from types import SimpleNamespace
from unittest.mock import patch
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from prepare import scope_fragments, declared_fragments, apply_fragment_replacements, corpus_slot_bodies, checked_econ_fragment, checked_equation_body
from identities import EXPLAINER_STATEMENTS, input_paths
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
    def test_scoped_math(self):
        import prepare
        relation = r'\proptoconst{c:nu}'
        operand = (r'\nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}'
                   r'+\sum_j\foldchangeterm{i}{j}\right)')
        prepare.scoped_math(relation+operand, ['c:nu'], display=True)
        for rejected in [relation, relation+r'\nabla_{i}x', relation+operand+relation, r'\quoted{x}']:
            with self.assertRaises(ValueError):
                prepare.scoped_math(rejected, ['c:nu'], display=True)
        prepare.scoped_math(r'\quoted{\normGcov{\caringcovector{i}{j}}}>0')
        fraction = r'\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}} {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}}'
        cosine = (r'\lean{i}{j}='+fraction+
                  r'=\cos\angle(\caringcovector{i}{j},\,\feelingcovector{j}),\qquad\dimratio,\quad')
        prepare.scoped_math(cosine, display=True)

        def check(kind, body, rows, keys=()):
            data = (r'\begin{'+kind+'}'+body+r'\end{'+kind+'}').encode()
            block = {'equation-kind': kind, 'star': False, 'rows': rows}
            targets = set()
            prepare.checked_equation_body(data, block, 'display', targets, keys)
            return targets

        label = r'\label{eq:op:recess}'
        rows = [{'label': {'key': 'eq:op:recess'}}]
        self.assertEqual(check('equation', cosine+label, rows), {'eq:op:recess'})
        check('equation', cosine+r'\ftoolabel{eq:op:recess}', rows)
        with self.assertRaisesRegex(ValueError, 'M078'):
            check('equation', cosine+r'\eqtag{eq:op:recess}{annotation}', rows)
        for suppress in [r'\notag', r'\nonumber']:
            check('equation', cosine+suppress, [{}])
        alignment = r'x&y\notag\\z&'+relation+operand
        check('align', alignment+label, [{}, *rows], ['c:nu'])
        for bad in [cosine+'+x', cosine.replace(fraction, r'\quoted{x}'), fraction]:
            with self.assertRaisesRegex(ValueError, 'M078'):
                check('equation', bad+label, rows)
        with self.assertRaisesRegex(ValueError, 'M078'):
            check('align', alignment+'+x'+label, [{}, *rows], ['c:nu'])
        with self.assertRaisesRegex(ValueError, 'M055'):
            check('equation', cosine+label, [{}])
        for expression in [cosine, relation+operand]:
            for invalid in ['x'+expression, expression+'x', r'\quoted1', r'\dimof1', r'\CheckedSum_{i}']:
                with self.assertRaises(ValueError):
                    prepare.scoped_math(invalid, ['c:nu'], display=True)
        for rejected in [relation, relation.replace('c:nu', 'c:missing'),
                         r'\quoted{x}', r'\CheckedSum{x}', r'\dimof{x}']:
            with self.assertRaises(ValueError):
                prepare.scoped_math(rejected)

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

    def test_paragraph_layout_order(self):
        from prepare import paragraph_prefix
        layout = dict(kind='paragraph-layout', intent='lastline')
        handle = dict(kind='invisible-handle', key='P:density')
        word = dict(kind='text', decoded='Density.')
        self.assertTrue(paragraph_prefix([handle, layout, word]))
        for runs in ([layout, handle, word], [layout, handle, layout, word]):
            with self.assertRaises(ValueError):
                paragraph_prefix(runs)

    def test_display_edges_and_prefix(self):
        from prepare import checked_display_edges, checked_equation_body
        prefix = r'\PaperDisplayParagraph{equation}{lastline}'
        block = {'equation-kind': 'equation', 'star': False,
                 'layout': {'prefix': prefix, 'blank-before': False, 'blank-after': False}}
        body = rb'\begin{equation}x\end{equation}'
        parts = [b'Before.', prefix.encode()+body, b'After.']
        for before in (False, True):
            for after in (False, True):
                block['layout'].update({'blank-before': before, 'blank-after': after})
                self.assertEqual(checked_display_edges(parts, block),
                                 parts[0]+b'\n'*(1+before)+parts[1]+b'\n'*(1+after)+parts[2])
        with self.assertRaisesRegex(ValueError, 'prefix'):
            checked_equation_body(body, block, 'fixture', set())
        block['equation-kind'] = 'align'
        with self.assertRaisesRegex(ValueError, 'layout'):
            checked_display_edges(parts, block)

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


class ContainerPreparation(unittest.TestCase):
    repository = pathlib.Path(__file__).resolve().parents[2]
    title = [dict(kind='text', decoded='Title')]
    prose = dict(kind='paragraph', runs=[dict(kind='text', decoded='Body.')])
    display = {'kind': 'equation', 'equation-kind': 'equation', 'star': False, 'rows': [{}]}

    def check(self, block, tex, *, paper=True, keys=(), unit=None, children=None, mints=(), targets=None):
        result = block['kind'].startswith('result')
        unit = unit or ('result:test:one' if result else 'block:test:one')
        owner = dict(id=unit, composition='corpus-slot', language='en', blocks=[block],
                     document='paper-pilot' if paper else 'explainer-pilot')
        if targets is None:
            targets = {entry['key']: entry['key'] for entry in block.get('items', []) if 'key' in entry}
            if not result and paper:
                key = block.get('label') or block.get('key')
                if key:
                    targets[key] = key
        owner['documentary-targets'] = targets

        def check(data):
            return corpus_slot_bodies(data, unit, 'sample.tex', 'source.tex', self.repository,
                                      set(keys), [], corpus_by_id={unit: [owner]},
                                      statement_by_id=children, get_mints=lambda: mints,
                                      get_virtue_words=lambda: {'care'})
        data = tex.encode()
        bodies = check(data)
        for changed in (data.rstrip(), data+b'\n', data.replace(b'Body.', b'Other.', 1),
                        data.replace(b'\n\n', b'\n', 1), data.replace(b'  ', b' ', 1)):
            if changed != data:
                with self.subTest(changed=changed), self.assertRaisesRegex(ValueError, '(?:M078: unsupported checking scope|Container fields differ|Corpus equation envelope|(?:Container|Plain list|Plain refrain) body differs)'):
                    check(changed)
        return bodies

    def test_registered_child_owns_one_handle_and_reads_one_tag(self):
        path = 'units/fixtures/result-modest.toml'
        owner = tomllib.loads((self.repository/path).read_text())['unit']
        block = owner['blocks'][0]
        row = dict(unit=owner['id'], key=block['key'], unit_site=dict(file=path))
        block['children'] = [dict(kind='paragraph', runs=[
            dict(kind='text', decoded='Seen '), dict(kind='visible-handle', key='P:anti'),
            dict(kind='text', decoded=' by '),
            dict(kind='paper-tag', command=r'\ftag', key='g:rec', star=False)])]
        owner['documentary-targets']['P:anti'] = 'P:anti'
        data = ('\\begin{definition}[\\hdr{nrm:modest}]\\grade{nec}\\PaperGradeGap{-2pt}\n  Seen \\handle{P:anti} by \\ftag{g:rec}\n\\end{definition}\n').encode()
        entries = {'P:anti': dict(source_status='paper', spelling='P:anti'),
                   'g:rec': {'source_status': 'admitted', 'corpus-reference': True}}

        def check(value):
            return corpus_slot_bodies(value, owner['id'], 'fixture.tex', 'source.tex', self.repository,
                                      set(), [row], corpus_by_id={owner['id']: [owner]},
                                      load_unit=lambda file: owner if file == self.repository/path else {},
                                      get_bindings=lambda: entries)

        self.assertEqual(len(check(data)[0]), 1)
        original = entries["P:anti"]
        entries["P:anti"] = dict(source_status='admitted', spelling="P:anti",
                                     target="P:anti", confirmation='dec:reader:confirmed-tags')
        self.assertEqual(len(check(data)[0]), 1)
        del entries["P:anti"]['confirmation']
        with self.assertRaises(ValueError):
            check(data)
        entries["P:anti"] = original
        for altered in (data.replace(b'handle', b'handle*'), data.replace(b'P:anti', b'g:rec')):
            with self.assertRaises(ValueError):
                check(altered)

    def test_registered_source_and_duplicate_handle(self):
        path = 'units/fixtures/result-modest.toml'
        owner = tomllib.loads((self.repository/path).read_text())['unit']
        block = owner['blocks'][0]
        row = dict(unit=owner['id'], key=block['key'], unit_site=dict(file=path))
        data = ('\\begin{definition}[\\hdr{nrm:modest}]\\grade{nec}\\PaperGradeGap{-2pt}\n'
                '  '+block['children'][0]['runs'][0]['decoded'].replace('’', "'")+
                '\n\\end{definition}\n').encode()
        def verify(rows, keys):
            corpus_slot_bodies(data, owner['id'], 'fixture.tex', 'source.tex', self.repository,
                               keys, rows, corpus_by_id={owner['id']: [owner]})
        keys = set()
        verify([row], keys)
        self.assertEqual(keys, {'nrm:modest'})
        command = r'\defines{\respderived}'
        block['effects'] = [r'\DisplayClass{dynamics}', command]
        altered = data.replace(b'\n', ''.join(block['effects']).encode()+b'\n', 1)
        corpus_slot_bodies(altered, owner['id'], 'fixture.tex', 'source.tex', self.repository,
                           set(), [row], corpus_by_id={owner['id']: [owner]}, load_unit=lambda _: owner)
        for change in (data, altered.replace(b'dynamics', b'other'),
                       altered.replace(command.encode(), rb'\defines{\unknown}'),
                       altered.replace(command.encode(), b'').replace(b'  ', b'  '+command.encode())):
            with self.assertRaises(ValueError):
                corpus_slot_bodies(change, owner['id'], 'fixture.tex', 'source.tex', self.repository,
                                   set(), [row], corpus_by_id={owner['id']: [owner]}, load_unit=lambda _: owner)
        del block['effects']
        for rows, used in (([], set()), ([row], keys), ([row, row], set()),
                           ([row | dict(key='nrm:unknown')], set())):
            with self.assertRaisesRegex(ValueError, '(?:Container fields|Duplicate auxiliary handle)'):
                verify(rows, used)

    def test_result_environments_and_headers(self):
        for env in ('insight', 'remark', 'definition', 'theorem', 'proposition',
                    'lemma', 'corollary', 'postulate'):
            block = {'kind': 'result-title-only', 'result-kind': env, 'title': 'A',
                     'grade': 'nec', 'grade-gap': True, 'children': [self.prose, self.prose]}
            tex = ('\\begin{'+env+'}[\\hdrtitleonly{A}]\\grade{nec}\\PaperGradeGap{-2pt}\n'
                   '  Body.\n\n  Body.\n\\end{'+env+'}\n')
            with self.subTest(env=env):
                self.assertEqual(self.check(block, tex), ([b'Body.', b'Body.'], set()))
                for change in (dict(key='x'), {'result-kind': 'proof'}, dict(grade='other')):
                    with self.assertRaisesRegex(ValueError, '(?:Unknown container field|Container fields)'):
                        self.check(block | change, tex)
        block = {'kind': 'result-unbacked', 'result-kind': 'lemma', 'title': 'A',
                 'key': 'th:x', 'children': [self.prose]}
        tex = '\\begin{lemma}[\\hdrunbacked{A}{th:x}]\n  Body.\n\\end{lemma}\n'
        self.check(block, tex)
        with self.assertRaisesRegex(ValueError, 'Duplicate auxiliary handle'):
            self.check(block, tex, keys={'th:x'})
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(block, tex, unit='block:test:one')
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(block, tex, unit='result:test:BAD')

    def test_grant_scope_and_child_ownership(self):
        key = 'sec:test:child'
        use = dict(kind='use', unit=key, role='paragraph')
        entry = dict(id=key, document='paper-pilot', texts={'en': 'Child.'}, math={})
        grant = dict(kind='granting', explanation=self.title, constants=['c:Gstar'],
                     children=[self.prose, self.display])
        block = {'kind': 'result-title-only', 'result-kind': 'theorem', 'title': 'A',
                 'children': [use, grant, self.prose]}
        tex = ('\\begin{theorem}[\\hdrtitleonly{A}]\n  Child.\n\n'
               '  \\begin{granting}[Title]{c:Gstar}\n  Body.\n'
               '  \\begin{equation}x\\end{equation}\n  \\end{granting}\n  Body.\n\\end{theorem}\n')
        self.assertEqual(self.check(block, tex, children={key: [entry]})[1], {key})
        grant['constants'] = ['c:nu']
        scoped = tex.replace('c:Gstar', 'c:nu').replace(
            r'\begin{equation}x', r'\begin{equation}\proptoconst{c:nu}\nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}+\sum_j\foldchangeterm{i}{j}\right)')
        self.assertEqual(self.check(block, scoped, children={key: [entry]})[1], {key})
        for invalid in [scoped.replace('c:nu', 'c:missing'),
                        scoped.replace('c:nu', 'c:Gstar', 1),
                        scoped.replace(r'\proptoconst{c:nu}', r'\CheckedSum{x}')]:
            with self.assertRaises(ValueError):
                self.check(block, invalid, children={key: [entry]})
        grant['constants'] = ['c:Gstar']
        for changed in (tex.replace('c:Gstar', 'c:other'), tex.replace('[Title]', ''),
                        tex.replace('Child.', 'Other.'), tex.replace('  \\end{granting}\n', '')):
            with self.assertRaisesRegex(ValueError, '(?:Container (?:fields|body)|Corpus equation envelope)'):
                self.check(block, changed, children={key: [entry]})
        for owners in ([], [entry, entry], [entry | dict(document='explainer-pilot')]):
            with self.assertRaisesRegex(ValueError, '(?:Corpus child owner|Container fields)'):
                self.check(block, tex, children={key: owners})

    def test_statement_control_space_and_word(self):
        def statement(word):
            return dict(kind='statement', label='', title=self.title, children=[
                dict(kind='paragraph', runs=[self.prose['runs'][0],
                                            dict(kind='space', space='control-space'),
                                            dict(kind='virtue', word=word, companion=False)])])

        body = '\\begin{statement}{}{Title}\n  Body.\\ \\virtue{care}\n\\end{statement}\n'
        self.check(statement('care'), body)
        with self.assertRaises(ValueError):
            self.check(statement('care'), body.replace('\\ ', ' '))
        with self.assertRaises(ValueError):
            self.check(statement('other'), body)

    def test_result_layout_is_ordered_and_paper_only(self):
        for intent in ('lastline', 'stretch=2em', 'stretch=2em,wholewords', 'noindent'):
            runs = [dict(kind='paragraph-layout', intent=intent), *self.prose['runs']]
            block = {'kind': 'result-title-only', 'result-kind': 'lemma', 'title': 'A',
                     'children': [dict(kind='paragraph', runs=runs)]}
            prefix = '\\noindent ' if intent == 'noindent' else '\\PaperParagraph{'+intent+'}'
            tex = '\\begin{lemma}[\\hdrtitleonly{A}]\n  '+prefix+'Body.\n\\end{lemma}\n'
            self.check(block, tex)
            with self.assertRaises(ValueError):
                self.check(block, tex.replace(prefix, ''))
            runs.append(runs[0])
            with self.assertRaises(ValueError):
                self.check(block, tex)

    def test_companion_statement_checks_the_mint_and_opening(self):
        for label in sorted(EXPLAINER_STATEMENTS):
            block = dict(kind='statement', label=label, title=self.title, children=[self.prose])
            source = '\\begin{statement}{'+label+'}{Title}\n  Body.\n\\end{statement}\n'
            self.check(block, source, paper=False, targets={label: label})
            with self.assertRaises(ValueError):
                self.check(block, source, paper=False)
            with self.assertRaises(ValueError):
                self.check(block, source.replace('Title', 'Changed'), paper=False,
                           targets={label: label})

    def test_semantic_runs_and_grant_refusals(self):
        runs = [dict(kind='style', style='strong', children=self.title),
                dict(kind='space', space='en-space'), dict(kind='mention', text='nec'),
                dict(kind='reference', command=r'\zcref', key='sec:x')]
        block = dict(kind='statement', label='', title=self.title,
                     children=[dict(kind='paragraph', runs=runs)])
        tex = ('\\begin{statement}{}{Title}\n  \\textbf{Title}\\enspace '
               '\\texttt{nec}\\zcref{sec:x}\n\\end{statement}\n')
        self.check(block, tex, mints={'sec:x'})
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(block, tex)
        for changed in (tex.replace('textbf', 'emph'), tex.replace('zcref', 'see')):
            with self.assertRaisesRegex(ValueError, 'Container body'):
                self.check(block, changed, mints={'sec:x'})
        note = dict(kind='formal-note', layout=[], runs=[
            dict(kind='gloss', term=self.title, explanation=self.prose['runs']),
            dict(kind='grade-word', word='nec'), dict(kind='space', space='quad')])
        self.check(note, '\\formalfoot{\\gloss{Title}{Body.}\\gradeword{nec}\\quad }\n', paper=False)
        for constants in ([], ['c:unknown'], ['c:q', 'c:q']):
            grant = dict(kind='granting', explanation=[], constants=constants, children=[self.prose])
            result = {'kind': 'result-title-only', 'result-kind': 'lemma', 'title': 'A',
                      'children': [grant]}
            with self.assertRaisesRegex(ValueError, 'Container fields'):
                self.check(result, '\\begin{lemma}[\\hdrtitleonly{A}]\n  \\begin{granting}{'
                           +','.join(constants)+'}\n  Body.\n  \\end{granting}\n\\end{lemma}\n')

    def test_unplaced_container_targets_refuse(self):
        for block in (dict(kind='gateway', key='app:x', title=self.title),
                      dict(kind='statement', label='app:x', title=self.title, children=[self.prose])):
            with self.assertRaisesRegex(ValueError, 'M055: Container target differs'):
                self.check(block, 'invalid', targets={'app:x': 'app:x', 'eq:x': 'eq:x'})

    def test_statement_and_epist(self):
        block = dict(kind='statement', label='s:a', title=self.title, children=[self.prose])
        with self.assertRaisesRegex(ValueError, 'Container target'):
            self.check(block, 'invalid', targets={})
        self.check(block, '\\begin{statement}{s:a}{Title}\n  Body.\n\\end{statement}\n')
        epist = block | dict(kind='epist', ref='s:b')
        tex = '\\begin{epist}[label=s:a, title={Title}, ref=s:b]\n  Body.\n\\end{epist}\n'
        self.check(epist, tex)
        with self.assertRaisesRegex(ValueError, 'Container target'):
            self.check(epist, tex, targets={'s:a': 's:b'})
        with self.assertRaisesRegex(ValueError, 'Unknown container field'):
            self.check(epist | dict(extra=True), tex)
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(epist, tex, paper=False)
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(epist | dict(ref='s:a'), tex.replace('ref=s:b', 'ref=s:a'))
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(epist | dict(children=[self.display]),
                       tex.replace('Body.', '\\begin{equation}x\\end{equation}'))

    def test_series_and_appendix(self):
        items = [dict(family=letter+'item', key=letter.upper()+':x', title=self.title,
                      children=[self.prose, self.prose]) for letter in 'brtw']
        block = dict(kind='series-list', items=items)
        tex = '\\begin{serieslist}\n'+''.join(
            '  \\'+letter+'item{'+letter.upper()+':x}{Title}\n    Body.\n\n    Body.\n'
            for letter in 'brtw')+'\\end{serieslist}\n'
        self.check(block, tex)
        items[-1]['title'] = [dict(kind='text', decoded='keepers’ restraint')]
        tex = tex.replace('{W:x}{Title}', '{W:x}{keepers’ restraint}')
        self.check(block, tex)
        with self.assertRaisesRegex(ValueError, 'Container target'):
            self.check(block, tex, targets={})
        with self.assertRaisesRegex(ValueError, 'Series item fields'):
            self.check(block | dict(items=[items[0] | dict(extra=True)]), tex)
        with self.assertRaisesRegex(ValueError, 'Duplicate auxiliary'):
            self.check(block, tex, keys={'B:x'})
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(dict(kind='series-list', items=[items[0] | dict(key='R:x')]),
                       '\\begin{serieslist}\n  \\bitem{R:x}{Title}\n    Body.\n\n    Body.\n\\end{serieslist}\n')
        entry = dict(key='app:x', title=self.title)
        self.check(entry | dict(kind='gateway'), '\\gateway{app:x}{Title}\n')
        with self.assertRaisesRegex(ValueError, 'Container target'):
            self.check(entry | dict(kind='gateway'), 'invalid', targets={'app:x': 'app:y'})
        for child, body in ((self.prose, 'Body.'), (self.display, '\n\\begin{equation}x\\end{equation}')):
            app = entry | dict(kind='app-block', children=[child])
            self.check(app, '\\appblock{app:x}{Title}'+body+'\n')
            with self.assertRaisesRegex(ValueError, '(?:Container body|Corpus equation envelope)'):
                self.check(app, '\\appblock{app:x}{Title}\n'+body+'\n')

    def test_child_prose_and_display_ownership(self):
        key = 'sec:test:child'
        entry = dict(id=key, document='paper-pilot', texts={'en': 'Read @see{sec:x}.'}, math={})
        use = dict(kind='use', role='paragraph', unit=key)
        statement = dict(kind='statement', title=self.title, label='', children=[use])
        tex = '\\begin{statement}{}{Title}\n  Read \\see{sec:x}.\n\\end{statement}\n'
        self.check(statement, tex, children={key: [entry]}, mints={'sec:x'})
        with self.assertRaisesRegex(ValueError, 'reference binding'):
            self.check(statement, tex, children={key: [entry]})
        with self.assertRaisesRegex(ValueError, 'Fragment body'):
            self.check(statement, tex.replace('see', 'input'), children={key: [entry]})
        display = self.display | dict(rows=[dict(label=dict(key='eq:x'))])
        result = {'kind': 'result-title-only', 'result-kind': 'lemma', 'title': 'A',
                  'children': [display]}
        data = ('\\begin{lemma}[\\hdrtitleonly{A}]\n  \\begin{equation}x\\label{eq:x}'
                '\\end{equation}\n\\end{lemma}\n')
        self.check(result, data, targets={'eq:x': 'eq:x'})
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(result, data, targets={'eq:x': 'eq:y'})

    def test_semantic_modes(self):
        for command in (r'\ftag', r'\see'):
            run = dict(kind='reference', command=command, key='sec:x')
            if command == r'\ftag':
                run.update(kind='paper-tag', star=False)
            with self.assertRaisesRegex(ValueError, 'List reference'):
                self.check(dict(kind='itemize', items=[dict(runs=[run])]),
                           '\\begin{itemize}[leftmargin=*]\n\\item '+command+'{sec:x}\n\\end{itemize}\n',
                           paper=False, mints={'sec:x'})
        runs = [dict(kind='virtue', companion=True, word='care'),
                dict(kind='bibliography-citation', command=r'\textcite', keys=['foil:duhem']),
                dict(kind='companion-reference', command=r'\papercref', star=False, key='sec:x'),
                dict(kind='math', source='x')]
        note = dict(kind='formal-note', layout=[], runs=runs)
        tex = '\\formalfoot{\\papervirtue{care}\\textcite{foil:duhem}\\papercref{sec:x}$x$}\n'
        self.check(note, tex, paper=False)
        for old, new in (('care', 'bogus'), ('duhem', 'missing'), ('cref', 'see'), ('$x$', '$y$')):
            with self.assertRaisesRegex(ValueError, 'Container body'):
                self.check(note, tex.replace(old, new), paper=False)
        for command in (r'\psee', r'\papertitlecref*'):
            ref = runs[2] | dict(command=command.rstrip('*'), star=command.endswith('*'))
            self.check(note | dict(runs=[ref]), '\\formalfoot{'+command+'{sec:x}}\n', paper=False)
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(note, tex, paper=False, targets={'unused': 'unused'})
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(note | dict(runs=[runs[2] | dict(command=r'\papertitlecref')]), 'bad', paper=False)
        for command in (r'\psee', r'\papercref'):
            with self.assertRaisesRegex(ValueError, 'Container fields'):
                self.check(note | dict(runs=[runs[2] | dict(command=command, star=True)]),
                           'bad', paper=False)
        for name, run, body in (
                ('paper-tag', dict(command=r'\ftag', star=False), r'\ftag{pr:test}'),
                ('visible-handle', {}, r'\handle{pr:test}')):
            block = dict(kind='refrain-body', companion=False, label='',
                         runs=[dict(kind=name, key='pr:test', **run)])
            with patch('prepare.bindings', return_value={'pr:test': dict(source_status='paper',
                                                                         spelling='pr:test')}):
                self.check(block, '\\refrain{}{'+body+'}\n')
            with patch('prepare.bindings', return_value={}), self.assertRaisesRegex(ValueError, 'Container fields'):
                self.check(block, '\\refrain{}{'+body+'}\n')

    def test_companion_lists_and_notes(self):
        item = dict(kind='itemize', items=[dict(runs=self.title), dict(children=[self.prose]*2)])
        tex = '\\begin{itemize}[leftmargin=*]\n\\item Title\n\\item Body.\n\nBody.\n\\end{itemize}\n'
        self.check(item, tex, paper=False)
        with self.assertRaisesRegex(ValueError, '(?:Container fields|Plain list owner)'):
            self.check(item, tex)
        with self.assertRaisesRegex(ValueError, 'Container fields'):
            self.check(item | dict(items=[dict(runs=self.title, extra=True)]), tex, paper=False)
        for layout in ([], ['stretch=2em'], ['stretch=2em', 'wholewords']):
            note = dict(kind='formal-note', layout=layout, runs=self.prose['runs'])
            option = '\\PaperParagraph{'+','.join(layout)+'}' if layout else ''
            tex = '\\formalfoot{'+option+'Body.}\n'
            self.check(note, tex, paper=False)
            with self.assertRaisesRegex(ValueError, '(?:Container fields|Plain list owner)'):
                self.check(note, tex)
        with self.assertRaisesRegex(ValueError, '(?:Container fields|Plain list owner)'):
            self.check(note | dict(layout=['wholewords']), '\\formalfoot{\\PaperParagraph{wholewords}Body.}\n',
                       paper=False)

    def test_refrain_modes(self):
        for paper in (True, False):
            tex = ('\\refrain' if paper else '\\paperrefrain')+'{}{Body.}\n'
            block = dict(kind='refrain-body', companion=not paper, label='', runs=self.prose['runs'])
            self.assertEqual(self.check(block, tex, paper=paper)[1], set())
            for mutation in (dict(label='x'), dict(companion=paper)):
                with self.assertRaisesRegex(ValueError, '(?:Container fields|Plain list owner)'):
                    self.check(block | mutation, tex, paper=paper)
            key = 'sec:refrain:one-two'
            entry = dict(id=key, document='paper-pilot', texts={'en': 'Body.'}, math={})
            native = dict(kind='refrain', quoted=not paper, unit=key)
            with self.assertRaisesRegex(ValueError, 'Plain refrain owner'):
                self.check(native | dict(quoted=True), tex, paper=paper, children={key: [entry]})
            if paper:
                self.assertEqual(self.check(native, tex, children={key: [entry]})[1], {key})
            else:
                with self.assertRaisesRegex(ValueError, 'Plain refrain owner'):
                    self.check(native, tex, paper=False, children={key: [entry]})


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
                register = 'documents/paper/data/ftoo_registers.tex'
                (root/register).parent.mkdir(parents=True)
                (root/register).write_bytes(b'  { nrm:modest }\n  { f:eff~/~nrm:modest }\n')
                marker = ('% generated: '+unit+'\n').encode()
                ref = b'\\begin{epist}[label=e:a, title={Title},\n  ref=nrm:modest]\n'
                for suffix in (b', cites={a:test}', b''):
                    econ = b'\\begin{econ}[label=e:a, title={Title},\n  ref=nrm:modest'+suffix+b']\n'
                    (root/source).write_bytes(marker+econ)
                    declared_fragments(root, [source, register])
                    (root/source).write_bytes(marker+econ.replace(b'e:a', b'nrm:modest'))
                    with self.assertRaisesRegex(ValueError, 'outside a reference'):
                        declared_fragments(root, [source, register])
                (root/source).write_bytes(marker+ref)
                declared_fragments(root, [source, register])
                for extra in (b'nrm:modest', b'ref=nrm:modest]', b'\\label{nrm:modest}'):
                    (root/source).write_bytes(marker+ref+extra+b'\n')
                    with self.assertRaisesRegex(ValueError, 'outside a reference'):
                        declared_fragments(root, [source, register])

    def test_prose_owns_both_sides_of_one_display(self):
        unit = 'sec:corpus:' + 'a' * 64
        blocks = [{'kind': 'paragraph', 'runs': [{'kind': 'text', 'decoded': 'Before,'}]},
                  {'kind': 'equation', 'equation-kind': 'equation', 'star': False,
                   'rows': [{'label': {'key': 'eq:one'}}]},
                  {'kind': 'paragraph', 'runs': [{'kind': 'text', 'decoded': 'after.'}]}]
        display = rb'\begin{equation}x\label{eq:one}\end{equation}'
        body = b'Before,\n'+display+b'\nafter.\n\\par\n'

        def check(data):
            return corpus_slot_bodies(data, unit, 'sample.tex', 'part.tex', pathlib.Path('.'),
                                      set(), [], corpus_by_id={unit: [dict(blocks=blocks)]})

        self.assertEqual(check(body)[0], [b'Before,', display, b'after.'])
        blocks[2]['runs'][0]['decoded'] = 'after “this” — yes.'
        quoted = body.replace(b'after.', b"after "+bytes([96, 96])+b"this'' --- yes.")
        self.assertEqual(check(quoted)[0][-1], quoted.split(b'\n')[2])
        blocks[2]['runs'][0]['decoded'] = 'after.'
        for changed in (body.replace(b'\n', b'\n\n', 1), body.replace(b'Before,', b'after.'), body.replace(b'eq:one', b'eq:two'),
                        body.replace(b'after.', b'after.\n\nextra'), body.replace(b',', b'')):
            with self.assertRaises(ValueError):
                check(changed)

    def test_paragraph_layout_has_one_ordered_prefix(self):
        unit = 'sec:corpus:' + 'a' * 64
        for option in ('lastline', 'stretch=2em', 'stretch=2em,wholewords', 'noindent'):
            prefix = b'\\noindent ' if option == 'noindent' else ('\\PaperParagraph{'+option+'}').encode()
            runs = [dict(kind='paragraph-layout', intent=option), dict(kind='text', decoded='Body.')]
            owner = dict(blocks=[dict(kind='paragraph', runs=runs)])

            def recover(body):
                return corpus_slot_bodies(body+b'Body.\n\\par\n', unit, 'sample.tex', 'part.tex',
                                          pathlib.Path('.'), set(), [], corpus_by_id={unit: [owner]})

            self.assertEqual(recover(prefix)[0], [b'Body.'])
            with self.assertRaises(ValueError):
                recover(prefix+prefix)
            with self.assertRaises(ValueError):
                recover(b'\\noindent ' if option != 'noindent' else b'\\PaperParagraph{lastline}')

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
            bib = root/'documents/paper/references.bib'
            bib.parent.mkdir(parents=True)
            bib.write_text('@article{a:signaling,\n}\n@book{foil:duhem,\n}\n')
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
            def inspect(value, ordered=True, mints=()):
                return checked_econ_fragment(value, 'sec:econ:test', 'fragment.tex', root,
                                             target, ordered, get_mints=lambda: mints)

            linked = data.replace(b' body', b' \\see{pr:span} \\zcref{eq:x}')
            inspect(linked, mints={'pr:span', 'eq:x'})
            for bad in (linked, linked.replace(b'\\see', b'\\input'),
                        data.replace(b'\\textcite', b'\\cite')):
                with self.assertRaises(ValueError):
                    inspect(bad, mints={'eq:x'})
            direct = data.removesuffix(b'\\par\n').replace(b'\\textcite', b'\\parencite')
            inspect(direct, False)
            for bad in (direct.replace(b'\\parencite', b'\\textcite'),
                        direct.replace(b' body', b'\\parencite{a:signaling}'),
                        direct.replace(b' body', b'\\see{pr:span}'),
                        direct.replace(b'a:signaling', b'foil:duhem')):
                with self.assertRaises(ValueError):
                    inspect(bad, False)
            path = statements/'econ.toml'
            original = path.read_text()
            path.write_text(original.replace('"a:signaling"', '"a:signaling", "foil:duhem"'))
            mixed = data.replace(b'a:signaling', b'a:signaling,foil:duhem')
            inspect(mixed)
            with self.assertRaisesRegex(ValueError, 'citation order'):
                inspect(mixed.replace(b'\\textcite{a:signaling,foil:duhem}',
                                      b'\\textcite{foil:duhem,a:signaling}'))
            path.write_text(path.read_text().replace('foil:duhem', 'foil:missing'))
            with self.assertRaisesRegex(ValueError, 'Citation binding'):
                inspect(mixed.replace(b'foil:duhem', b'foil:missing'))
            path.write_text(original)
            self.assertEqual(label, 'e:test')
            with self.assertRaisesRegex(ValueError, 'citation order'):
                inspect(data.replace(b'{a:signaling} body', b'{foil:duhem} body'))
            inspect(data.replace(b' body', b' body \\textcite{foil:duhem}'))
            rich = data.replace(b' body', rb' \emph{test} \textbf{body} \(w\)')
            with self.assertRaisesRegex(ValueError, 'Econ body'):
                inspect(rich)
            def power(value):
                return checked_econ_fragment(value, 'sec:econ:pow', 'fragment.tex', root,
                                             {'sec:econ:pow': label}, True,
                                             statement_by_id={'sec:econ:pow': [tomllib.loads(original)['unit']]})
            power(rich)
            for other in (rb'\leanbare', rb'\anchormetric', rb'\dimwelfare', rb'\dimratio',
                          rb'(\horizon,\welfarescale)', b'x', b'ww'):
                with self.assertRaisesRegex(ValueError, 'Econ body'):
                    power(rich.replace(rb'\(w\)', rb'\('+other+rb'\)'))
            with self.assertRaisesRegex(ValueError, 'Citation binding'):
                inspect(data.replace(b' body', b' \\textcite{foil:missing}'))
            for changed, reason in (
                (data.replace(b'title={Test}', b'title={Other}'), 'Econ options differ'),
                (data.replace(b'\\textcite{a:signaling}', b''), 'Econ citation order differs'),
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
