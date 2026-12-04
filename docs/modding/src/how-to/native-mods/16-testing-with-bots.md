# Testing server behaviour with bots

Some behaviour needs a player on the server: natural spawning around players, sieges, phantoms. `horizon-bots`
(headless players, [docs/server.md](../../../../server.md) section 9) can be one.

A server that runs a mod with `side = "both"` refuses a client that does not have the same mod: the mod list
(`horizon:mod_list`) and the content identity (`horizon:block_registry`) must match. The bots have no mods of their
own, so for tests they have an explicit mode that declares the server's list as theirs:

```sh
horizon-bots --server 127.0.0.1:25565 --bots 1 --accept-server-mods \
  --behaviour goto --goto 100.5,70,-20.5 --seconds 120 --report bots.json
```

- `--accept-server-mods` (implies `--brand horizon`) echoes the server's both-side mod list and its 32-byte
  content identity. The server's checks run unchanged: without the flag the same server still refuses the bot, and
  a mod that is not in the server's list is never invented. Use it for tests only.
- `--behaviour stand` stays where the server puts it (use `/tp`); `--behaviour goto --goto X,Y,Z` flies straight
  there at 0.4 blocks a tick and stays. Bots fly, so give the server `gamemode=creative` and `force-gamemode=true`,
  or `allow-flight=true` in survival.
- `--report FILE` writes a JSON summary: `joined`, and per bot `error` (null when it stayed connected).

From a runner crate, add `horizon-bots` as a dependency and call `horizon_bots::run(args)` with the same flags
(without the program name); it blocks until `--seconds` after the first bot joins and returns the exit code (0, 1
when a bot failed, 2 for bad arguments):

```rust,ignore
let code = horizon_bots::run(["--server", &addr, "--accept-server-mods", "--behaviour", "stand"].map(String::from));
```

`crates/horizon-client/tests/bots_with_mods.rs` is a complete example: a `Hub` with a both-side mod list, a bot that
joins and goes to a spot, and the refusal without the flag.
