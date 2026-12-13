import { cruise } from 'dependency-cruiser';
import { globSync, readFileSync } from 'node:fs';
import { posix as path } from 'node:path';
import { parse } from 'svelte/compiler';
import ts from 'typescript';

const files = globSync('{apps,packages}/*/**/*.{ts,tsx,mts,cts,js,mjs,cjs,jsx,svelte}', {
  exclude: ['**/node_modules/**', '**/dist/**', '**/src-tauri/**'],
}).map(file => file.replaceAll('\\', '/'));

const { output } = await cruise(files, {
  outputType: 'json',
  validate: true,
  tsPreCompilationDeps: true,
  enhancedResolveOptions: { exportsFields: ['exports'], conditionNames: ['import', 'default'] },
  exclude: { path: '(^|/)(node_modules|dist|src-tauri)/' },
  ruleSet: {
    forbidden: [{ name: 'cycle', severity: 'error', from: {}, to: { circular: true } }],
  },
});
const { modules, summary } = JSON.parse(output);

function violation(rule, from, to) {
  console.error(`${rule}: ${from} -> ${to}`);
  process.exitCode = 1;
}
for (const { rule, from, to } of summary.violations) violation(rule.name, from, to);

function checkImport(from, to) {
  if (/^@weedout\/[^/]+\//.test(to)) return violation('private', from, to);
  if (!/^(apps|packages)\//.test(to)) return;

  const owner = from.split('/').slice(0, 2).join('/');
  const local = to.startsWith(owner + '/');
  const entry = /^(apps|packages)\/[^/]+\/index(\.ts)?$/.test(to);
  const test = /\/tests\/|\.(test|spec)\./.test(from);
  if (test && !entry && !to.startsWith(owner + '/tests/fixtures/')) {
    violation('test-public-api', from, to);
  } else if ((!local && !entry) || (!test && to.includes('/tests/'))) {
    violation('private', from, to);
  }
}

// Svelte compilation erases type-only imports before dependency-cruiser sees them.
function checkErasedImports(source, dependencies) {
  const code = readFileSync(source, 'utf8');
  const { instance, module } = parse(code, { modern: true });
  for (const script of [instance, module]) {
    if (!script) continue;
    const body = code.slice(script.content.start, script.content.end);
    for (const { fileName } of ts.preProcessFile(body).importedFiles) {
      if (dependencies.some(dep => dep.module === fileName)) continue;
      checkImport(source, fileName.startsWith('.') ? path.join(path.dirname(source), fileName) : fileName);
    }
  }
}

const graph = new Map(modules.map(m => [m.source, m.dependencies]));
for (const source of files) {
  const dependencies = graph.get(source);
  if (!dependencies) throw new Error(`Missing from dependency-cruiser: ${source}`);
  for (const dep of dependencies) checkImport(source, dep.resolved);
  if (source.endsWith('.svelte')) checkErasedImports(source, dependencies);
}

const coverage = {
  'app TS': files.filter(file => /^apps\/.*\.ts$/.test(file)).length,
  'package TS': files.filter(file => /^packages\/.*\.ts$/.test(file)).length,
  tests: files.filter(file => file.includes('/tests/')).length,
  Svelte: files.filter(file => file.endsWith('.svelte')).length,
};
for (const [kind, count] of Object.entries(coverage)) {
  if (!count) throw new Error(`No ${kind} modules scanned`);
}
console.log('Dependency coverage', coverage);
