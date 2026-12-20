// The fixture runs in a browser. No React or test code is linked by Rust consumers.
import { reference } from './reference.jsx';
const scheme = new URL(location.href).searchParams.get('scheme') === 'light' ? 'light' : 'dark';
document.documentElement.dataset.mantineColorScheme = scheme;
const tick = () => new Promise(resolve => setTimeout(resolve, 30));
const fields = ['color', 'backgroundColor', 'borderTopColor', 'borderTopStyle', 'borderTopWidth',
  'borderRadius', 'fontSize', 'fontWeight', 'lineHeight', 'padding', 'display', 'opacity', 'textAlign', 'gap'];
function measure(elem) {
  const box = elem.getBoundingClientRect();
  const css = getComputedStyle(elem);
  const values = Object.fromEntries(fields.map(field => [field, css[field]]));
  return { tag: elem.tagName, width: box.width, height: box.height, ...values };
}

async function compare() {
  const { default: init } = await import('./fixture.js');
  await init({ module_or_path: '/fixture_bg.wasm' });
  const rust = document.getElementById('rust');
  const react = document.getElementById('react');
  reference(react, scheme);
  await document.fonts.ready;
  await tick();
  const errors = [];
  let compared = 0;
  function measureBoth() {
    const expected = react.querySelectorAll('*:not(style)');
    const actual = rust.querySelectorAll('*:not(style)');
    if (expected.length !== actual.length) errors.push(`Elements: ${expected.length} vs ${actual.length}`);
    for (const [i, example] of Array.from(react.children).entries()) {
      const counterparts = rust.children[i]?.querySelectorAll('*:not(style)') ?? [];
      for (const [j, elem] of Array.from(example.querySelectorAll('*:not(style)')).entries()) {
        if (!counterparts[j]) { errors.push(`Case ${i + 1}: missing ${elem.tagName}`); continue; }
        const a = measure(elem);
        const b = measure(counterparts[j]);
        for (const field in a) {
          if (a[field] !== b[field] && !(typeof a[field] === 'number' && Math.abs(a[field] - b[field]) <= 0.1))
            errors.push(`Case ${i + 1}, ${elem.tagName}#${j} ${field}: ${a[field]} vs ${b[field]}`);
        }
        compared++;
      }
    }
  }
  measureBoth();
  for (const side of [react, rust]) {
    side.querySelector('[role=treeitem] > div').click();
    side.querySelector('.mantine-Toggle-root').click();
  }
  await tick();
  for (const side of [react, rust]) {
    const folder = side.querySelector('[role=treeitem]');
    if (folder.ariaExpanded !== 'true' || folder.ariaSelected !== 'true' || !folder.querySelector('[role=treeitem]'))
      errors.push(`${side.id} tree selection or expansion`);
    if (side.querySelector('.mantine-Toggle-root').ariaPressed !== 'true') errors.push(`${side.id} toggle`);
    folder.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', code: 'ArrowRight', bubbles: true }));
    if (document.activeElement !== folder.querySelector('[role=treeitem]')) errors.push(`${side.id} focus`);
  }
  await tick();
  measureBoth();
  const key = (el, key) => el.dispatchEvent(new KeyboardEvent('keydown', {
    key, code: key, bubbles: true, cancelable: true,
  }));
  const expect = (condition, message) => { if (!condition) errors.push('Rust: ' + message); };
  const find = selector => rust.querySelector(selector);
  const choice = find('.mantine-Select-input');
  choice.click();
  await tick();
  expect(choice.ariaExpanded === 'true' && find('[role=listbox]')?.getBoundingClientRect().height > 0, 'open Select');
  key(choice, 'ArrowDown');
  await tick();
  key(choice, 'Enter');
  await tick();
  expect(choice.value === 'A' && choice.ariaExpanded === 'false', 'select option with keyboard');
  choice.click();
  await tick();
  choice.click();
  await tick();
  expect(choice.ariaExpanded === 'false', 'second click closes Select');
  const tags = find('.mantine-TagsInput-inputField');
  tags.focus();
  tags.value = 'red,green,red,blue';
  tags.dispatchEvent(new Event('input', {bubbles:true}));
  await tick();
  key(tags, 'Enter');
  await tick();
  expect(rust.querySelectorAll('.mantine-TagsInput-root .mantine-Pill-root').length === 3, 'split tags and drop duplicates');
  key(tags, 'Backspace');
  await tick();
  expect(rust.querySelectorAll('.mantine-TagsInput-root .mantine-Pill-root').length === 2, 'remove last tag');
  tags.blur();
  key(find('[role=tab]'), 'ArrowRight');
  await tick();
  expect(find('[role=tab][aria-selected=true]')?.textContent === 'Two', 'switch tab');
  const number = find('[role=spinbutton]');
  key(number, 'ArrowUp');
  key(find('.mantine-Slider-thumb'), 'End');
  key(find('.mantine-RangeSlider-thumb'), 'ArrowRight');
  key(find('.mantine-AngleSlider-thumb'), 'ArrowLeft');
  find('[data-accordion-control]').click();
  find('.mantine-Switch-input').click();
  find('.mantine-SegmentedControl-control:last-child input').click();
  find('.mantine-Pagination-root [aria-label="Next page"]').click();
  await tick();
  expect(number.value === '43', 'increment number');
  expect(find('.mantine-Slider-thumb').ariaValueNow === '100', 'slider end');
  expect(find('.mantine-RangeSlider-thumb').ariaValueNow === '11', 'range slider increment');
  expect(find('.mantine-AngleSlider-thumb').ariaValueNow === '44', 'angle decrement');
  expect(find('[data-accordion-control]').ariaExpanded === 'false' && find('.mantine-Accordion-panel').inert, 'collapse accordion');
  expect(!find('.mantine-Switch-input').checked && find('.mantine-Switch-trackLabel').textContent === '0', 'toggle switch');
  expect(find('.mantine-SegmentedControl-label[data-active]')?.textContent === 'C', 'segment selection');
  expect(find('.mantine-Pagination-control[aria-current]')?.textContent === '4', 'page navigation');
  rust.querySelector('button[aria-label="Open"]').click();
  await tick();
  const dialog = document.querySelector('dialog:modal');
  if (!dialog || !dialog.contains(document.activeElement)) errors.push('Drawer focus trap');
  dialog?.querySelector('button')?.click();
  await tick();
  if (document.querySelector('dialog:modal')) errors.push('Drawer close');
  return { scheme, cases: react.children.length, compared, errors: [...new Set(errors)] };
}

compare().then(result => {
  window.result = result;
  document.title = result.errors.length ? 'Mismatch' : 'Match';
  document.querySelector('output').textContent = JSON.stringify(result, null, 2);
}).catch(error => {
  window.result = { errors: [error.stack] };
  document.title = 'Failed';
  console.error(error);
});
