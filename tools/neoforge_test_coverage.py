#!/usr/bin/env python3
"""Measure how much of what Horizon answers from NeoForge is covered by tests.

    python tools/neoforge_test_coverage.py

Writes docs/neoforge-test-coverage.md, docs/neoforge-test-coverage.tsv and
docs/design/mod-api/test-packages/<package>.md. Static analysis only: nothing is compiled or run.

Units:  (a) the NeoForge events of docs/neoforge-events-coverage.md, with the routes (hooks, Registrar/Part/host
methods) the row lists; (b) the `Covered` rows of docs/design/mod-api/neoforge-extensions.md (the 56 block-state
rows mirror their block rows); (c) the systems of docs/neoforge-parity.md; plus every hook as its own unit.

Evidence for a route (a hook, or any named API method): a `#[test]` fn (the whole `#[cfg(test)]` region of a file
is scanned, so helpers outside the fn count) that
  * refers to it: `fire_<h>`, `native_<h>`, `HookId::<H>`, `fn <h>(` (a test part's listener), `.<h>(` or
    `"<h>"`; or sits in a file whose test code defines the listener `fn <h>(&self ...)` and installs mod parts
    (`with_mods`, `install_parts`, `add_handler` ...), when that file defines at most 6 listeners (`via_file`).
  * strength `behaviour`: an engine-crate test (not a mod-API plumbing crate), a mod listener or the hook id is
    in play, and at least one assertion is not just about a call counter (`calls`, `count`, `fired`, `seen` ...).
    A listener is in play when the test defines it (`fn <h>(&self ...)`), or, in an integration test (`tests/`),
    fills the hook's table field with a fn (`hand_drawn: draw,`) or a closure the test also calls through the
    hook's dispatch (`native_invoke_<h>`, `native_<h>`, `fire_<h>`); `|_| {}` is an empty slot. For a
    listen-only hook (`contract = "listen"`) an assertion on the values the mod recorded (a string or array
    literal) counts too, even when its variable is named like a counter (`heard`).
  * strength `dispatch`: anything else that refers to it: wire-layout, wasm loopback, plumbing crates, tests whose
    only assertions count calls, tests without assertions. `none`: no test refers to it.
Counts only the written evidence: a hook exercised by a generic test helper that names no hook is invisible.
Native vs wasm: a test in crates/horizon-mod-wasm or mentioning `wasm`/`guest` is wasm. Client vs server: a test
using a client game (`with_client_game`, `LoopSide::Client`, ...) or a client-only crate is client.
"""
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EVENTS = ROOT / 'docs/neoforge-events-coverage.md'
EXTENSIONS = ROOT / 'docs/design/mod-api/neoforge-extensions.md'
PARITY = ROOT / 'docs/neoforge-parity.md'
OUT_MD = ROOT / 'docs/neoforge-test-coverage.md'
OUT_TSV = ROOT / 'docs/neoforge-test-coverage.tsv'
PKG_DIR = ROOT / 'docs/design/mod-api/test-packages'

PLUMBING = {'horizon-mod-vocab', 'horizon-mod-api', 'horizon-mod-api-gen', 'horizon-mod-wasm', 'horizon-mod-package',
            'horizon-mod-surface', 'horizon-mod-runtime', 'horizon-mod-host', 'horizon-mod-registry',
            'horizon-mod-deps', 'horizon-mod-source', 'horizon-mod-points', 'horizon-mod-render',
            'horizon-mod-dimension-game', 'horizon-mod-api-macros', 'horizon-port-pack', 'horizon-guest-stack',
            'cargo-horizon-mod', 'horizon-port-pack-cli'}
MACHINERY = {'with_mods', 'install_parts', 'add_handler', 'mod_platform', 'with_game', 'with_client_game', 'HookId',
             'Hooks', 'run_command', 'Registrar'}
STRENGTH = {'none': 0, 'dispatch': 1, 'behaviour': 2}
NAMES = ['none', 'dispatch', 'behaviour']

# ---------------------------------------------------------------- source scanning

SCAN = re.compile(r'//[^\n]*|/\*|b?r(#*)"|"|\'|\{|\}')


def match_brace(s, i):
    """Index of the `}` closing the `{` at s[i], skipping strings, chars and comments."""
    depth, n = 0, len(s)
    while i < n:
        m = SCAN.search(s, i)
        if not m:
            return n
        t = m.group(0)
        i = m.end()
        if t.startswith('//'):
            continue
        if t == '/*':
            j = s.find('*/', i)
            i = n if j < 0 else j + 2
        elif t == '"' or t.endswith('"'):
            close = '"' + (m.group(1) or '')
            while True:
                j = s.find(close, i)
                if j < 0:
                    return n
                if not m.group(1) and t == '"':  # ordinary string: honour backslashes
                    k = j - 1
                    bs = 0
                    while s[k] == '\\':
                        bs += 1
                        k -= 1
                    if bs % 2:
                        i = j + 1
                        continue
                i = j + len(close)
                break
        elif t == "'":
            if s[i:i + 1] == '\\':
                j = s.find("'", i + 1)
                i = n if j < 0 else j + 1
            elif s[i + 1:i + 2] == "'":
                i += 2
        elif t == '{':
            depth += 1
        else:
            depth -= 1
            if depth == 0:
                return i - 1
    return n


def git_files():
    out = subprocess.run(['git', 'ls-files', 'crates', 'launcher'], cwd=ROOT, capture_output=True, text=True,
                         check=True).stdout
    return [f for f in out.split('\n') if f.endswith('.rs')]


def camel(snake):
    return ''.join(p[:1].upper() + p[1:] for p in snake.split('_'))


def crate_of(path):
    p = path.split('/')
    return p[1] if p[0] == 'crates' else p[0]


def test_only_file(path):
    return bool(re.search(r'(_tests?\.rs|/tests?\.rs|/tests?/|/fixtures?/|wire_loopback|/examples/)$|(_tests?\.rs|/tests?/|[/_]fixtures?/|wire_loopback/)', path))


# ---------------------------------------------------------------- declarations

def declarations():
    hooks = {}
    d = ROOT / 'crates/horizon-mod-vocab/src/hooks'
    for f in sorted(d.glob('*.rs')):
        text = f.read_text(encoding='utf-8', errors='ignore')
        prev = 0
        for m in re.finditer(r'#\[hook\((.*?)\)\]\s*(?:(?:///[^\n]*|#\[notes\s*=\s*r(#+)".*?"\2\])\s*)*fn (\w+)\s*\(', text, re.S):
            seg = text[prev:m.start()]
            prev = m.end()
            doc = ' '.join(l.strip()[3:].strip() for l in seg.split('\n') if l.strip().startswith('///'))
            attrs = dict(re.findall(r'(\w+)\s*=\s*"([^"]*)"', m.group(1)))
            attrs['cancellable'] = re.search(r'cancellable\s*=\s*true', m.group(1)) is not None
            hooks[m.group(3)] = dict(name=m.group(3), doc=doc, file=f.name, **{k: v for k, v in attrs.items()})
    host, other = {}, {}
    for f in (ROOT / 'crates/horizon-mod-vocab/src').rglob('*.rs'):
        rel = f.relative_to(ROOT / 'crates/horizon-mod-vocab/src').as_posix()
        if rel.startswith('hooks/'):
            continue
        text = f.read_text(encoding='utf-8', errors='ignore')
        for m in re.finditer(r'\bfn (\w+)\s*[<(]', text):
            (host if rel.startswith('host/') else other).setdefault(m.group(1), rel)
    return hooks, host, other


def loose_identifiers(files):
    ids = set()
    for f in files:
        ids.update(re.findall(r'[A-Za-z_]\w*', (ROOT / f).read_text(encoding='utf-8', errors='ignore')))
    return ids


# ---------------------------------------------------------------- tests

ASSERT = re.compile(r'\b(?:assert|assert_eq|assert_ne|debug_assert\w*|assert_matches|assert_approx\w*|prop_assert\w*)!\s*\(')
COUNTER = re.compile(r'(?<![a-z])(calls?|called|counts?|counter|fired|hits?|seen|heard|invoked|invocations?|logged?|trace)(?![a-z])')
CLIENT = re.compile(r'with_client_game|client_game|ClientGame|LoopSide::Client|IntegratedClient|Side::Client')
FN_DEF = re.compile(r'\bfn (\w+)\s*(?:<[^{};()]*>)?\s*\(')
IMPL_DEF = re.compile(r'\bimpl\b[^{};]*?\{')
SKIP_NAMES = {'new', 'default', 'fmt', 'from', 'into', 'clone', 'eq', 'hash', 'drop', 'deref', 'next', 'main',
              'get', 'set', 'len', 'is_empty', 'name', 'id', 'tick', 'test'}
HUB = 10  # an identifier named by more test regions than this is not followed from one file into another
REACH_CAP = 1000


PAYLOAD = re.compile(r'"|(?<![\w)\]])\[')  # a string or an array literal: the values a listener recorded, not a count
BIND = re.compile(r'(?<![\w:.])(\w+)\s*:(?!:)\s*')  # `name: value` (a hook table field, a struct literal field)
EMPTY_CLOSURE = re.compile(r'\|[^|]*\|\s*\{\s*\}\s*[,})]')  # `|_| {}`: a slot filled with nothing


def assert_args(body, m):
    """The compared arguments of an assert macro: the first two of `assert_eq!`/`assert_ne!`, else the first (the message is not compared)."""
    n, i, depth, args, start = len(body), m.end(), 1, [], m.end()
    while i < n and depth:
        ch = body[i]
        if ch == '"':
            i += 1
            while i < n and body[i] != '"':
                i += 2 if body[i] == '\\' else 1
        elif ch == "'" and body[i + 2:i + 3] == "'":
            i += 2
        elif ch in '([{':
            depth += 1
        elif ch in ')]}':
            depth -= 1
        elif ch == ',' and depth == 1:
            args.append(body[start:i])
            start = i + 1
        i += 1
    args.append(body[start:i - 1])
    keep = 2 if m.group(0).split('!')[0].endswith(('_eq', '_ne')) else 1
    return ' '.join(args[:keep])


class Body:
    """Identifier-level summary of one fn body."""
    __slots__ = ('ids', 'dots', 'fns', 'strs', 'asserts', 'payload', 'bound', 'bound_closure', 'client', 'wasm')

    def __init__(self, body):
        self.ids = set(re.findall(r'[A-Za-z_]\w*', body))
        self.dots = set(re.findall(r'\.(\w+)\s*\(', body))
        self.fns = set(re.findall(r'\bfn (\w+)', body))
        self.strs = set(re.findall(r'"(\w+)"', body))
        self.asserts = [body[a.start():a.start() + 240].split(';')[0].lower() for a in ASSERT.finditer(body)]
        self.payload = any(PAYLOAD.search(assert_args(body, a)) for a in ASSERT.finditer(body))
        self.bound, self.bound_closure = set(), set()  # a named fn (`hook: draw`) / a closure (`hook: |x| ...`)
        for b in BIND.finditer(body):
            if not EMPTY_CLOSURE.match(body, b.end()):
                (self.bound_closure if body.startswith('|', b.end()) else self.bound).add(b.group(1))
        self.bound.update(re.findall(r'(\w+)::install\s*\(\s*\|', body))  # `<hook>::install(|| .. Some(draw))`
        self.client = bool(CLIENT.search(body))
        self.wasm = any(i.lower().startswith('wasm') or i == 'guest' for i in self.ids)


class Fn:
    __slots__ = ('name', 'owner', 'trait', 'file', 'body')


def impl_ranges(region):
    out = []
    for m in IMPL_DEF.finditer(region):
        head = region[m.start() + 4:m.end() - 1].split(' where ')[0]
        trait = ' for ' in head
        ty = head.split(' for ')[-1] if trait else re.sub(r'^\s*<[^>]*>', '', head)
        t = re.search(r'\b([A-Z]\w*)', ty)
        if t:
            out.append((m.end() - 1, match_brace(region, m.end() - 1), t.group(1), trait))
    return out


def fn_defs(region, f):
    """Every fn with a body in `region`: free fns, inherent and trait-impl methods (owner = the impl's type)."""
    impls = impl_ranges(region)
    out = []
    for m in FN_DEF.finditer(region):
        depth, i = 1, m.end()
        while depth and i < len(region):  # the parameter list
            depth += {'(': 1, ')': -1}.get(region[i], 0)
            i += 1
        j = i
        while j < len(region) and region[j] not in '{;':
            j += 1
        if j >= len(region) or region[j] == ';' or region.count('[', i, j) != region.count(']', i, j):
            continue
        fn = Fn()
        fn.name, fn.file = m.group(1), f
        fn.body = Body(region[m.start(1):match_brace(region, j)])
        inner = [r for r in impls if r[0] < m.start() < r[1]]
        fn.owner, fn.trait = (inner[-1][2], inner[-1][3]) if inner else (None, False)
        out.append(fn)
    return out


def dir_of(f):
    return f.rsplit('/', 1)[0] if '/' in f else ''


class Scope:
    """Fns of the files of a module tree: the file's directory, its parent and its `test*` subdirectories."""

    def __init__(self):
        self.cache = {}
        self.freq = Counter()  # identifier -> number of test regions naming it
        self.fixture_names = defaultdict(list)
        self.by_dir = defaultdict(lambda: (defaultdict(list), defaultdict(list)))  # dir -> (name -> fns, owner type -> fns)

    def add(self, fn):
        if re.search(r'[/_]fixtures?/', fn.file):  # part fixtures (`mod_platform::__private::part_tests::x_game_thread()`): visible tree-wide
            self.fixture_names[fn.name].append(fn)
        names, types = self.by_dir[dir_of(fn.file)]
        if fn.owner is None or not fn.trait:
            names[fn.name].append(fn)
        if fn.owner:
            types[fn.owner].append(fn)

    def dirs(self, f):
        d = dir_of(f)
        if d not in self.cache:  # valid once every fn has been added
            self.cache[d] = [k for k in (d, dir_of(d)) if k in self.by_dir] + \
                [k for k in self.by_dir if k.startswith(d + '/') and k.split('/')[-1].startswith('test')]
        return self.cache[d]

    def resolve(self, f, tok):
        """Fns that mention of identifier `tok` in a fn of file `f` can call. Same-file helpers by name; other files
        only by a distinctive name (snake_case, 6+ chars) or an owner type (fixture structs)."""
        out = []
        hub_ok = self.freq[tok] <= HUB  # a name used in many files is shared test infrastructure: not followed across files
        for d in self.dirs(f):
            if d not in self.by_dir:
                continue
            names, types = self.by_dir[d]
            if tok not in SKIP_NAMES:
                out += [x for x in names.get(tok, ()) if x.file == f or ('_' in tok and len(tok) >= 6 and hub_ok)]
            out += [x for x in types.get(tok, ()) if x.file == f or hub_ok]
        if '_' in tok and len(tok) >= 6:
            out += self.fixture_names.get(tok, ())
        return out


def expand(body, f, scope):
    """The test body plus the bodies of every helper fn, fixture-type method and string-named child test it reaches.
    A reached fn resolves its own mentions from its own file's tree (a fixture fn finds the fixture types beside it)."""
    seen, work, toks = {}, [(body, f)], set()
    bodies, extra = [body], set()
    while work and len(seen) < REACH_CAP:
        b, bf = work.pop(0)  # breadth first: nearest helpers win when the cap bites
        for tok in (b.ids | b.strs):
            if (tok, bf) in toks:
                continue
            toks.add((tok, bf))
            for fn in scope.resolve(bf, tok):
                if id(fn) not in seen:
                    seen[id(fn)] = fn
                    bodies.append(fn.body)
                    work.append((fn.body, fn.file))
                    if fn.owner:
                        extra.add(fn.name)
    return bodies, extra


class Test:
    __slots__ = ('crate', 'file', 'name', 'ignore', 'ids', 'dots', 'fns', 'strs', 'asserts', 'behavioural', 'payload',
                 'bound', 'bound_closure', 'wasm', 'client', 'file_listeners', 'machinery')


def parse_tests(files, read=None):
    read = read or (lambda f: (ROOT / f).read_text(encoding='utf-8', errors='ignore'))
    scope, parsed = Scope(), []
    for f in files:
        text = read(f)
        region = text if test_only_file(f) else text[text.find('#[cfg(test)]'):] if '#[cfg(test)]' in text else (text if '#[test]' in text else '')
        if not region:
            continue
        for fn in fn_defs(region, f):
            scope.add(fn)
        scope.freq.update(set(re.findall(r'[A-Za-z_]\w*', region)))
        if '#[test]' in region or '#[tokio::test]' in region:
            parsed.append((f, region))
    tests = []
    for f, region in parsed:
        crate = crate_of(f)
        plumbing = crate in PLUMBING
        file_fns = set(re.findall(r'\bfn (\w+)\s*\(\s*&(?:mut )?self', region))
        wasm_file = 'wasm' in f.lower()
        for m in re.finditer(r'#\[(?:test|tokio::test)\]', region):
            fm = re.compile(r'\s*(?:#\[[^\n]*\]\s*)*(?:async\s+)?fn (\w+)\s*\([^)]*\)[^{;]*\{').match(region, m.end())
            if not fm:
                continue
            end = match_brace(region, fm.end() - 1)
            own = Body(region[fm.start(1):end])
            bodies, extra = expand(own, f, scope)
            before = region[max(0, m.start() - 400):m.start()]
            ig = re.findall(r'#\[ignore(?:\s*=\s*"([^"]*)")?\s*\]', before + region[m.end():fm.start(1)])
            t = Test()
            t.crate, t.file, t.name = crate, f, fm.group(1)
            t.ignore = (ig[-1] or 'bare') if ig else None
            t.ids = set().union(*(b.ids for b in bodies))
            t.dots = set().union(*(b.dots for b in bodies))
            t.fns = set().union(*(b.fns for b in bodies)) | extra
            t.strs = set().union(*(b.strs for b in bodies))
            texts = [x for b in bodies for x in b.asserts]
            t.asserts = len(texts)
            t.behavioural = (not plumbing) and any(not COUNTER.search(x) for x in texts)
            t.payload = (not plumbing) and any(b.payload for b in bodies)
            # an integration test (`tests/`) installs a hook by filling its table field: `hand_drawn: draw,`
            integration = '/tests/' in f and not plumbing
            t.bound = own.bound if integration else set()
            t.bound_closure = own.bound_closure if integration else set()
            t.wasm = wasm_file or any(b.wasm for b in bodies)
            t.client = any(b.client for b in bodies) or crate in ('horizon-client-render', 'horizon-client-input')
            t.file_listeners = file_fns
            t.machinery = bool(t.ids & MACHINERY)
            tests.append(t)
    return tests


def route_refs(t, name, hook):
    """None, 'direct' or 'via_file': how test `t` refers to the route `name`."""
    if hook:
        if ('fire_' + name in t.ids or 'native_' + name in t.ids or camel(name) in t.ids or name in t.fns
                or ('_' in name and (name in t.ids or name in t.strs))
                or ('_' not in name and t.machinery and (name in t.dots or name in t.strs))):
            return 'direct'
        if name in t.file_listeners and len(t.file_listeners) <= 6 and t.machinery:
            return 'via_file'
        return None
    if name in t.dots or name in t.fns or name in t.strs or ('_' in name and name in t.ids):
        return 'direct'
    if name in DATA_TYPE and name in t.ids and DATA_TYPE[name] in t.ids:  # `AttachmentHolder::BlockEntity(..)`: a variant path
        return 'direct'
    tail = name.split('_', 1)[-1]  # host method `entity_capture_drops` is called as the handle method `mob.capture_drops(game)`
    if '_' in tail and len(tail) >= 8 and tail in t.dots:
        return 'direct'
    return None


DATA_TYPE = {}  # data member -> its type, set by routes_of: a CamelCase variant counts when a test names its type too

NOEV = dict(strength='none', native='none', wasm='none', client='none', server='none', n=0, best=None, daily=False)


class Index:
    def __init__(self, tests, hooks):
        self.tests = tests
        self.hooks = hooks
        self.cache = {}
        self.freq = Counter()  # identifier -> number of test regions naming it
        self.by_token = defaultdict(list)  # candidate narrowing: name -> tests mentioning it anywhere
        for i, t in enumerate(tests):
            for tok in t.ids | t.strs | t.dots:
                self.by_token[tok].append(i)
            for tok in t.file_listeners:
                self.by_token[tok].append(i)

    def evidence(self, name, hook):
        key = (name, hook)
        if key in self.cache:
            return self.cache[key]
        cands = set(self.by_token.get(name, ())) | set(self.by_token.get('fire_' + name, ())) | \
            set(self.by_token.get('native_' + name, ())) | set(self.by_token.get(camel(name), ()))
        tail = name.split('_', 1)[-1]  # see route_refs: host method `entity_x_y` called as `.x_y(`
        if not hook and '_' in tail and len(tail) >= 8:
            cands |= set(self.by_token.get(tail, ()))
        ev = []
        for i in sorted(cands):
            t = self.tests[i]
            how = route_refs(t, name, hook)
            if not how:
                continue
            # a closure in the table counts only when the test also names the hook's dispatch (`native_invoke_<h>`)
            invoked = any(p + name in t.ids for p in ('native_invoke_', 'native_', 'fire_', 'invoke_'))
            listener = (name in t.fns) or (how == 'via_file') or (hook and t.machinery and camel(name) in t.ids) \
                or (hook and (name in t.bound or (name in t.bound_closure and invoked)))
            # a listen-only hook (no return value): what the mod received is the effect, so a payload assertion counts
            payload = hook and self.hooks.get(name, {}).get('contract') == 'listen' and t.payload
            if (t.behavioural or payload) and (not hook or listener):
                s = 'behaviour'
            else:
                s = 'dispatch'
            ev.append((s, t, how))
        self.cache[key] = ev
        return ev


def daily_only(ev):
    """True when every test at the route's best strength is `#[ignore = "daily"]` (evidence exists but runs only daily)."""
    top = max([STRENGTH[s] for s, t, h in ev], default=0)
    tt = [t for s, t, h in ev if STRENGTH[s] == top]
    return bool(tt) and all(t.ignore == 'daily' for t in tt)


def summarize(ev):
    """Per-route summary dict from its evidence list."""
    best = lambda sel: max([STRENGTH[s] for s, t, h in ev if sel(t)], default=0)
    return dict(strength=NAMES[best(lambda t: True)], native=NAMES[best(lambda t: not t.wasm)],
                wasm=NAMES[best(lambda t: t.wasm)], client=NAMES[best(lambda t: t.client)],
                server=NAMES[best(lambda t: not t.client)], n=len(ev), daily=daily_only(ev),
                best=next(((t.file, t.name) for s, t, h in sorted(ev, key=lambda e: -STRENGTH[e[0]])), None))


# ---------------------------------------------------------------- areas

AREAS = ['commands', 'menus', 'block entities', 'fluids', 'networking', 'registries', 'lifecycle', 'client rendering',
         'players', 'living', 'entities', 'items', 'blocks', 'data', 'world', 'other']
AREA_RULES = [
    ('commands', r'command|permission'),
    ('menus', r'menu|container|slot|recipe_book|inventory'),
    ('block entities', r'block_entit|blockentit|_be_|^be_'),
    ('fluids', r'fluid|bucket|cauldron'),
    ('networking', r'payload|packet|network|connection|configuration|login|channel|rpc|handshake|mismatch|sync'),
    ('registries', r'registr|declare_|alias|holder|register_'),
    ('lifecycle', r'server_(starting|started|stopping|stopped|tick)|client_setup|common_setup|load_complete|reload_listener|mod_(construct|load)|imc|pack_finder|data_pack|tags_updated|resource_reload|load_phase|level_load|level_unload|level_save'),
    ('client rendering', r'render|draw|model|gui|screen|tooltip|particle|shader|texture|sprite|overlay|camera|fog|key_mapping|^client|_client|tint|color|hud|font|animate|armor_layer|arm_pose|hit_effects|destroy_effects|landing_effects|running_effects'),
    ('players', r'player|advancement|stat_|respawn|sleep|experience|xp|login|game_mode|gamemode|food|hunger'),
    ('living', r'living|mob|damage|hurt|heal|effect|attribute|death|die|potion|target|breed|tame|zombie|villager|animal|knockback|jump|swim|equip|shield|totem|eat|armor'),
    ('entities', r'entity|entities|projectile|arrow|minecart|boat|spawn|teleport|explosion|lead|leash|rider|mount|vehicle|trade'),
    ('items', r'item|stack|anvil|enchant|tool|bow|craft|smelt|fuel|brew|grindstone|repair|dye|fishing|disenchant|use_|ability'),
    ('blocks', r'block|neighbor|crop|farmland|portal|grow|fire|piston|redstone|note|bonemeal|sapling|dispenser|sound_type|friction|light|redstone|path_type|falling|lava|water|beacon|bell|door|rail|slab|stair|state'),
    ('data', r'tag|recipe|loot|data_|condition|ingredient|component|attachment|capabilit|biome|structure|worldgen|datapack|map|config|decoration|trade'),
    ('world', r'level|chunk|world|dimension|weather|time|gen|ticket|forced'),
]
EXTENSION_AREA = [
    (r'IBlockEntityRenderer|IClient|IFont|IKeyMapping|IMinecraft|IModelProvider|IRenderState|ITexturedModel|IVertex|ItemModelGenerators|IItemProperties', 'client rendering'),
    (r'IBlockEntityExtension', 'block entities'), (r'IBlockExtension|IBlockStateExtension|BlockItemExtension|IBlockGetter|IBaseRail|IFallable', 'blocks'),
    (r'IItemExtension|IItemStack|ItemInstance|IDispensible|IEnchantment', 'items'), (r'IEntityExtension|IAbstractBoat', 'entities'),
    (r'ILivingEntity|IMobEffect|IAttribute', 'living'), (r'IFluid|IBucketPickup', 'fluids'), (r'IMenu', 'menus'),
    (r'IPlayer', 'players'), (r'Command', 'commands'), (r'Packet|IPlayerList|IServerChunkCache', 'networking'),
    (r'Registry|IHolder|IFriendlyByteBuf', 'registries'), (r'Tag|DataComponent|IRecipeOutput|IAdvancementBuilder', 'data'),
    (r'ILevel|IMinecraftServer', 'world'), (r'ITransformation', 'other'),
]


def area_of_name(text):
    s = re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '_', text).lower()
    for area, pat in AREA_RULES:
        if re.search(pat, s):
            return area
    return 'other'


def area_of_hook(h):
    scope = h.get('scope')
    if scope == 'block_entity':
        return 'block entities'
    if scope == 'menu':
        return 'menus'
    return area_of_name(h['name'])


# ---------------------------------------------------------------- unit parsing

def split_cells(line):
    return [c.strip() for c in line.strip().strip('|').split('|')]


def parse_events():
    rows = []
    for line in EVENTS.read_text(encoding='utf-8').split('\n'):
        if line.startswith('| `'):
            c = split_cells(line)
            rows.append(dict(id=c[0].strip('`'), status=re.sub(r'^\W+', '', c[1]), route=c[2] if len(c) > 2 else ''))
    return rows


def parse_extensions():
    text = EXTENSIONS.read_text(encoding='utf-8')
    rows, state_rows = [], set()
    for iface, section in re.findall(r'^## `?(\w+)`?[^\n]*\n(.*?)(?=^## |\Z)', text, re.S | re.M):
        for line in section.split('\n'):
            m = re.match(r'^\| `([^`]+)` \| (Covered|Partial|Missing|n/a)\b[^|]* \| (.*)$', line)
            if m:
                cells = split_cells(line)
                rows.append(dict(iface=iface, method=cells[0].strip('`'), verdict=cells[1], route=cells[2]))
    covered = [r for r in rows if r['verdict'] == 'Covered']
    sec = re.search(r'^## `IBlockStateExtension`\n(.*?)(?=^## )', text, re.S | re.M).group(1)
    state_methods = {m.split('(')[0] for m in re.findall(r'^\| `([^`]+)` \|', sec, re.M)}  # the block-only rows
    for r in list(covered):
        if r['iface'] == 'IBlockExtension' and r['method'].split('(')[0] not in state_methods:
            covered.append(dict(r, iface='IBlockStateExtension', mirrored=True))
    return covered, rows


def parse_parity():
    rows, section = [], ''
    for line in PARITY.read_text(encoding='utf-8').split('\n'):
        if line.startswith('## '):
            section = line[3:]
        elif line.startswith('| ') and section in ('Core loader', 'Gameplay data and content', 'Client', 'Beyond NeoForge (needed by Create)'):
            c = split_cells(line)
            if len(c) >= 2 and not c[0].startswith(('NeoForge system', '---', 'System')):
                rows.append(dict(id=c[0], route=c[1] if len(c) > 2 else '', status=c[-1], section=section))
    return rows


# Systems: regexes over `path::test_name` of a test (lowercased). None: covered by the events or extension units.
SYSTEMS = [
    (r'^Mod loading', r'mod_manifest|manifest|dependency_order|mod_deps|load_order|mod_package'),
    (r'^Load phases', r'load_phase|common_setup|load_complete|imc|first_server_reload'),
    (r'^Event bus', None), (r'^Built-in registries', r'registrar|register_(block|item|entity|menu|sound|particle|effect)|declare_(block|item)|native_registry_entries|mod_registry_entries'),
    (r'^Custom registries', r'mod_registr|declare_mod_registry|modregistry'),
    (r'^Datapack registries', r'datapack_registr'), (r'^Config \(', r'mod_config|config_sync|configspec|mod_configs|native_config'),
    (r'^Load conditions', r'load_condition|conditions?_'), (r'^Networking', r'payload'),
    (r'^Configuration tasks', r'configuration_task|config_task'), (r'^Permissions', r'permission'),
    (r'^Commands', r'register_commands|client_commands|command_argument'), (r'^Game tests', r'game_test|register_game_tests'),
    (r'^Fake players', r'fake_player|fake_action'), (r'^Capabilities', r'capabilit'), (r'^Data attachments', r'attachment'),
    (r'^Data maps', r'data_map'), (r'^Tags', r'/tags?[/_]|_tags?_|tag_'),
    (r'^Recipes \(', r'recipe_serializer|crafting_recipe|recipe_kind|ingredient'), (r'^Recipe book categories', r'recipe_book_categor|book_screen/lifecycle'),
    (r'^Global loot modifiers', r'loot_modifier'), (r'^Biome modifiers', r'biome_modifier'),
    (r'^Structure modifiers', r'structure_modifier|structure'), (r'^Worldgen', r'chunk_generator|biome_source|density_function|structure_type|dimension'),
    (r'^Entity attributes', r'entity_attributes|spawn_placement'), (r'^Forced chunks', r'ticket_controller|forced_chunk'),
    (r'^Item abilities', r'item_abilit'), (r'^Villager trades', r'trade|brewing|fuel'),
    (r'^Custom stats', r'custom_stat|game_rule|creative_tab|sound_event'), (r'^Fluid types', r'fluid_type|fluid_file|fluid'),
    (r'^Chunk data', r'chunk_data'), (r'^Extension methods', None),
    (r'^GUI layers', r'gui_layer'), (r'^Key mappings', r'key_mapping'), (r'^Entity renderers', r'entity_render'),
    (r'^Block entity renderers', r'block_entity_render|block_entity_draw'), (r'^Models', r'model_loader|standalone_model|bake_model|baking'),
    (r'^`ModelData`', r'model_data'), (r'^Render pipelines', r'render_pipeline|shader_param'),
    (r'^Particles', r'particle_provider|particle_group'), (r'^Item decorations', r'item_decoration|tooltip'),
    (r'^Client extensions: effects', r'effect_hud|effect_icon|client_mob_effect|effect_visib'),
    (r'^Client extensions: blocks', r'hit_effects|break_particles|destroy_effects|hit_sound|break_sound'),
    (r'^Client extensions: items', r'arm_pose|bob_as_entity|spread_as_entity|scope_overlay|first_person|hand_transform'),
    (r'^Client extensions: armour', r'armor_layer|armor_tint'), (r'^Client extensions: fluids', r'fluid_model|fluid.*fog'),
    (r'^Map decoration', r'map_decoration'), (r'^Hidden neighbour', r'hides_neighbo|hidden_neighbo|face_hid'),
    (r'^Moving structures', r'moving_structure|structure_assembl|contraption|disassemble'),
]


def system_pattern(sid):
    for head, pat in SYSTEMS:
        if re.search(head, sid):
            return True, pat
    return False, None


# ---------------------------------------------------------------- route extraction

TYPE_SCOPE = {'BlockPart': 'block', 'ItemPart': 'item', 'BlockEntityPart': 'block_entity', 'MenuPart': 'menu',
              'EntityPart': 'entity'}


_DATA = None


def data_members():
    """{(Type, member)}: fields, variants and fns of the types in engine code (tests excluded)."""
    global _DATA
    if _DATA is None:
        _DATA = set()
        for f in git_files():
            if test_only_file(f):
                continue
            cur = None
            for line in (ROOT / f).read_text(encoding='utf-8', errors='ignore').split('\n'):
                m = (re.match(r'\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|trait|union)\s+(\w+)', line)
                     or re.match(r'\s*impl(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?(\w+)', line))
                if m:
                    cur = m.group(1)
                elif cur:
                    m = re.match(r'\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe)\s+)*(?:fn\s+(\w+)|(\w+)\s*[:({,]|(\w+)\s*$)', line)
                    if m:
                        _DATA.add((cur, next(g for g in m.groups() if g)))
    return _DATA


def snake(camel_name):
    return re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '_', camel_name).lower()


def routes_of(text, hooks, host, other):
    """[(kind, name)] resolved from the backticked spans (and bare comma lists) of a route cell."""
    names, seen = [], set()
    spans = re.findall(r'`([^`]+)`', text)
    if '`' not in text:
        spans = re.findall(r'[A-Za-z_][\w:]*', text.split('(')[0].split(' (')[0])
    for sp in spans:
        for p in re.findall(r'hooks/(\w+)\.rs', sp):
            names.append(p)
        stripped = re.sub(r'hooks/\w+\.rs', '', sp)
        for m in re.finditer(r'(?:\w+::)?([a-z_][a-z0-9_]*)', stripped):
            if m.group(1) not in seen:
                seen.add(m.group(1))
                names.append(m.group(1))
    out, seen2 = [], set()
    for sp in spans:  # `PlayerRef::send_payload` is the host method `player_send_payload`; `Type.field` a data member
        for ty, me in re.findall(r'\b([A-Z]\w*?)Ref::(\w+)', sp):
            if snake(ty) + '_' + me in host and ('host', me) not in out:
                out.append(('host', me))
        for ty, me in re.findall(r'\b([A-Z]\w*)(?:\.|::)([A-Za-z_]\w*)', sp):
            if (ty, me) in data_members() and ('data', me) not in out:
                if me[0].isupper():
                    DATA_TYPE[me] = ty
                out.append(('data', me))
    for n in names:
        if n in seen2:
            continue
        seen2.add(n)
        if n in hooks:
            out.append(('hook', n))
        elif n in host:
            out.append(('host', n))
        elif n in other and len(n) > 4 and '_' in n:
            out.append(('api', n))
    return out


# ---------------------------------------------------------------- main

def pct(a, b):
    return f'{100 * a / b:.0f}%' if b else '-'


def tally(units, key='strength'):
    c = Counter(u[key] for u in units)
    return [c['behaviour'], c['dispatch'], c['none']]


def main():
    files = git_files()
    hooks, host, other = declarations()
    tests = parse_tests(files)
    idx = Index(tests, hooks)
    loose = loose_identifiers([f for f in files if f.startswith('crates/') and '/tests/' not in f]) if True else set()
    summaries = {}

    def route_summary(kind, name):
        key = (kind, name)
        if key not in summaries:
            summaries[key] = summarize(idx.evidence(name, kind == 'hook'))
        return summaries[key]

    def merge(sums):
        out = {}
        for f in ('strength', 'native', 'wasm', 'client', 'server'):
            out[f] = NAMES[max([STRENGTH[s[f]] for s in sums], default=0)]
        out['n'] = sum(s['n'] for s in sums)
        out['daily'] = bool(sums) and all(s['daily'] for s in sums if s['strength'] == out['strength'])
        out['best'] = next((s['best'] for s in sorted(sums, key=lambda s: -STRENGTH[s['strength']]) if s['best']), None)
        return out

    units = []
    problems = defaultdict(list)

    # hooks
    hook_units = {}
    for n, h in hooks.items():
        s = route_summary('hook', n)
        u = dict(kind='hook', id=n, area=area_of_hook(h), status='', route=n, side=h.get('side', ''), refs=[], **s)
        hook_units[n] = u
        units.append(u)
        if not (ROOT / f'crates/horizon-client/src/game/native_hooks/{n}.rs').exists() and h.get('target', '').count('native_hooks') and False:
            pass

    # events
    for e in parse_events():
        rs = routes_of(e['route'], hooks, host, other) if not e['status'].startswith('not needed') else []
        unresolved = [] if e['status'].startswith('not needed') else rs == []
        if e['status'].startswith('hook') or e['status'].startswith("another"):
            named = [x.strip() for x in e['route'].split(',') if x.strip()]
            for x in named:
                if x not in hooks:
                    problems['event_route_missing'].append(f"{e['id']}: `{x}`")
        s = merge([route_summary(k, n) for k, n in rs]) if rs else NOEV
        a = area_of_name((rs[0][1] if rs else e['id']))
        if e['status'].startswith('not needed'):
            a = 'n/a'
        units.append(dict(kind='event', id=e['id'], area=a, status=e['status'], route=','.join(n for _, n in rs) or '-', unresolved=unresolved,
                          side='', refs=rs, **s))

    # extension rows
    covered, all_rows = parse_extensions()
    for r in covered:
        rs = routes_of(r['route'], hooks, host, other)
        s = merge([route_summary(k, n) for k, n in rs]) if rs else NOEV
        area = next((a for pat, a in EXTENSION_AREA if re.search(pat, r['iface'])), 'other')
        units.append(dict(kind='extension', id=f"{r['iface']}.{r['method']}", area=area, status='Covered', route=','.join(n for _, n in rs) or '-',
                          unresolved=not rs, side='', refs=rs, **s))
        if not r.get('mirrored'):
            for sp in re.findall(r'`([^`]+)`', r['route']):
                for ty, me in re.findall(r'\b(\w+Part)::(\w+)', sp):
                    h = hooks.get(me)
                    if h is None:
                        if me not in other and me not in loose:
                            problems['part_method_missing'].append(f"{r['iface']}.{r['method']}: `{ty}::{me}`")
                    elif ty in TYPE_SCOPE and h.get('scope') != TYPE_SCOPE[ty]:
                        problems['part_scope_mismatch'].append(f"{r['iface']}.{r['method']}: `{ty}::{me}` is declared with scope `{h.get('scope')}`")
                for ty, me in re.findall(r'\b(Host)::(\w+)', sp):
                    if me not in host and me not in other and me not in loose:
                        problems['host_method_missing'].append(f"{r['iface']}.{r['method']}: `Host::{me}`")
                for p in re.findall(r'hooks/(\w+)\.rs', sp):
                    if not (ROOT / f'crates/horizon-mod-vocab/src/hooks/{p}.rs').exists():
                        problems['hook_file_missing'].append(f"{r['iface']}.{r['method']}: `hooks/{p}.rs`")
                for ident in re.findall(r'(?<![\w:./])([a-z]+(?:_[a-z0-9]+)+)(?![\w:])', sp):
                    if ident not in loose and ident not in hooks and ident not in host:
                        problems['identifier_missing'].append(f"{r['iface']}.{r['method']}: `{ident}`")
            if not rs:
                problems['no_resolved_route'].append(f"{r['iface']}.{r['method']}: {r['route'][:100]}")

    # systems
    for r in parse_parity():
        mapped, pat = system_pattern(r['id'])
        if not mapped:
            problems['system_unmapped'].append(r['id'])
        if pat:
            ms = []
            for t in tests:
                if re.search(pat, (t.file + '::' + t.name).lower()):
                    s = 'behaviour' if t.behavioural else 'dispatch'
                    ms.append((s, t, 'name'))
            s = summarize(ms)
        else:
            s = NOEV
        units.append(dict(kind='system', id=r['id'], area=area_of_name(r['id']), status=r['status'], route=pat or 'see events / extension units',
                          unresolved=False, side='', refs=[], aggregate=pat is None, **s))

    return files, hooks, host, other, tests, units, hook_units, problems, idx


def md_table(head, rows):
    return '\n'.join(['| ' + ' | '.join(head) + ' |', '| ' + ' | '.join(['---'] + ['---:'] * (len(head) - 1)) + ' |'] +
                     ['| ' + ' | '.join(map(str, r)) + ' |' for r in rows])


def write_tsv(units):
    cols = ['kind', 'id', 'area', 'status', 'strength', 'native', 'wasm', 'client', 'server', 'n_tests', 'best_test', 'routes', 'daily_only']
    lines = ['\t'.join(cols)]
    for u in units:
        b = f"{u['best'][0]}::{u['best'][1]}" if u['best'] else ''
        lines.append('\t'.join([u['kind'], u['id'], u['area'], u['status'], u['strength'], u['native'], u['wasm'], u['client'],
                                u['server'], str(u['n']), b, u['route'], 'daily' if u.get('daily') else '']).replace('\n', ' '))
    OUT_TSV.write_text('\n'.join(lines) + '\n', encoding='utf-8')


def ignored_other(tests):
    return sorted((t.file, t.name, t.ignore) for t in tests if t.ignore and t.ignore != 'daily')


def doc_claims(hooks, hook_units):
    pat = re.compile(r'[^.]*\b(vanilla|reads?|dropped|starts? (?:as|at)|falls? back|cancel|keeps?|restores?|blocks?|stops?|changes?)\b[^.]*\.', re.I)
    out = []
    for n, h in hooks.items():
        u = hook_units[n]
        if u['strength'] != 'behaviour' and len(h['doc']) > 160:
            m = pat.search(h['doc'])
            out.append((len(h['doc']), n, u['strength'], (m.group(0).strip() if m else h['doc'][:160])[:200]))
    return sorted(out, reverse=True)


# ---------------------------------------------------------------- packages

PACKAGES = [
    ('blocks', ['blocks'], 'crates/horizon-client/src/game/blocks/neoforge_coverage_blocks_tests.rs'),
    ('items', ['items'], 'crates/horizon-client/src/game/items/neoforge_coverage_items_tests.rs'),
    ('entities', ['entities', 'living'], 'crates/horizon-client/src/game/entities/neoforge_coverage_entities_tests.rs'),
    ('players-and-menus', ['players', 'menus', 'commands'], 'crates/horizon-client/src/game/interface/neoforge_coverage_players_tests.rs'),
    ('world-and-fluids', ['world', 'fluids', 'block entities', 'lifecycle'], 'crates/horizon-client/src/game/world/neoforge_coverage_world_tests.rs'),
    ('client-rendering', ['client rendering'], 'crates/horizon-client/src/game/interface/neoforge_coverage_client_tests.rs'),
    ('networking-and-registries', ['networking', 'registries'], 'crates/horizon-client/src/game/network/neoforge_coverage_network_tests.rs'),
    ('data-and-other', ['data', 'other'], 'crates/horizon-client/src/game/modding/neoforge_coverage_data_tests.rs'),
]
CAP = 80


def first_sentence(doc, n=230):
    doc = re.sub(r'`', '', doc)
    m = re.match(r'(.{20,}?[.;])(\s|$)', doc)
    s = (m.group(1) if m else doc)
    return s[:n] + ('...' if len(s) > n else '')


def test_shape(h, kind):
    if kind != 'hook':
        return ('Call the method through a mod `Host` in `with_game` after installing a test mod; assert the world / player / '
                'registry state it returns or changes, plus the refusal path (stale handle, wrong side).')
    bits = []
    scope = h.get('scope')
    part = {'block': 'a BlockPart on a placed block', 'item': 'an ItemPart on a held stack', 'block_entity': 'a BlockEntityPart on a placed block entity',
            'menu': 'a MenuPart on an opened menu', 'entity': 'an EntityPart on a spawned entity'}.get(scope)
    bits.append(f'install {part}' if part else 'install a test mod with a global `Hooks` listener')
    bits.append('trigger the vanilla action that reaches the hook (command / tick / player action)')
    bits.append('assert the engine result of the listener\'s answer, not a call count')
    if h.get('cancellable'):
        bits.append('also assert the cancel path')
    if h.get('side') == 'both':
        bits.append('repeat on a client game')
    return '; '.join(bits) + '.'


def write_packages(units, hooks, hook_units, tests, prev_pkg=None):
    prev_pkg = prev_pkg or {}
    PKG_DIR.mkdir(parents=True, exist_ok=True)
    route_refs_map = defaultdict(list)  # (kind, name) -> NeoForge things
    for u in units:
        if u['kind'] in ('event', 'extension'):
            for k, n in u['refs']:
                route_refs_map[(k, n)].append(u['id'])
    weak = {}  # (kind,name) -> area, strength
    for (k, n), refs in route_refs_map.items():
        if k == 'hook':
            u = hook_units[n]
            if u['strength'] != 'behaviour':
                weak[(k, n)] = (u['area'], u['strength'], u['n'])
        else:
            summ = summarize(idx_global.evidence(n, False))
            if summ['strength'] != 'behaviour':
                weak[(k, n)] = (area_of_name(n), summ['strength'], summ['n'])
    for u in units:  # units with no resolved route at all
        if u['kind'] in ('event', 'extension') and not u['refs'] and not u['status'].startswith('not needed') and u['strength'] == 'none':
            weak[('row', u['id'])] = (u['area'], 'none', 0)
    for h, hu in hook_units.items():  # hooks no NeoForge row names but that carry a neoforge label
        if (('hook', h) not in weak and ('hook', h) not in route_refs_map and hooks[h].get('neoforge') and hu['strength'] != 'behaviour'):
            weak[('hook', h)] = (hu['area'], hu['strength'], hu['n'])
    sizes = []
    unit_pkg = {}
    for name, areas, module in PACKAGES:
        items = [(k, v) for k, v in weak.items() if v[0] in areas]
        items.sort(key=lambda kv: (STRENGTH[kv[1][1]], -len(route_refs_map.get(kv[0], [])), kv[0][1]))
        main, backlog = items[:CAP], items[CAP:]
        now_weak = {n for (k, n) in weak}
        removed = sorted(n for n in prev_pkg.get(name, ()) if n not in now_weak)
        lines = [f'# Test package: {name}', '',
                 f'Generated by `python tools/neoforge_test_coverage.py` from [neoforge-test-coverage.md](../../../neoforge-test-coverage.md). '
                 f'Areas: {", ".join(areas)}. Add tests to **`{module}`** (new file; `*_tests.rs` files under `crates/horizon-client/src/game/` are '
                 f'auto-moduled by build.rs, see AGENTS.md); a package owns only this file, so packages do not conflict. If a unit fits an existing '
                 f'test file better, add there and say so.', '',
                 f'**Removed since last run ({len(removed)}): now classified as behaviour, skip them.** ' +
                 (', '.join(f'`{n}`' for n in removed) if removed else 'none') + '', '',
                 f'{len(items)} weak units ({len(main)} listed below ranked by strength then by how many NeoForge rows name them; '
                 f'{len(backlog)} more in the backlog). "none" means no test refers to it; "dispatch" means only a plumbing or counter-only test does.', '',
                 'Rules: assert the engine result of the mod answer, never only that the listener ran; one test per unit unless several share a setup; '
                 'mark tests needing prepared resources `#[ignore = "daily"]` and add the row to `tools/ci/ignored-tests/daily-*.txt`; '
                 'for `both` side hooks also test the client game and the wasm route where a guest fixture exists.', '',
                 '| # | Unit | Now | NeoForge semantic to assert | Referenced by | Test shape |', '| ---: | --- | --- | --- | --- | --- |']
        for i, ((k, n), (a, s, c)) in enumerate(main, 1):
            h = hooks.get(n)
            sem = first_sentence(h['doc']) if h else ('Row not resolved to a named API: ' + n if k == 'row' else 'Host/Registrar method `%s`: assert its documented effect.' % n)
            refs = route_refs_map.get((k, n), [])
            refstr = ', '.join(refs[:3]) + (f' (+{len(refs) - 3})' if len(refs) > 3 else '')
            shape = test_shape(h, 'hook') if h else test_shape(None, 'host')
            lines.append(f'| {i} | `{n}` ({k}{", " + h.get("side", "") if h else ""}) | {s} | {sem.replace("|", "/")} | {refstr.replace("|", "/")} | {shape} |')
            unit_pkg[(k, n)] = name
        if backlog:
            lines += ['', '## Backlog', '', 'Same rules; ranked as above. ' + ', '.join(f'`{n}`' for (k, n), v in backlog)]
        (PKG_DIR / f'{name}.md').write_text('\n'.join(lines) + '\n', encoding='utf-8')
        sizes.append((name, module, len(items), len(main), len(backlog)))
    return sizes


idx_global = None


def read_prev_packages():
    """{package: unit names listed in its previous file (table rows and backlog)}."""
    out = {}
    for name, _, _ in PACKAGES:
        f = PKG_DIR / f'{name}.md'
        names = set()
        if f.exists():
            text = f.read_text(encoding='utf-8')
            names.update(re.findall(r'^\| \d+ \| `(\w+)`', text, re.M))
            m = re.search(r'^## Backlog\n(.*)', text, re.M | re.S)
            if m:
                names.update(re.findall(r'`(\w+)`', m.group(1)))
        out[name] = names
    return out


def read_prev_tsv():
    if not OUT_TSV.exists():
        return {}
    rows = [l.split('\t') for l in OUT_TSV.read_text(encoding='utf-8').split('\n')[1:] if l]
    return {(r[0], r[1]): (r[2], r[4]) for r in rows}


REGRESSION = ['rail', 'is_sticky_block', 'is_slime_block', 'state_at_viewpoint', 'can_harvest_block', 'friction', 'block_bounciness', 'wire',
              'block_relocatable', 'light_emission', 'ladder', 'on_stop_using', 'animal_armor_tick', 'glide_damage', 'entity_struck_by_lightning',
              'living_use_totem', 'capture_drops']


def regression(units):
    """[(pattern, ok)]: ok when every hook (id) and extension row (route) containing the pattern is behaviour (and at least one exists)."""
    out = []
    for pat in REGRESSION:
        us = [u for u in units if (u['kind'] == 'hook' and pat in u['id'].lower()) or (u['kind'] == 'extension' and pat in u['route'].lower())]
        out.append((pat, bool(us) and all(u['strength'] == 'behaviour' for u in us)))
    return out


def write_md(files, hooks, host, other, tests, units, hook_units, problems, sizes, prev=None):
    prev = prev or {}
    cats = [('hook', 'hooks (all declared)'), ('event', 'NeoForge events'), ('extension', 'extension rows (Covered)'),
            ('system', 'parity systems')]
    L = ['# NeoForge test coverage', '',
         'What is tested of everything Horizon answers from NeoForge. Generated: `python tools/neoforge_test_coverage.py` '
         '(static analysis of test sources, nothing is run). Machine-readable: [neoforge-test-coverage.tsv](neoforge-test-coverage.tsv). '
         'Work packages that close the gaps: [design/mod-api/test-packages/](design/mod-api/test-packages/).', '',
         '## How evidence is classified', '',
         'A test is a `#[test]` fn, `#[ignore = "daily"]` ones included (they count; the TSV column `daily_only` marks units whose best evidence is only daily tests; '
         'tests ignored for another reason are listed below). The scan covers every crate and `launcher`, native and wasm, client and server.', '',
         '**Method.** Each file\'s test region (the whole file for `*_test(s).rs`, `tests/`, `fixtures/`; the part after `#[cfg(test)]` otherwise) is parsed into fns: free fns, '
         'inherent methods and trait-impl methods (owner = the impl\'s type). A test is the union of its own body and everything it reaches:',
         '- helper fns: an identifier naming a fn of the same file (any name but a few common ones such as `new`), or of another file of the same module tree '
         '(the directory, its parent and its `test*` subdirectories) when the name is snake_case and 6+ chars; followed transitively (breadth first, cap 1000 fns per test; a name used by more than 10 test regions is shared infrastructure and is not followed across files);',
         '- string-named child tests: `in_own_process("child_body", ...)` and similar reach the fn with that name; closures are part of the body anyway;',
         '- fixture types: a test-only `struct X; impl BlockPart for X { fn friction(..) }` (any trait or inherent impl) belongs to every test that names `X`, directly or '
         'through a reached helper; its methods count as the listeners that test installs (`fn <hook>` defined) and its bodies are scanned too.', '',
         'A test is then evidence for a hook when that union names `fire_<hook>`, `native_<hook>`, `HookId::<Hook>`, defines the listener `fn <hook>`, calls `.<hook>(` '
         'or contains `"<hook>"`; or when its file defines the listener `fn <hook>(&self ...)` and the test installs mod parts (`via_file`, at most 6 listeners per file). '
         'Host and Registrar methods match on `.method(` calls.', '',
         '- `behaviour`: engine-crate test, a mod listener (or the hook id) in play, and an assertion (in the test or a reached helper) that is not only about a call counter. '
        'An integration test (`tests/`) installs a listener by filling the hook\'s table field with a fn, or with a closure the test also calls through the hook\'s dispatch (`native_invoke_<hook>`). A listen-only hook (`contract = "listen"`) also counts an assertion on the values the mod recorded (a string or array literal), even when the recorder is named `heard`.',
         '- `dispatch`: the route is reached but the engine\'s behaviour is not asserted: wire-layout and wasm loopback tests, tests in mod-API plumbing crates '
         '(`horizon-mod-vocab/api/api-gen/wasm/package/...`), counter-only assertions, tests without assertions.',
         '- `none`: no test names the route. An event, row or system takes the best strength of its routes; a row naming no resolvable API is `none`.',
         '- All 896 hooks also have a generated dispatch fixture (`crates/horizon-mod-api-gen/dispatch-tests`, stubs compile and dispatch); it is a baseline and not counted.',
         '- Remaining limits: reach is by name, not by type checking, so it over-approximates (a common helper name or a fixture type name shared by two files of a tree attributes '
         'both) and under-approximates when a helper lives outside the module tree, is named by a macro or constant, or a route is exercised only by a hook that the listener never names; '
         'a helper\'s assertion is credited to every test calling it even if that assertion is about another route; data fields and systems are matched by name patterns and are coarse; '
         'client vs server comes from the test body (`with_client_game`, `LoopSide::Client`, client-only crates), not from the hook. `python tools/neoforge_test_coverage.py --self-test` '
         'checks each resolution rule on synthetic snippets.', '']
    nt = len(tests)
    nwasm = sum(t.wasm for t in tests)
    L += [f'Tests scanned: {nt} `#[test]` fns in {len(set(t.file for t in tests))} files ({nwasm} wasm, {nt - nwasm} native, '
          f'{sum(t.client for t in tests)} client-side).', '']

    L += ['## Totals', '']
    rows = []
    for k, label in cats:
        us = [u for u in units if u['kind'] == k and not u['status'].startswith('not needed') and not u.get('aggregate')]
        b, d, n = tally(us)
        rows.append((label, len(us), b, d, n, pct(b, len(us))))
    L += [md_table(['Units', 'Count', 'behaviour', 'dispatch', 'none', 'behaviour %'], rows), '',
          f'Events: {sum(1 for u in units if u["kind"] == "event")} total, 10 "not needed" are excluded above. Extension rows: Covered rows of the page '
          f'({sum(1 for u in units if u["kind"] == "extension")} including the {sum(1 for u in units if u["kind"] == "extension" and u["id"].startswith("IBlockStateExtension"))} state mirrors). '
          f'Systems: parity rows that name a pattern; rows that only point at the event and extension tables are left out.', '']
    if prev:
        moved = Counter((u['kind'], u['area']) for u in units if (u['kind'], u['id']) in prev and prev[(u['kind'], u['id'])][1] != 'behaviour' and u['strength'] == 'behaviour')
        L += ['### Moved to behaviour since the previous run (method change or new tests)', '']
        rows = [(a, *[moved[(k, a)] or '-' for k, _ in cats]) for a in AREAS]
        rows.append(('total', *[sum(moved[(k, a)] for a in AREAS) for k, _ in cats]))
        L += [md_table(['Area', 'hooks', 'events', 'extension rows', 'systems'], rows), '']
    L += ['### Regression list', '', 'Routes earlier versions of the tool wrongly reported as `none` / `dispatch`; each must be `behaviour`: ' +
          ', '.join(f"`{k}` {'ok' if v else 'FAIL'}" for k, v in regression(units)) + '.', '']
    L += ['### Native vs wasm, client vs server', '']
    rows = []
    for k, label in cats:
        us = [u for u in units if u['kind'] == k and not u['status'].startswith('not needed') and not u.get('aggregate')]
        rows.append((label, *[tally(us, f)[0] for f in ('native', 'wasm')], *[tally(us, f)[0] for f in ('client', 'server')],
                     sum(1 for u in us if u['wasm'] == 'none' and u['native'] != 'none'), sum(1 for u in us if u['native'] == 'none' and u['wasm'] != 'none')))
    L += [md_table(['Units with behaviour evidence', 'native', 'wasm', 'client', 'server', 'native-only (no wasm at all)', 'wasm-only'], rows), '']
    both = [u for u in units if u['kind'] == 'hook' and u['side'] == 'both']
    L += [f'Hooks declared `side = "both"`: {len(both)}; with a client-side test of any kind: {sum(1 for u in both if u["client"] != "none")}; '
          f'with behaviour on the client: {sum(1 for u in both if u["client"] == "behaviour")}; server behaviour: {sum(1 for u in both if u["server"] == "behaviour")}.', '']

    L += ['## By area', '', 'Counts are behaviour / dispatch / none. Hook areas come from the hook\'s scope and name keywords (heuristic, first matching rule); '
          'extension rows from their interface; events from their first route.', '']
    rows = []
    for a in AREAS:
        r = [a]
        for k, _ in cats:
            us = [u for u in units if u['kind'] == k and u['area'] == a and not u['status'].startswith('not needed') and not u.get('aggregate')]
            r.append('/'.join(map(str, tally(us))) if us else '-')
        rows.append(r)
    L += [md_table(['Area', 'hooks', 'events', 'extension rows', 'systems'], rows), '']
    for a in AREAS:
        us = [u for u in units if u['area'] == a and u['kind'] != 'hook' and not u['status'].startswith('not needed') and not u.get('aggregate')]
        if not us:
            continue
        L += [f'### {a}', '']
        rows = [(f"`{u['id']}`", u['kind'], u['strength'], u['native'], u['wasm'], u['n'], u['route'][:70]) for u in sorted(us, key=lambda u: (STRENGTH[u['strength']], u['id']))]
        L += [md_table(['Unit', 'Kind', 'Now', 'native', 'wasm', 'tests', 'Route'], rows), '']
    # systems
    L += ['### systems (parity)', '']
    rows = [(u['id'][:80], u['status'], u['strength'], u['n']) for u in units if u['kind'] == 'system']
    L += [md_table(['System', 'Parity', 'Now', 'Tests matched by name'], rows), '',
          'Systems marked `none` with 0 tests and "see events / extension units" are aggregates of the event and extension rows (not counted in the totals).', '']

    # ranked weak list
    weak = [u for u in units if u['kind'] == 'hook' and u['strength'] != 'behaviour']
    refcount = Counter()
    for u in units:
        if u['kind'] in ('event', 'extension'):
            for k, n in u['refs']:
                refcount[n] += 1
    weak.sort(key=lambda u: (STRENGTH[u['strength']], -refcount[u['id']], u['id']))
    L += ['## Ranked: untested or dispatch-only hooks', '',
          f'{len(weak)} of {len(hook_units)} hooks have no behaviour evidence ({sum(1 for u in weak if u["strength"] == "none")} none, '
          f'{sum(1 for u in weak if u["strength"] == "dispatch")} dispatch-only). Ranked by strength, then by the number of NeoForge events/rows that name the hook. '
          f'Top 150 here; every hook is in the TSV (`kind=hook`).', '']
    rows = [(i, f"`{u['id']}`", u['strength'], u['area'], refcount[u['id']], u['side']) for i, u in enumerate(weak[:150], 1)]
    L += [md_table(['#', 'Hook', 'Now', 'Area', 'NeoForge rows naming it', 'Side'], rows), '']
    byarea = Counter((u['area'], u['strength']) for u in weak)
    L += ['Weak hooks by area: ' + ', '.join(f'{a} {byarea[(a, "none")]} none + {byarea[(a, "dispatch")]} dispatch' for a in AREAS if byarea[(a, 'none')] + byarea[(a, 'dispatch')]) + '.', '']

    L += ['## Work packages', '', 'Split of the untested and weak routes (hooks, host and Registrar methods that NeoForge rows name, plus labelled hooks no row names) by area. '
          'Each lists its units with the NeoForge semantic and a test shape.', '']
    L += [md_table(['Package', 'Test module to add', 'Weak units', 'Listed', 'Backlog'],
                   [(f'[{n}](design/mod-api/test-packages/{n}.md)', f'`{m}`', a, b, c) for n, m, a, b, c in sizes]), '']

    # other lists
    L += ['## Other findings', '']
    ign = ignored_other(tests)
    L += [f'### Tests ignored for reasons other than `daily` ({len(ign)})', '']
    L += [md_table(['File', 'Test', 'Reason'], [(f'`{f}`', f'`{n}`', r[:100]) for f, n, r in ign]) if ign else 'None.', '']
    claims = doc_claims(hooks, hook_units)
    L += [f'### Hooks whose doc claims behaviour no test checks ({len(claims)})', '',
          'Hooks without behaviour evidence whose doc comment is longer than 160 characters (it describes engine behaviour: what is read where, what is dropped, what cancel does), '
          'longest doc first; top 60 shown with the first claim sentence.', '']
    L += [md_table(['Hook', 'Now', 'Doc length', 'First claim'], [(f'`{n}`', s, ln, c.replace('|', '/')) for ln, n, s, c in claims[:60]]), '']
    L += ['### Named APIs that do not exist in the code', '',
          'Checked against `crates/horizon-mod-vocab` (hooks, host, parts) and every identifier in `crates/**.rs`. A `Part::method` also has to match the hook\'s declared scope.', '']
    for key, label in [('event_route_missing', 'Event rows whose listed hook is not a declared hook'), ('part_method_missing', 'Part methods named but not found'),
                       ('part_scope_mismatch', 'Part methods named on the wrong Part type'), ('host_method_missing', '`Host::method` named but not found'),
                       ('hook_file_missing', '`hooks/<file>.rs` named but not found'), ('identifier_missing', 'snake_case identifiers named in a Covered row that appear nowhere in the code'),
                       ('no_resolved_route', 'Covered rows whose Horizon cell names no hook, host or Part method (data fields, handles or prose)')]:
        v = problems.get(key, [])
        L += [f'**{label}: {len(v)}**', '']
        if v:
            L += [f'- {x}' for x in v[:80]] + ([f'- ... and {len(v) - 80} more'] if len(v) > 80 else []) + ['']
    um = problems.get('system_unmapped', [])
    if um:
        L += ['**Parity rows with no test-name pattern in the script:** ' + '; '.join(um), '']
    OUT_MD.write_text('\n'.join(L) + '\n', encoding='utf-8')


def self_test():
    """Tiny synthetic Rust files, one per resolution rule. Fails with an AssertionError naming the rule."""
    def run(files, hook, contract=None):
        tests = parse_tests(list(files), files.__getitem__)
        ev = Index(tests, {hook: {'contract': contract} if contract else {}}).evidence(hook, True)
        return summarize(ev)

    d = 'crates/horizon-client/src/game/x/'
    # (a)+(c) helper fn installs a fixture part; the test body names neither the part nor the hook
    part = 'struct P; impl BlockPart for P { fn alpha_hook(&self) {} }\n'
    r = run({d + 'a_tests.rs': part + 'fn setup() { with_mods(P); }\n#[test] fn t() { setup(); assert_eq!(w, 1); }\n'
             '#[test] fn unrelated() { assert!(true); }\n'}, 'alpha_hook')
    assert (r['strength'], r['n']) == ('behaviour', 1), ('helper + fixture type', r)
    # a test that reaches neither the part nor a helper is not evidence
    r = run({d + 'a_tests.rs': part + '#[test] fn unrelated() { assert!(true); }\n'}, 'alpha_hook')
    assert r['strength'] == 'none', ('unreached fixture', r)
    # (b) in_own_process names its child body by string; the child installs the part
    r = run({d + 'b_tests.rs': 'struct Q; impl BlockPart for Q { fn beta_hook(&self) {} }\n'
             'fn child_body() { with_mods(Q); }\n'
             '#[test] fn parent() { in_own_process("child_body", || {}); assert_eq!(a, b); }\n'}, 'beta_hook')
    assert r['strength'] == 'behaviour', ('in_own_process child', r)
    # (c) fixture defined in another file of the module tree (`*_tests.rs` test-only region)
    r = run({d + 'shared_tests.rs': 'pub struct S; impl BlockPart for S { fn gamma_hook(&self) {} }\n',
             d + 'c_tests.rs': '#[test] fn t() { with_mods(S); assert_eq!(a, b); }\n'}, 'gamma_hook')
    assert r['strength'] == 'behaviour', ('fixture in sibling file', r)
    r = run({d + 'shared_tests.rs': 'pub struct S; impl BlockPart for S { fn gamma_hook(&self) {} }\n',
             'crates/other/src/far_tests.rs': '#[test] fn t() { with_mods(S); assert_eq!(a, b); }\n'}, 'gamma_hook')
    assert r['strength'] == 'none', ('fixture in an unrelated tree', r)
    # helper that fires the engine path and asserts: the assertion of a reached helper counts
    r = run({d + 'e_tests.rs': 'struct E; impl BlockPart for E { fn delta_hook(&self) {} }\n'
             'fn check_world() { fire_delta_hook(); assert_eq!(world.value(), 3); }\n'
             '#[test] fn t() { with_mods(E); check_world(); }\n'}, 'delta_hook')
    assert r['strength'] == 'behaviour', ('assertion in helper', r)
    # strength rule: counter-only assertions stay dispatch
    r = run({d + 'f_tests.rs': 'struct F; impl BlockPart for F { fn eps_hook(&self) {} }\n'
             '#[test] fn t() { with_mods(F); assert_eq!(calls, 1); }\n'}, 'eps_hook')
    assert r['strength'] == 'dispatch', ('counter-only', r)
    # plumbing crates never give behaviour
    r = run({'crates/horizon-mod-wasm/src/g_tests.rs': 'struct G; impl BlockPart for G { fn zeta_hook(&self) {} }\n'
             '#[test] fn t() { with_mods(G); assert_eq!(a, b); }\n'}, 'zeta_hook')
    assert r['strength'] == 'dispatch', ('plumbing crate', r)
    # (e) daily-ignored tests count and are flagged
    r = run({d + 'h_tests.rs': 'struct H; impl BlockPart for H { fn eta_hook(&self) {} }\n'
             '#[test]\n#[ignore = "daily"]\nfn t() { with_mods(H); assert_eq!(a, b); }\n'}, 'eta_hook')
    assert (r['strength'], r['daily']) == ('behaviour', True), ('daily', r)
    # fixture parts in a `*_fixtures/` dir of another crate are reached by their fn name from any test
    r = run({'crates/horizon-mod-api/src/parts/x_fixtures/sticky_game_thread.rs':
             'pub fn sticky_game_thread() { struct G; impl BlockPart for G { fn theta_hook(&self) {} } with_mods(G); }\n',
             d + 'i_tests.rs': '#[test] fn t() { part_tests::sticky_game_thread(); assert_eq!(a, b); }\n'}, 'theta_hook')
    assert r['strength'] == 'behaviour', ('fixture dir', r)
    # listen-only hook: the payload the mod recorded (a string array) is behaviour, even under a `heard` recorder name
    listen = ('struct L(Heard); impl Hooks for L { fn lhook_x(&self) { self.0.push("x"); } }\n'
              '#[test] fn t() { with_mods(L(h)); assert_eq!(*heard.lock().unwrap(), ["x".to_owned()]); }\n')
    r = run({d + 'j_tests.rs': listen}, 'lhook_x', 'listen')
    assert r['strength'] == 'behaviour', ('listen payload', r)
    # the same payload under a cancel hook is not the effect a listener can show: stays dispatch
    r = run({d + 'j_tests.rs': listen}, 'lhook_x', 'cancel')
    assert r['strength'] == 'dispatch', ('payload under a non-listen hook', r)
    # a listen-only hook's counter (`calls`, a count of calls) stays dispatch
    r = run({d + 'k_tests.rs': 'struct K; impl Hooks for K { fn khook_x(&self) { calls.fetch_add(1); } }\n'
             '#[test] fn t() { with_mods(K); assert_eq!(calls.load(), 1); }\n'}, 'khook_x', 'listen')
    assert r['strength'] == 'dispatch', ('listen counter', r)
    # an integration test that fills the hook's table field with a real fn is a listener (`tests/` only)
    draw = ('fn draw(_: &mut Frame) {}\n'
            '#[test] fn t() { let f = Table { draw_pixel: draw, other_pixel: |_| {} }; assert_eq!(pixel(0, 0), [1, 2, 3, 4]); }\n')
    r = run({'crates/horizon-client-render/tests/g_gpu.rs': draw}, 'draw_pixel')
    assert r['strength'] == 'behaviour', ('integration table field', r)
    r = run({'crates/horizon-client-render/tests/g_gpu.rs': draw}, 'other_pixel')
    assert r['strength'] == 'dispatch', ('empty closure field', r)
    r = run({'crates/horizon-client-render/src/g_tests.rs': draw}, 'draw_pixel')
    assert r['strength'] == 'dispatch', ('table field outside tests/', r)
    # a closure in the table counts only when the test also calls the hook's dispatch: not invoked, nothing is tested
    closure = ('#[test] fn t() { let f = Table { draw_pixel: |_| paint(), }; assert_eq!(pixel(0, 0), [1, 2, 3, 4]); }\n')
    r = run({'crates/horizon-world/tests/it/h.rs': closure}, 'draw_pixel')
    assert r['strength'] == 'dispatch', ('uninvoked closure field', r)
    invoked = closure.replace('assert_eq!', 'native_invoke_draw_pixel(); assert_eq!')
    r = run({'crates/horizon-world/tests/it/h.rs': invoked}, 'draw_pixel')
    assert r['strength'] == 'behaviour', ('invoked closure field', r)
    # a render slot installed through `<hook>::install(|| ... )` is a listener in an integration test
    slot = ('fn draw(_: &mut Frame) {}\n'
            '#[test] fn t() { slot_hook::install(|| Some(draw)); assert_eq!(pixel(0, 0), [1, 2, 3, 4]); }\n')
    r = run({'crates/horizon-client-render/tests/g_gpu.rs': slot}, 'slot_hook')
    assert r['strength'] == 'behaviour', ('install slot', r)
    r = run({'crates/horizon-client-render/src/g_tests.rs': slot}, 'slot_hook')
    assert r['strength'] == 'dispatch', ('install slot outside tests/', r)
    # a CamelCase data route (an enum variant) is credited by a test naming its type and the variant
    DATA_TYPE['Holdy'] = 'Holder'
    r = summarize(Index(parse_tests([d + 'l_tests.rs'], {d + 'l_tests.rs': '#[test] fn t() { let h = Holder::Holdy(1); assert_eq!(get(h), 3); }'}.__getitem__),
                        {}).evidence('Holdy', False))
    assert r['strength'] == 'behaviour', ('variant path', r)
    r = summarize(Index(parse_tests([d + 'l_tests.rs'], {d + 'l_tests.rs': '#[test] fn t() { let h = Holdy; assert_eq!(get(h), 3); }'}.__getitem__),
                        {}).evidence('Holdy', False))
    assert r['strength'] == 'none', ('variant without its type', r)
    print('self-test ok')


if __name__ == '__main__':
    if '--self-test' in sys.argv:
        self_test()
        sys.exit(0)
    prev, prev_pkg = read_prev_tsv(), read_prev_packages()
    files, hooks, host, other, tests, units, hook_units, problems, idx = main()
    idx_global = idx
    write_tsv(units)
    sizes = write_packages(units, hooks, hook_units, tests, prev_pkg)
    write_md(files, hooks, host, other, tests, units, hook_units, problems, sizes, prev)
    c = Counter((u['kind'], u['strength']) for u in units)
    print(f'{len(tests)} tests, {len(units)} units')
    for k in ('hook', 'event', 'extension', 'system'):
        print(k, {n: c[(k, n)] for n in NAMES})
    for s in sizes:
        print(s)
    print({k: len(v) for k, v in problems.items()})
