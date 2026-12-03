'use strict'

var assert = require('assert')
var mime = require('mime-types')
var typeis = require('..')

describe('MIME extension compatibility', function () {
  it('should preserve JavaScript filters with dots and casing', function () {
    var filters = ['js', '.JS', 'mjs', '.MJS', 'bundle.min.JS']

    filters.forEach(function (filter) {
      assert.strictEqual(typeis.normalize(filter), 'application/javascript')
      assert.strictEqual(typeis.is('application/javascript; charset=utf-8', [filter]), filter)
    })
  })

  it('should preserve the first matching extension filter', function () {
    assert.strictEqual(typeis.is('application/javascript', ['html', 'js', 'application/javascript']), 'js')
    assert.strictEqual(typeis.is('application/javascript', 'html', '.MJS', 'js'), '.MJS')
  })

  it('should keep explicit JavaScript media types distinct from extension filters', function () {
    assert.strictEqual(typeis.is('text/javascript', ['js', 'mjs']), false)
    assert.strictEqual(typeis.is('text/javascript', ['js', 'text/javascript']), 'text/javascript')
    assert.strictEqual(typeis.normalize('text/javascript'), 'text/javascript')
    assert.strictEqual(mime.lookup('js'), 'text/javascript')
  })

  it('should preserve WAV extension matching for requests', function () {
    var req = {
      headers: {
        'content-type': 'audio/wave; charset=binary',
        'content-length': '0'
      }
    }

    assert.strictEqual(typeis(req, ['mp3', '.WAV']), '.WAV')
    assert.strictEqual(typeis(req, 'mp3', 'wav'), 'wav')

    req.headers['content-type'] = 'audio/wav'
    assert.strictEqual(typeis(req, ['wav']), false)
    assert.strictEqual(typeis(req, ['audio/wav']), 'audio/wav')
    assert.strictEqual(mime.lookup('wav'), 'audio/wav')
  })

  it('should preserve filters removed from the MIME database', function () {
    assert.strictEqual(typeis.normalize('.ES'), 'application/ecmascript')
    assert.strictEqual(typeis.is('application/ecmascript', ['js', 'es']), 'es')
    assert.strictEqual(typeis.is('image/hsj2', ['.HSJ2']), '.HSJ2')
  })

  it('should preserve filters whose registered media type changed', function () {
    assert.strictEqual(typeis.is('application/x-sql', ['json', '.SQL']), '.SQL')
    assert.strictEqual(typeis.is('application/sql', ['sql']), false)
    assert.strictEqual(typeis.is('application/sql', ['application/sql']), 'application/sql')
  })

  it('should use the upgraded database for other extensions', function () {
    assert.strictEqual(typeis.normalize('xml'), 'application/xml')
    assert.strictEqual(typeis.normalize('xsd'), 'application/xml')
    assert.strictEqual(typeis.is('application/x-ipynb+json', ['.IPYNB']), '.IPYNB')
    assert.strictEqual(typeis.is('application/x-blender', ['blend']), 'blend')
  })

  it('should reject unknown extensions and object property names', function () {
    var filters = ['', '.', 'file.', 'not-a-real-extension', 'constructor', 'toString', '__proto__']

    filters.forEach(function (filter) {
      assert.strictEqual(typeis.normalize(filter), false)
      assert.strictEqual(typeis.is('application/javascript', [filter]), false)
    })
  })
})
