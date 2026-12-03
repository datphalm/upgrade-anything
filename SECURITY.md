# Security

## Reporting a vulnerability

Please report security problems privately through GitHub's
[private vulnerability reporting](https://github.com/datphalm/upgrade-anything/security/advisories/new),
not in a public issue. Include the version (`upgrade-anything --version`), your
platform, and steps to reproduce. You should get a first answer within a week.

## What upgrade-anything runs

upgrade-anything runs your project's own commands with your permissions: dependency
installs (including package install scripts), your test command, recorded CLI and
HTTP commands, and the coding agent you choose. Git worktrees isolate file edits,
not processes. Run it on code you would run yourself, and use your agent's own
sandbox settings.

The Python call recorder skips any call to a function, or with an argument, whose
name looks like a key, token, secret or password, and drops dictionary entries with
such names from recorded values. Other recorded values
are stored as they are, so treat `.upgrade/` like your test output and keep it out of
version control.

The GitHub Action runs only on pull requests from the bot accounts you list, posts
comments from a separate `workflow_run` job, and treats report contents as untrusted
text. See [docs/github-action.md](docs/github-action.md).
