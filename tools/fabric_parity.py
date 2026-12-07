#!/usr/bin/env python3
"""Fabric API parity (issue #6, step 2): which Horizon route answers each Fabric API event.

    python tools/fabric_parity.py [--api E:/Horizon/fabric-api/api.json] [--label] [--check]

Sources: `docs/fabric-map.tsv` (one row per Fabric event: status, route, note; written by hand) and the
`fabric = ...` labels on the hooks (`crates/horizon-mod-vocab/src/hooks/*.rs`). A map route `hook:<name>`
names a hook; `--label` adds the Fabric name to that hook's `fabric` label so the hook catalog carries it.
Writes `docs/fabric-parity.md` with the per-module counts, weighted by `docs/fabric-usage.md` (mods using
each event). `--check` fails when an event of the API list has no map row, a row names an unknown hook or
event, or a hook label is missing (run `--label`). `docs/fabric-injected-map.tsv` maps the interfaces Fabric
API injects into vanilla classes the same way, one row per interface. `tools/fabric_api_list.py` writes the API list.
"""
import argparse, collections, glob, json, os, re, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
HOOKS = os.path.join(ROOT, 'crates', 'horizon-mod-vocab', 'src', 'hooks')
MAP = os.path.join(ROOT, 'docs', 'fabric-map.tsv')
INJECTED = os.path.join(ROOT, 'docs', 'fabric-injected-map.tsv')
STATUSES = ('covered', 'partial', 'gap', 'n/a')


def hook_attrs():
    """Every `#[hook(...)]` with the name of the `fn` after it: (file, start, end, name, attr text)."""
    out = []
    for f in sorted(glob.glob(os.path.join(HOOKS, '*.rs'))):
        if f.endswith('mod.rs'):
            continue
        s = open(f, encoding='utf-8').read()
        for m in re.finditer(r'#\[hook\(', s):
            depth, i = 1, m.end()
            while depth:
                depth += {'(': 1, ')': -1}.get(s[i], 0)
                i += 1
            fn = re.compile(r'\bfn\s+(\w+)').search(s, i)
            out.append((f, m.start(), i, fn.group(1), s[m.start():i]))
    return out


def labels(attr):
    m = re.search(r'fabric\s*=\s*(\[[^\]]*\]|"[^"]*")', attr)
    return re.findall(r'"([^"]+)"', m.group(1)) if m else []


def with_label(attr, name):
    names = labels(attr)
    if name in names:
        return attr
    names.append(name)
    value = f'"{names[0]}"' if len(names) == 1 else '[' + ', '.join(f'"{n}"' for n in names) + ']'
    if re.search(r'fabric\s*=', attr):
        return re.sub(r'fabric\s*=\s*(\[[^\]]*\]|"[^"]*")', lambda _: f'fabric = {value}', attr, count=1)
    # Before the closing `)`, keeping the attribute's own layout (one line or one key per line).
    body = attr[:-1].rstrip()
    if '\n' in body:
        indent = re.search(r'\n(\s+)\w+\s*=', body).group(1)
        return body.rstrip(',') + f',\n{indent}fabric = {value},\n' + indent[:-4] + ')'
    return body + f', fabric = {value})'


def read_map(path, problems):
    """A hand-written map: name -> [status, route, note]; bad rows go to `problems`."""
    rows = {}
    for n, line in enumerate(open(path, encoding='utf-8').read().splitlines()[1:], 2):
        if not line.strip() or line.startswith('#'):
            continue
        cols = line.split('\t')
        cols += [''] * (4 - len(cols))  # the note may be left off
        if len(cols) != 4 or cols[1] not in STATUSES:
            problems.append(f'{os.path.basename(path)}:{n}: want name<TAB>status<TAB>route<TAB>note, status one of {STATUSES}')
            continue
        rows[cols[0]] = cols[1:]
    return rows


def injected_uses():
    """Mods calling each injected interface's methods, summed per interface."""
    path = os.path.join(ROOT, 'docs', 'fabric-usage.md')
    used = collections.Counter()
    if os.path.exists(path):
        for m in re.finditer(r'^\| `([\w.]+)\.(\w+)` \| (\d+) \|$', open(path, encoding='utf-8').read(), re.M):
            used[m.group(1)] += int(m.group(3))
    return used


def usage():
    path = os.path.join(ROOT, 'docs', 'fabric-usage.md')
    used = {}
    if os.path.exists(path):
        for m in re.finditer(r'^\| `([\w.]+)` \| `[\w-]*` \| (\d+) \|$', open(path, encoding='utf-8').read(), re.M):
            used[m.group(1)] = int(m.group(2))
    return used


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--api', default='E:/Horizon/fabric-api/api.json')
    ap.add_argument('--label', action='store_true')
    ap.add_argument('--check', action='store_true')
    args = ap.parse_args()
    api = json.load(open(args.api))
    events = {}
    for mid, m in api.items():
        for e in m['events']:
            name = f"{e['owner'].rsplit('.', 1)[-1].replace('$', '.')}.{e['name']}"
            events[name] = (mid, 'client' if '.client.' in e['owner'] else 'common')
    problems = []
    rows = read_map(MAP, problems)
    for event in rows:
        if event not in events:
            problems.append(f'fabric-map.tsv: {event} is not a Fabric API event')
    attrs = hook_attrs()
    by_name = {a[3]: a for a in attrs}
    # Injected interfaces: short name -> (module, vanilla classes it is injected into).
    interfaces = {}
    for mid, m in api.items():
        for target, ifaces in m['injected'].items():
            for i in ifaces:
                short = i.split('<')[0].replace('/', '.').rsplit('.', 1)[-1].replace('$', '.')
                interfaces.setdefault(short, (mid, []))[1].append(target.rsplit('/', 1)[-1].replace('$', '.'))
    injected = read_map(INJECTED, problems)
    for name, (status, route, _) in injected.items():
        if name not in interfaces:
            problems.append(f'fabric-injected-map.tsv: {name} is not an injected interface')
        for h in re.findall(r'hook:(\w+)', route):
            if h not in by_name:
                problems.append(f'{name}: no hook named {h}')
    for name in interfaces:
        if name not in injected:
            problems.append(f'{name}: no row in fabric-injected-map.tsv')
    wanted = collections.defaultdict(list)
    for event, (status, route, _) in rows.items():
        for h in re.findall(r'hook:(\w+)', route):
            if h not in by_name:
                problems.append(f'{event}: no hook named {h}')
            elif status in ('covered', 'partial'):
                wanted[h].append(event)
    labelled = collections.defaultdict(list)
    for a in attrs:
        for l in labels(a[4]):
            labelled[l].append(a[3])
    if args.label:
        edits = collections.defaultdict(list)
        for h, evs in wanted.items():
            f, start, end, _, attr = by_name[h]
            new = attr
            for e in evs:
                new = with_label(new, e)
            if new != attr:
                edits[f].append((start, end, new))
        for f, spans in edits.items():
            s = open(f, encoding='utf-8').read()
            for start, end, new in sorted(spans, reverse=True):
                s = s[:start] + new + s[end:]
            open(f, 'w', encoding='utf-8', newline='').write(s)
        print(f'labelled {sum(len(v) for v in edits.values())} hooks in {len(edits)} files')
        attrs = hook_attrs()
    else:
        for h, evs in wanted.items():
            missing = [e for e in evs if e not in labels(by_name[h][4])]
            if missing:
                problems.append(f'hook {h} lacks fabric label {missing} (run with --label)')
    for event in events:
        if event not in rows and not labelled.get(event):
            problems.append(f'{event}: no row in fabric-map.tsv')
    for l, hs in labelled.items():
        if l not in events:
            problems.append(f'hooks {hs} carry fabric = "{l}", which is not a Fabric API event')

    used = usage()
    per_module = collections.defaultdict(collections.Counter)
    weighted = collections.Counter()
    table = []
    for event in sorted(events, key=lambda e: (events[e][0], e)):
        mid, side = events[event]
        status, route, note = rows.get(event, ('covered' if labelled.get(event) else 'gap',
                                                ', '.join(f'hook:{h}' for h in labelled.get(event, [])), ''))
        per_module[mid][status] += 1
        weighted[status] += used.get(event, 0)
        route = re.sub(r'hook:(\w+)', r'`\1`', route) or '-'
        table.append(f'| `{event}` | {side} | {used.get(event, 0)} | **{status}** | {route} | {note} |')
    counts = collections.Counter()
    for c in per_module.values():
        counts.update(c)
    total_use = sum(weighted.values()) or 1
    with open(os.path.join(ROOT, 'docs', 'fabric-parity.md'), 'w', encoding='utf-8', newline='\n') as o:
        o.write(f"""# Fabric API parity: events

Generated by `python tools/fabric_parity.py` from [`fabric-map.tsv`](fabric-map.tsv) and the hooks' `fabric` labels;
the Fabric side is [`fabric-api-list.md`](fabric-api-list.md), the use counts [`fabric-usage.md`](fabric-usage.md)
(mods of the 150-mod Modrinth sample reading the event). Tracker: KubePixel/kuberizon#6.

**Covered** means a Horizon route gives a mod the same moment and the same power (cancel, modify, answer),
possibly through a different shape (a hook with an enum phase, a registrar call, data files). **Partial** names
what is missing. **Gap** has no route yet. **n/a** is Fabric machinery a Horizon mod does not need.

| | covered | partial | gap | n/a | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| events | {counts['covered']} | {counts['partial']} | {counts['gap']} | {counts['n/a']} | {sum(counts.values())} |
| uses in the sample | {weighted['covered']} ({100 * weighted['covered'] // total_use}%) | {weighted['partial']} | {weighted['gap']} | {weighted['n/a']} | {sum(weighted.values())} |

## By module
| module | covered | partial | gap | n/a |
| --- | ---: | ---: | ---: | ---: |
""")
        for mid in sorted(per_module):
            c = per_module[mid]
            o.write(f"| `{mid}` | {c['covered']} | {c['partial']} | {c['gap']} | {c['n/a']} |\n")
        o.write('\n## Events\n| event | side | mods | status | Horizon route | note |\n| --- | --- | ---: | --- | --- | --- |\n')
        o.write('\n'.join(table) + '\n')
        uses = injected_uses()
        icount, iweighted, itable = collections.Counter(), collections.Counter(), []
        for name in sorted(interfaces, key=lambda n: (interfaces[n][0], n)):
            mid, targets = interfaces[name]
            status, route, note = injected.get(name, ('gap', '', ''))
            icount[status] += 1
            iweighted[status] += uses.get(name, 0)
            route = re.sub(r'hook:(\w+)', r'`\1`', route) or '-'
            classes = ', '.join(f'`{t}`' for t in sorted(set(targets)))
            itable.append(f'| `{name}` | `{mid}` | {classes} | {uses.get(name, 0)} | **{status}** | {route} | {note} |')
        o.write(f"""
## Injected interfaces
Fabric API adds these interfaces to vanilla classes; mods call their methods on vanilla objects. The map is
[`fabric-injected-map.tsv`](fabric-injected-map.tsv); `calls` sums the sample's mods calling each method.

| | covered | partial | gap | n/a | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| interfaces | {icount['covered']} | {icount['partial']} | {icount['gap']} | {icount['n/a']} | {sum(icount.values())} |
| calls in the sample | {iweighted['covered']} | {iweighted['partial']} | {iweighted['gap']} | {iweighted['n/a']} | {sum(iweighted.values())} |

| interface | module | vanilla classes | calls | status | Horizon route | note |
| --- | --- | --- | ---: | --- | --- | --- |
""")
        o.write('\n'.join(itable) + '\n')
    print(f"injected interfaces: {dict(icount)}; weighted by calls: {dict(iweighted)}")
    print(f"events: {dict(counts)}; weighted by use: {dict(weighted)}")
    if problems:
        print('\n'.join(problems), file=sys.stderr)
        if args.check:
            sys.exit(1)


if __name__ == '__main__':
    main()
