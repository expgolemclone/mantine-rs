import { test } from 'node:test';
import assert from 'node:assert/strict';
import { renderToStaticMarkup } from 'react-dom/server';
import { createElement as h } from 'react';
import { MantineProvider, Tree, Button, TextInput } from '@mantine/core';
import { readFileSync } from 'node:fs';

test('generated class mapping resolves rendered selectors in the distributed style sheet', () => {
  const css = readFileSync('styles/css/core.css', 'utf8');
  const source = readFileSync('src/classes.rs', 'utf8');
  const html = renderToStaticMarkup(h(MantineProvider, { withCssVariables:false, withGlobalClasses:false },
    h(Tree, { data: [{ value: 'x', label: 'X' }] }), h(Button, {}, 'Action'), h(TextInput, { label: 'Field' })));
  for (const [, name] of html.matchAll(/\b(m_[a-z0-9]+)\b/g)) {
    assert.ok(css.includes('.' + name), name);
    assert.ok(source.includes('"' + name), name);
  }
});
