"""Exercise stored provenance claims and live checking-capture bindings."""

import argparse
import concurrent.futures
import copy
import json
import multiprocessing
import os
import pathlib
import resource
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch
from contextlib import contextmanager

if sys.flags.isolated:
    sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import checking_capture as capture


FIXTURES = pathlib.Path(__file__).parent / 'fixtures'


def load(path):
    return json.loads(path.read_text(encoding='utf-8'))


def refuses(action, message):
    try:
        action()
    except ValueError as error:
        if message not in str(error):
            raise AssertionError(f'Wrong refusal: {error}') from error
        return
    raise AssertionError(f'Accepted instead of refusing: {message}')


@contextmanager
def changed_file(path, suffix):
    original = path.read_bytes()
    path.write_bytes(original + suffix)
    try:
        yield
    finally:
        path.write_bytes(original)


def stored_controls():
    with tempfile.TemporaryDirectory() as directory:
        root = pathlib.Path(directory)
        for script in ('exec /bin/sleep 5', 'while :; do :; done'):
            command = ['/bin/sh', '-c', script]
            try:
                capture.run_engine(command, root, {}, root / 'engine.txt', 1)
            except subprocess.TimeoutExpired as error:
                assert error.cmd == command and error.timeout == 1
                print('Timeout control passed', script)
            else:
                raise AssertionError(script)
        start = time.monotonic()
        seed = root / 'seed'
        seed.mkdir()
        (seed / 'fixture').write_bytes(b'format')
        capture.seed_cache(seed, {'TECTONIC_CACHE_DIR': str(root / 'cache')})
        assert (root / 'cache/fixture').read_bytes() == b'format'
        import contextlib
        import io
        warnings = io.StringIO()
        command = [sys.executable, '-c',
                   'import time\nstart=time.process_time()\n'
                   'while time.process_time()-start < 1.4: print("work", flush=True)']
        with contextlib.redirect_stderr(warnings):
            result = capture.run_engine(command, root, {}, root / 'engine.txt', 1)
        assert result.returncode == 0 and time.monotonic() - start > 1
        assert warnings.getvalue().count('warning:') == 1
        print('Progress control passed')

    repository = pathlib.Path(__file__).resolve().parents[2]
    from prepare import declared_fragments, replaced_source_bytes
    rows = (repository / 'documents/paper-build/sources.tsv').read_text(encoding='utf-8').splitlines()
    fragments = declared_fragments(repository, rows)
    paths = {path for _, path, _, _ in (*capture.SCOPES, *capture.WINDOWS)}
    paths.update(path for _, path, _, _, _ in capture.NESTED)
    sources = {path: replaced_source_bytes(str(path), (repository / path).read_bytes(), fragments)
               .decode('utf-8') for path in paths}
    capture.source_locations(sources)
    lost = dict(sources)
    _, _, body_path, anchor = capture.WINDOW_BODIES[-1]
    lost[body_path] = lost[body_path].replace(anchor, 'missing consuming body', 1)
    refuses(lambda: capture.source_locations(lost), 'Expected one consuming-body anchor')
    inside = repository / 'inside-checking-capture-control'
    refuses(lambda: dirty_controls(repository, None, inside),
            'Dirty control area lies inside the repository')
    early = subprocess.run(
        [sys.executable, '-B', str(pathlib.Path(__file__).resolve()), '--live',
         str(repository), str(repository / 'absent-support'), str(inside)],
        capture_output=True, text=True, encoding='utf-8')
    if (early.returncode == 0 or early.stdout or
            'Dirty control area lies inside the repository' not in early.stderr or
            inside.exists()):
        raise AssertionError('Live work area was not refused before capture')
    pair = load(FIXTURES / 'checking-capture-provenance.json')
    if pair.get('schema') != 1:
        raise AssertionError('Unsupported stored provenance pair schema')
    left, right = pair['base'], pair['source-note']
    for side in (left, right):
        capture.validate_envelope_record(side['envelope'], side['capture'])
        if side['envelope']['instrumentation']['variant'] != 'base':
            raise AssertionError('Source mutation changed the checker instrumentation')
    baseline = load(FIXTURES / 'checking-capture.json')
    if baseline['schema'] == 4:
        capture.validate(baseline)
        baseline = {key: value for key, value in baseline.items()
                    if key != 'windows'}
        baseline['schema'] = 3
    if any(side['capture']['records'] != baseline['records'] for side in (left, right)):
        raise AssertionError('Stored pair differs from the established outcomes')
    if capture.compare(left['capture'], right['capture']):
        raise AssertionError('Source note changed a checking outcome')
    different = capture.compare_provenance(left['envelope'], right['envelope'])
    if ('prepared_inputs.parts/coda.tex' not in different or
            'instrumentation.inputs.parts/coda.tex' not in different):
        raise AssertionError('Legitimate source provenance was not distinguished')
    refuses(lambda: capture.validate_envelope_record(right['envelope'], left['capture']),
            'Stale or swapped capture envelope')
    broken = copy.deepcopy(left['envelope'])
    broken['successful_output'].pop('pdf_sha256')
    refuses(lambda: capture.validate_envelope_record(broken, left['capture']),
            'Missing successful output inventory')
    broken = copy.deepcopy(left['envelope'])
    broken['prepared_inputs'].pop('parts/coda.tex')
    refuses(lambda: capture.validate_envelope_record(broken, left['capture']),
            'Malformed prepared input inventory')
    broken = copy.deepcopy(left['envelope'])
    broken['prepared_inputs'].pop('data/ftoo_index.tex')
    refuses(lambda: capture.validate_envelope_record(broken, left['capture']),
            'Malformed instrumentation inventory')
    broken = copy.deepcopy(left['capture'])
    broken['run']['engine_exit'] = 1
    refuses(lambda: capture.validate_envelope_record(left['envelope'], broken),
            'Incomplete typeset log')
    print('Stored provenance controls passed')


def live_controls(repository, support, area):
    def side(name):
        work = area / name
        return load(work / 'capture.json'), load(work / 'envelope.json'), (
            repository, support, work)

    base = side('base')
    source_note = side('source-note')
    outcomes, provenance = capture.bound_pair(*base, *source_note)
    if outcomes or 'prepared_inputs.parts/coda.tex' not in provenance:
        raise AssertionError('Live equal outcomes lost their distinct source provenance')
    swapped = copy.deepcopy(source_note[1])
    refuses(lambda: capture.bound_pair(base[0], swapped, base[2], *source_note),
            'Stale or swapped capture envelope')
    output = base[2][2] / 'paper/main.pdf'
    missing = output.with_suffix('.pdf.absent')
    output.rename(missing)
    try:
        refuses(lambda: capture.bound_pair(*base, *source_note),
                'Missing or changed successful output: pdf_sha256')
    finally:
        missing.rename(output)
    consumed = source_note[2][2] / 'prepared-inputs/parts/coda.tex'
    with changed_file(consumed, b'\n% changed consumed input\n'):
        refuses(lambda: capture.bound_pair(*base, *source_note),
                'Changed consumed input: parts/coda.tex')
    for field, value, message in (
            ('revision', '0' * 40, 'Source revision differs from envelope'),
            ('support.engine_sha256', '0' * 64, 'Support identity differs from envelope'),
            ('instrumentation.tool_sha256', '0' * 64,
             'Capture instrument differs from envelope'),
            ('instrumentation.tap_sha256', '0' * 64,
             'Checking tap differs from envelope')):
        envelope = copy.deepcopy(base[1])
        owner = envelope
        names = field.split('.')
        for name in names[:-1]:
            owner = owner[name]
        owner[names[-1]] = value
        refuses(lambda: capture.validate_envelope(envelope, base[0], *base[2]),
                message)
    inert = side('base-inert')
    relabelled = copy.deepcopy(inert[1])
    relabelled['instrumentation']['variant'] = 'base'
    relabelled['instrumentation']['tap_sha256'] = base[1]['instrumentation']['tap_sha256']
    refuses(lambda: capture.validate_envelope(relabelled, inert[0], *inert[2]),
            'Instrumented input differs from variant: ftoo_typed_tools.tex')
    shortened = copy.deepcopy(relabelled)
    for name in capture.INSTRUMENTED:
        shortened['prepared_inputs'].pop(name)
        shortened['instrumentation']['inputs'].pop(name)
    refuses(lambda: capture.validate_envelope(shortened, inert[0], *inert[2]),
            'Malformed prepared input inventory')
    shortened = copy.deepcopy(base[1])
    shortened['prepared_inputs'].pop('data/ftoo_index.tex')
    shortened['instrumentation']['inputs'].pop('data/ftoo_index.tex')
    refuses(lambda: capture.validate_envelope(shortened, base[0], *base[2]),
            'Prepared input inventory differs from retained copy')
    shortened = copy.deepcopy(base[1])
    shortened['support']['bundle_files'].pop(next(iter(shortened['support']['bundle_files'])))
    refuses(lambda: capture.validate_envelope(shortened, base[0], *base[2]),
            'Support identity differs from envelope')
    refuses(lambda: capture.bound_pair(*base, *inert),
            'instrumentation.tap_sha256')
    checker_note = side('checker-provenance')
    refuses(lambda: capture.bound_pair(*base, *checker_note),
            'prepared_inputs.ftoo_typed_tools.tex')
    changed_capture = copy.deepcopy(base[0])
    changed_capture['records'][-1]['claimed_grade'] = 'feas'
    changed_envelope = copy.deepcopy(base[1])
    changed_envelope['capture_sha256'] = capture.canonical_sha256(changed_capture)
    refuses(lambda: capture.validate_envelope(changed_envelope, changed_capture, *base[2]),
            'Checking events differ from capture')
    with changed_file(base[2][2] / 'paper/parts/coda.tex', b'\n% changed engine input\n'):
        refuses(lambda: capture.validate_envelope(base[1], base[0], *base[2]),
                'Instrumented input differs: parts/coda.tex')
    with changed_file(base[2][2] / 'paper/data/ftoo_index.tex', b'\n% changed data\n'):
        refuses(lambda: capture.validate_envelope(base[1], base[0], *base[2]),
                'Changed consumed input: data/ftoo_index.tex')
    if capture.bound_pair(*base, *source_note)[0]:
        raise AssertionError('Restored live pair differs')
    print('Live pair and provenance refusals passed')


def require_external_area(repository, area):
    if area.resolve().is_relative_to(repository.resolve()):
        raise ValueError('Dirty control area lies inside the repository')


def dirty_controls(repository, support, area):
    require_external_area(repository, area)
    copied = area / 'dirty-repository'
    shutil.copytree(repository, copied,
                    ignore=shutil.ignore_patterns('.review-inputs', '.design', '__pycache__'))
    source = copied / 'documents/paper/parts/coda.tex'
    source.write_bytes(source.read_bytes() + b'\n% candidate source note\n')
    if capture.preparation_changes(repository) or capture.preparation_changes(copied) != [
            'documents/paper/parts/coda.tex']:
        raise AssertionError('Disposable candidate did not isolate its dirty input')
    work = area / 'dirty-check'
    command = [sys.executable, '-B', str(repository / 'tools/paper/checking_capture.py'),
               'check', str(copied), str(support), str(work)]
    result = subprocess.run(command, capture_output=True, text=True, encoding='utf-8')
    if (result.returncode or 'Checking capture equal' not in result.stdout or
            'Provenance envelope omitted:' not in result.stderr or
            (work / 'envelope.json').exists()):
        raise AssertionError(f'Dirty candidate did not retain the outcome gate: {result}')
    captured = load(work / 'capture.json')
    refuses(lambda: capture.validate_envelope_record(None, captured),
            'Unsupported provenance envelope schema')
    pair = subprocess.run(
        [sys.executable, '-B', str(repository / 'tools/paper/checking_capture.py'),
         'pair', str(repository), str(support), str(area / 'base'),
         str(copied), str(support), str(work)],
        capture_output=True, text=True, encoding='utf-8')
    if pair.returncode == 0 or 'Missing provenance envelope:' not in pair.stderr:
        raise AssertionError(f'Pair accepted a dirty capture without an envelope: {pair}')
    print('Dirty candidate outcome and provenance controls passed')


def active_controls(area):
    base = load(area / 'base/capture.json')
    if base['records'][7]['derived_rows'][0]['tag'] != 'e:capability':
        raise AssertionError('Economics control row missing')
    clean_inert = load(area / 'base-inert/capture.json')
    if capture.compare(base, clean_inert):
        raise AssertionError('Clean inert checker changed a baseline outcome')
    for body in ('paragraph', 'refrain'):
        for effect in ('spend', 'grant'):
            changed = load(area / f'close-{body}-{effect}/capture.json')
            differences = capture.compare(base, changed)
            expected = [('subsec:coda:close', 'grant_set')] if effect == 'grant' else [
                ('subsec:coda:close', 'spend_set'),
                ('subsec:coda:close', 'diagnostics')]
            if differences != expected:
                raise AssertionError(f'{body} {effect} changed {differences}, not {expected}')
    active = load(area / 'close-paragraph-spend/capture.json')
    inert = load(area / 'close-paragraph-spend-inert/capture.json')
    if [item['identity'] for item in active['records'][-1]['diagnostics']] != [
            'ungraded-prose'] or inert['records'][-1]['diagnostics']:
        raise AssertionError('Section checker warning did not disappear under inert control')
    if capture.compare(active, inert) != [('subsec:coda:close', 'diagnostics')]:
        raise AssertionError('Inert checker retained the active warning')
    for body in ('paragraph', 'refrain'):
        refusal = load(area / f'close-{body}-refusal/capture.json')
        if (refusal['run']['status'] != 'refused' or
                refusal['run']['diagnostic']['scope'] != 'subsec:coda:close'):
            raise AssertionError(f'{body} checker refusal missing')
        refuses(lambda: capture.compare(base, refusal), 'Incomplete or refused typeset')
    wall = load(area / 'coda-spend/capture.json')
    if capture.compare(base, wall) != [('subsec:coda:wall', 'claimed_grade'),
                                      ('subsec:coda:wall', 'spend_set')]:
        raise AssertionError('Wall spend control differs')
    wall = load(area / 'coda-grant/capture.json')
    if capture.compare(base, wall) != [('subsec:coda:wall', 'grant_set')]:
        raise AssertionError('Wall grant control differs')
    wall = load(area / 'coda-refusal/capture.json')
    if wall['run']['status'] != 'refused':
        raise AssertionError('Wall checker refusal missing')
    print('Active closing and economics controls passed')


def _run_window_variant(repository, support, work, variant, seed):
    """Capture one variant with child resource usage isolated from its siblings."""
    start = time.monotonic()
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    result = capture.capture(repository, support, work, variant, cache_seed=seed)
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    measured = result['resources']
    metrics = {'variant': variant, 'wall_seconds': round(time.monotonic() - start, 3),
               'own_child_user_delta': round(after.ru_utime - before.ru_utime, 3),
               'own_child_system_delta': round(after.ru_stime - before.ru_stime, 3),
               'cgroup_scope': measured['scope'],
               'cgroup_cpu_deltas': measured['cgroup_cpu_deltas'],
               'cgroup_pressure_total_deltas': measured['cgroup_pressure_total_deltas'],
               'cgroup_start': measured['cgroup_before'],
               'cgroup_end': measured['cgroup_after'],
               'cgroup_memory_peak_bytes': measured['cgroup_after']['memory_peak_bytes']}
    return result, metrics


def window_live_controls(repository, support, area):
    """Exercise independent invisible grants and spends, then validate in source order."""
    require_external_area(repository, area)
    variants = ['base']
    for body, _, _, _ in capture.WINDOW_BODIES:
        variants.extend((f'window-{body}-grant', f'window-{body}-spend'))
    # Build only the format. Each mutation still runs in its own fresh paper tree.
    work = area / '_format-seed'
    paper = work / 'paper'
    paper.mkdir(parents=True)
    (paper / 'main.tex').write_text(r'\documentclass{article}\begin{document}Seed\end{document}',
                                    encoding='utf-8')
    settings, _, engine, bundle = capture.runtime(repository, support)
    environment = dict(settings['environment'])
    environment.update(SOURCE_DATE_EPOCH=str(settings['source-date-epoch']),
                       FORCE_SOURCE_DATE=settings['force-source-date'])
    for key, value in settings['work-environment'].items():
        path = work / value
        path.mkdir(parents=True, exist_ok=True)
        environment[key] = str(path)
    command = [str(engine), '--bundle', str(bundle), *settings['flags'], 'main.tex']
    command[command.index('--reruns') + 1] = '0'
    capture.run_engine(command, paper, environment, work / 'engine.txt',
                       settings['invocation-timeout']).check_returncode()
    seed = pathlib.Path(environment['TECTONIC_CACHE_DIR'])
    with concurrent.futures.ProcessPoolExecutor(
            max_workers=min(4, os.cpu_count() or 1),
            mp_context=multiprocessing.get_context('spawn'),
            max_tasks_per_child=1) as pool:
        futures = {variant: pool.submit(_run_window_variant, repository, support,
                                        area / variant, variant, seed) for variant in variants}
        outcomes = {variant: futures[variant].result() for variant in variants}

    def run(variant):
        result, metrics = outcomes[variant]
        print(json.dumps(metrics, sort_keys=True), flush=True)
        return result

    base = run('base')
    capture.validate(base)
    for body, name, _, _ in capture.WINDOW_BODIES:
        variant = f'window-{body}-grant'
        changed = run(variant)
        capture.validate(changed)
        differences = capture.compare(base, changed)
        if differences != [(name, 'grant_set')]:
            raise AssertionError(f'{name} body effect changed {differences}')
        refuses(lambda: capture.equal(base, changed), 'Checking capture differs')
        record = next(row for row in changed['windows'] if row['scope'] == name)
        if record['grant_set'] != ['c:lam']:
            raise AssertionError(f'{name} body effect was not captured')
        spent = run(f'window-{body}-spend')
        if spent['run']['status'] == 'refused':
            diagnostic = spent['run']['diagnostic']
            if (diagnostic['scope'] != name or
                    diagnostic['identity'] != 'grade-too-strong'):
                raise AssertionError(f'{name} checker refusal differs: {diagnostic}')
            refuses(lambda: capture.equal(base, spent), 'Incomplete or refused typeset')
        else:
            capture.validate(spent)
            differences = capture.compare(base, spent)
            if ((name, 'spend_set') not in differences or
                    (name, 'diagnostics') not in differences or
                    any(scope != name for scope, _ in differences)):
                raise AssertionError(f'{name} checker warning differs: {differences}')
            refuses(lambda: capture.equal(base, spent), 'Checking capture differs')
        print(f'{body} consuming-body grant and unmasked spend changed the checker outcome')


def endpoint_live_controls(reference, support, candidate, area):
    """Use fresh external captures and retain the reference bridge verdict."""
    require_external_area(reference, area)
    require_external_area(candidate, area)
    area.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=area) as fresh:
        root = pathlib.Path(fresh)
        before = capture.write_capture(
            root / 'reference', capture.capture(reference, support,
                                                root / 'reference', 'base'),
            reference, support)
        fixture = load(reference / 'tools/paper/fixtures/checking-capture.json')
        try:
            capture.check_stored(fixture, before, announce=False)
        except ValueError as error:
            raise ValueError(f'Unsupported reference reproduction: {error}') from error
        after = capture.write_capture(
            root / 'candidate', capture.capture(candidate, support,
                                                root / 'candidate', 'base'),
            candidate, support)
        left = (before, load(root / 'reference/envelope.json'),
                (reference, support, root / 'reference'))
        right = (after, load(root / 'candidate/envelope.json'),
                 (candidate, support, root / 'candidate'))
        result = capture.endpoint(*left, *right)
        print(json.dumps(result, sort_keys=True))
        if result['outcome_differences'] or result['effect_differences']:
            raise ValueError('Covered endpoint effects or outcomes differ')


class BodyOwnershipTests(unittest.TestCase):
    def test_retired_progress_paths(self):
        from unittest.mock import Mock
        cache = Mock()
        item = Mock()
        item.stat.side_effect = FileNotFoundError()
        cache.rglob.return_value = [item]
        self.assertEqual(capture.cache_progress(cache), (0, 0))
        cache.rglob.side_effect = OSError()
        self.assertEqual(capture.cache_progress(cache), (0, 0))
        self.assertEqual(capture.log_size(item), 0)


    def setUp(self):
        self.sources = {}
        self.ownership = {}
        for key, _, path, anchor in capture.WINDOW_BODIES:
            self.sources[path] = self.sources.get(path, '') + anchor + '\n'
        for key, _, path, anchor in capture.WINDOW_BODIES:
            data = self.sources[path].encode('utf-8')
            start = data.index(anchor.encode('utf-8'))
            self.ownership[key] = {
                'path': str(path.relative_to('documents/paper')),
                'start': start, 'end': start + len(anchor.encode('utf-8')),
                'anchor': anchor, 'unit': None,
                'prepared_sha256': capture.sha256(data)}

    def test_record_and_saved_byte_refusals(self):
        capture.validate_body_ownership(self.ownership, self.sources)
        key = capture.WINDOW_BODIES[0][0]
        for field, value, message in (
                ('start', -1, 'Malformed body ownership record'),
                ('end', self.ownership[key]['end'] + 1, 'Body ownership anchor differs'),
                ('path', '../escape', 'Malformed body ownership record'),
                ('prepared_sha256', '0' * 64, 'Body ownership anchor differs')):
            changed = copy.deepcopy(self.ownership)
            changed[key][field] = value
            refuses(lambda: capture.validate_body_ownership(changed, self.sources), message)
        changed = copy.deepcopy(self.ownership)
        changed.pop(key)
        refuses(lambda: capture.validate_body_ownership(changed),
                'Malformed body ownership keys')
        changed = dict(self.sources)
        path = capture.WINDOW_BODIES[0][2]
        changed[path] += 'changed saved bytes'
        refuses(lambda: capture.validate_body_ownership(self.ownership, changed),
                'Body ownership anchor differs')

    def test_checked_fragment_unit_and_digest(self):
        key, _, path, _ = capture.WINDOW_BODIES[0]
        record = self.ownership[key]
        fragments = {(str(path), 1): (0, len(self.sources[path].encode()), 'sec:checked')}
        changed = copy.deepcopy(self.ownership)
        refuses(lambda: capture.validate_body_ownership(changed, self.sources,
                                                         fragments=fragments),
                'Body ownership unit differs')
        changed[key]['unit'] = 'sec:checked'
        capture.validate_body_ownership(changed, self.sources, fragments=fragments)
        fragments[(str(path), 2)] = fragments[(str(path), 1)]
        refuses(lambda: capture.validate_body_ownership(changed, self.sources,
                                                         fragments=fragments),
                'Duplicate body ownership')
        digests = {record['path']: '0' * 64}
        refuses(lambda: capture.validate_body_ownership(changed, prepared=digests),
                'Body ownership digest differs')

    def test_utf8_movement_and_anchor_mutations(self):
        key, _, path, anchor = capture.WINDOW_BODIES[0]
        shifted = dict(self.sources)
        shifted[path] = '\u03b1' + shifted[path]
        corrected = copy.deepcopy(self.ownership)
        corrected[key]['start'] += 2
        corrected[key]['end'] += 2
        corrected[key]['prepared_sha256'] = capture.sha256(shifted[path].encode())
        for other, record in corrected.items():
            if other != key and record['path'] == corrected[key]['path']:
                record['start'] += 2
                record['end'] += 2
                record['prepared_sha256'] = corrected[key]['prepared_sha256']
        capture.validate_body_ownership(corrected, shifted)
        stale = copy.deepcopy(corrected)
        stale[key]['start'] -= 2
        stale[key]['end'] -= 2
        refuses(lambda: capture.validate_body_ownership(stale, shifted),
                'Body ownership anchor differs')
        for replacement in (anchor + anchor, '', anchor[:-1]):
            mutated = dict(self.sources)
            mutated[path] = mutated[path].replace(anchor, replacement, 1)
            refuses(lambda: capture.validate_body_ownership(self.ownership, mutated),
                    'Body ownership anchor differs')
        short = copy.deepcopy(self.ownership)
        short[key]['prepared_sha256'] = capture.sha256(anchor.encode())
        refuses(lambda: capture.validate_body_ownership(short, self.sources),
                'Body ownership anchor differs')

    def test_replacement_offsets_and_schema_one_record(self):
        from prepare import replaced_source_bytes
        ranges = {}
        source = 'documents/paper/parts/fixture.tex'
        output = replaced_source_bytes(source, b'A\n% generated: u\nZ\n',
                                       {(source, 2): b'\xce\xb1B\n'}, ownership=ranges)
        self.assertEqual(output, b'A\n\xce\xb1B\nZ\n')
        self.assertEqual(ranges[(source, 2)], (2, 6))
        pair = load(FIXTURES / 'checking-capture-provenance.json')
        side = pair['base']
        capture.validate_envelope_record(side['envelope'], side['capture'])
        forged = copy.deepcopy(side['envelope'])
        forged['schema'] = 2
        refuses(lambda: capture.validate_envelope_record(forged, side['capture']),
                'Malformed provenance envelope')

    def test_schema_two_record_and_schema_one_live_hash_refusal(self):
        pair = load(FIXTURES / 'checking-capture-provenance.json')
        side = pair['base']
        envelope = copy.deepcopy(side['envelope'])
        envelope['schema'] = 2
        envelope['body_ownership'] = copy.deepcopy(self.ownership)
        for row in self.ownership.values():
            envelope['prepared_inputs'][row['path']] = row['prepared_sha256']
            envelope['instrumentation']['inputs'][row['path']] = row['prepared_sha256']
        capture.validate_envelope_record(envelope, side['capture'])
        broken = copy.deepcopy(envelope)
        broken['body_ownership'][capture.WINDOW_BODIES[0][0]]['prepared_sha256'] = '0' * 64
        refuses(lambda: capture.validate_envelope_record(broken, side['capture']),
                'Body ownership digest differs')
        legacy = copy.deepcopy(side['envelope'])
        names = set(capture.INSTRUMENTED)
        legacy['prepared_inputs'] = {name: '0' * 64 for name in names}
        legacy['instrumentation']['inputs'] = dict(legacy['prepared_inputs'])
        with tempfile.TemporaryDirectory() as directory:
            work = pathlib.Path(directory)
            with (patch.object(capture, 'revision', return_value=legacy['revision']),
                  patch.object(capture, 'input_digests',
                               return_value=legacy['prepared_inputs']),
                  patch.object(capture, 'required_packages', return_value=set()),
                  patch.object(capture, 'support_identity',
                               return_value=legacy['support'])):
                refuses(lambda: capture.validate_envelope(
                    legacy, side['capture'], work, work, work),
                    'Capture instrument differs from envelope')

    def test_real_prepared_anchors_and_duplicate_alternative(self):
        from prepare import declared_fragments, replaced_source_bytes
        repository = pathlib.Path(__file__).resolve().parents[2]
        rows = (repository / 'documents/paper-build/sources.tsv').read_text(
            encoding='utf-8').splitlines()
        units = {}
        fragments = declared_fragments(repository, rows, ownership=units)
        ranges = {}
        sources = {}
        paths = {entry[1] for entry in (*capture.SCOPES, *capture.WINDOWS)}
        paths.update(entry[1] for entry in (*capture.NESTED, *capture.WINDOW_ENDS))
        for path in paths:
            data = replaced_source_bytes(str(path), (repository / path).read_bytes(),
                                         fragments, ownership=ranges)
            sources[path] = data.decode('utf-8')
        with tempfile.TemporaryDirectory() as directory:
            paper = pathlib.Path(directory)
            digests = {}
            for path, source in sources.items():
                relative = path.relative_to('documents/paper')
                target = paper / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(source, encoding='utf-8')
                digests[str(relative)] = capture.sha256(source.encode('utf-8'))
            owned = {key: (*value, units[key]) for key, value in ranges.items()}
            ownership = capture.prepared_body_ownership(paper, owned, digests)
            capture.validate_body_ownership(ownership, sources, digests, owned)
            self.assertEqual(set(ownership), {key for key, _, _, _ in capture.WINDOW_BODIES})
            (paper / 'ftoo_typed_tools.tex').write_text('', encoding='utf-8')
            baseline = capture.instrumented_bytes(paper, 'base',
                                                  body_ownership=ownership)
            (paper / 'unconsumed.tex').write_text('altered', encoding='utf-8')
            self.assertEqual(baseline, capture.instrumented_bytes(
                paper, 'base', body_ownership=ownership))
            duplicate = dict(sources)
            duplicate[capture.PART_D] += (r'\begin{econ}[label=e:pow,'
                                          r'\begin{econ}[label={e:pow},')
            refuses(lambda: capture.source_locations(duplicate),
                    'Expected one economics row anchor')


class EndpointEffectTests(unittest.TestCase):
    def test_order_and_multiplicity_survive_set_reduction(self):
        fixture = load(FIXTURES / 'checking-capture.json')
        scope = fixture['records'][0]['scope']
        prefix = f'FT-SCOPE|{scope}\nFT-CHECK|{scope}|section|feas|'
        def project(spends, grants):
            events = prefix + spends + '|' + grants + f'\nFT-END|{scope}\nFT-COMPLETE\n'
            with patch.object(capture, 'parse_events', return_value=[
                    *fixture['records'], *fixture['windows']]):
                return capture.ordered_effects(events, '', fixture)
        original = project('a,b', 'x,y')
        for changed in (project('b,a', 'x,y'), project('a,a,b', 'x,y'),
                        project('a,b', 'y,x'), project('a,b', 'x,x,y')):
            self.assertNotEqual(original, changed)

    def test_fixture_bridge_and_capability_refusal(self):
        fixture = load(FIXTURES / 'checking-capture.json')
        changed = copy.deepcopy(fixture)
        changed['prepared_sha256'][next(iter(changed['prepared_sha256']))] = '0' * 64
        refuses(lambda: capture.check_stored(fixture, changed),
                'Prepared inputs differ from the retained baseline')
        changed = copy.deepcopy(fixture)
        changed['records'][0]['claimed_grade'] = 'changed'
        refuses(lambda: capture.check_stored(fixture, changed),
                'Checking capture differs')
        pair = load(FIXTURES / 'checking-capture-provenance.json')
        before = pair['base']['envelope']
        for path in ('instrumentation.tool_sha256', 'instrumentation.tap_sha256',
                     'support.engine_sha256'):
            after = copy.deepcopy(before)
            owner, key = path.split('.')
            after[owner][key] = '0' * 64
            with patch.object(capture, 'validate_envelope'):
                refuses(lambda: capture.validated_sides(
                    fixture, before, (None, None, None), fixture, after,
                    (None, None, None)), 'Capability provenance differs')

    def test_base_endpoint_and_json(self):
        import io
        from contextlib import redirect_stdout

        left = load(FIXTURES / 'checking-capture.json')
        right = copy.deepcopy(left)
        root = FIXTURES.parents[2]
        with tempfile.TemporaryDirectory() as directory, patch.object(
                capture, 'validated_sides', return_value=[]), patch.object(
                capture, 'ordered_effects') as effects:
            sides = []
            args = ['checking_capture.py', 'endpoint']
            for name, data in [('left', left), ('right', right)]:
                work = pathlib.Path(directory) / name
                paper = work / 'paper'
                paper.mkdir(parents=True)
                for file in ('main.log', 'checking-capture.events'):
                    (paper / file).touch()
                envelope = dict(revision=name, prepared_inputs={'source': name},
                                instrumentation={'variant': 'base'}, body_ownership={})
                (work / 'capture.json').write_text(json.dumps(data))
                (work / 'envelope.json').write_text(json.dumps(envelope))
                sides.extend([data, envelope, (root, root, work)])
                args.extend(map(str, (root, root, work)))
            effects.return_value = []
            output = io.StringIO()
            with patch.object(sys, 'argv', args), redirect_stdout(output):
                capture.main()
            result = json.loads(output.getvalue())
            self.assertEqual(result['variant'], 'base')
            self.assertEqual(len(result['input_differences']), 1)
            self.assertEqual(result['effect_differences'], [])
            self.assertEqual(result['outcome_differences'], [])
            effects.side_effect = [[], [('FT-END', 'extra')]]
            self.assertTrue(capture.endpoint(*sides)['effect_differences'])
            for index in (1, 4):
                sides[index]['instrumentation']['variant'] = 'grant'
                with self.assertRaisesRegex(ValueError, 'requires base'):
                    capture.endpoint(*sides)
            sides[1]['instrumentation']['variant'] = 'base'
            with self.assertRaisesRegex(ValueError, 'requires base'):
                capture.endpoint(*sides)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--live', nargs=3, metavar=('REPOSITORY', 'SUPPORT', 'AREA'),
                        type=pathlib.Path)
    parser.add_argument('--window-live', nargs=3,
                        metavar=('REPOSITORY', 'SUPPORT', 'AREA'), type=pathlib.Path)
    parser.add_argument('--stored-live', nargs=3,
                        metavar=('REPOSITORY', 'SUPPORT', 'AREA'), type=pathlib.Path)
    parser.add_argument('--endpoint-live', nargs=4,
                        metavar=('REFERENCE', 'SUPPORT', 'CANDIDATE', 'AREA'),
                        type=pathlib.Path)
    args = parser.parse_args()
    if args.live:
        require_external_area(args.live[0], args.live[2])
    if args.endpoint_live:
        require_external_area(args.endpoint_live[0], args.endpoint_live[3])
        require_external_area(args.endpoint_live[2], args.endpoint_live[3])
    from contextlib import redirect_stdout
    with redirect_stdout(sys.stderr if args.endpoint_live else sys.stdout):
        stored_controls()
    suite = unittest.TestSuite(unittest.defaultTestLoader.loadTestsFromTestCase(case)
                               for case in (BodyOwnershipTests, EndpointEffectTests))
    result = unittest.TextTestRunner(verbosity=1).run(suite)
    if not result.wasSuccessful():
        raise ValueError('Checking capture unit and mutation controls failed')
    if args.live:
        repository, support, area = args.live
        live_controls(repository, support, area)
        active_controls(area)
        dirty_controls(repository, support, area)
    if args.window_live:
        repository, support, area = args.window_live
        require_external_area(repository, area)
        area.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=area) as fresh:
            window_live_controls(repository, support, pathlib.Path(fresh))
    if args.stored_live:
        repository, support, area = args.stored_live
        require_external_area(repository, area)
        area.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=area) as fresh:
            actual = capture.capture(repository, support, pathlib.Path(fresh) / 'base', 'base')
            expected = load(FIXTURES / 'checking-capture.json')
            capture.check_stored(expected, actual)
            print(json.dumps(actual['resources'], sort_keys=True))
    if args.endpoint_live:
        endpoint_live_controls(*args.endpoint_live)


if __name__ == '__main__':
    main()
