'use strict'

const path = require('node:path')

// Give session expiry the same clock input before and after the upgrade.
const SystemDate = Date
const timestamp = SystemDate.UTC(2026, 11, 1, 0, 0, 0)
global.Date = class extends SystemDate {
  constructor (...args) {
    super(...(args.length ? args : [timestamp]))
  }

  static now () {
    return timestamp
  }
}

const repository = path.resolve(process.argv[2])
process.chdir(repository)
process.env.NODE_ENV = 'test'
process.env.CMD_DB_URL = 'sqlite::memory:'
process.env.CMD_HOST = '127.0.0.1'
process.env.CMD_PORT = process.argv[3]
process.env.CMD_DOMAIN = 'localhost'
process.env.CMD_PROTOCOL_USESSL = 'false'
process.env.CMD_URL_ADDPORT = 'false'
process.env.CMD_LOGLEVEL = 'error'
require(path.join(repository, 'app.js'))
