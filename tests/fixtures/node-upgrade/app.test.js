const assert = require('node:assert/strict');
const { it } = require('node:test');
const { result } = require('./app');

it('preserves the application result', () => {
  assert.equal(result(), 'same');
});
