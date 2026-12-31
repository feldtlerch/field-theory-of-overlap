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
                        EXPLAINER_STATEMENTS, direct_result_handles,
                        equation_blocks, equation_target_requests, virtue_roster)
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
                          load_unit=None, statement_units=None, statement_by_id=None, get_mints=None, get_bindings=None):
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
        key = rb'(?:a|foil):[A-Za-z0-9-]+'
        citation = rb'\\(?:parencite|textcite)\{'+key+rb'(?:,'+key+rb')*\}'
        reference = rb'\\(?:see|zcref)\{[A-Za-z0-9_:-]+\}'
        style = rb'\\(?:emph|textbf)\{[^{}\\\r\n]+\}'
        tag = rb'\\ftag\{[A-Za-z0-9_:-]+\}'
        forms = [citation, reference, style, tag]
        if unit == 'sec:econ:pow':
            forms.append(rb'\\\(w\\\)')
        inline = rb'|'.join(forms)
        require(body and re.fullmatch(rb'(?:[^{}\\]|'+inline+rb')+', body),
                'M055: Econ body differs: '+fragment)
        keys = [key.decode('ascii') for entry in re.findall(
            rb'\\(?:parencite|textcite)\{([^{}]+)\}', body) for key in entry.split(b',')]
        remaining = iter(keys)
        require(econ['citations'] and len(set(econ['citations'])) == len(econ['citations'])
                and all(key in remaining for key in econ['citations']), 'M055: Econ citation order differs: '+fragment)
        tags = re.findall(rb'\\ftag\{([^{}]+)\}', body)
        if tags:
            available = get_bindings() if get_bindings else bindings(repository)
            require(all(available.get(tag.decode('ascii'), {}).get('source_status') == 'paper'
                        for tag in tags), 'M055: Econ tag differs: '+fragment)
        refs = re.findall(rb'\\(?:see|zcref)\{([^{}]+)\}', body)
        if refs:
            mints = get_mints() if get_mints else {key for key, _ in label_mints(repository)}
            require(all(ref.decode('ascii') in mints for ref in refs),
                    'M055: Econ reference differs: '+fragment)
    else:
        citation = rb'\\parencite\{a:[A-Za-z0-9-]+\}'
        require(body and re.fullmatch(rb'(?:[^{}\\]|'+citation+rb')+', body)
                and len(re.findall(citation, body)) == 1, 'M055: Econ body differs: '+fragment)
        keys = re.findall(rb'\\parencite\{([^{}]+)\}', body)
        keys = [key.decode('ascii') for key in keys]
    if keys:
        check_citations(repository, keys, fragment)
    return b' '.join(body.split()), target


def check_citations(repository, keys, fragment):
    require((repository/'documents/paper/references.bib').is_file(),
            'M055: Missing bibliography: '+fragment)
    entries = re.findall(r'(?m)^@[A-Za-z]+\{([^,\s]+),',
                         read(repository/'documents/paper/references.bib'))
    require(all(entries.count(key) == 1 for key in keys),
            'M055: Citation binding differs: '+fragment)


def scoped_math(source, keys=(), display=False):
    """Match complete operands before the ordinary equation ownership checks."""
    compact = ' '.join(source.split())
    norm = r'\quoted{\normGcov{\caringcovector{i}{j}}}'
    fraction = (r'\quoted{\frac{\ipGcov{\caringcovector{i}{j}}{\feelingcovector{j}}}'
                r' {\normGcov{\caringcovector{i}{j}}\,\normGcov{\feelingcovector{j}}}}')
    if display and r'\quoted' in compact:
        suffix = r'=\cos\angle(\caringcovector{i}{j},\,\feelingcovector{j}),\qquad\dimratio,\quad'
        prefix = r'\lean{i}{j}='
        if compact.startswith(prefix) and compact.endswith(suffix) and compact[len(prefix):-len(suffix)].strip() == fraction:
            return
    elif compact in (norm, norm+'>0'):
        return
    relation = r'\proptoconst{c:nu}'
    if display and 'c:nu' in keys and compact.count(relation) == 1:
        operand = (r'\nabla_{\leanbare}\left(\selfweight{i}\transpose\outcomechange{i}'
                   r'+\sum_j\foldchangeterm{i}{j}\right)')
        if compact.startswith(relation) and compact[len(relation):].replace(' ', '') == operand:
            return
    require(not re.search(r'\\(?:quoted|proptoconst|CheckedSum|dimof)(?![A-Za-z])', compact),
            'M078: unsupported checking scope')


def display_layout(block):
    layout = block.get('layout', {'prefix': '', 'blank-before': False, 'blank-after': False})
    require(isinstance(layout, dict) and set(layout) == {'prefix', 'blank-before', 'blank-after'}
            and all(type(layout[key]) is bool for key in ('blank-before', 'blank-after')),
            'M055: Invalid display boundaries')
    prefix = layout['prefix']
    allowed = {'align': (r'\PaperAlignSep{2pt}', r'\PaperAlignSep{3pt}', r'\PaperAlignSep{9pt}',
                         r'\PaperDisplayParagraph{align}{stretch=2em,wholewords}'),
               'equation': (r'\PaperDisplayParagraph{equation}{lastline}',
                            r'\PaperDisplayParagraph{equation}{stretch=2em}')}
    require(isinstance(prefix, str) and (prefix == '' or (not block['star'] and prefix in allowed.get(block['equation-kind'], ()))),
            'M055: Invalid display layout')
    return prefix.encode(), layout['blank-before'], layout['blank-after']


def checked_display_edges(parts, block):
    prefix, before, after = display_layout(block)
    require(parts[1].startswith(prefix+b'\\begin{'), 'M055: Display prefix differs')
    return parts[0]+b'\n'*(1+before)+parts[1]+b'\n'*(1+after)+parts[2]


def checked_equation_body(data, block, fragment, auxiliary_keys, keys=()):
    """Check emitted outer ownership and key commands against the checked unit rows."""
    prefix, _, _ = display_layout(block)
    require(data.startswith(prefix), 'M055: Display prefix differs: '+fragment)
    data = data[len(prefix):]
    kind = block['equation-kind'] + ('*' if block['star'] else '')
    begin = ('\\begin{'+kind+'}').encode()
    end = ('\\end{'+kind+'}').encode()
    for row in data[len(begin):-len(end)].decode().split(r'\\'):
        # Match only the mathematical cells. The target audit below owns the original bytes.
        body = re.sub(r'(?:\\(?:(?:label|ftoolabel)\{[^{}]+\}|(?:notag|nonumber)(?![A-Za-z]))\s*)+\Z',
                      '', row)
        for cell in body.split('&'):
            scoped_math(cell, keys, display=True)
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


def paragraph_prefix(runs):
    if not any(run['kind'] == 'paragraph-layout' for run in runs):
        return b''
    index = next(i for i, run in enumerate(runs) if run['kind'] == 'paragraph-layout')
    require(all(run['kind'] == 'invisible-handle' for run in runs[:index]), 'M055: Paragraph layout placement differs')
    token = runs[index]
    require(set(token) == {'kind', 'intent'} and token['kind'] == 'paragraph-layout'
            and len(runs) > index+1 and all(run['kind'] not in ('paragraph-layout', 'invisible-handle') for run in runs[index+1:]),
            'M055: Paragraph layout placement differs')
    option = token['intent']
    if option == 'noindent':
        return b'\\noindent '
    require(option in ('lastline', 'stretch=2em', 'stretch=2em,wholewords', 'stretch=4em,rightskip=0pt plus 1em'),
            'M055: Paragraph layout option differs')
    return ('\\PaperParagraph{'+option+'}').encode()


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
    def container():
        """Reconstruct each container from its single owner and ordered leaves."""
        matches = (corpus_by_id.get(unit, []) if corpus_by_id is not None else
                   [owner for path in corpus_units if (owner := load_unit(path))['id'] == unit])
        require(len(matches) == 1 and len(matches[0]['blocks']) == 1,
                'M055: Container owner differs: '+fragment)
        owner = matches[0]
        block = owner['blocks'][0]
        kind = block['kind']
        result = kind in ('result', 'result-unbacked', 'result-title-only')
        paper = owner['document'] == 'paper-pilot'
        prefix = 'result' if result else 'block'
        error = 'M055: Container fields differ: '+fragment
        require(re.fullmatch(prefix+r':[a-z0-9-]+:[a-z0-9-]+', unit)
                and owner['id'] == unit and owner['composition'] == 'corpus-slot'
                and owner['language'] == 'en' and owner['document'] in ('paper-pilot', 'explainer-pilot')
                and (paper or not result) and len(headers) == int(kind == 'result'), error)
        declarations = owner.get('documentary-targets', {})
        if kind in ('result-unbacked', 'result-title-only'):
            require('target' not in block, error)
        fields = {
            'statement': 'label title children grade', 'epist': 'label title ref children',
            'gateway': 'key title', 'app-block': 'key title children',
            'series-list': 'items', 'itemize': 'items', 'formal-note': 'layout runs',
            'refrain-body': 'companion label runs', 'refrain': 'quoted unit',
            'result': 'key target', 'result-unbacked': 'key title', 'result-title-only': 'title',
        }
        allowed = set(fields[kind].split()) | {'kind'}
        if result:
            allowed.update(('result-kind', 'children', 'grade', 'grade-gap', 'effects'))
        require(set(block) <= allowed, 'M055: Unknown container field: '+fragment)
        if kind in ('result-title-only', 'result-unbacked', 'gateway', 'statement', 'epist', 'app-block', 'series-list'):
            equation_keys = {row[field]['key'] for display in equation_blocks([block])
                             for row in display['rows'] for field in ('label', 'tag') if field in row}
            placed = {item.get('label') or item.get('key') for item in block.get('items', [block])
                      if (paper or kind == 'statement' and block.get('label') in EXPLAINER_STATEMENTS)
                      and kind not in ('result-title-only', 'result-unbacked')}
            placed.update(run['key'] for child in block.get('children', ()) if child['kind'] == 'paragraph'
                          for run in child['runs'] if run['kind'] == 'visible-handle' and kind == 'result')
            require(all(selector == key and key in (placed | equation_keys)
                        for selector, key in declarations.items()),
                    error if kind.startswith('result') else 'M055: Container target differs: '+fragment)

        def owned(key):
            require(declarations.get(key) == key, 'M055: Container target differs: '+fragment)

        bodies = []
        children = set()
        grades = ('nec', 'cont-anch', 'feas', 'cont-comm', 'cont')

        def reserve(key):
            require(re.fullmatch(r'[A-Za-z0-9:_-]+', key), error)
            require(key not in auxiliary_keys, 'M055: Duplicate auxiliary handle: '+key)
            auxiliary_keys.add(key)

        def native(key):
            owners = (statement_by_id.get(key, []) if statement_by_id is not None else
                      [entry for path in statement_units if (entry := load_unit(path))['id'] == key])
            require(key != unit and key not in children and len(owners) == 1
                    and owners[0]['id'] == key, 'M055: Corpus child owner differs: '+fragment)
            children.add(key)
            return owners[0]

        mask = set()

        def tex_runs(runs, prose=False, argument=False, direct=False):
            require(runs, error)
            output = ''
            for run in runs:
                name = run['kind']
                if kind not in ('refrain-body', 'formal-note') and not argument:
                    require(name in ('text', 'style', 'mention', 'math', 'paper-tag', 'reference')
                            or name == 'space' and run['space'] in ('en-space', 'control-space')
                            or kind == 'statement' and name == 'virtue' and not run['companion']
                            or kind == 'result' and name == 'visible-handle' and direct,
                            error)
                    require(run.get('command') != r'\ptg', error)
                if argument:
                    require(name in ('text', 'math', 'style'), error)
                if kind == 'itemize':
                    require(name not in ('paper-tag', 'reference'), 'M055: List reference differs: '+fragment)
                if name == 'text':
                    require(set(run) == {'kind', 'decoded'}, error)
                    require(not re.search(r'[\x00-\x1f]', run['decoded']), error)
                    escapes = {'\\': r'\textbackslash{}', '{': r'\{', '}': r'\}',
                               '%': r'\%', '#': r'\#', '$': r'\$', '&': r'\&',
                               '_': r'\_', '^': r'\textasciicircum{}',
                               '~': r'\textasciitilde{}', '’': "'"}
                    value = ''.join(escapes.get(char, char) for char in run['decoded'])
                    if not prose:
                        value = value.replace('—', '---').replace('“', "``").replace('”', "''")
                    output += value
                elif name == 'style':
                    require(set(run) == {'kind', 'style', 'children'}
                            and run['style'] in ('strong', 'emphasis')
                            and all(child['kind'] in ('text', 'space') for child in run['children']), error)
                    command = 'textbf' if run['style'] == 'strong' else 'emph'
                    output += '\\'+command+'{'+tex_runs(run['children'], prose)+'}'
                elif name == 'space':
                    require(set(run) == {'kind', 'space'}, error)
                    spaces = {'control-space': '\\ ', 'en-space': '\\enspace ', 'quad': '\\quad ', 'qquad': '\\qquad '}
                    require(run['space'] in spaces, error)
                    output += spaces[run['space']]
                elif name == 'mention':
                    require(re.fullmatch('[A-Za-z0-9_-]+', run['text']), error)
                    output += '\\texttt{'+run['text']+'}'
                elif name == 'math':
                    require(run['source'].strip() and not re.search(r'[$%\r\n]|\\(?:end|begin|input|label)\b',
                                                                   run['source']), error)
                    scoped_math(run['source'], mask if result else ())
                    output += '$'+run['source']+'$'
                elif name in ('reference', 'paper-tag', 'companion-reference'):
                    command = run['command']
                    key = run['key']
                    require(re.fullmatch(r'[A-Za-z0-9:_-]+', key), error)
                    if name == 'reference':
                        require(command in (r'\see', r'\zcref'), error)
                        mints = get_mints() if get_mints else {k for k, _ in label_mints(repository)}
                        require(key in mints, error)
                    elif name == 'paper-tag':
                        require(command == r'\ftag' or command == r'\ptg' and not paper, error)
                        row = get_bindings().get(key)
                        require(row and (row['source_status'] in ('paper', 'alias') or
                                row['source_status'] == 'admitted'
                                and row.get('corpus-reference') is True), error)
                    else:
                        require(kind != 'formal-note' or run.get('star', False) == (command == r'\papertitlecref'), error)
                        require(not paper and (command in (r'\papercref', r'\papertitlecref')
                                or command == r'\psee' and not run['star']), error)
                    require(isinstance(run.get('star', False), bool), error)
                    output += command+('*' if run.get('star') else '')+'{'+key+'}'
                elif name == 'bibliography-citation':
                    keys = run['keys']
                    require(run['command'] in (r'\textcite', r'\parencite') and keys
                            and len(set(map(str.lower, keys))) == len(keys)
                            and all(re.fullmatch(r'(?:a|foil):[A-Za-z0-9-]+', k) for k in keys), error)
                    check_citations(repository, keys, fragment)
                    output += run['command']+'{'+','.join(keys)+'}'
                elif name == 'gloss' and not paper:
                    output += ('\\gloss{'+tex_runs(run['term'], argument=True)+'}{'
                               +tex_runs(run['explanation'], argument=True)+'}')
                elif name == 'quoted':
                    require(len(run['children']) == 1 and run['children'][0]['kind'] == 'math', error)
                    output += '\\quoted{'+tex_runs(run['children'])+'}'
                elif name == 'grade-word':
                    require(run['word'] in grades, error)
                    output += '\\gradeword{'+run['word']+'}'
                elif name == 'register-name':
                    require(run['word'] == '[econ]', error)
                    output += '\\registername{[econ]}'
                elif name == 'virtue':
                    require(run['companion'] == (not paper), error)
                    word = run['word']
                    if get_virtue_words:
                        require(word in get_virtue_words(), error)
                    else:
                        captured = CapturedInputs(repository)
                        require(word in {row['word'] for row in virtue_roster(
                            repository, get_bindings(), captured)}, error)
                        captured.verify()
                    output += ('\\virtue{' if paper else '\\papervirtue{')+word+'}'
                elif name == 'visible-handle' and paper and kind in ('refrain-body', 'result'):
                    if kind == 'result':
                        owned(run['key'])
                    row = get_bindings().get(run['key'])
                    require(row and row['spelling'] == run['key'] and
                            (row['source_status'] == 'paper' or kind == 'result'
                             and row['source_status'] == 'admitted' and row.get('confirmation')
                             and row['target'] == run['key']), error)
                    reserve(run['key'])
                    output += '\\handle{'+run['key']+'}'
                else:
                    raise ValueError(error)
            return output

        def paragraph(text):
            require(text.strip() and '\n' not in text and '\r' not in text, error)
            bodies.append(b' '.join(text.encode().split()))
            return text

        def heading(item):
            title = item['title']
            require(len(title) == 1 and set(title[0]) == {'kind', 'decoded'} and title[0]['kind'] == 'text', error)
            return plain_title(title[0]['decoded'])

        def plain_title(value):
            require(value.strip() and not re.search(r'[\\$%{}#&^_~\n\r]', value), error)
            return value

        def leaves(parts, indent, granting=False, offset=0):
            require(parts, error)
            previous = False
            output = ''
            blank = False
            for index, child in enumerate(parts):
                role = child['kind']
                if index and (blank or (role == 'equation' and display_layout(child)[1])):
                    output += '\n'
                blank = role == 'equation' and display_layout(child)[2]
                fields = {'use': {'kind', 'unit', 'role'}, 'paragraph': {'kind', 'runs'},
                          'granting': {'kind', 'constants', 'explanation', 'children'},
                          'equation': {'kind', 'rows', 'star', 'equation-kind', 'numbering', 'checking', 'site', 'layout'}}
                require(set(child) <= fields[role], 'M055: Unknown child field: '+fragment)
                if role == 'granting':
                    require(result and not granting and child['children'], error)
                    explanation = child['explanation']
                    require(all(run['kind'] == 'text' and not re.search(r'[][]', run['decoded'])
                                for run in explanation), error)
                    option = '['+tex_runs(explanation, True)+']' if explanation else ''
                    constants = child['constants']
                    register = read(repository/'documents/paper/data/ftoo_registers.tex')
                    anchor = r'\PostConstant[generate]{c:nu}{ \Wnode{i}[-1] \Time[-1] }'
                    metric = r'\DeclareMetricPair{Gstar}'
                    declarations, boundary, _ = register.partition(r'\PostEvidence')
                    require(boundary and register.count('{c:nu}') == 1
                            and declarations.count(anchor) == declarations.count(metric) == 1, error)
                    prefix, omitted = declarations.split(anchor)
                    require(metric in omitted, error)
                    register = prefix+anchor+'{}{}\n'+metric+omitted.split(metric)[1]
                    declared = re.findall(r'(?m)^\\(?:Post|Hold)Constant(?:\[generate\])?\{([^{}]+)\}', register)
                    require(constants and len(set(constants)) == len(constants)
                            and all(declared.count(key) == 1 for key in constants), error)
                    if previous and child['children'][0]['kind'] == 'paragraph':
                        output += '\n'
                    output += indent+'\\begin{granting}'+option+'{'+','.join(constants)+'}\n'
                    output += leaves(child['children'], indent, constants, offset=len(output.encode()))
                    output += indent+'\\end{granting}\n'
                    previous = child['children'][-1]['kind'] == 'paragraph'
                    continue
                if role == 'equation':
                    require(kind != 'epist' and paper
                            and child['equation-kind'] in ('equation', 'align'), error)
                    env = child['equation-kind']+('*' if child['star'] else '')
                    end = ('\\end{'+env+'}').encode()
                    start = len((expected+output+indent).encode())+offset
                    stop = data.find(end, start)
                    require(stop >= start, error)
                    body = data[start:stop+len(end)]
                    active = set(granting or ())
                    if result:
                        active.update(mask)
                    checked_equation_body(body, child, fragment, auxiliary_keys, active)
                    text = body.decode()
                elif role == 'use':
                    require(not granting and (result or kind in ('statement', 'epist'))
                            and child['role'] == 'paragraph', error)
                    entry = native(child['unit'])
                    require(entry['document'] == owner['document'] and 'en' in entry['texts'], error)
                    start = len((expected+output+indent).encode())+offset+int(previous)
                    stop = data.find(b'\n', start)
                    require(stop > start, error)
                    emitted = data[start:stop]
                    authored = entry['texts']['en']
                    if '@' not in authored and not entry.get('math'):
                        require(emitted == tex_runs([dict(kind='text', decoded=authored)], True).encode(), error)
                    bodies.append(checked_paragraph_body(
                        emitted, fragment, source, repository, auxiliary_keys, get_bindings=get_bindings,
                        get_mints=get_mints, get_virtue_words=get_virtue_words))
                    text = emitted.decode()
                else:
                    require(role == 'paragraph', error)
                    prefix = paragraph_prefix(child['runs'])
                    require(not prefix or not granting, error)
                    text = prefix.decode()+paragraph(tex_runs(child['runs'][int(bool(prefix)):], direct=not granting))
                if previous and role != 'equation':
                    output += '\n'
                output += indent+text+'\n'
                previous = role != 'equation'
            return output

        expected = ''
        if result or kind in ('statement', 'epist'):
            if result:
                env = block['result-kind']
                require(env in ('insight', 'remark', 'definition', 'theorem', 'proposition',
                                'lemma', 'corollary', 'postulate'), error)
                if kind == 'result':
                    key = block['key']
                    placements = direct_result_handles(block)
                    keys = {row[field]['key'] for display in equation_blocks([block])
                            for row in display['rows'] for field in ('label', 'tag') if field in row}
                    require(set(declarations) == {block['target']} | set(placements) | keys
                            and all(declarations.get(name) == name for name in set(placements) | keys)
                            and key not in set(placements) | keys, error)
                    require(key and headers[0]['key'] == key
                            and declarations.get(block['target']) == key
                            and load_unit(repository/headers[0]['unit_site']['file']) == owner, error)
                    header = '\\hdr{'+key+'}'
                elif kind == 'result-unbacked':
                    key = block['key']
                    require(key, error)
                    header = '\\hdrunbacked{'+plain_title(block['title'])+'}{'+key+'}'
                else:
                    require('key' not in block and 'target' not in block, error)
                    key = ''
                    header = '\\hdrtitleonly{'+plain_title(block['title'])+'}'
                expected = '\\begin{'+env+'}['+header+']'
            else:
                env = kind
                key = block['label']
                if key and not paper:
                    require(kind == 'statement' and key in EXPLAINER_STATEMENTS
                            and declarations == {key: key}, error)
                if key:
                    owned(key)
                title = heading(block)
                if kind == 'statement':
                    expected = '\\begin{statement}{'+key+'}{'+title+'}'
                else:
                    ref = block['ref']
                    require(paper and key and key != ref and re.fullmatch('[A-Za-z0-9:_-]+', ref), error)
                    expected = '\\begin{epist}[label='+key+', title={'+title+'}, ref='+ref+']'
            if key:
                reserve(key)
            if 'grade' in block:
                require(kind != 'epist' and block['grade'] in grades, error)
                expected += '\\grade{'+block['grade']+'}'
            if block.get('grade-gap'):
                require(result and 'grade' in block, error)
                expected += '\\PaperGradeGap{-2pt}'
            effects = block.get('effects', [])
            require(isinstance(effects, list) and (result or not effects), error)
            defined = set()
            dynamics = False
            broken = False
            for effect in effects:
                require(isinstance(effect, str) and not broken, error)
                if effect == r'\DisplayClass{dynamics}':
                    require(not dynamics, error)
                    dynamics = True
                elif effect == r'\PaperHeadingBreak':
                    require(dynamics, error)
                    broken = True
                else:
                    found = re.fullmatch(r'\\defines\{(\\[A-Za-z]+(?:,\\[A-Za-z]+)*)\}', effect)
                    require(found and not defined, error)
                    quantities = found[1].split(',')
                    register = read(repository/'documents/paper/data/ftoo_registers.tex')
                    declarations, boundary, _ = register.partition(r'\PostEvidence')
                    require(boundary, error)
                    for name in quantities:
                        rows = [line for line in declarations.splitlines()
                                if line.startswith(r'\DeclareQuantity{'+name+'}{')]
                        require(len(rows) == 1 and name not in defined and 'spends={' in rows[0], error)
                        spends = rows[0].partition('spends={')[2].partition('}')
                        require(spends[1], error)
                        mask.update(key.strip() for key in spends[0].split(',') if key.strip())
                        defined.add(name)
                expected += effect
            expected += '\n'
            expected += leaves(block['children'], '  ')
            expected += '\\end{'+env+'}\n'
        elif kind in ('series-list', 'app-block', 'gateway'):
            listing = kind == 'series-list'
            items = block['items'] if listing else [block]
            require(paper and items, error)
            if listing:
                expected = '\\begin{serieslist}\n'
            for item in items:
                if listing:
                    require(set(item) == {'family', 'key', 'title', 'children'},
                            'M055: Series item fields differ: '+fragment)
                key = item['key']
                owned(key)
                reserve(key)
                if listing:
                    command = item['family']
                    require(command in ('bitem', 'ritem', 'titem', 'witem')
                            and key.startswith(command[0].upper()+':') and len(key) > 2, error)
                    expected += '  '
                else:
                    command = 'gateway' if kind == 'gateway' else 'appblock'
                title = heading(item)
                expected += '\\'+command+'{'+key+'}{'+title+'}'
                require(kind == 'gateway' or item['children'], error)
                if kind != 'app-block' or item['children'][0]['kind'] == 'equation':
                    expected += '\n'
                if kind != 'gateway':
                    expected += leaves(item['children'], '    ' if listing else '')
            if listing:
                expected += '\\end{serieslist}\n'
        elif kind in ('formal-note', 'refrain-body', 'refrain'):
            if kind == 'formal-note':
                require(not declarations, error)
                layout = block['layout']
                require(not paper and layout in ([], ['stretch=2em'], ['stretch=2em', 'wholewords']), error)
                expected = '\\formalfoot{'
                if layout:
                    expected += '\\PaperParagraph{'+','.join(layout)+'}'
                text = tex_runs(block['runs'])
            else:
                expected = '\\refrain{}{' if paper else '\\paperrefrain{}{'
                if kind == 'refrain-body':
                    require(block['label'] == '' and block['companion'] == (not paper), error)
                    text = tex_runs(block['runs'])
                else:
                    require(paper and block['quoted'] is False and
                            re.fullmatch(r'sec:refrain:[a-z0-9]+-[a-z0-9-]*[a-z0-9]', block['unit']),
                            'M055: Plain refrain owner differs: '+fragment)
                    entry = native(block['unit'])
                    require(entry['document'] == 'paper-pilot' and set(entry['texts']) == {'en'}
                            and not entry['math'], error)
                    text = tex_runs([dict(kind='text', decoded=entry['texts']['en'])], True)
            bodies.append(b' '.join(text.encode().split()))
            expected += text+'}\n'
        else:
            require(kind == 'itemize' and not paper and block['items'],
                    'M055: Plain list owner differs: '+fragment)
            expected = '\\begin{itemize}[leftmargin=*]\n'
            for item in block['items']:
                require(set(item) in ({'runs'}, {'children'}), error)
                parts = [item] if set(item) == {'runs'} else item['children']
                if 'children' in item:
                    require(parts and all(set(part) == {'kind', 'runs'} and part['kind'] == 'paragraph'
                                          for part in parts), error)
                paragraphs = [tex_runs(part['runs']) for part in parts]
                bodies.extend(b' '.join(text.encode().split()) for text in paragraphs)
                expected += '\\item '+'\n\n'.join(paragraphs)+'\n'
            expected += '\\end{itemize}\n'
        name = {'itemize': 'Plain list', 'refrain': 'Plain refrain'}.get(kind, 'Container')
        require(data == expected.encode(), 'M055: '+name+' body differs: '+fragment)
        return bodies, children

    if headers or unit.startswith(('block:', 'result:')):
        try:
            return container()
        except (KeyError, IndexError, TypeError, AttributeError) as fault:
            raise ValueError('M055: Malformed container: '+fragment) from fault
    if data.startswith(b'\\begin{econ}['):
        matches = (corpus_by_id.get(unit, []) if corpus_by_id is not None else
                   [owner for path in corpus_units if (owner := load_unit(path))['id'] == unit])
        require(re.fullmatch(r'sec:corpus:[0-9a-f]{64}', unit)
                and len(matches) == 1 and len(matches[0]['blocks']) == 1,
                'M055: Corpus econ child differs: '+fragment)
        child = matches[0]['blocks'][0]
        require(child == {'kind': 'use', 'unit': child.get('unit'), 'role': 'econ'}
                and child['unit'] != unit,
                'M055: Corpus econ child differs: '+fragment)
        body, _ = checked_econ_fragment(data, child['unit'], fragment, repository,
                                        {row['unit']: row['key'] for row in native_targets}, True,
                                        load_unit, statement_units, statement_by_id, get_mints, get_bindings)
        return [body], {child['unit']}
    if re.match(rb'\\(?:PaperDisplayParagraph|PaperAlignSep|begin\{(?:equation|align)\*?\})', data):
        owners = (corpus_by_id.get(unit, []) if corpus_by_id is not None else
                  [owner for path in corpus_units if (owner := load_unit(path))['id'] == unit])
        require(re.fullmatch(r'sec:corpus:[0-9a-f]{64}', unit)
                and len(owners) == 1 and len(owners[0]['blocks']) == 1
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
    require(data.endswith(b'\\par\n') and b'\r' not in data and b'\0' not in data,
            'M055: Corpus slot body differs: '+fragment)
    body_bytes = data[:-len(b'\\par\n')].rstrip(b'\n')
    parts = re.split(rb'\n\n|\n(?=\\(?:PaperDisplayParagraph|PaperAlignSep|begin\{(?:equation|align)\*?\}))|(?<=\\end\{equation\})\n'
                     rb'|(?<=\\end\{align\})\n|(?<=\\end\{equation\*\})\n|(?<=\\end\{align\*\})\n',
                     body_bytes)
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
    displays = [i for i, body in enumerate(parts)
                if re.match(rb'\\(?:PaperDisplayParagraph|PaperAlignSep|begin\{(?:equation|align)\*?\})', body)]
    owners = corpus_by_id.get(unit, []) if corpus_by_id is not None else []
    has_layout = any(any(run.get('kind') == 'paragraph-layout' for run in block['runs'])
                     for owner in owners for block in owner.get('blocks', ()) if block.get('runs'))
    if displays or has_layout or any(body.startswith((b'\\PaperParagraph', b'\\noindent')) for body in parts):
        owners = (corpus_by_id.get(unit, []) if corpus_by_id is not None else
                  [owner for path in corpus_units if (owner := load_unit(path))['id'] == unit])
        require(len(owners) == 1 and len(owners[0]['blocks']) == len(parts),
                'M055: Corpus paragraph layout owner differs: '+fragment)
    else:
        owners = []
    if displays:
        require(not headed and displays == [1] and len(parts) == 3 and len(owners) == 1
                and [block['kind'] for block in owners[0]['blocks']] ==
                ['paragraph', 'equation', 'paragraph'],
                'M055: Corpus equation owner differs: '+fragment)
        require(body_bytes == checked_display_edges(parts, owners[0]['blocks'][1]), 'M055: Continued display spacing differs: '+fragment)
        for index in (0, 2):
            expected = []
            runs = owners[0]['blocks'][index]['runs']
            for run in runs:
                if run['kind'] == 'paragraph-layout':
                    expected.append(paragraph_prefix(runs).decode())
                elif run['kind'] == 'invisible-handle':
                    expected.append(r'\handle*{'+run['key']+'}')
                elif run['kind'] == 'text':
                    escapes = {'\\': r'\textbackslash{}', '{': r'\{', '}': r'\}',
                               '%': r'\%', '#': r'\#', '$': r'\$', '&': r'\&',
                               '_': r'\_', '^': r'\textasciicircum{}',
                               '~': r'\textasciitilde{}', '’': "'"}
                    value = ''.join(escapes.get(char, char) for char in run['decoded'])
                    value = value.replace('—', '---').replace('“', "``").replace('”', "''")
                    expected.append(value)
                elif run['kind'] == 'math':
                    require(isinstance(run.get('source'), str) and run['source'].strip()
                            and not re.search(r'[$%\r\n]|\\(?:end|begin|input|label)\b', run['source']),
                            'M055: Mixed math differs: '+fragment)
                    scoped_math(run['source'])
                    expected.append('$'+run['source']+'$')
                else:
                    require(run['kind'] == 'paper-tag' and run['command'] == r'\ftag'
                            and isinstance(run.get('star', False), bool),
                            'M055: Mixed paragraph tag differs: '+fragment)
                    expected.append(r'\ftag'+('*' if run.get('star') else '')+'{'+run['key']+'}')
            require(parts[index] == ''.join(expected).encode(),
                    'M055: Mixed paragraph differs: '+fragment)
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
        if owners and part_index not in displays:
            section = owners[0]['blocks'][part_index+int(headed)]
            prefix = paragraph_prefix(section.get('runs', ()))
            offset = 0
            for key in section.get('runs', ()):
                if key['kind'] != 'invisible-handle':
                    break
                offset += len(r'\handle*{}')+len(key['key'])
            require(body[offset:].startswith(prefix), 'M055: Corpus layout prefix differs: '+fragment)
            body = body[:offset]+body[offset+len(prefix):]
        if part_index in displays:
            checked_equation_body(body, owners[0]['blocks'][part_index], fragment, auxiliary_keys)
            bodies.append(equation_tokens(body))
            continue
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
                require(row and (row['source_status'] in ('paper', 'alias') or
                        row['source_status'] == 'admitted' and row.get('corpus-reference') is True),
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
            elif re.match(rb'\\(?:PaperDisplayParagraph|PaperAlignSep|begin\{(?:equation|align)\*?\})', data):
                equation_bodies.extend(slot_bodies)
            else:
                paragraph_bodies.extend(slot_bodies)
                if b'\\begin{equation' in data or b'\\begin{align' in data:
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
        stripped_source = re.sub(
            rb'(\\begin\{(?:epist|econ)\}\[[^\]]*?,\s*ref=)[A-Za-z0-9_:-]+(?=[,\]])', rb'\1', stripped_source)
        if source == 'documents/paper/data/ftoo_registers.tex':
            stripped_source = re.sub(
                rb'(?m)^  \{ [A-Za-z0-9_:-]+(?:~(?:---|/)~[^{}]*)? \}$', b'', stripped_source)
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
