# Codex

Install the `upgrade-anything` binary, then install its shared instructions:

```sh
upgrade-anything setup --agents codex
```

This writes `~/.codex/skills/upgrade-anything/SKILL.md`. Start a new Codex session
in the target repository and ask: “Use the upgrade-anything skill to upgrade
django to 5.” The skill runs `up django@5 --rounds 0`, inspects the verdict, and
repairs only inside the reported worktree. For clients using the standard skills
directory, copy the installed `upgrade-anything` folder to
`~/.agents/skills/upgrade-anything/` and restart the client.

Install the original project's dependencies/test tools and start from a clean
committed checkout. If given a generated TASK.md, repair that worktree directly;
do not start a nested upgrade or launch another agent.

See [the integrations guide](../../docs/integrations.md) for the optional MCP
server and exact configuration. Both `up` with Codex as the repair agent and
the skill inside a Codex session are checked with Codex CLI 0.171. Codex's
default sandbox blocks the network and `.git` writes that `up` needs; approve the
agent's request to rerun `upgrade-anything` outside the sandbox, or run
`codex exec --approve-for-me -c sandbox_workspace_write.network_access=true ...`.
