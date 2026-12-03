'use strict'

const path = require('node:path')
const typeis = require(path.join(process.cwd(), 'index.js'))

const cases = {
  matching: () => ({
    json: typeis.is('application/json; charset=utf-8', ['html', 'json']),
    first: typeis.is('text/html', ['text/*', 'html']),
    mismatch: typeis.is('image/png', ['json']),
    normalized: typeis.is('Text/HTML; Charset=UTF-8')
  }),
  suffix: () => ({
    json: typeis.is('application/problem+json', ['+json']),
    xml: typeis.is('application/atom+xml', ['application/*+xml']),
    wildcard: typeis.is('image/svg+xml', ['image/*']),
    mismatch: typeis.is('application/json', ['+json'])
  }),
  bodies: () => ({
    absent: typeis({ headers: { 'content-type': 'application/json' } }, ['json']),
    empty: typeis({ headers: { 'content-length': '0', 'content-type': 'application/json' } }, ['json']),
    chunked: typeis({ headers: { 'transfer-encoding': 'chunked', 'content-type': 'multipart/form-data; boundary=example' } }, ['multipart']),
    form: typeis({ headers: { 'content-length': '3', 'content-type': 'application/x-www-form-urlencoded' } }, ['urlencoded'])
  }),
  invalid: () => ({
    missing: typeis.is(undefined, ['json']),
    malformed: typeis.is('not a media type', ['*/*']),
    extension: typeis.normalize('unknown-extension-ua-field'),
    nonstring: typeis.normalize(42),
    mismatch: typeis.match('application/*+json', 'text/plain')
  }),
  javascript: () => ({
    js: typeis.normalize('js'),
    mjs: typeis.normalize('mjs'),
    application: typeis.is('application/javascript', ['js']),
    text: typeis.is('text/javascript', ['js'])
  }),
  media: () => Object.fromEntries(['html', 'json', 'xml', 'wav', 'woff', 'mp4', 'ico'].map(
    extension => [extension, typeis.normalize(extension)]
  ))
}

const name = process.argv[2]
if (!Object.hasOwn(cases, name)) throw new Error('Unknown behavior case')
console.log(JSON.stringify({ schema: 'upgrade-anything/type-is-behavior@1', case: name, output: cases[name]() }))
