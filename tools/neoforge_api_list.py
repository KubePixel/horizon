#!/usr/bin/env python3
"""List NeoForge's public API surface that Horizon measures itself against.

    python tools/neoforge_api_list.py [--version 26.3.0.101] [--cache DIR]

Downloads NeoForge's universal jar into the cache (default E:/Horizon/neoforge-api, never committed),
reads it with `javap` (class and method signatures only), and writes into the cache:
- events.txt: every concrete event class (`ChunkDataEvent.Load<TAB>full.class.Name`);
- ext_methods.json: every extension interface (`I*Extension(s)`) with its methods, minus `self()`.
Then: `cargo run -p horizon-port-pack --example event_coverage -- <cache>/events.txt`.
"""
import argparse, json, os, re, subprocess, urllib.request, zipfile

ap = argparse.ArgumentParser()
ap.add_argument('--version', default='26.3.0.101')
ap.add_argument('--cache', default='E:/Horizon/neoforge-api')
args = ap.parse_args()
os.makedirs(args.cache, exist_ok=True)
jar = os.path.join(args.cache, f'neoforge-{args.version}-universal.jar')
if not os.path.exists(jar):
    url = f'https://maven.neoforged.net/releases/net/neoforged/neoforge/{args.version}/neoforge-{args.version}-universal.jar'
    urllib.request.urlretrieve(url, jar)
classes = [n[:-6].replace('/', '.') for n in zipfile.ZipFile(jar).namelist()
           if n.endswith('.class') and 'module-info' not in n]
out = []
for i in range(0, len(classes), 400):
    out.append(subprocess.run(['javap', '-cp', jar, *classes[i:i + 400]],
                              capture_output=True, text=True, errors='replace').stdout)
text = ''.join(out)

sup, abstract, kind, methods, cur = {}, {}, {}, {}, None
head = re.compile(r'^((?:public |protected |abstract |final |static |sealed |non-sealed )*)'
                  r'(class|interface|enum|record|@interface) ([\w.$]+)(?:<.*?>)?( extends ([\w.$]+))?')
for line in text.splitlines():
    m = head.match(line)
    if m:
        cur = m.group(3)
        sup[cur], abstract[cur], kind[cur] = m.group(5), 'abstract' in m.group(1), m.group(2)
        continue
    if line.startswith('}'):
        cur = None
    elif cur and '(' in line and 'self()' not in line and 'static' not in line.split('(')[0]:
        methods.setdefault(cur, []).append(line.strip())

def is_event(n):
    for _ in range(50):
        if n == 'net.neoforged.bus.api.Event':
            return True
        n = sup.get(n)
        if not n:
            return False
    return False

events = sorted(n for n in sup if kind[n] == 'class' and not abstract[n] and is_event(n))
with open(os.path.join(args.cache, 'events.txt'), 'w') as f:
    for n in events:
        f.write(re.sub(r'^([a-z0-9_]+\.)+', '', n).replace('$', '.') + '\t' + n + '\n')
ext = sorted(n for n in sup if kind[n] == 'interface' and re.search(r'\.I\w*Extensions?$', n))
json.dump({e: methods.get(e, []) for e in ext}, open(os.path.join(args.cache, 'ext_methods.json'), 'w'), indent=1)
print(f'{len(events)} events, {len(ext)} extension interfaces, '
      f'{sum(len(methods.get(e, [])) for e in ext)} extension methods')

# With a coverage file (the event_coverage example's output), also write the docs page.
cov = os.path.join(args.cache, 'coverage.tsv')
if os.path.exists(cov):
    label = {'hook': '✅ hook', 'phase': '✅ another phase\'s hook', 'api': '✅ mod API', 'data': '✅ data',
             'loading': '✅ load phases', 'unhooked': '— not needed', 'not-quite': '🟡 not quite',
             'missing': '❌ missing'}
    rows = [line.rstrip('\n').split('\t') for line in open(cov, encoding='utf-8') if line.strip()]
    counts = {}
    for _, k, _ in rows:
        counts[k] = counts.get(k, 0) + 1
    answered = sum(v for k, v in counts.items() if k not in ('missing', 'not-quite'))
    page = [
        '# Every NeoForge event and Horizon',
        '',
        f'All {len(rows)} concrete event classes of NeoForge {args.version}, and how a Horizon mod answers each.',
        'Generated: `python tools/neoforge_api_list.py`, then',
        '`cargo run -p horizon-port-pack --example event_coverage -- E:/Horizon/neoforge-api/events.txt > E:/Horizon/neoforge-api/coverage.tsv`,',
        'then the script again. The answers come from the port tool\'s tables (`crates/horizon-port-pack/src/events.rs`)',
        'and the hooks\' `neoforge` labels; [neoforge-events.md](modding/src/reference/neoforge-events.md) explains the routes.',
        '',
        f'**{answered} answered, {counts.get("not-quite", 0)} not quite, {counts.get("missing", 0)} missing.**',
        '',
        '| Event | Status | Horizon |',
        '| --- | --- | --- |',
    ]
    order = ['missing', 'not-quite', 'hook', 'phase', 'api', 'data', 'loading', 'unhooked']
    for name, k, detail in sorted(rows, key=lambda r: (order.index(r[1]), r[0])):
        page.append(f'| `{name}` | {label[k]} | {detail.replace("|", "/")} |')
    open('docs/neoforge-events-coverage.md', 'w', encoding='utf-8', newline='\n').write('\n'.join(page) + '\n')
    print('wrote docs/neoforge-events-coverage.md')
