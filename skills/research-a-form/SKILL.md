---
name: research-a-form
description: Work out how a design category (voices, images, motion, ...) is described, and write its form.toml and guide.md. Use when a cds repository has no form yet or its form needs new fields.
---

# Research a form

A form says what can be decided in a category. It holds no taste and no content: "pace, in words per minute" belongs in it, "speak calmly" does not. Read `cds/docs/CONCEPT.md` and `cds/docs/LAYOUT.md` first; the layout is fixed.

## 1. Research

Find out how the people who do this for a living describe it. Search the web, look in five places, and open every page you cite:

1. Standards and open formats: W3C, ISO, EBU, schema.org, design tokens, file formats with named properties.
2. The craft: textbooks, briefs, casting sheets, style guides, notation, annotation schemes from research.
3. The tools: which controls current programs and models really offer for this category.
4. Prompting guides: what the makers of models for this category tell people to state, and the best known independent guides. Prefer the newest.
5. Existing schemes: published taxonomies, annotation and caption schemas, open formats, with their licence.

Adopting is the normal case: the form follows an existing scheme where one fits, and an own field or word needs a reason. What is true for one model only belongs to that model's profile in `cai`, not into the form.

Where the sources agree, use their word. Where they disagree, take the word a person would understand, and name the other in `about`.

## 2. Choose the fields

- A field earns its place when two good designers could decide it differently and a person would notice the difference.
- One decision per field. No two fields that say the same.
- A number with a unit where the craft uses one; a list of named values where it uses words; free text only for what neither can hold. `open = true` where people will want a value of their own.
- Limits (`min`, `max`) only where a value beyond them has no meaning. Never to enforce taste.
- `identity = true` for what makes an entry recognisable: Ada's eyes, not her mood.
- `check`: `code` only if a program can really measure it on a result.
- What the engine, model or program is called is the generator's answer and never a field.
- What belongs to a neighbour is a `ref` or is left out; the README names the border.
- Order the groups so that the most telling come first. A person should be able to fill in the first group and have a usable entry.
- Not too few to tell two entries apart, not so many that nobody reads them. Say in the guide which five to start with.

For `shape = "parts"`: `field` describes the whole, `part_field` one part. The order of the parts is their order in the file.

## 3. Write the guide

`guide.md`, in plain words, at most two printed pages:

1. What the category decides, and its border.
2. The five fields to start with.
3. How to describe one well: what words do better than fields, what an example does better than both, how to choose a good example and what its note must say.
4. What usually changes in a sublevel, and what is worth a shared entry.
5. One small filled-in sample inside the guide, clearly marked as invented, named `sample`. Never create a folder under `entries/` or `shared/` on your own: entry names and selections are made by the project owner.
6. Where the form comes from: the sources, what was taken from each, and what was left out and why.

## 4. Prove it

- `cds check .` passes.
- Describe three very different known works or people of the category with the form, on paper only. What could not be said is a missing field; what was never needed is a field too many. Put what you learned into the form, not the three descriptions.
- Copy nothing out of a source beyond a term.

## The reader's part

The second of the pair did not write the form. It opens the cited sources and checks that they say what is claimed, tries to describe something the writer did not think of, looks for fields that overlap or belong to a neighbour, and for taste that slipped in. The writer repairs; then the reader says whether it holds.
