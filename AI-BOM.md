# AI Bill of Materials — tricktaking

_Last updated: 2026-06-06 · tricktaking v0.0.1_

An inventory of every AI component connected to this repository — the tools used
to author it, any AI/ML algorithms shipped within it, and external AI services it
integrates with (current or planned). Modeled on the SBOM concept applied to AI
systems.

**Provenance, in one line:** this crate was written collaboratively by its human
author and **Claude Opus 4.8** (Anthropic), pairing through Claude Code. The
design decisions are the author's; the engine, docs, and tests were drafted,
reviewed, and refined in dialogue with the model.

---

## 1. Development Tools

AI tools used to author this codebase. Not part of the shipped library, but
relevant to provenance.

| Tool | Vendor | Role | Notes |
|------|--------|------|-------|
| Claude Opus 4.8 | Anthropic | Primary AI pair — design dialogue, drafting, refactoring, lint cleanup | Whole crate, in collaboration with the human author; see [`CLAUDE.md`](./CLAUDE.md) |
| Claude Code | Anthropic | CLI harness the pairing ran in | Edits, test runs, `clippy`/`cargo-deny`/`cargo doc` verification loops |

The working relationship is collaborative, not generative-in-bulk: the human
author owns the architecture (the "unify on shared mechanics, not on a `Game`
object" thesis, the `Score`-as-associated-type call, the hidden-information
seam); Claude Opus 4.8 implemented against those decisions and the standards in
[`CLAUDE.md`](./CLAUDE.md).

---

## 2. AI-Assisted Quality Passes

Lint, audit, and review work performed with AI assistance. tricktaking has no
formal third-party audit reports yet (cf. pkcore's `docs/AUDIT_*`); this section
tracks the assisted passes that have run.

| Date | Model | Pass | Version |
|------|-------|------|---------|
| 2026-06-06 | Claude Opus 4.8 | `clippy -D clippy::all -D clippy::pedantic` cleanup + `# Errors`/`# Panics`/`#[must_use]` doc hardening | v0.0.1 |
| 2026-06-06 | Claude Opus 4.8 | `cargo-deny` and `cargo doc` warning cleanup | v0.0.1 |

---

## 3. AI/ML Algorithms Shipped

**None.** tricktaking is a deterministic trick-taking engine. It ships no machine
learning, no search, and no solver. The only "decision" code is `engine::run`'s
driver, which plays the **first legal action** — a trivial sequencer for tests
and demos, explicitly *not* a strategy.

| Concern | Status in this crate |
|---------|----------------------|
| Trick resolution, follow-suit, lead rotation | Deterministic rules (`lib.rs`) |
| Strategy / play selection | Not shipped — `run` uses first-legal-action |
| ML / search / solver | None |
| External ML dependencies | None — the crate is dependency-free |

---

## 4. Agent Seam (Designed, Not Shipped)

No autonomous agents ship in this crate. The architecture does, however, leave a
clean seam for a future AI layer, which is worth recording so the intent is
auditable.

| Component | Description | Status |
|-----------|-------------|--------|
| `GameRules` trait (`engine.rs`) | Game-agnostic turn interface (`to_act` / `legal_actions` / `apply` / `view_for` / `outcome`) a bot or solver would target | Shipped (the seam) |
| `GameRules::view_for` | Per-seat hidden-information projection — a seat sees its own hand + public table state; opponents appear only as hand sizes | Shipped (the seam) |
| Play-strategy agent | Anything smarter than first-legal-action | Not started |
| Mental-poker / distributed layer | Cryptographic realization of the `view_for` projection (a hidden hand = masked cards) | Planned, external |

A bot or LLM agent would consume `view_for`'s `TrickView` and return a `Card`;
nothing in `run` would change. That separation is the point.

---

## 5. External AI Integrations

tricktaking ships **zero external AI service dependencies**, and none are planned
*within this crate*. Any LLM-agent or solver integration would live in a
downstream consumer (the same way pkcore defers its agent clients to `pkdealer`),
talking to this crate only through the `GameRules` seam above.

| Service | Type | Status |
|---------|------|--------|
| (any LLM / solver) | Strategy client | Not in this repo — downstream concern via `GameRules` |

---

## 6. References

| Document | Purpose |
|----------|---------|
| [`README.md`](./README.md) | Design, layering, and the `TrickTaking` / `GameRules` model |
| [`CLAUDE.md`](./CLAUDE.md) | The testing/docs/quality standards the AI pairing was held to |
| [`src/engine.rs`](./src/engine.rs) | The `GameRules` seam and `view_for` hidden-information projection |
