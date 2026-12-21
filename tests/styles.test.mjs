import { test } from 'node:test';
import assert from 'node:assert/strict';
import { renderToStaticMarkup } from 'react-dom/server';
import { createElement as h } from 'react';
import { ActionIcon, Avatar, Button, Combobox, Input, MantineProvider, Table, TextInput, Tree } from '@mantine/core';
import { readFileSync } from 'node:fs';

test('generated class mapping resolves rendered selectors in the distributed style sheet', () => {
  const css = readFileSync('styles/css/core.css', 'utf8');
  const source = readFileSync('src/classes.rs', 'utf8');
  const html = renderToStaticMarkup(h(MantineProvider, { withCssVariables:false, withGlobalClasses:false },
    h(Tree, { data: [{ value: 'x', label: 'X' }] }),
    h(Button.Group, {}, h(Button, {}, 'Action'), h(Button.GroupSection, {}, 'More')),
    h(ActionIcon.Group, {}, h(ActionIcon.GroupSection, {}, 'Actions')),
    h(Avatar.Group, {}, h(Avatar, { name: 'Alice' })),
    h(Combobox.Chevron),
    h(Table.ScrollContainer, { minWidth: 400 }, h(Table)),
    h(TextInput, { label: 'Field', description: 'Info', required: true, error: 'Invalid' }),
    h(Input.Success, {}, 'Valid'), h(Input.Placeholder, {}, 'Choose')));
  for (const [pair, hash] of html.matchAll(/\b(m_[a-z0-9]+)(?: mantine-[\w-]+)?\b/g)) {
    assert.ok(css.includes('.' + hash), hash);
    assert.ok(source.includes('"' + pair + '"'), pair);
  }
});
