<!-- Generated from loading.toml by `cds loading --cdsa <dir>`. Do not edit. -->
# Loading: which design pieces a generator loads

The way in for an agent. For every generator in media (`cgs`): the design pieces it loads before it makes anything. Every bit of generated media should be covered by at least one design with context and an example.

The pairing is not one to one: one design category can serve several generators, and one generator can draw from several design categories. Every category that generators draw from describes its entries with fields (`entry.toml`, defined by `form.toml`), words (`words.md`) and examples (`examples/`). Load all three ways. A generator asks for them through the door of the root `cds` (`cds door`), which also gives the one style an order names, and any entry named in the order.

Design is branding: less about judging quality than about pushing one consistent style, so that creations are recognisable. `cds` does not block a work with score thresholds.

Every generator always uses all the designs that can affect it: every generator that puts out words loads `cdst` (tone), and every generator whose output is seen loads `cdsl` (looks), alongside its medium-specific pieces.

Always loaded, for every generator: `cdsb` (brand). Every `ref` target followed by a loaded piece (such as `ui.motion` or `look.brand`) is also resolved by `cds door` automatically. `cdsa` (this piece) holds this declaration. `cdsq` (quality control) is not a gate before anything goes out: it is a light check that our signature is there. No row loads it: it holds checks (`checks/<category>.toml`) and production findings (`findings/`), not category entries.

## The table

| Letter | Generator | Meaning | Kinds | Design pieces it loads | Source |
|---|---|---|---|---|---|
| `a` | `cgsa` | audio: the finished works one listens to | `audio` | `cdsb`, `cdsv`, `cdsz`, `cdss`, `cdso`, `cdst` | proposal |
| `b` | `cgsb` | blog: editorial content native to the web | `blog` | `cdsb`, `cdsp`, `cdsu`, `cdsm`, `cdsi`, `cdsg`, `cdso`, `cdst`, `cdsl` | proposal |
| `c` | `cgsc` | cad: exact models made to be built | `cad` | `cdsb`, `cdsc`, `cdsg`, `cdsl` | owner, for `cdsc`: "agreed" (2026-12-16). The other pieces: proposal |
| `d` | `cgsd` | decks: presentations and other typed text, with the editor | `deck` | `cdsb`, `cdsd`, `cdsp`, `cdsg`, `cdsi`, `cdso`, `cdst`, `cdsl` | owner, for `cdsd`: "agreed" (2026-12-16). The other pieces: proposal |
| `e` | `cgse` | events: how generations talk to each other and to other systems | none | none | proposal. It makes no content |
| `f` | `cgsf` | film: the short pieces that get stitched | `film` | `cdsb`, `cdsf`, `cdsv`, `cdsm`, `cdsi`, `cdss`, `cdso`, `cdsz`, `cdst`, `cdsl` | proposal |
| `g` | `cgsg` | graphics: exact graphics made by code | `graphic` | `cdsb`, `cdsg`, `cdsl`, `cdst` | owner, for `cdsg`: "agreed" (2026-12-16). The other pieces: proposal |
| `h` | `cgsh` | humour: memes and witty dialogue | `humour` | `cdsb`, `cdsh`, `cdsi`, `cdsf`, `cdst`, `cdsl` | proposal |
| `i` | `cgsi` | images: pictures | `image` | `cdsb`, `cdsi`, `cdsf`, `cdsl`, `cdst` | owner, for `cdsi`: "agreed" (2026-12-16). The other pieces: proposal |
| `j` | `cgsj` | journeys: primitive funnels only | `journey` | `cdsb`, `cdsj`, `cdsu`, `cdsm`, `cdsp`, `cdsi`, `cdst`, `cdsl` | proposal |
| `k` | `cgsk` | keynotes: the performed presentation | `keynote` | `cdsb`, `cdsk`, `cdsd`, `cdso`, `cdsv`, `cdsz`, `cdsm`, `cdss`, `cdst`, `cdsl` | owner, for `cdsk`: "agreed" (2026-12-16). The other pieces: proposal |
| `l` | `cgsl` | longform: the stitching of short parts into long works | `longform` | `cdsb`, `cdsm`, `cdsz`, `cdso`, `cdsl`, `cdst` | proposal |
| `m` | `cgsm` | motion: animation, and some 3D modelling | `motion` | `cdsb`, `cdsm`, `cdsf`, `cdsg`, `cdsi`, `cdsl`, `cdst` | proposal |
| `n` | `cgsn` | notifications: to people and to the higher-up models | `notification` | `cdsb`, `cdst` | proposal |
| `o` | `cgso` | outlines: one shared plan generator | `outline` | `cdsb`, `cdso`, `cdss`, `cdst` | owner, for `cdso`: "agreed" (2026-12-16). The other pieces: proposal |
| `p` | `cgsp` | print: works made for print, books and comics included | `print` | `cdsb`, `cdsp`, `cdso`, `cdsi`, `cdsg`, `cdst`, `cdsl` | proposal |
| `q` | `cgsq` | quality: makes existing material better, upscaling included | `quality` | `cdsb`, `cdsi`, `cdsl` | proposal |
| `r` | `cgsr` | reports | `report` | `cdsb`, `cdsp`, `cdso`, `cdsg`, `cdst`, `cdsl` | proposal |
| `s` | `cgss` | stories: what is told; no medium | `story` | `cdsb`, `cdss`, `cdso`, `cdst` | owner, for `cdss`: "agreed" (2026-12-16). The other pieces: proposal |
| `t` | `cgst` | text: unstructured, like Markdown | `text` | `cdsb`, `cdst` | proposal |
| `u` | `cgsu` | demos: software shown in use, in any form | `demo` | `cdsb`, `cdsu`, `cdsj`, `cdso`, `cdsm`, `cdsz`, `cdsp`, `cdst`, `cdsl` | proposal |
| `v` | `cgsv` | virtual: virtual worlds, VR, AR, holograms | `virtual` | `cdsb`, `cdsf`, `cdsm`, `cdsc`, `cdsl`, `cdst` | proposal |
| `w` | `cgsw` | web: pages and sites as generated content | `web` | `cdsb`, `cdsw`, `cdsu`, `cdsm`, `cdsj`, `cdsi`, `cdsg`, `cdst`, `cdsl` | owner, for `cdsw`: "agreed" (2026-12-11). The other pieces: proposal |
| `x` | `cgsx` | excel: tables and financial models | `table` | `cdsb`, `cdsg`, `cdst`, `cdsl` | proposal |
| `y` | `cgsy` | yard: how we roll | none | none | proposal. Not a generator |
| `z` | `cgsz` | zounds: sound effects and jingles | `sound` | `cdsb`, `cdsz` | proposal |

## Not loaded by generators

- `cgse` events makes no content and loads nothing; `cgsy` (yard) is not a generator.
- Experiments (`cdse`) are never loaded by default: nothing may depend on them, and a generator uses a trial only when an order explicitly names it.
- The letters of design and media do not mirror (a, b, e, f, l, n, r, t, v, x mean different things in the two families; `p` pages/print and `q` quality control/quality are related but distinct): audio, blog and film have no design piece of their own; longform draws on motion and outlines. Both tables are the project owner's; this is noted, not changed.
- Virtual actors are `cdsf` faces, sound is `cdsz` zound, and `cdsv` is voices, not virtual actors. A voice is a building block a generator uses, never something media makes. A design entry may emulate a real person only if there is no problem with that person's rights (`cds/docs/CONCEPT.md`, "Real people").
