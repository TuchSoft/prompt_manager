# pman

A global prompt & memory manager for AI coding agents (Claude Code, etc).

Instead of copy-pasting the same `.agents/prompt.md` boilerplate into every
project, `pman` keeps one shared prompt at `~/.agents/pman/global_prompt.md`,
lets each project add its own local additions, and composes both plus that
project's `.agents/memory/` notes into a generated `CLAUDE.md` (or `AGENTS.md`)
— kept in sync automatically.

The template files used to scaffold new projects live in
`~/.agents/pman/templates/` and are read at runtime, not embedded in the
binary.

## How it fits together

```
~/.agents/pman/                  global, one per machine
  global_prompt.md               shared boilerplate (memory rules, DoD, docs rules)
  snippets/                      optional blocks a project can turn on/off
    agentmail.md
    planning-tool.md
  registry.json                  which projects are tracked (managed by pman)
  sync.log                       daemon log output
  templates/                     templates used by `pman init`
    docs_index.md
    docs_todo.md
    local_prompt.md
    settings.toml

<project>/.agents/               local, per project
  prompt.md                      this project's own additions/overrides
  settings.toml                  output file(s) + per-project snippet toggles
  memory/                        architecture.md, patterns.md, decisions.md,
                                  gotchas.md, filemap.md, volatile.md,
                                  index.md, todo.md — owned by the agent

<project>/docs/                  human-facing docs (also scaffolded by init)
  index.md
  todo.md

<project>/CLAUDE.md              GENERATED — do not hand-edit, it's overwritten
```

Render order: **global prompt.md → enabled global snippets → local
prompt.md → project context (docs index/todo mirrors) → memory files.**

## Install

```bash
cargo build --release
# put the binary somewhere on your PATH, e.g.:
cp target/release/pman ~/.local/bin/pman
```

## Get help

Every command and subcommand has `--help`:

```bash
pman --help
pman snippet --help
pman daemon install --help
```

## Quick start

```bash
cd ~/Progetti/some-project
pman init          # scaffolds .agents/ + docs/, registers the project, renders CLAUDE.md
```

`pman init` is safe to re-run — it never overwrites a file you already have
(`prompt.md`, `settings.toml`, memory files, `docs/index.md`, `docs/todo.md`
are all write-once). The one file it always regenerates is the output
(`CLAUDE.md`/`AGENTS.md`), since that's a derived artifact.

Edit `.agents/prompt.md` for anything specific to that project. Edit
`~/.agents/pman/global_prompt.md` for anything that should apply everywhere.

## Everyday commands

```bash
pman render                    # re-render this project's output file(s) now
pman list                      # show every registered project
pman rm [path]                 # stop tracking a project (defaults to cwd)
```

## Snippets

Snippets are optional global blocks (e.g. the AgentMail CLI instructions)
that any project can turn on or off without touching the global prompt.

```bash
pman snippet list              # show all snippets + enabled/disabled for this project
pman snippet disable agentmail # turn one off for this project only
pman snippet enable agentmail  # turn it back on
```

Add a new snippet by dropping a `.md` file into `~/.agents/pman/snippets/` —
it's picked up automatically. By default a snippet is **enabled everywhere,
opt-out per project** (right for cross-cutting stuff like AgentMail).

For tech-specific snippets that should stay invisible until relevant (e.g.
`moodle.md` — no reason to inject Moodle gotchas into a non-Moodle project),
start the file with:

```
<!-- pman-default: disabled -->
```

That flips it to **disabled everywhere, opt-in per project** — the marker
line itself is stripped before injection, so it never reaches the agent.
Turn it on where it applies:

```bash
pman snippet enable moodle
```

An explicit `pman snippet enable/disable` in a project's `settings.toml`
always overrides the snippet's own default either way.

## Output file(s)

Each project's `.agents/settings.toml` controls what gets written:

```toml
output = ["CLAUDE.md"]          # or ["CLAUDE.md", "AGENTS.md"]

[snippets]
agentmail = false
```

## Auto-sync (cron)

Rather than a long-running daemon, `pman sync` is a cheap one-shot command:
it checks every registered project for changes (prompt/memory/settings
files) and only re-renders the ones that changed. `pman daemon` manages a
crontab entry that runs it every minute.

```bash
pman daemon install            # add the cron entry
pman daemon status             # check whether it's installed
pman daemon uninstall          # remove it
pman sync                      # run the check manually, once
```

Logs from the cron-triggered runs go to `~/.agents/pman/sync.log`.


## License

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

Copyright 2026 TuchSoft OÜ.
