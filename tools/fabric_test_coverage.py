#!/usr/bin/env python3
"""Fabric API parity, tests: how strongly each covered Fabric row's Horizon route is tested.

    python tools/fabric_test_coverage.py [--check]

Reads the covered rows of `docs/fabric-map.tsv` (events) and `docs/fabric-injected-map.tsv` (injected
interfaces) and finds the tests behind each route with the scanner of `tools/neoforge_test_coverage.py`
(same strengths: behaviour, dispatch, none). Writes `docs/fabric-test-coverage.md`. A `data:` route is the
vanilla data format itself and needs no mod test. `--check` fails when a covered row has no route the scanner
can resolve or a hand-checked test (`CHECKED`) is gone. Takes about a minute (it parses every test).
"""
import argparse, os, re, sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import neoforge_test_coverage as cov  # noqa: E402

ROOT = cov.ROOT
MAPS = [('Events', ROOT / 'docs/fabric-map.tsv'), ('Injected interfaces', ROOT / 'docs/fabric-injected-map.tsv')]
OUT = ROOT / 'docs/fabric-test-coverage.md'

# Rows whose route name is too common for the scanner (it picks an unrelated test that calls a
# `translate` or a `block`) or whose test lives where it reads as plumbing: the behaviour test read by
# hand, `file::test`. It must assert the route's effect; a row listed here is reported as checked.
CHECKED = {
    'FabricTagKey': 'crates/horizon-client/src/game/native_hooks/translate.rs::lookup_returns_the_template_with_placeholders_and_none_for_unknown_keys',
    'FabricMenuProvider': 'crates/horizon-client/src/game/modding/native_menus.rs::a_mod_menu_opened_in_place_sends_no_close_and_still_closes_the_old_menu',
    'PermissionContextOwner': 'crates/horizon-client/src/game/modding/permission_nodes_tests.rs::a_node_answers_its_default_by_the_players_level',
    'FabricIngredient': 'crates/horizon-client/src/crafting/custom_data_tests.rs::custom_ingredient_tags_reach_hook_and_matching_record',
    'FabricRecipeManager': 'crates/horizon-client/src/game/modding/native_recipes.rs::recipes_matching_lists_every_match_in_order',
    'FabricBlockModelRenderState': 'crates/horizon-client/src/game/modding/native_terrain_model.rs::the_tint_multiplies_only_quads_with_a_tint_index',
    'FabricOrderedSubmitNodeCollector': 'crates/horizon-client/src/game/modding/native_block_entity_draw.rs::a_breaking_block_draws_its_model_and_the_stage_crack',
    'FabricModel': 'crates/horizon-client/src/game/modding/native_block_entity_draw.rs::a_model_part_draws_turned_about_its_pivot_and_carries_its_children',
    'FabricTextureAtlas': 'crates/horizon-client/src/game/modding/native_block_sprites.rs::a_client_mod_reads_a_textures_pixels',
    'FabricRenderPipeline': 'crates/horizon-client-render/src/gfx/mod_pipelines.rs::gui_draws_take_the_pipeline_draw_mode_only_when_it_asks',
    'FabricBlockStateModelPart': 'crates/horizon-client-render/src/mesher/model_emit_tests.rs::an_emitter_adds_a_quad_whose_height_follows_the_position',
    'FluidStorage.GENERAL_COMBINED_PROVIDER': 'crates/horizon-mod-api/src/parts/capabilities.rs::every_item_fluid_providers_join_into_one_handler',
}


def covered_rows(path):
    for line in path.read_text(encoding='utf-8').splitlines()[1:]:
        cols = line.split('\t')
        if line.startswith('#') or len(cols) < 3 or cols[1] != 'covered':
            continue
        yield cols[0], cols[2]


def routes(cell, hooks, host, other):
    """[(kind, name, type)] of a map route cell: `hook:x`, `host:x`, `data:x`, `Type::method(...)`."""
    out = []
    for part in [p.strip() for p in re.split(r'[,;]', cell) if p.strip()]:
        kind, _, rest = part.partition(':')
        if kind in ('hook', 'host', 'data') and not rest.startswith(':'):
            out.append((kind, rest.split('(')[0].strip(), None))
            continue
        m = re.match(r'(\w+)::(\w+)', part)
        if not m:
            continue
        ty, me = m.groups()
        if me in hooks:
            out.append(('hook', me, None))
        elif me in host:
            out.append(('host', me, None))
        else:
            out.append(('api', me, ty))  # a method of an API type: a test must name both
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--check', action='store_true')
    args = ap.parse_args()
    files = cov.git_files()
    hooks, host, other = cov.declarations()
    idx = cov.Index(cov.parse_tests(files), hooks)

    def summary(kind, name, ty):
        if kind == 'data':
            return dict(cov.NOEV, strength='data')
        ev = idx.evidence(name, kind == 'hook')
        if ty:
            ev = [e for e in ev if ty in e[1].ids]
        return cov.summarize(ev)

    problems, sections, totals = [], [], {}
    for title, path in MAPS:
        rows = []
        for name, cell in covered_rows(path):
            rs = routes(cell, hooks, host, other)
            if not rs:
                problems.append(f'{path.name}: {name}: no route the scanner resolves ({cell})')
            sums = [summary(*r) for r in rs]
            if sums and all(s['strength'] == 'data' for s in sums):
                strength, best = 'data', None
            else:
                tested = [s for s in sums if s['strength'] != 'data']
                strength = cov.NAMES[max([cov.STRENGTH[s['strength']] for s in tested], default=0)]
                best = next((s['best'] for s in sorted(tested, key=lambda s: -cov.STRENGTH[s['strength']]) if s['best']), None)
            if name in CHECKED:
                file, _, test = CHECKED[name].rpartition('::')
                if test not in (ROOT / file).read_text(encoding='utf-8'):
                    problems.append(f'{name}: checked test {CHECKED[name]} is gone')
                strength, best = 'behaviour', (file, test + ' (checked by hand)')
            rows.append((name, cell, strength, best))
        totals[title] = Counter(r[2] for r in rows)
        sections.append((title, rows))

    lines = ['# Fabric API parity: tests', '',
             'How strongly the Horizon route of each **covered** Fabric row is tested, found by the scanner of',
             '`tools/neoforge_test_coverage.py`: **behaviour** asserts an effect, **dispatch** only shows the route is',
             'reached, **none** has no test naming it, **data** is the vanilla data format itself. Rows come from',
             '`docs/fabric-map.tsv` and `docs/fabric-injected-map.tsv`; regenerate with `python tools/fabric_test_coverage.py`.', '',
             '| | rows | behaviour | dispatch | none | data |', '| --- | ---: | ---: | ---: | ---: | ---: |']
    for title, c in totals.items():
        lines.append(f"| {title} | {sum(c.values())} | {c['behaviour']} | {c['dispatch']} | {c['none']} | {c['data']} |")
    for title, rows in sections:
        weak = [r for r in rows if r[2] in ('dispatch', 'none')]
        lines += ['', f'## {title}: without a behaviour test ({len(weak)})', '']
        if weak:
            lines += ['| row | route | strength | best test |', '| --- | --- | --- | --- |']
            lines += [f"| `{n}` | `{c}` | {s} | {f'`{b[1]}`' if b else '-'} |" for n, c, s, b in weak]
        else:
            lines.append('None.')
    for title, rows in sections:
        lines += ['', f'## {title}: all covered rows', '', '| row | strength | best test |', '| --- | --- | --- |']
        lines += [f"| `{n}` | {s} | {f'`{b[0]}::{b[1]}`' if b else '-'} |" for n, c, s, b in rows]
    OUT.write_text('\n'.join(lines) + '\n', encoding='utf-8')
    for title, c in totals.items():
        print(f"{title}: {dict(c)}")
    for p in problems:
        print('problem:', p)
    return 1 if args.check and problems else 0


if __name__ == '__main__':
    sys.exit(main())
