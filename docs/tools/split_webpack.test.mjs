import { test, expect } from 'bun:test';
import { splitModules, skipReason, run } from './split_webpack.mjs';
import { mkdir, readFile, writeFile, access } from 'node:fs/promises';

test('extracts factories without executing hostile input or confusing nested literals', () => {
  const input = 'globalThis.__mustNotRun=true;(this.webpackChunkdiscord_app=[]).push([[7],{123(e){e.exports={a:"}", b:/[{}]/, c:`x${1}`}},456:(e)=>{throw Error("never execute")}}]);';
  const modules = splitModules(input);
  expect(modules.map(m => m.id)).toEqual(['123', '456']);
  expect(modules[0].code).toContain('b:/[{}]/');
  expect(globalThis.__mustNotRun).toBeUndefined();
});
test('marks excluded modules without preserving their contents in the index', () => {
  expect(skipReason('x="X-Super-Properties"')).toBe('пропущено: опознавание/телеметрия');
  expect(skipReason('const route="/channels/123/messages"')).toBe(null);
});

test('keeps manually classified diagnostic factories excluded without exposing payloads', () => {
  expect(skipReason('function(e){}', '913379')).toBe('пропущено: опознавание/телеметрия');
  expect(skipReason('function(e){}', '497029')).toBe('пропущено: опознавание/телеметрия');
  expect(skipReason('function(e){}', '123')).toBe(null);
});

test('preserves repeated ids across independent tables and handles bootstrap tables', () => {
  const modules = splitModules('(()=>{var h={7(e){e.exports=`${{nested:"}"}.nested}`}}; var other={7(e){e.exports=2}};})();');
  expect(modules.map(m=>m.id)).toEqual(['7','7']);
  expect(modules[0].code).toContain('nested');
});

test('indexes every factory and removes previously extracted code when it becomes excluded', async () => {
  const root = `/tmp/opencode/dc-web/test-fixtures-${process.pid}`;
  await mkdir(`${root}/web/assets`, {recursive:true});
  const asset = `${root}/web/assets/test.js`;
  await writeFile(asset, '(self.webpackChunkdiscord_app=[]).push([[1],{12(e){e.exports="safe"}}]);');
  await run(root);
  expect(await readFile(`${root}/web/modules/test/12.js`, 'utf8')).toContain('safe');
  await writeFile(asset, '(self.webpackChunkdiscord_app=[]).push([[1],{12(e){e.exports="X-Super-Properties"}}]);');
  await run(root);
  expect(await readFile(`${root}/web/modules/index.tsv`, 'utf8')).toContain('пропущено: опознавание/телеметрия');
  expect(await access(`${root}/web/modules/test/12.js`).then(()=>true,()=>false)).toBe(false);
});
