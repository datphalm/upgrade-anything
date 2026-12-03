"use strict";

const fs = require("node:fs");
const path = require("node:path");

for (const name of ["LICENSE-MIT", "LICENSE-APACHE"]) {
  fs.copyFileSync(path.join(__dirname, "..", name), path.join(__dirname, "..", "npm", name));
}
