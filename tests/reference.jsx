import React from 'react';
import { createRoot } from 'react-dom/client';
import { flushSync } from 'react-dom';
import * as M from '@mantine/core';

const data = [
  { value: 'a', label: 'Folder', children: [{ value: 'b', label: 'First' }, { value: 'c', label: 'Second' }] },
  { value: 'd', label: 'Other' },
];
export function reference(element, scheme) {
  const root = createRoot(element);
  flushSync(() => root.render(
    <M.MantineProvider forceColorScheme={scheme} withCssVariables={false} withGlobalClasses={false}>
      <div><M.Button>Action</M.Button></div>
      <div><M.Button color="red" variant="subtle" size="md" radius="xl" leftSection="L">Action</M.Button></div>
      <div><M.Button variant="outline" color="teal" size="compact-sm" disabled>Locked</M.Button></div>
      <div><M.ActionIcon variant="subtle" size="xl" aria-label="Open">+</M.ActionIcon></div>
      <div><M.CloseButton aria-label="Close"/></div>
      <div><M.Toggle>Toggle</M.Toggle></div>
      <div><M.TextInput size="md" type="search" leftSection="?" placeholder="Search" label="Query"/></div>
      <div><M.TextInput label="Field" required description="Help" error="Error"/></div>
      <div><M.Textarea rows={3} label="Bio"/></div>
      <div><M.PasswordInput label="Secret"/></div>
      <div><M.NativeSelect label="Pick" data={['One','Two']}/></div>
      <div><M.Tree data={data} selectOnClick levelOffset="md" aria-label="Tree"/></div>
      <div><M.Progress value={42} size="sm"/></div>
      <div><M.Loader type="dots"/></div>
      <div><M.Paper withBorder p="md" radius="md">Card</M.Paper></div>
      <div><M.RingProgress sections={[{ value: 30, color:'blue' }]}/></div>
      <div><M.SemiCircleProgress value={40}/></div>
      <div><M.Burger opened aria-label="Menu"/></div>
    </M.MantineProvider>
  ));
}
