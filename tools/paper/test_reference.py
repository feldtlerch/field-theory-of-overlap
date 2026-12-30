"""Exercise the screen locator comparison against checked paper counter data."""
import pathlib
import sys
import shutil
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import identities
import prepare
from ledger import auxiliary as paper_auxiliary, check_auxiliary_destinations, check_paragraph_tag_modes
from ledger import check_screen_equations, screen_references
from prepare import declared_fragments


class CompanionEvidence(unittest.TestCase):
    def test_paragraph_tag_pairing_distinguishes_companion_commands(self):
        import json
        from ledger import check_corpus_slot_tag_modes
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            for name in ('tools/paper/fixtures', 'units/corpus', 'generated/documents'):
                (root/name).mkdir(parents=True)
            (root/'generated/documents/inclusions.tsv').write_text('part.tex\tbox\tbox.tex\tcorpus-slot\t10\n')
            (root/'tools/paper/fixtures/tag-print-real.json').write_text(json.dumps(dict(records=[])))

            def check(command, star, fragment):
                (root/'units/corpus/box.toml').write_text(
                    '[unit]\nid="box"\n[[unit.blocks]]\nkind="paragraph"\n'
                    f"runs=[{{kind='paper-tag',command='{command}',star={str(star).lower()},key='a'}}]\n")
                (root/'box.tex').write_text(fragment)
                check_corpus_slot_tag_modes(root, [], {}, {}, None)

            check(r'\ptg', False, r'\ptg{a}')
            check(r'\ptg', True, r'\ptg*{a}')
            with self.assertRaisesRegex(ValueError, 'Corpus tag command sequence'):
                check(r'\ftag', False, '')

    def test_result_tags_pair_across_grants_in_body_order(self):
        import json
        from ledger import check_corpus_slot_tag_modes
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            for name in ('tools/paper/fixtures', 'units/corpus', 'generated/documents'):
                (root/name).mkdir(parents=True)
            (root/'generated/documents/inclusions.tsv').write_text('part.tex\tbox\tbox.tex\tcorpus-slot\t10\n')
            fixture = root/'tools/paper/fixtures/tag-print-real.json'
            fixture.write_text(json.dumps(dict(records=[])))
            slot = root/'units/corpus/box.toml'
            fragment = root/'box.tex'
            header = '[unit]\nid="box"\n[[unit.blocks]]\nkind="result"\n'
            child = '[[unit.blocks.children]]\n'
            grant = child+'kind="granting"\n[[unit.blocks.children.children]]\n'
            slot.write_text(header+child+'kind="equation"\n'+grant+'kind="paragraph"\nruns=[]\n'
                            +child+'kind="use"\nrole="paragraph"\nunit="prose"\n')
            fragment.write_text('Body.')
            check_corpus_slot_tag_modes(root, [], {}, {}, None)

            def paragraph(key):
                return ("kind='paragraph'\n"
                        f"runs=[{{kind='paper-tag',command='\\ftag',star=false,key='{key}'}}]\n")

            slot.write_text(header+child+paragraph('a')+grant+paragraph('b')+child+paragraph('c'))
            keys = 'abc'
            records = [dict(mode='located', source='part.tex:10', site='part:10', command='ftag',
                            star=False, key=k, spelling=k, target_anchor=k, target_page=1) for k in keys]
            fixture.write_text(json.dumps(dict(records=records)))
            rows = [dict(document='main', site='part:10', kind=kind, key=k, spelling=k)
                    for k in keys for kind in ('identity', 'locator')]

            def inspect(order):
                fragment.write_text(''.join(r'\ftag{'+key+'}' for key in order))
                check_corpus_slot_tag_modes(root, rows, {k: dict(spelling=k) for k in keys},
                                            {k: dict(anchor=k, page=1) for k in keys}, unittest.mock.Mock())

            with unittest.mock.patch('ledger.check_destination') as destination:
                inspect(keys)
                self.assertEqual(destination.call_count, 3)
                for bad in ('bac', 'ac'):
                    with self.assertRaisesRegex(ValueError, 'Corpus tag command sequence'):
                        inspect(bad)

    def test_economics_tags_pair_in_body_order(self):
        import json
        from ledger import check_corpus_slot_tag_modes
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            for name in ('tools/paper/fixtures', 'units/corpus', 'units/statements', 'generated/documents'):
                (root/name).mkdir(parents=True)
            (root/'generated/documents/inclusions.tsv').write_text('part.tex\tbox\tbox.tex\tcorpus-slot\t10\n')
            (root/'units/corpus/box.toml').write_text(
                '[unit]\nid="box"\n[[unit.blocks]]\nkind="use"\nrole="econ"\nunit="econ"\n')
            (root/'units/statements/body.toml').write_text(
                '[unit]\nid="econ"\n[unit.texts]\nen="@tag{a} and @tag{b}"\n')
            keys = ['a', 'b']
            capture = [dict(mode='located', source='part.tex:10', site='part:10', command='ftag', star=False,
                            key=k, spelling=k, target_anchor=k, target_page=1) for k in keys]
            (root/'tools/paper/fixtures/tag-print-real.json').write_text(json.dumps(dict(records=capture)))
            rows = [dict(document='main', site='part:10', kind=kind, key=k, spelling=k)
                    for k in keys for kind in ('identity', 'locator')]
            pdf = unittest.mock.Mock()
            pdf.destination.return_value = (1, 'a')
            def inspect(value):
                (root/'box.tex').write_text(value)
                check_corpus_slot_tag_modes(root, rows, {k: dict(spelling=k) for k in keys},
                                            {k: dict(anchor=k, page=1) for k in keys}, pdf)
            with unittest.mock.patch('ledger.check_destination') as destination:
                inspect(r'\ftag{a}\ftag{b}')
                self.assertEqual(destination.call_count, 2)
                for bad in ('', r'\ftag{b}', r'\ftag{a}\ftag{b}\ftag{c}',
                            r'\ftag{b}\ftag{a}', r'\ftag*{a}\ftag{b}'):
                    with self.assertRaisesRegex(ValueError, 'Corpus tag command sequence'):
                        inspect(bad)

    def test_appendix_body_keeps_one_owner(self):
        import ledger
        block = {'kind': 'app-block'}
        body = r'\appblock{app:unit}{Heading}First.' + '\n\nSecond.\n'
        rows = list(ledger.fragment_owners(body, [{'blocks': [block]}], 'app:unit'))
        self.assertEqual([(row[0], row[2], row[3]) for row in rows], [(0, 0, block), (2, 0, block)])

    def test_series_locators_require_their_counter_and_command(self):
        for locator, kind in [('B4', 'buildable'), ('T1', 'wtheorem'),
                              ('R2', 'refusal'), ('W3', 'willitem')]:
            key = locator[0] + ':sample'
            target = {'default': locator, 'page': '7', 'anchor': 'item', 'zc@type': kind}
            screen = f'<a href="#item">{locator}</a><!-- zcref {key} -->'
            self.assertEqual(screen_references(screen, {key: target}), [(key, target)])
            for wrong in [screen.replace('zcref', 'see').replace('">', '">→ '),
                          screen.replace(locator, locator + '1')]:
                with self.assertRaises(ValueError):
                    screen_references(wrong, {key: target})
            with self.assertRaises(ValueError):
                screen_references(screen, {key: {**target, 'zc@type': 'section'}})

    def test_statement_paragraph_refuses_first_virtue(self):
        import ledger
        calls = [('virtue', 'wonder')]
        with self.assertRaisesRegex(ValueError, 'cannot mint'):
            ledger.check_native_virtue_row('v:wonder', 'virtue-first', 0,
                                           'sec:coda:eight-words', calls, 'paragraph')

    def test_paper_slot_statement_child_cannot_mint_first_virtue(self):
        import ledger
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            units = root/'units/corpus'
            units.mkdir(parents=True)
            (units/'slot.toml').write_text(
                '[unit]\nid="sec:demo:slot"\n[[unit.blocks]]\nkind="paragraph"\n'
                '[[unit.blocks]]\nkind="use"\nunit="sec:demo:child"\nrole="paragraph"\n')
            body = root/'generated/documents'
            body.mkdir(parents=True)
            (body/'slot.tex').write_text('Intro.\n\n\\virtue{wonder}\n')
            (body/'inclusions.tsv').write_text(
                'documents/paper/parts/coda.tex\tsec:demo:slot\tgenerated/documents/slot.tex\tcorpus-slot\t3\n')
            shipped = 'main|1|virtue-first|v:wonder|||parts/coda.tex:5#virtue=0'
            with self.assertRaisesRegex(ValueError, 'cannot mint.*sec:demo:child'):
                ledger.slot_virtues(root, shipped, ledger.slot_sites(root))

    def test_structural_virtue_owners(self):
        import ledger
        unit = 'sec:demo:slot'
        child = dict(kind='use', unit='sec:demo:child', role='paragraph')
        for kind in ('result', 'statement'):
            with self.subTest(kind=kind):
                blocks = [dict(kind=kind, children=[dict(kind='paragraph'), child])]
                body = '\\begin{'+kind+'}\n  Intro.\n\n  \\virtue{wonder}\n\\end{'+kind+'}\n'
                rows = list(ledger.fragment_owners(body, [dict(blocks=blocks)], unit))
                self.assertEqual(rows[2][3], child)
                with self.assertRaisesRegex(ValueError, 'cannot mint'):
                    ledger.check_native_virtue_row('v:wonder', 'virtue-first', 0,
                        child['unit'], [('virtue', 'wonder')], rows[2][3]['role'])
        blocks = [dict(kind='itemize'), dict(kind='paragraph'), child]
        body = '\\begin{itemize}\n\\item One.\n\nTwo.\n\\end{itemize}\n\n\\virtue{wonder}\n\nLater.\n'
        rows = list(ledger.fragment_owners(body, [dict(blocks=blocks)], unit))
        self.assertEqual(rows[-2][2:], (1, blocks[1]))
        self.assertEqual(rows[-1][2:], (2, child))

        paragraph = dict(kind='paragraph')
        equation = dict(kind='equation')
        econ = dict(kind='use', unit='sec:demo:econ', role='econ')
        grant = dict(kind='granting', children=[paragraph, child])
        result = dict(kind='result', children=[grant])
        cases = [
            ([equation, child], r'\begin{equation}x\end{equation}', 1, child),
            ([paragraph, equation, child], 'Intro.\n\n'+r'\begin{align}x&=y\end{align}', 2, child),
            ([econ, paragraph], r'\begin{econ}[key]Body.\end{econ}', 1, paragraph),
            ([result, paragraph], '\\begin{remark}\n  \\begin{granting}{a}\n  Intro.\n'
             '  Child.\n  \\end{granting}\n\\end{remark}', 1, paragraph),
        ]
        for blocks, prefix, index, expected in cases:
            with self.subTest(prefix=prefix), tempfile.TemporaryDirectory() as directory:
                root = pathlib.Path(directory)
                owners = [dict(blocks=blocks)]
                body = prefix+'\n\n\\virtue{wonder}\n'
                rows = list(ledger.fragment_owners(body, owners, unit))
                offset = prefix.count('\n')+2
                self.assertEqual(rows[-1], (offset, r'\virtue{wonder}', index, expected))
                if blocks[0] == result:
                    self.assertEqual(rows[2][2:], (0, paragraph))
                    self.assertEqual(rows[3][2:], (0, child))
                (root/'slot.tex').write_text(body)
                inclusion = ('documents/paper/parts/coda.tex', unit, 'slot.tex', 'corpus-slot', 3)
                with unittest.mock.patch.object(ledger, 'corpus_owners', return_value={unit: owners}), \
                     unittest.mock.patch.object(ledger, 'prepared_inclusion_lines', return_value=[inclusion]):
                    sites = ledger.slot_sites(root)
                    site = 'parts/coda.tex:'+str(3+offset)
                    owner = unit+'::paragraph:'+str(index)
                    self.assertEqual(sites[site], owner)
                    shipped = 'main|1|virtue-first|v:wonder|||'+site+'#virtue=0'
                    if expected == child:
                        with self.assertRaisesRegex(ValueError, 'cannot mint.*'+child['unit']):
                            ledger.slot_virtues(root, shipped, sites)
                    else:
                        self.assertEqual(ledger.slot_virtues(root, shipped, sites),
                                         [dict(unit=owner, key='v:wonder', first=True)])
        with self.assertRaisesRegex(ValueError, 'unconsumed container child'):
            list(ledger.fragment_owners('\\begin{remark}\n  Intro.\n\\end{remark}\n',
                                        [dict(blocks=[result])], unit))

    def test_renumbered_companion_converges(self):
        self.refresh_companion(4, 3)

    def test_shifted_companion_page_converges(self):
        self.refresh_companion(2, 8)

    def test_combined_companion_shift_converges(self):
        self.refresh_companion(4, 8)

    def refresh_companion(self, number, page):
        import json
        import ledger
        shipped = 'main_explainer|1|locator|FTOO-sec:a|||explainer/explainer.tex:31'
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            installed = root/'generated/paper/companion-targets.json'
            screen = root/'generated/documents/explainer-pilot/en.labels.md'
            for path in (installed, screen):
                path.parent.mkdir(parents=True, exist_ok=True)

            def pair(counter, leaf):
                aux = {'sec:a': {'zc@type':'section', 'default':str(counter),
                                 'title':"Reader's scope", 'anchor':f'section.{counter}',
                                 'page':str(leaf)}}
                rows = ledger.companion_targets(aux, unittest.mock.Mock(destination=lambda _: leaf))
                return json.dumps(dict(schema=1, targets=list(rows.values())))

            identity = 'main_explainer|1|identity|sec:a|Scope|paper|explainer/explainer.tex:31'
            lookup = {'sec:a': dict(status='paper', spelling='Scope')}
            tags = [dict(key='sec:a', star=False, located=True)]

            def link(command, text):
                return f'<a href="../paper-pilot/en.md#scope">{text}</a><!-- {command} sec:a -->'

            def regenerate(counter, leaf):
                screen.write_text('\n'.join([
                    link('papertitlecref*', f'§{counter} (Reader’s scope, p.\u00a0{leaf})'),
                    link('psee', f'→ §{counter}'),
                    link('ptg', f'Scope (§{counter})')]))

            def check():
                ledger.check_installed_companions(root, targets, '\n'.join([shipped]*3+[identity]),
                                                  lookup, tags)

            installed.write_text(pair(2, 3))
            regenerate(number, 3)
            fresh = pair(number, page)
            targets = {row['key']:row for row in json.loads(fresh)['targets']}
            check()
            self.assertNotEqual(installed.read_text(), fresh)
            installed.write_text(fresh)
            if page != 3:
                with self.assertRaises(ValueError):
                    check()
            regenerate(number, page)
            check()
            self.assertEqual(installed.read_text(), fresh)

    def test_companion_stale_locator_and_missing_page(self):
        import json
        import ledger
        locator = 'main_explainer|1|locator|FTOO-sec:a|||explainer/explainer.tex:31'
        identity = 'main_explainer|1|identity|sec:a|Scope|paper|explainer/explainer.tex:31'
        lookup = {'sec:a': dict(status='paper', spelling='Scope')}
        tags = [dict(key='sec:a', star=False, located=True)]
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            installed = root/'generated/paper/companion-targets.json'
            screen = root/'generated/documents/explainer-pilot/en.labels.md'
            for path in (installed, screen):
                path.parent.mkdir(parents=True, exist_ok=True)
            row = dict(key='sec:a', external='FTOO-sec:a', locator='§2', title='Scope', auxiliary_page=3)
            for command, visible in [('psee', '→ §2'), ('ptg', 'Scope (§2)'),
                                     ('papertitlecref*', '§2 (Scope, p.\u00a03)'),
                                     ('papercref*', '§2, p.\u00a03'),
                                     ('papercref', '§2'), ('papertitlecref', '§2 (Scope)')]:
                def check(target):
                    ledger.check_installed_companions(root, {'sec:a': target}, shipped, lookup, prints)

                shipped, prints = (identity+'\n'+locator, tags) if command == 'ptg' else (locator, [])
                screen.write_text(f'<a href="../paper-pilot/en.md#scope">{visible}</a><!-- {command} sec:a -->')
                with self.subTest(command=command):
                    installed.write_text(json.dumps(dict(schema=1, targets=[row])))
                    check(row)
                    with self.assertRaisesRegex(ValueError, 'locator|changed printed'):
                        check(dict(row, locator='§4'))
                    if command.startswith('papertitle'):
                        with self.assertRaisesRegex(ValueError, 'changed printed'):
                            check(dict(row, title='New scope'))
                    installed.write_text(json.dumps(dict(schema=1, targets=[])))
                    if command.endswith('*'):
                        with self.assertRaisesRegex(ValueError, 'absent installed companion page'):
                            check(row)
                    else:
                        check(row)

    def test_paired_target_mutations(self):
        import json
        import ledger
        row = dict(external='FTOO-sec:a', key='sec:a', zc_type='section', counter='2',
                   locator='§2', title='Scope', anchor='section.2', auxiliary_page=3,
                   destination_page=3)
        aux = {'sec:a': {'zc@type':'section','default':'2','title':'Scope',
                         'anchor':'section.2','page':'3'}}
        pdf = unittest.mock.Mock(destination=lambda _: 3)
        self.assertEqual(ledger.companion_targets(aux, pdf), {'sec:a': row})
        with self.assertRaises(ValueError):
            ledger.companion_targets(aux, unittest.mock.Mock(destination=lambda _: 4))
        with self.assertRaises(ValueError):
            ledger.companion_targets({}, pdf)

    def test_companion_spelling_and_occurrence_evidence(self):
        import ledger
        targets = {'sec:a': dict(external='FTOO-sec:a', locator='§2', title='Scope', auxiliary_page=3)}
        link = '<a href="../paper-pilot/en.md#scope">§2 (Scope, p.\u00a03)</a><!-- papertitlecref* sec:a -->'
        row = 'main_explainer|1|locator|FTOO-sec:a|||explainer/explainer.tex:31'
        ledger.check_explainer_occurrences(link, targets, row, {})
        for changed in [link.replace('Scope', 'Prior'), link.replace('3)', '4)'),
                        link.replace('paper-pilot', 'other'), link.replace('cref*', 'cref')]:
            with self.assertRaises(ValueError):
                ledger.check_explainer_occurrences(changed, targets, row, {})
        with self.assertRaises(ValueError):
            ledger.check_explainer_occurrences(link+link, targets, row, {})
        tag = '<a href="../paper-pilot/en.md#scope">Scope</a><!-- ptg* sec:a -->'
        identity = 'main_explainer|1|identity|sec:a|Scope|paper|explainer/explainer.tex:31'
        binding = dict(status='paper', spelling='Scope', target=('node:scope','node'))
        prints = [dict(key='sec:a', star=True, located=False)]
        ledger.check_explainer_occurrences(tag, targets, identity, {'sec:a': binding}, prints)
        located = identity+'\n'+row
        capture = [dict(site='explainer/explainer.tex:31', page=1, key='sec:a',
                        star=False, mode='located')]
        sites = {'explainer/explainer.tex:31': 'paragraph'}
        proof = ledger.companion_rows(capture, located, sites)
        with self.assertRaises(ValueError):
            ledger.check_explainer_occurrences(tag.replace('ptg*', 'ptg'), targets,
                                                located, {'sec:a': binding}, proof)
        with self.assertRaises(ValueError):
            ledger.companion_rows(capture, identity, sites)
        for status in ('admitted', 'candidate'):
            with self.assertRaises(ValueError):
                ledger.check_explainer_occurrences(tag, targets, identity,
                                                   {'sec:a': dict(binding, status=status)}, prints)


class EquationEvidence(unittest.TestCase):
    def test_bounded_counter_trace_and_auxiliary_comparison(self):
        # A compact native counter trace: inner layouts never create an outer event.
        events = [
            ('section', -1, None), ('section', 0, None),
            ('equation', None, None),
            ('align', None, 'eq:after-unlabeled'),
            ('notag', None, None), ('nonumber', None, None),
            ('align', None, 'eq:after-suppression'),
            ('gathered', None, None), ('split', None, None),
            ('cases', None, None), ('pmatrix', None, None), ('array', None, None),
            ('section', 7, None), ('equation', None, 'eq:assigned'),
            ('appendix', 'A', None), ('equation', None, 'eq:appendix'),
        ]
        section = None
        number = 0
        planned = {}
        for kind, value, key in events:
            if kind in ('section', 'appendix'):
                section, number = value, 0
            elif kind in ('equation', 'align'):
                number += 1
                if key:
                    planned[key] = f'{section}.{number}'
        self.assertEqual(planned, {
            'eq:after-unlabeled': '0.2',
            'eq:after-suppression': '0.3',
            'eq:assigned': '7.1',
            'eq:appendix': 'A.1',
        })
        native_auxiliary = {key: {'default': value, 'page': '1',
                                  'anchor': 'equation.'+value, 'zc@type': 'equation'}
                            for key, value in planned.items()}
        for key, value in planned.items():
            reference = f'<a href="#equation">Eq. {value}</a><!-- zcref {key} -->'
            self.assertEqual(len(screen_references(reference, native_auxiliary)), 1)
            changed = {**native_auxiliary, key: {**native_auxiliary[key], 'default': '9.9'}}
            with self.assertRaisesRegex(ValueError, 'number differs'):
                screen_references(reference, changed)

    def test_equation_reference_and_unreferenced_target(self):
        key = 'eq:fixture:one'
        target = {key: {'default': '0.1', 'page': '2', 'anchor': 'equation.0.1',
                        'zc@type': 'equation'}}
        screen = '<a href="#equation-eq-fixture-one">Eq. 0.1</a><!-- zcref '+key+' -->'
        self.assertEqual(len(screen_references(screen, target)), 1)
        with self.assertRaises(ValueError):
            screen_references(screen.replace('zcref', 'see'), target)
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            labels = root/'generated/documents/paper-pilot/en.labels.md'
            labels.parent.mkdir(parents=True)
            row = ('<!-- equation-row unit:fixture equation 0 none none -->\n'
                   '<!-- equation unit:fixture '+key+' -->\n'
                   '$$\nx\n$$\n\n<a id="equation-eq-fixture-one"></a> (0.1)')
            labels.write_text(row)
            inclusions = root/'generated/documents/inclusions.tsv'
            inclusions.write_text('source\tunit:fixture\tfragment.tex\tcorpus-slot\t1\n')
            (root/'fragment.tex').write_text('\\label{'+key+'}')
            class Pdf:
                def destination(self, anchor):
                    return 2 if anchor == 'equation.0.1' else None
            requests = {key: ('units/corpus/fixture.toml', 'unit:fixture')}
            check_screen_equations(root, target, Pdf(), requests)
            aligned = row.replace('equation 0', 'align 0 none none -->\n<!-- equation-row unit:fixture align 1')
            labels.write_text(aligned.replace('$$\nx\n$$', '$$\n\\begin{aligned}\nx&y\\\\\na&b\n\\end{aligned}\n$$'))
            check_screen_equations(root, target, Pdf(), requests)
            for changed in (row.replace('$$', '$'), row.replace('(0.1)', '(0.2)'),
                            row.replace('unit:fixture', 'unit:wrong'),
                            row.replace('equation-eq-fixture-one', 'equation-wrong')):
                labels.write_text(changed)
                with self.assertRaises(ValueError):
                    check_screen_equations(root, target, Pdf(), requests)


def selftest():
    class Destination:
        def destination(self, anchor):
            return {'anchor.rep': 78}.get(anchor)

    check_auxiliary_destinations(('bd:rep',),
                                 {'bd:rep': {'anchor': 'anchor.rep', 'page': '78'}}, Destination())
    for targets in ({'bd:rep': {'anchor': 'anchor.rep', 'page': '79'}}, {}):
        try:
            check_auxiliary_destinations(('bd:rep',), targets, Destination())
        except ValueError as error:
            assert 'auxiliary/PDF page discrepancy' in str(error) or 'unresolved auxiliary target' in str(error), error
        else:
            raise AssertionError('auxiliary destination refusal')
    try:
        check_auxiliary_destinations(('bd:rep',),
                                     {'bd:rep': {'anchor': 'missing', 'page': '78'}}, Destination())
    except ValueError as error:
        assert 'missing PDF destination' in str(error), error
    else:
        raise AssertionError('missing auxiliary PDF destination')
    auxiliary = {
        'app:self-limit': {'default': 'G', 'page': '106', 'anchor': 'appendix.G', 'zc@type': 'appendix'},
        'sec:front': {'default': '0', 'page': '1', 'anchor': 'section.0', 'zc@type': 'section'},
        'subsec:part-e': {'default': '17.0', 'page': '80', 'anchor': 'subsection.17.0', 'zc@type': 'section'},
        'subsec:coda:tenses': {'default': '22.1', 'page': '104', 'anchor': 'subsection.22.1', 'zc@type': 'section'},
        'maint:ident': {'default': '7.6', 'page': '39', 'anchor': 'theorem.7.6', 'zc@type': 'proposition'},
    }
    result = '<a href="../paper-pilot/en.md#result-maint-ident">Prop. 7.6</a><!-- zcref maint:ident -->'
    assert len(screen_references(result, auxiliary)) == 1
    appendix_result = '<a href="../paper-pilot/en.md#result-appendix">Prop. A.3</a><!-- zcref prop:appendix -->'
    appendix_auxiliary = {**auxiliary, 'prop:appendix': {
        'default': 'A.3', 'page': '109', 'anchor': 'proposition.A.3',
        'zc@type': 'proposition'}}
    assert len(screen_references(appendix_result, appendix_auxiliary)) == 1
    for changed, reason in [
        (appendix_result.replace('A.3', 'AA.3'), 'malformed'),
        (appendix_result.replace('A.3', 'A.03'), 'malformed'),
        (appendix_result.replace('A.3', 'A.4'), 'number differs'),
    ]:
        try:
            screen_references(changed, appendix_auxiliary)
        except ValueError as error:
            assert reason in str(error), (reason, error)
        else:
            raise AssertionError(reason)
    for changed, reason in [
        (result.replace('Prop. 7.6', 'Prop. 7.7'), 'number differs'),
        (result.replace('maint:ident', 'maint:missing'), 'target absent'),
        (result.replace('zcref', 'see'), 'command and printed form differ'),
    ]:
        try:
            screen_references(changed, auxiliary)
        except ValueError as error:
            assert reason in str(error), (reason, error)
        else:
            raise AssertionError(reason)
    screen = '<a href="../paper-pilot/en.md#method-self-limit">→ appendix G</a><!-- see app:self-limit -->'
    assert len(screen_references(screen, auxiliary)) == 1
    bare = '<a href="../paper-pilot/en.md#method-self-limit">appendix G</a><!-- zcref app:self-limit -->'
    assert len(screen_references(bare, auxiliary)) == 1
    wrong_kind = {**auxiliary, 'app:self-limit': {**auxiliary['app:self-limit'], 'zc@type': 'section'}}
    try:
        screen_references(bare, wrong_kind)
    except ValueError as error:
        assert 'reference kind differs' in str(error), error
    else:
        raise AssertionError('reference kind differs')
    for changed, reason in [
        (bare.replace('appendix G', 'appendix H'), 'number differs'),
        (bare.replace('zcref', 'see'), 'command and printed form differ'),
        (bare.replace('app:self-limit', 'app:missing'), 'target absent'),
    ]:
        try:
            screen_references(changed, auxiliary)
        except ValueError as error:
            assert reason in str(error), (reason, error)
        else:
            raise AssertionError(reason)
    for label, number in [('sec:front', '0'), ('subsec:part-e', '17.0'),
                          ('subsec:coda:tenses', '22.1')]:
        regular = f'<a href="../paper-pilot/en.md#target">→ §{number}</a><!-- see {label} -->'
        assert len(screen_references(regular, auxiliary)) == 1
        for changed in [regular.replace(f'§{number}', '§00'),
                        regular.replace(f'§{number}', '§17.00'),
                        regular.replace(f'§{number}', '§22.1.0'),
                        regular.replace(f'§{number}', '§')]:
            try:
                screen_references(changed, auxiliary)
            except ValueError as error:
                assert 'malformed' in str(error), error
            else:
                raise AssertionError(changed)
    for changed, reason in [
        (screen.replace('appendix G', 'appendix H'), 'number differs'),
        (screen.replace('app:self-limit', 'app:absent'), 'target absent'),
        (screen.replace('→', '=>'), 'malformed'),
    ]:
        try:
            screen_references(changed, auxiliary)
        except ValueError as error:
            assert reason in str(error), (reason, error)
        else:
            raise AssertionError(reason)

    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        (root/'main.aux').write_text('\\zref@newlabel{bd:rep}{\\default{20.1}\\page{78}}\n', encoding='utf-8')
        assert paper_auxiliary(root, 'main', ('bd:rep',))['bd:rep']['default'] == '20.1'
        for changed, reason in [
            ('', 'Auxiliary definition count differs'),
            ('\\zref@newlabel{bd:rep}{}\n'*2, 'Auxiliary definition count differs'),
        ]:
            (root/'main.aux').write_text(changed, encoding='utf-8')
            try:
                paper_auxiliary(root, 'main', ('bd:rep',))
            except ValueError as error:
                assert reason in str(error), (reason, error)
            else:
                raise AssertionError(reason)

    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        (root/'generated/documents').mkdir(parents=True)
        (root/'units/statements').mkdir(parents=True)
        (root/'generated/documents/inclusions.tsv').write_text(
            'documents/paper/parts/partF.tex\tsec:fixture\tgenerated/documents/fixture.tex\tparagraph\t315\n',
            encoding='utf-8')
        (root/'units/statements/fixture.toml').write_text(
            '[unit]\nid = "sec:fixture"\n[unit.texts]\nen = "@tag{bd:rep} is a boundary."\n',
            encoding='utf-8')
        fragment = root/'generated/documents/fixture.tex'
        fragment.write_text('\\PaperNativeParagraph{sec:fixture}{\\ftag{bd:rep} is a boundary.}\n',
                            encoding='utf-8')
        identity = dict(document='main', kind='identity', key='bd:rep',
                        site='parts/partF.tex:315')
        check_paragraph_tag_modes(root, [identity])
        (root/'generated/documents/slot.tex').write_text(
            'heading\nchild\nparagraph\n', encoding='utf-8')
        original_inclusions = (root/'generated/documents/inclusions.tsv').read_text(
            encoding='utf-8')
        (root/'generated/documents/inclusions.tsv').write_text(
            ''.join(f'documents/paper/parts/partF.tex\tsec:fixture:slot-{index}\t'
                    f'generated/documents/slot.tex\tcorpus-slot\t{line}\n'
                    for index, line in enumerate((300, 310))) + original_inclusions,
            encoding='utf-8')
        shifted = dict(identity, site='parts/partF.tex:319')
        check_paragraph_tag_modes(root, [shifted])
        try:
            check_paragraph_tag_modes(root, [identity])
        except ValueError as error:
            assert 'shipped association differs' in str(error), error
        else:
            raise AssertionError('source marker mistaken for prepared site')
        (root/'generated/documents/inclusions.tsv').write_text(
            original_inclusions, encoding='utf-8')
        for rows, reason in [
            ([identity, dict(identity, kind='locator')], 'print mode differs'),
            ([], 'shipped association differs'),
            ([identity, identity], 'shipped association differs'),
        ]:
            try:
                check_paragraph_tag_modes(root, rows)
            except ValueError as error:
                assert reason in str(error), (reason, error)
            else:
                raise AssertionError(reason)
        fragment.write_text('\\PaperNativeParagraph{sec:fixture}{\\ftag{bd:fab} is a boundary.}\n',
                            encoding='utf-8')
        try:
            check_paragraph_tag_modes(root, [identity])
        except ValueError as error:
            assert 'command sequence differs' in str(error), error
        else:
            raise AssertionError('command sequence differs')

        (root/'units/statements/fixture.toml').write_text(
            '[unit]\nid = "sec:fixture"\n[unit.documentary-targets]\n'
            'representation = "bd:rep"\nfabrication = "bd:fab"\n'
            '[unit.texts]\nen = "@handle{representation} and @handle{fabrication}."\n',
            encoding='utf-8')
        fragment.write_text('\\PaperNativeParagraph{sec:fixture}{\\handle{bd:rep} and \\handle{bd:fab}.}\n',
                            encoding='utf-8')
        check_paragraph_tag_modes(root, [])
        fragment.write_text('\\PaperNativeParagraph{sec:fixture}{\\handle{bd:fab} and \\handle{bd:rep}.}\n',
                            encoding='utf-8')
        try:
            check_paragraph_tag_modes(root, [])
        except ValueError as error:
            assert 'handle command sequence differs' in str(error), error
        else:
            raise AssertionError('swapped handles')

    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        (root/'generated/documents').mkdir(parents=True)
        (root/'units/statements').mkdir(parents=True)
        owner = root/'units/statements/andreoni-joint.toml'
        shutil.copyfile(pathlib.Path(__file__).resolve().parents[2]/
                        'units/statements/andreoni-joint.toml', owner)
        (root/'generated/documents/fixture.tex').write_text('\\ftag{J:occ}\n', encoding='utf-8')
        inclusions = root/'generated/documents/inclusions.tsv'
        for marker in (424, 425):
            inclusions.write_text(
                f'documents/paper/parts/appendices.tex\tsec:log:andreoni-joint\t'
                f'generated/documents/fixture.tex\tparagraph\t{marker}\n', encoding='utf-8')
            rows = [dict(document='main', kind=kind, key='J:occ',
                         site=f'parts/appendices.tex:{marker}') for kind in ('identity', 'locator')]
            check_paragraph_tag_modes(root, rows)
            try:
                check_paragraph_tag_modes(root, rows[:1])
            except ValueError as error:
                assert 'print mode differs' in str(error), error
            else:
                raise AssertionError('located mode flip')
        original = owner.read_bytes()
        owner.write_bytes(original.replace(b'@tag{J:occ}', b'@tag{J:occ} @tag{J:occ}'))
        try:
            check_paragraph_tag_modes(root, rows)
        except ValueError as error:
            assert 'tag command sequence differs' in str(error), error
        else:
            raise AssertionError('copied located occurrence')
        owner.write_bytes(original)
        owner.write_bytes(owner.read_bytes().replace(b'joint no antecedent', b'joint no premise'))
        try:
            check_paragraph_tag_modes(root, rows)
        except ValueError as error:
            assert 'Located paragraph tag owner changed' in str(error), error
        else:
            raise AssertionError('Located paragraph tag owner changed')

    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        (root/'generated/documents').mkdir(parents=True)
        (root/'documents/paper/parts').mkdir(parents=True)
        source = 'documents/paper/parts/fixture.tex'
        fragment = root/'generated/documents/fixture.tex'
        fragment.write_text('\\PaperNativeParagraph{sec:fixture}{\\handle{bd:rep} is a boundary.}\n',
                            encoding='utf-8')
        (root/'generated/documents/inclusions.tsv').write_text(
            source+'\tsec:fixture\tgenerated/documents/fixture.tex\tparagraph\t1\n',
            encoding='utf-8')
        original_bindings = identities.bindings
        original_prepare_bindings = prepare.bindings
        original_assembly_json = prepare.assembly_json
        identities.bindings = lambda unused: {
            'bd:rep': {'source_status': 'paper', 'spelling': 'bd:rep'}}
        prepare.bindings = identities.bindings
        prepare.assembly_json = lambda unused: '{"native_targets":[]}'
        try:
            for suffix, reason in [
                ('\\ftag{bd:rep}\n', None),
                ('\\ptg{bd:rep}\n', None),
                ('\\hdr{bd:rep}\n', 'Retained authored auxiliary target'),
                ('\\ftoolabel{bd:rep}\n', 'Retained authored auxiliary target'),
            ]:
                (root/source).write_text('% generated: sec:fixture\n'+suffix, encoding='utf-8')
                if reason is None:
                    declared_fragments(root, (source,))
                else:
                    try:
                        declared_fragments(root, (source,))
                    except ValueError as error:
                        assert reason in str(error), (reason, error)
                    else:
                        raise AssertionError(reason)
            fragment.write_text('\\PaperNativeParagraph{sec:fixture}{\\handle{bd:fab} is a boundary.}\n',
                                encoding='utf-8')
            try:
                declared_fragments(root, (source,))
            except ValueError as error:
                assert 'Fragment handle binding differs' in str(error), error
            else:
                raise AssertionError('Fragment handle binding differs')
            fragment.write_text('\\PaperNativeParagraph{sec:fixture}{\\handle{bd:rep} is a boundary.}\n',
                                encoding='utf-8')
            other_source = 'documents/paper/parts/other.tex'
            (root/other_source).write_text('% generated: sec:other\n', encoding='utf-8')
            (root/'generated/documents/other.tex').write_text(
                '\\PaperNativeParagraph{sec:other}{\\handle{bd:rep} is another boundary.}\n',
                encoding='utf-8')
            (root/'generated/documents/inclusions.tsv').write_text(
                source+'\tsec:fixture\tgenerated/documents/fixture.tex\tparagraph\t1\n'
                +other_source+'\tsec:other\tgenerated/documents/other.tex\tparagraph\t1\n',
                encoding='utf-8')
            try:
                declared_fragments(root, (source, other_source))
            except ValueError as error:
                assert 'Duplicate auxiliary handle' in str(error), error
            else:
                raise AssertionError('Duplicate auxiliary handle')
        finally:
            identities.bindings = original_bindings
            prepare.bindings = original_prepare_bindings
            prepare.assembly_json = original_assembly_json


if __name__ == '__main__':
    selftest()
