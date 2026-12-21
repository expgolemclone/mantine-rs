// Run after upgrading Mantine. Cargo consumers only need the resulting Rust and CSS.
import { copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { DEFAULT_THEME } from '@mantine/core';

const read = (path) => readFileSync(path, 'utf8').replaceAll('\r\n', '\n');
const root = resolve('node_modules/@mantine');
const core = join(root, 'core');
const packages = Object.keys(JSON.parse(read('package.json')).devDependencies)
  .filter((name) => name.startsWith('@mantine/')).map((name) => name.slice(9));
const version = JSON.parse(read(join(core, 'package.json'))).version;
const header = `// Generated from Mantine ${version} by tools/sync.mjs. See LICENSE-MANTINE.\n`;
const snake = (s) => s.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z])([A-Z][a-z])/g, '$1_$2')
  .replaceAll(/-+/g, '_').toLowerCase();
const cssDir = 'styles/css';
mkdirSync(cssDir, { recursive: true });
for (const dir of ['.', 'styles']) {
  copyFileSync(join(core, 'LICENSE'), join(dir, 'LICENSE-MANTINE'));
}

const { ALL_COUNTRIES } = await import(pathToFileURL(join(core,'esm/components/PhoneInput/phone-data.mjs')));
const literal = (s) => JSON.stringify(s ?? '');
const countries = ALL_COUNTRIES.map((c) => '    Country { name: ' + literal(c.name) +
  ', iso2: ' + literal(c.iso2) + ', dial_code: ' + literal(c.dialCode) +
  ', format: ' + literal(c.format) + ', priority: ' + c.priority +
  ', area_codes: &' + JSON.stringify(c.areaCodes ?? []) + ', national_prefix: ' + literal(c.nationalPrefix) + ' },');
writeFileSync('src/countries.rs', header + 'use super::Country;\npub static COUNTRIES: &[Country] = &[\n' +
  countries.join('\n') + '\n];\n');

let classes = header;
let stylesheet = header;
const modules = new Set();
// Some components share a CSS module but expose distinct Styles API selectors.
const componentNames = {
  ActionIcon: { group: 'ActionIconGroup', groupSection: 'ActionIconGroupSection' },
  Avatar: { group: 'AvatarGroup' },
  Button: { group: 'ButtonGroup', groupSection: 'ButtonGroupSection' },
  Combobox: { chevron: 'ComboboxChevron' },
  Input: {
    placeholder: 'InputPlaceholder',
    root: 'InputWrapper', label: 'InputWrapper', required: 'InputWrapper',
    error: 'InputWrapper', success: 'InputWrapper', description: 'InputWrapper',
  },
  Table: { scrollContainer: 'TableScrollContainer', scrollContainerInner: 'TableScrollContainer' },
};
for (const pkg of packages) {
  const dir = join(root, pkg);
  if (JSON.parse(read(join(dir, 'package.json'))).version !== version) throw new Error(pkg);
  if (readdirSync(dir).includes('styles.css')) {
    const path = `${cssDir}/${pkg}.css`;
    writeFileSync(path, read(join(dir, 'styles.css')));
    stylesheet += `pub const ${snake(pkg).toUpperCase()}: &str = include_str!("../css/${pkg}.css");\n`;
  }
  const esm = join(dir, 'esm');
  const files = readdirSync(esm, { recursive: true }).filter((s) => s.endsWith('.module.css.mjs')).sort();
  for (const file of files) {
    const name = basename(file, '.module.css.mjs');
    const module = snake(name);
    if (modules.has(module)) throw new Error(`Duplicate module ${module}`);
    modules.add(module);
    const { default: selectors } = await import(pathToFileURL(join(esm, file)));
    classes += `pub mod ${module} {\n`;
    for (const [selector, hash] of Object.entries(selectors)) {
      const key = snake(selector).toUpperCase();
      const component = componentNames[name]?.[selector] ?? name;
      const value = selector.includes('-') ? hash : `${hash} mantine-${component}-${selector}`;
      classes += `    pub const ${key}: &str = "${value}";\n`;
    }
    classes += '}\n';
  }
}
classes += 'pub const COLORS: &[(&str, [&str; 10])] = &[\n';
for (const [name, scale] of Object.entries(DEFAULT_THEME.colors)) {
  classes += `    ("${name}", ${JSON.stringify(scale)}),\n`;
}
classes += '];\n';
writeFileSync('src/classes.rs', classes);

// Resolve dependencies using the real ESM imports (TextInput -> InputBase -> Input,
// etc). Preserve the exact order from styles.css, including globals and resets.
const full = read(join(core, 'styles.css'));
const styles = readdirSync(join(core, 'styles')).filter((s) => !s.endsWith('.layer.css')).map((file) => {
  const part = read(join(core, 'styles', file)).trim();
  const offset = full.indexOf(part);
  if (offset < 0) throw new Error(`Missing ${file}`);
  return { name: basename(file, '.css'), offset: Buffer.byteLength(full.slice(0, offset)) };
}).sort((a, b) => a.offset - b.offset);
if (styles.length > 128) throw new Error('Increase bitset width');
const mask = (name) => {
  const index = styles.findIndex((style) => style.name === name);
  return index === -1 ? 0n : 1n << BigInt(index);
};
const globals = mask('baseline') | mask('default-css-variables') | mask('global');
const imports = new Map();
function dependencies(file, seen) {
  if (seen.has(file)) return 0n;
  seen.add(file);
  if (file.endsWith('.module.css.mjs')) return mask(basename(file, '.module.css.mjs'));
  if (!imports.has(file)) {
    imports.set(file, [...read(file).matchAll(/from "(\..+?\.mjs)"/g)].map((m) => resolve(dirname(file), m[1])));
  }
  return imports.get(file).reduce((bits, path) => bits | dependencies(path, seen), 0n);
}
const parts = new Map();
const esm = join(core, 'esm');
for (const [, names, file] of read(join(esm, 'index.mjs')).matchAll(/import \{ ([^}]+) \} from "(\.\/components\/.+?\.mjs)"/g)) {
  for (const name of names.split(', ')) {
    if (!/^[A-Z][A-Za-z0-9]+$/.test(name) || name.endsWith('Context')) continue;
    const group = file.split('/')[2];
    // Compound components can import their own styles even if the root has none.
    const bits = dependencies(resolve(esm, file), new Set());
    parts.set(group, (parts.get(group) ?? 0n) | bits);
    parts.set(name, (parts.get(name) ?? 0n) | bits);
  }
}
parts.set('Box', 0n);
stylesheet += `pub(crate) const GLOBALS: u128 = 0x${globals.toString(16)};\n`;
stylesheet += `pub(crate) const BOUNDARIES: &[usize] = &[${styles.map((s) => s.offset).join(', ')}, ${Buffer.byteLength(full)}];\n`;
stylesheet += '#[derive(Debug, Clone, Copy)]\npub enum Component {\n';
for (const name of [...parts.keys()].sort()) stylesheet += `    ${name},\n`;
stylesheet += '}\nimpl Component {\n    pub(crate) const fn mask(self) -> u128 {\n        match self {\n';
for (const [name, bits] of [...parts].sort()) stylesheet += `            Self::${name} => 0x${bits.toString(16)},\n`;
stylesheet += '        }\n    }\n}\n';
writeFileSync('styles/src/generated.rs', stylesheet);
console.log(`Mantine ${version}: ${modules.size} modules, ${styles.length} core styles, ${parts.size} component entries`);
