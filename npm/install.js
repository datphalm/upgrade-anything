#!/usr/bin/env node
"use strict";

const path = require("node:path");
const { install } = require("./lib/install.js");

install({
  metadata: require("./package.json"),
  directory: path.join(__dirname, "vendor"),
  binaryPath: process.env.UPGRADE_ANYTHING_BINARY,
})
  .catch((error) => {
    console.error(`upgrade-anything: ${error.message}`);
    process.exitCode = 1;
  });
