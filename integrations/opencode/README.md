# OpenCode

Install the `upgrade-anything` binary, then install its shared instructions:

```sh
upgrade-anything setup --agents opencode
```

This writes `~/.config/opencode/skills/upgrade-anything/SKILL.md`. Start a new
OpenCode session in the target repository with your configured provider/model
and ask: “Use the upgrade-anything skill to upgrade express to 5.” The skill
runs `up express@5 --rounds 0`, reads the verdict, and repairs only inside the
reported worktree. Install baseline dependencies/test tools first and start
from a clean committed checkout.

If given a generated TASK.md, follow it in its supplied worktree without starting
another upgrade or agent. See [the integrations guide](../../docs/integrations.md)
for optional MCP setup, including the different OpenCode 1.x and 2.x config forms.
OpenCode 1.19.6's actual `opencode --pure mcp list` connects to the new server
with an isolated local configuration; no authenticated model session was run.
