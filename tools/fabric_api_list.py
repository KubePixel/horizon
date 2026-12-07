#!/usr/bin/env python3
"""List Fabric API's public surface that Horizon measures itself against (issue #6, step 1).

    python tools/fabric_api_list.py [--version 0.169.0+26.3] [--cache DIR] [--out docs/fabric-api-list.md]

Downloads Fabric API's bundle jar into the cache (default E:/Horizon/fabric-api, never committed), checks it
against Maven's SHA-1, unpacks its module jars and reads their `net.fabricmc.fabric.api` classes with `javap`
(signatures only; Fabric API is Apache-2.0). Writes into the cache:
- api.json: per module, its version, lifecycle and environment, events (`public static final Event<T>` fields),
  interfaces injected into Minecraft classes (`loom:injected_interfaces`) and public API types with methods;
and the committed summary `--out` (names and counts only).
"""
import argparse, hashlib, io, json, os, re, subprocess, urllib.request, zipfile

ap = argparse.ArgumentParser()
ap.add_argument('--version', default='0.169.0+26.3')
ap.add_argument('--cache', default='E:/Horizon/fabric-api')
ap.add_argument('--out', default=os.path.join(os.path.dirname(__file__), '..', 'docs', 'fabric-api-list.md'))
args = ap.parse_args()
os.makedirs(args.cache, exist_ok=True)
base = f'https://maven.fabricmc.net/net/fabricmc/fabric-api/fabric-api/{args.version}/fabric-api-{args.version}.jar'
jar = os.path.join(args.cache, f'fabric-api-{args.version}.jar')
if not os.path.exists(jar):
    urllib.request.urlretrieve(base, jar)
want = urllib.request.urlopen(base + '.sha1').read().decode().split()[0]
got = hashlib.sha1(open(jar, 'rb').read()).hexdigest()
assert got == want, f'{jar}: SHA-1 {got}, Maven says {want}'

mod_dir = os.path.join(args.cache, 'modules')
os.makedirs(mod_dir, exist_ok=True)
bundle = zipfile.ZipFile(jar)
modules = {}
for name in bundle.namelist():
    if not (name.startswith('META-INF/jars/') and name.endswith('.jar')):
        continue
    path = os.path.join(mod_dir, os.path.basename(name))
    if not os.path.exists(path):
        open(path, 'wb').write(bundle.read(name))
    z = zipfile.ZipFile(path)
    meta = json.loads(z.read('fabric.mod.json'))
    custom = meta.get('custom', {})
    classes = [n[:-6].replace('/', '.') for n in z.namelist()
               if n.endswith('.class') and n.startswith('net/fabricmc/fabric/api/')]
    # Interfaces injected into Minecraft classes, and widened members: the module's class tweaker
    # (`accessWidener` in fabric.mod.json; `[transitive-]inject-interface <class> <interface>` lines).
    injected, widened = {}, 0
    tweaker = meta.get('accessWidener')
    if tweaker:
        for line in z.read(tweaker).decode().splitlines()[1:]:
            words = line.split()
            if not words or words[0].startswith('#'):
                continue
            if words[0].endswith('inject-interface') and len(words) >= 3:
                injected.setdefault(words[1], []).append(words[2])
            else:
                widened += 1
    modules[meta['id']] = {
        'jar': path, 'version': meta['version'], 'environment': meta.get('environment', '*'),
        'lifecycle': custom.get('fabric-api:module-lifecycle', ''),
        'injected': injected, 'widened': widened, 'classes': classes,
    }

head = re.compile(r'^((?:public |protected |abstract |final |static |sealed |non-sealed )*)'
                  r'(class|interface|enum|record|@interface) ([\w.$]+)')
event_field = re.compile(r'public static final net\.fabricmc\.fabric\.api\.event\.Event<([\w.$]+)(?:<.*>)?> (\w+);')
for mid, m in modules.items():
    text = ''
    for i in range(0, len(m['classes']), 300):
        text += subprocess.run(['javap', '-public', '-cp', m['jar'], *m['classes'][i:i + 300]],
                               capture_output=True, text=True, errors='replace').stdout
    types, events, cur = {}, [], None
    for line in text.splitlines():
        h = head.match(line)
        if h:
            cur = h.group(3)
            types[cur] = {'kind': h.group(2), 'methods': []}
            continue
        if line.startswith('}'):
            cur = None
            continue
        e = event_field.search(line)
        if e and cur:
            events.append({'owner': cur, 'name': e.group(2), 'callback': e.group(1)})
        elif cur and '(' in line:
            types[cur]['methods'].append(line.strip())
    m['types'], m['events'] = types, events
    del m['classes']

json.dump(modules, open(os.path.join(args.cache, 'api.json'), 'w'), indent=1)

def short(n):
    return re.sub(r'^([a-z0-9_]+\.)+', '', n).replace('$', '.')

def client(n):
    return '.client.' in n

rows, ev_rows, inj_rows = [], [], []
for mid in sorted(modules):
    m = modules[mid]
    t = m['types']
    rows.append(f"| `{mid}` | {m['version'].split('+')[0]} | {m['lifecycle'] or '-'} | {m['environment']} | "
                f"{len(m['events'])} | {sum(1 for v in t.values() if v['kind'] == 'interface')} | {len(t)} | "
                f"{sum(len(v) for v in m['injected'].values())} | {m['widened']} |")
    for e in m['events']:
        ev_rows.append(f"| `{mid}` | `{short(e['owner'])}.{e['name']}` | `{short(e['callback'])}` | "
                       f"{'client' if client(e['owner']) else 'common'} |")
    for target, ifaces in sorted(m['injected'].items()):
        for i in ifaces:
            iface = re.sub(r'<.*', '', i).replace('/', '.')
            n = next((len(mm['types'][iface]['methods']) for mm in modules.values() if iface in mm['types']), 0)
            inj_rows.append(f"| `{mid}` | `{short(target.replace('/', '.'))}` | `{short(iface)}` | {n} |")

total_events = sum(len(m['events']) for m in modules.values())
total_types = sum(len(m['types']) for m in modules.values())
with open(args.out, 'w', encoding='utf-8', newline='\n') as f:
    f.write(f"""# Fabric API {args.version}: the public surface

Generated by `python tools/fabric_api_list.py --version {args.version}` from Fabric API's module jars
(Apache-2.0; names and counts only). The measure Horizon's Fabric parity is checked against (issue #6):
{len(modules)} modules, {total_events} events (`Event<T>` fields), {len(inj_rows)} interfaces injected into
Minecraft classes, {total_types} public API types, {sum(m['widened'] for m in modules.values())} widened vanilla members
(class tweaker access lines: the Fabric side of the access tables in #4).

## Modules
| module | version | lifecycle | environment | events | interfaces | public types | injected | widened |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
""")
    f.write('\n'.join(rows) + '\n')
    f.write("""
## Events
An event is a `public static final Event<Callback>` field; mods register a callback with `register`.

| module | event | callback | side |
| --- | --- | --- | --- |
""")
    f.write('\n'.join(ev_rows) + '\n')
    f.write("""
## Interfaces injected into Minecraft classes
Fabric API adds these interfaces to vanilla classes (its class tweakers' `inject-interface` lines); mods call their methods
on vanilla objects, the way NeoForge mods call `I*Extension` methods.

| module | Minecraft class | interface | methods |
| --- | --- | --- | ---: |
""")
    f.write('\n'.join(inj_rows) + '\n')
print(f'{len(modules)} modules, {total_events} events, {len(inj_rows)} injected interfaces, {total_types} types -> {args.out}')
