"""Materialize the closed English source pair into an empty disposable directory."""
import argparse
import hashlib
import json
import pathlib
import re
import shutil
import tomllib
from bibroute import derive
from identities import (CapturedInputs, assembly_json, bindings, emit, label_mints,
                        equation_target_requests, virtue_roster)
from common import require, read, write, timed, runtime

INPUTS = ["tools/paper/prepare.py", "tools/paper/bibroute.py", "tools/paper/identities.py", "tools/paper/common.py", "documents/paper-build/sources.tsv", "documents/paper-build/compat.tex", "documents/paper-build/fontconfig.conf", "documents/paper-build/templates.toml", "documents/paper-build/runtime.toml", "generated/documents/inclusions.tsv"]
SOURCES = 'documents/paper/'
PARAGRAPH_PATTERNS = {
    corpus_reference: re.compile(
        rb'(?:[^{}\\]|'+
        (rb'\\ftag\*?\{[A-Za-z][A-Za-z0-9_:-]*\}' if corpus_reference else
         rb'\\ftag\{[A-Za-z][A-Za-z0-9_:-]*\}')+
        rb'|\\handle\{[A-Za-z][A-Za-z0-9_:-]*\}|\\(?:paper)?virtue\{[a-z]+\}|'
        rb'\\see\{[A-Za-z][A-Za-z0-9_:-]*\}|\\emph\{[^{}\\]+\}|'
        rb'\\(?:paren|text)cite\{a:[A-Za-z0-9-]+(?:,a:[A-Za-z0-9-]+)*\}|'
        rb'\\\(\\(?:comovfield|willvirtue|gensym)\{\}\\\))+')
    for corpus_reference in (False, True)
}


def scope_fragments(repository):
    """Read the checked inclusion artifact emitted by document generation."""
    rows = []
    for number, row in enumerate(read(repository/'generated/documents/inclusions.tsv').splitlines(), 1):
        fields = row.split('\t')
        require(len(fields) == 5 and fields[4].isdecimal(),
                'M079: Inclusion row differs: '+str(number))
        source, unit, fragment, role, line = fields
        require(source.startswith(SOURCES) and '..' not in pathlib.PurePosixPath(source).parts
                and role in ('refrain', 'paragraph', 'quotation', 'equation', 'econ',
                             'corpus-slot') and int(line) > 0,
                'M079: Inclusion row differs: '+str(number))
        rows.append((source, unit, fragment, role, int(line)))
    require(rows, 'M079: Checked inclusions absent')
    return tuple(rows)


def versioned(text, version, name):
    """Substitute the one version setting into a document master, where each placeholder occurs exactly once."""
    require(set(version) == {'VERSION', 'DRAFT'}, 'Version setting differs')
    for key,value in version.items():
        require(text.count('@'+key+'@') == 1, 'Version placeholder occurrence differs: '+name+' '+key)
        text = text.replace('@'+key+'@',value)
    return text


def paper_master(text, version):
    """Instantiate the paper's master; it carries no placeholder besides the version setting."""
    paper = versioned(text, version, 'paper')
    require(not re.search(r'@[A-Z_]+@',paper), 'Unexpanded paper placeholder')
    return paper


def equation_tokens(body):
    """Compare TeX math without ignored layout whitespace, preserving word spaces."""
    pieces = re.split(rb'(\\text\{[^{}]*\})', body.replace(b'\\times{}', b'\\times'))
    return b''.join(piece if index % 2 else re.sub(rb'\s+', b'', piece)
                    for index, piece in enumerate(pieces))


def refuse_duplicate_equations(data, equation_bodies, source):
    if equation_bodies:
        tokens = equation_tokens(data)
        for body in equation_bodies:
            require(body not in tokens,
                    'M055: Authored equation duplicates a declared fragment: '+source)


def checked_paragraph_body(body, fragment, source, repository, auxiliary_keys,
                           corpus_reference=False, get_bindings=None,
                           get_mints=None, get_virtue_words=None):
    """Apply the existing paragraph-role checks to a complete emitted body."""
    require(body and PARAGRAPH_PATTERNS[corpus_reference].fullmatch(body),
            'M055: Fragment body differs: '+fragment)
    tag_keys = re.findall(rb'\\ftag\*?\{([^{}]+)\}', body)
    get_bindings = get_bindings or (lambda: bindings(repository))
    available = get_bindings() if tag_keys or b'\\handle{' in body else {}
    for key in tag_keys:
        row = available.get(key.decode('ascii'))
        require(row is not None and (row['source_status'] in ('paper', 'alias') or
                corpus_reference and row.get('corpus-reference') is True and
                row['source_status'] == 'admitted'),
                'M055: Fragment tag binding differs: '+fragment)
    for key in re.findall(rb'\\handle\{([^{}]+)\}', body):
        name = key.decode('ascii')
        row = available.get(name)
        require(row is not None and row['source_status'] == 'paper' and row['spelling'] == name,
                'M055: Fragment handle binding differs: '+fragment)
        require(name not in auxiliary_keys, 'M055: Duplicate auxiliary handle: '+name)
        auxiliary_keys.add(name)
    for key in re.findall(rb'\\see\{([^{}]+)\}', body):
        mints = get_mints() if get_mints else {label for label, _ in label_mints(repository)}
        require(key.decode('ascii') in mints,
                'M055: Fragment reference binding differs: '+fragment)
    virtue_calls = re.findall(rb'\\(papervirtue|virtue)\{([a-z]+)\}', body)
    if virtue_calls:
        if get_virtue_words:
            roster = get_virtue_words()
        else:
            captured = CapturedInputs(repository)
            roster = {row['word'] for row in virtue_roster(repository,
                      get_bindings(), captured)}
            captured.verify()
        expected = b'papervirtue' if source.startswith('documents/paper/explainer/') else b'virtue'
        require(all(command == expected and word.decode('ascii') in roster
                    for command, word in virtue_calls),
                'M055: Fragment virtue binding differs: '+fragment)
    return b' '.join(body.split())


def checked_econ_fragment(data, unit, fragment, repository, native_targets, ordered,
                          load_unit=None, statement_units=None, statement_by_id=None):
    if ordered:
        require(data.endswith(b'\\end{econ}\n\\par\n'),
                'M055: Econ fragment body differs: '+fragment)
        data = data[:-len(b'\\par\n')]
    require(data.count(b'\n') == 1 and data.endswith(b'\\end{econ}\n'),
            'M055: Econ fragment body differs: '+fragment)
    load_unit = load_unit or (lambda path: tomllib.loads(read(path))['unit'])
    unit_paths = statement_units or (repository/'units/statements').glob('*.toml')
    matches = (statement_by_id.get(unit, []) if statement_by_id is not None else
               [owner for path in unit_paths if (owner := load_unit(path))['id'] == unit])
    require(len(matches) == 1, 'M055: Econ target ownership differs: '+fragment)
    owner = matches[0]
    econ = owner['econ']
    target = owner['documentary-targets'].get(econ['target'])
    require(target == native_targets.get(unit),
            'M055: Econ target ownership differs: '+fragment)
    options = (b'label={'+target.encode()+b'},title={'+econ['title']['en'].encode()+
               b'},ref={'+econ['reference'].encode()+b'},cites={'+
               ','.join(econ['citations']).encode()+b'},departs={'+econ['departure'].encode()+
               b'},stopsat={'+econ['stops-at']['en'].encode()+b'}]')
    prefix = b'\\begin{econ}['+options
    require(data.startswith(prefix), 'M055: Econ options differ: '+fragment)
    body = data[len(prefix):-len(b'\\end{econ}\n')]
    if ordered:
        citation = rb'\\(?:parencite|textcite)\{a:[A-Za-z0-9-]+(?:,a:[A-Za-z0-9-]+)*\}'
        require(body and re.fullmatch(rb'(?:[^{}\\]|'+citation+rb')+', body),
                'M055: Econ body differs: '+fragment)
        keys = [key.decode('ascii') for entry in re.findall(
            rb'\\(?:parencite|textcite)\{([^{}]+)\}', body) for key in entry.split(b',')]
        require(keys == econ['citations'], 'M055: Econ citation order differs: '+fragment)
    else:
        require(body and re.fullmatch(rb'(?:[^{}\\]|\\parencite\{a:[A-Za-z0-9-]+\})+', body),
                'M055: Econ body differs: '+fragment)
    return b' '.join(body.split()), target


def checked_equation_body(data, block, fragment, auxiliary_keys):
    """Check emitted outer ownership and key commands against the checked unit rows."""
    kind = block['equation-kind'] + ('*' if block['star'] else '')
    begin = ('\\begin{'+kind+'}').encode()
    end = ('\\end{'+kind+'}').encode()
    require(data.startswith(begin) and data.endswith(end) and
            data.count(begin) == data.count(end) == 1,
            'M055: Corpus equation envelope differs: '+fragment)
    expected = [row[field]['key'].encode() for row in block['rows']
                for field in ('label', 'tag') if field in row]
    actual = re.findall(rb'\\(?:label|ftoolabel|eqtag\*?)\{([^{}]+)\}', data)
    require(actual == expected and len(set(actual)) == len(actual),
            'M055: Corpus equation target differs: '+fragment)
    for raw in actual:
        key = raw.decode('ascii')
        require(key not in auxiliary_keys,
                'M055: Duplicate auxiliary handle: '+key)
        auxiliary_keys.add(key)


def corpus_slot_bodies(data, unit, fragment, source, repository, auxiliary_keys,
                       result_headers, native_targets=(), get_bindings=None,
                       load_unit=None, corpus_units=None, statement_units=None,
                       corpus_by_id=None, statement_by_id=None,
                       get_mints=None, get_virtue_words=None):
    """Check each ordered slot part and reuse paragraph checks for every child use."""
    get_bindings = get_bindings or (lambda: bindings(repository))
    load_unit = load_unit or (lambda path: tomllib.loads(read(path))['unit'])
    corpus_units = corpus_units or tuple((repository/'units/corpus').glob('*.toml'))
    statement_units = statement_units or tuple((repository/'units/statements').glob('*.toml'))
    headers = [row for row in result_headers if row['unit'] == unit]
    if headers:
        require(len(headers) == 1, 'M055: Corpus result owner differs: '+fragment)
        row = headers[0]
        path = repository/row['unit_site']['file']
        owner = load_unit(path)
        require(len(owner['blocks']) == 1 and owner['blocks'][0]['kind'] == 'result',
                'M055: Corpus result owner differs: '+fragment)
        block = owner['blocks'][0]
        key = row['key']
        require(block['key'] == key and block['result-kind'] in ('insight', 'remark', 'definition')
                and owner['documentary-targets'].get(block['target']) == key,
                'M055: Corpus result header differs: '+fragment)
        require(key not in auxiliary_keys, 'M055: Duplicate auxiliary handle: '+key)
        auxiliary_keys.add(key)
        prefix = ('\\begin{'+block['result-kind']+'}[\\hdr{'+key+'}]').encode()
        if 'grade' in block:
            require(block['grade'] in ('nec', 'cont-anch', 'feas', 'cont-comm', 'cont'),
                    'M055: Corpus result grade differs: '+fragment)
            prefix += ('\\grade{'+block['grade']+'}').encode()
        if block.get('grade-gap', False):
            require('grade' in block, 'M055: Corpus result grade gap differs: '+fragment)
            prefix += b'\\PaperGradeGap{-2pt}'
        prefix += b'\n'
        children = block['children']
        require(children and all(
            child['kind'] == 'equation' or
            child['kind'] == 'paragraph' and child['runs'] and
            all(run['kind'] in ('text', 'paper-tag') for run in child['runs'])
            for child in children),
                'M055: Corpus result child differs: '+fragment)
        def printed_child(runs):
            pieces = []
            for run in runs:
                if run['kind'] == 'text':
                    pieces.append(run['decoded'].replace('’', "'").replace('—', '---'))
                else:
                    require(run['command'] == '\\ftag' and isinstance(run['star'], bool),
                            'M055: Corpus result child tag differs: '+fragment)
                    pieces.append('\\ftag'+('*' if run['star'] else '')+'{'+run['key']+'}')
            return ''.join(pieces)
        emitted = data.removeprefix(prefix).removesuffix(
            ('\\end{'+block['result-kind']+'}\n').encode()).splitlines()
        require(len(emitted) == len(children), 'M055: Corpus result child differs: '+fragment)
        printed = []
        for child, line in zip(children, emitted):
            require(line.startswith(b'  '), 'M055: Corpus result child differs: '+fragment)
            if child['kind'] == 'paragraph':
                printed.append(printed_child(child['runs']))
            else:
                body = line[2:]
                checked_equation_body(body, child, fragment, auxiliary_keys)
                printed.append(body.decode())
        body = b''.join(b'  '+text.encode()+b'\n' for text in printed)
        expected = prefix+body+('\\end{'+block['result-kind']+'}\n').encode()
        require(data == expected, 'M055: Corpus result fragment differs: '+fragment)
        for child, text in zip(children, printed):
            if child['kind'] == 'paragraph':
                checked_paragraph_body(text.encode(), fragment, source, repository,
                                       auxiliary_keys, corpus_reference=True,
                                       get_bindings=get_bindings, get_mints=get_mints,
                                       get_virtue_words=get_virtue_words)
        return [b' '.join(text.encode().split()) for text in printed], set()
    if data.startswith(b'\\begin{econ}['):
        matches = (corpus_by_id.get(unit, []) if corpus_by_id is not None else
                   [owner for path in corpus_units if (owner := load_unit(path))['id'] == unit])
        require(len(matches) == 1 and len(matches[0]['blocks']) == 1,
                'M055: Corpus econ child differs: '+fragment)
        child = matches[0]['blocks'][0]
        require(child == {'kind': 'use', 'unit': child.get('unit'), 'role': 'econ'}
                and child['unit'] != unit,
                'M055: Corpus econ child differs: '+fragment)
        body, _ = checked_econ_fragment(data, child['unit'], fragment, repository,
                                        {row['unit']: row['key'] for row in native_targets}, True,
                                        load_unit, statement_units, statement_by_id)
        return [body], {child['unit']}
    if re.match(rb'\\begin\{(?:equation|align)\*?\}', data):
        owners = (corpus_by_id.get(unit, []) if corpus_by_id is not None else
                  [owner for path in corpus_units if (owner := load_unit(path))['id'] == unit])
        require(len(owners) == 1 and len(owners[0]['blocks']) == 1
                and owners[0]['blocks'][0]['kind'] == 'equation',
                'M055: Corpus equation owner differs: '+fragment)
        require(data.endswith(b'\n') and not data.endswith(b'\\par\n'),
                'M055: Corpus equation body differs: '+fragment)
        checked_equation_body(data[:-1], owners[0]['blocks'][0], fragment, auxiliary_keys)
        return [equation_tokens(data)], set()
    heading = re.fullmatch(
        rb'\\(section|subsection|part\*?|coda)\{([^{}\\\n]+)\}\n'
        rb'(?:\\label\{([^{}\\\n]+)\}\n)?', data)
    if heading is not None:
        command, _, label = heading.groups()
        if command in (b'section', b'subsection'):
            require(label == unit.encode(),
                    'M055: Corpus heading label differs: '+fragment)
        else:
            require(label is None and re.fullmatch(r'sec:corpus:[0-9a-f]{64}', unit),
                    'M055: Corpus heading identity differs: '+fragment)
        return [], set()
    if unit.startswith('block:'):
        owners = (corpus_by_id.get(unit, []) if corpus_by_id is not None else
                  [owner for path in corpus_units if (owner := load_unit(path))['id'] == unit])
        require(len(owners) == 1 and len(owners[0]['blocks']) == 1,
                'M055: Plain block owner differs: '+fragment)
        owner = owners[0]
        block = owner['blocks'][0]
        def tex_runs(runs, prose=False):
            output = ''
            for run in runs:
                if run['kind'] == 'text' and set(run) == {'kind', 'decoded'}:
                    escapes = {'\\': r'\textbackslash{}', '{': r'\{', '}': r'\}',
                               '%': r'\%', '#': r'\#', '$': r'\$', '&': r'\&',
                               '_': r'\_', '^': r'\textasciicircum{}',
                               '~': r'\textasciitilde{}', '’': "'"}
                    value = ''.join(escapes.get(char, char) for char in run['decoded'])
                    if not prose:
                        value = value.replace('—', '---').replace('“', '``').replace('”', "''")
                    output += value
                elif run['kind'] == 'space' and set(run) == {'kind', 'space'}:
                    require(run['space'] == 'en-space',
                            'M055: Plain block spacing differs: '+fragment)
                    output += '\\enspace '
                elif run['kind'] == 'style' and set(run) == {'kind', 'style', 'children'}:
                    require(run['style'] in ('strong', 'emphasis'),
                            'M055: Plain block style differs: '+fragment)
                    command = 'textbf' if run['style'] == 'strong' else 'emph'
                    output += '\\'+command+'{'+tex_runs(run['children'], prose)+'}'
                else:
                    raise ValueError('M055: Plain block run differs: '+fragment)
            return output
        if block['kind'] == 'refrain':
            require(set(block) == {'kind', 'quoted', 'unit'}
                    and not block['quoted'] and owner['document'] == 'paper-pilot',
                    'M055: Plain refrain owner differs: '+fragment)
            native_id = block['unit']
            natives = (statement_by_id.get(native_id, []) if statement_by_id is not None else
                       [owner for path in statement_units
                        if (owner := load_unit(path))['id'] == native_id])
            require(len(natives) == 1 and native_id.startswith('sec:refrain:')
                    and natives[0]['document'] == 'paper-pilot'
                    and set(natives[0]['texts']) == {'en'}
                    and set(natives[0]['math']) == set(),
                    'M055: Plain refrain native unit differs: '+fragment)
            native_body = tex_runs([{'kind': 'text', 'decoded': natives[0]['texts']['en']}], True)
            expected = ('\\refrain{}{'+native_body+'}\n').encode()
            require(data == expected, 'M055: Plain refrain body differs: '+fragment)
            return [b' '.join(native_body.encode().split())], {native_id}
        require(block['kind'] == 'itemize' and set(block) == {'kind', 'items'}
                and owner['document'] == 'explainer-pilot' and block['items'],
                'M055: Plain list owner differs: '+fragment)
        expected = '\\begin{itemize}[leftmargin=*]\n'
        bodies = []
        for item in block['items']:
            require(set(item) == {'runs'}, 'M055: Plain list item differs: '+fragment)
            body = tex_runs(item['runs'])
            expected += '\\item '+body+'\n'
            bodies.append(b' '.join(body.encode().split()))
        expected += '\\end{itemize}\n'
        require(data == expected.encode(), 'M055: Plain list body differs: '+fragment)
        return bodies, set()
    require(data.endswith(b'\\par\n') and b'\r' not in data and b'\0' not in data,
            'M055: Corpus slot body differs: '+fragment)
    parts = data[:-len(b'\\par\n')].rstrip(b'\n').split(b'\n\n')
    headed = parts[0].startswith(b'\\section{')
    if headed:
        require(len(parts) >= 2 and re.fullmatch(
            rb'\\section\{[^{}\\\n]+\}\n\\label\{'+re.escape(unit.encode())+rb'\}',
            parts[0]) is not None,
            'M055: Corpus slot heading differs: '+fragment)
    else:
        require(unit.startswith('sec:corpus:') and len(unit) == len('sec:corpus:') + 64
                and re.fullmatch(r'[0-9a-f]{64}', unit[len('sec:corpus:'):]) is not None
                and parts[0] and not parts[0].startswith((b'\n', b' ', b'\\par', b'{')),
                'M055: Corpus slot prose opening differs: '+fragment)
    bodies = []
    children = set()
    paragraphs = 0
    target_rows = [row for row in native_targets if row['unit'] == unit]
    mint_rows = [row for row in target_rows if row['site']['file'].startswith('units/corpus/')]
    owner_blocks = []
    if mint_rows:
        files = {row['site']['file'] for row in mint_rows}
        require(len(files) == 1, 'M055: Corpus handle owner differs: '+fragment)
        owner = load_unit(repository/next(iter(files)))
        require(owner['id'] == unit,
                'M055: Corpus handle owner differs: '+fragment)
        owner_blocks = owner['blocks'][int(headed):]
        declared_mints = [run['key'] for block in owner_blocks if block['kind'] == 'paragraph'
                          for run in block['runs'] if run['kind'] in ('invisible-handle', 'visible-handle')]
        require(set(declared_mints) == {row['key'] for row in mint_rows},
                'M055: Corpus handle inventory differs: '+fragment)
    for part_index, body in enumerate(parts[int(headed):]):
        match = re.fullmatch(rb'\\PaperNativeParagraph\{([A-Za-z][A-Za-z0-9_:-]*)\}\{(.+)\}',
                             body)
        if match is not None:
            child = match[1].decode('ascii')
            require(child != unit and child not in children,
                    'M055: Corpus slot child differs: '+fragment)
            children.add(child)
            bodies.append(checked_paragraph_body(
                match[2], fragment, source, repository, auxiliary_keys,
                corpus_reference=True, get_bindings=get_bindings,
                get_mints=get_mints, get_virtue_words=get_virtue_words))
        else:
            handles = list(re.finditer(rb'\\handle(\*?)\{([A-Za-z][A-Za-z0-9_:-]*)\}', body))
            found_mints = [handle[2].decode('ascii') for handle in handles]
            leading = 0
            for handle in handles:
                if handle[1]:
                    require(handle.start() == leading, 'M055: Invisible handle after prose: '+fragment)
                    leading = handle.end()
            expected_mints = ([run['key'] for run in owner_blocks[part_index]['runs']
                               if run['kind'] in ('invisible-handle', 'visible-handle')]
                              if owner_blocks and part_index < len(owner_blocks)
                              and owner_blocks[part_index]['kind'] == 'paragraph' else [])
            require(found_mints == expected_mints,
                    'M055: Corpus handle order differs: '+fragment)
            for key in found_mints:
                require(key not in auxiliary_keys, 'M055: Duplicate auxiliary handle: '+key)
                auxiliary_keys.add(key)
            prose = re.sub(rb'\\handle\{[A-Za-z][A-Za-z0-9_:-]*\}', b'handle', body[leading:])
            require(prose and not re.search(rb'\\(?!textbf\b|emph\b|enspace\b|ftag\b|texttt\b|see\b|zcref\b|gloss\b|quoted\b|gradeword\b|registername\b|virtue\b|papervirtue\b|quad\b|qquad\b|papercref\b|papertitlecref\b|ptg\b|psee\b|textcite\b|parencite\b)[A-Za-z]+', prose)
                    and b'\\label{' not in body and b'% generated:' not in body,
                    'M055: Corpus slot paragraph differs: '+fragment)
            for key in re.findall(rb'\\ptg\*?\{([^{}]+)\}', prose):
                row = get_bindings().get(key.decode('ascii'))
                require(row and row['source_status'] in ('paper', 'alias'),
                        'M042: Corpus slot companion binding differs: '+fragment)
            tag_keys = re.findall(rb'\\ftag\*?\{([^{}]+)\}', prose)
            available = get_bindings() if tag_keys else {}
            for raw_key in tag_keys:
                key = raw_key.decode('ascii')
                row = available.get(key)
                require(row is not None and (row['source_status'] in ('paper', 'alias') or
                        row['source_status'] == 'admitted' and row.get('corpus-reference') is True),
                        'M055: Corpus slot tag binding differs: '+fragment+':'+key)
            paragraphs += 1
            bodies.append(b' '.join(body.split()))
    require(paragraphs > 0, 'M055: Corpus slot has no paragraph: '+fragment)
    return bodies, children


def declared_fragments(repository, rows, *, ownership=None):
    """Validate unique source markers and return their replacement lines."""
    binding_cache = []
    mint_cache = []
    virtue_cache = []
    parsed_units = {}
    corpus_units = tuple((repository/'units/corpus').glob('*.toml'))
    statement_units = tuple((repository/'units/statements').glob('*.toml'))
    def get_bindings():
        if not binding_cache:
            binding_cache.append(bindings(repository))
        return binding_cache[0]
    def get_mints():
        if not mint_cache:
            mint_cache.append({key for key, _ in label_mints(repository)})
        return mint_cache[0]
    def get_virtue_words():
        if not virtue_cache:
            captured = CapturedInputs(repository)
            virtue_cache.append({row['word'] for row in virtue_roster(
                repository, get_bindings(), captured)})
            captured.verify()
        return virtue_cache[0]
    def load_unit(path):
        name = path.relative_to(repository).as_posix()
        if name not in parsed_units:
            parsed_units[name] = tomllib.loads(read(path))
        return parsed_units[name]['unit']
    def load_toml(file):
        load_unit(repository/file)
        return parsed_units[file]
    corpus_by_id = {}
    statement_by_id = {}
    for paths, index in ((corpus_units, corpus_by_id), (statement_units, statement_by_id)):
        for path in paths:
            owner = load_unit(path)
            index.setdefault(owner['id'], []).append(owner)
    equations = equation_target_requests(
        (path.relative_to(repository).as_posix() for path in corpus_units),
        lambda file: read(repository/file), load_toml=load_toml)
    equations_by_unit = {}
    for key, (_, owner) in equations.items():
        equations_by_unit.setdefault(owner, set()).add(key)
    replacements = {}
    marker_at = {}
    bodies = set()
    paragraph_bodies = []
    child_use_labels = set()
    econ_bodies = []
    econ_targets = set()
    auxiliary_keys = set()
    equation_bodies = []
    fragments = scope_fragments(repository)
    declared = {(source, unit) for source, unit, _, _, _ in fragments}
    require(len(declared) == len(fragments), 'Duplicate fragment slot')
    source_lines = {}
    source_bytes = {}
    marker_positions = {}
    for source, unit, fragment, role, line in fragments:
        require(source in rows, 'Fragment source declaration differs: '+source)
        if source not in source_lines:
            source_bytes[source] = (repository/source).read_bytes()
            source_lines[source] = source_bytes[source].splitlines(keepends=True)
        lines = source_lines[source]
        marker = ('% generated: '+unit+'\n').encode()
        positions = [number for number, content in enumerate(lines, 1) if content == marker]
        require(positions == [line], 'M055: Fragment marker/declaration differs: '+source+':'+unit)
        marker_positions[(source, unit)] = (positions[0], marker)
    bridge = json.loads(assembly_json(repository))
    native_targets = {row['unit']: row['key'] for row in bridge['native_targets']}
    for source, unit, fragment, role, line in fragments:
        position, marker = marker_positions[(source, unit)]
        if ownership is not None:
            ownership[(source, line)] = unit
        data = (repository/fragment).read_bytes()
        if role == 'corpus-slot':
            slot_bodies, child_labels = corpus_slot_bodies(
                data, unit, fragment, source, repository, auxiliary_keys,
                bridge['result_headers'], bridge['native_targets'], get_bindings,
                load_unit, corpus_units, statement_units, corpus_by_id,
                statement_by_id, get_mints, get_virtue_words)
            if b'\\begin{equation' in data or b'\\begin{align' in data:
                declared_equations = equations_by_unit.get(unit, set())
                require(declared_equations <= auxiliary_keys,
                        'M055: Corpus equation target absent: '+fragment)
            if data.startswith(b'\\begin{econ}['):
                econ_bodies.extend(slot_bodies)
                econ_targets.update(native_targets[child] for child in child_labels)
            elif re.match(rb'\\begin\{(?:equation|align)\*?\}', data):
                equation_bodies.extend(slot_bodies)
            else:
                paragraph_bodies.extend(slot_bodies)
                if re.match(rb'\\begin\{(?:definition|remark|insight)\}', data):
                    for match in re.finditer(
                            rb'\\begin\{(equation\*?|align\*?)\}.*?\\end\{\1\}', data, re.S):
                        equation_bodies.append(equation_tokens(match.group()))
            require(not child_use_labels.intersection(child_labels),
                    'M055: Corpus slot child occurs twice: '+fragment)
            child_use_labels.update(child_labels)
            replacements[(source, position)] = data
            marker_at[(source, position)] = marker.rstrip(b'\n')
            continue
        if role == 'econ':
            body, _ = checked_econ_fragment(data, unit, fragment, repository,
                                            native_targets, False, load_unit, statement_units,
                                            statement_by_id)
            econ_bodies.append(body)
            replacements[(source, position)] = data
            marker_at[(source, position)] = marker.rstrip(b'\n')
            continue
        expected_macro = {'quotation': b'paperrefrain', 'refrain': b'refrain',
                          'paragraph': b'PaperNativeParagraph',
                          'equation': b'PaperNativeEquation'}[role]
        prefix = b'\\'+expected_macro+b'{'+unit.encode()+b'}{'
        require(data.startswith(prefix),
                ('M055: Fragment label/declaration differs: ' if role == 'paragraph'
                 else 'Fragment label/declaration differs: ')+fragment)
        require(data.endswith(b'}\n') and data.count(b'\n') == 1,
                ('M055: Fragment body differs: ' if role == 'paragraph'
                 else 'Fragment label/declaration differs: ')+fragment)
        body = data[len(prefix):-2]
        if role == 'paragraph':
            paragraph_bodies.append(checked_paragraph_body(
                body, fragment, source, repository, auxiliary_keys,
                get_bindings=get_bindings, get_mints=get_mints,
                get_virtue_words=get_virtue_words))
        elif role == 'equation':
            require(body.startswith(b'\\[') and body.endswith(b'.\\]')
                    and body.count(b'\\[') == 1 and body.count(b'\\]') == 1,
                    'M055: Fragment equation envelope differs: '+fragment)
            equation_bodies.append(equation_tokens(body[2:-3]))
        else:
            require(body and b'{' not in body and b'}' not in body,
                    'Fragment body differs: '+fragment)
            bodies.add(b' '.join(body.split()))
        replacements[(source, position)] = data
        marker_at[(source, position)] = marker.rstrip(b'\n')
    auxiliary_patterns = {}
    declared_units = {unit.encode() for _, unit, _, _, _ in fragments}
    minted_units = declared_units | {unit.encode() for unit in child_use_labels}
    for key in auxiliary_keys:
        raw_key = key.encode('ascii')
        encoded = re.escape(raw_key)
        references = rb'\\(?:ftag\*?|ptg|ftooindexrow|zcref|cref|Cref|autoref|ref|see)\s*\{'+encoded+rb'\}'
        occurrence = rb'(?<![A-Za-z0-9_:-])'+encoded+rb'(?![A-Za-z0-9_:-])'
        auxiliary_patterns[key] = (raw_key, re.compile(references), re.compile(occurrence))
    for source in rows:
        if source not in source_bytes:
            source_bytes[source] = (repository/source).read_bytes()
        data = source_bytes[source]
        stripped_source = re.sub(
            rb'(?m)^\\prop_gput:Nnn \\g_ftoo_[A-Za-z_]+_prop \{ [^{}]+ \} \{ [^{}]+ \}$',
            b'', re.sub(rb'\\ftaglist\{[^{}]*\}', b'', data))
        for key in auxiliary_keys:
            raw_key, references, occurrence = auxiliary_patterns[key]
            if raw_key not in stripped_source:
                continue
            remaining = re.sub(references, b'', stripped_source)
            if raw_key not in remaining:
                continue
            require(not occurrence.search(remaining),
                    'M055: Retained authored auxiliary target outside a reference: '+source+':'+key)
        for match in re.finditer(rb'\\(?:paper)?refrain\{([^}]*)\}\{([^}]*)\}', data, re.S):
            label, body = match.groups()
            require(label not in declared_units
                    and b' '.join(body.split()) not in bodies,
                    'Authored refrain duplicates a declared fragment: '+source)
        if b'\\label{' in data:
            require(not minted_units.intersection(re.findall(rb'\\label\{([^{}]*)\}', data)),
                    'Authored mint duplicates a declared fragment: '+source)
        if b'\\begin{econ}' in data:
            for _, unit, fragment, role, _ in fragments:
                if role == 'econ':
                    key = native_targets[unit].encode()
                    require(not re.search(rb'\\begin\{econ\}\[[^\]]*label\s*=\s*\{?'+re.escape(key)+rb'(?:\}|[,\]])', data),
                            'M055: Authored econ duplicates a declared fragment: '+source)
            for key in econ_targets:
                require(not re.search(rb'\\begin\{econ\}\[[^\]]*label\s*=\s*\{?'+
                                      re.escape(key.encode())+rb'(?:\}|[,\]])', data),
                        'M055: Authored econ duplicates a corpus slot: '+source)
        normalized = b' '.join(data.split())
        for paragraph_body in paragraph_bodies:
            require(paragraph_body not in normalized,
                    'M055: Authored paragraph duplicates a declared fragment: '+source)
        for econ_body in econ_bodies:
            require(econ_body not in normalized,
                    'M055: Authored econ body duplicates a declared fragment: '+source)
        refuse_duplicate_equations(data, equation_bodies, source)
    for source in rows:
        for number, line in enumerate(source_bytes[source].splitlines(), 1):
            marker = re.match(rb'\s*%\s*generated\s*:', line)
            require(not marker or marker_at.get((source, number)) == line,
                    'Undeclared fragment marker: '+source+':'+str(number))
    return replacements


def package_names(repository, rows):
    """Return package members requested by the declared paper sources."""
    sources = b'\n'.join((repository / path).read_bytes() for path in rows)
    packages = set()
    for group in re.findall(rb'\\(?:usepackage|RequirePackage)(?:\[[^]]*\])?\{([^}]+)\}',
                            sources):
        packages.update(part.decode('utf-8').strip() + '.sty'
                        for part in group.split(b','))
    return packages


def replaced_source_bytes(source, content, fragments, *, ownership=None):
    """Replace checked marker lines against the source's original line indices."""
    lines = content.splitlines(keepends=True)
    output = bytearray()
    for first, line in enumerate(lines, 1):
        key = (source, first)
        if key in fragments:
            data = fragments[key]
            start = len(output)
            output.extend(data)
            if ownership is not None:
                ownership[key] = (start, len(output))
        else:
            output.extend(line)
    return bytes(output)


def apply_fragment_replacements(work, fragments, *, ownership=None):
    """Replace every marker against its source file's original line indices."""
    for source in {path for path, _ in fragments}:
        target = work/pathlib.Path(source).relative_to(SOURCES)
        target.write_bytes(replaced_source_bytes(
            source, target.read_bytes(), fragments, ownership=ownership))


def prepare(repository, support, work, *, ownership=None):
    root = repository/'documents/paper-build'
    require(not work.exists(), 'Work directory must not exist')
    rows = read(root/'sources.tsv').splitlines()
    require(len(rows) == 26 and len(set(rows)) == 26, 'Closed list must have 26 distinct paths')
    require(all(p.startswith(SOURCES) and '..' not in pathlib.PurePosixPath(p).parts for p in rows), 'Closed list path escapes paper root')
    units = {} if ownership is not None else None
    fragments = declared_fragments(repository, rows, ownership=units)
    settings, lock, engine, bundle = runtime(repository, support)
    locked = {f['member']:f['sha256'] for f in lock['bundle']['files']}
    packages = package_names(repository, rows)
    for name in sorted(packages | set(settings['fonts']) | {'biblatex.bst'}):
        require(name in locked, 'Input absent from lock: '+name)
        require(hashlib.sha256((support/'bundle'/name).read_bytes()).hexdigest() == locked[name], 'Bundle input differs: '+name)
    work.mkdir(parents=True)
    for dest in rows:
        target = work/pathlib.Path(dest).relative_to(SOURCES)
        target.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(repository/dest,target)
    ranges = {} if ownership is not None else None
    apply_fragment_replacements(work, fragments, ownership=ranges)
    if ownership is not None:
        ownership.update({key: (*value, units[key]) for key, value in ranges.items()})
    shutil.copyfile(root/'compat.tex',work/'compat.tex')
    shutil.copyfile(root/'fontconfig.conf',work/'fontconfig.conf')
    emit(repository, work)
    templates = tomllib.loads(read(root/'templates.toml'))
    master = versioned(read(work/'main_explainer.tex.in'), templates['version'], 'explainer')
    for key,value in templates['english'].items():
        expected = 2 if key == 'PAGEABBR' else 1
        require(master.count('@'+key+'@') == expected, 'English placeholder occurrence differs: '+key)
        master = master.replace('@'+key+'@',value)
    require(not re.search(r'@[A-Z_]+@',master), 'Unexpanded English placeholder')
    require(master.count('backend=bibtex') == 1 and 'backend=biber' not in master, 'Template backend differs')
    write(work/'main_explainer.tex', '\\input{compat.tex}\n'+master)
    write(work/'main.tex', '\\input{compat.tex}\n'+paper_master(read(work/'main.tex'), templates['version']))
    bridge = read(work/'paper_xref.tex.in')
    require(bridge.count('@PAPER_PDF@') == 1, 'Companion target occurrence differs')
    write(work/'paper_xref.tex', bridge.replace('@PAPER_PDF@',templates['companion']['target']))
    derive(repository/SOURCES/'references.bib',work)
    return sorted(packages)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('repository', type=pathlib.Path)
    for name in ['support','work']: parser.add_argument(name,type=pathlib.Path,nargs='?')
    args = parser.parse_args()
    with timed('prepare'):
        require(args.support is not None and args.work is not None, 'Support and work paths are required')
        print('Checked bundled packages:',', '.join(prepare(args.repository,args.support,args.work)))
