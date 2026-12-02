"""Build chain14 blind.json and named-in-print.json from marker-raw.md, by program only."""
import json, re, sys
d = sys.argv[1]
raw = open(f'{d}/marker-raw.md', encoding='utf-8').read().split('\n---\n\n', 1)[1]
ids = [s['id'] for s in json.load(open(f'{d}/statements.json', encoding='utf-8'))]
blocks = re.split(r'^### (c14-\d\d)\n', raw.split('\n## Triangles\n')[0], flags=re.M)[1:]
stmts = []
for sid, body in zip(blocks[0::2], blocks[1::2]):
    f = {}
    for line in body.strip().split('\n'):
        if not line.strip():
            continue
        m = re.fullmatch(r'- ([a-z0-9 ]+): (.*)', line)
        assert m, (sid, line)
        f[m.group(1)] = m.group(2)
    corr = f['correct']
    assert corr in ('yes',) or corr.startswith('no'), corr
    q = [f[f'quantity {i}'].split(' — ', 1) for i in (1, 2)]
    cl = [f[f'class {i}'] for i in (1, 2)]
    assert all(c in ('mass', 'separation', 'energy', 'other') for c in cl), (sid, cl)
    assert f['direction'] in ('direct', 'inverse'), sid
    kind_word, kind_reason = f['kind'].split(' — ', 1)
    rk = {'definition': 'definition', 'law of nature': 'law'}[kind_word]
    stmts.append({
        'id': sid,
        'relationship': True,
        'correct': corr,
        'quantities': [{'name': n, 'sense': s, 'class': c} for (n, s), c in zip(q, cl)],
        'kind': f['direction'],
        'two_more_or_less': True,
        'held_fixed': f['held fixed'],
        'relation': f['relation'],
        'relation_kind': rk,
        'relation_kind_reason': kind_reason,
        'reference': f['reference'],
    })
assert [s['id'] for s in stmts] == ids, 'marker blocks must match statements in order'
tri_sec = raw.split('\n## Triangles\n', 1)[1].split('\n## Chains\n', 1)[0]
triangles = []
for line in tri_sec.strip().split('\n'):
    m = re.fullmatch(r'- (c14-\d\d), (c14-\d\d), (c14-\d\d) — (.*)', line)
    assert m, line
    triangles.append({'statements': [m.group(1), m.group(2), m.group(3)], 'relation': m.group(4)})
ch_sec = raw.split('\n## Chains\n', 1)[1].split('\n## Notes\n', 1)[0]
links = []
for line in ch_sec.strip().split('\n'):
    m = re.fullmatch(r'- A=(c14-\d\d), B=(c14-\d\d), C=(c14-\d\d) — shared: (.*?) — why: (.*)', line)
    assert m, line
    links.append({'kind': 'chain', 'a': m.group(1), 'b': m.group(2), 'c': m.group(3),
                  'shared': m.group(4), 'why': m.group(5)})
notes = raw.split('\n## Notes\n', 1)[1].strip()
withdrawn = [{'id': s['id'], 'reason': 'marker: ' + s['correct']} for s in stmts if s['correct'] != 'yes']
blind = {
    'note': 'Built by program (build_blind.py, round 14) from marker-raw.md, the reply of a blind physics marker who had '
            'neither the book nor the rule. Field values are the marker\'s words, split by field; nothing is reworded. '
            'The marker\'s closing notes are kept verbatim in marker_notes.',
    'marker_notes': notes,
    'statements': stmts,
    'triangles': triangles,
    'links': links,
    'withdrawn': withdrawn,
}
open(f'{d}/blind.json', 'w', encoding='utf-8').write(json.dumps(blind, indent=1, ensure_ascii=False) + '\n')
# named in print: the relation's final equation is a form of F = m a or m = rho V.
forms = {'F = ma', 'a = F/m', 'm = F/a', 'ρ = m/V', 'm = ρV', 'V = m/ρ'}
def final_equation(rel):
    tail = rel.split(', so ')[-1] if ', so ' in rel else rel.split(' — ')[-1]
    return tail.strip()
named = [s['id'] for s in stmts if final_equation(s['relation']) in forms]
out = {
    'note': 'Ids whose relation in blind.json is a reading of mass = density x volume or force = mass x acceleration '
            '(Book 1 p. 20, named in print). Selected by program: the final equation of the marker\'s relation field '
            '(after the last ", so " when the marker combined relations, else after the last " — ") is one of: '
            + ', '.join(sorted(forms)) + '. A statement whose relation combines one of these with another relation '
            'into a different equation is not a reading of either alone and is not listed.',
    'ids': named,
}
open(f'{d}/named-in-print.json', 'w', encoding='utf-8').write(json.dumps(out, indent=1, ensure_ascii=False) + '\n')
print('statements', len(stmts), 'triangles', len(triangles), 'chains', len(links), 'withdrawn', len(withdrawn))
print('named', named)
for s in stmts: print(s['id'], final_equation(s['relation']), '|', s['relation_kind'], [q['class'] for q in s['quantities']])
