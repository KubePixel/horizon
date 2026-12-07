#!/usr/bin/env python3
"""Measure which parts of Fabric API real mods use (issue #6, step 2 input).

    python tools/fabric_usage.py fetch [--count 150] [--game 26.3] [--mods DIR]
    python tools/fabric_usage.py measure [--mods DIR] [--api E:/Horizon/fabric-api/api.json] [--out docs/fabric-usage.md]

`fetch` downloads the most-downloaded Fabric mods for the game version from Modrinth (their primary file,
checked against Modrinth's SHA-512) into `--mods` (default E:/Horizon/fabric-mods, never committed).
`measure` reads every mod's class files (and its jar-in-jar libraries that are not Fabric API modules) and
counts, per mod, the Fabric API events it reads (`getstatic` of an `Event` field), the Fabric API types it
references and the injected-interface methods it calls; `tools/fabric_api_list.py` must have written `--api`.
Only names and counts are written; no mod code is read beyond the class files' constant pools.
"""
import argparse, collections, hashlib, io, json, os, struct, sys, urllib.parse, urllib.request, zipfile

UA = {'User-Agent': 'kuberizon-fabric-measure/1.0'}


def get_json(url):
    return json.load(urllib.request.urlopen(urllib.request.Request(url, headers=UA)))


def fetch(args):
    os.makedirs(args.mods, exist_ok=True)
    facets = json.dumps([['categories:fabric'], [f'versions:{args.game}'], ['project_type:mod']])
    hits = []
    while len(hits) < args.count + 1:
        q = urllib.parse.urlencode({'facets': facets, 'index': 'downloads', 'limit': 100, 'offset': len(hits)})
        page = get_json(f'https://api.modrinth.com/v2/search?{q}')['hits']
        if not page:
            break
        hits += page
    got = 0
    for h in hits:
        if h['slug'] == 'fabric-api' or got >= args.count:
            continue
        q = urllib.parse.urlencode({'loaders': '["fabric"]', 'game_versions': json.dumps([args.game])})
        versions = get_json(f"https://api.modrinth.com/v2/project/{h['project_id']}/version?{q}")
        if not versions:
            continue
        file = next((f for f in versions[0]['files'] if f['primary']), versions[0]['files'][0])
        path = os.path.join(args.mods, f"{h['slug']}.jar")
        if not os.path.exists(path):
            data = urllib.request.urlopen(urllib.request.Request(file['url'], headers=UA)).read()
            if hashlib.sha512(data).hexdigest() != file['hashes']['sha512']:
                print(f"{h['slug']}: SHA-512 mismatch, skipped", file=sys.stderr)
                continue
            open(path, 'wb').write(data)
        got += 1
    print(f'{got} mods in {args.mods}')


def refs(data):
    """(classes, fieldrefs, methodrefs) of a class file's constant pool."""
    if data[:4] != b'\xca\xfe\xba\xbe':
        return set(), set(), set()
    n = struct.unpack('>H', data[8:10])[0]
    pool, i, k = [None] * n, 10, 1
    while k < n:
        tag = data[i]
        if tag == 1:
            ln = struct.unpack('>H', data[i + 1:i + 3])[0]
            pool[k] = ('u', data[i + 3:i + 3 + ln].decode('utf-8', 'replace'))
            i += 3 + ln
        elif tag in (3, 4):
            i += 5
        elif tag in (5, 6):
            i += 9
            k += 1
        elif tag in (7, 8, 16, 19, 20):
            pool[k] = ('c' if tag == 7 else 'x', struct.unpack('>H', data[i + 1:i + 3])[0])
            i += 3
        elif tag in (9, 10, 11, 12, 17, 18):
            a, b = struct.unpack('>HH', data[i + 1:i + 5])
            pool[k] = ({9: 'f', 10: 'm', 11: 'm', 12: 'n'}.get(tag, 'x'), a, b)
            i += 5
        elif tag == 15:
            i += 4
        else:
            return set(), set(), set()
        k += 1
    u = lambda j: pool[j][1] if pool[j] and pool[j][0] == 'u' else ''
    cls = lambda j: u(pool[j][1]) if pool[j] and pool[j][0] == 'c' else ''
    classes, fields, methods = set(), set(), set()
    for e in pool:
        if not e:
            continue
        if e[0] == 'c':
            classes.add(u(e[1]))
        elif e[0] in ('f', 'm') and pool[e[2]] and pool[e[2]][0] == 'n':
            nt = pool[e[2]]
            (fields if e[0] == 'f' else methods).add((cls(e[1]), u(nt[1]), u(nt[2])))
    return classes, fields, methods


def class_files(z, depth=0):
    for name in z.namelist():
        if name.endswith('.class'):
            yield z.read(name)
        elif depth < 2 and name.startswith('META-INF/jars/') and name.endswith('.jar'):
            inner = zipfile.ZipFile(io.BytesIO(z.read(name)))
            try:
                meta = json.loads(inner.read('fabric.mod.json'))
            except (KeyError, ValueError):
                meta = {}
            if not str(meta.get('id', '')).startswith('fabric-'):
                yield from class_files(inner, depth + 1)


def measure(args):
    api = json.load(open(args.api))
    module_of, events, injected = {}, {}, {}
    for mid, m in api.items():
        for t in m['types']:
            module_of[t.replace('.', '/')] = mid
        for e in m['events']:
            events[(e['owner'].replace('.', '/'), e['name'])] = mid
        for target, ifaces in m['injected'].items():
            for i in ifaces:
                iface = i.split('<')[0].replace('/', '.')
                names = {l.split('(')[0].split()[-1] for mm in api.values() if iface in mm['types']
                         for l in mm['types'][iface]['methods']}
                for n in names:
                    injected.setdefault((target, n), f"{iface.rsplit('.', 1)[-1].replace('$', '.')}.{n}")
    mods = sorted(f for f in os.listdir(args.mods) if f.endswith('.jar'))
    use_event, use_module, use_type, use_inj = (collections.Counter() for _ in range(4))
    per_mod, mixins = {}, {}
    for f in mods:
        z = zipfile.ZipFile(os.path.join(args.mods, f))
        try:
            meta = json.loads(z.read('fabric.mod.json'))
        except (KeyError, ValueError):
            meta = {}
        mixins[f] = len(meta.get('mixins', []))
        ev, mo, ty, inj = set(), set(), set(), set()
        for data in class_files(z):
            classes, fields, methods = refs(data)
            for c in classes:
                if c in module_of:
                    ty.add(c)
                    mo.add(module_of[c])
            for owner, name, desc in fields:
                if desc == 'Lnet/fabricmc/fabric/api/event/Event;' and (owner, name) in events:
                    ev.add(f"{owner.rsplit('/', 1)[-1].replace('$', '.')}.{name}")
            for owner, name, desc in methods:
                if (owner, name) in injected:
                    inj.add(injected[(owner, name)])
        per_mod[f] = (len(ev), len(mo))
        use_event.update(ev)
        use_module.update(mo)
        use_type.update(ty)
        use_inj.update(inj)
    total_events = sum(len(m['events']) for m in api.values())
    with open(args.out, 'w', encoding='utf-8', newline='\n') as o:
        o.write(f"""# Fabric API use in the {len(mods)} most-downloaded Fabric mods

Generated by `python tools/fabric_usage.py measure` over the Modrinth sample `fabric_usage.py fetch` downloads
(most-downloaded Fabric mods for the game version, Fabric API itself left out). Counts are mods, from the class
files' constant pools (jar-in-jar libraries included, Fabric API modules not). The order to answer Fabric API in
(issue #6): {len(use_event)} of {total_events} events, {len(use_module)} of {len(api)} modules and
{len(use_inj)} injected-interface methods are used by at least one mod.

## Modules by mods using them
| module | mods |
| --- | ---: |
""")
        o.write(''.join(f'| `{m}` | {n} |\n' for m, n in use_module.most_common()))
        unused = sorted(set(api) - set(use_module))
        o.write(f"\nUnused by the sample: {', '.join(f'`{m}`' for m in unused) or 'none'}.\n")
        o.write('\n## Events by mods using them\n| event | module | mods |\n| --- | --- | ---: |\n')
        name_mod = {f"{k[0].rsplit('/', 1)[-1].replace('$', '.')}.{k[1]}": v for k, v in events.items()}
        o.write(''.join(f'| `{e}` | `{name_mod.get(e, "")}` | {n} |\n' for e, n in use_event.most_common()))
        o.write('\n## Injected-interface methods called\n| method | mods |\n| --- | ---: |\n')
        o.write(''.join(f'| `{e}` | {n} |\n' for e, n in use_inj.most_common()))
        o.write('\n## Fabric API types referenced by 10 or more mods\n| type | mods |\n| --- | ---: |\n')
        o.write(''.join(f"| `{t.rsplit('/', 1)[-1].replace('$', '.')}` | {n} |\n" for t, n in use_type.most_common() if n >= 10))
        no_api = [f[:-4] for f, (e, m) in per_mod.items() if m == 0]
        o.write(f"\n## Mods\n{len(mods)} mods; {len(no_api)} reference no Fabric API type (Mixin-only or loader-only): "
                f"{', '.join(no_api)}.\nMods with Mixin configs: {sum(1 for v in mixins.values() if v)} of {len(mods)}.\n")
    print(f'{len(mods)} mods: {len(use_event)}/{total_events} events, {len(use_module)}/{len(api)} modules used -> {args.out}')


ap = argparse.ArgumentParser()
ap.add_argument('command', choices=['fetch', 'measure'])
ap.add_argument('--count', type=int, default=150)
ap.add_argument('--game', default='26.3')
ap.add_argument('--mods', default='E:/Horizon/fabric-mods')
ap.add_argument('--api', default='E:/Horizon/fabric-api/api.json')
ap.add_argument('--out', default=os.path.join(os.path.dirname(__file__), '..', 'docs', 'fabric-usage.md'))
args = ap.parse_args()
fetch(args) if args.command == 'fetch' else measure(args)
