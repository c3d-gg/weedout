import assert from 'node:assert/strict';
import test from 'node:test';
import { divider, fit, fitScale, imagePoint, pan, resize, zoomAt } from '@weedout/viewport';
import { portrait } from './fixtures/photo.ts';

test('fits a portrait into a wide viewport without cropping', () => {
  assert.equal(fitScale(portrait, { width: 1200, height: 800 }), 0.25);
});

test('zoom keeps an off-centre portrait detail under the pointer', () => {
  const view = fit(portrait, { width: 1200, height: 800 });
  const pointer = { x: 450, y: 200 };
  const closer = zoomAt(view, pointer, 2);
  assert.equal(closer.scale, .5);
  assert.deepEqual(imagePoint(closer, pointer), { x: 600, y: 800 });
});

test('resize preserves the panned centre and magnification relative to fit', () => {
  const view = fit(portrait, { width: 1200, height: 800 });
  const panned = pan(zoomAt(view, { x: 600, y: 400 }, 2), { x: 50, y: -100 });
  const smaller = resize(panned, { width: 400, height: 400 });
  assert.equal(smaller.scale, .25);
  assert.deepEqual(imagePoint(smaller, { x: 200, y: 200 }), { x: 1100, y: 1800 });
});

test('comparison reaches both full previews without going outside the stage', () => {
  assert.deepEqual([-10, 100, 440].map(x => divider(x, 400)), [0, .25, 1]);
});
