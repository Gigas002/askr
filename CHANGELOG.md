# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

- GitHub issue forms (`bug_report.yml`, `feature_request.yml`, `config.yml`) and pull request template (`.github/PULL_REQUEST_TEMPLATE.md`).
- `scripts/gates.sh quick`: fmt, clippy and tests at the default level only.
- Agent rules: the quick gate before every commit and the full gates before a push; `cargo update` at the start of every job, committed on its own; manual dependency upgrades weighed (pros, cons, price) and asked about; the smallest possible commits, with changelog lines in one commit before a push; the branch always asked in the QA selector.
- Coding agents: one `AGENTS.md` for Claude Code, Codex and Antigravity, naming each agent's question tool; skills moved to `.agents/skills/`, with `.claude/skills` linking there.
