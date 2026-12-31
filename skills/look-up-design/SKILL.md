---
name: look-up-design
description: Look up a named entry or style in cds, apply its rules, run a trial and review for a new or changed description, or file a remark about a finished work in cdsq. Use when a person names a style or entry ("use Ada", "make it like the harbour style"), wants a new or changed description, or comments on a finished work.
---

# Look up design

A person says a name; you look up everything that name stands for. Never invent values for a named design.

## 1. Find the name

Check what was asked:

- **Entry or path** (`ada`, `ada/at-work/tired`, or with shared entries `ada/at-work + tired`): lives in one category repository (`cdsv`, `cdsi`, `cdsz`, ...), identified by the singular `category` name in `form.toml` (`voice`, `image`, `sound`, ...).
- **Style** (`<name>`): lives in `cds/styles/<style>.toml`. Its `[entries]` table maps category names to entry expressions (`voice = "ada + tired"`).
- **Trial** (`trials/<category>/<name>` in `cdse`): never loaded by default; only when an order explicitly names it.
- **Order with a generator**: pass `--kind <kind>`, `--pieces <dir>`, and optional `--style <style>`, repeatable `--entry <category>=<expr>`, and upper layers (`--client`, `--campaign`, `--document`) to `cds door`.

Run (`<category>` is the singular category name, e.g. `voice`, `sound`, `look`):

```sh
cds pull                                  # this machine's copy to today's state; nothing else updates it
cds list [<category>]
cds list --trials [<category>]
cds show <category> "<path> + <shared>"   # add --json for data
cds show <category> trial:<name>/<letter>  # a candidate of an experiment, not agreed yet
cds door --kind <kind> [--style <style>] [--preset <preset>] [--entry <category>=<expr>]... \
         [--client <dir>] [--campaign <dir or file>] [--document <file>]
```

Each reads the copy; `--pieces <dir>` reads another folder instead, for example clones you are changing. Never change anything in the copy.

`cds` follows `cds/docs/LAYOUT.md` and `cdsx/contract.md`. When reading from raw repositories without invoking `cds`, match `category = "<name>"` in each repo's `form.toml` (e.g. `sound` -> `cdsz`, `look` -> `cdsl`, `face` -> `cdsf`) and read `form.toml`, `entries/<path>/`, `shared/<name>/`, or `cdse/trials/<category>/` directly.

## 2. Read fields, words and examples

For a category (`shape = "fields"` or `shape = "parts"`), read all three ways an entry is described:

1. **Fields** (`entry.toml`, meanings in `form.toml`): each field value, which level set it, and `clear` (fields removed from above). Only `contract = 1` and `about` are required in `entry.toml`. For `shape = "parts"`, also read `[[part]]` in order. Follow any `ref` field to the named category and entry.
2. **Words** (`words.md`): what fields cannot say; words add up from the top down (`entry` -> sublevels -> `shared`).
3. **Examples** (`examples/<name>/example.toml` and its files): read `shows` (empty `[]` means the whole impression), `like` (`true`: target like this; `false`: avoid this), and `note`. Examples also add up from the top down.

## 3. What wins over what

- **Upper layers**: `design` -> `client` -> `campaign` -> `document` (the upper layer wins).
- **Order over style**: an entry named in the request (`--entry`) wins over the style's `[entries]`.
- **Sublevels**: the nearest level that sets a field wins; `clear = [...]` removes an inherited field.
- **Combining (`a/b + s1 + s2`)**: apply the entry path first, then each shared entry left to right; the later one wins.
- **Example over field**: an example with `like = true` that `shows` a field wins over that field's target value at its own level and above; `like = false` marks what to avoid on those fields instead of replacing the target. A deeper level (or later shared entry) that sets that field again wins over the example.

## 4. Missing names and provenance

- **Missing sublevel**: answer with the nearest existing level above it, and say so first (for example: "`ada/at-work/tired` does not exist; using `ada/at-work`").
- **Missing entry, shared entry, or style**: refuse. Never guess or substitute another entry. List what exists (`cds list`) and ask or offer to start a trial in `cdse`.
- **Keep the chain**: record each read repository's `HEAD` commit, the resolved entry or style expression, and which fields were used alongside the finished work (`cds/docs/LOOP.md`).

## 5. New or changed description (trial -> review -> production)

Nobody writes an entry into a category by hand (`cds/docs/CONCEPT.md`, `cds/docs/LOOP.md`); nothing enters production except through review in `cdsr`.

- **Exact correction on an existing entry** ("a little slower"): record the person's exact sentence as a review in `cdsr/reviews/<category>/<entry path>/<date>-<name>.toml`, and apply the edit in `<category_repo>` in one commit naming that review.
- **Any new entry, sublevel, shared entry, or larger change** goes through `cdse` -> `cdsr`:
  1. **Search resting trials first**: run `cds list --trials [<category>] --pieces <dir>` (or read the first two lines of `cdse/trials/<category>/*/learned.md`). Reuse a fitting resting trial via `from = [{ entry = "<category>/<old-trial>/<letter>", takes = "<what>" }]` in `made.toml` before generating new candidates.
  2. **Open the trial in `cdse/trials/<category>/<name>/`**: write what the person said word for word and what it is for into `brief.md` (propose the folder name; lowercase, digits, hyphens; `examples` is reserved as a sublevel name). Never put model names, writer names, or request IDs in `brief.md` or `candidates/`.
  3. **Write blind candidates**: models write `candidates/a/`, `candidates/b/`, ... in entry shape (`entry.toml` with `contract = 1` and `about`, plus `words.md`, `examples/`), following `form.toml`. Record `id`, `request` (from `cai`), `by`, and `from` in `made.toml`. Never show `made.toml` or model names before the person chooses.
  4. **Check and commit before review**: validate `cdse` and every candidate (`cds check --pieces <dir>` and `python3 -I tools/layout_check.py` in `cdse`), check every candidate against `<category_repo>/form.toml` and `cdsq/checks/description.toml` (valid form, no self-contradiction, starter fields filled, a real person it emulates is named in `about`, blindness), and commit the `cdse` trial so its `commit` hash is real. For categories that cannot be judged by reading alone (voice, sound, look, motion), render one matched first work per candidate under fair controls (`cdse/guide.md`).
  5. **Review in `cdsr` (`cdsr/reviews/<category>/<entry path>/<date>-<name>.toml`)**: show only `a`, `b`, `c` (blind) and key differences (or matched renderings) so choosing takes seconds — never dump `form.toml`. Write all required review keys (`contract = 1`, `category`, `entry`, `trial`, full `commit` hash of `cdse`, `chosen`, `decision` = `graduate | again | rest`, `by`, `about`, and `[[remark]]` with `candidate`, `field`, `note`; `chosen = ""` on `again`/`rest`, non-empty on `graduate`; at least one `[[remark]]` on `again`):
     - `graduate`: **copy** `cdse/trials/<trial>/candidates/<chosen>/` into `<category_repo>/entries/<entry>/` (or `shared/<name>/`) with `state = "agreed"` in one commit naming the **review**; **keep the whole trial** (`brief.md`, `candidates/`, `made.toml`, `learned.md`) in `cdse` and update `learned.md`'s first two lines (what is in it, and where it graduated with the category commit).
     - `again`: leave `<category_repo>` untouched; add a new candidate letter (e.g. `candidates/c/`, or a new trial) with `from = [{ entry = "<category>/<trial>/<letter>", takes = "<what>" }]` in `made.toml` — never overwrite an existing candidate folder — then re-check and commit in `cdse` before the next review.
     - `rest`: leave `<category_repo>` untouched; keep the trial in `cdse` with `learned.md` starting with two lines (what is in it, and why it rests).

## 6. Remark about a finished work (quality in `cdsq`)

A remark about a work in production goes to `cdsq/findings/<category>/<entry path>/<date>-<name>.toml` (`cds/docs/LOOP.md`), **never** to `cdsr/reviews/` (`cdsr` is only the gate from experiment to production).

- Record `contract = 1`, `category`, `entry`, `commit` (the **category entry's** commit the works were made from), `works` (references, never copies), `field` (or `"whole"`), `seen`, `link` (`order`, `entry`, `form`, `check`, `generator`, `prompt`, `model`, `outlet`, or `unknown`), `sure` (`guess`, `likely`, `shown`), `why`, and `leads_to` (empty while open).
- One bad work alone is only an estimate (`sure = "guess"`, not `shown`) until comparison across works isolates the failing link; if a change does not improve the signal, reopen the finding. If `leads_to` calls for changing the description, open a trial in `cdse` (or a review for an exact correction) following section 5.
