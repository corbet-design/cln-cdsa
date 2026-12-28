# cdsa: design, agents

**What an agent reads to look up and apply designs.** Skills for looking up entries and researching forms, and the loading declaration for generators.

| | |
|---|---|
| Family | design (`cds`, content design system): what is made to last and what generators draw from |
| Letter | `a`, agents |
| Belongs here | agent skills (`skills/`) and the loading declaration (`loading.toml` / `LOADING.md`) |
| Serves | every generator via `loading.toml`, and agents looking up entries, starting trials in `cdse`, recording gate reviews in `cdsr`, or filing work findings in `cdsq` |
| Border | category forms and entries live in their own repositories (`cdsb`, `cdsl`, `cdsv`, ...); checks and production findings live in `cdsq`; gate reviews live in `cdsr`; trials live in `cdse`; generating content belongs to generators outside `cds` |

## Layout

| Path | What it holds |
|---|---|
| [`loading.toml`](loading.toml) | Which design categories each generator kind loads (`cds door` reads it) |
| [`LOADING.md`](LOADING.md) | Rendered from `loading.toml` by `cds loading --cdsa .`; do not edit by hand |
| [`skills/look-up-design/SKILL.md`](skills/look-up-design/SKILL.md) | How an agent looks up a named entry or style, runs a trial and review for a new or changed description, and routes work remarks to `cdsq` |
| [`skills/research-a-form/SKILL.md`](skills/research-a-form/SKILL.md) | How a category's `form.toml` and `guide.md` are researched and written |
| [`check/Cargo.toml`](check/Cargo.toml) | Check crate (`cargo test --manifest-path check/Cargo.toml`) verifying `LOADING.md` against `loading.toml` |

The design family's overview, layout and feedback loop are in `cds/docs/CONCEPT.md`, `cds/docs/LAYOUT.md` and `cds/docs/LOOP.md`. Running `cargo test` inside `check/` expects the root repository checked out beside this directory at `../cln-cds` (see `check/Cargo.toml`).
