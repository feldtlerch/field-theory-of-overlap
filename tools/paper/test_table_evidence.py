"""Direct controls for the located nine-kind table evidence."""

from collections import Counter
import copy
from pathlib import Path
import sys
import unittest

if __package__:
    sys.path.insert(0, str(Path(__file__).resolve().parent))

from pdf_text import Pdf
import table_evidence as table


ROOT = Path(__file__).resolve().parents[2]
class TableEvidence(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / table.SOURCE).read_bytes()
        cls.pdf = (ROOT / table.PDF).read_bytes()
        cls.pages = Pdf(ROOT / table.PDF).raw_layout_pages()
        cls.source_rows = table.source_table(cls.source)
        cls.page_number, cls.caption, cls.cells = table.located_cells(cls.pages)

    def test_delivered_table_has_all_located_cells_and_caption(self):
        actual = table.capture(self.source, self.pdf, self.pages)
        lines = table.source_lines(self.source)
        first, last = table.source_bounds(lines)
        self.assertEqual(actual['source_lines'], [first, last])
        self.assertTrue(lines[first - 1].strip().startswith(r'\begin{table}'))
        self.assertEqual(lines[last - 1].strip(), r'\end{table}')
        self.assertEqual(sum(line.strip() == table.LABEL for line in lines), 1)
        self.assertEqual(table.compare(self.source_rows, self.cells), self.source_rows)
        self.assertEqual(actual['source_cells'][0][0], '')
        self.assertEqual(sum(bool(cell) for row in actual['source_cells'] for cell in row), 15)
        self.assertEqual(len(self.cells), 4)
        self.assertTrue(all(len(row) == 4 for row in self.cells))
        self.assertEqual(actual['caption']['text'], 'Table 0.1: Nine kinds of act')
        self.assertEqual(actual['page'], self.page_number)

    def test_source_location_follows_its_label(self):
        shifted_source = b'% preceding source edit\n' + self.source
        original = table.capture(self.source, self.pdf, self.pages)
        shifted = table.capture(shifted_source, self.pdf, self.pages)
        self.assertEqual(shifted['source_lines'],
                         [number + 1 for number in original['source_lines']])
        self.assertEqual(shifted['source_cells'], original['source_cells'])
        self.assertNotEqual(shifted['source_sha256'], original['source_sha256'])

    def test_duplicate_table_label_refuses_single_occurrence(self):
        label = table.LABEL.encode('utf-8')
        self.assertEqual(self.source.count(label), 1)
        changed = self.source.replace(label, label + b'\n' + label, 1)
        with self.assertRaises(table.EvidenceFault) as raised:
            table.source_table(changed)
        self.assertEqual((raised.exception.code, raised.exception.detail),
                         ('SourceInvalid', 'table label must occur once'))

    def test_swapped_cells_keep_all_text_but_refuse_position(self):
        changed = copy.deepcopy(self.cells)
        left, right = changed[1][1], changed[1][2]
        left['lines'], right['lines'] = right['lines'], left['lines']
        before = Counter(tuple(cell['lines']) for row in self.cells for cell in row)
        after = Counter(tuple(cell['lines']) for row in changed for cell in row)
        self.assertEqual(before, after)
        with self.assertRaises(table.EvidenceFault) as raised:
            table.compare(self.source_rows, changed)
        self.assertEqual((raised.exception.code, raised.exception.detail.split(':', 1)[0]),
                         ('CellPositionChanged', 'cell 1,1'))

    def test_missing_body_cell_refuses_its_position(self):
        changed = copy.deepcopy(self.cells)
        changed[2][3]['lines'] = []
        with self.assertRaises(table.EvidenceFault) as raised:
            table.compare(self.source_rows, changed)
        self.assertEqual((raised.exception.code, raised.exception.detail),
                         ('CellMissing', 'cell 2,3 has no text'))

    def test_changed_word_refuses_its_position(self):
        changed = copy.deepcopy(self.cells)
        changed[1][1]['lines'][1] = 'that comes away'
        with self.assertRaises(table.EvidenceFault) as raised:
            table.compare(self.source_rows, changed)
        self.assertEqual(raised.exception.code, 'CellTextChanged')
        self.assertTrue(raised.exception.detail.startswith('cell 1,1:'))

    def test_wrap_inside_one_header_cell_stays_equal(self):
        pages = copy.deepcopy(self.pages)
        target = self.cells[0][3]['characters']
        spelling = ''.join(item['char'] for item in target)
        self.assertEqual(spelling, 'the other is harmed')
        moved = target[spelling.index('harmed'):]
        original_x = moved[0]['rectangle'][0]
        target_x = target[0]['rectangle'][0]
        for item in moved:
            index = item['index']
            rect = pages[self.page_number - 1]['rectangles'][index]
            pages[self.page_number - 1]['rectangles'][index] = (
                rect[0] - original_x + target_x, rect[1] + 14.9,
                rect[2] - original_x + target_x, rect[3] + 14.9)
        _, _, cells = table.located_cells(pages)
        self.assertEqual(cells[0][3]['lines'], ['the other is ', 'harmed'])
        self.assertEqual(table.compare(self.source_rows, cells), self.source_rows)

    def test_glyph_crossing_column_cut_refuses_geometry(self):
        pages = copy.deepcopy(self.pages)
        index = self.cells[1][1]['characters'][0]['index']
        rect = pages[self.page_number - 1]['rectangles'][index]
        cut = table.X_EDGES[2]
        pages[self.page_number - 1]['rectangles'][index] = (
            cut - 1.0, rect[1], cut + 0.5, rect[3])
        with self.assertRaises(table.EvidenceFault) as raised:
            table.located_cells(pages)
        self.assertEqual(raised.exception.code, 'GeometryAmbiguous')
        self.assertEqual(raised.exception.detail, f'character {index} crosses a cell cut')

    def test_changed_caption_refuses_geometry_route(self):
        pages = copy.deepcopy(self.pages)
        page = pages[self.page_number - 1]
        page['text'] = page['text'].replace(table.CAPTION, 'Xine kinds of act', 1)
        with self.assertRaises(table.EvidenceFault) as raised:
            table.located_cells(pages)
        self.assertEqual(raised.exception.code, 'CaptionAmbiguous')
        self.assertEqual(raised.exception.detail, 'caption must occur on one page once')


    def test_confusions_continuation_and_spanning_rows(self):
        pdf = Pdf(ROOT / table.PDF)
        pages = table.corpus_table(
            pdf, self.pages, 'table.0.3', 'Table 0.3: Easy to mix up', (300.4,),
            [((635, 656, 675, 709, 728), 765, (1, 3)),
             ((100, 125, 145, 178, 198, 216, 236, 269, 289, 323, 343, 376, 396),
              430, (1, 3, 5, 7, 9, 11))],
            ('theplainrule', 'whyitmatters'), expected_row_count=16,
            profiles=[dict(body_end=780, expected_starts=('the', 'which', 'a', 'what', 'capacity')),
                      dict(body_end=780, expected_starts=('the', 'what', 'the', 'a', 'a', 'a',
                                                          'detachment', 'a', 'acts', 'what',
                                                          'facts', 'helping', 'care'))])
        self.assertEqual([len(page['rows']) for page in pages], [4, 12])
        self.assertIn('annexation', pages[-1]['rows'][-1][0]['text'])

    def test_numbered_destination_and_duplicate_caption(self):
        pdf = Pdf(ROOT / table.PDF)
        args = ('table.0.1', 'Table 0.1: Nine kinds of act')
        self.assertEqual(pdf.destination(args[0]), self.page_number)
        self.assertEqual(self.caption['text'], args[1])
        page = dict(self.pages[self.page_number - 1])
        page['text'] += '\n' + args[1]
        with self.assertRaisesRegex(table.EvidenceFault, 'CaptionAmbiguous'):
            pages = self.pages.copy()
            pages[self.page_number - 1] = page
            table.corpus_table(pdf, pages, *args, (), [], ())


class SyntheticTables(unittest.TestCase):
    def test_headerless_and_empty_register(self):
        page = dict(text="Title\na", rectangles=[(1, 1, 2, 2)] * 6 + [(1, 5, 2, 6)])
        args = (self, [page], 'section.1', 'Title', (), [((4,), 8)])
        result = table.corpus_table(*args, None, expected_row_count=1)
        self.assertEqual(result[0]['rows'][0][0]['text'], 'a')
        self.assertEqual(result[0]['header'], [])
        self.assertEqual(table.corpus_table(*args, ('a',), expected_row_count=0)[0]['rows'], [])
        with self.assertRaisesRegex(table.EvidenceFault, 'RowCountMismatch'):
            table.corpus_table(*args, None, expected_row_count=0)

    @staticmethod
    def destination(_):
        return 1

    def test_blank_sites_and_spans_are_physical(self):
        page = dict(text="xy", rectangles=[(1, 2, 2, 3), (4, 2, 5, 3)])
        for spans, empty, fault in [
            ((), {(1, 0)}, 'UnexpectedCell'),
            ((0,), {(0, 1)}, 'UnexpectedCell'),
            ((0, 0), (), 'SpanMismatch'),
        ]:
            with self.subTest(spans=spans, empty=empty), self.assertRaises(table.EvidenceFault) as raised:
                table.corpus_rows(page, (3,), (1,), 6, spans, expected_empty=empty)
            self.assertEqual(raised.exception.code, fault)

    def test_head_only_continuation_rejects_repeated_title(self):
        title = 'Table 1: sample'
        first = dict(text=title + '\na', rectangles=[(1, 1, 2, 2)] * (len(title) + 1)
                     + [(1, 5, 2, 6)])
        tail = dict(text='a', rectangles=[(1, 5, 2, 6)])
        bands = [((4,), 8)] * 2
        pages = [first, tail]
        rows = table.corpus_table(self, pages, 'table.1', title, (), bands, ('a',),
                                  repeat_caption=False, expected_row_count=0)
        self.assertEqual([p['rows'] for p in rows], [[], []])
        pages[1] = dict(text=title + ' (continued)\na')
        with self.assertRaisesRegex(table.EvidenceFault, 'UnexpectedContinuation'):
            table.corpus_table(self, pages, 'table.1', title, (), bands, ('a',),
                               repeat_caption=False)

    def test_body_end_precedes_last_band(self):
        page = dict(text="x", rectangles=[(1, 2, 2, 4)])
        with self.assertRaisesRegex(table.EvidenceFault, "GeometryAmbiguous"):
            table.corpus_rows(page, (), (1,), 6, body_end=5)

    def test_same_horizontal_gap_on_different_lines_is_not_a_span(self):
        for tops in [(2, 6), (6, 2)]:
            page = dict(text="xy", rectangles=[(1, tops[0], 2, tops[0]+2), (4, tops[1], 5, tops[1]+2)])
            with self.assertRaisesRegex(table.EvidenceFault, "SpanMismatch"):
                table.corpus_rows(page, (3,), (1,), 10, (0,))

    def test_distant_caption(self):
        title = 'Table 1: sample'
        page = dict(text=title + '\na', rectangles=[(1, 1, 2, 2)] * (len(title)+1) + [(1, 166, 2, 167)])
        with self.assertRaisesRegex(table.EvidenceFault, 'CaptionAmbiguous'):
            table.corpus_table(self, [page], 'table.1', title, (), [((161,), 170)], ('a',))

    def test_missing_continued_caption(self):
        title = 'Table 1: sample'
        page = dict(text=title + '\na', rectangles=[(1, 1, 2, 2)] * (len(title)+1) + [(1, 5, 2, 6)])
        continued = title + ' (continued)'
        other = dict(text=continued + '\na', rectangles=[(1, 1, 2, 2)] * (len(continued)+1)
                     + [(1, 5, 2, 6)])
        pages = table.corpus_table(self, [page, other], 'table.1', title, (), [((4,), 8)] * 2, ('a',))
        self.assertEqual([item['page'] for item in pages], [1, 2])
        with self.assertRaisesRegex(table.EvidenceFault, 'CaptionAmbiguous'):
            table.corpus_table(self, [page, page], 'table.1', title, (), [((4,), 8)], ('a',))
        with self.assertRaisesRegex(table.EvidenceFault, 'CaptionAmbiguous'):
            table.corpus_table(self, [page, page], 'table.1', title, (), [((4,), 8)] * 2, ('a',))
        other = dict(text='a', rectangles=[(1, 5, 2, 6)])
        with self.assertRaisesRegex(table.EvidenceFault, 'CaptionAmbiguous'):
            table.corpus_table(self, [page, other], 'table.1', title, (), [((4,), 8)] * 2, ('a',))

    def test_profile_faults(self):
        title = 'Table 1: sample'
        page = dict(text=title + '\na', rectangles=[(1, 1, 2, 2)] * (len(title) + 1)
                    + [(1, 5, 2, 6)])
        with self.assertRaisesRegex(table.EvidenceFault, 'MissingPage'):
            table.corpus_table(self, [page], 'table.1', title, (), [((4,), 8)], ('a',), profiles=[])
        early = dict(text='x\n' + page['text'], rectangles=[(1, 3, 2, 3.5), (0, 0, 0, 0)] + page['rectangles'])
        with self.assertRaisesRegex(table.EvidenceFault, 'CaptionAmbiguous'):
            table.corpus_table(self, [early], 'table.1', title, (), [((4,), 8)], ('a',))
        for code, number, pages, bands, header in [
            ('NumberMismatch', '2', [page], [], ()),
            ('MissingPage', '1', [page], [(), ()], ()),
            ('HeaderMismatch', '1', [page], [((4,), 8)], ('b',)),
            ('UnexpectedContinuation', '1', [page, dict(text=title + ' (continued)')],
             [((4,), 8)], ('a',)),
        ]:
            with self.assertRaisesRegex(table.EvidenceFault, code):
                table.corpus_table(self, pages, 'table.' + number, title, (), bands, header)

    def test_row_evidence(self):
        page = dict(text='a b', rectangles=[(1, 2, 2, 4), (2, 2, 3, 4), (3, 2, 4, 4)])
        self.assertEqual(table.corpus_rows(page, (), (1,), 6)[0][0]['text'], 'a b')
        rows = table.corpus_rows(page, (6,), (1,), 6, expected_empty={(0, 1)})
        self.assertEqual(rows[0][1]['text'], '')
        with self.assertRaisesRegex(table.EvidenceFault, 'MissingCell'):
            table.corpus_rows(page, (6,), (1,), 6)
        with self.assertRaisesRegex(table.EvidenceFault, 'GeometryAmbiguous'):
            table.corpus_rows(page, (), (1, 3), 6)
        with self.assertRaisesRegex(table.EvidenceFault, 'RowCountMismatch'):
            table.corpus_rows(page, (), (1,), 6, expected_band_count=2)
        with self.assertRaisesRegex(table.EvidenceFault, 'ExtraRow'):
            table.corpus_rows(page, (), (0,), 1, body_end=6)
        with self.assertRaisesRegex(table.EvidenceFault, 'RowStartMismatch'):
            table.corpus_rows(page, (), (1,), 6, expected_starts=('b',))
        with self.assertRaisesRegex(table.EvidenceFault, 'SpanMismatch'):
            table.corpus_rows(page, (2.5,), (1,), 6, (1,))

    def test_geometry_controls(self):
        page = dict(text='ab', rectangles=[(1, 2, 2, 4), (12, 2, 13, 4)])
        self.assertEqual(table.corpus_rows(page, (), (1,), 6)[0][0]['text'], 'a b')
        with self.assertRaisesRegex(table.EvidenceFault, 'SpanMismatch'):
            table.corpus_rows(page, (7,), (1,), 6, (0,))
        with self.assertRaisesRegex(table.EvidenceFault, 'UnexpectedCell'):
            table.corpus_rows(page, (7,), (1,), 6, expected_empty={(0, 1)})
        with self.assertRaisesRegex(table.EvidenceFault, 'RowStartMismatch'):
            table.corpus_rows(page, (), (1,), 6, expected_starts=())
        page['rectangles'][1] = (4, 2, 5, 4)
        self.assertEqual(table.corpus_rows(page, (3,), (1,), 6, (0,))[0][0]['text'], 'ab')
        cell = [((1, 5, 5, 14), 'x'), ((5, 1, 7, 7), 'a'), ((5, 12, 7, 18), 'b')]
        self.assertEqual(table.read_cell(cell)['text'], 'xab')

    def test_caption_gap_and_count(self):
        title = 'Table 1: sample'
        page = dict(text=title + '\nba', rectangles=[(1, 1, 2, 2)] * (len(title) + 1)
                    + [(1, 3, 2, 3.5), (1, 5, 2, 6)])
        with self.assertRaisesRegex(table.EvidenceFault, 'CaptionAmbiguous'):
            table.corpus_table(self, [page], 'table.1', title, (), [((4,), 8)], ('a',))
        with self.assertRaisesRegex(table.EvidenceFault, 'RowCountMismatch'):
            table.corpus_table(self, [page], 'table.1', title, (), [((2.5,), 8)], ('ba',),
                               expected_row_count=1)

    def test_unclear_cut_refuses(self):
        page = dict(text='ab', rectangles=[(1, 2, 6, 4), (7, 2, 8, 4)])
        with self.assertRaisesRegex(table.EvidenceFault, 'GeometryAmbiguous'):
            table.corpus_rows(page, (5,), (1,), 6)


class PaperTables(unittest.TestCase):
    def test_namespace_where(self):
        import re
        source = (ROOT / 'documents/paper/data/ftoo_index.tex').read_text()
        keys = set(re.findall(r'\\ftooindexrow\{([^}]+)\}', source))
        self.assertEqual(len(keys), 329)
        locations = table.index_locations(self.pages, keys)
        self.assertEqual(locations.keys(), keys)

    @classmethod
    def setUpClass(cls):
        cls.pdf = Pdf(ROOT / 'generated/paper/paper.pdf')
        cls.pages = cls.pdf.raw_layout_pages()

    def test_scales(self):
        result = table.corpus_table(
            self.pdf, self.pages, 'table.D.2',
            'Table D.2: The gate-stride, four scales · TBL:SCALES',
            (110, 156, 335), [((500, 518, 539, 560, 580), 605)],
            ('scale', 'result', '𝑔(theon/off)', '𝑓'), expected_row_count=4,
            profiles=[dict(body_end=610, expected_starts=('scale', '1', '2', '3', '4'))])
        self.assertEqual([row[0]['text'] for row in result[0]['rows']], list('1234'))

    def test_index_repeats_its_header_on_every_page(self):
        result = table.corpus_table(
            self.pdf, self.pages, 'appendix.C', 'C The visible-label index',
            (150, 394),
            [((190, 210, 292, 342, 437, 487, 567, 618), 780),
             ((72, 99, 164, 289, 369, 434, 484, 579, 614, 694), 780),
             ((72, 99, 209, 274, 324, 359, 454, 519, 644), 780),
             ((72, 99, 164, 274, 369, 538, 603, 653), 780),
             ((72, 99), 180)],
            ('register', 'tags', 'gloss'), expected_row_count=32,
            profiles=[dict(body_end=780, expected_starts=('register', *names.split()))
                      for names in ('Generators Posits Fields Will Dynamics Maintenance Skew',
                                    'Readout Normative Per Colour Appendices recovery Belief Constants anchored',
                                    'open Held Profile Boundaries Joints Insights Statements Scales',
                                    'Sinks Tenants Gaits Roots Registers Virtues Refrains',
                                    'Membranes')])
        self.assertEqual(result[0]['rows'][0][0]['text'], 'Generators')
        self.assertEqual(result[-1]['rows'][-1][0]['text'], 'Membranes')


if __name__ == '__main__':
    unittest.main()
