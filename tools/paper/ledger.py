"""Check final shipped occurrences against lookup, auxiliary anchors and PDF destinations."""
import argparse
import collections
import hashlib
import html
import json
import pathlib
import posixpath
import re
import tomllib
from common import read, require, timed, write
from identities import (CapturedInputs, assembly_json, bindings,
                        equation_target_requests, virtue_roster)
from pdf_text import Pdf

INPUTS = ['generated/paper/companion-targets.json',
          'documents/paper-build/templates.toml',
          'tools/paper/fixtures/companion-print.json',
          'tools/paper/ledger.py', 'tools/paper/identities.py', 'tools/paper/pdf_text.py',
          'generated/manifest.json', 'registry/documentary-tags.toml',
          'documents/paper-build/label-mints.tsv', 'documents/paper/data/ftoo_manifest.tex',
          'documents/paper-build/paper-tags.tsv', 'generated/documents/inclusions.tsv',
          'generated/documents/paper-pilot/en.labels.md',
          'generated/documents/explainer-pilot/en.labels.md']
LEAK = re.compile(r'\b[A-Za-z][A-Za-z0-9_-]*:[A-Za-z0-9_-]+(?::[A-Za-z0-9_-]+)+', re.I)


def property_value(line, name):
    marker='\\'+name+'{'
    if marker not in line:return ''
    begin=line.index(marker)+len(marker); depth=1; end=begin
    while end<len(line) and depth:
        if line[end]=='{' and (end==0 or line[end-1]!='\\'):depth+=1
        elif line[end]=='}' and (end==0 or line[end-1]!='\\'):depth-=1
        end+=1
    require(depth==0,'Unbalanced auxiliary property: '+name)
    return line[begin:end-1]


def leaks(text):
    # Column separation comes from glyph geometry, never from a tag allowlist.
    return [m.group().casefold() for m in LEAK.finditer(text)]


def occurrence_differences(observed, emitted):
    return [dict(document=k[0],page=k[1],spelling=k[2],observed=observed[k],emitted=emitted[k])
            for k in sorted(observed.keys() | emitted.keys()) if observed[k] != emitted[k]]


def auxiliary(path, job, unique_keys=()):
    result = {}
    counts = collections.Counter()
    pending=[path/(job+'.aux')]; seen=set()
    while pending:
        file=pending.pop()
        if file in seen:continue
        seen.add(file)
        for line in read(file).splitlines():
            m=re.match(r'\\zref@newlabel\{([^}]+)\}',line)
            if m:
                counts[m[1]] += 1
                require(not (m[1].startswith('v:') and counts[m[1]] > 1),
                        'M064: duplicate virtue auxiliary definition: '+m[1])
                result[m[1]] = {k:property_value(line,k) for k in ('default','page','anchor','title','zc@type')}
            include=re.match(r'\\@input\{([^}]+)\}',line)
            if include:
                part=path/include[1]
                require(part.resolve().is_relative_to(path.resolve()),'Auxiliary input escapes work area')
                pending.append(part)
    for key in unique_keys:
        require(counts[key] == 1, 'M055: Auxiliary definition count differs: '+key)
    return result


def ledger_binding(lookup, kind, key, spelling, status):
    source_key=key.removeprefix('FTOO-')
    if kind not in ('locator','title-locator','virtue-first','virtue-later','virtue-companion'):
        require(source_key in lookup, 'M064: unbound ledger key: '+key)
        row=lookup[source_key]
        require((spelling,status)==(row['spelling'],row['status']), 'M064: ledger binding differs: '+key)
    return source_key


def prepared_inclusion_lines(repo):
    """Map checked source markers to physical lines after fragment replacement."""
    shifts = collections.Counter()
    rows = [row.split('\t') for row in read(repo/'generated/documents/inclusions.tsv').splitlines()]
    for source, unit, fragment, role, line in sorted(rows, key=lambda row: (row[0], int(row[4]))):
        body = read(repo/fragment)
        yield source, unit, fragment, role, int(line) + shifts[source]
        if role == 'corpus-slot':
            require(body.endswith('\n'), 'M055: Corpus slot body differs: '+fragment)
            shifts[source] += body.count('\n') - 1


def corpus_owners(repo):
    corpus_by_id = collections.defaultdict(list)
    for path in (repo / 'units/corpus').glob('*.toml'):
        owner = tomllib.loads(path.read_text(encoding='utf-8'))['unit']
        corpus_by_id[owner['id']].append(owner)
    return corpus_by_id


def fragment_owners(body, owners, unit):
    """Match the writer's container boundaries and ordered child lines to their owners."""
    require(len(owners) <= 1, 'M064: ambiguous virtue owner: '+unit)
    blocks = owners[0]['blocks'] if owners else []
    index = 0
    environment = None
    leaves = []
    children = iter(())
    for offset, line in enumerate(body.splitlines()):
        if not line:
            if environment is None and not (
                    index < len(blocks) and blocks[index].get('kind') == 'app-block'):
                index += 1
            continue
        require(not blocks or index < len(blocks), 'M064: missing fragment block: '+unit)
        block = blocks[index] if blocks else {}
        if environment is None and line.startswith(r'\begin{'):
            name = line.partition('{')[2].partition('}')[0]
            if not line.endswith(r'\end{'+name+'}'):
                environment = name
                leaves = [
                    leaf
                    for child in block.get('children', [])
                    for leaf in (child.get('children', []) if child.get('kind') == 'granting' else [child])
                ]
                children = iter(leaves)
        elif environment and line == r'\end{'+environment+'}':
            require(not leaves or next(children, None) is None,
                    'M064: unconsumed container child: '+unit)
            environment = None
            leaves = []
        elif environment and not line.startswith(
                (r'  \begin{granting}', r'  \end{granting}')):
            if leaves:
                block = next(children, None)
                require(block is not None, 'M064: missing container child: '+unit)
        yield offset, line, index, block


def native_virtue_plan(repo):
    """Join checked inclusions to the prepared source's command positions."""
    native = {}
    owners = corpus_owners(repo)
    for source, unit, fragment, role, prepared_line in prepared_inclusion_lines(repo):
        if role not in ('paragraph', 'corpus-slot'):
            continue
        body = read(repo/fragment)
        declarations = owners[unit] if role == 'corpus-slot' else []
        for offset, line, _, block in fragment_owners(body, declarations, unit):
            calls = re.findall(r'\\(papervirtue|virtue)\{([a-z]+)\}', line)
            if calls:
                key = (source, prepared_line + offset)
                require(key not in native, 'M064: duplicate native virtue inclusion: '+unit)
                physical = unit, role
                if block.get('kind') == 'use':
                    physical = block['unit'], block['role']
                native[key] = (*physical, calls)
    return native


def virtue_site(site):
    match = re.fullmatch(r'([^#]+):([1-9][0-9]*)#virtue=(0|[1-9][0-9]*)',site)
    require(match is not None, 'M064: malformed virtue occurrence site: '+site)
    file, line, index = match.groups()
    file = posixpath.normpath(file)
    require(not file.startswith('../') and file != '..' and not file.startswith('/'),
            'M064: virtue occurrence site escapes paper: '+site)
    return 'documents/paper/'+file.lstrip('/'), int(line), int(index)


def check_native_virtue_row(source_key, kind, occurrence, unit, calls, role):
    require(kind != 'virtue-first' or role == 'corpus-slot',
            'M064: native paragraph cannot mint a virtue: '+unit)
    require(occurrence < len(calls), 'M064: extra native virtue occurrence: '+unit)
    form, word = calls[occurrence]
    require(source_key == 'v:'+word and
            (form == 'papervirtue') == (kind == 'virtue-companion'),
            'M064: native virtue mode/word differs: '+unit)


def check_virtue_context(source_key, kind, job, virtues, key):
    require(source_key in virtues, 'M064: unknown virtue roster key: '+key)
    require((job == 'main_explainer') == (kind == 'virtue-companion'),
            'M064: virtue command mode/document differs: '+key)


def check_virtue_inventory(native, native_seen, shipped_first, virtues, paper_auxiliary):
    for (source,line_number),(unit,_,calls) in native.items():
        for index,_ in enumerate(calls):
            require(native_seen[(source,line_number,index)] == 1,
                    'M064: native virtue occurrence missing or repeated: '+unit+'#'+str(index))
    for key in virtues:
        require(shipped_first[key] == 1, 'M064: virtue first-use count differs: '+key)
        require(key in paper_auxiliary and paper_auxiliary[key]['anchor'],
                'M064: virtue auxiliary definition absent: '+key)


def check_companion_mints(companion_auxiliary, virtues):
    for key in virtues:
        require(key not in companion_auxiliary and 'FTOO-'+key not in companion_auxiliary,
                'M064: companion virtue minted a destination: '+key)


def check_destination(document, key, anchor, auxiliary_page, destination_page):
    require(destination_page is not None, 'M064: missing PDF destination: '+key+' '+anchor)
    require(destination_page == auxiliary_page,
            'M064: auxiliary/PDF page discrepancy: '+str(dict(document=document, key=key, anchor=anchor,
                auxiliary_page=auxiliary_page, destination_page=destination_page)))


def screen_references(screen, paper_auxiliary):
    component = r'(?:0|[1-9][0-9]*)'
    result_kind = r'(?:Thm\.|Prop\.|Lem\.|Cor\.|Def\.|Rem\.|Post\.)'
    equation_kind = rf'Eq\. (?:{component}|[A-Z])\.{component}'
    series = {'B': 'buildable', 'R': 'refusal', 'T': 'wtheorem', 'W': 'willitem'}
    locator = rf'(?:[BRTW][1-9][0-9]*|appendix [A-Z]|§{component}(?:\.{component})?|{result_kind} (?:{component}|[A-Z])\.{component}|{equation_kind})'
    see = list(re.finditer(rf'<a href="[^"]+">(→ )?({locator})</a><!-- (see|zcref) ([A-Za-z][A-Za-z0-9_:-]*) -->', screen))
    require(len(see)==screen.count('<!-- see ')+screen.count('<!-- zcref '),
            'M055: malformed generated reference')
    checked=[]
    for match in see:
        arrow,locator,command,label = match.groups()
        require(bool(arrow) == (command == 'see'), 'M055: reference command and printed form differ: '+label)
        target = paper_auxiliary.get(label)
        require(target is not None and target['default'] and target['page'] and target['anchor'],
                'M055: paper reference target absent: '+label)
        result_names = {'Thm.': 'theorem', 'Prop.': 'proposition', 'Lem.': 'lemma',
                        'Cor.': 'corollary', 'Def.': 'definition', 'Rem.': 'remark',
                        'Post.': 'postulate'}
        prefix = locator.split(' ', 1)[0]
        family = series.get(locator[0]) if locator[1:].isdigit() else None
        expected_type = family or result_names.get(prefix, 'equation' if prefix == 'Eq.' else
                                         'appendix' if locator.startswith('appendix ') else 'section')
        require(expected_type in ('section', 'appendix') or command == 'zcref',
                'M055: reference command and printed form differ: '+label)
        require(target.get('zc@type') == expected_type,
                'M055: screen/PDF reference kind differs: '+label)
        expected = target['default']
        if not family:
            expected = (prefix + ' ' if expected_type != 'section' else '§') + expected
        require(locator == expected,
                'M055: screen/PDF reference number differs: '+label)
        checked.append((label,target))
    return checked


COMPANION_PREFIX = {
    'appendix': 'appendix ',
    'buildable': 'Buildable ',
    'corollary': 'Cor. ',
    'definition': 'Def. ',
    'epistemology': 'Epistemology ',
    'equation': 'Eq. ',
    'evidence': 'Evidence ',
    'postulate': 'Post. ',
    'proposition': 'Prop. ',
    'refusal': 'Refusal ',
    'remark': 'Rem. ',
    'section': '§',
    'statement': 'Statement ',
    'table': 'Table ',
    'theorem': 'Thm. ',
    'willitem': 'Item ',
    'wtheorem': 'Thm. ',
}


def companion_targets(auxiliary_rows, pdf):
    """Project the supported paper label inventory in stable key order."""
    targets = {}
    for key, target in sorted(auxiliary_rows.items()):
        kind = target['zc@type']
        if (kind not in COMPANION_PREFIX or key.startswith('FTOO-')
                or not all(target.get(field) for field in ('default', 'anchor', 'title', 'page'))):
            continue
        page = int(target['page'])
        destination = pdf.destination(target['anchor'])
        check_destination('main', key, target['anchor'], page, destination)
        targets[key] = dict(external='FTOO-'+key, key=key, zc_type=kind,
                            counter=target['default'], locator=COMPANION_PREFIX[kind]+target['default'],
                            title=target['title'], anchor=target['anchor'],
                            auxiliary_page=page, destination_page=destination)
    require(targets, 'M055: empty companion inventory')
    return targets


def slot_sites(repo):
    owners = corpus_owners(repo)
    sites = {}
    for source, unit, fragment, role, start in prepared_inclusion_lines(repo):
        if role != 'corpus-slot':
            continue
        for offset, _, index, _ in fragment_owners(read(repo/fragment), owners[unit], unit):
            sites[source.removeprefix('documents/paper/')+':'+str(start+offset)] = (
                unit+'::paragraph:'+str(index))
    return sites


def companion_rows(capture, shipped, sites):
    """Associate each tapped invocation with its own identity and following locator."""
    identities = collections.defaultdict(list)
    for line in shipped.splitlines():
        job, page, kind, key, _, _, site = [item.strip() for item in line.split('|')]
        if job == 'main_explainer':
            identities[site].append((int(page), kind, key))
    cursors = collections.Counter()
    result = []
    for row in capture:
        site, key, page = row['site'], row['key'], row['page']
        entries = identities[site]
        cursor = cursors[site]
        while cursor < len(entries) and entries[cursor][1] != 'identity':
            cursor += 1
        require(cursor < len(entries) and entries[cursor][1:] == ('identity', key),
                'M042: companion identity differs: '+site+':'+key)
        ink_page = entries[cursor][0]
        cursor += 1
        located = entries[cursor:cursor+1] == [(page, 'locator', 'FTOO-'+key)]
        require(ink_page == page or (located and ink_page + 1 == page),
                'M042: companion print page differs: '+site+':'+key)
        require(row['mode'] == ('located' if located else 'bare') and not (located and row['star']),
                'M042: companion mode differs: '+site+':'+key)
        cursors[site] = cursor + int(located)
        if site in sites:
            result.append(dict(unit=sites[site], key=key, star=row['star'], located=located))
    for site, entries in identities.items():
        require(all(kind != 'identity' for _,kind,_ in entries[cursors[site]:]),
                'M042: companion print evidence missing: '+site)
    return result


def slot_virtues(repo, shipped, sites):
    rows = []
    native = native_virtue_plan(repo)
    for line in shipped.splitlines():
        job, _, kind, key, _, _, site = [item.strip() for item in line.split('|')]
        if job == 'main' and kind.startswith('virtue-'):
            source, number, index = virtue_site(site)
            unit = sites.get(site.partition('#')[0])
            if unit:
                owner, role, calls = native[source, number]
                check_native_virtue_row(key, kind, index, owner, calls, role)
                rows.append(dict(unit=unit, key=key, first=kind == 'virtue-first'))
    return rows


def check_installed_companions(repo, targets, shipped, lookup, tags):
    """Screens precede typesetting. The byte gate compares the fresh pair separately."""
    inventory = json.loads(read(repo/'generated/paper/companion-targets.json'))
    installed = {row['key']: row for row in inventory['targets']}
    require(inventory['schema'] == 1 and len(installed) == len(inventory['targets']),
            'M055: invalid installed companion inventory')
    pages = {key: row['auxiliary_page'] for key, row in installed.items()}
    check_explainer_occurrences(read(repo/'generated/documents/explainer-pilot/en.labels.md'),
                                targets, shipped, lookup, tags, pages)


def check_explainer_occurrences(screen, targets, shipped, lookup, prints=(), pages=None):
    if pages is None:
        pages = {key: row['auxiliary_page'] for key, row in targets.items()}
    occurrences = iter(prints)
    evidence = collections.Counter()
    for line in shipped.splitlines():
        document, _, kind, key, spelling, status, _ = [s.strip() for s in line.split('|')]
        if document == 'main_explainer':
            evidence[kind, key, spelling, status] += 1
    markers = r'<!-- (psee|paper(?:title)?cref\*?|ptg\*?) ([^ ]+) -->'
    links = list(re.finditer(r'<a href="\.\./paper-pilot/en\.md#[a-z0-9_-]+">([^<>]+)</a>'+markers,
                             screen))
    require(len(links) == len(re.findall(r'<!-- (?:psee|paper(?:title)?cref|ptg)', screen)),
            'M055: malformed companion link')
    for match in links:
        visible, command, key = match.groups()
        target = targets.get(key)
        require(target is not None, 'M055: absent companion destination: '+key)
        tag = command.startswith('ptg')
        if tag:
            row = lookup.get(key)
            require(row and (row['status'] in ('paper', 'alias') or
                    row['status'] == 'admitted' and row.get('corpus-reference') is True),
                    'M042: unbound companion tag: '+key)
            identity = ('identity', key, row['spelling'], row['status'])
            require(evidence[identity] > 0, 'M042: missing companion identity: '+key)
            evidence[identity] -= 1
            bare = row['spelling']
            located = bare+' ('+target['locator']+')'
            occurrence = next(occurrences, None)
            require(occurrence and occurrence['key'] == key and
                    occurrence['star'] == command.endswith('*') and
                    visible == (located if occurrence['located'] else bare),
                    'M055: incorrect companion spelling or locator: '+key)
            if visible == bare:
                continue
        else:
            printed = target['locator']
            if command == 'psee':
                printed = '→ '+printed
            if command.startswith('papertitlecref'):
                printed += ' ('+target['title'].replace("'", '’')
            if command.endswith('*'):
                page = pages.get(key)
                require(page is not None, 'M055: absent installed companion page: '+key)
                printed += ', p.\u00a0'+str(page)
            if command.startswith('papertitlecref'):
                printed += ')'
            require(visible == printed, 'M055: changed printed companion reference: '+key)
        locator = ('locator', target['external'], '', '')
        require(evidence[locator] > 0, 'M055: missing companion locator: '+key)
        evidence[locator] -= 1
    require(next(occurrences, None) is None, 'M055: companion screen occurrence missing')


def check_screen_references(repo, paper_auxiliary, paper_pdf):
    main = read(repo/'documents/paper/main.tex')
    result_names = {'equation': 'Eq.', 'theorem': 'Thm.', 'proposition': 'Prop.', 'lemma': 'Lem.',
                    'corollary': 'Cor.', 'definition': 'Def.', 'remark': 'Rem.',
                    'postulate': 'Post.'}
    for owner in ('paper-pilot', 'explainer-pilot'):
        screen = read(repo/'generated/documents'/owner/'en.labels.md')
        for label,target in screen_references(screen,paper_auxiliary):
            kind = target.get('zc@type')
            if kind in result_names:
                prefix = result_names[kind]
                declaration = re.compile(r'(?m)^\\zcLanguageSetup\{english\}\{\s*type='+kind+r',\s*Name-sg=\{'+re.escape(prefix)+r'\},\s*name-sg=\{'+re.escape(prefix)+r'\},')
                require(len(declaration.findall(main)) == 1,
                        'M055: result reference kind declaration differs: '+label)
            check_destination('main',label,target['anchor'],int(target['page']),paper_pdf.destination(target['anchor']))


def check_screen_economics(repo, paper_auxiliary, paper_pdf):
    screen = read(repo/'generated/documents/paper-pilot/en.labels.md')
    pattern = re.compile(r'<p><a id="([a-z0-9-]+)"></a><strong>Economics ([0-9]+\.[0-9]+)\. ([^<]+)</strong> \(on [^<]+<!-- label [^ ]+ -->\)</p><!-- econ ([a-z0-9:-]+) ([a-z0-9:-]+) -->')
    found = list(pattern.finditer(screen))
    require(len(found) == screen.count('<!-- econ '), 'M055: malformed generated economics header')
    targets = {}
    for match in found:
        fragment, number, title, unit, key = match.groups()
        require(key not in targets and unit and fragment, 'M055: repeated economics target: '+key)
        targets[key] = unit
        target = paper_auxiliary.get(key)
        require(target is not None and target['default'] and target['page'] and target['anchor'],
                'M055: paper economics target absent: '+key)
        require(number == target['default'] and title == target['title'].replace('~', ' '),
                'M055: screen/PDF economics number or title differs: '+key)
        check_destination('main', key, target['anchor'], int(target['page']), paper_pdf.destination(target['anchor']))
    return targets


def check_screen_results(repo, paper_auxiliary, paper_pdf, headers):
    """Compare planned result headers with the independent typesetter evidence."""
    screen = read(repo/'generated/documents/paper-pilot/en.labels.md')
    inclusions = [line.split('\t') for line in
                  read(repo/'generated/documents/inclusions.tsv').splitlines()]
    by_unit = {unit: fragment for _,unit,fragment,role,_ in inclusions
               if role == 'corpus-slot'}
    keys = set()
    for row in headers:
        unit, key, title = row['unit'], row['key'], row['title']
        require(key not in keys and unit in by_unit,
                'M055: result header occurrence differs: '+key)
        keys.add(key)
        fragment = read(repo/by_unit[unit])
        first = fragment.splitlines()[0]
        match = re.fullmatch(r'\\begin\{(insight|remark|definition)\}\[\\hdr\{([^{}]+)\}\]'
                             r'(?:\\grade\{(nec|feas|cont|cont-anch|cont-comm)\})?'
                             r'(?:\\PaperGradeGap\{-2pt\})?',first)
        require(match is not None and match[2] == key,
                'M055: generated result header differs: '+key)
        kind, _, grade = match.groups()
        label = kind.capitalize()
        style = '**' if kind == 'definition' else '*'
        pattern = (r'<!-- unit '+re.escape(unit)+r' document paper-pilot language en -->\n'
                   + re.escape(style)+re.escape(label)+r' ((?:[0-9]+|[A-Z])\.[0-9]+) '
                   + r'\(([^\n]+)\)'+re.escape(style)+r' · '+re.escape(key)
                   + (r' '+re.escape(grade) if grade else '')
                   + r' <a id="result-[a-z0-9-]+"></a>')
        matches = list(re.finditer(pattern, screen))
        require(len(matches) == 1 and html.unescape(matches[0][2]) == title,
                'M055: recovered result header differs: '+key)
        target = paper_auxiliary.get(key)
        expected_type = 'definition' if kind == 'definition' else 'remark'
        require(target is not None and matches[0][1] == target['default']
                and title == target['title'].replace('~',' ')
                and expected_type == target['zc@type'] and target['page'] and target['anchor'],
                'M055: result number, title or reference kind differs: '+key)
        check_destination('main', key, target['anchor'], int(target['page']),
                          paper_pdf.destination(target['anchor']))


def check_screen_equations(repo, paper_auxiliary, paper_pdf, equations):
    """Compare every keyed screen row with its independent typesetter target."""
    screen = read(repo/'generated/documents/paper-pilot/en.labels.md')
    inclusions = [line.split('\t') for line in
                  read(repo/'generated/documents/inclusions.tsv').splitlines()]
    by_unit = {unit: fragment for _, unit, fragment, role, _ in inclusions
               if role == 'corpus-slot'}
    component = r'(?:0|[1-9][0-9]*)'
    block = (r'((?:<!-- equation(?:-row|-grid-gap)? [^\n]+ -->\n)+)'
             r'\$\$\n[^$]+\n\$\$\n\n([^\n]+)')
    anchor = (r'<a id="(equation-[a-z0-9-]+)"></a> \(((?:'+component+r'|[A-Z])\.'+
              component+r')\)')
    found = []
    for metadata, footer in re.findall(block, screen):
        keys = re.findall(r'<!-- equation ([A-Za-z0-9:_-]+) ([A-Za-z][A-Za-z0-9_:-]*) -->', metadata)
        if not keys:
            continue
        anchors = re.findall(anchor, footer)
        require(metadata.startswith('<!-- equation-row ') and len(keys) == len(anchors)
                and ' '.join(f'<a id="{frag}"></a> ({num})' for frag, num in anchors) == footer,
                'M055: malformed generated equation row')
        found.extend(zip(keys, anchors, strict=True))
    require(len(found) == screen.count('<!-- equation ') == screen.count('<a id="equation-'),
            'M055: malformed generated equation row')
    seen = set()
    for (unit, key), (fragment, number) in found:
        require(key not in seen and equations.get(key, (None, None))[1] == unit
                and unit in by_unit,
                'M055: equation target occurrence differs: '+key)
        seen.add(key)
        source = read(repo/by_unit[unit])
        require(len(re.findall(r'\\(?:label|ftoolabel|eqtag\*?)\{'+re.escape(key)+r'\}', source)) == 1,
                'M055: equation fragment target differs: '+key)
        require(fragment == 'equation-'+re.sub(r'[^a-z0-9]+', '-', key.lower()).strip('-'),
                'M055: equation public fragment differs: '+key)
        target = paper_auxiliary.get(key)
        require(target is not None and number == target['default']
                and target.get('zc@type') == 'equation' and target['anchor'] and target['page'],
                'M055: equation number or kind differs: '+key)
        check_destination('main', key, target['anchor'], int(target['page']),
                          paper_pdf.destination(target['anchor']))
    require(seen == set(equations), 'M055: equation target inventory differs')

def check_corpus_slot_tag_modes(repo, rows, lookup, targets, pdf):
    """Pair each corpus reference with its own captured identity and locator rows."""
    fixture = json.loads((repo / 'tools/paper/fixtures/tag-print-real.json').read_text(
        encoding='utf-8'))
    corpus_by_id = corpus_owners(repo)
    statements = collections.defaultdict(list)
    for path in (repo/'units/statements').glob('*.toml'):
        owner = tomllib.loads(path.read_text(encoding='utf-8'))['unit']
        statements[owner['id']].append(owner)
    for line in (repo / 'generated/documents/inclusions.tsv').read_text(
            encoding='utf-8').splitlines():
        source, unit, fragment, role, marker = line.split('\t')
        if role != 'corpus-slot':
            continue
        body = (repo / fragment).read_text(encoding='utf-8')
        printed = [(bool(star), key) for star, key in re.findall(
            r'\\ftag(\*)?\{([A-Za-z][A-Za-z0-9_:-]*)\}', body)]
        owners = corpus_by_id[unit]
        require(len(owners) == 1, 'M055: Corpus tag owner differs: ' + unit)
        native = []
        for block in owners[0]['blocks']:
            if block['kind'] == 'use' and block['role'] == 'econ':
                matches = statements[block['unit']]
                require(len(matches) == 1, 'M055: Econ tag owner differs: '+unit)
                native.extend((r'\ftag', False, key)
                              for key in re.findall(r'@tag\{([^{}]+)\}', matches[0]['texts']['en']))
            children = ([block] if block['kind'] == 'paragraph' else
                        block['children'] if block['kind'] == 'result' else [])
            leaves = [leaf for child in children
                      for leaf in (child['children'] if child['kind'] == 'granting' else [child])]
            for leaf in leaves:
                for run in leaf.get('runs', []):
                    if run['kind'] == 'paper-tag' and run['command'] == r'\ftag':
                        native.append((run['command'], run['star'], run['key']))
        require(native == [('\\ftag', star, key) for star, key in printed],
                'M055: Corpus tag command sequence differs: ' + unit)
        selected = [row for row in fixture['records']
                    if row['source'] == source + ':' + marker]
        require([(row['command'], row['star'], row['key']) for row in selected] ==
                [('ftag', star, key) for star, key in printed],
                'M055: Corpus tag capture sequence differs: ' + unit)
        by_site = collections.defaultdict(list)
        for row in selected:
            by_site[row['site']].append(row)
        for site, expected in by_site.items():
            evidence = [row for row in rows if row['document'] == 'main' and
                        row['site'] == site and row['kind'] in ('identity', 'locator')]
            cursor = 0
            for occurrence in expected:
                key = occurrence['key']
                require(key in lookup and key in targets and
                        occurrence['spelling'] == lookup[key]['spelling'] and
                        cursor < len(evidence) and evidence[cursor]['kind'] == 'identity' and
                        evidence[cursor]['key'] == key and
                        evidence[cursor]['spelling'] == occurrence['spelling'],
                        'M055: Corpus tag identity association differs: ' + site + ':' + key)
                cursor += 1
                if occurrence['mode'] == 'located':
                    require(cursor < len(evidence) and
                            evidence[cursor]['kind'] == 'locator' and
                            evidence[cursor]['key'] == key,
                            'M055: Corpus tag locator association differs: ' + site + ':' + key)
                    cursor += 1
                target = targets[key]
                require(target['anchor'] == occurrence['target_anchor'] and
                        int(target['page']) == occurrence['target_page'],
                        'M055: Corpus tag target differs: ' + site + ':' + key)
                check_destination('main', key, target['anchor'], int(target['page']),
                                  pdf.destination(target['anchor']))
            require(cursor == len(evidence),
                    'M055: Corpus tag evidence has an extra row: ' + site)


def check_paragraph_tag_modes(repo, rows):
    """Bind converted tags and handle placements to their authored source and shipped mode."""
    statements_by_id = collections.defaultdict(list)
    for path in (repo/'units/statements').glob('*.toml'):
        owner = tomllib.loads(path.read_text(encoding='utf-8'))['unit']
        statements_by_id[owner['id']].append((path, owner))
    for source, unit, fragment, role, prepared_line in prepared_inclusion_lines(repo):
        if role != 'paragraph':
            continue
        body = (repo/fragment).read_bytes()
        tags = [key.decode('ascii') for key in re.findall(rb'\\ftag\{([^{}]+)\}', body)]
        handles = [key.decode('ascii') for key in re.findall(rb'\\handle\{([^{}]+)\}', body)]
        if not tags and not handles:
            continue
        owners = statements_by_id[unit]
        require(len(owners) == 1, 'M055: Paragraph tag owner differs: '+unit)
        owner = owners[0][1]
        authored = owner['texts']['en']
        targets = owner.get('documentary-targets', {})
        selectors = re.findall(r'@handle\{([^{}]+)\}', authored)
        require(all(selector in targets for selector in selectors)
                and handles == [targets[selector] for selector in selectors],
                'M055: Paragraph handle command sequence differs: '+unit)
        require(tags == re.findall(r'@tag\{([^{}]+)\}', authored),
                'M055: Paragraph tag command sequence differs: '+unit)
        site = source.removeprefix('documents/paper/')
        interval = {prepared_line, prepared_line+1}
        def at_marker(item):
            prefix, sep, line = item['site'].rpartition(':')
            return sep and prefix == site and line.isdecimal() and int(line) in interval
        for index,key in enumerate(tags):
            identities = [item for item in rows if item['document'] == 'main' and item['kind'] == 'identity'
                          and item['key'] == key and at_marker(item)]
            locators = [item for item in rows if item['document'] == 'main' and item['kind'] == 'locator'
                        and item['key'] == key and at_marker(item)]
            require(len(identities) == 1 and len(locators) <= 1,
                    'M055: Paragraph tag shipped association differs: '+unit+':'+key)
            legacy = unit == 'sec:log:andreoni-joint' and key == 'J:occ' and index == 0
            if legacy:
                raw = owners[0][0].read_bytes()
                blob = b'blob '+str(len(raw)).encode()+b'\0'+raw
                require(hashlib.sha1(blob).hexdigest() == 'e0707ffeb20702a77341af79505cc1732997303f',
                        'M055: Located paragraph tag owner changed: '+unit)
            require(len(locators) == int(legacy),
                    'M055: Paragraph tag print mode differs: '+unit+':'+key)


def check_auxiliary_destinations(keys, targets, pdf):
    """Require the destination of each generated auxiliary mint, including unreferenced ones."""
    for key in keys:
        target = targets.get(key)
        require(target is not None, 'M064: unresolved auxiliary target: '+key)
        anchor = target.get('anchor', '')
        check_destination('main', key, anchor, int(target['page']), pdf.destination(anchor))


def check(repo, work):
    lookup = bindings(repo)
    captured = CapturedInputs(repo)
    virtues = {row['key']: row for row in virtue_roster(repo, lookup, captured)}
    result_headers = json.loads(assembly_json(repo))['result_headers']
    equations = equation_target_requests(
        (path.relative_to(repo).as_posix()
         for path in (repo/'units/corpus').glob('*.toml')),
        lambda file: read(repo/file))
    captured.verify()
    native = native_virtue_plan(repo)
    native_seen = collections.Counter()
    shipped_first = collections.Counter()
    paper = work/'paper'
    docs = {job:Pdf(paper/(job+'.pdf')) for job in ('main','main_explainer')}
    fragments = (repo/'generated/documents/inclusions.tsv').read_text(encoding='utf-8').splitlines()
    auxiliary_keys = set()
    for row in fragments:
        fields = row.split('\t')
        require(len(fields) == 5, 'M055: Inclusion row differs')
        body = (repo/fields[2]).read_bytes()
        auxiliary_keys.update(key.decode('ascii') for key in re.findall(rb'\\handle\{([^{}]+)\}', body))
    auxiliary_keys.update(row['key'] for row in result_headers)
    auxiliary_keys.update(equations)
    auxiliary_keys.update(key for key, row in lookup.items()
                          if row.get('corpus-reference') is True)
    aux = {job:auxiliary(paper,job, auxiliary_keys if job == 'main' else ()) for job in docs}
    check_auxiliary_destinations(auxiliary_keys, aux['main'], docs['main'])
    check_companion_mints(aux['main_explainer'], virtues)
    targets = companion_targets(aux['main'], docs['main'])
    write(work/'companion-targets.json',
          json.dumps(dict(schema=1, targets=list(targets.values())), ensure_ascii=False, indent=2)+'\n')
    fixture = json.loads(read(repo/'tools/paper/fixtures/companion-print.json'))
    sites = slot_sites(repo)
    shipped = read(paper/'main_explainer.identities')
    tags = companion_rows(fixture['capture'], shipped, sites)
    require(tags == fixture['tags'] and
            slot_virtues(repo, read(paper/'main.identities'), sites) == fixture['virtues'],
            'M055: slot print fixture differs')
    check_installed_companions(repo, targets, shipped, lookup, tags)
    check_screen_references(repo,aux['main'],docs['main'])
    check_screen_economics(repo,aux['main'],docs['main'])
    check_screen_results(repo,aux['main'],docs['main'],result_headers)
    check_screen_equations(repo, aux['main'], docs['main'], equations)
    rows=[]; issues=[]; observed=collections.Counter()
    known={v['spelling'].casefold() for v in lookup.values()}
    for job,pdf in docs.items():
        for line in read(paper/(job+'.identities')).splitlines():
            fields=[s.strip() for s in line.split('|')]
            require(len(fields)==7, 'M064: malformed ledger row: '+line)
            document,page,kind,key,spelling,status,site=fields
            require(document==job and page.isdecimal() and 1<=int(page)<=pdf.count, 'M064: invalid shipped page: '+line)
            target_job='main' if key.startswith('FTOO-') or (job=='main_explainer' and not key.startswith('x')) else job
            source_key=ledger_binding(lookup, kind, key, spelling, status)
            if kind in ('virtue-first','virtue-later','virtue-companion'):
                check_virtue_context(source_key, kind, job, virtues, key)
                source, line_number, occurrence = virtue_site(site)
                expected = native.get((source,line_number))
                if expected is not None:
                    unit, role, calls = expected
                    check_native_virtue_row(source_key, kind, occurrence, unit, calls, role)
                    native_seen[(source,line_number,occurrence)] += 1
                if kind == 'virtue-first':
                    shipped_first[source_key] += 1
            target=aux[target_job].get(source_key)
            if target:
                anchor=target.get('anchor','')
                target_page=docs[target_job].destination(anchor)
                check_destination(target_job, source_key, anchor, int(target['page']), target_page)
            else:
                require(kind=='index', 'M064: unresolved ledger target: '+key)
                anchor=''; target_page=None
            rows.append(dict(document=job,page=int(page),kind=kind,key=source_key,spelling=spelling,status=status,
                             target_document=target_job,anchor=anchor,counter=target.get('default','') if target else '',
                             target_page=target_page,auxiliary_page=int(target['page']) if target else None,site=site,visibility='page'))
        pages=pdf.pages(); bookmarks=pdf.bookmarks()
        for page,text in enumerate(pages,1):
            for leak in leaks(text):issues.append([job,page,leak])
            for match in re.finditer(r'\b[A-Za-z][A-Za-z0-9_-]*:[A-Za-z0-9_-]+',text):
                spelling=match[0].casefold()
                if spelling not in known:issues.append([job,page,'unbound printed spelling: '+spelling])
                observed[job,page,spelling]+=1
        for bookmark in bookmarks:
            for leak in leaks(bookmark['title']):issues.append([job,'bookmark',leak])
            for match in re.finditer(r'\b[A-Za-z][A-Za-z0-9_-]*:[A-Za-z0-9_-]+',bookmark['title']):
                spelling=match[0]
                candidates=[(key,value) for key,value in lookup.items() if value['spelling'].casefold()==spelling.casefold()]
                require(len(candidates)==1,'M064: ambiguous or missing bookmark binding: '+spelling)
                key,value=candidates[0]; target=aux[job].get(key)
                require(target is not None and bookmark['page'] is not None,'M064: bookmark target missing: '+key)
                target_page=pdf.destination(target['anchor'])
                # A heading can mention an object defined on another page.
                require(pdf.destination(bookmark['anchor'])==bookmark['page'],
                        'M064: bookmark destination differs: '+key)
                require(target_page==int(target['page']), 'M064: bookmark identity target differs: '+key)
                rows.append(dict(document=job,page=bookmark['page'],kind='bookmark',key=key,spelling=value['spelling'],status=value['status'],
                                 target_document=job,anchor=target['anchor'],counter=target['default'],target_page=int(target['page']),auxiliary_page=int(target['page']),
                                 site='outline:'+bookmark['anchor'],visibility='outline'))
        write(work/(job+'-text.json'),json.dumps(pages,ensure_ascii=False,indent=2)+'\n')
        write(work/(job+'-bookmarks.json'),json.dumps(bookmarks,ensure_ascii=False,indent=2)+'\n')
    check_virtue_inventory(native, native_seen, shipped_first, virtues, aux['main'])
    write(work/'identity-ledger.json',json.dumps(rows,ensure_ascii=False,indent=2)+'\n')
    check_paragraph_tag_modes(repo, rows)
    check_corpus_slot_tag_modes(repo, rows, lookup, aux['main'], docs['main'])
    emitted=collections.Counter((r['document'],r['page'],r['spelling'].casefold()) for r in rows if r['spelling'] and r['visibility']=='page')
    coverage=occurrence_differences(observed,emitted)
    write(work/'identity-coverage.json',json.dumps(coverage,indent=2)+'\n')
    for row in coverage:
        issues.append([row['document'],row['page'],'occurrence count differs: '+row['spelling']])
    write(work/'identity-leaks.json',json.dumps(issues,indent=2)+'\n')
    require(not issues, 'M064: rendered identity leak: '+str(issues[:10]))
    sheet=[]
    for key,row in lookup.items():
        if row['status'] in ('paper','admitted'):continue
        sites=[dict(document=r['document'],page=r['page'],site=r['site'],kind=r['kind']) for r in rows if r['key']==key]
        require(sites,'M064: candidate has no shipped occurrence: '+key)
        target=aux['main_explainer' if key.startswith('x') else 'main'].get(key,{})
        sheet.append(dict(row,printed_where=sites,auxiliary_title=target.get('title','')))
    write(work/'identity-proposals.json',json.dumps(sheet,ensure_ascii=False,indent=2)+'\n')
    print('Shipped identities and locators:',len(rows),'proposal rows:',len(sheet))


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('repository',type=pathlib.Path); p.add_argument('work',type=pathlib.Path)
    a=p.parse_args()
    with timed('identity-ledger'):check(a.repository,a.work)
