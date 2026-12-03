# Claude Code

Install the `upgrade-anything` binary and the project's baseline dependencies.
Then install the plugin from this repository's marketplace (Claude Code 2.1.275 or later):

```
/plugin install upgrade-anything --marketplace datphalm/upgrade-anything
```

To try it for one session from a local clone instead, load it by absolute path:

```sh
claude --plugin-dir /path/to/upgrade-anything/integrations/claude-code
```

Then invoke `/upgrade-anything:upgrade django@5` (or `express@5`, `node@22`).
Claude Code namespaces plugin commands. For the exact standalone `/upgrade`
command, copy `skills/upgrade/SKILL.md` from this directory to
`<your-project>/.claude/skills/upgrade/SKILL.md` and restart Claude Code. It then
runs as `/upgrade django@5`. Use one installation form.

For natural-language requests instead, run `upgrade-anything setup --agents
claude` and start a new Claude Code session in the target repository.

The command uses `up ... --rounds 0`, reads the verdict, and repairs only in the
reported worktree. Full setup and optional MCP configuration are in
[the integrations guide](../../docs/integrations.md).

Format checked against the official docs on December 2, 2026:

- https://code.claude.com/docs/en/plugins-reference
- https://code.claude.com/docs/en/plugins/create.md
- https://code.claude.com/docs/en/skills.md

The manifest belongs in `.claude-plugin/`; skills belong at the plugin root.
Checked with Claude Code 2.1.319: `claude plugin validate` passes, and a real
`/upgrade-anything:upgrade meow@10` session repaired, verified and committed the rung.
