// Development-only syntax check. Install Mermaid under .tools/mermaid-check first.
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const root = path.resolve(import.meta.dirname, '..');
const modulePath = path.join(root, '.tools/mermaid-check/node_modules/mermaid/dist/mermaid.esm.mjs');
const domPath = path.join(root, '.tools/mermaid-check/node_modules/jsdom/lib/api.js');
if (!fs.existsSync(modulePath) || !fs.existsSync(domPath)) {
  console.error('Mermaid dev tooling missing: install mermaid and jsdom under .tools/mermaid-check.');
  process.exit(2);
}
const { JSDOM } = await import(pathToFileURL(domPath).href);
const dom = new JSDOM('<!doctype html><html><body></body></html>');
globalThis.window = dom.window;
globalThis.document = dom.window.document;
const { default: mermaid } = await import(pathToFileURL(modulePath).href);
mermaid.initialize({ startOnLoad: false, securityLevel: 'strict' });
const files = [];
function walk(dir) {
  for (const item of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, item.name);
    if (item.isDirectory()) walk(p);
    else if (item.name.endsWith('.md')) files.push(p);
  }
}
walk(path.join(root, 'docs'));
files.push(path.join(root, 'README.md'));
let count = 0;
let failed = 0;
for (const file of files) {
  const md = fs.readFileSync(file, 'utf8');
  for (const match of md.matchAll(/```mermaid\s*\n([\s\S]*?)\n```/g)) {
    count++;
    try {
      await mermaid.parse(match[1]);
    } catch (error) {
      failed++;
      console.error(`${path.relative(root, file)} diagram ${count}: ${error.message}`);
    }
  }
}
console.log(`Mermaid syntax: ${count} diagrams, ${failed} failed`);
if (failed) process.exit(1);
