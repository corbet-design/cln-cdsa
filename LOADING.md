<!-- Generated from loading.toml by `cds loading --cdsa <dir>`. Do not edit. -->
# Loading: which design pieces a generator loads

The way in for an agent. For every generator: the design pieces it loads before it makes anything. Every bit of generated media should be covered by at least one design with context and an example.

The pairing is not one to one: one design category can serve several generators, and one generator can draw from several design categories. Every category that generators draw from describes its entries with fields (`entry.toml`, defined by `form.toml`), words (`words.md`) and examples (`examples/`). Load all three ways. A generator asks for them through the door of the root `cds` (`cds door`), which also gives any style an order names, and any entry named in the order.

Design is consistent, recognisable identity rather than punitive quality gating: `cds` captures a coherent voice and visual signature across outputs rather than blocking work with score thresholds.

Every generator always uses all the designs that can affect it: every generator that puts out words loads `cdst` (tone), and every generator whose output is seen loads `cdsl` (looks), alongside its medium-specific pieces.

Always loaded, for every generator: `cdsb` (brand). Every `ref` target followed by a loaded piece (such as `ui.motion` or `look.brand`) is also resolved by `cds door` automatically. `cdsa` (this piece) holds this declaration. `cdsq` (quality control) is not a gate before anything goes out: it checks lightly whether a work kept the description, and holds checks (`checks/<category>.toml`) and production findings (`findings/`), not category entries.

## The table

| Letter | Generator | Meaning | Kinds | Design pieces it loads | Source |
|---|---|---|---|---|---|
| `a` | `gen-a` | audio: finished audio works | `audio` | `cdsb`, `cdsv`, `cdsz`, `cdss`, `cdso`, `cdst` | proposal |
| `b` | `gen-b` | blog: editorial content native to the web | `blog` | `cdsb`, `cdsp`, `cdsu`, `cdsm`, `cdsi`, `cdsg`, `cdso`, `cdst`, `cdsl` | proposal |
| `c` | `gen-c` | cad: exact models made to be built | `cad` | `cdsb`, `cdsc`, `cdsg`, `cdsl` | proposal |
| `d` | `gen-d` | decks: presentations and typed documents | `deck` | `cdsb`, `cdsd`, `cdsp`, `cdsg`, `cdsi`, `cdso`, `cdst`, `cdsl` | proposal |
| `e` | `gen-e` | events: machine-readable signals | none | none | proposal. Makes no content |
| `f` | `gen-f` | film: short moving sequences | `film` | `cdsb`, `cdsf`, `cdsv`, `cdsm`, `cdsi`, `cdss`, `cdso`, `cdsz`, `cdst`, `cdsl` | proposal |
| `g` | `gen-g` | graphics: exact graphics made by code | `graphic` | `cdsb`, `cdsg`, `cdsl`, `cdst` | proposal |
| `h` | `gen-h` | humour: memes and witty dialogue | `humour` | `cdsb`, `cdsh`, `cdsi`, `cdsf`, `cdst`, `cdsl` | proposal |
| `i` | `gen-i` | images: still pictures | `image` | `cdsb`, `cdsi`, `cdsf`, `cdsl`, `cdst` | proposal |
| `j` | `gen-j` | journeys: user funnels and paths | `journey` | `cdsb`, `cdsj`, `cdsu`, `cdsm`, `cdsp`, `cdsi`, `cdst`, `cdsl` | proposal |
| `k` | `gen-k` | keynotes: performed presentations | `keynote` | `cdsb`, `cdsk`, `cdsd`, `cdso`, `cdsv`, `cdsz`, `cdsm`, `cdss`, `cdst`, `cdsl` | proposal |
| `l` | `gen-l` | longform: stitching short parts into long works | `longform` | `cdsb`, `cdsm`, `cdsz`, `cdso`, `cdsl`, `cdst` | proposal |
| `m` | `gen-m` | motion: animation and 3D motion | `motion` | `cdsb`, `cdsm`, `cdsf`, `cdsg`, `cdsi`, `cdsl`, `cdst` | proposal |
| `n` | `gen-n` | notifications: messages to people and callers | `notification` | `cdsb`, `cdst` | proposal |
| `o` | `gen-o` | outlines: shared structural plans | `outline` | `cdsb`, `cdso`, `cdss`, `cdst` | proposal |
| `p` | `gen-p` | print: works formatted for print | `print` | `cdsb`, `cdsp`, `cdso`, `cdsi`, `cdsg`, `cdst`, `cdsl` | proposal |
| `q` | `gen-q` | quality: improving existing material | `quality` | `cdsb`, `cdsi`, `cdsl` | proposal |
| `r` | `gen-r` | reports: structured reports | `report` | `cdsb`, `cdsp`, `cdso`, `cdsg`, `cdst`, `cdsl` | proposal |
| `s` | `gen-s` | stories: narrative independent of medium | `story` | `cdsb`, `cdss`, `cdso`, `cdst` | proposal |
| `t` | `gen-t` | text: unstructured prose | `text` | `cdsb`, `cdst` | proposal |
| `u` | `gen-u` | demos: software shown in use | `demo` | `cdsb`, `cdsu`, `cdsj`, `cdso`, `cdsm`, `cdsz`, `cdsp`, `cdst`, `cdsl` | proposal |
| `v` | `gen-v` | virtual: virtual worlds, VR, and AR | `virtual` | `cdsb`, `cdsf`, `cdsm`, `cdsc`, `cdsl`, `cdst` | proposal |
| `w` | `gen-w` | web: pages and sites as generated content | `web` | `cdsb`, `cdsw`, `cdsu`, `cdsm`, `cdsj`, `cdsi`, `cdsg`, `cdst`, `cdsl` | proposal |
| `x` | `gen-x` | tables: structured tables and models | `table` | `cdsb`, `cdsg`, `cdst`, `cdsl` | proposal |
| `y` | `gen-y` | yard: documentation and reasoning | none | none | proposal. Not a generator |
| `z` | `gen-z` | zounds: sound effects and audio cues | `sound` | `cdsb`, `cdsz` | proposal |

## Not loaded by generators

- Event-bus and yard slots make no content and load nothing.
- Experiments (`cdse`) are never loaded by default: nothing may depend on them, and a generator uses a trial only when an order explicitly names it.
- Design and generator letters do not mirror 1:1 (`a`, `b`, `e`, `f`, `l`, `n`, `p`, `q`, `r`, `t`, `v`, `x` differ between design categories and generator kinds): audio, blog, and film have no single design category of their own, and longform draws on motion, sound, outlines, looks, and tone.
- Virtual actors are `cdsf` faces, sound is `cdsz` zound, and `cdsv` is voices, not virtual actors. A speaking voice is a building block a generator uses, never standalone generator output, and real people's voices are not imitated without explicit rights clearance.
