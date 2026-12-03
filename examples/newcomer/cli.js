#!/usr/bin/env node

import meow from "meow";

const cli = meow(`
  Usage
    $ hello <name>
`);

const name = cli.input[0] ?? "world";
process.stdout.write(`hello ${name}\n`);
